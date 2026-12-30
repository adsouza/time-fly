//! The titles on each region's shelf ([`Shelf`]): spoofs of its own classics, by its own authors,
//! not translations of the English ones.

mod east_asia;
mod english;
mod europe;
mod germanic;
mod romance;
mod slavic;
mod west_asia_africa;

use super::Shelf;
use crate::settlement::city::street_signs::StreetVoice;

/// Every shelf, in the voices' order.
const SHELVES: [(StreetVoice, &Shelf); 40] = [
    (StreetVoice::AmericanEnglish, &english::AMERICAN),
    (StreetVoice::BritishEnglish, &english::BRITISH),
    (StreetVoice::AntipodeanEnglish, &english::ANTIPODEAN),
    (StreetVoice::WorldEnglish, &english::WORLD),
    (StreetVoice::EuropeanSpanish, &romance::SPAIN),
    (StreetVoice::AmericanSpanish, &romance::LATIN_AMERICA),
    (StreetVoice::EuropeanFrench, &romance::FRANCE),
    (StreetVoice::QuebecFrench, &romance::QUEBEC),
    (StreetVoice::EuropeanPortuguese, &romance::PORTUGAL),
    (StreetVoice::BrazilianPortuguese, &romance::BRAZIL),
    (StreetVoice::Italian, &romance::ITALIAN),
    (StreetVoice::Romanian, &romance::ROMANIAN),
    (StreetVoice::German, &germanic::GERMAN),
    (StreetVoice::Dutch, &germanic::DUTCH),
    (StreetVoice::Swedish, &germanic::SWEDISH),
    (StreetVoice::Danish, &germanic::DANISH),
    (StreetVoice::Norwegian, &germanic::NORWEGIAN),
    (StreetVoice::Polish, &slavic::POLISH),
    (StreetVoice::Czech, &slavic::CZECH),
    (StreetVoice::Slovak, &slavic::SLOVAK),
    (StreetVoice::Croatian, &slavic::CROATIAN),
    (StreetVoice::Bulgarian, &slavic::BULGARIAN),
    (StreetVoice::Ukrainian, &slavic::UKRAINIAN),
    (StreetVoice::Russian, &slavic::RUSSIAN),
    (StreetVoice::Finnish, &europe::FINNISH),
    (StreetVoice::Hungarian, &europe::HUNGARIAN),
    (StreetVoice::Greek, &europe::GREEK),
    (StreetVoice::Turkish, &europe::TURKISH),
    (StreetVoice::Arabic, &west_asia_africa::ARABIC),
    (StreetVoice::Persian, &west_asia_africa::PERSIAN),
    (StreetVoice::Hindi, &west_asia_africa::HINDI),
    (StreetVoice::Bengali, &west_asia_africa::BENGALI),
    (StreetVoice::Swahili, &west_asia_africa::SWAHILI),
    (
        StreetVoice::ChineseSimplified,
        &east_asia::CHINESE_SIMPLIFIED,
    ),
    (
        StreetVoice::ChineseTraditional,
        &east_asia::CHINESE_TRADITIONAL,
    ),
    (StreetVoice::Japanese, &east_asia::JAPANESE),
    (StreetVoice::Korean, &east_asia::KOREAN),
    (StreetVoice::Thai, &east_asia::THAI),
    (StreetVoice::Vietnamese, &east_asia::VIETNAMESE),
    (StreetVoice::Indonesian, &east_asia::INDONESIAN),
];

/// The books of those who speak with `voice`.
pub(super) fn of(voice: StreetVoice) -> &'static Shelf {
    SHELVES[voice as usize].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_the_voices_order() {
        assert!(StreetVoice::all().eq(SHELVES.iter().map(|(voice, _)| *voice)));
    }
}
