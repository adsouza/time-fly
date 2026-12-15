use super::*;
use crate::landmarks::models::Collider;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::cantilever_bridge`] from JSON params, `None` where they don't parse.
fn cantilever_bridge(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, seat) = crate::landmarks::models::from_json(p)?;
    super::cantilever_bridge(&t, &seat, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "queensboro-bridge")
        .expect("the Queensboro Bridge entry")
}

fn params() -> Map<String, Value> {
    entry().stages[0].json()
}

fn model(lod: Lod) -> Model {
    cantilever_bridge(&params(), lod).expect("the shipped parameters make a bridge")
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
    let n = |lod| model(lod).triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 60_000, "{full} triangles at full detail");
}

#[test]
fn the_model_centres_on_its_whole_length_and_fits_its_footprint() {
    let m = model(Lod::Far);
    let (lo, hi) = m.triangles().flatten().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    );
    assert!((lo.x + hi.x).abs() < 0.5, "{lo} .. {hi}");
    assert!(f64::from(hi.x - lo.x) <= entry().footprint.rect[0] + 0.5);
    assert!(f64::from(hi.z - lo.z) <= entry().footprint.rect[1] + 0.5);
    // The towers' finials are the highest points.
    let c = crate::landmarks::models::from_json(&params())
        .and_then(|(t, seat)| Cantilever::from_params(&t, &seat))
        .unwrap();
    let top = model(Lod::Full)
        .triangles()
        .flatten()
        .fold(f32::NEG_INFINITY, |a, p| a.max(p.y));
    assert!((top - c.finial).abs() < 0.6, "{top}");
}

#[test]
fn the_trusses_are_deep_over_the_piers_and_shallow_between() {
    let c = crate::landmarks::models::from_json(&params())
        .and_then(|(t, seat)| Cantilever::from_params(&t, &seat))
        .unwrap();
    let piers = c.piers_x();
    assert_eq!(piers.len(), 4);
    for p in &piers {
        assert!((c.top(*p) - c.peak).abs() < 1e-3);
    }
    // Mid-way along each channel span the arms meet at the low height.
    for w in piers.windows(2) {
        assert!((c.top((w[0] + w[1]) / 2.0) - c.low).abs() < 1e-3);
    }
    // At the anchorages the anchor arms come down to the low height too.
    let [a0, a1] = c.anchors_x();
    assert!((c.top(a0) - c.low).abs() < 1e-3 && (c.top(a1) - c.low).abs() < 1e-3);
}

#[test]
fn the_decks_run_open_between_the_trusses_and_the_fly_bounces_off_the_rest() {
    let c = crate::landmarks::models::from_json(&params())
        .and_then(|(t, seat)| Cantilever::from_params(&t, &seat))
        .unwrap();
    let m = model(Lod::Full);
    let piers = c.piers_x();
    // Mid-span over the west channel: open air over the upper deck between the trusses.
    let mid = (piers[0] + piers[1]) / 2.0 + c.shift;
    let road = c.upper_road();
    assert!(!any_in(
        &m,
        Vec3::new(mid - 3.0, road + 0.5, -5.0),
        Vec3::new(mid + 3.0, road + 4.5, 5.0)
    ));
    // A pier, a truss and the decks stop the fly; the water under the span doesn't.
    let pier = Vec3::new(piers[1] + c.shift, c.bottom / 2.0, 0.0);
    let truss = Vec3::new(mid, c.bottom + 4.0, c.trusses[1]);
    let deck = Vec3::new(mid, road - 0.5, 0.0);
    for p in [pier, truss, deck] {
        assert!(m.colliders.iter().any(|k| inside(k, p)), "{p}");
    }
    let under = Vec3::new(mid, c.bottom / 2.0, 0.0);
    assert!(!m.colliders.iter().any(|k| inside(k, under)));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
}

#[test]
fn the_approaches_come_down_to_the_streets() {
    let c = crate::landmarks::models::from_json(&params())
        .and_then(|(t, seat)| Cantilever::from_params(&t, &seat))
        .unwrap();
    let [e0, e1] = c.ends_x();
    assert!((c.approach_road(e0) - c.ends[0]).abs() < 1e-3);
    assert!((c.approach_road(e1) - c.ends[1]).abs() < 1e-3);
    let [a0, a1] = c.anchors_x();
    assert!((c.approach_road(a0 - 1.0) - c.upper_road()).abs() < 1.0);
    assert!((c.approach_road(a1 + 1.0) - c.upper_road()).abs() < 1.0);
}

#[test]
fn bad_parameters_make_no_bridge() {
    let set = |key: &str, v: Value| {
        let mut p = params();
        p.insert(key.into(), v);
        cantilever_bridge(&p, Lod::Far).is_none()
    };
    use serde_json::json;
    // Too few spans; a peak under the low height; the trusses outside the deck; an approach
    // shorter than its anchorage; an unknown paint.
    assert!(set("spans_m", json!([143.0, 360.0])));
    assert!(set("peak_m", json!(50.0)));
    assert!(set("trusses_z", json!([-20.0, 20.0])));
    assert!(set("approaches_m", json!([10.0, 800.0])));
    assert!(set("paint", json!("international_orange")));
    assert!(!set("paint", json!("grey")));
}
