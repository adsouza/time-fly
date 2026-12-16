use super::*;
use crate::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::setback_tower`] from JSON params, `None` where they don't parse.
fn setback_tower(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, _) = crate::models::from_json(p)?;
    super::setback_tower(&t, lod)
}

fn stage(i: usize) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "empire-state-building")
        .expect("the Empire State Building entry")
        .stages[i]
        .json()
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
        ("tiers", serde_json::json!("none")),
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

fn wtc(i: usize) -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "world-trade-center")
        .expect("the World Trade Center entry")
        .stages[i]
        .json()
}

#[test]
fn the_twin_towers_rise_then_fall_and_one_world_trade_center_follows() {
    let tops: Vec<f32> = (0..6)
        .map(|i| top(&setback_tower(&wtc(i), Lod::Mid).unwrap()))
        .collect();
    let want = [417.0, 526.7, 12.0, 2.4, POOL_RIM_M.1, 541.3];
    for (got, want) in tops.iter().zip(want) {
        assert!((got - want).abs() < 0.01, "{tops:?}");
    }
}

#[test]
fn one_world_trade_center_twists_into_eight_outward_triangles() {
    let p = wtc(5);
    let m = setback_tower(&p, Lod::Full).unwrap();
    let axis = Vec2::new(93.8, -57.2);
    let glass: Vec<[Vec3; 3]> = {
        let mut only = Model::default();
        let t: Vec<[f32; 8]> = serde_json::from_value(p["twists"].clone()).unwrap();
        twist(only.part(GLASS), &t[1]);
        only.triangles().collect()
    };
    // Eight triangles on the sides and two closing the top.
    assert_eq!(glass.len(), 10);
    for [a, b, c] in &glass {
        let n = (*b - *a).cross(*c - *a);
        let mid = (*a + *b + *c) / 3.0;
        let out = Vec3::new(mid.x - axis.x, 0.0, mid.z - axis.y);
        assert!(n.dot(out) > 0.0 || n.y > 0.0, "a face turned in at {mid}");
    }
    // Halfway up, the section is an octagon: wider across its flats than the base's half
    // turn would give, narrower than the base.
    let inside = |q: Vec3| {
        m.colliders
            .iter()
            .any(|c| ((q - c.centre).abs() - c.half).max_element() <= 0.0)
    };
    assert!(inside(Vec3::new(axis.x + 15.0, 240.0, axis.y)));
    assert!(!inside(Vec3::new(axis.x + 35.0, 240.0, axis.y)));
    assert!(inside(Vec3::new(axis.x, 500.0, axis.y)), "the spire");
}

#[test]
fn one_world_trade_center_is_glass_at_every_tier_and_nothing_else_is() {
    use crate::models::{Finish, Look};
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let looks: Vec<Look> = setback_tower(&wtc(5), lod)
            .unwrap()
            .looks()
            .into_iter()
            .map(|(l, _)| l)
            .collect();
        let glass = Look {
            colour: GLASS,
            finish: Finish::Glass,
        };
        assert!(looks.contains(&glass), "{lod:?}: {looks:?}");
        assert!(looks.contains(&Look::matte(STEEL)), "{lod:?}: the spire");
        // The towers of 1973 and the Empire State Building stay matte.
        for m in [
            setback_tower(&wtc(1), lod).unwrap(),
            setback_tower(&stage(3), lod).unwrap(),
        ] {
            assert!(m.looks().iter().all(|(l, _)| l.finish == Finish::Matte));
        }
    }
}

#[test]
fn the_memorial_pools_lie_flat_in_the_towers_footprints() {
    let pools = setback_tower(&wtc(4), Lod::Full).unwrap();
    let towers = setback_tower(&wtc(1), Lod::Mid).unwrap();
    let colours: Vec<[u8; 3]> = pools.meshes().into_iter().map(|(c, _)| c).collect();
    assert_eq!(colours, vec![BLACK_GRANITE, POOL_WATER, POOL_VOID]);
    // The water and the void lie over the pad's ground, which stands EMBED_M over the base.
    for (c, mesh) in pools.meshes() {
        if c == POOL_WATER || c == POOL_VOID {
            let Some(bevy_mesh::VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            assert!(p.iter().all(|v| v[1] > PAD_SINK_M + 0.2), "{c:?}");
        }
    }
    // Each pool sits inside a tower's collider, as the pools keep the footprints.
    for c in pools.colliders.iter() {
        assert!(towers.colliders.iter().any(|t| {
            ((Vec3::new(c.centre.x, 100.0, c.centre.z) - t.centre).abs() - t.half).max_element()
                <= 0.0
        }));
    }
}
