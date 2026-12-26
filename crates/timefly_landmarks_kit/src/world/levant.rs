//! Shared Levant helpers (`reach`, `strewn`).

use super::greek::order::spread;
use super::*;

/// How far out from the origin `outline` lies toward `way`.
pub fn reach(outline: &[Vec2], way: Vec2) -> f32 {
    let mut far = 0_f32;
    for (i, &a) in outline.iter().enumerate() {
        let edge = outline[(i + 1) % outline.len()] - a;
        let across = way.perp_dot(edge);
        if across.abs() < 1e-6 {
            continue;
        }
        let (along, out) = (a.perp_dot(way) / across, a.perp_dot(edge) / across);
        if (0. ..=1.).contains(&along) && out > 0. {
            far = far.max(out);
        }
    }
    far
}

impl Site<'_> {
    pub fn strewn(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, n: usize, size: f32) {
        for i in 0..n {
            let k = size * (0.5 + spread(i * 3 + 11));
            let p = Vec2::new(
                x + (l - 2. * k) * (spread(i * 5 + 1) - 0.5),
                z + (w - 2. * k) * (spread(i * 7 + 2) - 0.5),
            );
            let hi = (lo + k * (0.4 + 0.7 * spread(i + 40))).max(0.62);
            let cap = [0.8 * k, 0.6 * k];
            self.taper(c, [p.x, p.y, 1.3 * k, k], lo, hi, cap);
        }
    }
}
