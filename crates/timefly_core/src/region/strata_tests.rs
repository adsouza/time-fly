use super::*;
use crate::deep_time::YearsBp;
use crate::region::{APRON_RES, APRON_SIZE_M, REGION_SIZE_M};

#[test]
fn the_shipped_zones_parse() {
    let ids: Vec<&str> = shipped().iter().map(|z| z.id.as_str()).collect();
    for id in ["grand-canyon", "canyonlands", "hells-canyon", "verdon"] {
        assert!(ids.contains(&id), "{id} in {ids:?}");
    }
    let gc = shipped().iter().find(|z| z.id == "grand-canyon").unwrap();
    // Kaibab Limestone down to the Vishnu basement.
    assert!((gc.period_m() - 1_170.0).abs() < 1e-3, "{}", gc.period_m());
}

#[test]
fn a_bad_table_is_refused() {
    let table = |unit: &str, extra: &str| {
        format!(
            r#"{{"comment": "", "zones": [{{"id": "z", "box": [0, 0, 1, 1], "feather_m": 1000,
            "warp_m": 10, "basement": [0, 0, 0], {extra} "units": [{unit}]}}]}}"#
        )
    };
    let good = r#"{"thickness_m": 50, "cliff": 0.5, "run": 0.1, "cliff_rgb": [0.5, 0.4, 0.3], "slope_rgb": [0.3, 0.2, 0.1]}"#;
    assert!(parse(&table(good, "")).is_ok());
    assert!(parse(&table(good, r#""repeat_to_m": 150,"#)).is_ok());
    // Not a whole number of repeats.
    assert!(parse(&table(good, r#""repeat_to_m": 120,"#)).is_err());
    // The cliff's run must be smaller than its height share.
    assert!(parse(&table(&good.replace("0.1,", "0.6,"), "")).is_err());
    assert!(parse(&table(&good.replace("0.5, 0.4", "1.5, 0.4"), "")).is_err());
    assert!(parse(&table(&good.replace("50", "-50"), "")).is_err());
    assert!(parse(&table(good, r#""spare": 1,"#)).is_err());
}

/// A region at `[lat, lon]` at `years` before present whose ground is `f(x, z)`.
fn grid(lat: f64, lon: f64, years: f64, f: fn(f64, f64) -> f32) -> RegionGrid {
    let spec = RegionSpec {
        inner_res: 257,
        apron_res: APRON_RES,
        ..RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(years), 1)
    };
    let field = |res: u32, size: f64| {
        let n = res as usize;
        let s = size / (n - 1) as f64;
        let h = (0..n * n)
            .map(|i| {
                f(
                    -size / 2.0 + (i % n) as f64 * s,
                    -size / 2.0 + (i / n) as f64 * s,
                )
            })
            .collect();
        Field::dry(res, size, h, vec![[0; 4]; n * n])
    };
    RegionGrid {
        spec,
        inner: field(257, REGION_SIZE_M),
        apron: field(APRON_RES, APRON_SIZE_M),
        boulders: vec![],
    }
}

#[test]
fn the_grand_canyon_zone_is_laid_in_todays_eras_only() {
    // A plateau at 2,100 m with a trench 1,300 m deep along z = 0.
    let ground = |_: f64, z: f64| if z.abs() < 3_000.0 { 800.0 } else { 2_100.0 };
    let mut today = grid(36.1, -112.1, 0.0, ground);
    lay(&mut today);
    let zones = today.inner.strata();
    assert_eq!(zones.len(), 1);
    let z = &zones[0];
    assert_eq!(z.id, "grand-canyon");
    // The zone stays inside the inner field's blend, and its datum is the plateau.
    let half = (REGION_SIZE_M / 2.0 - BLEND_APRON_TEXELS * today.apron.spacing_m()) as f32;
    assert!(z.rect_m.iter().all(|v| v.abs() <= half), "{:?}", z.rect_m);
    assert!((z.datum_at(0.0, 0.0) - 2_100.0).abs() < 1e-3);
    let mut ice_age = grid(36.1, -112.1, 30_000.0, ground);
    lay(&mut ice_age);
    assert!(ice_age.inner.strata().is_empty());
    let mut elsewhere = grid(48.0, 2.0, 0.0, ground);
    lay(&mut elsewhere);
    assert!(elsewhere.inner.strata().is_empty());
}

#[test]
fn the_datum_is_the_rim_plateau_read_bilinearly() {
    // Ground rising 10 m per km east: the datum at each node is the 95th percentile of the
    // window, about 0.9 × 6 km × 10 m/km above the node's own ground (this coarse test field
    // ranks whole 1.2 km texels).
    let mut g = grid(36.1, -112.1, 0.0, |x, _| (1_500.0 + x / 100.0) as f32);
    lay(&mut g);
    let z = &g.inner.strata()[0];
    for x in [-20_000.0f32, 0.0, 15_000.0] {
        let want = 1_500.0 + x / 100.0 + 54.0;
        assert!(
            (z.datum_at(x, 0.0) - want).abs() < 15.0,
            "{x}: {}",
            z.datum_at(x, 0.0)
        );
    }
}
