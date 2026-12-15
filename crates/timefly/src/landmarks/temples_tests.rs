use super::*;
use crate::landmarks::models::Collider;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::rock_temple`] from JSON params, `None` where they don't parse.
fn rock_temple(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::rock_temple(&t, lod)
}

fn stage(id: &str, year: i32) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("{id}"))
        .stages
        .iter()
        .find(|s| s.from.chronology() == year)
        .unwrap_or_else(|| panic!("{id} {year}"))
        .json()
}

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

#[test]
fn the_great_temple_s_colossi_sit_twenty_metres_tall_before_a_33_metre_facade() {
    let p = stage("abu-simbel", 1968);
    let site = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Site::from_params(&t))
        .unwrap();
    assert_eq!(site.great.height, 33.0);
    assert_eq!(site.colossus_h, 20.0);
    let m = rock_temple(&p, Lod::Full).unwrap();
    let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
    let f = site.facing;
    let t = &site.great;
    let pitch = t.width / 4.0;
    for k in 0..4 {
        let x = t.x - t.width / 2.0 + pitch * (k as f32 + 0.5);
        let z = (1.0 + TERRACE_M) * f;
        let standing = hit(Vec3::new(x, 15.0, z - 0.5 * f));
        assert_eq!(standing, site.broken != Some(k), "colossus {k}");
        assert!(hit(Vec3::new(x, 4.0, z)), "colossus {k}'s throne");
    }
    // The doorway is open in front of the façade, between the inner pair.
    assert!(!hit(Vec3::new(t.x, 4.0, (1.0 + TERRACE_M) * f)));
    // The hill rises behind the façade and the model stays within its footprint.
    let entry = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "abu-simbel")
        .unwrap();
    let [l, w] = entry.footprint.rect;
    for q in m.triangles().flatten() {
        assert!(f64::from(q.x.abs()) <= l / 2.0 + 0.5, "{q}");
        assert!(f64::from(q.z.abs()) <= w / 2.0 + 0.5, "{q}");
    }
    assert!(site.hill_at(t.x, 5.0) > t.height);
    assert!(m.colliders.len() < 200);
}

#[test]
fn sand_buries_the_facade_by_its_stage_and_is_gone_once_cleared() {
    let depth = |year: i32| {
        crate::landmarks::models::from_json(&stage("abu-simbel-original", year))
            .and_then(|(t, _)| Site::from_params(&t))
            .unwrap()
            .sand
    };
    assert_eq!(depth(-1264), 0.0);
    assert!(depth(-550) > 4.0 && depth(-550) < 9.0, "to the knees");
    assert!(depth(1700) > 25.0, "only the top frieze shows");
    assert_eq!(depth(1910), 0.0);
    let m = rock_temple(&stage("abu-simbel-original", 1700), Lod::Mid).unwrap();
    let site = crate::landmarks::models::from_json(&stage("abu-simbel-original", 1700))
        .and_then(|(t, _)| Site::from_params(&t))
        .unwrap();
    let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
    // The fly lands on the drift in front of the colossi's faces.
    assert!(hit(Vec3::new(
        site.great.x,
        site.sand * 0.6,
        3.0 * site.facing
    )));
}

#[test]
fn bad_parameters_build_nothing() {
    let p = stage("abu-simbel", 1968);
    for (key, value) in [
        ("face", serde_json::json!("up")),
        ("broken", serde_json::json!(7)),
        ("figures", serde_json::json!(1)),
        ("great_m", serde_json::json!([0.0, 38.0, 90.0])),
        ("hill_m", serde_json::json!([60.0, 80.0, 40.0])),
        ("sand_m", serde_json::json!(-1.0)),
    ] {
        let mut q = p.clone();
        q.insert(key.into(), value);
        assert!(rock_temple(&q, Lod::Full).is_none(), "{key}");
    }
}
