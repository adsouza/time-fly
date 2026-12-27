//! Richard Morris Hunt's granite pedestal (1886): a base with a Doric portal in each side and a
//! course of round shields over it, a battered shaft banded with projecting courses, a loggia of
//! square pillars high in each side, and the parapet round the balcony under the statue's feet.

use super::*;

/// Stony Creek granite, pinkish grey, and its shaded recesses.
const GRANITE: [u8; 3] = [184, 166, 152];
const RECESS: [u8; 3] = [74, 66, 62];
/// The shields' and pillars' dressed stone.
const DRESSED: [u8; 3] = [202, 186, 170];

/// One battered stretch of the pedestal: its half sides at the foot and the head.
struct Stage {
    y: [f32; 2],
    half: [f32; 2],
}

impl Stage {
    fn half_at(&self, y: f32) -> f32 {
        let t = (y - self.y[0]) / (self.y[1] - self.y[0]);
        self.half[0] + (self.half[1] - self.half[0]) * t
    }

    fn block(&self, b: &mut Builder) {
        frustum(b, self.y[0], self.y[1], self.half[0], self.half[1]);
    }

    /// A slab on side `side` (quarter turns): `u` its reach along the side, `y` its heights and
    /// `out` how far its back and its face stand off the wall, which it leans with.
    fn slab(&self, b: &mut Builder, side: usize, u: [f32; 2], y: [f32; 2], out: [f32; 2]) {
        let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 * side as f32);
        let at = |u: f32, y: f32, out: f32| turn * Vec3::new(self.half_at(y) + out, y, u);
        let p = |i: usize| at(u[i & 1], y[i >> 1 & 1], out[i >> 2]);
        let middle = (0..8).map(p).sum::<Vec3>() / 8.0;
        for quad in [
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ] {
            let q = quad.map(p);
            super::super::parts::face(b, &q, q.iter().sum::<Vec3>() / 4.0 - middle);
        }
    }
}

/// The pedestal from `base`, `[foot side, head side, height]` metres.
pub(super) fn build(m: &mut Model, base: f32, [foot, head, height]: [f32; 3], lod: Lod) {
    let y = |share: f32| base + share * height;
    let (p0, p1) = (foot / 2.0, head / 2.0);
    let stage = |a: f32, b: f32, half: [f32; 2]| Stage {
        y: [y(a), y(b)],
        half,
    };
    let steps = stage(0.0, 0.045, [p0, p0]);
    let lower = stage(0.045, 0.21, [p0 * 0.95, p0 * 0.92]);
    let frieze = stage(0.21, 0.275, [p0 * 0.93, p0 * 0.93]);
    let shaft = stage(0.275, 0.82, [p0 * 0.86, p1 * 1.03]);
    let cornice = stage(0.82, 0.865, [p1 * 1.19, p1 * 1.19]);
    let crown = stage(0.865, 1.0, [p1 * 0.96, p1 * 0.94]);
    let b = m.part(GRANITE);
    for s in [&steps, &lower, &frieze, &shaft, &cornice, &crown] {
        s.block(b);
    }
    if lod == Lod::Far {
        return;
    }
    let loggia = [y(0.53), y(0.755)];
    for side in 0..4 {
        // The portal, and the loggia's shaded depth with its pillars.
        let b = m.part(RECESS);
        lower.slab(b, side, [-1.5, 1.5], [y(0.045), y(0.17)], [-0.2, 0.04]);
        shaft.slab(b, side, [-3.6, 3.6], loggia, [-0.2, 0.05]);
        let b = m.part(DRESSED);
        for s in [-1.0, 1.0] {
            let post = [s * 1.95 - 0.35, s * 1.95 + 0.35];
            lower.slab(b, side, post, [y(0.045), y(0.172)], [0.0, 0.5]);
        }
        lower.slab(b, side, [-2.6, 2.6], [y(0.172), y(0.2)], [0.0, 0.7]);
        for k in 0..5 {
            let u = -3.6 + 1.8 * k as f32;
            shaft.slab(b, side, [u - 0.36, u + 0.36], loggia, [0.0, 0.55]);
        }
        shaft.slab(b, side, [-4.2, 4.2], [y(0.755), y(0.785)], [0.0, 0.75]);
        shaft.slab(b, side, [-4.2, 4.2], [y(0.505), y(0.53)], [0.0, 0.75]);
        // The parapet round the balcony.
        let edge = p1 * 1.19;
        let rail = [y(0.865), y(0.865) + 1.1];
        let inset = [p1 * 0.2, p1 * 0.24];
        crown.slab(b, side, [-edge, edge], rail, inset);
        if lod == Lod::Full {
            details(m, side, &shaft, &frieze, &y);
        }
    }
}

/// Side `side`'s ten shields and the shaft's projecting courses either side of the loggia.
fn details(m: &mut Model, side: usize, shaft: &Stage, frieze: &Stage, y: &dyn Fn(f32) -> f32) {
    let b = m.part(DRESSED);
    let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 * side as f32);
    for k in 0..10 {
        let wall = frieze.half[0];
        let u = (k as f32 - 4.5) * wall * 0.19;
        let boss = |out: f32| turn * Vec3::new(wall + out, y(0.2425), u);
        crate::geometry::taper(b, boss(-0.1), boss(0.22), 0.62, 0.5);
    }
    let b = m.part(GRANITE);
    for k in 0..9 {
        let at = y(0.30 + 0.056 * k as f32);
        let band = [at, at + 0.8];
        let half = shaft.half_at(at);
        if (3..=8).contains(&k) {
            shaft.slab(b, side, [-half, -4.4], band, [0.0, 0.16]);
            shaft.slab(b, side, [4.4, half], band, [0.0, 0.16]);
        } else {
            shaft.slab(b, side, [-half, half], band, [0.0, 0.16]);
        }
    }
}
