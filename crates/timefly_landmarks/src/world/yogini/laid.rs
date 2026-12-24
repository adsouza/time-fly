//! Stone laid block by block, so that a wall two metres high still reads as masonry to a fly a
//! metre off: courses of separate blocks on any face ([`Laid::face`]), and rings of slabs with
//! one section (a plinth moulding, a ledge, a coping; [`sweep`]).
use super::*;
use crate::geometry::Builder;

/// A number from 0 to 1 that is always the same for `seed` and `i`.
pub fn chance(seed: u32, i: usize) -> f32 {
    let mut h = seed
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add((i as u32).wrapping_mul(0x85eb_ca77));
    h = (h ^ (h >> 15)).wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65535.
}

/// A gap in a face: from `u[0]` to `u[1]` along it and `y[0]` to `y[1]` up it.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub u: [f32; 2],
    pub y: [f32; 2],
}

impl Hole {
    pub fn about(u: f32, wide: f32, y: [f32; 2]) -> Self {
        Self {
            u: [u - wide / 2., u + wide / 2.],
            y,
        }
    }
}

/// How a wall is laid.
#[derive(Clone, Copy)]
pub struct Laid<'a> {
    pub tones: [Colour; 3],
    /// The heights of the beds between its courses, from the foot to the top.
    pub beds: &'a [f32],
    /// A block's usual length.
    pub long: f32,
    /// How far a block may stand out of the face.
    pub rough: f32,
    pub deep: f32,
    /// Whether the wall is one block thick, so that the blocks' backs show too.
    pub through: bool,
    /// Whether only the blocks' faces and tops are drawn, on a long wall.
    pub thin: bool,
    pub gap: f32,
    pub seed: u32,
    /// The highest bed that still stands at a place along the wall, once its top has fallen.
    pub fallen: Option<fn(f32) -> f32>,
}

/// What is left of `span` once the holes of the course at `y` are cut from it.
pub fn spans(span: [f32; 2], y: f32, holes: &[Hole]) -> Vec<[f32; 2]> {
    let mut cuts: Vec<[f32; 2]> = holes
        .iter()
        .filter(|h| h.y[0] < y && y < h.y[1])
        .map(|h| h.u)
        .collect();
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut left, mut from) = (Vec::new(), span[0]);
    for [a, b] in cuts {
        if a >= span[1] {
            break;
        }
        if a > from {
            left.push([from, a]);
        }
        from = from.max(b);
    }
    if from < span[1] {
        left.push([from, span[1]]);
    }
    left
}

impl Laid<'_> {
    /// Lays the face from `span[0]` to `span[1]`, less its `holes`. `at` gives the point `u` along
    /// it, at height `y`, `d` out from it.
    pub fn face(
        &self,
        s: &mut Site,
        span: [f32; 2],
        holes: &[Hole],
        at: impl Fn(f32, f32, f32) -> Vec3,
    ) {
        let mut drawn: [Builder; 3] = Default::default();
        let long = self.long * s.steps(1, 3, 8) as f32;
        let mut k = 0;
        for bed in self.beds.windows(2) {
            let (lo, hi) = (bed[0], bed[1]);
            for [a, b] in spans(span, (lo + hi) / 2., holes) {
                let n = ((b - a) / long).round().max(1.) as usize;
                let cut = |i: usize, k: usize| {
                    let sway = if i == 0 || i == n {
                        0.
                    } else {
                        (chance(self.seed, k + i) - 0.5) * 0.5
                    };
                    a + (b - a) * (i as f32 + sway) / n as f32
                };
                for i in 0..n {
                    let u = [cut(i, k), cut(i + 1, k)];
                    let luck = chance(self.seed + 7, k + i);
                    if self.fallen.is_some_and(|top| hi > top((u[0] + u[1]) / 2.)) {
                        continue;
                    }
                    let out = self.rough * chance(self.seed + 3, k + i);
                    let g = if s.full() { self.gap / 2. } else { 0. };
                    self.block(
                        &mut drawn[(luck * 2.99) as usize],
                        [u[0] + g, u[1] - g],
                        [lo + g, hi - g],
                        out,
                        &at,
                    );
                }
                k += n + 1;
            }
        }
        for (b, c) in drawn.iter().zip(self.tones) {
            s.m.part(c).append_shifted(b, Vec3::ZERO);
        }
    }

    fn block(
        &self,
        b: &mut Builder,
        [u0, u1]: [f32; 2],
        [y0, y1]: [f32; 2],
        out: f32,
        at: &impl Fn(f32, f32, f32) -> Vec3,
    ) {
        let ring = |d: f32| [at(u0, y0, d), at(u1, y0, d), at(u1, y1, d), at(u0, y1, d)];
        let (front, back) = (ring(out), ring(-self.deep));
        let mid = front.iter().chain(&back).sum::<Vec3>() / 8.;
        for side in [front, back].iter().take(1 + usize::from(self.through)) {
            face(b, side, side.iter().sum::<Vec3>() / 4. - mid);
        }
        for i in 0..4 {
            if self.thin && i != 2 {
                continue;
            }
            let j = (i + 1) % 4;
            let side = [front[i], front[j], back[j], back[i]];
            face(b, &side, side.iter().sum::<Vec3>() / 4. - mid);
        }
    }
}

/// A ring of slabs about the origin, each with the convex `section` of (radius, height) points,
/// from angle `arc[0]` to `arc[1]` and about `long` metres long.
pub fn sweep(s: &mut Site, tones: [Colour; 3], section: &[[f32; 2]], arc: [f32; 2], long: f32) {
    let reach = section.iter().fold(0_f32, |r, p| r.max(p[0]));
    let long = long * s.steps(1, 2, 4) as f32;
    let n = ((arc[1] - arc[0]) * reach / long).round().max(1.) as usize;
    let gap = if s.full() { 0.006 / reach } else { 0. };
    let mid = section.iter().map(|p| Vec2::from(*p)).sum::<Vec2>() / section.len() as f32;
    for i in 0..n {
        let turn = |t: f32| Vec2::from_angle(arc[0] + (arc[1] - arc[0]) * t / n as f32);
        let ends = [turn(i as f32), turn(i as f32 + 1.)];
        let ends = [
            Vec2::from_angle(gap).rotate(ends[0]),
            Vec2::from_angle(-gap).rotate(ends[1]),
        ];
        let at = |k: usize, e: usize| point(ends[e] * section[k][0], section[k][1]);
        let along = point(ends[1] - ends[0], 0.);
        let b =
            s.m.part(tones[(chance(section.len() as u32, i) * 2.99) as usize]);
        for (e, out) in [(0, -along), (1, along)] {
            let cap: Vec<Vec3> = (0..section.len()).map(|k| at(k, e)).collect();
            face(b, &cap, out);
        }
        let half = (ends[0] + ends[1]).normalize();
        for k in 0..section.len() {
            let j = (k + 1) % section.len();
            let edge = Vec2::from(section[j]) - Vec2::from(section[k]);
            let mut out = Vec2::new(edge.y, -edge.x);
            if out.dot(Vec2::from(section[k]) - mid) < 0. {
                out = -out;
            }
            face(
                b,
                &[at(k, 0), at(j, 0), at(j, 1), at(k, 1)],
                point(half * out.x, out.y),
            );
        }
    }
}

/// Boxes that stop the fly along the ring between radii `r`, turned to follow it.
pub fn hold(s: &mut Site, r: [f32; 2], arc: [f32; 2], y: [f32; 2]) {
    let n = ((arc[1] - arc[0]) * r[1] / 0.75).ceil() as usize;
    let half = (arc[1] - arc[0]) / n as f32 / 2.;
    for i in 0..n {
        let a = arc[0] + half * (2 * i + 1) as f32;
        let mid = Vec2::from_angle(a) * (r[0] + r[1]) / 2.;
        s.m.colliders.push(crate::models::Collider {
            shell: None,
            yaw: -a,
            centre: point(mid, (y[0] + y[1]) / 2.),
            half: Vec3::new(r[1] - r[0], y[1] - y[0], 2. * r[1] * half.tan()) / 2.,
        });
    }
}

/// A plain ring behind the blocks: what shows as dark in the joints.
pub fn core(s: &mut Site, c: Colour, r: [f32; 2], arc: [f32; 2], y: [f32; 2]) {
    let section = [[r[0], y[0]], [r[1], y[0]], [r[1], y[1]], [r[0], y[1]]];
    sweep(s, [c; 3], &section, arc, 0.7);
}
