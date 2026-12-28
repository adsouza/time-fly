//! The High Roller (Las Vegas, 2014): a wheel 158.5 m across and 167.6 m tall on four legs and a
//! fifth that braces them, its rim a single tube on cables, with 28 round glass cabins outside it
//! (<https://en.wikipedia.org/wiki/High_Roller_(Ferris_wheel)>).
//!
//! The wheel turns in the plane of `x` and `y`. The splay of the legs and the sections of the
//! steel are set by eye.

use std::f32::consts::TAU;

use crate::prelude::*;

use super::models::{Lod, Model};
use super::wheels::{collide_beam, radial};

pub(crate) const PODS: usize = 28;
pub(crate) const HUB: Vec3 = Vec3::new(0.0, 88.35, 0.0);
pub(crate) const POD_ORBIT: f32 = 75.9;
/// A round cabin with its ring: half of 6.7 m.
pub(crate) const POD_HALF: Vec3 = Vec3::splat(3.35);
const RIM: f32 = 71.8;
const STEEL: [u8; 3] = [226, 228, 230];
const DARK: [u8; 3] = [92, 98, 106];
const GLASS: [u8; 3] = [88, 124, 146];

/// The standing legs, hub and boarding deck.
pub(crate) fn frame() -> Model {
    let mut m = Model::default();
    for z in [-1.0, 1.0] {
        let joint = HUB + Vec3::Z * z * 7.5;
        for x in [-1.0, 1.0] {
            let foot = Vec3::new(x * 29.0, 0.0, z * 17.0);
            m.part(STEEL).prism(foot, joint, 1.5);
            collide_beam(&mut m, foot, joint, 1.5, 16);
        }
    }
    let brace = Vec3::new(0.0, 0.0, 47.0);
    let joint = HUB + Vec3::Z * 7.5;
    m.part(STEEL).prism(brace, joint, 1.3);
    collide_beam(&mut m, brace, joint, 1.3, 16);
    m.part(DARK)
        .prism(HUB - Vec3::Z * 9.0, HUB + Vec3::Z * 9.0, 2.6);
    m.collide(HUB, Vec3::new(5.2, 5.2, 18.0));
    // A narrow envelope round the rim leaves the middle of the wheel open to the fly.
    for i in 0..96 {
        let end = |j: usize| HUB + radial(TAU * j as f32 / 96.0, RIM);
        let (a, b) = (end(i), end(i + 1));
        m.collide((a + b) / 2.0, (a - b).abs() + Vec3::new(2.4, 2.4, 2.4));
    }
    for (centre, size, c) in [
        (Vec3::new(0.0, 3.4, 0.0), Vec3::new(62.0, 6.8, 13.0), STEEL),
        (Vec3::new(0.0, 7.1, 0.0), Vec3::new(66.0, 0.6, 17.0), DARK),
    ] {
        m.part(c).cuboid(centre, size, Quat::IDENTITY);
        m.collide(centre, size);
    }
    m
}

/// The rim and its cables about `centre`.
pub(crate) fn rotor(lod: Lod, centre: Vec3) -> Model {
    let mut m = Model::default();
    let sides = if lod == Lod::Far { 28 } else { 56 };
    let at = |i: usize, r: f32| centre + radial(TAU * i as f32 / sides as f32, r);
    for i in 0..sides {
        m.part(STEEL).prism(at(i, RIM), at(i + 1, RIM), 1.05);
    }
    if lod == Lod::Full {
        // The rails the cabins turn on.
        for i in 0..sides {
            for z in [-1.1, 1.1] {
                let by = Vec3::Z * z;
                m.part(DARK)
                    .prism(at(i, RIM + 1.) + by, at(i + 1, RIM + 1.) + by, 0.16);
            }
        }
    }
    // Four cables to every cabin's place.
    for i in 0..PODS {
        let edge = centre + radial(TAU * i as f32 / PODS as f32, RIM - 0.9);
        for z in [-6.0, 6.0] {
            let r = if lod == Lod::Full { 0.1 } else { 0.2 };
            m.part(STEEL).prism(centre + Vec3::Z * z, edge, r);
        }
    }
    m
}

/// A round glass cabin in its steel ring, about `centre`.
pub(crate) fn pod(centre: Vec3, lod: Lod) -> Model {
    let mut m = Model::default();
    let (rows, sides) = match lod {
        Lod::Full => (8, 14),
        Lod::Mid => (5, 8),
        Lod::Far => (3, 6),
    };
    let r = 3.05;
    let on = |row: usize, side: usize, r: f32| {
        let (sin, cos) = (std::f32::consts::PI * row as f32 / rows as f32).sin_cos();
        let (s, c) = (TAU * side as f32 / sides as f32).sin_cos();
        centre + Vec3::new(r * sin * c, r * cos, -r * sin * s)
    };
    // The floor and what is under it are white.
    for row in 0..rows {
        let colour = if 4 * row >= 3 * rows { STEEL } else { GLASS };
        let body = m.smooth_part(colour);
        for j in 0..sides {
            let quad = [
                on(row, j, r),
                on(row + 1, j, r),
                on(row + 1, j + 1, r),
                on(row, j + 1, r),
            ];
            if row + 1 < rows {
                body.add(&quad, &[[0, 1, 2]]);
            }
            if row > 0 {
                body.add(&quad, &[[0, 2, 3]]);
            }
        }
    }
    let ring = if lod == Lod::Full { 20 } else { 10 };
    for i in 0..ring {
        let at = |i: usize| centre + radial(TAU * i as f32 / ring as f32, 3.17);
        m.part(STEEL).prism(at(i), at(i + 1), 0.17);
    }
    m
}
