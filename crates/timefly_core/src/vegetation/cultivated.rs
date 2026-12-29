//! Where and when the drawn cultivated and special plants grow: coconut palms, pineapples,
//! bananas, pumpkins,
//! watermelons and the
//! Venus flytrap (and the flowers of [`super::flowers`]). The places and dates are in
//! `data/ecology/plants.json` (lat/lon boxes with dates, [`crate::ranges`]); the code keeps the
//! biome and height limits and how the overlaps are shared.

use crate::deep_time::YearsBp;
use crate::ranges::{Area, any};
use crate::region::biome::BiomeClass;
use serde::Deserialize;
use std::sync::LazyLock;

/// A fruit drawn on a plant site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fruit {
    Pineapple,
    Banana,
    Pumpkin,
    Watermelon,
}

/// `data/ecology/plants.json`: the places and dates of each plant.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantTable {
    #[serde(rename = "about")]
    _about: String,
    pub coconut: Vec<Area>,
    pub pineapple: Vec<Area>,
    pub venus_flytrap: Vec<Area>,
    pub banana: Vec<Area>,
    pub watermelon: Vec<Area>,
    pub daisy: Vec<Area>,
    pub wild_tulip: Vec<Area>,
    pub wild_rose: Vec<Area>,
    pub climbing_rose: Vec<Area>,
    pub bougainvillea: Vec<Area>,
    pub garden_bougainvillea: Vec<Area>,
    pub wild_cherry: Vec<Area>,
    pub garden_cherry: Vec<Area>,
    pub corn_poppy: Vec<Area>,
    pub golden_poppy: Vec<Area>,
    pub heather: Vec<Area>,
    pub lotus: Vec<Area>,
    pub yellow_lotus: Vec<Area>,
    pub wild_jacaranda: Vec<Area>,
    pub garden_jacaranda: Vec<Area>,
}

impl PlantTable {
    /// Each list, named as in the file.
    pub fn lists(&self) -> [(&'static str, &[Area]); 20] {
        [
            ("coconut", &self.coconut),
            ("pineapple", &self.pineapple),
            ("venus_flytrap", &self.venus_flytrap),
            ("banana", &self.banana),
            ("watermelon", &self.watermelon),
            ("daisy", &self.daisy),
            ("wild_tulip", &self.wild_tulip),
            ("wild_rose", &self.wild_rose),
            ("climbing_rose", &self.climbing_rose),
            ("bougainvillea", &self.bougainvillea),
            ("garden_bougainvillea", &self.garden_bougainvillea),
            ("wild_cherry", &self.wild_cherry),
            ("garden_cherry", &self.garden_cherry),
            ("corn_poppy", &self.corn_poppy),
            ("golden_poppy", &self.golden_poppy),
            ("heather", &self.heather),
            ("lotus", &self.lotus),
            ("yellow_lotus", &self.yellow_lotus),
            ("wild_jacaranda", &self.wild_jacaranda),
            ("garden_jacaranda", &self.garden_jacaranda),
        ]
    }
}

/// The shipped plant table, parsed once (a compiled-in table; its test checks it).
pub static PLANTS: LazyLock<PlantTable> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/plants.json"))
        .unwrap_or_else(|e| panic!("data/ecology/plants.json: {e}"))
});

/// Coconut palms grow within about 26° of the equator. Before the Portuguese and Spanish
/// carried them west (about 1550) they lined only the Indian Ocean and the Pacific.
pub fn coconut_coast(age: YearsBp, lat: f64, lon: f64) -> bool {
    any(&PLANTS.coconut, age, lat, lon)
}

/// Whether the Venus flytrap's present range covers `lat`, `lon` (the table's boxes).
pub fn flytrap_region(lat: f64, lon: f64) -> bool {
    any(&PLANTS.venus_flytrap, YearsBp(0.), lat, lon)
}

/// The flytrap's own patch inside its region: the Carolina coastal plain around Wilmington.
pub fn flytrap_range(lat: f64, lon: f64) -> bool {
    ((lat - 34.23) / 1.08).powi(2) + ((lon + 77.95) / 1.38).powi(2) <= 1.
}

/// The tree fruit on a plant at `lat`, `lon` and `height` (m) in `biome` at `age`, `seed`
/// breaking a tie where both grow. Broad historical windows for the game's snapshots; before
/// overseas cultivation, the tropical American and Asian source regions.
pub fn tree_fruit(
    age: YearsBp,
    lat: f64,
    lon: f64,
    biome: BiomeClass,
    height: f64,
    seed: u32,
) -> Option<Fruit> {
    if !age.is_recent()
        || !(0.6..=1350.).contains(&height)
        || !matches!(
            biome,
            BiomeClass::TropicalRainforest | BiomeClass::MonsoonSavanna
        )
    {
        return None;
    }
    let t = &*PLANTS;
    let pine = any(&t.pineapple, age, lat, lon);
    let banana = any(&t.banana, age, lat, lon);
    match (pine, banana) {
        (true, true) if seed & 1 != 0 => Some(Fruit::Banana),
        (true, _) => Some(Fruit::Pineapple),
        (_, true) => Some(Fruit::Banana),
        _ => None,
    }
}

/// Whether domesticated pumpkins and related squashes grow on cultivated plots at `lat`, `lon`
/// in `biome` at `age`: Mesoamerica from 10 ka, eastern North America from 5 ka, the Americas
/// from 3 ka, and worldwide in the temperate and tropical belt after 1600.
pub fn pumpkin_range(age: YearsBp, lat: f64, lon: f64, biome: BiomeClass) -> bool {
    use BiomeClass::*;
    if !matches!(
        biome,
        TemperateBroadleaf | Mediterranean | Steppe | MonsoonSavanna
    ) || !(0. ..=10000.).contains(&age.0)
    {
        return false;
    }
    let inside = |s: f64, n: f64, w: f64, e: f64| (s..=n).contains(&lat) && (w..=e).contains(&lon);
    inside(14., 24., -107., -88.)
        || age.0 <= 5000. && inside(25., 45., -98., -72.)
        || age.0 <= 3000. && inside(-35., 44., -119., -40.)
        || age <= YearsBp::of_year(1600) && (-45. ..=55.).contains(&lat)
}

/// Whether watermelons grow on cultivated plots at `lat`, `lon` in `biome` at `age`: the table's
/// boxes, where the summers are warm.
pub fn watermelon_range(age: YearsBp, lat: f64, lon: f64, biome: BiomeClass) -> bool {
    use BiomeClass::*;
    matches!(
        biome,
        HotDesert | Steppe | Mediterranean | MonsoonSavanna | TemperateBroadleaf
    ) && age.is_recent()
        && any(&PLANTS.watermelon, age, lat, lon)
}

/// The fruit that lies on a cultivated plot, `seed` breaking a tie where both grow.
pub fn ground_fruit(
    age: YearsBp,
    lat: f64,
    lon: f64,
    biome: BiomeClass,
    seed: u32,
) -> Option<Fruit> {
    let pumpkin = pumpkin_range(age, lat, lon, biome);
    let melon = watermelon_range(age, lat, lon, biome);
    match (pumpkin, melon) {
        (true, true) if seed & 1 != 0 => Some(Fruit::Watermelon),
        (true, _) => Some(Fruit::Pumpkin),
        (_, true) => Some(Fruit::Watermelon),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Fruit::*;
    use super::*;
    use BiomeClass::*;

    #[test]
    fn the_plant_table_is_well_formed() {
        for (name, areas) in PLANTS.lists() {
            assert!(!areas.is_empty(), "{name} is empty");
            crate::ranges::check_all(name, areas).unwrap();
        }
    }

    #[test]
    fn fruit_regions_and_trade() {
        let pick = |age, lat, lon, seed| {
            tree_fruit(YearsBp(age), lat, lon, TropicalRainforest, 120., seed)
        };
        assert_eq!(pick(5000., -5., -60., 1), Some(Pineapple));
        assert_eq!(pick(5000., -6., 106., 0), Some(Banana));
        assert_eq!(pick(0., -5., -60., 1), Some(Banana));
        assert_eq!(pick(0., -6., 106., 0), Some(Pineapple));
        assert_eq!(pick(5000., 0., 30., 0), None);
        assert_eq!(pick(50000., -5., -60., 0), None);
        assert_eq!(tree_fruit(YearsBp(0.), -5., -60., Boreal, 10., 0), None);
        assert_eq!(
            tree_fruit(YearsBp(0.), -5., -60., MonsoonSavanna, 2800., 0),
            None
        );
    }

    #[test]
    fn pumpkin_windows_and_biomes() {
        let at = |age, lat, lon, biome| pumpkin_range(YearsBp(age), lat, lon, biome);
        assert!(at(10000., 18., -97., MonsoonSavanna));
        assert!(!at(21000., 18., -97., MonsoonSavanna));
        assert!(at(3000., 40., -85., TemperateBroadleaf));
        assert!(!at(1000., 46., 3., TemperateBroadleaf));
        assert!(at(0., 46., 3., TemperateBroadleaf));
        assert!(!at(0., 46., 3., IceCap));
    }

    #[test]
    fn watermelons_spread_from_the_nile() {
        let at = |year, lat, lon, biome| watermelon_range(YearsBp::of_year(year), lat, lon, biome);
        assert!(at(-2000, 26.0, 32.0, HotDesert));
        assert!(!at(-2500, 38.0, 23.0, Mediterranean));
        assert!(at(200, 38.0, 23.0, Mediterranean));
        assert!(!at(1000, 32.0, -84.0, TemperateBroadleaf));
        assert!(at(1776, 32.0, -84.0, TemperateBroadleaf));
        assert!(!at(1991, 57.0, -4.0, TemperateBroadleaf));
        // Where pumpkins grow too, a field has either.
        let georgia = |seed| ground_fruit(YearsBp(0.0), 32.0, -84.0, TemperateBroadleaf, seed);
        assert_eq!([georgia(0), georgia(1)], [Some(Pumpkin), Some(Watermelon)]);
    }

    #[test]
    fn the_flytrap_keeps_to_the_carolina_coastal_plain() {
        assert!(flytrap_range(34.23, -77.95) && flytrap_range(33.9, -78.7));
        assert!(!flytrap_range(32.78, -79.93) && !flytrap_range(27., -81.));
    }
}
