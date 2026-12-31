//! What the signs say, by the language and region of their readers ([`StreetVoice`]): each
//! voice's jokes are its own, not translations of the English ones.

mod east_asia;
mod english;
mod europe;
mod germanic;
mod romance;
mod slavic;
mod west_asia_africa;

use super::{AFTER_EXIT, ANY_ROAD, MANY_LANES, MESSAGES, PAIRS, TWO_LANES, YONDERS};
use timefly_core::settlement::city::sign_language::SignLanguage;

/// One voice's names and messages.
pub(super) struct Voice {
    /// The names of streets that cross: one direction's, then the other's.
    pub pairs: [(&'static str, &'static str); PAIRS],
    /// Fingerposts' directions.
    pub yonder: [&'static str; YONDERS],
    /// Highway messages: [`AFTER_EXIT`], [`TWO_LANES`], [`MANY_LANES`], then [`ANY_ROAD`].
    /// Scripts that would break in the middle of a word say where their second line starts.
    pub highway: [&'static str; MESSAGES],
}

const _: () = assert!(
    AFTER_EXIT.end == TWO_LANES.start
        && TWO_LANES.end == MANY_LANES.start
        && MANY_LANES.end == ANY_ROAD.start
        && ANY_ROAD.end == MESSAGES
);

/// A language of the signs, as one region speaks it.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum StreetVoice {
    AmericanEnglish,
    BritishEnglish,
    AntipodeanEnglish,
    WorldEnglish,
    EuropeanSpanish,
    AmericanSpanish,
    EuropeanFrench,
    QuebecFrench,
    EuropeanPortuguese,
    BrazilianPortuguese,
    Italian,
    Romanian,
    German,
    Dutch,
    Swedish,
    Danish,
    Norwegian,
    Polish,
    Czech,
    Slovak,
    Croatian,
    Bulgarian,
    Ukrainian,
    Russian,
    Finnish,
    Hungarian,
    Greek,
    Turkish,
    Arabic,
    Persian,
    Hindi,
    Bengali,
    Swahili,
    ChineseSimplified,
    ChineseTraditional,
    Japanese,
    Korean,
    Thai,
    Vietnamese,
    Indonesian,
}

/// Every voice, its words, and the language whose fonts and writing direction it shares.
const VOICES: [(StreetVoice, &Voice, SignLanguage); 40] = [
    (
        StreetVoice::AmericanEnglish,
        &english::AMERICAN,
        SignLanguage::English,
    ),
    (
        StreetVoice::BritishEnglish,
        &english::BRITISH,
        SignLanguage::English,
    ),
    (
        StreetVoice::AntipodeanEnglish,
        &english::ANTIPODEAN,
        SignLanguage::English,
    ),
    (
        StreetVoice::WorldEnglish,
        &english::WORLD,
        SignLanguage::English,
    ),
    (
        StreetVoice::EuropeanSpanish,
        &romance::SPAIN,
        SignLanguage::Spanish,
    ),
    (
        StreetVoice::AmericanSpanish,
        &romance::LATIN_AMERICA,
        SignLanguage::Spanish,
    ),
    (
        StreetVoice::EuropeanFrench,
        &romance::FRANCE,
        SignLanguage::French,
    ),
    (
        StreetVoice::QuebecFrench,
        &romance::QUEBEC,
        SignLanguage::French,
    ),
    (
        StreetVoice::EuropeanPortuguese,
        &romance::PORTUGAL,
        SignLanguage::Portuguese,
    ),
    (
        StreetVoice::BrazilianPortuguese,
        &romance::BRAZIL,
        SignLanguage::Portuguese,
    ),
    (
        StreetVoice::Italian,
        &romance::ITALIAN,
        SignLanguage::Italian,
    ),
    (
        StreetVoice::Romanian,
        &romance::ROMANIAN,
        SignLanguage::English,
    ),
    (StreetVoice::German, &germanic::GERMAN, SignLanguage::German),
    (StreetVoice::Dutch, &germanic::DUTCH, SignLanguage::Dutch),
    (
        StreetVoice::Swedish,
        &germanic::SWEDISH,
        SignLanguage::English,
    ),
    (
        StreetVoice::Danish,
        &germanic::DANISH,
        SignLanguage::English,
    ),
    (
        StreetVoice::Norwegian,
        &germanic::NORWEGIAN,
        SignLanguage::English,
    ),
    (StreetVoice::Polish, &slavic::POLISH, SignLanguage::Polish),
    (StreetVoice::Czech, &slavic::CZECH, SignLanguage::Polish),
    (StreetVoice::Slovak, &slavic::SLOVAK, SignLanguage::Polish),
    (
        StreetVoice::Croatian,
        &slavic::CROATIAN,
        SignLanguage::Polish,
    ),
    (
        StreetVoice::Bulgarian,
        &slavic::BULGARIAN,
        SignLanguage::Russian,
    ),
    (
        StreetVoice::Ukrainian,
        &slavic::UKRAINIAN,
        SignLanguage::Russian,
    ),
    (
        StreetVoice::Russian,
        &slavic::RUSSIAN,
        SignLanguage::Russian,
    ),
    (
        StreetVoice::Finnish,
        &europe::FINNISH,
        SignLanguage::English,
    ),
    (
        StreetVoice::Hungarian,
        &europe::HUNGARIAN,
        SignLanguage::Polish,
    ),
    (StreetVoice::Greek, &europe::GREEK, SignLanguage::Greek),
    (
        StreetVoice::Turkish,
        &europe::TURKISH,
        SignLanguage::Turkish,
    ),
    (
        StreetVoice::Arabic,
        &west_asia_africa::ARABIC,
        SignLanguage::Arabic,
    ),
    (
        StreetVoice::Persian,
        &west_asia_africa::PERSIAN,
        SignLanguage::Persian,
    ),
    (
        StreetVoice::Hindi,
        &west_asia_africa::HINDI,
        SignLanguage::Hindi,
    ),
    (
        StreetVoice::Bengali,
        &west_asia_africa::BENGALI,
        SignLanguage::Bengali,
    ),
    (
        StreetVoice::Swahili,
        &west_asia_africa::SWAHILI,
        SignLanguage::Swahili,
    ),
    (
        StreetVoice::ChineseSimplified,
        &east_asia::CHINESE_SIMPLIFIED,
        SignLanguage::ChineseSimplified,
    ),
    (
        StreetVoice::ChineseTraditional,
        &east_asia::CHINESE_TRADITIONAL,
        SignLanguage::ChineseTraditional,
    ),
    (
        StreetVoice::Japanese,
        &east_asia::JAPANESE,
        SignLanguage::Japanese,
    ),
    (
        StreetVoice::Korean,
        &east_asia::KOREAN,
        SignLanguage::Korean,
    ),
    (StreetVoice::Thai, &east_asia::THAI, SignLanguage::Thai),
    (
        StreetVoice::Vietnamese,
        &east_asia::VIETNAMESE,
        SignLanguage::Vietnamese,
    ),
    (
        StreetVoice::Indonesian,
        &east_asia::INDONESIAN,
        SignLanguage::Indonesian,
    ),
];

impl StreetVoice {
    pub fn all() -> impl Iterator<Item = Self> {
        VOICES.iter().map(|&(voice, ..)| voice)
    }

    pub(super) fn words(self) -> &'static Voice {
        VOICES[self as usize].1
    }

    /// The language whose fonts and writing direction the voice's signs use.
    pub fn script(self) -> SignLanguage {
        VOICES[self as usize].2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_the_voices_order() {
        for (i, (voice, ..)) in VOICES.iter().enumerate() {
            assert_eq!(*voice as usize, i, "{voice:?}");
        }
    }
}
