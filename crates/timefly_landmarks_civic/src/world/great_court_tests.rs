use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits};

fn at(year: i32, lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "london-british-museum")
        .unwrap();
    let stage = standing_at(e, YearsBp::of_year(year)).unwrap();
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

/// From the street through the portico and the front hall, and on into the Reading Room.
const ENTRY: [[f32; 3]; 6] = [
    [0., 8., 100.],
    [0., 8., 45.],
    [0., 3., 35.],
    [0., 3., 10.],
    [0., 15., 0.],
    [8., 25., 0.],
];

#[test]
fn the_fly_enters_by_the_front_door_and_reaches_the_reading_room() {
    let entry: Vec<Vec3> = ENTRY.iter().map(|&q| Vec3::from(q)).collect();
    for year in [1857, 2000] {
        for lod in [Lod::Full, Lod::Mid] {
            let m = at(year, lod);
            assert_eq!(flight(&m, &entry), None, "{year} {lod:?}");
            // The Reading Room's dome over it.
            assert!(blocked(&m, p(0., 25., 0.), p(0., 45., 0.)).is_some());
            assert!(blocked(&m, p(10., 10., 0.), p(30., 10., 0.)).is_some());
        }
    }
}

#[test]
fn the_court_changes_with_its_three_eras() {
    for lod in [Lod::Full, Lod::Mid] {
        let open = at(1852, lod);
        assert_eq!(blocked(&open, p(0., 40., 0.), p(0., 3., 0.)), None);
        assert!(!hits(&open.colliders, p(0., 10., 0.), 0.1));

        let stacks = at(1857, lod);
        assert!(hits(&stacks.colliders, p(40., 5., 0.), 0.1));
        assert_eq!(blocked(&stacks, p(40., 15., 0.), p(40., 40., 0.)), None);

        let court = at(2000, lod);
        let round = [
            p(0., 15., 30.),
            p(40., 15., 30.),
            p(40., 15., -35.),
            p(-40., 15., -35.),
            p(-40., 15., 30.),
        ];
        assert_eq!(flight(&court, &round), None, "{lod:?}");
        assert!(blocked(&court, p(40., 15., 0.), p(40., 30., 0.)).is_some());
        // The upper level round the drum, and a stair's top beside it.
        assert!(hits(&court.colliders, p(0., 8.8, -24.5), 0.1));
        assert!(hits(&court.colliders, p(2.5, 8.0, -28.75), 0.1));
    }
    assert!(hits(&at(2000, Lod::Far).colliders, p(0., 10., 0.), 0.1));
}
