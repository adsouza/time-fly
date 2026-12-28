//! Figures carved from a solid: a shape is a function giving each point's distance to the surface
//! (below 0 inside), built by melting simple solids into one another, and [`surface`] skins it with
//! triangles. Cones and lofts make a figure read as a chess piece; this gives it a face, a grip and
//! drapery. For statues on their own (the Statue of Liberty, a playground's elephant), carved once
//! and kept.

use bevy_math::prelude::*;

/// A carved surface: its points, and triangles facing out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carving {
    pub points: Vec<Vec3>,
    pub triangles: Vec<[usize; 3]>,
}

impl Carving {
    /// The triangles by how open the air is `reach` metres off each: in a hollow, on a slope, in
    /// the open. Stone reads in any light when its hollows are a tone darker.
    pub fn by_openness(&self, shape: impl Fn(Vec3) -> f32, reach: f32) -> [Vec<[Vec3; 3]>; 3] {
        let mut parts: [Vec<[Vec3; 3]>; 3] = Default::default();
        for t in &self.triangles {
            let t = t.map(|i| self.points[i]);
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            let open = shape((t[0] + t[1] + t[2]) / 3.0 + n * reach) / reach;
            let tone = if open < 0.42 {
                0
            } else if open > 0.8 {
                2
            } else {
                1
            };
            parts[tone].push(t);
        }
        parts
    }
}

/// A ball stretched to `radii` about `centre`.
pub fn egg(p: Vec3, centre: Vec3, radii: Vec3) -> f32 {
    let q = p - centre;
    let k = (q / radii).length();
    if k < 1e-3 {
        return -radii.min_element();
    }
    // Exact at the surface, and near enough to a distance off it.
    k * (k - 1.0) / (q / (radii * radii)).length()
}

/// A limb from `a` to `b`, `ra` thick (its radius) at one end and `rb` at the other.
pub fn limb(p: Vec3, a: Vec3, b: Vec3, [ra, rb]: [f32; 2]) -> f32 {
    let along = b - a;
    let t = ((p - a).dot(along) / along.length_squared()).clamp(0.0, 1.0);
    (p - a - along * t).length() - (ra + (rb - ra) * t)
}

/// Two solids melted together over `soft` metres.
pub fn melt(a: f32, b: f32, soft: f32) -> f32 {
    let h = (soft - (a - b).abs()).max(0.0) / soft;
    a.min(b) - h * h * soft * 0.25
}

/// Solid `a` with `b` cut out of it, the edge rounded over `soft` metres.
pub fn carve(a: f32, b: f32, soft: f32) -> f32 {
    -melt(-a, b, soft)
}

/// `p` moved on to `shape`'s surface, by no more than half a cell.
fn settle(shape: impl Fn(Vec3) -> f32, mut p: Vec3, cell: f32) -> Vec3 {
    let (from, h) = (p, 0.05 * cell);
    for _ in 0..3 {
        let slope = |axis: Vec3| (shape(p + axis * h) - shape(p - axis * h)) / (2.0 * h);
        let up = Vec3::new(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z));
        p -= up * shape(p) / up.length_squared().max(0.25);
        p = from + (p - from).clamp_length_max(0.5 * cell);
    }
    p
}

/// The skin of the solid `shape` within the box from `lo` to `hi`, in cells `cell` metres wide:
/// one point in each cell the surface crosses, where its crossings average (surface nets), drawn
/// on to the surface so that a crease keeps its edge.
pub fn surface(shape: impl Fn(Vec3) -> f32, lo: Vec3, hi: Vec3, cell: f32) -> Carving {
    let [nx, ny, nz] = corners(lo, hi, cell);
    let mut field = Vec::with_capacity(nx * ny * nz);
    for y in 0..ny {
        for z in 0..nz {
            for x in 0..nx {
                field.push(shape(corner(lo, cell, [x, y, z])));
            }
        }
    }
    skin(shape, lo, cell, [nx, ny, nz], &field)
}

/// How many cells wide the blocks are that [`quick_surface`] passes over, and how far off the skin
/// the middle of one must be told to lie for that (in half diagonals), and its corners (in half
/// sides): deep in a melted shape the distances run long.
const BLOCK: usize = 6;
const CLEAR: f32 = 1.35;
const CLEAR_CORNER: f32 = 0.5;

/// [`surface`], for a `shape` that gives fair distances: it asks for no point of a block of cells
/// that is far from the skin.
pub fn quick_surface(shape: impl Fn(Vec3) -> f32, lo: Vec3, hi: Vec3, cell: f32) -> Carving {
    let n = corners(lo, hi, cell);
    let [nx, ny, nz] = n;
    let mut field = vec![0.0; nx * ny * nz];
    let half = 0.5 * BLOCK as f32 * cell;
    for y0 in (0..ny).step_by(BLOCK) {
        for z0 in (0..nz).step_by(BLOCK) {
            for x0 in (0..nx).step_by(BLOCK) {
                let centre = corner(lo, cell, [x0, y0, z0]) + Vec3::splat(half);
                let middle = shape(centre);
                let clear = middle.abs() > CLEAR * 3f32.sqrt() * half
                    && (0..8).all(|k| {
                        let to = |bit: usize| if k & bit == 0 { -half } else { half };
                        let there = shape(centre + Vec3::new(to(1), to(2), to(4)));
                        there * middle.signum() > CLEAR_CORNER * half
                    });
                for y in y0..(y0 + BLOCK).min(ny) {
                    for z in z0..(z0 + BLOCK).min(nz) {
                        for x in x0..(x0 + BLOCK).min(nx) {
                            field[(y * nz + z) * nx + x] = if clear {
                                middle
                            } else {
                                shape(corner(lo, cell, [x, y, z]))
                            };
                        }
                    }
                }
            }
        }
    }
    skin(shape, lo, cell, n, &field)
}

/// How many lattice corners a box takes each way.
fn corners(lo: Vec3, hi: Vec3, cell: f32) -> [usize; 3] {
    let n = ((hi - lo) / cell).ceil().as_uvec3() + UVec3::ONE;
    n.to_array().map(|v| v as usize)
}

fn corner(lo: Vec3, cell: f32, [x, y, z]: [usize; 3]) -> Vec3 {
    lo + Vec3::new(x as f32, y as f32, z as f32) * cell
}

/// The skin where `field`, the shape's value at each corner of the lattice, crosses 0.
fn skin(
    shape: impl Fn(Vec3) -> f32,
    lo: Vec3,
    cell: f32,
    [nx, ny, nz]: [usize; 3],
    field: &[f32],
) -> Carving {
    let corner = |x: usize, y: usize, z: usize| corner(lo, cell, [x, y, z]);
    let index = |x: usize, y: usize, z: usize| (y * nz + z) * nx + x;
    let mut out = Carving::default();
    let mut point_of = vec![usize::MAX; field.len()];
    for y in 0..ny - 1 {
        for z in 0..nz - 1 {
            for x in 0..nx - 1 {
                let at = |c: usize| (x + (c & 1), y + (c >> 1 & 1), z + (c >> 2));
                let value = |c: usize| {
                    let (x, y, z) = at(c);
                    field[index(x, y, z)]
                };
                let (mut sum, mut crossings) = (Vec3::ZERO, 0);
                for c in 0..8usize {
                    for axis in [1usize, 2, 4] {
                        if c & axis != 0 || (value(c) < 0.0) == (value(c | axis) < 0.0) {
                            continue;
                        }
                        let (p, q) = (at(c), at(c | axis));
                        let (a, b) = (value(c), value(c | axis));
                        sum += corner(p.0, p.1, p.2).lerp(corner(q.0, q.1, q.2), a / (a - b));
                        crossings += 1;
                    }
                }
                if crossings > 0 {
                    point_of[index(x, y, z)] = out.points.len();
                    out.points
                        .push(settle(&shape, sum / crossings as f32, cell));
                }
            }
        }
    }
    // Each lattice edge the surface crosses has four cells round it: a quad.
    for y in 1..ny - 1 {
        for z in 1..nz - 1 {
            for x in 1..nx - 1 {
                let here = index(x, y, z);
                let inside = field[here] < 0.0;
                for (next, round) in [
                    (here + 1, [(0, 1, 1), (0, 0, 1), (0, 0, 0), (0, 1, 0)]),
                    (here + nx * nz, [(1, 0, 1), (1, 0, 0), (0, 0, 0), (0, 0, 1)]),
                    (here + nx, [(1, 1, 0), (0, 1, 0), (0, 0, 0), (1, 0, 0)]),
                ] {
                    if inside == (field[next] < 0.0) {
                        continue;
                    }
                    let [a, b, c, d] =
                        round.map(|(dx, dy, dz)| point_of[index(x - dx, y - dy, z - dz)]);
                    if !inside {
                        out.triangles.extend([[a, c, b], [a, d, c]]);
                    } else {
                        out.triangles.extend([[a, b, c], [a, c, d]]);
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_carved_ball_is_round_closed_and_faces_out() {
        let centre = Vec3::new(1.0, 2.0, -1.0);
        let ball = surface(
            |p| egg(p, centre, Vec3::splat(3.0)),
            centre - 4.0,
            centre + 4.0,
            0.5,
        );
        let mut volume = 0.0;
        let mut edges = std::collections::HashMap::new();
        for t in &ball.triangles {
            let [a, b, c] = t.map(|i| ball.points[i] - centre);
            assert!((a.length() - 3.0).abs() < 0.01);
            volume += a.dot(b.cross(c)) / 6.0;
            for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((i, j)).or_insert(0) += 1;
            }
        }
        assert!((volume / 113.1 - 1.0).abs() < 0.05, "{volume}");
        assert!(
            edges
                .iter()
                .all(|(&(i, j), n)| *n == 1 && edges.contains_key(&(j, i)))
        );
    }

    #[test]
    fn the_quick_way_carves_the_same_skin() {
        let shape = |p: Vec3| {
            let body = egg(p, Vec3::ZERO, Vec3::new(1.0, 2.0, 0.6));
            let arm = limb(p, Vec3::Y, Vec3::new(2.0, 2.5, 0.0), [0.3, 0.1]);
            carve(melt(body, arm, 0.3), egg(p, Vec3::X, Vec3::splat(0.4)), 0.1)
        };
        let (lo, hi) = (Vec3::new(-1.5, -2.5, -1.0), Vec3::new(2.5, 3.0, 1.0));
        let asked = std::cell::Cell::new(0);
        let counted = |p| {
            asked.set(asked.get() + 1);
            shape(p)
        };
        let whole = surface(counted, lo, hi, 0.05);
        let all: usize = asked.replace(0);
        assert_eq!(quick_surface(counted, lo, hi, 0.05), whole);
        // Drawing the points on to the skin asks the same of both: the saving is on the lattice.
        let (saved, lattice) = (all - asked.get(), corners(lo, hi, 0.05).iter().product());
        assert!(2 * saved > lattice, "{saved} of {lattice}");
    }

    #[test]
    fn solids_melt_and_carve() {
        let p = Vec3::X;
        let a = egg(p, Vec3::ZERO, Vec3::splat(0.9));
        assert!((a - 0.1).abs() < 1e-3);
        assert!(
            melt(a, a, 1.0) < 0.0,
            "melted, the two swell over the point"
        );
        assert!(carve(-0.1, -0.5, 0.1) > 0.0, "cut away");
        assert_eq!(limb(Vec3::Y * 2.0, Vec3::ZERO, Vec3::Y, [0.5, 0.25]), 0.75);
    }
}
