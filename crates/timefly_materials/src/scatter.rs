//! Scatter material types and plugin registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_math::{UVec4, Vec4};
use bevy_pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, StandardMaterial};
use bevy_reflect::Reflect;
#[cfg(not(feature = "webgl"))]
use bevy_render::render_resource::AsBindGroup;
use bevy_render::render_resource::ShaderType;
use bevy_shader::{Shader, ShaderRef};

use crate::gpu_table::Table;

/// `scatter.wesl`: boulders, foam collars, and floating ice.
pub const SCATTER_SHADER: Handle<Shader> = uuid_handle!("3c0b5d8e-21f4-4a7e-b0c6-9e5d71a42f18");

/// The scatter's material.
pub type ScatterMaterial = ExtendedMaterial<StandardMaterial, ScatterExtension>;

/// The scatter's look uniform (`ScatterLook` in `scatter.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct ScatterLook {
    /// `xy`: the palette texel holding the kind's colour; `z`: the shading mode; `w`: 1 for floating ice.
    pub texel: UVec4,
    /// Solid: hue jitter, value jitter, wet darkening, wet band. Foam: colour (linear), wake length.
    pub colour: Vec4,
    /// `x`: water pull (m); `y`: depth pull share; `z`: Earth radius (m); `w`: foam extra pull (m).
    pub pull: Vec4,
    /// `x`: minimum light floor; `yzw`: unused.
    pub light: Vec4,
    /// Field boulders only: fade share, cap distance (m), cap band share, unused.
    pub field: Vec4,
    /// Field boulders: radii (m) from which a boulder is drawn out to LOD 2, 4 and 6.
    pub reach_radius: Vec4,
    /// Morph starts (m) of LODs 0, 2, 4 and 6.
    pub reach_m: Vec4,
}

impl ScatterLook {
    /// A look of zeros: a stand-in until a region's look is known.
    pub const ZERO: ScatterLook = ScatterLook {
        texel: UVec4::ZERO,
        colour: Vec4::ZERO,
        pull: Vec4::ZERO,
        light: Vec4::ZERO,
        field: Vec4::ZERO,
        reach_radius: Vec4::ZERO,
        reach_m: Vec4::ZERO,
    };
}

/// The scatter's extension of `StandardMaterial`.
#[derive(Asset, Reflect, Debug, Clone)]
#[cfg_attr(not(feature = "webgl"), derive(AsBindGroup))]
pub struct ScatterExtension {
    /// `palette_image()` (`Rgba8UnormSrgb`, read with `textureLoad`).
    #[cfg_attr(
        not(feature = "webgl"),
        texture(102, sample_type = "float", filterable = false)
    )]
    pub palette: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), uniform(101))]
    pub look: ScatterLook,
    /// `TerrainScene::buffer` (its header's field layout).
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only))]
    pub patches: Table,
    /// `TerrainScene::inner_water` (`Rgba32Uint`, read with `textureLoad`).
    #[cfg_attr(not(feature = "webgl"), texture(103, sample_type = "u_int"))]
    pub inner_water: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), texture(104, sample_type = "u_int"))]
    pub apron_water: Handle<Image>,
    /// The natural surfaces' generated textures: the boulders' rock detail.
    #[cfg_attr(not(feature = "webgl"), texture(105, dimension = "2d_array"))]
    #[cfg_attr(not(feature = "webgl"), sampler(106))]
    pub natural: Handle<Image>,
    /// The terrain's ground-feature records (`TerrainScene::volcanic_features`), at the terrain's
    /// own binding: the collars' water follows the rivers' courses where they meet.
    #[cfg_attr(not(feature = "webgl"), storage(115, read_only))]
    pub volcanic_features: Table,
}

#[cfg(feature = "webgl")]
crate::gpu_table::webgl_bind_group!(
    ScatterExtension,
    label = "scatter_extension",
    (table_tex 100, patches, vf),
    (uniform 101, look, vf),
    (tex 102, palette, vf, f_nf, d2),
    (tex 103, inner_water, vf, u, d2),
    (tex 104, apron_water, vf, u, d2),
    (tex 105, natural, vf, f_lin, arr),
    (sampler 106, natural, vf, filtering),
    (table_tex 115, volcanic_features, f),
    (table_ubo 121, patches, vf),
);

impl MaterialExtension for ScatterExtension {
    fn vertex_shader() -> ShaderRef {
        SCATTER_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SCATTER_SHADER.into()
    }
    // Small and many: no shadows cast and no prepass (the region camera's prepass is the
    // plants' alone, M4 Task 13c), so the scatter draws in the main opaque pass only, where its
    // vertex stage's camera is the view.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Registers the scatter material plugin.
pub fn register_scatter_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<ScatterMaterial>::default());
}
