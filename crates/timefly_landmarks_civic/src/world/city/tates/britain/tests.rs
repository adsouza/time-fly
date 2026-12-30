use super::*;
use crate::interiors::probe::{blocked, hits, open_sky};

const PHASES: [&str; 3] = ["first", "duveen", "clore"];

fn building(lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    draw(&mut s);
    s.0.m
}

fn clear(m: &Model, way: &[Vec3], what: &str) {
    for leg in way.windows(2) {
        assert_eq!(blocked(m, leg[0], leg[1]), None, "{what}: {leg:?}");
    }
}

#[test]
fn the_way_leads_up_the_steps_to_every_room() {
    let y = LEVEL + 2.;
    for lod in [Lod::Full, Lod::Mid] {
        for phase in PHASES {
            let m = building(lod, phase);
            let what = format!("{lod:?} {phase}");
            let hub = v(MID, y, ROTUNDA_Z);
            clear(&m, &[v(MID, 8., 75.), v(MID, y, 58.), hub], &what);
            clear(&m, &[hub, v(MID, y, 20.), v(MID, y, -18.)], &what);
            clear(&m, &[hub, v(MID, 16., ROTUNDA_Z)], &what);
            for side in [-1., 1.] {
                let x = MID + side * 16.8;
                let end = if phase == "first" { -16. } else { -40. };
                clear(&m, &[hub, v(x, y, ROTUNDA_Z), v(x, y, end)], &what);
                for z in [12.3, -10.3] {
                    clear(&m, &[v(MID, y, z), v(x, y, z)], &what);
                }
            }
        }
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for phase in PHASES {
        let m = building(Lod::Full, phase);
        let mut from = vec![
            v(MID, 7., 49.),
            v(MID + 5., 7., 38.),
            v(MID, 18., ROTUNDA_Z),
            v(MID - 4., 6., 0.),
            v(MID + 16., 6., 40.),
            v(MID - 22., 10., -15.),
        ];
        if phase != "first" {
            from.extend([v(MID, 14., -40.), v(MID + 20., 7., -40.)]);
        }
        for p in from {
            assert_eq!(open_sky(&m, p), None, "{phase} {p}");
        }
        assert!(hits(&m.colliders, v(MID + 13.4, 9., 57.), 0.2));
    }
}

#[test]
fn the_pictures_keep_to_their_century() {
    let hung = |phase| -> Vec<&'static str> {
        let m = building(Lod::Full, phase);
        m.paintings.iter().map(|p| p.picture).collect()
    };
    let mut all = hung("clore");
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 28);
    // Nothing painted after 1899 hangs there, so the first gallery may have any of them.
    assert_eq!(hung("first").len(), 22);
}

#[test]
fn it_is_as_high_from_afar_and_light_enough_to_draw() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for phase in PHASES {
        let models = [Lod::Full, Lod::Mid, Lod::Far].map(|lod| building(lod, phase));
        let count = models.each_ref().map(|m| m.triangles().count());
        println!("{phase}: {count:?}, {} lamps", models[0].lamps.len());
        assert!(count[0] <= 65_000 && count[1] <= count[0] && count[2] <= count[1]);
        for m in &models {
            assert!(
                (top(m) - top(&models[0])).abs() < 0.2,
                "{phase}: {}",
                top(m)
            );
            assert!(m.lamps.len() <= crate::doors::MAX_LAMPS);
            for p in m.triangles().flatten() {
                assert!(p.x.abs() < 72. && p.z.abs() < 71., "{phase} {p}");
            }
        }
    }
}
