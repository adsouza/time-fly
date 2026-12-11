//! Rock layers on canyon walls: the stepped cliffs and ledges the 293 m texels can't hold
//! (owner, 2026-12-11, phase 3 of "Real terrain, 14 canyons, then cliffs"). The zones and their
//! datum come from [`crate::region::strata`]; this is the drawn rule, which `terrain_cdlod.wesl`
//! mirrors operation for operation (`strata_offset`, `strata_terrace`) and
//! [`drawn_ground`](super::drawn_ground) adds to the drawn triangles for collision and seating.
//!
//! **The rule.** A zone's wall is a stack of units below its datum (the rim plateau), each a
//! cliff of hard rock over a slope of soft rock. The fine relief (PR 429) draws the wall at the
//! right depth but at the texels' smooth grade, so each unit spans the run its thickness takes
//! at that grade. The terrace keeps each unit's top and bottom where they are and redistributes
//! the run inside it: the cliff takes `run` of it and drops `cliff` of the unit's height, the
//! slope below takes the rest. In depth `d = datum − h` with the unit from `a` to `a + t` and
//! `p = (d − a) / t`:
//!
//! ```text
//! F(d) = a + t × p / r × c                         p < r   (the cliff)
//!      = a + t × (c + (p − r) / (1 − r) × (1 − c))  p ≥ r   (the slope)
//! ```
//!
//! and the ground moves by `w × (d − F(d + W))`: zero at every unit boundary, so the stack meets
//! the rim and the floor without a step. `w` is the zone's edge fade, times a slope weight (no
//! terraces on the rim plateau or the benches the field already draws: `smoothstep(0.14, 0.58,
//! s)`, 8° to 30°), times the detail relief's water fade (none within about a texel of drawn
//! water). `W` shifts each cliff line across the wall (two octaves of the detail relief's
//! integer-cell noise, 293 m and 73 m, times `s × warp_m`), faded out over 30 m at the stack's
//! top and bottom so it never moves the ground outside the stack.
//!
//! **Band-limited by the LOD.** A cliff whose run is narrower than two quads would alias, so the
//! cliff's run share grows to `r' = min(max(r, 2 × q × s / t), c)` for quads `q` wide: at
//! `r' = c` the unit is drawn as it is. The vertex stage passes its `lod_quad`; the fragment's
//! shading normal and rock colour pass the pixel's footprint, so the cliffs read in the light
//! from farther away than the geometry draws them.

use super::detail::cell_octave_noise;
use crate::region::strata::StrataZone;

/// The slope (rise over run) where terraces begin, and where they reach full weight.
pub const STRATA_SLOPE: [f32; 2] = [0.14, 0.58];
/// The water fade's remap, as the detail relief's (`detail::DETAIL_FADE_EDGE`).
pub const STRATA_FADE_EDGE: [f32; 2] = [0.5, 1.0];
/// The cliff lines' wander: two octaves of `2^shift` finest cells (293 m and 73 m) at these
/// weights, seeds `STRATA_SEED + k`.
pub const STRATA_WARP_SHIFTS: [u32; 2] = [10, 8];
pub const STRATA_WARP_WEIGHTS: [f32; 2] = [0.7, 0.3];
pub const STRATA_SEED: u32 = 0x5742_A7A1;
/// The band (m) at the stack's top and bottom over which the wander fades out.
pub const STRATA_WARP_EDGE_M: f32 = 30.0;

/// WGSL's `smoothstep` in f32, step for step.
pub fn smoothstep_f32(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The terraced depth `F(d)` and its slope `F'(d)` in `zone`'s stack, band-limited for quads
/// (or pixels) `q_m` wide on ground of slope `slope` (module docs). Outside the stack, `(d, 1)`.
pub fn terrace(zone: &StrataZone, d: f32, q_m: f32, slope: f32) -> (f32, f32) {
    if d <= 0.0 || d >= zone.depth_m {
        return (d, 1.0);
    }
    let repeats = (d / zone.period_m).floor();
    let mut a = repeats * zone.period_m;
    for u in &zone.units {
        let t = u.thickness_m;
        if d < a + t {
            let c = u.cliff;
            let r = (2.0 * q_m * slope / t).max(u.run).min(c);
            let p = (d - a) / t;
            return if p < r {
                (a + t * (p / r * c), c / r)
            } else {
                (
                    a + t * (c + (p - r) / (1.0 - r) * (1.0 - c)),
                    (1.0 - c) / (1.0 - r),
                )
            };
        }
        a += t;
    }
    (d, 1.0)
}

/// The weight of `zone` at local `(x, z)`: 0 on its rectangle's edge, rising to 1 at
/// `feather_m` inside it.
pub fn zone_weight(zone: &StrataZone, x: f32, z: f32) -> f32 {
    let [x0, z0, x1, z1] = zone.rect_m;
    let e = (x - x0).min(x1 - x).min(z - z0).min(z1 - z);
    smoothstep_f32(0.0, zone.feather_m, e)
}

/// The first zone with weight at `(x, z)`, and that weight.
pub fn zone_at(zones: &[StrataZone], x: f32, z: f32) -> Option<(&StrataZone, f32)> {
    zones
        .iter()
        .map(|zone| (zone, zone_weight(zone, x, z)))
        .find(|(_, w)| *w > 0.0)
}

/// The cliff lines' wander `W` (m of depth) at a point of the finest-cell lattice, on ground of
/// `slope`, at depth `d`.
pub fn wander_m(zone: &StrataZone, cell: [u32; 2], offset: [f32; 2], slope: f32, d: f32) -> f32 {
    let mut n = 0.0f32;
    for k in 0..STRATA_WARP_SHIFTS.len() {
        n += STRATA_WARP_WEIGHTS[k]
            * cell_octave_noise(
                cell,
                offset,
                STRATA_WARP_SHIFTS[k],
                STRATA_SEED.wrapping_add(k as u32),
            );
    }
    let edge = smoothstep_f32(0.0, STRATA_WARP_EDGE_M, d)
        * smoothstep_f32(0.0, STRATA_WARP_EDGE_M, zone.depth_m - d);
    slope * zone.warp_m * n * edge
}

/// The weight the terrace moves the ground by at `(x, z)` in `zone` (edge weight `edge`), on
/// ground of `slope`, with the ecology's `water_fade`.
pub fn strata_weight(edge: f32, slope: f32, water_fade: f32) -> f32 {
    edge * smoothstep_f32(STRATA_SLOPE[0], STRATA_SLOPE[1], slope)
        * smoothstep_f32(STRATA_FADE_EDGE[0], STRATA_FADE_EDGE[1], water_fade)
}

/// How far (m) the rock layers move the drawn ground at local `(x, z)` (the finest-cell point
/// `cell + offset`), over ground of height `h` and gradient `gradient` (rise over run, +x and
/// +z: [`terrain_gradient`](super::terrain_gradient)), with the ecology's `water_fade`, drawn
/// with quads `q_m` wide. Zero outside every zone.
#[allow(clippy::too_many_arguments)]
pub fn strata_offset_m(
    zones: &[StrataZone],
    x: f32,
    z: f32,
    h: f32,
    gradient: [f32; 2],
    cell: [u32; 2],
    offset: [f32; 2],
    water_fade: f32,
    q_m: f32,
) -> f32 {
    let Some((zone, edge)) = zone_at(zones, x, z) else {
        return 0.0;
    };
    let slope = (gradient[0] * gradient[0] + gradient[1] * gradient[1]).sqrt();
    let w = strata_weight(edge, slope, water_fade);
    if w <= 0.0 {
        return 0.0;
    }
    let d = zone.datum_at(x, z) - h;
    let wander = wander_m(zone, cell, offset, slope, d);
    let (f, _) = terrace(zone, d + wander, q_m, slope);
    w * (d - f)
}

/// The colour (linear RGB) of the rock at terraced depth `d` (m below the datum) in `zone`: its
/// unit's cliff rock in the cliff's share, the slope's below it, the basement under the stack.
/// None above the datum.
pub fn rock_rgb(zone: &StrataZone, d: f32) -> Option<[f32; 3]> {
    if d < 0.0 {
        return None;
    }
    if d >= zone.depth_m {
        return Some(zone.basement_rgb);
    }
    let mut a = (d / zone.period_m).floor() * zone.period_m;
    for u in &zone.units {
        if d < a + u.thickness_m {
            let cliff = (d - a) < u.cliff * u.thickness_m;
            return Some(if cliff { u.cliff_rgb } else { u.slope_rgb });
        }
        a += u.thickness_m;
    }
    Some(zone.basement_rgb)
}

#[cfg(test)]
#[path = "strata_tests.rs"]
mod tests;
