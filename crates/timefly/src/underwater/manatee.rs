//! A manatee: a great grey barrel of a grazer with a drooping bristly muzzle, two flippers it
//! walks the bed with and a round paddle of a tail that beats up and down.

use std::f32::consts::TAU;

use bevy::prelude::*;
use timefly_geom::{Builder, oval};

use super::animal_models::{Limb, Model, add, b_bubble, bump, eye, painted, smooth};

/// Its body from the snout (0) to the root of the tail (1): how far along, its middle's height,
/// and its half height and breadth, in its lengths.
const SECTIONS: [[f32; 4]; 13] = [
    [0.0, -0.046, 0.0004, 0.0006],
    [0.008, -0.045, 0.034, 0.043],
    [0.035, -0.040, 0.050, 0.056],
    [0.075, -0.027, 0.057, 0.058],
    [0.120, -0.012, 0.066, 0.064],
    [0.170, -0.004, 0.080, 0.082],
    [0.235, 0.0, 0.104, 0.112],
    [0.330, 0.0, 0.127, 0.142],
    [0.450, 0.002, 0.133, 0.152],
    [0.580, 0.004, 0.120, 0.138],
    [0.690, 0.004, 0.090, 0.108],
    [0.780, 0.002, 0.054, 0.076],
    [0.830, 0.0, 0.030, 0.060],
];
/// Where the tail bends, from the middle, and its length behind there.
const JOINT: f32 = -0.265;
const TAIL: f32 = 0.235;

/// The middle's height and the half height and breadth at `t` from the snout, on a smooth curve
/// through the [`SECTIONS`].
fn section(t: f32) -> [f32; 3] {
    let last = SECTIONS.len() - 1;
    let k = SECTIONS.windows(2).position(|w| t <= w[1][0]);
    let k = k.unwrap_or(last - 1);
    let (a, b) = (SECTIONS[k], SECTIONS[k + 1]);
    let (before, after) = (SECTIONS[k.saturating_sub(1)], SECTIONS[(k + 2).min(last)]);
    let wide = b[0] - a[0];
    let f = ((t - a[0]) / wide).clamp(0.0, 1.0);
    let (f2, f3) = (f * f, f * f * f);
    std::array::from_fn(|j| {
        let j = j + 1;
        let into = (b[j] - before[j]) / (b[0] - before[0]) * wide;
        let out = (after[j] - a[j]) / (after[0] - a[0]) * wide;
        (2.0 * f3 - 3.0 * f2 + 1.0) * a[j]
            + (f3 - 2.0 * f2 + f) * into
            + (3.0 * f2 - 2.0 * f3) * b[j]
            + (f3 - f2) * out
    })
}

/// Its wrinkled grey hide at `q` (in its lengths) where it faces `n`: green with algae on the
/// back, paler below.
fn hide(q: Vec3, n: Vec3) -> Vec3 {
    let grey = Vec3::new(0.175, 0.160, 0.140);
    let pale = Vec3::new(0.30, 0.265, 0.235);
    let algae = Vec3::new(0.105, 0.125, 0.065);
    let blotch = (27.0 * q.x + 3.0 * (19.0 * q.z).sin()).sin() * (31.0 * q.z + 11.0 * q.x).cos();
    let green = smooth(0.35, 0.9, n.y) * smooth(-0.5, 0.7, blotch);
    grey.lerp(pale, smooth(0.1, -0.7, n.y))
        .lerp(algae, 0.65 * green)
        * (1.0 + 0.07 * blotch)
}

/// The model `long` m from its snout to the end of its tail.
pub(super) fn manatee(long: f32) -> Model {
    let end = SECTIONS[SECTIONS.len() - 1][0];
    let mut trunk = Builder::default();
    trunk.sheet(36, 18, |around, k| {
        // More slices at the head.
        let t = end * k.powf(1.35);
        let [y, high, broad] = section(t);
        let (s, c) = (TAU * around).sin_cos();
        // Fuller below than above.
        let c = if c < 0.0 { c * 1.04 } else { c };
        Vec3::new(0.5 - t, y + high * c, -broad * s) * long
    });
    let mut body = painted(&trunk, |p, n| {
        let q = p / long;
        let t = 0.5 - q.x;
        // Folds at the neck, and dark ones about the mouth.
        let fold = [0.150, 0.178, 0.212]
            .map(|at| bump((t - at - 0.02 * q.y) / 0.007))
            .into_iter()
            .sum::<f32>();
        let mouth = bump((q.y + 0.066 + 0.25 * t) / 0.006) * smooth(0.085, 0.06, t);
        let muzzle = smooth(0.075, 0.02, t);
        hide(q, n).lerp(Vec3::new(0.26, 0.215, 0.185), 0.6 * muzzle)
            * (1.0 - 0.38 * fold.min(1.0))
            * (1.0 - 0.7 * mouth)
    });

    // The two pads of its upper lip, with its bristles as pale specks, and its nostrils.
    let mut lips = Builder::default();
    for side in [-1.0f32, 1.0] {
        oval(
            &mut lips,
            Vec3::new(0.476, -0.064, 0.025 * side) * long,
            Vec3::new(0.025, 0.022, 0.025) * long,
        );
    }
    let lips = painted(&lips, |p, n| {
        let q = 260.0 * p / long;
        let speck = smooth(0.55, 0.9, (q.x + q.y).sin() * (q.z - q.y).cos());
        let skin = Vec3::new(0.25, 0.205, 0.175) * (1.0 + 0.2 * n.y);
        skin.lerp(Vec3::new(0.46, 0.42, 0.35), 0.5 * speck)
    });
    add(&mut body, &lips);
    let mut nostrils = Builder::default();
    for side in [-1.0f32, 1.0] {
        let at = Vec3::new(0.493, -0.022, 0.015 * side) * long;
        b_bubble(&mut nostrils, at, 0.0065 * long);
    }
    add(
        &mut body,
        &painted(&nostrils, |_, _| Vec3::new(0.02, 0.018, 0.016)),
    );
    for side in [-1.0f32, 1.0] {
        // Tiny eyes, high on its cheeks.
        let t = 0.088;
        let [y, high, broad] = section(t);
        let (s, c) = 1.02f32.sin_cos();
        let on = Vec3::new(0.5 - t, y + high * c, side * broad * s) * long;
        let out = Vec3::new(0.18, c, side * s).normalize();
        let iris = Vec3::new(0.05, 0.04, 0.03);
        add(&mut body, &eye(on, out, 0.0075 * long, iris));
    }

    let skin = |p: Vec3, n: Vec3| hide(p / long, n);
    let mut limbs = Vec::new();
    // Its tail: from the body's root it flattens and spreads to a round paddle.
    let mut paddle = Builder::default();
    paddle.sheet(16, 16, |around, k| {
        let (s, c) = (TAU * around).sin_cos();
        let root = section(0.5 - JOINT);
        let spread = smooth(0.0, 0.55, k);
        let round = (1.0 - ((k - 0.55) / 0.45).max(0.0).powi(2)).max(0.0).sqrt();
        let broad = (0.9 * root[2] + (0.118 - 0.9 * root[2]) * spread) * round;
        let high = 0.72 * root[1] * (1.0 - smooth(0.0, 0.45, k)) + 0.011 * round * (1.0 - 0.5 * k);
        Vec3::new(-TAIL * k, high * c, -broad * s) * long
    });
    let tail = Limb {
        joint: Vec3::new(JOINT, section(0.5 - JOINT)[0], 0.0) * long,
        axis: Vec3::Z,
        reach: 0.24,
        rest: 0.0,
        lag: 0.0,
    };
    limbs.push((painted(&paddle, skin), tail));
    for side in [1.0f32, -1.0] {
        let mut blade = Builder::default();
        blade.sheet(9, 10, |around, k| {
            let (s, c) = (-side * TAU * around).sin_cos();
            let round = (1.0 - ((k - 0.72) / 0.28).max(0.0).powi(2)).max(0.0).sqrt();
            let half = (0.026 + 0.012 * bump((k - 0.62) / 0.6)) * round;
            let thick = 0.017 * (1.0 - 0.6 * k) * round;
            let back = -0.045 * k * k;
            Vec3::new(back + half * c, thick * s, side * 0.165 * k) * long
        });
        // Hanging down and out from its chest.
        let limb = Limb {
            joint: Vec3::new(0.245, -0.052, 0.088 * side) * long,
            axis: Vec3::X * -side,
            reach: 0.22,
            rest: -0.85,
            lag: if side > 0.0 { 0.6 } else { 1.4 },
        };
        limbs.push((painted(&blade, skin), limb));
    }
    Model { body, limbs }
}
