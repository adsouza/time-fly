//! A painted shelter on the hill over Kolo, in Tanzania: a granite boulder as big as a house leans out,
//! and thin red people with big hair dance along the wall it keeps dry.
//!
//! The shelter looks along `+z`, to the east. A fly can go in under the rock.
use super::*;
use crate::sculpt::{carve, melt};

const GRANITE: Colour = [172, 150, 128];
const SHADE: Colour = [136, 116, 100];
const DEEP: Colour = [102, 86, 76];
const OCHRE: Colour = [142, 52, 38];
const CHALK: Colour = [226, 218, 200];
const HALF: Vec2 = Vec2::new(26., 20.);
/// The floor under the rock, and the painted wall's face at the middle.
const FLOOR: f32 = 1.2;
const FACE: f32 = -3.;

/// The boulder with its foot worn away, a second behind it, and a slope of soil under both.
fn rock(p: Vec3) -> f32 {
    let bump = 0.5 * (0.5 * p.x + 0.3 * p.y).sin() + 0.35 * (0.9 * p.z - 0.4 * p.x).sin();
    let ball = |c: Vec3, r: Vec3| {
        let q = (p - c) / r;
        (q.length() - 1.) * r.min_element() * 0.9 + 0.4 * bump
    };
    let lean = ball(Vec3::new(-1., 7., -4.), Vec3::new(15., 7.6, 10.5));
    let back = ball(Vec3::new(11., 5.5, -9.), Vec3::new(10., 7., 8.));
    let low = ball(Vec3::new(-17., 2.4, 3.), Vec3::new(6.5, 4., 6.));
    let out = (p.xz() / (HALF - 1.)).length();
    let soil = 0.9 * (p.y - FLOOR * (1. - out.powi(6)));
    let mut d = melt(lean.min(back), low, 0.8);
    // The hollow: a flat wall at the back and a ceiling that rises toward the light.
    let roof = p.y - (4.3 + 0.32 * (p.z - FACE)) - 0.2 * bump;
    let hollow = (FACE + 0.12 * bump - p.z)
        .max(roof)
        .max((p.x + 1.).abs() - 9.5)
        .max(FLOOR - 0.1 - p.y);
    d = carve(d, hollow, 0.35);
    let d = melt(d, soil, 0.5);
    -melt(-d, (1. - out) * 16., 1.)
}

pub(super) fn shelter(s: &mut Site) {
    let cell = [0.8, 1.3, 2.6][s.steps(0, 1, 2)];
    s.rock_skin(
        rock,
        [point(-HALF, -2.), point(HALF, 16.)],
        cell,
        [DEEP, SHADE, GRANITE],
        None,
    );
    s.solid_rock(HALF, 15., 1.6, rock);
    if s.near() {
        painted(s);
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(22., 17.) * (0.72 + 0.28 * spread(i));
        if p.y > -2. && p.x.abs() < 9. {
            continue;
        }
        if i % 2 == 0 {
            s.tree(p, 0.2, 5. + 3. * spread(i));
        } else {
            s.boulder(GRANITE, p, 0.1, 0.7 + 0.9 * spread(i * 3));
        }
    }
}

/// Where the wall is at `x` and `y`: the first rock behind the open air of the shelter.
fn wall_at(x: f32, y: f32) -> f32 {
    let mut z = FACE + 2.5;
    while rock(Vec3::new(x, y, z)) > 0.02 && z > FACE - 3. {
        z -= 0.04;
    }
    z + 0.03
}

/// People drawn in thin lines, long and leaning, with an eland; white rings came later.
fn painted(s: &mut Site) {
    let stroke = |s: &mut Site, c: Colour, a: Vec2, b: Vec2, r: f32| {
        let on = |p: Vec2| Vec3::new(p.x, p.y, wall_at(p.x, p.y));
        s.rod(c, on(a), on(b), r);
    };
    for i in 0..9 {
        let foot = Vec2::new(-8. + 1.5 * i as f32, FLOOR + 0.55 + 0.35 * spread(i * 3));
        let h = 1.15 + 0.5 * spread(i * 5);
        let hip = foot + Vec2::new(0.1, 0.45 * h);
        let neck = foot + Vec2::new(0.02 + 0.16 * spread(i), 0.86 * h);
        for side in [-0.13, 0.15] {
            stroke(s, OCHRE, foot + Vec2::X * side, hip, 0.03);
        }
        stroke(s, OCHRE, hip, neck, 0.05);
        stroke(s, OCHRE, neck, neck + Vec2::Y * 0.12, 0.1);
        let hand = neck + Vec2::new(0.4 - 0.8 * (i % 2) as f32, 0.12);
        stroke(s, OCHRE, neck - Vec2::Y * 0.1, hand, 0.025);
    }
    let e = Vec2::new(5.4, FLOOR + 1.4);
    stroke(s, OCHRE, e, e + Vec2::new(1.3, 0.05), 0.2);
    stroke(
        s,
        OCHRE,
        e + Vec2::new(1.3, 0.1),
        e + Vec2::new(1.7, 0.5),
        0.08,
    );
    for x in [0.05, 0.25, 1.1, 1.3] {
        stroke(s, OCHRE, e + Vec2::X * x, e + Vec2::new(x, -0.6), 0.03);
    }
    // The white rings came thousands of years after.
    let rings = if s.phase == Some("red") {
        0
    } else {
        s.steps(3, 1, 0)
    };
    for i in 0..rings {
        let mid = Vec2::new(-6. + 5. * i as f32, FLOOR + 2.35);
        for k in 0..8 {
            stroke(
                s,
                CHALK,
                mid + radial(k, 8) * 0.3,
                mid + radial(k + 1, 8) * 0.3,
                0.03,
            );
        }
    }
}
