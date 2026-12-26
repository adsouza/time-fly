use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 3] = ["works", "mosque", "show"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In at the gate, to the mosque and Sheesh Mahal, over the bridge and down the Assembly Hall.
fn tour() -> Vec<Vec3> {
    let f = LEVEL_M;
    vec![
        Vec3::new(3., 2.5, 0.),
        Vec3::new(START_X, FLOOR_M + 2., 0.),
        Vec3::new(98., tunnel().floor(98.) + 2.2, 0.),
        Vec3::new(98., tunnel().floor(98.) + 2.2, 13.),
        Vec3::new(98., tunnel().floor(98.) + 2.2, 0.),
        Vec3::new(END_X, f + 2.2, 0.),
        Vec3::new(181., f + 2., 0.),
        Vec3::new(181., f + 2., -36.),
        Vec3::new(181., f + 2., 22.),
        Vec3::new(181., f + 2., 40.),
        Vec3::new(181., f + 2., 10.),
        Vec3::new(184., f + 2., 0.),
        Vec3::new(262., f + 2., 0.),
        Vec3::new(303., f + 2.2, 0.),
        Vec3::new(320., f + 6., 0.),
        Vec3::new(320., DEEP_M + 8., 0.),
    ]
}

#[test]
fn the_fly_passes_the_mosque_and_the_bridge_into_the_assembly_hall() {
    let m = at("show", Lod::Full);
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
fn at_every_date_the_rock_closes_round_the_halls_dug_by_then() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine(Age::of(phase).unwrap()).halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        // The middle of each hall, or beside what stands there.
        let from: Vec<Vec3> = halls
            .iter()
            .skip(1)
            .map(|h| {
                let p = 0.5 * (h.lo + h.hi);
                Vec3::new(p.x - 2., h.floor(p.x) + 2.3, p.z + 2.2)
            })
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_portal_is_drawn() {
    for phase in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 50. && p.y > -4.));
        }
    }
}
