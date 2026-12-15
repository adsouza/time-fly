use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::landmarks::table::{Entry, GroundKind, shipped};

/// [`super::gravity_dam`] from JSON params, `None` where they don't parse.
fn gravity_dam(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::gravity_dam(&t, lod)
}

/// [`super::ship_lift`] from JSON params, `None` where they don't parse.
fn ship_lift(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::ship_lift(&t, lod)
}

fn entry(id: &str) -> &'static Entry {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("the {id} entry"))
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.0)
}

fn inside(m: &Model, e: &Entry) -> bool {
    let [l, w] = e.footprint.rect;
    m.triangles()
        .flatten()
        .all(|p| f64::from(p.x.abs()) <= l / 2.0 + 0.01 && f64::from(p.z.abs()) <= w / 2.0 + 0.01)
}

#[test]
fn the_dam_closes_the_valley_to_its_crest_inside_its_footprint() {
    let e = entry("three-gorges-dam");
    let params = &e.stages[0].json();
    let d = Dam::from_params(crate::landmarks::models::typed!(
        e.stages[0].params,
        GravityDam
    ))
    .unwrap();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = gravity_dam(params, lod).unwrap();
        assert!(inside(&m, e), "{lod:?}");
        // The crest road stands a little proud of the crest.
        assert!((top(&m) - d.height_m).abs() < 0.3, "{}", top(&m));
    }
    let m = gravity_dam(params, Lod::Mid).unwrap();
    // Solid through its body, the spillway's below its crest included; open over the
    // reservoir and downstream of the toe away from the halls.
    let spill = d
        .sections
        .iter()
        .find(|s| s.kind == Kind::Spillway)
        .unwrap();
    let mid = (spill.from_m + spill.to_m) / 2.0;
    assert!(hits(&m, Vec3::new(mid, 50.0, d.z(-20.0))));
    assert!(!hits(&m, Vec3::new(mid, 50.0, d.z(20.0))));
    let house = d
        .sections
        .iter()
        .find(|s| s.kind == Kind::Powerhouse)
        .unwrap();
    let x = (house.from_m + house.to_m) / 2.0;
    assert!(hits(&m, Vec3::new(x, 10.0, d.z(-d.base_width_m - 20.0))));
    assert!(!hits(&m, Vec3::new(mid, 10.0, d.z(-d.base_width_m - 20.0))));
}

#[test]
fn closer_tiers_draw_the_gates_outlets_and_penstocks() {
    let params = &entry("three-gorges-dam").stages[0].json();
    let n = |lod| gravity_dam(params, lod).unwrap().triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 20_000, "{full}");
}

#[test]
fn the_ship_lift_stands_to_its_towers_by_the_dam() {
    let e = entry("three-gorges-ship-lift");
    // Its pit is cut down to the river below the dam, not left buried in the hillside the
    // game draws there (about 140 m).
    assert_eq!(e.ground.kind, GroundKind::Pad);
    assert!(e.ground.height_m.is_some_and(|h| (60.0..70.0).contains(&h)));
    assert!(e.ground.shoulder_m > 0.0);
    let s = &e.stages[0];
    for lod in [Lod::Full, Lod::Far] {
        let m = ship_lift(&s.json(), lod).unwrap();
        assert!(inside(&m, e));
        assert!((top(&m) - s.top_m.unwrap() as f32).abs() < 0.01);
    }
    let m = ship_lift(&s.json(), Lod::Mid).unwrap();
    // The chamber hangs in the slot; over it the slot is open up to the machine hall.
    assert!(hits(&m, Vec3::new(0.0, 5.0, 0.0)));
    assert!(!hits(&m, Vec3::new(0.0, 60.0, 0.0)));
    assert!(hits(&m, Vec3::new(0.0, 60.0, 25.0)));
}

#[test]
fn the_locks_climb_to_the_reservoir_in_five_steps() {
    let e = entry("three-gorges-ship-locks");
    let s = &e.stages[0];
    let flight = crate::landmarks::models::typed!(s.params, LockFlight);
    let levels = &flight.levels_m;
    assert_eq!(levels.len(), 6);
    let top = e.ground.height_m.unwrap() + f64::from(levels[5]);
    // The upper pound at the reservoir's drawn level (157.5 m), the lower at the river's.
    assert!((top - 157.5).abs() < 0.1, "{top}");
    let m = super::super::locks::lock_flight(flight, Lod::Mid).unwrap();
    assert!(inside(&m, e));
}

#[test]
fn bad_parameters_make_nothing() {
    let good = entry("three-gorges-dam").stages[0].json();
    let bad = |edit: &dyn Fn(&mut Value)| {
        let mut v = Value::Object(good.clone());
        edit(&mut v);
        gravity_dam(v.as_object().unwrap(), Lod::Full).is_none()
    };
    assert!(bad(&|v| v["base_width_m"] = 10.0.into()));
    assert!(bad(&|v| v["spill_m"] = 200.0.into()));
    assert!(bad(&|v| v["sections"][3]["bays"] = 200.into()));
    assert!(bad(&|v| v["sections"][1]["to_m"] = (-2000.0).into()));
    assert!(bad(&|v| v["sections"][0]["kind"] = "arch".into()));
    let lift = entry("three-gorges-ship-lift").stages[0].json();
    let mut v = Value::Object(lift.clone());
    v["chamber_at_m"] = 500.0.into();
    assert!(ship_lift(v.as_object().unwrap(), Lod::Full).is_none());
}
