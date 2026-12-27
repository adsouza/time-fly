use super::*;
use crate::interiors::probe::hits;

const WORKS: [(PitWorks, f32, f32, Option<f32>); 5] = [
    (PitWorks::Windlasses, 60., 14., None),
    (PitWorks::Slide, 178., 92., None),
    (PitWorks::Headgears, 232., 240., None),
    (PitWorks::Idle, 232., 215., Some(175.)),
    (PitWorks::Platform, 232., 215., Some(175.)),
];

/// The drawn rock hides the ground everywhere, and never by so much that the fly, which the ground
/// stops, goes into it.
#[test]
fn the_rock_lies_close_over_the_ground() {
    for (_, radius, depth, _) in WORKS {
        for falun in [false, true] {
            let pit = Pit {
                radius,
                depth,
                falun,
            };
            for i in 0..200 {
                let u = i as f32 / 200.;
                for j in 0..60 {
                    let turn = TAU * j as f32 / 60.;
                    let over = pit.rock(u, turn).y - pit.ground(u, turn).y;
                    assert!((0.3..2.6).contains(&over), "{over} at {u}");
                }
            }
        }
    }
}

#[test]
fn every_pit_keeps_its_hollow_open() {
    for (works, radius, depth, water_m) in WORKS {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = build([radius, depth], SheerPit { works, water_m }, lod);
            let n = m.triangles().count();
            assert!(n > 500 && n < 60_000, "{works:?} {lod:?} {n}");
            // Down the middle, as far as the water or the floor.
            let low = water_m.unwrap_or(depth);
            for i in 0..50 {
                let y = 30. - (30. + low - 6.) * i as f32 / 50.;
                assert!(
                    !hits(&m.colliders, Vec3::new(0., y, 0.), 1.),
                    "{works:?} {y}"
                );
            }
        }
    }
}

#[test]
fn the_lake_fills_the_pipe_from_wall_to_wall() {
    let pit = Pit {
        radius: 232.,
        depth: 215.,
        falun: false,
    };
    let shore = pit.reach(175.);
    assert!((crater_level(shore, 215.) + 175.).abs() < 0.1);
    // About 230 m across, as surveyed.
    assert!((200. ..260.).contains(&(2. * 232. * shore)));
}
