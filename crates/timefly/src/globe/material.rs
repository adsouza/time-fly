//! Globe materials and the GPU data they bind.
//!
//! All globe surfaces share `globe.wesl`, specialised by a shader def per material: the plates'
//! level-of-detail patches (`PLATE_PIECES`), the ocean shell (`OCEAN_SHELL`), the fixed recent globe
//! (`RECENT_GLOBE`) and the bridge crossfade (`COMPOSITE`). The atmosphere has its own shader.
//!
//! Validity is decided on the CPU, in f64, whenever the selected age changes: each plate gets
//! flags for its current and source rotations, and each footprint interval list gets flags for
//! the current age and both source ages ([`list_flags`], using the same
//! [`interval_accepts`] rule as `PlateFootprints::contains`). The GPU only tests bits, so CPU and
//! GPU acceptance cannot diverge at f32-rounded interval bounds such as 305.01 Ma. Rotations are
//! interpolated on the CPU too (shortest-path slerp) and normalised before upload; the shader
//! never interpolates quaternions.

use bevy::asset::RenderAssetUsages;
use bevy::asset::uuid_handle;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::{Quat, UVec4, Vec3, Vec4};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderDefVal, ShaderRef};
use bytemuck::{Pod, Zeroable};
use timefly_core::formats::{DType, Grid, GridKind};
use timefly_core::geodynamics::{CrustModel, PlateIndex, interval_accepts};
use timefly_core::globe::{
    DeepSampling, ELEVATION_EXAGGERATION, OCEAN_GAP_FALLBACK_M, plate_rotations, relative_rotation,
    source_id_ranks,
};
use timefly_core::region::clip::{CLIP_SIZE, NodeRect};
use timefly_core::region::tiles::{TILE_COLS, TILE_ROWS};
use timefly_worldgen::generate::detail_mirror::tracked_seed;

use crate::gpu_table::Table;
use crate::region::REGION_SEED;

pub use timefly_core::globe::EARTH_RADIUS_KM;

use timefly_core::globe::plate_lod::IntervalList;

use super::mesh::PIECE_DEPTH_COMPARE;

/// `globe.wesl`, embedded so the globe renders from any asset root.
pub const GLOBE_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e01");
/// `atmosphere.wesl`.
pub const ATMOSPHERE_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e02");
/// `globe_lod.wesl`: the recent globe's patch placement, imported as `package::globe_lod`.
pub const GLOBE_LOD_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e03");

/// Plate flag: the plate has a rotation at the current age.
pub const PLATE_CURRENT_VALID: u32 = 1;
/// Plate flag: the plate has a rotation at the younger endpoint's source age.
pub const PLATE_SOURCE0_VALID: u32 = 2;
/// Plate flag: the plate has a rotation at the older endpoint's source age.
pub const PLATE_SOURCE1_VALID: u32 = 4;
/// Interval-list flag: the list accepts the current age.
pub const LIST_VALID_NOW: u32 = 1;
/// Interval-list flag: the list accepts the younger endpoint's source age.
pub const LIST_VALID_SOURCE0: u32 = 2;
/// Interval-list flag: the list accepts the older endpoint's source age.
pub const LIST_VALID_SOURCE1: u32 = 4;

/// Below sea level the ocean shell sits this far under the land pieces (km).
pub const OCEAN_SHELL_DEPTH_KM: f32 = 2.0;
/// Ocean-tint depth where a source grid has land that no piece covers (m).
pub const OCEAN_FALLBACK_M: f32 = OCEAN_GAP_FALLBACK_M as f32;
/// The atmosphere shell's radius relative to the Earth's: above the highest exaggerated peak.
pub const ATMOSPHERE_RADIUS_FACTOR: f32 = 1.045;

/// One plate as the shader reads it (`Plate` in `globe.wesl`): 96 bytes.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct PlateGpu {
    /// Current-age rotation `[x, y, z, w]`, normalised (identity when invalid).
    pub current: [f32; 4],
    /// Source-frame rotations of the younger and older endpoints.
    pub sources: [[f32; 4]; 2],
    /// `source * current⁻¹` per endpoint ([`relative_rotation`]): era frame to source frame,
    /// exactly the identity for a frame shown at its own source age.
    pub relative: [[f32; 4]; 2],
    pub flags: u32,
    /// The region detail seed of the plate's tracked crust ([`tracked_seed`]), so the globe's
    /// continuous detail draws the relief its regions generate.
    pub detail_seed: u32,
    /// The plate's source-ID rank ([`source_id_ranks`]): where plates' land ties exactly in
    /// depth, the shader moves each nearer by the tied plates it outranks, so the lowest source
    /// ID wins whatever order the GPU draws the patches in.
    pub tie_rank: u32,
    pub _pad: u32,
}

/// Every plate's GPU record for a deep sampling, indexed by plate index.
pub fn plate_gpu_data(crust: &CrustModel, sampling: &DeepSampling) -> Vec<PlateGpu> {
    let rotations = crust.rotations();
    let count = rotations.plate_ids.len() as u32;
    let ranks = source_id_ranks(rotations);
    (0..count)
        .map(|plate| {
            let r = plate_rotations(rotations, PlateIndex(plate), sampling);
            let bits = [
                (r.current, PLATE_CURRENT_VALID),
                (r.sources[0], PLATE_SOURCE0_VALID),
                (r.sources[1], PLATE_SOURCE1_VALID),
            ];
            let flags = bits
                .iter()
                .filter(|(q, _)| q.is_some())
                .fold(0, |acc, (_, bit)| acc | bit);
            let array = |q: Option<Quat>| q.unwrap_or(Quat::IDENTITY).normalize().to_array();
            let current = r.current.unwrap_or(Quat::IDENTITY).normalize();
            let relative = r.sources.map(|q| {
                relative_rotation(q.unwrap_or(Quat::IDENTITY).normalize(), current).to_array()
            });
            PlateGpu {
                current: array(r.current),
                sources: r.sources.map(array),
                relative,
                flags,
                detail_seed: tracked_seed(rotations.plate_ids[plate as usize], REGION_SEED),
                tie_rank: ranks[plate as usize],
                _pad: 0,
            }
        })
        .collect()
}

/// Validity flags per interval list at `[current, younger source, older source]` ages.
pub fn list_flags(lists: &[IntervalList], ages_myr: [f64; 3]) -> Vec<u32> {
    let bits = [LIST_VALID_NOW, LIST_VALID_SOURCE0, LIST_VALID_SOURCE1];
    lists
        .iter()
        .map(|list| {
            (0..3)
                .filter(|&i| {
                    list.intervals
                        .iter()
                        .any(|&(y, o)| interval_accepts(y, o, ages_myr[i]))
                })
                .fold(0, |acc, i| acc | bits[i])
        })
        .collect()
}

/// Where the vertex stage puts a plate-fixed direction: rotated by the current rotation.
pub fn piece_world_dir(plate: &PlateGpu, plate_fixed_dir: Vec3) -> Vec3 {
    Quat::from_array(plate.current) * plate_fixed_dir
}

/// What a verification-view pixel shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IdPixel {
    /// The ocean shell.
    Ocean,
    /// A plate piece, by plate index.
    Plate(u32),
    /// Frame land on the ocean shell in a coverage gap.
    GapLand,
    /// Anything else: space, the recent globe, or an edge blend.
    Other,
}

/// Decodes an sRGB pixel of the verification view (`plate_id_color` in `globe.wesl`).
pub fn decode_plate_id(rgb: [u8; 3]) -> IdPixel {
    let linear = |b: u8| {
        let c = f32::from(b) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b] = rgb.map(linear);
    if b > 0.98 && r < 0.02 && g < 0.02 {
        return IdPixel::Ocean;
    }
    if b > 0.98 && g > 0.98 && r < 0.02 {
        return IdPixel::GapLand;
    }
    if b > 0.02 {
        return IdPixel::Other;
    }
    let level = |v: f32| {
        let x = v * 15.0;
        ((x - x.round()).abs() < 0.2).then_some(x.round() as u32)
    };
    match (level(r), level(g)) {
        (Some(lo), Some(hi)) if lo + 16 * hi > 0 => IdPixel::Plate(lo + 16 * hi - 1),
        _ => IdPixel::Other,
    }
}

/// Cost probe: the plates draw without their continuous detail (vertices and fragments take the
/// frames' elevation alone), so the globe bench can time what the detail costs.
pub const PROBE_NO_PLATE_DETAIL: u32 = 1;
/// Cost probe: gap land (the ocean shell's, and the skirts') is shaded flat, from one height
/// sample instead of gap_shade's three detailed ones.
pub const PROBE_FLAT_GAP_LAND: u32 = 2;
/// Cost probe: the rivers are left out and the lakes kept, so the globe bench can tell the
/// two parts of the water's cost apart.
pub const PROBE_NO_RIVERS: u32 = 4;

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
    /// `x = 1`: verification view (pieces draw their plate index, see [`decode_plate_id`]).
    /// `y`: the globe bench's cost probes ([`PROBE_NO_PLATE_DETAIL`], [`PROBE_FLAT_GAP_LAND`],
    /// [`PROBE_NO_RIVERS`]).
    pub debug: Vec4,
    /// Continuous detail ([`GlobeParams::with_detail`]): `x = 1` once the 5′ overview is bound,
    /// `y` the deep endpoints that read present-day ETOPO (bit 0 younger, bit 1 older).
    pub detail: Vec4,
    /// Detail seeds: `x` the region seed (geographic keys, the recent globe).
    pub seeds: UVec4,
    /// The tile clipmap's valid nodes on its 1′ and 2′ levels ([`GlobeParams::with_clip`]):
    /// `(first row, first column, rows, columns)`, no rows while a level is unused.
    pub clip_fine: Vec4,
    pub clip_coarse: Vec4,
    /// The era's rivers and lakes ([`GlobeParams::with_water`]): `(strength, river buckets per
    /// face side, data texture width, where the run caps start in the points image)`; strength
    /// 0 draws none.
    pub water: Vec4,
    /// The handoff paint ([`GlobeParams::with_paint`]): `(strength, 0, 0, 0)`; strength 0
    /// keeps the globe's own palette.
    pub paint: Vec4,
}

impl GlobeParams {
    fn new(endpoint: Vec4, sun: Vec3) -> GlobeParams {
        GlobeParams {
            sun_dir: sun.normalize_or_zero().extend(0.0),
            endpoint,
            shape: Vec4::new(
                EARTH_RADIUS_KM as f32,
                ELEVATION_EXAGGERATION as f32,
                OCEAN_FALLBACK_M,
                OCEAN_SHELL_DEPTH_KM,
            ),
            debug: Vec4::ZERO,
            detail: Vec4::ZERO,
            seeds: UVec4::new(REGION_SEED, 0, 0, 0),
            clip_fine: Vec4::ZERO,
            clip_coarse: Vec4::ZERO,
            water: Vec4::ZERO,
            paint: Vec4::ZERO,
        }
    }

    /// Parameters of the plates and the ocean shell for a deep sampling.
    pub fn deep(sampling: &DeepSampling, cube_size: u32, sun: Vec3) -> GlobeParams {
        let [a, b] = sampling.anomalies_m();
        GlobeParams::new(
            Vec4::new(
                a as f32,
                b as f32,
                sampling.older_weight as f32,
                cube_size as f32,
            ),
            sun,
        )
    }

    /// Parameters of the fixed recent globe for an ICE-6G_C bracket.
    pub fn recent(older_weight: f64, cube_size: u32, sun: Vec3) -> GlobeParams {
        GlobeParams::new(
            Vec4::new(0.0, 0.0, older_weight as f32, cube_size as f32),
            sun,
        )
    }

    /// Parameters of the bridge crossfade (and the atmosphere, which reads only the sun).
    pub fn composite(deep_weight: f64, sun: Vec3) -> GlobeParams {
        GlobeParams::new(Vec4::new(0.0, 0.0, deep_weight as f32, 0.0), sun)
    }

    /// Parameters of the atmosphere shell: the sun, and the shell radius factor in `endpoint.w`.
    pub fn atmosphere(sun: Vec3) -> GlobeParams {
        GlobeParams::new(Vec4::new(0.0, 0.0, 0.0, ATMOSPHERE_RADIUS_FACTOR), sun)
    }

    pub fn with_debug(mut self, debug: bool) -> GlobeParams {
        self.debug = Vec4::new(if debug { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0);
        self
    }

    /// The globe bench's cost probes (bits of [`PROBE_NO_PLATE_DETAIL`], [`PROBE_FLAT_GAP_LAND`]
    /// and [`PROBE_NO_RIVERS`]).
    pub fn with_probes(mut self, bits: u32) -> GlobeParams {
        self.debug.y = bits as f32;
        self
    }

    pub fn probes(&self) -> u32 {
        self.debug.y as u32
    }

    /// The continuous detail's inputs: whether the overview is bound, and which deep endpoints
    /// read present-day ETOPO (bit 0 younger, bit 1 older; see
    /// [`timefly_core::region::coarse::is_present_endpoint`]).
    pub fn with_detail(mut self, overview: bool, etopo_endpoints: u32) -> GlobeParams {
        self.detail = Vec4::new(
            if overview { 1.0 } else { 0.0 },
            etopo_endpoints as f32,
            0.0,
            0.0,
        );
        self
    }

    /// The tile clipmap's valid rectangles (`timefly_core::region::clip::NodeRect`, as
    /// `(row0, col0, rows, cols)`), fine level first; `None` turns a level off.
    pub fn with_clip(mut self, valid: [Option<NodeRect>; 2]) -> GlobeParams {
        let pack = |r: Option<NodeRect>| {
            r.map_or(Vec4::ZERO, |r| {
                Vec4::new(r.row0 as f32, r.col0 as f32, r.rows as f32, r.cols as f32)
            })
        };
        self.clip_fine = pack(valid[0]);
        self.clip_coarse = pack(valid[1]);
        self
    }

    /// The era's water ([`super::water`]): how strongly it draws (0 none, 1 at its stop) and
    /// the river buckets per face side.
    pub fn with_water(mut self, strength: f32, bucket_n: u32, run_base: u32) -> GlobeParams {
        self.water = Vec4::new(
            strength,
            bucket_n as f32,
            super::water::DATA_TEXTURE_WIDTH as f32,
            run_base as f32,
        );
        self
    }

    /// The handoff paint ([`super::paint`]): how far the land blends toward the era's region
    /// colours (0 none, 1 whole).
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
    /// `array<Plate>`, one [`PlateGpu`] per plate index.
    #[cfg_attr(not(feature = "webgl"), storage(5, read_only))]
    pub plates: Handle<ShaderBuffer>,
    /// One flag word per interval list.
    #[cfg_attr(not(feature = "webgl"), storage(6, read_only))]
    pub list_flags: Handle<ShaderBuffer>,
    /// The 5′ present-day overview ([`overview_image`]), for the endpoints that read ETOPO.
    #[texture(7)]
    #[sampler(8)]
    pub overview: Handle<Image>,
    /// The tile clipmap's 1′ level ([`clip_image`]; `globe.wesl` reads node `(row, col)` at
    /// texel `(row, col) mod CLIP_SIZE`, repeat sampling).
    #[texture(9)]
    #[sampler(10)]
    pub clip_fine: Handle<Image>,
    /// Its 2′ level (sampled with the 1′ level's sampler).
    #[texture(11)]
    pub clip_coarse: Handle<Image>,
    /// Each 5° tile's clipmap weight ([`tile_weight_image`]).
    #[texture(12)]
    #[sampler(13)]
    pub tile_weights: Handle<Image>,
    /// The plates' level-of-detail patches (`patches::plate_patch_buffer`).
    /// On WebGL2 all five tables, a layer each: these, `plates`, `list_flags`, `footprints` and
    /// `era_plates`.
    #[cfg_attr(not(feature = "webgl"), storage(14, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(14, dimension = "2d_array", sample_type = "u_int")
    )]
    pub patches: Table,
    /// The footprint table (`timefly_core::globe::plate_lod::FootprintTable`'s words).
    #[cfg_attr(not(feature = "webgl"), storage(15, read_only))]
    pub footprints: Handle<ShaderBuffer>,
    /// The seam weights per footprint cell ([`seam_image`]).
    #[texture(16, dimension = "cube")]
    #[sampler(17)]
    pub seams: Handle<Image>,
    /// The plates that may cover each era-space cell at the current age
    /// (`timefly_core::globe::plate_lod::EraCandidates`' words), rewritten per age.
    #[cfg_attr(not(feature = "webgl"), storage(18, read_only))]
    pub era_plates: Handle<ShaderBuffer>,
    /// The era's lake levels ([`super::water::lake_image`]), gathered at the four nodes a
    /// bilinear sample reads.
    #[texture(19, dimension = "cube")]
    #[sampler(20)]
    pub lakes: Handle<Image>,
    /// The rivers' bucket lists ([`super::water::index_image`]).
    #[texture(21, sample_type = "u_int")]
    pub river_index: Handle<Image>,
    /// The rivers' points ([`super::water::points_image`]).
    #[texture(22, sample_type = "float", filterable = false)]
    pub river_points: Handle<Image>,
    /// The era's region colours for the handoff ([`super::paint`]), read with the lakes'
    /// sampler.
    #[texture(23, dimension = "cube")]
    pub paint: Handle<Image>,
}

/// The seam weights (`plate_lod::seam_weights`, `[face][row][col]` on an `n`-per-face cube) as a
/// linearly filtered `R8Unorm` cube map.
pub fn seam_image(weights: &[f32], n: u32) -> Image {
    let data: Vec<u8> = weights
        .iter()
        .map(|w| (w.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: n,
            height: n,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        data,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(bevy::render::render_resource::TextureViewDescriptor {
        dimension: Some(bevy::render::render_resource::TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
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
    /// The era's lake levels ([`super::water::lake_image`]), for the gap land between plates.
    #[texture(19, dimension = "cube")]
    #[sampler(20)]
    pub lakes: Handle<Image>,
    /// The rivers' bucket lists ([`super::water::index_image`]).
    #[texture(21, sample_type = "u_int")]
    pub river_index: Handle<Image>,
    /// The rivers' points ([`super::water::points_image`]).
    #[texture(22, sample_type = "float", filterable = false)]
    pub river_points: Handle<Image>,
    /// The era's region colours for the handoff ([`super::paint`]), read with the lakes'
    /// sampler.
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
    /// The present-day ICE-6G frame (timeline frame 0): close up the globe draws
    /// `overview + Topo_era − Topo_present`, as `RecentField` does.
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    pub present: Handle<Image>,
    /// The 5′ present-day overview ([`overview_image`]).
    #[texture(7)]
    #[sampler(8)]
    pub overview: Handle<Image>,
    /// The tile clipmap's 1′ level ([`clip_image`]; `globe.wesl` reads node `(row, col)` at
    /// texel `(row, col) mod CLIP_SIZE`, repeat sampling).
    #[texture(9)]
    #[sampler(10)]
    pub clip_fine: Handle<Image>,
    /// Its 2′ level (sampled with the 1′ level's sampler).
    #[texture(11)]
    pub clip_coarse: Handle<Image>,
    /// Each 5° tile's clipmap weight ([`tile_weight_image`]).
    #[texture(12)]
    #[sampler(13)]
    pub tile_weights: Handle<Image>,
    /// The selected level-of-detail patches ([`super::patches`]): slot `i` is drawn by the
    /// patch entity whose `MeshTag` is `i`.
    #[cfg_attr(not(feature = "webgl"), storage(14, read_only))]
    #[cfg_attr(feature = "webgl", texture(14, sample_type = "u_int"))]
    pub patches: Table,
    /// The era's lake levels ([`super::water::lake_image`]), gathered at the four nodes a
    /// bilinear sample reads.
    #[texture(19, dimension = "cube")]
    #[sampler(20)]
    pub lakes: Handle<Image>,
    /// The rivers' bucket lists ([`super::water::index_image`]).
    #[texture(21, sample_type = "u_int")]
    pub river_index: Handle<Image>,
    /// The rivers' points ([`super::water::points_image`]).
    #[texture(22, sample_type = "float", filterable = false)]
    pub river_points: Handle<Image>,
    /// The era's region colours for the handoff ([`super::paint`]), read with the lakes'
    /// sampler.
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

pub(super) const COMPOSITE_PIPELINE_LABEL: &str = "timefly_bridge_composite";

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

/// The painterly atmosphere rim, drawn once over whichever globe is showing.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct AtmosphereMaterial {
    #[uniform(0)]
    pub params: GlobeParams,
}

impl Material for AtmosphereMaterial {
    fn vertex_shader() -> ShaderRef {
        ATMOSPHERE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        ATMOSPHERE_SHADER.into()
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
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        position_only_layout(descriptor, layout)
    }
}

/// The overview's elevation channel as a GPU image (R16Float, its node lattice as texels, linear
/// filtering): `globe.wesl` samples node `(row, col)` at the texel's centre, so the duplicated
/// antimeridian column joins seamlessly.
pub fn overview_image(grid: &Grid) -> Option<Image> {
    if grid.dtype != DType::F16 || grid.channels == 0 || grid.kind == GridKind::Cube {
        return None;
    }
    let (w, h, c) = (
        grid.width as usize,
        grid.height as usize,
        grid.channels as usize,
    );
    if grid.data.len() != w * h * c * 2 {
        return None;
    }
    let mut data = Vec::with_capacity(w * h * 2);
    for texel in grid.data.chunks_exact(2 * c) {
        data.extend_from_slice(&texel[..2]);
    }
    let mut image = Image::new(
        Extent3d {
            width: grid.width,
            height: grid.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::R16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    Some(image)
}

/// A 1 × 1 stand-in for the overview until it loads (`GlobeParams.detail.x` is 0 meanwhile).
pub fn overview_placeholder() -> Image {
    let mut image = Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![0; 2],
        TextureFormat::R16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

/// A clipmap level's texels (`CLIP_SIZE²` f16 elevations, row-major) as a GPU image: R16Float,
/// linear filtering that repeats both ways (the window is toroidal). An empty slice gives a
/// 1 × 1 placeholder.
pub fn clip_image(texels: &[u16]) -> Image {
    let side = if texels.is_empty() { 1 } else { CLIP_SIZE };
    let mut bytes = Vec::with_capacity((side * side * 2) as usize);
    if texels.is_empty() {
        bytes.extend_from_slice(&[0, 0]);
    } else {
        debug_assert_eq!(texels.len(), (CLIP_SIZE * CLIP_SIZE) as usize);
        bytes.extend(texels.iter().flat_map(|t| t.to_le_bytes()));
    }
    let mut image = Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::R16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// The tiles' clipmap weights (one byte per 5° tile, rows from the north, [`TILE_COLS`] ×
/// [`TILE_ROWS`]) as a GPU image: R8Unorm, linear between tile centres, wrapping east–west. An
/// empty slice gives a 1 × 1 zero placeholder.
pub fn tile_weight_image(weights: &[u8]) -> Image {
    let (w, h, data) = if weights.is_empty() {
        (1, 1, vec![0])
    } else {
        debug_assert_eq!(
            weights.len(),
            usize::from(TILE_COLS) * usize::from(TILE_ROWS)
        );
        (u32::from(TILE_COLS), u32::from(TILE_ROWS), weights.to_vec())
    };
    let mut image = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// Adds the embedded globe shaders to the shader assets.
pub fn add_globe_shaders(shaders: &mut Assets<Shader>) {
    crate::scene::add_noise_shader(shaders);
    let globe = Shader::from_wesl(
        include_str!("../../assets/shaders/globe.wesl"),
        "embedded://timefly/globe.wesl",
    );
    let atmosphere = Shader::from_wesl(
        include_str!("../../assets/shaders/atmosphere.wesl"),
        "embedded://timefly/atmosphere.wesl",
    );
    let lod = Shader::from_wesl(
        include_str!("../../assets/shaders/globe_lod.wesl"),
        "embedded://timefly/globe_lod.wesl",
    );
    let _ = shaders.insert(GLOBE_LOD_SHADER.id(), lod);
    let _ = shaders.insert(GLOBE_SHADER.id(), globe);
    let _ = shaders.insert(ATMOSPHERE_SHADER.id(), atmosphere);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::{Quat, Vec3};
    use timefly_core::cube::{CubeFace, texel_center_dir};
    use timefly_core::formats::{DType, Grid, GridKind};
    use timefly_core::geodynamics::{
        CrustModel, FootprintEntry, PlateFootprints, PlateId, PlateIndex, RotationTable,
    };
    use timefly_core::globe::{DeepEndpoint, DeepSampling};

    use timefly_core::globe::plate_lod::footprint_lists;

    fn about_y(deg: f32) -> Quat {
        Quat::from_rotation_y(deg.to_radians())
    }

    fn canonical(q: Quat) -> [f32; 4] {
        (if q.w < 0.0 { -q } else { q }).to_array()
    }

    /// Plate 0 (id 300): 170 deg about +Y at 0 Ma, 190 deg at 10 Ma (stored w >= 0), slightly
    /// off unit length. Plate 1 (id 100): identity, missing circuit at 10 Ma.
    fn crust(footprint: Vec<FootprintEntry>) -> CrustModel {
        let q0 = Quat::from_array(canonical(about_y(170.0))) * 1.0008;
        let q1 = Quat::from_array(canonical(about_y(190.0))) * 0.9993;
        let rotations = RotationTable {
            plate_ids: vec![PlateId(300), PlateId(100)],
            times_myr: vec![0.0, 10.0],
            quats: vec![
                q0.to_array(),
                Quat::IDENTITY.to_array(),
                q1.to_array(),
                Quat::IDENTITY.to_array(),
            ],
            valid: vec![true, true, true, false],
        };
        // One cube-1 cell per face; the +X cell holds the given entries.
        let mut offsets = vec![0u32];
        let mut entries = Vec::new();
        for face in CubeFace::ALL {
            if face == CubeFace::PosX {
                entries.extend(footprint.iter().copied());
            }
            offsets.push(entries.len() as u32);
        }
        let footprints = PlateFootprints {
            cube_size: 1,
            offsets,
            entries,
        };
        CrustModel::new(rotations, footprints).unwrap()
    }

    fn entry(plate: u32, younger_myr: f64, older_myr: f64) -> FootprintEntry {
        FootprintEntry {
            plate_index: PlateIndex(plate),
            younger_myr,
            older_myr,
        }
    }

    fn sampling(age_myr: f64, sources: [f64; 2]) -> DeepSampling {
        let e = |s| DeepEndpoint {
            frame: 0,
            source_rotation_age_myr: s,
            sea_level_anomaly_m: 0.0,
        };
        DeepSampling {
            age_myr,
            endpoints: [e(sources[0]), e(sources[1])],
            older_weight: 0.5,
        }
    }

    #[test]
    fn plate_buffer_uploads_normalised_shortest_path_rotations() {
        let c = crust(vec![entry(0, 0.0, 540.0)]);
        let data = plate_gpu_data(&c, &sampling(5.0, [0.0, 10.0]));
        let p0 = data[0];
        for q in [p0.current, p0.sources[0], p0.sources[1]] {
            assert!((Quat::from_array(q).length() - 1.0).abs() < 1e-6, "{q:?}");
        }
        // The GPU gets the CPU's shortest-path midpoint: 180 deg, +Z to -Z.
        let mid = Quat::from_array(p0.current);
        // Inputs up to 1e-3 off unit length skew the slerp slightly.
        assert!(
            (mid * Vec3::Z - Vec3::NEG_Z).length() < 1e-3,
            "{mid:?} {:?}",
            mid * Vec3::Z
        );
        assert_eq!(
            p0.flags,
            PLATE_CURRENT_VALID | PLATE_SOURCE0_VALID | PLATE_SOURCE1_VALID
        );
        // Plate 1 has no circuit at 10 Ma: current (5 Ma, between a valid and a missing sample)
        // and the 10 Ma source are invalid, the 0 Ma source is valid.
        assert_eq!(data[1].flags, PLATE_SOURCE0_VALID);
    }

    #[test]
    fn plate_buffer_carries_exact_relative_rotations() {
        let c = crust(vec![]);
        // At the source age the relative rotation is exactly the identity.
        let data = plate_gpu_data(&c, &sampling(10.0, [10.0, 0.0]));
        assert_eq!(data[0].relative[0], Quat::IDENTITY.to_array());
        // Otherwise it takes the current era frame to the source frame.
        let p = &data[0];
        let rel = Quat::from_array(p.relative[1]);
        let via = Quat::from_array(p.sources[1]) * Quat::from_array(p.current).inverse();
        assert!((rel * Vec3::X - via * Vec3::X).length() < 1e-5);
        assert_eq!(std::mem::size_of::<PlateGpu>(), 96);
    }

    #[test]
    fn plate_buffer_ranks_ties_by_source_id() {
        // Plate 0 is id 300, plate 1 id 100: the lower id ranks first and wins exact ties.
        let data = plate_gpu_data(&crust(vec![]), &sampling(5.0, [0.0, 10.0]));
        assert_eq!((data[0].tie_rank, data[1].tie_rank), (1, 0));
    }

    #[test]
    fn list_flags_match_footprint_acceptance_at_f64_boundaries() {
        // 305.01 has no exact f32; an f32 comparison on the GPU could flip at the boundary.
        let boundary = 305.01;
        let below = f64::from(boundary as f32).min(boundary) - 1e-9;
        let c = crust(vec![
            entry(0, 0.0, boundary),
            entry(0, 400.0, 540.0),
            entry(1, boundary, 540.0),
        ]);
        let lists = footprint_lists(c.footprints());
        let x = timefly_core::geo::RenderDir(texel_center_dir(CubeFace::PosX, 0, 0, 1).0);
        for ages in [
            [boundary, boundary + 1e-9, below],
            [boundary - 1e-12, 350.0, 400.0],
            [0.0, 540.0, 540.0 + 1e-9],
        ] {
            let flags = list_flags(&lists.lists, ages);
            for (list, &f) in lists.lists.iter().zip(&flags) {
                for (bit, &age) in [LIST_VALID_NOW, LIST_VALID_SOURCE0, LIST_VALID_SOURCE1]
                    .iter()
                    .zip(&ages)
                {
                    assert_eq!(
                        f & bit != 0,
                        c.footprints().contains(list.plate, x, age),
                        "plate {:?} at {age}",
                        list.plate
                    );
                }
            }
        }
    }

    #[test]
    fn plate_ids_round_trip_through_srgb_bytes() {
        let encode = |v: f32| {
            let c = if v <= 0.0031308 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (c * 255.0).round() as u8
        };
        for index in [0u32, 1, 14, 15, 16, 100, 148, 254] {
            let k = index + 1;
            let rgb = [
                encode((k % 16) as f32 / 15.0),
                encode(((k / 16) % 16) as f32 / 15.0),
                0,
            ];
            assert_eq!(decode_plate_id(rgb), IdPixel::Plate(index));
        }
        assert_eq!(decode_plate_id([0, 0, 255]), IdPixel::Ocean);
        assert_eq!(decode_plate_id([0, 255, 255]), IdPixel::GapLand);
        assert_eq!(decode_plate_id([9, 10, 18]), IdPixel::Other);
    }

    #[test]
    fn plates_carry_their_region_detail_seed() {
        let c = crust(vec![]);
        let data = plate_gpu_data(&c, &sampling(5.0, [0.0, 10.0]));
        assert_eq!(data[0].detail_seed, tracked_seed(PlateId(300), REGION_SEED));
        assert_eq!(data[1].detail_seed, tracked_seed(PlateId(100), REGION_SEED));
        assert_ne!(data[0].detail_seed, data[1].detail_seed);
    }

    fn latlon_grid(width: u32, height: u32, channels: u8, dtype: DType) -> Grid {
        let bytes = match dtype {
            DType::F32 => 4,
            DType::U8 => 1,
            _ => 2,
        };
        let mut data = Vec::new();
        for i in 0..(width * height) {
            for ch in 0..channels {
                let v = if ch == 0 { i as f32 * 10.0 - 50.0 } else { 7.0 };
                match dtype {
                    DType::F16 => data.extend(half::f16::from_f32(v).to_le_bytes()),
                    _ => data.extend(std::iter::repeat_n(0, bytes)),
                }
            }
        }
        Grid {
            kind: GridKind::LatLon,
            dtype,
            channels,
            width,
            height,
            data,
        }
    }

    #[test]
    fn the_overview_image_keeps_the_elevation_channel() {
        let grid = latlon_grid(5, 3, 2, DType::F16);
        let image = overview_image(&grid).expect("a 16-bit lat-lon grid");
        assert_eq!((image.width(), image.height()), (5, 3));
        assert_eq!(image.texture_descriptor.format, TextureFormat::R16Float);
        let data = image.data.as_ref().unwrap();
        assert_eq!(data.len(), 5 * 3 * 2);
        for (i, texel) in data.as_chunks::<2>().0.iter().enumerate() {
            let v = half::f16::from_le_bytes([texel[0], texel[1]]).to_f32();
            assert_eq!(v, i as f32 * 10.0 - 50.0, "texel {i}");
        }
        assert!(overview_image(&latlon_grid(5, 3, 2, DType::F32)).is_none());
        let mut cube = latlon_grid(5, 5, 2, DType::F16);
        cube.kind = GridKind::Cube;
        assert!(overview_image(&cube).is_none());
        let mut short = latlon_grid(5, 3, 2, DType::F16);
        short.data.pop();
        assert!(overview_image(&short).is_none());
        assert_eq!(overview_placeholder().width(), 1);
    }

    /// The value of `const NAME: f32 = X;` (or `u32`, `X` decimal or `0x...u`) in `globe.wesl`.
    fn wesl_const(name: &str) -> f64 {
        let src = include_str!("../../assets/shaders/globe.wesl");
        let line = src
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("const {name}:")))
            .unwrap_or_else(|| panic!("no const {name} in globe.wesl"));
        let value = line.split('=').nth(1).unwrap().trim().trim_end_matches(';');
        if let Some(hex) = value.strip_prefix("0x") {
            f64::from(u32::from_str_radix(hex.trim_end_matches('u'), 16).unwrap())
        } else {
            value.trim_end_matches('u').parse().unwrap()
        }
    }

    #[test]
    fn the_shader_rivers_mirror_the_core_buckets() {
        use timefly_core::hydrology::globe_water::{RIVER_BUCKET_MARGIN_M, RIVER_RUN_SEGMENTS};
        assert_eq!(wesl_const("RIVER_BUCKET_MARGIN_M"), RIVER_BUCKET_MARGIN_M);
        assert_eq!(wesl_const("RIVER_RUN_SEGMENTS"), RIVER_RUN_SEGMENTS as f64);
        // The shader finds a data texel by shift and mask.
        assert_eq!(
            1u32 << (wesl_const("WATER_DATA_WIDTH_LOG2") as u32),
            super::super::water::DATA_TEXTURE_WIDTH
        );
    }

    #[test]
    fn the_shader_probes_mirror_the_bits() {
        assert_eq!(
            wesl_const("PROBE_NO_PLATE_DETAIL"),
            f64::from(PROBE_NO_PLATE_DETAIL)
        );
        assert_eq!(
            wesl_const("PROBE_FLAT_GAP_LAND"),
            f64::from(PROBE_FLAT_GAP_LAND)
        );
        assert_eq!(wesl_const("PROBE_NO_RIVERS"), f64::from(PROBE_NO_RIVERS));
    }

    #[test]
    fn the_paint_warp_mirrors_the_region_class_warp() {
        use timefly_worldgen::generate::detail_mirror::{CLASS_WARP, CLASS_WARP_SEED};
        assert_eq!(wesl_const("PAINT_WARP_SEED"), f64::from(CLASS_WARP_SEED));
        for (k, &(cell_m, amp_m)) in CLASS_WARP.iter().take(3).enumerate() {
            assert_eq!(wesl_const(&format!("PAINT_WARP_CELL_{k}")), cell_m);
            assert_eq!(wesl_const(&format!("PAINT_WARP_AMP_{k}")), amp_m);
        }
        let reach_km: f64 = CLASS_WARP.iter().take(3).map(|o| o.1).sum::<f64>() / 1000.0;
        assert_eq!(reach_km, crate::globe::paint::PAINT_WARP_KM);
    }

    #[test]
    fn the_shader_clipmap_mirrors_the_core() {
        use timefly_core::region::clip::{MIN_VALID_NODES, level_cols};
        use timefly_core::region::tiles::{TILE_DEG, TILE_SAMPLES, TILE_SPACING_M};
        assert_eq!(wesl_const("CLIP_SIZE"), f64::from(CLIP_SIZE));
        assert_eq!(wesl_const("CLIP_MIN_VALID_NODES"), MIN_VALID_NODES as f64);
        assert_eq!(wesl_const("TILE_SPACING_M"), TILE_SPACING_M);
        let per_deg = f64::from(TILE_SAMPLES - 1) / TILE_DEG;
        assert_eq!(wesl_const("TILE_NODES_PER_DEG"), per_deg);
        // The shader's column counts (360 and 180 degrees of nodes) are the levels'.
        assert_eq!(level_cols(1) as f64, 360.0 * per_deg);
        assert_eq!(level_cols(2) as f64, 180.0 * per_deg);
        assert_eq!(level_cols(1) % i64::from(CLIP_SIZE), 0);
        assert_eq!(level_cols(2) % i64::from(CLIP_SIZE), 0);
    }

    #[test]
    fn clip_params_pack_the_valid_rectangles() {
        let r = NodeRect {
            row0: 2400,
            col0: 21000,
            rows: 1080,
            cols: 700,
        };
        let p = GlobeParams::recent(0.0, 64, Vec3::Y).with_clip([Some(r), None]);
        assert_eq!(p.clip_fine, Vec4::new(2400.0, 21000.0, 1080.0, 700.0));
        assert_eq!(p.clip_coarse, Vec4::ZERO);
        let image = clip_image(&vec![0x3c00; (CLIP_SIZE * CLIP_SIZE) as usize]);
        assert_eq!((image.width(), image.height()), (CLIP_SIZE, CLIP_SIZE));
        assert_eq!(image.texture_descriptor.format, TextureFormat::R16Float);
        assert_eq!(clip_image(&[]).width(), 1);
        let weights = tile_weight_image(&[255; 72 * 36]);
        assert_eq!((weights.width(), weights.height()), (72, 36));
    }

    #[test]
    fn the_shader_detail_mirrors_the_region_detail() {
        use timefly_core::region::coarse::DEEP_SPACING_M;
        use timefly_core::region::frame::EARTH_RADIUS_M;
        use timefly_worldgen::generate::detail_mirror as d;
        let close = |name: &str, want: f64| {
            let got = wesl_const(name);
            assert!(
                (got - want).abs() <= want.abs() * 1e-6,
                "{name}: globe.wesl {got}, Rust {want}"
            );
        };
        close("EARTH_RADIUS_M", EARTH_RADIUS_M);
        close("DEEP_SPACING_M", DEEP_SPACING_M);
        // The baked overview's 5' nodes: 12 per degree.
        let overview_m = EARTH_RADIUS_M * 1f64.to_radians() / 12.0;
        assert!((wesl_const("OVERVIEW_SPACING_M") - overview_m).abs() < 0.1);
        close("PLAINS_RELIEF", d::PLAINS_RELIEF);
        close("PLAINS_FULL_M", d::PLAINS_FULL_M);
        close("PLAINS_FLOOR", d::PLAINS_FLOOR);
        close("MOUNTAIN_RELIEF", d::MOUNTAIN_RELIEF);
        close("MOUNTAIN_START_M", d::MOUNTAIN_START_M);
        close("MOUNTAIN_FULL_M", d::MOUNTAIN_FULL_M);
        close("SLOPE_START", d::SLOPE_START);
        close("SLOPE_FULL", d::SLOPE_FULL);
        close("RIDGED_MEAN", d::RIDGED_MEAN);
        assert_eq!(wesl_const("RIDGE_SALT"), f64::from(d::RIDGE_SALT));
        assert_eq!(wesl_const("OCTAVE_SEED_STEP"), f64::from(0x9E37_79B9u32));
    }

    #[test]
    fn detail_params_pack_the_overview_and_etopo_endpoints() {
        let p = GlobeParams::recent(0.0, 128, Vec3::Y);
        assert_eq!(p.detail, Vec4::ZERO);
        assert_eq!(p.seeds.x, REGION_SEED);
        let p = p.with_detail(true, 2).with_debug(true).with_sun(Vec3::X);
        assert_eq!(p.detail, Vec4::new(1.0, 2.0, 0.0, 0.0));
    }

    #[test]
    fn deep_params_pack_endpoints_and_sea_level() {
        let mut s = sampling(0.02, [0.0, 5.0]);
        s.endpoints[0].sea_level_anomaly_m = -112.4;
        s.older_weight = 0.25;
        let p = GlobeParams::deep(&s, 128, Vec3::Y);
        assert_eq!(p.endpoint, Vec4::new(-112.4, 0.0, 0.25, 128.0));
        assert_eq!(p.sun_dir.truncate(), Vec3::Y);
        assert_eq!(p.shape.x, EARTH_RADIUS_KM as f32);
    }
}

/// A globe material whose shader reads [`GlobeParams`].
pub(super) trait GlobeParamsMaterial: Asset {
    fn params(&self) -> &GlobeParams;
    fn params_mut(&mut self) -> &mut GlobeParams;
}

macro_rules! globe_params_material {
    ($($m:ty),*) => {$(
        impl GlobeParamsMaterial for $m {
            fn params(&self) -> &GlobeParams {
                &self.params
            }
            fn params_mut(&mut self) -> &mut GlobeParams {
                &mut self.params
            }
        }
    )*};
}
globe_params_material!(PlateMaterial, RecentGlobeMaterial, OceanMaterial);
