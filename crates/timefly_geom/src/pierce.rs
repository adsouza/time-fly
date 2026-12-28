//! Holes cut through a finished mesh: a road or a sidewalk opened over a stair.
use crate::Builder;
use bevy_math::prelude::*;

/// A four-sided hole through everything between two heights.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    /// Its corners in plan (x, z), in order round it.
    pub corners: [Vec2; 4],
    /// The heights (m) between which it cuts.
    pub low: f32,
    pub high: f32,
}

/// Twice the signed area of `ring`.
fn turn(ring: &[Vec2; 4]) -> f32 {
    (0..4).map(|i| ring[i].perp_dot(ring[(i + 1) % 4])).sum()
}

/// The parts of the flat convex `face` on either side of the upright plane over the line from
/// `a` to `b`: outside the hole, then inside it.
fn split(face: &[Vec3], a: Vec2, b: Vec2) -> (Vec<Vec3>, Vec<Vec3>) {
    let dir = b - a;
    let side = |p: Vec3| dir.perp_dot(p.xz() - a);
    let (mut out, mut inside) = (Vec::new(), Vec::new());
    for (i, &p) in face.iter().enumerate() {
        let q = face[(i + 1) % face.len()];
        let (sp, sq) = (side(p), side(q));
        if sp <= 0.0 {
            out.push(p);
        }
        if sp >= 0.0 {
            inside.push(p);
        }
        if sp * sq < 0.0 {
            let m = p.lerp(q, sp / (sp - sq));
            out.push(m);
            inside.push(m);
        }
    }
    (out, inside)
}

fn area(face: &[Vec3]) -> f32 {
    let twice: Vec3 = (2..face.len())
        .map(|i| (face[i - 1] - face[0]).cross(face[i] - face[0]))
        .sum();
    twice.length() / 2.0
}

impl Hole {
    /// What is left of the flat convex `face` outside the hole, in convex pieces wound as it is.
    /// `None` if the hole misses it.
    pub fn cut(&self, face: &[Vec3]) -> Option<Vec<Vec<Vec3>>> {
        const LEAST_M2: f32 = 1e-4;
        let heights = face.iter().map(|p| p.y);
        if heights.clone().fold(f32::INFINITY, f32::min) > self.high
            || heights.fold(f32::NEG_INFINITY, f32::max) < self.low
        {
            return None;
        }
        let mut ring = self.corners;
        if turn(&ring) < 0.0 {
            ring.reverse();
        }
        let mut rest = face.to_vec();
        let mut pieces = Vec::new();
        for i in 0..4 {
            let (out, inside) = split(&rest, ring[i], ring[(i + 1) % 4]);
            if area(&out) > LEAST_M2 {
                pieces.push(out);
            }
            rest = inside;
            if area(&rest) <= LEAST_M2 {
                return None;
            }
        }
        Some(pieces)
    }
}

impl Builder {
    /// Cuts `holes` through its faces.
    pub fn pierce(&mut self, holes: &[Hole]) {
        for hole in holes {
            let lo = hole.corners.iter().copied().reduce(Vec2::min);
            let hi = hole.corners.iter().copied().reduce(Vec2::max);
            let (Some(lo), Some(hi)) = (lo, hi) else {
                continue;
            };
            let mut kept = Vec::with_capacity(self.triangles.len());
            for t in std::mem::take(&mut self.triangles) {
                let face = t.map(|i| self.positions[i]);
                let [a, b, c] = face.map(|p| p.xz());
                let near = a.min(b).min(c).cmple(hi).all() && a.max(b).max(c).cmpge(lo).all();
                let Some(pieces) = near.then(|| hole.cut(&face)).flatten() else {
                    kept.push(t);
                    continue;
                };
                for piece in pieces {
                    let base = self.positions.len();
                    self.positions.extend_from_slice(&piece);
                    kept.extend((2..piece.len()).map(|i| [base, base + i - 1, base + i]));
                }
            }
            self.triangles = kept;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hole(half: f32) -> Hole {
        Hole {
            corners: [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(x, y)| Vec2::new(x, y)),
            low: -1.0,
            high: 1.0,
        }
    }

    fn slab(size: f32, y: f32) -> Builder {
        let mut b = Builder::default();
        b.cuboid(Vec3::Y * y, Vec3::new(size, 0.2, size), Quat::IDENTITY);
        b
    }

    fn total(b: &Builder) -> f32 {
        b.faces().map(|f| area(&f)).sum()
    }

    #[test]
    fn a_hole_opens_a_slab_and_leaves_the_rest_facing_as_it_did() {
        let mut b = slab(4.0, 0.0);
        let up = |b: &Builder| -> f32 {
            b.faces()
                .map(|[p, q, r]| (q - p).cross(r - p).y / 2.0)
                .filter(|a| *a > 0.0)
                .sum()
        };
        b.pierce(&[hole(1.0)]);
        assert!((up(&b) - 12.0).abs() < 1e-3, "{}", up(&b));
        // Its sides stand; its top and bottom each lose the hole.
        assert!((total(&b) - (2.0 * 12.0 + 4.0 * 0.8)).abs() < 1e-3);
    }

    #[test]
    fn a_hole_leaves_what_is_beside_or_above_it() {
        for (y, at) in [(0.0, 9.0), (5.0, 0.0)] {
            let mut b = slab(4.0, y);
            let before = total(&b);
            let mut h = hole(1.0);
            h.corners = h.corners.map(|c| c + Vec2::X * at);
            b.pierce(&[h]);
            assert_eq!(b.faces().count(), 12);
            assert!((total(&b) - before).abs() < 1e-5);
        }
    }

    #[test]
    fn a_kerb_across_a_hole_is_cut_too() {
        let mut b = Builder::default();
        let [l, r] = [-3.0, 3.0].map(|x| Vec3::new(x, 0.0, 0.0));
        b.add(
            &[l, r, r + Vec3::Y * 0.2, l + Vec3::Y * 0.2],
            &[[0, 1, 2], [0, 2, 3]],
        );
        b.pierce(&[hole(1.0)]);
        assert!((total(&b) - 0.8).abs() < 1e-4, "{}", total(&b));
    }
}
