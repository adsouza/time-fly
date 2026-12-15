use super::*;
use crate::landmarks::models::Collider;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::lock_flight`] from JSON params, `None` where they don't parse.
fn lock_flight(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::lock_flight(&t, lod)
}

/// The shipped stage of lock entry `id`.
fn shipped(id: &str) -> (&'static timefly_core::landmarks::Entry, Map<String, Value>) {
    let entry = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("{id}"));
    (entry, entry.stages[0].json())
}

const LOCKS: [&str; 5] = [
    "panama-gatun-locks",
    "panama-pedro-miguel-locks",
    "panama-miraflores-locks",
    "panama-agua-clara-locks",
    "panama-cocoli-locks",
];

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

#[test]
fn every_flight_fits_its_footprint_and_centres_on_its_length() {
    for id in LOCKS {
        let (entry, p) = shipped(id);
        let f = crate::landmarks::models::from_json(&p)
            .and_then(|(t, _)| Flight::from_params(&t))
            .unwrap();
        let [l, w] = entry.footprint.rect;
        assert!(
            f64::from(f.length()) <= l + 0.5,
            "{id}: {} > {l}",
            f.length()
        );
        assert!(
            f64::from(f.length()) >= l - 5.0,
            "{id}: {} < {l}",
            f.length()
        );
        assert!(f64::from(2.0 * f.half_width()) <= w + 0.5, "{id}");
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = lock_flight(&p, lod).unwrap();
            let pts: Vec<Vec3> = m.triangles().flatten().collect();
            let (lo, hi) = pts
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), q| {
                    (a.min(q.x), b.max(q.x))
                });
            assert!((lo + hi).abs() < 0.5, "{id} {lod:?}: {lo} .. {hi}");
            assert!(pts.iter().all(|q| f64::from(q.z.abs()) <= w / 2.0 + 0.5));
            assert!(m.colliders.len() < 200, "{id}: {}", m.colliders.len());
        }
    }
}

#[test]
fn the_walls_step_up_with_their_chambers_and_the_water_lies_between_them() {
    let (_, p) = shipped("panama-gatun-locks");
    let f = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Flight::from_params(&t))
        .unwrap();
    assert_eq!(f.steps(), 3);
    // The flight lifts the lower pound (the sea) to Gatun Lake's 26 m.
    assert!((f.levels[3] - f.levels[0] - 26.0).abs() < 0.05);
    let m = lock_flight(&p, Lod::Full).unwrap();
    let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
    let lanes = f.lanes_z();
    for i in 0..3 {
        let (x0, x1) = f.chamber_x(i);
        let x = (x0 + x1) / 2.0;
        // Each step's walls stand over its upper level; the chamber between them is open
        // above the gates' reach.
        for (z0, z1) in f.walls_z() {
            assert!(
                hit(Vec3::new(x, f.top(i) - 0.5, (z0 + z1) / 2.0)),
                "step {i} wall"
            );
            assert!(!hit(Vec3::new(x, f.top(i) + 0.5, (z0 + z1) / 2.0)));
        }
        for &(z0, z1) in &lanes {
            assert!(
                !hit(Vec3::new(x, f.levels[i] + 1.0, (z0 + z1) / 2.0)),
                "step {i} lane"
            );
        }
        if i > 0 {
            assert!(f.top(i) > f.top(i - 1));
        }
    }
    // Water surfaces only at the pounds' levels, inside the lanes' walls.
    let waters: Vec<[Vec3; 3]> = m
        .triangles()
        .filter(|[a, b, c]| a.y == b.y && b.y == c.y)
        .filter(|[a, _, _]| f.levels.iter().any(|l| (l - a.y).abs() < 1e-4))
        .collect();
    assert!(!waters.is_empty());
    for t in &waters {
        for q in t {
            assert!(
                lanes.iter().any(|&(z0, z1)| (z0..=z1).contains(&q.z)),
                "water at z {}",
                q.z
            );
        }
    }
}

#[test]
fn closed_gates_bar_each_lane_at_every_head() {
    for id in ["panama-miraflores-locks", "panama-cocoli-locks"] {
        let (_, p) = shipped(id);
        let f = crate::landmarks::models::from_json(&p)
            .and_then(|(t, _)| Flight::from_params(&t))
            .unwrap();
        let m = lock_flight(&p, Lod::Mid).unwrap();
        let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
        for g in 0..=f.steps() {
            let (x0, x1) = f.gate_x(g);
            for &(z0, z1) in &f.lanes_z() {
                let q = Vec3::new((x0 + x1) / 2.0, f.levels[0] + 0.5, (z0 + z1) / 2.0);
                assert!(hit(q), "{id} gate {g}");
            }
        }
        // No gates at the far tier: walls and water only.
        let far = lock_flight(&p, Lod::Far).unwrap();
        assert!(far.colliders.len() < m.colliders.len());
    }
}

#[test]
fn the_new_locks_keep_their_basins_beside_each_chamber_stepping_down() {
    let (_, p) = shipped("panama-agua-clara-locks");
    let f = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Flight::from_params(&t))
        .unwrap();
    let (first, w, count) = f.basins.unwrap();
    assert_eq!(count, 3);
    assert!(first >= f.walls_z().last().unwrap().1);
    let m = lock_flight(&p, Lod::Full).unwrap();
    let (x0, x1) = f.chamber_x(1);
    let x = (x0 + x1) / 2.0;
    // The water in each basin, nearest first, lies lower step by step, between the chamber's
    // own two levels.
    let level = |z: f32| {
        m.triangles()
            .filter(|[a, b, c]| a.y == b.y && b.y == c.y)
            .filter(|t| {
                let (lo, hi) = t.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), q| {
                    (lo.min(q.xz()), hi.max(q.xz()))
                });
                (lo.x..=hi.x).contains(&x) && (lo.y..=hi.y).contains(&z)
            })
            .map(|[a, _, _]| a.y)
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let ys: Vec<f32> = (0..3)
        .map(|j| level(first + (j as f32 + 0.5) * w))
        .collect();
    assert!(ys[0] > ys[1] && ys[1] > ys[2], "{ys:?}");
    assert!(ys[2] > f.levels[1] && ys[0] < f.levels[2], "{ys:?}");
}

#[test]
fn bad_parameters_build_nothing() {
    let (_, p) = shipped("panama-gatun-locks");
    for (key, value) in [
        ("lanes", serde_json::json!(3)),
        ("levels_m", serde_json::json!([5.0, 2.0])),
        ("levels_m", serde_json::json!([0.0])),
        ("chamber_m", serde_json::json!([305.0, -1.0])),
        ("gates", serde_json::json!("sliding")),
        ("basins_m", serde_json::json!([10.0, 70.0, 3.0])),
    ] {
        let mut q = p.clone();
        q.insert(key.into(), value);
        assert!(lock_flight(&q, Lod::Full).is_none(), "{key}");
    }
    let mut q = p.clone();
    q.remove("centre_wall_m");
    assert!(
        lock_flight(&q, Lod::Full).is_none(),
        "twin lanes need a centre wall"
    );
}
