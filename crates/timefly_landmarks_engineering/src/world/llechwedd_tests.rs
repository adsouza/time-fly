use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [(&str, Age); 3] = [
    ("works", Age::Works),
    ("show", Age::Show),
    ("nets", Age::Nets),
];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// Down the incline, in and out of each chamber, over the lake and up through the nets.
fn tour() -> Vec<Vec3> {
    let slope = incline();
    let on = |x: f32| Vec3::new(x, slope.floor(x) + 2.4, -1.4);
    let mut way = vec![
        Vec3::new(3., 2.6, -0.6),
        Vec3::new(START_X, FLOOR_M + 2.4, -0.6),
        Vec3::new(TOP_X, TOP_M + 2.5, -1.2),
    ];
    for [neck, room] in chambers() {
        let x = 0.5 * (neck.lo.x + neck.hi.x);
        let into = |z: f32, up: f32| Vec3::new(x, room.floor(x) + up, z);
        let edge = if room.lo.z < 0. { -11.5 } else { 11.5 };
        let mid = 0.5 * (room.lo.z + room.hi.z);
        way.extend([
            on(x),
            into(edge, 2.6),
            into(mid, 5.),
            into(edge, 2.6),
            on(x),
        ]);
    }
    let y = LOWEST_M + 2.6;
    way.extend([
        Vec3::new(FOOT_X + 1., y, -1.2),
        Vec3::new(168.5, y, -1.2),
        Vec3::new(168.5, y, 14.5),
        Vec3::new(178., y + 3., 28.),
        Vec3::new(168.5, y, 14.5),
        Vec3::new(168.5, y, -1.2),
        Vec3::new(188., y, -1.2),
        Vec3::new(188., y, -14.),
        Vec3::new(188., y, -31.),
        Vec3::new(188., LOWEST_M + 30., -31.),
    ]);
    way
}

#[test]
fn the_fly_goes_down_the_vein_and_up_through_the_nets() {
    for (phase, _) in PHASES {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour().windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{phase} {leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{phase} {p}");
            }
        }
    }
}

#[test]
fn the_slate_closes_round_every_chamber() {
    for (phase, _) in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        whole(&m, &[Vec3::new(152., LOWEST_M + 2.2, -1.4)]);
    }
}

#[test]
fn from_afar_only_the_yard_is_drawn() {
    for (phase, _) in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 64. && p.y > -9.));
        }
    }
}
