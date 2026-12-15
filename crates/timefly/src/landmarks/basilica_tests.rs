use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::st_peters`] from JSON params, `None` where they don't parse.
fn st_peters(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::st_peters(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "st-peters-basilica")
        .expect("the St. Peter's entry")
}

fn params(from: i32) -> Map<String, Value> {
    entry()
        .stages
        .iter()
        .find(|s| s.from == from)
        .expect("that stage")
        .json()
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

#[test]
fn the_dome_carries_the_cross_to_its_height() {
    let m = st_peters(&params(1776), Lod::Full).unwrap();
    let t = top(&m);
    assert!((t - 136.6).abs() < 0.01, "{t}");
    assert!((entry().stages.last().unwrap().top_m.unwrap() as f32 - t).abs() < 0.01);
    // The dome stands over the crossing, solid to the fly.
    assert!(hits(&m, Vec3::new(-163.0, 80.0, 0.0)));
    // The square is open, the obelisk not.
    assert!(!hits(&m, Vec3::new(120.0, 5.0, 30.0)));
    assert!(hits(&m, Vec3::new(159.4, 10.0, 0.0)));
}

#[test]
fn each_stage_draws_its_own_buildings() {
    let n = |from: i32| {
        st_peters(&params(from), Lod::Mid)
            .unwrap()
            .triangles()
            .count()
    };
    let counts = [360, 1506, 1626, 1667, 1677, 1776].map(n);
    for w in counts.windows(2) {
        assert_ne!(w[0], w[1], "{counts:?}");
    }
    // No dome before the new basilica: the bell tower and the piers stand highest.
    assert!(top(&st_peters(&params(360), Lod::Full).unwrap()) < 60.0);
    assert!(top(&st_peters(&params(1506), Lod::Full).unwrap()) < 60.0);
    // The colonnade's arms stand either side of the obelisk from 1667.
    let open = st_peters(&params(1626), Lod::Mid).unwrap();
    let ringed = st_peters(&params(1667), Lod::Mid).unwrap();
    let arm = Vec3::new(159.3, 10.0, 27.9 + 77.0);
    assert!(!hits(&open, arm) && hits(&ringed, arm));
}

#[test]
fn everything_stands_within_the_footprint() {
    let [l, w] = entry().footprint.rect;
    for s in &entry().stages {
        let m = st_peters(&s.json(), Lod::Full).unwrap();
        for p in m.triangles().flatten() {
            assert!(
                p.x.abs() <= l as f32 / 2.0 && p.z.abs() <= w as f32 / 2.0,
                "{} {p}",
                s.from
            );
        }
    }
}

#[test]
fn closer_tiers_carry_more_detail_within_budget() {
    for from in [360, 1506, 1776] {
        let n = |lod| st_peters(&params(from), lod).unwrap().triangles().count();
        let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
        assert!(full > mid && mid > far, "{from}: {full} {mid} {far}");
        assert!(full < 120_000 && far < 10_000, "{from}: {full} {far}");
        let m = st_peters(&params(from), Lod::Full).unwrap();
        assert!(m.colliders.len() < 450, "{}", m.colliders.len());
    }
}

#[test]
fn bad_parameters_make_no_basilica() {
    let mut p = params(1776);
    p.remove("obelisk_m");
    assert!(st_peters(&p, Lod::Full).is_none());
    let mut p = params(1776);
    p.insert("unknown".into(), 1.into());
    assert!(st_peters(&p, Lod::Full).is_none());
    let mut p = params(1776);
    p["dome"]["cross_m"] = 100.into();
    assert!(st_peters(&p, Lod::Full).is_none());
}
