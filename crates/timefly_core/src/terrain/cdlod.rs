//! CDLOD patch selection and the vertex morph (design spec §6.3, parent spec §7.2).
//!
//! **Selection.** A quadtree over the square of side [`LodSettings::extent_m`] centred on the
//! region, rooted at LOD `levels − 1`. A node at LOD `L > 0` is split into its four children when
//! its footprint comes within LOD `L − 1`'s range of the camera; otherwise it is selected whole.
//! The selected patches therefore tile the square exactly, with no gaps or overlaps.
//!
//! **Distance.** Every distance here is from the camera to a point on a flat plane:
//! `√(dx² + cy² + dz²)`, where the vertical term `cy = max(camera y − ground, 0)` is the camera's
//! height above the ground under it (M4 Task 2), one number for the whole frame. It ignores the
//! terrain's height at the point itself, so a vertex's morph factor depends only on its grid
//! position and the camera, never on which patch computes it. Selection uses the same metric
//! (the nearest point of a node's footprint), so the two agree. Measuring from the ground under
//! the camera rather than from sea level is what brings the fine levels in: 2 m over a 5,000 m
//! plateau is as near the ground as 2 m over the sea. Far from the camera the ground there may
//! sit well above or below the ground under it; that only shifts where the coarse rings fall.
//!
//! **Morph.** Each vertex has a whole-number index on the finest grid (its *cell*): the patch's
//! origin cell plus its patch index times `2^lod`. An odd patch index slides toward the even
//! index below it by the morph factor, in index space, so at full morph the patch is exactly its
//! parent's grid (the odd vertices collapse onto even ones; the shader re-samples the height at
//! the morphed position, as the draft does). Sliding to "the midpoint of the even neighbours" in
//! `xz` would not move the vertex at all, since that midpoint is its own position. At full
//! morph the surface over the odd vertex's original position is the midpoint of the coarse
//! edge, as in standard CDLOD. Positions are computed from cells with one f32 operation
//! sequence, so a vertex shared by two patches is bit-identical in both.
//!
//! **Render space (M4 Task 1).** The morphed position is drawn relative to the floating render
//! origin (`timefly::render_origin`): a vertex's whole cells from the origin's cell, converted
//! to f32 exactly and scaled by the quad, so positions near the camera keep full f32 precision
//! anywhere in the field. Selection stays in region-local f64 (ruling R-P1). The shader reads
//! heights at texel coordinates made from whole cells too ([`LodSettings::field_cells`]), never
//! from render positions plus the origin, so a vertex's height does not depend on the origin.
//! This replaces the draft's `floor(world / parent + 0.5)` world-space snap (spec §7.2), which is
//! ambiguous at exactly .5 in floating point.
//!
//! **Why the shared edges agree.** The vertical term is the same for every node and every
//! vertex in a frame, so the metric is still a function of the horizontal position alone: the
//! argument below holds at any height above the ground, as it did at sea level. Between
//! same-LOD patches, a shared vertex has the same cell and the same morph factor. Between LOD
//! `L` and `L + 1` (the most they differ by), the shared edge lies outside LOD `L`'s range,
//! where the fine patch is fully morphed (its morph ends at `0.98 × range` at LOD 0,
//! `0.99 × range` above), and inside the coarse patch's no-morph zone (its morph starts at
//! `1.7 × range(L)`, beyond the fine patch's farthest point when the base range is at least
//! `2√2 / 0.7 ≈ 4.04 ×` the finest patch: the fine patch's parent comes within `range(L)` and
//! spans a diagonal of `2√2 ×` the fine patch). Both then sit on the coarse grid. The same
//! bound keeps neighbouring LODs within one of each other. The bound is in multiples of the
//! patch, whatever the quads per patch, so it holds at every one of the 20 levels, from LOD 0's
//! 4.578 m patches up; the 2% margin is 0.4 m at LOD 0, far above the f32 rounding of the morph's distances (a few
//! millimetres: render coordinates stay within about 9.4 km of the origin, where an f32 ulp is
//! under a millimetre). On the GPU the morph may fuse a multiply into the next step (Metal
//! does), which moves a partly morphed vertex by an ulp; both patches run the same operations on
//! the same numbers, so a shared vertex still agrees bit for bit (`region_gpu`'s
//! `wesl_shared_edges_agree_on_the_gpu`). The detail relief (M4 Task 5) keeps this: its octaves
//! are weighted by the quad `2^L × (1 + k)` cells wide, so a fully morphed vertex of LOD `L`
//! weighs them as the unmorphed coarse vertex it sits on does
//! ([`detail`](super::detail)'s module docs).
//!
//! **Levels (M4 Task 2, ruling R2-3).** Twenty levels of 16-quad patches: the root covers the
//! apron (2,400 km) and LOD 0's quads are `2,400,000 / (16 × 2^19) = 0.286102294921875` m, exact
//! in f32, so the region's fields still sit on whole cells (an inner texel is 1,024 cells). Task 2
//! first used 19 levels of 32 quads, which reach the same finest quad; R2-3 halved the quads per
//! patch to cut the vertex cost (each patch draws a quarter of the triangles) and added a level.
//! Patches and ranges are then the 32-quad tree's with one finer level under it: a 16-quad LOD
//! `L + 1` is the same square, with the same range, as a 32-quad LOD `L`, so at a given distance
//! the quads are twice as wide as with 32. M3's finest level, 4,687.5 m patches, is LOD 10 with
//! the same range. The finest level a camera gets is the one whose ring reaches down to its height
//! above the ground: LOD 0 within 19.5 m of it, LOD 1 at 20 m, LOD 3 at 150 m.
//!
//! Two limits on "the same as M3" (ruling R2-2):
//! - **The selection** is exactly M3's only above LOD 9's range (9,960.9375 m, about 10 km above
//!   the ground; with any crack-free base range the level under M3's finest appears below about
//!   9.5–10 km). It holds only over sea-level ground: M3 measured the camera's height from sea
//!   level, so over a plateau it coarsened further than this selection does.
//! - **The morph** differs even there: LOD 10 is no longer the finest level, so its morph band is
//!   `[0.85, 0.99]` of its ring (LOD 9's range to its own), not M3's LOD 0 band of `[0.70, 0.98]`
//!   of `[0, range]`.

use bevy_math::{DVec2, DVec3};

use super::{MORPH_END, MORPH_START, PATCH_QUADS};
use crate::region::APRON_SIZE_M;

/// LOD levels in a region: the coarsest patch covers the whole apron, the finest is
/// 4.57763671875 m (0.286102294921875 m quads; M4 Task 2 and ruling R2-3, was 10 levels of 32
/// quads down to 4,687.5 m).
const REGION_LEVELS: u32 = 20;
/// The finest LOD's outer range, in multiples of the finest patch (19.4549560546875 m; M3's
/// finest level, now LOD 10, keeps its 19,921.875 m).
///
/// Shared edges need at least `2√2 / MORPH_START ≈ 4.04` (see the module docs), and the bound
/// is nearly tight: at 4.04 a sweep put coarse shared-edge vertices at 0.9996 of their morph
/// start. 4.25 leaves 2% (0.4 m at LOD 0, 700 m at LOD 10). At M3's ten levels it selected at
/// most 532 patches over a dense sweep of the inner field at 150 m and 2 km (4.5 selected 622);
/// the twenty levels' worst case is in `MAX_TERRAIN_PATCHES` (the shell).
const REGION_BASE_RANGE_PATCHES: f64 = 4.25;

/// The quadtree's shape and the LOD ranges.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LodSettings {
    /// Quads per patch side.
    pub patch_quads: u32,
    /// LOD levels; LOD 0 is the finest, `levels − 1` the root.
    pub levels: u32,
    /// Side of a LOD 0 patch (m).
    pub finest_patch_m: f64,
    /// LOD 0's outer range (m); LOD `L`'s is `base_range_m × 2^L`.
    pub base_range_m: f64,
    /// Morph start, as a fraction of each ring (below 1, under `morph_end`).
    pub morph_start: f32,
    /// Morph end, as a fraction of each ring (below 1).
    pub morph_end: f32,
}

impl LodSettings {
    /// The region's settings: [`PATCH_QUADS`] (16) quads, 20 levels, a 4.57763671875 m finest
    /// patch (0.286102294921875 m quads; twenty levels then tile [`APRON_SIZE_M`] exactly), a
    /// 19.4549560546875 m base range, and morph fractions [`MORPH_START`] / [`MORPH_END`].
    pub fn region() -> LodSettings {
        let finest_patch_m = APRON_SIZE_M / f64::from(1u32 << (REGION_LEVELS - 1));
        LodSettings {
            patch_quads: PATCH_QUADS,
            levels: REGION_LEVELS,
            finest_patch_m,
            base_range_m: REGION_BASE_RANGE_PATCHES * finest_patch_m,
            morph_start: MORPH_START,
            morph_end: MORPH_END,
        }
    }

    /// Side of the selected square (the root patch), centred on the region.
    pub fn extent_m(&self) -> f64 {
        self.patch_size_m(self.levels.max(1) - 1)
    }

    /// Side of a finest-grid quad: one cell.
    pub fn finest_quad_m(&self) -> f64 {
        self.finest_patch_m / f64::from(self.patch_quads)
    }

    /// Side of a patch at `lod`.
    pub fn patch_size_m(&self, lod: u32) -> f64 {
        self.finest_patch_m * pow2(lod)
    }

    /// LOD `lod`'s outer range (m): beyond it, the next coarser LOD takes over.
    pub fn range_m(&self, lod: u32) -> f64 {
        self.base_range_m * pow2(lod)
    }

    /// `[start, end]` of LOD `lod`'s morph (m): the fractions `morph_start` and `morph_end` of
    /// its ring, which runs from the previous LOD's range (0 for LOD 0) to its own. With doubling
    /// ranges that is `[0.85, 0.99] × range` above LOD 0 and `[0.70, 0.98] × range` at LOD 0.
    pub fn morph_range_m(&self, lod: u32) -> [f32; 2] {
        let outer = self.range_m(lod);
        let inner = if lod == 0 { 0.0 } else { self.range_m(lod - 1) };
        let at = |fraction: f32| (inner + (outer - inner) * f64::from(fraction)) as f32;
        [at(self.morph_start), at(self.morph_end)]
    }

    /// The cells of the region centre (local `(0, 0)`) from the root's minimum corner, on each
    /// axis: half the root's side in finest quads, a whole number at any patch size.
    pub fn centre_cells(&self) -> u32 {
        (self.patch_quads << (self.levels.max(1) - 1)) / 2
    }

    /// Where a centred square field of side `size_m` with texels `spacing_m` apart lies on the
    /// finest grid: its first texel's cell from the root's minimum corner and its spacing in
    /// cells, when both are whole numbers (`None` otherwise). Every region field is: the inner
    /// field starts 3,670,016 cells in and its texels are 1,024 cells apart, and the apron starts
    /// at the corner with texels 16,384 cells apart (7,168, 2 and 32 at M3's 10 levels). The
    /// terrain shader recovers the same numbers from the field's size and spacing.
    pub fn field_cells(&self, size_m: f64, spacing_m: f64) -> Option<FieldCells> {
        let quad = self.finest_quad_m();
        let whole = |v: f64| {
            let r = v.round();
            (r == v && (0.0..=f64::from(u32::MAX)).contains(&r)).then_some(r as u32)
        };
        Some(FieldCells {
            start: whole((self.extent_m() - size_m) / 2.0 / quad)?,
            per_texel: whole(spacing_m / quad).filter(|&n| n > 0)?,
        })
    }

    /// The camera-relative distance below which a node at `lod` is split.
    fn split_range_m(&self, lod: u32) -> f64 {
        self.range_m(lod - 1)
    }
}

/// A field's place on the finest grid ([`LodSettings::field_cells`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FieldCells {
    /// Its first texel's cell, from the root's minimum corner.
    pub start: u32,
    /// Cells per texel.
    pub per_texel: u32,
}

fn pow2(n: u32) -> f64 {
    2f64.powi(n as i32)
}

/// One selected patch: a square of `patch_quads²` quads at one LOD.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Patch {
    /// The patch's minimum `(x, z)` corner (its north-west corner), local metres.
    pub origin_m: [f64; 2],
    pub size_m: f64,
    pub lod: u32,
    /// `[start, end]` camera distances (m) of this LOD's morph ([`LodSettings::morph_range_m`]).
    pub morph_range_m: [f32; 2],
}

impl Patch {
    /// The origin as whole cells of the finest grid, counted from the selected square's
    /// minimum corner. Exact: origins are multiples of the finest quad.
    pub fn origin_cells(&self, settings: &LodSettings) -> [u32; 2] {
        let half = settings.extent_m() / 2.0;
        let quad = settings.finest_quad_m();
        self.origin_m.map(|c| ((c + half) / quad).round() as u32)
    }
}

/// The patches covering the square of side [`LodSettings::extent_m`] centred on the region
/// (±[`APRON_SIZE_M`]` / 2` with [`LodSettings::region`]), for a camera at local metres
/// `camera_m` (`y` above sea level) over ground at `ground_m` (the drawn ground under it). See
/// the module docs for the rule.
pub fn select_patches(camera_m: DVec3, ground_m: f64, settings: &LodSettings) -> Vec<Patch> {
    let mut out = Vec::new();
    select_patches_into(camera_m, ground_m, settings, &mut out);
    out
}

/// Replaces the selected patches while retaining the output vector's allocation.
pub fn select_patches_into(
    camera_m: DVec3,
    ground_m: f64,
    settings: &LodSettings,
    out: &mut Vec<Patch>,
) {
    out.clear();
    let half = settings.extent_m() / 2.0;
    select_node(
        DVec2::new(camera_m.x, camera_m.z),
        vertical_term_m(camera_m.y, ground_m),
        settings,
        [-half, -half],
        settings.levels.max(1) - 1,
        out,
    );
}

/// The distance metric's vertical term: the camera's height above the ground under it, never
/// below zero (a camera under the drawn ground, which flight never allows, is at it).
fn vertical_term_m(camera_y_m: f64, ground_m: f64) -> f64 {
    (camera_y_m - ground_m).max(0.0)
}

fn select_node(
    camera_xz: DVec2,
    cy: f64,
    settings: &LodSettings,
    origin_m: [f64; 2],
    lod: u32,
    out: &mut Vec<Patch>,
) {
    let size_m = settings.patch_size_m(lod);
    if lod > 0
        && footprint_distance_m(camera_xz, cy, origin_m, size_m) < settings.split_range_m(lod)
    {
        let h = size_m / 2.0;
        for (dx, dz) in [(0.0, 0.0), (h, 0.0), (0.0, h), (h, h)] {
            let child = [origin_m[0] + dx, origin_m[1] + dz];
            select_node(camera_xz, cy, settings, child, lod - 1, out);
        }
    } else {
        out.push(Patch {
            origin_m,
            size_m,
            lod,
            morph_range_m: settings.morph_range_m(lod),
        });
    }
}

/// Distance from the camera, `cy` above the plane (the vertical term), to the nearest point of a
/// square footprint on it.
fn footprint_distance_m(camera_xz: DVec2, cy: f64, origin_m: [f64; 2], size_m: f64) -> f64 {
    let gap = |c: f64, lo: f64| (lo - c).max(c - (lo + size_m)).max(0.0);
    let dx = gap(camera_xz.x, origin_m[0]);
    let dz = gap(camera_xz.y, origin_m[1]);
    DVec3::new(dx, cy, dz).length()
}

/// The morph factor at a camera distance: `clamp((d − start) / (end − start), 0, 1)` in f32.
/// Needs `end > start`.
pub fn morph_factor(distance_m: f32, morph_range_m: [f32; 2]) -> f32 {
    let [start, end] = morph_range_m;
    ((distance_m - start) / (end - start)).clamp(0.0, 1.0)
}

/// A patch vertex's morphed `(x, z)` in render space (metres from the render origin), for
/// `grid_index` in `0..=patch_quads` on each axis, a camera at `camera_render_m` (render space,
/// `y` above sea level) over ground at `ground_m` (the selection's, `TerrainParams.origin.z` in
/// the shader) and the render origin at `origin_cells` (finest cells from the root's minimum
/// corner, as `RenderOrigin::cells` gives them). The terrain shader mirrors this exactly; every
/// step is f32 unless noted:
///
/// ```text
/// cell   = patch_origin_cells + grid_index × 2^lod            (u32, exact)
/// rel    = f32(i32(cell) − i32(origin_cells))                 (exact below 2^24 cells)
/// p      = rel × quad                                         (quad = finest_quad_m)
/// cy     = max(camera y − ground_m, 0)                        (the vertical term)
/// d      = sqrt((dx·dx + cy·cy) + dz·dz),  dx = p.x − cx, dz = p.z − cz
/// k      = morph_factor(d, morph_range_m)
/// odd    = f32(grid_index & 1)                                (per axis)
/// result = (rel − odd × k × f32(2^lod)) × quad                (per axis)
/// ```
///
/// Operations run in this order with no fused multiply-add. Shared vertices agree because each
/// depends only on its cell and the origin. Unmorphed (`k` 0 or 1), the result is one correctly
/// rounded product of whole numbers, so near the camera it is exact to a fraction of a
/// millimetre anywhere in the field. The camera's `y` and the ground enter only the distance:
/// see the module docs.
pub fn morph_vertex(
    grid_index: [u32; 2],
    patch: &Patch,
    camera_render_m: [f32; 3],
    ground_m: f32,
    origin_cells: [u32; 2],
    settings: &LodSettings,
) -> [f32; 2] {
    let first = patch.origin_cells(settings);
    let step = 1u32 << patch.lod;
    let quad = settings.finest_quad_m() as f32;
    let rel = |axis: usize| {
        let cell = first[axis] + grid_index[axis] * step;
        (cell as i32).wrapping_sub(origin_cells[axis] as i32) as f32
    };
    let rel = [rel(0), rel(1)];
    let dx = rel[0] * quad - camera_render_m[0];
    let dz = rel[1] * quad - camera_render_m[2];
    let cy = (camera_render_m[1] - ground_m).max(0.0);
    let d = (dx * dx + cy * cy + dz * dz).sqrt();
    let k = morph_factor(d, patch.morph_range_m);
    let morph = |axis: usize| {
        let odd = (grid_index[axis] & 1) as f32;
        (rel[axis] - odd * k * step as f32) * quad
    };
    [morph(0), morph(1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M3's settings: ten levels of 32-quad patches over the apron, a 4,687.5 m finest patch,
    /// the same base range in patches.
    fn m3_settings() -> LodSettings {
        let finest_patch_m = APRON_SIZE_M / 512.0;
        LodSettings {
            patch_quads: 32,
            levels: 10,
            finest_patch_m,
            base_range_m: REGION_BASE_RANGE_PATCHES * finest_patch_m,
            ..LodSettings::region()
        }
    }

    #[test]
    fn region_lods_reach_a_third_of_a_metre() {
        let s = LodSettings::region();
        assert_eq!((s.levels, s.patch_quads), (20, 16));
        assert_eq!(s.finest_quad_m(), 0.286_102_294_921_875);
        assert_eq!(s.finest_patch_m, 4.577_636_718_75);
        assert_eq!(s.extent_m(), 2_400_000.0);
        // M3's finest level is LOD 10 now, with the same range and morph above it.
        let m3 = m3_settings();
        assert_eq!(s.patch_size_m(10), m3.patch_size_m(0));
        assert_eq!(s.range_m(10), m3.range_m(0));
        for lod in 1..m3.levels {
            assert_eq!(
                s.morph_range_m(lod + 10),
                m3.morph_range_m(lod),
                "M3 LOD {lod}"
            );
        }
    }

    /// `(origin, size, lod)` of a patch, coarsened to its ancestor at `lod` or above.
    fn at_or_above(p: &Patch, lod: u32, s: &LodSettings) -> ([u64; 2], u64, u32) {
        if p.lod >= lod {
            return (p.origin_m.map(f64::to_bits), p.size_m.to_bits(), p.lod);
        }
        let size = s.patch_size_m(lod);
        let half = s.extent_m() / 2.0;
        let origin = p
            .origin_m
            .map(|c| (((c + half) / size).floor() * size - half).to_bits());
        (origin, size.to_bits(), lod)
    }

    /// High up, the fine levels change nothing coarser than M3's finest patch. Above LOD 9's
    /// range (9,960.9375 m) over sea-level ground the selection is exactly M3's, LOD for LOD
    /// (M3's LOD `L` is LOD `L + 10`). At 8,000 m it is M3's with only M3's finest patches
    /// split: LOD 9 comes within its range under the camera, LOD 8 (4,980 m) does not.
    #[test]
    fn high_flight_selects_what_m3_did() {
        let s = LodSettings::region();
        let m3 = m3_settings();
        assert_eq!(s.range_m(9), 9_960.937_5);
        let mut split = 0;
        for k in 0..60 {
            let t = f64::from(k) / 59.0;
            let (x, z) = (-150_000.0 + 300_000.0 * t, 140_000.0 * (7.0 * t).sin());
            let old = |y: f64| -> Vec<_> {
                select_patches(DVec3::new(x, y, z), 0.0, &m3)
                    .iter()
                    .map(|p| (p.origin_m.map(f64::to_bits), p.size_m.to_bits(), p.lod + 10))
                    .collect()
            };
            // Exactly M3's above LOD 9's range.
            let y = 10_000.0;
            let now: Vec<_> = select_patches(DVec3::new(x, y, z), 0.0, &s)
                .iter()
                .map(|p| (p.origin_m.map(f64::to_bits), p.size_m.to_bits(), p.lod))
                .collect();
            assert_eq!(now, old(y), "camera ({x}, {y}, {z})");
            // At 8,000 m: M3's, once coarsened to LOD 10, and nothing finer than LOD 9.
            let y = 8_000.0;
            let now = select_patches(DVec3::new(x, y, z), 0.0, &s);
            assert!(now.iter().all(|p| p.lod >= 9), "camera ({x}, {y}, {z})");
            split += now.iter().filter(|p| p.lod == 9).count();
            let mut coarse: Vec<_> = now.iter().map(|p| at_or_above(p, 10, &s)).collect();
            coarse.dedup();
            assert_eq!(coarse, old(y), "camera ({x}, {y}, {z})");
        }
        assert!(split > 0, "8,000 m never selected LOD 9");
    }
}
