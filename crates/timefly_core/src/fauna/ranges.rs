//! The animal range tables in `data/ecology/animals.json`. The code decides
//! how often and where on a tile an animal turns up; the table says where on
//! Earth and when it lived.
use super::{cenozoic::Species, ducks::Duck, hippos::Hippo, modern::Animal, monkeys::Monkey};
use crate::table_read::{Fault, ReadError};
use crate::{
    deep_time::YearsBp,
    ranges::{self, Area},
    region::biome::BiomeClass,
    vegetation::continent::Continent,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

/// Geographic ranges for animals drawn on tree branches and crowns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum PerchedAnimal {
    Songbird,
    Raptor,
    BaldEagle,
    ScarletMacaw,
    AfricanGrey,
    Eclectus,
    AfricanScopsOwl,
    CommonMarmoset,
    Koala,
    RingTailedLemur,
    ThreeToedSloth,
}

impl PerchedAnimal {
    pub const PARROTS: [Self; 3] = [Self::ScarletMacaw, Self::AfricanGrey, Self::Eclectus];

    pub fn occurs(self, spot: Spot) -> bool {
        RANGES
            .perched
            .iter()
            .any(|r| r.animals.contains(&self) && r.holds(spot))
    }
}

/// Skip surveying trees entirely before the first dated perch range.
pub fn has_perched_animals(age: YearsBp) -> bool {
    RANGES
        .perched
        .iter()
        .any(|r| r.areas.iter().any(|a| a.dated(age)))
}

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
    /// Optional PHYLACINE 1.2.1 range-mask key(s) in `data/ecology/phylacine_ranges.bin`.
    /// Checked for ages up to 130 ka: `Current` from 1991 CE on, `Present_natural` earlier.
    #[serde(default)]
    phylacine: Vec<String>,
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
            && ranges::any(&self.areas, s.age, s.lat, s.lon)
            && (self.phylacine.is_empty()
                || super::phylacine::allows_any(&self.phylacine, s.age, s.lat, s.lon))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tables {
    #[serde(rename = "about")]
    _about: String,
    regions: BTreeMap<String, Vec<Area>>,
    perched: Vec<Rule<PerchedAnimal>>,
    /// Every matching row adds its animals, in table order.
    pub modern: Vec<Rule<Animal>>,
    /// The first matching row gives the choice of animals.
    pub cenozoic: Vec<Rule<Species>>,
    /// Every matching row adds its kinds.
    pub ducks: Vec<Rule<Duck>>,
    /// Every matching row adds its kinds.
    pub hippos: Vec<Rule<Hippo>>,
    /// Every matching row adds its kinds.
    pub monkeys: Vec<Rule<Monkey>>,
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
    pub electric_eel: Vec<Area>,
    pub manatee: Vec<Area>,
    pub platypus: Vec<Area>,
    pub firefly_squid: Vec<Area>,
}

impl Tables {
    /// Polar bear range intersected with PHYLACINE `Ursus_maritimus` (≤ 130 ka).
    pub fn polar_bear_at(&self, age: YearsBp, lat: f64, lon: f64) -> bool {
        ranges::any(&self.polar_bear, age, lat, lon)
            && super::phylacine::allows("polar_bear", age, lat, lon)
    }

    /// Walrus range intersected with PHYLACINE `Odobenus_rosmarus` (≤ 130 ka).
    pub fn walrus_at(&self, age: YearsBp, lat: f64, lon: f64) -> bool {
        ranges::any(&self.walrus, age, lat, lon)
            && super::phylacine::allows("walrus", age, lat, lon)
    }

    /// Manatee range intersected with PHYLACINE `Trichechus` spp. (≤ 130 ka;
    /// Atlantic/Caribbean boxes prevent coarse 96.5 km spillover onto Panama's Pacific coast).
    pub fn manatee_at(&self, age: YearsBp, lat: f64, lon: f64) -> bool {
        ranges::any(&self.manatee, age, lat, lon)
            && super::phylacine::allows("manatee", age, lat, lon)
    }
}

pub fn load(json: &str) -> Result<Tables, ReadError> {
    let mut t: Tables = serde_json::from_str(json)?;
    let regions = std::mem::take(&mut t.regions);
    let resolve = |name: &str, areas: &mut Vec<Area>, wanted: &mut Vec<String>, keys: &[String]| {
        for region in wanted.drain(..) {
            let shared = regions.get(&region).ok_or_else(|| {
                Fault::Unknown {
                    field: "region",
                    name: region.clone(),
                }
                .at(name)
            })?;
            areas.extend(shared.iter().cloned());
        }
        for key in keys {
            if !super::phylacine::has_key(key) {
                return Err(Fault::Unknown {
                    field: "phylacine",
                    name: key.clone(),
                }
                .at(name));
            }
        }
        Ok::<_, ReadError>(())
    };
    for (i, r) in t.perched.iter_mut().enumerate() {
        resolve(
            &format!("perched[{i}]"),
            &mut r.areas,
            &mut r.regions,
            &r.phylacine,
        )?;
    }
    for (i, r) in t.modern.iter_mut().enumerate() {
        resolve(
            &format!("modern[{i}]"),
            &mut r.areas,
            &mut r.regions,
            &r.phylacine,
        )?;
        // Undated mammals and reptiles retain the recent table's default window.
        // A dated range can extend further back without a second cutoff in choose().
        for area in &mut r.areas {
            if area.since.is_none()
                && r.animals
                    .iter()
                    .any(|a| matches!(a, Animal::Ostrich | Animal::Emu | Animal::Peacock))
            {
                return Err(Fault::Missing("since").at(format_args!("modern[{i}]")));
            }
            area.since.get_or_insert(super::RECENT_MAX_YEARS);
        }
    }
    for (i, r) in t.cenozoic.iter_mut().enumerate() {
        resolve(
            &format!("cenozoic[{i}]"),
            &mut r.areas,
            &mut r.regions,
            &r.phylacine,
        )?;
    }
    for (i, r) in t.ducks.iter_mut().enumerate() {
        resolve(
            &format!("ducks[{i}]"),
            &mut r.areas,
            &mut r.regions,
            &r.phylacine,
        )?;
    }
    for (i, r) in t.hippos.iter_mut().enumerate() {
        resolve(
            &format!("hippos[{i}]"),
            &mut r.areas,
            &mut r.regions,
            &r.phylacine,
        )?;
    }
    for (i, r) in t.monkeys.iter_mut().enumerate() {
        resolve(
            &format!("monkeys[{i}]"),
            &mut r.areas,
            &mut r.regions,
            &r.phylacine,
        )?;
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
            ("electric_eel", &t.electric_eel),
            ("manatee", &t.manatee),
            ("platypus", &t.platypus),
            ("firefly_squid", &t.firefly_squid),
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
        for (i, r) in t.ducks.iter().enumerate() {
            assert!(!r.areas.is_empty() && !r.animals.is_empty(), "ducks[{i}]");
            ranges::check_all(&format!("ducks[{i}]"), &r.areas).unwrap();
        }
        for (i, r) in t.hippos.iter().enumerate() {
            assert!(!r.areas.is_empty() && !r.animals.is_empty(), "hippos[{i}]");
            ranges::check_all(&format!("hippos[{i}]"), &r.areas).unwrap();
        }
        for (i, r) in t.monkeys.iter().enumerate() {
            assert!(!r.areas.is_empty() && !r.animals.is_empty(), "monkeys[{i}]");
            ranges::check_all(&format!("monkeys[{i}]"), &r.areas).unwrap();
        }
    }

    #[test]
    fn all_wild_bird_ranges_have_dates() {
        use super::super::{cenozoic::Species, modern::Animal};
        let dated = |areas: &[Area]| {
            assert!(!areas.is_empty() && areas.iter().all(|a| a.since.is_some()));
        };
        for r in &RANGES.perched {
            assert!(!r.animals.is_empty());
            ranges::check_all("perched", &r.areas).unwrap();
            dated(&r.areas);
        }
        for r in &RANGES.modern {
            if r.animals
                .iter()
                .any(|a| matches!(a, Animal::Ostrich | Animal::Emu | Animal::Peacock))
            {
                dated(&r.areas);
            }
        }
        for r in &RANGES.cenozoic {
            if r.animals
                .iter()
                .any(|a| matches!(a, Species::Gastornis | Species::TerrorBird))
            {
                dated(&r.areas);
                assert!(r.areas.iter().all(|a| a.until.is_some()));
            }
        }
        for area in RANGES.ducks.iter().flat_map(|r| &r.areas) {
            assert!(area.since.is_some() || area.since_ce.is_some(), "{area:?}");
        }
        dated(&RANGES.penguin);
        dated(&RANGES.dodo);
    }

    #[test]
    fn perched_birds_follow_dispersal_fossils_and_extinction() {
        use crate::vegetation::continent::continent_of_present;
        use PerchedAnimal::*;
        let at = |bird: PerchedAnimal, age, lat, lon| {
            bird.occurs(Spot {
                age: YearsBp(age),
                lat,
                lon,
                continent: continent_of_present(lat, lon),
                biome: BiomeClass::TemperateBroadleaf,
                elevation: 10.,
            })
        };
        assert!(!has_perched_animals(YearsBp(50e6)));
        assert!(has_perched_animals(YearsBp(35e6)));
        for (bird, since, lat, lon) in [
            (Songbird, 35e6, -33., 150.),
            (Songbird, 27e6, 24., 106.),
            (Songbird, 20e6, 62., 27.),
            (Songbird, 15e6, 40., -90.),
            (Songbird, 10e6, -20., -50.),
            (Songbird, 5e6, 21., -157.),
            (Raptor, 25e6, -28., 137.),
            (Raptor, 20e6, 62., 27.),
            (Raptor, 10e6, -2., 35.),
            (BaldEagle, 125000., 29., -82.),
            (BaldEagle, 12000., 60., -134.),
        ] {
            assert!(at(bird, since, lat, lon), "{bird:?} at {lat}, {lon}");
            assert!(
                !at(bird, since + 1., lat, lon),
                "{bird:?} too early at {lat}, {lon}"
            );
        }
        assert!(at(Raptor, YearsBp::of_year(1500).0, -44., 171.));
        assert!(!at(Raptor, YearsBp::of_year(1501).0, -44., 171.));
        assert!(!at(Raptor, 1000., -38., 176.));
        assert!(!at(Raptor, 0., 21., -157.));
        assert!(!at(BaldEagle, 0., 62., 27.));
        for bird in [Songbird, Raptor, BaldEagle] {
            assert!(!at(bird, 0., -75., 0.));
        }
    }

    #[test]
    fn tree_mammals_have_distinct_recent_ranges() {
        use BiomeClass::*;
        use PerchedAnimal::*;
        let cases = [
            (CommonMarmoset, -4., -39., MonsoonSavanna),
            (RingTailedLemur, -23., 44., Steppe),
            (Koala, -33., 151., TemperateBroadleaf),
            (ThreeToedSloth, -3., -60., TropicalRainforest),
            (ThreeToedSloth, 10., -84., TropicalRainforest),
        ];
        for (species, lat, lon, biome) in cases {
            let spot = Spot {
                age: YearsBp(21000.),
                lat,
                lon,
                biome,
                continent: crate::vegetation::continent::continent_of_present(lat, lon),
                elevation: 300.,
            };
            for (candidate, ..) in cases {
                assert_eq!(candidate.occurs(spot), candidate == species);
            }
            assert!(species.occurs(Spot {
                age: YearsBp(0.),
                ..spot
            }));
            assert!(!species.occurs(Spot {
                age: YearsBp(21001.),
                ..spot
            }));
            assert!(!species.occurs(Spot {
                biome: IceCap,
                ..spot
            }));
        }
    }

    /// The koalas of Victoria's wet forests, whose climate is a temperate rainforest's.
    #[test]
    fn koalas_live_in_the_wet_forests_too() {
        assert!(PerchedAnimal::Koala.occurs(Spot {
            age: YearsBp(0.),
            lat: -37.7,
            lon: 145.7,
            biome: BiomeClass::TemperateRainforest,
            continent: Continent::Australia,
            elevation: 300.,
        }));
    }

    /// Between the 10,000 and 21,000-year snapshots the slider also stops at 11,085 and 11,995:
    /// no animal shows before and after them in a place and is missing at them.
    #[test]
    fn no_animal_vanishes_and_returns_between_the_recent_stops() {
        let stops = crate::deep_time::StopCatalog::shipped().stops();
        let ages: Vec<YearsBp> = (stops.iter().map(|s| s.age))
            .filter(|a| a.0 <= crate::fauna::RECENT_MAX_YEARS)
            .collect();
        assert!(
            ages.iter()
                .filter(|a| (10_001.0..20_999.0).contains(&a.0))
                .count()
                >= 2
        );
        fn gaps<K: PartialEq + std::fmt::Debug>(rows: &[Rule<K>], ages: &[YearsBp]) {
            for animal in rows.iter().flat_map(|r| &r.animals) {
                let own: Vec<_> = rows.iter().filter(|r| r.animals.contains(animal)).collect();
                for area in own.iter().flat_map(|r| &r.areas) {
                    let (lat, lon) = (
                        0.5 * (area.lat[0] + area.lat[1]),
                        0.5 * (area.lon[0] + area.lon[1]),
                    );
                    let there: Vec<bool> = ages
                        .iter()
                        .map(|&age| own.iter().any(|r| ranges::any(&r.areas, age, lat, lon)))
                        .collect();
                    let changes = there.windows(2).filter(|w| w[0] != w[1]).count();
                    let ends =
                        usize::from(*there.first().unwrap()) + usize::from(*there.last().unwrap());
                    assert!(
                        changes + ends <= 2,
                        "{animal:?} at {lat}, {lon} comes and goes: {there:?}"
                    );
                }
            }
        }
        gaps(&RANGES.perched, &ages);
        gaps(&RANGES.modern, &ages);
        gaps(&RANGES.cenozoic, &ages);
        gaps(&RANGES.ducks, &ages);
    }

    #[test]
    fn ice_age_animals_keep_their_dates_at_the_stops_before_ten_thousand_years() {
        use BiomeClass::*;
        let held = |animal: Species, years: f64, lat: f64, lon: f64, biome| {
            let spot = Spot {
                age: YearsBp(years),
                lat,
                lon,
                biome,
                continent: crate::vegetation::continent::continent_of_present(lat, lon),
                elevation: 300.,
            };
            (RANGES.cenozoic.iter().find(|r| r.holds(spot)))
                .is_some_and(|r| r.animals.contains(&animal))
        };
        for years in [10_000., 11_085., 11_995.] {
            // The plains' bison, and the last mammoths of the Siberian coast.
            assert!(held(Species::Bison, years, 40., -100., Steppe), "{years}");
            assert!(held(Species::Woolly, years, 73., 120., Tundra), "{years}");
            // North America's mammoths and mastodons are gone.
            assert!(!held(
                Species::Mastodon,
                years,
                40.,
                -80.,
                TemperateBroadleaf
            ));
        }
        // South America's ground sloths outlast them a little.
        assert!(held(Species::GroundSloth, 11_995., -36., -61., Steppe));
        assert!(!held(Species::GroundSloth, 11_085., -36., -61., Steppe));
    }

    #[test]
    fn scops_owls_need_recent_african_woodland() {
        use PerchedAnimal::AfricanScopsOwl as owl;
        let spot = Spot {
            age: YearsBp(21000.),
            lat: -19.,
            lon: 29.,
            continent: Continent::Africa,
            biome: BiomeClass::MonsoonSavanna,
            elevation: 1200.,
        };
        assert!(owl.occurs(spot));
        assert!(owl.occurs(Spot {
            age: YearsBp(0.),
            lat: 12.,
            lon: -5.,
            biome: BiomeClass::Steppe,
            ..spot
        }));
        assert!(!owl.occurs(Spot {
            age: YearsBp(21001.),
            ..spot
        }));
        assert!(!owl.occurs(Spot {
            biome: BiomeClass::TropicalRainforest,
            ..spot
        }));
        assert!(!owl.occurs(Spot { lon: 47., ..spot }));
        assert!(!owl.occurs(Spot { lat: 32., ..spot }));
    }

    #[test]
    fn parrots_require_their_own_dated_forests() {
        use PerchedAnimal::*;
        for (lat, lon, bird) in [
            (-3., -60., ScarletMacaw),
            (16., -91., ScarletMacaw),
            (0., 22., AfricanGrey),
            (-6., 144., Eclectus),
            (-13., 143., Eclectus),
        ] {
            let spot = Spot {
                age: YearsBp(21000.),
                lat,
                lon,
                continent: crate::vegetation::continent::continent_of_present(lat, lon),
                biome: BiomeClass::TropicalRainforest,
                elevation: 120.,
            };
            for candidate in PerchedAnimal::PARROTS {
                assert_eq!(candidate.occurs(spot), candidate == bird);
                assert!(!candidate.occurs(Spot {
                    age: YearsBp(21001.),
                    ..spot
                }));
                assert!(!candidate.occurs(Spot {
                    biome: BiomeClass::Boreal,
                    ..spot
                }));
            }
        }
    }

    #[test]
    fn unknown_regions_and_keys_are_refused() {
        let table = include_str!("../../../../data/ecology/animals.json");
        let typo = table.replacen("\"african_savanna\"]", "\"african_savana\"]", 1);
        assert!(
            load(&typo)
                .err()
                .unwrap()
                .to_string()
                .contains("african_savana")
        );
        let key = table.replacen("\"biomes\"", "\"biome\"", 1);
        assert!(load(&key).is_err());
        let bad_mask = table.replacen("\"common_marmoset\"", "\"nonexistent_mammal\"", 1);
        assert!(
            load(&bad_mask)
                .err()
                .unwrap()
                .to_string()
                .contains("nonexistent_mammal")
        );
    }
}
