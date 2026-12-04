//! The committed HYDE 3.3 land use (`crates/timefly/assets/landuse/`, ruling R21) read through the
//! core query (M5 plan, Task 8): the Indus valley is farmed and peopled in 2260 BCE, the open sea
//! is unknown, the Americas hold no farms before people arrived, and KK09's floor clears medieval
//! England and Roman Campania (data/README.md, Clearing floor).

use std::path::PathBuf;
use std::sync::Arc;

use timefly_core::deep_time::YearsBp;
use timefly_core::formats::read_tfgrid;
use timefly_core::geo::latlon_to_geo;
use timefly_core::landuse::{Arrival, LandUseSteps, clearing, sample, values};

fn landuse_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/landuse")
}

/// Every committed step, loaded.
fn committed_steps() -> LandUseSteps {
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(landuse_dir().join("manifest.json")).unwrap())
            .unwrap();
    let entries = manifest["steps"].as_array().unwrap();
    let ages: Vec<YearsBp> = entries
        .iter()
        .map(|s| YearsBp(s["age_years"].as_f64().unwrap()))
        .collect();
    let scale = manifest["density_scale"].as_f64().unwrap() as f32;
    let mut steps = LandUseSteps::new(&ages, scale);
    for (entry, age) in entries.iter().zip(&ages) {
        let bytes = std::fs::read(landuse_dir().join(entry["file"].as_str().unwrap())).unwrap();
        assert!(steps.insert(*age, Arc::new(read_tfgrid(&bytes).unwrap())));
    }
    steps
}

/// 2260 BCE: the slice's stop (R1).
const MATURE_HARAPPAN: YearsBp = YearsBp(4285.0);

/// HYDE peoples the Indus plain in 2260 BCE and farms some of it, though thinly: its cropland
/// near Mohenjo-daro is still zero at 3000 BCE and a few cells' worth at 2000 BCE (which is why
/// settlements floor HYDE's density where people farm, ruling R22).
#[test]
fn the_indus_valley_is_peopled_and_farmed_in_2260_bce() {
    let steps = committed_steps();
    assert!(steps.ready(MATURE_HARAPPAN));
    for (name, lat, lon) in [("Mohenjo-daro", 27.33, 68.14), ("Harappa", 30.63, 72.86)] {
        let s = sample(
            &steps,
            Arrival::shipped(),
            latlon_to_geo(lat, lon),
            MATURE_HARAPPAN,
        );
        assert!(s.cropland.is_some(), "{name}: land use is known: {s:?}");
        let density = s
            .density_per_km2
            .expect("density is known on the Indus plain");
        assert!(density > 1.0, "{name}: {s:?}");
        assert_eq!(s.inhabited, Some(true), "{name}");
        // Some cropland within a degree.
        let farmed = (-4..=4)
            .flat_map(|i| (-4..=4).map(move |j| (i, j)))
            .filter_map(|(i, j)| {
                let g = latlon_to_geo(lat + f64::from(i) * 0.25, lon + f64::from(j) * 0.25);
                values(&steps, g, MATURE_HARAPPAN).cropland
            })
            .fold(0.0f32, f32::max);
        assert!(farmed > 0.0, "{name}: no cropland within a degree");
    }
}

#[test]
fn the_open_sea_is_unknown_not_empty() {
    let steps = committed_steps();
    let s = values(&steps, latlon_to_geo(-30.0, -140.0), YearsBp(0.0));
    assert_eq!(s.cropland, None, "{s:?}");
    assert_eq!(s.density_per_km2, None, "{s:?}");
}

#[test]
fn no_farms_in_the_americas_at_10000_bce_but_farms_today() {
    let steps = committed_steps();
    let iowa = latlon_to_geo(42.0, -93.5);
    let early = values(&steps, iowa, YearsBp(12_025.0));
    assert!(early.cropland.is_none_or(|c| c < 0.01), "{early:?}");
    let today = values(&steps, iowa, YearsBp(3.0));
    assert!(today.cropland.unwrap() > 0.3, "{today:?}");
}

/// HYDE alone left Cambridgeshire at 1300 CE about 70% wooded and the plain by Pompeii at 79 CE
/// mostly wild; KK09's floor has both mostly cleared, as pollen records do.
#[test]
fn medieval_england_and_roman_campania_are_mostly_cleared() {
    let steps = committed_steps();
    for (name, lat, lon, age) in [
        ("Cambridge, 1300 CE", 52.194, 0.146, 726.0),
        ("Pompeii, 79 CE", 40.751, 14.482, 1947.0),
        ("Paris basin, 1300 CE", 48.8, 2.3, 726.0),
    ] {
        let s = values(&steps, latlon_to_geo(lat, lon), YearsBp(age));
        let cleared = clearing(&s).expect("land use is known there");
        assert!(cleared > 0.6, "{name}: cleared {cleared}: {s:?}");
        assert!(s.cropland.unwrap() > 0.3, "{name}: {s:?}");
    }
}
