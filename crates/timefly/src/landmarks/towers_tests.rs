use super::*;

fn stage(i: usize) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "empire-state-building")
        .expect("the Empire State Building entry")
        .stages[i]
        .params
        .clone()
}

fn top(m: &Model) -> f32 {
    m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max)
}

#[test]
fn the_tower_stands_381_metres_and_its_antenna_443() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = setback_tower(&stage(2), lod).unwrap();
        assert!((top(&m) - 381.0).abs() < 0.01, "{lod:?}: {}", top(&m));
        let m = setback_tower(&stage(3), lod).unwrap();
        assert!((top(&m) - 443.2).abs() < 0.01, "{lod:?}: {}", top(&m));
    }
}

#[test]
fn the_hotel_before_it_rises_to_its_rooflines() {
    let m = setback_tower(&stage(0), Lod::Mid).unwrap();
    assert!((top(&m) - 69.0).abs() < 0.01);
    let m = setback_tower(&stage(1), Lod::Mid).unwrap();
    assert!((top(&m) - 82.0).abs() < 0.01);
    let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
    assert!(colours.contains(&RED_BRICK) && colours.contains(&SLATE));
    assert!(!colours.contains(&LIMESTONE));
}

#[test]
fn the_windows_show_only_close_up() {
    let colours = |lod| -> Vec<[u8; 3]> {
        setback_tower(&stage(3), lod)
            .unwrap()
            .meshes()
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    };
    assert!(colours(Lod::Full).contains(&WINDOWS));
    assert!(!colours(Lod::Mid).contains(&WINDOWS));
    // The windows stay a modest share of the close-up mesh.
    let n = setback_tower(&stage(3), Lod::Full)
        .unwrap()
        .triangles()
        .count();
    assert!(n < 4_000, "{n} triangles");
}

#[test]
fn the_fly_bounces_off_the_setbacks_and_the_mast_but_not_the_air_beside_them() {
    let m = setback_tower(&stage(3), Lod::Full).unwrap();
    let inside = |q: Vec3| {
        m.colliders
            .iter()
            .any(|c| ((q - c.centre).abs() - c.half).max_element() <= 0.0)
    };
    assert!(inside(Vec3::new(0.0, 10.0, 60.0)), "the base");
    assert!(inside(Vec3::new(-2.0, 200.0, 0.0)), "the shaft");
    assert!(inside(Vec3::new(-2.55, 420.0, 0.4)), "the antenna");
    assert!(!inside(Vec3::new(0.0, 200.0, 40.0)), "beside the shaft");
    assert!(
        !inside(Vec3::new(0.0, 30.0, 60.0)),
        "over the base's setback"
    );
}

#[test]
fn a_hipped_roof_closes_over_its_block() {
    let mut p = stage(0);
    p.insert(
        "tiers".into(),
        serde_json::json!([[0.0, 30.0, 0.0, 100.0, 0.0, 60.0, 9.0]]),
    );
    let m = setback_tower(&p, Lod::Mid).unwrap();
    // The roof's slopes cover the block's plan: its area seen from above matches the top.
    let area: f32 = m
        .triangles()
        .filter(|t| t.iter().all(|v| v.y >= 60.0))
        .map(|[a, b, c]| {
            let n = (b - a).cross(c - a);
            n.y.abs() / 2.0
        })
        .sum();
    assert!((area - 3000.0).abs() < 1.0, "{area}");
    // Every roof triangle faces up.
    for [a, b, c] in m.triangles().filter(|t| t.iter().all(|v| v.y >= 60.0)) {
        assert!((b - a).cross(c - a).y > 0.0);
    }
}

#[test]
fn a_bad_stage_builds_nothing() {
    for (key, value) in [
        ("tiers", serde_json::json!([])),
        ("tiers", serde_json::json!([[1.0, 0.0, 0.0, 1.0, 0.0, 1.0]])),
        ("tiers", serde_json::json!([[0.0, 1.0, 0.0, 1.0, 0.0]])),
        (
            "spires",
            serde_json::json!([[0.0, 0.0, 5.0, 1.0, 1.0, 0.0]]),
        ),
        ("facade", serde_json::json!("glass")),
        ("bay_m", serde_json::json!(0.0)),
    ] {
        let mut p = stage(2);
        p.insert(key.into(), value);
        assert!(setback_tower(&p, Lod::Full).is_none(), "{key}");
    }
}

#[test]
fn punched_windows_sit_one_per_bay_and_floor() {
    let mut p = stage(0);
    p.insert(
        "tiers".into(),
        serde_json::json!([[0.0, 12.0, 0.0, 12.0, 0.0, 20.0]]),
    );
    p.insert("bay_m".into(), serde_json::json!(4.0));
    p.insert("floor_m".into(), serde_json::json!(5.0));
    let m = setback_tower(&p, Lod::Full).unwrap();
    let windows = m
        .meshes()
        .into_iter()
        .find(|(c, _)| *c == WINDOWS)
        .map(|(_, mesh)| mesh.count_vertices())
        .unwrap();
    // Three bays on each of four faces, four floors, two triangles of three vertices each.
    assert_eq!(windows, 3 * 4 * 4 * 6);
}
