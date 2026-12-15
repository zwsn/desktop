//! Offline language detection for email text.
//!
//! Runs locally with zero network requests and zero extra dependencies so Nimbra only offers
//! translation when an email is written in a different language from the user's target language.

use crate::i18n::Language;

/// Minimum alphabetic/ideographic characters needed before claiming a language.
const MIN_LETTERS: usize = 12;
/// Minimum CJK/Kana/Hangul characters (logographic scripts carry much more signal per char).
const MIN_CJK: usize = 4;

/// Detects the dominant language of `text` as an ISO 639-1 / BCP-47 base code
/// (such as `"en"`, `"zh"`, `"ja"`, `"ko"`, `"de"`, `"fr"`, `"es"`, `"ru"`).
///
/// Returns `None` when the text is too short, mostly numbers/URLs/codes, or too ambiguous
/// to identify confidently.
pub fn detect(text: &str) -> Option<&'static str> {
    let cleaned = strip_noise(text);
    if cleaned.is_empty() {
        return None;
    }

    let mut han = 0usize;
    let mut kana = 0usize;
    let mut hangul = 0usize;
    let mut cyrillic = 0usize;
    let mut cyrillic_uk = 0usize;
    let mut greek = 0usize;
    let mut arabic = 0usize;
    let mut hebrew = 0usize;
    let mut thai = 0usize;
    let mut devanagari = 0usize;
    let mut latin = 0usize;

    for ch in cleaned.chars() {
        match ch {
            '\u{3040}'..='\u{30FF}' | '\u{31F0}'..='\u{31FF}' => kana += 1,
            '\u{AC00}'..='\u{D7AF}' | '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' => {
                hangul += 1;
            }
            '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '\u{F900}'..='\u{FAFF}' => {
                han += 1;
            }
            '\u{0400}'..='\u{04FF}' => {
                cyrillic += 1;
                if matches!(ch, 'є' | 'Є' | 'і' | 'І' | 'ї' | 'Ї' | 'ґ' | 'Ґ') {
                    cyrillic_uk += 1;
                }
            }
            '\u{0370}'..='\u{03FF}' | '\u{1F00}'..='\u{1FFF}' => greek += 1,
            '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' => arabic += 1,
            '\u{0590}'..='\u{05FF}' => hebrew += 1,
            '\u{0E00}'..='\u{0E7F}' => thai += 1,
            '\u{0900}'..='\u{097F}' => devanagari += 1,
            c if is_latin_letter(c) => latin += 1,
            _ => {}
        }
    }

    let cjk = han + kana + hangul;
    let total = cjk + cyrillic + greek + arabic + hebrew + thai + devanagari + latin;
    if total == 0 {
        return None;
    }

    // Distinct non-Latin scripts first.
    if kana >= 2 && (kana + han) * 3 >= total {
        return Some("ja");
    }
    if hangul >= MIN_CJK && hangul * 3 >= total {
        return Some("ko");
    }
    if han >= MIN_CJK && han * 3 >= total {
        return Some("zh");
    }
    if cyrillic >= MIN_LETTERS && cyrillic * 2 >= total {
        return Some(if cyrillic_uk >= 2 { "uk" } else { "ru" });
    }
    if greek >= MIN_LETTERS && greek * 2 >= total {
        return Some("el");
    }
    if arabic >= MIN_LETTERS && arabic * 2 >= total {
        return Some("ar");
    }
    if hebrew >= MIN_LETTERS && hebrew * 2 >= total {
        return Some("he");
    }
    if thai >= MIN_LETTERS && thai * 2 >= total {
        return Some("th");
    }
    if devanagari >= MIN_LETTERS && devanagari * 2 >= total {
        return Some("hi");
    }

    // Latin-script languages: require enough letters and word signal.
    if latin >= MIN_LETTERS && latin * 2 >= total {
        return detect_latin(&cleaned);
    }

    None
}

/// Normalizes a language tag (e.g. `"zh-Hans"`, `"en-US"`, `"pt_BR"`) to its base language
/// code (`"zh"`, `"en"`, `"pt"`).
pub fn base_code(tag: &str) -> String {
    let trimmed = tag.trim();
    let head = trimmed.split(['-', '_']).next().unwrap_or(trimmed);
    let lower = head.to_ascii_lowercase();
    match lower.as_str() {
        "no" | "nn" => "nb".into(),
        _ => lower,
    }
}

/// Whether two language tags represent the same language for translation prompting
/// (e.g. `"zh"` and `"zh-Hans"`, `"en"` and `"en-US"`).
pub fn same_language(a: &str, b: &str) -> bool {
    let a = base_code(a);
    let b = base_code(b);
    !a.is_empty() && a == b
}

/// Resolves the effective target language tag from configuration (`""` follows Nimbra's active
/// UI / system language).
pub fn effective_target(configured: &str) -> String {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        crate::i18n::language().id().to_string()
    } else {
        trimmed.to_string()
    }
}

/// Human-readable display name of a language code (for banners and settings).
pub fn display_name(code: &str) -> String {
    if let Some(lang) = Language::from_id(code) {
        return lang.label().to_string();
    }
    match base_code(code).as_str() {
        "en" => "English".into(),
        "zh" => match code.to_ascii_lowercase().as_str() {
            "zh-hant" | "zh-tw" | "zh-hk" => "繁體中文".into(),
            _ => "简体中文".into(),
        },
        "ja" => "日本語".into(),
        "ko" => "한국어".into(),
        "de" => "Deutsch".into(),
        "fr" => "Français".into(),
        "es" => "Español".into(),
        "it" => "Italiano".into(),
        "pt" => "Português".into(),
        "nl" => "Nederlands".into(),
        "da" => "Dansk".into(),
        "sv" => "Svenska".into(),
        "nb" => "Norsk".into(),
        "pl" => "Polski".into(),
        "cs" => "Čeština".into(),
        "tr" => "Türkçe".into(),
        "ru" => "Русский".into(),
        "uk" => "Українська".into(),
        "fi" => "Suomi".into(),
        "hu" => "Magyar".into(),
        "ro" => "Română".into(),
        "el" => "Ελληνικά".into(),
        "sq" => "Shqip".into(),
        "ar" => "العربية".into(),
        "he" => "עברית".into(),
        "th" => "ไทย".into(),
        "hi" => "हिन्दी".into(),
        other => other.to_uppercase(),
    }
}

/// English name of a target language tag, used inside LLM prompts for clarity.
pub fn prompt_name(code: &str) -> String {
    match code.trim().to_ascii_lowercase().as_str() {
        "zh-hans" | "zh-cn" | "zh" => "Simplified Chinese".into(),
        "zh-hant" | "zh-tw" | "zh-hk" => "Traditional Chinese".into(),
        "pt-br" => "Brazilian Portuguese".into(),
        "pt-pt" => "European Portuguese".into(),
        _ => match base_code(code).as_str() {
            "en" => "English".into(),
            "de" => "German".into(),
            "fr" => "French".into(),
            "es" => "Spanish".into(),
            "it" => "Italian".into(),
            "pt" => "Portuguese".into(),
            "nl" => "Dutch".into(),
            "da" => "Danish".into(),
            "sv" => "Swedish".into(),
            "nb" => "Norwegian".into(),
            "pl" => "Polish".into(),
            "cs" => "Czech".into(),
            "tr" => "Turkish".into(),
            "ru" => "Russian".into(),
            "uk" => "Ukrainian".into(),
            "ja" => "Japanese".into(),
            "ko" => "Korean".into(),
            "fi" => "Finnish".into(),
            "hu" => "Hungarian".into(),
            "ro" => "Romanian".into(),
            "el" => "Greek".into(),
            "sq" => "Albanian".into(),
            "ar" => "Arabic".into(),
            "he" => "Hebrew".into(),
            "th" => "Thai".into(),
            "hi" => "Hindi".into(),
            other => other.to_string(),
        },
    }
}

/// Strips URLs, email addresses, and whitespace-separated numeric/code tokens so they do not
/// skew script or stop-word counts.
fn strip_noise(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(4096));
    for token in text.split_whitespace() {
        if out.len() >= 4096 {
            break;
        }
        let lower = token.to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("www.")
            || lower.starts_with("mailto:")
            || token.contains('@')
        {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(token);
    }
    out
}

fn is_latin_letter(c: char) -> bool {
    c.is_ascii_alphabetic()
        || matches!(
            c,
            '\u{00C0}'..='\u{00D6}'
                | '\u{00D8}'..='\u{00F6}'
                | '\u{00F8}'..='\u{024F}'
                | '\u{1E00}'..='\u{1EFF}'
        )
}

/// Identifies Latin-script languages using high-frequency stop words and distinctive
/// diacritic characters.
fn detect_latin(text: &str) -> Option<&'static str> {
    struct Profile {
        code: &'static str,
        words: &'static [&'static str],
        chars: &'static [char],
    }

    const PROFILES: &[Profile] = &[
        Profile {
            code: "en",
            words: &[
                "the", "and", "that", "have", "for", "not", "with", "you", "this", "but", "his",
                "from", "they", "will", "would", "there", "their", "what", "about", "which",
                "when", "your", "please", "thank", "thanks", "hello", "dear", "regards", "email",
                "message", "account", "order", "confirm", "update", "are", "was", "were", "been",
                "can", "our", "out", "has", "had",
            ],
            chars: &[],
        },
        Profile {
            code: "de",
            words: &[
                "der", "die", "und", "den", "von", "zu", "das", "mit", "sich", "des", "auf", "für",
                "ist", "im", "dem", "nicht", "ein", "eine", "als", "auch", "es", "an", "werden",
                "aus", "er", "hat", "dass", "sie", "nach", "wird", "bei", "einer", "um", "haben",
                "wir", "ihre", "ihren", "bitte", "danke", "grüße", "hallo", "sehr", "geehrte",
                "oder", "sind", "kann",
            ],
            chars: &['ß', 'ä', 'ö', 'ü'],
        },
        Profile {
            code: "fr",
            words: &[
                "le",
                "la",
                "les",
                "des",
                "est",
                "que",
                "qui",
                "dans",
                "pour",
                "pas",
                "sur",
                "une",
                "avec",
                "plus",
                "vous",
                "nous",
                "votre",
                "notre",
                "cette",
                "mais",
                "sont",
                "tout",
                "par",
                "être",
                "avoir",
                "faire",
                "comme",
                "bonjour",
                "merci",
                "cordialement",
                "veuillez",
                "compte",
                "aux",
                "ces",
                "ses",
                "leur",
                "aussi",
                "très",
            ],
            chars: &['é', 'è', 'ê', 'à', 'ù', 'ç', 'œ', 'î', 'ô'],
        },
        Profile {
            code: "es",
            words: &[
                "que", "los", "del", "las", "por", "una", "para", "con", "como", "más", "pero",
                "sus", "sobre", "este", "entre", "cuando", "todo", "esta", "ser", "son", "dos",
                "también", "fue", "había", "muy", "sin", "hola", "gracias", "saludos", "favor",
                "cuenta", "correo", "usted", "nuestro", "puede", "desde",
            ],
            chars: &['ñ', '¿', '¡', 'á', 'í', 'ó', 'ú'],
        },
        Profile {
            code: "it",
            words: &[
                "che", "non", "per", "una", "sono", "della", "delle", "degli", "nella", "con",
                "anche", "come", "più", "questo", "questa", "tutto", "tutti", "grazie", "ciao",
                "cordiali", "saluti", "gentile", "vostro", "nostro", "può", "essere", "hanno",
                "alla", "dalla", "dal", "gli", "nel",
            ],
            chars: &['ì', 'ò', 'ù', 'è', 'à'],
        },
        Profile {
            code: "pt",
            words: &[
                "que",
                "não",
                "para",
                "com",
                "uma",
                "por",
                "mais",
                "como",
                "mas",
                "foi",
                "seu",
                "sua",
                "dos",
                "das",
                "pelo",
                "pela",
                "isso",
                "este",
                "esta",
                "você",
                "muito",
                "também",
                "pode",
                "obrigado",
                "obrigada",
                "olá",
                "atenciosamente",
                "conta",
                "mensagem",
                "nosso",
                "nossa",
                "sobre",
                "entre",
            ],
            chars: &['ã', 'õ', 'ç', 'ê', 'â'],
        },
        Profile {
            code: "nl",
            words: &[
                "het", "een", "van", "dat", "die", "voor", "niet", "met", "zijn", "aan", "ook",
                "maar", "naar", "bij", "uit", "door", "over", "heeft", "hebben", "deze", "worden",
                "kan", "wij", "ons", "onze", "bedankt", "groeten", "beste", "graag", "uw",
            ],
            chars: &['ë', 'ï'],
        },
        Profile {
            code: "pl",
            words: &[
                "nie",
                "się",
                "jest",
                "jak",
                "ale",
                "tylko",
                "przez",
                "jego",
                "jej",
                "oraz",
                "czy",
                "może",
                "będzie",
                "bardzo",
                "proszę",
                "dziękuję",
                "pozdrawiam",
                "witam",
                "wiadomość",
                "konto",
                "które",
                "który",
                "tego",
                "tym",
                "dla",
            ],
            chars: &['ł', 'ą', 'ę', 'ć', 'ń', 'ś', 'ź', 'ż'],
        },
        Profile {
            code: "tr",
            words: &[
                "bir",
                "ve",
                "bu",
                "için",
                "ile",
                "olarak",
                "daha",
                "çok",
                "olan",
                "gibi",
                "kadar",
                "sonra",
                "tarafından",
                "ancak",
                "merhaba",
                "teşekkürler",
                "saygılar",
                "lütfen",
                "hesap",
                "mesaj",
                "değil",
                "var",
                "yok",
            ],
            chars: &['ğ', 'ş', 'ı', 'İ', 'ç', 'ö', 'ü'],
        },
        Profile {
            code: "sv",
            words: &[
                "och",
                "att",
                "det",
                "som",
                "för",
                "med",
                "inte",
                "den",
                "till",
                "har",
                "kan",
                "från",
                "eller",
                "vara",
                "detta",
                "tack",
                "hej",
                "hälsningar",
                "vänliga",
                "konto",
                "meddelande",
                "ditt",
                "vår",
            ],
            chars: &['å', 'ä', 'ö'],
        },
        Profile {
            code: "da",
            words: &[
                "og", "det", "der", "til", "med", "ikke", "for", "som", "har", "fra", "eller",
                "kan", "dette", "tak", "hej", "venlig", "hilsen", "konto", "besked", "vores",
            ],
            chars: &['æ', 'ø', 'å'],
        },
        Profile {
            code: "nb",
            words: &[
                "og", "det", "som", "til", "med", "ikke", "for", "har", "fra", "eller", "kan",
                "dette", "takk", "hei", "vennlig", "hilsen", "konto", "melding", "vår", "ble",
            ],
            chars: &['æ', 'ø', 'å'],
        },
        Profile {
            code: "fi",
            words: &[
                "ja",
                "on",
                "että",
                "ei",
                "oli",
                "kun",
                "mutta",
                "niin",
                "sen",
                "myös",
                "vain",
                "ovat",
                "tai",
                "kiitos",
                "hei",
                "terveisin",
                "tili",
                "viesti",
                "voimme",
                "voit",
            ],
            chars: &['ä', 'ö'],
        },
        Profile {
            code: "cs",
            words: &[
                "že",
                "je",
                "se",
                "na",
                "pro",
                "jako",
                "jsou",
                "ale",
                "byl",
                "být",
                "který",
                "která",
                "velmi",
                "prosím",
                "děkuji",
                "pozdravem",
                "dobrý",
                "den",
                "účet",
                "zpráva",
                "vám",
                "vás",
            ],
            chars: &['ř', 'ě', 'č', 'š', 'ž', 'ů'],
        },
        Profile {
            code: "ro",
            words: &[
                "și",
                "în",
                "de",
                "la",
                "cu",
                "pe",
                "din",
                "pentru",
                "care",
                "este",
                "sunt",
                "sau",
                "mai",
                "dar",
                "mulțumesc",
                "bună",
                "ziua",
                "cont",
                "mesaj",
                "dumneavoastră",
            ],
            chars: &['ă', 'â', 'î', 'ș', 'ț', 'ş', 'ţ'],
        },
        Profile {
            code: "hu",
            words: &[
                "és",
                "hogy",
                "nem",
                "egy",
                "azt",
                "már",
                "csak",
                "volt",
                "vagy",
                "meg",
                "mint",
                "köszönöm",
                "üdvözlettel",
                "kedves",
                "fiók",
                "üzenet",
                "kérem",
                "mert",
                "nagyon",
            ],
            chars: &['ő', 'ű', 'á', 'é', 'í', 'ó', 'ö', 'ú', 'ü'],
        },
    ];

    let words: Vec<String> = text
        .split(|c: char| !c.is_alphabetic() && c != '\'')
        .map(|w| w.trim_matches('\'').to_lowercase())
        .filter(|w| w.chars().count() >= 2)
        .collect();

    if words.len() < 3 {
        return None;
    }

    let mut best_code: Option<&'static str> = None;
    let mut best_score = 0u32;
    let mut second_score = 0u32;

    for profile in PROFILES {
        let mut score = 0u32;
        for word in &words {
            if profile.words.contains(&word.as_str()) {
                score += 3;
            }
        }
        if !profile.chars.is_empty() {
            let mut char_hits = 0u32;
            for ch in text.chars() {
                let lower = ch.to_lowercase().next().unwrap_or(ch);
                if profile.chars.contains(&ch) || profile.chars.contains(&lower) {
                    char_hits += 1;
                }
            }
            // Cap diacritic boost so a single foreign name does not override stop words.
            score += char_hits.min(6) * 2;
        }
        if score > best_score {
            second_score = best_score;
            best_score = score;
            best_code = Some(profile.code);
        } else if score > second_score {
            second_score = score;
        }
    }

    // Require clear signal (at least 2 stop-word hits or equivalent) and avoid pure ties.
    if best_score < 6 || (best_score == second_score && best_score < 12) {
        return None;
    }

    best_code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_major_scripts_and_languages() {
        assert_eq!(
            detect("Hello team, please confirm your order before Friday."),
            Some("en")
        );
        assert_eq!(
            detect("您好，请查收附件中的项目进度报告，谢谢！"),
            Some("zh")
        );
        assert_eq!(
            detect("お世話になっております。明日の会議の資料をお送りします。"),
            Some("ja")
        );
        assert_eq!(
            detect("안녕하세요, 내일 회의 일정을 확인해 주세요. 감사합니다."),
            Some("ko")
        );
        assert_eq!(
            detect("Hallo zusammen, bitte bestätigen Sie den Termin für morgen. Viele Grüße"),
            Some("de")
        );
        assert_eq!(
            detect("Bonjour, merci pour votre message. Veuillez trouver les détails ci-dessous."),
            Some("fr")
        );
        assert_eq!(
            detect("Hola, muchas gracias por su mensaje. Por favor confirme su cuenta."),
            Some("es")
        );
        assert_eq!(
            detect("Здравствуйте, спасибо за ваше письмо. Пожалуйста, подтвердите встречу."),
            Some("ru")
        );
        assert_eq!(
            detect("Вітаю, дякую за ваш лист. Будь ласка, підтвердіть зустріч завтра."),
            Some("uk")
        );
    }

    #[test]
    fn returns_none_for_short_or_noise_only_messages() {
        assert_eq!(detect("OK"), None);
        assert_eq!(detect("123456"), None);
        assert_eq!(detect("https://example.com/verify?code=987654"), None);
        assert_eq!(detect("alice@example.com"), None);
    }

    #[test]
    fn normalizes_and_compares_regional_tags() {
        assert!(same_language("zh", "zh-Hans"));
        assert!(same_language("zh-CN", "zh-Hant"));
        assert!(same_language("en", "en-US"));
        assert!(same_language("pt-BR", "pt-PT"));
        assert!(!same_language("en", "zh-Hans"));
        assert!(!same_language("ja", "zh-Hans"));
    }
}
