//! The animals that children climb on in New York City's playgrounds (Tony, 2026-12-28: "Most NYC
//! playgrounds have signature animal statues in them for kids to climb on").
//!
//! - **When:** Henry Stern, the city's parks commissioner in 1983–90 and 1994–2002, had an animal
//!   put in every playground that was built or done up under him, so there are none before
//!   [`STATUES_FROM_CE`], fewer in 1991 than now, and hundreds in the city's thousand or so
//!   playgrounds today (Brooklyn Paper, "Concrete animal sculptures"; NYC Parks, "History of
//!   Playgrounds").
//! - **Which:** the kinds the parks department cast most, as the five it retired to Flushing
//!   Meadows in 2023 show: an elephant, a camel, a frog, an aardvark, dolphins. The playgrounds
//!   known for their own animals have those ([`KNOWN`]); no list says what stands in the rest, so
//!   their seed picks.
//! - **Where:** inside the city's limits ([`in_the_city`]), not across the Hudson.

use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_latlon, latlon_to_geo};
use crate::settlement::model::seed_unit_at;

/// The first year with a play animal.
pub const STATUES_FROM_CE: YearCe = YearCe(1984.0);
/// The year Stern's second term, and the rebuilding under it, was over.
const BUILT_BY_CE: YearCe = YearCe(2002.0);
/// The share of playgrounds with an animal by 1991, after his first term, and since
/// [`BUILT_BY_CE`].
const EARLY_SHARE: f64 = 0.45;
const SHARE: f64 = 0.8;
/// The share of those with a second animal.
const PAIRS: f64 = 0.25;
/// A mapped playground is the known one if its middle is this near (m).
const KNOWN_WITHIN_M: f64 = 45.0;

const SEED: u32 = 0x5EA1_BEA5;
const STREAM_HAS: u32 = 1;
const STREAM_KIND: u32 = 2;
const STREAM_PAIR: u32 = 3;

/// An animal to climb on.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Animal {
    Elephant,
    Camel,
    Hippo,
    /// A hippopotamus with its mouth wide open, to sit in.
    HippoYawning,
    Dolphin,
    Frog,
    Aardvark,
    Bear,
    Turtle,
    Seal,
    Whale,
    Horse,
    Owl,
    Triceratops,
    Hadrosaur,
}

impl Animal {
    pub const ALL: [Animal; 15] = [
        Animal::Elephant,
        Animal::Camel,
        Animal::Hippo,
        Animal::HippoYawning,
        Animal::Dolphin,
        Animal::Frog,
        Animal::Aardvark,
        Animal::Bear,
        Animal::Turtle,
        Animal::Seal,
        Animal::Whale,
        Animal::Horse,
        Animal::Owl,
        Animal::Triceratops,
        Animal::Hadrosaur,
    ];
}

/// The kinds that stand in any playground, the commonest more than once.
const COMMON: [Animal; 12] = [
    Animal::Elephant,
    Animal::Elephant,
    Animal::Camel,
    Animal::Hippo,
    Animal::Dolphin,
    Animal::Dolphin,
    Animal::Frog,
    Animal::Frog,
    Animal::Aardvark,
    Animal::Bear,
    Animal::Turtle,
    Animal::Seal,
];

/// The playgrounds known for their animals: where (latitude, longitude), from which year, what.
const KNOWN: [(f64, f64, YearCe, &[Animal]); 9] = [
    // Hippo Playground, Riverside Park at West 91st Street: Bob Cassilly's herd.
    (
        40.79305,
        -73.97822,
        YearCe(1993.0),
        &[
            Animal::HippoYawning,
            Animal::Hippo,
            Animal::Hippo,
            Animal::Hippo,
        ],
    ),
    // Safari Playground, Central Park at West 91st Street.
    (
        40.78845,
        -73.96644,
        YearCe(1997.0),
        &[
            Animal::HippoYawning,
            Animal::Hippo,
            Animal::Hippo,
            Animal::Hippo,
            Animal::Hippo,
        ],
    ),
    // Dinosaur Playground, Riverside Park at West 97th Street.
    (
        40.79703,
        -73.97487,
        STATUES_FROM_CE,
        &[Animal::Triceratops, Animal::Hadrosaur],
    ),
    // Neufeld ("Elephant") Playground, Riverside Park at West 76th Street.
    (
        40.78371,
        -73.98456,
        STATUES_FROM_CE,
        &[Animal::Elephant, Animal::Elephant],
    ),
    // The bronze frog of ABC Playground, East Houston Street ("Large Coqui", 2007).
    (40.72184, -73.98621, YearCe(2007.0), &[Animal::Frog]),
    // Cobble Hill Park, Brooklyn.
    (40.68833, -73.99639, STATUES_FROM_CE, &[Animal::Dolphin]),
    // Owl's Head Park, Bay Ridge.
    (
        40.63940,
        -74.03084,
        STATUES_FROM_CE,
        &[Animal::Owl, Animal::Horse],
    ),
    // John J. Carty Park, Fort Hamilton.
    (40.61469, -74.02906, STATUES_FROM_CE, &[Animal::Whale]),
    // Leif Ericson Park, Bay Ridge.
    (40.63142, -74.01291, STATUES_FROM_CE, &[Animal::Bear]),
];

/// The city's limits (latitude, longitude), simplified to about a kilometre: down the middle of
/// the Hudson, and along the lines with Westchester and Nassau Counties.
const CITY_LIMITS: [(f64, f64); 29] = [
    (40.488, -74.262),
    (40.522, -74.256),
    (40.545, -74.250),
    (40.563, -74.216),
    (40.592, -74.206),
    (40.632, -74.206),
    (40.648, -74.185),
    (40.644, -74.150),
    (40.651, -74.080),
    (40.690, -74.032),
    (40.705, -74.025),
    (40.755, -74.015),
    (40.835, -73.965),
    (40.915, -73.922),
    (40.917, -73.897),
    (40.912, -73.852),
    (40.903, -73.835),
    (40.889, -73.760),
    (40.850, -73.755),
    (40.795, -73.745),
    (40.755, -73.698),
    (40.722, -73.700),
    (40.690, -73.723),
    (40.645, -73.723),
    (40.610, -73.735),
    (40.590, -73.735),
    (40.540, -73.900),
    (40.535, -74.020),
    (40.485, -74.200),
];

/// Whether `geo` is in New York City.
pub fn in_the_city(geo: GeoDir) -> bool {
    let (lat, lon) = geo_to_latlon(geo);
    let mut inside = false;
    let mut last = CITY_LIMITS[CITY_LIMITS.len() - 1];
    for at in CITY_LIMITS {
        if (at.0 > lat) != (last.0 > lat)
            && lon < at.1 + (last.1 - at.1) * (lat - at.0) / (last.0 - at.0)
        {
            inside = !inside;
        }
        last = at;
    }
    inside
}

/// The animals of the playground at `geo` in `year`, whose own seed is `seed`.
pub fn statues(geo: GeoDir, year: YearCe, seed: u32) -> Vec<Animal> {
    if year < STATUES_FROM_CE || !in_the_city(geo) {
        return Vec::new();
    }
    let near = (KNOWN_WITHIN_M / (1000.0 * EARTH_RADIUS_KM)).cos();
    if let Some((.., animals)) = KNOWN
        .iter()
        .find(|k| year >= k.2 && latlon_to_geo(k.0, k.1).0.dot(geo.0) >= near)
    {
        return animals.to_vec();
    }
    let unit = |stream: u32, k: u64| seed_unit_at(seed ^ SEED, stream, k);
    let share = if year < BUILT_BY_CE {
        EARLY_SHARE
    } else {
        SHARE
    };
    if unit(STREAM_HAS, 0) >= share {
        return Vec::new();
    }
    let count = if unit(STREAM_PAIR, 0) < PAIRS { 2 } else { 1 };
    (0..count)
        .map(|k| COMMON[(unit(STREAM_KIND, k) * COMMON.len() as f64) as usize % COMMON.len()])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOMPKINS_SQUARE: (f64, f64) = (40.7265, -73.9818);

    fn at((lat, lon): (f64, f64), year: f64, seed: u32) -> Vec<Animal> {
        statues(latlon_to_geo(lat, lon), YearCe(year), seed)
    }

    #[test]
    fn the_citys_limits_keep_new_jersey_and_the_suburbs_out() {
        let inside = |lat, lon| in_the_city(latlon_to_geo(lat, lon));
        for (lat, lon) in [
            TOMPKINS_SQUARE,
            (40.8716, -73.9200),
            (40.8448, -73.8648),
            (40.5795, -73.9690),
            (40.7282, -73.7949),
            (40.5083, -74.2320),
            (40.6050, -73.7550),
        ] {
            assert!(inside(lat, lon), "{lat}, {lon}");
        }
        for (lat, lon) in [
            (40.7440, -74.0300),
            (40.7178, -74.0431),
            (40.8500, -73.9700),
            (40.9350, -73.8900),
            (40.6643, -73.7000),
            (40.5100, -74.2700),
        ] {
            assert!(!inside(lat, lon), "{lat}, {lon}");
        }
    }

    #[test]
    fn most_playgrounds_have_an_animal_today_and_none_had_before_the_eighties() {
        let share = |year| {
            let n = 4000;
            let with = (0..n)
                .filter(|s| !at(TOMPKINS_SQUARE, year, s * 7919 + 5).is_empty())
                .count();
            with as f64 / f64::from(n)
        };
        assert_eq!(share(1950.0), 0.0);
        assert!((share(1991.0) - EARLY_SHARE).abs() < 0.03);
        assert!((share(2026.0) - SHARE).abs() < 0.03);
        // Those of 1991 stand yet.
        for s in 0..200 {
            let old = at(TOMPKINS_SQUARE, 1991.0, s);
            assert!(old.is_empty() || old == at(TOMPKINS_SQUARE, 2026.0, s));
        }
        assert!(at((40.7440, -74.0300), 2026.0, 5).is_empty());
        assert!(at((51.5, -0.12), 2026.0, 5).is_empty());
    }

    #[test]
    fn every_common_animal_is_somewhere() {
        let seen: std::collections::BTreeSet<_> = (0..400)
            .flat_map(|s| at(TOMPKINS_SQUARE, 2026.0, s * 131))
            .collect();
        assert_eq!(seen, COMMON.into_iter().collect());
    }

    #[test]
    fn the_known_playgrounds_have_their_own() {
        for (lat, lon, from, animals) in KNOWN {
            for seed in [1, 2, 3] {
                assert_eq!(at((lat, lon), 2026.0, seed), animals);
            }
            assert!(from >= STATUES_FROM_CE);
        }
        // Three hundred metres off, it is another playground.
        assert_ne!(
            at((40.7957, -73.9782), 2026.0, 1),
            at((40.79305, -73.97822), 2026.0, 1)
        );
        // The herd at 91st Street came in 1993.
        assert!(at((40.79305, -73.97822), 1991.0, 1).len() < 3);
    }

    /// Each known playground is one of the mapped ones.
    #[test]
    fn the_known_playgrounds_are_on_the_map() {
        let mapped = super::super::mapped_playgrounds::shipped();
        for (lat, lon, ..) in KNOWN {
            let at = latlon_to_geo(lat, lon);
            let near = mapped
                .iter()
                .map(|p| latlon_to_geo(p.lat, p.lon).0.dot(at.0))
                .fold(-1.0, f64::max);
            assert!(
                near >= (KNOWN_WITHIN_M / (1000.0 * EARTH_RADIUS_KM)).cos(),
                "{lat}, {lon}"
            );
        }
    }
}
