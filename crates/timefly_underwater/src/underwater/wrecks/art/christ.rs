//! Guido Galletti's Christ of the Abyss, in metres from the foot of his robe: his face and both
//! arms are raised to the light, the right one nearly straight, the left bent, its palm open. He
//! wears a long tunic with wide sleeves.

use std::f32::consts::TAU;

use bevy::prelude::*;
use timefly_landmarks::sculpt::{limb, melt};

use super::figure::{Hair, Look, along, head, pleat, v};

const HEAD_M: f32 = 0.265;
const CHIN: Vec3 = Vec3::new(0.07, 1.63, 0.0);
const SHOULDERS: [Vec3; 2] = [Vec3::new(0.0, 1.5, -0.2), Vec3::new(0.0, 1.52, 0.2)];
const ELBOWS: [Vec3; 2] = [Vec3::new(0.1, 1.6, -0.5), Vec3::new(0.06, 1.83, 0.38)];
const WRISTS: [Vec3; 2] = [Vec3::new(0.24, 1.9, -0.6), Vec3::new(0.12, 2.18, 0.47)];

/// His face looks up, a little to his right hand.
fn face() -> Quat {
    Quat::from_rotation_y(-0.12) * Quat::from_rotation_z(0.62)
}

pub fn bust(p: Vec3) -> f32 {
    let look = Look {
        hair: Hair::Long,
        beard: true,
    };
    let q = face().inverse() * (p - CHIN);
    let head = head(q / HEAD_M, look) * HEAD_M;
    let neck = limb(p, v(0.0, 1.5, 0.0), v(0.0, 1.7, 0.0), [0.08, 0.062]);
    melt(head, neck, 0.03)
}

/// The middle of [`bust`]'s box and half its side.
pub const BUST: (Vec3, f32) = (Vec3::new(-0.02, 1.74, 0.0), 0.25);

/// A hand whose fingers point along `way`, spread, its palm toward `palm`.
fn hand(p: Vec3, wrist: Vec3, way: Vec3, palm: Vec3, thumb: f32) -> f32 {
    let across = way.cross(palm).normalize();
    let knuckles = wrist + way * 0.1;
    let mut hand = limb(p, wrist, wrist + way * 0.055, [0.032, 0.036]);
    for k in 0..4 {
        let s = k as f32 / 1.5 - 1.0;
        let root = knuckles + across * s * 0.036;
        let long = 0.09 - 0.016 * (s + 0.2).abs();
        let bend = way + across * s * 0.16 + palm * 0.22;
        let palm_bone = limb(p, wrist + way * 0.03, root, [0.026, 0.02]);
        let finger = limb(p, root, root + bend * long, [0.0165, 0.012]);
        hand = melt(hand, melt(palm_bone, finger, 0.012), 0.012);
    }
    let root = wrist + way * 0.03 + across * thumb * 0.03;
    let tip = root + (way * 0.6 + across * thumb * 0.8 + palm * 0.3).normalize() * 0.085;
    melt(hand, limb(p, root, tip, [0.022, 0.014]), 0.015)
}

pub fn hands(p: Vec3) -> f32 {
    let right = v(0.12, 1.0, 0.06).normalize();
    let left = v(0.3, 0.92, -0.2).normalize();
    let palm = |way: Vec3, to: Vec3| to.reject_from_normalized(way).normalize();
    let fore = |i: usize| {
        let from = ELBOWS[i].lerp(WRISTS[i], 0.5);
        limb(p, from, WRISTS[i], [0.044, 0.032])
    };
    let r = hand(p, WRISTS[1], right, palm(right, v(0.6, 0.0, -1.0)), 1.0);
    let l = hand(p, WRISTS[0], left, palm(left, v(0.5, 0.2, 1.0)), -1.0);
    melt(fore(1), r, 0.015).min(melt(fore(0), l, 0.015))
}

/// Each hand's box, for its own finer carving.
pub fn hand_boxes() -> [[Vec3; 2]; 2] {
    [0, 1].map(|i| {
        let low = ELBOWS[i].lerp(WRISTS[i], 0.6);
        let high = WRISTS[i] + v(0.06, 0.2, 0.0);
        [low.min(high) - 0.13, low.max(high) + v(0.13, 0.13, 0.13)]
    })
}

/// The tunic, its sleeves and his feet.
pub fn robe(p: Vec3) -> f32 {
    let y = p.y;
    // He leans back a little to look up.
    let axis = v(along([(0.0, 0.02), (0.9, 0.05), (1.5, 0.0)], y), y, 0.0);
    let q = p - axis;
    let deep = along(
        [
            (0.0, 0.25),
            (0.5, 0.2),
            (0.95, 0.155),
            (1.25, 0.165),
            (1.52, 0.09),
        ],
        y,
    );
    let wide = along(
        [
            (0.0, 0.3),
            (0.5, 0.25),
            (0.95, 0.19),
            (1.3, 0.225),
            (1.52, 0.16),
        ],
        y,
    );
    let ring = Vec2::new(q.x / deep, q.z / wide).length() - 1.0;
    let body = ring * deep.min(wide);
    let near = body < 0.2;
    // One leg's weight shows through the cloth, and the folds fall from the belt.
    let turn = q.z.atan2(q.x);
    let deep_m = along([(0.0, 0.05), (0.8, 0.032), (0.98, 0.012), (1.5, 0.012)], y);
    let folds = if near {
        deep_m * pleat(13.0 * turn + 0.9 * (2.6 * y + 2.0 * turn).sin())
    } else {
        0.03
    };
    let knee = limb(p, v(0.07, 0.95, -0.1), v(0.17, 0.5, -0.12), [0.1, 0.075]);
    let mut cloth = melt(body, knee, 0.12) - folds + 0.01;
    let belt = (y - 0.99 - 0.02 * (3.0 * turn).sin()).abs();
    cloth -= 0.014 * (1.0 - belt / 0.028).clamp(0.0, 1.0);
    cloth = cloth.max(y - 1.54).max(0.035 - y);
    for i in 0..2 {
        cloth = melt(cloth, sleeve(p, i), 0.07);
    }
    let feet = [-1.0, 1.0].map(|s| {
        limb(
            p,
            v(0.12, 0.04, s * 0.09),
            v(0.3, 0.03, s * 0.12),
            [0.05, 0.036],
        )
    });
    cloth.min(feet[0]).min(feet[1])
}

/// A wide sleeve that has slid to the elbow and hangs from the raised arm.
fn sleeve(p: Vec3, i: usize) -> f32 {
    let (shoulder, elbow) = (SHOULDERS[i], ELBOWS[i]);
    let mouth = elbow.lerp(WRISTS[i], 0.42);
    let arm = melt(
        limb(p, shoulder, elbow, [0.105, 0.085]),
        limb(p, elbow, mouth, [0.085, 0.09]),
        0.05,
    );
    // The cloth under the arm: a hanging leaf between it and his side.
    let foot = SHOULDERS[i] * v(1.0, 0.0, 1.0) + v(0.0, 1.12, 0.0);
    let (a, b) = (elbow - shoulder, foot - shoulder);
    let normal = a.cross(b).normalize();
    let q = p - shoulder;
    let flat = q - normal * q.dot(normal);
    let s = (flat.dot(a) / a.length_squared()).clamp(0.0, 1.25);
    let along_arm = shoulder + a * s;
    let hang = along([(0.0, 0.4), (0.6, 0.34), (1.0, 0.27), (1.25, 0.12)], s);
    let low = along_arm - Vec3::Y * hang;
    let leaf = limb(p, along_arm, low, [0.05, 0.026]);
    let ripples = if leaf < 0.1 {
        0.022 * pleat(TAU * 2.2 * s + 2.4 * (along_arm.y - p.y) / hang)
    } else {
        0.0
    };
    // Its open mouth.
    let way = (WRISTS[i] - elbow).normalize();
    let beyond = (p - mouth).dot(way);
    let throat = limb(p, mouth - way * 0.05, mouth + way * 0.2, [0.05, 0.09]);
    melt(arm, leaf, 0.05) - ripples + 0.7 * (0.03 - throat).max(0.0) + beyond.max(0.0) * 0.3
}

pub const ROBE: [Vec3; 2] = [Vec3::new(-0.45, -0.02, -0.85), Vec3::new(0.5, 2.15, 0.7)];
