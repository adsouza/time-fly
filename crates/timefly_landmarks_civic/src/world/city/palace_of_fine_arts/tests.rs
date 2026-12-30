use super::*;
use crate::interiors::probe::{blocked, open_sky};

const PARTS: [&str; 4] = [
    "palace-of-fine-arts",
    "palace-north-colonnade",
    "palace-south-colonnade",
    "palace-exhibition-hall",
];
const PHASES: [&str; 5] = ["fair", "ruin", "rebuilt", "whole", "now"];

fn part(name: &str, lod: Lod, phase: &'static str) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    build(&mut s, name);
    s.0.m
}

/// Everything there is to bump into.
fn whole(lod: Lod, phase: &'static str) -> Model {
    let mut m = Model::default();
    for name in PARTS {
        m.colliders.extend(part(name, lod, phase).colliders);
    }
    m
}

fn clear(m: &Model, way: &[Vec3]) {
    for leg in way.windows(2) {
        assert_eq!(blocked(m, leg[0], leg[1]), None, "{leg:?}");
    }
}

const EYE: f32 = FLOOR + 3.;

#[test]
fn the_fly_goes_through_every_arch_and_up_into_the_dome() {
    let middle = v2(-11.54, -1.68);
    for lod in [Lod::Full, Lod::Mid] {
        let m = whole(lod, "now");
        for k in 0..8 {
            let out = Vec2::from_angle(0.232 + (k as f32 + 0.5) * TAU / 8.);
            let at = |far: f32, y: f32| point(middle + out * far, y);
            clear(&m, &[at(29., EYE), at(0., EYE), at(0., 30.)]);
            clear(&m, &[at(29., 18.), at(8., 18.)]);
            assert!(blocked(&m, at(0., 26.), at(30., 26.)).is_some());
        }
        assert!(blocked(&m, point(middle, 30.), point(middle, 60.)).is_some());
        let pier = middle + Vec2::from_angle(0.232) * 30.;
        assert!(blocked(&m, point(middle, EYE), point(pier, EYE)).is_some());
    }
}

#[test]
fn the_dome_keeps_out_the_sky() {
    let m = part(PARTS[0], Lod::Full, "now");
    assert_eq!(open_sky(&m, v(-11.54, 20., -1.68)), None);
}

#[test]
fn the_colonnades_can_be_flown_from_end_to_end() {
    for phase in ["fair", "now"] {
        let m = whole(Lod::Full, phase);
        // Under the beams beside the line of columns, on the side toward the water and the other.
        for walk in colonnades::curves() {
            for off in [-1.2, 1.2] {
                let line = band(&walk, off);
                let way: Vec<Vec3> = line[..walk.len()].iter().map(|&p| point(p, EYE)).collect();
                clear(&m, &way);
            }
        }
    }
}

#[test]
fn every_part_is_light_enough_and_lighter_far_off() {
    for name in PARTS {
        for phase in PHASES {
            let count = [Lod::Full, Lod::Mid, Lod::Far]
                .map(|lod| part(name, lod, phase).triangles().count());
            println!("{name} {phase} {count:?}");
            assert!(count[0] <= 65_000 && count[1] < count[0] && count[2] < count[1]);
        }
    }
}

#[test]
fn the_ends_of_the_colonnades_were_the_last_to_be_rebuilt() {
    for name in &PARTS[1..3] {
        let boxes = |phase| part(name, Lod::Mid, phase).colliders.len();
        assert!(boxes("rebuilt") < boxes("whole"));
        assert_eq!(boxes("whole"), boxes("now"));
        // Some of the weeping women had fallen before the palace was cast again.
        assert!(boxes("ruin") < boxes("fair"));
    }
}

#[test]
fn courses_grow_and_shrink_a_ring() {
    let ring = corners([-2., 2., -1., 1.]);
    assert_eq!(grown(&ring, 1.), corners([-3., 3., -2., 2.]));
    assert_eq!(grown(&ring, -0.5), corners([-1.5, 1.5, -0.5, 0.5]));
    let mut back = ring;
    back.reverse();
    assert_eq!(grown(&back, 1.)[0], v2(-3., 2.));
}
