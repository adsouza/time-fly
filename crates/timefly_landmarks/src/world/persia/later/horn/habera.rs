//! Fincha Habera, a shelter under a ledge of lava at 3,470 m in the Bale Mountains. People lived
//! here between 47,000 and 31,000 years ago, beside a glacier, and ate roasted giant mole rats.
//! Herders still sleep in it. A fly can go in.
//!
//! The shelter opens toward `+z`, down the slope to the north.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [128, 120, 110];
const SHADOW: Colour = [94, 86, 80];
const DEEP: Colour = [64, 58, 54];
const HALF: Vec2 = Vec2::new(36., 28.);
/// The shelter's floor.
const FLOOR: f32 = 1.;

/// The distance to the rock at `p`, below 0 inside: a cliff of two flows of lava with a slot
/// between them.
fn rock(p: Vec3) -> f32 {
    let ragged =
        1.2 * (p.x * 0.21 + 0.8 * (p.y * 0.3).sin()).sin() + 0.5 * (p.x * 0.77 + p.y * 0.5).sin();
    let brow = 11.4 - 0.006 * p.x * p.x + 0.5 * (p.x * 0.4 + p.z * 0.3).sin();
    // The upper flow leans out over the lower.
    let front = p.z - 6. - ragged - 0.16 * (p.y - 5.).max(0.);
    let mut d = -melt(-front, -(p.y - brow) * 0.9, 1.4);
    let out = (p.xz() / (HALF - 1.5)).length();
    d = melt(d, 0.9 * (p.y - FLOOR * (1. - out.powi(8))), 1.6);
    d = -melt(-d, (1. - out) * 20., 1.6);
    let deep = ((7. - p.z) / 14.).clamp(-0.5, 1.2);
    let wide = 10. * (1. - 0.4 * deep.max(0.).powi(2));
    let high = 4.6 * (1. - 0.5 * deep.max(0.));
    let q = Vec2::new((p.x + 0.4 * ragged) / wide, (p.y - FLOOR) / high);
    let hollow = ((q.length() - 1.) * high * 0.8)
        .max(-(p.z + 7.))
        .max(FLOOR + 0.05 - p.y);
    carve(d, hollow, 0.7)
}

pub(super) fn shelter(s: &mut Site) {
    let cell = [0.9, 1.5, 3.][s.steps(0, 1, 2)];
    let (lo, hi) = (point(-HALF, -2.), point(HALF, 15.));
    s.rock_skin(
        rock,
        [lo, hi],
        cell,
        [DEEP, SHADOW, ROCK],
        Some((9., [138, 140, 84])),
    );
    s.solid_rock(HALF, 14., 2., rock);
    // Herders' wall of loose stones, and their fire.
    for i in 0..s.steps(16, 11, 6) {
        let p = Vec2::new(-8. + 0.52 * i as f32, 7.4 + 0.5 * spread(i));
        s.boulder(ROCK, p, FLOOR + 0.1, 0.55 + 0.3 * spread(i * 3));
    }
    let fire = Vec2::new(3.4, 3.);
    s.post(
        DARK,
        fire,
        &[(0.9, FLOOR), (0.3, FLOOR + 0.2)],
        s.steps(10, 7, 5),
    );
    for i in 0..s.steps(8, 5, 0) {
        let p = fire + radial(i, 8) * 1.05;
        s.block(GREY, [p.x, p.y, 0.34, 0.34], FLOOR, FLOOR + 0.35);
    }
    for i in 0..s.steps(30, 20, 9) {
        let a = 0.25 + 2.65 * spread(i * 7 + 1);
        let p = Vec2::from_angle(a) * (Vec2::new(17., 15.) + Vec2::new(14., 9.) * spread(i * 3));
        lobelia(s, point(p, 0.2), 2. + 3. * spread(i));
    }
}

/// A giant lobelia, `h` high: a trunk with a head of long leaves, and now and then a tall furry spike.
pub(super) fn lobelia(s: &mut Site, foot: Vec3, h: f32) {
    let (p, y) = (foot.xz(), foot.y);
    let n = s.steps(7, 5, 4);
    s.post([112, 96, 76], p, &[(0.17, y), (0.14, y + 0.55 * h)], n);
    let top = y + 0.55 * h;
    let leaves = s.steps(9, 6, 4);
    for i in 0..leaves {
        let way = Vec2::from_angle(2.4 * i as f32 + h);
        let side = point(way.perp() * 0.16, 0.);
        let from = point(p, top - 0.1);
        let tip = point(p + way * 0.95, top + 0.35 + 0.3 * spread(i));
        let mid = from.lerp(tip, 0.55) + Vec3::Y * 0.18;
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(
                s.m.part([104, 136, 84]),
                &[from, mid - side, tip, mid + side],
                up,
            );
        }
    }
    if h > 3.6 {
        s.post(
            [146, 152, 128],
            p,
            &[(0.24, top), (0.2, y + h), (0., y + h + 0.3)],
            n,
        );
    }
}
