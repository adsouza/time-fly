use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits};

fn at(lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "grand-central")
        .unwrap();
    let stage = standing_at(e, YearsBp::of_year(2026)).unwrap();
    match &stage.params {
        timefly_core::landmarks::params::Params::WorldSite(ws) => {
            crate::world::build(&ws.site, ws.phase.as_deref(), None, lod).unwrap()
        }
        _ => panic!(),
    }
}

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn flight(m: &Model, points: &[Vec3]) -> Option<Vec3> {
    points.windows(2).find_map(|w| blocked(m, w[0], w[1]))
}

#[test]
fn the_fly_enters_from_42nd_street_and_rises_under_the_vault() {
    let c = axis();
    for lod in [Lod::Full, Lod::Mid] {
        let m = at(lod);
        for x in DOORS_X {
            let path = [
                p(x, 3., 70.),
                p(x, 3., 27.),
                p(0., 8., 27.),
                p(0., 8., 10.),
                p(0., 30., 8.),
                p(30., 36., c),
                p(-30., 36., c),
            ];
            assert_eq!(flight(&m, &path), None, "door {x}, {lod:?}");
        }
        // Up to the balcony at each end and out by a passage beside the stairs.
        for sign in [-1., 1.] {
            for [z0, z1] in PASSAGES {
                let z = (z0 + z1) * 0.5;
                let onto = [p(0., 12., z), p(sign * 39., 9., z)];
                assert_eq!(flight(&m, &onto), None, "balcony {sign} {z}, {lod:?}");
                let out = [p(0., 12., z), p(0., 4., z), p(sign * 49.5, 4., z)];
                assert_eq!(flight(&m, &out), None, "passage {sign} {z}, {lod:?}");
            }
        }
    }
}

#[test]
fn the_terminal_is_closed_round_its_rooms() {
    let c = axis();
    for lod in [Lod::Full, Lod::Mid] {
        let m = at(lod);
        // The vault's crown, the waiting room's ceiling, the north wall, the lunette's glass.
        assert!(hits(&m.colliders, p(0., SPRING_M + half() + 0.5, c), 0.1));
        assert!(hits(&m.colliders, p(0., HALL_TOP_M + 2., 27.), 0.1));
        assert!(blocked(&m, p(0., 10., c), p(0., 10., -40.)).is_some());
        assert!(blocked(&m, p(30., SPRING_M + 7., c), p(60., SPRING_M + 7., c)).is_some());
        // The booth and its clock, the stairs and the balconies.
        assert!(hits(&m.colliders, p(0., 2., c), 0.1));
        assert!(hits(&m.colliders, p(0., 4.8, c), 0.1));
        assert!(hits(&m.colliders, p(BALCONY_X + 2., 6.5, c), 0.1));
        assert!(!hits(&m.colliders, p(0., 10., 27.), 0.1));
        assert!(!hits(&m.colliders, p(0., 30., c), 0.1));
    }
    let far = at(Lod::Far);
    assert!(hits(&far.colliders, p(0., 10., c), 0.1));
    assert!(hits(&far.colliders, p(0., 10., 27.), 0.1));
}
