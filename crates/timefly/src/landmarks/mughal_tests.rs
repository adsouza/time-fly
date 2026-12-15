use super::*;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::mughal`] from JSON params, `None` where they don't parse.
fn mughal(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::mughal(&t, lod)
}

fn entry() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "taj-mahal")
        .expect("the Taj Mahal entry")
}

fn params() -> Map<String, Value> {
    entry().stages[0].json()
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max)
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|c| {
        ((bevy::prelude::Quat::from_rotation_y(-c.yaw) * (p - c.centre)).abs() - c.half)
            .max_element()
            <= 0.0
    })
}

#[test]
fn the_tomb_rises_to_its_finial_over_the_plinth() {
    let m = mughal(&params(), Lod::Full).unwrap();
    let stage = &entry().stages[0];
    assert!(
        (top(&m) - stage.top_m.unwrap() as f32).abs() < 0.01,
        "{}",
        top(&m)
    );
    let (complex, _): (Complex, _) = crate::landmarks::models::from_json(&params()).unwrap();
    let tomb = complex.blocks[0].at_m;
    // The fly bounces off the dome and the plinth, not the garden's air.
    assert!(hits(&m, Vec3::new(tomb[0], 50.0, tomb[1])));
    assert!(hits(&m, Vec3::new(tomb[0] + 50.0, 3.0, tomb[1] + 50.0)));
    assert!(!hits(&m, Vec3::new(tomb[0] - 300.0, 3.0, 40.0)));
}

#[test]
fn the_complex_is_symmetric_about_its_axis() {
    let m = mughal(&params(), Lod::Mid).unwrap();
    let (mut zs, mut lo) = (0.0f64, 0.0f64);
    for t in m.triangles() {
        for p in t {
            zs += f64::from(p.z);
            lo = lo.min(f64::from(p.z));
        }
    }
    let n = m.triangles().count() as f64 * 3.0;
    assert!((zs / n).abs() < 0.5, "{}", zs / n);
    let hi = m
        .triangles()
        .flatten()
        .map(|p| p.z)
        .fold(f32::MIN, f32::max);
    assert!((f64::from(hi) + lo).abs() < 1.0);
    // Everything inside the footprint.
    let [l, w] = entry().footprint.rect;
    assert!(
        m.triangles()
            .flatten()
            .all(|p| f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0)
    );
}

#[test]
fn closer_tiers_carry_more_detail_within_budget() {
    let n = |lod| mughal(&params(), lod).unwrap().triangles().count();
    let (full, mid, far) = (n(Lod::Full), n(Lod::Mid), n(Lod::Far));
    assert!(full > mid && mid > far, "{full} {mid} {far}");
    assert!(full < 80_000, "{full} triangles at full detail");
    assert!(far < 10_000, "{far} triangles far");
}

#[test]
fn a_lathe_is_closed_and_faces_out() {
    let mut m = Model::default();
    let dome = onion(16.5, 13.5, 38.5, 66.5);
    lathe(m.smooth_part(DOME_MARBLE), Vec2::ZERO, &dome, 24, 0.0);
    let vol: f32 = m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
    assert!(vol > 0.0);
    // Close to the solid it bounds (a slice-wise sum of discs).
    let discs: f32 = dome
        .windows(2)
        .map(|w| {
            let (r0, y0, r1, y1) = (w[0].0, w[0].1, w[1].0, w[1].1);
            std::f32::consts::PI * (y1 - y0) * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
        })
        .sum::<f32>();
    assert!((vol / discs - 1.0).abs() < 0.03, "{vol} {discs}");
}

#[test]
fn bad_parameters_make_no_complex() {
    use serde_json::json;
    let with = |f: &dyn Fn(&mut Map<String, Value>)| {
        let mut p = params();
        f(&mut p);
        mughal(&p, Lod::Far).is_none()
    };
    // A dome narrower than its drum; an unknown face; a roof under its base; an unknown key.
    assert!(with(&|p| {
        p["blocks"][0]["domes"][0]["bulb_m"][0] = json!(5.0);
    }));
    assert!(with(&|p| {
        p["blocks"][0]["arches"][0] = json!("north");
    }));
    assert!(with(&|p| {
        p["blocks"][1]["top_m"] = json!(0.5);
    }));
    assert!(with(&|p| {
        p.insert("gazebos".into(), json!([]));
    }));
    assert!(!with(&|_| {}));
}

fn agra() -> &'static timefly_core::landmarks::table::Entry {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "agra-fort")
        .expect("the Agra Fort entry")
}

fn vertices(m: &Model, colour: [u8; 3]) -> usize {
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .map(|(_, mesh)| mesh.count_vertices())
        .sum()
}

#[test]
fn agra_fort_builds_inside_its_walls_at_every_stage() {
    let e = agra();
    let [l, w] = e.footprint.rect;
    let mut last = 0;
    for s in &e.stages {
        let m = mughal(&s.json(), Lod::Full).expect("builds");
        for p in m.triangles().flatten() {
            assert!(
                f64::from(p.x.abs()) <= l / 2.0 && f64::from(p.z.abs()) <= w / 2.0,
                "{} {p}",
                s.from
            );
        }
        // Each stage adds to the last: Shah Jahan's palaces, the mosque, the barracks.
        let n = m.triangles().count();
        assert!(n > last, "{} {n} {last}", s.from);
        last = n;
        // The inner rampart stands seventy feet.
        assert!(hits(&m, Vec3::new(0.0, 21.0, 0.0)) || top(&m) >= 21.4);
    }
    let first = mughal(&e.stages[0].json(), Lod::Full).unwrap();
    let last = mughal(&e.stages.last().unwrap().json(), Lod::Full).unwrap();
    assert_eq!(vertices(&first, PLASTER), 0);
    assert!(vertices(&last, PLASTER) > 0 && vertices(&last, MARBLE) > 0);
}

#[test]
fn a_turned_block_turns_its_mass_and_colliders() {
    use serde_json::json;
    let block = |yaw: f32| {
        let p = json!({"blocks": [{"at_m": [10.0, 0.0], "size_m": [40.0, 10.0], "top_m": 8.0,
            "stone": "plaster", "yaw_deg": yaw}]});
        mughal(p.as_object().unwrap(), Lod::Full).unwrap()
    };
    let (straight, turned) = (block(0.0), block(90.0));
    let span = |m: &Model, f: fn(Vec3) -> f32| {
        let v: Vec<f32> = m.triangles().flatten().map(f).collect();
        v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
    };
    assert!(span(&straight, |p| p.x) > 35.0 && span(&straight, |p| p.z) < 15.0);
    assert!(span(&turned, |p| p.z) > 35.0 && span(&turned, |p| p.x) < 15.0);
    // Turned about its own centre, and its collider with it.
    assert!(hits(&turned, Vec3::new(10.0, 4.0, 18.0)));
    assert!(!hits(&turned, Vec3::new(28.0, 4.0, 0.0)));
}
