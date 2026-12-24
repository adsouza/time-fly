//! An electric eel: a dark cylinder of a fish that keeps nearly straight and swims by the ripple
//! that runs along the fin under it. The shader bends it ([`WAVE`]); it has no limbs.

use std::f32::consts::TAU;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use timefly_geom::Builder;

use super::animal_models::{Model, add, eye, fin, painted, smooth};
use super::submerged::Wave;

/// How it bends, for one `long` m from snout to tail.
pub(super) fn wave(long: f32) -> Wave {
    Wave {
        body_m: 0.055 * long,
        long_m: long,
        ripples: 6.5,
        beats_per_s: 1.5,
    }
}

/// Its body from the snout (0) to the tail (1): how far along, its middle's height, and its half
/// height and breadth, in its lengths.
const SECTIONS: [[f32; 4]; 12] = [
    [0.0, -0.001, 0.0003, 0.0005],
    [0.006, -0.001, 0.010, 0.017],
    [0.025, 0.0, 0.017, 0.026],
    [0.055, 0.001, 0.024, 0.031],
    [0.095, 0.001, 0.032, 0.033],
    [0.15, 0.0, 0.037, 0.033],
    [0.25, 0.0, 0.039, 0.031],
    [0.40, 0.001, 0.037, 0.027],
    [0.60, 0.003, 0.030, 0.020],
    [0.80, 0.006, 0.020, 0.012],
    [0.94, 0.008, 0.010, 0.006],
    [1.0, 0.009, 0.003, 0.002],
];
/// Where the fin under it starts and ends (share from the snout), how deep it is, in its lengths,
/// and how far its edge ripples.
const FIN: [f32; 2] = [0.16, 0.985];
const FIN_DEEP: f32 = 0.032;
const FIN_GIVE: f32 = 0.014;

/// The middle's height and the half height and breadth at `t`.
fn section(t: f32) -> [f32; 3] {
    let k = SECTIONS.windows(2).position(|w| t <= w[1][0]);
    let k = k.unwrap_or(SECTIONS.len() - 2);
    let ([from, ..], [to, ..]) = (SECTIONS[k], SECTIONS[k + 1]);
    let f = ((t - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|j| SECTIONS[k][j + 1] * (1.0 - f) + SECTIONS[k + 1][j + 1] * f)
}

/// The model `long` m from snout to tail.
pub(super) fn electric_eel(long: f32) -> Model {
    let (rows, sides) = (52, 16);
    let x = |t: f32| 0.5 - t;
    let mut trunk = Builder::default();
    trunk.sheet(rows, sides, |around, k| {
        // More slices at the head, which is rounder.
        let t = k.powf(1.4);
        let [y, high, broad] = section(t);
        let (s, c) = (TAU * around).sin_cos();
        Vec3::new(x(t), y + high * c, -broad * s) * long
    });
    let back = Vec3::new(0.105, 0.092, 0.066);
    let flank = Vec3::new(0.165, 0.135, 0.085);
    let throat = Vec3::new(0.66, 0.25, 0.035);
    let belly = Vec3::new(0.34, 0.22, 0.09);
    let mut body = painted(&trunk, |p, _| {
        let t = 0.5 - p.x / long;
        let [y, high, broad] = section(t);
        // 1 along the back, -1 along the belly.
        let up = (p.y / long - y) / high;
        let low = throat.lerp(belly, smooth(0.10, 0.42, t));
        let blotch = (31.0 * t).sin() * (74.0 * t + 3.0 * up).cos();
        let top = flank.lerp(back, smooth(-0.1, 0.7, up)) * (1.0 + 0.10 * blotch);
        let skin = top.lerp(low, smooth(-0.30, -0.72, up));
        // The wide mouth, and the line of pits along each side.
        let wide = (p.z / long).abs() / broad;
        let mouth = smooth(0.045, 0.030, t) * smooth(0.22, 0.05, (up + 0.18).abs());
        let pits = smooth(0.13, 0.04, (up - 0.22).abs()) * smooth(0.5, 1.0, (400.0 * t).sin());
        skin.lerp(back * 0.35, 0.8 * mouth * wide.min(1.0).max(0.6))
            .lerp(belly, 0.25 * pits * smooth(0.05, 0.1, t))
    });

    // The fin under it, from behind the throat to the tip of the tail, seen from both sides.
    let (cuts, deep) = (78, 3);
    let mut keel = Builder::default();
    for side in [1.0f32, -1.0] {
        keel.sheet(cuts, deep, |down, k| {
            let t = FIN[0] + (FIN[1] - FIN[0]) * k;
            let [y, high, _] = section(t);
            let grown = smooth(0.0, 0.14, k);
            let tall = FIN_DEEP * (1.0 - 0.72 * k * k) + 0.14 * high;
            let down = if side > 0.0 { 1.0 - down } else { down };
            let root = y - 0.86 * high;
            // Thin, but its two sides don't share corners.
            let thick = 0.0035 * (1.0 - 0.8 * down);
            Vec3::new(x(t), root - down * grown * tall, side * thick) * long
        });
    }
    let hang = |p: Vec3| {
        let [y, high, _] = section(0.5 - p.x / long);
        ((y - high - p.y / long) / FIN_DEEP).clamp(0.0, 1.0)
    };
    let mut keel = painted(&keel, |p, _| {
        let ray = 0.88 + 0.12 * (900.0 * p.x / long).sin();
        flank.lerp(belly * 0.8, 0.7 * hang(p)) * ray
    });
    let give: Vec<f32> = match keel.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(points)) => {
            let give = |p: &[f32; 3]| FIN_GIVE * long * hang(Vec3::from(*p));
            points.iter().map(give).collect()
        }
        _ => Vec::new(),
    };
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        keel.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for (colour, give) in colours.iter_mut().zip(give) {
            colour[3] = 1.0 - give;
        }
    }
    add(&mut body, &keel);

    // A small round fin behind each gill, and tiny eyes far forward.
    let mut paddles = Builder::default();
    for side in [-1.0f32, 1.0] {
        let root = Vec3::new(x(0.125), -0.004, 0.031 * side);
        let out = |a: f32, r: f32| {
            let (s, c) = a.sin_cos();
            (root + r * Vec3::new(-0.034 * c, 0.020 * s, 0.012 * side * c)) * long
        };
        let edge = [-1.3f32, -0.7, 0.0, 0.7, 1.3].map(|a| out(a, 1.0));
        let points: Vec<Vec3> = [root * long].into_iter().chain(edge).collect();
        fin(&mut paddles, &points, Vec3::Z * 0.002 * long);
    }
    add(&mut body, &painted(&paddles, |_, _| flank * 0.8));
    for side in [-1.0f32, 1.0] {
        let t = 0.036;
        let [y, high, broad] = section(t);
        let up = 0.52f32;
        let on = Vec3::new(x(t), y + high * up, side * broad * (1.0 - up * up).sqrt());
        let out = Vec3::new(0.25, up / high * broad, side).normalize();
        let iris = Vec3::new(0.34, 0.36, 0.30);
        add(&mut body, &eye(on * long, out, 0.005 * long, iris));
    }
    Model {
        body,
        limbs: Vec::new(),
    }
}
