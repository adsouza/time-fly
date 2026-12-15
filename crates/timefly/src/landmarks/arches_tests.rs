use super::*;
use crate::landmarks::models::Collider;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::arch_bridge`] from JSON params, `None` where they don't parse.
fn arch_bridge(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, seat) = crate::landmarks::models::from_json(p)?;
    super::arch_bridge(&t, &seat, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "sydney-harbour-bridge")
        .expect("the Sydney Harbour Bridge entry")
}

/// The parameters of the stage from `year`.
fn stage(year: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == year)
        .expect("a stage from that year")
        .json()
}

fn model(year: i32, lod: Lod) -> Model {
    arch_bridge(&stage(year), lod).expect("the shipped parameters make a bridge")
}

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

/// Whether any of the model's vertices lie in the box from `lo` to `hi`.
fn any_in(m: &Model, lo: Vec3, hi: Vec3) -> bool {
    m.triangles()
        .flatten()
        .any(|p| p.cmpge(lo).all() && p.cmple(hi).all())
}

#[test]
fn closer_tiers_carry_more_detail() {
    let n = |lod| model(1932, lod).triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 60_000, "{full} triangles at full detail");
}

#[test]
fn the_model_centres_on_its_whole_length_and_fits_its_footprint() {
    let m = model(1932, Lod::Far);
    let (lo, hi) = m.triangles().flatten().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    );
    assert!((lo.x + hi.x).abs() < 0.5, "{lo} .. {hi}");
    assert!(f64::from(hi.x - lo.x) <= entry().footprint.rect[0] + 0.5);
    assert!(f64::from(hi.z - lo.z) <= entry().footprint.rect[1] + 0.5);
    // The arch's summit is its top chord's crown.
    let a = crate::landmarks::models::from_json(&stage(1932))
        .and_then(|(t, seat)| Arch::from_params(&t, &seat))
        .unwrap();
    assert!(
        (hi.y - (a.top_crown + a.chord.y / 2.0)).abs() < 0.6,
        "{}",
        hi.y
    );
}

#[test]
fn the_road_runs_under_the_crown_and_the_arch_hangs_the_deck() {
    let a = crate::landmarks::models::from_json(&stage(1932))
        .and_then(|(t, seat)| Arch::from_params(&t, &seat))
        .unwrap();
    let m = model(1932, Lod::Full);
    let crown = a.shift;
    // Open air from just over the road to under the bottom chord, between the trusses.
    assert!(!any_in(
        &m,
        Vec3::new(crown - 8.0, a.road + 0.5, -10.0),
        Vec3::new(crown + 8.0, a.bottom_crown - a.chord.y, 10.0)
    ));
    let probe = Vec3::new(crown, a.road + 3.0, 0.0);
    assert!(!m.colliders.iter().any(|c| inside(c, probe)));
    // The deck and a truss at the crown stop the fly.
    let deck = Vec3::new(crown, a.road - 1.0, 0.0);
    let truss = Vec3::new(
        crown + 4.0,
        (a.bottom_crown + a.top_crown) / 2.0,
        a.trusses[1],
    );
    for p in [deck, truss] {
        assert!(m.colliders.iter().any(|c| inside(c, p)), "{p}");
    }
    // Hangers near the crown, posts near the bearings.
    let h = hangers(&a);
    assert!(h.iter().any(|(_, (y0, _))| *y0 == a.road));
    assert!(h.iter().any(|(_, (_, y1))| *y1 == a.road - a.deck_depth));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
}

#[test]
fn the_pylons_stand_behind_the_bearings_and_let_the_outer_lanes_through() {
    let a = crate::landmarks::models::from_json(&stage(1932))
        .and_then(|(t, seat)| Arch::from_params(&t, &seat))
        .unwrap();
    let m = model(1932, Lod::Full);
    let x = a.pylon_x + a.shift;
    let top = Vec3::new(x, a.pylon.z - 1.0, a.pylon_z);
    assert!(m.colliders.iter().any(|c| inside(c, top)));
    // Through the opening at deck level: a lane's height of open air.
    let lane = Vec3::new(x, a.road + 3.0, a.pylon_z);
    assert!(!m.colliders.iter().any(|c| inside(c, lane)));
    assert!(!any_in(
        &m,
        Vec3::new(x - 1.0, a.road + 0.5, a.pylon_z - 2.0),
        Vec3::new(x + 1.0, a.road + OPENING_M - 0.5, a.pylon_z + 2.0)
    ));
}

#[test]
fn the_stages_build_the_bridge_in_order() {
    let a = crate::landmarks::models::from_json(&stage(1932))
        .and_then(|(t, seat)| Arch::from_params(&t, &seat))
        .unwrap();
    let crown = a.shift;
    let high = |year| {
        any_in(
            &model(year, Lod::Mid),
            Vec3::new(crown - 40.0, a.bottom_crown - 5.0, -30.0),
            Vec3::new(crown + 40.0, a.top_crown + 5.0, 30.0),
        )
    };
    let deck_at_crown = |year| {
        let p = Vec3::new(crown, a.road - 1.0, 0.0);
        model(year, Lod::Mid).colliders.iter().any(|c| inside(c, p))
    };
    let pylon_top = |year| {
        let p = Vec3::new(a.pylon_x + a.shift, a.pylon.z - 1.0, a.pylon_z);
        model(year, Lod::Mid).colliders.iter().any(|c| inside(c, p))
    };
    // 1925: no arch, no deck, pylons only to the deck; 1929: half-arches open at the
    // crown; 1930: closed, no deck yet; 1932: the deck hung, the pylons finished.
    assert_eq!(
        [1925, 1929, 1930, 1932].map(high),
        [false, false, true, true]
    );
    assert_eq!(
        [1925, 1929, 1930, 1932].map(deck_at_crown),
        [false, false, false, true]
    );
    assert_eq!(
        [1925, 1929, 1930, 1932].map(pylon_top),
        [false, false, false, true]
    );
    // The half-arches of 1929 reach out from both bearings alike.
    let m = model(1929, Lod::Mid);
    let reach = |dir: f32| {
        any_in(
            &m,
            Vec3::new(crown + dir * 130.0 - 5.0, 0.0, -30.0),
            Vec3::new(crown + dir * 130.0 + 5.0, 200.0, 30.0),
        )
    };
    assert!(reach(-1.0) && reach(1.0));
}

#[test]
fn bad_parameters_make_no_bridge() {
    let set = |key: &str, v: Value| {
        let mut p = stage(1932);
        p.insert(key.into(), v);
        arch_bridge(&p, Lod::Far).is_none()
    };
    use serde_json::json;
    // The bottom chord over the top chord; the trusses outside the deck; a pylon in front
    // of its bearing; an odd number of panels; a share past 1; an unknown lane.
    assert!(set("arch_m", json!([8.4, 135.0, 134.1, 57.3])));
    assert!(set("trusses_z", json!([-30.0, 30.0])));
    assert!(set("pylon_x_m", json!(240.0)));
    assert!(set("panels", json!(27)));
    assert!(set("arch_built", json!(1.5)));
    assert!(set("outer_lanes", json!(["rail", "monorail"])));
    assert!(!set("outer_lanes", json!(["road", "road"])));
}
