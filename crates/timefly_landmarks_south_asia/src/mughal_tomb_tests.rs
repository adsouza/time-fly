use serde_json::{Map, Value};

use super::*;
use crate::interiors::probe::{blocked, hits, volume};
use crate::models::ShippedJson;

fn taj(lod: Lod) -> Model {
    let p: Map<String, Value> = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "taj-mahal")
        .expect("the Taj Mahal")
        .stages[0]
        .json();
    let (t, _) = crate::models::from_json(&p).expect("params");
    super::super::mughal::mughal(&t, lod).expect("the complex")
}

fn flight(m: &Model, points: &[Vec3]) -> Option<Vec3> {
    points.windows(2).find_map(|w| blocked(m, w[0], w[1]))
}

/// The tomb's centre and its floor.
const C: Vec2 = Vec2::new(225.0, 0.0);
const FLOOR: f32 = 6.5;

#[test]
fn the_fly_enters_each_iwan_and_rises_under_the_inner_dome() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = taj(lod);
        for axis in [Vec2::NEG_X, Vec2::X, Vec2::Y, Vec2::NEG_Y] {
            let outside = C + axis * 40.0;
            let path = [
                Vec3::new(outside.x, FLOOR + 3.5, outside.y),
                Vec3::new(C.x, FLOOR + 3.5, C.y) + Vec3::new(axis.x, 0.0, axis.y) * 6.0,
            ];
            assert_eq!(flight(&m, &path), None, "iwan {axis}, {lod:?}");
            // Up into the iwan's height.
            let iwan = C + axis * 24.0;
            let up = [
                Vec3::new(iwan.x, FLOOR + 1.0, iwan.y),
                Vec3::new(iwan.x, FLOOR + 19.0, iwan.y),
            ];
            assert_eq!(flight(&m, &up), None, "iwan {axis} height, {lod:?}");
        }
        let rise = [
            Vec3::new(C.x - 6.0, FLOOR + 3.5, C.y),
            Vec3::new(C.x - 6.0, FLOOR + 10.0, C.y),
            Vec3::new(C.x, FLOOR + 10.0, C.y),
            Vec3::new(C.x, FLOOR + 22.5, C.y),
        ];
        assert_eq!(flight(&m, &rise), None, "chamber, {lod:?}");
    }
}

#[test]
fn the_tomb_stays_solid_round_its_voids() {
    let m = taj(Lod::Full);
    assert!(volume(&m) > 0.0);
    for (what, q) in [
        ("inner dome's crown", Vec3::new(C.x, FLOOR + 23.75, C.y)),
        ("roof slab", Vec3::new(C.x, 31.2, C.y)),
        ("corner mass", Vec3::new(C.x + 20.0, 15.0, C.y + 15.0)),
        ("beside the passage", Vec3::new(C.x - 12.0, 10.0, C.y + 4.0)),
        ("over the passage", Vec3::new(C.x - 12.0, FLOOR + 8.0, C.y)),
        ("over the iwan", Vec3::new(C.x - 24.0, FLOOR + 22.0, C.y)),
        (
            "chamber's diagonal wall",
            Vec3::new(C.x + 7.0, 10.0, C.y + 7.0),
        ),
        ("cenotaph", Vec3::new(C.x, FLOOR + 1.0, C.y)),
    ] {
        assert!(hits(&m.colliders, q, 0.1), "{what}");
    }
    // Far off the tomb is its solid block.
    let far = taj(Lod::Far);
    assert!(hits(&far.colliders, Vec3::new(C.x, 15.0, C.y), 0.1));
}
