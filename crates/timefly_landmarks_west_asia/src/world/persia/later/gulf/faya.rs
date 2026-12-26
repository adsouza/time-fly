//! The rock shelter of Jebel Faya: a long dry overhang at the north end of a limestone ridge in the
//! desert, where people camped again and again over 210,000 years. A fly can sit under it.
//!
//! `+z` looks out over the plain.
use super::*;
use crate::sculpt::{carve, melt, surface};

const LIME: Colour = [196, 170, 132];
const LIME_SHADE: Colour = [166, 140, 106];
const LIME_DEEP: Colour = [116, 96, 74];
const HALF: Vec2 = Vec2::new(34., 24.);
const FLOOR: f32 = 1.6;

/// The distance to the rock, below 0 inside.
fn rock(p: Vec3) -> f32 {
    let beds = 0.5 * (1.5 * p.y + 0.4 * (0.12 * p.x).sin()).sin() + 0.28 * (3.4 * p.y).sin();
    let ragged = 1.3 * (0.14 * p.x + 0.7).sin() + 0.6 * (0.37 * p.x + 0.2 * p.y).sin();
    let front = p.z - 4. - ragged - beds + 0.34 * (p.y - 7.).max(0.);
    let ridge = 15. - 0.007 * p.x * p.x + 0.9 * (0.23 * p.x).sin() - 0.1 * (-8. - p.z).max(0.);
    let mut d = -melt(-front, -(p.y - ridge) * 0.9, 1.6);
    // The slope of fallen stone at its foot, level under the roof.
    let slope = p.y - (FLOOR - 0.1 * (p.z - 8.).max(0.) + 0.12 * (0.7 * p.x + p.z).sin());
    d = melt(d, slope.max(p.y - 2.6), 0.5);
    // The hollow, 20 m long and 5 m deep.
    let q = (p - Vec3::new(0., FLOOR + 0.6, 4.5)) / Vec3::new(10.6, 4., 6.4);
    d = carve(d, ((q.length() - 1.) * 4.).max(FLOOR - p.y), 0.4);
    let edge = ((p.xz() / (HALF - 1.5)).length() - 1.) * 18.;
    -melt(-d, -edge, 2.)
}

pub(super) fn shelter(s: &mut Site) {
    let cell = [0.62, 1.2, 2.6][s.steps(0, 1, 2)];
    let lo = Vec3::new(-HALF.x, -1.5, -HALF.y);
    let hi = Vec3::new(HALF.x, 17.5, HALF.y);
    let skin = surface(rock, lo, hi, cell);
    for (tone, c) in skin
        .by_openness(rock, 2.4)
        .into_iter()
        .zip([LIME_DEEP, LIME_SHADE, LIME])
    {
        for t in tone {
            s.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
        }
    }
    s.solid_rock(HALF, 16.5, 1.4, rock);
    match s.phase.unwrap_or("now") {
        "herders" => camp(s),
        "now" => dig(s),
        _ => {}
    }
}

/// A fire, flint that somebody has been chipping, and skins to sleep on.
fn camp(s: &mut Site) {
    let p = Vec2::new(2., 6.);
    for i in 0..s.steps(9, 6, 4) {
        let q = p + radial(i, 9) * 0.8;
        s.block(
            [110, 100, 90],
            [q.x, q.y, 0.34, 0.34],
            FLOOR - 0.3,
            FLOOR + 0.22,
        );
    }
    s.post(
        [44, 38, 34],
        p,
        &[(0.7, FLOOR - 0.2), (0., FLOOR + 0.14)],
        8,
    );
    for i in 0..3 {
        let way = radial(i, 3) * 0.5;
        s.beam(
            TIMBER,
            point(p + way, FLOOR),
            point(p - 0.4 * way, FLOOR + 0.5),
            0.07,
        );
    }
    for i in 0..s.steps(16, 6, 0) {
        let q = Vec2::new(-3.6, 5.4) + radial(i, 16) * (0.3 + 1.2 * spread(i));
        s.block(
            [92, 72, 62],
            [q.x, q.y, 0.2, 0.12],
            FLOOR - 0.1,
            FLOOR + 0.1,
        );
    }
    for x in [5.2, 7.] {
        s.block([128, 92, 60], [x, 3.4, 1., 1.9], FLOOR - 0.2, FLOOR + 0.14);
    }
}

/// The square trench of the diggers, its sides shored, with a roof of cloth over it.
fn dig(s: &mut Site) {
    let at = [0., 8.6, 9., 6.];
    s.room(TIMBER, at, 0.16, [FLOOR - 0.6, FLOOR + 0.5], [[0., 0.]; 4]);
    s.block(LIME_DEEP, [0., 8.6, 8.6, 5.6], FLOOR - 0.8, FLOOR + 0.1);
    for (x, z) in [(-4.6, 5.5), (4.6, 5.5), (-4.6, 11.7), (4.6, 11.7)] {
        let foot = Vec3::new(x, 0.6, z);
        s.beam([140, 140, 136], foot, Vec3::new(x, FLOOR + 3., z), 0.06);
    }
    s.block(
        [214, 210, 196],
        [0., 8.6, 9.8, 6.8],
        FLOOR + 3.,
        FLOOR + 3.08,
    );
}
