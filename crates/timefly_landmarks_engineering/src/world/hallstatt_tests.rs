use super::super::replaces_track;
use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [(&str, Age); 4] = [
    ("hearts", Age::Hearts),
    ("works", Age::Works),
    ("visits", Age::Visits),
    ("staircase", Age::Staircase),
];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

fn tour(age: Age) -> Vec<Vec3> {
    let y = FLOOR_M + 2.2;
    let mut way = vec![Vec3::new(3., 2.5, 0.), Vec3::new(START_X, y, 0.)];
    if age == Age::Hearts {
        way.extend([
            Vec3::new(ADIT_X + 2., y, 0.),
            Vec3::new(144., 14., 0.),
            Vec3::new(168., 8., 0.),
            Vec3::new(226., 12., 0.),
            Vec3::new(240., y + 1., 0.),
            Vec3::new(HEARTS_X - 3., y, 0.),
        ]);
        return way;
    }
    way.extend([
        Vec3::new(STORE_X[1], y, 0.),
        Vec3::new(LANDING_X[0] + 1., LANDING_M + 2.2, 0.),
        Vec3::new(LANDING_X[1], LANDING_M + 2.2, 0.),
        Vec3::new(LAKE_X[0] + 1., DEEP_M + 2.2, 0.),
        Vec3::new(300., BRINE_M + 4., 0.),
        Vec3::new(326., DEEP_M + 2.2, 0.),
    ]);
    if age == Age::Staircase {
        way.extend([
            Vec3::new(343., DEEP_M + 2.4, 0.),
            Vec3::new(363., DEEP_M + 3., 2.),
        ]);
    }
    way
}

#[test]
fn the_fly_goes_down_beside_the_slides_to_the_brine() {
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
fn the_rock_closes_round_every_hall() {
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
                Vec3::new(p.x - 1.2, h.floor(p.x) + 2.6, p.z)
            })
            .collect();
        whole(&m, &from);
    }
}

#[test]
fn the_longest_slide_is_65_m_long() {
    let way = slides()[1];
    let run = way.hi.x - way.lo.x;
    let long = run.hypot(way.fall * run);
    assert!((long - 65.).abs() < 1., "{long}");
}

#[test]
fn from_afar_only_the_portal_is_drawn() {
    for (phase, _) in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 50. && p.y > -4.));
        }
    }
}

#[test]
fn the_mines_own_mapped_tracks_stay_out_of_the_yard() {
    // The line under the mountain, either way round, and the funicular up from the lake.
    let gallery = [[47.56371, 13.63539], [47.56466, 13.63143]];
    let replaces = |a: [f64; 2], b: [f64; 2]| {
        let mut key = [a, b].map(|p| [p[1], p[0]].map(|v| (v * 1e5).round() as i32));
        key.sort_unstable();
        replaces_track(key)
    };
    assert!(replaces(gallery[0], gallery[1]));
    assert!(replaces(gallery[1], gallery[0]));
    assert!(!replaces([47.55638, 13.64509], [47.56033, 13.64303]));
}
