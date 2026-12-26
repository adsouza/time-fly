use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 2] = ["works", "show"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In by the gallery, out over the Iosif mine, round the winch, down the Rudolf mine and out over
/// the lake.
fn tour() -> Vec<Vec3> {
    let l = LEVEL_M + 2.2;
    vec![
        Vec3::new(3., 2.5, 0.),
        Vec3::new(START_X, FLOOR_M + 2., 0.),
        Vec3::new(DOWN_X, l, 0.),
        Vec3::new(IOSIF_X, l, 0.),
        Vec3::new(IOSIF_X, l, 48.),
        Vec3::new(IOSIF_X, LAKE_M + 6., 50.),
        Vec3::new(IOSIF_X, l, 48.),
        Vec3::new(IOSIF_X, l, 0.),
        Vec3::new(260., l, 0.),
        Vec3::new(269., l, 6.),
        Vec3::new(279., l, 0.),
        Vec3::new(300., l, 0.),
        Vec3::new(306., RUDOLF_M + 8., 0.),
        Vec3::new(336., RUDOLF_M + 4., 0.),
        Vec3::new(372., RUDOLF_M + 2.2, 0.),
        Vec3::new(400., RUDOLF_M + 4., 0.),
        Vec3::new(TEREZIA_X + 22., LAKE_M + 4., 3.),
    ]
}

#[test]
fn the_fly_goes_down_through_the_halls_to_the_lake() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour().windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{p}");
            }
        }
    }
}

#[test]
fn the_rock_closes_round_every_hall() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        // In each hall, clear of what stands in its middle.
        let from: Vec<Vec3> = halls
            .iter()
            .skip(1)
            .map(|h| {
                let p = 0.5 * (h.lo + h.hi);
                let up = if h.spring().is_some() { 20. } else { 2.3 };
                Vec3::new(p.x - 1.2, h.floor(p.x) + up, p.z + 1.2)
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
            assert!(m.triangles().flatten().all(|p| p.x < 54. && p.y > -5.));
        }
    }
}
