use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::liberty`] from JSON params, `None` where they don't parse.
fn liberty(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::liberty(&t, lod)
}

fn stage(i: usize) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "statue-of-liberty")
        .expect("the Statue of Liberty entry")
        .stages[i]
        .json()
}

fn bounds(m: &Model) -> (Vec3, Vec3) {
    m.triangles()
        .flatten()
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p), hi.max(p))
        })
}

#[test]
fn the_torch_stands_93_metres_over_the_island() {
    let p = stage(0);
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = liberty(&p, lod).unwrap();
        let (lo, hi) = bounds(&m);
        let ground = p["island_height_m"].as_f64().unwrap() as f32;
        assert!(((hi.y - ground) - 92.93).abs() < 0.5, "{lod:?}: {}", hi.y);
        // The sea wall reaches into the water.
        assert!(lo.y <= -WALL_FOOT_M + 1e-3);
    }
}

#[test]
fn the_copper_turns_green_and_the_flame_gold() {
    let colours = |i: usize| -> Vec<[u8; 3]> {
        liberty(&stage(i), Lod::Mid)
            .unwrap()
            .meshes()
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    };
    assert!(colours(0).contains(&COPPER) && !colours(0).contains(&VERDIGRIS));
    assert!(colours(1).contains(&VERDIGRIS) && !colours(1).contains(&GILT));
    assert!(colours(2).contains(&GILT));
}

#[test]
fn the_fly_bounces_off_the_pedestal_and_the_figure_but_not_the_lawn() {
    let p = stage(2);
    let m = liberty(&p, Lod::Full).unwrap();
    let inside = |q: Vec3| {
        m.colliders
            .iter()
            .any(|c| ((q - c.centre).abs() - c.half).max_element() <= 0.0)
    };
    assert!(inside(Vec3::new(0.0, 40.0, 0.0)), "the pedestal");
    assert!(inside(Vec3::new(0.0, 70.0, 0.0)), "the robe");
    assert!(inside(Vec3::new(0.8, 88.0, 5.6)), "the raised arm");
    assert!(!inside(Vec3::new(-150.0, 4.0, 0.0)), "the lawn");
    assert!(!inside(Vec3::new(0.0, 70.0, 20.0)), "the air beside her");
}

#[test]
fn a_bad_stage_builds_nothing() {
    let mut p = stage(0);
    p.insert("pedestal_base_m".into(), serde_json::json!(5.0));
    assert!(liberty(&p, Lod::Full).is_none());
    let mut p = stage(0);
    p.remove("fort_m");
    assert!(liberty(&p, Lod::Full).is_none());
}
