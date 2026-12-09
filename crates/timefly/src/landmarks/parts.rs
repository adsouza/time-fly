//! Shared parts for landmark generators (plan D5): faces that orient themselves, extruded
//! polygons, boxes, wires and filled outlines.

use bevy::prelude::*;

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
pub(super) fn wire(b: &mut Builder, a: Vec3, c: Vec3, r: f32) {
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

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;
