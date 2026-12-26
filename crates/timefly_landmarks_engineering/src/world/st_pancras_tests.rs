use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits};

fn at(year: i32, lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "st-pancras")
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

#[test]
fn the_fly_enters_the_open_north_end_and_rises_to_the_clock() {
    for year in [1876, 2007] {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = at(year, lod);
            let path = [p(0., 15., -230.), p(0., 15., 60.), p(0., 26., 70.)];
            let hit = path.windows(2).find_map(|w| blocked(&m, w[0], w[1]));
            assert_eq!(hit, None, "{year} {lod:?}");
            // Past the trains, down to platform height.
            assert_eq!(blocked(&m, p(20., 15., 0.), p(20., 3., 0.)), None);
        }
    }
}

#[test]
fn walls_screen_and_gable_close_the_shed() {
    for year in [1876, 2007] {
        for lod in [Lod::Full, Lod::Far] {
            let m = at(year, lod);
            for sign in [-1., 1.] {
                // The side walls below their windows, and between them.
                assert!(blocked(&m, p(0., 3., 0.), p(sign * 50., 3., 0.)).is_some());
                let pier_z = NORTH_Z; // beside the first window
                assert!(
                    blocked(&m, p(0., 7., pier_z + 1.), p(sign * 50., 7., pier_z + 1.)).is_some()
                );
            }
            assert!(blocked(&m, p(0., 27., -120.), p(0., 27., -150.)).is_some());
            assert!(hits(
                &m.colliders,
                p(0., 20., (GABLE_Z[0] + GABLE_Z[1]) * 0.5),
                0.1
            ));
        }
    }
}

#[test]
fn the_trains_and_the_meeting_place_follow_the_era() {
    let statue = p(0., 8., 62.);
    assert!(!hits(&at(1876, Lod::Full).colliders, statue, 0.1));
    assert!(hits(&at(2007, Lod::Full).colliders, statue, 0.4));
    assert!(!hits(&at(2007, Lod::Far).colliders, statue, 0.4));
}
