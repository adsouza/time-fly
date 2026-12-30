use super::*;
use crate::interiors::probe::{blocked, open_sky};

const PHASES: [Option<&str>; 3] = [None, Some("tudor"), Some("barracks")];

fn keep(lod: Lod, phase: Option<&'static str>) -> Model {
    let mut s = Site::new(lod, phase, false);
    draw(&mut s);
    s.0.m
}

#[test]
fn the_way_leads_up_the_stair_to_every_room() {
    let (low, high) = (ENTRY + 2.2, UPPER + 2.2);
    let door = 0.5 * (DOORWAY[0] + DOORWAY[1]);
    let hall = v3(-3.6, low, 20.6);
    let over = v3(-1.9, high, 9.5);
    let ways: [&[Vec3]; 7] = [
        &[v3(door, low, 40.), v3(door, low, 20.6), hall],
        &[hall, v3(-3.6, low, 3.), v3(8., low + 0.6, 3.)],
        &[hall, v3(0., low, 20.3), v3(14., low, 20.3)],
        // Up beside the flight, through the opening in the boards.
        &[v3(-3.6, low, 9.5), v3(-1.9, low, 9.5), over],
        &[
            over,
            v3(-3.4, high, 3.),
            v3(5., high, 3.),
            v3(5., high, 12.),
        ],
        &[
            v3(-3.4, high, 15.),
            v3(-3.4, high, 20.3),
            v3(15.4, high, 20.3),
        ],
        &[v3(9., high, 12.), v3(9., high, 16.6), v3(9., high, 20.3)],
    ];
    for lod in [Lod::Full, Lod::Mid] {
        for phase in PHASES {
            let m = keep(lod, phase);
            for way in ways {
                for leg in way.windows(2) {
                    let stuck = blocked(&m, leg[0], leg[1]);
                    assert_eq!(stuck, None, "{lod:?} {phase:?}: {leg:?}");
                }
            }
        }
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for phase in PHASES {
        let m = keep(Lod::Full, phase);
        for p in [
            v3(-3.6, 8., 18.),
            v3(-3.6, 16., 18.),
            v3(-3.6, 21., 3.),
            v3(8., 9.8, 3.),
            v3(9.5, 16., 11.5),
            v3(9., 15., 20.3),
            v3(16., 15., 20.3),
            v3(9., 19., 16.6),
        ] {
            assert_eq!(open_sky(&m, p), None, "{phase:?} {p}");
        }
    }
}

#[test]
fn it_is_as_high_from_afar_and_light_enough_to_draw() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for phase in PHASES {
        let models = [Lod::Full, Lod::Mid, Lod::Far].map(|lod| keep(lod, phase));
        let count = models.each_ref().map(|m| m.triangles().count());
        println!("{phase:?}: {count:?}, {} lamps", models[0].lamps.len());
        assert!(count[0] <= 50_000 && count[1] <= count[0] && count[2] <= count[1]);
        for m in &models {
            assert!((top(m) - top(&models[0])).abs() < 0.1);
            assert!(m.lamps.len() <= crate::doors::MAX_LAMPS);
        }
    }
}
