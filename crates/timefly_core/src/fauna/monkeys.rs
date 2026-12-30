//! The monkeys that swing through the forests' trees: which kind lives where and when, how large
//! it is and how many keep together. Pure rules; where they go in the trees is
//! `timefly_wildlife::monkeys::route`, and the shell draws them.
//!
//! Where each kind lives is in `data/ecology/animals.json`; the sources are in
//! `data/ecology/README.md`. Spider monkeys and gibbons go hand over hand as their usual way of
//! getting about, and doucs for much of it. Guerezas and langurs mostly run and leap; the game lets
//! them swing too.

use serde::Deserialize;

use super::ranges::{RANGES, Spot};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Monkey {
    /// Geoffroy's spider monkey of Central America, with a tail for a fifth hand.
    Spider,
    /// The black spider monkeys of the Amazon and the Guianas.
    BlackSpider,
    /// The black and white colobus of Africa, in its long white mantle.
    Guereza,
    /// The red-shanked douc of Laos and Vietnam.
    Douc,
    HanumanLangur,
    /// An ape, strictly, and the best swinger of them all. It has no tail.
    LarGibbon,
}

impl Monkey {
    pub const ALL: [Monkey; 6] = [
        Monkey::Spider,
        Monkey::BlackSpider,
        Monkey::Guereza,
        Monkey::Douc,
        Monkey::HanumanLangur,
        Monkey::LarGibbon,
    ];

    /// The head and body (m), without the tail.
    pub fn body_m(self) -> f32 {
        match self {
            Monkey::Spider => 0.5,
            Monkey::BlackSpider => 0.55,
            Monkey::Guereza => 0.6,
            Monkey::Douc => 0.58,
            Monkey::HanumanLangur => 0.65,
            Monkey::LarGibbon => 0.5,
        }
    }

    /// The fewest and the most that go through the trees together. Spider monkeys keep in small
    /// parties that split and meet again, and gibbons in families.
    pub fn troop(self) -> [u32; 2] {
        match self {
            Monkey::Spider | Monkey::BlackSpider => [3, 5],
            Monkey::LarGibbon => [2, 4],
            Monkey::Guereza | Monkey::Douc | Monkey::HanumanLangur => [4, 6],
        }
    }
}

/// The kinds that live at `spot`.
pub fn kinds_at(spot: Spot) -> Vec<Monkey> {
    let rows = RANGES.monkeys.iter().filter(|r| r.holds(spot));
    rows.flat_map(|r| r.animals.iter().copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::region::biome::BiomeClass;
    use crate::vegetation::continent::continent_of_present;

    fn at(lat: f64, lon: f64, age: f64, elevation: f64) -> Vec<Monkey> {
        kinds_at(Spot {
            age: YearsBp(age),
            continent: continent_of_present(lat, lon),
            lat,
            lon,
            biome: BiomeClass::TropicalRainforest,
            elevation,
        })
    }

    #[test]
    fn each_forest_has_its_own_and_most_of_the_world_has_none() {
        use Monkey::*;
        // Corcovado, Manaus, Kakamega, Son Tra, Kanha, Khao Yai.
        for (lat, lon, kind) in [
            (8.5, -83.6, Spider),
            (-3.0, -60.0, BlackSpider),
            (0.3, 34.9, Guereza),
            (16.1, 108.3, Douc),
            (22.3, 80.6, HanumanLangur),
            (14.4, 101.4, LarGibbon),
        ] {
            assert_eq!(at(lat, lon, 0.0, 300.0), [kind], "{lat} {lon}");
            assert_eq!(at(lat, lon, 1e5, 300.0), [kind], "{lat} {lon}");
            assert!(at(lat, lon, 5e6, 300.0).is_empty(), "{lat} {lon}");
            assert!(at(lat, lon, 0.0, 3_900.0).is_empty(), "{lat} {lon}");
        }
        // New Guinea, Queensland, Madagascar, Cuba, New York.
        for (lat, lon) in [
            (-5.0, 143.0),
            (-17.0, 145.5),
            (-18.0, 48.5),
            (22.0, -79.5),
            (40.8, -73.9),
        ] {
            assert!(at(lat, lon, 0.0, 200.0).is_empty(), "{lat} {lon}");
        }
    }
}
