//! The night sky's stars and the constellations' lines: the material and its registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_material::AlphaMode;
use bevy_math::Vec4;
use bevy_mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy_pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy_reflect::{Reflect, TypePath};
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

/// `stars.wesl`.
pub const STARS_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e62");

/// `StarParams` in `stars.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct StarParams {
    /// `x`: how much of the night there is (0..1).
    pub state: Vec4,
}

/// The stars' material. The mesh's attributes: `POSITION` a star's direction or a line's end,
/// `NORMAL` the same or the line's other end, `UV_0` the corner (−1 to 1), `COLOR` the light, whose
/// alpha is a star's radius (pixels of a view 1,080 tall) or 0 for a line.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct StarMaterial {
    #[uniform(0)]
    pub params: StarParams,
}

impl Material for StarMaterial {
    fn vertex_shader() -> ShaderRef {
        STARS_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        STARS_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    /// Farther than everything else that blends.
    fn depth_bias(&self) -> f32 {
        -1.0e9
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // At infinite depth, seen from inside, as the dome is.
        descriptor.primitive.cull_mode = None;
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
        }
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(3),
        ])?];
        Ok(())
    }
}

/// Registers the stars' material plugin.
pub fn register_star_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<StarMaterial>::default());
}
