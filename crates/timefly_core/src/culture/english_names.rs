//! English names for survey places that record only a name in another script.
//!
//! Some OpenHistoricalMap cities and towns carry no `name:en`, so the English map
//! would fall back to their local name (成都市, Казань, دبي). The table gives each
//! such name its English form: the usual English name where there is one, else a
//! standard romanization (pinyin, Hepburn, Revised Romanization, BGN/PCGN and the
//! national systems of Ukraine, Serbia and Kazakhstan).

use std::{collections::HashMap, sync::LazyLock};

static ENGLISH: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/english-names.json"
    ))
    .expect("the shipped English place-name table")
});

/// The English form of a survey's local name, where the table has one.
pub(super) fn english(local: &str) -> Option<&'static str> {
    ENGLISH.get(local).copied()
}

/// Whether every letter in `s` is a Latin letter, as on an English map.
#[cfg(test)]
pub(super) fn latin_letters(s: &str) -> bool {
    s.chars().filter(|c| c.is_alphabetic()).all(latin_letter)
}

#[cfg(test)]
fn latin_letter(c: char) -> bool {
    matches!(c,
        'A'..='Z' | 'a'..='z'
        | '\u{00C0}'..='\u{024F}' // Latin-1 Supplement letters and Latin Extended-A/B
        | 'ª' | 'º' // ordinal indicators (4ª Linha)
        | '\u{0250}'..='\u{02FF}' // IPA and modifier letters (ʻŌuli, Chʼol, c̓əsnaʔəm)
        | '\u{2160}'..='\u{2188}' // Roman numerals (Radovesnice Ⅱ)
        | '\u{1E00}'..='\u{1EFF}' // Latin Extended Additional (Vietnamese)
    ) && !matches!(c, '\u{00D7}' | '\u{00F7}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_entry_is_english_in_latin_letters() {
        assert!(ENGLISH.len() > 500);
        for (local, english) in ENGLISH.iter() {
            assert!(!latin_letters(local), "{local} needs no entry");
            assert!(
                !english.is_empty() && latin_letters(english),
                "{local} → {english}"
            );
        }
        assert_eq!(english("成都市"), Some("Chengdu"));
        assert_eq!(english("دبي"), Some("Dubai"));
        assert_eq!(english("Chengdu"), None);
    }

    #[test]
    fn latin_letters_tell_scripts_apart() {
        for s in [
            "São Paulo",
            "Thăng Long",
            "Istočno Sarajevo",
            "Şebinkarahisar",
            "Emba-5",
        ] {
            assert!(latin_letters(s), "{s}");
        }
        for s in ["成都", "Казань", "دبي", "Κέρκυρα", "서울", "Кaunas"] {
            assert!(!latin_letters(s), "{s}");
        }
    }
}
