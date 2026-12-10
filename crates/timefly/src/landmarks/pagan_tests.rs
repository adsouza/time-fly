use serde_json::json;
use timefly_core::landmarks::table::{GroundKind, shipped};

use super::*;
use crate::landmarks::models::build;

fn stage(cell: &str, extra: Value) -> Map<String, Value> {
    let mut p = json!({"site": "bagan", "cell": cell, "seed": 33, "ground_step_m": 40.0})
        .as_object()
        .unwrap()
        .clone();
    if let Value::Object(e) = extra {
        p.extend(e);
    }
    p
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flat_map(|t| t.into_iter())
        .map(|v| v.y)
        .fold(f32::MIN, f32::max)
}

fn low(m: &Model) -> f32 {
    m.triangles()
        .flat_map(|t| t.into_iter())
        .map(|v| v.y)
        .fold(f32::MAX, f32::min)
}

#[test]
fn the_site_parses_and_holds_the_survey() {
    let s = Site::named("bagan").expect("the site");
    let all: usize = s.cells.values().map(Vec::len).sum();
    assert!(all > 900, "{all} monuments");
    for (cell, rows) in &s.cells {
        for &[_, _, kind, side, height, finish] in rows {
            assert!(kind == 0.0 || kind == 1.0, "{cell}: kind {kind}");
            assert!(side > 0.0 && (3.5..=62.0).contains(&height), "{cell}");
            assert!((0.0..=2.0).contains(&finish), "{cell}");
        }
    }
    // Thatbyinnyu, the tallest, stands in Old Bagan's cell.
    let tallest = s.cells["w1n0"].iter().map(|r| r[4]).fold(0.0, f32::max);
    assert!((tallest - 61.0).abs() < 0.5, "{tallest}");
}

#[test]
fn a_cell_builds_at_every_range_with_fewer_triangles_far_off() {
    let p = stage("w1n0", json!({}));
    let full = temple_field(&p, Lod::Full).expect("built");
    let far = temple_field(&p, Lod::Far).expect("built far");
    assert!(full.triangles().count() > far.triangles().count());
    assert!(temple_field(&p, Lod::Mid).is_some());
    assert!((top(&full) - 61.0).abs() < 0.6, "{}", top(&full));
    // An unknown cell draws nothing.
    assert!(temple_field(&stage("nowhere", json!({})), Lod::Full).is_none());
}

#[test]
fn ruin_lowers_only_the_lesser_monuments() {
    let whole = temple_field(&stage("e0s1", json!({})), Lod::Full).unwrap();
    let ruined = temple_field(&stage("e0s1", json!({"ruin_share": 1.0})), Lod::Full).unwrap();
    let mass = |m: &Model| m.triangles().map(|[a, b, c]| a.y + b.y + c.y).sum::<f32>();
    assert!(mass(&ruined) < mass(&whole));
    // The great temples stand whole however many ruins lie round them.
    let great = temple_field(&stage("w1n0", json!({"ruin_share": 1.0})), Lod::Full).unwrap();
    assert!((top(&great) - 61.0).abs() < 0.6);
}

#[test]
fn each_monument_stands_on_its_own_ground() {
    // A ground grid rising 10 m from west to east lifts the monuments with it.
    let flat = temple_field(&stage("w1n0", json!({})), Lod::Far).unwrap();
    let (cols, rows) = (60, 60);
    let heights: Vec<f32> = (0..rows)
        .flat_map(|_| (0..cols).map(|i| 10.0 * i as f32 / (cols - 1) as f32))
        .collect();
    let grid = json!({"ground_grid_m": {
        "origin_m": [-1200.0, -1200.0], "step_m": 40.0, "cols": cols, "rows": rows,
        "heights_m": heights,
    }, "approach_end_m": [0.5, 3.0]});
    let raised = temple_field(&stage("w1n0", grid), Lod::Far).unwrap();
    assert!(low(&raised) > low(&flat));
    assert!(top(&raised) > top(&flat));
    // The plinths reach under the ground they stand on.
    assert!(low(&flat) <= -PLINTH_M + 1e-3);
}

#[test]
fn the_shipped_cells_build_on_fixed_ground_with_cleared_spots() {
    let entries: Vec<_> = shipped()
        .entries
        .iter()
        .filter(|e| e.group == "bagan")
        .collect();
    assert!(entries.len() >= 20, "{}", entries.len());
    let site = Site::named("bagan").unwrap();
    for e in entries {
        assert_eq!(e.ground.kind, GroundKind::Fixed, "{}", e.id);
        let spots = e.footprint.spots_m.as_ref().expect("cleared spots");
        let [l, w] = e.footprint.rect;
        for s in &e.stages {
            let cell = s.params["cell"].as_str().unwrap();
            assert_eq!(spots.len(), site.cells[cell].len(), "{}", e.id);
            let m = build(&s.model, &s.params, Lod::Full).expect("builds");
            // Every monument lies within the footprint.
            for v in m.triangles().flat_map(|t| t.into_iter()) {
                assert!(
                    f64::from(v.x.abs()) <= l / 2.0 + 2.0 && f64::from(v.z.abs()) <= w / 2.0 + 2.0,
                    "{} {v}",
                    e.id
                );
            }
        }
    }
}
