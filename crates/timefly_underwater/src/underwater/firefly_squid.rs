//! A firefly squid: a little brown-red squid with sparks along its belly, five lights round either
//! eye and three bright blue ones at the tips of two of its arms.

use std::f32::consts::TAU;

use bevy::prelude::*;
use timefly_geom::{Builder, taper};

use super::animal_models::{Limb, Model, add, along, eye, fin, painted, shaded, smooth};
use super::submerged::{self, Glow, glowing};

/// How its lights shine.
pub(super) const GLOW: Glow = Glow {
    steady: 0.42,
    rainbow: 0.0,
    flash: 0.0,
    clear: 0.0,
};

/// Its body from its head's front (0) to the end of its mantle (1), as [`along`] takes them.
const SECTIONS: [[f32; 4]; 10] = [
    [0.0, 0.0, 0.030, 0.034],
    [0.05, 0.0, 0.058, 0.070],
    [0.11, 0.0, 0.066, 0.082],
    [0.165, 0.0, 0.052, 0.056],
    [0.20, 0.0, 0.078, 0.080],
    [0.30, 0.0, 0.096, 0.098],
    [0.50, 0.0, 0.092, 0.094],
    [0.72, 0.0, 0.064, 0.066],
    [0.90, 0.0, 0.026, 0.027],
    [1.0, 0.0, 0.004, 0.004],
];
/// Where its head's front is ahead of its middle, and how long it is behind there, in its lengths.
const FRONT: f32 = 0.22;
const BACK: f32 = 0.72;

/// A light: a small eight-sided gem.
fn gem(b: &mut Builder, at: Vec3, r: f32) {
    let corners = [
        Vec3::X,
        Vec3::Y,
        Vec3::Z,
        Vec3::NEG_X,
        Vec3::NEG_Y,
        Vec3::NEG_Z,
    ];
    let corners = corners.map(|c| at + r * c);
    b.add(
        &corners,
        &[
            [0, 1, 2],
            [1, 3, 2],
            [3, 4, 2],
            [4, 0, 2],
            [1, 0, 5],
            [3, 1, 5],
            [4, 3, 5],
            [0, 4, 5],
        ],
    );
}

/// The water its lights light round it, for one `long` m long.
pub(super) fn squid_haze(long: f32) -> Mesh {
    let mut haze = submerged::haze(
        Vec3::new(-0.05, -0.10, 0.0) * long,
        Vec3::new(1.5, 1.1, 1.1) * long,
        Vec3::new(0.0, 0.30, 1.4),
        0.16,
    );
    let tips = Vec3::X * 0.46 * long;
    let blue = Vec3::new(0.02, 0.40, 2.6);
    add(
        &mut haze,
        &submerged::haze(tips, Vec3::splat(0.60 * long), blue, 0.30),
    );
    haze
}

/// The model `long` m from the tips of its arms to the end of its mantle.
pub(super) fn firefly_squid(long: f32) -> Model {
    // The skin at `t` from the front of its head, `turn` round from the top.
    let skin = |t: f32, turn: f32, off: f32| {
        let [y, high, broad] = along(&SECTIONS, t);
        let (s, c) = turn.sin_cos();
        Vec3::new(FRONT - BACK * t, y + off * high * c, off * broad * s) * long
    };
    let brown = Vec3::new(0.30, 0.085, 0.050);
    let pale = Vec3::new(0.46, 0.27, 0.20);
    let paint = |p: Vec3, n: Vec3| {
        let q = 95.0 * p / long;
        let speck = smooth(0.35, 0.9, (q.x + 0.6 * q.z).sin() * (q.z + q.y).cos());
        shaded(brown, pale, n).lerp(brown * 0.45, 0.6 * speck)
    };
    let mut trunk = Builder::default();
    trunk.sheet(20, 12, |around, t| skin(t, -TAU * around, 1.0));
    let mut body = painted(&trunk, paint);
    let mut arms = Builder::default();
    let mut lights = Builder::default();
    let mut tips = Builder::default();
    for k in 0..8u8 {
        let turn = TAU * (f32::from(k) + 0.5) / 8.0;
        let (s, c) = turn.sin_cos();
        let from = Vec3::new(FRONT - 0.01, 0.024 * c, 0.028 * s) * long;
        let lit = k == 3 || k == 4;
        let reach = if lit { 0.27 } else { 0.22 };
        let mid = Vec3::new(FRONT + 0.5 * reach, 0.050 * c, 0.058 * s) * long;
        let end = Vec3::new(FRONT + reach, 0.036 * c, 0.050 * s) * long;
        taper(&mut arms, from, mid, 0.015 * long, 0.010 * long);
        taper(&mut arms, mid, end, 0.010 * long, 0.004 * long);
        if lit {
            for j in 0..3u8 {
                let back = Vec3::X * 0.030 * f32::from(j) * long;
                gem(&mut tips, end - back, 0.021 * long);
            }
        }
    }
    add(&mut body, &painted(&arms, |_, _| brown * 1.3));
    // Sparks in rows under its mantle and head.
    for row in 0..7u8 {
        for k in 0..9u8 {
            let turn = TAU * 0.5 + 0.30 * (f32::from(row) - 3.0);
            let t = 0.06 + 0.088 * (f32::from(k) + 0.5 * f32::from(row % 2));
            gem(&mut lights, skin(t, turn, 1.0), 0.0105 * long);
        }
    }
    for side in [-1.0f32, 1.0] {
        let on = skin(0.09, 1.45 * side, 0.95);
        let out = Vec3::new(0.08, 0.12, side).normalize();
        let iris = Vec3::new(0.32, 0.36, 0.38);
        add(&mut body, &eye(on, out, 0.036 * long, iris));
        // Five under each eye.
        for k in 0..5u8 {
            let turn = TAU * (0.5 + 0.09 * (f32::from(k) - 2.0));
            let (s, c) = turn.sin_cos();
            let round = Vec3::new(0.046 * s, 0.046 * c, 0.006 * side) * long;
            gem(&mut lights, on + round, 0.011 * long);
        }
    }
    let green = painted(&lights, |_, _| Vec3::new(0.0, 0.34, 1.0));
    let blue = painted(&tips, |_, _| Vec3::new(0.02, 0.22, 2.6));
    add(
        &mut body,
        &glowing(green, |p| (p.x / long + 0.5).clamp(0.0, 1.0)),
    );
    add(&mut body, &glowing(blue, |_| 1.0));
    // The two broad fins at the end of its mantle, which ripple it along.
    let limbs = [1.0f32, -1.0].map(|side| {
        let joint = Vec3::new(-0.34, 0.010, 0.040 * side) * long;
        let points = [
            [0.12, 0.0],
            [0.05, 0.12],
            [-0.03, 0.155],
            [-0.10, 0.08],
            [-0.15, -0.01],
        ];
        let points = points.map(|[x, z]| Vec3::new(x, 0.0, z * side) * long);
        let mut blade = Builder::default();
        fin(&mut blade, &points, Vec3::Y * 0.006 * long * -side);
        let limb = Limb {
            joint,
            axis: Vec3::X * -side,
            reach: 0.45,
            rest: 0.0,
            lag: 0.0,
        };
        (painted(&blade, |_, _| pale), limb)
    });
    Model {
        body,
        limbs: limbs.into(),
    }
}
