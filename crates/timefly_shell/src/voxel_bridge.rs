//! Tiny voxel-rock types shared across `timefly_plants`, `timefly_bench`, and `timefly::voxel`.

use bevy::prelude::*;
use std::sync::Arc;
use timefly_core::flight::obstacles::Obstacle;

/// The shown rock features, as obstacles (region-local): the plants' obstacle list takes those
/// near the fly. Replaced whole when the shown tiles change; compared by pointer.
#[derive(Resource, Clone, Debug, Default)]
pub struct RockObstacles(pub Arc<Vec<Obstacle>>);

/// What the rock streaming has done, for the benches: tiles and features shown, their triangles,
/// and the meshing time of each feature meshed so far (ms, when [`RockStats::measure`]).
#[derive(Resource, Clone, Debug, Default)]
pub struct RockStats {
    pub tiles: usize,
    pub features: usize,
    pub triangles: usize,
    pub measure: bool,
    pub mesh_ms: Vec<f32>,
    /// The streaming system's own time in the last frame (ms).
    pub stream_ms: f64,
}
