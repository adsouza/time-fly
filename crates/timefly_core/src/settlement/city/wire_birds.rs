//! The birds that sit on the wires between telephone poles (Tony, 2026-12-28: "pigeons and/or
//! crows (depending on place)"): feral pigeons in every city, and with them the crow of the
//! country, where its cities have one ([`WireBirds`]).
//!
//! From sources: which crow lives where (Wikipedia, "List of crows and ravens", "Hooded crow",
//! "House crow", "Pied crow"); that the carrion crow of western Germany and the hooded crow of
//! Poland meet along a line from eastern Germany to Austria (Knief and others, 2019); the house
//! crow's arrival in Zanzibar about 1897; crows moving into North American cities from the 1960s;
//! and Tokyo's crows, whose roosts grew from 6,700 birds in 1985 to 18,700 in 2000 (The Japan
//! Times, 2022). Where in a country one crow gives way to another ([`PARTS`]), when the house crow
//! reached the rest of Malaysia and the coast of Kenya, and how many of a city's flocks are crows
//! are general knowledge and estimates.
//!
//! The wires themselves start with the poles, in 1880
//! ([`crate::settlement::city::street_detail::UTILITY_POLES_FROM_CE`]).

use crate::deep_time::YearCe;
use crate::geo::{GeoDir, geo_to_latlon};
use crate::settlement::city::sign_language::nearest_city;

/// A bird that sits on the wires.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WireBird {
    /// The feral pigeon.
    Pigeon,
    /// An all-black crow: the carrion crow, the American crow, East Asia's large-billed crow,
    /// Australia's ravens.
    Crow,
    /// Grey, with a black head, wings and tail.
    HoodedCrow,
    /// Slim and black, with a grey neck.
    HouseCrow,
    /// Black, with a white breast and collar.
    PiedCrow,
}

impl WireBird {
    pub const ALL: [Self; 5] = [
        Self::Pigeon,
        Self::Crow,
        Self::HoodedCrow,
        Self::HouseCrow,
        Self::PiedCrow,
    ];
}

/// Which birds sit on a place's wires.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WireBirds {
    /// The place's crow, if its cities have one; pigeons are everywhere.
    pub crow: Option<WireBird>,
    /// How many (0 to 1) of the flocks are crows.
    pub crow_share: f64,
}

/// The crow of each country (named as `data/culture/cities/cities.json` names it). South America,
/// the Caribbean, New Zealand and the rest have none in their cities.
const COUNTRIES: &[(WireBird, &[&str])] = &[
    (
        WireBird::Crow,
        &[
            "Australia",
            "Austria",
            "Belgium",
            "Britain",
            "Cambodia",
            "Canada",
            "China",
            "Czech Republic",
            "Dem. People's Republic of Korea",
            "France",
            "Germany",
            "Japan",
            "Kazakhstan",
            "Kyrgyzstan",
            "Lao People's Democratic Republic",
            "Mongolia",
            "Netherlands",
            "Portugal",
            "Republic of Korea",
            "Russian Federation",
            "Spain",
            "Switzerland",
            "Tajikistan",
            "Thailand",
            "United Kingdom",
            "United States of America",
            "Uzbekistan",
            "Wales",
        ],
    ),
    (
        WireBird::HoodedCrow,
        &[
            "Albania",
            "Armenia",
            "Azerbaijan",
            "Belarus",
            "Bosnia and Herzegovina",
            "Bulgaria",
            "Crimea",
            "Croatia",
            "Cyprus",
            "Denmark",
            "Egypt",
            "Estonia",
            "Finland",
            "Georgia",
            "Greece",
            "Hungary",
            "Iran",
            "Iraq",
            "Ireland",
            "Israel",
            "Italy",
            "Jordan",
            "Latvia",
            "Lebanon",
            "Lithuania",
            "North Macedonia",
            "Norway",
            "Palestine",
            "Poland",
            "Republic of Moldova",
            "Romania",
            "Serbia",
            "Slovakia",
            "Slovenia",
            "Sumer",
            "Sweden",
            "Syria",
            "Syria/Turkey",
            "Turkey",
            "Turkey/Syria",
            "Ukraine",
        ],
    ),
    (
        WireBird::HouseCrow,
        &[
            "Bangladesh",
            "India",
            "Malaysia",
            "Myanmar",
            "Nepal",
            "Pakistan",
            "Singapore",
            "Sri Lanka",
        ],
    ),
    (
        WireBird::PiedCrow,
        &[
            "Angola",
            "Benin",
            "Burkina Faso",
            "Chad",
            "Congo",
            "Cote D'Ivoire",
            "Democratic Republic of the Congo",
            "Ethiopia",
            "Ghana",
            "Guinea",
            "Kenya",
            "Madagascar",
            "Mali",
            "Mauritania",
            "Mozambique",
            "Niger",
            "Nigeria",
            "Senegal",
            "Sierra Leone",
            "South Africa",
            "Sudan",
            "Tanzania",
            "Uganda",
            "Zambia",
            "Zimbabwe",
        ],
    ),
];

/// A part of a country with a crow of its own.
struct Part {
    country: &'static str,
    /// South, north, west and east (degrees).
    within: [f64; 4],
    /// The years (CE) it holds: from the first, to before the second.
    years: [f64; 2],
    crow: Option<WireBird>,
}

const ALWAYS: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];

const fn part(
    country: &'static str,
    within: [f64; 4],
    years: [f64; 2],
    crow: Option<WireBird>,
) -> Part {
    Part {
        country,
        within,
        years,
        crow,
    }
}

const PARTS: &[Part] = {
    use WireBird::{HoodedCrow, HouseCrow};
    const WORLD: [f64; 4] = [-90.0, 90.0, -180.0, 180.0];
    &[
        // Hawaii's own crow lived in its mountain forests only.
        part(
            "United States of America",
            [18.0, 23.0, -161.0, -154.0],
            ALWAYS,
            None,
        ),
        // Northern Ireland.
        part(
            "United Kingdom",
            [54.0, 55.4, -8.2, -5.4],
            ALWAYS,
            Some(HoodedCrow),
        ),
        // Berlin and the north-east.
        part(
            "Germany",
            [51.8, 55.0, 11.3, 15.1],
            ALWAYS,
            Some(HoodedCrow),
        ),
        part(
            "Austria",
            [46.3, 49.1, 14.5, 17.2],
            ALWAYS,
            Some(HoodedCrow),
        ),
        part(
            "Czech Republic",
            [48.5, 51.1, 15.5, 18.9],
            ALWAYS,
            Some(HoodedCrow),
        ),
        // West of the Yenisei.
        part(
            "Russian Federation",
            [41.0, 82.0, 19.0, 90.0],
            ALWAYS,
            Some(HoodedCrow),
        ),
        // Brought to the coasts of East Africa and Malaya.
        part(
            "Tanzania",
            [-12.0, -4.0, 38.5, 41.0],
            [1897.0, f64::INFINITY],
            Some(HouseCrow),
        ),
        part(
            "Kenya",
            [-5.0, 0.0, 38.5, 42.0],
            [1947.0, f64::INFINITY],
            Some(HouseCrow),
        ),
        part("Malaysia", WORLD, [f64::NEG_INFINITY, 1920.0], None),
        part("Singapore", WORLD, [f64::NEG_INFINITY, 1945.0], None),
    ]
};

/// How many flocks are crows where nothing else is said.
const CROW_SHARE: f64 = 0.4;

/// Countries, the year (CE) from which it holds, and how many of their flocks are crows; the last
/// that fits counts.
const SHARES: &[(&[&str], f64, f64)] = &[
    (
        &["Canada", "United States of America"],
        f64::NEG_INFINITY,
        0.15,
    ),
    (&["Canada", "United States of America"], 1970.0, CROW_SHARE),
    (&["Japan"], 1980.0, 0.6),
    (
        &[
            "Bangladesh",
            "India",
            "Myanmar",
            "Nepal",
            "Pakistan",
            "Sri Lanka",
        ],
        f64::NEG_INFINITY,
        0.65,
    ),
];

/// The birds on the wires of the place at `geo` in `year`.
pub fn wire_birds(geo: GeoDir, year: YearCe) -> WireBirds {
    let country = nearest_city(geo, year).map_or("", |(_, country)| country);
    let crow = crow_of(country, geo_to_latlon(geo), year);
    let share = SHARES
        .iter()
        .rev()
        .find(|s| s.0.contains(&country) && year >= YearCe(s.1))
        .map_or(CROW_SHARE, |s| s.2);
    WireBirds {
        crow,
        crow_share: if crow.is_some() { share } else { 0.0 },
    }
}

fn crow_of(country: &str, (lat, lon): (f64, f64), year: YearCe) -> Option<WireBird> {
    let own = PARTS.iter().find(|p| {
        let [south, north, west, east] = p.within;
        p.country == country
            && (south..=north).contains(&lat)
            && (west..=east).contains(&lon)
            && year >= YearCe(p.years[0])
            && year < YearCe(p.years[1])
    });
    match own {
        Some(part) => part.crow,
        None => COUNTRIES
            .iter()
            .find(|(_, names)| names.contains(&country))
            .map(|(crow, _)| *crow),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use WireBird::*;

    fn at(lat: f64, lon: f64, year: f64) -> WireBirds {
        wire_birds(latlon_to_geo(lat, lon), YearCe(year))
    }

    #[test]
    fn each_city_has_the_crow_of_its_country() {
        for (city, lat, lon, crow) in [
            ("New York", 40.75, -73.98, Some(Crow)),
            ("London", 51.51, -0.13, Some(Crow)),
            ("Tokyo", 35.68, 139.69, Some(Crow)),
            ("Sydney", -33.87, 151.21, Some(Crow)),
            ("Rome", 41.9, 12.5, Some(HoodedCrow)),
            ("Warsaw", 52.23, 21.01, Some(HoodedCrow)),
            ("Cairo", 30.05, 31.25, Some(HoodedCrow)),
            ("Mumbai", 18.96, 72.82, Some(HouseCrow)),
            ("Lagos", 6.45, 3.4, Some(PiedCrow)),
            ("Buenos Aires", -34.61, -58.38, None),
            ("Auckland", -36.85, 174.76, None),
        ] {
            let birds = at(lat, lon, 2026.0);
            assert_eq!(birds.crow, crow, "{city}");
            assert_eq!(birds.crow_share > 0.0, crow.is_some(), "{city}");
        }
    }

    #[test]
    fn a_country_on_the_line_between_two_crows_has_both() {
        for (city, lat, lon, crow) in [
            ("Cologne", 50.94, 6.96, Crow),
            ("Berlin", 52.52, 13.4, HoodedCrow),
            ("Vienna", 48.21, 16.37, HoodedCrow),
            ("Prague", 50.09, 14.42, Crow),
            ("Glasgow", 55.86, -4.25, Crow),
            ("Belfast", 54.6, -5.93, HoodedCrow),
            ("Moscow", 55.75, 37.62, HoodedCrow),
            ("Vladivostok", 43.12, 131.89, Crow),
        ] {
            assert_eq!(at(lat, lon, 1991.0).crow, Some(crow), "{city}");
        }
    }

    #[test]
    fn the_house_crow_arrives_where_people_brought_it() {
        let zanzibar = |year| at(-6.16, 39.19, year).crow;
        assert_eq!(zanzibar(1890.0), Some(PiedCrow));
        assert_eq!(zanzibar(1929.0), Some(HouseCrow));
        let singapore = |year| at(1.29, 103.85, year).crow;
        assert_eq!(singapore(1929.0), None);
        assert_eq!(singapore(1950.0), Some(HouseCrow));
    }

    #[test]
    fn crows_move_into_the_cities() {
        let share = |lat, lon, year| at(lat, lon, year).crow_share;
        assert!(share(40.75, -73.98, 1929.0) < share(40.75, -73.98, 1991.0));
        assert!(share(35.68, 139.69, 1950.0) < share(35.68, 139.69, 1991.0));
    }

    #[test]
    fn every_country_named_is_in_the_city_table_and_has_one_crow() {
        let cities = include_str!("../../../../../data/culture/cities/cities.json");
        let mut seen = std::collections::BTreeSet::new();
        for country in COUNTRIES.iter().flat_map(|(_, names)| *names) {
            assert!(seen.insert(*country), "{country} is listed twice");
            assert!(cities.contains(&format!("\"{country}\"")), "{country}");
        }
        let named = PARTS.iter().map(|p| p.country);
        for country in named.chain(SHARES.iter().flat_map(|s| s.0.iter().copied())) {
            assert!(seen.contains(country), "{country}");
        }
    }
}
