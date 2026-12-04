//! A boat's wake (M5 plan D8, "Look"): a flat V of foam trailing from the stern, its arms at the
//! Kelvin angle and fading to nothing over [`WAKE_LENGTH_M`]. Drawn just above the water at the
//! boat's heading, without its roll or heave.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// How far the wake trails behind the stern (m).
pub const WAKE_LENGTH_M: f32 = 30.0;
/// The half-angle of the V (radians): the Kelvin wedge's 19.47°.
pub const KELVIN_HALF_ANGLE: f32 = 0.3398;
/// Each arm's width at the stern and at its far end (m).
const ARM_WIDTH_M: [f32; 2] = [0.8, 2.5];
/// The foam's opacity at the stern.
pub const WAKE_ALPHA: f32 = 0.55;
/// Segments along each arm.
const SEGMENTS: usize = 8;

/// The wake mesh in the boat's axes (`+x` ahead), its apex at the origin (the stern), lying in
/// the plane `y = 0`: two arms of quads trailing toward `−x`, each vertex's colour carrying the
/// foam's opacity, which fades to 0 at the arms' ends and their outer edges.
pub fn wake_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut colours = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for side in [-1.0f32, 1.0] {
        let dir = Vec2::new(-KELVIN_HALF_ANGLE.cos(), side * KELVIN_HALF_ANGLE.sin());
        let across = Vec2::new(-dir.y, dir.x);
        let base = positions.len() as u32;
        for k in 0..=SEGMENTS {
            let t = k as f32 / SEGMENTS as f32;
            let centre = dir * (WAKE_LENGTH_M * t);
            let half = 0.5 * (ARM_WIDTH_M[0] + (ARM_WIDTH_M[1] - ARM_WIDTH_M[0]) * t);
            let alpha = WAKE_ALPHA * (1.0 - t) * (1.0 - t);
            for (edge, a) in [(-half, alpha), (0.0, alpha), (half, 0.0)] {
                let p = centre + across * edge;
                positions.push([p.x, 0.0, p.y]);
                colours.push([1.0, 1.0, 1.0, a]);
            }
        }
        for k in 0..SEGMENTS as u32 {
            let (a, b) = (base + 3 * k, base + 3 * (k + 1));
            for s in 0..2 {
                indices.extend([a + s, b + s, b + s + 1, a + s, b + s + 1, a + s + 1]);
            }
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    let uv = vec![[0.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}
