use serde_json::json;
use timefly_core::landmarks::table::shipped;

use super::*;
use serde_json::{Map, Value};

/// [`super::kofun`] from JSON params, `None` where they don't parse.
fn kofun(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::kofun(&t, lod)
}

fn stage(finish: &str, third: bool) -> Map<String, Value> {
    json!({"site": "daisen-kofun", "seed": 37, "finish": finish, "third_moat": third})
        .as_object()
        .unwrap()
        .clone()
}

fn vertices(m: &Model, colour: [u8; 3]) -> usize {
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .map(|(_, mesh)| mesh.count_vertices())
        .sum()
}

#[test]
fn the_site_parses_and_the_mound_has_its_heights() {
    let s = Site::named("daisen-kofun").expect("the site");
    let g = &s.grid;
    let top = g.heights_dm.iter().copied().max().unwrap() as f32 / 10.0;
    assert!((top - 35.8).abs() < 0.05, "{top}");
    // The mound is about 486 m long and 307 m wide at the water.
    let xs: Vec<f32> = s.mound.iter().map(|p| p[0]).collect();
    let zs: Vec<f32> = s.mound.iter().map(|p| p[1]).collect();
    let span = |v: &[f32]| {
        v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
    };
    assert!((450.0..530.0).contains(&span(&xs)), "{}", span(&xs));
    assert!((280.0..340.0).contains(&span(&zs)), "{}", span(&zs));
    assert_eq!(s.moats.len(), 2);
    assert!(!s.third_moat.is_empty());
}

#[test]
fn the_rear_is_the_high_round_end() {
    // +x runs from the front to the rear: the highest ground lies in the rear half.
    let s = Site::named("daisen-kofun").unwrap();
    let g = &s.grid;
    let (mut best, mut at) = (f32::MIN, 0.0);
    for j in 0..g.rows {
        for i in 0..g.cols {
            if g.at(i, j) > best {
                best = g.at(i, j);
                at = g.point(i, j).x;
            }
        }
    }
    let mid = (s.mound.iter().map(|p| p[0]).fold(f32::MIN, f32::max)
        + s.mound.iter().map(|p| p[0]).fold(f32::MAX, f32::min))
        / 2.0;
    assert!(at > mid, "{at} vs {mid}");
}

#[test]
fn each_stage_builds_and_finishes_its_slopes() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        for f in ["stone", "grass", "forest"] {
            assert!(kofun(&stage(f, true), lod).is_some(), "{f} {lod:?}");
        }
    }
    let stone = kofun(&stage("stone", true), Lod::Full).unwrap();
    assert!(vertices(&stone, STONE) > 0 && vertices(&stone, EARTH) > 0);
    let forest = kofun(&stage("forest", true), Lod::Full).unwrap();
    assert!(vertices(&forest, FOREST_FLOOR) > 0);
    // The forest's crowns: many more triangles than the bare mound.
    assert!(forest.triangles().count() > stone.triangles().count() + 1000);
    // Far off, the mound is coarser.
    let far = kofun(&stage("stone", true), Lod::Far).unwrap();
    assert!(far.triangles().count() * 4 < stone.triangles().count());
    // Colliders cover the mound to near its summit.
    let top = stone
        .colliders
        .iter()
        .map(|c| c.centre.y + c.half.y)
        .fold(f32::MIN, f32::max);
    assert!(top > 33.0, "{top}");
}

#[test]
fn the_outer_moat_comes_and_goes() {
    let with = kofun(&stage("grass", true), Lod::Full).unwrap();
    let without = kofun(&stage("grass", false), Lod::Full).unwrap();
    assert!(vertices(&with, WATER) > vertices(&without, WATER));
    assert!(vertices(&without, WATER) > 0);
}

#[test]
fn the_shipped_entry_builds_inside_its_footprint() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "daisen-kofun")
        .expect("Daisen Kofun");
    let [l, w] = e.footprint.rect;
    for s in &e.stages {
        let m = match &s.params {
            timefly_core::landmarks::params::Params::Kofun(p) => super::kofun(p, Lod::Full),
            other => panic!("unexpected params: {other:?}"),
        }
        .expect("builds");
        for v in m.triangles().flat_map(|t| t.into_iter()) {
            assert!(
                f64::from(v.x.abs()) <= l / 2.0 && f64::from(v.z.abs()) <= w / 2.0,
                "{} {v}",
                s.from
            );
        }
    }
}
