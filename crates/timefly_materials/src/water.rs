//! Water material types and plugin registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_math::Vec4;
use bevy_mesh::MeshVertexBufferLayoutRef;
use bevy_pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::Reflect;
#[cfg(not(feature = "webgl"))]
use bevy_render::render_resource::AsBindGroup;
use bevy_render::render_resource::{
    RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};
use bevy_utils::default;

use crate::gpu_table::Table;

/// `water.wesl`: the sea and lakes.
pub const WATER_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e31");

/// The sea's look uniform (`WaterLook` in `water.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct WaterLook {
    /// shallow colour (linear); `w`: depth scale (m).
    pub shallow: Vec4,
    /// deep colour (linear); `w`: foam depth (m).
    pub deep: Vec4,
    /// The sky's zenith (linear) for the Fresnel reflection; `w`: `WATER_F0`.
    pub sky_zenith: Vec4,
    /// The sky's horizon (linear); `w`: depth pull.
    pub sky_horizon: Vec4,
    /// `x`: pull (m); `y`: calm from (m); `z`: calm to (m); `w`: reserved.
    pub pull: Vec4,
    /// shallow far colour (linear); `w`: 1 for the see-through shallows material, 0 for solid.
    pub shallow_far: Vec4,
    /// `x`: swell amplitude (m); `y`, `z`: swell fade AGL (m); `w`: min vertices per wave.
    pub swell: Vec4,
    /// `x`: swash period (s); `y`: swash phase scale (m); `z`: swash depth (m); `w`: foam width (m).
    pub swash: Vec4,
    /// `xy`: region-local wind direction; `zw`: half sides (m) of the moving grid and splashes lattice.
    pub wind: Vec4,
    /// `x`: band slope; `y`: band patch (m); `z`, `w`: swell fade depth (m).
    pub bands: Vec4,
    /// The rivers' flow map: `x`: period (s); `y`: normal scale (m); `z`: rapid foam; `w`: rapid scroll.
    pub flow: Vec4,
    /// Clear river colour (linear); `w`: silt speed min (m/s).
    pub river_clear: Vec4,
    /// Silty river colour (linear); `w`: silt speed max (m/s).
    pub river_silty: Vec4,
    /// The six directional waves: three displaced swell components, then three normal-only bands.
    pub waves: [Vec4; 6],
    pub basins: [Vec4; 8],
}

/// The sea's material.
pub type WaterMaterial = ExtendedMaterial<StandardMaterial, WaterExtension>;

/// The water's extension of `StandardMaterial`: the terrain's patch buffer and the fields' water
/// textures (shared, never copied) and its look.
#[derive(Asset, Reflect, Debug, Clone)]
#[cfg_attr(not(feature = "webgl"), derive(AsBindGroup))]
pub struct WaterExtension {
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only))]
    pub patches: Table,
    /// `TerrainScene::inner_water` (`Rgba32Uint`, read with `textureLoad`).
    #[cfg_attr(not(feature = "webgl"), texture(101, sample_type = "u_int"))]
    pub inner_water: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), texture(102, sample_type = "u_int"))]
    pub apron_water: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), uniform(103))]
    pub look: WaterLook,
    /// The terrain's ground-feature records (`TerrainScene::volcanic_features`), at the
    /// terrain's own binding: a gorge's water and the ground cut under it.
    #[cfg_attr(not(feature = "webgl"), storage(115, read_only))]
    pub volcanic_features: Table,
}

#[cfg(feature = "webgl")]
crate::gpu_table::webgl_bind_group!(
    WaterExtension,
    label = "water_extension",
    (table_tex 100, patches, vf),
    (tex 101, inner_water, vf, u, d2),
    (tex 102, apron_water, vf, u, d2),
    (uniform 103, look, vf),
    (table_tex 115, volcanic_features, vf),
    (table_ubo 121, patches, vf),
);

impl MaterialExtension for WaterExtension {
    fn vertex_shader() -> ShaderRef {
        WATER_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        WATER_SHADER.into()
    }
    // The sea neither casts shadows nor sits in a prepass (it pulls its depth toward the camera
    // in the main pass only).
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Its depth bias only sorts it: the vertex stage sets its depth.
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.bias = default();
        }
        Ok(())
    }
}

/// Registers the water material plugin.
pub fn register_water_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<WaterMaterial>::default());
}
