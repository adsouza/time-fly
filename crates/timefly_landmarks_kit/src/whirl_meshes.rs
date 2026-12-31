//! What [`crate::whirls`] turns, drawn: a road wheel and a beacon's light.
use std::f32::consts::TAU;

use crate::models::{Finish, Model};
use crate::parts::face;
use crate::prelude::*;
use crate::whirls::Make;

const TYRE: [u8; 3] = [34, 34, 36];
const LETTERING: [u8; 3] = [226, 224, 214];
const RIM: [u8; 3] = [214, 198, 156];
const HOLES: [u8; 3] = [58, 52, 44];
const FLARE: [u8; 3] = [255, 150, 30];

/// Its mesh, about its own middle.
pub fn part(make: Make) -> Model {
    let mut m = Model::default();
    match make {
        Make::Wheel { radius } => wheel(&mut m, radius),
        Make::Beacon { radius } => beacon(&mut m, radius),
    }
    m
}

/// A point `r` from the axle, `t` of the way round, `z` along it.
fn round(t: f32, r: f32, z: f32) -> Vec3 {
    let (sin, cos) = (TAU * t).sin_cos();
    Vec3::new(r * cos, r * sin, z)
}

/// A strip round the axle from one circle (radius, `z`) to the next, seen from `+z` or outside.
fn band(m: &mut Model, colour: [u8; 3], n: usize, [r0, z0]: [f32; 2], [r1, z1]: [f32; 2]) {
    let b = m.round_part(colour);
    b.sheet(1, n, |t, k| {
        round(t, r0 + (r1 - r0) * k, z0 + (z1 - z0) * k)
    });
}

/// A tyre with raised white letters on its wall, over a pale steel wheel with holes round its hub.
fn wheel(m: &mut Model, r: f32) {
    const N: usize = 24;
    let half = 0.3 * r;
    band(m, TYRE, N, [r * 0.9, -half], [r, -half * 0.7]);
    band(m, TYRE, N, [r, -half * 0.7], [r, half * 0.7]);
    band(m, TYRE, N, [r, half * 0.7], [r * 0.9, half]);
    band(m, TYRE, N, [r * 0.9, half], [r * 0.58, half]);
    band(m, RIM, N, [r * 0.58, half], [r * 0.5, half * 0.6]);
    band(m, RIM, N, [r * 0.5, half * 0.6], [r * 0.2, half * 0.8]);
    band(m, RIM, N, [r * 0.2, half * 0.8], [0., half * 0.95]);
    let back: Vec<Vec3> = (0..N)
        .map(|k| round(k as f32 / N as f32, r * 0.9, -half))
        .collect();
    face(m.part(TYRE), &back, Vec3::NEG_Z);
    let patch = |m: &mut Model, colour, at: [f32; 2], reach: [f32; 2], z: f32| {
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| round(at[i], reach[j], z));
        face(m.part(colour), &corners, Vec3::Z);
    };
    // The maker's name, twice round, too small to read.
    for k in (0..18).filter(|k| k % 9 < 6) {
        let t = k as f32 / 18.;
        let reach = [r * 0.68, r * 0.8];
        patch(m, LETTERING, [t, t + 0.032], reach, half + 0.004);
    }
    for k in 0..8 {
        let t = k as f32 / 8.;
        let reach = [r * 0.3, r * 0.43];
        patch(m, HOLES, [t, t + 0.05], reach, half * 0.75 + 0.006);
    }
}

/// The lit side of a beacon: a bright patch round a third of its drum.
fn beacon(m: &mut Model, r: f32) {
    let b = m.finished_part(Finish::Flare, FLARE);
    b.sheet(2, 6, |t, k| {
        let angle = TAU * (t - 0.5) / 3.;
        // It draws in toward the top, as the glass over it does.
        let near = r * (1. - 0.35 * (k - 0.45).max(0.));
        Vec3::new(near * angle.cos(), r * 1.7 * k, -near * angle.sin())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_faces_look_outward() {
        for make in [Make::Wheel { radius: 0.4 }, Make::Beacon { radius: 0.12 }] {
            for [a, b, c] in part(make).triangles() {
                let (mid, faces) = ((a + b + c) / 3., (b - a).cross(c - a));
                let out = match make {
                    // Out from the axle on the tread, along it on the two sides.
                    Make::Wheel { radius } if mid.xy().length() > 0.95 * radius => mid.with_z(0.),
                    Make::Wheel { .. } => Vec3::Z * mid.z,
                    Make::Beacon { .. } => mid.with_y(0.),
                };
                // The strips draw in to nothing at the hub.
                let drawn = faces.length() > 1e-9;
                assert!(!drawn || faces.dot(out) > 0., "{make:?} {mid} {faces}");
            }
        }
    }
}
