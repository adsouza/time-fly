//! The mist over the great waterfalls, with the rainbow in it.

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

/// `mist.wesl`.
pub const MIST_SHADER: Handle<Shader> = uuid_handle!("0b7d3c52-61fe-4a8d-9d27-5e9a4c18f3b6");

/// How far toward the eye falling water is drawn, as a pipeline's depth bias: by 2% to 4% of its
/// distance, whatever that is. The ground's quads grow with distance too (to 3% of it), and where
/// one spans the cliff's foot its slope would stand out through the sheet in spikes of rock.
pub const SHEET_FORWARD: i32 = 335_544;
/// The same for the spray, twice as far: always before its sheet.
const SPRAY_FORWARD: i32 = 2 * SHEET_FORWARD;

/// `mist.wesl`'s `MistLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, PartialEq)]
pub struct MistLook {
    /// x, y: the wind along the region's +x and +z (m/s); z: how long a puff lives (s); w: how
    /// much of the sun's light the drops scatter to every side.
    pub drift: Vec4,
    /// x: the main bow's strength against the sun's light; y: the second one's; z: the share of
    /// the sky's light the mist gives back; w: how near the eye (m) a puff has thinned to half.
    pub bow: Vec4,
    /// x: 1 for splashes, which fly up and fall back as clouds of drops, 0 for mist, which drifts.
    pub splash: Vec4,
}

/// Puffs of spray that rise from a fall's foot.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct MistMaterial {
    #[uniform(0)]
    pub look: MistLook,
}

impl Material for MistMaterial {
    fn vertex_shader() -> ShaderRef {
        MIST_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        MIST_SHADER.into()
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
        // A puff turns to the viewer whichever way round its corners come.
        descriptor.primitive.cull_mode = None;
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.bias.constant = SPRAY_FORWARD;
        }
        Ok(())
    }
}

/// Registers the mist's material plugin if not already added. Returns `true` if newly added.
pub fn register_mist_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<MistMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<MistMaterial>::default());
    true
}
