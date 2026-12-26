use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 3] = ["quarry", "empty", "cellar"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::super::build(ID, Some(phase), None, lod).expect("the cellars")
}

/// Down the stair, up under the top of a pit, along a crossing to the next, and to the far end.
fn tour() -> Vec<Vec3> {
    let y = LEVEL_M + 2.6;
    let [x, _] = PITS[0];
    vec![
        Vec3::new(START_X, FLOOR_M + 2.6, 0.),
        Vec3::new(DOWN_X, y, 0.),
        Vec3::new(x + 6., y, 0.),
        Vec3::new(x + 6., LEVEL_M + 20., 0.),
        Vec3::new(x + 6., y, 0.),
        Vec3::new(CROSSINGS[0], y, 0.),
        Vec3::new(CROSSINGS[0], y, ASIDE_M),
        Vec3::new(CROSSINGS[0], y, 0.),
        Vec3::new(END_X - 5., y, 0.),
    ]
}

#[test]
fn the_fly_goes_down_the_stair_and_up_into_the_pits() {
    for phase in ["empty", "cellar"] {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour().windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{phase} {leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{p}");
            }
        }
    }
}

#[test]
fn the_chalk_closes_round_the_cellars() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        let from: Vec<Vec3> = pits()
            .iter()
            .map(|h| (0.5 * (h.lo + h.hi)).with_y(h.lo.y + 8.))
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_front_is_drawn() {
    for phase in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            for p in m.triangles().flatten() {
                // The top of the stair may show, the galleries at its foot never.
                assert!(p.x < 60. && p.y > -20., "{phase} {lod:?}: {p}");
            }
        }
    }
}
