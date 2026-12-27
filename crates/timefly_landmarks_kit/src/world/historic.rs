//! Shared helpers for dated historic town ensembles across regions.

use super::*;

pub const SAND: Colour = [206, 175, 127];
pub const LIME: Colour = [229, 220, 193];
pub const WOOD: Colour = [101, 60, 38];
pub const GOLD: Colour = [227, 169, 58];
pub const SHADE: Colour = [54, 42, 34];

/// Four separate wings leave the court open, including for collision.
pub fn court(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], depth: f32, base: f32, top: f32) {
    for sign in [-1., 1.] {
        s.block(c, [x, z + sign * (w - depth) * 0.5, l, depth], base, top);
        s.block(
            c,
            [x + sign * (l - depth) * 0.5, z, depth, w - 2. * depth],
            base,
            top,
        );
    }
}

pub fn dome(s: &mut Site, c: Colour, p: [f32; 2], base: f32, r: f32) {
    s.turn(
        c,
        p,
        &[
            (r, base),
            (r, base + 0.22 * r),
            (r * 0.85, base + 0.6 * r),
            (r * 0.52, base + 0.86 * r),
            (0., base + r),
        ],
    );
}

/// A tiled hip roof with a raised ridge parallel to the frontage.
pub fn hip(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(c, [x, z, l, w], lo, hi, [l * 0.74, 0.45]);
        if s.near() {
            s.block(c, [x, z, l * 0.8, 0.6], hi - 0.15, hi + 0.2);
        }
    });
}

/// Veranda floor and a row of slender posts. Leave the gallery itself clear.
pub fn gallery(s: &mut Site, c: Colour, [x, z, l, d]: [f32; 4], y: f32, h: f32, n: usize) {
    s.block(
        c,
        [x, z, l, d],
        y,
        (y + 0.35).max(crate::models::GROUND_TOP_M),
    );
    for i in 0..=n {
        let u = (i as f32 / n as f32 - 0.5) * (l - 0.6);
        s.block(c, [x + u, z + d * 0.4, 0.45, 0.45], y, y + h);
    }
    if s.near() {
        s.block(c, [x, z + d * 0.4, l, 0.2], y + 1., y + 1.25);
    }
}
