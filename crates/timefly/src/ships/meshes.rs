//! The Harappan river boat, generated in code (M5 plan Task 13): a flat-bottomed hull whose prow
//! and stern sweep up high, a cabin amidships, a mast with a yard and a square sail, and a
//! steering oar at the stern, as the boat on the Mohenjo-daro tablet and the Lothal models show
//! it. The sizes are calls (the evidence gives shapes, not sizes).
//!
//! Local axes: `+x` toward the prow, `+y` up, `+z` to starboard; the waterline's centre at the
//! origin. The hull spans `±length / 2` and `±beam / 2` and reaches the draft below the water.
//! The sail and yard are their own mesh, about the mast's axis, so the shell can sway them.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::maritime::Hull;

/// Rings along the hull, prow to stern.
const HULL_RINGS: usize = 24;
/// The deck's height above the waterline amidships (m).
pub const DECK_M: f32 = 0.6;
/// How high the prow and stern rise above the deck (m).
pub const END_RISE_M: f32 = 2.2;
/// The mast: its position along the hull (share of the half-length, forward of amidships),
/// height above the deck and radius (m).
pub const MAST_AT: f32 = 0.2;
pub const MAST_HEIGHT_M: f32 = 7.0;
pub const MAST_RADIUS_M: f32 = 0.1;
/// The sail's width (across the hull) and height (m), its foot this far above the deck.
pub const SAIL_WIDTH_M: f32 = 4.2;
pub const SAIL_HEIGHT_M: f32 = 4.0;
pub const SAIL_FOOT_M: f32 = 2.4;

/// The hull's half-beam at `u` (−1 stern, 1 prow) as a share of the half-beam: full amidships,
/// drawing in toward the ends.
fn half_beam_share(u: f32) -> f32 {
    (1.0 - u.abs().powi(4)).max(0.0).sqrt().max(0.06)
}

/// The sheer (the hull's top edge) at `u` above the waterline (m): the deck amidships, sweeping
/// up to [`END_RISE_M`] more at the ends.
fn sheer_m(u: f32) -> f32 {
    DECK_M + END_RISE_M * u.abs().powi(3)
}

/// The bottom at `u` (m): flat at the draft amidships, curving up toward the waterline past
/// 60 % of the half-length.
fn bottom_m(u: f32, draft: f32) -> f32 {
    let t = ((u.abs() - 0.6) / 0.4).clamp(0.0, 1.0);
    -draft + (draft + 0.3) * t * t
}

/// A mesh from positions and triangles, with flat normals per face (every triangle its own
/// vertices).
fn flat_mesh(positions: &[Vec3], triangles: &[[usize; 3]]) -> Mesh {
    let mut p = Vec::with_capacity(triangles.len() * 3);
    let mut n = Vec::with_capacity(triangles.len() * 3);
    for t in triangles {
        let [a, b, c] = t.map(|i| positions[i]);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for v in [a, b, c] {
            p.push(v.to_array());
            n.push(normal.to_array());
        }
    }
    let uv = vec![[0.0, 0.0]; p.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// The hull: rings of four points (port sheer, port chine, starboard chine, starboard sheer)
/// from stern to prow, joined into the two sides and the bottom, with a deck between the sheers
/// where they run level. Drawn two-sided, so the open ends read from inside too.
pub fn hull_mesh(hull: &Hull) -> Mesh {
    let (half_l, half_b, draft) = (
        hull.length_m as f32 / 2.0,
        hull.beam_m as f32 / 2.0,
        hull.draft_m as f32,
    );
    let mut positions = Vec::new();
    for k in 0..=HULL_RINGS {
        let u = -1.0 + 2.0 * k as f32 / HULL_RINGS as f32;
        let x = u * half_l;
        let b = half_b * half_beam_share(u);
        let (top, bottom) = (sheer_m(u), bottom_m(u, draft));
        positions.extend([
            Vec3::new(x, top, -b),
            Vec3::new(x, bottom, -b * 0.8),
            Vec3::new(x, bottom, b * 0.8),
            Vec3::new(x, top, b),
        ]);
    }
    let mut triangles = Vec::new();
    for k in 0..HULL_RINGS {
        let (a, b) = (4 * k, 4 * (k + 1));
        for s in 0..3 {
            triangles.push([a + s, b + s, b + s + 1]);
            triangles.push([a + s, b + s + 1, a + s + 1]);
        }
    }
    // The deck, at the deck's height wherever the sheer is within 0.3 m of it.
    let deck: Vec<usize> = (0..=HULL_RINGS)
        .filter(|&k| {
            let u = -1.0 + 2.0 * k as f32 / HULL_RINGS as f32;
            sheer_m(u) < DECK_M + 0.3
        })
        .collect();
    for w in deck.windows(2) {
        let base = positions.len();
        for &k in w {
            let p = positions[4 * k];
            let q = positions[4 * k + 3];
            positions.push(Vec3::new(p.x, DECK_M, p.z * 0.97));
            positions.push(Vec3::new(q.x, DECK_M, q.z * 0.97));
        }
        triangles.push([base, base + 2, base + 3]);
        triangles.push([base, base + 3, base + 1]);
    }
    flat_mesh(&positions, &triangles)
}

/// The sail and its yard about the mast's axis (the local origin at the mast's foot on deck):
/// a square sail [`SAIL_WIDTH_M`] across the hull and [`SAIL_HEIGHT_M`] tall, bellied slightly
/// forward, its foot [`SAIL_FOOT_M`] above the deck, and the yard along its head.
pub fn sail_mesh() -> Mesh {
    let (w, h, foot) = (SAIL_WIDTH_M / 2.0, SAIL_HEIGHT_M, SAIL_FOOT_M);
    let cols = 6;
    let rows = 4;
    let mut positions = Vec::new();
    for r in 0..=rows {
        for c in 0..=cols {
            let (s, t) = (c as f32 / cols as f32, r as f32 / rows as f32);
            let z = -w + 2.0 * w * s;
            let belly = 0.35 * (std::f32::consts::PI * s).sin() * (std::f32::consts::PI * t).sin();
            positions.push(Vec3::new(0.15 + belly, foot + h * t, z));
        }
    }
    let mut triangles = Vec::new();
    let at = |r: usize, c: usize| r * (cols + 1) + c;
    for r in 0..rows {
        for c in 0..cols {
            triangles.push([at(r, c), at(r, c + 1), at(r + 1, c + 1)]);
            triangles.push([at(r, c), at(r + 1, c + 1), at(r + 1, c)]);
        }
    }
    // The yard: a thin square spar along the sail's head.
    let top = foot + h + 0.08;
    let base = positions.len();
    for (y, x) in [
        (top - 0.08, 0.07),
        (top + 0.08, 0.07),
        (top + 0.08, 0.23),
        (top - 0.08, 0.23),
    ] {
        positions.push(Vec3::new(x, y, -w - 0.2));
        positions.push(Vec3::new(x, y, w + 0.2));
    }
    for s in 0..4 {
        let (a, b) = (base + 2 * s, base + 2 * ((s + 1) % 4));
        triangles.push([a, b, b + 1]);
        triangles.push([a, b + 1, a + 1]);
    }
    flat_mesh(&positions, &triangles)
}

/// Where the mast stands on the hull (local): its foot on the deck.
pub fn mast_foot(hull: &Hull) -> Vec3 {
    Vec3::new(MAST_AT * hull.length_m as f32 / 2.0, DECK_M, 0.0)
}

/// The cabin amidships, a little aft of the mast: `(centre, size)` of its box (local).
pub fn cabin(hull: &Hull) -> (Vec3, Vec3) {
    let size = Vec3::new(0.25 * hull.length_m as f32, 1.4, 0.65 * hull.beam_m as f32);
    (
        Vec3::new(-0.15 * hull.length_m as f32, DECK_M + size.y / 2.0, 0.0),
        size,
    )
}

/// The steering oar: `(centre, length, rotation)` of its shaft (local), over the starboard
/// quarter, raking down astern into the water.
pub fn steering_oar(hull: &Hull) -> (Vec3, f32, Quat) {
    let length = 0.4 * hull.length_m as f32;
    let rake = 0.6;
    let rotation = Quat::from_rotation_z(rake - std::f32::consts::FRAC_PI_2);
    let centre = Vec3::new(
        -0.45 * hull.length_m as f32,
        DECK_M - 0.1,
        0.42 * hull.beam_m as f32,
    );
    (centre, length, rotation)
}

/// Triangle counts, for the draw budget: the hull and the sail with its yard.
pub fn triangle_count(mesh: &Mesh) -> usize {
    match mesh.indices() {
        Some(Indices::U32(i)) => i.len() / 3,
        Some(Indices::U16(i)) => i.len() / 3,
        None => mesh.count_vertices() / 3,
    }
}
