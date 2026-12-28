//! Globe materials and uniform parameters.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_material::AlphaMode;
use bevy_math::{UVec4, Vec3, Vec4};
use bevy_mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy_pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy_reflect::TypePath;
use bevy_render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
};
use bevy_render::storage::ShaderBuffer;
use bevy_shader::{Shader, ShaderDefVal, ShaderRef};

use crate::aurora::AuroraParams;
use crate::gpu_table::Table;

/// `globe.wesl`: plates, ocean shell, recent globe, and bridge composite.
pub const GLOBE_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e01");
/// `atmosphere.wesl`: the painterly atmosphere rim.
pub const ATMOSPHERE_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e02");

/// Depth compare used by deep-time plate pieces (reverse-Z).
pub const PIECE_DEPTH_COMPARE: CompareFunction = CompareFunction::GreaterEqual;

/// Pipeline label for the bridge composite pass.
pub const COMPOSITE_PIPELINE_LABEL: &str = "timefly_bridge_composite";

/// Uniform shared by the globe surfaces (`GlobeParams` in `globe.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq)]
pub struct GlobeParams {
    /// World direction toward the sun (`w` unused).
    pub sun_dir: Vec4,
    /// Deep: `(younger anomaly m, older anomaly m, older weight, cube size)`. Recent: `(0, 0,
    /// older weight, cube size)`. Composite: `(0, 0, deep weight, 0)`.
    pub endpoint: Vec4,
    /// `(radius km, exaggeration, ocean fallback m, ocean shell depth km)`.
    pub shape: Vec4,
    /// `x = 1`: verification view (pieces draw their plate index).
    /// `y`: the globe bench's cost probes.
    pub debug: Vec4,
    /// Continuous detail: `x = 1` once the 5′ overview is bound,
    /// `y` the deep endpoints that read present-day ETOPO (bit 0 younger, bit 1 older).
    pub detail: Vec4,
    /// Detail seeds: `x` the region seed (geographic keys, the recent globe).
    pub seeds: UVec4,
    /// The tile clipmap's valid nodes on its 1′ and 2′ levels:
    /// `(first row, first column, rows, columns)`, no rows while a level is unused.
    pub clip_fine: Vec4,
    pub clip_coarse: Vec4,
    /// The era's rivers and lakes: `(strength, river buckets per face side, data texture width,
    /// where the run caps start in the points image)`; strength 0 draws none.
    pub water: Vec4,
    /// The handoff paint: `(strength, 0, 0, 0)`; strength 0 keeps the globe's own palette.
    pub paint: Vec4,
}

impl GlobeParams {
    pub fn from_raw(endpoint: Vec4, sun: Vec3, shape: Vec4, region_seed: u32) -> GlobeParams {
        GlobeParams {
            sun_dir: sun.normalize_or_zero().extend(0.0),
            endpoint,
            shape,
            debug: Vec4::ZERO,
            detail: Vec4::ZERO,
            seeds: UVec4::new(region_seed, 0, 0, 0),
            clip_fine: Vec4::ZERO,
            clip_coarse: Vec4::ZERO,
            water: Vec4::ZERO,
            paint: Vec4::ZERO,
        }
    }

    pub fn with_debug(mut self, debug: bool) -> GlobeParams {
        self.debug = Vec4::new(if debug { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0);
        self
    }

    /// The globe bench's cost probes.
    pub fn with_probes(mut self, bits: u32) -> GlobeParams {
        self.debug.y = bits as f32;
        self
    }

    pub fn probes(&self) -> u32 {
        self.debug.y as u32
    }

    /// The continuous detail's inputs: whether the overview is bound, and which deep endpoints
    /// read present-day ETOPO (bit 0 younger, bit 1 older).
    pub fn with_detail(mut self, overview: bool, etopo_endpoints: u32) -> GlobeParams {
        self.detail = Vec4::new(
            if overview { 1.0 } else { 0.0 },
            etopo_endpoints as f32,
            0.0,
            0.0,
        );
        self
    }

    /// The tile clipmap's valid rectangles, packed as `(row0, col0, rows, cols)`, fine level first.
    pub fn with_clip_rects(mut self, clip_fine: Vec4, clip_coarse: Vec4) -> GlobeParams {
        self.clip_fine = clip_fine;
        self.clip_coarse = clip_coarse;
        self
    }

    /// The era's water: how strongly it draws, river buckets per face side, data texture width, and
    /// where the run caps start in the points image.
    pub fn with_water_raw(
        mut self,
        strength: f32,
        bucket_n: u32,
        data_texture_width: f32,
        run_base: u32,
    ) -> GlobeParams {
        self.water = Vec4::new(
            strength,
            bucket_n as f32,
            data_texture_width,
            run_base as f32,
        );
        self
    }

    /// The handoff paint: how far the land blends toward the era's region colours (0 none, 1 whole).
    pub fn with_paint(mut self, strength: f32) -> GlobeParams {
        self.paint = Vec4::new(strength, 0.0, 0.0, 0.0);
        self
    }

    /// The parameters the globe's own systems keep live between view changes (the water and
    /// the paint), taken from `live`.
    pub fn keeping_live(self, live: &GlobeParams) -> GlobeParams {
        GlobeParams {
            water: live.water,
            paint: live.paint,
            ..self
        }
    }

    pub fn with_sun(mut self, sun: Vec3) -> GlobeParams {
        self.sun_dir = sun.normalize_or_zero().extend(0.0);
        self
    }
}

fn push_def(descriptor: &mut RenderPipelineDescriptor, def: &'static str) {
    descriptor
        .vertex
        .shader_defs
        .push(ShaderDefVal::Bool(def.into(), true));
    if let Some(fragment) = descriptor.fragment.as_mut() {
        fragment
            .shader_defs
            .push(ShaderDefVal::Bool(def.into(), true));
    }
}

fn position_only_layout(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.vertex.buffers = vec![
        layout
            .0
            .get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?,
    ];
    Ok(())
}

/// The deep-time globe's rigid plates, drawn as level-of-detail patches per plate.
///
/// Its five tables, 11 textures and Bevy's 4 are more than WebGL2's 16, so there the tables share
/// one texture ([`crate::gpu_table::TableStack`]).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PlateMaterial {
    #[uniform(0)]
    pub params: GlobeParams,
    /// The younger endpoint's PaleoDEM.
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub younger: Handle<Image>,
    /// The older endpoint's PaleoDEM.
    #[texture(3, dimension = "cube")]
    #[sampler(4)]
    pub older: Handle<Image>,
    /// `array<Plate>`, one `PlateGpu` per plate index.
    #[cfg_attr(not(feature = "webgl"), storage(5, read_only))]
    pub plates: Handle<ShaderBuffer>,
    /// One flag word per interval list.
    #[cfg_attr(not(feature = "webgl"), storage(6, read_only))]
    pub list_flags: Handle<ShaderBuffer>,
    /// The 5′ present-day overview, for the endpoints that read ETOPO.
    #[texture(7)]
    #[sampler(8)]
    pub overview: Handle<Image>,
    /// The tile clipmap's 1′ level.
    #[texture(9)]
    #[sampler(10)]
    pub clip_fine: Handle<Image>,
    /// Its 2′ level (sampled with the 1′ level's sampler).
    #[texture(11)]
    pub clip_coarse: Handle<Image>,
    /// Each 5° tile's clipmap weight.
    #[texture(12)]
    #[sampler(13)]
    pub tile_weights: Handle<Image>,
    /// The plates' level-of-detail patches.
    /// On WebGL2 all five tables, a layer each: these, `plates`, `list_flags`, `footprints` and
    /// `era_plates`.
    #[cfg_attr(not(feature = "webgl"), storage(14, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(14, dimension = "2d_array", sample_type = "u_int")
    )]
    pub patches: Table,
    /// The footprint table.
    #[cfg_attr(not(feature = "webgl"), storage(15, read_only))]
    pub footprints: Handle<ShaderBuffer>,
    /// The seam weights per footprint cell.
    #[texture(16, dimension = "cube")]
    #[sampler(17)]
    pub seams: Handle<Image>,
    /// The plates that may cover each era-space cell at the current age, rewritten per age.
    #[cfg_attr(not(feature = "webgl"), storage(18, read_only))]
    pub era_plates: Handle<ShaderBuffer>,
    /// The era's lake levels, gathered at the four nodes a bilinear sample reads.
    #[texture(19, dimension = "cube")]
    #[sampler(20)]
    pub lakes: Handle<Image>,
    /// The rivers' bucket lists.
    #[texture(21, sample_type = "u_int")]
    pub river_index: Handle<Image>,
    /// The rivers' points.
    #[texture(22, sample_type = "float", filterable = false)]
    pub river_points: Handle<Image>,
    /// The era's region colours for the handoff, read with the lakes' sampler.
    #[texture(23, dimension = "cube")]
    pub paint: Handle<Image>,
}

impl Material for PlateMaterial {
    fn vertex_shader() -> ShaderRef {
        GLOBE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        GLOBE_SHADER.into()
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
        push_def(descriptor, "PLATE_PIECES");
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_compare = Some(PIECE_DEPTH_COMPARE);
        }
        position_only_layout(descriptor, layout)
    }
}

/// The continuous ocean shell under the deep-time pieces, tinted by geographic bathymetry.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct OceanMaterial {
    #[uniform(0)]
    pub params: GlobeParams,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub younger: Handle<Image>,
    #[texture(3, dimension = "cube")]
    #[sampler(4)]
    pub older: Handle<Image>,
    /// The era's lake levels, for the gap land between plates.
    #[texture(19, dimension = "cube")]
    #[sampler(20)]
    pub lakes: Handle<Image>,
    /// The rivers' bucket lists.
    #[texture(21, sample_type = "u_int")]
    pub river_index: Handle<Image>,
    /// The rivers' points.
    #[texture(22, sample_type = "float", filterable = false)]
    pub river_points: Handle<Image>,
    /// The era's region colours for the handoff, read with the lakes' sampler.
    #[texture(23, dimension = "cube")]
    pub paint: Handle<Image>,
}

impl Material for OceanMaterial {
    fn vertex_shader() -> ShaderRef {
        GLOBE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        GLOBE_SHADER.into()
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
        push_def(descriptor, "OCEAN_SHELL");
        position_only_layout(descriptor, layout)
    }
}

/// The fixed geographic globe of the recent (ICE-6G_C) path.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RecentGlobeMaterial {
    #[uniform(0)]
    pub params: GlobeParams,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub younger: Handle<Image>,
    #[texture(3, dimension = "cube")]
    #[sampler(4)]
    pub older: Handle<Image>,
    /// The present-day ICE-6G frame (timeline frame 0).
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    pub present: Handle<Image>,
    /// The 5′ present-day overview.
    #[texture(7)]
    #[sampler(8)]
    pub overview: Handle<Image>,
    /// The tile clipmap's 1′ level.
    #[texture(9)]
    #[sampler(10)]
    pub clip_fine: Handle<Image>,
    /// Its 2′ level (sampled with the 1′ level's sampler).
    #[texture(11)]
    pub clip_coarse: Handle<Image>,
    /// Each 5° tile's clipmap weight.
    #[texture(12)]
    #[sampler(13)]
    pub tile_weights: Handle<Image>,
    /// The selected level-of-detail patches: slot `i` is drawn by the patch entity whose `MeshTag`
    /// is `i`.
    #[cfg_attr(not(feature = "webgl"), storage(14, read_only))]
    #[cfg_attr(feature = "webgl", texture(14, sample_type = "u_int"))]
    pub patches: Table,
    /// The era's lake levels, gathered at the four nodes a bilinear sample reads.
    #[texture(19, dimension = "cube")]
    #[sampler(20)]
    pub lakes: Handle<Image>,
    /// The rivers' bucket lists.
    #[texture(21, sample_type = "u_int")]
    pub river_index: Handle<Image>,
    /// The rivers' points.
    #[texture(22, sample_type = "float", filterable = false)]
    pub river_points: Handle<Image>,
    /// The era's region colours for the handoff, read with the lakes' sampler.
    #[texture(23, dimension = "cube")]
    pub paint: Handle<Image>,
}

impl Material for RecentGlobeMaterial {
    fn vertex_shader() -> ShaderRef {
        GLOBE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        GLOBE_SHADER.into()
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
        push_def(descriptor, "RECENT_GLOBE");
        position_only_layout(descriptor, layout)
    }
}

/// The bridge crossfade: the recent and deep globe views, mixed in linear colour.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct CompositeMaterial {
    #[uniform(0)]
    pub params: GlobeParams,
    #[texture(1)]
    pub recent_view: Handle<Image>,
    #[texture(3)]
    pub deep_view: Handle<Image>,
}

impl Material for CompositeMaterial {
    fn vertex_shader() -> ShaderRef {
        GLOBE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        GLOBE_SHADER.into()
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
        descriptor.label = Some(COMPOSITE_PIPELINE_LABEL.into());
        push_def(descriptor, "COMPOSITE");
        descriptor.primitive.cull_mode = None;
        position_only_layout(descriptor, layout)
    }
}

/// The painterly atmosphere rim and the auroras in it, drawn once over whichever globe is showing.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct AtmosphereMaterial {
    #[uniform(0)]
    pub params: GlobeParams,
    #[uniform(1)]
    pub aurora: AuroraParams,
}

impl Material for AtmosphereMaterial {
    fn vertex_shader() -> ShaderRef {
        ATMOSPHERE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        ATMOSPHERE_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        // The rim covers what is behind it and the auroras add to it.
        AlphaMode::Premultiplied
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
        position_only_layout(descriptor, layout)
    }
}

/// Registers all five globe material plugins.
pub fn register_globe_materials(app: &mut App) {
    app.add_plugins((
        MaterialPlugin::<PlateMaterial>::default(),
        MaterialPlugin::<OceanMaterial>::default(),
        MaterialPlugin::<RecentGlobeMaterial>::default(),
        MaterialPlugin::<CompositeMaterial>::default(),
        MaterialPlugin::<AtmosphereMaterial>::default(),
    ));
}
