use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [(&str, Age); 3] = [
    ("works", Age::Works),
    ("swords", Age::Swords),
    ("crystals", Age::Crystals),
];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In, round the chimney, through the swords, and down to the great crystals.
fn tour(age: Age) -> Vec<Vec3> {
    let y = UPPER_M + 2.4;
    let hub = Vec3::new(109., y, 0.);
    let mut way = vec![
        Vec3::new(3., 2.6, 0.),
        Vec3::new(START_X, FLOOR_M + 2.2, 0.),
        Vec3::new(DOWN_X, y, 0.),
        hub,
        Vec3::new(109., y, 8.),
        Vec3::new(109., UPPER_M + 7., 16.),
        Vec3::new(109., y, 8.),
        hub,
    ];
    if age >= Age::Swords {
        way.extend(way_through());
        way.extend(way_through().into_iter().rev());
    }
    if age >= Age::Crystals {
        way.push(Vec3::new(RAMP_X, y, 0.));
        way.push(Vec3::new(FOOT_X, LOWER_M + 2.4, 0.));
        way.extend(way_round());
    }
    way
}

#[test]
fn the_fly_goes_past_the_swords_to_the_great_crystals() {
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
fn the_rock_closes_round_the_caves() {
    for (phase, age) in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine(age).halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        whole(&m, &[Vec3::new(105., UPPER_M + 2.2, 0.)]);
    }
}

/// Selenite by its colour: how far the longest runs, and how many triangles there are.
fn selenite(m: &Model) -> usize {
    m.meshes()
        .iter()
        .filter(|(c, _)| SELENITE.contains(c) || DULLED.contains(c))
        .map(|(_, mesh)| mesh.count_vertices() / 3)
        .sum()
}

#[test]
fn the_crystals_come_with_the_caves_they_were_found_in() {
    let [works, swords, crystals] = PHASES.map(|(phase, _)| selenite(&at(phase, Lod::Full)));
    assert_eq!(works, 0);
    assert!(swords > 10_000, "{swords}");
    assert!(crystals > swords, "{crystals}");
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
