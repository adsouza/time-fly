//! Manhattan's bare schist, drawn from a surveyed lattice: each cell broken into smaller faces.

use crate::models::Model;
use crate::parts::face;
use crate::prelude::*;

/// The rock's two greys.
pub const SCHIST: [[u8; 3]; 2] = [[136, 130, 124], [116, 110, 106]];
/// How many faces a cell is broken into along each side.
const N: usize = 3;

/// A few waves over the rock, between about -1 and 1.
pub fn rough(p: Vec3) -> f32 {
    let q = p.xz();
    let wave = |k: f32, a: f32, o: f32| (k * q.dot(Vec2::from_angle(a)) + o).sin();
    0.4 * wave(0.36, 0.5, 1.) + 0.35 * wave(0.71, 2.1, 2.) + 0.25 * wave(1.9, 3.8, 0.4)
}

/// One cell of bare rock, its corners in turn round it. The faces stand out from the measured
/// ground by up to about half a metre, as far as its corners are `free` to move (0 to 1).
pub fn crag(m: &mut Model, quad: &[Vec3; 4], free: [f32; 4]) {
    let at = |u: usize, v: usize| {
        let [u, v] = [u, v].map(|n| n as f32 / N as f32);
        let share = [(1. - u) * (1. - v), u * (1. - v), u * v, (1. - u) * v];
        let p: Vec3 = (0..4).map(|k| quad[k] * share[k]).sum();
        let free: f32 = (0..4).map(|k| free[k] * share[k]).sum();
        let shake = |o: f32| {
            let q = p + Vec3::new(o, 0., 1.7 * o);
            rough(2.3 * q) + 0.4 * rough(3.7 * q)
        };
        p + free * Vec3::new(0.34 * shake(3.), 0.5 * shake(0.), 0.34 * shake(8.))
    };
    for u in 0..N {
        for v in 0..N {
            let ring = [at(u, v), at(u + 1, v), at(u + 1, v + 1), at(u, v + 1)];
            let mid = 0.5 * (ring[0] + ring[2]);
            let tone = SCHIST[usize::from(rough(mid) + 0.5 * rough(3.1 * mid) > 0.15)];
            face(m.part(tone), &[ring[0], ring[1], ring[2]], Vec3::Y);
            face(m.part(tone), &[ring[0], ring[2], ring[3]], Vec3::Y);
        }
    }
}
