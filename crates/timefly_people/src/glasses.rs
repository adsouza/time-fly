//! Spectacles.
use std::f32::consts::TAU;

use bevy_math::prelude::*;

use super::face::{EYE_M, EYES_M, eye_at};
use super::look::{FRAMES, Glasses, Look};
use super::paint::{Layers, Rgb, Surface};
use super::shape::cord;
use super::skull::Skull;

const LENS: Rgb = [24, 26, 34];
const CORNERS: usize = 16;

/// The rim's outline about the middle of its glass: up `y`, and out from the nose `z` (m).
fn outline(kind: Glasses, k: usize) -> Vec2 {
    let (s, c) = (TAU * k as f32 / CORNERS as f32).sin_cos();
    let boxy = |v: f32, power: f32| v.signum() * v.abs().powf(power);
    match kind {
        Glasses::Square | Glasses::Browline => {
            Vec2::new(0.037 * boxy(s, 0.55), 0.042 * boxy(c, 0.55))
        }
        Glasses::CatEye => {
            let lift = if s > 0.0 {
                0.02 * c.max(0.0).powi(2)
            } else {
                0.0
            };
            Vec2::new(0.035 * boxy(s, 0.8) + lift, 0.042 * c + 0.4 * lift)
        }
        Glasses::Sunglasses => {
            // Drops, wide above.
            let low = if s < 0.0 { 0.86 + 0.08 * c } else { 1.0 };
            Vec2::new(0.04 * boxy(s, 0.8) - 0.002, 0.044 * boxy(c, 0.75) * low)
        }
        _ => Vec2::new(0.041 * s, 0.041 * c),
    }
}

pub fn draw(l: &mut Layers, look: &Look) {
    let kind = look.glasses;
    if kind == Glasses::None {
        return;
    }
    let skull = Skull::new(look.face);
    let frame = FRAMES[usize::from(look.frame) % FRAMES.len()];
    let wire = kind == Glasses::Round || kind == Glasses::Sunglasses;
    let r = if wire { 0.0028 } else { 0.0046 };
    // The plane of the glasses is just off the eyes, and wraps back a little.
    let plane = |side: f32, at: Vec2| {
        let eye = eye_at(&skull, side);
        let out = at.y * side;
        let back = 0.12 * at.y;
        eye + Vec3::new(EYE_M + 0.006 - back, at.x, out)
    };
    for side in [-1.0, 1.0] {
        let rim: Vec<Vec3> = (0..=CORNERS)
            .map(|k| plane(side, outline(kind, k % CORNERS)))
            .collect();
        let thick = |k: usize| {
            let above = (TAU * k as f32 / CORNERS as f32).sin() > 0.3;
            match kind {
                Glasses::Browline if above => 0.008,
                Glasses::Browline => 0.002,
                Glasses::CatEye if above => 0.0062,
                _ => r,
            }
        };
        let points: Vec<(Vec3, f32)> = rim
            .iter()
            .enumerate()
            .map(|(k, p)| (*p, thick(k)))
            .collect();
        if !l.is_far() {
            cord(l.on(Surface::Plain, frame), &points, 5);
        }
        if kind == Glasses::Sunglasses {
            let glass = l.on(Surface::Plain, LENS);
            let middle = plane(side, Vec2::ZERO) + Vec3::X * 0.004;
            for k in 0..CORNERS {
                let (a, b) = (rim[k], rim[k + 1]);
                // Out to the front, whichever way about the rim goes.
                let fan = if side > 0.0 {
                    [middle, a, b]
                } else {
                    [middle, b, a]
                };
                let front = (fan[1] - fan[0]).cross(fan[2] - fan[0]).x > 0.0;
                let turn = if front { [0, 1, 2] } else { [0, 2, 1] };
                glass.add(&fan, &[turn]);
            }
        }
        if l.is_far() {
            continue;
        }
        let hinge = plane(side, Vec2::new(0.012, 0.043));
        let ear = skull.at(side * 1.6, 0.24, 0.006);
        let bend = skull.at(side * 1.0, 0.2, 0.012);
        let b = l.on(Surface::Plain, frame);
        cord(b, &[(hinge, r), (bend, r), (ear, r)], 5);
    }
    if l.is_far() {
        return;
    }
    let inner = |side: f32| plane(side, Vec2::new(0.008, -0.036));
    let middle = skull.face(EYES_M + 0.014, 0.0, 0.0);
    let middle = middle.with_x(inner(1.0).x + 0.002);
    let b = l.on(Surface::Plain, frame);
    cord(b, &[(inner(-1.0), r), (middle, r), (inner(1.0), r)], 5);
}
