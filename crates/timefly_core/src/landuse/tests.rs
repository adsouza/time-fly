use std::sync::Arc;

use proptest::prelude::*;

use super::*;
use crate::geo::latlon_to_geo;

/// A land-use grid `width` × `width / 2` cells, every cell `fill`.
fn grid(width: u32, fill: [u8; 4]) -> Grid {
    let height = width / 2;
    Grid {
        kind: GridKind::LatLon,
        dtype: DType::U8,
        channels: 4,
        width,
        height,
        data: fill.repeat((width * height) as usize),
    }
}

fn set(g: &mut Grid, row: u32, col: u32, value: [u8; 4]) {
    let at = ((row * g.width + col) * 4) as usize;
    g.data[at..at + 4].copy_from_slice(&value);
}

/// The centre of a cell of an 8 × 4 grid (45° cells).
fn centre(row: u32, col: u32) -> GeoDir {
    latlon_to_geo(
        90.0 - 45.0 * (f64::from(row) + 0.5),
        -180.0 + 45.0 * (f64::from(col) + 0.5),
    )
}

/// Two steps (1,000 and 2,000 years), both loaded.
fn two_steps(young: Grid, old: Grid) -> LandUseSteps {
    let mut s = LandUseSteps::new(&[YearsBp(2000.0), YearsBp(1000.0)], DEFAULT_DENSITY_SCALE);
    assert!(s.insert(YearsBp(1000.0), Arc::new(young)));
    assert!(s.insert(YearsBp(2000.0), Arc::new(old)));
    s
}

fn arrival() -> &'static Arrival {
    Arrival::shipped()
}

#[test]
fn unknown_is_not_zero() {
    let mut g = grid(8, [0, 0, 0, 0]);
    set(&mut g, 1, 2, [255; 4]);
    let s = two_steps(g.clone(), g);
    let unknown = sample(&s, arrival(), centre(1, 2), YearsBp(1000.0));
    assert_eq!(unknown.density_per_km2, None);
    assert_eq!(unknown.cropland, None);
    assert_eq!(clearing(&unknown), None);
    let zero = sample(&s, arrival(), centre(2, 5), YearsBp(1000.0));
    assert_eq!(zero.density_per_km2, Some(0.0));
    assert_eq!(zero.cropland, Some(0.0));
    assert_eq!(clearing(&zero), Some(0.0));
}

#[test]
fn exact_at_a_step() {
    let young = grid(8, [40, 127, 0, 0]);
    let old = grid(8, [80, 254, 0, 0]);
    let s = two_steps(young, old);
    let at = sample(&s, arrival(), centre(1, 3), YearsBp(1000.0));
    assert!((at.density_per_km2.unwrap() - 9.0).abs() < 1e-3, "{at:?}");
    assert!((at.cropland.unwrap() - 0.5).abs() < 1e-6);
    let old = sample(&s, arrival(), centre(1, 3), YearsBp(2000.0));
    assert!((old.density_per_km2.unwrap() - 99.0).abs() < 1e-2);
    assert_eq!(old.cropland, Some(1.0));
}

#[test]
fn interpolates_between_steps() {
    let s = two_steps(grid(8, [0, 0, 0, 0]), grid(8, [0, 254, 127, 0]));
    let mid = sample(&s, arrival(), centre(1, 3), YearsBp(1500.0));
    assert!((mid.cropland.unwrap() - 0.5).abs() < 1e-6, "{mid:?}");
    assert!((mid.pasture.unwrap() - 0.25).abs() < 1e-6);
    assert_eq!(
        s.needed(YearsBp(1500.0)),
        vec![YearsBp(1000.0), YearsBp(2000.0)]
    );
    assert_eq!(s.needed(YearsBp(1000.0)), vec![YearsBp(1000.0)]);
    // Younger than every step: the youngest stands.
    let now = sample(&s, arrival(), centre(1, 3), YearsBp(0.0));
    assert_eq!(now.cropland, Some(0.0));
}

#[test]
fn built_up_holds_the_smaller_step_until_the_footprints_end() {
    // Steps 1600 and 1900 CE, as shipped: a city that grew in between isn't half built at 1776.
    let (y1600, y1900) = (YearsBp::of_year(1600), YearsBp::of_year(1900));
    let mut s = LandUseSteps::new(&[y1600, y1900], DEFAULT_DENSITY_SCALE);
    assert!(s.insert(y1900, Arc::new(grid(8, [0, 0, 0, 254]))));
    assert!(s.insert(y1600, Arc::new(grid(8, [0, 254, 0, 0]))));
    let at = sample(&s, arrival(), centre(1, 3), YearsBp::of_year(1776));
    assert_eq!(at.built, Some(0.0), "{at:?}");
    // Other channels still blend.
    assert!(
        at.cropland.unwrap() > 0.3 && at.cropland.unwrap() < 0.7,
        "{at:?}"
    );
    // From the year the footprints stop, built-up blends like the rest.
    let (y1950, y2000) = (YearsBp::of_year(1950), YearsBp::of_year(2000));
    let mut s = LandUseSteps::new(&[y1950, y2000], DEFAULT_DENSITY_SCALE);
    assert!(s.insert(y2000, Arc::new(grid(8, [0, 0, 0, 254]))));
    assert!(s.insert(y1950, Arc::new(grid(8, [0, 0, 0, 0]))));
    let at = sample(&s, arrival(), centre(1, 3), YearsBp::of_year(1975));
    assert!((at.built.unwrap() - 0.5).abs() < 1e-6, "{at:?}");
}

#[test]
fn a_channel_unknown_in_either_step_is_unknown() {
    let mut old = grid(8, [0, 254, 0, 0]);
    set(&mut old, 1, 3, [255; 4]);
    let s = two_steps(grid(8, [0, 0, 0, 0]), old);
    assert_eq!(
        sample(&s, arrival(), centre(1, 3), YearsBp(1500.0)).cropland,
        None
    );
}

#[test]
fn an_unloaded_step_reads_as_unknown() {
    let mut s = LandUseSteps::new(&[YearsBp(1000.0), YearsBp(2000.0)], 40.0);
    assert!(s.insert(YearsBp(1000.0), Arc::new(grid(8, [0, 254, 0, 0]))));
    let half = sample(&s, arrival(), centre(1, 3), YearsBp(1500.0));
    assert_eq!(half.cropland, None);
    assert_eq!(
        sample(&s, arrival(), centre(1, 3), YearsBp(1000.0)).cropland,
        Some(1.0)
    );
    s.remove(YearsBp(1000.0));
    assert!(!s.loaded(YearsBp(1000.0)));
    // Not a step, or not a land-use grid: refused.
    assert!(!s.insert(YearsBp(1234.0), Arc::new(grid(8, [0; 4]))));
    let mut wrong = grid(8, [0; 4]);
    wrong.channels = 2;
    assert!(!s.insert(YearsBp(1000.0), Arc::new(wrong)));
}

#[test]
fn bilinear_leaves_out_unknown_neighbours() {
    // A coast: the cell to the east is ocean. Near the shared edge the value stays the land's.
    let mut g = grid(8, [0, 100, 0, 0]);
    set(&mut g, 1, 4, [255; 4]);
    let s = two_steps(g.clone(), g);
    let near_edge = latlon_to_geo(22.5, -1.0);
    assert_eq!(
        sample(&s, arrival(), near_edge, YearsBp(1000.0)).cropland,
        Some(100.0 / SHARE_SCALE)
    );
    assert_eq!(
        sample(&s, arrival(), latlon_to_geo(22.5, 1.0), YearsBp(1000.0)).cropland,
        None
    );
}

#[test]
fn before_hyde_only_presence() {
    // HYDE starts at 10,000 BCE, 12,025 game years.
    let mut s = LandUseSteps::new(&[YearsBp(1000.0), YearsBp(12_025.0)], 40.0);
    s.insert(YearsBp(1000.0), Arc::new(grid(8, [40, 127, 0, 0])));
    s.insert(YearsBp(12_025.0), Arc::new(grid(8, [40, 127, 0, 0])));
    let mohenjo = latlon_to_geo(27.33, 68.14);
    let before = sample(&s, arrival(), mohenjo, YearsBp(12_500.0));
    assert_eq!(before.density_per_km2, None);
    assert_eq!(before.cropland, None);
    assert_eq!(before.pasture, None);
    assert_eq!(before.inhabited, Some(true));
    assert!(
        sample(&s, arrival(), mohenjo, YearsBp(12_000.0))
            .cropland
            .is_some()
    );
}

#[test]
fn no_one_in_the_americas_before_arrival() {
    let lima = latlon_to_geo(-12.05, -77.04);
    assert_eq!(arrival().inhabited(lima, YearsBp(24_000.0)), Some(false));
    assert_eq!(arrival().inhabited(lima, YearsBp(23_025.0)), Some(true));
    assert_eq!(arrival().inhabited(lima, YearsBp(5_000.0)), Some(true));
    assert_eq!(arrival().landmass_at(lima).unwrap().id, "americas");
}

#[test]
fn new_zealand_empty_before_1280_ce() {
    let auckland = latlon_to_geo(-36.85, 174.76);
    // 1279 CE is 747 years ago, 1280 CE 746.
    assert_eq!(arrival().inhabited(auckland, YearsBp(747.0)), Some(false));
    assert_eq!(arrival().inhabited(auckland, YearsBp(746.0)), Some(true));
    assert_eq!(arrival().inhabited(auckland, YearsBp(0.0)), Some(true));
}

#[test]
fn africa_inhabited_at_1ma_but_not_3ma() {
    let olduvai = latlon_to_geo(-2.99, 35.35);
    assert_eq!(
        arrival().inhabited(olduvai, YearsBp(1_000_000.0)),
        Some(true)
    );
    assert_eq!(
        arrival().inhabited(olduvai, YearsBp(3_000_000.0)),
        Some(false)
    );
}

#[test]
fn the_open_ocean_and_antarctica_are_unknown() {
    for (lat, lon) in [(-45.0, -20.0), (0.0, -140.0), (-80.0, 0.0)] {
        assert_eq!(
            arrival().inhabited(latlon_to_geo(lat, lon), YearsBp(0.0)),
            None,
            "{lat}, {lon}"
        );
    }
}

#[test]
fn the_shipped_arrival_table_matches_the_core() {
    let ids: Vec<&str> = arrival()
        .landmasses()
        .iter()
        .map(|m| m.id.as_str())
        .collect();
    assert_eq!(ids.len(), 16, "{ids:?}");
    for (lat, lon, id) in [
        (30.0, 31.2, "africa"),
        (27.33, 68.14, "eurasia"),
        (35.7, 139.7, "japan"),
        (-33.9, 151.2, "sahul"),
        (64.1, -21.9, "iceland"),
        (21.3, -157.9, "hawaii"),
        (71.2, -179.5, "arctic-eurasia"),
        (71.1, 25.8, "arctic-eurasia"),
        (71.3, -156.8, "arctic-alaska"),
        (69.1, -105.1, "arctic-canada"),
        (66.4, 112.3, "eurasia"),
        (64.5, -165.4, "americas"),
    ] {
        assert_eq!(
            arrival()
                .landmass_at(latlon_to_geo(lat, lon))
                .map(|m| m.id.as_str()),
            Some(id),
            "{lat}, {lon}"
        );
    }
}

#[test]
fn bad_tables_are_refused() {
    let one = |id: &str, age: f64| {
        format!(
            r#"{{"id":"{id}","name":"n","age_years":{age},"year_text":"t","source":"s","polygons":[[[0,0],[0,1],[1,1]]]}}"#
        )
    };
    let table = |items: &[String]| format!(r#"{{"landmasses":[{}]}}"#, items.join(","));
    assert!(Arrival::from_json(&table(&[one("a", 10.0)])).is_ok());
    assert!(matches!(
        Arrival::from_json(&table(&[one("a", 10.0), one("a", 20.0)])),
        Err(ArrivalError::Duplicate(_))
    ));
    assert!(Arrival::from_json(&table(&[one("a", 0.0)])).is_err());
    assert!(Arrival::from_json("{}").is_err());
    assert!(Arrival::from_json("not json").is_err());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(64)))]

    /// Shares stay in [0, 1], and every value lies between the bracketing steps' own.
    #[test]
    fn interpolation_stays_between_the_steps(
        young in prop::array::uniform4(0u8..255),
        old in prop::array::uniform4(0u8..255),
        t in 0.0f64..=1.0,
        lat in -89.0f64..89.0,
        lon in -180.0f64..180.0,
    ) {
        let s = two_steps(grid(8, young), grid(8, old));
        let geo = latlon_to_geo(lat, lon);
        let at = |age| sample(&s, arrival(), geo, YearsBp(age));
        let (a, b, m) = (at(1000.0), at(2000.0), at(1000.0 + 1000.0 * t));
        for (va, vb, vm) in [
            (a.cropland, b.cropland, m.cropland),
            (a.pasture, b.pasture, m.pasture),
            (a.built, b.built, m.built),
            (a.density_per_km2, b.density_per_km2, m.density_per_km2),
        ] {
            let (va, vb, vm) = (va.unwrap(), vb.unwrap(), vm.unwrap());
            prop_assert!(vm >= va.min(vb) - 1e-4 && vm <= va.max(vb) + 1e-4);
        }
        for share in [m.cropland, m.pasture, m.built] {
            let v = share.unwrap();
            prop_assert!((0.0..=1.0).contains(&v));
        }
        prop_assert!(clearing(&m).unwrap() <= 1.0);
    }
}
