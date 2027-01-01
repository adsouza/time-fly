use super::*;
use timefly_landmarks_kit::whirls::Make;

fn model(phase: Option<&'static str>, lod: Lod) -> Model {
    crate::world::build("toronto-muchmusic", phase, None, lod).expect("a model")
}

#[test]
fn the_truck_is_in_the_wall_only_once_it_has_crashed_through() {
    for phase in [None, Some("studio")] {
        assert!(model(phase, Lod::Full).whirls.is_empty(), "{phase:?}");
    }
    let whirls = model(Some("truck"), Lod::Full).whirls;
    let wheels = whirls
        .iter()
        .filter(|w| matches!(w.make, Make::Wheel { .. }));
    assert_eq!((whirls.len(), wheels.count()), (4, 2));
    // All of it hangs clear of the wall, over the yard.
    for w in &whirls {
        assert!(w.at.x > QUEEN[1] + 0.3, "{:?}", w.at);
        assert!((8. ..13.).contains(&w.at.y), "{:?}", w.at);
    }
}

/// The truck still drives: the top of each front wheel goes the way its nose points, out of the
/// wall and up, and each beacon looks all round.
#[test]
fn its_wheels_drive_it_out_of_the_wall_and_its_beacons_go_round() {
    for w in model(Some("truck"), Lod::Full).whirls {
        let (_, before) = w.pose(0.);
        let (_, after) = w.pose(0.02);
        match w.make {
            Make::Wheel { radius } => {
                let top = before.inverse() * Vec3::Y * radius;
                let moved = after * top - before * top;
                assert!(moved.x > 0.02, "{moved}");
            }
            Make::Beacon { .. } => {
                let half = f64::from(w.turn_s) / 2.;
                let looks = [0., half].map(|t| w.pose(t).1 * Vec3::X);
                assert!(looks[0].dot(looks[1]) < -0.99);
            }
        }
    }
}

#[test]
fn the_yard_is_open_and_the_wings_are_solid() {
    use crate::interiors::probe::hits;
    let m = model(Some("truck"), Lod::Full);
    for z in -8..4 {
        let p = Vec3::new(20., 3., z as f32);
        assert!(!hits(&m.colliders, p, 0.4), "{p}");
    }
    for p in [[0., 10., -25.], [-18., 10., 20.], [10., 5., 20.]] {
        assert!(hits(&m.colliders, p.into(), 0.1), "{p:?}");
    }
    // Over the wing on Richmond Street there is sky.
    assert!(!hits(&m.colliders, Vec3::new(10., 14., 20.), 0.4));
}
