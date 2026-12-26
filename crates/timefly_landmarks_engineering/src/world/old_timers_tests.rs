use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [(&str, Age); 2] = [("works", Age::Works), ("museum", Age::Museum)];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In, past the shafts, down to the lower level, back and into the home.
fn tour(age: Age) -> Vec<Vec3> {
    let y = UPPER_M + 2.;
    let mut way = vec![
        Vec3::new(3., 2.4, 0.),
        Vec3::new(START_X, FLOOR_M + 2., 0.),
        Vec3::new(DOWN_X, y, 0.),
        Vec3::new(108., y, 0.),
        Vec3::new(108., y, -28.8),
        Vec3::new(111., y, -28.8),
        Vec3::new(130., LOWER_M + 2.3, -28.8),
        Vec3::new(152., LOWER_M + 3., -31.),
        Vec3::new(130., LOWER_M + 2.3, -28.8),
        Vec3::new(111., y, -28.8),
        Vec3::new(108., y, -28.8),
        Vec3::new(108., y, 0.),
        Vec3::new(134., y, 0.),
        Vec3::new(134., y, 28.),
        Vec3::new(134., y, 0.),
        Vec3::new(84., y, 0.),
    ];
    if age == Age::Museum {
        way.extend([
            Vec3::new(84., y, 15.),
            Vec3::new(95., y, 14.6),
            Vec3::new(97., y, 18.),
            Vec3::new(102., y, 18.),
        ]);
    }
    way
}

#[test]
fn the_fly_goes_through_both_levels_and_the_home() {
    for (phase, age) in PHASES {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour(age).windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{phase} {leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{phase} {p}");
            }
        }
    }
}

#[test]
fn the_rock_closes_round_every_drive() {
    for (phase, age) in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine(age).halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        let from: Vec<Vec3> = halls
            .iter()
            .skip(1)
            .map(|h| {
                let p = 0.5 * (h.lo + h.hi);
                Vec3::new(p.x - 0.9, h.floor(p.x) + 2.2, p.z)
            })
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_yard_is_drawn() {
    for (phase, _) in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 62. && p.y > -9.));
        }
    }
}
