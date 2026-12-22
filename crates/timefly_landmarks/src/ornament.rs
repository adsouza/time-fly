//! Painted, tiled and gilded surfaces for the inside of a hall, as coloured facets rather than
//! pictures: patterned linings for domes, vaults and ceilings, and flat figures on a wall. They
//! are drawn just clear of the solid behind them and carry no colliders of their own.

use crate::prelude::*;

use super::models::Model;
use super::parts::{face, triangulate};

/// A quarter of a lining's cell, between its middle and one of its sides. Opposite quarters of
/// neighbouring cells meet in lozenges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Quarter {
    /// Toward the lining's foot (`v` = 0) and its head.
    Foot,
    Head,
    /// Toward the cell before and the one after, round the lining.
    Back,
    On,
}

/// Which side of a lining is painted: the one that looks toward a point, or away from it.
#[derive(Clone, Copy)]
pub(super) enum Faces {
    Toward(Vec3),
    Away(Vec3),
}

/// Lines a surface `at(u, v)` (`u` round it and `v` up it, both 0 to 1) in `cells` round and up,
/// each quarter in the colour `paint(round, up, quarter)` gives.
pub(super) fn lining(
    m: &mut Model,
    cells: [usize; 2],
    at: &dyn Fn(f32, f32) -> Vec3,
    faces: Faces,
    paint: &dyn Fn(usize, usize, Quarter) -> [u8; 3],
) {
    let [n, rows] = cells;
    let p = |i: usize, j: usize| at(i as f32 / n as f32, j as f32 / rows as f32);
    let mut facets = Facets::default();
    let out = |mid: Vec3| match faces {
        Faces::Toward(p) => p - mid,
        Faces::Away(p) => mid - p,
    };
    for j in 0..rows {
        for i in 0..n {
            let q = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
            let mid = 0.25 * (q[0] + q[1] + q[2] + q[3]);
            let quarters = [Quarter::Foot, Quarter::On, Quarter::Head, Quarter::Back];
            for (k, quarter) in quarters.into_iter().enumerate() {
                let t = [q[k], q[(k + 1) % 4], mid];
                if (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-5 {
                    facets.push(paint(i, j, quarter), t.to_vec(), out(mid));
                }
            }
        }
    }
    facets.draw(m);
}

/// Faces of many colours, drawn as one part for each colour.
#[derive(Default)]
pub(super) struct Facets(Vec<Facet>);

/// A face's colour, its corners and the way it looks.
type Facet = ([u8; 3], Vec<Vec3>, Vec3);

impl Facets {
    pub(super) fn push(&mut self, colour: [u8; 3], points: Vec<Vec3>, out: Vec3) {
        self.0.push((colour, points, out));
    }

    /// Draw them all as panes of one glass, the first one's colour.
    pub(super) fn glaze(self, m: &mut Model) {
        if let Some(first) = self.0.first() {
            let b = m.glass_part(first.0);
            for (_, points, out) in &self.0 {
                face(b, points, *out);
            }
        }
    }

    pub(super) fn draw(mut self, m: &mut Model) {
        self.0.sort_by_key(|f| f.0);
        for group in self.0.chunk_by(|a, b| a.0 == b.0) {
            let b = m.part(group[0].0);
            for (_, points, out) in group {
                face(b, points, *out);
            }
        }
    }
}

/// A ceiling, wall or floor panel for flat ornament: a point on it and its two directions, which
/// face the eye when `right` × `up` does.
#[derive(Clone, Copy, Debug)]
pub(super) struct Panel {
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Panel {
    /// A wall's panel about `at`, looking out along `out`.
    pub(super) fn wall(at: Vec3, out: Vec3) -> Self {
        Self {
            at,
            right: Vec3::Y.cross(out),
            up: Vec3::Y,
        }
    }

    /// A ceiling's panel about `at`, looking down, with `up` the head of its pictures.
    pub(super) fn ceiling(at: Vec3, up: Vec3) -> Self {
        Self {
            at,
            right: Vec3::Y.cross(up),
            up,
        }
    }

    /// A floor's panel about `at`, looking up, with `up` the head of its pictures.
    pub(super) fn floor(at: Vec3, up: Vec3) -> Self {
        Self {
            at,
            right: up.cross(Vec3::Y),
            up,
        }
    }

    pub(super) fn point(&self, p: Vec2) -> Vec3 {
        self.at + self.right * p.x + self.up * p.y
    }

    /// The panel moved by `by` over itself and scaled.
    pub(super) fn placed(&self, by: Vec2, scale: f32) -> Self {
        Self {
            at: self.point(by),
            right: self.right * scale,
            up: self.up * scale,
        }
    }

    /// The simple polygon `outline`, painted `lift` metres off the wall. A mirrored outline is
    /// the same to it as one the right way round.
    pub(super) fn paint(&self, m: &mut Model, colour: [u8; 3], lift: f32, outline: &[Vec2]) {
        let out = self.right.cross(self.up).normalize();
        let area: f32 = (0..outline.len())
            .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
            .sum();
        let ring: Vec<Vec2> = if area < 0.0 {
            outline.iter().rev().copied().collect()
        } else {
            outline.to_vec()
        };
        for t in triangulate(&ring) {
            let pts = t.map(|k| self.point(ring[k]) + out * lift);
            face(m.part(colour), &pts, out);
        }
    }

    /// The rectangle from `lo` to `hi`.
    pub(super) fn fill(&self, m: &mut Model, colour: [u8; 3], lift: f32, lo: Vec2, hi: Vec2) {
        let ring = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
        self.paint(m, colour, lift, &ring);
    }

    /// The rectangle from `lo` to `hi` lined with tiles about `cell` metres across, each quarter
    /// in the colour `paint` gives ([`lining`]).
    pub(super) fn tiles(
        &self,
        m: &mut Model,
        [lo, hi]: [Vec2; 2],
        cell: f32,
        paint: &dyn Fn(usize, usize, Quarter) -> [u8; 3],
    ) {
        let size = hi - lo;
        let n = (size / cell).round().max(Vec2::ONE);
        let out = self.right.cross(self.up).normalize();
        let at = |u: f32, w: f32| self.point(lo + size * Vec2::new(u, w)) + out * 0.03;
        let front = self.point(0.5 * (lo + hi)) + out * 1000.0;
        let cells = [n.x as usize, n.y as usize];
        lining(m, cells, &at, Faces::Toward(front), paint);
    }

    /// A star or flower of `points` points about `c`, its points at `r[1]` and the notches
    /// between them at `r[0]`; a disc when the two are equal.
    pub(super) fn star(
        &self,
        m: &mut Model,
        colour: [u8; 3],
        lift: f32,
        c: Vec2,
        r: [f32; 2],
        points: usize,
    ) {
        let ring: Vec<Vec2> = (0..2 * points)
            .map(|k| {
                let turn = std::f32::consts::PI * (k as f32 / points as f32 + 0.5);
                c + Vec2::from_angle(turn) * r[1 - k % 2]
            })
            .collect();
        self.paint(m, colour, lift, &ring);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(m: &Model) -> f32 {
        m.triangles()
            .map(|[a, b, c]| 0.5 * (b - a).cross(c - a).length())
            .sum()
    }

    #[test]
    fn a_lining_covers_its_surface_and_faces_the_room() {
        let mut m = Model::default();
        let round = |u: f32, v: f32| {
            let r = Vec2::from_angle(std::f32::consts::TAU * u) * 5.0;
            Vec3::new(r.x, 4.0 * v, r.y)
        };
        lining(
            &mut m,
            [48, 3],
            &round,
            Faces::Toward(Vec3::Y * 2.0),
            &|i, _, q| [i as u8 % 2, u8::from(q == Quarter::Foot), 3],
        );
        assert!((area(&m) - std::f32::consts::TAU * 5.0 * 4.0).abs() < 0.5);
        for [a, b, c] in m.triangles() {
            let out = (b - a).cross(c - a);
            assert!(out.dot(Vec3::Y * 2.0 - a) > 0.0, "{a} faces out");
        }
    }

    #[test]
    fn walls_ceilings_and_floors_look_into_their_room() {
        let out = |p: Panel| p.right.cross(p.up);
        assert_eq!(out(Panel::wall(Vec3::ZERO, Vec3::NEG_X)), Vec3::NEG_X);
        assert_eq!(out(Panel::ceiling(Vec3::ZERO, Vec3::Z)), Vec3::NEG_Y);
        assert_eq!(out(Panel::floor(Vec3::ZERO, Vec3::X)), Vec3::Y);
    }

    #[test]
    fn a_panel_paints_either_way_round_and_faces_out() {
        let panel = Panel {
            at: Vec3::new(1.0, 2.0, 3.0),
            right: Vec3::X,
            up: Vec3::Y,
        };
        let bent = [[0.0, 0.0], [3.0, 0.0], [3.0, 3.0], [2.0, 1.0]].map(Vec2::from);
        for ring in [bent.to_vec(), bent.iter().rev().copied().collect()] {
            let mut m = Model::default();
            panel.paint(&mut m, [1, 2, 3], 0.1, &ring);
            assert!((area(&m) - 3.0).abs() < 1e-4, "{}", area(&m));
            for t in m.triangles() {
                assert!((t[1] - t[0]).cross(t[2] - t[0]).z > 0.0);
                assert!((t[0].z - 3.1).abs() < 1e-4);
            }
        }
        let mut m = Model::default();
        panel.star(&mut m, [1, 2, 3], 0.1, Vec2::ZERO, [1.0, 1.0], 16);
        assert!((area(&m) - std::f32::consts::PI).abs() < 0.03);
    }
}
