use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

/// [`super::st_peters`] from JSON params, `None` where they don't parse.
fn st_peters(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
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
        .find(|s| s.from == CalendarYear(from))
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

fn collider_hits(m: &Model, p: Vec3, radius: f32) -> bool {
    m.colliders.iter().any(|c| {
        let d = p - c.centre;
        let (sin, cos) = (-c.yaw).sin_cos();
        let u = Vec2::new(cos, sin);
        let v = Vec2::new(-sin, cos);
        let d2 = Vec2::new(d.x, d.z);
        let dx = (d2.dot(u).abs() - c.half.x).max(0.0);
        let dy = (d.y.abs() - c.half.y).max(0.0);
        let dz = (d2.dot(v).abs() - c.half.z).max(0.0);
        dx * dx + dy * dy + dz * dz < radius * radius
    })
}

fn has_colour(m: &Model, colour: [u8; 3]) -> bool {
    m.meshes().iter().any(|(c, _)| *c == colour)
}

#[test]
fn the_dome_carries_the_cross_to_its_height() {
    let m = st_peters(&params(1776), Lod::Full).unwrap();
    let t = top(&m);
    assert!((t - 136.6).abs() < 0.01, "{t}");
    assert!((entry().stages.last().unwrap().top_m.unwrap() as f32 - t).abs() < 0.01);
    // At Lod::Full the dome interior is open; the shell wall collides.
    assert!(!collider_hits(&m, Vec3::new(-163.0, 80.0, 0.0), 0.1));
    assert!(collider_hits(&m, Vec3::new(-163.0 + 25.5, 80.0, 0.0), 0.1));
    // The square is open, the obelisk not.
    assert!(!hits(&m, Vec3::new(120.0, 5.0, 30.0)));
    assert!(hits(&m, Vec3::new(159.4, 10.0, 0.0)));
}

#[test]
fn fly_glides_through_facade_down_nave_and_up_into_hollow_dome() {
    for from in [1626, 1667, 1677, 1776] {
        let m = st_peters(&params(from), Lod::Full).unwrap();
        // Straight through central facade portal, narthex, and nave to the edge of the baldacchino.
        for x in (-150..=10).step_by(2) {
            let p = Vec3::new(x as f32, 4.0, 0.0);
            assert!(!collider_hits(&m, p, 0.1), "{from} blocked in nave at {p}");
        }
        // Around the baldacchino, into both transepts, and into the west choir.
        for p in [
            Vec3::new(-163.0, 6.0, 8.0),
            Vec3::new(-163.0, 10.0, -45.0),
            Vec3::new(-163.0, 10.0, 45.0),
            Vec3::new(-200.0, 10.0, 0.0),
        ] {
            assert!(!collider_hits(&m, p, 0.1), "{from} blocked at {p}");
        }
        // Straight up beneath Michelangelo's hollow dome (above the baldacchino cross at 29 m).
        for y in (32..=102).step_by(2) {
            let p = Vec3::new(-163.0, y as f32, 0.0);
            assert!(
                !collider_hits(&m, p, 0.1),
                "{from} blocked under dome at {p}"
            );
        }
        // Colossal crossing piers and solid facade wings still collide.
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let pier = Vec3::new(-163.0 + sx * 22.0, 15.0, sz * 22.0);
                assert!(
                    collider_hits(&m, pier, 0.1),
                    "{from} missing pier at {pier}"
                );
            }
        }
        for s in [-1.0_f32, 1.0] {
            assert!(collider_hits(&m, Vec3::new(-29.5, 15.0, s * 35.0), 0.1));
        }
    }
    // Bernini's Cathedra Petri & glowing Holy Spirit window appear from 1667+.
    assert!(!has_colour(
        &st_peters(&params(1626), Lod::Full).unwrap(),
        interior::APSE_GLOW
    ));
    assert!(has_colour(
        &st_peters(&params(1667), Lod::Full).unwrap(),
        interior::APSE_GLOW
    ));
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
