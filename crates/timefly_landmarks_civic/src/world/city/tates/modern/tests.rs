use super::*;
use crate::interiors::probe::{blocked, hits, open_sky};

const PHASES: [&str; 6] = ["sheds", "stacks", "power", "silent", "opened", "gallery"];

fn building(lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    draw(&mut s);
    s.0.m
}

/// A way through the model, told from the street.
fn clear(m: &Model, way: &[Vec3], what: &str) {
    for leg in way.windows(2) {
        let [a, b] = [leg[0], leg[1]].map(|p| p + Vec3::Y * LIFT);
        assert_eq!(blocked(m, a, b), None, "{what}: {leg:?}");
    }
}

#[test]
fn the_ways_lead_from_both_doors_to_the_pictures() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building(lod, "gallery");
        let z = -20.8;
        clear(
            &m,
            &[
                v(-95., 2.6, z),
                v(-70., 2.6, z),
                v(-40., -1., z),
                v(-20., 5., z),
                v(0., 3., z),
                v(0., 3., -36.4),
            ],
            "down the ramp",
        );
        clear(
            &m,
            &[v(-10., 2.6, -56.), v(-10., 2.6, -37.), v(0., 2.6, -36.4)],
            "from the river",
        );
        for x in [-77., 69.] {
            let way = [
                v(0., 3., -36.4),
                v(0., 7.8, -36.4),
                v(0., 7.8, -42.3),
                v(x, 7.8, -42.3),
            ];
            clear(&m, &way, "upstairs");
        }
        clear(
            &m,
            &[
                v(0., 5., z),
                v(20., 5., -28.),
                v(66., 5., -28.),
                v(66., 16., z),
            ],
            "round the flyer",
        );
    }
}

#[test]
fn the_machines_leave_room_to_fly_between_them() {
    for phase in ["power", "silent"] {
        let m = building(Lod::Full, phase);
        let way = [
            v(-95., 2.6, -20.8),
            v(-70., 2.6, -20.8),
            v(-66., 9., -20.8),
            v(66., 9., -20.8),
            v(66., 2.4, -20.8),
        ];
        clear(&m, &way, phase);
        assert!(hits(&m.colliders, v(14., 3. + LIFT, -19.8), 0.2), "{phase}");
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for phase in ["power", "gallery"] {
        let m = building(Lod::Full, phase);
        let mut from = vec![v(-60., 6., -20.8), v(0., 14., -14.), v(66., 20., -28.)];
        if phase == "gallery" {
            from.extend([v(40., -1.5, -26.), v(0., 11., -36.4), v(-12., 3., -47.)]);
            from.extend([v(-75., 8., -46.), v(60., 11., -37.)]);
        }
        for p in from {
            assert_eq!(open_sky(&m, p + Vec3::Y * LIFT), None, "{phase} {p}");
        }
    }
}

#[test]
fn every_modern_picture_hangs_once() {
    let mut hung: Vec<&str> = building(Lod::Full, "gallery")
        .paintings
        .iter()
        .map(|p| p.picture)
        .collect();
    let all = hung.len();
    hung.sort_unstable();
    hung.dedup();
    assert_eq!([all, hung.len()], [26, 26]);
    assert!(building(Lod::Full, "power").paintings.is_empty());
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
                assert!(p.x.abs() < 87. && p.z.abs() < 65., "{phase} {p}");
            }
        }
    }
}
