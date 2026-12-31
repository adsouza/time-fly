use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 3] = ["full", "cleared", "shown"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::super::build(ID, Some(phase), None, lod).expect("the tomb")
}

/// Down the steps and the corridor, to the king and on to his treasury, and into the annexe.
fn tour() -> Vec<Vec3> {
    let ante = |x: f32, z: f32| Vec3::new(x, ANTE_M + 1.4, z);
    let deep = |x: f32, up: f32, z: f32| Vec3::new(x, DEEP_M + up, z);
    vec![
        Vec3::new(3., 2.0, 0.),
        Vec3::new(START_X + 0.4, FLOOR_M + 1.4, 0.),
        Vec3::new(10.8, FLOOR_M + 1.4, 0.),
        Vec3::new(16.4, corridor().lo.y + 1.2, 0.),
        Vec3::new(17.4, corridor().lo.y + 1.2, 0.),
        ante(25.1, 0.) - Vec3::Y * 0.2,
        ante(27.7, 0.),
        ante(27.9, 4.3),
        deep(27.9, 2.2, 5.9),
        deep(31.6, 2.2, 6.1),
        deep(27.0, 2.2, 6.1),
        deep(26.6, 1.1, 8.1),
        deep(23.2, 1.3, 8.1),
        deep(26.6, 1.1, 8.1),
        deep(27.9, 2.2, 5.9),
        ante(27.9, 4.3),
        ante(27.7, -1.2),
        Vec3::new(27.8, ANTE_M + 0.9, -2.45),
        Vec3::new(29.4, ANTE_M + 0.65, -2.45),
        Vec3::new(30.7, ANTE_M + 0.65, -2.45),
        deep(31.6, 1.7, -2.3),
    ]
}

#[test]
fn the_fly_goes_through_every_room_of_tutankhamuns_tomb() {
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
    }
}

#[test]
fn the_rock_closes_round_tutankhamuns_tomb() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        lamps_hang(&m, &halls);
        closed(&m, &halls, |p| p.x < START_X);
        let from: Vec<Vec3> = tour().into_iter().skip(5).collect();
        whole(&m, &from);
    }
}

#[test]
fn four_painted_walls_look_on_tutankhamuns_coffin() {
    let m = at("full", Lod::Full);
    let c = chamber();
    let mid = 0.5 * (c.lo + c.hi);
    let mut names = std::collections::BTreeSet::new();
    for one in &m.paintings {
        names.insert(one.picture);
        for p in &one.corners {
            assert!(p.out.dot(mid - p.at) > 0., "{} {}", one.picture, p.at);
        }
    }
    assert_eq!(names.len(), 4);
}
