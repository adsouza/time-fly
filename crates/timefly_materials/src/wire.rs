//! The wires of power lines (`wire.wesl`).

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_material::AlphaMode;
use bevy_math::Vec4;
use bevy_mesh::MeshVertexBufferLayoutRef;
use bevy_pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy_reflect::TypePath;
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

/// `wire.wesl`.
pub const WIRE_SHADER: Handle<Shader> = uuid_handle!("6b0e2f97-41ad-4c83-9d5e-f2a87c1b3e60");

/// `wire.wesl`'s `WireLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, PartialEq)]
pub struct WireLook {
    /// rgb: the metal in the full sun; w: how much of that its shaded side keeps.
    pub metal: Vec4,
    /// xyz: towards the sun; w: the power of its share of a pixel by which a far wire shows.
    pub sun: Vec4,
    /// x: from how far (m) it fades, and y: by where it has gone.
    pub fades: Vec4,
}

/// Wires as ribbons turned to the viewer.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct WireMaterial {
    #[uniform(0)]
    pub look: WireLook,
}

impl Material for WireMaterial {
    fn vertex_shader() -> ShaderRef {
        WIRE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        WIRE_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // A ribbon turned to the viewer may show either side.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Registers the wires' material plugin if not already added. Returns `true` if newly added.
pub fn register_wire_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<WireMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<WireMaterial>::default());
    true
}
