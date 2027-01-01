//! Terrain materials (`PlainMaterial`, `GroundPaint`, `TerrainExtension`, `TerrainMaterial`).

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_derive::{Deref, DerefMut};
use bevy_image::Image;
use bevy_material::{AlphaMode, OpaqueRendererMethod};
use bevy_math::Vec4;
use bevy_mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat};
use bevy_pbr::{
    ExtendedMaterial, Material, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPipeline, MaterialPipelineKey, MaterialPlugin, StandardMaterial, StandardMaterialKey,
    StandardMaterialUniform,
};
use bevy_reflect::Reflect;
use bevy_render::render_asset::RenderAssets;
use bevy_render::render_resource::{
    AsBindGroup, AsBindGroupShaderType, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
};
use bevy_render::storage::ShaderBuffer;
use bevy_render::texture::GpuImage;
use bevy_shader::{Shader, ShaderDefVal, ShaderRef};

use crate::gpu_table::Table;

/// `ground.wesl`: the main-pass vertex and fragment shaders.
pub const GROUND_SHADER: Handle<Shader> = uuid_handle!("5b0c1c6e-1df1-4b2e-8e0a-0d5c5f1a7001");
/// `terrain_prepass.wesl`: the prepass and shadow vertex shader.
pub const TERRAIN_PREPASS_SHADER: Handle<Shader> =
    uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e12");

/// Marks a mesh whose ground has no holes. Its values mean nothing and no shader reads them.
pub const ATTRIBUTE_SOLID: MeshVertexAttribute =
    MeshVertexAttribute::new("TimeflySolidGround", 0x7f1e_0a02, VertexFormat::Unorm8x4);

/// The most boxes of flower fields a region is painted with.
pub const FLOWER_FIELDS: usize = 8;
/// How many stretches of land in bloom the look has room for (`BLOOMS` in `terrain.wesl`).
pub const BLOOMS: usize = 4;

/// How many mine mouths `TerrainLook` carries.
pub const MOUTHS: usize = 2;

/// A [`StandardMaterial`] that binds only its uniform. Bevy's binds six textures even where it has
/// none, and the ground needs their places ([`TerrainExtension`]). Its mesh must have no UVs, so
/// that Bevy's shader reads no texture.
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default, Deref, DerefMut)]
#[uniform(0, StandardMaterialUniform)]
#[bind_group_data(StandardMaterialKey)]
pub struct PlainMaterial {
    pub standard: StandardMaterial,
}

impl AsBindGroupShaderType<StandardMaterialUniform> for PlainMaterial {
    fn as_bind_group_shader_type(
        &self,
        images: &RenderAssets<GpuImage>,
    ) -> StandardMaterialUniform {
        self.standard.as_bind_group_shader_type(images)
    }
}

impl From<&PlainMaterial> for StandardMaterialKey {
    fn from(material: &PlainMaterial) -> Self {
        (&material.standard).into()
    }
}

impl Material for PlainMaterial {
    fn vertex_shader() -> ShaderRef {
        StandardMaterial::vertex_shader()
    }

    fn fragment_shader() -> ShaderRef {
        StandardMaterial::fragment_shader()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        StandardMaterial::prepass_fragment_shader()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        StandardMaterial::deferred_fragment_shader()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.standard.alpha_mode()
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        self.standard.opaque_render_method()
    }

    fn depth_bias(&self) -> f32 {
        self.standard.depth_bias()
    }

    fn reads_view_transmission_texture(&self) -> bool {
        self.standard.reads_view_transmission_texture()
    }

    fn specialize(
        pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let key = MaterialPipelineKey {
            mesh_key: key.mesh_key,
            bind_group_data: key.bind_group_data,
        };
        StandardMaterial::specialize(pipeline, descriptor, layout, key)
    }
}

/// The painterly look's uniform (`TerrainLook` in `terrain_cdlod.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct TerrainLook {
    /// `rgb`: the hue shadowed light shifts toward, scaled to luminance 1; `a`: the shift's strength.
    pub shadow: Vec4,
    /// `x`: full-sun illumination; `y`: ramp amount; `z`: brush strength; `w`: centre latitude (deg).
    pub light: Vec4,
    /// `x`: relief exaggeration; `y`: sea-level anomaly (m); `z`: snow shade floor; `w`: snow hue factor.
    pub relief: Vec4,
    /// `xyz`: region centre unit direction in era frame; `w`: `EARTH_RADIUS_M`.
    pub frame_center: Vec4,
    /// `xyz`: the unit tangent toward north at the centre (region-local `-z`); `w`: the ground
    /// tile level bias (`saved_lens().x` in `ground.wesl`).
    pub frame_north: Vec4,
    /// `xyz`: the unit tangent toward east at the centre (region-local `+x`); `w`: the ground
    /// tile anisotropic stretch (`saved_lens().y` in `ground.wesl`).
    pub frame_east: Vec4,
    /// Dunes are enabled when w is one.
    pub wind: Vec4,
    /// `x`: dune spacing; `y`: small dune spacing; `z`: dune period; `w`: small dune period.
    pub dunes: Vec4,
    /// `x`: sand sea scale; `y`: band scale; `z`: band warp; `w`: band min slope.
    pub patterns: Vec4,
    /// `xyz`: unit direction toward the region's sun; `w`: 1 where the region has garden suburbs.
    pub sun: Vec4,
    /// `x`: canopy floor range; `y`: canopy floor band; `z`: era has forests; `w`: modern roofscape.
    pub plants: Vec4,
    /// Longitude and latitude rates and centre phase, two waves per wind belt.
    pub dune_waves: [Vec4; 12],
    /// Where the tunnels of up to [`MOUTHS`] mines come out of the hill.
    pub mouths: [Vec4; 2 * MOUTHS],
    /// The region's sky zenith (linear) and `WATER_F0`.
    pub sky_zenith: Vec4,
    /// The horizon's colour (linear); `w`: 1 where no wood lines the rivers.
    pub sky_horizon: Vec4,
    /// The [`FLOWER_FIELDS`] parts of the region whose fields may be in flower, two to each: the
    /// box (local m: west, north, east, south); then the rolls of the fields under the flower
    /// (from, to) and which flower (`timefly_core::landuse::crops::Crop`). Zeros past the last.
    pub flowers: [Vec4; 2 * FLOWER_FIELDS],
    /// The [`BLOOMS`] stretches of land in bloom (`timefly_core::vegetation::blooms`), three to
    /// each: the box (local m: west, north, east, south); its colour (linear) and strength; then
    /// the heights (m) it grows between, how wide its drifts are (m; 0 for the crowns of trees)
    /// and the noise's level at the edge of one. Zeros past the last.
    pub blooms: [Vec4; 3 * BLOOMS],
}

/// The drawn ground's material.
pub type TerrainMaterial = ExtendedMaterial<PlainMaterial, TerrainExtension>;

/// What the ground's paint reads: the tiles of `ground_tiles` are drawn with it.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "webgl"), derive(AsBindGroup))]
pub struct GroundPaint {
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only, visibility(fragment)))]
    pub patches: Table,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(101, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub inner_height: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(102, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub apron_height: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(103, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub inner_surface: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(104, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub apron_surface: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(105, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub palette: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), uniform(106, visibility(fragment)))]
    pub look: TerrainLook,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(107, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub inner_ecology: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(108, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub apron_ecology: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), storage(109, read_only, visibility(fragment)))]
    pub coarse_paint_noise: Table,
    /// Both fields' land use.
    #[cfg_attr(
        not(feature = "webgl"),
        texture(112, sample_type = "float", filterable = false, visibility(fragment))
    )]
    pub landuse: Handle<Image>,
    /// The inner field's water, for the wet bank.
    #[cfg_attr(
        not(feature = "webgl"),
        texture(113, sample_type = "u_int", visibility(fragment))
    )]
    pub inner_water: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), storage(115, read_only, visibility(fragment)))]
    pub volcanic_features: Table,
    /// The exposed rail cuttings. The paint doesn't read them: the drawn ground does.
    pub rail_cuts: Handle<ShaderBuffer>,
}

#[cfg(feature = "webgl")]
crate::gpu_table::webgl_bind_group!(
    GroundPaint,
    label = "ground_paint",
    (table_tex 100, patches, f),
    (tex 101, inner_height, f, f_nf, d2),
    (tex 102, apron_height, f, f_nf, d2),
    (tex 103, inner_surface, f, f_nf, d2),
    (tex 104, apron_surface, f, f_nf, d2),
    (tex 105, palette, f, f_nf, d2),
    (uniform 106, look, f),
    (tex 107, inner_ecology, f, f_nf, d2),
    (tex 108, apron_ecology, f, f_nf, d2),
    (table_tex 109, coarse_paint_noise, f),
    (tex 112, landuse, f, f_nf, d2),
    (tex 113, inner_water, f, u, d2),
    (table_tex 115, volcanic_features, f),
    (table_ubo 121, patches, f),
);

/// The CDLOD extension of the terrain's `StandardMaterial`.
///
/// WebGL2 promises 16 textures to both shader stages together, tables included
/// ([`crate::gpu_table`]), and Bevy's view takes 5: binding 100 is vertex-only on WebGL2 because
/// `ground.wesl`'s fragment reads `TerrainParams` from uniform binding 121.
#[derive(Asset, Reflect, Debug, Clone)]
#[cfg_attr(not(feature = "webgl"), derive(AsBindGroup))]
pub struct TerrainExtension {
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only))]
    pub patches: Table,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(101, sample_type = "float", filterable = false, visibility(vertex))
    )]
    pub inner_height: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(102, sample_type = "float", filterable = false, visibility(vertex))
    )]
    pub apron_height: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), uniform(106))]
    pub look: TerrainLook,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(107, sample_type = "float", filterable = false, visibility(vertex))
    )]
    pub inner_ecology: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(108, sample_type = "float", filterable = false, visibility(vertex))
    )]
    pub apron_ecology: Handle<Image>,
    /// The natural surfaces' generated textures.
    #[cfg_attr(
        not(feature = "webgl"),
        texture(110, dimension = "2d_array", visibility(fragment))
    )]
    #[cfg_attr(not(feature = "webgl"), sampler(111, visibility(fragment)))]
    pub natural: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), storage(114, read_only, visibility(fragment)))]
    pub rail_cuts: Table,
    #[cfg_attr(not(feature = "webgl"), storage(115, read_only))]
    pub volcanic_features: Table,
    /// The ground's saved paint and the table of its tiles.
    #[cfg_attr(
        not(feature = "webgl"),
        texture(116, dimension = "2d_array", visibility(fragment))
    )]
    #[cfg_attr(not(feature = "webgl"), sampler(119, visibility(fragment)))]
    pub saved_albedo: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(117, dimension = "2d_array", visibility(fragment))
    )]
    pub saved_shape: Handle<Image>,
    #[cfg_attr(
        not(feature = "webgl"),
        texture(118, dimension = "2d_array", visibility(fragment))
    )]
    pub saved_kinds: Handle<Image>,
    /// WebGL2 has it in the last layer of [`Self::saved_kinds`].
    #[cfg_attr(not(feature = "webgl"), storage(120, read_only, visibility(fragment)))]
    pub saved_table: Handle<ShaderBuffer>,
}

#[cfg(feature = "webgl")]
crate::gpu_table::webgl_bind_group!(
    TerrainExtension,
    label = "terrain_extension",
    // Vertex-only on WebGL2: `ground.wesl` fragment reads `TerrainParams` from binding 121.
    (table_tex 100, patches, v),
    (tex 101, inner_height, v, f_nf, d2),
    (tex 102, apron_height, v, f_nf, d2),
    (uniform 106, look, vf),
    (tex 107, inner_ecology, v, f_nf, d2),
    (tex 108, apron_ecology, v, f_nf, d2),
    (tex 110, natural, f, f_lin, arr),
    (sampler 111, natural, f, filtering),
    (table_tex 114, rail_cuts, f),
    (table_tex 115, volcanic_features, vf),
    (tex 116, saved_albedo, f, f_lin, arr),
    (tex 117, saved_shape, f, f_lin, arr),
    (tex 118, saved_kinds, f, f_lin, arr),
    (sampler 119, saved_albedo, f, filtering),
    (table_ubo 121, patches, vf),
);

impl MaterialExtension for TerrainExtension {
    fn vertex_shader() -> ShaderRef {
        GROUND_SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        GROUND_SHADER.into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        TERRAIN_PREPASS_SHADER.into()
    }

    fn deferred_vertex_shader() -> ShaderRef {
        TERRAIN_PREPASS_SHADER.into()
    }

    // The region camera's depth prepass is the plants' (M4 Task 13c): the terrain draws its
    // depth in the main pass only. Its prepass shader still draws the sun's shadow maps.
    fn enable_prepass() -> bool {
        false
    }

    // Ground with no holes in it draws without the shader's `discard`.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if layout.0.contains(ATTRIBUTE_SOLID)
            && let Some(fragment) = descriptor.fragment.as_mut()
        {
            fragment.shader_defs.push("SOLID_GROUND".into());
        }
        drop_uvs(descriptor);
        Ok(())
    }
}

/// Draws a mesh with UVs, such as the surveyed shores', as if it had none: the ground reads its
/// textures by place. With UVs Bevy's material code would sample its own after the shader's early
/// return for fog, which Chrome refuses to compile, and one refused pipeline stops all drawing.
pub fn drop_uvs(descriptor: &mut RenderPipelineDescriptor) {
    let fragment = descriptor.fragment.as_mut().map(|f| &mut f.shader_defs);
    for defs in std::iter::once(&mut descriptor.vertex.shader_defs).chain(fragment) {
        defs.retain(
            |def| !matches!(def, ShaderDefVal::Bool(name, _) if name.starts_with("VERTEX_UVS")),
        );
    }
}

/// Registers the terrain material plugin.
pub fn register_terrain_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<TerrainMaterial>::default());
}
