//! How each country's street and highway signs look, and in which voice they speak.
//!
//! The colours follow each country's usual sign today; most cities keep some older or their own.
//! Those of the US follow its history: the white on green of the national standard spread from the
//! mid-1960s, over the dark blue enamel of the older cities.

use timefly_core::deep_time::YearCe;
use timefly_core::geo::GeoDir;
use timefly_core::settlement::city::sign_language::{SignLanguage, SignPlace, sign_place};

use super::StreetVoice;

/// What a street name stands on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Mount {
    /// Blades on a post at the corner.
    Post,
    /// Plates on the walls of the corner's houses, on a post where none stands near.
    Wall,
    /// Plates on the walls, on a low board where none stands near.
    WallOrBoard,
    /// Boards on two short legs.
    Board,
}

/// A street sign's colours.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum StreetPaint {
    /// White on green.
    Green,
    /// White on blue.
    Blue,
    /// White on dark blue enamel.
    Navy,
    /// White on blue in a green frame (Paris).
    Paris,
    /// Black on white.
    White,
    /// Black cut into pale marble (Rome).
    Marble,
    /// Blue on white tiles (Lisbon).
    Azulejo,
    /// White on black.
    Black,
    /// White on red (Prague).
    Red,
}

impl StreetPaint {
    pub const ALL: [Self; 9] = [
        Self::Green,
        Self::Blue,
        Self::Navy,
        Self::Paris,
        Self::White,
        Self::Marble,
        Self::Azulejo,
        Self::Black,
        Self::Red,
    ];

    /// The colours of the ground, the letters and the frame.
    pub fn colours(self) -> [[u8; 3]; 3] {
        const WHITE: [u8; 3] = [240, 240, 236];
        const INK: [u8; 3] = [24, 24, 26];
        match self {
            Self::Green => [[0, 98, 62], WHITE, WHITE],
            Self::Blue => [[22, 74, 152], WHITE, WHITE],
            Self::Navy => [[20, 34, 84], WHITE, WHITE],
            Self::Paris => [[24, 62, 134], WHITE, [22, 92, 62]],
            Self::White => [WHITE, INK, INK],
            Self::Marble => [[226, 222, 212], [48, 44, 42], [168, 162, 150]],
            Self::Azulejo => [WHITE, [28, 62, 142], [28, 62, 142]],
            Self::Black => [INK, WHITE, WHITE],
            Self::Red => [[176, 30, 38], WHITE, WHITE],
        }
    }
}

/// A highway sign's colours: white on the ground colour of the country's motorway signs.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum HighwayPaint {
    Green,
    Blue,
}

impl HighwayPaint {
    pub const ALL: [Self; 2] = [Self::Green, Self::Blue];

    /// The colours of the ground, the letters and the frame.
    pub fn colours(self) -> [[u8; 3]; 3] {
        const WHITE: [u8; 3] = [240, 240, 236];
        match self {
            Self::Green => [[0, 104, 68], WHITE, WHITE],
            Self::Blue => [[16, 78, 160], WHITE, WHITE],
        }
    }
}

/// A place's street signs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StreetSigns {
    pub voice: StreetVoice,
    pub mount: Mount,
    /// The paint of the streets that run north and south, and of those that run east and west.
    pub paint: [StreetPaint; 2],
}

/// A place's highway signs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HighwaySigns {
    pub voice: StreetVoice,
    pub paint: HighwayPaint,
}

/// The countries whose own language no shop sign speaks, from the year their streets did.
const OWN_VOICES: &[(&str, f64, StreetVoice)] = &[
    ("Sweden", 0.0, StreetVoice::Swedish),
    ("Denmark", 0.0, StreetVoice::Danish),
    ("Norway", 0.0, StreetVoice::Norwegian),
    ("Finland", 0.0, StreetVoice::Finnish),
    ("Hungary", 1861.0, StreetVoice::Hungarian),
    ("Czech Republic", 1861.0, StreetVoice::Czech),
    ("Slovakia", 1919.0, StreetVoice::Slovak),
    ("Croatia", 1861.0, StreetVoice::Croatian),
    ("Bosnia and Herzegovina", 1878.0, StreetVoice::Croatian),
    ("Serbia", 0.0, StreetVoice::Croatian),
    ("Bulgaria", 1878.0, StreetVoice::Bulgarian),
    ("Romania", 0.0, StreetVoice::Romanian),
    ("Republic of Moldova", 1989.0, StreetVoice::Romanian),
    ("Ukraine", 1917.0, StreetVoice::Ukrainian),
];
/// The language of the Habsburg cities' streets before their own.
const HABSBURG: [&str; 4] = ["Hungary", "Czech Republic", "Slovakia", "Croatia"];

const NORTH_AMERICA: [&str; 2] = ["United States of America", "Canada"];
const BRITISH_ISLES: [&str; 4] = ["United Kingdom", "Britain", "Wales", "Ireland"];
const ANTIPODES: [&str; 2] = ["Australia", "New Zealand"];

/// How the streets of `place` speak: in the country's own language, else in its shop signs', with
/// the country's accent.
fn voice(place: &SignPlace, year: YearCe) -> StreetVoice {
    own_voice(place.country, year)
        .or_else(|| accent(place.lang, place.country))
        .unwrap_or_else(|| plain_voice(place.lang))
}

fn own_voice(country: &str, year: YearCe) -> Option<StreetVoice> {
    let &(_, from, own) = OWN_VOICES.iter().find(|&&(name, ..)| name == country)?;
    if year >= YearCe(from) {
        Some(own)
    } else {
        HABSBURG.contains(&country).then_some(StreetVoice::German)
    }
}

/// The voice of a language in the countries that speak it their own way.
fn accent(lang: SignLanguage, country: &str) -> Option<StreetVoice> {
    match lang {
        SignLanguage::English if NORTH_AMERICA.contains(&country) => {
            Some(StreetVoice::AmericanEnglish)
        }
        SignLanguage::English if BRITISH_ISLES.contains(&country) => {
            Some(StreetVoice::BritishEnglish)
        }
        SignLanguage::English if ANTIPODES.contains(&country) => {
            Some(StreetVoice::AntipodeanEnglish)
        }
        SignLanguage::Spanish if country == "Spain" => Some(StreetVoice::EuropeanSpanish),
        SignLanguage::French if country == "Canada" => Some(StreetVoice::QuebecFrench),
        SignLanguage::Portuguese if country == "Brazil" => Some(StreetVoice::BrazilianPortuguese),
        _ => None,
    }
}

/// The voice of a language everywhere else. Latin and Sanskrit speak as the languages of the
/// same streets today.
fn plain_voice(lang: SignLanguage) -> StreetVoice {
    use StreetVoice as V;
    match lang {
        SignLanguage::English => V::WorldEnglish,
        SignLanguage::Spanish => V::AmericanSpanish,
        SignLanguage::French => V::EuropeanFrench,
        SignLanguage::Portuguese => V::EuropeanPortuguese,
        SignLanguage::German => V::German,
        SignLanguage::Italian | SignLanguage::Latin => V::Italian,
        SignLanguage::Dutch => V::Dutch,
        SignLanguage::Polish => V::Polish,
        SignLanguage::Turkish => V::Turkish,
        SignLanguage::Indonesian => V::Indonesian,
        SignLanguage::Vietnamese => V::Vietnamese,
        SignLanguage::Swahili => V::Swahili,
        SignLanguage::Russian => V::Russian,
        SignLanguage::Greek => V::Greek,
        SignLanguage::Arabic => V::Arabic,
        SignLanguage::Persian => V::Persian,
        SignLanguage::Hindi | SignLanguage::Sanskrit => V::Hindi,
        SignLanguage::Bengali => V::Bengali,
        SignLanguage::ChineseSimplified => V::ChineseSimplified,
        SignLanguage::ChineseTraditional => V::ChineseTraditional,
        SignLanguage::Japanese => V::Japanese,
        SignLanguage::Korean => V::Korean,
        SignLanguage::Thai => V::Thai,
    }
}

/// The countries whose street signs differ from the usual white on blue on the walls.
const LOOKS: &[(&str, Mount, StreetPaint)] = &[
    // On the walls of the corner houses.
    ("France", Mount::Wall, StreetPaint::Paris),
    ("Italy", Mount::Wall, StreetPaint::Marble),
    ("Portugal", Mount::Wall, StreetPaint::Azulejo),
    ("Czech Republic", Mount::Wall, StreetPaint::Red),
    ("Hungary", Mount::Wall, StreetPaint::White),
    ("United Kingdom", Mount::WallOrBoard, StreetPaint::White),
    ("Britain", Mount::WallOrBoard, StreetPaint::White),
    ("Wales", Mount::WallOrBoard, StreetPaint::White),
    ("Ireland", Mount::WallOrBoard, StreetPaint::Blue),
    // On posts and boards.
    ("Australia", Mount::Post, StreetPaint::White),
    ("New Zealand", Mount::Post, StreetPaint::Blue),
    ("South Africa", Mount::Board, StreetPaint::White),
    ("Germany", Mount::Post, StreetPaint::Blue),
    ("Poland", Mount::Post, StreetPaint::Blue),
    ("Argentina", Mount::Post, StreetPaint::Black),
    ("Brazil", Mount::Post, StreetPaint::Blue),
    ("Israel", Mount::Post, StreetPaint::Blue),
    ("Saudi Arabia", Mount::Post, StreetPaint::Blue),
    ("Kuwait", Mount::Post, StreetPaint::Blue),
    ("Oman", Mount::Post, StreetPaint::Blue),
    ("Japan", Mount::Post, StreetPaint::Blue),
    ("Republic of Korea", Mount::Post, StreetPaint::Blue),
    (
        "Dem. People's Republic of Korea",
        Mount::Post,
        StreetPaint::Blue,
    ),
    ("Thailand", Mount::Post, StreetPaint::Blue),
    (
        "Lao People's Democratic Republic",
        Mount::Post,
        StreetPaint::Blue,
    ),
    ("Vietnam", Mount::Post, StreetPaint::Blue),
    ("Taiwan", Mount::Post, StreetPaint::Green),
    ("Singapore", Mount::Post, StreetPaint::Green),
    ("Malaysia", Mount::Post, StreetPaint::Green),
    ("Brunei", Mount::Post, StreetPaint::Green),
    ("Indonesia", Mount::Post, StreetPaint::Green),
    ("Philippines", Mount::Post, StreetPaint::Green),
    ("Myanmar", Mount::Post, StreetPaint::Green),
    ("India", Mount::Board, StreetPaint::Green),
    ("Pakistan", Mount::Board, StreetPaint::Green),
    ("Bangladesh", Mount::Board, StreetPaint::Green),
    ("Nepal", Mount::Board, StreetPaint::Green),
    ("Sri Lanka", Mount::Board, StreetPaint::Green),
    ("Nigeria", Mount::Post, StreetPaint::Green),
    ("Ghana", Mount::Post, StreetPaint::Green),
    ("Kenya", Mount::Post, StreetPaint::Green),
    ("Uganda", Mount::Post, StreetPaint::Green),
    ("Tanzania", Mount::Post, StreetPaint::Green),
    ("Ethiopia", Mount::Post, StreetPaint::Green),
    ("Zambia", Mount::Post, StreetPaint::Green),
    ("Zimbabwe", Mount::Post, StreetPaint::Green),
    ("Sierra Leone", Mount::Post, StreetPaint::Green),
];
/// When white on green took over in North America, and when China set its two colours.
const GREEN_FROM_CE: YearCe = YearCe(1966.0);
const CHINA_COLOURS_FROM_CE: YearCe = YearCe(1999.0);

fn street_look(place: &SignPlace, year: YearCe) -> (Mount, [StreetPaint; 2]) {
    let both = |mount, paint| (mount, [paint; 2]);
    match place.country {
        "Canada" if place.lang == SignLanguage::French => both(Mount::Post, StreetPaint::White),
        country if NORTH_AMERICA.contains(&country) => both(
            Mount::Post,
            if year >= GREEN_FROM_CE {
                StreetPaint::Green
            } else {
                StreetPaint::Navy
            },
        ),
        // Hong Kong's and Macau's; the mainland's differ by the street's direction.
        "China" if year >= YearCe(1956.0) && place.lang == SignLanguage::ChineseTraditional => {
            both(Mount::Board, StreetPaint::White)
        }
        "China" if year >= CHINA_COLOURS_FROM_CE => {
            (Mount::Post, [StreetPaint::Green, StreetPaint::Blue])
        }
        "China" => both(Mount::Wall, StreetPaint::Blue),
        country => LOOKS.iter().find(|&&(name, ..)| name == country).map_or(
            both(Mount::Wall, StreetPaint::Blue),
            |&(_, mount, paint)| both(mount, paint),
        ),
    }
}

/// The countries whose motorway signs are blue; the others' are green.
const BLUE_MOTORWAYS: &[&str] = &[
    "United Kingdom",
    "Britain",
    "Wales",
    "Ireland",
    "France",
    "Germany",
    "Austria",
    "Belgium",
    "Netherlands",
    "Spain",
    "Portugal",
    "Poland",
    "Hungary",
    "Latvia",
    "Israel",
    "Palestine",
    "Morocco",
    "Algeria",
    "Algiers",
    "Tunisia",
    "South Africa",
    "Saudi Arabia",
    "Kuwait",
    "Oman",
    "Egypt",
    "Jordan",
    "Iraq",
    "Lebanon",
    "Syria",
    "Indonesia",
    "Kazakhstan",
];

/// The language the people at `geo` read in `year`, as their region speaks it; none where
/// [`sign_place`] finds no one who writes it.
pub fn spoken(geo: GeoDir, year: YearCe) -> Option<StreetVoice> {
    Some(voice(&sign_place(geo, year)?, year))
}

/// The street signs of the place at `geo` in `year`; none where [`sign_place`] finds no one to
/// write them.
pub fn street_signs(geo: GeoDir, year: YearCe) -> Option<StreetSigns> {
    let place = sign_place(geo, year)?;
    let (mount, paint) = street_look(&place, year);
    Some(StreetSigns {
        voice: voice(&place, year),
        mount,
        paint,
    })
}

/// The highway signs of the place at `geo` at the present day.
pub fn highway_signs(geo: GeoDir) -> Option<HighwaySigns> {
    let year = YearCe::from(timefly_core::deep_time::CalendarYear::PRESENT);
    let place = sign_place(geo, year)?;
    Some(HighwaySigns {
        voice: voice(&place, year),
        paint: if BLUE_MOTORWAYS.contains(&place.country) {
            HighwayPaint::Blue
        } else {
            HighwayPaint::Green
        },
    })
}

/// Whether most of the awnings over tall buildings' doors are of canvas, as in the cities of
/// North America, rather than of metal and glass.
pub fn has_canvas_canopies(geo: GeoDir, year: YearCe) -> bool {
    sign_place(geo, year).is_some_and(|place| NORTH_AMERICA.contains(&place.country))
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;

    fn at(lat: f64, lon: f64, year: f64) -> StreetSigns {
        street_signs(latlon_to_geo(lat, lon), YearCe(year)).expect("signs")
    }

    #[test]
    fn every_language_has_its_own_voice_or_its_daughters() {
        for lang in SignLanguage::ALL {
            let heard = match lang {
                SignLanguage::Latin => SignLanguage::Italian,
                SignLanguage::Sanskrit => SignLanguage::Hindi,
                _ => lang,
            };
            let voice = format!("{:?}", plain_voice(lang));
            assert!(
                voice.ends_with(&format!("{heard:?}")),
                "{lang:?} speaks {voice}"
            );
        }
    }

    #[test]
    fn signs_speak_as_their_readers_do() {
        use StreetVoice::*;
        for (city, lat, lon, want) in [
            ("New York", 40.71, -74.01, AmericanEnglish),
            ("Montreal", 45.50, -73.57, QuebecFrench),
            ("London", 51.51, -0.13, BritishEnglish),
            ("Sydney", -33.87, 151.21, AntipodeanEnglish),
            ("Lagos", 6.45, 3.39, WorldEnglish),
            ("Madrid", 40.42, -3.70, EuropeanSpanish),
            ("Mexico City", 19.43, -99.13, AmericanSpanish),
            ("Paris", 48.86, 2.35, EuropeanFrench),
            ("Lisbon", 38.72, -9.14, EuropeanPortuguese),
            ("Sao Paulo", -23.55, -46.63, BrazilianPortuguese),
            ("Stockholm", 59.33, 18.07, Swedish),
            ("Prague", 50.08, 14.43, Czech),
            ("Budapest", 47.50, 19.05, Hungarian),
            ("Kyiv", 50.45, 30.52, Ukrainian),
            ("Lviv", 49.84, 24.03, Ukrainian),
            ("Moscow", 55.75, 37.62, Russian),
            ("Cairo", 30.04, 31.24, Arabic),
            ("Tokyo", 35.68, 139.76, Japanese),
            ("Beijing", 39.90, 116.41, ChineseSimplified),
        ] {
            assert_eq!(at(lat, lon, 2026.0).voice, want, "{city}");
        }
        assert_eq!(at(50.08, 14.43, 1857.0).voice, German, "Prague in 1857");
    }

    #[test]
    fn colours_follow_the_country_and_the_year() {
        let new_york = |year| at(40.71, -74.01, year).paint[0];
        assert_eq!(new_york(1929.0), StreetPaint::Navy);
        assert_eq!(new_york(1991.0), StreetPaint::Green);
        assert_eq!(at(48.86, 2.35, 2026.0).paint[0], StreetPaint::Paris);
        assert_eq!(at(48.86, 2.35, 2026.0).mount, Mount::Wall);
        let beijing = at(39.90, 116.41, 2026.0).paint;
        assert_ne!(beijing[0], beijing[1]);
        let hong_kong = at(22.29, 114.16, 2026.0);
        assert_eq!(
            (hong_kong.mount, hong_kong.paint[0]),
            (Mount::Board, StreetPaint::White)
        );
        let highway = |lat, lon| highway_signs(latlon_to_geo(lat, lon)).expect("signs").paint;
        assert_eq!(highway(40.71, -74.01), HighwayPaint::Green);
        assert_eq!(highway(48.86, 2.35), HighwayPaint::Blue);
    }

    #[test]
    fn every_named_country_is_one_of_the_cities() {
        let known: std::collections::BTreeSet<&str> =
            timefly_core::settlement::recorded::shipped_cities()
                .iter()
                .map(|c| c.country.as_str())
                .collect();
        let looks = LOOKS.iter().map(|&(name, ..)| name);
        let own = OWN_VOICES.iter().map(|&(name, ..)| name);
        for name in looks.chain(own).chain(BLUE_MOTORWAYS.iter().copied()) {
            assert!(known.contains(name), "no city lies in {name:?}");
        }
    }
}
