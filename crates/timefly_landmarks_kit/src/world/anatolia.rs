//! Shared Anatolian helpers: arches, mound profiles, and `Site` placement/relief methods.

use super::*;
use crate::parts::triangulate;

/// A flat roof of beams, reeds and trodden clay.
pub const ROOF: Colour = [186, 166, 128];

/// The height of a mound's `profile` at radius `r`.
pub fn on(profile: &[(f32, f32)], r: f32) -> f32 {
    for w in profile.windows(2) {
        let [(a, lo), (b, hi)] = [w[0], w[1]];
        if (b..=a).contains(&r) && a > b {
            return lo + (hi - lo) * (a - r) / (a - b);
        }
    }
    0.
}

/// An arched opening `w` wide and `h` high, round or pointed, in `n` pieces a side.
pub fn arch(w: f32, h: f32, pointed: bool, n: usize) -> Vec<Vec2> {
    let half = 0.5 * w;
    // A pointed arch is two arcs, each centred past the middle.
    let past = if pointed { 0.45 * half } else { 0. };
    let r = half + past;
    let top = (r * r - past * past).sqrt();
    let foot = h - top;
    let turn = (top / r).asin();
    let mut line = vec![Vec2::new(half, 0.)];
    line.extend((0..n).map(|i| {
        let (sin, cos) = (turn * i as f32 / n as f32).sin_cos();
        Vec2::new(r * cos - past, foot + r * sin)
    }));
    line.push(Vec2::new(0., h));
    let other: Vec<_> = line[..=n]
        .iter()
        .rev()
        .map(|p| Vec2::new(-p.x, p.y))
        .collect();
    line.extend(other);
    line
}

impl Site<'_> {
    pub fn figure(&mut self, c: Colour, p: Vec2, lo: f32, h: f32) {
        let r = 0.15 * h;
        self.roundel(
            c,
            p.into(),
            &[
                (r, lo),
                (0.72 * r, lo + 0.5 * h),
                (r, lo + 0.76 * h),
                (0.34 * r, lo + 0.84 * h),
                (0.46 * r, lo + 0.92 * h),
                (0., lo + h),
            ],
        );
    }

    pub fn gable(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, rise: f32) {
        self.taper(c, [x, z, l, w], lo, lo + rise, [l, 0.05]);
    }

    pub fn placed(&mut self, at: Vec2, yaw: f32, f: impl FnOnce(&mut Self)) {
        let before = std::mem::take(&mut self.m);
        f(self);
        let laid = std::mem::replace(&mut self.m, before);
        self.m.extend_placed(laid, at, yaw);
    }

    /// Solid ground up to `height` over a floor `half` each way, in columns `cell` wide.
    pub fn heap(&mut self, half: Vec2, cell: f32, height: impl Fn(Vec2) -> f32) {
        let n = (half / cell).ceil();
        for i in 0..2 * n.x as usize {
            for k in 0..2 * n.y as usize {
                let p = (Vec2::new(i as f32, k as f32) + 0.5 - n) * cell;
                let y = height(p);
                if y > 0.3 {
                    self.m.collide(point(p, 0.5 * y), Vec3::new(cell, y, cell));
                }
            }
        }
    }

    pub fn relief(&mut self, c: Colour, at: Vec3, out: Vec2, outline: &[Vec2], deep: f32) {
        let across = point(out.perp(), 0.);
        let out = point(out, 0.);
        let lay = |p: Vec2, d: f32| at + across * p.x + Vec3::Y * p.y + out * d;
        let part = self.m.part(c);
        for t in triangulate(outline) {
            face(part, &t.map(|i| lay(outline[i], deep)), out);
        }
        let mid = outline.iter().sum::<Vec2>() / outline.len() as f32;
        for (i, &a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let side = (a + b) * 0.5 - mid;
            let quad = [lay(a, 0.), lay(b, 0.), lay(b, deep), lay(a, deep)];
            let mut away = (b - a).perp();
            if away.dot(side) < 0. {
                away = -away;
            }
            face(part, &quad, across * away.x + Vec3::Y * away.y);
        }
    }
}
