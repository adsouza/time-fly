use serde_json::json;
use timefly_core::landmarks::table::{GroundKind, shipped};

use super::*;
use serde_json::{Map, Value};

/// [`super::palace_halls`] from JSON params, `None` where they don't parse.
fn palace_halls(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::palace_halls(&t, lod)
}

fn stage() -> Map<String, Value> {
    json!({"site": "forbidden-city", "seed": 34})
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
fn the_site_parses_and_holds_its_survey() {
    let s = Site::named("forbidden-city").expect("the site");
    assert!(s.halls.len() > 800, "{} halls", s.halls.len());
    assert!(s.walls_m.len() > 100);
    assert!(s.moat.len() >= 4 && !s.waters.is_empty() && !s.trees_m.is_empty());
    // The Hall of Supreme Harmony: the tallest, 35.05 m over the courtyard on its terrace.
    let top = s.halls.iter().map(|h| h.ridge_m).fold(f32::MIN, f32::max);
    assert!(
        (top - 37.95).abs() < 1e-3,
        "the Meridian Gate tops the palace: {top}"
    );
    assert!(
        s.halls
            .iter()
            .any(|h| (h.ridge_m - 35.05).abs() < 1e-3 && h.lower_m.is_some())
    );
    for h in &s.halls {
        let [x0, z0, x1, z1] = h.rect_m;
        assert!(x1 > x0 && z1 > z0, "{:?}", h.rect_m);
        assert!(
            h.base_m < h.eave_m && h.eave_m < h.ridge_m,
            "{:?}",
            h.rect_m
        );
        if let Some([skirt, upper]) = h.lower_m {
            assert!(h.base_m < skirt && skirt < upper && upper < h.eave_m);
        }
    }
    let marble = s.slabs.iter().filter(|s| s.stuff == Stuff::Marble).count();
    assert!(marble >= 4, "the three terraces and the gates' platforms");
}

#[test]
fn the_palace_stands_inside_its_footprint_and_lightens_with_range() {
    let n = |lod| palace_halls(&stage(), lod).unwrap();
    let full = n(Lod::Full);
    let (hx, hz) = (575.0 + 1e-3, 460.0 + 1e-3);
    for p in full.triangles().flatten() {
        assert!(
            p.x.abs() <= hx && p.z.abs() <= hz,
            "{p:?} outside the footprint"
        );
        assert!(p.y >= -1e-3 && p.y < 40.0, "{p:?}");
    }
    assert!(vertices(&full, YELLOW) > 0 && vertices(&full, RED) > 0);
    assert!(vertices(&full, WATER) > 0 && vertices(&full, MARBLE) > 0);
    let tris = |m: &Model| m.triangles().count();
    let (mid, far) = (n(Lod::Mid), n(Lod::Far));
    assert!(tris(&full) > tris(&mid) && tris(&mid) > tris(&far));
    assert!(tris(&far) < 20_000, "{}", tris(&far));
    assert!(!full.colliders.is_empty());
}

#[test]
fn the_shipped_entry_builds_every_stage() {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "forbidden-city")
        .expect("the entry");
    assert_eq!(e.rank, 34);
    assert_eq!(e.ground.kind, GroundKind::Pad);
    for s in &e.stages {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let built = match &s.params {
                timefly_core::landmarks::params::Params::PalaceHalls(p) => {
                    super::palace_halls(p, lod)
                }
                other => panic!("unexpected params: {other:?}"),
            };
            assert!(built.is_some(), "{} {lod:?}", s.from);
        }
    }
}
