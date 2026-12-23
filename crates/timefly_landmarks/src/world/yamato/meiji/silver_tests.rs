use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

fn at(phase: &str, lod: Lod) -> Model {
    super::super::super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In at the hole, up a drift each side, and down the shaft.
fn tour() -> Vec<Vec3> {
    let y = FLOOR_M + 1.8;
    vec![
        Vec3::new(3., 2.2, 0.),
        Vec3::new(START_X, y, 0.),
        Vec3::new(62., y, 0.),
        Vec3::new(62., y, 12.),
        Vec3::new(62., y, 0.),
        Vec3::new(87., y, 0.),
        Vec3::new(87., y, -14.),
        Vec3::new(87., y, 0.),
        Vec3::new(END_X + 6.5, y + 0.4, 0.),
        Vec3::new(END_X + 6.5, FLOOR_M - SHAFT_M + 3., 0.),
    ]
}

#[test]
fn the_fly_goes_up_the_drifts_and_down_the_shaft() {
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
fn the_rock_closes_round_the_passage() {
    for phase in ["works", "now"] {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        let from: Vec<Vec3> = halls
            .iter()
            .skip(1)
            .map(|h| (0.5 * (h.lo + h.hi)).with_y(h.lo.y + 1.8))
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_portal_is_drawn() {
    for phase in ["works", "now"] {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 50. && p.y > -4.));
        }
    }
}
