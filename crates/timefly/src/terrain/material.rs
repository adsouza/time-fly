//! The terrain material and the GPU data it binds (design spec §4.2, §6.3).
//!
//! Every patch entity shares one grid mesh and one [`TerrainMaterial`]: an
//! `ExtendedMaterial<PlainMaterial, TerrainExtension>` (a `StandardMaterial` without textures), so the terrain goes through Bevy's
//! PBR lighting, shadows and fog. The extension swaps in the CDLOD vertex shaders
//! (`ground.wesl` for the main pass, `terrain_prepass.wesl` for the depth, normal and shadow
//! passes; both call `terrain_cdlod.wesl`, so every pass displaces identically).
//!
//! The drawn ground reads its paint from tiles ([`super::ground_tiles`]). `terrain.wesl` draws
//! those, a texel at a time, from [`GroundPaint`]. The two bind (drawn: D, paint: P):
//!
//! | binding | resource |
//! |---|---|
//! | 100 (D P) | read-only storage buffer: [`TerrainParams`] then [`PatchInstance`]s, indexed by `MeshTag` |
//! | 101, 102 (D P) | inner heights with what shapes their rivers' banks, `Rgba32Float`, and apron heights, `R32Float`, read with `textureLoad`; mips 1 and up hold river floors ([`banked_height_image`], [`height_image`]) |
//! | 103, 104 (P) | inner and apron surface codes, `Rgba8Unorm` ([`surface_image`]), `textureLoad` |
//! | 105 (P) | the palette, `Rgba8UnormSrgb` ([`palette_texels`]: ground, canopy, rock per era and biome) |
//! | 106 (D P) | uniform [`TerrainLook`]: the painterly light (shadow hue, ramp, brush, snowline latitude, snow shading), the region frame and wind (planet position, dunes) and the region sun's direction (the dune tilt bound) |
//! | 107, 108 (D P) | inner and apron ecology, `Rgba8Unorm` (`Field::ecology`: riparian, continent and mangroves, roughness, water fade), `textureLoad` ([`ecology_image`], M4 Task 3) |
//! | 109 (P) | read-only storage buffer with shared lattice gradients for the coarse paint octaves |
//! | 110, 111 (D) | the natural surfaces' generated textures, an `Rgba8Unorm` array, and their trilinear, repeating sampler ([`crate::textures::natural_texture_array`], M5 Task 12a) |
//! | 112 (P) | the fields' land use, `Rgba8Unorm` (`Field::landuse`: cropland, pasture, built, clearing; 255 unknown), inner and apron side by side, then their volcanic bytes and their forest bytes (`Field::forest`), fragment only, `textureLoad` ([`landuse_image`], M5 Task 9) |
//! | 114 (D) | spatial index of exposed rail cuttings and tunnel mouths, fragment only |
//! | 113 (P) | the inner field's water ([`inner_water_image`], `Rgba32Uint`, the water's own texture), fragment only, `textureLoad`: the wet bank beside a river follows the river's ribbon; [`no_water_image`] while a replace swaps the water |
//! | 115 (D P) | the region's ground features ([`feature_rows`]) and the mapped roofs |
//! | 116-119 (D) | the tiles' pages: albedo and snow, normal and grass, the other natural shares, and their sampler |
//! | 120 (D) | the table that finds a tile's page |
//!
//! The water textures ([`water_image`], `Rgba32Uint`) are uploaded beside these for the water's
//! material; the paint binds only the inner one, for the wet bank.
//!
//! None of the fields' textures has a sampler: `R32Float` is not filterable in baseline WebGPU, and the
//! codes and palette are looked up texel by texel.
//!
//! The paint (M2 design §6.4) blends the palette colours of the four surrounding surface
//! texels in colour space, breaks them up with `noise.wesl` at 400 m, 60 m and 9 m, adds rock on
//! slopes, snow from the ice byte and the snowline, Barren-era microbial mats at the shore, and
//! green river banks in dry land (the ecology field's riparian byte, M4 Task 3), and close up
//! (M4 Task 5) litter, grain and speckle with a darker canopy floor in forest, its shading
//! normal tilted by the detail relief (read from the ecology's roughness and water
//! fade). The drawn ground lights through Bevy PBR and repaints the light: a soft three-band ramp and a cool,
//! era-tinted hue shift in shadow (snow keeps more light and less of the hue, so shaded snow
//! stays pale blue).
//!
//! The extension is not bindless, so the combined material is not either (Bevy only goes
//! bindless when the base and the extension both are). That one layout works on Metal, Vulkan
//! and WebGPU, which has no bindless support at all.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::math::DVec3;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    TextureDimension, TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderDefVal, ShaderRef};
use bytemuck::{Pod, Zeroable};
use timefly_core::flight::bed::BedGround;
use timefly_core::geo::RenderDir;
use timefly_core::globe::EARTH_RADIUS_KM;
use timefly_core::region::biome::{
    BiomeClass, VegetationEra, palette, rock_exposure, sand_sea_weight,
};
use timefly_core::region::frame::{EARTH_RADIUS_M, RegionFrame};
use timefly_core::region::grid::{Field, RegionGrid};
use timefly_core::region::wind::wind_axis;
use timefly_core::terrain::river_bank::BankTap;
use timefly_core::terrain::river_floor::river_floor_levels;
use timefly_core::terrain::{BLEND_APRON_TEXELS, LodSettings, Patch};
pub use timefly_core::vegetation::place::{DUNE_SLOPE, SAND_SEA_SCALE_M};

use super::ground_tiles::{SAVED_TABLE, SavedImages};
use super::plain_material::PlainMaterial;
use super::view::ViewRanges;

use crate::application::view::BedView;
use crate::gpu_table::{Table, table};
use crate::scene::REGION_SUN_DIRECTION;
use crate::scene::add_noise_shader;

/// `ground.wesl`: the main-pass vertex and fragment shaders.
pub const GROUND_SHADER: Handle<Shader> = uuid_handle!("5b0c1c6e-1df1-4b2e-8e0a-0d5c5f1a7001");
/// `terrain.wesl`: the ground's paint, drawn into tiles ([`super::ground_tiles`]).
pub const TERRAIN_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e11");
/// `terrain_prepass.wesl`: the prepass and shadow vertex shader.
pub const TERRAIN_PREPASS_SHADER: Handle<Shader> =
    uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e12");
/// `terrain_cdlod.wesl`: the shared CDLOD vertex math (imported by the two above).
pub const TERRAIN_CDLOD_SHADER: Handle<Shader> =
    uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e13");
/// `terrain_table.wesl`: the patch buffer's binding, imported as `package::terrain_table`.
pub const TERRAIN_TABLE_SHADER: Handle<Shader> =
    uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e2c");
/// `bed.wesl`: what the ground is under water, imported as `package::bed`.
pub const BED_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e2b");
/// `snowline.wesl`: the snowline (`snowline_m`), imported as `package::snowline`.
pub const SNOWLINE_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e15");

/// `planet.wesl`: the planet-fixed position (`planet_position_m`), imported as `package::planet`.
pub const PLANET_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e16");
/// `waves.wesl`: the sea's swell and swash (`crate::water`), imported as `package::waves` by
/// `water.wesl`.
pub const WAVES_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e17");
/// `stream.wesl`: running water up close (`crate::water::stream`), imported as
/// `package::stream` by the water's shader and the scatter's.
pub const STREAM_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e53");
/// `surf.wesl`: the surf at the water's edge up close, imported as `package::surf` by the
/// water's shader.
pub const SURF_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e54");

/// How strongly shadowed light takes the sky's cool, era-tinted hue (0 = not at all).
pub const SHADOW_HUE_STRENGTH: f32 = 0.30;
/// How far the diffuse light is pulled toward its three soft bands (0 = plain PBR).
pub const RAMP_AMOUNT: f32 = 0.4;
/// Brush-noise strength: the value jitter at the coarsest scale (finer scales are weaker).
pub const BRUSH_STRENGTH: f32 = 0.08;
/// How much steeper the terrain is lit than it is: the 293 m field's slopes read as soft
/// rolling ground at flight altitudes, and a painter models the forms more boldly. Shading
/// only; the geometry and the slope rules (rock, snow) use the true slope.
pub const RELIEF_EXAGGERATION: f32 = 1.8;

/// The ramp's shade level for snow (others use 0.27): lifted so snow in shadow is paler than
/// before (darkest 5 % over brightest 20 % of a snowfield: 0.57, against 0.45 with the plain
/// floor). The half-light (0.58) and full-light (1.0) bands do not move, so sunlit snow is
/// unchanged and relief stays readable.
pub const SNOW_SHADE_FLOOR: f32 = 0.30;
/// How much of the cool shadow hue shaded snow takes (1 = as strongly as everything else): most of
/// it, so the shade stays clearly blue, though paler than other shade.
pub const SNOW_HUE_FACTOR: f32 = 0.78;

/// The main dunes' crest spacing (m) in sand seas: transverse crests across the wind.
pub const DUNE_SPACING_M: f32 = 1000.0;
/// The small dunes' crest spacing (m), riding on the main dunes.
pub const DUNE_SMALL_SPACING_M: f32 = 200.0;
/// Seconds for the main crests to creep one spacing downwind: 1 km an hour, about 17 m a minute.
/// Divides [`crate::art::TIME_WRAP_S`], so the creep loops seamlessly at the clock's wrap.
pub const DUNE_PERIOD_S: f32 = 3600.0;
/// Seconds for the small crests to creep one small spacing: 200 m in 10 min, about 20 m a minute
/// against the main crests' 17, so 1.2 times as fast, as small dunes are in nature. Their pattern
/// cycles six times as often (one spacing per 600 s against 3,600 s). Divides
/// [`crate::art::TIME_WRAP_S`].
pub const DUNE_SMALL_PERIOD_S: f32 = 600.0;
/// The rock strata's mean band thickness (m); the shader mixes bands of 10-60 m around it.
pub const BAND_SCALE_M: f32 = 35.0;
/// The amplitude (m) of the km-scale noise that warps the strata, so layers dip and fold.
pub const BAND_WARP_M: f32 = 40.0;
/// The slope (rise over run, about 3.4 degrees) from which dry, bare ground (rock exposure
/// of at least 0.8) starts to show strata. The weight ramps up to full at [`BAND_FULL_SLOPE`], so steeper
/// ground reads stronger and there is no visible gate edge. The ETOPO source softens canyon walls
/// to slopes of 0.08-0.25, so a 15 degree gate would miss the Grand Canyon.
pub const BAND_MIN_SLOPE: f32 = 0.06;
/// The slope at which that ramp reaches full weight. Mirrored as `BAND_FULL_SLOPE` in
/// `terrain.wesl`.
pub const BAND_FULL_SLOPE: f32 = 0.2;
/// How far the dunes may turn a face away from the sun: this share of the way from facing straight
/// up to the terminator, counting the terrain's own shading tilt ([`bound_dune_tilt`]). At 0.25 a
/// slip face keeps about three quarters of level ground's sunlight. Mirrored as `DUNE_AWAY_LIMIT`
/// in `terrain.wesl`.
pub const DUNE_AWAY_LIMIT: f32 = 0.25;

/// The Rust mirror of `bound_dune_tilt` (`terrain.wesl`): the dunes' shading tilt `dune`
/// (region-local xz, minus the rise over run), bounded so that with the terrain's shading tilt
/// `base` it never turns a face more than [`DUNE_AWAY_LIMIT`] of the way to the terminator of the
/// sun at `to_sun` (unit, toward the light). Unnormalised, N·L is `to_sun.y + dot(tilt,
/// to_sun.xz)`. Only the dune tilt's component along `to_sun.xz` changes, and only where it turns
/// the face away: the bounded N·L is at least `min(base N·L, (1 - DUNE_AWAY_LIMIT) · to_sun.y)`.
pub fn bound_dune_tilt(base: Vec2, dune: Vec2, to_sun: Vec3) -> Vec2 {
    let across = Vec2::new(to_sun.x, to_sun.z);
    let len2 = across.dot(across);
    if to_sun.y <= 0.0 || len2 < 1e-6 {
        return dune;
    }
    let lowest = -DUNE_AWAY_LIMIT * to_sun.y;
    let along = dune.dot(across);
    let allowed = along.max(0.0_f32.min(lowest - base.dot(across)));
    dune + across * ((allowed - along) / len2)
}

/// The most mines in one region whose mouths the ground is left out of: Coober Pedy has two.
pub const MOUTHS: usize = 2;

/// The painterly look's uniform (`TerrainLook` in `terrain_cdlod.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct TerrainLook {
    /// `rgb`: the hue shadowed light shifts toward, scaled to luminance 1 (the sky's zenith, so
    /// shadows lit only by the sky take its colour); `a`: the shift's strength.
    pub shadow: Vec4,
    /// `x`: the illumination (exposure applied) of a surface facing the sun, which the ramp's
    /// bands are measured against; `y`: [`RAMP_AMOUNT`]; `z`: [`BRUSH_STRENGTH`]; `w`: the
    /// region centre's latitude in the era frame (degrees), for the snowline.
    pub light: Vec4,
    /// `x`: [`RELIEF_EXAGGERATION`]; `y`: the era's sea-level anomaly (m), which lowers the
    /// snowline in glacial eras (ruling R18, `snowline.wesl`); `z`: [`SNOW_SHADE_FLOOR`];
    /// `w`: [`SNOW_HUE_FACTOR`].
    pub relief: Vec4,
    /// `xyz`: the region centre's unit direction in the era frame; `w`: `EARTH_RADIUS_M`.
    /// With `frame_north` and `frame_east`, the input of `planet_position_m`.
    pub frame_center: Vec4,
    /// `xyz`: the unit tangent toward north at the centre (region-local `-z`); `w`: the ground
    /// tile level bias (`saved_lens().x` in `ground.wesl`).
    pub frame_north: Vec4,
    /// `xyz`: the unit tangent toward east at the centre (region-local `+x`); `w`: the ground
    /// tile anisotropic stretch (`saved_lens().y` in `ground.wesl`).
    pub frame_east: Vec4,
    /// Dunes are enabled when w is one.
    pub wind: Vec4,
    /// `x`: [`DUNE_SPACING_M`]; `y`: [`DUNE_SMALL_SPACING_M`]; `z`: [`DUNE_PERIOD_S`]; `w`:
    /// [`DUNE_SMALL_PERIOD_S`].
    pub dunes: Vec4,
    /// `x`: [`SAND_SEA_SCALE_M`]; `y`: [`BAND_SCALE_M`]; `z`: [`BAND_WARP_M`]; `w`:
    /// [`BAND_MIN_SLOPE`].
    pub patterns: Vec4,
    /// `xyz`: the unit direction toward the region's sun ([`REGION_SUN_DIRECTION`], the
    /// direction the sun entity's transform gives its light), for `bound_dune_tilt`; `w`: 1
    /// where the region's city has garden suburbs
    /// (`timefly_core::settlement::city::footprint::garden_suburb_region`), so its built ground
    /// past the settlement districts' window paints as their lawns, else 0.
    /// Passed here rather than read from Bevy's light list, whose order is not guaranteed.
    pub sun: Vec4,
    /// `x`: how far from the camera the canopy floor darkens (m) and `y`: the band it fades out
    /// over ([`canopy_floor_range`](crate::scene::canopy_floor_range): the shrubs' range
    /// and crossfade band in this build's tier, ruling R5-6); `z`: the era has forests; `w`: the
    /// city roofscape takes the present-day palette ([`super::metro_roofscape`]).
    pub plants: Vec4,
    /// Longitude and latitude rates and centre phase, two waves per wind belt.
    pub dune_waves: [Vec4; 12],
    /// Where the tunnels of up to [`MOUTHS`] mines come out of the hill, and the ground is left
    /// out, two to each: `xyz`, its floor at the mouth and where the hill has closed over it
    /// (region-local m); `w`, half its width and its height (m). Zeros where there are fewer.
    pub mouths: [Vec4; 2 * MOUTHS],
    /// The region's sky as its water reflects it (the `WaterLook`'s), for the canals
    /// painted on the ground: the zenith's colour (linear) and
    /// [`WATER_F0`](crate::scene::WATER_F0).
    pub sky_zenith: Vec4,
    /// The horizon's colour (linear); `w`: 0.
    pub sky_horizon: Vec4,
}

impl Default for TerrainLook {
    fn default() -> Self {
        terrain_look(
            Vec3::ONE,
            1.0,
            0.0,
            0.0,
            &RegionFrame {
                center: RenderDir(DVec3::Z),
            },
            true,
        )
    }
}

/// The look for a sky zenith colour (linear), the full-sun illumination, the centre latitude, the
/// era's sea-level anomaly, the region's frame (for the planet position and the wind) and
/// whether the dunes are drawn (`--no-dunes` turns them off).
pub fn terrain_look(
    zenith: Vec3,
    full_sun: f32,
    centre_lat_deg: f32,
    sea_level_anomaly_m: f32,
    frame: &RegionFrame,
    dunes: bool,
) -> TerrainLook {
    let basis = frame.basis();
    let (_, wind) = wind_axis(frame);
    let luminance = zenith.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(1e-6);
    TerrainLook {
        shadow: (zenith / luminance).extend(SHADOW_HUE_STRENGTH),
        light: Vec4::new(full_sun, RAMP_AMOUNT, BRUSH_STRENGTH, centre_lat_deg),
        relief: Vec4::new(
            RELIEF_EXAGGERATION,
            sea_level_anomaly_m,
            SNOW_SHADE_FLOOR,
            SNOW_HUE_FACTOR,
        ),
        frame_center: basis.center.as_vec3().extend(EARTH_RADIUS_M as f32),
        frame_north: basis
            .north
            .as_vec3()
            .extend(super::ground_tiles::DEFAULT_BIAS),
        frame_east: basis.east.as_vec3().extend(1.0),
        wind: wind.as_vec3().extend(if dunes { 1.0 } else { 0.0 }),
        dunes: Vec4::new(
            DUNE_SPACING_M,
            DUNE_SMALL_SPACING_M,
            DUNE_PERIOD_S,
            DUNE_SMALL_PERIOD_S,
        ),
        patterns: Vec4::new(SAND_SEA_SCALE_M, BAND_SCALE_M, BAND_WARP_M, BAND_MIN_SLOPE),
        sun: REGION_SUN_DIRECTION.normalize().extend(0.0),
        dune_waves: std::array::from_fn(|i| {
            let (spacing, turn) = if i % 2 == 0 {
                (DUNE_SPACING_M, 0.)
            } else {
                (DUNE_SMALL_SPACING_M, 0.35)
            };
            Vec4::from_array(timefly_core::region::wind::dune_wave(
                frame,
                i / 2,
                f64::from(spacing),
                turn,
            ))
        }),
        mouths: [Vec4::ZERO; 2 * MOUTHS],
        sky_zenith: zenith.extend(crate::scene::WATER_F0),
        sky_horizon: zenith.extend(0.0),
        plants: {
            let (range, band) =
                crate::scene::canopy_floor_range(crate::scene::PlantTier::current());
            Vec4::new(range, band, 0.0, 0.0)
        },
    }
}

/// The terrain's material.
pub type TerrainMaterial = ExtendedMaterial<PlainMaterial, TerrainExtension>;

// Match volcanic_range in terrain_cdlod.wesl. Power-of-two bins make edge
// selection exact in region-local f32 coordinates, including negative xz.
fn volcanic_bin(m: f32) -> usize {
    (m / 8192. + 32.).floor().clamp(0., 63.) as usize
}

/// The side (m) of the sub-bins a non-empty 8192 m bin splits into, 16 by 16.
const VOLCANIC_SUB_M: f32 = 512.;

/// The sub-bin of coordinate `m` within bin `bin` (clamped to the bin, as the bin is clamped to
/// the table): mirrored by `volcanic_range` in `terrain_cdlod.wesl`.
fn volcanic_sub_bin(m: f32, bin: usize) -> usize {
    let origin = (bin as f32 - 32.) * 8192.;
    ((m - origin) / VOLCANIC_SUB_M).floor().clamp(0., 15.) as usize
}

/// The side (m) of the cells a crowded sub-bin splits into, 8 by 8, and how many records crowd it.
const VOLCANIC_FINE_M: f32 = 64.;
const VOLCANIC_CROWD: usize = 8;
/// How far (m) past a water record's band the shader still looks for it: a vertex of the water's
/// mesh beside it (`gorge_water`'s `vertex_margin`), and the paint past a dug canal's end.
const VOLCANIC_BESIDE_M: f32 = 32.;

/// How far (m) from its centre the shader looks for `feature`.
fn volcanic_reach(feature: &timefly_core::region::ground_feature::GroundFeature) -> f32 {
    feature.reach() + f32::from(feature.is_gorge_water()) * VOLCANIC_BESIDE_M
}

/// The fine cells, 0 to 7, within the sub-bin from `origin` that `m` ± `reach` touches; none where
/// it lies outside.
fn volcanic_fine(m: f32, reach: f32, origin: f32) -> std::ops::Range<usize> {
    let cell = |m: f32| ((m - origin) / VOLCANIC_FINE_M).floor();
    let (from, to) = (cell(m - reach).max(0.), cell(m + reach).min(7.));
    if from > to {
        0..0
    } else {
        from as usize..to as usize + 1
    }
}

/// The two WESL rows for one analytic terrain feature.
fn ground_rows(feature: &timefly_core::region::ground_feature::GroundFeature) -> [[f32; 4]; 2] {
    use timefly_core::region::ground_feature::GroundShape;
    let [x, z] = feature.centre;
    let shape = match feature.shape {
        GroundShape::Cone {
            depth_m,
            slope,
            extent_m,
        } => [depth_m, slope, extent_m, 0.],
        GroundShape::Plug { base_m, extent_m } => [base_m, 0., extent_m, -1.],
        GroundShape::Dike { axis, half_width_m } => [axis[0], axis[1], half_width_m, -2.],
        GroundShape::Pad {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => [yaw_rad, shoulder_m, half_width_m, -3.],
        GroundShape::Pit {
            yaw_rad,
            depth_m,
            half_width_m,
        } => [yaw_rad, depth_m, half_width_m, -7.],
        GroundShape::Bank {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => [yaw_rad, shoulder_m, half_width_m, -8.],
        GroundShape::Bed {
            yaw_rad,
            shoulder_m,
            half_width_m,
        } => [yaw_rad, half_width_m, shoulder_m, -9.],
        GroundShape::Knob => [0., 0., 0., -4.],
        GroundShape::Gorge(s) => [s.yaw_rad, s.half_width_m, s.grade, -5.],
        GroundShape::GorgeWater(s) => [s.yaw_rad, s.half_width_m, s.grade, -6.],
    };
    [[x, z, feature.half_span_m, feature.elevation_m], shape]
}
/// Static per-region storage, in two levels so a fragment walks only the records near it.
/// Row 0 flags any records. Rows 1..=4096 are the 64 by 64 bins of 8192 m: an empty bin is
/// `[0, 0, 0, 0]`; a non-empty one holds in `z` the row of its 16 by 16 table of 512 m sub-bins.
/// Each sub-bin is `[start, end, pads_start, fine]`: the half-open range `[start, end)` of pairs of
/// rows of the records whose reach touches it, the craters in catalog order and then the
/// landmark pads from `pads_start` (the order the CPU folds them in, `blended_height_m`), so the
/// lit ground (`lit_height`) walks `[start, pads_start)` and never reads a pad. Records are duplicated across sub-bins to avoid indirect
/// reads. Where more than [`VOLCANIC_CROWD`] share a sub-bin (Venice's canals), `fine` is the row
/// of its 8 by 8 table of [`VOLCANIC_FINE_M`] cells, each such a range, and it has no records of
/// its own. Pads cluster round a landmark: one 8192 m bin held all ten of Giza's, which every
/// height tap of every fragment in the bin walked.
pub fn volcanic_rows(
    vents: &[timefly_core::region::ground_feature::GroundFeature],
) -> Vec<[f32; 4]> {
    if vents.is_empty() {
        return vec![[0.; 4]];
    }
    let mut bins: Vec<Vec<Vec<&timefly_core::region::ground_feature::GroundFeature>>> =
        vec![Vec::new(); 64 * 64];
    for vent in vents {
        let [x, z] = vent.centre;
        let reach = volcanic_reach(vent);
        for row in volcanic_bin(z - reach)..=volcanic_bin(z + reach) {
            for col in volcanic_bin(x - reach)..=volcanic_bin(x + reach) {
                let subs = &mut bins[row * 64 + col];
                if subs.is_empty() {
                    *subs = vec![Vec::new(); 256];
                }
                for sr in volcanic_sub_bin(z - reach, row)..=volcanic_sub_bin(z + reach, row) {
                    for sc in volcanic_sub_bin(x - reach, col)..=volcanic_sub_bin(x + reach, col) {
                        subs[sr * 16 + sc].push(vent);
                    }
                }
            }
        }
    }
    let mut rows = vec![[0.; 4]; 1 + bins.len()];
    rows[0][0] = 1.;
    for (index, subs) in bins.into_iter().enumerate() {
        if subs.is_empty() {
            continue;
        }
        let table = rows.len();
        rows[index + 1] = [0., 0., table as f32, 0.];
        rows.extend(std::iter::repeat_n([0.; 4], 256));
        for (k, sub) in subs.into_iter().enumerate() {
            if sub.len() <= VOLCANIC_CROWD {
                rows[table + k] = push_records(&mut rows, &sub);
                continue;
            }
            let fine = rows.len();
            rows[table + k] = [0., 0., 0., fine as f32];
            rows.extend(std::iter::repeat_n([0.; 4], 64));
            let origin =
                |bin: usize, sub: usize| (bin as f32 - 32.) * 8192. + sub as f32 * VOLCANIC_SUB_M;
            let [x0, z0] = [origin(index % 64, k % 16), origin(index / 64, k / 16)];
            let mut cells = vec![Vec::new(); 64];
            for vent in sub {
                let [x, z] = vent.centre;
                let reach = volcanic_reach(vent);
                for row in volcanic_fine(z, reach, z0) {
                    for col in volcanic_fine(x, reach, x0) {
                        cells[row * 8 + col].push(vent);
                    }
                }
            }
            for (c, cell) in cells.iter().enumerate() {
                rows[fine + c] = push_records(&mut rows, cell);
            }
        }
    }
    rows
}

/// Appends the records of one bin and returns its range (see [`volcanic_rows`]).
fn push_records(
    rows: &mut Vec<[f32; 4]>,
    records: &[&timefly_core::region::ground_feature::GroundFeature],
) -> [f32; 4] {
    let start = rows.len();
    for vent in records.iter().filter(|v| !v.is_pad()) {
        rows.extend(ground_rows(vent));
    }
    let crater_end = rows.len();
    for vent in records.iter().filter(|v| v.is_pad()) {
        rows.extend(ground_rows(vent));
    }
    [start as f32, rows.len() as f32, crater_end as f32, 0.]
}

/// A grid's ground-feature rows: its craters ([`volcanic_rows`]) and then its rock-layer zones
/// ([`strata_rows`]), whose first row row 0's `y` names (0: none).
pub fn feature_rows(grid: &timefly_core::region::grid::RegionGrid) -> Vec<[f32; 4]> {
    let mut rows = volcanic_rows(grid.ground_features());
    let zones = grid.inner.strata();
    if !zones.is_empty() {
        let start = rows.len();
        rows[0][1] = start as f32;
        rows.extend(strata_rows(zones));
    }
    let survey = grid.surveyed_land().rows();
    if !survey.is_empty() {
        rows.extend(timefly_core::region::land_cover::Cover::ALL.map(|c| c.shares()));
        rows[0][2] = rows.len() as f32;
        rows[0][3] = survey.len() as f32;
        rows.extend_from_slice(survey);
    }
    // The trailer indexes the streamed roof atlas and the geothermal surveys.
    let basins = crate::scene::GeyserClearings::new(grid.spec).append(&mut rows);
    rows.push([0., basins, 0., 0.]);
    rows
}

/// The rock-layer zones as the shader reads them (`strata_zone` in `terrain_cdlod.wesl`), from
/// their first row: `[count, 0, 0, 0]`, then four header rows a zone,
/// `[x0, z0, x1, z1]`, `[feather m, warp m, depth m, period m]`,
/// `[datum origin x, origin z, cell m, columns]`, `[rows, first datum row, first unit row,
/// unit count]` (rows counted from the zones' first row), then each zone's units, three rows
/// each (`[thickness m, cliff, run, 0]`, `[cliff rgb, 0]`, `[slope rgb, 0]`) after its basement
/// colour (`[rgb, 0]`), then its datum heights four to a row.
pub fn strata_rows(zones: &[timefly_core::region::strata::StrataZone]) -> Vec<[f32; 4]> {
    let mut rows = vec![[zones.len() as f32, 0., 0., 0.]];
    let headers = rows.len();
    rows.extend(std::iter::repeat_n([0.; 4], 4 * zones.len()));
    for (k, z) in zones.iter().enumerate() {
        let units = rows.len();
        rows.push([z.basement_rgb[0], z.basement_rgb[1], z.basement_rgb[2], 0.]);
        for u in &z.units {
            rows.push([u.thickness_m, u.cliff, u.run, 0.]);
            rows.push([u.cliff_rgb[0], u.cliff_rgb[1], u.cliff_rgb[2], 0.]);
            rows.push([u.slope_rgb[0], u.slope_rgb[1], u.slope_rgb[2], 0.]);
        }
        let datum = rows.len();
        for chunk in z.datum_m.chunks(4) {
            let mut row = [0.; 4];
            row[..chunk.len()].copy_from_slice(chunk);
            rows.push(row);
        }
        let h = headers + 4 * k;
        rows[h] = z.rect_m;
        rows[h + 1] = [z.feather_m, z.warp_m, z.depth_m, z.period_m];
        rows[h + 2] = [
            z.datum_origin_m[0],
            z.datum_origin_m[1],
            z.datum_cell_m,
            z.datum_cols as f32,
        ];
        rows[h + 3] = [
            z.datum_rows as f32,
            datum as f32,
            units as f32,
            z.units.len() as f32,
        ];
    }
    rows
}

/// The rows `[start, end)` the shader walks at region-local `(x, z)`: `volcanic_range`.
#[cfg(test)]
fn volcanic_span(rows: &[[f32; 4]], x: f32, z: f32) -> (usize, usize) {
    if rows[0][0] == 0. {
        return (0, 0);
    }
    let (col, row) = (volcanic_bin(x), volcanic_bin(z));
    let bin = rows[1 + row * 64 + col];
    if bin[2] == 0. {
        return (0, 0);
    }
    let (sr, sc) = (volcanic_sub_bin(z, row), volcanic_sub_bin(x, col));
    let mut sub = rows[bin[2] as usize + sr * 16 + sc];
    if sub[3] > 0. {
        let cell = |m: f32, bin: usize, sub: usize| {
            let origin = (bin as f32 - 32.) * 8192. + sub as f32 * VOLCANIC_SUB_M;
            ((m - origin) / VOLCANIC_FINE_M).floor().clamp(0., 7.) as usize
        };
        sub = rows[sub[3] as usize + cell(z, row, sr) * 8 + cell(x, col, sc)];
    }
    (sub[0] as usize, sub[1] as usize)
}

#[cfg(test)]
#[test]
fn volcanic_bins_keep_dense_chains_and_seam_neighbours() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    let vents: Vec<_> = (0..300)
        .map(|i| GroundFeature {
            centre: [(i as f32 - 150.) * 900., 0.],
            half_span_m: 32.,
            elevation_m: 1000.,
            shape: GroundShape::Cone {
                depth_m: 50.,
                slope: 0.1,
                extent_m: 0.,
            },
        })
        .collect();
    let rows = volcanic_rows(&vents);
    for vent in &vents {
        let [x, _] = vent.centre;
        for z in [-1., 1.] {
            let (start, end) = volcanic_span(&rows, x, z);
            assert!(
                rows[start..end]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .any(|r| r[0] == ground_rows(vent)[0])
            );
        }
    }
}

#[cfg(test)]
#[test]
fn every_point_within_reach_walks_its_record_and_far_points_walk_few() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    // Ten pads round a plateau, as Giza's, and a crater near a bin corner.
    let mut vents: Vec<GroundFeature> = (0..10)
        .map(|i| {
            GroundFeature::pad(
                [1000. + 140. * i as f32, -500. + 90. * (i % 3) as f32],
                [25., 25.],
                0.3,
                60.,
                40.,
            )
        })
        .collect();
    vents.push(GroundFeature {
        centre: [8192. - 30., 8192. + 20.],
        half_span_m: 300.,
        elevation_m: 1000.,
        shape: GroundShape::Cone {
            depth_m: 50.,
            slope: 0.1,
            extent_m: 0.,
        },
    });
    let rows = volcanic_rows(&vents);
    for vent in &vents {
        let [x, z] = vent.centre;
        let reach = vent.reach() * 0.999;
        for (dx, dz) in [
            (0., 0.),
            (reach, 0.),
            (-reach, 0.),
            (0., reach),
            (0., -reach),
        ] {
            let (start, end) = volcanic_span(&rows, x + dx, z + dz);
            assert!(
                rows[start..end]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .any(|r| r[0] == ground_rows(vent)[0]),
                "{x} {z} {dx} {dz}"
            );
        }
    }
    // 3 km from the pads a fragment in their 8192 m bin walks nothing.
    let (start, end) = volcanic_span(&rows, 1600., -3500.);
    assert_eq!(start, end);
    // Off the table's edge the clamped bins still find an edge crater.
    let edge = [GroundFeature {
        centre: [270_000., 0.],
        half_span_m: 300.,
        elevation_m: 1000.,
        shape: GroundShape::Cone {
            depth_m: 50.,
            slope: 0.1,
            extent_m: 0.,
        },
    }];
    let rows = volcanic_rows(&edge);
    let (start, end) = volcanic_span(&rows, 270_000., 0.);
    assert!(end > start);
}

/// Over Venice's hundreds of dug canals the shader walks only the few beside a place, and still
/// finds all that reach it: its ground, and the water within a vertex's margin.
#[cfg(test)]
#[test]
fn volcanic_bins_split_where_canals_crowd_a_city() {
    use timefly_core::landmarks::canals;
    use timefly_core::region::ground_feature::GroundFeature;
    let centre = timefly_core::geo::latlon_to_geo(45.438036, 12.3359744);
    let centre = timefly_core::geo::geo_to_render(centre);
    let age = timefly_core::deep_time::YearsBp::of_year(2026);
    let spec = timefly_core::region::grid::RegionSpec::new(centre, age, 1);
    let records = canals::dug(&canals::for_region(canals::shipped_courses(), &spec));
    let rows = volcanic_rows(&records);
    let wet = |record: &GroundFeature, x: f32, z: f32| {
        GroundFeature::gorge_water_at(std::slice::from_ref(record), x, z).is_some()
    };
    let reaches = |record: &GroundFeature, x: f32, z: f32| {
        let beside = [[0., 0.], [20., 0.], [-20., 0.], [0., 20.], [0., -20.]];
        record.height(x, z, 1.5) != 1.5 || beside.iter().any(|[dx, dz]| wet(record, x + dx, z + dz))
    };
    let (mut walked, mut places, mut most) = (0, 0, 0);
    for x in (-60..60).map(|i| i as f32 * 33.7) {
        for z in (-60..60).map(|i| i as f32 * 33.7) {
            let (start, end) = volcanic_span(&rows, x, z);
            let span = &rows[start..end];
            for record in records.iter().filter(|r| reaches(r, x, z)) {
                let packed = ground_rows(record);
                assert!(span.chunks(2).any(|r| r == packed), "{x} {z}: {record:?}");
            }
            walked += span.len() / 2;
            most = most.max(span.len() / 2);
            places += 1;
        }
    }
    assert!(records.len() > 1_000, "{} records", records.len());
    assert!(
        walked < 8 * places && most < 60,
        "{walked} over {places}, {most} at most"
    );
}

/// Bytes of [`TerrainParams`]: the patch array starts here.
pub const TERRAIN_PARAMS_BYTES: usize = 144;
/// Bytes of one [`PatchInstance`] (the array stride).
pub const PATCH_INSTANCE_BYTES: usize = 32;

/// One selected patch as the shader reads it (`PatchInstance` in `terrain_cdlod.wesl`).
/// Two 16-byte vectors, so the layout is the same under every WGSL alignment rule.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct PatchInstance {
    /// `[origin x cells, origin z cells, lod, 2^lod]`: the origin in finest-grid cells from the
    /// root's minimum corner ([`Patch::origin_cells`]).
    pub cells: [u32; 4],
    /// `[morph start m, morph end m, patch size m, reserved]`.
    pub morph: [f32; 4],
}

/// The storage buffer's header (`TerrainParams` in `terrain_cdlod.wesl`).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct TerrainParams {
    /// `[x, y, z, sea level]`: the main camera in render space (`crate::render_origin`). Every
    /// pass morphs and drops vertices from this camera, never from its own view, so shadows
    /// match the main pass.
    pub camera: [f32; 4],
    /// `[finest quad m, root corner m, Earth radius m, quads per patch side]`.
    pub lattice: [f32; 4],
    /// `[size m, spacing m, resolution, blend start e0 m]`.
    pub inner: [f32; 4],
    /// `[size m, spacing m, resolution, blend end e1 m]`.
    pub apron: [f32; 4],
    /// `[origin x cells, origin z cells, ground under the camera m, noise reduction]`: the render origin
    /// in finest cells from the root's minimum corner (`RenderOrigin::cells`, as `u32` bits),
    /// from which the shader draws each vertex, and the ground's height under the camera
    /// (`super::ground_under_m`): the morph measures the camera's height above it, as the
    /// selection does (M4 Task 2).
    pub origin: [f32; 4],
    /// `[wireframe (0 or 1), fog start m, fog scale, first cascade m]`: the fog reads a fragment's
    /// distance `d` as `max(d − start, 1 m) × scale` ([`super::view::ViewRanges`]); `[0, 1]`, the
    /// identity, at M2's heights. The last is the first shadow cascade's far bound
    /// ([`ViewRanges::first_cascade_m`]): the prepass draws the detail relief into that cascade
    /// only (M4 Task 5, ruling R5-4); 0 until the ranges are set, which draws it into none.
    pub shading: [f32; 4],
    /// What the bed is made of while the nymph is under water (`BedGround` in `bed.wesl`):
    /// `[mud, sand, gravel, the ripples' way]` in the shallows...
    pub bed_shallow: [f32; 4],
    /// ...`[mud, sand, gravel, algae]` in the deep...
    pub bed_deep: [f32; 4],
    /// ...and `[from m, to m, 1, 0]`, the depths between them; zeros in the air.
    pub bed_depths: [f32; 4],
}

impl TerrainParams {
    /// The header for a region grid and LOD settings, with the render origin at the region's
    /// centre and the camera on it. The shader reads vertex heights at texel coordinates made
    /// from whole cells, so each field's texels must be whole finest cells
    /// ([`LodSettings::field_cells`]; every region grid's are): a warning says when not.
    pub fn new(grid: &RegionGrid, settings: &LodSettings) -> TerrainParams {
        for (name, f) in [("inner", &grid.inner), ("apron", &grid.apron)] {
            if settings.field_cells(f.size_m, f.spacing_m()).is_none() {
                warn!(
                    field = name,
                    size_m = f.size_m,
                    res = f.res(),
                    "a terrain field's texels are not whole finest cells; its vertex heights \
                     will be read off the grid"
                );
            }
        }
        let field = |f: &Field, edge: f64| {
            [
                f.size_m as f32,
                f.spacing_m() as f32,
                f.res() as f32,
                edge as f32,
            ]
        };
        // The blend edges of `blended_height_m`.
        let e1 = grid.inner.size_m / 2.0;
        let e0 = e1 - BLEND_APRON_TEXELS * grid.apron.spacing_m();
        TerrainParams {
            camera: [0.0; 4],
            lattice: [
                settings.finest_quad_m() as f32,
                (-settings.extent_m() / 2.0) as f32,
                (EARTH_RADIUS_KM * 1000.0) as f32,
                settings.patch_quads as f32,
            ],
            inner: field(&grid.inner, e0),
            apron: field(&grid.apron, e1),
            origin: [0.0; 4],
            shading: [0.0, 0.0, 1.0, 0.0],
            ..default()
        }
        .with_origin([settings.centre_cells(); 2])
    }

    /// The same header with the render origin at `cells` (finest cells from the root's minimum
    /// corner, `RenderOrigin::cells`).
    pub fn with_origin(self, cells: [u32; 2]) -> TerrainParams {
        let [_, _, ground, noise_reduction] = self.origin;
        TerrainParams {
            origin: [
                f32::from_bits(cells[0]),
                f32::from_bits(cells[1]),
                ground,
                noise_reduction,
            ],
            ..self
        }
    }

    /// The render origin's cells, as [`TerrainParams::with_origin`] set them.
    pub fn origin_cells(&self) -> [u32; 2] {
        [self.origin[0].to_bits(), self.origin[1].to_bits()]
    }

    /// The same header with the ground under the main camera at `ground_m` (m), the morph
    /// distance's vertical term `max(camera y − ground, 0)`.
    pub fn with_ground(self, ground_m: f32) -> TerrainParams {
        let [x, z, _, noise_reduction] = self.origin;
        TerrainParams {
            origin: [x, z, ground_m, noise_reduction],
            ..self
        }
    }

    /// How far to fade out optional paint noise (0 for full detail, 1 to skip it).
    pub(super) fn with_noise_reduction(mut self, reduction: f32) -> TerrainParams {
        self.origin[3] = reduction;
        self
    }

    /// The same header with the main camera at `camera` (render space).
    pub fn with_camera(self, camera: Vec3) -> TerrainParams {
        TerrainParams {
            camera: [camera.x, camera.y, camera.z, 0.0],
            ..self
        }
    }

    /// The same header over `bed`, or the ground above the water.
    pub fn with_bed(self, bed: Option<&BedView>) -> TerrainParams {
        let Some(bed) = bed else {
            return TerrainParams {
                bed_shallow: [0.0; 4],
                bed_deep: [0.0; 4],
                bed_depths: [0.0; 4],
                ..self
            };
        };
        let BedGround {
            shallow: [mud, sand, gravel],
            deep: [deep_mud, deep_sand, deep_gravel],
            from_m,
            to_m,
        } = bed.ground;
        TerrainParams {
            bed_shallow: [mud, sand, gravel, bed.ripples],
            bed_deep: [deep_mud, deep_sand, deep_gravel, bed.algae],
            bed_depths: [from_m, to_m, 1.0, 0.0],
            ..self
        }
    }

    /// The same header with the wireframe view on or off.
    pub fn with_wireframe(self, on: bool) -> TerrainParams {
        let [_, start, scale, reserved] = self.shading;
        TerrainParams {
            shading: [if on { 1.0 } else { 0.0 }, start, scale, reserved],
            ..self
        }
    }

    /// The same header with the fog's start and scale and the first shadow cascade's far bound
    /// from `ranges`.
    pub fn with_fog(self, ranges: &ViewRanges) -> TerrainParams {
        let [wireframe, ..] = self.shading;
        TerrainParams {
            shading: [
                wireframe,
                ranges.fog_start_m,
                ranges.fog_scale(),
                ranges.first_cascade_m(),
            ],
            ..self
        }
    }
}

/// The selected patches as the shader reads them, in order (slot `i` is `MeshTag(i)`).
pub fn patch_instances(patches: &[Patch], settings: &LodSettings) -> Vec<PatchInstance> {
    patches
        .iter()
        .map(|p| patch_instance(p, settings))
        .collect()
}

pub(super) fn patch_instance(patch: &Patch, settings: &LodSettings) -> PatchInstance {
    let [x, z] = patch.origin_cells(settings);
    PatchInstance {
        cells: [x, z, patch.lod, 1 << patch.lod],
        morph: [
            patch.morph_range_m[0],
            patch.morph_range_m[1],
            patch.size_m as f32,
            0.0,
        ],
    }
}

/// The whole storage buffer: the header, then `capacity` patch slots (the instances first, the
/// rest zero). Its size depends only on `capacity`, so rewriting it every frame reuses the GPU
/// buffer. Instances beyond `capacity` are dropped.
pub fn terrain_buffer_bytes(
    params: &TerrainParams,
    instances: &[PatchInstance],
    capacity: usize,
) -> Vec<u8> {
    let mut bytes = vec![0u8; TERRAIN_PARAMS_BYTES + capacity * PATCH_INSTANCE_BYTES];
    bytes[..TERRAIN_PARAMS_BYTES].copy_from_slice(bytemuck::bytes_of(params));
    write_patch_slots(&mut bytes[TERRAIN_PARAMS_BYTES..], instances, 0);
    bytes
}

/// Packs the occupied slots and clears only slots that were just vacated.
pub(super) fn write_patch_slots(slots: &mut [u8], instances: &[PatchInstance], previous: usize) {
    let capacity = slots.len() / PATCH_INSTANCE_BYTES;
    let used = instances.len().min(capacity);
    let packed: &[u8] = bytemuck::cast_slice(&instances[..used]);
    slots[..packed.len()].copy_from_slice(packed);
    if previous > used {
        slots[packed.len()..previous.min(capacity) * PATCH_INSTANCE_BYTES].fill(0);
    }
}

/// A field's heights as an `R32Float` texture: texel `(col, row)` is field column `col`, row
/// `row` (row 0 north). Mips `1..=floor(log2(res))` hold the field's river floors, not
/// downsampled heights ([`river_floor_levels`]): the vertex stage lowers coarse vertices onto
/// them, and nothing samples this texture with a filter. Render-world only: the CPU copy stays
/// in the region grid.
pub fn height_image(field: &Field) -> Image {
    texel_image(field, TextureFormat::R32Float, |i| [field.elevation_m()[i]])
}

/// The bytes of a texel of [`banked_height_image`].
pub const BANKED_HEIGHT_TEXEL_BYTES: usize = 16;

/// The inner field's heights as [`height_image`]'s, each with what the ground beside a river is
/// shaped from ([`BankTap`]): `Rgba32Float`, `[height, water level, half-width, centreline
/// offset]`. The heights carry it, rather than the ground reading the water's texture, so that
/// the banks change in the very frame the heights do ([`super::begin_replace`]) and WebGL2's
/// textures suffice. The mips' floors stand in the first channel.
pub fn banked_height_image(field: &Field) -> Image {
    texel_image(field, TextureFormat::Rgba32Float, |i| {
        let tap = BankTap::of(field, i);
        [tap.h_m, tap.level_m, tap.half_width_m, tap.offset_m]
    })
}

/// A texture of a field's texels and its river floors ([`height_image`]).
fn texel_image<const N: usize>(
    field: &Field,
    format: TextureFormat,
    texel: impl Fn(usize) -> [f32; N],
) -> Image {
    let levels = river_floor_levels(field);
    // One allocation of exactly the texture's size (ruling R13-3): a clone grown by the mips and
    // then copied left ~15 MB of oddly sized blocks per field, which macOS keeps resident, so
    // every region entered crept the footprint by about 5.5 MiB (`tests/height_image_alloc.rs`).
    let texels = field.elevation_m().len() + levels.iter().map(Vec::len).sum::<usize>();
    let mut bytes: Vec<u8> = Vec::with_capacity(texels * N * size_of::<f32>());
    for i in 0..field.elevation_m().len() {
        bytes.extend_from_slice(bytemuck::cast_slice(&texel(i)));
    }
    for floor in levels.iter().flatten() {
        let mut texel = [0.0f32; N];
        texel[0] = *floor;
        bytes.extend_from_slice(bytemuck::cast_slice(&texel));
    }
    let mut image = Image::new_uninit(
        field_extent(field),
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(bytes);
    image.texture_descriptor.mip_level_count = 1 + levels.len() as u32;
    image
}

/// Blend the two prevalent climate classes within a few kilometres before looking
/// up their colours. A categorical Köppen cell can otherwise paint a staircase,
/// or a narrow second "river" beside a valley. Ice and shoreline remain local.
fn climate_paint(field: &Field) -> Vec<[u8; 4]> {
    const BLEND_RADIUS_M: f64 = 3200.0;
    let codes = field.surface();
    let mut paint = codes.to_vec();
    let n = field.res() as usize;
    let radius = ((BLEND_RADIUS_M / field.spacing_m()).floor() as usize).min(n - 1);
    if radius == 0 || codes.iter().all(|p| p[0] == codes[0][0]) {
        return paint;
    }

    // Sliding window. Each column counts the classes in the current band of rows.
    let mut columns = vec![[0i32; ALL_BIOMES.len()]; n];
    for y in 0..n {
        let first = if y == 0 { 0 } else { y + radius };
        for row in first..=(y + radius).min(n - 1) {
            for (col, pixel) in columns.iter_mut().zip(&codes[row * n..][..n]) {
                col[usize::from(pixel[0].min(11))] += 1;
            }
        }
        if y > radius {
            let row = y - radius - 1;
            for (col, pixel) in columns.iter_mut().zip(&codes[row * n..][..n]) {
                col[usize::from(pixel[0].min(11))] -= 1;
            }
        }

        let mut counts = [0; ALL_BIOMES.len()];
        for (x, pixel) in paint[y * n..][..n].iter_mut().enumerate() {
            let first = if x == 0 { 0 } else { x + radius };
            for col in &columns[first.min(n)..(x + radius + 1).min(n)] {
                for (count, add) in counts.iter_mut().zip(col) {
                    *count += add;
                }
            }
            if x > radius {
                for (count, sub) in counts.iter_mut().zip(columns[x - radius - 1]) {
                    *count -= sub;
                }
            }
            let (mut major, mut minor) = ((0, 0), (0, 0));
            for (class, &count) in counts.iter().enumerate() {
                if count > major.1 {
                    minor = major;
                    major = (class, count);
                } else if count > minor.1 {
                    minor = (class, count);
                }
            }
            pixel[0] = major.0 as u8;
            if minor.1 > 0 {
                let total = major.1 + minor.1;
                // The runner-up accounts for at most half: use all five bits for [0, 0.5].
                let fraction = (62 * minor.1 + total / 2) / total;
                pixel[0] |= (minor.0 as u8) << 4;
                pixel[1] |= (fraction as u8) << 3;
            }
        }
    }
    paint
}

/// Two climate palette indices, era and blend fraction, local ice, and local shore/snowline.
pub fn surface_image(field: &Field) -> Image {
    let bytes = climate_paint(field).into_flattened();
    Image::new(
        field_extent(field),
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// A field's ecology bytes (`[riparian, continent, roughness, water fade]`, M4 Task 3) as an
/// `Rgba8Unorm` texture, laid out like [`height_image`].
pub fn ecology_image(field: &Field) -> Image {
    let bytes: Vec<u8> = field.ecology().iter().flatten().copied().collect();
    Image::new(
        field_extent(field),
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Both fields' land-use bytes (`[cropland, pasture, built, clearing]`, 255 unknown; M5 Task 9)
/// as one `Rgba8Unorm` texture, so the terrain binds one texture for them: the inner field in
/// columns `0..inner.res`, the apron beside it from column `inner.res`, each from row 0 (rows the
/// smaller field leaves are zero). After them come both fields' volcanic bytes, four to a texel,
/// and then both fields' forest kinds and covers ([`forest_kind_byte`], [`forest_cover_byte`],
/// `terrain.wesl`'s `forest_at`), two texels to an RGBA texel. One binding keeps the material
/// within WebGPU's sampled textures per stage.
pub fn landuse_image(grid: &RegionGrid) -> Image {
    let (inner, apron) = (&grid.inner, &grid.apron);
    // Pack four volcanic surface bytes per RGBA texel after the two land-use fields.
    let shares = inner.res() + apron.res();
    let forest0 = shares + shares.div_ceil(4);
    let width = forest0 + shares.div_ceil(2);
    let height = inner.res().max(apron.res());
    let mut bytes = vec![0u8; (width * height * 4) as usize];
    for (field, x0) in [(inner, 0), (apron, inner.res())] {
        let res = field.res() as usize;
        for (row, texels) in field.landuse().chunks(res).enumerate() {
            let at = (row * width as usize + x0 as usize) * 4;
            bytes[at..at + res * 4].copy_from_slice(texels.as_flattened());
            let start = (row * width as usize + shares as usize) * 4 + x0 as usize;
            for (target, value) in bytes[start..start + res]
                .iter_mut()
                .zip(&field.volcanic()[row * res..(row + 1) * res])
            {
                *target = value.0;
            }
            let start = (row * width as usize + forest0 as usize) * 4 + 2 * x0 as usize;
            let (pairs, _) = bytes[start..start + 2 * res].as_chunks_mut::<2>();
            for (target, texel) in pairs
                .iter_mut()
                .zip(&field.forest()[row * res..(row + 1) * res])
            {
                target.copy_from_slice(&[forest_kind_byte(*texel), forest_cover_byte(*texel)]);
            }
        }
    }
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Bytes per texel of [`water_image`].
pub const WATER_TEXEL_BYTES: usize = 16;

/// A field's water as an `Rgba32Uint` texture, laid out like [`height_image`]. Texel `(col,
/// row)` holds four `u32` words:
///
/// | word | value | WGSL decode |
/// |---|---|---|
/// | 0 | the water level `W` (m), f32 bits | `bitcast<f32>(w.x)` |
/// | 1 | `W − h` (m), f32 bits, `h` the field's stored height | `bitcast<f32>(w.y)` |
/// | 2 | the river texel's ribbon (low half) and signed centreline offset (high half), f16 | `unpack2x16float(w.z)` |
/// | 3 | the river's flow `(east, −north)` (m/s) in the texel's own east/north frame, f16 | `unpack2x16float(w.w)` |
///
/// Words 2 and 3 are the grid's own f16 bits, reordered (the offset beside the ribbon) and the
/// north flow's sign bit flipped, so nothing is rounded twice. The flow is in the frame of the
/// texel's own direction (its local east and north), not the region's axes: region `+x` and
/// `+z` (south) match the texel's east and south at the region's centre, and turn away from
/// them by about `(d / R) · tan(latitude)` at a distance `d` from it (1.4–3.7° across the inner
/// region, up to about 30° in the far apron at 70° latitude). The water shader reads it as
/// region `(+x, +z)` without rotating it (ruling 1 of Task 8): ripples drift a few degrees off
/// the channel's line, invisible against the channel's own meanders. A
/// reader rebuilds the ribbon between texels exactly as
/// [`blended_water`](timefly_core::terrain::blended_water) does: it interpolates the half-width
/// `ribbon + |offset|` and the offset, then takes `half-width − |offset|`. Word 1 interpolates to
/// the blended level minus the blended height, so the water shader needs no height texture.
/// Render-world only: built at upload, freed once extracted. The grid keeps its levels for the
/// fly's floor and frees its river texels after the upload (`Field::free_rivers`); a freed
/// field's texels carry no river.
pub fn water_image(field: &Field) -> Image {
    pack_water_image(field, &[])
}

/// Mips on the inner field bound water geometry over sub-quad river channels.
pub fn inner_water_image(field: &Field) -> Image {
    pack_water_image(
        field,
        &timefly_core::terrain::river_floor::river_surface_levels(field),
    )
}

/// A 1×1 water texture with no river and no water (its level [`NO_WATER_DROP_M`] under a
/// ground of 0): the terrain's stand-in for the inner water while a replace swaps it. Its size
/// differs from every field's, which tells the terrain's `wet_bank_at` to paint no wet bank.
///
/// [`NO_WATER_DROP_M`]: timefly_core::hydrology::params::NO_WATER_DROP_M
pub fn no_water_image() -> Image {
    let level = -(timefly_core::hydrology::params::NO_WATER_DROP_M as f32);
    let [ribbon, east, north, offset] = timefly_core::region::grid::RIVER_NONE;
    let words = [
        level.to_bits(),
        level.to_bits(),
        u32::from(ribbon) | u32::from(offset) << 16,
        u32::from(east) | (u32::from(north) ^ 0x8000) << 16,
    ];
    let mut image = Image::new_uninit(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba32Uint,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(bytemuck::bytes_of(&words).to_vec());
    image
}

fn pack_water_image(field: &Field, levels: &[Vec<f32>]) -> Image {
    const SIGN: u32 = 0x8000;
    let mut bytes = Vec::with_capacity(
        (field.water_level_m().len() + levels.iter().map(Vec::len).sum::<usize>())
            * WATER_TEXEL_BYTES,
    );
    // `river_at`: a grid whose rivers were freed after an earlier upload draws none.
    for (i, (&level, &h)) in field
        .water_level_m()
        .iter()
        .zip(field.elevation_m())
        .enumerate()
    {
        let [ribbon, east, north, offset] = field.river_at(i);
        let words = [
            level.to_bits(),
            (level - h).to_bits(),
            u32::from(ribbon) | u32::from(offset) << 16,
            u32::from(east) | (u32::from(north) ^ SIGN) << 16,
        ];
        bytes.extend(words.iter().flat_map(|w| w.to_le_bytes()));
    }
    for mip in levels {
        for &height in mip {
            bytes.extend_from_slice(bytemuck::bytes_of(&[height.to_bits(), 0, 0, 0]));
        }
    }
    let mut image = Image::new_uninit(
        field_extent(field),
        TextureDimension::D2,
        TextureFormat::Rgba32Uint,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(bytes);
    image.texture_descriptor.mip_level_count = 1 + levels.len() as u32;
    image
}

/// Every biome class, in discriminant order (`ALL_BIOMES[i] as usize == i`).
pub const ALL_BIOMES: [BiomeClass; 12] = [
    BiomeClass::TropicalRainforest,
    BiomeClass::MonsoonSavanna,
    BiomeClass::HotDesert,
    BiomeClass::ColdDesert,
    BiomeClass::Steppe,
    BiomeClass::Mediterranean,
    BiomeClass::TemperateBroadleaf,
    BiomeClass::TemperateRainforest,
    BiomeClass::Boreal,
    BiomeClass::Tundra,
    BiomeClass::IceCap,
    BiomeClass::Alpine,
];

/// Every vegetation era, in discriminant order (`ALL_ERAS[i] as usize == i`).
pub const ALL_ERAS: [VegetationEra; 6] = [
    VegetationEra::Barren,
    VegetationEra::EarlyPlants,
    VegetationEra::FirstForests,
    VegetationEra::ConiferAge,
    VegetationEra::FloweringPlants,
    VegetationEra::Modern,
];

/// The colours a palette entry holds per `(era, biome)`, in column order.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PaletteKind {
    Ground = 0,
    Canopy = 1,
    Rock = 2,
}

/// Palette texture size: three columns (ground, canopy, rock) per biome class, one row per
/// vegetation era. Texel `(biome × 3 + kind, era)`.
pub const PALETTE_SIZE: UVec2 = UVec2::new(36, 6);

/// Index into [`palette_texels`] of a colour (row-major, row = era).
pub fn palette_texel_index(era: VegetationEra, biome: BiomeClass, kind: PaletteKind) -> usize {
    era as usize * PALETTE_SIZE.x as usize + biome as usize * 3 + kind as usize
}

/// The share of the ground a biome's canopy covers where plants grow, which the shader breaks
/// into brushy patches. Where nothing grows the canopy colour equals the ground's, so the cover
/// does not matter there.
pub fn canopy_cover(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::TropicalRainforest => 0.95,
        BiomeClass::MonsoonSavanna => 0.45,
        BiomeClass::HotDesert => 0.06,
        BiomeClass::ColdDesert => 0.12,
        BiomeClass::Steppe => 0.40,
        BiomeClass::Mediterranean => 0.50,
        BiomeClass::TemperateBroadleaf => 0.85,
        BiomeClass::TemperateRainforest => 0.95,
        BiomeClass::Boreal => 0.85,
        BiomeClass::Tundra => 0.50,
        BiomeClass::IceCap => 0.0,
        BiomeClass::Alpine => 0.35,
    }
}

/// The palette texture's texels ([`PALETTE_SIZE`], row-major, sRGB bytes): Task 3's
/// [`palette`] for every era and biome, ground, canopy and rock side by side. Alpha (linear) is
/// the ground's [`sand_sea_weight`], the canopy's [`canopy_cover`] and the rock's
/// [`rock_exposure`].
pub fn palette_texels() -> Vec<[u8; 4]> {
    let mut texels = vec![[0u8; 4]; (PALETTE_SIZE.x * PALETTE_SIZE.y) as usize];
    for era in ALL_ERAS {
        for biome in ALL_BIOMES {
            let p = palette(era, biome);
            let cover = (canopy_cover(biome) * 255.0).round() as u8;
            let sand = (sand_sea_weight(biome) * 255.0).round() as u8;
            let exposure = (rock_exposure(era, biome) * 255.0).round() as u8;
            for (kind, colour, alpha) in [
                (PaletteKind::Ground, p.ground, sand),
                (PaletteKind::Canopy, p.canopy, cover),
                (PaletteKind::Rock, p.rock, exposure),
            ] {
                let [r, g, b, _] =
                    Srgba::from(LinearRgba::rgb(colour[0], colour[1], colour[2])).to_u8_array();
                texels[palette_texel_index(era, biome, kind)] = [r, g, b, alpha];
            }
        }
    }
    texels
}

/// The palette texture (`Rgba8UnormSrgb`, so `textureLoad` returns linear colour).
pub fn palette_image() -> Image {
    let bytes: Vec<u8> = palette_texels().into_iter().flatten().collect();
    Image::new(
        Extent3d {
            width: PALETTE_SIZE.x,
            height: PALETTE_SIZE.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn field_extent(field: &Field) -> Extent3d {
    Extent3d {
        width: field.res(),
        height: field.res(),
        depth_or_array_layers: 1,
    }
}

/// A forest texel's kind of trees as the terrain reads it (`terrain.wesl`'s `forest_kind`): 0
/// where the map gives no kind ([`FOREST_KIND`] unset), else the needleleaved share in 16 steps
/// in the high nibble and the deciduous share in 15 steps, plus 1, in the low.
pub fn forest_kind_byte(texel: [u8; 4]) -> u8 {
    use timefly_core::vegetation::forests::{
        FOREST_KIND, FOREST_TEXEL_DECIDUOUS, FOREST_TEXEL_FLAGS, FOREST_TEXEL_NEEDLE,
    };
    if texel[FOREST_TEXEL_FLAGS] & FOREST_KIND == 0 {
        return 0;
    }
    let steps = |byte: u8, n: f32| (f32::from(byte) / 255.0 * n).round() as u8;
    steps(texel[FOREST_TEXEL_NEEDLE], 15.0) << 4 | (steps(texel[FOREST_TEXEL_DECIDUOUS], 14.0) + 1)
}

/// A forest texel's tree cover as the terrain reads it (`terrain.wesl`'s `forest_cover`): 0
/// where the texel holds no stop's map ([`FOREST_COVER`] unset), else the cover in 254 steps,
/// plus 1.
///
/// [`FOREST_COVER`]: timefly_core::vegetation::forests::FOREST_COVER
pub fn forest_cover_byte(texel: [u8; 4]) -> u8 {
    use timefly_core::vegetation::forests::{FOREST_COVER, FOREST_TEXEL_COVER, FOREST_TEXEL_FLAGS};
    if texel[FOREST_TEXEL_FLAGS] & FOREST_COVER == 0 {
        return 0;
    }
    (f32::from(texel[FOREST_TEXEL_COVER]) / 255.0 * 254.0).round() as u8 + 1
}

/// `terrain.wesl`'s `mapped_canopy`: the canopy colour and cover where the forest map's closed
/// share passes the biome's own canopy cover `own` (the shader's FOREST_CLOSED_COVER docs).
/// `kind` and `cover` are `forest_at`'s (weighted by how far each is known); `mangrove`, `lush`
/// and `conifer` the evergreen broadleaf, deciduous broadleaf and conifer greens.
pub fn mapped_canopy(
    canopy: Vec3,
    own: f32,
    [mangrove, lush, conifer]: [Vec3; 3],
    kind: Vec3,
    cover: Vec2,
) -> (Vec3, f32) {
    use timefly_core::vegetation::forests::CLOSED_COVER;
    const FOREST_RAISE_COVER: [f32; 2] = [0.75, 0.85];
    if cover.y <= 0.0 {
        return (canopy, own);
    }
    let closed = (cover.x / cover.y / CLOSED_COVER as f32).clamp(0.0, 1.0);
    let t = ((own - FOREST_RAISE_COVER[0]) / (FOREST_RAISE_COVER[1] - FOREST_RAISE_COVER[0]))
        .clamp(0.0, 1.0);
    let open_biome = 1.0 - t * t * (3.0 - 2.0 * t);
    let gain = (closed - own).max(0.0) * cover.y * open_biome;
    if gain <= 0.0 {
        return (canopy, own);
    }
    let (needle, deciduous) = if kind.z > 0.0 {
        (kind.x / kind.z, kind.y / kind.z)
    } else {
        (0.0, 0.0)
    };
    let green = mangrove
        .lerp(lush, deciduous)
        .lerp(conifer, needle)
        .lerp(Vec3::from(LARCH_LINEAR), larch_share(needle, deciduous));
    let total = own + gain;
    (canopy.lerp(green, gain / total), total)
}

/// The needleleaved share of `biome`'s own Modern trees (its tree table, Eurasia's): the share
/// past which `terrain.wesl`'s `forest_canopy` turns the canopy toward the conifers' green, and
/// short of which toward the broadleaf green (its OWN_NEEDLE table).
pub fn own_needle(biome: BiomeClass) -> f32 {
    use timefly_core::vegetation::kinds::SizeClass;
    use timefly_core::vegetation::mix::{needleleaved, plant_mix};
    let mix = plant_mix(
        timefly_core::region::biome::VegetationEra::Modern,
        biome,
        timefly_core::vegetation::continent::Continent::Eurasia,
        timefly_core::deep_time::YearsBp(0.0),
        SizeClass::Tree,
    );
    mix.entries
        .iter()
        .filter(|e| needleleaved(e.kind))
        .fold(0.0, |sum, e| sum + e.share)
}

/// The larch's soft needles (linear, [`crate::scene::LARCH_NEEDLES_LINEAR`]), which the forest
/// map's larch share paints the canopy, as the trees' own leaves. `terrain.wesl`'s
/// `LARCH_LINEAR`.
pub const LARCH_LINEAR: [f32; 3] = crate::scene::LARCH_NEEDLES_LINEAR;

/// `terrain.wesl`'s `larch_share`: the larch share of a forest of needleleaved share `needle`
/// and deciduous share `deciduous` ([`Forest::larch`](timefly_core::vegetation::forests::Forest::larch)).
pub fn larch_share(needle: f32, deciduous: f32) -> f32 {
    (deciduous - (1.0 - needle)).clamp(0.0, needle)
}

/// `terrain.wesl`'s `forest_canopy`: the canopy colour `canopy` turned toward `conifer` or
/// `broadleaf` by the forest map's kind `kind` (`forest_at`: the needleleaved and deciduous
/// shares, each times how far the kind is known, and that weight), against the biome's own
/// needleleaved share `own`; deciduous broadleaf trees lighten it, and its larch share turns it
/// to [`LARCH_LINEAR`].
pub fn forest_canopy(canopy: Vec3, conifer: Vec3, broadleaf: Vec3, own: f32, kind: Vec3) -> Vec3 {
    const FOREST_KIND_TINT: f32 = 0.8;
    const DECIDUOUS_LIGHT: f32 = 0.12;
    if kind.z <= 0.0 {
        return canopy;
    }
    let (needle, deciduous) = (kind.x / kind.z, kind.y / kind.z);
    let larch = larch_share(needle, deciduous);
    let more = (needle - own).max(0.0) / (1.0 - own).max(1e-3);
    let fewer = (own - needle).max(0.0) / own.max(1e-3);
    let tinted = (canopy.lerp(conifer, more).lerp(broadleaf, fewer)
        * (1.0 + DECIDUOUS_LIGHT * (deciduous - larch)))
        .lerp(Vec3::from(LARCH_LINEAR), larch);
    canopy.lerp(tinted, FOREST_KIND_TINT * kind.z)
}

/// What the ground's paint reads (bindings in the module docs): the tiles of
/// [`super::ground_tiles`] are drawn with it. The scene's holds the current region's, and its
/// material takes what the drawn ground shares ([`terrain_material`]).
#[derive(AsBindGroup, Debug, Clone, Default, PartialEq)]
pub struct GroundPaint {
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only, visibility(fragment)))]
    #[cfg_attr(
        feature = "webgl",
        texture(100, sample_type = "u_int", visibility(fragment))
    )]
    pub patches: Table,
    #[texture(101, sample_type = "float", filterable = false, visibility(fragment))]
    pub inner_height: Handle<Image>,
    #[texture(102, sample_type = "float", filterable = false, visibility(fragment))]
    pub apron_height: Handle<Image>,
    #[texture(103, sample_type = "float", filterable = false, visibility(fragment))]
    pub inner_surface: Handle<Image>,
    #[texture(104, sample_type = "float", filterable = false, visibility(fragment))]
    pub apron_surface: Handle<Image>,
    #[texture(105, sample_type = "float", filterable = false, visibility(fragment))]
    pub palette: Handle<Image>,
    #[uniform(106, visibility(fragment))]
    pub look: TerrainLook,
    #[texture(107, sample_type = "float", filterable = false, visibility(fragment))]
    pub inner_ecology: Handle<Image>,
    #[texture(108, sample_type = "float", filterable = false, visibility(fragment))]
    pub apron_ecology: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), storage(109, read_only, visibility(fragment)))]
    #[cfg_attr(
        feature = "webgl",
        texture(109, sample_type = "u_int", visibility(fragment))
    )]
    pub coarse_paint_noise: Table,
    /// Both fields' land use ([`landuse_image`]).
    #[texture(112, sample_type = "float", filterable = false, visibility(fragment))]
    pub landuse: Handle<Image>,
    /// The inner field's water ([`inner_water_image`]), for the wet bank; [`no_water_image`]
    /// while a replace swaps the water.
    #[texture(113, sample_type = "u_int", visibility(fragment))]
    pub inner_water: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), storage(115, read_only, visibility(fragment)))]
    #[cfg_attr(
        feature = "webgl",
        texture(115, sample_type = "u_int", visibility(fragment))
    )]
    pub volcanic_features: Table,
    /// The exposed rail cuttings. The paint doesn't read them: the drawn ground does.
    pub rail_cuts: Handle<ShaderBuffer>,
}

/// The CDLOD extension of the terrain's `StandardMaterial` (bindings in the module docs).
///
/// WebGL2 promises 16 textures to both shader stages together, tables included
/// ([`crate::gpu_table`]), and Bevy's view takes 5: these 11 fill it, which is why the base material
/// binds none ([`PlainMaterial`]).
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct TerrainExtension {
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only))]
    #[cfg_attr(feature = "webgl", texture(100, sample_type = "u_int"))]
    pub patches: Table,
    #[texture(101, sample_type = "float", filterable = false, visibility(vertex))]
    pub inner_height: Handle<Image>,
    #[texture(102, sample_type = "float", filterable = false, visibility(vertex))]
    pub apron_height: Handle<Image>,
    #[uniform(106)]
    pub look: TerrainLook,
    #[texture(107, sample_type = "float", filterable = false, visibility(vertex))]
    pub inner_ecology: Handle<Image>,
    #[texture(108, sample_type = "float", filterable = false, visibility(vertex))]
    pub apron_ecology: Handle<Image>,
    /// The natural surfaces' generated textures ([`crate::textures::NATURAL_TEXTURES`]).
    #[texture(110, dimension = "2d_array", visibility(fragment))]
    #[sampler(111, visibility(fragment))]
    pub natural: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), storage(114, read_only, visibility(fragment)))]
    #[cfg_attr(
        feature = "webgl",
        texture(114, sample_type = "u_int", visibility(fragment))
    )]
    pub rail_cuts: Table,
    #[cfg_attr(not(feature = "webgl"), storage(115, read_only))]
    #[cfg_attr(feature = "webgl", texture(115, sample_type = "u_int"))]
    pub volcanic_features: Table,
    /// The ground's saved paint and the table of its tiles ([`super::ground_tiles`]).
    #[texture(116, dimension = "2d_array", visibility(fragment))]
    #[sampler(119, visibility(fragment))]
    pub saved_albedo: Handle<Image>,
    #[texture(117, dimension = "2d_array", visibility(fragment))]
    pub saved_shape: Handle<Image>,
    #[texture(118, dimension = "2d_array", visibility(fragment))]
    pub saved_kinds: Handle<Image>,
    /// WebGL2 has it in the last layer of [`Self::saved_kinds`].
    #[cfg_attr(not(feature = "webgl"), storage(120, read_only, visibility(fragment)))]
    pub saved_table: Handle<ShaderBuffer>,
}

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

    // Ground with no holes in it draws without the shader's `discard` ([`super::holes`]).
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if layout.0.contains(super::holes::ATTRIBUTE_SOLID)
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
fn drop_uvs(descriptor: &mut RenderPipelineDescriptor) {
    let fragment = descriptor.fragment.as_mut().map(|f| &mut f.shader_defs);
    for defs in std::iter::once(&mut descriptor.vertex.shader_defs).chain(fragment) {
        defs.retain(
            |def| !matches!(def, ShaderDefVal::Bool(name, _) if name.starts_with("VERTEX_UVS")),
        );
    }
}

/// The drawn ground's material: what it shares with `paint`, and the tiles `saved` in.
pub fn terrain_material(paint: &GroundPaint, saved: &SavedImages) -> TerrainMaterial {
    TerrainMaterial {
        base: PlainMaterial {
            standard: StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.95,
                reflectance: 0.2,
                ..default()
            },
        },
        extension: TerrainExtension {
            patches: paint.patches.clone(),
            inner_height: paint.inner_height.clone(),
            apron_height: paint.apron_height.clone(),
            look: paint.look,
            inner_ecology: paint.inner_ecology.clone(),
            apron_ecology: paint.apron_ecology.clone(),
            natural: crate::textures::NATURAL_TEXTURES,
            rail_cuts: table(&paint.rail_cuts),
            volcanic_features: paint.volcanic_features.clone(),
            saved_albedo: saved.albedo.clone(),
            saved_shape: saved.shape.clone(),
            saved_kinds: saved.kinds.clone(),
            saved_table: SAVED_TABLE,
        },
    }
}

/// The rail-cut buffer of a region with no cuts: the header row alone, zero bins (the layout the
/// railways write when a region has cuts, `railways::mountain::Cuts::buffer`).
pub fn no_rail_cuts() -> ShaderBuffer {
    ShaderBuffer::new(vec![[0f32; 4]], RenderAssetUsages::RENDER_WORLD)
}

/// Adds the embedded terrain shaders to the shader assets, so the terrain renders from any
/// asset root. `terrain_cdlod.wesl` registers as the WESL module `package::terrain_cdlod`,
/// `noise.wesl` as `package::noise` (`import package::noise::gradient_noise3;`) and
/// `snowline.wesl` as `package::snowline`, `planet.wesl` as `package::planet`, `waves.wesl`
/// as `package::waves`, `stream.wesl` as `package::stream`, `surf.wesl` as `package::surf` and
/// `bed.wesl` as `package::bed`.
pub fn add_terrain_shaders(shaders: &mut Assets<Shader>) {
    add_noise_shader(shaders);
    crate::scene::add_daylight_shader(shaders);
    let planet = Shader::from_wesl(
        include_str!("../../assets/shaders/planet.wesl"),
        "embedded://timefly/planet.wesl",
    );
    let table = Shader::from_wesl(
        include_str!("../../assets/shaders/terrain_table.wesl"),
        "embedded://timefly/terrain_table.wesl",
    );
    let snowline = Shader::from_wesl(
        include_str!("../../assets/shaders/snowline.wesl"),
        "embedded://timefly/snowline.wesl",
    );
    let bed = Shader::from_wesl(
        include_str!("../../assets/shaders/bed.wesl"),
        "embedded://timefly/bed.wesl",
    );
    let waves = Shader::from_wesl(
        include_str!("../../assets/shaders/waves.wesl"),
        "embedded://timefly/waves.wesl",
    );
    let stream = Shader::from_wesl(
        include_str!("../../assets/shaders/stream.wesl"),
        "embedded://timefly/stream.wesl",
    );
    let surf = Shader::from_wesl(
        include_str!("../../assets/shaders/surf.wesl"),
        "embedded://timefly/surf.wesl",
    );
    let cdlod = Shader::from_wesl(
        include_str!("../../assets/shaders/terrain_cdlod.wesl"),
        "embedded://timefly/terrain_cdlod.wesl",
    );
    let terrain = Shader::from_wesl(
        include_str!("../../assets/shaders/terrain.wesl"),
        "embedded://timefly/terrain.wesl",
    );
    let ground = Shader::from_wesl(
        include_str!("../../assets/shaders/ground.wesl"),
        "embedded://timefly/ground.wesl",
    );
    let prepass = Shader::from_wesl(
        include_str!("../../assets/shaders/terrain_prepass.wesl"),
        "embedded://timefly/terrain_prepass.wesl",
    );
    let _ = shaders.insert(PLANET_SHADER.id(), planet);
    let _ = shaders.insert(BED_SHADER.id(), bed);
    let _ = shaders.insert(SNOWLINE_SHADER.id(), snowline);
    let _ = shaders.insert(WAVES_SHADER.id(), waves);
    let _ = shaders.insert(STREAM_SHADER.id(), stream);
    let _ = shaders.insert(SURF_SHADER.id(), surf);
    let _ = shaders.insert(TERRAIN_CDLOD_SHADER.id(), cdlod);
    let _ = shaders.insert(TERRAIN_TABLE_SHADER.id(), table);
    let _ = shaders.insert(TERRAIN_SHADER.id(), terrain);
    let _ = shaders.insert(GROUND_SHADER.id(), ground);
    let _ = shaders.insert(TERRAIN_PREPASS_SHADER.id(), prepass);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::wesl_struct_fields;
    use bevy::math::DVec3;
    use bevy::render::render_resource::{FragmentState, VertexState};
    use core::mem::{align_of, offset_of, size_of};
    use timefly_core::region::{APRON_RES, APRON_SIZE_M, REGION_RES, REGION_SIZE_M};
    use timefly_core::terrain::select_patches;

    #[test]
    fn a_mesh_with_uvs_draws_as_ground_without_them() {
        let defs = || -> Vec<ShaderDefVal> {
            [
                "VERTEX_UVS",
                "VERTEX_UVS_A",
                "VERTEX_UVS_B",
                "VERTEX_NORMALS",
            ]
            .map(Into::into)
            .into()
        };
        let mut descriptor = RenderPipelineDescriptor {
            vertex: VertexState {
                shader_defs: defs(),
                ..default()
            },
            fragment: Some(FragmentState {
                shader_defs: defs(),
                ..default()
            }),
            ..default()
        };
        drop_uvs(&mut descriptor);
        let left: Vec<ShaderDefVal> = vec!["VERTEX_NORMALS".into()];
        assert_eq!(descriptor.vertex.shader_defs, left);
        assert_eq!(descriptor.fragment.unwrap().shader_defs, left);
    }

    #[test]
    fn look_carries_snow_shade() {
        let look = terrain_look(
            Vec3::ONE,
            1.0,
            0.0,
            0.0,
            &RegionFrame {
                center: RenderDir(DVec3::Z),
            },
            true,
        );
        assert_eq!(look.relief.z, 0.30);
        assert_eq!(look.relief.w, 0.78);
    }

    #[test]
    fn look_carries_the_dune_switch() {
        assert_eq!(TerrainLook::default().wind.w, 1.0);
        let frame = RegionFrame {
            center: RenderDir(DVec3::Z),
        };
        assert_eq!(
            terrain_look(Vec3::ONE, 1.0, 0.0, 0.0, &frame, false).wind.w,
            0.0
        );
        assert_eq!(
            terrain_look(Vec3::ONE, 1.0, 0.0, 0.0, &frame, true).wind.w,
            1.0
        );
    }

    #[test]
    fn band_constants() {
        assert_eq!(BAND_SCALE_M, 35.0);
        assert_eq!(BAND_WARP_M, 40.0);
        assert_eq!(BAND_MIN_SLOPE, 0.06);
        assert_eq!(BAND_FULL_SLOPE, 0.2);
        assert!(TERRAIN_WESL.contains("const BAND_FULL_SLOPE: f32 = 0.2;"));
        let look = TerrainLook::default();
        assert_eq!(look.patterns.y, 35.0);
        assert_eq!(look.patterns.z, 40.0);
        assert_eq!(look.patterns.w, 0.06);
    }

    #[test]
    fn dune_constants() {
        assert_eq!(DUNE_SPACING_M, 1000.0);
        assert_eq!(DUNE_SMALL_SPACING_M, 200.0);
        assert_eq!(DUNE_PERIOD_S, 3600.0);
        assert_eq!(DUNE_SMALL_PERIOD_S, 600.0);
        assert_eq!(SAND_SEA_SCALE_M, 40_000.0);
        crate::art::assert_divides_wrap(DUNE_PERIOD_S);
        crate::art::assert_divides_wrap(DUNE_SMALL_PERIOD_S);
        let look = TerrainLook::default();
        assert_eq!(look.dunes, Vec4::new(1000.0, 200.0, 3600.0, 600.0));
        assert_eq!(look.patterns.x, 40_000.0);
        // The WESL mirror declares the same fields in the same order.
        let names: Vec<String> = wesl_struct_fields(TERRAIN_CDLOD_WESL, "TerrainLook")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(
            names,
            [
                "shadow",
                "light",
                "relief",
                "frame_center",
                "frame_north",
                "frame_east",
                "wind",
                "dunes",
                "patterns",
                "sun",
                "plants",
                "dune_waves",
                "mouths",
                "sky_zenith",
                "sky_horizon"
            ]
        );
    }

    #[test]
    fn look_carries_the_region_sun() {
        let look = TerrainLook::default();
        assert_eq!(look.sun, REGION_SUN_DIRECTION.normalize().extend(0.0));
        // The sun entity's light shines from where its transform puts it: toward the origin from
        // REGION_SUN_DIRECTION, so its direction to the light is that direction.
        let t = Transform::from_translation(REGION_SUN_DIRECTION.normalize())
            .looking_at(Vec3::ZERO, Vec3::Y);
        assert!((-t.forward().as_vec3() - look.sun.truncate()).length() < 1e-6);
    }

    #[test]
    fn dune_tilt_bound_mirrors_the_wesl() {
        // The shader bounds the dunes' tilt with the look's sun, not with Bevy's light list
        // (whose order a second directional light on the terrain layer could change).
        assert!(TERRAIN_WESL.contains(
            "let shading = base_shading + bound_dune_tilt(base_shading, painted.dune_gradient);"
        ));
        assert!(TERRAIN_WESL.contains("let to_sun = look.sun.xyz;"));
        assert!(!TERRAIN_WESL.contains("directional_lights"));
        assert_eq!(
            crate::art::wesl_const_f32(TERRAIN_WESL, "DUNE_AWAY_LIMIT"),
            DUNE_AWAY_LIMIT
        );
        assert_eq!(DUNE_AWAY_LIMIT, 0.25);
        // The sand sea fades out on slopes, by the same constants.
        assert!(TERRAIN_WESL.contains(&format!(
            "const DUNE_SLOPE: vec2<f32> = vec2<f32>({:?}, {:?});",
            DUNE_SLOPE[0], DUNE_SLOPE[1]
        )));
        // A zero dune tilt stays exactly zero, whatever the terrain does.
        let sun = REGION_SUN_DIRECTION.normalize();
        for base in [Vec2::ZERO, Vec2::new(3.0, -2.0), Vec2::new(-5.0, 4.0)] {
            assert_eq!(bound_dune_tilt(base, Vec2::ZERO, sun), Vec2::ZERO);
        }
    }

    /// N·L before normalisation for a shading tilt (`normal = (tilt.x, 1, tilt.y)`).
    fn unnormalised_n_dot_l(tilt: Vec2, to_sun: Vec3) -> f32 {
        to_sun.y + tilt.dot(Vec2::new(to_sun.x, to_sun.z))
    }

    proptest::proptest! {
        /// For any terrain tilt, dune tilt and a sun at the region sun's elevation (any bearing),
        /// the bounded tilt never turns a face further than `DUNE_AWAY_LIMIT` toward the
        /// terminator unless the terrain alone already does, leaves the component toward the sun
        /// and the component across the sun's bearing unchanged, and a zero dune tilt stays zero.
        #[test]
        fn bound_dune_tilt_keeps_faces_lit(
            bx in -4.0_f32..4.0,
            bz in -4.0_f32..4.0,
            dx in -1.5_f32..1.5,
            dz in -1.5_f32..1.5,
            bearing in 0.0_f32..core::f32::consts::TAU,
        ) {
            let elevation = REGION_SUN_DIRECTION.normalize().y;
            let flat = (1.0 - elevation * elevation).sqrt();
            let sun = Vec3::new(flat * bearing.cos(), elevation, flat * bearing.sin());
            let (base, dune) = (Vec2::new(bx, bz), Vec2::new(dx, dz));
            let bounded = bound_dune_tilt(base, dune, sun);
            let across = Vec2::new(sun.x, sun.z);
            let tol = 1e-4 * (1.0 + base.length() + dune.length());

            let lit = unnormalised_n_dot_l(base + bounded, sun);
            let floor = unnormalised_n_dot_l(base, sun).min((1.0 - DUNE_AWAY_LIMIT) * sun.y);
            proptest::prop_assert!(lit >= floor - tol, "N.L {lit} under {floor}");
            // Only the component along the sun's bearing ever changes.
            let side = across.perp();
            proptest::prop_assert!((bounded.dot(side) - dune.dot(side)).abs() <= tol);
            // A dune tilt toward the sun (the windward face) is kept as it is.
            if dune.dot(across) >= 0.0 {
                proptest::prop_assert_eq!(bounded, dune);
            }
            // The bound never adds tilt toward the sun beyond what the dunes had, and never
            // pushes past the dunes' own tilt away from it.
            proptest::prop_assert!(bounded.dot(across) >= dune.dot(across) - tol);
            proptest::prop_assert!(bounded.dot(across) <= dune.dot(across).max(0.0) + tol);
            proptest::prop_assert_eq!(bound_dune_tilt(base, Vec2::ZERO, sun), Vec2::ZERO);
        }
    }

    const CDLOD_WESL: &str = include_str!("../../assets/shaders/terrain_cdlod.wesl");
    const TERRAIN_WESL: &str = include_str!("../../assets/shaders/terrain.wesl");
    const TERRAIN_CDLOD_WESL: &str = include_str!("../../assets/shaders/terrain_cdlod.wesl");

    /// The detail relief's and the close-range colour's constants in the shaders are the core's
    /// (M4 Task 5): `terrain_cdlod.wesl` mirrors `detail_relief_m`, `terrain.wesl` mirrors
    /// `close_range_tint`.
    #[test]
    fn detail_constants_mirror_the_core() {
        use timefly_core::terrain::detail::*;
        let list = |v: &[String]| v.join(", ");
        let f32s = |v: &[f32]| list(&v.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>());
        let u32s = |v: &[u32]| list(&v.iter().map(|x| format!("{x}u")).collect::<Vec<_>>());
        for line in [
            format!("const DETAIL_SEED: u32 = {DETAIL_SEED:#x}u;"),
            format!(
                "const DETAIL_SHIFTS = array<u32, 4>({});",
                u32s(&DETAIL_OCTAVE_SHIFTS)
            ),
            format!(
                "const DETAIL_SOFT_M = array<f32, 4>({});",
                f32s(&DETAIL_SOFT_M)
            ),
            format!(
                "const DETAIL_ROUGH_M = array<f32, 4>({});",
                f32s(&DETAIL_ROUGH_M)
            ),
            format!(
                "const DETAIL_FADE_EDGE = vec2<f32>({});",
                f32s(&DETAIL_FADE_EDGE)
            ),
        ] {
            assert!(
                CDLOD_WESL.contains(&line),
                "terrain_cdlod.wesl lacks `{line}`"
            );
        }
        for line in [
            format!(
                "const CLOSE_RANGE_SHIFTS = vec2<u32>({});",
                u32s(&CLOSE_RANGE_SHIFTS)
            ),
            format!(
                "const CLOSE_RANGE_SEEDS = vec2<u32>({:#x}u, {:#x}u);",
                CLOSE_RANGE_SEEDS[0], CLOSE_RANGE_SEEDS[1]
            ),
            format!(
                "const CLOSE_RANGE_FOOTPRINT_M = vec2<f32>({});",
                f32s(&CLOSE_RANGE_FOOTPRINT_M)
            ),
            format!("const CLOSE_LITTER = vec3<f32>({});", f32s(&CLOSE_LITTER)),
            format!(
                "const CANOPY_FLOOR_FOREST = vec2<f32>({});",
                f32s(&CANOPY_FLOOR_FOREST)
            ),
        ] {
            assert!(TERRAIN_WESL.contains(&line), "terrain.wesl lacks `{line}`");
        }
        for (name, value) in [
            ("CLOSE_GRAIN", CLOSE_GRAIN),
            ("CLOSE_SPECKLE", CLOSE_SPECKLE),
            ("CLOSE_BRUSH", CLOSE_BRUSH),
            ("CANOPY_FLOOR_SHADE", CANOPY_FLOOR_SHADE),
        ] {
            assert_eq!(
                crate::art::wesl_const_f32(TERRAIN_WESL, name),
                value,
                "{name}"
            );
        }
    }

    /// `name: type` fields of a struct declared in `terrain_cdlod.wesl`, in order.
    /// The block a `{` at `open` opens, up to its matching `}` (exclusive), as byte offsets.
    fn block_after(text: &str, open: usize) -> (usize, usize) {
        let mut depth = 0usize;
        for (i, c) in text[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return (open, open + i);
                    }
                }
                _ => {}
            }
        }
        panic!("unbalanced braces after byte {open}");
    }

    #[test]
    fn sloping_sand_seas_get_stony_plain_detail() {
        // At raw_sea = 1 and slope > 0.07, the effective weight is zero.
        // Both texture branches and the final blend must use that same weight.
        let (_, desert) = TERRAIN_WESL.split_once("fn desert_at(").unwrap();
        let (body, paint) = desert.split_once("return d;").unwrap();
        let (_, adjusted) = body
            .split_once("d.sea = raw_sea * (1.0 - smoothstep(DUNE_SLOPE.x, DUNE_SLOPE.y, slope));")
            .unwrap();
        assert!(adjusted.contains("if d.sea > 0.0 && main_w > 0.0"));
        let stony_gate = adjusted.find("if d.sea < 1.0 {").unwrap();
        let (open, close) = block_after(adjusted, stony_gate + "if d.sea < 1.0 ".len());
        let stony = &adjusted[open..close];
        assert!(stony.contains("d.gravel = smoothstep"));
        assert!(stony.contains("d.mottle = plain.z + plain.w;"));
        assert!(paint.contains("let sea = desert.sea;"));
        assert!(paint.contains("let plain = desert_ground * (1.0 - sea);"));
    }

    #[test]
    fn desert_skips_the_dunes_when_off() {
        // `--no-dunes` (wind.w = 0) must skip every piece of dune work, with one test of a
        // uniform the whole frame shares, while the sand-sea mask and the stony plain still run.
        let start = TERRAIN_WESL.find("fn desert_at(").unwrap();
        let (_, end) = block_after(
            TERRAIN_WESL,
            start + TERRAIN_WESL[start..].find('{').unwrap(),
        );
        let body = &TERRAIN_WESL[start..end];
        let gate = body
            .find("if look.wind.w > 0.5 {")
            .expect("desert_at gates the dunes on look.wind.w");
        let (open, close) = block_after(body, gate + body[gate..].find('{').unwrap());
        let inside = &body[open..close];
        for work in [
            "let sharp_w",
            "let main_w",
            "let small_w",
            "dune_warp(p ",
            "dune_profile(u)",
            "let sinc",
        ] {
            assert!(inside.contains(work), "{work:?} runs outside the dune gate");
            assert_eq!(
                body.matches(work).count(),
                inside.matches(work).count(),
                "{work:?}"
            );
        }
        assert!(
            body[..gate].contains("let mask"),
            "the sand-sea mask must run with dunes off"
        );
        assert!(
            body[close..].contains("if d.sea < 1.0 {"),
            "the stony plain must run with dunes off"
        );
    }

    fn wesl_fields(name: &str) -> Vec<(String, String)> {
        wesl_struct_fields(CDLOD_WESL, name)
    }

    fn field(res: u32, size_m: f64) -> Field {
        let n = (res * res) as usize;
        Field::dry(
            res,
            size_m,
            (0..n).map(|i| i as f32 * 0.5 - 100.0).collect(),
            (0..n).map(|i| [i as u8, 1, 2, 3]).collect(),
        )
    }

    fn grid(inner_res: u32, apron_res: u32) -> RegionGrid {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::grid::RegionSpec;
        let center = geo_to_render(latlon_to_geo(46.5, 10.0));
        RegionGrid {
            spec: RegionSpec {
                inner_res,
                apron_res,
                ..RegionSpec::new(center, YearsBp(0.0), 1)
            },
            inner: field(inner_res, REGION_SIZE_M),
            apron: field(apron_res, APRON_SIZE_M),
            boulders: Vec::new(),
        }
    }

    #[test]
    fn patch_instances_pack_like_the_shader() {
        // The Rust layout: 16-byte vectors, header then a 32-byte stride.
        assert_eq!(size_of::<PatchInstance>(), PATCH_INSTANCE_BYTES);
        assert_eq!(offset_of!(PatchInstance, cells), 0);
        assert_eq!(offset_of!(PatchInstance, morph), 16);
        assert_eq!(size_of::<TerrainParams>(), TERRAIN_PARAMS_BYTES);
        assert!(align_of::<TerrainParams>() <= 16 && TERRAIN_PARAMS_BYTES.is_multiple_of(16));
        let header = [
            (offset_of!(TerrainParams, camera), "camera"),
            (offset_of!(TerrainParams, lattice), "lattice"),
            (offset_of!(TerrainParams, inner), "inner"),
            (offset_of!(TerrainParams, apron), "apron"),
            (offset_of!(TerrainParams, origin), "origin"),
            (offset_of!(TerrainParams, shading), "shading"),
            (offset_of!(TerrainParams, bed_shallow), "bed_shallow"),
            (offset_of!(TerrainParams, bed_deep), "bed_deep"),
            (offset_of!(TerrainParams, bed_depths), "bed_depths"),
        ];
        // The shader declares the same fields, in the same order, as 16-byte vectors.
        let wesl = wesl_fields("TerrainParams");
        assert_eq!(wesl.len(), header.len());
        for (i, ((offset, name), (wname, wtype))) in header.iter().zip(&wesl).enumerate() {
            assert_eq!((*offset, *name), (16 * i, wname.as_str()));
            assert_eq!(wtype, "vec4<f32>", "{wname}");
        }
        assert_eq!(
            wesl_fields("PatchInstance"),
            [
                ("cells".to_string(), "vec4<u32>".to_string()),
                ("morph".to_string(), "vec4<f32>".to_string()),
            ]
        );
        assert_eq!(
            wesl_fields("TerrainBuffer"),
            [
                ("params".to_string(), "TerrainParams".to_string()),
                ("patches".to_string(), "array<PatchInstance>".to_string()),
            ]
        );

        // The values: cells, LOD and 2^LOD; the morph range and size.
        let settings = LodSettings::region();
        // Two metres above the ground, so LOD 0 is among them.
        let camera = DVec3::new(-73_210.0, 1_500.0, 41_007.0);
        let patches = select_patches(camera, 1_498.0, &settings);
        let instances = patch_instances(&patches, &settings);
        assert_eq!(instances.len(), patches.len());
        for (p, inst) in patches.iter().zip(&instances) {
            let [x, z] = p.origin_cells(&settings);
            assert_eq!(inst.cells, [x, z, p.lod, 1 << p.lod]);
            assert_eq!(
                inst.morph,
                [p.morph_range_m[0], p.morph_range_m[1], p.size_m as f32, 0.0]
            );
        }
        assert!(instances.iter().any(|i| i.cells[2] == 0));
        assert!(instances.iter().any(|i| i.cells[2] >= 5));

        // The bytes: header, the instances in slot order, zeroed spare slots, fixed size.
        let params = TerrainParams::new(&grid(9, 5), &settings).with_camera(Vec3::ONE);
        let capacity = instances.len() + 3;
        let bytes = terrain_buffer_bytes(&params, &instances, capacity);
        assert_eq!(
            bytes.len(),
            TERRAIN_PARAMS_BYTES + capacity * PATCH_INSTANCE_BYTES
        );
        assert_eq!(&bytes[..TERRAIN_PARAMS_BYTES], bytemuck::bytes_of(&params));
        let slots = &bytes[TERRAIN_PARAMS_BYTES..];
        for (i, inst) in instances.iter().enumerate() {
            let at = i * PATCH_INSTANCE_BYTES;
            assert_eq!(
                &slots[at..at + PATCH_INSTANCE_BYTES],
                bytemuck::bytes_of(inst)
            );
            let u = |o: usize| u32::from_le_bytes(slots[at + o..at + o + 4].try_into().unwrap());
            assert_eq!([u(0), u(4), u(8), u(12)], inst.cells);
            assert_eq!(f32::from_bits(u(16)), inst.morph[0]);
        }
        assert!(
            slots[instances.len() * PATCH_INSTANCE_BYTES..]
                .iter()
                .all(|&b| b == 0)
        );
        // More instances than slots: the extra ones are dropped, the size stays.
        let short = terrain_buffer_bytes(&params, &instances, 2);
        assert_eq!(short.len(), TERRAIN_PARAMS_BYTES + 2 * PATCH_INSTANCE_BYTES);
    }

    #[test]
    fn params_describe_the_grid() {
        let settings = LodSettings::region();
        let grid = grid(REGION_RES, APRON_RES);
        let p = TerrainParams::new(&grid, &settings);
        assert_eq!(p.camera, [0.0; 4]);
        // A 0.286102294921875 m quad (M4 Task 2's twenty levels of 16 quads).
        assert_eq!(
            p.lattice,
            [9_375.0 / 32_768.0, -1_200_000.0, 6_371_000.0, 16.0]
        );
        assert_eq!(p.inner, [300_000.0, 292.96875, 1025.0, 131_250.0]);
        assert_eq!(p.apron, [2_400_000.0, 4_687.5, 513.0, 150_000.0]);
        // The render origin starts at the centre: 2^22 cells from the root's corner.
        let centre = 4_194_304;
        assert_eq!(p.origin_cells(), [centre, centre]);
        assert_eq!(p.origin[2..], [0.0, 0.0]);
        // The ground under the camera and the origin's cells are set independently.
        let step = 16_384;
        let shifted = p
            .with_ground(4_321.5)
            .with_origin([centre - 13 * step, centre + 32 * step]);
        assert_eq!(shifted.origin_cells(), [centre - 212_992, centre + 524_288]);
        assert_eq!(shifted.origin[2..], [4_321.5, 0.0]);
        assert_eq!(
            shifted.with_ground(-12.0).origin_cells(),
            shifted.origin_cells()
        );
        let shifted = p.with_origin([centre - 13 * step, centre + 32 * step]);
        assert_eq!(
            (shifted.camera, shifted.inner, shifted.shading),
            (p.camera, p.inner, p.shading)
        );
        assert_eq!(p.shading, [0.0, 0.0, 1.0, 0.0]);
        let moved = p
            .with_camera(Vec3::new(1.0, 2.0, -3.0))
            .with_wireframe(true);
        assert_eq!(moved.camera, [1.0, 2.0, -3.0, 0.0]);
        assert_eq!(moved.shading, [1.0, 0.0, 1.0, 0.0]);
        assert_eq!(moved.with_wireframe(false).shading, [0.0, 0.0, 1.0, 0.0]);
        // The fog's start and scale ride alongside the wireframe switch.
        let high = super::super::view::view_ranges(300_000.0);
        let fogged = moved.with_fog(&high);
        assert_eq!(
            fogged.shading,
            [
                1.0,
                high.fog_start_m,
                high.fog_scale(),
                high.first_cascade_m()
            ]
        );
        assert_eq!(
            fogged.with_wireframe(false).shading[1..3],
            fogged.shading[1..3]
        );
        let low = super::super::view::view_ranges(0.0);
        assert_eq!(
            moved.with_fog(&low).shading,
            [1.0, 0.0, 1.0, low.first_cascade_m()]
        );
        assert_eq!(low.first_cascade_m(), 2_500.0);
        assert_eq!(moved.inner, p.inner);
    }

    /// The sRGB transfer function, written out independently of Bevy's.
    fn srgb_byte(linear: f32) -> f32 {
        let s = if linear <= 0.003_130_8 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        s * 255.0
    }

    #[test]
    fn palette_alphas_carry_sand_and_exposure() {
        let texels = palette_texels();
        let alpha = |era, biome, kind| texels[palette_texel_index(era, biome, kind)][3];
        use PaletteKind::*;
        let (m, d) = (VegetationEra::Modern, BiomeClass::HotDesert);
        assert_eq!((alpha(m, d, Ground), alpha(m, d, Rock)), (255, 255));
        let b = BiomeClass::Boreal;
        assert_eq!((alpha(m, b, Ground), alpha(m, b, Rock)), (0, 0));
        let t = BiomeClass::TemperateBroadleaf;
        assert_eq!(alpha(VegetationEra::Barren, t, Rock), 255);
        assert_eq!(alpha(m, d, Canopy), (canopy_cover(d) * 255.0).round() as u8);
        assert_eq!(alpha(m, b, Canopy), (canopy_cover(b) * 255.0).round() as u8);
    }

    #[test]
    fn palette_texture_matches_core() {
        for (i, b) in ALL_BIOMES.iter().enumerate() {
            assert_eq!(*b as usize, i);
        }
        for (i, e) in ALL_ERAS.iter().enumerate() {
            assert_eq!(*e as usize, i);
        }
        let texels = palette_texels();
        assert_eq!(texels.len(), (PALETTE_SIZE.x * PALETTE_SIZE.y) as usize);
        for era in ALL_ERAS {
            for biome in ALL_BIOMES {
                let p = palette(era, biome);
                for (kind, want) in [
                    (PaletteKind::Ground, p.ground),
                    (PaletteKind::Canopy, p.canopy),
                    (PaletteKind::Rock, p.rock),
                ] {
                    let t = texels[palette_texel_index(era, biome, kind)];
                    for c in 0..3 {
                        let exact = srgb_byte(want[c]);
                        assert!(
                            (f32::from(t[c]) - exact).abs() <= 0.5 + 1e-3,
                            "{era:?} {biome:?} {kind:?} channel {c}: {} vs {exact}",
                            t[c]
                        );
                    }
                    let alpha = match kind {
                        PaletteKind::Ground => (sand_sea_weight(biome) * 255.0).round() as u8,
                        PaletteKind::Canopy => (canopy_cover(biome) * 255.0).round() as u8,
                        PaletteKind::Rock => (rock_exposure(era, biome) * 255.0).round() as u8,
                    };
                    assert_eq!(t[3], alpha, "{era:?} {biome:?} {kind:?}");
                }
            }
        }
        // The layout: texel (biome × 3 + kind, era).
        assert_eq!(
            palette_texel_index(
                VegetationEra::FirstForests,
                BiomeClass::Boreal,
                PaletteKind::Rock
            ),
            2 * 36 + 8 * 3 + 2
        );
        for biome in ALL_BIOMES {
            assert!((0.0..=1.0).contains(&canopy_cover(biome)), "{biome:?}");
        }
        assert!(canopy_cover(BiomeClass::HotDesert) < canopy_cover(BiomeClass::TropicalRainforest));
        assert_eq!(canopy_cover(BiomeClass::IceCap), 0.0);
        let image = palette_image();
        assert_eq!(
            image.texture_descriptor.format,
            TextureFormat::Rgba8UnormSrgb
        );
        assert_eq!(image.size(), PALETTE_SIZE);
    }

    #[test]
    fn climate_paint_blends_the_boundary_and_keeps_local_surface_flags() {
        let mut f = field(11, 10_000.0); // 1 km texels, a three-texel radius.
        for (i, pixel) in f.surface_mut().iter_mut().enumerate() {
            *pixel = [if i % 11 < 5 { 5 } else { 6 }, 4, i as u8, 128 + i as u8];
        }
        let paint = climate_paint(&f);
        let fraction_green = |p: [u8; 4]| {
            let minor = f32::from(p[1] >> 3) / 62.0;
            if p[0] & 15 == 6 { 1.0 - minor } else { minor }
        };
        let row = &paint[55..66];
        for (x, &pixel) in row.iter().enumerate() {
            let window = x.saturating_sub(3)..=(x + 3).min(10);
            let expected =
                window.clone().filter(|&col| col >= 5).count() as f32 / window.count() as f32;
            assert!((fraction_green(pixel) - expected).abs() < 0.01, "{x}");
            assert_eq!(pixel[1] & 7, 4);
            assert_eq!(pixel[2..], f.surface()[55 + x][2..]);
        }
        // A single cell of a different climate beside a valley cannot paint a second river.
        for (i, pixel) in f.surface_mut().iter_mut().enumerate() {
            pixel[0] = if i % 11 == 5 { 6 } else { 5 };
        }
        assert!((fraction_green(climate_paint(&f)[60]) - 1.0 / 7.0).abs() < 0.01);
    }

    #[test]
    fn images_keep_the_field_layout() {
        let mut f = field(5, 1_000.0);
        for pixel in f.surface_mut() {
            pixel[0] = 6;
        }
        let h = height_image(&f);
        assert_eq!(h.texture_descriptor.format, TextureFormat::R32Float);
        assert_eq!(h.size(), UVec2::new(5, 5));
        // 5 texels: mips 1 (2 × 2) and 2 (1 × 1) after the heights, all river floors (none).
        assert_eq!(h.texture_descriptor.mip_level_count, 3);
        assert_eq!(h.data.as_ref().unwrap().len(), (25 + 4 + 1) * 4);
        let data = h.data.as_ref().unwrap();
        // Texel (col 3, row 2) is elevation index 2 × 5 + 3.
        let at = (2 * 5 + 3) * 4;
        let texel = f32::from_le_bytes(data[at..at + 4].try_into().unwrap());
        assert_eq!(texel, f.elevation_m()[13]);
        let s = surface_image(&f);
        assert_eq!(s.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        assert_eq!(&s.data.as_ref().unwrap()[13 * 4..14 * 4], &f.surface()[13]);
        for (i, e) in f.ecology_mut().iter_mut().enumerate() {
            *e = [i as u8, 2, 3 * i as u8, 255 - i as u8];
        }
        let e = ecology_image(&f);
        assert_eq!(e.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        assert_eq!(e.size(), UVec2::new(5, 5));
        assert_eq!(&e.data.as_ref().unwrap()[13 * 4..14 * 4], &f.ecology()[13]);
        assert_eq!(e.asset_usage, RenderAssetUsages::RENDER_WORLD);
        assert_eq!(h.asset_usage, RenderAssetUsages::RENDER_WORLD);
    }
}

#[cfg(test)]
#[test]
fn pads_come_last_in_each_sub_bin() {
    use timefly_core::region::ground_feature::{GroundFeature, GroundShape};
    // A pad listed before a crater at the same spot: the sub-bin keeps the crater first and
    // marks where the pads begin, so the lit ground walks the crater alone.
    let pad = GroundFeature::pad([100., 100.], [40., 40.], 0., 30., 20.);
    let crater = GroundFeature {
        centre: [120., 90.],
        half_span_m: 32.,
        elevation_m: 60.,
        shape: GroundShape::Cone {
            depth_m: 20.,
            slope: 0.1,
            extent_m: 0.,
        },
    };
    let rows = volcanic_rows(&[pad, crater]);
    let (col, row) = (volcanic_bin(110.), volcanic_bin(95.));
    let table = rows[1 + row * 64 + col][2] as usize;
    let sub = rows[table + volcanic_sub_bin(95., row) * 16 + volcanic_sub_bin(110., col)];
    let (start, end, pads) = (sub[0] as usize, sub[1] as usize, sub[2] as usize);
    assert_eq!((end - start, pads - start), (4, 2));
    assert_eq!(rows[start], ground_rows(&crater)[0]);
    assert_eq!(rows[pads], ground_rows(&pad)[0]);
}
