//! Region terrain geometry (design spec §6.3): CDLOD patch selection, the vertex morph, the
//! inner/apron height blend and the curvature drop; since M4 Task 5 also the detail relief
//! below the texels ([`detail`]) and the drawn ground with it ([`drawn_ground`], what collision
//! and seating use).
//!
//! Pure functions only. [`morph_vertex`], [`blended_height_m`], [`curvature_drop_m`] and
//! [`surface_normal`] are the Rust reference for the terrain shaders (`terrain_cdlod.wesl`),
//! which mirror them operation for operation; their doc comments give the exact formulas.
//!
//! Units: region local metres, `+x` east, `−z` north, `+y` up, sea level at `y = 0`, except
//! [`morph_vertex`]'s result and camera, which are in the shell's render space (region-local
//! space less the render origin's `x` and `z`, M4 Task 1).

mod cdlod;
pub mod detail;
pub mod drawn;
pub mod drawn_ground;
pub mod river_bank;
pub mod river_floor;
pub mod strata;
pub mod swash;
pub mod swell;

use crate::ease::smoothstep;
pub use cdlod::{
    FieldCells, LodSettings, Patch, morph_factor, morph_vertex, select_patches, select_patches_into,
};
pub use drawn_ground::drawn_ground_m;

use crate::hydrology::params::{NO_WATER_DROP_M, RIBBON_NONE_M};
use crate::region::frame::EARTH_RADIUS_M;
use crate::region::grid::decode_river;
use crate::region::grid::{Field, RegionGrid};
use crate::region::river_joins::JoinedRiver;
use river_bank::{BankTap, banked_m};

/// Quads per patch side (17 × 17 vertices; 32 until M4 Task 2's ruling R2-3 halved it to cut
/// the fine levels' vertex cost, with one more level keeping the finest quad).
pub const PATCH_QUADS: u32 = 16;
/// Where a ring's morph starts, as a fraction of the ring (see [`LodSettings::morph_range_m`]).
pub const MORPH_START: f32 = 0.70;
/// Where a ring's morph ends, as a fraction of the ring.
pub const MORPH_END: f32 = 0.98;
pub use crate::region::BLEND_APRON_TEXELS;
/// The most one river's signed centreline offset changes across a bilinear cell, in texels: the
/// cell's diagonal (√2, since a distance changes no faster than the point moves) plus slack for
/// the offsets' f16 rounding. Taps whose offsets differ in sign by more belong to different
/// rivers ([`blended_water`]'s crossing guard). Mirrored in `terrain_cdlod.wesl`.
pub const CROSSING_REACH_TEXELS: f32 = 1.5;
/// A texel whose water level stands more than this below its ground is dry: dry texels store
/// `h − NO_WATER_DROP_M` ([`blended_water`]'s standing-water rule). Mirrored in
/// `terrain_cdlod.wesl`.
pub const DRY_BELOW_M: f32 = -(NO_WATER_DROP_M as f32) / 2.0;

/// Terrain height (m above sea level) at local `(x, z)` metres: the inner field near the centre,
/// the apron outside it, and a smoothstep between the two.
///
/// Exact formula (mirrored in `terrain.wesl`):
/// - `e1 = inner.size_m / 2`, `e0 = e1 − 4 × apron.spacing_m()` (131,250 m at the standard
///   resolutions), `a = max(|x|, |z|)`;
/// - `s = smoothstep(e0, e1, a)` with `t = clamp((a − e0) / (e1 − e0), 0, 1)` and
///   `s = t² (3 − 2t)`, computed in f64 and rounded to f32;
/// - `hi = bilinear(inner, x, z)`, `ha = bilinear(apron, x, z)`, each as [`Field::height_at`]
///   but with the texel coordinate clamped to the field (see `sample_clamped`), so both are
///   defined everywhere;
/// - `h = hi + (ha − hi) × s` in f32.
///
/// In a cell with a page of the fine shore ([`shore_height_m`]) `hi` is the page's height.
///
/// So `h` is the inner field exactly for `a ≤ e0` and the apron (to f32 rounding) for `a ≥ e1`;
/// beyond the apron it holds the apron's edge value.
pub fn blended_height_m(grid: &RegionGrid, x_m: f64, z_m: f64) -> f32 {
    quad_height_m(grid, x_m, z_m, detail::FINEST_QUAD_M)
}

/// The fields' own ground, with none of the shapes laid over it.
pub fn fields_height_m(grid: &RegionGrid, x_m: f64, z_m: f64) -> f32 {
    let hi = sample_clamped(&grid.inner, x_m, z_m);
    let s = blend_weight(grid, x_m, z_m);
    if s <= 0.0 {
        return hi;
    }
    hi + (sample_clamped(&grid.apron, x_m, z_m) - hi) * s
}

/// [`blended_height_m`] as quads `quad_m` wide draw it: only the banks of rivers narrower than a
/// quad or two differ ([`river_bank`]).
pub fn quad_height_m(grid: &RegionGrid, x_m: f64, z_m: f64, quad_m: f32) -> f32 {
    height_with(grid, x_m, z_m, Some(quad_m), true)
}

/// [`blended_height_m`] without the landmark pads, the rivers' banks and the fine shore: the ground
/// [`surface_normal`] lights, so a pad's bank is lit as the land it was cut from
/// (`terrain_cdlod.wesl`'s `lit_height`).
pub fn lit_height_m(grid: &RegionGrid, x_m: f64, z_m: f64) -> f32 {
    height_with(grid, x_m, z_m, None, false)
}

/// The blended fields, the inner one with its rivers' banks as quads `banks` wide draw them, then
/// the craters, then (with `pads`) the level grounds and the landmark pads: the order the shader's
/// records keep
/// (`volcanic_rows`), so the lit ground never reads a pad.
fn height_with(grid: &RegionGrid, x_m: f64, z_m: f64, banks: Option<f32>, pads: bool) -> f32 {
    height_pair(grid, x_m, z_m, banks, pads).0
}

/// Returns `(ground, water_ground)`: the final terrain height after folding all `ground_features`
/// (and pads if `pads`), and the blended field height folded with water-bed `Bank`/`Bed` features
/// only.
fn height_pair(
    grid: &RegionGrid,
    x_m: f64,
    z_m: f64,
    banks: Option<f32>,
    pads: bool,
) -> (f32, f32) {
    let s = blend_weight(grid, x_m, z_m);
    let inner = &grid.inner;
    let at = taps(inner, x_m, z_m);
    let mut hi = mix_taps(at, |i| inner.elevation_m()[i]);
    if let Some(quad) = banks
        && s < 1.0
    {
        if let Some(h) = taps_shore_m(inner, at) {
            hi = h;
        } else if at.0.iter().any(|&i| inner.is_river(i)) {
            let t = at.0.map(|i| BankTap::of(inner, i));
            let join = taps_join(inner, at);
            hi = banked_m(hi, &t, at.1, at.2, inner.spacing_m() as f32, quad, join);
        }
    }
    let blended = if s > 0.0 {
        hi + (sample_clamped(&grid.apron, x_m, z_m) - hi) * s
    } else {
        hi
    };
    let (xf, zf) = (x_m as f32, z_m as f32);
    let blended = inner.falls().fold(xf, zf, blended);
    let mut water_ground = blended;
    let mut ground = blended;
    for c in grid.ground_features().iter().filter(|c| !c.is_pad()) {
        if matches!(
            c.shape,
            crate::region::ground_feature::GroundShape::Bank { .. }
                | crate::region::ground_feature::GroundShape::Bed { .. }
        ) {
            water_ground = c.height(xf, zf, water_ground);
        }
        ground = c.height(xf, zf, ground);
    }
    if pads {
        for c in inner.level_ground().near(x_m, z_m) {
            ground = c.height(xf, zf, ground);
        }
        for c in grid.ground_features().iter().filter(|c| c.is_pad()) {
            ground = c.height(xf, zf, ground);
        }
    }
    (ground, water_ground)
}

/// The rivers' own courses at a point of `field` from its [`taps`], where they meet
/// ([`crate::region::river_joins`]); `None` where its cell lists none, or a later pass has taken
/// the river off one of its texels.
fn taps_join(field: &Field, (idx, fu, fv): ([usize; 4], f32, f32)) -> Option<JoinedRiver> {
    let joins = field.river_joins();
    if joins.is_empty() || !idx.iter().all(|&i| field.is_river(i)) {
        return None;
    }
    let (i, n) = (idx[0] as u32, field.res());
    joins.read(i % n, i / n, [fu, fv], field.spacing_m() as f32)
}

/// The fine shore's height at a point of `field` from its [`taps`]; `None` where its cell has no
/// page ([`crate::region::fine_shore`]).
fn taps_shore_m(field: &Field, (idx, fu, fv): ([usize; 4], f32, f32)) -> Option<f32> {
    if field.shore().is_empty() {
        return None;
    }
    let (i, n) = (idx[0] as u32, field.res());
    field.shore().height(i % n, i / n, fu, fv)
}

/// The fine shore's height at local `(x, z)` metres, where a harbour's shore runs near
/// ([`crate::region::fine_shore`]): what [`blended_height_m`] draws there, before the ground
/// features. The sea stands at 0 m wherever it is `Some`. The pages lie inside the band where the
/// apron blends in.
pub fn shore_height_m(grid: &RegionGrid, x_m: f64, z_m: f64) -> Option<f32> {
    if grid.inner.shore().is_empty() || blend_weight(grid, x_m, z_m) > 0.0 {
        return None;
    }
    taps_shore_m(&grid.inner, taps(&grid.inner, x_m, z_m))
}

/// Upper bound on bilinear terrain height within a square centred on (x, z).
/// Include every interpolation tap touched, and the apron where its blend contributes.
pub fn nearby_height_bound_m(grid: &RegionGrid, x: f64, z: f64, radius: f64) -> f32 {
    let bound = |field: &Field| {
        let first = taps(field, x - radius, z - radius).0[0];
        let last = taps(field, x + radius, z + radius).0[3];
        let n = field.res() as usize;
        let high = |i: usize| {
            let h = field.elevation_m()[i];
            // A river's bank stands over its water.
            if field.is_river(i) {
                h.max(field.water_level_m()[i] + river_bank::BANK_RISE_MAX_M)
            } else {
                h
            }
        };
        let cell = |i: usize| [(i % n) as u32, (i / n) as u32];
        (first / n..=last / n)
            .map(|row| {
                (row * n + first % n..=row * n + last % n)
                    .map(high)
                    .fold(f32::NEG_INFINITY, f32::max)
            })
            .fold(field.shore().highest(cell(first), cell(last)), f32::max)
    };
    let peak = grid
        .ground_features()
        .iter()
        .filter(|c| c.near(x, z, radius))
        .chain(grid.inner.level_ground().within(x, z, radius))
        .map(|c| c.elevation_m)
        .fold(grid.inner.falls().highest(x, z, radius), f32::max);
    if blend_weight(
        grid,
        (x.abs() - radius).max(0.0),
        (z.abs() - radius).max(0.0),
    ) >= 1.0
    {
        return bound(&grid.apron).max(peak);
    }
    let inner = bound(&grid.inner).max(peak);
    if blend_weight(grid, x.abs() + radius, z.abs() + radius) > 0.0 {
        inner.max(bound(&grid.apron))
    } else {
        inner
    }
}

/// The apron's weight `s` in [`blended_height_m`]'s blend.
pub(crate) fn blend_weight(grid: &RegionGrid, x_m: f64, z_m: f64) -> f32 {
    let e1 = grid.inner.size_m / 2.0;
    let e0 = e1 - BLEND_APRON_TEXELS * grid.apron.spacing_m();
    smoothstep(e0, e1, x_m.abs().max(z_m.abs())) as f32
}

/// The water at a point, as drawn.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WaterSample {
    /// The water surface (m).
    pub level_m: f32,
    /// `level − `[`blended_height_m`]: positive where the water stands over the ground.
    pub thickness_m: f32,
    /// Positive inside a river's channel: `w/2` minus the distance to its centreline. About
    /// [`RIBBON_NONE_M`](crate::hydrology::params::RIBBON_NONE_M) or more over standing water.
    pub ribbon_m: f32,
    /// The river's half-width (m), as the ribbon is rebuilt from it: `ribbon_m + |offset|`
    /// (where taps of two rivers meet, the interpolated ribbon itself). About
    /// [`RIBBON_NONE_M`](crate::hydrology::params::RIBBON_NONE_M) over standing water.
    pub half_width_m: f32,
    /// The river's flow (m/s), `[east, north]` in the texel's own frame.
    pub flow: [f32; 2],
}

/// The water at local `(x, z)` metres, blended exactly as [`blended_height_m`]: each field's
/// texels are read with the same clamped bilinear weights and the two fields mixed with the
/// same `s`, quantity by quantity. Mirrored by the water shader (Task 8).
///
/// Per field: the water level, the flow, the signed centreline offset `o` and the half-width
/// `hw = ribbon + |o|` of each texel are interpolated (the river texel's f16 values, decoded);
/// after the blend, `ribbon = hw − |o|`. A sub-texel river therefore keeps its true width
/// between texels on either side of it, where interpolating the ribbon itself would lose it
/// (`ribbon` is `w/2 − |o|`, not linear across the centreline).
///
/// The crossing guard: where a field's four taps hold offsets of both signs that differ by
/// more than [`CROSSING_REACH_TEXELS`] texels, they are not one river seen from both banks (its
/// offset changes no faster than the distance between the taps) but two (side by side, or at a
/// confluence or a sharp bend). The interpolated offset would pass through 0 between them and
/// rebuild a ribbon of `hw` where no river is, so that field contributes its interpolated
/// ribbons instead, as `hw` with `o = 0`.
///
/// Where rivers meet, the inner field's cells list the rivers' own courses
/// ([`crate::region::river_joins`]), and the half-width and the offset from the centreline come
/// from those, by their weight.
///
/// Standing water (Task 8b): where none of a field's four taps is a river texel (its bits other
/// than [`RIVER_NONE`](crate::region::grid::RIVER_NONE)'s ribbon and offset), the level is interpolated over the taps that are
/// wet, `level − h > `[`DRY_BELOW_M`], alone ([`taps_level`]): a lake's or the sea's flat
/// level, not one dropping toward the dry texels' `h − NO_WATER_DROP_M`. The shoreline is then
/// the terrain's own `h = L` contour. Rivers keep the plain blend.
pub fn blended_water(grid: &RegionGrid, x_m: f64, z_m: f64) -> WaterSample {
    let (ground, water_ground) = height_pair(grid, x_m, z_m, Some(detail::FINEST_QUAD_M), true);
    sample_water(grid, x_m, z_m, ground, water_ground)
}

fn sample_water(
    grid: &RegionGrid,
    x_m: f64,
    z_m: f64,
    ground: f32,
    water_ground: f32,
) -> WaterSample {
    if let Some(w) = gorge_water(grid, x_m, z_m, ground) {
        return w;
    }
    if let Some(w) = grid.inner.falls().water(x_m as f32, z_m as f32) {
        return falls_water(w, ground, water_ground);
    }
    let s = blend_weight(grid, x_m, z_m);
    let read = |f: &Field| {
        let (t, fu, fv) = field_taps(f, x_m, z_m);
        joined(
            field_water(&t, fu, fv, f.spacing_m()),
            taps_join(f, taps(f, x_m, z_m)),
        )
    };
    // The sea of a fine shore's cell stands at 0 m, whatever its texels hold.
    let i = match shore_height_m(grid, x_m, z_m) {
        Some(_) => [0.0, RIBBON_NONE_M as f32, 0.0, 0.0, 0.0],
        None => read(&grid.inner),
    };
    // Where the apron has no weight it is not read.
    let a = if s > 0.0 { read(&grid.apron) } else { i };
    let mix = |k: usize| i[k] + (a[k] - i[k]) * s;
    let raw_level_m = mix(0);
    // Dry analytic cuts (`Pit`, `Cone`, dry `Gorge`, `Pad`) must not expose a dry field's
    // `h - NO_WATER_DROP_M` sentinel or a coastal/lake shore's level as phantom water, while
    // water-bed cuts (`Bank`, `Bed`, e.g. coastal wreck beds) remain submerged under real water.
    let base_thickness_m = raw_level_m - water_ground;
    let (level_m, thickness_m) = if ground < water_ground && base_thickness_m <= 0.0 {
        (ground + base_thickness_m, base_thickness_m)
    } else {
        (raw_level_m, raw_level_m - ground)
    };
    WaterSample {
        level_m,
        thickness_m,
        ribbon_m: mix(1) - mix(2).abs(),
        half_width_m: mix(1),
        flow: [mix(3), mix(4)],
    }
}

/// The water of a great waterfall's survey ([`crate::region::falls_ground`]) over the ground
/// folded with it: a river's channel where it runs, standing water where it does not. Mirrored in
/// `water_from` (`water.wesl`).
fn falls_water(
    w: crate::region::falls_ground::FallsWater,
    ground: f32,
    water_ground: f32,
) -> WaterSample {
    let level_m = water_ground + w.thickness_m;
    // As over a dry field: a cut in dry ground never shows a level.
    let dry = w.thickness_m <= 0.0 && ground < water_ground;
    let ribbon = match w.flow {
        [x, z] if x != 0.0 || z != 0.0 => GORGE_RIBBON_M,
        _ => RIBBON_NONE_M as f32,
    };
    WaterSample {
        level_m: if dry { ground + w.thickness_m } else { level_m },
        thickness_m: if dry { w.thickness_m } else { level_m - ground },
        ribbon_m: ribbon,
        half_width_m: ribbon,
        // Region +z is south.
        flow: [w.flow[0], -w.flow[1]],
    }
}

/// Whether any of the four taps of either field at local `(x, z)` is a river texel
/// ([`Field::is_river`]). Where none is, [`blended_water`]'s ribbon there is standing water's or
/// no river's (`+RIBBON_NONE_M` from every tap), so no river bank is near: a cheap test before
/// reading the water itself.
pub fn river_taps_near(grid: &RegionGrid, x_m: f64, z_m: f64) -> bool {
    if grid.inner.falls().near(x_m, z_m, 0.0) {
        return true;
    }
    [&grid.inner, &grid.apron]
        .into_iter()
        .any(|f| taps(f, x_m, z_m).0.iter().any(|&i| f.is_river(i)))
}

/// Whether the water at local `(x, z)` lies more than `below_m` under the drawn ground, told from
/// the four texels round it alone: a cheap test before reading the water itself. `false` says
/// nothing.
///
/// It holds where none of the four is a river texel and each has its own water lower than that
/// (`level − h`): [`blended_water`] then mixes levels and heights with the same weights, so its
/// thickness lies between theirs. [`DRY_ROUNDING_M`] covers the mixing's rounding. On a city's
/// surveyed ground, which may lie lower than the texels', it must hold over that ground too. The
/// band where the apron blends in and the ground features' reach are left to the full reading.
pub fn plainly_dry(grid: &RegionGrid, x_m: f64, z_m: f64, below_m: f32) -> bool {
    let inner = &grid.inner;
    let bare = || {
        !grid.ground_features().iter().any(|f| f.near(x_m, z_m, 1.0))
            && inner.level_ground().near(x_m, z_m).next().is_none()
            && !inner.falls().near(x_m, z_m, 1.0)
    };
    let folded = |h: f32| inner.falls().fold(x_m as f32, z_m as f32, h);
    let below_m = below_m + DRY_ROUNDING_M;
    if let Some(h) = shore_height_m(grid, x_m, z_m) {
        return folded(h) > below_m && bare();
    }
    let (levels, heights) = (inner.water_level_m(), inner.elevation_m());
    let dry = |&i: &usize| levels[i] - heights[i] < -below_m && !inner.is_river(i);
    let at = taps(inner, x_m, z_m);
    if blend_weight(grid, x_m, z_m) > 0.0 || !at.0.iter().all(dry) || !bare() {
        return false;
    }
    let highest =
        at.0.iter()
            .fold(f32::NEG_INFINITY, |a, &i| a.max(levels[i]));
    inner.falls().is_empty() || folded(mix_taps(at, |i| heights[i])) - highest > below_m
}

/// More than the mixing of [`plainly_dry`]'s four texels can round (m): an f32 height on Earth
/// is within half a millimetre.
const DRY_ROUNDING_M: f32 = 0.05;

/// Within a gorge's water ([`GroundFeature::gorge_water_at`](crate::region::ground_feature::GroundFeature::gorge_water_at)): its level over the drawn ground,
/// in place of the fields' water, which the texels drew over the land before the gorge was
/// cut. Running water is a river's channel ([`GORGE_RIBBON_M`] in from its edge) flowing down
/// the gorge; still water is standing water. Mirrored by `gorge_water` in terrain_cdlod.wesl.
fn gorge_water(grid: &RegionGrid, x_m: f64, z_m: f64, ground: f32) -> Option<WaterSample> {
    let (level_m, [fx, fz]) = crate::region::ground_feature::GroundFeature::gorge_water_at(
        grid.ground_features(),
        x_m as f32,
        z_m as f32,
    )?;
    let running = fx != 0. || fz != 0.;
    Some(WaterSample {
        level_m,
        thickness_m: level_m - ground,
        ribbon_m: if running {
            GORGE_RIBBON_M
        } else {
            RIBBON_NONE_M as f32
        },
        half_width_m: if running {
            GORGE_RIBBON_M
        } else {
            RIBBON_NONE_M as f32
        },
        // Region +z is south.
        flow: [fx, -fz],
    })
}

/// A gorge's running water's ribbon: well inside a river's channel everywhere in the gorge, so
/// the canyon's walls, not a ribbon's edge, bound it.
pub const GORGE_RIBBON_M: f32 = 500.;

/// One texel's drawn quantities, as [`blended_water`] reads them: its height, water level and
/// river texel (decoded from its f16 bits once), and whether it is a river texel
/// ([`Field::is_river`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TapTexel {
    pub h_m: f32,
    pub level_m: f32,
    pub river: [f32; 4],
    pub is_river: bool,
}

impl TapTexel {
    /// A texel with its river bits ([`Field::is_river`]'s rule on them).
    pub fn new(h_m: f32, level_m: f32, river: [u16; 4]) -> Self {
        use crate::region::grid::RIVER_NONE;
        TapTexel {
            h_m,
            level_m,
            river: decode_river(river),
            is_river: river[0] != RIVER_NONE[0] || river[3] != RIVER_NONE[3],
        }
    }
}

/// A field's four taps at local `(x, z)` (in [`taps`]' order) and their weights.
fn field_taps(f: &Field, x_m: f64, z_m: f64) -> ([TapTexel; 4], f32, f32) {
    let (idx, fu, fv) = taps(f, x_m, z_m);
    let t = idx.map(|i| TapTexel {
        h_m: f.elevation_m()[i],
        level_m: f.water_level_m()[i],
        river: decode_river(f.sampled_river(i)),
        is_river: f.is_river(i),
    });
    (t, fu, fv)
}

/// One field's drawn water from its four taps `t` (in [`taps`]' order) and bilinear weights
/// `fu`, `fv`, texels `spacing_m` apart: `[level, hw, offset, flow east, flow north]` as
/// [`blended_water`] mixes them (its crossing guard and standing-water rule included).
fn field_water(t: &[TapTexel; 4], fu: f32, fv: f32, spacing_m: f64) -> [f32; 5] {
    let level = taps_level(t, fu, fv);
    let decoded = river_taps(t);
    let hw = bilerp(
        decoded.map(|[ribbon, _, _, offset]| ribbon + offset.abs()),
        fu,
        fv,
    );
    let offset = bilerp(decoded.map(|d| d[3]), fu, fv);
    let east = bilerp(decoded.map(|d| d[1]), fu, fv);
    let north = bilerp(decoded.map(|d| d[2]), fu, fv);
    let (lo, hi) = decoded
        .iter()
        .map(|d| d[3])
        .fold((f32::MAX, f32::MIN), |(lo, hi), o| (lo.min(o), hi.max(o)));
    let reach = CROSSING_REACH_TEXELS * spacing_m as f32;
    if lo < 0.0 && hi > 0.0 && hi - lo > reach {
        let ribbon = bilerp(decoded.map(|d| d[0]), fu, fv);
        return [level, ribbon, 0.0, east, north];
    }
    [level, hw, offset, east, north]
}

/// [`field_water`]'s water with the rivers' own courses weighed in where they meet.
fn joined(water: [f32; 5], join: Option<JoinedRiver>) -> [f32; 5] {
    let [level, hw, offset, east, north] = water;
    let Some(join) = join else {
        return water;
    };
    let [hw, offset] = join.over(hw, offset);
    [level, hw, offset, east, north]
}

/// The decoded river texels of a field's four taps as [`field_water`] interpolates them. Where
/// some tap is a river, a dry tap that is no river (`level − h ≤ `[`DRY_BELOW_M`]) stands
/// outside the water: ribbon `−RIBBON_NONE_M`, offset 0, no flow. Its stored
/// [`RIVER_NONE`](crate::region::grid::RIVER_NONE) ribbon, `+RIBBON_NONE_M`, means
/// "over standing water" and would rebuild a ribbon between a river's footprint and the dry
/// ground beyond it; where the footprint's level stands over its ground (a perched river), that
/// drew a strip of water along the footprint's edge, parallel to the river. Standing water (a
/// wet tap that is no river) keeps `+RIBBON_NONE_M`, and so does every tap of a cell with no
/// river.
fn river_taps(t: &[TapTexel; 4]) -> [[f32; 4]; 4] {
    let any_river = t.iter().any(|x| x.is_river);
    t.map(|x| {
        if any_river && !x.is_river && x.level_m - x.h_m <= DRY_BELOW_M {
            [-(RIBBON_NONE_M as f32), 0.0, 0.0, 0.0]
        } else {
            x.river
        }
    })
}

/// The water [`blended_water`] draws at a point of a single field (no apron blend) from the
/// point's four taps `t` (in [`taps`]' order: `(r0, c0)`, `(r0, c0 + 1)`, `(r0 + 1, c0)`,
/// `(r0 + 1, c0 + 1)`) and its bilinear weights, texels `spacing_m` apart: exactly what
/// [`blended_water`] returns where a region's ground is that field's alone, as its inner field,
/// with the rivers' banks ([`river_bank`]). The
/// generator's drawn-water emulation (Task 11c) reads it.
pub fn water_from_taps(t: &[TapTexel; 4], fu: f32, fv: f32, spacing_m: f64) -> WaterSample {
    joined_from_taps(t, fu, fv, spacing_m, None)
}

/// [`water_from_taps`] with the rivers' own courses where they meet ([`taps_join`]).
fn joined_from_taps(
    t: &[TapTexel; 4],
    fu: f32,
    fv: f32,
    spacing_m: f64,
    join: Option<JoinedRiver>,
) -> WaterSample {
    let water = field_water(t, fu, fv, spacing_m);
    let [level_m, hw, offset, east, north] = joined(water, join);
    let ground = banked_m(
        bilerp(t.map(|x| x.h_m), fu, fv),
        &t.each_ref().map(BankTap::from),
        fu,
        fv,
        spacing_m as f32,
        detail::FINEST_QUAD_M,
        join,
    );
    WaterSample {
        level_m,
        thickness_m: level_m - ground,
        ribbon_m: hw - offset.abs(),
        half_width_m: hw,
        flow: [east, north],
    }
}

/// [`sample_field`]'s bilinear blend of four tap values (in [`taps`]' order).
fn bilerp(v: [f32; 4], fu: f32, fv: f32) -> f32 {
    let top = v[0] + (v[1] - v[0]) * fu;
    let bottom = v[2] + (v[3] - v[2]) * fu;
    top + (bottom - top) * fv
}

/// The flight floor follows the drawn water inside its ribbon and the terrain elsewhere.
pub fn blended_surface_m(grid: &RegionGrid, x_m: f64, z_m: f64) -> f32 {
    let (ground, water_ground) = height_pair(grid, x_m, z_m, Some(detail::FINEST_QUAD_M), true);
    let water = sample_water(grid, x_m, z_m, ground, water_ground);
    if water.ribbon_m >= 0.0 {
        ground.max(water.level_m)
    } else {
        ground
    }
}

/// Whether [`blended_surface_m`]'s water stands more than `over_m` (0 or more) above the ground at
/// local `(x, z)`.
pub fn water_stands_over(grid: &RegionGrid, x_m: f64, z_m: f64, over_m: f32) -> bool {
    if plainly_dry(grid, x_m, z_m, 0.0) {
        return false;
    }
    let (ground, water_ground) = height_pair(grid, x_m, z_m, Some(detail::FINEST_QUAD_M), true);
    let water = sample_water(grid, x_m, z_m, ground, water_ground);
    water.ribbon_m >= 0.0 && water.level_m > ground + over_m
}

/// One field's water level at local `(x, z)`: the bilinear level of [`sample_clamped`], except
/// over standing water. A tap is wet when `level − h > `[`DRY_BELOW_M`]; a tap whose river
/// texel's ribbon and offset are not [`RIVER_NONE`](crate::region::grid::RIVER_NONE)'s ([`Field::is_river`]) is a river. Where no
/// tap is a river and some taps are wet and some dry:
/// - if every wet tap holds the same level, that level (exactly: a lake is flat);
/// - else `n / d`, in f32: with the bilinear weights `w = [(1 − fu)(1 − fv), fu (1 − fv),
///   (1 − fu) fv, fu fv]` in tap order, `n` sums `w_k × level_k` and `d` sums `w_k` over the wet
///   taps, in tap order (all terms positive, so a small wet share loses no precision), when
///   `d > 0`.
///
/// With every tap wet, or none, the plain bilinear level.
fn taps_level(t: &[TapTexel; 4], fu: f32, fv: f32) -> f32 {
    let plain = bilerp(t.map(|x| x.level_m), fu, fv);
    let wet = |x: &TapTexel| x.level_m - x.h_m > DRY_BELOW_M;
    let wet_taps = t.iter().filter(|x| wet(x)).count();
    if t.iter().any(|x| x.is_river) || wet_taps == 0 || wet_taps == 4 {
        return plain;
    }
    let mut levels = t.iter().filter(|x| wet(x)).map(|x| x.level_m);
    let first = levels.next().expect("a wet tap");
    if levels.all(|l| l == first) {
        return first;
    }
    let w = [
        (1.0 - fu) * (1.0 - fv),
        fu * (1.0 - fv),
        (1.0 - fu) * fv,
        fu * fv,
    ];
    let (mut n, mut d) = (0.0f32, 0.0f32);
    for (k, x) in t.iter().enumerate().filter(|(_, x)| wet(x)) {
        n += w[k] * x.level_m;
        d += w[k];
    }
    if d > 0.0 { n / d } else { plain }
}

/// How far the ground has dropped below the tangent plane at a horizontal distance from the
/// camera: `d² / (2R)` with `R = 6,371,000 m` (the small-angle sagitta).
pub fn curvature_drop_m(horizontal_distance_m: f64) -> f64 {
    horizontal_distance_m * horizontal_distance_m / (2.0 * EARTH_RADIUS_M)
}

/// The unit normal of the drawn surface at local `(x, z)` metres, for a camera at horizontal
/// position `camera_xz`: the blended height minus the curvature drop, so far terrain tilts away
/// from the camera by about `d / R` (9° at 1,000 km).
///
/// Exact formula (mirrored by `terrain_normal` in `terrain_cdlod.wesl`):
/// - `e` is 8 m around a small crater and less beside a narrow bank
///   (`GroundFeature::light_step_m`), the least where several reach. Level lava beds keep the surrounding
///   slope's sampling distance to avoid exposing individual height texels.
///   Else it is one texel of the field that dominates at `(x, z)`: the inner spacing where
///   `max(|x|, |z|) < e1` (the blend's end), the apron spacing elsewhere;
/// - `west, east, north, south` are [`lit_height_m`] at `(x ∓ e, z)` and `(x, z ∓ e)`: the
///   ground without the landmark pads, so a pad's bank is lit as the land it was cut from and
///   never reads as a dark band (Giza from above); a pad alone never takes `e` to 8 m;
/// - `(dx, dz) = (x, z) − camera_xz`, in f32;
/// - `n = normalize(west − east + 2e·dx/R, 2e, north − south + 2e·dz/R)`: central differences
///   of `h − (dx² + dz²) / 2R`, whose slope is `−d/R` along the line from the camera.
pub fn surface_normal(grid: &RegionGrid, camera_xz: [f64; 2], x_m: f64, z_m: f64) -> [f32; 3] {
    let e1 = grid.inner.size_m / 2.0;
    let shaped = |c: &&crate::region::ground_feature::GroundFeature| {
        !c.is_pad()
            && !c.is_gorge_water()
            && !matches!(
                c.shape,
                crate::region::ground_feature::GroundShape::Cone {
                    depth_m: 0.,
                    slope: 0.,
                    ..
                }
            )
            && c.near(x_m, z_m, 0.)
    };
    let features = grid.ground_features().iter().filter(shaped);
    let coarse = if x_m.abs().max(z_m.abs()) < e1 {
        grid.inner.spacing_m()
    } else {
        grid.apron.spacing_m()
    };
    let falls = (grid.inner.falls()).light_step_m(x_m as f32, z_m as f32, coarse as f32);
    let steps = features.map(|c| c.light_step_m()).chain(falls);
    let e = steps.reduce(f32::min).map_or(coarse, f64::from);
    let west = lit_height_m(grid, x_m - e, z_m);
    let east = lit_height_m(grid, x_m + e, z_m);
    let north = lit_height_m(grid, x_m, z_m - e);
    let south = lit_height_m(grid, x_m, z_m + e);
    let (e, r) = (e as f32, EARTH_RADIUS_M as f32);
    let dx = (x_m - camera_xz[0]) as f32;
    let dz = (z_m - camera_xz[1]) as f32;
    let n = [
        west - east + 2.0 * e * dx / r,
        2.0 * e,
        north - south + 2.0 * e * dz / r,
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    n.map(|c| c / len)
}

/// The drawn ground's gradient (rise over run, `[d/dx, d/dz]`) at local `(x, z)` metres, for the
/// rock layers ([`strata`]): central differences of [`lit_height_m`] one inner texel either
/// side, in f32. Mirrored by `terrain_gradient` in `terrain_cdlod.wesl`. The rock-layer zones
/// lie inside the inner field's blend, so the inner spacing is the texel there.
pub fn terrain_gradient(grid: &RegionGrid, x_m: f64, z_m: f64) -> [f32; 2] {
    let e = grid.inner.spacing_m();
    let west = lit_height_m(grid, x_m - e, z_m);
    let east = lit_height_m(grid, x_m + e, z_m);
    let north = lit_height_m(grid, x_m, z_m - e);
    let south = lit_height_m(grid, x_m, z_m + e);
    let e2 = 2.0 * e as f32;
    [(east - west) / e2, (south - north) / e2]
}

/// Bilinear height at local `(x, z)` metres with the texel coordinate clamped to the field:
/// `u = clamp((x + size/2) / spacing, 0, res − 1)`, `c0 = min(floor(u), res − 2)`, `fu = u − c0`
/// (f64, then the weight rounded to f32), likewise `v`, `r0`, `fv` from `z`; then in f32
/// `top = h(r0, c0) + (h(r0, c0+1) − h(r0, c0)) × fu`, `bottom` the same on row `r0 + 1`, and
/// `top + (bottom − top) × fv`. Inside the field this is [`Field::height_at`].
fn sample_clamped(field: &Field, x_m: f64, z_m: f64) -> f32 {
    sample_field(field, x_m, z_m, |i| field.elevation_m()[i])
}

/// [`sample_clamped`] of any per-texel value `at(row × res + col)`.
fn sample_field(field: &Field, x_m: f64, z_m: f64, at: impl Fn(usize) -> f32) -> f32 {
    mix_taps(taps(field, x_m, z_m), at)
}

/// The bilinear mix of the values `at` a field's [`taps`].
fn mix_taps(
    ([i00, i10, i01, i11], fu, fv): ([usize; 4], f32, f32),
    at: impl Fn(usize) -> f32,
) -> f32 {
    let top = at(i00) + (at(i10) - at(i00)) * fu;
    let bottom = at(i01) + (at(i11) - at(i01)) * fu;
    top + (bottom - top) * fv
}

/// [`sample_clamped`]'s four texel indices, `(r0, c0)`, `(r0, c0 + 1)`, `(r0 + 1, c0)` and
/// `(r0 + 1, c0 + 1)`, and its weights `fu`, `fv`.
pub fn taps(field: &Field, x_m: f64, z_m: f64) -> ([usize; 4], f32, f32) {
    let last = f64::from(field.res() - 1);
    let spacing = field.spacing_m();
    let u = ((x_m + field.size_m / 2.0) / spacing).clamp(0.0, last);
    let v = ((z_m + field.size_m / 2.0) / spacing).clamp(0.0, last);
    let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
    let (fu, fv) = ((u - c0) as f32, (v - r0) as f32);
    let (c0, r0) = (c0 as usize, r0 as usize);
    let n = field.res() as usize;
    let i = r0 * n + c0;
    ([i, i + 1, i + n, i + n + 1], fu, fv)
}

#[cfg(test)]
mod tests;
