use serde_json::json;

use super::*;

fn params(v: Value) -> Map<String, Value> {
    v.as_object().expect("an object").clone()
}

fn rikers() -> Map<String, Value> {
    params(json!({"site": "rikers-island", "sink_m": 12.0}))
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "rikers-island-jails")
        .expect("the Rikers Island entry")
}

#[test]
fn the_rikers_site_holds_its_jails_inside_the_footprint() {
    let all = buildings(&rikers()).expect("the site parses");
    assert!(all.len() > 100, "{} buildings", all.len());
    let [l, w] = entry().footprint.rect;
    let half = Vec2::new(l as f32, w as f32) / 2.0;
    for b in &all {
        assert!(b.top >= 4.0 && b.top <= 25.0, "{}", b.top);
        assert!(b.outline.iter().all(|p| p.abs().cmplt(half).all()));
    }
    // The cell blocks' wings: some buildings large enough to stand at range.
    assert!(
        all.iter()
            .filter(|b| area(&b.outline) >= FAR_MIN_M2)
            .count()
            >= 10
    );
}

#[test]
fn each_building_stands_from_below_the_ground_to_its_roof_and_bounces_the_fly() {
    let all = buildings(&rikers()).unwrap();
    let m = footprint_blocks(&rikers(), Lod::Full).expect("the model");
    assert_eq!(m.colliders.len(), all.len());
    let (lo, hi) = m
        .triangles()
        .flatten()
        .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
    assert!((lo + 12.0).abs() < 1e-3, "{lo}");
    let tallest = all.iter().map(|b| b.top).fold(0.0, f32::max);
    assert!((hi - tallest).abs() < 1e-3, "{hi} {tallest}");
    // Walls in the buildings' colours and the roofs in their own.
    let colours: Vec<[u8; 3]> = m.meshes().iter().map(|(c, _)| *c).collect();
    assert!(colours.contains(&CONCRETE) && colours.contains(&ROOF));
}

#[test]
fn far_off_only_the_large_buildings_are_drawn() {
    let full = footprint_blocks(&rikers(), Lod::Full).unwrap();
    let far = footprint_blocks(&rikers(), Lod::Far).unwrap();
    let (nf, nr) = (full.triangles().count(), far.triangles().count());
    assert!(nr > 0 && nr < nf, "{nr} of {nf}");
    // The fly bounces off every building at every range.
    assert_eq!(far.colliders.len(), full.colliders.len());
}

#[test]
fn an_unknown_site_or_a_negative_sink_draws_nothing() {
    assert!(footprint_blocks(&params(json!({"site": "nowhere"})), Lod::Full).is_none());
    assert!(footprint_blocks(&params(json!({})), Lod::Full).is_none());
    let sunk = params(json!({"site": "rikers-island", "sink_m": -1.0}));
    assert!(footprint_blocks(&sunk, Lod::Full).is_none());
}
