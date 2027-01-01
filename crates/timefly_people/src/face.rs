//! Faces: a cartoon's round white eyes, a nose, lips, ears and brows on a smooth head.
use std::f32::consts::{PI, TAU};

use bevy_math::prelude::*;

use super::look::{Look, Nose, SHUT};
use super::paint::{Layers, Rgb, Surface, mix};
use super::shape::{ball, cord};
use super::skull::Skull;
use timefly_core::culture::hominins::Hominin;

/// How high (m) the features are over the foot of the neck, how far the eyes are from the middle,
/// and an eye's radius.
pub const EYES_M: f32 = 0.205;
pub const APART_M: f32 = 0.041;
pub const EYE_M: f32 = 0.037;
const NOSE_M: f32 = 0.163;
pub const MOUTH_M: f32 = 0.101;
const WHITE: Rgb = [246, 245, 240];
const PUPIL: Rgb = [16, 14, 16];

pub fn draw(l: &mut Layers, look: &Look) {
    let skull = Skull::of(look);
    let skin = if look.kind == Hominin::Australopithecus {
        mix(look.skin(), [62, 42, 28], 0.18)
    } else {
        look.skin()
    };
    head(l, &skull, skin);
    for side in [-1.0, 1.0] {
        ear(l, &skull, side, skin);
        eye(l, &skull, side, look);
    }
    nose(l.on(Surface::Skin, nose_colour(look)), &skull, look);
    if !l.is_far() {
        mouth(l, &skull, look);
    }
}

/// A nose is a little ruddier than the cheeks beside it, which sets it off from them.
fn nose_colour(look: &Look) -> Rgb {
    mix(look.skin(), [168, 62, 40], 0.1)
}

fn head(l: &mut Layers, skull: &Skull, skin: Rgb) {
    let [rings, sides] = l.grid([12, 20]);
    let b = l.on(Surface::Skin, skin);
    b.sheet(rings, sides, |u, v| {
        // Rows are closer where it turns in.
        let up = (PI * v).cos();
        let up = up.signum() * up.abs().powf(0.8);
        skull.at(TAU * u, up, 0.0)
    });
    let neck = [(Vec3::new(0.0, -0.05, 0.0), 0.062), (Vec3::Y * 0.06, 0.056)];
    cord(b, &neck, 12);
}

fn ear(l: &mut Layers, skull: &Skull, side: f32, skin: Rgb) {
    let at = skull.at(side * 1.62, 0.02, 0.004);
    let grid = l.grid([5, 8]);
    let scale = if skull.kind == Hominin::Australopithecus {
        1.12
    } else {
        1.0
    };
    let b = l.on(Surface::Skin, skin);
    ball(b, at, Vec3::new(0.021, 0.033, 0.015) * scale, grid);
    if l.is_far() {
        return;
    }
    let hollow = at + Vec3::new(0.005, 0.002, side * 0.0085 * scale);
    let shade = l.on(Surface::Skin, mix(skin, [90, 30, 20], 0.3));
    ball(shade, hollow, Vec3::new(0.011, 0.02, 0.009) * scale, [4, 6]);
}

/// Where the eye on `side` is.
pub fn eye_at(skull: &Skull, side: f32) -> Vec3 {
    let inset = if skull.kind == Hominin::Sapiens {
        -0.012
    } else {
        -0.016
    };
    skull.face(EYES_M, side * APART_M, inset)
}

/// The line of the lashes of a shut eye at `at`: down at its middle.
fn lashes(l: &mut Layers, at: Vec3, colour: Rgb) {
    let on = |k: i32| {
        let z = k as f32 * 0.3;
        let way = Vec3::new(1.0, -0.42 + 0.5 * z * z, z).normalize();
        (at + way * (EYE_M + 0.002), 0.0026)
    };
    let line: Vec<(Vec3, f32)> = (-2..=2).map(on).collect();
    cord(l.on(Surface::Strands, colour), &line, 5);
}

fn eye(l: &mut Layers, skull: &Skull, side: f32, look: &Look) {
    let at = eye_at(skull, side);
    let hair_rgb = look.hair_colour();
    let grid = l.grid([7, 12]);
    let shut = look.lids == SHUT;
    if shut {
        lashes(l, at, hair_rgb);
    } else {
        ball(l.on(Surface::Plain, WHITE), at, Vec3::splat(EYE_M), grid);
        // Its pupil, a little toward the other's, as eyes are that look at something.
        let ahead = Vec3::new(1.0, 0.0, -side * 0.1).normalize();
        let pupil = l.on(Surface::Plain, PUPIL);
        ball(
            pupil,
            at + ahead * (EYE_M - 0.0015),
            Vec3::new(0.004, 0.0125, 0.0125),
            [3, 8],
        );
    }
    // The lid: a cap over the ball, tipped back.
    let down = if shut {
        PI
    } else {
        0.85 + 0.2 * f32::from(look.lids)
    };
    let axis = Vec3::new(-0.42, 0.9, 0.0).normalize();
    let across = axis.cross(Vec3::Z);
    let [rings, sides] = l.grid([4, 12]);
    let lid = l.on(Surface::Skin, mix(look.skin(), [70, 30, 24], 0.16));
    lid.sheet(rings, sides, |u, v| {
        let ((s, c), (out, up)) = ((TAU * u).sin_cos(), (down * v).sin_cos());
        let way = axis * up + (across * c + Vec3::Z * s) * out;
        at + way * (EYE_M + 0.003 - 0.002 * (v * v))
    });
    let heavy = 0.0042 + 0.0022 * f32::from(look.brows);
    let brow_drop = if look.kind == Hominin::Sapiens {
        0.0
    } else {
        0.008
    };
    let brow = |z: f32, y: f32, r: f32| (skull.face(EYES_M + y - brow_drop, side * z, 0.004), r);
    let arch = 0.004 * f32::from(look.lids % SHUT);
    cord(
        l.on(Surface::Strands, hair_rgb),
        &[
            brow(APART_M - 0.027, 0.043, heavy * 0.8),
            brow(APART_M, 0.052 - arch * 0.4, heavy),
            brow(APART_M + 0.032, 0.041, heavy * 0.35),
        ],
        6,
    );
}

fn nose(b: &mut timefly_geom::Builder, skull: &Skull, look: &Look) {
    let s = f32::from(look.nose_size) / 100.0;
    let foot = skull.face(NOSE_M, 0.0, 0.0);
    let bridge = skull.face(EYES_M - 0.004, 0.0, -0.004);
    let on = |x: f32, y: f32| foot + Vec3::new(x, y, 0.0) * s;
    let round = |b: &mut timefly_geom::Builder, at: Vec3, x: f32, y: f32, z: f32| {
        ball(b, at, Vec3::new(x, y, z) * s, [5, 9]);
    };
    match look.nose {
        Nose::Button => round(b, on(0.008, 0.0), 0.02, 0.018, 0.021),
        Nose::Long => {
            let tip = on(0.05, -0.003);
            cord(b, &[(on(-0.01, 0.004), 0.017 * s), (tip, 0.017 * s)], 10);
            round(b, tip, 0.017, 0.0175, 0.0175);
        }
        Nose::Broad => {
            let flat = if look.kind == Hominin::Australopithecus {
                0.72
            } else {
                1.0
            };
            round(b, on(0.01 * flat, 0.0), 0.026 * flat, 0.02, 0.022);
            for side in [-1.0, 1.0] {
                let wing = on(0.002, -0.003) + Vec3::Z * side * 0.02 * s;
                round(b, wing, 0.018 * flat, 0.0145, 0.015);
            }
        }
        Nose::Hooked => {
            let hump = bridge.lerp(foot, 0.5) + Vec3::X * 0.026 * s;
            let tip = on(0.03, -0.012);
            let points = [(bridge, 0.009), (hump, 0.0125 * s), (tip, 0.0135 * s)];
            cord(b, &points, 9);
            round(b, tip, 0.0145, 0.0135, 0.016);
        }
        Nose::Upturned => {
            let tip = on(0.03, 0.011);
            let points = [
                (bridge, 0.008),
                (on(0.006, 0.012), 0.012 * s),
                (tip, 0.012 * s),
            ];
            cord(b, &points, 9);
            round(b, tip, 0.014, 0.013, 0.015);
        }
    }
}

/// The mouth's line and the lips about it, `look.lips` thick.
fn mouth(l: &mut Layers, skull: &Skull, look: &Look) {
    let extra = if look.kind == Hominin::Australopithecus {
        0.008
    } else {
        0.0
    };
    let wide = 0.036 + extra + 0.002 * f32::from(look.lips);
    let thick = 0.0035 * f32::from(look.lips);
    // A little smile.
    let line = |z: f32, off: f32| {
        let bend = (z / wide).powi(2);
        skull.face(MOUTH_M + 0.009 * bend, z, off)
    };
    let along = [-1.0, -0.62, 0.0, 0.62, 1.0];
    let full = |z: f32| 1.0 - 0.75 * z * z;
    if look.lips > 0 {
        for (way, share) in [(1.0, 0.8), (-1.0, 1.0)] {
            let r = |z: f32| 0.0015 + thick * share * full(z);
            let points =
                along.map(|z: f32| (line(z * wide, 0.0) + Vec3::Y * way * 0.85 * r(z), r(z)));
            cord(l.on(Surface::Plain, look.lip()), &points, 7);
        }
    }
    let dark = mix(look.skin(), [40, 8, 10], 0.8);
    let points = along.map(|z| {
        let deep = 0.0022 * (0.4 + 0.6 * full(z));
        (line(z * wide * 1.06, 0.55 * thick * full(z)), deep)
    });
    cord(l.on(Surface::Plain, dark), &points, 5);
}
