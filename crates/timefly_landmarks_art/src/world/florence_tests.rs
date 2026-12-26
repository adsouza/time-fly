use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits, volume};

fn at(year: i32, lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "florence-duomo")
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
fn the_fly_enters_by_the_portals_and_rises_into_the_dome() {
    let c = OCTAGON_C;
    for year in [1436, 1887] {
        for lod in [Lod::Full, Lod::Mid] {
            let m = at(year, lod);
            let main = [
                p(-72., 5., 0.),
                p(0., 5., 0.),
                p(c.x, 12., 0.),
                p(c.x, 93., 0.),
            ];
            assert_eq!(flight(&m, &main), None, "main portal, {year} {lod:?}");
            for z in [-12., 12.] {
                let side = [p(-72., 5., z), p(10., 5., z)];
                assert_eq!(flight(&m, &side), None, "side portal {z}, {year} {lod:?}");
            }
            let vault = [p(-60., 30., 0.), p(c.x, 30., 0.)];
            assert_eq!(flight(&m, &vault), None, "under the vault, {year} {lod:?}");
            for d in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
                let end = c + d * 39.;
                let tribune = [p(c.x, 10., c.y), p(end.x, 10., end.y)];
                assert_eq!(flight(&m, &tribune), None, "tribune {d}, {year} {lod:?}");
            }
        }
    }
}

#[test]
fn the_shells_stay_solid() {
    let c = OCTAGON_C;
    for year in [1436, 1887] {
        let m = at(year, Lod::Full);
        assert!(volume(&m) > 0., "{year}");
        for (what, q) in [
            ("west pier over the nave arch", p(c.x - 24.3, 40., 0.)),
            ("east sail", p(c.x + 19.3, 77., 0.)),
            ("north sail", p(c.x, 65., 22.5)),
            ("nave vault's crown", p(-20., 32.6, 0.)),
            ("east tribune's ceiling", p(c.x + 32., 28.5, 0.)),
            ("east tribune's wall", p(c.x + 27. + 18.2, 10., 0.)),
            ("nave's north wall", p(-30., 10., 19.2)),
            ("west front", p(-66.2, 20., 0.)),
        ] {
            assert!(hits(&m.colliders, q, 0.1), "{what}, {year}");
        }
    }
    assert!(hits(&at(1887, Lod::Far).colliders, p(c.x, 30., 0.), 0.1));
}
