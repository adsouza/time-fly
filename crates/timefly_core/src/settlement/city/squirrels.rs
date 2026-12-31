//! The squirrels of the cities' trees (Tony, 2026-12-28: "squirrels that leap from tree to tree in
//! cities"): which kind lives in a place's cities, and since when.
//!
//! From sources:
//!
//! - **Grey squirrels were put in American cities on purpose**: in Philadelphia's Franklin Square
//!   in 1847, in Boston and New Haven in the 1850s, and in New York, Washington, Chicago and the
//!   rest from the 1870s (Benson, *Journal of American History*, 2013; ScienceDaily, 2013-12-06).
//! - Vancouver's were let go in Stanley Park shortly before 1914 (UBC, E-Fauna BC), and the fox
//!   squirrels of Los Angeles at Sawtelle in 1904 (PBS SoCal).
//! - Britain's greys came in 1876 and had spread over the island by the middle 1900s; Italy's, at
//!   Turin, in 1948 (Wikipedia, "Eastern grey squirrels in Europe").
//! - Red squirrels live in the parks of Warsaw, Wrocław, Berlin, Brussels and Finland's cities, fox
//!   squirrels in Texas, Indianapolis and Chicago's suburbs, and Finlayson's in Bangkok (Tranquillo
//!   and others, *Mammal Review*, 2023).
//!
//! The rest is general knowledge or an estimate: where fox squirrels take over from grey on the
//! Great Plains, the dates for Seattle, northern California, Calgary, Dublin and Cape Town, that
//! red squirrels came into Europe's city parks by 1900, the palm squirrels of South Asia, and how
//! many greys are black. South America, the rest of Africa, Australia and the Middle East have
//! none here, though a few of their cities do.

use crate::deep_time::YearCe;
use crate::geo::{GeoDir, geo_to_latlon};
use crate::settlement::city::sign_language::nearest_city;

/// A squirrel of a city's trees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Squirrel {
    /// The eastern grey squirrel.
    Grey,
    /// The fox squirrel: big, grizzled above and orange below.
    Fox,
    /// The Eurasian red squirrel, with tufted ears.
    Red,
    /// The red-bellied squirrel of Mexico.
    Mexican,
    /// The small striped palm squirrel of South Asia.
    Palm,
    /// The plantain squirrel of Malaya and the islands: olive, black and white along the flank,
    /// chestnut below.
    Plantain,
    /// Finlayson's, or the variable squirrel, of mainland Southeast Asia.
    Finlaysons,
}

impl Squirrel {
    pub const ALL: [Self; 7] = [
        Self::Grey,
        Self::Fox,
        Self::Red,
        Self::Mexican,
        Self::Palm,
        Self::Plantain,
        Self::Finlaysons,
    ];
}

/// The squirrels of a place's cities.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squirrels {
    pub kind: Squirrel,
    /// How many (0 to 1) of them are black.
    pub black_share: f64,
}

/// The year (CE) from which cities of the United States and Canada had squirrels, and the few
/// that had them before.
const AMERICAN_CITIES_FROM_CE: YearCe = YearCe(1875.0);
const EARLY: [(&str, YearCe); 3] = [
    ("Philadelphia", YearCe(1847.0)),
    ("Boston", YearCe(1855.0)),
    ("New Haven", YearCe(1855.0)),
];
/// The year from which Europe's city parks had red squirrels.
const RED_FROM_CE: YearCe = YearCe(1900.0);
/// The year from which Britain's cities had grey ones.
const BRITAIN_FROM_CE: YearCe = YearCe(1930.0);
const ALWAYS: YearCe = YearCe(f64::NEG_INFINITY);

/// The squirrel of each country (named as `data/culture/cities/cities.json` names it), from a
/// year on.
const COUNTRIES: &[(Squirrel, YearCe, &[&str])] = &[
    (
        Squirrel::Grey,
        AMERICAN_CITIES_FROM_CE,
        &["Canada", "United States of America"],
    ),
    (
        Squirrel::Grey,
        BRITAIN_FROM_CE,
        &["Britain", "United Kingdom", "Wales"],
    ),
    (Squirrel::Grey, YearCe(1970.0), &["Ireland"]),
    (
        Squirrel::Red,
        RED_FROM_CE,
        &[
            "Austria",
            "Belarus",
            "Belgium",
            "Bosnia and Herzegovina",
            "Bulgaria",
            "Crimea",
            "Croatia",
            "Czech Republic",
            "Dem. People's Republic of Korea",
            "Denmark",
            "Estonia",
            "Finland",
            "France",
            "Germany",
            "Hungary",
            "Italy",
            "Kazakhstan",
            "Latvia",
            "Lithuania",
            "Netherlands",
            "North Macedonia",
            "Norway",
            "Poland",
            "Republic of Korea",
            "Republic of Moldova",
            "Romania",
            "Russian Federation",
            "Serbia",
            "Slovakia",
            "Slovenia",
            "Spain",
            "Sweden",
            "Switzerland",
            "Ukraine",
        ],
    ),
    (Squirrel::Mexican, ALWAYS, &["Guatemala", "Mexico"]),
    (
        Squirrel::Palm,
        ALWAYS,
        &["Bangladesh", "India", "Nepal", "Pakistan", "Sri Lanka"],
    ),
    (
        Squirrel::Plantain,
        ALWAYS,
        &["Indonesia", "Malaysia", "Singapore"],
    ),
    (
        Squirrel::Finlaysons,
        ALWAYS,
        &[
            "Cambodia",
            "Lao People's Democratic Republic",
            "Myanmar",
            "Thailand",
        ],
    ),
];

/// A part of a country with squirrels of its own, or none.
struct Part {
    country: &'static str,
    /// South, north, west and east (degrees).
    within: [f64; 4],
    /// Which, and from what year (CE).
    squirrel: Option<(Squirrel, YearCe)>,
}

const fn part(
    country: &'static str,
    within: [f64; 4],
    squirrel: Option<(Squirrel, YearCe)>,
) -> Part {
    Part {
        country,
        within,
        squirrel,
    }
}

/// The first that holds a place counts.
const PARTS: &[Part] = {
    use Squirrel::{Fox, Grey, Red};
    const USA: &str = "United States of America";
    &[
        // Hawaii and Alaska.
        part(USA, [18.0, 23.0, -161.0, -154.0], None),
        part(USA, [54.0, 72.0, -180.0, -129.0], None),
        // Seattle and Portland.
        part(
            USA,
            [44.0, 49.1, -125.0, -121.0],
            Some((Grey, YearCe(1925.0))),
        ),
        // California's coast and valleys: the south, then the north.
        part(
            USA,
            [32.0, 35.5, -121.0, -116.5],
            Some((Fox, YearCe(1904.0))),
        ),
        part(
            USA,
            [35.5, 42.0, -125.0, -119.0],
            Some((Grey, YearCe(1900.0))),
        ),
        // The dry West.
        part(USA, [25.0, 49.1, -125.0, -106.0], None),
        // The Great Plains and most of Texas.
        part(
            USA,
            [25.0, 49.1, -106.0, -96.0],
            Some((Fox, AMERICAN_CITIES_FROM_CE)),
        ),
        // Vancouver and Calgary, and none in the rest of the north and west, or in Newfoundland.
        part(
            "Canada",
            [48.0, 50.0, -125.0, -121.0],
            Some((Grey, YearCe(1914.0))),
        ),
        part(
            "Canada",
            [50.5, 51.5, -115.0, -113.0],
            Some((Grey, YearCe(1935.0))),
        ),
        part("Canada", [48.0, 84.0, -142.0, -101.0], None),
        part("Canada", [46.0, 61.0, -60.0, -52.0], None),
        // Turin and Genoa.
        part(
            "Italy",
            [44.0, 45.6, 7.0, 9.1],
            Some((Grey, YearCe(1970.0))),
        ),
        // Cape Town.
        part(
            "South Africa",
            [-34.6, -33.5, 18.2, 19.3],
            Some((Grey, YearCe(1900.0))),
        ),
        // Hokkaido, and China's north-east.
        part("Japan", [41.3, 45.6, 139.0, 146.0], Some((Red, ALWAYS))),
        part("China", [41.0, 54.0, 119.0, 135.0], Some((Red, ALWAYS))),
        // North of the tropic it is dry.
        part("Mexico", [23.5, 33.0, -118.0, -97.0], None),
    ]
};

/// Where many greys are black: south, north, west and east (degrees), from what year (CE), and how
/// many of them.
const BLACK: &[([f64; 4], YearCe, f64)] = &[
    // Southern Ontario and Michigan, and Vancouver, whose came from there.
    ([41.7, 46.5, -86.5, -74.5], ALWAYS, 0.45),
    ([48.0, 50.0, -125.0, -121.0], ALWAYS, 0.5),
    ([50.5, 51.5, -115.0, -113.0], ALWAYS, 0.6),
    // Washington's, let go at the National Zoo.
    ([38.6, 39.3, -77.5, -76.6], YearCe(1906.0), 0.2),
    ([40.4, 41.1, -74.4, -73.5], ALWAYS, 0.08),
];

fn holds([south, north, west, east]: [f64; 4], (lat, lon): (f64, f64)) -> bool {
    (south..=north).contains(&lat) && (west..=east).contains(&lon)
}

/// The squirrels in the trees of the cities at `geo` in `year`, if they have any.
pub fn squirrels(geo: GeoDir, year: YearCe) -> Option<Squirrels> {
    let (city, country) = nearest_city(geo, year)?;
    let at = geo_to_latlon(geo);
    let part = PARTS
        .iter()
        .find(|p| p.country == country && holds(p.within, at));
    let (kind, from) = match part {
        Some(part) => part.squirrel?,
        None => COUNTRIES
            .iter()
            .find(|(.., names)| names.contains(&country))
            .map(|&(kind, from, _)| (kind, from))?,
    };
    let from = EARLY
        .iter()
        .find(|(name, _)| *name == city)
        .map_or(from, |(_, early)| *early);
    if year < from {
        return None;
    }
    let black = BLACK
        .iter()
        .find(|(within, from, _)| holds(*within, at) && year >= *from);
    Some(Squirrels {
        kind,
        black_share: match kind {
            Squirrel::Grey => black.map_or(0.01, |(.., share)| *share),
            _ => 0.0,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn at(lat: f64, lon: f64, year: f64) -> Option<Squirrel> {
        squirrels(latlon_to_geo(lat, lon), YearCe(year)).map(|s| s.kind)
    }

    #[test]
    fn each_place_has_its_own_squirrel() {
        use Squirrel::*;
        for (place, lat, lon, kind) in [
            ("New York", 40.78, -73.97, Some(Grey)),
            ("Toronto", 43.66, -79.39, Some(Grey)),
            ("London", 51.51, -0.13, Some(Grey)),
            ("Vancouver", 49.28, -123.12, Some(Grey)),
            ("Cape Town", -33.92, 18.42, Some(Grey)),
            ("Denver", 39.74, -104.99, Some(Fox)),
            ("Los Angeles", 34.05, -118.25, Some(Fox)),
            ("Warsaw", 52.23, 21.01, Some(Red)),
            ("Paris", 48.86, 2.35, Some(Red)),
            ("Sapporo", 43.06, 141.35, Some(Red)),
            ("Mexico City", 19.43, -99.13, Some(Mexican)),
            ("Delhi", 28.61, 77.21, Some(Palm)),
            ("Singapore", 1.29, 103.85, Some(Plantain)),
            ("Bangkok", 13.75, 100.5, Some(Finlaysons)),
            ("Tokyo", 35.68, 139.76, None),
            ("Phoenix", 33.45, -112.07, None),
            ("Honolulu", 21.31, -157.86, None),
            ("Sydney", -33.87, 151.21, None),
            ("Cairo", 30.04, 31.24, None),
        ] {
            assert_eq!(at(lat, lon, 2026.0), kind, "{place}");
        }
    }

    #[test]
    fn american_cities_got_theirs_in_the_1800s_and_london_later() {
        let philadelphia = |year| at(39.95, -75.17, year);
        assert_eq!(philadelphia(1820.0), None);
        assert_eq!(philadelphia(1857.0), Some(Squirrel::Grey));
        let new_york = |year| at(40.78, -73.97, year);
        assert_eq!(new_york(1857.0), None);
        assert_eq!(new_york(1900.0), Some(Squirrel::Grey));
        assert_eq!(at(51.51, -0.13, 1900.0), None);
        assert_eq!(at(51.51, -0.13, 1950.0), Some(Squirrel::Grey));
    }

    #[test]
    fn many_of_torontos_are_black_and_no_red_one_is() {
        let black = |lat, lon| {
            let found = squirrels(latlon_to_geo(lat, lon), YearCe(2026.0));
            found.unwrap().black_share
        };
        assert!(black(43.66, -79.39) > 0.3);
        assert!(black(33.75, -84.39) < 0.05);
        assert_eq!(black(52.23, 21.01), 0.0);
    }

    #[test]
    fn every_country_is_one_the_cities_name() {
        let cities = include_str!("../../../../../data/culture/cities/cities.json");
        let mut seen = std::collections::BTreeSet::new();
        for country in COUNTRIES.iter().flat_map(|(.., names)| *names) {
            assert!(seen.insert(*country), "{country} is listed twice");
        }
        let named = seen.into_iter().chain(PARTS.iter().map(|p| p.country));
        for name in named.chain(EARLY.map(|(city, _)| city)) {
            assert!(cities.contains(&format!("\"{name}\"")), "{name}");
        }
    }
}
