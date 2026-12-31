use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 2] = ["dug", "dome"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mines")
}

/// Down the slope, along a crossing to a shaft and up it, and to the far end.
fn tour() -> Vec<Vec3> {
    let y = LEVEL_M + 2.;
    let x = CROSSINGS[0];
    let foot = ASIDE_M - 1.4;
    vec![
        Vec3::new(START_X, FLOOR_M + 2., 0.),
        Vec3::new(DOWN_X, y, 0.),
        Vec3::new(x, y, 0.),
        Vec3::new(x, y, foot),
        Vec3::new(x, LEVEL_M + 5.6, foot),
        Vec3::new(x, y, foot),
        Vec3::new(x, y, 0.),
        Vec3::new(END_X - 2., y, 0.),
    ]
}

#[test]
fn the_fly_goes_down_to_the_flints() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour().windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{phase} {leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{p}");
            }
        }
        let halls = mine().halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        // A step aside from the rope and the ladder.
        let from: Vec<Vec3> = shafts()
            .iter()
            .map(|h| (0.5 * (h.lo + h.hi)).with_y(h.lo.y + 2.) + Vec3::X)
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_top_is_drawn() {
    for phase in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            for p in m.triangles().flatten() {
                assert!(p.x < 60. && p.y > -9.5, "{phase} {lod:?}: {p}");
            }
        }
    }
}
