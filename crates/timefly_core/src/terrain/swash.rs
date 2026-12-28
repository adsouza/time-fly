//! The swash (art pass §5.4): in the shallows of standing water the level rises and falls, so
//! the water's edge runs a fixed reach up a gentle beach and back. The water shader draws it
//! (`water.wesl`, `waves.wesl`); these are its rules on the CPU, so the plants can keep out of
//! the strip it floods ([`swash_crest_m`]), nobody dives where it drains the water
//! ([`swash_swing_m`]) and the shell's tests can check the shader's constants against them.

use super::{WaterSample, blended_height_m, blended_water, shore_height_m};
use crate::hydrology::params::RIBBON_NONE_M;
use crate::region::fine_shore::SHORE_CELLS;
use crate::region::grid::RegionGrid;

/// How far up and down the beach the swash's edge travels (m), whatever the slope, while the
/// beach is gentle enough for [`SWASH_MAX_AMPLITUDE_M`].
pub const SWASH_REACH_M: f32 = 25.0;
/// The swash's largest rise and fall of the water level (m).
pub const SWASH_MAX_AMPLITUDE_M: f32 = 0.5;
/// How far (m) the swash looks along the floor's slope for the sea (from land) or the land (from
/// the sea): it floods or drains a point only if the shore lies within this distance, so the
/// edge stays within about this far of the resting shoreline even where the floor flattens
/// (a gentle slope near the shore's 293 m texels, then a plateau barely above the sea, would
/// otherwise flood or drain hundreds of metres).
pub const SWASH_PROBE_M: f32 = 40.0;
/// The swash moves the water level only where the sea floor is shallower than this (m);
/// offshore, the swell owns the surface.
pub const SWASH_DEPTH_M: f32 = 3.0;

/// The swash's vertical amplitude (m) on a sea floor of slope `floor_slope` (rise over run):
/// [`SWASH_REACH_M`] times the slope, capped at [`SWASH_MAX_AMPLITUDE_M`]. So the edge travels
/// the fixed reach on gentle beaches and less on steep ones, and a near-flat shore does not
/// flood hundreds of metres. Mirrored by `swash_amplitude_m` in `waves.wesl`.
pub fn swash_amplitude_m(floor_slope: f32) -> f32 {
    (SWASH_REACH_M * floor_slope).min(SWASH_MAX_AMPLITUDE_M)
}

/// How much of the swash level applies at a point `depth_m` below the resting sea (negative on
/// land), given the depth `probe_depth_m` found [`SWASH_PROBE_M`] along the floor's slope
/// toward the shore (downhill from land, uphill from the sea) and the local
/// [`swash_amplitude_m`]: all of it when the probe has crossed the shore by at least half the
/// amplitude, none when it has not crossed at all. Mirrored by `swash_reach_factor` in
/// `waves.wesl`.
pub fn swash_reach_factor(depth_m: f32, probe_depth_m: f32, amplitude_m: f32) -> f32 {
    // How far past the shore the probe landed (m of height): into the sea from land, onto land
    // from the sea.
    let crossed = if depth_m > 0.0 {
        -probe_depth_m
    } else {
        probe_depth_m
    };
    let t = (crossed / (0.5 * amplitude_m).max(1e-4)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The step (m) of the ground at local `(x, z)`: the fine shore's nodes where it has a page
/// ([`crate::region::fine_shore`]); else that of the field that dominates there, the inner
/// field's texel inside its edge, the apron's outside (`floor_step` in `water.wesl`).
fn floor_step_m(grid: &RegionGrid, x: f64, z: f64) -> f64 {
    if shore_height_m(grid, x, z).is_some() {
        grid.inner.spacing_m() / SHORE_CELLS as f64
    } else if x.abs().max(z.abs()) < grid.inner.size_m / 2.0 {
        grid.inner.spacing_m()
    } else {
        grid.apron.spacing_m()
    }
}

/// The floor's elevation gradient under standing water (uphill, rise over run) at local
/// `(x, z)`: the gradient of the ground ([`blended_height_m`], which is `level − thickness`
/// wherever [`blended_water`] is read), by a central difference over one step of the ground
/// (`floor_gradient` in `water.wesl`).
///
/// Not minus the gradient of the thickness: the level is flat only over cells with a wet tap.
/// Over a cell whose taps are all dry it is the ground less `NO_WATER_DROP_M`, so the
/// thickness drops by 64 m at that cell's edge, and a difference across it read a slope of
/// about 0.1 over the whole texel beside it. On a gentle shore that set the swash to its cap
/// and the foam band to its full 4 m of water, in strips a texel wide with straight edges along
/// the texel rows (bug shots of the Hudson at 2,000 years ago, 2026-12-03).
pub fn floor_gradient(grid: &RegionGrid, x: f64, z: f64) -> [f32; 2] {
    let e = floor_step_m(grid, x, z);
    let h = |px: f64, pz: f64| blended_height_m(grid, px, pz);
    let dx = h(x + e, z) - h(x - e, z);
    let dz = h(x, z + e) - h(x, z - e);
    let two_e = (2.0 * e) as f32;
    [dx / two_e, dz / two_e]
}

/// The water's thickness (m) over the ground at local `(x, z)` at the top of the swash: the
/// resting thickness ([`blended_water`]) plus the most the swash raises the level there, as
/// `water.wesl` draws it (the amplitude from [`floor_gradient`], the [`swash_reach_factor`]
/// from a probe [`SWASH_PROBE_M`] toward the shore; none near a river, as the vertex stage gates
/// it: there this is the plain blend of the river's texels, not its drawn water). Positive where
/// the swash
/// covers the ground at its height, even if the resting water does not: the strip of beach it
/// washes over. On ground more than [`SWASH_MAX_AMPLITUDE_M`] above the water this is the
/// resting thickness, read without the probes.
pub fn swash_crest_m(grid: &RegionGrid, x: f64, z: f64) -> f32 {
    let water = blended_water(grid, x, z);
    water.thickness_m + swash_swing_m(grid, x, z, &water)
}

/// How far (m) the swash raises the level of `water` at local `(x, z)` over its rest at its top,
/// and draws it down below it at its lowest. A tide in a river's mouth or a creek stills the
/// swash, which this leaves out.
pub fn swash_swing_m(grid: &RegionGrid, x: f64, z: f64, water: &WaterSample) -> f32 {
    let depth = water.thickness_m;
    if depth <= -SWASH_MAX_AMPLITUDE_M
        || depth >= SWASH_DEPTH_M
        || f64::from(water.ribbon_m) < RIBBON_NONE_M
    {
        return 0.0;
    }
    let gradient = floor_gradient(grid, x, z);
    let slope = gradient[0].hypot(gradient[1]);
    let amplitude = swash_amplitude_m(slope);
    if amplitude <= 0.0 {
        return 0.0;
    }
    // Toward the shore: downhill from land, uphill from the sea.
    let sign = if depth > 0.0 { 1.0 } else { -1.0 };
    let toward = [
        f64::from(gradient[0] / slope * sign),
        f64::from(gradient[1] / slope * sign),
    ];
    let probe_m = f64::from(SWASH_PROBE_M);
    let probe = blended_water(grid, x + toward[0] * probe_m, z + toward[1] * probe_m).thickness_m;
    // `water.wesl` eases the swash out from half SWASH_DEPTH_M down to it, so the sea's
    // thickness has no seam there.
    let ease = {
        let t = ((depth - 0.5 * SWASH_DEPTH_M) / (0.5 * SWASH_DEPTH_M)).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    };
    amplitude * ease * swash_reach_factor(depth, probe, amplitude)
}
