//! Opt-in email translation: offline language detection, smart banner offers, HTML/Reader
//! rendering, encrypted credentials/cache, and OpenAI-compatible / DeepL backends.

pub mod config;
pub mod detect;
pub mod html;
pub mod provider;

use std::collections::{HashMap, HashSet};

use sha2::{Digest as _, Sha256};

pub use config::{CachedTranslation, Config, DisplayMode, OpenAiPreset, Provider, Secrets};

/// What view of a translated message is currently shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Original,
    Translated,
    Bilingual,
}

impl ViewMode {
    pub fn from_display(mode: DisplayMode) -> Self {
        match mode {
            DisplayMode::Translated => ViewMode::Translated,
            DisplayMode::Bilingual => ViewMode::Bilingual,
        }
    }
}

/// Completed translation held in memory for one message.
#[derive(Clone, Debug)]
pub struct TranslatedMessage {
    pub detected_lang: Option<String>,
    pub target_lang: String,
    pub subject: Option<String>,
    pub html_translated: Option<String>,
    pub html_bilingual: Option<String>,
    pub blocks_translated: Vec<nimbra_core::rich::Block>,
    pub blocks_bilingual: Vec<nimbra_core::rich::Block>,
    pub showing: ViewMode,
}

/// What the reader should do when opening a message whose detected language is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Show no banner and do not auto-translate (disabled, same language, never-translate,
    /// ambiguous/short text, or dismissed).
    None,
    /// Show the subtle prompt banner ("Detected <Lang> - Translate to <Target>").
    Prompt(String),
    /// Trigger translation automatically (global auto-translate or per-language always list).
    Auto(String),
}

/// Pure decision function for whether a message should be silently ignored, prompted, or
/// auto-translated.
pub fn offer_for(
    config: &Config,
    detected: Option<&str>,
    target_lang: &str,
    dismissed: bool,
) -> Offer {
    if !config.enabled {
        return Offer::None;
    }
    let Some(lang) = detected else {
        return Offer::None;
    };
    if detect::same_language(lang, target_lang) {
        return Offer::None;
    }
    if config.is_never(lang) {
        return Offer::None;
    }
    if config.auto_translate || config.is_always(lang) {
        return Offer::Auto(lang.to_string());
    }
    if dismissed {
        return Offer::None;
    }
    Offer::Prompt(lang.to_string())
}

/// Runtime translation state owned by `Nimbra`.
pub struct State {
    pub config: Config,
    /// Detected language code per message key (`None` cached so we do not re-run detection every frame).
    pub detected: HashMap<String, Option<String>>,
    /// Active / cached in-memory translated content per message key.
    pub results: HashMap<String, TranslatedMessage>,
    /// Message keys currently being translated in a background task.
    pub in_flight: HashSet<String>,
    /// Message keys where the user dismissed the prompt banner in this session.
    pub dismissed: HashSet<String>,
    /// Message keys where auto-translation was already triggered once (avoids retry loops on error).
    pub auto_attempted: HashSet<String>,
    /// Last translation error per message key.
    pub errors: HashMap<String, String>,
    /// Monotonic counter bumped whenever displayed translation HTML changes, forcing `MailViews`
    /// to reload affected slots.
    pub revision: u64,
}

impl State {
    pub fn load() -> Self {
        Self {
            config: config::load_config(),
            detected: HashMap::new(),
            results: HashMap::new(),
            in_flight: HashSet::new(),
            dismissed: HashSet::new(),
            auto_attempted: HashSet::new(),
            errors: HashMap::new(),
            revision: 0,
        }
    }

    pub fn effective_target(&self) -> String {
        detect::effective_target(&self.config.target_lang)
    }

    pub fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// Saves non-secret config to disk and drops stale in-memory error / auto state when
    /// settings change.
    pub fn save_config(&mut self) {
        let _ = config::save_config(&self.config);
        self.errors.clear();
        self.bump();
    }

    /// Clears all in-memory translated views (e.g. when target language or provider changes, or
    /// when local mail is cleared).
    pub fn clear_runtime(&mut self) {
        self.results.clear();
        self.errors.clear();
        self.auto_attempted.clear();
        self.bump();
    }

    /// Returns the translated HTML for `key` if a translation is currently shown for it.
    pub fn html_for(&self, key: &str) -> Option<&str> {
        let result = self.results.get(key)?;
        match result.showing {
            ViewMode::Original => None,
            ViewMode::Translated => result.html_translated.as_deref(),
            ViewMode::Bilingual => result.html_bilingual.as_deref(),
        }
    }

    /// Returns the translated native blocks for `key` if a translation is currently shown for it.
    pub fn blocks_for(&self, key: &str) -> Option<&[nimbra_core::rich::Block]> {
        let result = self.results.get(key)?;
        match result.showing {
            ViewMode::Original => None,
            ViewMode::Translated => Some(&result.blocks_translated),
            ViewMode::Bilingual => Some(&result.blocks_bilingual),
        }
    }

    /// Returns the translated subject for `key` if a translation is currently shown for it,
    /// along with whether bilingual mode is active.
    pub fn subject_for(&self, key: &str) -> Option<(&str, bool)> {
        let result = self.results.get(key)?;
        match result.showing {
            ViewMode::Original => None,
            ViewMode::Translated => result.subject.as_deref().map(|s| (s, false)),
            ViewMode::Bilingual => result.subject.as_deref().map(|s| (s, true)),
        }
    }
}

/// Computes a stable cache key for a translation request so identical content + target +
/// provider/model hits the local encrypted cache immediately.
pub fn cache_key(
    config: &Config,
    target_lang: &str,
    subject: Option<&str>,
    segments: &[String],
) -> String {
    let mut hasher = Sha256::new();
    let provider_tag = match config.provider {
        Provider::OpenAi => format!(
            "openai:{}:{}",
            config.openai_base_url.trim(),
            config.openai_model.trim()
        ),
        Provider::DeepL => format!("deepl:{}", config.deepl_pro),
    };
    hasher.update(provider_tag.as_bytes());
    hasher.update(b"\0");
    hasher.update(target_lang.as_bytes());
    hasher.update(b"\0");
    if let Some(sub) = subject {
        hasher.update(sub.as_bytes());
    }
    for seg in segments {
        hasher.update(b"\0");
        hasher.update(seg.as_bytes());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_rules_match_modern_mail_ux() {
        let mut cfg = Config::default();
        // Disabled -> never prompt.
        assert_eq!(offer_for(&cfg, Some("en"), "zh-Hans", false), Offer::None);

        cfg.enabled = true;
        // Same language -> never prompt.
        assert_eq!(offer_for(&cfg, Some("zh"), "zh-Hans", false), Offer::None);
        assert_eq!(offer_for(&cfg, Some("en"), "en-US", false), Offer::None);
        // Short / unknown -> never prompt.
        assert_eq!(offer_for(&cfg, None, "zh-Hans", false), Offer::None);

        // Different language -> prompt when not dismissed.
        assert_eq!(
            offer_for(&cfg, Some("en"), "zh-Hans", false),
            Offer::Prompt("en".into())
        );
        assert_eq!(offer_for(&cfg, Some("en"), "zh-Hans", true), Offer::None);

        // Never translate overrides prompt and global auto-translate.
        cfg.auto_translate = true;
        cfg.add_never("en");
        assert_eq!(offer_for(&cfg, Some("en"), "zh-Hans", false), Offer::None);
        assert_eq!(
            offer_for(&cfg, Some("ja"), "zh-Hans", false),
            Offer::Auto("ja".into())
        );

        // Always translate triggers auto even when global auto_translate is false.
        cfg.auto_translate = false;
        cfg.add_always("en");
        assert_eq!(
            offer_for(&cfg, Some("en"), "zh-Hans", true),
            Offer::Auto("en".into())
        );
    }

    #[test]
    fn cache_key_changes_with_target_model_or_content() {
        let mut cfg = Config::default();
        let a = cache_key(&cfg, "zh-Hans", Some("Hello"), &["Body".into()]);
        let b = cache_key(&cfg, "ja", Some("Hello"), &["Body".into()]);
        assert_ne!(a, b);
        cfg.openai_model = "gpt-4.1-mini".into();
        let c = cache_key(&cfg, "zh-Hans", Some("Hello"), &["Body".into()]);
        assert_ne!(a, c);
    }
}
