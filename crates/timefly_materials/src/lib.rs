//! Bevy PBR and UI materials for Time Fly, kept in their own crate so `MaterialPlugin<M>` and
//! `UiMaterialPlugin<M>` monomorphizations compile and cache separately from `timefly`.

use bevy_mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy_render::render_resource::{RenderPipelineDescriptor, SpecializedMeshPipelineError};

pub mod aurora;
pub mod cloud;
pub mod creature;
pub mod firelight;
pub mod globe;
pub mod gpu_table;
pub mod landmarks;
pub mod people;
pub mod plants;
pub mod scatter;
pub mod settlement;
pub mod ships;
pub mod sky;
pub mod stars;
pub mod terrain;
pub mod ui;
pub mod underwater;
pub mod water;
pub mod waterfalls;
pub mod wildlife;
pub mod wire;

/// Whether LODs switch instantaneously without `VISIBILITY_RANGE_DITHER` (WebGL2 on wasm32).
pub const SUDDEN_LODS: bool = cfg!(all(feature = "webgl", target_arch = "wasm32"));

/// The pipeline of a mesh placed in clip space over the view: never culled; depth-tested (the
/// fly stays in front), never writing depth.
pub fn draw_in_clip_space(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.primitive.cull_mode = None;
    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.depth_write_enabled = Some(false);
    }
    descriptor.vertex.buffers = vec![
        layout
            .0
            .get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?,
    ];
    Ok(())
}
