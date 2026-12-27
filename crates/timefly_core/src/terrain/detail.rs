//! Detail relief and close-range ground colour (M4 design §5.1, plan Task 5): what the terrain
//! draws below its 293 m height texels near the fly. `terrain_cdlod.wesl` mirrors
//! [`detail_relief_m`] and [`cell_octave_noise`] operation for operation, and `terrain.wesl`
//! mirrors [`close_range_tint`]; [`drawn_ground`](super::drawn_ground) adds the relief to the
//! drawn triangles for collision and seating.
//!
//! **The integer-cell scheme (ruling R1).** Every octave is anchored to the region's finest-cell
//! lattice: a point is a whole cell from the root's minimum corner plus an offset in cells (the
//! morph's slide, or a fragment's fraction). Octave `k`'s cell is `2^s` finest cells
//! (`s = `[`DETAIL_OCTAVE_SHIFTS`]`[k]`), its integer index `cell >> s`, and its fraction
//! `((cell & (2^s − 1)) + offset) / 2^s`: a whole number below `2^s` plus a small offset, divided
//! by a power of two, so it is exact (to the offset's own rounding) in f32 anywhere in the field
//! and from any render origin. Positions in metres (region-local or render space) are never used:
//! at the field's edge they resolve only 1.6 cm and move by an ulp when the origin recentres.
//!
//! **The relief.** Four octaves of [`gradient_noise2`] (73.2, 18.3, 4.58 and 1.14 m cells; 2D
//! noise, half the 3D noise's work, since the relief runs per pixel near the fly: fix round 1,
//! ruling R5-4),
//! each `mix(soft, rough, roughness) × smoothstep(0.5, 1, water_fade)` high ([`DETAIL_SOFT_M`],
//! [`DETAIL_ROUGH_M`], [`DETAIL_FADE_EDGE`]), from the ecology field's roughness and water-fade
//! bytes (Task 3): gentle hummocks on soft ground, scree and steps on rocky slopes, near-flat on
//! ice (the roughness byte scales down there), and nothing in or beside drawn water. The byte
//! is `smoothstep(0, 600 m, d)` at texel centres, read bilinearly: at a shoreline or a sub-texel
//! river it is a blend of the water texel's 0 and its neighbours' (about 0.48 a texel out), so
//! it stays under 0.5 at the drawn waterline, and the remap keeps the relief at zero there and
//! fading in from about a texel inland (fix round 1, ruling R5-2).
//! The noise stays within ±0.88, so the relief stays within ±0.88 × the amplitudes' sum, under
//! [`DETAIL_MAX_AMPLITUDE_M`] (2.43 m rough, 1.23 m soft).
//!
//! **Octaves follow the LOD.** An octave of cell `c` (metres) is weighted by
//! `1 − smoothstep(c / 4, c / 2, lod_quad)`: full while the drawn quads are at most a quarter
//! of its cell, gone once they reach half of it, so no level draws an octave it cannot resolve.
//! The shader passes `lod_quad = quad × 2^lod × (1 + k)` for a vertex with morph factor `k`, so
//! a fully morphed vertex of LOD `L` uses LOD `L + 1`'s quad, which is what the coarser patch
//! beside it uses unmorphed: the shared edge agrees (the crack-free argument of
//! [`cdlod`](super::cdlod) carries over). Wherever an octave's weight is above zero its cell is
//! at least four of the LOD's quads, and an odd vertex's slide (at most one quad) never crosses
//! an octave cell, so the fraction stays in `[0, 1)` there.
//!
//! **Close-range colour.** [`close_range_tint`]: within a couple of metres per pixel the
//! terrain's flat 293 m texel colour gets litter and soil patches under canopy, grain on sand
//! and speckle on rock, from two octaves of the same integer-cell noise (64 and 16 cells). Each
//! term is linear in the noise, whose mean over a texel is about zero, so the texel's mean colour
//! is kept (within 1%); the canopy floor's shade in forest is the one deliberate darkening.

use crate::region::noise::gradient_noise2;

/// How far from drawn water (m) detail relief fades in: the ecology field's water-fade byte is
/// `smoothstep(0, DETAIL_WATER_MARGIN_M, d)` of the distance `d` to the nearest water.
pub const DETAIL_WATER_MARGIN_M: f64 = 600.0;
/// Each octave's cell is `2^shift` finest cells: 256, 64, 16 and 4 (73.2421875, 18.310546875,
/// 4.57763671875 and 1.1444091796875 m).
pub const DETAIL_OCTAVE_SHIFTS: [u32; 4] = [8, 6, 4, 2];
/// Each octave's height (m, times the noise) on soft ground (roughness 0)...
pub const DETAIL_SOFT_M: [f32; 4] = [0.8, 0.3, 0.1, 0.03];
/// ...and on rough ground (roughness 1).
pub const DETAIL_ROUGH_M: [f32; 4] = [1.5, 0.6, 0.25, 0.08];
/// The water fade is remapped by `smoothstep(DETAIL_FADE_EDGE[0], DETAIL_FADE_EDGE[1], fade)`
/// before it scales the relief (the module docs).
pub const DETAIL_FADE_EDGE: [f32; 2] = [0.5, 1.0];
/// Octave `k` uses the noise seed `DETAIL_SEED + k`.
pub const DETAIL_SEED: u32 = 0x7F1E_0D01;
/// The rough amplitudes' sum (m): the relief never reaches it (the noise stays within ±0.88), so
/// the patch bounds grow by this much on both sides.
pub const DETAIL_MAX_AMPLITUDE_M: f32 = 2.43;
/// The region's finest quad (m): `LodSettings::region().finest_quad_m()`, 0.286102294921875,
/// exact in f32 (9,375 / 2^15). The
/// shader reads it from the buffer header (`TerrainParams.lattice.x`).
pub const FINEST_QUAD_M: f32 = 9_375.0 / 32_768.0;

/// [`gradient_noise2`] at a point of the finest-cell lattice, in an octave of `2^shift`-cell
/// cells (the module docs' scheme): `cell` whole cells from the root's minimum corner plus
/// `offset_cells`. In f32, as the shader does:
///
/// ```text
/// index    = cell >> shift                                   (u32, per axis)
/// fraction = (f32(cell & (2^shift − 1)) + offset) × 2^−shift (per axis)
/// noise    = gradient_noise2([index.x, index.z], [fraction.x, fraction.z], seed)
/// ```
pub fn cell_octave_noise(cell: [u32; 2], offset_cells: [f32; 2], shift: u32, seed: u32) -> f32 {
    let mask = (1u32 << shift) - 1;
    let inv = 1.0 / (1u32 << shift) as f32;
    let index = cell.map(|c| (c >> shift) as i32);
    let fraction = [0, 1].map(|a| ((cell[a] & mask) as f32 + offset_cells[a]) * inv);
    gradient_noise2(index, fraction, seed)
}

/// WGSL's `smoothstep(e0, e1, x)` in f32, step for step: `t = clamp((x − e0) / (e1 − e0), 0, 1)`,
/// then `t × t × (3 − 2t)`.
pub(super) fn smoothstep_f32(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Octave `k`'s weight for quads `lod_quad_m` wide: `1 − smoothstep(c/4, c/2, lod_quad_m)`
/// for its cell `c = 2^shift × FINEST_QUAD_M` (exact).
pub fn octave_weight(k: usize, lod_quad_m: f32) -> f32 {
    let c = (1u32 << DETAIL_OCTAVE_SHIFTS[k]) as f32 * FINEST_QUAD_M;
    1.0 - smoothstep_f32(c * 0.25, c * 0.5, lod_quad_m)
}

/// The detail relief (m) at a point of the finest-cell lattice: `cell` whole cells from the
/// root's minimum corner plus `offset_cells` (a vertex's morph offset, `−slide`; a fragment's
/// fraction), on ground of `roughness` and `water_fade` (the ecology bytes, 0..1), drawn with
/// quads `lod_quad_m` wide. The shader's `detail_relief` mirrors it; every step is f32:
///
/// ```text
/// fade = smoothstep(0.5, 1, water_fade)
/// sum = 0
/// for k in 0..4, where w = octave_weight(k, lod_quad_m) > 0 and fade > 0:
///     amp = (soft[k] + (rough[k] − soft[k]) × roughness) × fade
///     sum = sum + amp × w × cell_octave_noise(cell, offset, shift[k], DETAIL_SEED + k)
/// ```
///
/// The GPU may fuse a multiply into the next addition (Metal does), which moves the result by
/// an ulp or two; `region_gpu`'s `wesl_detail_matches_rust` bounds it.
pub fn detail_relief_m(
    cell: [u32; 2],
    offset_cells: [f32; 2],
    roughness: f32,
    water_fade: f32,
    lod_quad_m: f32,
) -> f32 {
    let fade = smoothstep_f32(DETAIL_FADE_EDGE[0], DETAIL_FADE_EDGE[1], water_fade);
    let mut sum = 0.0f32;
    for k in 0..DETAIL_OCTAVE_SHIFTS.len() {
        let w = octave_weight(k, lod_quad_m);
        // No fade, no term (its amplitude is zero): skipping it changes nothing.
        if w > 0.0 && fade > 0.0 {
            let soft = DETAIL_SOFT_M[k];
            let amp = (soft + (DETAIL_ROUGH_M[k] - soft) * roughness) * fade;
            let n = cell_octave_noise(
                cell,
                offset_cells,
                DETAIL_OCTAVE_SHIFTS[k],
                DETAIL_SEED.wrapping_add(k as u32),
            );
            sum += amp * w * n;
        }
    }
    sum
}

/// The close-range colour's octaves: 64 and 16 finest cells (18.3 and 4.58 m).
pub const CLOSE_RANGE_SHIFTS: [u32; 2] = [6, 4];
/// Their noise seeds.
pub const CLOSE_RANGE_SEEDS: [u32; 2] = [DETAIL_SEED + 16, DETAIL_SEED + 17];
/// The close-range colour fades in as the pixel footprint (m) falls from the second value to
/// the first.
pub const CLOSE_RANGE_FOOTPRINT_M: [f32; 2] = [1.0, 2.0];
/// Litter and soil under canopy: per unit canopy cover and noise, this much is added to each
/// channel's factor (litter paler and warmer where the noise is positive, bare soil darker
/// where it is negative).
pub const CLOSE_LITTER: [f32; 3] = [0.20, 0.15, 0.05];
/// Grain on sand (value, per unit sand weight and noise)...
pub const CLOSE_GRAIN: f32 = 0.10;
/// ...speckle on rock (value, per unit rock weight and noise)...
pub const CLOSE_SPECKLE: f32 = 0.16;
/// ...and a little brush everywhere (value, per unit noise).
pub const CLOSE_BRUSH: f32 = 0.04;
/// The canopy floor (design §5.3): the close-range ground darkens by up to this share times the
/// canopy cover, the cheap stand-in for the shade under trees...
pub const CANOPY_FLOOR_SHADE: f32 = 0.25;
/// ...in forest only: the shade comes in with the cover over these bounds (a smoothstep), the
/// terrain's forest-stand gate, so open country (savanna, scrub, sparse desert shrubs) keeps its
/// palette. There the few drawn plants could not hide the shade's edge, which drew a dark disc
/// round the camera on open sand (bug shot of 2026-12-03, cover about 0.4).
pub const CANOPY_FLOOR_FOREST: [f32; 2] = [0.6, 0.82];

/// ...only where the plants are drawn: the shade fades out with the distance from the camera
/// over `range_m ± band_m / 2`, the shrubs' range and its crossfade band (ruling R5-6; the shell
/// passes them, `crate::plants::tiles::canopy_floor_range` in `timefly`), so its edge is where
/// the understorey's is. A footprint gate (ruling R5-5's first fix) still drew a darker band that
/// followed a camera 150–300 m up.
pub fn canopy_floor_fade(distance_m: f32, range_m: f32, band_m: f32) -> f32 {
    1.0 - smoothstep_f32(range_m - 0.5 * band_m, range_m + 0.5 * band_m, distance_m)
}

/// What the close-range colour does to a pixel's colour ([`close_range_tint`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CloseRange {
    /// The per-channel factor the colour is multiplied by: 1 plus terms linear in the noise, so
    /// its mean over a texel is about 1.
    pub factor: [f32; 3],
    /// The canopy floor's darkening (0..`CANOPY_FLOOR_SHADE`): the colour is then multiplied by
    /// `1 − shade`.
    pub shade: f32,
}

/// The close-range ground colour at a point of the finest-cell lattice (`cell` plus `offset`
/// in `[0, 1)`), for a pixel footprint `footprint_m`, canopy `cover`, `sand` and `rock`
/// weights and `snow` (0..1 each), and `relief` (the relief's coarsest octave weight at the
/// pixel's LOD: the close range fades with the relief, so it is gone wherever the relief is,
/// a kilometre or so from a low camera and everywhere once it is a kilometre up, which also
/// bounds its cost). Mirrored by `close_range` in `terrain.wesl`; in f32:
///
/// ```text
/// fade  = (1 − smoothstep(1, 2, footprint)) × relief
/// n64   = cell_octave_noise(cell, offset, 6, seeds[0])
/// n16   = cell_octave_noise(cell, offset, 4, seeds[1]) × (1 − smoothstep(0.25, 0.6, footprint / 4.578))
/// litter = cover × (0.65 n64 + 0.35 n16)
/// value  = sand × CLOSE_GRAIN × (0.35 n64 + 0.65 n16) + rock × CLOSE_SPECKLE × (0.3 n64 + 0.7 n16)
///          + CLOSE_BRUSH × n16
/// k      = fade × (1 − snow)
/// factor = 1 + k × (litter × CLOSE_LITTER + value)         (per channel)
/// forest = smoothstep(0.60, 0.82, cover)                     (CANOPY_FLOOR_FOREST)
/// shade  = CANOPY_FLOOR_SHADE × cover × forest × fade × canopy
/// ```
///
/// `canopy` is [`canopy_floor_fade`] of the pixel's distance from the camera.
#[allow(clippy::too_many_arguments)]
pub fn close_range_tint(
    cell: [u32; 2],
    offset_cells: [f32; 2],
    footprint_m: f32,
    cover: f32,
    sand: f32,
    rock: f32,
    snow: f32,
    relief: f32,
    canopy: f32,
) -> CloseRange {
    let fade =
        (1.0 - smoothstep_f32(
            CLOSE_RANGE_FOOTPRINT_M[0],
            CLOSE_RANGE_FOOTPRINT_M[1],
            footprint_m,
        )) * relief;
    if fade <= 0.0 {
        return CloseRange {
            factor: [1.0; 3],
            shade: 0.0,
        };
    }
    let n64 = cell_octave_noise(
        cell,
        offset_cells,
        CLOSE_RANGE_SHIFTS[0],
        CLOSE_RANGE_SEEDS[0],
    );
    let fine_cell = (1u32 << CLOSE_RANGE_SHIFTS[1]) as f32 * FINEST_QUAD_M;
    let n16 = cell_octave_noise(
        cell,
        offset_cells,
        CLOSE_RANGE_SHIFTS[1],
        CLOSE_RANGE_SEEDS[1],
    ) * (1.0 - smoothstep_f32(0.25, 0.6, footprint_m / fine_cell));
    let litter = cover * (0.65 * n64 + 0.35 * n16);
    let value = sand * CLOSE_GRAIN * (0.35 * n64 + 0.65 * n16)
        + rock * CLOSE_SPECKLE * (0.3 * n64 + 0.7 * n16)
        + CLOSE_BRUSH * n16;
    let k = fade * (1.0 - snow);
    CloseRange {
        factor: CLOSE_LITTER.map(|l| 1.0 + k * (litter * l + value)),
        shade: CANOPY_FLOOR_SHADE
            * cover
            * smoothstep_f32(CANOPY_FLOOR_FOREST[0], CANOPY_FLOOR_FOREST[1], cover)
            * fade
            * canopy,
    }
}

#[cfg(test)]
mod tests;
