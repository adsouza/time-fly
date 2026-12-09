//! The animal range tables in `data/ecology/animals.json`. The code decides
//! how often and where on a tile an animal turns up; the table says where on
//! Earth and when it lived.
use super::{cenozoic::Species, modern::Animal};
use crate::{
    deep_time::YearsBp,
    ranges::{self, Area},
    region::biome::BiomeClass,
    vegetation::continent::Continent,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

/// One row of an encounter table: the animals, and the continents, biomes,
/// heights and boxes they need. Empty lists allow anything.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule<K> {
    pub animals: Vec<K>,
    #[serde(default)]
    continents: Vec<Continent>,
    #[serde(default)]
    biomes: Vec<BiomeClass>,
    #[serde(default)]
    except_biomes: Vec<BiomeClass>,
    #[serde(default)]
    elevation_m: Option<[f64; 2]>,
    /// Shared boxes from the table's `regions`, added to `areas` on load.
    #[serde(default)]
    regions: Vec<String>,
    #[serde(default)]
    areas: Vec<Area>,
    #[serde(default, rename = "note")]
    _note: Option<String>,
}

/// Where an encounter is being chosen.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub age: YearsBp,
    pub continent: Continent,
    pub lat: f64,
    pub lon: f64,
    pub biome: BiomeClass,
    pub elevation: f64,
}

impl<K> Rule<K> {
    pub fn holds(&self, s: Spot) -> bool {
        (self.continents.is_empty() || self.continents.contains(&s.continent))
            && (self.biomes.is_empty() || self.biomes.contains(&s.biome))
            && !self.except_biomes.contains(&s.biome)
            && self
                .elevation_m
                .is_none_or(|[low, high]| (low..=high).contains(&s.elevation))
            && ranges::any(&self.areas, s.age.0, s.lat, s.lon)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tables {
    #[serde(rename = "about")]
    _about: String,
    regions: BTreeMap<String, Vec<Area>>,
    /// Every matching row adds its animals, in table order.
    pub modern: Vec<Rule<Animal>>,
    /// The first matching row gives the choice of animals.
    pub cenozoic: Vec<Rule<Species>>,
    pub penguin: Vec<Area>,
    /// Real breeding colonies, where a large group always gathers ([`super::colonies`]).
    pub penguin_colonies: Vec<super::colonies::Colony>,
    pub polar_bear: Vec<Area>,
    pub walrus: Vec<Area>,
    pub bactrian_camel: Vec<Area>,
    pub dromedary: Vec<Area>,
    pub bamboo: Vec<Area>,
    pub galapagos: Vec<Area>,
    pub galapagos_tortoise: Vec<Area>,
    pub galapagos_land_iguana: Vec<Area>,
    pub sea_turtle_nesting: Vec<Area>,
    pub dodo: Vec<Area>,
}

pub fn load(json: &str) -> Result<Tables, String> {
    let mut t: Tables = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let regions = std::mem::take(&mut t.regions);
    let resolve = |name: &str, areas: &mut Vec<Area>, wanted: &mut Vec<String>| {
        for region in wanted.drain(..) {
            let shared = regions
                .get(&region)
                .ok_or_else(|| format!("{name}: no region {region:?}"))?;
            areas.extend(shared.iter().cloned());
        }
        Ok::<_, String>(())
    };
    for (i, r) in t.modern.iter_mut().enumerate() {
        resolve(&format!("modern[{i}]"), &mut r.areas, &mut r.regions)?;
    }
    for (i, r) in t.cenozoic.iter_mut().enumerate() {
        resolve(&format!("cenozoic[{i}]"), &mut r.areas, &mut r.regions)?;
    }
    Ok(t)
}

pub static RANGES: LazyLock<Tables> = LazyLock::new(|| {
    load(include_str!("../../../../data/ecology/animals.json"))
        .unwrap_or_else(|e| panic!("data/ecology/animals.json: {e}"))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animal_tables_are_well_formed() {
        let t = &*RANGES;
        let lists = [
            ("penguin", &t.penguin),
            ("polar_bear", &t.polar_bear),
            ("walrus", &t.walrus),
            ("bactrian_camel", &t.bactrian_camel),
            ("dromedary", &t.dromedary),
            ("bamboo", &t.bamboo),
            ("galapagos", &t.galapagos),
            ("galapagos_tortoise", &t.galapagos_tortoise),
            ("galapagos_land_iguana", &t.galapagos_land_iguana),
            ("sea_turtle_nesting", &t.sea_turtle_nesting),
            ("dodo", &t.dodo),
        ];
        for (name, areas) in lists {
            assert!(!areas.is_empty(), "{name} is empty");
            ranges::check_all(name, areas).unwrap();
        }
        for (i, r) in t.modern.iter().enumerate() {
            assert!(!r.areas.is_empty() && r.animals.len() == 1, "modern[{i}]");
            ranges::check_all(&format!("modern[{i}]"), &r.areas).unwrap();
        }
        for (i, r) in t.cenozoic.iter().enumerate() {
            assert!(
                !r.areas.is_empty() && !r.animals.is_empty(),
                "cenozoic[{i}]"
            );
            ranges::check_all(&format!("cenozoic[{i}]"), &r.areas).unwrap();
        }
    }

    #[test]
    fn unknown_regions_and_keys_are_refused() {
        let table = include_str!("../../../../data/ecology/animals.json");
        let typo = table.replacen("\"african_savanna\"]", "\"african_savana\"]", 1);
        assert!(load(&typo).err().unwrap().contains("african_savana"));
        let key = table.replacen("\"biomes\"", "\"biome\"", 1);
        assert!(load(&key).is_err());
    }
}
