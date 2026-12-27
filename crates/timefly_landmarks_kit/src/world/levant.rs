//! Shared Levant helpers (`reach`, `strewn`, `acre::palm`, `nativity::pitched`).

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

pub mod acre {
    use super::super::greek::TIMBER;
    use super::super::persia::LEAF;
    use super::super::*;

    /// A date palm: a bare stem under a head of long leaves.
    pub fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
        let foot = point(p, lo);
        let head = foot + Vec3::new(0.3, h, 0.2);
        s.beam(TIMBER, foot, head, 0.17);
        let n = s.steps(11, 7, 5);
        for i in 0..n {
            let way = radial(i, n);
            let (mid, tip) = (head + point(way * 1.4, 0.7), head + point(way * 2.9, -0.9));
            let side = point(way.perp(), 0.) * 0.34;
            for up in [Vec3::Y, Vec3::NEG_Y] {
                face(
                    s.m.part(LEAF),
                    &[head - side, head + side, mid + side, mid - side],
                    up,
                );
                face(s.m.part(LEAF), &[mid - side, mid + side, tip], up);
            }
        }
        s.m.collide(head, Vec3::new(2.6, 1.2, 2.6));
    }
}

pub mod nativity {
    use super::super::greek::TIMBER;
    use super::super::*;

    /// Two slopes from a ridge along `x` at `ridge` down to `eaves`, thin enough to stand under.
    pub fn pitched(
        s: &mut Site,
        c: Colour,
        [x0, x1]: [f32; 2],
        z: f32,
        half: f32,
        [eaves, ridge]: [f32; 2],
    ) {
        let n = 4;
        for side in [-1., 1.] {
            let at = |t: f32, y: f32| (z + side * half * t, y);
            let ((za, ya), (zb, yb)) = (at(0., ridge), at(1., eaves));
            for (y, up) in [(0., Vec3::Y), (-0.35, Vec3::NEG_Y)] {
                let quad = [
                    Vec3::new(x0, ya + y, za),
                    Vec3::new(x1, ya + y, za),
                    Vec3::new(x1, yb + y, zb),
                    Vec3::new(x0, yb + y, zb),
                ];
                face(s.m.part(if y < 0. { TIMBER } else { c }), &quad, up);
            }
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let y = ridge + (eaves - ridge) * t;
                let size = Vec3::new(x1 - x0, 0.7 + (ridge - eaves) / n as f32, half / n as f32);
                s.m.collide(
                    Vec3::new(0.5 * (x0 + x1), y - 0.3, z + side * half * t),
                    size,
                );
            }
        }
        for x in [x0 + 0.1, x1 - 0.1] {
            for d in [Vec3::X, Vec3::NEG_X] {
                let gable = [
                    Vec3::new(x, eaves, z - half),
                    Vec3::new(x, ridge - 0.1, z),
                    Vec3::new(x, eaves, z + half),
                ];
                face(s.m.part(STONE), &gable, d);
            }
        }
    }
}
