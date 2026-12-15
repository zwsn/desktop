//! Configuration, encrypted secrets, and encrypted translation cache.
//!
//! Non-secret preferences live in `translation.json` (plain JSON inside Nimbra's data folder),
//! so launching Nimbra with translation off never opens the system Keychain. API keys and
//! cached translations live in an encrypted `nimbra_core::store::Store` opened lazily off the
//! main thread only when translation is enabled or edited.

use std::collections::HashMap;
#[cfg(not(test))]
use std::sync::OnceLock;
use std::sync::{Mutex, PoisonError, RwLock};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[cfg(not(test))]
use nimbra_core::store::Store;

#[cfg(not(test))]
const CONFIG_FILE: &str = "translation.json";
#[cfg(not(test))]
const STORE_NAME: &str = "translation";
#[cfg(not(test))]
const SECRETS_RECORD: &str = "secrets";
#[cfg(not(test))]
const CACHE_RECORD: &str = "cache";
/// Maximum number of cached message translations persisted on disk.
const MAX_CACHE_ENTRIES: usize = 200;

/// Translation service kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    #[default]
    OpenAi,
    DeepL,
}

/// Quick presets for OpenAI-compatible endpoints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiPreset {
    #[default]
    OpenAi,
    DeepSeek,
    Ollama,
    Custom,
}

impl OpenAiPreset {
    pub const ALL: [OpenAiPreset; 4] = [
        OpenAiPreset::OpenAi,
        OpenAiPreset::DeepSeek,
        OpenAiPreset::Ollama,
        OpenAiPreset::Custom,
    ];

    pub fn defaults(self) -> Option<(&'static str, &'static str)> {
        match self {
            OpenAiPreset::OpenAi => Some(("https://api.openai.com/v1", "gpt-4o-mini")),
            OpenAiPreset::DeepSeek => Some(("https://api.deepseek.com/v1", "deepseek-chat")),
            OpenAiPreset::Ollama => Some(("http://127.0.0.1:11434/v1", "qwen2.5:7b")),
            OpenAiPreset::Custom => None,
        }
    }
}

/// How a translated email is displayed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    #[default]
    Translated,
    Bilingual,
}

/// Non-secret user preferences for email translation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub provider: Provider,
    pub preset: OpenAiPreset,
    /// Target language id (matching `i18n::Language::id`), or empty string to follow the
    /// active app / system language.
    pub target_lang: String,
    pub display: DisplayMode,
    /// Automatically translate emails detected in another language.
    pub auto_translate: bool,
    /// Base language codes (e.g. `"en"`, `"ja"`) to always translate automatically.
    pub always_translate: Vec<String>,
    /// Base language codes to never prompt or auto-translate.
    pub never_translate: Vec<String>,
    pub openai_base_url: String,
    pub openai_model: String,
    /// Use DeepL Pro (`api.deepl.com`) instead of Free (`api-free.deepl.com`).
    pub deepl_pro: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: Provider::OpenAi,
            preset: OpenAiPreset::OpenAi,
            target_lang: String::new(),
            display: DisplayMode::Translated,
            auto_translate: false,
            always_translate: Vec::new(),
            never_translate: Vec::new(),
            openai_base_url: "https://api.openai.com/v1".into(),
            openai_model: "gpt-4o-mini".into(),
            deepl_pro: false,
        }
    }
}

impl Config {
    /// Applies a preset's default base URL and model (leaving Custom unchanged).
    pub fn apply_preset(&mut self, preset: OpenAiPreset) {
        self.preset = preset;
        if let Some((url, model)) = preset.defaults() {
            self.openai_base_url = url.into();
            self.openai_model = model.into();
        }
    }

    /// Adds `lang` (normalized base code) to the always-translate list and removes it from
    /// never-translate.
    pub fn add_always(&mut self, lang: &str) {
        let code = super::detect::base_code(lang);
        if code.is_empty() {
            return;
        }
        self.never_translate.retain(|x| x != &code);
        if !self.always_translate.contains(&code) {
            self.always_translate.push(code);
        }
    }

    /// Adds `lang` (normalized base code) to the never-translate list and removes it from
    /// always-translate.
    pub fn add_never(&mut self, lang: &str) {
        let code = super::detect::base_code(lang);
        if code.is_empty() {
            return;
        }
        self.always_translate.retain(|x| x != &code);
        if !self.never_translate.contains(&code) {
            self.never_translate.push(code);
        }
    }

    pub fn remove_always(&mut self, lang: &str) {
        let code = super::detect::base_code(lang);
        self.always_translate.retain(|x| x != &code);
    }

    pub fn remove_never(&mut self, lang: &str) {
        let code = super::detect::base_code(lang);
        self.never_translate.retain(|x| x != &code);
    }

    pub fn is_always(&self, lang: &str) -> bool {
        let code = super::detect::base_code(lang);
        self.always_translate.iter().any(|x| x == &code)
    }

    pub fn is_never(&self, lang: &str) -> bool {
        let code = super::detect::base_code(lang);
        self.never_translate.iter().any(|x| x == &code)
    }

    /// Whether the configured endpoint is localhost (where an empty API key is valid, e.g. Ollama).
    pub fn is_local_openai(&self) -> bool {
        let Ok(url) = url::Url::parse(self.openai_base_url.trim()) else {
            return false;
        };
        matches!(
            url.host_str().map(|h| h.to_ascii_lowercase()).as_deref(),
            Some("localhost" | "127.0.0.1" | "::1" | "[::1]")
        )
    }

    /// Whether the current provider has the minimum fields required to send a translation request.
    pub fn is_configured(&self, secrets: &Secrets) -> bool {
        match self.provider {
            Provider::OpenAi => {
                !self.openai_base_url.trim().is_empty()
                    && !self.openai_model.trim().is_empty()
                    && (self.is_local_openai() || !secrets.openai_api_key.trim().is_empty())
            }
            Provider::DeepL => !secrets.deepl_api_key.trim().is_empty(),
        }
    }
}

/// Encrypted API credentials, stored in `Store::open_shared("translation")`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Secrets {
    pub openai_api_key: String,
    pub deepl_api_key: String,
}

/// One cached translation result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedTranslation {
    pub target_lang: String,
    pub subject: Option<String>,
    pub segments: Vec<String>,
    pub used_at: u64,
}

/// Bounded map of translation cache entries persisted in the encrypted store.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cache {
    pub entries: HashMap<String, CachedTranslation>,
}

impl Cache {
    pub fn get(&mut self, key: &str, now: u64) -> Option<CachedTranslation> {
        let entry = self.entries.get_mut(key)?;
        entry.used_at = now;
        Some(entry.clone())
    }

    pub fn insert(&mut self, key: String, mut value: CachedTranslation, now: u64) {
        value.used_at = now;
        self.entries.insert(key, value);
        if self.entries.len() > MAX_CACHE_ENTRIES {
            let mut order: Vec<(String, u64)> = self
                .entries
                .iter()
                .map(|(k, v)| (k.clone(), v.used_at))
                .collect();
            order.sort_by_key(|(_, ts)| *ts);
            let remove = self.entries.len() - MAX_CACHE_ENTRIES;
            for (old_key, _) in order.into_iter().take(remove) {
                self.entries.remove(&old_key);
            }
        }
    }
}

/// Loads `Config` from disk (non-secret JSON). Safe on the main thread; returns defaults in tests.
#[cfg(test)]
pub fn load_config() -> Config {
    Config::default()
}

#[cfg(not(test))]
pub fn load_config() -> Config {
    crate::folders::data_file(CONFIG_FILE)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<Config>(&bytes).ok())
        .unwrap_or_default()
}

/// Atomically persists `Config` to disk. No-op in tests or when the user chose not to keep files.
#[cfg(test)]
pub fn save_config(_config: &Config) -> Result<()> {
    Ok(())
}

#[cfg(not(test))]
pub fn save_config(config: &Config) -> Result<()> {
    if !crate::window_frame::kept() {
        return Ok(());
    }
    let path =
        crate::folders::data_file(CONFIG_FILE).ok_or_else(|| anyhow::anyhow!("no data folder"))?;
    let partial = path.with_extension("json.partial");
    std::fs::write(&partial, serde_json::to_vec_pretty(config)?)?;
    std::fs::rename(partial, path)?;
    Ok(())
}

fn current_secrets() -> &'static RwLock<Option<Secrets>> {
    static CURRENT: RwLock<Option<Secrets>> = RwLock::new(None);
    &CURRENT
}

#[cfg(not(test))]
fn store() -> Result<std::sync::Arc<Store>> {
    static STORE: OnceLock<std::sync::Arc<Store>> = OnceLock::new();
    static OPENING: Mutex<()> = Mutex::new(());
    if let Some(store) = STORE.get() {
        return Ok(store.clone());
    }
    let _guard = OPENING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(store) = STORE.get() {
        return Ok(store.clone());
    }
    let opened = std::sync::Arc::new(Store::open_shared(STORE_NAME)?);
    Ok(STORE.get_or_init(|| opened).clone())
}

/// Returns secrets already cached in memory without touching the Keychain.
pub fn loaded_secrets() -> Option<Secrets> {
    current_secrets()
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Loads secrets from the encrypted store (blocking on first open: call off main thread).
#[cfg(test)]
pub fn load_secrets() -> Result<Secrets> {
    Ok(loaded_secrets().unwrap_or_default())
}

#[cfg(not(test))]
pub fn load_secrets() -> Result<Secrets> {
    if let Some(secrets) = loaded_secrets() {
        return Ok(secrets);
    }
    let secrets: Secrets = store()?.load(SECRETS_RECORD).unwrap_or_default();
    *current_secrets()
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(secrets.clone());
    Ok(secrets)
}

/// Saves secrets to the encrypted store (blocking: call off main thread).
#[cfg(test)]
pub fn save_secrets(secrets: Secrets) -> Result<()> {
    *current_secrets()
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(secrets);
    Ok(())
}

#[cfg(not(test))]
pub fn save_secrets(secrets: Secrets) -> Result<()> {
    if crate::window_frame::kept() {
        store()?.save(SECRETS_RECORD, &secrets)?;
    }
    *current_secrets()
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(secrets);
    Ok(())
}

fn memory_cache() -> &'static Mutex<Option<Cache>> {
    static CACHE: Mutex<Option<Cache>> = Mutex::new(None);
    &CACHE
}

/// Looks up a cached translation (blocking first time when opening encrypted store).
pub fn cache_get(key: &str) -> Option<CachedTranslation> {
    let now = unix_now();
    let mut guard = memory_cache()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if guard.is_none() {
        #[cfg(not(test))]
        let loaded = store()
            .ok()
            .and_then(|s| s.load::<Cache>(CACHE_RECORD))
            .unwrap_or_default();
        #[cfg(test)]
        let loaded = Cache::default();
        *guard = Some(loaded);
    }
    guard.as_mut()?.get(key, now)
}

/// Stores a translation in memory and persists it to the encrypted store (blocking).
pub fn cache_put(key: String, value: CachedTranslation) {
    let now = unix_now();
    let snapshot = {
        let mut guard = memory_cache()
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let cache = guard.get_or_insert_with(Cache::default);
        cache.insert(key, value, now);
        cache.clone()
    };
    #[cfg(not(test))]
    if crate::window_frame::kept()
        && let Ok(s) = store()
    {
        let _ = s.save(CACHE_RECORD, &snapshot);
    }
    #[cfg(test)]
    let _ = snapshot;
}

/// Clears all cached translations from memory and disk (does not delete API keys).
pub fn clear_cache() {
    if let Ok(mut guard) = memory_cache().lock() {
        *guard = Some(Cache::default());
    }
    #[cfg(not(test))]
    if crate::window_frame::kept()
        && let Ok(s) = store()
    {
        let _ = s.save(CACHE_RECORD, &Cache::default());
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_rule_lists_are_mutually_exclusive_and_normalized() {
        let mut cfg = Config::default();
        cfg.add_always("en-US");
        assert!(cfg.is_always("en"));
        assert!(!cfg.is_never("en"));

        cfg.add_never("EN");
        assert!(cfg.is_never("en-GB"));
        assert!(!cfg.is_always("en"));

        cfg.remove_never("en");
        assert!(!cfg.is_never("en"));
    }

    #[test]
    fn local_ollama_is_configured_without_api_key() {
        let mut cfg = Config::default();
        cfg.apply_preset(OpenAiPreset::Ollama);
        assert!(cfg.is_local_openai());
        assert!(cfg.is_configured(&Secrets::default()));

        cfg.apply_preset(OpenAiPreset::OpenAi);
        assert!(!cfg.is_local_openai());
        assert!(!cfg.is_configured(&Secrets::default()));
        let secrets = Secrets {
            openai_api_key: "sk-test".into(),
            deepl_api_key: String::new(),
        };
        assert!(cfg.is_configured(&secrets));
    }

    #[test]
    fn cache_evicts_oldest_entries_past_limit() {
        let mut cache = Cache::default();
        for i in 0..(MAX_CACHE_ENTRIES + 5) {
            cache.insert(
                format!("k{i}"),
                CachedTranslation {
                    target_lang: "zh-Hans".into(),
                    subject: None,
                    segments: vec![format!("v{i}")],
                    used_at: 0,
                },
                i as u64,
            );
        }
        assert_eq!(cache.entries.len(), MAX_CACHE_ENTRIES);
        assert!(!cache.entries.contains_key("k0"));
        assert!(
            cache
                .entries
                .contains_key(&format!("k{}", MAX_CACHE_ENTRIES + 4))
        );
    }
}
