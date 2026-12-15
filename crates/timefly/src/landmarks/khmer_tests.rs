use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::khmer_temple`] from JSON params, `None` where they don't parse.
fn khmer_temple(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::khmer_temple(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "angkor-wat")
        .expect("the Angkor Wat entry")
}

fn params() -> Map<String, Value> {
    entry().stages[0].json()
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

#[test]
fn the_central_tower_rises_over_the_quincunx() {
    let m = khmer_temple(&params(), Lod::Full).unwrap();
    let top = m
        .triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max);
    assert!(
        (top - entry().stages[0].top_m.unwrap() as f32).abs() < 0.01,
        "{top}"
    );
    let (t, _): (Temple, _) = crate::landmarks::models::from_json(&params()).unwrap();
    let centre = Vec2::from(t.towers[0].at_m);
    // The corner towers stand lower, a quarter of the way round.
    for w in &t.towers[1..5] {
        assert!(w.tip_m < t.towers[0].tip_m - 10.0);
        assert!((Vec2::from(w.at_m).distance(centre) - 35.36).abs() < 0.5);
    }
    assert!(hits(&m, Vec3::new(centre.x, 50.0, centre.y)));
}

#[test]
fn the_moat_rings_the_island_and_the_causeway_crosses_it() {
    let (t, _): (Temple, _) = crate::landmarks::models::from_json(&params()).unwrap();
    let w = t.moat.as_ref().unwrap();
    let width = |a: f32, b: f32| (a - b).abs();
    // About 190 m of water on every side.
    for d in [
        width(w.inner_m[0], w.outer_m[0]),
        width(w.outer_m[2], w.inner_m[2]),
        width(w.inner_m[1], w.outer_m[1]),
        width(w.outer_m[3], w.inner_m[3]),
    ] {
        assert!((180.0..205.0).contains(&d), "{d}");
    }
    let m = khmer_temple(&params(), Lod::Mid).unwrap();
    // The western causeway carries the fly over the water; the water itself does not.
    let west = (w.outer_m[1] + w.inner_m[1]) / 2.0;
    let mid_x = t.slabs[0].rect_m[0] / 2.0 + t.slabs[0].rect_m[2] / 2.0;
    assert!(hits(&m, Vec3::new(mid_x, 1.0, west)));
    assert!(!hits(&m, Vec3::new(mid_x + 100.0, 1.0, west)));
    let [l, wd] = entry().footprint.rect;
    assert!(
        m.triangles()
            .flatten()
            .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= wd / 2.0)
    );
}

#[test]
fn closer_tiers_carry_more_detail_within_budget() {
    let n = |lod| khmer_temple(&params(), lod).unwrap().triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 40_000, "{full} triangles at full detail");
}

#[test]
fn bad_parameters_make_no_temple() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = params();
        f(&mut p);
        khmer_temple(&p, Lod::Far).is_none()
    };
    // The island outside its moat; a tower whose tiers fall; a gallery wider than its court;
    // an unknown stuff.
    assert!(with(&|p| {
        p["moat"]["inner_m"][0] = json!(-2000.0);
    }));
    assert!(with(&|p| {
        p["towers"][0]["tiers_m"][1][0] = json!(20.0);
    }));
    assert!(with(&|p| {
        p["galleries"][2]["width_m"] = json!(40.0);
    }));
    assert!(with(&|p| {
        p["slabs"][0]["stuff"] = json!("marble");
    }));
    assert!(!with(&|_| {}));
}
