use super::*;
use crate::landmarks::models::Collider;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::moai_row`] from JSON params, `None` where they don't parse.
fn moai_row(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::landmarks::models::from_json(p)?;
    super::moai_row(&t, lod)
}

/// The shipped stage of `id` from `year`.
fn stage(id: &str, year: i32) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("{id}"))
        .stages
        .iter()
        .find(|s| s.from == year)
        .unwrap_or_else(|| panic!("{id} {year}"))
        .json()
}

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

fn bounds(m: &Model) -> (Vec3, Vec3) {
    m.triangles()
        .flatten()
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

#[test]
fn standing_figures_rise_their_height_over_the_ahu_with_their_backs_to_the_sea() {
    let p = stage("ahu-tongariki", 1996);
    let row = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Row::from_params(&t))
        .unwrap();
    assert_eq!(row.heights.len(), 15);
    let m = moai_row(&p, Lod::Full).unwrap();
    let (lo, hi) = bounds(&m);
    // Its low wings run out past the platform's ends.
    assert!(row.wings.x > 0.0);
    assert!((hi.x - (row.ahu.x / 2.0 + row.wings.x)).abs() < 0.01 && (lo.x + hi.x).abs() < 0.01);
    let tallest = row.heights.iter().copied().fold(0.0, f32::max);
    let crowned = row
        .pukao
        .iter()
        .map(|&i| 1.22 * row.heights[i])
        .fold(0.0, f32::max);
    assert!(
        (hi.y - (row.ahu.y + tallest.max(crowned))).abs() < 0.5,
        "{}",
        hi.y
    );
    let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
    for (i, &h) in row.heights.iter().enumerate() {
        let x = row.x(i);
        assert!(hit(Vec3::new(x, row.ahu.y + 0.8 * h, 0.0)), "figure {i}");
        // The face is on the facing side: the nose stands out that way.
        let nose = m
            .triangles()
            .flatten()
            .filter(|q| {
                (q.x - x).abs() < 0.05 * h
                    && q.y > row.ahu.y + 0.66 * h
                    && q.y < row.ahu.y + 0.7 * h
            })
            .map(|q| q.z * row.facing)
            .fold(f32::MIN, f32::max);
        assert!(nose > 0.2 * h, "figure {i}: {nose}");
    }
}

#[test]
fn toppled_figures_lie_face_down_in_front_of_the_ahu() {
    for (id, year) in [("ahu-tongariki", 1800), ("ahu-akivi", 1800)] {
        let p = stage(id, year);
        let row = crate::landmarks::models::from_json(&p)
            .and_then(|(t, _)| Row::from_params(&t))
            .unwrap();
        let m = moai_row(&p, Lod::Mid).unwrap();
        let (lo, hi) = bounds(&m);
        let tallest = row.heights.iter().copied().fold(0.0, f32::max);
        // Nothing stands above the ahu by more than a figure lying down.
        assert!(hi.y < row.ahu.y.max(0.4 * tallest) + 0.1, "{id}: {}", hi.y);
        assert!(lo.y > -0.6, "{id}");
        // They lie on the facing side, out to about a figure's height.
        let out = if row.facing > 0.0 { hi.z } else { -lo.z };
        assert!(out > row.ahu.z / 2.0 + 0.8 * tallest, "{id}: {out}");
    }
}

#[test]
fn the_tsunami_carried_tongariki_s_figures_inland_and_turned_them() {
    let p = stage("ahu-tongariki", 1960);
    let row = crate::landmarks::models::from_json(&p)
        .and_then(|(t, _)| Row::from_params(&t))
        .unwrap();
    assert_eq!(row.pose, Pose::Scattered);
    let lying = stage("ahu-tongariki", 1800);
    let reach = |m: &Model| {
        let (lo, hi) = bounds(m);
        if row.facing > 0.0 { hi.z } else { -lo.z }
    };
    let (a, b) = (
        moai_row(&p, Lod::Mid).unwrap(),
        moai_row(&lying, Lod::Mid).unwrap(),
    );
    assert!(reach(&a) > reach(&b) + 5.0);
    // Seeded: the same every time.
    let again = moai_row(&p, Lod::Mid).unwrap();
    assert_eq!(bounds(&a), bounds(&again));
}

#[test]
fn bad_parameters_build_nothing() {
    let p = stage("ahu-tongariki", 1996);
    for (key, value) in [
        ("pose", serde_json::json!("kneeling")),
        ("face", serde_json::json!("up")),
        ("moai_m", serde_json::json!([])),
        ("moai_m", serde_json::json!([40.0])),
        ("pukao", serde_json::json!([99])),
        ("ahu_m", serde_json::json!([5.0, 2.0, 1.0])),
        ("wings_m", serde_json::json!([40.0, 9.0])),
        ("wings_m", serde_json::json!([-1.0, 1.0])),
    ] {
        let mut q = p.clone();
        q.insert(key.into(), value);
        assert!(moai_row(&q, Lod::Full).is_none(), "{key}");
    }
}
