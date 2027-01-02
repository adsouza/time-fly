//! The region's water (M2 design §6.5, spec §7.5; rivers and lakes design §4.4): the sea, the
//! lakes and the rivers, drawn from the fields' water textures (`water_image`), curved like the
//! terrain, out to the apron's edge.
//!
//! [`WaterMaterial`] extends `StandardMaterial`, so the water takes the region sun's light, the
//! terrain's shadows, the fog and the tonemapping exactly as the land does. Its extension binds
//! the terrain's own patch buffer (for the camera and the field layout) and the two water
//! textures, and `water.wesl` (importing `package::terrain_cdlod`, whose `blended_water` is the
//! WESL copy of `timefly_core::terrain::blended_water`):
//! - **Vertex:** the terrain's own patches: one [`WaterPatch`] per slot of the terrain's patch
//!   pool draws that slot with the terrain's grid mesh, and the vertex stage places each vertex
//!   as the terrain's (`cdlod_morph`), so the water's vertices are anchored to the world and
//!   morph with the terrain's. (Until 2026-12-01 a polar mesh centred on the camera slid its
//!   vertices over the water fields as the fly moved, so rivers read at points on the surface
//!   between them moved with the camera: the owner's bouncing rivers.) Each vertex sits at the
//!   drawn surface (the water level, or the ground where that is higher: `blended_surface_m`),
//!   dropped by `d² / 2R` like the terrain, then pulled toward the camera along the view ray by
//!   [`WATER_DEPTH_PULL`] of the distance (plus [`WATER_PULL_M`], or [`WATER_NEAR_PULL`] of the
//!   distance where that is less: [`water_pull_m`]). That changes only depth,
//!   never the pixel, so the water wins depth ties against the terrain at its shore instead of
//!   z-fighting with it.
//! - **Fragment:** the water's thickness over the ground is `blended_water`'s at the fragment's
//!   surface point. Fragments over dry ground (thickness ≤ 0), and outside a river's true width
//!   (ribbon < 0), are discarded, so the shoreline is the fields' own zero contour, per pixel.
//!   Then the depth tint ([`water_tint`] on standing water, [`river_tint`] on rivers), foam
//!   where standing water is under 4 m thick (within [`FOAM_WIDTH_M`] of the edge on gentle
//!   coasts, [`foam_band_depth_m`]) broken up by `noise.wesl`, a thin line riding the swash's
//!   edge ([`swash_line_depth_m`]), Bevy PBR lighting, and a Schlick
//!   Fresnel blend (f0 = 0.02) toward the sky's colour along the reflected ray. Near the fly
//!   the line gives way to `surf.wesl`'s froth: tongues of bubbles with torn foam behind them.
//!
//! Rivers (Task 8): their ripples and foam scroll downstream along the flow, the flow-map
//! technique with two phases half a period apart ([`flow_phase_weights`], [`FLOW_PERIOD_S`]),
//! so the water moves without pulsing; in rapids (`rapid_from_speed` of the flow's speed) the
//! scroll is faster, the ripples rougher ([`RAPID_NORMAL_GAIN`]) and the water broken and white
//! ([`WHITE_WATER`]). Task 11c fix round 4: the standing waves' crests are warped and broken
//! into still patches ([`crest_warp`], [`crest_patch`]), so the rapid's own foam is short,
//! irregular crests over dark water; most of its white is the rocks' foam collars
//! (`crate::boulders`).
//!
//! Running water up close ([`stream`], `stream.wesl`): near the camera a brisk stream's surface
//! moves with a chop the flow carries, breaks white on its crests and banks, and throws drops.
//!
//! Waves (art pass §5.4, `waves.wesl`):
//! - **Swell:** three directional components around the region's wind ([`water_waves`]). Below
//!   [`SWELL_FADE_AGL_M`] the vertex stage displaces the surface by them, each kept only where
//!   the patch's quad leaves [`SWELL_MIN_VERTICES`] per wavelength ([`swell_spacing_weight`],
//!   [`water_vertex_spacing_m`]) and faded by
//!   the floor's depth ([`SWELL_FADE_DEPTH_M`]). The fragment stage tilts the normal by the same
//!   waves at every height, plus three long normal-only bands ([`BAND_WAVELENGTHS_M`]), so moving
//!   light shows on the sea from high up.
//! - **Swash:** in the shallows the land test becomes `depth + level ≤ 0`, where the level rises
//!   and falls by [`swash_amplitude_m`] over [`SWASH_PERIOD_S`] (zero on average, so the resting
//!   shoreline is unchanged), limited by [`swash_reach_factor`], with a foam line riding the
//!   edge. The vertex stage raises the surface by the same level, so the water laid over the
//!   beach is drawn at its own height: the ground and the plants in front of it hide it by the
//!   depth test. (It used to stay at rest with its depth pulled toward the camera by the
//!   amplitude over the view ray's slope, tens of metres along a level ray, so it was drawn over
//!   the trunks and grass in front of it: bug shots of a Lake Erie shore, 2026-12-03.)
//!   Plants keep out of the strip it washes over
//!   ([`timefly_core::terrain::swash::swash_crest_m`]).
//!
//! The camera never goes below the water (the fly's clearance over the highest swell,
//! `application::flight::flight_surface_m`), so there is no underwater view.
//! The water is opaque, the depth tint standing for the floor beneath it,
//! but for the shallows: where it is under [`SHOAL_DEPTH_M`] deep the opaque material leaves it out
//! and a second one ([`shoal_material`], the same shader, blended) draws it over the bed, thicker
//! the deeper it is ([`shoal_opacity`]; owner's request, 2026-12-24). On a region swap's first frame the scene holds no water: the water's entity (with
//! its patches) and material are dropped (so the render world frees the old water's bind group
//! with its textures) and rebuilt the frame after, over the new water textures.

pub mod stream;

use std::sync::Arc;

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, RenderLayers, VisibilitySystems};
use bevy::math::DVec2;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use timefly_core::region::grid::RegionGrid;
use timefly_core::region::wind::wind_axis;
pub use timefly_core::terrain::swash::{
    SWASH_DEPTH_M, SWASH_MAX_AMPLITUDE_M, SWASH_PROBE_M, SWASH_REACH_M, swash_amplitude_m,
    swash_reach_factor,
};
pub use timefly_core::terrain::swell::{SWELL_AMPLITUDE_M, SWELL_COMPONENTS, SWELL_FADE_DEPTH_M};
pub use timefly_materials::water::{WATER_SHADER, WaterExtension, WaterLook, WaterMaterial};

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::gpu_table::table;
use crate::scene::{TERRAIN_LAYER, WATER_F0};
use crate::scene::{region_look, sky_tint};
use crate::terrain::{TerrainPatch, TerrainPatchSystems, TerrainScene, TerrainSceneSystems};

/// The sea's fraction of the view distance by which it is pulled toward the camera (depth only).
pub const WATER_DEPTH_PULL: f32 = 6.0e-4;
/// The constant part of the pull (m), reached [`WATER_PULL_M`]` / `[`WATER_NEAR_PULL`] (50 m)
/// from the eye.
pub const WATER_PULL_M: f32 = 1.0;
/// Nearer than that, the constant part is this share of the view distance: the water wins ties
/// against the terrain by a few centimetres there (the finest patches follow the fields that
/// closely), not by a metre, so a grass blade or a shrub a hand's breadth in front of a river
/// is drawn over it, not under it (the owner's bug shot of 2026-12-03: a river's head drawn over
/// the shrubs in its path from 1.6 m away). A `water.wesl` and `scatter.wesl` constant.
pub const WATER_NEAR_PULL: f32 = 0.02;

/// Water shallower than this (m) shows its bed, all but clear at the shore and solid here
/// ([`shoal_opacity`]). A `water.wesl` constant, as the next four are.
pub const SHOAL_DEPTH_M: f32 = 0.5;
/// The share of the bed that the thinnest water hides.
pub const SHOAL_CLEAREST: f32 = 0.1;
/// How much of what still shows the muddiest water hides...
pub const SHOAL_SILT: f32 = 0.7;
/// ...from this depth (m) on.
pub const SHOAL_SILT_DEPTH_M: f32 = 0.15;
/// The see-through water's share of the solid water's depth pull ([`water_pull_m`]): less, so that
/// the solid water hides it before it shades.
pub const SHOAL_PULL: f32 = 0.6;
/// The see-through water is sorted before everything else that is blended: the clouds, the smoke
/// and the wakes lie over it.
const SHOAL_ORDER: f32 = -1.0e6;

/// The share of the bed hidden by `depth_m` of water, of which `silt` (0 to 1) is muddy.
/// `shoal_opacity` in `water.wesl`.
pub fn shoal_opacity(depth_m: f32, silt: f32) -> f32 {
    let smooth = |to: f32| {
        let t = (depth_m / to).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let clean = SHOAL_CLEAREST + (1.0 - SHOAL_CLEAREST) * smooth(SHOAL_DEPTH_M);
    clean + (1.0 - clean) * SHOAL_SILT * silt * smooth(SHOAL_SILT_DEPTH_M)
}

/// How far (m) the water's depth is pulled toward the camera, `distance` metres away along the
/// view ray, with the `wet` weight: `water.wesl`'s vertex stage,
/// `min((min(WATER_PULL_M, WATER_NEAR_PULL d) + WATER_DEPTH_PULL d) wet, d / 2)`. The swash
/// adds none: the vertex stage raises the surface to its level instead.
pub fn water_pull_m(distance: f32, wet: f32) -> f32 {
    let constant = WATER_PULL_M.min(WATER_NEAR_PULL * distance);
    ((constant + WATER_DEPTH_PULL * distance) * wet).min(0.5 * distance)
}
/// Foam lives where the sea floor is less than this deep (m), on coasts steep enough
/// ([`foam_band_depth_m`]); on gentler ones the band is kept within [`FOAM_WIDTH_M`].
pub const FOAM_DEPTH_M: f32 = 4.0;
/// The widest the shore's foam band gets on the ground (m): on a gentle shelf the
/// [`FOAM_DEPTH_M`] band would be kilometres wide, a white field that hides the swash's line.
/// At 60 m the band, broken up by its noise, still lay along a gentle beach as a broad field of
/// white blotches (the owner's shot of Bahia at 3,115 years ago, 2026-12-08); the owner asked for
/// a thin line at the water's edge.
pub const FOAM_WIDTH_M: f32 = 6.0;
/// The thinnest water (m) the foam band ever ends at, so a flat floor still has one.
pub const FOAM_MIN_DEPTH_M: f32 = 0.02;
/// The swash's foam line is this wide on the ground (m) up close: the water within it of the
/// moving edge.
pub const SWASH_LINE_WIDTH_M: f32 = 2.0;
/// ... and at least this many pixels wide farther off, so it stays a line rather than fading.
pub const SWASH_LINE_PIXELS: f32 = 2.0;
/// The thinnest water (m) the line ever ends at, so a flat floor still has one.
pub const SWASH_LINE_MIN_DEPTH_M: f32 = 0.005;
/// How rough calm water is to the light; `ground.wesl` has it too, for a painted canal.
pub const WATER_ROUGHNESS: f32 = 0.12;
/// Where the water's thickness is below `−DRY_SINK_M` (dry ground), the mesh sits this far (m)
/// under the ground and isn't pulled toward the camera, so the terrain hides it there and its
/// fragments are rejected before they shade. Elsewhere it sits at the water's level, or at
/// `ground − DRY_SINK_M` where that is higher, so near water it never dips under the level.
/// A `water.wesl` constant.
pub const DRY_SINK_M: f32 = 4.0;
/// The flow map's period (s): each of the two phases scrolls the ripples downstream for this
/// long, then restarts while the other shows. Divides [`crate::art::TIME_WRAP_S`].
pub const FLOW_PERIOD_S: f32 = 2.0;
/// The scale (m) of the ripples the flow carries.
pub const FLOW_NORMAL_SCALE_M: f32 = 6.0;
/// White water's foam strength in a full rapid.
pub const RAPID_FOAM: f32 = 1.0;
/// The scroll speeds up by `1 + RAPID_SCROLL × rapid`.
pub const RAPID_SCROLL: f32 = 1.0;
/// The ripples' slope grows by `1 + RAPID_NORMAL_GAIN × rapid`. A `water.wesl` constant.
pub const RAPID_NORMAL_GAIN: f32 = 3.0;
/// A fast mountain river's colour (sRGB): clear green-teal.
pub const RIVER_CLEAR: Color = Color::srgb(0.10, 0.32, 0.33);
/// A slow lowland river's colour (sRGB): silty brown.
pub const RIVER_SILTY: Color = Color::srgb(0.44, 0.41, 0.30);
/// Flow speeds (m/s): fully silty at or below the first, clear from the second.
pub const SILT_SPEED_MPS: [f32; 2] = [1.0, 3.0];
/// White water's colour (sRGB). A `water.wesl` constant (linear).
pub const WHITE_WATER: Color = Color::srgb(0.92, 0.94, 0.93);
/// Gravity (m/s²) for the standing waves' wavelength `2π v² / g` (Task 11c). A `water.wesl`
/// constant.
pub const GRAVITY_MPS2: f32 = 9.81;
/// The rapids' standing waves' largest slope at `rapid` = 1 (a crest-to-trough height of about
/// a tenth of the wavelength). A `water.wesl` constant.
pub const STANDING_WAVE_SLOPE: f32 = 0.3;
/// The standing waves are held in cells this big (m), each its own train about its own point,
/// blended (`standing_waves` in `water.wesl`). At least the longest wavelength, a full rapid's
/// 2π × 6² / g = 23 m. A `water.wesl` constant.
pub const STANDING_WAVE_CELL_M: f32 = 32.0;
/// White water's noise is this many times longer along the flow than across it. A `water.wesl`
/// constant.
pub const STREAK_STRETCH: f32 = 4.0;
/// The streaks are drawn in this many fixed frames around the circle, the two either side of the
/// flow blended. A `water.wesl` constant.
pub const STREAK_DIRECTIONS: f32 = 24.0;
/// Fix round 5 ("softer"): white water's foam is `smoothstep` over this wide band of the
/// crests' patch strength times their flicker times `0.5 + streak`, gated off the troughs: soft
/// streaks along the flow on the crests, not round sharp-edged blobs. A `water.wesl` constant.
pub const FOAM_CREST_BAND: [f32; 2] = [0.05, 0.6];
/// The crests' foam flickers in still noise cells this big (m)... A `water.wesl` constant.
pub const CREST_FLICKER_M: f32 = 7.0;
/// ...that change at this rate (cells a second)... A `water.wesl` constant.
pub const CREST_FLICKER_RATE: f32 = 0.8;
/// ...looping over this period (s), which divides Bevy's hour-long time wrap
/// ([`crate::art::TIME_WRAP_S`]): two phases half a period apart, cross-faded as the flow map's
/// are. A `water.wesl` constant.
pub const CREST_FLICKER_PERIOD_S: f32 = 10.0;

/// How much of the crests' foam stands at `xz` at time `t` (s), 0 to 1 (fix round 5): still
/// noise that changes with time, so crest foam flickers, breaks and re-forms while the crests
/// stay put. Its time axis loops ([`CREST_FLICKER_PERIOD_S`]): two phases, each restarting
/// while its weight is 0, their noise normalised by the weights' length so the contrast holds.
/// Mirrored in `water.wesl`.
pub fn crest_flicker(xz: Vec2, t: f32) -> f32 {
    let p = CREST_FLICKER_PERIOD_S;
    let a = (t / p).rem_euclid(1.0);
    let b = (a + 0.5).rem_euclid(1.0);
    let (wa, wb) = (1.0 - (2.0 * a - 1.0).abs(), 1.0 - (2.0 * b - 1.0).abs());
    let na = brush(xz, CREST_FLICKER_M, a * p * CREST_FLICKER_RATE, 251);
    let nb = brush(xz, CREST_FLICKER_M, b * p * CREST_FLICKER_RATE + 37.5, 251);
    let n = (wa * na + wb * nb) / (wa * wa + wb * wb).sqrt();
    (0.55 + 0.6 * n).clamp(0.0, 1.0)
}
/// Where the crests and streaks can't be resolved, a full rapid's foam fades to this, the mean
/// of its foam up close: the crests' own plus [`FOAM_ROCK_SHARE`]
/// (`background_crest_foam_stays_under_its_cap` checks they agree). Fix round 4: most of a
/// rapid's white is its rocks' collars, which fade out with distance, so the far mean stands in
/// for them too. A `water.wesl` constant.
pub const FOAM_MEAN: f32 = 0.19;
/// The share of a full rapid's water its rocks' collars whiten up close (fix round 4, measured
/// on the wide-rapid renders; the Task 11c report).
pub const FOAM_ROCK_SHARE: f32 = 0.15;
/// Fix round 4 (the owner's "rework the look": the crests read as a regular ladder): the
/// standing waves' phase is shifted by this many wavelengths at most, by still noise
/// ([`crest_warp`])... A `water.wesl` constant.
pub const CREST_WARP: f32 = 0.5;
/// ...whose cells are twice this, while the waves' strength comes in still patches this big
/// (m, [`crest_patch`]). A `water.wesl` constant.
pub const CREST_NOISE_M: f32 = 9.0;
/// A patch's strength is `smoothstep` of its noise over this band. A `water.wesl` constant.
pub const CREST_PATCH_BAND: [f32; 2] = [0.0, 0.3];
/// The standing waves' slope keeps this share where the patches are gone. A `water.wesl`
/// constant.
pub const CREST_WAVE_FLOOR: f32 = 0.4;

/// `water.wesl`'s `brush`: gradient noise at a world-space scale.
fn brush(xz: Vec2, scale_m: f32, z: f32, seed: u32) -> f32 {
    let q = xz / scale_m;
    let c = q.floor();
    let zc = z.floor();
    timefly_core::region::noise::gradient_noise3(
        [c.x as i32, c.y as i32, zc as i32],
        [q.x - c.x, q.y - c.y, z - zc],
        seed,
    )
}

/// The standing waves at `xz` in water flowing along unit `dir`, wavelength `lambda` (m), their
/// phase shifted by `warp` wavelengths: `(sin, cos)` of the height pattern's phase, blended over
/// the four cells of a [`STANDING_WAVE_CELL_M`] lattice around `xz`, each its own train with its
/// own hashed phase. Mirrored in `water.wesl`.
pub fn standing_waves(xz: Vec2, dir: Vec2, lambda: f32, warp: f32) -> Vec2 {
    let g = xz / STANDING_WAVE_CELL_M - 0.5;
    let c = g.floor();
    let t = g - c;
    let f = t * t * (Vec2::splat(3.0) - 2.0 * t);
    let (mut sum, mut norm) = (Vec2::ZERO, 0.0);
    for j in 0..2 {
        for i in 0..2 {
            let cell = c + Vec2::new(i as f32, j as f32);
            let point = (cell + 0.5) * STANDING_WAVE_CELL_M;
            let h = timefly_core::region::noise::hash3([cell.x as i32, cell.y as i32, 0], 229);
            let offset = (h >> 8) as f32 / 16_777_216.0;
            let phase = (xz - point).dot(dir) / lambda + offset + warp;
            let a = std::f32::consts::TAU * (phase - phase.floor());
            let w = if i == 1 { f.x } else { 1.0 - f.x } * if j == 1 { f.y } else { 1.0 - f.y };
            sum += w * Vec2::new(a.sin(), a.cos());
            norm += w * w;
        }
    }
    sum / norm.max(1e-6).sqrt()
}

/// The standing waves' still phase shift at `xz` (wavelengths). Mirrored in `water.wesl`.
pub fn crest_warp(xz: Vec2) -> f32 {
    CREST_WARP * brush(xz, 2.0 * CREST_NOISE_M, 0.0, 233)
}

/// How strong the standing waves are at `xz`, 0 to 1, in still patches about
/// [`CREST_NOISE_M`] across. Mirrored in `water.wesl`.
pub fn crest_patch(xz: Vec2) -> f32 {
    let n = brush(xz, CREST_NOISE_M, 0.0, 239);
    let t =
        ((n - CREST_PATCH_BAND[0]) / (CREST_PATCH_BAND[1] - CREST_PATCH_BAND[0])).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// White water's foam weight (fix rounds 1, 4 and 5) at a rapid of `rapid`, a standing-wave
/// `crest` (the height's sine, −1 in a trough, 1 on a crest), the crests' `patch` strength
/// ([`crest_patch`]), the `streak` noise (after [`STREAK_CONTRAST`]; 4:1 along the flow and
/// carried by it), the crests' `flicker` ([`crest_flicker`]), and `resolve`, how far the
/// pattern is resolved (1 up close, 0 where it shrinks below a couple of pixels). Mirrored in
/// `water.wesl`.
pub fn white_water_foam(
    rapid: f32,
    crest: f32,
    patch: f32,
    streak: f32,
    flicker: f32,
    resolve: f32,
) -> f32 {
    let step = |e0: f32, e1: f32, x: f32| {
        let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let foam = step(
        FOAM_CREST_BAND[0],
        FOAM_CREST_BAND[1],
        flicker * (0.5 + 0.5 * patch) * (0.3 + 0.7 * streak),
    ) * step(-0.5, 0.5, crest);
    rapid * (FOAM_MEAN + (foam - FOAM_MEAN) * resolve)
}
/// White water's streak noise is scaled by this before its threshold: up close the foam breaks
/// into streaks and clumps over dark water, while where the noise is unresolved (at its mean, 0)
/// a rapid is exactly as white as before. A `water.wesl` constant.
pub const STREAK_CONTRAST: f32 = 1.6;

/// The standing waves' wavelength (m) on water flowing at `speed_mps`: `2π v² / g`.
pub fn standing_wavelength_m(speed_mps: f32) -> f32 {
    std::f32::consts::TAU * speed_mps * speed_mps / GRAVITY_MPS2
}

/// The flow map's two phase weights at time `t_s`, shifted by `jitter` periods: triangles half
/// a period apart, each 0 where its phase restarts (its offset jumps back to none), so they
/// always sum to 1 and one of them always weighs at least 0.5. Mirrored in `water.wesl`, where
/// each phase `p` samples the ripples at `xz − flow × p × FLOW_PERIOD_S`.
pub fn flow_phase_weights(t_s: f32, jitter: f32) -> [f32; 2] {
    let p = (t_s / FLOW_PERIOD_S + jitter).rem_euclid(1.0);
    let q = (p + 0.5).rem_euclid(1.0);
    [1.0 - (2.0 * p - 1.0).abs(), 1.0 - (2.0 * q - 1.0).abs()]
}

/// How silty a river flowing at `speed_mps` is: 1 at [`SILT_SPEED_MPS`]`[0]` and slower, 0 at
/// `[1]` and faster (`1 − smoothstep`). Mirrored in `water.wesl`.
pub fn river_silt(speed_mps: f32) -> f32 {
    let [a, b] = SILT_SPEED_MPS;
    let t = ((speed_mps - a) / (b - a)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The speed (m/s) a river's tidal mouth flows downstream where its tide's current reaches
/// fully. Its ripples and highlights then run as a slow river's do, and its silt plume keeps
/// it brown. A `water.wesl` constant.
pub const TIDE_FLOW_MPS: f32 = 0.6;

/// How much of a river's flowing look the tide `tide` (a texel's word 3 on standing sea, from
/// `terrain::estuaries`: a river's tidal mouth, or a tidal creek) gives: the current's share (its length up to 1) eased in over its
/// first half, so a tidal channel flows to its banks and fades out beyond them. There the
/// swell, the swash and the shore's foam give way (a river's banks don't lap like a beach).
/// Mirrored in `water.wesl`.
pub fn tide_current(tide: Vec2) -> f32 {
    let t = (tide.length().min(1.0) / 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The silt plume's weight in the tide `tide`: its length past 1 (0 to 1). Mirrored in
/// `water.wesl`.
pub fn tide_plume(tide: Vec2) -> f32 {
    (tide.length() - 1.0).clamp(0.0, 1.0)
}

/// The least share of the sky the water reflects (water-fit Task 6). From above the Fresnel
/// reflection is about [`WATER_F0`], so shallow water and a slow river's opaque silt
/// ([`RIVER_SILTY`]) showed their own colour alone and read as bare ground. A `water.wesl`
/// constant.
pub const WATER_SHEEN_MIN: f32 = 0.12;
/// Water thinner than this (m) reflects at least [`WATER_SHEEN_MIN`] of the sky, eased out by
/// this depth. A `water.wesl` constant.
pub const WATER_SHEEN_DEPTH_M: f32 = 1.0;

/// The least reflection of water `depth_m` thick whose silt (a river's [`river_silt`] times its
/// share of the river look, 0 on standing water) is `silt`: [`WATER_SHEEN_MIN`] for thin water
/// and for silt, eased out over [`WATER_SHEEN_DEPTH_M`] of clear water. The fragment reflects
/// the sky by at least this. Mirrored by `water_sheen` in `water.wesl`.
pub fn water_sheen(depth_m: f32, silt: f32) -> f32 {
    let t = (depth_m / WATER_SHEEN_DEPTH_M).clamp(0.0, 1.0);
    let shallow = 1.0 - t * t * (3.0 - 2.0 * t);
    WATER_SHEEN_MIN * shallow.max(silt)
}

/// A river's own colour `depth_m` deep, flowing at `speed_mps`, before lighting: from
/// [`RIVER_CLEAR`] to [`RIVER_SILTY`] by [`river_silt`]; the clear part darkens with depth as
/// [`water_tint`] does (toward [`WATER_DEEP`] by `1 − e^(−d/scale)`), while silt keeps the
/// water opaque brown. Mirrored by `river_tint` in `water.wesl`.
pub fn river_tint(depth_m: f32, speed_mps: f32) -> Color {
    let silt = river_silt(speed_mps);
    let base = RIVER_CLEAR.to_linear().mix(&RIVER_SILTY.to_linear(), silt);
    let t = 1.0 - (-depth_m.max(0.0) / WATER_DEPTH_SCALE_M).exp();
    Color::LinearRgba(base.mix(&WATER_DEEP.to_linear(), t * (1.0 - silt)))
}

/// Water colour right at the shore (sRGB): a clear turquoise over sand.
pub const WATER_SHALLOW: Color = Color::srgb(0.27, 0.66, 0.64);
/// Water colour over the deep sea floor (sRGB): a dark navy.
pub const WATER_DEEP: Color = Color::srgb(0.035, 0.14, 0.26);
/// Water colour right at the shore as seen from altitude (sRGB): the shallow turquoise, calmed
/// to a sea teal so the shoreline does not glow as a bright rim from the air.
pub const WATER_SHALLOW_FAR: Color = Color::srgb(0.07, 0.27, 0.36);
/// Camera height above the sea (m) up to which the shallow tint is the clear-water one.
pub const WATER_CALM_FROM_M: f32 = 300.0;
/// Camera height above the sea (m) from which the shallow tint is fully the calmed one.
pub const WATER_CALM_TO_M: f32 = 3000.0;
/// The depth (m) over which the shallow colour gives way to the deep one, as `1 − e^(−d/scale)`.
pub const WATER_DEPTH_SCALE_M: f32 = 28.0;

/// The displaced swell's periods (s): three directional components. Each divides
/// [`crate::art::TIME_WRAP_S`], so the swell loops seamlessly at the clock's wrap.
pub const SWELL_PERIODS_S: [f32; SWELL_COMPONENTS] = [8.0, 9.0, 10.0];
/// The swell's wavelengths (m): deep-water dispersion `λ = g·T² / 2π` for
/// [`SWELL_PERIODS_S`], rounded to the metre.
pub const SWELL_WAVELENGTHS_M: [f32; SWELL_COMPONENTS] = [100.0, 126.0, 156.0];
/// Each swell component's direction relative to the region's wind (degrees, turning from `+x`
/// toward `+z`, so clockwise seen from above with north up): spread within ±25° so the sea
/// follows the wind without copying it.
pub const SWELL_SPREAD_DEG: [f32; SWELL_COMPONENTS] = [-25.0, 25.0, 5.0];
/// Camera heights above the sea (m): full displacement below the first, none above the second.
pub const SWELL_FADE_AGL_M: [f32; 2] = [500.0, 1000.0];
/// A displaced component keeps its full height while it has at least this many mesh vertices
/// per wavelength, and fades to none by three.
pub const SWELL_MIN_VERTICES: f32 = 4.0;
/// The slow normal-only bands' periods (s): long waves that only tilt the normal, so moving
/// light shows on the sea from high up. Each divides [`crate::art::TIME_WRAP_S`].
pub const BAND_PERIODS_S: [f32; 3] = [16.0, 24.0, 30.0];
/// The bands' wavelengths (m): deep-water dispersion for [`BAND_PERIODS_S`], rounded.
pub const BAND_WAVELENGTHS_M: [f32; 3] = [400.0, 900.0, 1400.0];
/// Each band's direction relative to the region's wind (degrees, as [`SWELL_SPREAD_DEG`]).
pub const BAND_SPREAD_DEG: [f32; 3] = [-30.0, 15.0, 40.0];
/// Each band's largest surface slope (the normal's tilt, as rise over run).
pub const BAND_SLOPE: f32 = 0.02;
/// The bands' strength varies over patches this large (m), so they don't tile the sea evenly.
pub const BAND_PATCH_M: f32 = 6000.0;
/// The swash's period (s): the water's edge runs up the beach and back once in this time.
/// Divides [`crate::art::TIME_WRAP_S`].
pub const SWASH_PERIOD_S: f32 = 8.0;
/// The swash's phase varies along the coast with noise at this scale (m), so the whole coast
/// doesn't pulse in lockstep.
pub const SWASH_PHASE_SCALE_M: f32 = 800.0;

/// The water thickness (m) at which the shore's foam band ends on a floor of slope `floor_slope`:
/// [`FOAM_DEPTH_M`] on coasts steep enough for that to be within [`FOAM_WIDTH_M`] of the edge
/// (today's look), less on gentler ones so the band stays about [`FOAM_WIDTH_M`] wide on the
/// ground, and never below [`FOAM_MIN_DEPTH_M`]. The band starts fading at 7.5 % of it (0.3 m
/// of 4 m). Mirrored in `water.wesl`'s fragment stage.
pub fn foam_band_depth_m(floor_slope: f32) -> f32 {
    (FOAM_WIDTH_M * floor_slope).clamp(FOAM_MIN_DEPTH_M, FOAM_DEPTH_M)
}

/// The swash foam line's width on the ground (m) where a pixel is `footprint_m` across:
/// [`SWASH_LINE_WIDTH_M`] up close, [`SWASH_LINE_PIXELS`] pixels farther off, on any slope.
/// It was the water thinner than a third of the swash's amplitude, about 9 m wide on a gentle
/// beach. Mirrored in `water.wesl`.
pub fn swash_line_width_m(footprint_m: f32) -> f32 {
    SWASH_LINE_WIDTH_M.max(SWASH_LINE_PIXELS * footprint_m)
}

/// The water thickness (m) at which the swash's foam line ends on a floor of slope
/// `floor_slope`, where a pixel is `footprint_m` across: the depth [`swash_line_width_m`] from
/// the edge, and never below [`SWASH_LINE_MIN_DEPTH_M`]. Mirrored in `water.wesl`.
pub fn swash_line_depth_m(floor_slope: f32, footprint_m: f32) -> f32 {
    (swash_line_width_m(footprint_m) * floor_slope).max(SWASH_LINE_MIN_DEPTH_M)
}

/// How much of a pattern `scale_m` across survives a pixel footprint of `footprint_m`: all of it
/// below a quarter of the scale, none from 0.6 of it, so nothing narrower than a couple of
/// pixels is drawn at strength. Mirrors `octave_weight` in `water.wesl`.
pub fn octave_weight(footprint_m: f32, scale_m: f32) -> f32 {
    let t = ((footprint_m / scale_m - 0.25) / (0.6 - 0.25)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The water's own colour over a sea floor `depth_m` below the surface, before lighting: the
/// shallow colour at 0 m, darkening monotonically toward the deep colour. Mirrored by
/// `water_tint` in `water.wesl` (from the same constants, through [`WaterLook`]).
pub fn water_tint(depth_m: f32) -> Color {
    let t = 1.0 - (-depth_m.max(0.0) / WATER_DEPTH_SCALE_M).exp();
    Color::LinearRgba(WATER_SHALLOW.to_linear().mix(&WATER_DEEP.to_linear(), t))
}

/// The look for a region: the constants above and the region's sky.
pub fn water_look(grid: &RegionGrid) -> WaterLook {
    let (era, biome) = region_look(grid);
    let (zenith, horizon, _) = sky_tint(era, biome);
    let v = |c: Color| Vec3::from_slice(&c.to_linear().to_f32_array()[..3]);
    let wind = wind_axis(&grid.spec.frame()).0.as_vec2();
    let lakes = timefly_core::region::volcano::lake_colours(grid.spec);
    if lakes.dropped > 0 {
        warn!(
            dropped = lakes.dropped,
            "more than four coloured crater lakes in one region"
        );
    }
    WaterLook {
        basins: lakes.rows.map(Vec4::from_array),
        shallow: v(WATER_SHALLOW).extend(WATER_DEPTH_SCALE_M),
        deep: v(WATER_DEEP).extend(FOAM_DEPTH_M),
        sky_zenith: v(zenith).extend(WATER_F0),
        sky_horizon: v(horizon).extend(WATER_DEPTH_PULL),
        pull: Vec4::new(WATER_PULL_M, WATER_CALM_FROM_M, WATER_CALM_TO_M, 0.0),
        shallow_far: v(WATER_SHALLOW_FAR).extend(0.0),
        swell: Vec4::new(
            SWELL_AMPLITUDE_M,
            SWELL_FADE_AGL_M[0],
            SWELL_FADE_AGL_M[1],
            SWELL_MIN_VERTICES,
        ),
        swash: Vec4::new(
            SWASH_PERIOD_S,
            SWASH_PHASE_SCALE_M,
            SWASH_DEPTH_M,
            FOAM_WIDTH_M,
        ),
        wind: wind.extend(0.0).extend(0.0),
        bands: Vec4::new(
            BAND_SLOPE,
            BAND_PATCH_M,
            SWELL_FADE_DEPTH_M[0],
            SWELL_FADE_DEPTH_M[1],
        ),
        flow: Vec4::new(FLOW_PERIOD_S, FLOW_NORMAL_SCALE_M, RAPID_FOAM, RAPID_SCROLL),
        river_clear: v(RIVER_CLEAR).extend(SILT_SPEED_MPS[0]),
        river_silty: v(RIVER_SILTY).extend(SILT_SPEED_MPS[1]),
        waves: water_waves(wind),
    }
}

/// The six directional waves for a region whose wind blows along `wind` (region-local xz, unit):
/// the swell components ([`SWELL_SPREAD_DEG`]) then the bands ([`BAND_SPREAD_DEG`]), each
/// `(dir.x, dir.z, wavelength m, period s)`. Mirrored by `wave_phase` in `waves.wesl`.
pub fn water_waves(wind: Vec2) -> [Vec4; 6] {
    let wave = |deg: f32, wavelength: f32, period: f32| {
        let dir = Vec2::from_angle(deg.to_radians()).rotate(wind);
        Vec4::new(dir.x, dir.y, wavelength, period)
    };
    core::array::from_fn(|i| {
        if i < 3 {
            wave(
                SWELL_SPREAD_DEG[i],
                SWELL_WAVELENGTHS_M[i],
                SWELL_PERIODS_S[i],
            )
        } else {
            let j = i - 3;
            wave(BAND_SPREAD_DEG[j], BAND_WAVELENGTHS_M[j], BAND_PERIODS_S[j])
        }
    })
}

/// The sea's swell over a region at one moment, for what rides it. `water.wesl`'s vertex stage,
/// near the eye, where the water's mesh carries every component whole.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Swell {
    waves: [Vec4; 3],
    time_s: f32,
    /// What a camera's height leaves of it (m of each component).
    amplitude_m: f32,
}

impl Swell {
    /// The swell of `grid`'s region at `time_s` (the wrapped clock the shaders have), seen from
    /// `camera_m` over the sea.
    pub fn new(grid: &RegionGrid, time_s: f32, camera_m: f32) -> Swell {
        let wind = wind_axis(&grid.spec.frame()).0.as_vec2();
        let [a, b, c, ..] = water_waves(wind);
        let [low, high] = SWELL_FADE_AGL_M;
        let t = ((camera_m - low) / (high - low)).clamp(0.0, 1.0);
        Swell {
            waves: [a, b, c],
            time_s,
            amplitude_m: SWELL_AMPLITUDE_M * (1.0 - t * t * (3.0 - 2.0 * t)),
        }
    }

    /// How high (m) it raises the surface at region-local `xz`, over a floor `depth_m` down.
    pub fn height_m(&self, xz: DVec2, depth_m: f32) -> f32 {
        let [none, full] = SWELL_FADE_DEPTH_M;
        let t = ((depth_m - none) / (full - none)).clamp(0.0, 1.0);
        let sum: f32 = self
            .waves
            .iter()
            .map(|w| {
                let along = xz.dot(w.xy().as_dvec2()) / f64::from(w.z);
                let turns = (along - along.floor()) as f32 - (self.time_s / w.w).fract();
                (std::f32::consts::TAU * turns).sin()
            })
            .sum();
        self.amplitude_m * t * t * (3.0 - 2.0 * t) * sum
    }
}

/// The swash's live water level (m) above resting water at region-local `xz` and wrapped clock
/// `time_s`, mirroring `swash_level_at` in `water.wesl` and `swash_level_m` in `waves.wesl`.
pub fn swash_level_at(grid: &RegionGrid, xz: DVec2, time_s: f32) -> f32 {
    let swing = {
        let water = timefly_core::terrain::blended_water(grid, xz.x, xz.y);
        timefly_core::terrain::swash::swash_swing_m(grid, xz.x, xz.y, &water)
    };
    if swing <= 0.0 {
        return 0.0;
    }
    let q = [
        xz.x as f32 / SWASH_PHASE_SCALE_M,
        xz.y as f32 / SWASH_PHASE_SCALE_M,
    ];
    let c = [q[0].floor(), q[1].floor()];
    let noise = timefly_core::region::noise::gradient_noise3(
        [c[0] as i32, c[1] as i32, 0],
        [q[0] - c[0], q[1] - c[1], 0.0],
        101,
    );
    let phase = 2.0 * std::f32::consts::TAU * noise;
    swing * (std::f32::consts::TAU * (time_s / SWASH_PERIOD_S).fract() + phase).sin()
}

/// The water's vertex spacing (m) on a terrain patch of LOD `lod` with morph factor `k`: the
/// patch's quad, `finest_quad_m × 2^lod`, grown by the morph (a fully morphed vertex is the next
/// LOD's). Mirrored in `water.wesl`'s vertex stage.
pub fn water_vertex_spacing_m(finest_quad_m: f32, lod: u32, k: f32) -> f32 {
    finest_quad_m * (1u32 << lod) as f32 * (1.0 + k)
}

/// The highest the water's surface stands (m): the sea's level plus its tallest swell and swash.
/// Every water patch's bounds reach at least this high, so a patch of deep sea floor (whose
/// terrain bounds stop under the sea) still draws its surface.
pub const WATER_TOP_M: f32 = 16.0;

/// One patch of the water: it draws the terrain's pool slot `slot` (its `MeshTag`) with the
/// terrain's grid mesh, so its vertices are the terrain's.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct WaterPatch {
    pub slot: u32,
    /// Whether it draws the see-through shallows of the slot, or the rest of its water.
    pub shoals: bool,
}

/// How much of a swell component of `wavelength_m` a mesh with `spacing_m` between vertices
/// carries: all of it with [`SWELL_MIN_VERTICES`] vertices per wavelength or more, none with
/// three or fewer. Mirrored by `swell_spacing_weight` in `waves.wesl`.
pub fn swell_spacing_weight(spacing_m: f32, wavelength_m: f32) -> f32 {
    let (full, none) = (wavelength_m / SWELL_MIN_VERTICES, wavelength_m / 3.0);
    let t = ((spacing_m - full) / (none - full)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The water's material over the terrain's patch buffer and the fields' water textures (shared
/// with the pipeline warm-up, `crate::warmup`, so its pipeline keys match).
pub fn water_material(
    patches: &Handle<ShaderBuffer>,
    volcanic_features: &Handle<ShaderBuffer>,
    inner_water: &Handle<Image>,
    apron_water: &Handle<Image>,
    look: WaterLook,
) -> WaterMaterial {
    WaterMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: WATER_ROUGHNESS,
            // f0 = 0.16 × reflectance² = 0.02 (WATER_F0).
            reflectance: (WATER_F0 / 0.16).sqrt(),
            // Drawn after the opaque terrain (the alpha-mask phase; no fragment's alpha is under
            // 0), so the depth test rejects the mesh where it lies under dry ground
            // ([`DRY_SINK_M`]) before the fragment shader runs.
            alpha_mode: AlphaMode::Mask(0.0),
            ..default()
        },
        extension: WaterExtension {
            patches: table(patches),
            inner_water: inner_water.clone(),
            apron_water: apron_water.clone(),
            look,
            volcanic_features: table(volcanic_features),
        },
    }
}

/// The material that draws what `solid` leaves out: the shallows, see-through.
pub fn shoal_material(solid: &WaterMaterial) -> WaterMaterial {
    let mut shoal = solid.clone();
    shoal.base.alpha_mode = AlphaMode::Blend;
    shoal.base.depth_bias = SHOAL_ORDER;
    shoal.extension.look.shallow_far.w = 1.0;
    shoal
}

/// The water for the current region (present while the terrain scene is).
#[derive(Resource, Debug)]
pub struct RegionWater {
    /// The grid whose water it draws.
    pub grid: Arc<RegionGrid>,
    /// The drawn water, while the scene has water textures to bind.
    pub drawn: Option<DrawnWater>,
}

/// The water's entity and its materials, over one set of water textures. The entity holds the
/// [`WaterPatch`]es ([`sync_water_patches`]), so despawning it takes them all.
/// Coarse per-field water depth bounds for culling dry and deep-ocean [`WaterPatch`]es.
const MASK_COARSE: usize = 64;
/// Margin below resting level (m) below which a patch is guaranteed dry even at peak swash.
const MASK_DRY_M: f32 = -(SWASH_MAX_AMPLITUDE_M + 1.0);
/// Depth (m) above which a standing-water patch is guaranteed deeper than [`SHOAL_DEPTH_M`]
/// even under peak swash draw-down and close surf tongues.
const MASK_DEEP_ONLY_M: f32 = SHOAL_DEPTH_M + SWASH_MAX_AMPLITUDE_M + 2.0;

#[derive(Copy, Clone, Debug)]
struct WaterCell {
    min_thick: f32,
    max_thick: f32,
    force_both: bool,
}

impl Default for WaterCell {
    fn default() -> Self {
        Self {
            min_thick: f32::INFINITY,
            max_thick: f32::NEG_INFINITY,
            force_both: false,
        }
    }
}

#[derive(Debug)]
struct FieldWaterMask {
    size_m: f64,
    step_m: f64,
    coarse: usize,
    cells: Vec<WaterCell>,
}

impl FieldWaterMask {
    fn from_field(
        field: &timefly_core::region::grid::Field,
        features: &[timefly_core::region::ground_feature::GroundFeature],
    ) -> Self {
        let res = field.res() as usize;
        let coarse = res.clamp(1, MASK_COARSE);
        let mut cells = vec![WaterCell::default(); coarse * coarse];
        let elev = field.elevation_m();
        let water = field.water_level_m();
        for z in 0..res {
            let cz = z * coarse / res;
            let row = z * res;
            let crow = cz * coarse;
            for x in 0..res {
                let idx = row + x;
                let thick = water[idx] - elev[idx];
                let cell = &mut cells[crow + x * coarse / res];
                if thick < cell.min_thick {
                    cell.min_thick = thick;
                }
                if thick > cell.max_thick {
                    cell.max_thick = thick;
                }
                if field.is_river(idx) {
                    cell.force_both = true;
                }
            }
        }
        // The sea stands at 0 m over a fine shore's ground, which its texels don't tell.
        for ((col, row), page) in field.shore().cells() {
            let (low, high) = page
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), &h| {
                    (low.min(-h), high.max(-h))
                });
            for z in [row, row + 1] {
                for x in [col, col + 1] {
                    let at = |t: u32| t as usize * coarse / res;
                    let cell = &mut cells[at(z) * coarse + at(x)];
                    cell.min_thick = cell.min_thick.min(low);
                    cell.max_thick = cell.max_thick.max(high);
                }
            }
        }
        let half = 0.5 * field.size_m;
        let step_m = field.size_m / f64::from(field.res().saturating_sub(1).max(1));
        for feature in features {
            if let timefly_core::region::ground_feature::GroundShape::GorgeWater(seg) =
                feature.shape
            {
                let reach = f64::from(feature.half_span_m + seg.half_width_m) + 64.0;
                let cx = f64::from(feature.centre[0]);
                let cz = f64::from(feature.centre[1]);
                mark_gorge_cells(
                    &mut cells,
                    coarse,
                    half,
                    field.size_m,
                    [cx - reach, cz - reach],
                    [cx + reach, cz + reach],
                );
            }
        }
        for patch in field.falls().patches().iter().filter(|p| !p.land) {
            let ([x, z], reach) = (patch.centre.map(f64::from), f64::from(patch.reach_m()));
            mark_gorge_cells(
                &mut cells,
                coarse,
                half,
                field.size_m,
                [x - reach, z - reach],
                [x + reach, z + reach],
            );
        }
        Self {
            size_m: field.size_m,
            step_m,
            coarse,
            cells,
        }
    }

    fn query(&self, min_m: [f64; 2], max_m: [f64; 2]) -> WaterCell {
        let half = 0.5 * self.size_m;
        let pad = 2.0 * self.step_m + f64::from(SWASH_PROBE_M) + 16.0;
        let x0 = min_m[0] - pad;
        let z0 = min_m[1] - pad;
        let x1 = max_m[0] + pad;
        let z1 = max_m[1] + pad;
        if x1 < -half || x0 > half || z1 < -half || z0 > half {
            return WaterCell::default();
        }
        let inv = self.coarse as f64 / self.size_m;
        let ix0 =
            (((x0 + half) * inv).floor() as isize).clamp(0, self.coarse as isize - 1) as usize;
        let ix1 =
            (((x1 + half) * inv).floor() as isize).clamp(0, self.coarse as isize - 1) as usize;
        let iz0 =
            (((z0 + half) * inv).floor() as isize).clamp(0, self.coarse as isize - 1) as usize;
        let iz1 =
            (((z1 + half) * inv).floor() as isize).clamp(0, self.coarse as isize - 1) as usize;
        let mut out = WaterCell::default();
        for cz in iz0..=iz1 {
            let row = cz * self.coarse;
            for cx in ix0..=ix1 {
                let c = self.cells[row + cx];
                out.min_thick = out.min_thick.min(c.min_thick);
                out.max_thick = out.max_thick.max(c.max_thick);
                out.force_both |= c.force_both;
            }
        }
        out
    }
}

fn mark_gorge_cells(
    cells: &mut [WaterCell],
    coarse: usize,
    half: f64,
    size_m: f64,
    min_m: [f64; 2],
    max_m: [f64; 2],
) {
    if max_m[0] < -half || min_m[0] > half || max_m[1] < -half || min_m[1] > half {
        return;
    }
    let inv = coarse as f64 / size_m;
    let ix0 = (((min_m[0] + half) * inv).floor() as isize).clamp(0, coarse as isize - 1) as usize;
    let ix1 = (((max_m[0] + half) * inv).floor() as isize).clamp(0, coarse as isize - 1) as usize;
    let iz0 = (((min_m[1] + half) * inv).floor() as isize).clamp(0, coarse as isize - 1) as usize;
    let iz1 = (((max_m[1] + half) * inv).floor() as isize).clamp(0, coarse as isize - 1) as usize;
    for cz in iz0..=iz1 {
        let row = cz * coarse;
        for cx in ix0..=ix1 {
            cells[row + cx].force_both = true;
        }
    }
}

#[derive(Debug)]
pub(crate) struct WaterPatchMask {
    inner: FieldWaterMask,
    apron: FieldWaterMask,
}

impl WaterPatchMask {
    pub(crate) fn from_grid(grid: &RegionGrid) -> Self {
        Self {
            inner: FieldWaterMask::from_field(&grid.inner, grid.ground_features()),
            apron: FieldWaterMask::from_field(&grid.apron, &[]),
        }
    }

    /// Returns `(has_water, has_shoals)` conservatively for a region-local patch rectangle.
    pub(crate) fn classify(&self, origin_m: [f64; 2], size_m: f64) -> (bool, bool) {
        let min_m = origin_m;
        let max_m = [origin_m[0] + size_m, origin_m[1] + size_m];
        let inner_core = 0.40 * self.inner.size_m;
        let mut combined = self.inner.query(min_m, max_m);
        let touches_apron = min_m[0] < -inner_core
            || max_m[0] > inner_core
            || min_m[1] < -inner_core
            || max_m[1] > inner_core;
        if touches_apron {
            let a = self.apron.query(min_m, max_m);
            combined.min_thick = combined.min_thick.min(a.min_thick);
            combined.max_thick = combined.max_thick.max(a.max_thick);
            combined.force_both |= a.force_both;
        }
        if combined.force_both {
            return (true, true);
        }
        let has_water = combined.max_thick > MASK_DRY_M;
        let has_shoals = has_water && combined.min_thick < MASK_DEEP_ONLY_M;
        (has_water, has_shoals)
    }
}

#[derive(Debug)]
pub struct DrawnWater {
    pub entity: Entity,
    pub material: Handle<WaterMaterial>,
    /// The see-through shallows' ([`shoal_material`]).
    pub shoals: Handle<WaterMaterial>,
}

impl DrawnWater {
    /// Both its materials, the solid water's first.
    pub fn materials(&self) -> [&Handle<WaterMaterial>; 2] {
        [&self.material, &self.shoals]
    }
}

pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    #[tracing::instrument(name = "WaterPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let water = Shader::from_wesl(
            include_str!("../../timefly/assets/shaders/water.wesl"),
            "embedded://timefly/water.wesl",
        );
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(WATER_SHADER.id(), water);
        timefly_materials::water::register_water_material(app);
        add_water_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests.
pub(crate) fn add_water_systems(app: &mut App) {
    app.init_resource::<stream::StreamGuard>()
        .add_structured_domain_event(stream::StreamDetailChanged::log)
        .add_systems(Update, sync_water.after(TerrainSceneSystems))
        .add_systems(
            PostUpdate,
            (
                sync_water_patches,
                (stream::guard_stream, stream::sync_stream).chain(),
            )
                .after(TerrainPatchSystems)
                .before(VisibilitySystems::VisibilityPropagate),
        );
}

/// The scene's water textures, when both exist: on a replace's swap frame the scene holds no
/// water (its handles are empty, `Handle::default()`, which Bevy's default image answers to).
pub(crate) fn scene_water(
    scene: &TerrainScene,
    images: &Assets<Image>,
) -> Option<[Handle<Image>; 2]> {
    let ready = |h: &Handle<Image>| *h != Handle::default() && images.contains(h);
    (ready(&scene.inner_water) && ready(&scene.apron_water))
        .then(|| [scene.inner_water.clone(), scene.apron_water.clone()])
}

/// Gathers the scene and the water, decides (the sky's rule: build, rebind on a replaced grid,
/// remove), and applies it. The water is drawn while the scene has water textures, by a material
/// made over them. On a replace's swap frame (no water textures) the entity is despawned and the
/// material removed with every handle to it: a material that merely rebinds keeps its old bind
/// group, and with it the old water's textures, in the render world until its new one can be
/// built (`RetryNextUpdate`), so old and new water would coexist (the hop's memory, Task 7). An
/// unused material is unloaded the frame after, with the old textures.
fn sync_water(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    water: Option<ResMut<RegionWater>>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<WaterMaterial>>,
) {
    use crate::sky::{SkyAction, sky_action};
    let action = sky_action(
        scene.as_ref().map(|s| &s.grid),
        water.as_ref().map(|w| &w.grid),
    );
    let drop_drawn = |commands: &mut Commands,
                      materials: &mut Assets<WaterMaterial>,
                      drawn: Option<DrawnWater>| {
        if let Some(d) = drawn {
            commands.entity(d.entity).despawn();
            for material in d.materials() {
                materials.remove(material);
            }
        }
    };
    match (action, scene, water) {
        (SkyAction::Build, Some(scene), _) => {
            let drawn = scene_water(&scene, &images)
                .map(|w| draw_water(&mut commands, &mut materials, &scene, w));
            info!(drawn = drawn.is_some(), "region water built");
            commands.insert_resource(RegionWater {
                grid: scene.grid.clone(),
                drawn,
            });
        }
        (SkyAction::Teardown, _, Some(mut water)) => {
            drop_drawn(&mut commands, &mut materials, water.drawn.take());
            commands.remove_resource::<RegionWater>();
            info!("region water removed");
        }
        (action @ (SkyAction::Retint | SkyAction::Keep), Some(scene), Some(mut water)) => {
            if action == SkyAction::Retint {
                water.grid = scene.grid.clone();
                for material in water.drawn.iter().flat_map(DrawnWater::materials) {
                    if let Some(mut m) = materials.get_mut(material) {
                        let shoals = m.extension.look.shallow_far.w;
                        m.extension.look = water_look(&scene.grid);
                        m.extension.look.shallow_far.w = shoals;
                    }
                }
            }
            let bound = scene_water(&scene, &images);
            let current = water.drawn.as_ref().and_then(|d| {
                materials
                    .get(&d.material)
                    .map(|m| [m.extension.inner_water.id(), m.extension.apron_water.id()])
            });
            let wanted = bound.as_ref().map(|[i, a]| [i.id(), a.id()]);
            if current != wanted {
                drop_drawn(&mut commands, &mut materials, water.drawn.take());
                water.drawn = bound.map(|w| draw_water(&mut commands, &mut materials, &scene, w));
                info!(
                    drawn = water.drawn.is_some(),
                    "region water rebuilt over the scene's water"
                );
            }
        }
        _ => {}
    }
}

/// Spawns the water over the scene's water textures `[inner, apron]`: its material, and the
/// entity that holds its patches ([`sync_water_patches`] fills it).
fn draw_water(
    commands: &mut Commands,
    materials: &mut Assets<WaterMaterial>,
    scene: &TerrainScene,
    [inner, apron]: [Handle<Image>; 2],
) -> DrawnWater {
    let solid = water_material(
        &scene.buffer,
        &scene.volcanic_features,
        &inner,
        &apron,
        water_look(&scene.grid),
    );
    let shoals = materials.add(shoal_material(&solid));
    let material = materials.add(solid);
    let entity = commands
        .spawn((
            Name::new("Region water"),
            Transform::IDENTITY,
            Visibility::Inherited,
        ))
        .id();
    DrawnWater {
        entity,
        material,
        shoals,
    }
}

/// A water patch's bounds: its terrain patch's, raised to hold the sea's surface
/// ([`WATER_TOP_M`]) over a floor whose terrain bounds stop under it.
pub fn water_bounds(terrain: Aabb) -> Aabb {
    let max = Vec3::from(terrain.max());
    Aabb::from_min_max(terrain.min().into(), max.with_y(max.y.max(WATER_TOP_M)))
}

/// Keeps two [`WaterPatch`]es, the solid water's and the see-through shallows', under the drawn
/// water's entity for every slot of the terrain's patch pool, shown and hidden with the terrain's
/// patch there, its bounds that patch's ([`water_bounds`]). It runs after the terrain's patch
/// update, which grows the pool and shows and bounds its slots, and before visibility propagates,
/// so a slot's water draws from the frame its terrain does. A swap despawns the drawn water's entity and with it every patch; the
/// next drawn water starts again from none.
fn sync_water_patches(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    water: Option<Res<RegionWater>>,
    terrain: Query<(&TerrainPatch, &Visibility, &Aabb), Without<WaterPatch>>,
    mut patches: Query<(&WaterPatch, &ChildOf, &mut Visibility, &mut Aabb), Without<TerrainPatch>>,
    mut cached_mask: Local<Option<(std::sync::Weak<RegionGrid>, WaterPatchMask)>>,
) {
    let (Some(scene), Some(drawn)) = (scene, water.as_ref().and_then(|w| w.drawn.as_ref())) else {
        *cached_mask = None;
        return;
    };
    let pending = scene.fields_pending();
    let grid_weak = std::sync::Arc::downgrade(&scene.grid);
    if !cached_mask
        .as_ref()
        .is_some_and(|(w, _)| w.ptr_eq(&grid_weak))
    {
        *cached_mask = Some((grid_weak, WaterPatchMask::from_grid(&scene.grid)));
    }
    let mask = &cached_mask.as_ref().unwrap().1;
    let mut slots: Vec<Option<([Visibility; 2], Aabb)>> = vec![None; scene.pool.len()];
    for (patch, visibility, aabb) in &terrain {
        let slot_idx = patch.slot as usize;
        if let Some(slot) = slots.get_mut(slot_idx) {
            let vis = if *visibility == Visibility::Hidden {
                [Visibility::Hidden; 2]
            } else if !pending
                && let Some((origin_m, size_m)) = scene.selected_patch_rect_m(slot_idx)
            {
                let (has_water, has_shoals) = mask.classify(origin_m, size_m);
                [
                    if has_water {
                        *visibility
                    } else {
                        Visibility::Hidden
                    },
                    if has_shoals {
                        *visibility
                    } else {
                        Visibility::Hidden
                    },
                ]
            } else {
                [*visibility; 2]
            };
            *slot = Some((vis, water_bounds(*aabb)));
        }
    }
    let mut drawn_slots = vec![[false; 2]; slots.len()];
    for (patch, parent, mut visibility, mut aabb) in &mut patches {
        if parent.parent() != drawn.entity {
            continue;
        }
        let slot = patch.slot as usize;
        if let Some(Some((v, a))) = slots.get(slot) {
            let kind = usize::from(patch.shoals);
            visibility.set_if_neq(v[kind]);
            aabb.set_if_neq(*a);
            drawn_slots[slot][kind] = true;
        }
    }
    for (slot, state) in slots.into_iter().enumerate() {
        let Some((vis, aabb)) = state else {
            continue;
        };
        for (shoals, material) in [false, true].into_iter().zip(drawn.materials()) {
            let kind = usize::from(shoals);
            if drawn_slots[slot][kind] {
                continue;
            }
            commands.spawn((
                Name::new("Region water patch"),
                WaterPatch {
                    slot: slot as u32,
                    shoals,
                },
                Mesh3d(scene.mesh.clone()),
                MeshMaterial3d(material.clone()),
                MeshTag::new(slot as u32),
                Transform::IDENTITY,
                vis[kind],
                NoAutoAabb,
                aabb,
                RenderLayers::layer(TERRAIN_LAYER),
                ChildOf(drawn.entity),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{assert_divides_wrap, wesl_const_f32, wesl_struct_fields};

    const WATER_WESL: &str = include_str!("../../timefly/assets/shaders/water.wesl");
    const WAVES_WESL: &str = include_str!("../../timefly/assets/shaders/waves.wesl");

    // Numerical parity lives in region_gpu. These checks pin shader wiring only,
    // ignoring layout and commented-out lines.
    fn compact(src: &str) -> String {
        src.lines()
            .map(|line| line.split("//").next().unwrap())
            .flat_map(str::chars)
            .filter(|c| !c.is_whitespace())
            .collect()
    }

    fn has_code(src: &str, snippet: &str) -> bool {
        compact(src).contains(&compact(snippet))
    }

    /// `λ = g·T² / 2π`, deep-water dispersion.
    fn deep_water_wavelength_m(period_s: f32) -> f32 {
        9.81 * period_s * period_s / core::f32::consts::TAU
    }

    #[test]
    fn wave_periods_divide_the_wrap() {
        for &t in SWELL_PERIODS_S.iter().chain(&BAND_PERIODS_S) {
            assert_divides_wrap(t);
        }
        assert_divides_wrap(SWASH_PERIOD_S);
        // The wavelengths follow deep-water dispersion (rounded, within 0.5 %), so each wave
        // travels at its natural speed.
        for (&t, &l) in SWELL_PERIODS_S
            .iter()
            .chain(&BAND_PERIODS_S)
            .zip(SWELL_WAVELENGTHS_M.iter().chain(&BAND_WAVELENGTHS_M))
        {
            let want = deep_water_wavelength_m(t);
            assert!((l - want).abs() < 0.005 * want, "{t} s: {l} m vs {want} m");
        }
        // The swell is 60–200 m and the bands 400–1,500 m (design §5.4, brief).
        assert!(
            SWELL_WAVELENGTHS_M
                .iter()
                .all(|l| (60.0..=200.0).contains(l))
        );
        assert!(
            BAND_WAVELENGTHS_M
                .iter()
                .all(|l| (400.0..=1500.0).contains(l))
        );
    }

    #[test]
    fn swash_amplitude_is_capped_by_slope() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(close(swash_amplitude_m(0.001), 0.025));
        assert!(close(swash_amplitude_m(0.001) / 0.001, SWASH_REACH_M));
        assert!(close(swash_amplitude_m(0.02), 0.5));
        assert!(close(swash_amplitude_m(0.5), 0.5));
        assert_eq!(swash_amplitude_m(0.0), 0.0);
        // The edge never travels farther than the reach, on any slope.
        for i in 1..=1000 {
            let slope = i as f32 * 1e-3;
            assert!(swash_amplitude_m(slope) / slope <= SWASH_REACH_M + 1e-4);
        }
    }

    /// The farthest a 1D shore profile's edge moves from the resting shoreline (m), modelled as
    /// the shader does it: elevation `h(x)` (land at `x > 0` near the shore), the slope as a
    /// central difference over one 293 m texel, the reach factor from a probe along the slope,
    /// and a point under water at high swash when `0 < h < amplitude · factor` (or dry at low
    /// swash when `-amplitude · factor < h < 0`).
    fn swash_extent_m(h: impl Fn(f32) -> f32) -> f32 {
        let texel = 293.0;
        let mut far = 0.0f32;
        for step in -4000..=4000 {
            let x = step as f32 * 0.25;
            let elevation = h(x);
            let gradient = (h(x + texel) - h(x - texel)) / (2.0 * texel);
            let amplitude = swash_amplitude_m(gradient.abs());
            // Toward the shore: downhill from land, uphill from the sea.
            let uphill = gradient.signum();
            let toward = if elevation > 0.0 { -uphill } else { uphill };
            let probe = -h(x + toward * SWASH_PROBE_M);
            let level = amplitude * swash_reach_factor(-elevation, probe, amplitude);
            if elevation.abs() < level {
                // The resting shoreline of these profiles is at x = 0.
                far = far.max(x.abs());
            }
        }
        far
    }

    #[test]
    fn swash_reach_is_bounded_where_the_floor_flattens() {
        // A plain beach of slope 0.001: the edge travels the reach.
        let beach = swash_extent_m(|x| 0.001 * x);
        assert!((beach - SWASH_REACH_M).abs() < 1.0, "beach: {beach} m");
        // A steep coast: the 0.5 m cap, so less.
        let cliff = swash_extent_m(|x| 0.1 * x);
        assert!(cliff <= 5.5, "cliff: {cliff} m");
        // A shore that rises 3 cm, then stays flat for 280 m before the land climbs (and the
        // sea floor mirrors it): the one-texel slope reaches the climb, so without the probe
        // the plateau would flood, and the shelf drain, for about 230 m.
        let shelf = |x: f32| {
            0.03 * (x / 20.0).clamp(-1.0, 1.0) + 0.01 * x.signum() * (x.abs() - 300.0).max(0.0)
        };
        let flat = swash_extent_m(shelf);
        assert!(flat <= SWASH_PROBE_M, "flattening shore: {flat} m");
        // At the shoreline itself the whole level applies from either side.
        assert_eq!(swash_reach_factor(-0.01, 1.0, 0.5), 1.0);
        assert_eq!(swash_reach_factor(0.01, -1.0, 0.5), 1.0);
        // No shore within the probe: none.
        assert_eq!(swash_reach_factor(-0.01, -0.01, 0.5), 0.0);
        assert_eq!(swash_reach_factor(0.01, 0.01, 0.5), 0.0);
        // A flat floor (no amplitude) never divides by zero.
        assert!(swash_reach_factor(0.01, -0.01, 0.0).is_finite());
    }

    #[test]
    fn foam_band_stays_narrow_on_flat_coasts() {
        // Steep coasts keep the M2 band: FOAM_DEPTH_M thick.
        for slope in [FOAM_DEPTH_M / FOAM_WIDTH_M, 1.0, 2.0] {
            assert_eq!(foam_band_depth_m(slope), FOAM_DEPTH_M, "slope {slope}");
        }
        // Gentler ones: about FOAM_WIDTH_M wide on the ground, not kilometres.
        for slope in [0.005f32, 0.01, 0.03, 0.06, 0.1, 0.5] {
            let width = foam_band_depth_m(slope) / slope;
            assert!(
                (width - FOAM_WIDTH_M).abs() < 1e-3 * FOAM_WIDTH_M,
                "slope {slope}: {width} m"
            );
        }
        // A flat floor still has a band (no zero-width smoothstep in the shader).
        assert_eq!(foam_band_depth_m(0.0), FOAM_MIN_DEPTH_M);
        // Monotonic in the slope, so there is no seam where it changes.
        let mut last = 0.0;
        for i in 0..=2000 {
            let d = foam_band_depth_m(i as f32 * 1e-4);
            assert!(d >= last);
            last = d;
        }
        assert_eq!(
            wesl_const_f32(WATER_WESL, "FOAM_MIN_DEPTH_M"),
            FOAM_MIN_DEPTH_M
        );
        // The shader carries the same widths, and the band ends at its depth.
        assert!(has_code(
            WATER_WESL,
            "clamp(look.swash.w * floor_slope_m, FOAM_MIN_DEPTH_M, look.deep.w)"
        ));
    }

    #[test]
    fn swash_line_is_thin_at_any_slope() {
        // A couple of metres up close, on a gentle beach or a steep one: the owner's Bahia shot
        // (2026-12-08) had a band of blotches tens of metres wide.
        for slope in [0.005f32, 0.01, 0.05, 0.3, 1.0] {
            let depth = swash_line_depth_m(slope, 0.1);
            assert!(
                (depth / slope - SWASH_LINE_WIDTH_M).abs() < 1e-4,
                "slope {slope}: {} m",
                depth / slope
            );
        }
        // At least SWASH_LINE_PIXELS pixels wide farther off, so it neither aliases nor fades.
        for footprint in [0.5f32, 1.0, 4.0] {
            assert!(swash_line_width_m(footprint) >= SWASH_LINE_PIXELS * footprint);
        }
        assert_eq!(swash_line_width_m(0.0), SWASH_LINE_WIDTH_M);
        // A flat floor never gives a zero-width smoothstep.
        assert_eq!(swash_line_depth_m(0.0, 0.1), SWASH_LINE_MIN_DEPTH_M);
        for (name, value) in [
            ("SWASH_LINE_WIDTH_M", SWASH_LINE_WIDTH_M),
            ("SWASH_LINE_PIXELS", SWASH_LINE_PIXELS),
            ("SWASH_LINE_MIN_DEPTH_M", SWASH_LINE_MIN_DEPTH_M),
        ] {
            assert_eq!(wesl_const_f32(WATER_WESL, name), value, "{name}");
        }
        // The shader draws the line to this depth.
        assert!(has_code(
            WATER_WESL,
            "let line_width = max(SWASH_LINE_WIDTH_M, SWASH_LINE_PIXELS * footprint);"
        ));
        assert!(has_code(
            WATER_WESL,
            "let line_thickness = max(line_width * floor_slope_m, SWASH_LINE_MIN_DEPTH_M);"
        ));
    }

    #[test]
    fn waves_wesl_mirrors_the_swash_constants() {
        // Ruling R1: terrain.wesl imports `swash_amplitude_m` with no WaterLook, so the reach
        // and the cap live in waves.wesl and must match these.
        assert_eq!(wesl_const_f32(WAVES_WESL, "SWASH_REACH_M"), SWASH_REACH_M);
        assert_eq!(
            wesl_const_f32(WAVES_WESL, "SWASH_MAX_AMPLITUDE_M"),
            SWASH_MAX_AMPLITUDE_M
        );
        assert_eq!(wesl_const_f32(WAVES_WESL, "SWASH_PROBE_M"), SWASH_PROBE_M);
    }

    #[test]
    fn floor_gradient_differences_the_ground() {
        // As `timefly_core::terrain::swash::floor_gradient`: the ground (level less thickness),
        // not the thickness, whose level drops 64 m at the edge of an all-dry cell.
        assert!(has_code(
            WATER_WESL,
            "    let w = water_at(params, xz);\n    return w.level - w.thickness;"
        ));
        for axis in ["vec2<f32>(e, 0.0)", "vec2<f32>(0.0, e)"] {
            assert!(has_code(
                WATER_WESL,
                &format!("floor_at(params, xz + {axis}) - floor_at(params, xz - {axis})")
            ));
        }
        assert!(has_code(
            WATER_WESL,
            "return vec2<f32>(dx, dz) / (2.0 * e);"
        ));
        assert!(!has_code(WATER_WESL, "+ vec2<f32>(e, 0.0)).thickness"));
        // Over one step of the ground: a fine shore's, where it has a page.
        assert!(has_code(WATER_WESL, "    let e = floor_step(params, xz);"));
        assert!(has_code(
            WATER_WESL,
            "select(texel_step(params, xz), params.inner.y / SHORE_CELLS, fine)"
        ));
    }

    #[test]
    fn a_fine_shores_sea_stands_at_its_level() {
        // As `timefly_core::terrain::blended_water`: the sea at 0 m over the page's ground,
        // standing water whatever the texels round it hold.
        assert!(has_code(
            WATER_WESL,
            "w = WaterSample(0.0, -shore.y, RIBBON_NONE_M, vec2<f32>(0.0), w.tide, RIBBON_NONE_M, 1.0);"
        ));
        let cdlod = include_str!("../../timefly/assets/shaders/terrain_cdlod.wesl");
        assert_eq!(
            wesl_const_f32(cdlod, "SHORE_CELLS") as usize,
            timefly_core::region::fine_shore::SHORE_CELLS
        );
        assert!(has_code(cdlod, "const SHORE_NODES: u32 = 9u;"));
    }

    /// A cell whose texels are all dry still draws water where its fine shore's sea reaches in.
    #[test]
    fn the_water_mask_keeps_a_fine_shores_sea() {
        use timefly_core::region::{REGION_RES, REGION_SIZE_M};
        let texels = (REGION_RES * REGION_RES) as usize;
        let mut field = timefly_core::region::grid::Field::dry(
            REGION_RES,
            REGION_SIZE_M,
            vec![5.0; texels],
            vec![[0; 4]; texels],
        );
        let at = |t: u32| f64::from(t) * field.spacing_m() - REGION_SIZE_M / 2.0;
        let (x, z) = (at(510), at(620));
        let dry = FieldWaterMask::from_field(&field, &[]).query([x, z], [x + 100.0, z + 100.0]);
        assert!(dry.max_thick < MASK_DRY_M);
        field.set_shore(timefly_core::region::fine_shore::test_shore(510, 620));
        let wet = FieldWaterMask::from_field(&field, &[]).query([x, z], [x + 100.0, z + 100.0]);
        assert!(wet.max_thick > 0.0 && wet.min_thick < 0.0);
    }

    #[test]
    fn swell_is_resolved_where_displaced() {
        use timefly_core::terrain::{LodSettings, select_patches};
        // Ruling R2: the shortest displaced wavelength has at least SWELL_MIN_VERTICES vertices
        // per wavelength out to 600 m from the camera. The water rides the terrain's patches, so
        // its spacing is their quad, grown by the morph: checked at the morph's far end (k = 1).
        let shortest = SWELL_WAVELENGTHS_M.iter().copied().fold(f32::MAX, f32::min);
        assert_eq!(shortest, 100.0);
        let settings = LodSettings::region();
        let quad = settings.finest_quad_m() as f32;
        let mut checked = 0;
        // From skimming the water up to where the swell starts to fade. The patches coarsen
        // with the camera's height (the selection's distance is 3D), so "600 m from the camera"
        // is measured in 3D: at 1 km up, where the swell has faded out, a patch 600 m out
        // across the water is LOD 6.
        for agl in [0.5, 10.0, 100.0, SWELL_FADE_AGL_M[0]] {
            let camera = bevy::math::DVec3::new(0.0, f64::from(agl), 0.0);
            for p in select_patches(camera, 0.0, &settings) {
                // The patch's nearest point to the camera.
                let gap = |c: f64, lo: f64| (lo - c).max(c - (lo + p.size_m)).max(0.0);
                let near = gap(0.0, p.origin_m[0])
                    .hypot(gap(0.0, p.origin_m[1]))
                    .hypot(f64::from(agl)) as f32;
                if near > 600.0 {
                    continue;
                }
                let spacing = water_vertex_spacing_m(quad, p.lod, 1.0);
                assert!(
                    spacing * SWELL_MIN_VERTICES <= shortest,
                    "{agl} m up, LOD {} at {near} m: spacing {spacing}",
                    p.lod
                );
                for &l in &SWELL_WAVELENGTHS_M {
                    assert!(
                        swell_spacing_weight(spacing, l) > 0.9999,
                        "LOD {}, {l} m",
                        p.lod
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 50, "{checked} patches within 600 m");
        // A vertex's spacing is continuous across a LOD's edge: fully morphed, a LOD's vertices
        // are the next LOD's unmorphed ones.
        for lod in 0..settings.levels - 1 {
            assert_eq!(
                water_vertex_spacing_m(quad, lod, 1.0),
                water_vertex_spacing_m(quad, lod + 1, 0.0)
            );
        }
        // Farther out, a component is never drawn with fewer than three vertices a wavelength,
        // and the weight only falls as the spacing grows (no seam where it fades).
        for &l in &SWELL_WAVELENGTHS_M {
            let mut last = 1.0f32;
            for lod in 0..settings.levels {
                for k in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    let spacing = water_vertex_spacing_m(quad, lod, k);
                    let weight = swell_spacing_weight(spacing, l);
                    if weight > 0.0 {
                        assert!(spacing < l / 3.0, "{l} m at LOD {lod}, k {k}");
                    }
                    assert!(weight <= last, "{l} m at LOD {lod}, k {k}");
                    last = weight;
                }
            }
            assert_eq!(last, 0.0);
        }
        // The shader's spacing is the same.
        assert!(has_code(
            WATER_WESL,
            "let spacing = params.lattice.x * f32(inst.cells.w) * (1.0 + m.k);"
        ));
    }

    #[test]
    fn swell_follows_the_wind() {
        let wind = Vec2::new(0.6, -0.8);
        let waves = water_waves(wind);
        for (i, w) in waves.iter().enumerate() {
            let dir = w.truncate().truncate();
            assert!((dir.length() - 1.0).abs() < 1e-6, "wave {i}");
            let deg = dir.angle_to(wind).abs().to_degrees();
            let limit = if i < 3 { 25.0 } else { 40.0 };
            assert!(deg <= limit + 1e-3, "wave {i}: {deg} deg off the wind");
        }
        for i in 0..3 {
            assert_eq!(waves[i].z, SWELL_WAVELENGTHS_M[i]);
            assert_eq!(waves[i].w, SWELL_PERIODS_S[i]);
            assert_eq!(waves[i + 3].z, BAND_WAVELENGTHS_M[i]);
            assert_eq!(waves[i + 3].w, BAND_PERIODS_S[i]);
        }
    }

    /// A 3 x 3 region in the Red Sea.
    fn look_grid() -> RegionGrid {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::grid::{Field, RegionSpec};
        let field = |res: u32, size_m: f64| {
            Field::dry(
                res,
                size_m,
                vec![-10.0; (res * res) as usize],
                vec![[0; 4]; (res * res) as usize],
            )
        };
        RegionGrid {
            spec: RegionSpec {
                inner_res: 3,
                apron_res: 3,
                ..RegionSpec::new(geo_to_render(latlon_to_geo(20.0, 37.5)), YearsBp(0.0), 1)
            },
            inner: field(3, 300_000.0),
            apron: field(3, 2_400_000.0),
            boulders: Vec::new(),
        }
    }

    #[test]
    fn water_look_matches_its_wesl_mirror() {
        use timefly_core::region::wind::wind_axis;
        let grid = look_grid();
        let look = water_look(&grid);
        let wind = wind_axis(&grid.spec.frame()).0.as_vec2();
        assert!((look.wind.truncate().truncate() - wind).length() < 1e-6);
        assert_eq!(look.waves, water_waves(wind));
        assert_eq!(look.swell, Vec4::new(0.5, 500.0, 1000.0, 4.0));
        assert_eq!(look.swash, Vec4::new(8.0, 800.0, 3.0, 6.0));
        assert_eq!(look.bands, Vec4::new(0.02, 6000.0, 2.0, 10.0));
        // Task 8's rivers: the flow map, and the river tints with the silt's speeds.
        assert_eq!(look.flow, Vec4::new(2.0, 6.0, RAPID_FOAM, RAPID_SCROLL));
        let lin = |c: Color| Vec3::from_slice(&c.to_linear().to_f32_array()[..3]);
        assert_eq!(look.river_clear, lin(RIVER_CLEAR).extend(1.0));
        assert_eq!(look.river_silty, lin(RIVER_SILTY).extend(3.0));
        // Task 4's calm-from-altitude ramp.
        assert!(look.pull.y < look.pull.z);
        let names: Vec<String> = wesl_struct_fields(WATER_WESL, "WaterLook")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(
            names,
            [
                "shallow",
                "deep",
                "sky_zenith",
                "sky_horizon",
                "pull",
                "shallow_far",
                "swell",
                "swash",
                "wind",
                "bands",
                "flow",
                "river_clear",
                "river_silty",
                "waves",
                "basins"
            ]
        );
    }

    #[test]
    fn flow_period_divides_the_wrap() {
        assert_divides_wrap(FLOW_PERIOD_S);
        // Half a period apart, the second phase loops at the wrap too.
        assert_divides_wrap(FLOW_PERIOD_S / 2.0);
    }

    #[test]
    fn what_rides_the_swell_moves_with_its_crests() {
        let grid = look_grid();
        let swell = |t: f32| Swell::new(&grid, t, 20.0);
        let tallest = 3.0 * SWELL_AMPLITUDE_M;
        let (mut high, mut low) = (0.0f32, 0.0f32);
        for i in 0..2_000 {
            let at = DVec2::new(f64::from(i) * 7.3, f64::from(i) * -3.1);
            let y = swell(5.0).height_m(at, 60.0);
            assert!(y.abs() <= tallest + 1e-4, "{y}");
            (high, low) = (high.max(y), low.min(y));
            // All three come round together at the wrap.
            let later = swell(crate::art::TIME_WRAP_S + 5.0).height_m(at, 60.0);
            assert!((later - y).abs() < 2e-2, "{later} {y}");
            // None over a shoal, nor seen from far above.
            assert_eq!(swell(5.0).height_m(at, 1.0), 0.0);
            assert_eq!(Swell::new(&grid, 5.0, 1_500.0).height_m(at, 60.0), 0.0);
        }
        assert!(high > 0.7 * tallest && low < -0.7 * tallest, "{low} {high}");
        // The shader's own phase, by hand at the origin.
        let waves = water_waves(wind_axis(&grid.spec.frame()).0.as_vec2());
        let by_hand: f32 = waves[..3]
            .iter()
            .map(|w| (-std::f32::consts::TAU * (5.0 / w.w).fract()).sin())
            .sum();
        let y = swell(5.0).height_m(DVec2::ZERO, 60.0);
        assert!((y - SWELL_AMPLITUDE_M * by_hand).abs() < 1e-5);
    }

    #[test]
    fn the_two_flow_phases_never_fade_together() {
        let mut rng = 0x5EED_u64;
        let mut unit = || {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (rng >> 40) as f32 / (1u64 << 24) as f32
        };
        let mut resets = [0, 0];
        for _ in 0..1000 {
            let t = unit() * crate::art::TIME_WRAP_S;
            let jitter = 2.0 * unit() - 1.0;
            let w = flow_phase_weights(t, jitter);
            assert!(
                (w[0] + w[1] - 1.0).abs() < 1e-5,
                "t {t}, jitter {jitter}: {w:?}"
            );
            assert!(
                w[0].max(w[1]) >= 0.5 - 1e-6,
                "t {t}, jitter {jitter}: {w:?}"
            );
            assert!(w.iter().all(|w| (0.0..=1.0).contains(w)), "{w:?}");
            for k in 0..2 {
                resets[k] += usize::from(w[k] < 0.02);
            }
        }
        // Each phase fades out (where its offset jumps back) in its turn.
        assert!(resets.iter().all(|&r| r > 5), "{resets:?}");
        // A phase's weight is 0 exactly where its offset restarts.
        assert_eq!(flow_phase_weights(0.0, 0.0), [0.0, 1.0]);
        assert_eq!(flow_phase_weights(FLOW_PERIOD_S / 2.0, 0.0), [1.0, 0.0]);
    }

    #[test]
    fn rapids_decode_from_speed() {
        use timefly_core::hydrology::params::{RAPID_SPEED_BASE_MS, RAPID_SPEED_GAIN_MS};
        use timefly_worldgen::generate::rivers::rapid_from_speed;
        assert_eq!(
            wesl_const_f32(WATER_WESL, "RAPID_SPEED_BASE_MPS"),
            RAPID_SPEED_BASE_MS as f32
        );
        assert_eq!(
            wesl_const_f32(WATER_WESL, "RAPID_SPEED_GAIN_MPS"),
            RAPID_SPEED_GAIN_MS as f32
        );
        // Lowland rivers carry no white water; the steepest rapids are all white.
        assert_eq!(rapid_from_speed(1.0), 0.0);
        assert_eq!(rapid_from_speed(6.0), 1.0);
        assert_eq!(
            wesl_const_f32(WATER_WESL, "RAPID_NORMAL_GAIN"),
            RAPID_NORMAL_GAIN
        );
        // The shader reads the rapid from the flow's speed.
        assert!(has_code(
            WATER_WESL,
            "let speed = length(flow);\n        let rapid = rapid_from_speed(speed);"
        ));
    }

    #[test]
    fn river_tint_is_browner_when_slow() {
        let brown = |c: Color| {
            let c = c.to_linear();
            c.red - c.blue
        };
        assert_eq!(river_silt(0.3), 1.0);
        assert_eq!(river_silt(SILT_SPEED_MPS[0]), 1.0);
        assert_eq!(river_silt(SILT_SPEED_MPS[1]), 0.0);
        assert_eq!(river_silt(5.0), 0.0);
        for depth in [0.5, 2.0, 10.0, 30.0] {
            assert_eq!(
                river_tint(depth, 0.5).to_linear(),
                river_tint(depth, 0.0).to_linear()
            );
            let mut last = f32::MAX;
            for k in 0..=60 {
                let speed = k as f32 * 0.1;
                let b = brown(river_tint(depth, speed));
                assert!(b <= last + 1e-6, "{depth} m at {speed} m/s");
                last = b;
            }
            assert!(brown(river_tint(depth, 0.5)) > brown(river_tint(depth, 4.0)) + 0.05);
        }
        // Slow and shallow is the silty colour; fast and shallow the clear one.
        assert_eq!(river_tint(0.0, 0.5).to_linear(), RIVER_SILTY.to_linear());
        assert_eq!(river_tint(0.0, 4.0).to_linear(), RIVER_CLEAR.to_linear());
        // Clear water darkens with depth; silty water stays silty.
        assert!(river_tint(30.0, 4.0).luminance() < river_tint(1.0, 4.0).luminance());
        assert_eq!(river_tint(30.0, 0.5).to_linear(), RIVER_SILTY.to_linear());
        assert_eq!(
            wesl_const_f32(WATER_WESL, "RIBBON_NONE_M"),
            timefly_core::hydrology::params::RIBBON_NONE_M as f32
        );
    }

    /// Water-fit Task 6: thin water and silty rivers keep a floor of sky reflection, so a
    /// shallow edge or a brown lowland river never reads as bare ground from above; deep clear
    /// water and fast rivers keep the plain Fresnel reflection. The shader mirrors the rule.
    #[test]
    fn thin_water_and_silty_rivers_keep_a_sheen() {
        assert_eq!(water_sheen(0.0, 0.0), WATER_SHEEN_MIN);
        assert_eq!(water_sheen(WATER_SHEEN_DEPTH_M, 0.0), 0.0);
        assert_eq!(water_sheen(30.0, 0.0), 0.0);
        // A slow river at any depth; a fast one only where it is thin.
        assert_eq!(water_sheen(30.0, river_silt(0.5)), WATER_SHEEN_MIN);
        assert_eq!(water_sheen(30.0, river_silt(4.0)), 0.0);
        let mut last = f32::MAX;
        for k in 0..=40 {
            let s = water_sheen(k as f32 * 0.05, 0.0);
            assert!(s <= last && (0.0..=WATER_SHEEN_MIN).contains(&s), "{k}");
            last = s;
        }
        // It is a floor well above the Fresnel reflection seen from straight above.
        const { assert!(WATER_SHEEN_MIN > 4.0 * WATER_F0) };
        for name in ["WATER_SHEEN_MIN", "WATER_SHEEN_DEPTH_M"] {
            let rust = match name {
                "WATER_SHEEN_MIN" => WATER_SHEEN_MIN,
                _ => WATER_SHEEN_DEPTH_M,
            };
            assert_eq!(wesl_const_f32(WATER_WESL, name), rust, "{name}");
        }
        for line in [
            "    let plume = 0.72 * tide_plume(w.tide) * (1.0 - river_w);",
            "    let sheen = water_sheen(water, plume + river_w * river_silt(own_speed(w)));\n    let reflection = mix(max(fresnel, sheen), 1.0, current);",
            "    let silt = river_silt(speed_mps);",
        ] {
            assert!(has_code(WATER_WESL, line), "water.wesl lacks {line:?}");
        }
    }

    /// A river's tidal mouth flows as a river does and does not lap: where the tide's current
    /// reaches, the swash, the swell, the lake ripple and the shore's foam all give way to the
    /// river's flowing ripples, carried downstream along the tide at TIDE_FLOW_MPS. Its plume
    /// still tints it. The current and plume split as `terrain::estuaries` packs them.
    #[test]
    fn tidal_mouths_flow_instead_of_lapping() {
        assert_eq!(wesl_const_f32(WATER_WESL, "TIDE_FLOW_MPS"), TIDE_FLOW_MPS);
        // Slow enough that it never breaks white, fast enough to read as moving.
        assert_eq!(
            timefly_worldgen::generate::rivers::rapid_from_speed(TIDE_FLOW_MPS),
            0.0
        );
        const { assert!(TIDE_FLOW_MPS >= 0.3) };
        let east = Vec2::X;
        assert_eq!(tide_current(Vec2::ZERO), 0.0);
        assert_eq!(tide_current(east * 0.5), 1.0);
        assert_eq!(tide_current(east * 2.0), 1.0);
        assert_eq!(tide_plume(east), 0.0);
        assert_eq!(tide_plume(east * 1.5), 0.5);
        assert_eq!(tide_plume(east * 2.0), 1.0);
        for k in 0..=40 {
            let v = east * (k as f32 * 0.05);
            assert!((0.0..=1.0).contains(&tide_current(v)) && (0.0..=1.0).contains(&tide_plume(v)));
        }
        for line in [
            "fn tide_current(tide: vec2<f32>) -> f32 {\n    return smoothstep(0.0, 0.5, min(length(tide), 1.0));\n}",
            "fn tide_plume(tide: vec2<f32>) -> f32 {\n    return clamp(length(tide) - 1.0, 0.0, 1.0);\n}",
            "let tide_w = select(tide_current(w.tide), 0.0, river);\n    let flowing = max(river_w, tide_w);",
            "let flow = select(w.tide / max(length(w.tide), 1e-6) * TIDE_FLOW_MPS, w.flow, river);",
            // The swash and the shore's foam give way to running water.
            "level = swash_level_at(params, xz, depth, gradient, floor_slope_m, amplitude, flowing, t);",
            "* (1.0 - river_w);",
            ") * w25 * (1.0 - flowing);",
            "lake_tilt = (ripple - wave_slope * calm) * (1.0 - flowing);",
            // The flow map runs on the tide.
            "if flowing > 0.0 && !drop {\n        let speed = length(flow);",
            "let reach = flow * look.flow.x * (1.0 + look.flow.w * rapid);",
            // The vertex stage neither swells nor swashes a tidal channel.
            "* (1.0 - tide_current(w.tide));",
            "swash_amplitude_m(slope), tide_current(w.tide),",
        ] {
            assert!(has_code(WATER_WESL, line), "water.wesl lacks {line:?}");
        }
    }

    /// `const NAME: vec3<f32> = vec3<f32>(r, g, b);` in a WESL source.
    fn wesl_const_vec3(src: &str, name: &str) -> Vec3 {
        let decl = format!("const {name}: vec3<f32> = vec3<f32>(");
        let start = src.find(&decl).unwrap_or_else(|| panic!("const {name}")) + decl.len();
        let end = start + src[start..].find(')').unwrap();
        let v: Vec<f32> = src[start..end]
            .split(',')
            .map(|c| c.trim().parse().unwrap())
            .collect();
        Vec3::from_slice(&v)
    }

    #[test]
    fn a_lagoon_citys_painted_canals_look_like_the_water_they_run_into() {
        const TERRAIN_WESL: &str = include_str!("../../timefly/assets/shaders/terrain.wesl");
        const GROUND_WESL: &str = include_str!("../../timefly/assets/shaders/ground.wesl");
        // Venice's dug Grand Canal is 3 m deep.
        let real = Vec3::from_slice(&water_tint(3.0).to_linear().to_f32_array()[..3]);
        let painted = wesl_const_vec3(TERRAIN_WESL, "LAGOON_WATER");
        assert!(
            (real - painted).abs().max_element() < 2e-3,
            "{real} {painted}"
        );
        assert_eq!(
            wesl_const_f32(GROUND_WESL, "WATER_ROUGHNESS"),
            WATER_ROUGHNESS
        );
        let reflectance = wesl_const_f32(GROUND_WESL, "WATER_REFLECTANCE");
        assert!((reflectance - (WATER_F0 / 0.16).sqrt()).abs() < 1e-4);
    }

    #[test]
    fn white_water_matches_its_wesl_mirror() {
        let want = Vec3::from_slice(&WHITE_WATER.to_linear().to_f32_array()[..3]);
        let got = wesl_const_vec3(WATER_WESL, "WHITE_WATER");
        assert!((got - want).abs().max_element() < 5e-4, "{got} vs {want}");
    }

    /// Task 11c's white water: its constants mirrored in `water.wesl`, the wavelength rule, and
    /// the rapids-only gate (lakes, the sea and slow rivers run none of it).
    #[test]
    fn white_water_constants_match_their_wesl_mirrors() {
        for (name, value) in [
            ("GRAVITY_MPS2", GRAVITY_MPS2),
            ("STANDING_WAVE_SLOPE", STANDING_WAVE_SLOPE),
            ("STANDING_WAVE_CELL_M", STANDING_WAVE_CELL_M),
            ("STREAK_STRETCH", STREAK_STRETCH),
            ("STREAK_DIRECTIONS", STREAK_DIRECTIONS),
            ("STREAK_CONTRAST", STREAK_CONTRAST),
            ("CREST_WARP", CREST_WARP),
            ("CREST_NOISE_M", CREST_NOISE_M),
            ("CREST_WAVE_FLOOR", CREST_WAVE_FLOOR),
        ] {
            assert_eq!(wesl_const_f32(WATER_WESL, name), value, "{name}");
        }
        assert!(has_code(
            WATER_WESL,
            "let lambda = TAU * speed * speed / GRAVITY_MPS2;"
        ));
        // The hydraulic wavelength: 5.8 m at the rapids' 3 m/s, 23 m at 6 m/s, which the cells
        // must hold.
        assert!((standing_wavelength_m(3.0) - 5.765).abs() < 0.01);
        assert!((standing_wavelength_m(6.0) - 23.06).abs() < 0.01);
        assert!(STANDING_WAVE_CELL_M >= standing_wavelength_m(6.0));
        // Only rivers in rapids: the block sits inside the river branch, gated on the rapid,
        // and scales by river_w; the standing waves are sampled at xz (they stay put) while the
        // streaks ride the flow map's x0 and x1.
        let fragment = compact(WATER_WESL);
        let block = fragment
            .split_once("ifflowing>0.0&&!drop{")
            .unwrap()
            .1
            .split_once("ifrapid>0.0{")
            .unwrap()
            .1
            .split_once("lettilt=rel")
            .unwrap()
            .0;
        assert!(has_code(
            block,
            "let waves = standing_waves(xz, dir, lambda, crest_warp(xz));"
        ));
        assert!(has_code(block, "let crests = crest_patch(xz);"));
        assert!(has_code(
            block,
            "let n0 = streaks(x0, dir, s, footprint, t);"
        ));
        assert!(has_code(
            block,
            "let n1 = streaks(x1, dir, s, footprint, t);"
        ));
        assert!(has_code(block, "* river_w);"));
        assert!(has_code(
            block,
            "white = look.flow.z * white_water_foam(rapid, waves.x, crests, n, flicker, ww)"
        ));
        assert!(has_code(block, "let flicker = crest_flicker(xz, t);"));
        assert!(has_code(
            block,
            "white = look.flow.z * (rapid * FOAM_MEAN) * river_w;"
        ));
    }

    /// Fix rounds 1, 4 and 5: foam streaked along the flow on the standing waves' crests, more
    /// where their patches are strong, only where their flicker stands, none in their troughs
    /// whatever the streaks do, soft (it ramps over a wide band of the streaks), and the mean
    /// where unresolved.
    #[test]
    fn white_water_foams_on_crests_not_troughs() {
        let streak_max = STREAK_CONTRAST * 0.88;
        for k in 0..=40 {
            let streak = -streak_max + 2.0 * streak_max * k as f32 / 40.0;
            for patch in [0.0, 0.5, 1.0] {
                assert_eq!(
                    white_water_foam(1.0, -1.0, patch, streak, 1.0, 1.0),
                    0.0,
                    "a trough, streak {streak}"
                );
                assert!(
                    white_water_foam(1.0, 1.0, 0.0, streak, 1.0, 1.0)
                        <= white_water_foam(1.0, 1.0, 1.0, streak, 1.0, 1.0),
                    "a weaker patch, less foam, streak {streak}"
                );
                assert_eq!(
                    white_water_foam(1.0, 1.0, patch, streak, 0.0, 1.0),
                    0.0,
                    "flickered off, streak {streak}"
                );
            }
        }
        assert!(
            white_water_foam(1.0, 1.0, 1.0, 0.5, 1.0, 1.0) > 0.9,
            "a crest, a bright streak"
        );
        assert!(
            white_water_foam(1.0, 1.0, 1.0, -0.4, 1.0, 1.0) < 0.05,
            "a crest, a dark streak"
        );
        // Soft: from 10% to 90% white over at least 0.3 of the streak noise (round 4's crest
        // foam did it over 0.19).
        let at = |s: f32| white_water_foam(1.0, 1.0, 1.0, s, 1.0, 1.0);
        let (mut lo, mut hi) = (None, None);
        for k in 0..=200 {
            let st = -0.5 + k as f32 * 0.01;
            if lo.is_none() && at(st) >= 0.1 {
                lo = Some(st);
            }
            if hi.is_none() && at(st) >= 0.9 {
                hi = Some(st);
            }
        }
        assert!(hi.unwrap() - lo.unwrap() >= 0.3, "{lo:?} to {hi:?}");
        assert_eq!(
            white_water_foam(0.0, 1.0, 1.0, 0.5, 1.0, 1.0),
            0.0,
            "no rapid, no foam"
        );
        assert_eq!(
            white_water_foam(1.0, -1.0, 1.0, 0.0, 1.0, 0.0),
            FOAM_MEAN,
            "unresolved: the mean"
        );
        assert_eq!(wesl_const_f32(WATER_WESL, "FOAM_MEAN"), FOAM_MEAN);
        assert_eq!(
            wesl_const_f32(WATER_WESL, "CREST_FLICKER_M"),
            CREST_FLICKER_M
        );
        assert_eq!(
            wesl_const_f32(WATER_WESL, "CREST_FLICKER_RATE"),
            CREST_FLICKER_RATE
        );
        for (name, band) in [
            ("FOAM_CREST_BAND", FOAM_CREST_BAND),
            ("CREST_PATCH_BAND", CREST_PATCH_BAND),
        ] {
            assert!(has_code(
                WATER_WESL,
                &format!(
                    "const {name}: vec2<f32> = vec2<f32>({:?}, {:?});",
                    band[0], band[1]
                )
            ));
        }
    }

    /// Fix round 5: the crests' foam flickers with time while the crests stay put. At a fixed
    /// point the flicker swings over seconds (its mean over time near its mean over space), and
    /// the standing waves take no time at all.
    /// Bevy wraps `globals.time` every hour: the crests' flicker must not jump there.
    #[test]
    fn crest_flicker_is_continuous_across_the_time_wrap() {
        assert_divides_wrap(CREST_FLICKER_PERIOD_S);
        assert_eq!(
            wesl_const_f32(WATER_WESL, "CREST_FLICKER_PERIOD_S"),
            CREST_FLICKER_PERIOD_S
        );
        let (before, after) = (crate::art::TIME_WRAP_S - 0.005, 0.005);
        for k in 0..200 {
            let xz = Vec2::new(151_234.0 + 3.7 * k as f32, -87_321.0 + 2.9 * k as f32);
            let jump = (crest_flicker(xz, before) - crest_flicker(xz, after)).abs();
            assert!(jump < 0.03, "{xz}: flicker jumps {jump}");
        }
    }

    #[test]
    fn crest_foam_flickers_while_the_crests_stay() {
        let mut spread = 0.0f32;
        for k in 0..20 {
            let xz = Vec2::new(151_234.0 + 13.0 * k as f32, -87_321.0 + 7.0 * k as f32);
            let v: Vec<f32> = (0..60).map(|i| crest_flicker(xz, i as f32 * 0.1)).collect();
            let (lo, hi) = v
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)));
            spread += (hi - lo) / 20.0;
        }
        println!("flicker swings {spread:.2} over 6 s on average");
        assert!(spread > 0.2, "{spread}");
    }

    /// The crests' foam over a stretch of a full rapid at `speed_mps` flowing along `dir`, sampled
    /// every `step_m` over `n × n` points from `origin`, with normally spread streaks (σ = 0.25 ×
    /// contrast, by the logistic quantile of a hash): the mean foam weight and the share of
    /// points over half white.
    fn crest_cover(origin: Vec2, dir: Vec2, speed_mps: f32, step_m: f32, n: u32) -> (f32, f32) {
        let lambda = standing_wavelength_m(speed_mps);
        let (mut sum, mut white) = (0.0, 0);
        for i in 0..n {
            for j in 0..n {
                let xz = origin + Vec2::new(i as f32, j as f32) * step_m;
                let h = timefly_core::region::noise::hash3([i as i32, j as i32, 7], 31);
                let u = ((h >> 8) as f32 + 0.5) / 16_777_216.0;
                let streak = 0.25 * STREAK_CONTRAST * (u / (1.0 - u)).ln() / 1.702;
                let crest = standing_waves(xz, dir, lambda, crest_warp(xz)).x;
                let t = (i * 7 + j * 13) as f32 * 0.37;
                let f = white_water_foam(
                    1.0,
                    crest,
                    crest_patch(xz),
                    streak,
                    crest_flicker(xz, t),
                    1.0,
                );
                sum += f;
                white += usize::from(f > 0.5);
            }
        }
        let count = (n * n) as f32;
        (sum / count, white as f32 / count)
    }

    /// Fix round 4: away from the rocks the crests' foam covers well under a tenth of a full
    /// rapid, and its mean is the unresolved mean (so a distant rapid isn't brighter or darker
    /// than a near one), at the rapids' speeds and in two directions.
    #[test]
    fn background_crest_foam_stays_under_its_cap() {
        let mut means = Vec::new();
        for (speed, dir) in [(3.5, Vec2::X), (6.0, Vec2::new(0.6, -0.8))] {
            let (mean, white) = crest_cover(Vec2::new(151_234.0, -87_321.0), dir, speed, 0.7, 500);
            println!("{speed} m/s: mean foam {mean:.3}, {white:.3} over half white");
            assert!(white < 0.07, "{speed} m/s: {white} white");
            means.push(mean);
        }
        let mean = means.iter().sum::<f32>() / means.len() as f32;
        assert!(
            (mean + FOAM_ROCK_SHARE - FOAM_MEAN).abs() < 0.02,
            "near {mean} and the rocks' {FOAM_ROCK_SHARE}, far {FOAM_MEAN}"
        );
    }

    /// Fix round 4: the crests are not a ladder. The crests' strength (the waves' height times
    /// their patch, which the foam thresholds) one wavelength along the flow is weakly
    /// correlated with itself (a regular train correlates fully), and so is it a crest spacing
    /// across the flow (a crest running straight across the river would correlate fully); the
    /// waves without the warp and the patches are the ladder the owner saw.
    #[test]
    fn the_crests_are_not_a_ladder() {
        let speed = 6.0;
        let lambda = standing_wavelength_m(speed);
        let dir = Vec2::X;
        let step = lambda / 16.0;
        let signal = |xz: Vec2, irregular: bool| {
            let (warp, patch) = if irregular {
                (crest_warp(xz), crest_patch(xz))
            } else {
                (0.0, 1.0)
            };
            standing_waves(xz, dir, lambda, warp).x * patch
        };
        // The correlation of the signal with itself `lag` samples on, along `axis`, over lines.
        let correlation = |axis: Vec2, irregular: bool| {
            let mut v: Vec<(f32, f32)> = Vec::new();
            for line in 0..40 {
                let start = Vec2::new(53_117.0, -20_011.0) + axis.perp() * (37.0 * line as f32);
                for k in 0..400 {
                    let a = start + axis * (step * k as f32);
                    v.push((signal(a, irregular), signal(a + axis * lambda, irregular)));
                }
            }
            let n = v.len() as f32;
            let (ma, mb) = v
                .iter()
                .fold((0.0, 0.0), |(x, y), &(a, b)| (x + a / n, y + b / n));
            let (mut c, mut va, mut vb) = (0.0, 0.0, 0.0);
            for &(a, b) in &v {
                c += (a - ma) * (b - mb);
                va += (a - ma) * (a - ma);
                vb += (b - mb) * (b - mb);
            }
            c / (va * vb).sqrt()
        };
        let along = (correlation(dir, false), correlation(dir, true));
        let across = (
            correlation(dir.perp(), false),
            correlation(dir.perp(), true),
        );
        println!("one wavelength on: along {along:?}, across {across:?} (ladder, now)");
        // The ladder's own cells (32 m, each with its own phase) already decorrelate it to
        // about 0.45; the warp and the patches take it under 0.1.
        assert!(
            along.0 > 0.4 && across.0 > 0.4,
            "the ladder: {along:?} {across:?}"
        );
        assert!(along.1 < 0.15, "along the flow: {}", along.1);
        assert!(across.1 < 0.15, "across the flow: {}", across.1);
    }

    /// No shader names a value with one of WGSL's reserved words (fix round 4: a parameter
    /// called `patch` failed every water pipeline at run time, and no test compiles the shaders
    /// with their imports). Checks every `let`, `var` and `const` and every function parameter
    /// in `assets/shaders`.
    #[test]
    fn shaders_name_nothing_with_a_reserved_word() {
        const RESERVED: &[&str] = &[
            "NULL",
            "Self",
            "abstract",
            "active",
            "alignas",
            "alignof",
            "as",
            "asm",
            "asm_fragment",
            "async",
            "attribute",
            "auto",
            "await",
            "become",
            "binding_array",
            "cast",
            "catch",
            "class",
            "co_await",
            "co_return",
            "co_yield",
            "coherent",
            "column_major",
            "common",
            "compile",
            "compile_fragment",
            "concept",
            "const_cast",
            "consteval",
            "constexpr",
            "constinit",
            "crate",
            "debugger",
            "decltype",
            "delete",
            "demote",
            "demote_to_helper",
            "do",
            "dynamic_cast",
            "enum",
            "explicit",
            "export",
            "extends",
            "extern",
            "external",
            "fallthrough",
            "filter",
            "final",
            "finally",
            "friend",
            "from",
            "fxgroup",
            "get",
            "goto",
            "groupshared",
            "highp",
            "impl",
            "implements",
            "import",
            "inline",
            "instanceof",
            "interface",
            "layout",
            "lowp",
            "macro",
            "macro_rules",
            "match",
            "mediump",
            "meta",
            "mod",
            "module",
            "move",
            "mut",
            "mutable",
            "namespace",
            "new",
            "nil",
            "noexcept",
            "noinline",
            "nointerpolation",
            "noperspective",
            "null",
            "nullptr",
            "of",
            "operator",
            "package",
            "packoffset",
            "partition",
            "pass",
            "patch",
            "pixelfragment",
            "precise",
            "precision",
            "premerge",
            "priv",
            "protected",
            "pub",
            "public",
            "readonly",
            "ref",
            "regardless",
            "register",
            "reinterpret_cast",
            "require",
            "resource",
            "restrict",
            "self",
            "set",
            "shared",
            "sizeof",
            "smooth",
            "snorm",
            "static",
            "static_assert",
            "static_cast",
            "std",
            "subroutine",
            "super",
            "target",
            "template",
            "this",
            "thread_local",
            "throw",
            "trait",
            "try",
            "type",
            "typedef",
            "typeid",
            "typename",
            "typeof",
            "union",
            "unless",
            "unorm",
            "unsafe",
            "unsized",
            "use",
            "using",
            "varying",
            "virtual",
            "volatile",
            "wgsl",
            "where",
            "with",
            "writeonly",
            "yield",
        ];
        let ident = |t: &str| -> String {
            t.trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect()
        };
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../timefly/assets/shaders");
        let mut checked = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "wesl") {
                continue;
            }
            let src = std::fs::read_to_string(&path).unwrap();
            for (n, line) in src.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                let mut names = Vec::new();
                for kw in ["let ", "var ", "const "] {
                    for (i, _) in code.match_indices(kw) {
                        let before = code[..i].chars().last();
                        if before.is_none_or(|c| !(c.is_alphanumeric() || c == '_')) {
                            let rest = &code[i + kw.len()..];
                            // `var<uniform> name`: skip the address space.
                            let rest = rest
                                .split_once('>')
                                .map_or(rest, |(a, b)| if a.starts_with('<') { b } else { rest });
                            names.push(ident(rest));
                        }
                    }
                }
                if let Some(sig) = code.trim_start().strip_prefix("fn ")
                    && let Some((_, params)) = sig.split_once('(')
                {
                    for p in params.split(',').filter(|p| p.contains(':')) {
                        names.push(ident(p.split(':').next().unwrap()));
                    }
                }
                for name in names.into_iter().filter(|n| !n.is_empty()) {
                    checked += 1;
                    assert!(
                        !RESERVED.contains(&name.as_str()),
                        "{}:{}: `{name}` is a WGSL reserved word",
                        path.display(),
                        n + 1
                    );
                }
            }
        }
        assert!(checked > 500, "{checked} names");
    }

    /// The water is drawn after the opaque terrain (the alpha-mask phase, with a cutoff no
    /// fragment fails) so the depth test rejects its fragments under the ground before they
    /// shade (review fix round 1), and it culls back faces as an opaque surface should.
    #[test]
    fn the_water_draws_after_the_terrain() {
        let m = water_material(
            &Handle::default(),
            &Handle::default(),
            &Handle::default(),
            &Handle::default(),
            water_look(&look_grid()),
        );
        assert_eq!(m.base.alpha_mode, AlphaMode::Mask(0.0));
        assert_eq!(
            m.base.cull_mode,
            Some(bevy::render::render_resource::Face::Back)
        );
        assert!(!m.base.double_sided);
        // The terrain stays opaque, so it is drawn first.
        assert_eq!(StandardMaterial::default().alpha_mode, AlphaMode::Opaque);
        // The see-through shallows come after both, the same but for their flag.
        let shoals = shoal_material(&m);
        assert_eq!(shoals.base.alpha_mode, AlphaMode::Blend);
        let [solid, clear] = [&m, &shoals].map(|m| m.extension.look.shallow_far);
        assert_eq!((solid.w, clear.w), (0.0, 1.0));
        assert_eq!(solid.truncate(), clear.truncate());
    }

    /// The owner's rule (2026-12-24): water under half a metre lets its bed show, less and less
    /// with depth and with no step on the way, up to the solid water. Mud hides more of it.
    #[test]
    fn the_shallows_thicken_with_depth_into_solid_water() {
        for silt in [0.0, 0.4, 1.0] {
            let mut last = shoal_opacity(0.0, silt);
            assert_eq!(last, SHOAL_CLEAREST);
            for cm in 1..=50 {
                let now = shoal_opacity(cm as f32 / 100.0, silt);
                assert!((0.0..0.09).contains(&(now - last)), "{cm} cm: {last} {now}");
                assert!(now >= shoal_opacity(cm as f32 / 100.0, 0.0));
                last = now;
            }
            assert_eq!((last, shoal_opacity(3.0, silt)), (1.0, 1.0));
        }
        assert!(shoal_opacity(0.15, 0.0) < 0.35);
    }

    /// `water.wesl` draws them by the same numbers.
    #[test]
    fn the_shader_splits_the_water_as_the_shell_does() {
        let wesl = include_str!("../../timefly/assets/shaders/water.wesl");
        for (name, value) in [
            ("SHOAL_DEPTH_M", SHOAL_DEPTH_M),
            ("SHOAL_CLEAREST", SHOAL_CLEAREST),
            ("SHOAL_SILT", SHOAL_SILT),
            ("SHOAL_SILT_DEPTH_M", SHOAL_SILT_DEPTH_M),
            ("SHOAL_PULL", SHOAL_PULL),
        ] {
            let line = format!("const {name}: f32 = {value};");
            assert!(wesl.contains(&line), "{line}");
        }
    }

    /// Near the eye the water wins depth ties by a share of the distance, not a metre: a plant
    /// standing in front of a river from the chase camera's 1.6 m isn't drawn under it (the
    /// owner's bug shot of 2026-12-03: a river's head drawn over the shrubs in its path). From
    /// 50 m on the pull is what it was.
    #[test]
    fn the_depth_pull_shrinks_near_the_eye() {
        const SCATTER_WESL: &str = include_str!("../../timefly/assets/shaders/scatter.wesl");
        assert_eq!(
            wesl_const_f32(WATER_WESL, "WATER_NEAR_PULL"),
            WATER_NEAR_PULL
        );
        assert_eq!(
            wesl_const_f32(SCATTER_WESL, "WATER_NEAR_PULL"),
            WATER_NEAR_PULL
        );
        let constant = "let constant = min(look.pull.x, WATER_NEAR_PULL * distance);";
        assert!(has_code(WATER_WESL, constant));
        assert!(has_code(
            WATER_WESL,
            "let pull = min((constant + look.sky_horizon.w * distance) * wet, 0.5 * distance) * share;"
        ));
        // The solid water's whole, the see-through shallows' short of it.
        assert!(has_code(
            WATER_WESL,
            "let share = select(1.0, SHOAL_PULL, draws_shoals());"
        ));
        const { assert!(SHOAL_PULL < 1.0) };
        // Rocks above the waterline take the water's own pull, so the water never hides them.
        assert!(has_code(SCATTER_WESL, constant));
        assert!(has_code(
            SCATTER_WESL,
            "let pull = min(constant + look.pull.y * distance + extra, 0.5 * distance) * above;"
        ));
        // The foam collars never take less than their own pull.
        assert!(has_code(
            SCATTER_WESL,
            "let extra = look.pull.w + COLLAR_NEAR_PULL_M * rides;"
        ));
        // A grass blade or shrub a few centimetres to tens of centimetres in front of the water.
        for (distance, gap) in [(1.0f32, 0.05f32), (3.0, 0.1), (10.0, 0.3), (20.0, 0.5)] {
            let pull = water_pull_m(distance, 1.0);
            assert!(pull < gap, "{distance} m: the water jumps {pull} m");
            assert!(pull > 0.0);
        }
        // Further out, the pull is unchanged: the constant metre plus the share of the distance.
        for distance in [50.0f32, 500.0, 50_000.0] {
            let old = (WATER_PULL_M + WATER_DEPTH_PULL * distance).min(0.5 * distance);
            assert_eq!(water_pull_m(distance, 1.0), old);
        }
        // The pull never decreases with distance, and dry ground takes none.
        let mut last = 0.0;
        for k in 0..2000 {
            let d = k as f32 * 0.1;
            let p = water_pull_m(d, 1.0);
            assert!(p >= last, "{d} m");
            last = p;
            assert_eq!(water_pull_m(d, 0.0), 0.0);
        }
    }

    /// Dry vertices sit `DRY_SINK_M` under the ground, unpulled, so the terrain hides the mesh
    /// over dry land; near water the mesh never dips under the water's level (review fix round 1).
    #[test]
    fn dry_vertices_sink_under_the_ground() {
        assert_eq!(wesl_const_f32(WATER_WESL, "DRY_SINK_M"), DRY_SINK_M);
        assert!(has_code(
            WATER_WESL,
            "let level = max(w.level, w.level - w.thickness - DRY_SINK_M);"
        ));
        assert!(has_code(
            WATER_WESL,
            "let wet = smoothstep(-DRY_SINK_M, 0.0, w.thickness);"
        ));
        assert!(has_code(WATER_WESL, "* wet, 0.5 * distance) * share;"));
        // The rule, modelled: water level `l`, ground `l − t`.
        let surface = |l: f32, t: f32| l.max(l - t - DRY_SINK_M);
        // Wet: at the level. A bank lower than the sink: at the level. A higher bank: sunk, yet
        // still above the water beside it.
        assert_eq!(surface(10.0, 2.0), 10.0);
        assert_eq!(surface(10.0, -0.5 * DRY_SINK_M), 10.0);
        assert_eq!(surface(10.0, -20.0), 30.0 - DRY_SINK_M);
        for t in [-1000.0f32, -64.0, -5.0, -4.0, -1.0, 0.0, 3.0] {
            let y = surface(10.0, t);
            assert!(y >= 10.0, "{t}: under the water");
            assert!(y <= (10.0 - t).max(10.0), "{t}: over the ground");
        }
    }

    /// The sea bound the terrain's two height textures; the water binds the two water textures
    /// in their place, and no height texture (Task 7: word 1 carries `level − h`).
    #[test]
    fn the_water_binds_no_more_textures_than_before() {
        use crate::gpu_table::Table;
        use bevy::reflect::structs::Struct;
        let ext = WaterExtension {
            patches: Table::default(),
            inner_water: Handle::default(),
            apron_water: Handle::default(),
            look: water_look(&look_grid()),
            volcanic_features: Table::default(),
        };
        let images: Vec<&str> = (0..ext.field_len())
            .filter(|&i| {
                ext.field_at(i)
                    .and_then(|f| f.try_downcast_ref::<Handle<Image>>())
                    .is_some()
            })
            .map(|i| ext.name_at(i).unwrap())
            .collect();
        assert_eq!(images, ["inner_water", "apron_water"]);
        let bindings = compact(WATER_WESL);
        let textures: Vec<&str> = bindings
            .split(';')
            .filter(|l| l.contains("@group(") && l.contains(":texture_"))
            .collect();
        assert_eq!(textures.len(), 2, "{textures:?}");
        assert!(
            textures.iter().all(|l| l.contains("texture_2d<u32>")),
            "{textures:?}"
        );
    }

    /// The owner's bouncing rivers (2026-12-01): a mesh centred on the camera slid its vertices
    /// over the water fields as the fly moved, so the surface between them, and the river read at
    /// each fragment's point on it, moved with the camera. The water rides the terrain's own
    /// patches instead: each vertex is a terrain vertex, morphed as the terrain's is, and reads
    /// the fields at its whole cells (as `vertex_height` does), so it is anchored to the world.
    #[test]
    fn the_water_rides_the_terrains_patches() {
        let vertex = WATER_WESL
            .split("@vertex")
            .nth(1)
            .and_then(|v| v.split("@fragment").next())
            .expect("the vertex stage");
        for line in [
            "let tag = get_tag(in.instance_index);",
            "let inst = terrain_patch(tag);",
            "let grid_index = grid_index_of(in.position, params);",
            "let m = cdlod_morph(grid_index, inst, params);",
            "bounded = river_surface(inner_water, params, m.cell, inst.cells.z, level, ground);",
            "let rel = m.xz - params.camera.xz;",
            "let local = cell_local(params, m.cell, m.slide);",
            "let surface = vec3<f32>(m.xz.x, bounded + swell + swash - drop, m.xz.y);",
        ] {
            assert!(has_code(vertex, line), "missing: {line}");
        }
        // Nothing places a vertex from the camera.
        assert!(!has_code(vertex, "params.camera.xz +"), "{vertex}");
        assert!(!has_code(WATER_WESL, "look.mesh"));
        // `cell_local` is `vertex_height`'s region-local position, from whole cells.
        let cdlod = include_str!("../../timefly/assets/shaders/terrain_cdlod.wesl");
        assert!(has_code(
            cdlod,
            "fn cell_local(params: TerrainParams, cell: vec2<u32>, slide: vec2<f32>) -> vec2<f32> {"
        ));
        assert!(has_code(cdlod, "let xz = cell_local(params, cell, slide);"));
    }

    #[test]
    fn water_depth_tint_is_monotonic() {
        let lum = |d: f32| water_tint(d).luminance();
        assert_eq!(water_tint(0.0).to_linear(), WATER_SHALLOW.to_linear());
        let mut last = lum(0.0);
        for step in 1..=400 {
            let d = step as f32 * 0.5;
            let l = lum(d);
            assert!(l < last, "{d} m: {l} not darker than {last}");
            last = l;
        }
        // Most of the way to the deep colour by 200 m, and never past it.
        let deep = WATER_DEEP.luminance();
        assert!(lum(200.0) - deep < 0.01 * (lum(0.0) - deep));
        assert!(lum(10_000.0) >= deep - 1e-6);
        // Negative depth (land above the plane) clamps to the shore colour.
        assert_eq!(water_tint(-5.0).to_linear(), WATER_SHALLOW.to_linear());
    }

    #[test]
    fn water_patch_mask_culls_dry_land_and_deep_ocean_shoals() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::RenderDir;
        use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
        let make = |elev: f32, water: f32| {
            let res = 16u32;
            let n = (res * res) as usize;
            let mut inner = Field::dry(res, 16_000.0, vec![elev; n], vec![[0; 4]; n]);
            let mut apron = Field::dry(res, 160_000.0, vec![elev; n], vec![[0; 4]; n]);
            inner.water_level_m_mut().fill(water);
            apron.water_level_m_mut().fill(water);
            RegionGrid {
                spec: RegionSpec::new(RenderDir(bevy::math::DVec3::Y), YearsBp(0.0), 0),
                inner,
                apron,
                boulders: Vec::new(),
            }
        };
        // Dry land: neither solid nor shoal draws.
        let dry = WaterPatchMask::from_grid(&make(200.0, 200.0 - 64.0));
        assert_eq!(dry.classify([-1_000.0, -1_000.0], 2_000.0), (false, false));
        // Deep ocean: solid draws, shoal does not.
        let deep = WaterPatchMask::from_grid(&make(-3_000.0, 0.0));
        assert_eq!(deep.classify([-1_000.0, -1_000.0], 2_000.0), (true, false));
        // Shallow water: both solid and shoal draw.
        let shallow = WaterPatchMask::from_grid(&make(-0.2, 0.0));
        assert_eq!(
            shallow.classify([-1_000.0, -1_000.0], 2_000.0),
            (true, true)
        );
    }

    #[test]
    fn mark_gorge_cells_flags_overlapping_cells_and_ignores_outside() {
        use timefly_core::region::grid::Field;
        use timefly_core::region::ground_feature::{GroundFeature, GroundShape, Segment};
        let coarse = 4;
        let size_m = 400.0;
        let half = 200.0;
        let mut cells = vec![WaterCell::default(); coarse * coarse];
        for (min_m, max_m) in [
            ([-300.0, 0.0], [-210.0, 10.0]),
            ([210.0, 0.0], [300.0, 10.0]),
            ([0.0, -300.0], [10.0, -210.0]),
            ([0.0, 210.0], [10.0, 300.0]),
        ] {
            mark_gorge_cells(&mut cells, coarse, half, size_m, min_m, max_m);
        }
        assert!(cells.iter().all(|c| !c.force_both));

        mark_gorge_cells(
            &mut cells,
            coarse,
            half,
            size_m,
            [-50.0, -50.0],
            [50.0, 50.0],
        );
        assert!(cells[5].force_both && cells[6].force_both);
        assert!(cells[9].force_both && cells[10].force_both);
        assert!(!cells[0].force_both && !cells[15].force_both);

        let field = Field::dry(8, 1_000.0, vec![10.0; 64], vec![[0; 4]; 64]);
        let feature = GroundFeature {
            centre: [0.0, 0.0],
            half_span_m: 10.0,
            elevation_m: 10.0,
            shape: GroundShape::GorgeWater(Segment {
                yaw_rad: 0.0,
                half_width_m: 5.0,
                grade: 0.0,
            }),
        };
        let mask = FieldWaterMask::from_field(&field, &[feature]);
        assert!(mask.query([-20.0, -20.0], [20.0, 20.0]).force_both);
    }
}
