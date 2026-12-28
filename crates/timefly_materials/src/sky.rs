//! Sky dome material types and plugin registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_math::Vec4;
use bevy_mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy_pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy_reflect::{Reflect, TypePath};
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

use crate::aurora::AuroraParams;

/// `sky.wesl`: the gradient dome.
pub const SKY_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e21");

/// The dome's uniform (`SkyParams` in `sky.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct SkyParams {
    /// `rgb`: linear colour overhead; `w`: sine of height over horizon where sky starts turning.
    pub zenith: Vec4,
    /// Linear colour at the horizon.
    pub horizon: Vec4,
    /// `xyz`: direction toward the sun; `w`: the glow's strength.
    pub sun: Vec4,
    /// The sun's linear colour.
    pub sun_color: Vec4,
    /// Below the horizon: `rgb` fog's linear colour, `w` its sun glow.
    pub fog: Vec4,
    /// Below the horizon: `rgb` sun's linear colour times illuminance, `w` fog's sun exponent.
    pub fog_sun: Vec4,
}

/// What the night adds to the dome (`NightSky` in `sky.wesl`), in the region's own axes (x east, y
/// up, z south). The default is a day's: nothing.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct NightSky {
    /// `x`: how much of the night there is (0..1); `y`: what brings a colour meant for the screen
    /// up to the camera's lowered exposure.
    pub state: Vec4,
    /// `xz`: the render origin from the region's centre (Earth radii).
    pub origin: Vec4,
    /// `xyz`: the Milky Way's north pole; `w`: its brightness.
    pub galactic_pole: Vec4,
    /// `xyz`: the Milky Way's centre.
    pub galactic_centre: Vec4,
    pub aurora: AuroraParams,
}

/// The gradient sky dome's material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub params: SkyParams,
    #[uniform(1)]
    pub night: NightSky,
}

impl Material for SkyMaterial {
    fn vertex_shader() -> ShaderRef {
        SKY_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SKY_SHADER.into()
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
        // Seen from inside, at infinite depth: never culled, never writes depth.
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
}

/// Registers the sky material plugin.
pub fn register_sky_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<SkyMaterial>::default());
}
