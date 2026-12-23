use serde_json::json;

use super::*;
use crate::Seat;
use serde_json::{Map, Value};

/// [`super::footprint_blocks`] from JSON params, `None` where they don't parse.
fn footprint_blocks(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::footprint_blocks(&t, lod)
}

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
    let all = buildings("rikers-island").expect("the site parses");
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
    let all = buildings("rikers-island").unwrap();
    let m = footprint_blocks(&rikers(), Lod::Full).expect("the model");
    // Its 123 buildings follow their wings, courts and bays in rows of boxes.
    assert!(m.colliders.len() < 1_700, "{} boxes", m.colliders.len());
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

/// The boxes cover what is built and leave its courts, bays and shores open: until 2026-12-22
/// each outline had one box round it, and the fly hit nothing it could see over the yards of
/// Rikers and the river beside Roosevelt Island.
#[test]
fn the_boxes_follow_the_outlines() {
    for site in ["rikers-island", "roosevelt-island", "kai-tak-runway"] {
        let all = buildings(site).unwrap();
        let p = params(json!({"site": site, "sink_m": 12.0}));
        let m = footprint_blocks(&p, Lod::Full).unwrap();
        let built: f32 = all.iter().map(|b| area(&b.outline)).sum();
        let boxed: f32 = m.colliders.iter().map(|c| 4.0 * c.half.x * c.half.z).sum();
        assert!(
            (0.97..1.03).contains(&(boxed / built)),
            "{site}: {boxed} of {built} m²"
        );
        // Every box stands on something built, and what is built has a box over its middle rows.
        let inside = |p: Vec2| {
            all.iter()
                .any(|b| super::super::parts::within(&b.outline, p))
        };
        let over = m
            .colliders
            .iter()
            .filter(|c| inside(Vec2::new(c.centre.x, c.centre.z)));
        assert!(
            over.count() as f32 >= 0.97 * m.colliders.len() as f32,
            "{site}"
        );
    }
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

#[test]
fn roosevelt_island_is_level_grass_behind_its_sea_walls() {
    let p = params(json!({"site": "roosevelt-island", "sink_m": 1.5}));
    let all = buildings(p["site"].as_str().unwrap()).expect("the site parses");
    assert_eq!(all.len(), 1);
    // About 3.2 km by 240 m (580,000 m²).
    let a = area(&all[0].outline);
    assert!((500_000.0..650_000.0).contains(&a), "{a}");
    for lod in [Lod::Full, Lod::Far] {
        let m = footprint_blocks(&p, lod).expect("the island");
        let colours: Vec<[u8; 3]> = m.meshes().iter().map(|(c, _)| *c).collect();
        assert!(colours.contains(&STONE) && colours.contains(&LAWN));
        assert!(!colours.contains(&ROOF));
    }
}

#[test]
fn every_strip_of_narrow_land_builds_with_its_street_ends() {
    use timefly_core::landmarks::narrow_land;
    for e in &narrow_land::shipped().entries {
        for s in &e.stages {
            let seat = Seat {
                approach_end_m: Some([0.5, 12.0]),
                ground: None,
            };
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = crate::models::build(&s.params, &seat, lod);
                let m = m.unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.from));
                assert!(m.triangles().count() > 0 && !m.colliders.is_empty());
            }
        }
    }
}

#[test]
fn a_narrow_island_has_level_grass_behind_its_edge() {
    let shore_m = vec![[-50., -40.], [50., -40.], [50., 40.], [-50., 40.]];
    for edge in [IslandEdge::Wall, IslandEdge::Beach] {
        let p = NarrowIsland {
            shore_m: shore_m.clone(),
            height_m: 2.,
            edge,
        };
        let m = narrow_island(&p).expect("an island");
        let ys = || m.triangles().flatten().map(|v| v.y);
        assert!((ys().fold(f32::MIN, f32::max) - 2.).abs() < 1e-4);
        assert!(ys().fold(f32::MAX, f32::min) <= -ISLAND_FOOT_M);
        let turf = |x: f32| m.triangles().flatten().any(|v| v.y > 1.99 && v.x >= x);
        assert_eq!(turf(49.), edge == IslandEdge::Wall);
        assert!(turf(39.));
        assert!(!m.colliders.is_empty());
    }
    let flat = NarrowIsland {
        shore_m,
        height_m: 0.,
        edge: IslandEdge::Wall,
    };
    assert!(narrow_island(&flat).is_none());
}
