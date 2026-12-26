//! The streets of modern towns, each recorded where its language is spoken (Tony, 2026-12-21):
//! which recording a town plays is its language group's
//! ([`timefly_core::settlement::languages`]). None has motor traffic or car horns.
use timefly_core::settlement::languages::LanguageGroup;

/// A recording of a car-free street or market, by where it was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Street {
    /// Outside the State Library in Melbourne.
    Melbourne,
    /// A shopping street in Hawaii.
    Hawaii,
    /// Alexanderplatz in Berlin.
    Berlin,
    /// A market in Apan, Mexico.
    Apan,
    /// A pedestrian street in Tours.
    Tours,
    /// Floriańska Street in Kraków.
    Krakow,
    /// The medina of Tunis.
    Tunis,
    /// Talk round a fire in the Ethiopian countryside.
    Ethiopia,
    /// A village market in Diafarabé, Mali.
    Diafarabe,
    /// An auction in Swahili at the fish market of Zanzibar.
    Zanzibar,
    /// İstiklal Avenue in Istanbul.
    Istanbul,
    /// A market in Mumbai.
    Mumbai,
    /// Food sellers in Kerala.
    Kerala,
    /// A pedestrian shopping street in Liuzhou.
    Liuzhou,
    /// An alley of shops in Japan.
    Japan,
    /// Namdaemun Market in Seoul.
    Seoul,
    /// A market in Bangkok.
    Bangkok,
    /// Bến Thành Market in Ho Chi Minh City.
    Saigon,
    /// A farmers' market in Bali.
    Bali,
}

impl Street {
    /// Its file under `assets/sounds/`.
    pub fn file(self) -> &'static str {
        match self {
            Street::Melbourne => "ambient/street_melbourne.ogg",
            Street::Hawaii => "ambient/street_hawaii.ogg",
            Street::Berlin => "ambient/street_berlin.ogg",
            Street::Apan => "ambient/street_apan.ogg",
            Street::Tours => "ambient/street_tours.ogg",
            Street::Krakow => "ambient/street_krakow.ogg",
            Street::Tunis => "ambient/street_tunis.ogg",
            Street::Ethiopia => "ambient/street_ethiopia.ogg",
            Street::Diafarabe => "ambient/street_diafarabe.ogg",
            Street::Zanzibar => "ambient/street_zanzibar.ogg",
            Street::Istanbul => "ambient/street_istanbul.ogg",
            Street::Mumbai => "ambient/street_mumbai.ogg",
            Street::Kerala => "ambient/street_kerala.ogg",
            Street::Liuzhou => "ambient/street_liuzhou.ogg",
            Street::Japan => "ambient/street_japan.ogg",
            Street::Seoul => "ambient/street_seoul.ogg",
            Street::Bangkok => "ambient/street_bangkok.ogg",
            Street::Saigon => "ambient/street_saigon.ogg",
            Street::Bali => "ambient/street_bali.ogg",
        }
    }

    /// The street heard where `group` is spoken. A group without a recording of its own borrows
    /// its nearest neighbour's: no free, car-free one was found of Persian, Burmese, Hausa or any
    /// Nilo-Saharan language.
    pub fn of(group: LanguageGroup) -> Street {
        use LanguageGroup::*;
        match group {
            AustralianEnglish => Street::Melbourne,
            English => Street::Hawaii,
            Germanic => Street::Berlin,
            Spanish => Street::Apan,
            Romance => Street::Tours,
            BaltoSlavic => Street::Krakow,
            Semitic => Street::Tunis,
            Ethiopian => Street::Ethiopia,
            NigerCongo | Chadic | NiloSaharan => Street::Diafarabe,
            Bantu => Street::Zanzibar,
            Turkic | Iranian => Street::Istanbul,
            IndoAryan => Street::Mumbai,
            Dravidian => Street::Kerala,
            Chinese => Street::Liuzhou,
            Japanese => Street::Japan,
            Korean => Street::Seoul,
            Tai | Burmese => Street::Bangkok,
            Austroasiatic => Street::Saigon,
            Austronesian => Street::Bali,
        }
    }
}

#[cfg(test)]
impl Street {
    pub(super) const ALL: [Street; 19] = [
        Street::Melbourne,
        Street::Hawaii,
        Street::Berlin,
        Street::Apan,
        Street::Tours,
        Street::Krakow,
        Street::Tunis,
        Street::Ethiopia,
        Street::Diafarabe,
        Street::Zanzibar,
        Street::Istanbul,
        Street::Mumbai,
        Street::Kerala,
        Street::Liuzhou,
        Street::Japan,
        Street::Seoul,
        Street::Bangkok,
        Street::Saigon,
        Street::Bali,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_language_group_hears_its_own_street_or_its_nearest_neighbours() {
        use LanguageGroup::*;
        let heard = [
            (AustralianEnglish, Street::Melbourne),
            (English, Street::Hawaii),
            (Germanic, Street::Berlin),
            (Spanish, Street::Apan),
            (Romance, Street::Tours),
            (BaltoSlavic, Street::Krakow),
            (Semitic, Street::Tunis),
            (Ethiopian, Street::Ethiopia),
            (NigerCongo, Street::Diafarabe),
            (Bantu, Street::Zanzibar),
            (Turkic, Street::Istanbul),
            (IndoAryan, Street::Mumbai),
            (Dravidian, Street::Kerala),
            (Chinese, Street::Liuzhou),
            (Japanese, Street::Japan),
            (Korean, Street::Seoul),
            (Tai, Street::Bangkok),
            (Austroasiatic, Street::Saigon),
            (Austronesian, Street::Bali),
            // No recording of their own.
            (Chadic, Street::Diafarabe),
            (NiloSaharan, Street::Diafarabe),
            (Iranian, Street::Istanbul),
            (Burmese, Street::Bangkok),
        ];
        for (group, street) in heard {
            assert_eq!(Street::of(group), street, "{group:?}");
        }
        let played: BTreeSet<_> = heard.iter().map(|&(group, _)| Street::of(group)).collect();
        assert_eq!(
            played,
            BTreeSet::from(Street::ALL),
            "a recording no town plays"
        );
    }
}
