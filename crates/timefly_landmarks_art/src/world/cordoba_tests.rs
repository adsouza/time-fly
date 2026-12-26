use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits, volume};

fn at(year: i32, lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "cordoba")
        .unwrap();
    let stage = standing_at(e, YearsBp::of_year(year)).unwrap();
    match &stage.params {
        timefly_core::landmarks::params::Params::WorldSite(ws) => {
            crate::world::build(&ws.site, ws.phase.as_deref(), None, lod).unwrap()
        }
        _ => panic!(),
    }
}

fn flight(m: &Model, points: &[Vec3]) -> Option<Vec3> {
    points.windows(2).find_map(|w| blocked(m, w[0], w[1]))
}

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[test]
fn the_fly_enters_from_the_courtyard_and_threads_the_columns() {
    for year in [1026, 1610, 1776] {
        for lod in [Lod::Full, Lod::Mid] {
            let m = at(year, lod);
            // Down the aisle beside the middle one from the courtyard to the qibla wall, and
            // across the rows through the lower and the upper arches.
            let x = 6.0 * AISLE_M;
            let aisle = [p(x, 4., 37.5), p(x, 4., -84.)];
            assert_eq!(flight(&m, &aisle), None, "aisle, {year} {lod:?}");
            let across = [p(-60., 3., 25.), p(60., 3., 25.)];
            assert_eq!(flight(&m, &across), None, "lower arches, {year} {lod:?}");
            let upper = [p(-60., 8.4, -80.), p(60., 8.4, -80.)];
            assert_eq!(flight(&m, &upper), None, "upper arches, {year} {lod:?}");
            let side = [p(-70., 4., -48.6), p(-40., 4., -48.6)];
            assert_eq!(flight(&m, &side), None, "west door, {year} {lod:?}");
        }
    }
}

#[test]
fn the_cathedral_opens_off_the_hall_under_its_vaults() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = at(1776, lod);
        let nave = [
            p(0., 4., 37.5),
            p(0., 4., 20.),
            p(0., 4., 10.),
            p(0., 25., -27.),
        ];
        assert_eq!(flight(&m, &nave), None, "into the nave, {lod:?}");
        let transept = [
            p(0., 10., -27.),
            p(30., 10., -27.),
            p(30., 5., -27.),
            p(40., 5., -27.),
        ];
        assert_eq!(flight(&m, &transept), None, "through the transept, {lod:?}");
        let doors = [p(-20., 4., -55.), p(0., 4., -55.)];
        assert_eq!(flight(&m, &doors), None, "side door, {lod:?}");
    }
}

#[test]
fn the_shells_stay_solid() {
    for year in [1026, 1776] {
        let m = at(year, Lod::Full);
        assert!(volume(&m) > 0., "{year}");
        for (what, q) in [
            ("ceiling", p(20., 12.3, -70.)),
            ("column", p(0.5 * AISLE_M, 3., -85.8 + 2. * 119.6 / 37.)),
            ("lower arch band", p(1.5 * AISLE_M, 6.5, 20.)),
            ("qibla wall", p(5., 5., -86.5)),
        ] {
            assert!(hits(&m.colliders, q, 0.1), "{what}, {year}");
        }
    }
    let m = at(1776, Lod::Full);
    for (what, q) in [
        ("nave vault", p(0., 28.2, -50.)),
        ("transept vault", p(25., 28.2, -27.)),
        ("nave wall", p(12.4, 20., -60.)),
    ] {
        assert!(hits(&m.colliders, q, 0.1), "{what}");
    }
    assert!(hits(&at(1776, Lod::Far).colliders, p(0., 6., -27.), 0.1));
}
