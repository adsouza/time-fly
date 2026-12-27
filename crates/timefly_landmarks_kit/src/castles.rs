//! Rock-hewn churches, fortified halls and their courts. All dimensions are metres.
//! Each court, keep, tower or curtain has its own ground seat on sloping sites.
use super::models::Model;
use super::parts::{battered, face, lathe_caps, lathe_sides, round_colliders, solid};
use crate::prelude::*;

pub type Colour = [u8; 3];
pub const STONE: Colour = [154, 144, 123];
pub const PALE: Colour = [224, 215, 184];
pub const WHITE: Colour = [226, 222, 203];
pub const TILE: Colour = [58, 68, 77];
pub const RED: Colour = [157, 65, 45];
pub const GOLD: Colour = [229, 178, 65];

pub fn block(m: &mut Model, c: Colour, p: Vec2, base: f32, top: f32, size: Vec2) {
    solid(
        m,
        c,
        Vec3::new(p.x, (base + top) * 0.5, p.y),
        Vec3::new(size.x, top - base, size.y),
    );
}
pub fn taper(m: &mut Model, c: Colour, p: Vec2, base: f32, top: f32, wide: Vec2, narrow: Vec2) {
    battered(m, c, p, (base, wide), (top, narrow));
}
/// Fit collision to each band; one tall bounding box would block approach to a finial.
/// The sharpest bend (radians) in a turned profile that is still shaded round.
const SMOOTH_BEND: f32 = 0.7;
pub fn round(m: &mut Model, c: Colour, p: Vec2, profile: &[(f32, f32)], n: usize) {
    // Up to eight sides is an octagon (or a far view) and keeps its faces. More make a round
    // solid: shade each run of its profile round. A bend sharper than a dome's own facets (an eave, a
    // cornice, a cone on its drum) starts a new run and stays crisp.
    let climb = |i: usize| {
        let [(a, lo), (b, hi)] = [profile[i], profile[i + 1]];
        (hi - lo).atan2(b - a)
    };
    let round = n > 8;
    let mut start = 0;
    for i in 1..profile.len() {
        if i + 1 == profile.len() || (climb(i) - climb(i - 1)).abs() > SMOOTH_BEND {
            let side = if round { m.round_part(c) } else { m.part(c) };
            lathe_sides(side, p, &profile[start..=i], n, 0.);
            start = i;
        }
    }
    lathe_caps(m.part(c), p, profile, n, 0.);
    round_colliders(m, p, profile);
}
pub fn segment(m: &mut Model, c: Colour, a: Vec2, b: Vec2, lo: f32, hi: f32, width: f32) {
    let delta = b - a;
    let pieces = (delta.length() / 12.).ceil().max(1.) as usize;
    let mut straight = Model::default();
    let mid = (a + b) * 0.5;
    for i in 0..pieces {
        let x = delta.length() * ((i as f32 + 0.5) / pieces as f32 - 0.5);
        block(
            &mut straight,
            c,
            mid + Vec2::X * x,
            lo,
            hi,
            Vec2::new(delta.length() / pieces as f32, width),
        );
    }
    m.extend_turned(straight, mid, delta.y.atan2(delta.x));
}

/// Extrude a convex 2D `(x, y)` cross-section along `z` from `z0` to `z1`.
pub fn section(m: &mut Model, c: Colour, xy: &[Vec2], z0: f32, z1: f32) {
    let geom = m.part(c);
    let at = |v: Vec2, z: f32| Vec3::new(v.x, v.y, z);
    let centre = xy.iter().copied().sum::<Vec2>() / xy.len() as f32;
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        face(geom, &xy.iter().map(|v| at(*v, z)).collect::<Vec<_>>(), out);
    }
    for (&p, &q) in xy.iter().zip(xy.iter().cycle().skip(1)) {
        let out = (p + q) * 0.5 - centre;
        face(
            geom,
            &[at(p, z0), at(q, z0), at(q, z1), at(p, z1)],
            Vec3::new(out.x, out.y, 0.),
        );
    }
}
