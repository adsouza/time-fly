//! The climbable wooden fish of New York's newest playgrounds, both built by Monstrum of
//! Copenhagen: the two sturgeons of Pier 26 ([`sturgeons`]) and the pipefish of Chelsea Waterside
//! Park ([`pipefish`]).
//!
//! A fish is a [`Hull`]: rings of planks round a spine that bends as it goes. Nothing fills it, so
//! the fly can go in at the door, along the ribs and out by the slide.
use super::*;
use crate::geometry::Builder;
use std::collections::BTreeMap;

mod hull;
mod pipefish;
mod sturgeons;

use hull::{Hull, Planking, station};

/// The rubber ground both fish stand on (m).
const GROUND: f32 = 0.6;
/// How far a patch of another colour lies over the ground, clear of flicker (m).
const PATCH_M: f32 = 0.03;

const REED: Colour = [138, 196, 56];
const DARK_REED: Colour = [56, 124, 70];
const ROPE: Colour = [34, 34, 36];
const STEEL: Colour = [168, 174, 178];
const RUBBER: Colour = [44, 45, 48];

pub fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "newyorkcity-pier-26-sturgeons" => sturgeons::sturgeons(s),
        "newyorkcity-chelsea-pipefish" => pipefish::pipefish(s),
        _ => return None,
    }
    Some(())
}

/// The planks of each colour, gathered so that a colour stays one part.
#[derive(Default)]
struct Paints(BTreeMap<Colour, Builder>);

impl Paints {
    /// A thin board seen from both sides.
    fn board(&mut self, c: Colour, [a, b, d, e]: [Vec3; 4]) {
        let part = self.0.entry(c).or_default();
        for tri in [[a, b, d], [a, d, e]] {
            if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length_squared() > 1e-10 {
                part.add(&tri, &[[0, 1, 2], [2, 1, 0]]);
            }
        }
    }
    /// A convex plate `thick` metres through.
    fn plate(&mut self, c: Colour, outline: &[Vec3], thick: f32) {
        let normal = (outline[1] - outline[0])
            .cross(outline[2] - outline[0])
            .normalize_or_zero();
        let part = self.0.entry(c).or_default();
        let half = normal * 0.5 * thick;
        let moved = |by: Vec3| outline.iter().map(|p| *p + by).collect::<Vec<_>>();
        face(part, &moved(half), normal);
        face(part, &moved(-half), -normal);
        let mid = outline.iter().sum::<Vec3>() / outline.len() as f32;
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let out = (*a + b) / 2. - mid;
            face(part, &[*a - half, b - half, b + half, *a + half], out);
        }
    }
    /// A climbing net hung from its four corners, with so many meshes along and across.
    fn net(&mut self, [a, b, d, e]: [Vec3; 4], [along, across]: [usize; 2]) {
        let part = self.0.entry(ROPE).or_default();
        let at = |u: f32, v: f32| a.lerp(b, u).lerp(e.lerp(d, u), v);
        for i in 0..=along {
            let u = i as f32 / along as f32;
            wire(part, at(u, 0.), at(u, 1.), 0.03);
        }
        for i in 0..=across {
            let v = i as f32 / across as f32;
            wire(part, at(0., v), at(1., v), 0.03);
        }
    }
    fn lay(self, s: &mut Site) {
        for (c, part) in self.0 {
            *s.m.part(c) = part;
        }
    }
}

/// A number from 0 to 1 fixed by where it is asked for.
pub(super) fn chance(a: usize, b: usize) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xffff) as f32 / 65_535.
}

/// Which of the `run` planks long pieces of a `row` the plank in column `col` belongs to, as a
/// chance: neighbours along a row share their colour, rows break their pieces in different places.
fn dash(row: usize, col: usize, run: usize) -> f32 {
    chance(row, (col + row * 7 % run) / run)
}

/// A closed line drawn round through `through`, with so many points from one to the next.
pub(super) fn curved(through: &[Vec2], points: usize) -> Vec<Vec2> {
    let n = through.len();
    (0..n * points)
        .map(|k| {
            let (i, t) = (k / points, (k % points) as f32 / points as f32);
            let [a, b, c, d] = [n - 1, 0, 1, 2].map(|j| through[(i + j) % n]);
            0.5 * (2. * b
                + (c - a) * t
                + (2. * a - 5. * b + 4. * c - d) * t * t
                + (3. * b - a - 3. * c + d) * t * t * t)
        })
        .collect()
}

/// `p`, or the nearest place inside `outline` if it lies outside.
fn kept_in(p: Vec2, outline: &[Vec2]) -> Vec2 {
    let edges = || (0..outline.len()).map(|i| (outline[i], outline[(i + 1) % outline.len()]));
    let crossed = edges()
        .filter(|(a, b)| (a.y > p.y) != (b.y > p.y))
        .filter(|(a, b)| p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x))
        .count();
    if crossed % 2 == 1 {
        return p;
    }
    edges()
        .map(|(a, b)| a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.))
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        .unwrap_or(p)
}

impl Site<'_> {
    /// One length of a low wall to sit on.
    fn bench(&mut self, c: Colour, [a, b]: [Vec2; 2]) {
        let top = GROUND + 0.45;
        let [end, side] = [b - a, (b - a).perp()].map(|way| way.normalize() * 0.22);
        let ring = [
            a - end - side,
            b + end - side,
            b + end + side,
            a - end + side,
        ];
        prism(self.m.part(c), &ring, GROUND, top, false);
        let span = (b - a).abs() + 2. * (end.abs() + side.abs());
        self.m.collide(
            point((a + b) / 2., (GROUND + top) / 2.),
            Vec3::new(span.x, top - GROUND, span.y),
        );
    }
    /// A ball sunk to its middle in the ground at `at`.
    fn half_ball(&mut self, c: Colour, at: Vec3, r: f32) {
        let (rows, sides) = (self.steps(4, 2, 1), self.steps(12, 8, 5));
        let on = |i: usize, k: usize| {
            let (up, out) = (0.25 * TAU * i as f32 / rows as f32).sin_cos();
            at + point(radial(k, sides) * out, up) * r
        };
        let part = self.m.smooth_part(c);
        for i in 0..rows {
            for k in 0..sides {
                let patch = [on(i, k), on(i, k + 1), on(i + 1, k + 1), on(i + 1, k)];
                face(part, &patch, patch[0] + patch[2] - 2. * at);
            }
        }
        self.m
            .collide(at + Vec3::Y * 0.45 * r, Vec3::new(1.6, 0.9, 1.6) * r);
    }
    /// A patch of ground of one colour, `layer` patches over the first.
    fn rubber(&mut self, c: Colour, outline: &[Vec2], layer: usize) {
        let y = GROUND + PATCH_M * layer as f32;
        prism(self.m.part(c), outline, GROUND - 0.1, y, false);
    }
    /// Slanting green posts, each `[x, z, height]`, as reeds stand in a river's edge.
    fn reeds(&mut self, posts: impl IntoIterator<Item = [f32; 3]>) {
        for (i, [x, z, high]) in posts.into_iter().enumerate() {
            let lean = Vec2::new(chance(i, 1) - 0.5, chance(i, 2) - 0.5) * 0.24 * high;
            let c = if chance(i, 3) < 0.4 { DARK_REED } else { REED };
            let foot = Vec3::new(x, GROUND - 0.1, z);
            let head = foot + Vec3::new(lean.x, high, lean.y);
            self.beam(c, foot, head, 0.1);
        }
    }
}

#[cfg(test)]
mod tests;
