use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits};

fn at(year: i32, lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "berlin-reichstag-building")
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

#[test]
fn the_fly_enters_the_chamber_from_the_portico() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = at(2026, lod);
        for x in DOORS_X {
            let path = [
                p(x, 8., 75.),
                p(x, 8., 12.),
                p(0., 12., 0.),
                p(10., 22., -10.),
            ];
            assert_eq!(flight(&m, &path), None, "door {x}, {lod:?}");
        }
        // The glass ceiling keeps the chamber below the cupola.
        assert!(blocked(&m, p(8., 22., 8.), p(8., 32., 8.)).is_some());
    }
}

#[test]
fn the_fly_drops_into_the_cupola_through_its_open_crown() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = at(2026, lod);
        let top = CONE[3].1;
        let path = [
            p(0., 60., 0.),
            p(0., top + 1.5, 0.),
            p(7.5, top + 0.5, 0.),
            p(8., 38., 0.),
            p(12., 32., 0.),
            p(12., 30., 0.),
        ];
        assert_eq!(flight(&m, &path), None, "{lod:?}");
        // The glass all round, the cone in the middle and the ramps along the glass.
        assert!(blocked(&m, p(12., 34., 0.), p(30., 34., 0.)).is_some());
        assert!(hits(&m.colliders, p(0., 36., 0.), 0.1));
        let y = RAMP_Y[0] + 0.1;
        assert!(hits(
            &m.colliders,
            p(dome_radius(y + 1.2) - 1.5, y, 0.2),
            0.1
        ));
    }
}

#[test]
fn far_away_and_before_1999_the_building_is_solid() {
    assert!(hits(&at(2026, Lod::Far).colliders, p(0., 10., 0.), 0.1));
    for year in [1894, 1961] {
        for lod in [Lod::Full, Lod::Far] {
            assert!(
                hits(&at(year, lod).colliders, p(0., 10., 0.), 0.1),
                "{year} {lod:?}"
            );
        }
    }
}
