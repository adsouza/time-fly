use super::*;
use crate::landmarks::models::Collider;
use crate::landmarks::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::bascule_bridge`] from JSON params, `None` where they don't parse.
fn bascule_bridge(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, seat) = crate::landmarks::models::from_json(p)?;
    super::bascule_bridge(&t, &seat, lod)
}

/// The shipped Tower Bridge stage in `paint`.
fn tower_bridge(paint: &str) -> Map<String, Value> {
    let i = match paint {
        "chocolate" => 0,
        "battleship_grey" => 1,
        _ => 2,
    };
    let mut p = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "tower-bridge")
        .expect("the Tower Bridge entry")
        .stages[i]
        .json();
    p.insert("approach_end_m".into(), serde_json::json!([6.0, 5.0]));
    p
}

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

#[test]
fn the_towers_rise_65_metres_and_the_model_centres_on_its_length() {
    let entry = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "tower-bridge")
        .unwrap();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = bascule_bridge(&tower_bridge("blue_white"), lod).unwrap();
        let pts: Vec<Vec3> = m.triangles().flatten().collect();
        let top = pts.iter().map(|p| p.y).fold(0.0, f32::max);
        // The turrets' spires stand a little over the roofs' peak at close range.
        assert!((65.0 - 1e-3..75.0).contains(&top), "{lod:?} {top}");
        let (lo, hi) = pts
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| {
                (a.min(p.x), b.max(p.x))
            });
        assert!((lo + hi).abs() < 0.5, "{lo} .. {hi}");
        assert!(f64::from(hi - lo) <= entry.footprint.rect[0] + 0.5);
        assert!(m.colliders.len() < 200, "{}", m.colliders.len());
    }
}

#[test]
fn the_road_runs_through_the_towers_and_the_fly_bounces_off_the_rest() {
    let p = tower_bridge("blue_white");
    let br = crate::landmarks::models::from_json(&p)
        .and_then(|(t, seat)| Bascule::from_params(&t, &seat))
        .unwrap();
    let m = bascule_bridge(&p, Lod::Full).unwrap();
    let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
    let [t0, _] = br.towers_x();
    let x = t0 + br.shift;
    assert!(!hit(Vec3::new(x, br.road + 4.0, 0.0)), "through the arch");
    assert!(hit(Vec3::new(x, br.road + 4.0, 8.5)), "beside the arch");
    assert!(hit(Vec3::new(x, 55.0, 0.0)), "the tower's top");
    assert!(hit(Vec3::new(br.shift, 42.5, 7.3)), "a walkway");
    assert!(!hit(Vec3::new(br.shift, 30.0, 0.0)), "under the walkways");
    assert!(hit(Vec3::new(br.shift, br.road - 0.5, 0.0)), "the bascules");
    assert!(
        !hit(Vec3::new(br.shift, br.road + 3.0, 0.0)),
        "over the road"
    );
}

#[test]
fn the_chains_hang_from_the_towers_to_the_shore_towers_over_the_road() {
    let br = crate::landmarks::models::from_json(&tower_bridge("chocolate"))
        .and_then(|(t, seat)| Bascule::from_params(&t, &seat))
        .unwrap();
    let [t0, t1] = br.towers_x();
    let [s0, _] = br.shores_x();
    let from = s0 + br.shore.x / 2.0;
    let to = t0 - br.tower.x / 2.0;
    assert!((br.chain(to).unwrap() - br.chain_top).abs() < 1e-3);
    assert!((br.chain(from).unwrap() - (br.shore.z - 1.0)).abs() < 1e-3);
    for i in 0..=50 {
        let x = from + (to - from) * i as f32 / 50.0;
        assert!(br.chain(x).unwrap() >= br.road + CHAIN_LOW_M - 1e-3);
    }
    assert!(br.chain(0.0).is_none() && br.chain((t0 + t1) / 2.0).is_none());
}

#[test]
fn the_paint_turns_blue_and_white() {
    let colours = |paint| -> Vec<[u8; 3]> {
        bascule_bridge(&tower_bridge(paint), Lod::Mid)
            .unwrap()
            .meshes()
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    };
    assert!(colours("chocolate").contains(&CHOCOLATE) && !colours("chocolate").contains(&BLUE));
    assert!(colours("battleship_grey").contains(&BATTLESHIP_GREY));
    assert!(colours("blue_white").contains(&BLUE) && colours("blue_white").contains(&WHITE));
}

#[test]
fn bad_parameters_build_nothing() {
    for (key, value) in [
        ("arch_m", serde_json::json!([30.0, 12.0])),
        ("walkway_m", serde_json::json!([20.0, 5.0, 3.0])),
        ("walkway_m", serde_json::json!([50.0, 5.0, 3.0])),
        ("chain_top_m", serde_json::json!(60.0)),
        ("paint", serde_json::json!("pink")),
        ("road_m", serde_json::json!(2.0)),
    ] {
        let mut p = tower_bridge("blue_white");
        p.insert(key.into(), value);
        assert!(
            crate::landmarks::models::from_json(&p)
                .and_then(|(t, seat)| Bascule::from_params(&t, &seat))
                .is_none(),
            "{key}"
        );
    }
}
