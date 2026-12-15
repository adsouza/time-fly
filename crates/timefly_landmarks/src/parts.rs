//! Shared parts for landmark generators (plan D5): faces that orient themselves, extruded
//! polygons, boxes, wires and filled outlines.

use crate::prelude::*;

use crate::geometry::Builder;

/// A convex polygon facing `out`, whichever way its points run.
pub(super) fn face(b: &mut Builder, pts: &[Vec3], out: Vec3) {
    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    let mut p = pts.to_vec();
    if n.dot(out) < 0.0 {
        p.reverse();
    }
    let tris: Vec<[usize; 3]> = (1..p.len() - 1).map(|i| [0, i, i + 1]).collect();
    b.add(&p, &tris);
}

/// A convex polygon in the `(z, y)` plane extruded along `x` from `x0` to `x1`, closed.
pub(super) fn slab(b: &mut Builder, x0: f32, x1: f32, poly: &[Vec2]) {
    let at = |x: f32, q: Vec2| Vec3::new(x, q.y, q.x);
    let front: Vec<Vec3> = poly.iter().map(|q| at(x0, *q)).collect();
    let back: Vec<Vec3> = poly.iter().map(|q| at(x1, *q)).collect();
    face(b, &front, Vec3::NEG_X);
    face(b, &back, Vec3::X);
    let mid = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let edge = q - p;
        let mut n = Vec2::new(edge.y, -edge.x);
        if n.dot((p + q) / 2.0 - mid) < 0.0 {
            n = -n;
        }
        face(
            b,
            &[at(x0, p), at(x0, q), at(x1, q), at(x1, p)],
            Vec3::new(0.0, n.y, n.x),
        );
    }
}

/// A box from `lo` to `hi`.
pub(super) fn block(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.cuboid((lo + hi) / 2.0, hi - lo, Quat::IDENTITY);
}

/// A thin three-sided wire from `a` to `c` (open ends): a cable, a stay or a suspender.
pub(crate) fn wire(b: &mut Builder, a: Vec3, c: Vec3, r: f32) {
    let axis = (c - a).normalize_or(Vec3::Y);
    let side = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(side).normalize();
    let v = axis.cross(u);
    let ring: Vec<Vec3> = (0..3)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / 3.0;
            (u * t.cos() + v * t.sin()) * r
        })
        .collect();
    for k in 0..3 {
        let (p, q) = (ring[k], ring[(k + 1) % 3]);
        face(b, &[a + p, a + q, c + q, c + p], p + q);
    }
}

/// Twice the signed area of a polygon (positive when its points run anticlockwise in `(x, y)`).
fn area2(p: &[Vec2]) -> f32 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum()
}

/// The triangles (indices into `p`) of a simple polygon, by ear clipping.
pub(super) fn triangulate(p: &[Vec2]) -> Vec<[usize; 3]> {
    let mut idx: Vec<usize> = (0..p.len()).collect();
    if area2(p) < 0.0 {
        idx.reverse();
    }
    let cross = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    let inside = |q: Vec2, a: Vec2, b: Vec2, c: Vec2| {
        cross(a, b, q) > 0.0 && cross(b, c, q) > 0.0 && cross(c, a, q) > 0.0
    };
    let mut out = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let n = idx.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (p[idx[(i + n - 1) % n]], p[idx[i]], p[idx[(i + 1) % n]]);
            cross(a, b, c) > 0.0
                && !idx
                    .iter()
                    .any(|&j| ![a, b, c].contains(&p[j]) && inside(p[j], a, b, c))
        });
        let Some(i) = ear else { break };
        out.push([idx[(i + n - 1) % n], idx[i], idx[(i + 1) % n]]);
        idx.remove(i);
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// A simple polygon in the `(x, z)` plane raised from `y0` to `y1`: its top (and its bottom
/// when `bottom`) filled, its sides as walls.
pub(super) fn prism(b: &mut Builder, outline: &[Vec2], y0: f32, y1: f32, bottom: bool) {
    let tris = triangulate(outline);
    for (y, out, show) in [(y1, Vec3::Y, true), (y0, Vec3::NEG_Y, bottom)] {
        if !show {
            continue;
        }
        for t in &tris {
            let pts: Vec<Vec3> = t
                .iter()
                .map(|&i| Vec3::new(outline[i].x, y, outline[i].y))
                .collect();
            face(b, &pts, out);
        }
    }
    let ccw = area2(outline) > 0.0;
    for i in 0..outline.len() {
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        let e = q - p;
        // Outward is to the right of an anticlockwise edge in (x, z).
        let n = if ccw {
            Vec2::new(e.y, -e.x)
        } else {
            Vec2::new(-e.y, e.x)
        };
        face(
            b,
            &[
                Vec3::new(p.x, y0, p.y),
                Vec3::new(q.x, y0, q.y),
                Vec3::new(q.x, y1, q.y),
                Vec3::new(p.x, y1, p.y),
            ],
            Vec3::new(n.x, 0.0, n.y),
        );
    }
}

/// Boxes follow the polygon's intersections with a row, preserving space at its corners.
pub(super) fn prism_colliders(m: &mut super::models::Model, ring: &[Vec2], bottom: f32, top: f32) {
    prism_colliders_in_rows(m, ring, bottom, top, 8);
}

pub(super) fn prism_colliders_in_rows(
    m: &mut super::models::Model,
    ring: &[Vec2],
    bottom: f32,
    top: f32,
    rows: usize,
) {
    let min = ring.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = ring.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let depth = (max - min) / rows as f32;
    for row in 0..rows {
        let z = min + (row as f32 + 0.5) * depth;
        let mut cuts = Vec::new();
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if (a.y > z) != (b.y > z) {
                cuts.push(a.x + (b.x - a.x) * ((z - a.y) / (b.y - a.y)));
            }
        }
        cuts.sort_by(f32::total_cmp);
        for &[lo, hi] in cuts.as_chunks::<2>().0 {
            m.collide(
                Vec3::new((lo + hi) * 0.5, (bottom + top) * 0.5, z),
                Vec3::new(hi - lo, top - bottom, depth),
            );
        }
    }
}

/// A solid of revolution about the vertical through `c` from a profile of `(radius, height)`
/// pairs climbing from its foot: each band faces out along the profile's own normal; a foot or
/// head of non-zero radius is capped flat.
pub(super) fn lathe(b: &mut Builder, c: Vec2, profile: &[(f32, f32)], n: usize, phase: f32) {
    let at = |k: usize, r: f32, y: f32| {
        let t = phase + std::f32::consts::TAU * k as f32 / n as f32;
        Vec3::new(c.x + r * t.cos(), y, c.y + r * t.sin())
    };
    let radial = |k: f32| {
        let t = phase + std::f32::consts::TAU * k / n as f32;
        Vec3::new(t.cos(), 0.0, t.sin())
    };
    for w in profile.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        for k in 0..n {
            let j = (k + 1) % n;
            let out = radial(k as f32 + 0.5) * (y1 - y0) + Vec3::Y * (r0 - r1);
            if out.length_squared() < 1e-12 {
                continue;
            }
            let (a0, a1, b0, b1) = (at(k, r0, y0), at(j, r0, y0), at(k, r1, y1), at(j, r1, y1));
            if r0 <= 0.0 {
                face(b, &[a0, b1, b0], out);
            } else if r1 <= 0.0 {
                face(b, &[a0, a1, b0], out);
            } else {
                face(b, &[a0, a1, b1, b0], out);
            }
        }
    }
    for (&(r, y), down) in [(profile.first(), true), (profile.last(), false)]
        .into_iter()
        .filter_map(|(p, d)| p.map(|p| (p, d)))
    {
        if r > 0.0 {
            let ring: Vec<Vec3> = (0..n).map(|k| at(k, r, y)).collect();
            face(b, &ring, if down { Vec3::NEG_Y } else { Vec3::Y });
        }
    }
}

/// A solid rectangular course, tapering from one plan to another. Plans give
/// full widths along and across the model axis. Collision follows the batter
/// in horizontal slices, including on the sloping sides of earth terraces.
pub(super) fn battered(
    model: &mut super::models::Model,
    colour: [u8; 3],
    centre: Vec2,
    bottom: (f32, Vec2),
    top: (f32, Vec2),
) {
    let ring = |(y, size): (f32, Vec2)| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(x, z)| Vec3::new(centre.x + x * size.x * 0.5, y, centre.y + z * size.y * 0.5))
    };
    let (lo, hi) = (ring(bottom), ring(top));
    let b = model.part(colour);
    face(b, &hi, Vec3::Y);
    face(b, &lo, Vec3::NEG_Y);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let out = (lo[i] + lo[j]) * 0.5 - Vec3::new(centre.x, bottom.0, centre.y);
        face(b, &[lo[i], lo[j], hi[j], hi[i]], out);
    }
    let slices = ((bottom.1 - top.1).abs().max_element() * 0.5)
        .ceil()
        .clamp(1., 32.) as usize;
    let dy = (top.0 - bottom.0) / slices as f32;
    for i in 0..slices {
        let t = (i as f32 + 0.5) / slices as f32;
        let size = bottom.1.lerp(top.1, t);
        model.collide(
            Vec3::new(centre.x, bottom.0 + (i as f32 + 0.5) * dy, centre.y),
            Vec3::new(size.x, dy, size.y),
        );
    }
}

pub(super) fn solid(model: &mut super::models::Model, colour: [u8; 3], centre: Vec3, size: Vec3) {
    model.part(colour).cuboid(centre, size, Quat::IDENTITY);
    model.collide(centre, size);
}

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;

/// Subdivide the mapped plaza and park surfaces so the paving follows the same
/// drawn ground as the road strips, including across the fall toward the Marmara.
pub(super) fn paved_surface(
    m: &mut super::models::Model,
    colour: [u8; 3],
    tri: [[f32; 2]; 3],
    lift: f32,
    at: &impl Fn(f32, f32) -> f32,
) {
    // Fixed landmarks sample ground below the surface by EMBED_M so their walls
    // have buried feet. Surface finishes need their lift above the drawn ground.
    let above_sample = super::EMBED_M as f32 + lift;
    let mut todo = vec![tri.map(Vec2::from_array)];
    while let Some([a, b, c]) = todo.pop() {
        let (u, v, w) = [(a, b, c), (b, c, a), (c, a, b)]
            .into_iter()
            .max_by(|(a, b, _), (c, d, _)| {
                a.distance_squared(*b).total_cmp(&c.distance_squared(*d))
            })
            .unwrap();
        if u.distance_squared(v) > 16. * 16. {
            let mid = (u + v) * 0.5;
            todo.extend([[u, mid, w], [mid, v, w]]);
        } else {
            face(
                m.part(colour),
                &[a, b, c].map(|q| Vec3::new(q.x, at(q.x, q.y) + above_sample, q.y)),
                Vec3::Y,
            );
        }
    }
}
