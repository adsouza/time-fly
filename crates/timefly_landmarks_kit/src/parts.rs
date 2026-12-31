//! Shared parts for landmark generators (plan D5): faces that orient themselves, extruded
//! polygons, boxes, wires and filled outlines.

use crate::prelude::*;

use crate::geometry::Builder;
pub use crate::geometry::within;
use timefly_core::flight::obstacles::ShellPiece;

/// A hash of `k` under `seed` in `[0, 1)`.
pub fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Another hash of `k` under `seed` in `[0, 1)`: the park's and Machu Picchu's, whose trees and
/// walls stand where it put them.
pub fn unit_of(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

/// A tree's crown: an octahedron of radius `r` at `c`, `tall` times as high as it is wide.
pub fn crown(b: &mut Builder, c: Vec3, r: f32, tall: f32) {
    let h = tall * r;
    let p = [
        c + Vec3::new(r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, r),
        c + Vec3::new(-r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, -r),
        c + Vec3::new(0.0, h, 0.0),
        c + Vec3::new(0.0, -h, 0.0),
    ];
    b.add(
        &p,
        &[
            [0, 4, 1],
            [1, 4, 2],
            [2, 4, 3],
            [3, 4, 0],
            [0, 1, 5],
            [1, 2, 5],
            [2, 3, 5],
            [3, 0, 5],
        ],
    );
}

/// A convex polygon facing `out`, whichever way its points run and though some of them coincide.
pub fn face(b: &mut Builder, pts: &[Vec3], out: Vec3) {
    let n: Vec3 = pts[1..]
        .windows(2)
        .map(|p| (p[0] - pts[0]).cross(p[1] - pts[0]))
        .sum();
    let mut p = pts.to_vec();
    if n.dot(out) < 0.0 {
        p.reverse();
    }
    let tris: Vec<[usize; 3]> = (1..p.len() - 1).map(|i| [0, i, i + 1]).collect();
    b.add(&p, &tris);
}

/// A convex polygon in the `(z, y)` plane extruded along `x` from `x0` to `x1`, closed.
pub fn slab(b: &mut Builder, x0: f32, x1: f32, poly: &[Vec2]) {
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
pub fn block(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.cuboid((lo + hi) / 2.0, hi - lo, Quat::IDENTITY);
}

/// A thin three-sided wire from `a` to `c` (open ends): a cable, a stay or a suspender.
pub fn wire(b: &mut Builder, a: Vec3, c: Vec3, r: f32) {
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
pub fn triangulate(p: &[Vec2]) -> Vec<[usize; 3]> {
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
pub fn prism(b: &mut Builder, outline: &[Vec2], y0: f32, y1: f32, bottom: bool) {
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

/// The most rows an outline is cut into for its boxes, the least depth (m) of one, and the
/// difference (m) in where neighbouring rows begin and end that still makes one box of them.
const OUTLINE_ROWS: f32 = 32.0;
const OUTLINE_ROW_M: f32 = 5.0;
const OUTLINE_SLACK_M: f32 = 2.5;

/// Boxes that fill `ring` from `bottom` to `top` and leave its courts and bays open: rows along
/// its longest side, those that begin and end alike joined. A rectangle at any bearing is one box.
pub fn outline_colliders(m: &mut super::models::Model, ring: &[Vec2], bottom: f32, top: f32) {
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let along = sides
        .map(|(&a, &b)| b - a)
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or(Vec2::X)
        .normalize_or(Vec2::X);
    let back = Vec2::new(along.x, -along.y);
    let turned: Vec<Vec2> = ring.iter().map(|p| back.rotate(*p)).collect();
    let min = turned.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = turned.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let rows = ((max - min) / OUTLINE_ROW_M)
        .ceil()
        .clamp(1.0, OUTLINE_ROWS);
    let depth = (max - min) / rows;
    // Each run of rows alike: its first and past-last row, and where each of its boxes lies.
    let mut runs: Vec<(usize, usize, Vec<[f32; 2]>)> = Vec::new();
    for row in 0..rows as usize {
        let cuts = row_cuts(&turned, min + (row as f32 + 0.5) * depth);
        if let Some((_, end, spans)) = runs.last_mut()
            && spans.len() == cuts.len()
            && spans.iter().zip(&cuts).all(|(a, b)| {
                (a[0] - b[0]).abs() <= OUTLINE_SLACK_M && (a[1] - b[1]).abs() <= OUTLINE_SLACK_M
            })
        {
            *end = row + 1;
            continue;
        }
        runs.push((row, row + 1, cuts));
    }
    for (start, end, spans) in runs {
        let z = min + (start + end) as f32 / 2.0 * depth;
        for [lo, hi] in spans {
            let c = along.rotate(Vec2::new((lo + hi) / 2.0, z));
            m.colliders.push(super::models::Collider {
                shell: None,
                // The model's +x toward +z is negative yaw about Bevy's +Y.
                yaw: -along.to_angle(),
                centre: Vec3::new(c.x, (bottom + top) / 2.0, c.y),
                half: Vec3::new(hi - lo, top - bottom, (end - start) as f32 * depth) / 2.0,
            });
        }
    }
}

/// Where the row at `z` runs inside `ring`: each stretch's two ends along x.
fn row_cuts(ring: &[Vec2], z: f32) -> Vec<[f32; 2]> {
    let mut cuts = Vec::new();
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        if (a.y > z) != (b.y > z) {
            cuts.push(a.x + (b.x - a.x) * ((z - a.y) / (b.y - a.y)));
        }
    }
    cuts.sort_by(f32::total_cmp);
    cuts.as_chunks::<2>().0.to_vec()
}

/// Boxes follow the polygon's intersections with a row, preserving space at its corners.
pub fn prism_colliders(m: &mut super::models::Model, ring: &[Vec2], bottom: f32, top: f32) {
    prism_colliders_in_rows(m, ring, bottom, top, 8);
}

pub fn prism_colliders_in_rows(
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
        for [lo, hi] in row_cuts(ring, z) {
            m.collide(
                Vec3::new((lo + hi) * 0.5, (bottom + top) * 0.5, z),
                Vec3::new(hi - lo, top - bottom, depth),
            );
        }
    }
}

/// Boxes that fill a round solid about the vertical through `c`, from a profile of
/// `(radius, height)` pairs climbing from its foot.
pub fn round_colliders(m: &mut super::models::Model, c: Vec2, profile: &[(f32, f32)]) {
    for band in profile.windows(2) {
        let [(a, lo), (b, hi)] = [band[0], band[1]];
        if hi <= lo {
            continue;
        }
        let r = (a + b) * 0.5;
        for strip in 0..5 {
            let offset = (strip as f32 - 2.) * 0.4 * r;
            let half = (r * r - offset * offset).max(0.).sqrt();
            m.collide(
                Vec3::new(c.x + offset, (hi + lo) * 0.5, c.y),
                Vec3::new(0.4 * r, hi - lo, 2. * half),
            );
        }
    }
}

/// A solid of revolution about the vertical through `c` from a profile of `(radius, height)`
/// pairs climbing from its foot: each band faces out along the profile's own normal; a foot or
/// head of non-zero radius is capped flat.
pub fn lathe(b: &mut Builder, c: Vec2, profile: &[(f32, f32)], n: usize, phase: f32) {
    lathe_sides(b, c, profile, n, phase);
    lathe_caps(b, c, profile, n, phase);
}

/// [`lathe`]'s bands without its caps.
pub fn lathe_sides(b: &mut Builder, c: Vec2, profile: &[(f32, f32)], n: usize, phase: f32) {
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
}

/// [`lathe`]'s flat foot and head, where they have a radius.
pub fn lathe_caps(b: &mut Builder, c: Vec2, profile: &[(f32, f32)], n: usize, phase: f32) {
    let at = |k: usize, r: f32, y: f32| {
        let t = phase + std::f32::consts::TAU * k as f32 / n as f32;
        Vec3::new(c.x + r * t.cos(), y, c.y + r * t.sin())
    };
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
pub fn battered(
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

pub fn solid(model: &mut super::models::Model, colour: [u8; 3], centre: Vec3, size: Vec3) {
    model.part(colour).cuboid(centre, size, Quat::IDENTITY);
    model.collide(centre, size);
}

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;

/// Subdivide the mapped plaza and park surfaces so the paving follows the same
/// drawn ground as the road strips, including across the fall toward the Marmara.
pub fn paved_surface(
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

/// Closed thick annular shell segment between angles `[a, b]` around `c`, from bottom cross-section
/// `(r_in0, r_out0, y0)` to top cross-section `(r_in1, r_out1, y1)`. Outer face uses `outer_c`,
/// inner face uses `inner_c`, and thickness caps use `edge_c`.
#[allow(clippy::too_many_arguments)]
pub fn shell_seg(
    m: &mut super::models::Model,
    c: Vec2,
    [a, b]: [f32; 2],
    (r_in0, r_out0, y0): (f32, f32, f32),
    (r_in1, r_out1, y1): (f32, f32, f32),
    outer_c: [u8; 3],
    inner_c: [u8; 3],
    edge_c: [u8; 3],
    cap_a: bool,
    cap_b: bool,
    cap_bot: bool,
    cap_top: bool,
) {
    let at = |t: f32, r: f32, y: f32| Vec3::new(c.x + r * t.cos(), y, c.y + r * t.sin());
    let mid_t = (a + b) * 0.5;
    let rad = Vec2::from_angle(mid_t);
    let dy = y1 - y0;
    let dr_out = r_out0 - r_out1;
    let dr_in = r_in0 - r_in1;

    let (ai0, ao0, bi0, bo0) = (
        at(a, r_in0, y0),
        at(a, r_out0, y0),
        at(b, r_in0, y0),
        at(b, r_out0, y0),
    );
    let (ai1, ao1, bi1, bo1) = (
        at(a, r_in1, y1),
        at(a, r_out1, y1),
        at(b, r_in1, y1),
        at(b, r_out1, y1),
    );

    let out_n = Vec3::new(rad.x * dy, dr_out, rad.y * dy);
    face(m.part(outer_c), &[ao0, bo0, bo1, ao1], out_n);

    let in_n = Vec3::new(-rad.x * dy, -dr_in, -rad.y * dy);
    face(m.part(inner_c), &[ai0, ai1, bi1, bi0], in_n);

    if cap_bot && r_out0 > r_in0 {
        face(m.part(edge_c), &[ai0, bi0, bo0, ao0], Vec3::NEG_Y);
    }
    if cap_top && r_out1 > r_in1 {
        face(m.part(edge_c), &[ai1, ao1, bo1, bi1], Vec3::Y);
    }
    if cap_a {
        let dir = Vec2::from_angle(a).perp() * -1.0;
        face(
            m.part(edge_c),
            &[ai0, ao0, ao1, ai1],
            Vec3::new(dir.x, 0.0, dir.y),
        );
    }
    if cap_b {
        let dir = Vec2::from_angle(b).perp();
        face(
            m.part(edge_c),
            &[bi0, bi1, bo1, bo0],
            Vec3::new(dir.x, 0.0, dir.y),
        );
    }
}

/// The collider of the shell segment [`shell_seg`] draws with the same corners: it leans with it.
pub fn shell_collide(
    m: &mut super::models::Model,
    c: Vec2,
    ab: [f32; 2],
    lo: (f32, f32, f32),
    hi: (f32, f32, f32),
) {
    let flat = (0.5 * (ab[1] - ab[0]).abs()).cos();
    let to = |(r_in, r_out, y): (f32, f32, f32)| (r_in * flat, r_out * flat, y);
    shell_flat(m, c, ab, to(lo), to(hi));
}

/// [`shell_collide`] for a round shell drawn in segments of `drawn` radians, several to a collider:
/// no part of them lies outside it, so the camera never ends within the shell's skin.
pub fn shell_collide_round(
    m: &mut super::models::Model,
    c: Vec2,
    ab: [f32; 2],
    lo: (f32, f32, f32),
    hi: (f32, f32, f32),
    drawn: f32,
) {
    let span = (ab[1] - ab[0]).abs();
    if (span - drawn).abs() < 1e-3 {
        return shell_collide(m, c, ab, lo, hi);
    }
    let inner = (0.5 * span).cos();
    let to = |(r_in, r_out, y): (f32, f32, f32)| (r_in * inner, r_out, y);
    shell_flat(m, c, ab, to(lo), to(hi));
}

/// The collider of a flat piece of shell between the bearings `[a, b]` about `c`: how far its inner
/// and outer faces stand from the axis along its middle, and its height, at one end and the other.
fn shell_flat(
    m: &mut super::models::Model,
    c: Vec2,
    [a, b]: [f32; 2],
    lo: (f32, f32, f32),
    hi: (f32, f32, f32),
) {
    let (lo, hi) = if lo.2 <= hi.2 { (lo, hi) } else { (hi, lo) };
    let piece = ShellPiece {
        half_angle: (0.5 * (b - a).abs()).min(1.2),
        half_height_m: (0.5 * (hi.2 - lo.2)).max(0.01),
        foot: [lo.0, lo.1],
        head: [hi.0, hi.1],
    };
    let mid = 0.5 * (a + b);
    let (out, half) = piece.bounds();
    let at = c + Vec2::from_angle(mid) * out;
    m.colliders.push(super::models::Collider {
        yaw: -mid,
        centre: Vec3::new(at.x, 0.5 * (lo.2 + hi.2), at.y),
        half,
        shell: Some(piece),
    });
}

/// Thick-walled hollow dome or partial dome whose outer crown reaches `base_y + rise` and inner
/// crown reaches `base_y + (rise - (r_out - r_in) * 0.7).max(0.5)`. When `collide_segs > 0`,
/// emits colliders over at least `collide_segs` radial intervals that lean with each of the rings.
#[allow(clippy::too_many_arguments)]
pub fn hollow_dome(
    m: &mut super::models::Model,
    c: Vec2,
    angle_start: f32,
    angle_span: f32,
    r_in: f32,
    r_out: f32,
    base_y: f32,
    rise: f32,
    segs: usize,
    rings: usize,
    outer_c: [u8; 3],
    inner_c: [u8; 3],
    edge_c: [u8; 3],
    collide_segs: usize,
) {
    let full_circle = (angle_span - std::f32::consts::TAU).abs() < 1e-3;
    let rise_in = (rise - (r_out - r_in) * 0.7).max(0.5);
    let section = |j: usize, total: usize| {
        let p = std::f32::consts::FRAC_PI_2 * j as f32 / total as f32;
        let ri = (r_in * p.cos()).max(0.0);
        let ro = (r_out * p.cos()).max(0.15);
        let y = if j == total {
            base_y + rise
        } else if j == 0 {
            base_y
        } else {
            base_y + 0.5 * (rise + rise_in) * p.sin()
        };
        (ri, ro, y)
    };
    for i in 0..segs {
        let a = angle_start + i as f32 * angle_span / segs as f32;
        let b = a + angle_span / segs as f32;
        let cap_a = !full_circle && i == 0;
        let cap_b = !full_circle && i + 1 == segs;
        for j in 0..rings {
            let s0 = section(j, rings);
            let s1 = section(j + 1, rings);
            shell_seg(
                m,
                c,
                [a, b],
                s0,
                s1,
                outer_c,
                inner_c,
                edge_c,
                cap_a,
                cap_b,
                j == 0,
                j + 1 == rings,
            );
        }
    }
    if collide_segs > 0 {
        // Each stops a whole number of the drawn segments, over a sixteenth of a turn at most: a
        // wider flat would stand well inside the dome.
        let least = (angle_span * 8.0 / std::f32::consts::PI - 1e-3).ceil() as usize;
        let collide_segs = (collide_segs.max(least)..segs)
            .find(|n| segs.is_multiple_of(*n))
            .unwrap_or(segs);
        for i in 0..collide_segs {
            let a = angle_start + i as f32 * angle_span / collide_segs as f32;
            let b = a + angle_span / collide_segs as f32;
            for j in 0..rings {
                let s0 = section(j, rings);
                let s1 = section(j + 1, rings);
                shell_collide_round(m, c, [a, b], s0, s1, angle_span / segs as f32);
            }
        }
    }
}

/// Approximate a concave solid with horizontal strips. At each strip's midpoint the
/// even–odd intersections give the occupied spans, including disjoint fronds and bastions.
pub fn solid_spans(outline: &[Vec2], floor: f32, top: f32, out: &mut Vec<crate::models::Collider>) {
    let min = outline.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = outline
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max);
    let bands = ((max - min) / 14.0).ceil().max(1.0) as usize;
    let depth = (max - min) / bands as f32;
    let mut xs = Vec::new();
    for band in 0..bands {
        let z = min + (band as f32 + 0.5) * depth;
        xs.clear();
        for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
            if (a.y > z) != (b.y > z) {
                xs.push(a.x + (b.x - a.x) * (z - a.y) / (b.y - a.y));
            }
        }
        xs.sort_by(f32::total_cmp);
        for &[left, right] in xs.as_chunks::<2>().0 {
            let width = right - left;
            if width > 0.0 {
                out.push(crate::models::Collider {
                    shell: None,
                    yaw: 0.,
                    centre: Vec3::new((left + right) * 0.5, (top + floor) * 0.5, z),
                    half: Vec3::new(width, top - floor, depth) * 0.5,
                });
            }
        }
    }
}

/// The point at `a` round a ring of radius `r`, `y` up.
pub fn ring_point(r: f32, y: f32, a: f32) -> Vec3 {
    Vec3::new(r * a.cos(), y, r * a.sin())
}

/// How finely to divide something at each level of detail.
pub fn resolution(lod: super::models::Lod, full: usize, mid: usize, far: usize) -> usize {
    match lod {
        super::models::Lod::Full => full,
        super::models::Lod::Mid => mid,
        super::models::Lod::Far => far,
    }
}

/// A solid box round `(x, z)`, from `bottom` to `top`.
#[allow(clippy::too_many_arguments)] // Three position axes and the measured dimensions.
pub fn cuboid(
    m: &mut super::models::Model,
    col: [u8; 3],
    x: f32,
    z: f32,
    bottom: f32,
    top: f32,
    length: f32,
    width: f32,
) {
    solid(
        m,
        col,
        Vec3::new(x, (bottom + top) / 2., z),
        Vec3::new(length, top - bottom, width),
    );
}

/// Cover a horizontal surface using the even-odd intersection rule across its
/// rings. This preserves open channels and the hollow centre of a mine apron.
pub fn collide_platform(m: &mut super::models::Model, rings: &[&[Vec2]], y: f32, spacing: f32) {
    let outer = rings[0];
    let min = outer.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let max = outer.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let strips = ((max - min) / spacing).ceil().max(1.);
    let dx = (max - min) / strips;
    for i in 0..strips as usize {
        let x = min + (i as f32 + 0.5) * dx;
        let mut zs = Vec::new();
        for ring in rings {
            for j in 0..ring.len() {
                let (a, b) = (ring[j], ring[(j + 1) % ring.len()]);
                if (a.x > x) != (b.x > x) {
                    zs.push(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x));
                }
            }
        }
        zs.sort_by(f32::total_cmp);
        for &[a, b] in zs.as_chunks::<2>().0 {
            m.collide(Vec3::new(x, y - 2., (a + b) / 2.), Vec3::new(dx, 4., b - a));
        }
    }
}
