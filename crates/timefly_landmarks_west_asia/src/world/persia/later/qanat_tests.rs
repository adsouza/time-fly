use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

fn at(phase: &str, lod: Lod) -> Model {
    super::super::super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// Down the steps, up a well and down again, into the branch, and to the foot of the mother well.
fn tour() -> Vec<Vec3> {
    let (y, deep) = (FLOOR_M + 1.8, DEEP_M + 1.7);
    vec![
        Vec3::new(3., 2.2, 0.),
        Vec3::new(START_X, y, 0.),
        Vec3::new(STEPS[0], y, 0.),
        Vec3::new(STEPS[1], deep + 0.2, 0.),
        Vec3::new(131., deep, 0.),
        Vec3::new(131., DEEP_M + WELL_M - 4., 0.),
        Vec3::new(131., deep, 0.),
        Vec3::new(169.7, deep, 0.),
        Vec3::new(169.7, deep, 20.),
        Vec3::new(169.7, deep, 0.),
        Vec3::new(END_X + 4., deep, 0.),
        Vec3::new(END_X + 4., DEEP_M + 5.5, 0.),
    ]
}

#[test]
fn the_fly_goes_down_the_steps_and_along_the_stream() {
    let m = at("now", Lod::Full);
    let rooms = Cavity(m.rooms.clone());
    for leg in tour().windows(2) {
        assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
        for i in 0..=100 {
            let p = leg[0].lerp(leg[1], i as f32 / 100.);
            assert!(rooms.contains(p.as_dvec3()), "{p}");
        }
    }
}

#[test]
fn the_earth_closes_round_the_passage() {
    for phase in ["water", "now"] {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        let from: Vec<Vec3> = halls
            .iter()
            .skip(1)
            .map(|h| {
                let mid = 0.5 * (h.lo + h.hi);
                mid.with_y(h.floor(mid.x) + 1.8)
            })
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_portal_is_drawn() {
    for phase in ["water", "now"] {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 50. && p.y > -4.));
        }
    }
}
