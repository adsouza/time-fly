use super::*;
use crate::region::strata::{StrataUnit, StrataZone};

/// A zone 20 km a side round the origin, its datum 2,000 m, with `units` (thickness, cliff,
/// run) and a repeat depth.
pub(crate) fn zone(units: &[(f32, f32, f32)], depth: Option<f32>) -> StrataZone {
    let units: Vec<StrataUnit> = units
        .iter()
        .map(|&(t, c, r)| {
            serde_json::from_value(serde_json::json!({
                "thickness_m": t, "cliff": c, "run": r,
                "cliff_rgb": [0.9, 0.1, 0.1], "slope_rgb": [0.1, 0.9, 0.1]
            }))
            .unwrap()
        })
        .collect();
    let period = units.iter().map(|u| u.thickness_m).sum();
    StrataZone {
        id: "test".into(),
        rect_m: [-10_000.0, -10_000.0, 10_000.0, 10_000.0],
        feather_m: 2_000.0,
        warp_m: 50.0,
        depth_m: depth.unwrap_or(period),
        period_m: period,
        basement_rgb: [0.1, 0.1, 0.9],
        units,
        datum_origin_m: [-10_000.0, -10_000.0],
        datum_cell_m: 20_000.0,
        datum_cols: 2,
        datum_rows: 2,
        datum_m: vec![2_000.0; 4],
    }
}

#[test]
fn the_terrace_keeps_each_unit_boundary_and_steepens_its_cliff() {
    let z = zone(&[(160.0, 0.5, 0.1), (300.0, 0.4, 0.1)], None);
    // Unit boundaries (and the stack's top and bottom) stay put.
    for d in [0.0, 160.0, 460.0] {
        assert_eq!(terrace(&z, d, 0.3, 0.5).0, d, "{d}");
    }
    // Monotone, continuous, and the cliff drops its share over its run.
    let mut last = 0.0;
    for i in 0..=4_600 {
        let d = i as f32 * 0.1;
        let (f, slope) = terrace(&z, d, 0.3, 0.5);
        assert!(
            f >= last - 1e-3 && (f - last).abs() < 0.1 * 5.0 + 1e-3,
            "{d}: {f} after {last}"
        );
        assert!(slope > 0.0);
        last = f;
    }
    let (f, s) = terrace(&z, 8.0, 0.3, 0.5);
    assert!((f - 40.0).abs() < 1e-3 && (s - 5.0).abs() < 1e-5, "{f} {s}");
    // Outside the stack it is the identity.
    assert_eq!(terrace(&z, -5.0, 0.3, 0.5), (-5.0, 1.0));
    assert_eq!(terrace(&z, 500.0, 0.3, 0.5), (500.0, 1.0));
}

#[test]
fn coarse_quads_draw_the_wall_as_it_is() {
    // A cliff whose run is under two quads is widened; at its full share the unit is unchanged.
    let z = zone(&[(100.0, 0.5, 0.1)], None);
    for d in [5.0, 30.0, 70.0] {
        let (f, s) = terrace(&z, d, 1_000.0, 1.0);
        assert!(
            (f - d).abs() < 1e-3 && (s - 1.0).abs() < 1e-5,
            "{d}: {f} {s}"
        );
    }
    // Quads of 10 m on a 1-in-2 wall: the cliff's run share is 2 × 10 × 0.5 / 100 = 0.1.
    assert_eq!(terrace(&z, 5.0, 10.0, 0.5), terrace(&z, 5.0, 0.3, 0.5));
    assert!(terrace(&z, 5.0, 20.0, 0.5).1 < terrace(&z, 5.0, 10.0, 0.5).1);
}

#[test]
fn repeated_units_repeat_down_to_their_depth() {
    let z = zone(&[(40.0, 0.5, 0.15)], Some(120.0));
    for k in 0..3 {
        let a = 40.0 * k as f32;
        assert_eq!(
            terrace(&z, a + 10.0, 0.3, 0.5).0,
            a + terrace(&z, 10.0, 0.3, 0.5).0
        );
    }
    assert_eq!(terrace(&z, 130.0, 0.3, 0.5), (130.0, 1.0));
}

#[test]
fn the_offset_is_zero_off_the_walls_and_outside_the_zone() {
    let zones = [zone(&[(160.0, 0.5, 0.1), (300.0, 0.4, 0.1)], None)];
    let steep = [0.6, 0.0];
    let at = |x: f32, h: f32, g: [f32; 2], fade: f32| {
        strata_offset_m(
            &zones,
            x,
            0.0,
            h,
            g,
            [1 << 20, 1 << 20],
            [0.0; 2],
            fade,
            0.3,
        )
    };
    // On a steep wall inside the stack the ground moves, by less than the zone's bound.
    let moved = (0..200)
        .map(|i| at(0.0, 2_000.0 - 2.3 * i as f32, steep, 1.0))
        .fold(0.0f32, |m, o| m.max(o.abs()));
    assert!(moved > 20.0 && moved <= zones[0].max_offset_m(), "{moved}");
    // Not on flat ground, beside water, outside the zone or below the stack.
    assert_eq!(at(0.0, 1_950.0, [0.05, 0.0], 1.0), 0.0);
    assert_eq!(at(0.0, 1_950.0, steep, 0.2), 0.0);
    assert_eq!(at(12_000.0, 1_950.0, steep, 1.0), 0.0);
    assert_eq!(at(0.0, 1_000.0, steep, 1.0), 0.0);
    assert_eq!(at(0.0, 2_100.0, steep, 1.0), 0.0);
}

#[test]
fn the_rock_colour_follows_the_layers() {
    let z = zone(&[(100.0, 0.6, 0.1)], Some(200.0));
    assert_eq!(rock_rgb(&z, -1.0), None);
    assert_eq!(rock_rgb(&z, 10.0), Some([0.9, 0.1, 0.1]));
    assert_eq!(rock_rgb(&z, 70.0), Some([0.1, 0.9, 0.1]));
    assert_eq!(rock_rgb(&z, 110.0), Some([0.9, 0.1, 0.1]));
    assert_eq!(rock_rgb(&z, 250.0), Some([0.1, 0.1, 0.9]));
}
