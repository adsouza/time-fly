//! Biome-varying mobile forager camp density, group size and shelter counts baked from D-PLACE
//! `dplace-dataset-binford` v3.3 (CC BY-NC 4.0; separate file `data/culture/forager_camps.json`).
//!
//! Kept in its own module and separate JSON table so CC BY-NC 4.0 data stays strictly separated
//! from the project's core architecture and settlement rules.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::region::biome::BiomeClass;

/// Mobile forager camp parameters for a biome (or the global mobile median when unknown).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ForagerProfile {
    pub density_per_km2: f32,
    pub camp_people: f32,
    pub shelters_min: u32,
    pub shelters_max: u32,
}

#[derive(Deserialize)]
struct RawFile {
    default: RawProfile,
    biomes: BTreeMap<String, RawProfile>,
}

#[derive(Deserialize)]
struct RawProfile {
    density_per_km2: f32,
    camp_people: f32,
    shelters_min: u32,
    shelters_max: u32,
}

struct ForagerTable {
    default: ForagerProfile,
    by_biome: [ForagerProfile; BiomeClass::ALL.len()],
}

fn biome_key(biome: BiomeClass) -> &'static str {
    match biome {
        BiomeClass::TropicalRainforest => "TropicalRainforest",
        BiomeClass::MonsoonSavanna => "MonsoonSavanna",
        BiomeClass::HotDesert => "HotDesert",
        BiomeClass::ColdDesert => "ColdDesert",
        BiomeClass::Steppe => "Steppe",
        BiomeClass::Mediterranean => "Mediterranean",
        BiomeClass::TemperateBroadleaf => "TemperateBroadleaf",
        BiomeClass::TemperateRainforest => "TemperateRainforest",
        BiomeClass::Boreal => "Boreal",
        BiomeClass::Tundra => "Tundra",
        BiomeClass::IceCap => "IceCap",
        BiomeClass::Alpine => "Alpine",
    }
}

fn validate_profile(label: &str, raw: RawProfile) -> ForagerProfile {
    assert!(
        raw.density_per_km2.is_finite() && raw.density_per_km2 > 0.0,
        "forager_camps.json {label}: invalid density_per_km2 {}",
        raw.density_per_km2
    );
    assert!(
        raw.camp_people.is_finite() && raw.camp_people > 0.0,
        "forager_camps.json {label}: invalid camp_people {}",
        raw.camp_people
    );
    assert!(
        raw.shelters_min >= 1 && raw.shelters_min <= raw.shelters_max && raw.shelters_max <= 12,
        "forager_camps.json {label}: invalid shelters range {}..={}",
        raw.shelters_min,
        raw.shelters_max
    );
    ForagerProfile {
        density_per_km2: raw.density_per_km2,
        camp_people: raw.camp_people,
        shelters_min: raw.shelters_min,
        shelters_max: raw.shelters_max,
    }
}

fn parse_table(json: &str) -> ForagerTable {
    let raw: RawFile = serde_json::from_str(json).expect("valid culture/forager_camps.json");
    assert_eq!(
        raw.biomes.len(),
        BiomeClass::ALL.len(),
        "forager_camps.json must define exactly {} biomes",
        BiomeClass::ALL.len()
    );
    let default = validate_profile("default", raw.default);
    let by_biome = BiomeClass::ALL.map(|b| {
        let key = biome_key(b);
        let entry = raw
            .biomes
            .get(key)
            .unwrap_or_else(|| panic!("forager_camps.json missing biome {key}"));
        validate_profile(
            key,
            RawProfile {
                density_per_km2: entry.density_per_km2,
                camp_people: entry.camp_people,
                shelters_min: entry.shelters_min,
                shelters_max: entry.shelters_max,
            },
        )
    });
    ForagerTable { default, by_biome }
}

fn table() -> &'static ForagerTable {
    static TABLE: OnceLock<ForagerTable> = OnceLock::new();
    TABLE.get_or_init(|| parse_table(crate::packed::packed_text!("culture/forager_camps.json")))
}

/// The baked mobile forager camp profile for `biome` (or the global mobile median if `None`).
pub fn profile(biome: Option<BiomeClass>) -> ForagerProfile {
    let t = table();
    match biome {
        Some(b) => t.by_biome[b as usize],
        None => t.default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::landuse::LandUseSample;
    use crate::region::biome::vegetation_era;
    use crate::region::grid::{Field, RegionGrid, RegionSpec};
    use crate::settlement::sites::{decide_cell, layout_radius_m};
    use crate::settlement::{
        FALLBACK_FORAGING_DENSITY, Kits, MAX_LATTICE_RADIUS_M, PEOPLE_PER_SITE, SITE_CELL_M,
        SiteInputs, SiteTile, layout, sites,
    };
    use crate::spatial::lattice_cells_salted;
    use crate::testkit::dir;

    #[test]
    fn shipped_forager_table_parses_all_biomes_in_bounds() {
        let t = table();
        assert!(t.default.density_per_km2 > 0.0);
        assert!(t.default.camp_people > 0.0);
        assert!((1..=12).contains(&t.default.shelters_min));
        assert!((t.default.shelters_min..=12).contains(&t.default.shelters_max));
        for b in BiomeClass::ALL {
            let p = profile(Some(b));
            assert!(p.density_per_km2.is_finite() && p.density_per_km2 > 0.0);
            assert!(p.camp_people.is_finite() && p.camp_people > 0.0);
            assert!(p.shelters_min >= 1 && p.shelters_min <= p.shelters_max);
            assert!(p.shelters_max <= 12);
        }
        assert_eq!(profile(None), t.default);
        assert_eq!(
            profile(Some(BiomeClass::IceCap)),
            profile(Some(BiomeClass::Tundra))
        );
        assert_eq!(
            profile(Some(BiomeClass::Alpine)),
            profile(Some(BiomeClass::Tundra))
        );
    }

    #[test]
    fn productive_biomes_exceed_arid_and_arctic_densities() {
        let tropical = profile(Some(BiomeClass::TropicalRainforest)).density_per_km2;
        let savanna = profile(Some(BiomeClass::MonsoonSavanna)).density_per_km2;
        let mediterranean = profile(Some(BiomeClass::Mediterranean)).density_per_km2;
        let temperate_rf = profile(Some(BiomeClass::TemperateRainforest)).density_per_km2;
        let steppe = profile(Some(BiomeClass::Steppe)).density_per_km2;
        let hot_desert = profile(Some(BiomeClass::HotDesert)).density_per_km2;
        let boreal = profile(Some(BiomeClass::Boreal)).density_per_km2;
        let tundra = profile(Some(BiomeClass::Tundra)).density_per_km2;

        for productive in [tropical, savanna, mediterranean, temperate_rf] {
            for sparse in [hot_desert, boreal, tundra] {
                assert!(
                    productive > sparse * 5.0,
                    "expected productive {productive} > 5 * sparse {sparse}"
                );
            }
        }
        assert!(steppe > boreal);
        assert!(steppe > tundra);
        assert!(tropical > 10.0 * tundra);
    }

    fn flat_grid(biome: BiomeClass) -> RegionGrid {
        let age = YearsBp(4285.0);
        let size_m = 120_000.0;
        let spec = RegionSpec {
            inner_res: 9,
            apron_res: 5,
            ..RegionSpec::new(dir(10.0, 10.0), age, 1)
        };
        let era = vegetation_era(age) as u8;
        let make = |res: u32, sz: f64| {
            let n = (res * res) as usize;
            Field::dry(res, sz, vec![60.0; n], vec![[biome as u8, era, 0, 0]; n])
        };
        RegionGrid {
            spec,
            inner: make(9, size_m),
            apron: make(5, size_m * 1.2),
            boulders: Vec::new(),
        }
    }

    #[test]
    fn before_and_after_camp_counts_at_fixed_biomes() {
        let biomes = [
            BiomeClass::Tundra,
            BiomeClass::Boreal,
            BiomeClass::HotDesert,
            BiomeClass::Steppe,
            BiomeClass::TemperateBroadleaf,
            BiomeClass::Mediterranean,
            BiomeClass::MonsoonSavanna,
            BiomeClass::TropicalRainforest,
        ];
        let pre_hyde = |_: crate::geo::GeoDir| LandUseSample {
            density_per_km2: None,
            cropland: None,
            pasture: None,
            built: None,
            inhabited: Some(true),
        };
        let kits = Kits::single();
        let tile = SiteTile {
            min_m: [-55_000.0, -55_000.0],
            size_m: 110_000.0,
        };
        let mut counts = Vec::new();
        for b in biomes {
            let grid = flat_grid(b);
            let basis = grid.spec.frame().basis();
            let inputs = SiteInputs {
                grid: &grid,
                hydro: None,
                landuse: &pre_hyde,
                kits: &kits,
                documented: &[],
                first_farming: None,
            };
            let p = profile(Some(b));
            let mut n_after = 0usize;
            let mut n_before = 0usize;
            let mut shelters_sum = 0u64;
            for cell in lattice_cells_salted(&basis, tile, SITE_CELL_M, sites::site_salt()) {
                let area_km2 = cell.area_m2(SITE_CELL_M) / 1e6;
                let p_before = (f64::from(FALLBACK_FORAGING_DENSITY) * area_km2
                    / f64::from(PEOPLE_PER_SITE[0]))
                .min(crate::settlement::MAX_SITE_P)
                    * 0.4;
                if crate::spatial::seed_unit(cell.seed, sites::STREAM_KEEP) < p_before {
                    n_before += 1;
                }
                if let Some(site) = decide_cell(&inputs, &basis, &cell, &[]).site {
                    n_after += 1;
                    shelters_sum += u64::from(site.buildings);
                    assert!(
                        (p.shelters_min..=p.shelters_max).contains(&site.buildings),
                        "{b:?}: buildings {} outside {}..={}",
                        site.buildings,
                        p.shelters_min,
                        p.shelters_max
                    );
                    let radius = layout_radius_m(&layout(&site));
                    assert!(
                        radius <= MAX_LATTICE_RADIUS_M,
                        "{b:?}: radius {radius} exceeds {MAX_LATTICE_RADIUS_M}"
                    );
                }
            }
            let mean_shelters = if n_after > 0 {
                shelters_sum as f64 / n_after as f64
            } else {
                0.0
            };
            println!(
                "{b:?}: before={n_before} (d={FALLBACK_FORAGING_DENSITY:.4}, ppl={}, 1..=6), \
                 after={n_after} (d={:.4}, ppl={:.1}, {}..={}, mean_shelters={mean_shelters:.2})",
                PEOPLE_PER_SITE[0],
                p.density_per_km2,
                p.camp_people,
                p.shelters_min,
                p.shelters_max
            );
            counts.push((b, n_after));
        }
        let get = |target: BiomeClass| {
            counts
                .iter()
                .find(|(b, _)| *b == target)
                .map(|&(_, c)| c)
                .unwrap()
        };
        assert!(get(BiomeClass::TropicalRainforest) > get(BiomeClass::HotDesert) * 3);
        assert!(get(BiomeClass::MonsoonSavanna) > get(BiomeClass::Tundra) * 5);
        assert!(get(BiomeClass::Mediterranean) > get(BiomeClass::Boreal) * 5);
    }
}
