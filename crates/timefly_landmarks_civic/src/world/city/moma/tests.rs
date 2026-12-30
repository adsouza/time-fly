use super::*;
use crate::interiors::probe::{blocked, open_sky};

const PHASES: [&str; 4] = ["goodwin", "johnson", "pelli", "now"];

fn part(lod: Lod, name: &str, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    build(&mut s, name);
    s.0.m
}

fn building(lod: Lod, phase: &'static str) -> Model {
    part(lod, "museum-of-modern-art", phase)
}

fn clear(m: &Model, way: &[Vec3], what: &str) {
    for leg in way.windows(2) {
        assert_eq!(blocked(m, leg[0], leg[1]), None, "{what}: {leg:?}");
    }
}

#[test]
fn the_old_museum_leads_from_the_street_to_the_garden_and_up_to_every_room() {
    for lod in [Lod::Full, Lod::Mid] {
        for phase in ["goodwin", "johnson", "pelli"] {
            let m = building(lod, phase);
            let street = [v(48.6, 2.4, 36.), v(48.6, 2.4, 16.), v(50., 2.4, 2.)];
            clear(&m, &street, phase);
            clear(&m, &[v(50., 2.4, 2.), v(50., 2.4, -15.)], phase);
            let up = [
                v(48.6, 2.4, 16.),
                v(37., 2.4, 5.),
                v(37., 12.4, 5.),
                v(37.6, 12.4, 15.5),
                v(45., 12.4, 15.5),
                v(51.4, 12.4, 16.8),
                v(51.4, 12.4, 7.),
            ];
            clear(&m, &up, phase);
            clear(
                &m,
                &[v(37., 7., 5.), v(37.6, 7., 15.5), v(45., 7., 15.5)],
                phase,
            );
            if phase == "pelli" {
                clear(&m, &[v(36.6, 12.6, 5.), v(36.6, 12.6, -8.)], phase);
            }
        }
    }
}

#[test]
fn the_new_museum_leads_from_every_street_to_the_great_hall_and_its_rooms() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building(lod, "now");
        clear(
            &m,
            &[v(-7.8, 2.4, 36.), v(-7.8, 2.4, 5.), v(0., 3., 4.)],
            "53rd Street",
        );
        clear(&m, &[v(-7.8, 2.4, -36.), v(-7.8, 2.4, 5.)], "54th Street");
        clear(&m, &[v(42., 2.4, -18.2), v(-7.8, 2.4, -18.2)], "the garden");
        clear(
            &m,
            &[v(0., 3., 4.), v(0., 14., 4.), v(0., 34., 4.)],
            "the hall",
        );
        let z = -3.5;
        for y in [8.8, 22.8] {
            clear(
                &m,
                &[v(0., y, z), v(-22., y, z), v(-26.7, y, z)],
                "the rooms",
            );
            clear(&m, &[v(-26.7, y, z), v(-34., y, z)], "the next room");
        }
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    for (phase, spots) in [
        ("johnson", [[37., 8., 14.], [47., 8., 20.], [62., 13., 4.]]),
        ("now", [[-2., 20., -8.], [-22., 9., 2.], [-38., 24., -14.]]),
    ] {
        let m = building(Lod::Full, phase);
        for p in spots {
            assert_eq!(open_sky(&m, p.into()), None, "{phase} {p:?}");
        }
    }
}

#[test]
fn every_picture_hangs_once() {
    for phase in PHASES {
        let mut hung: Vec<&str> = building(Lod::Full, phase)
            .paintings
            .iter()
            .map(|p| p.picture)
            .collect();
        let all = hung.len();
        hung.sort_unstable();
        hung.dedup();
        assert_eq!([all, hung.len()], [24, 24], "{phase}");
    }
}

#[test]
fn it_is_as_high_from_afar_and_light_enough_to_draw() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for name in [
        "museum-of-modern-art",
        "moma-sculpture-garden",
        "moma-towers",
    ] {
        for phase in PHASES {
            if name == "moma-towers" && phase < "p" && phase != "now" {
                continue;
            }
            let models = [Lod::Full, Lod::Mid, Lod::Far].map(|lod| part(lod, name, phase));
            let count = models.each_ref().map(|m| m.triangles().count());
            println!(
                "{name} {phase}: {count:?}, {} lamps, {}",
                models[0].lamps.len(),
                top(&models[0])
            );
            assert!(count[0] <= 65_000 && count[1] <= count[0] && count[2] <= count[1]);
            for m in &models {
                assert!(
                    (top(m) - top(&models[0])).abs() < 0.2,
                    "{phase}: {}",
                    top(m)
                );
                assert!(m.lamps.len() <= crate::doors::MAX_LAMPS);
                for p in m.triangles().flatten() {
                    assert!(p.x.abs() < 86. && p.z.abs() < 33.1, "{name} {phase} {p}");
                }
            }
        }
    }
}
