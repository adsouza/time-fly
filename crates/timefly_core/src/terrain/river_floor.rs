//! River floors for coarse terrain vertices (the Grand Canyon bug shots of 2026-11-28).
//!
//! A terrain vertex reads the height fields at one point. Where its quad is wider than a field
//! texel, a river in a gorge narrower than the quad shows only where a vertex happens to land in
//! the gorge: elsewhere the quad's triangles span rim to rim above the water and hide it, and
//! the river draws as evenly spaced dashes, one per quad. So a coarse vertex is lowered to the
//! lowest wet river texel near it, its **river floor**, and every quad a river crosses dips
//! under the water.
//!
//! The rule, for a field whose first texel is `start` finest cells from the root's minimum corner
//! and whose texels are `T = 2^t` cells apart ([`LodSettings::field_cells`]; other fields have
//! no floors):
//!
//! ```text
//! A vertex of LOD L at cell c has a floor only if 2^L > T (its quad is wider than a texel).
//! j = L − t (the pyramid level); n = floor((c − start) / 2^L) per axis.
//! Level-j cell m covers texels [m·2^j, (m + 1)·2^j) on each axis; the level has res >> j cells
//! a side and its last cell runs on to the field's last texel (the texture's mip sizes floor).
//! A cell index past the last that still starts inside the field means the last cell; a cell
//! starting outside the field (or below 0) holds nothing.
//! floor(L, c) = the least elevation over the wet river texels (river texels whose water level
//!   stands over their ground) in level-j cells {n − 1, n} × {n − 1, n}; none: no floor.
//! ```
//!
//! On the region's lattice a LOD `L` vertex sits on a multiple of `2^L` cells and the inner field
//! starts on a multiple of 2^19, so `c − start = n·2^L` exactly and the cells cover texels
//! `[t − q, t + q)` around the vertex's texel `t`, `q = 2^L / T`: every quad with a wet river
//! texel in it (corners included) has all four corners at or below that texel's ground.
//!
//! The floors come from the inner field (the apron's texels are too coarse to hold a gorge) and
//! lower the blended height `h`, `min(h, floor)`, so quads whose corners reach into the blend
//! band dip too ([`super::drawn_ground::vertex_ground_m`]; `river_lowered` in
//! `terrain_cdlod.wesl`). A morphing vertex blends the lowered heights of its own LOD at its own
//! cell and of the next LOD at the cell it slides to, `mix(min(h, floor(L, c)), min(h,
//! floor(L + 1, c − odd·2^L)), k)`, so a fully morphed vertex matches the coarser patch beside
//! it. The shader reads the floors from the height texture's mip levels: mip `j ≥ 1` holds
//! [`river_floor_levels`]'s level `j` (mip 0 is the heights); [`river_floor_m`] scans the same
//! cells' texels.
//!
//! Plains rivers barely move (their bed is metres under the banks); a gorge becomes a trench
//! about two quads wide at range, deep enough for the water to show along its whole length.
//!
//! **Standing water** (the sea, tidal channels, lakes) needs the same, or the ground bridges the
//! Hudson and the East River from high up and shows their beds as sand (New York from 91 km,
//! 2026-12-27). Lowering whole shores to the bed would flatten sea cliffs seen from the side, so
//! a corner sinks only to [`SHORE_SINK_M`] under the least standing level in the same cells
//! (**shore level**), and only where it stands little higher than that for its quad's width
//! ([`shore_share`]): a quad is a small part of its distance, so the move is a few pixels at most.
//! The dry corners of the water's own mesh come down to the shore level by the same share
//! ([`river_surface_m`]), so the water stays over the ground. The shore levels are the second
//! channel of the height texture's and the water texture's mips.
//!
//! **Fine shores** ([`crate::region::fine_shore`]) draw a river between two texels, so quads as
//! wide as a texel, or half as wide, can bridge it too (the Chao Phraya at Bangkok from 9 km,
//! 2026-12-29). There a corner takes the sea's level from the pages of the cells it touches
//! ([`touches_fine_water`]), and a cell with such water counts as a texel of standing water in
//! the mips.

use super::cdlod::LodSettings;
use super::detail::{FINEST_QUAD_M, smoothstep_f32};
use crate::region::grid::Field;

/// A cell with no wet river texel: `min(h, RIVER_FLOOR_NONE) = h`, and finite, so a blend
/// between two lowered heights stays finite.
pub const RIVER_FLOOR_NONE: f32 = f32::MAX;

/// Whether texel `i` is a river with its water over its ground.
pub fn is_wet_river(field: &Field, i: usize) -> bool {
    field.is_river(i) && field.water_level_m()[i] > field.elevation_m()[i]
}

/// Whether texel `i` is standing water (the sea, a lake, a tidal channel) over its ground.
pub fn is_wet_standing(field: &Field, i: usize) -> bool {
    !field.is_river(i) && field.water_level_m()[i] > field.elevation_m()[i]
}

/// The level standing at texel `i`, or in the fine shore of the cell it begins.
fn standing_level_m(field: &Field, i: usize) -> Option<f32> {
    let own = is_wet_standing(field, i).then(|| field.water_level_m()[i]);
    let (col, row) = (i as u32 % field.res(), i as u32 / field.res());
    let fine = field.shore().wet(col, row).then_some(SEA_LEVEL_M);
    own.into_iter().chain(fine).reduce(f32::min)
}

/// The level a wet river's texel `i` gives of `values`.
fn wet_river_of(values: &[f32]) -> impl Fn(&Field, usize) -> Option<f32> {
    |field, i| is_wet_river(field, i).then(|| values[i])
}

/// Where the sea stands in a fine shore's pages (m).
const SEA_LEVEL_M: f32 = 0.0;

/// How far (m) under the shore level a lowered corner sits: more than the water's mesh sits
/// under dry ground (`DRY_SINK_M` in the shell), so a corner lowered by half is under it too.
pub const SHORE_SINK_M: f32 = 8.0;

/// A corner's height over the shore level, as a share of its quad's width, up to which it is
/// lowered in full and from which it isn't at all.
pub const SHORE_RISE_SHARE: [f32; 2] = [0.05, 0.12];

/// How much of the way a corner with ground at `ground_m` and quads `quad_m` wide goes down to
/// the shore level `shore_m` ([`SHORE_RISE_SHARE`]). Mirrored by `shore_share` in
/// `terrain_cdlod.wesl`.
pub fn shore_share(ground_m: f32, shore_m: f32, quad_m: f32) -> f32 {
    if shore_m >= RIVER_FLOOR_NONE {
        return 0.0;
    }
    let [full, none] = SHORE_RISE_SHARE;
    1.0 - smoothstep_f32(full, none, (ground_m - shore_m) / quad_m)
}

/// Ground `h` lowered under the standing water beside it ([`shore_share`]). Mirrored by
/// `shore_lowered` in `terrain_cdlod.wesl`.
fn shore_lowered_m(h: f32, shore_m: f32, quad_m: f32) -> f32 {
    let share = shore_share(h, shore_m, quad_m);
    if share <= 0.0 {
        return h;
    }
    h + (h.min(shore_m - SHORE_SINK_M) - h) * share
}

/// The field's first texel in cells and `log2` of its texel spacing in cells, when the spacing is
/// a whole power of two of cells (`None`: the field has no floors).
fn layout(field: &Field, settings: &LodSettings) -> Option<(u32, u32)> {
    let cells = settings.field_cells(field.size_m, field.spacing_m())?;
    cells
        .per_texel
        .is_power_of_two()
        .then(|| (cells.start, cells.per_texel.trailing_zeros()))
}

/// The texel range `[a, b)` of level-`j` cell `m` on one axis of a `res`-texel field, with the
/// last cell running on to the field's edge; `None` for a cell starting outside the field.
fn cell_texels(res: u32, j: u32, m: i64) -> Option<(u32, u32)> {
    let size = i64::from(res >> j);
    if size == 0 || m < 0 || (m << j) >= i64::from(res) {
        return None;
    }
    let m = m.min(size - 1);
    let a = (m << j) as u32;
    let b = if m == size - 1 {
        res
    } else {
        ((m + 1) << j) as u32
    };
    Some((a, b))
}

/// The pyramid level and the cells (`[n − 1, n]` per axis) a LOD `lod` vertex at `cell` reads,
/// or `None` where its quad is no wider than a texel or the field has no floors.
fn floor_cells(
    field: &Field,
    settings: &LodSettings,
    cell: [u32; 2],
    lod: u32,
) -> Option<(u32, [[i64; 2]; 2])> {
    let (start, shift) = layout(field, settings)?;
    if lod <= shift {
        return None;
    }
    let n = |axis: usize| (i64::from(cell[axis]) - i64::from(start)).div_euclid(1i64 << lod);
    let (nx, ny) = (n(0), n(1));
    Some((lod - shift, [[nx - 1, nx], [ny - 1, ny]]))
}

/// The least elevation of a wet river texel in level-`j` cell `(mx, my)`, or
/// [`RIVER_FLOOR_NONE`].
fn cell_floor(field: &Field, j: u32, mx: i64, my: i64) -> f32 {
    cell_least(field, wet_river_of(field.elevation_m()), j, mx, my)
}

/// The least that `value` gives over the texels of level-`j` cell `(mx, my)`, or
/// [`RIVER_FLOOR_NONE`].
fn cell_least(
    field: &Field,
    value: impl Fn(&Field, usize) -> Option<f32>,
    j: u32,
    mx: i64,
    my: i64,
) -> f32 {
    let (Some((x0, x1)), Some((y0, y1))) = (
        cell_texels(field.res(), j, mx),
        cell_texels(field.res(), j, my),
    ) else {
        return RIVER_FLOOR_NONE;
    };
    let n = field.res() as usize;
    let mut least = RIVER_FLOOR_NONE;
    for row in y0 as usize..y1 as usize {
        for col in x0 as usize..x1 as usize {
            let i = row * n + col;
            least = least.min(value(field, i).unwrap_or(RIVER_FLOOR_NONE));
        }
    }
    least
}

/// The river floor of a LOD `lod` vertex at `cell` in `field` (module docs), by scanning the
/// texels of its cells: [`RIVER_FLOOR_NONE`] where it has none. The CPU reference of the
/// shader's mip reads.
pub fn river_floor_m(field: &Field, settings: &LodSettings, cell: [u32; 2], lod: u32) -> f32 {
    let Some((j, [xs, ys])) = floor_cells(field, settings, cell, lod) else {
        return RIVER_FLOOR_NONE;
    };
    let mut least = RIVER_FLOOR_NONE;
    for my in ys {
        for mx in xs {
            least = least.min(cell_floor(field, j, mx, my));
        }
    }
    least
}

/// Whether a LOD `lod` vertex at `cell` touches a cell of texels whose fine shore holds water,
/// where its quads are as wide as a texel or half as wide. Narrower ones follow the shore, and
/// wider ones read the mips. Mirrored by `touches_fine_water` in `terrain_cdlod.wesl`.
fn touches_fine_water(field: &Field, settings: &LodSettings, cell: [u32; 2], lod: u32) -> bool {
    let Some((start, shift)) = layout(field, settings) else {
        return false;
    };
    if field.shore().is_empty() || lod > shift || lod + 1 < shift {
        return false;
    }
    let [xs, ys] = cell.map(|c| {
        let at = i64::from(c) - i64::from(start);
        [(at - 1) >> shift, at >> shift]
    });
    let wet = |x: i64, y: i64| {
        let at = (u32::try_from(x).ok()).zip(u32::try_from(y).ok());
        at.is_some_and(|(col, row)| field.shore().wet(col, row))
    };
    ys.into_iter().any(|y| xs.into_iter().any(|x| wet(x, y)))
}

/// The least standing water level in a LOD `lod` vertex's cells, by the same scan as
/// [`river_floor_m`], or in the fine shores it touches: [`RIVER_FLOOR_NONE`] where there is none.
pub fn shore_level_m(field: &Field, settings: &LodSettings, cell: [u32; 2], lod: u32) -> f32 {
    if touches_fine_water(field, settings, cell, lod) {
        return SEA_LEVEL_M;
    }
    let Some((j, [xs, ys])) = floor_cells(field, settings, cell, lod) else {
        return RIVER_FLOOR_NONE;
    };
    let mut least = RIVER_FLOOR_NONE;
    for my in ys {
        for mx in xs {
            least = least.min(cell_least(field, standing_level_m, j, mx, my));
        }
    }
    least
}

/// The ground `h` of a LOD `lod` vertex at `cell`, lowered onto its river floor and under the
/// standing water in its cells (module docs). The CPU twin of `lod_lowered` in
/// `terrain_cdlod.wesl`.
pub fn lowered_m(field: &Field, settings: &LodSettings, cell: [u32; 2], lod: u32, h: f32) -> f32 {
    let shore = shore_level_m(field, settings, cell, lod);
    h.min(river_floor_m(field, settings, cell, lod))
        .min(shore_lowered_m(h, shore, quad_m(lod)))
}

/// The width (m) of a LOD `lod` quad.
fn quad_m(lod: u32) -> f32 {
    FINEST_QUAD_M * (1u32 << lod) as f32
}

/// The pyramid cells a LOD `lod` vertex at `cell` reads (the shader's `river_mip`): level
/// `level` ≥ 1 of [`river_floor_levels`] or [`river_surface_levels`] (element `level − 1`),
/// cells `first..=last` per axis, the folded last cell standing for a cell past it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RiverMip {
    pub level: u32,
    pub first: [u32; 2],
    pub last: [u32; 2],
}

/// The footprint of a LOD `lod` vertex at `cell` in the field's river pyramid ([`RiverMip`]), or
/// `None` where its quad is no wider than a texel, the field has no floors, or its cells all
/// start outside the field. Clamped as `river_mip` in `terrain_cdlod.wesl` clamps them.
pub fn river_mip(
    field: &Field,
    settings: &LodSettings,
    cell: [u32; 2],
    lod: u32,
) -> Option<RiverMip> {
    let (j, cells) = floor_cells(field, settings, cell, lod)?;
    let res = i64::from(field.res());
    let edge = (res >> j) - 1;
    if edge < 0 {
        return None;
    }
    let mut first = [0u32; 2];
    let mut last = [0u32; 2];
    for axis in 0..2 {
        let [lo, hi] = cells[axis];
        let (lo, hi) = (lo.max(0), hi.min((res - 1) >> j));
        if lo > hi {
            return None;
        }
        first[axis] = lo.min(edge) as u32;
        last[axis] = hi.min(edge) as u32;
    }
    Some(RiverMip {
        level: j,
        first,
        last,
    })
}

/// The level the coarse water draws at a dry LOD `lod` corner at `cell` over ground at
/// `ground_m`, whose own level is `height`: the least wet river surface in its floor footprint
/// ([`river_mip`]) read from `rivers` ([`river_surface_levels`] of `field`), or `height` where
/// that is lower or there is none; and down to the shore level read from `shores`
/// ([`shore_levels`]), or a fine shore's it touches, by the share the ground there goes
/// ([`shore_share`]). The CPU twin of `river_surface` in `terrain_cdlod.wesl`, through the same pyramid; the
/// manual GPU test `coarse_water_corners_draw_at_the_channel_level` compares the two.
pub fn river_surface_m(
    field: &Field,
    [rivers, shores]: [&[Vec<f32>]; 2],
    settings: &LodSettings,
    cell: [u32; 2],
    lod: u32,
    height: f32,
    ground_m: f32,
) -> f32 {
    let lowered = |level: f32, shore: f32| {
        let share = shore_share(ground_m, shore, quad_m(lod));
        if share > 0.0 {
            level.min(height + (height.min(shore) - height) * share)
        } else {
            level
        }
    };
    if touches_fine_water(field, settings, cell, lod) {
        return lowered(height, SEA_LEVEL_M);
    }
    let Some(mip) = river_mip(field, settings, cell, lod) else {
        return height;
    };
    let side = (field.res() >> mip.level) as usize;
    let least = |levels: &[Vec<f32>]| {
        let mut least = RIVER_FLOOR_NONE;
        if let Some(level) = levels.get(mip.level as usize - 1) {
            for y in mip.first[1]..=mip.last[1] {
                for x in mip.first[0]..=mip.last[0] {
                    least = least.min(level[y as usize * side + x as usize]);
                }
            }
        }
        least
    };
    lowered(height.min(least(rivers)), least(shores))
}

/// Mip levels `1..=floor(log2(res))` of the field's height texture: element `j − 1` is level `j`,
/// `res >> j` cells a side in row-major order (row 0 north, as the heights), each the least
/// elevation of a wet river texel in its cell, or [`RIVER_FLOOR_NONE`].
pub fn river_floor_levels(field: &Field) -> Vec<Vec<f32>> {
    min_levels(field, wet_river_of(field.elevation_m()))
}

/// The least wet river surface at each mip cell, using the same footprint as the bed.
pub fn river_surface_levels(field: &Field) -> Vec<Vec<f32>> {
    min_levels(field, wet_river_of(field.water_level_m()))
}

/// The least standing water level at each mip cell ([`shore_level_m`]), as
/// [`river_floor_levels`] lays them out.
pub fn shore_levels(field: &Field) -> Vec<Vec<f32>> {
    min_levels(field, standing_level_m)
}

fn min_levels(field: &Field, value: impl Fn(&Field, usize) -> Option<f32>) -> Vec<Vec<f32>> {
    let mut side = field.res() as usize;
    let mut levels: Vec<Vec<f32>> = Vec::new();
    while side >= 2 {
        let next = side / 2;
        let mut level = vec![RIVER_FLOOR_NONE; next * next];
        for row in 0..side {
            for col in 0..side {
                let i = row * side + col;
                let height = match levels.last() {
                    Some(children) => children[i],
                    None => value(field, i).unwrap_or(RIVER_FLOOR_NONE),
                };
                // Odd final rows and columns fold into the last parent.
                let parent = (row / 2).min(next - 1) * next + (col / 2).min(next - 1);
                level[parent] = level[parent].min(height);
            }
        }
        levels.push(level);
        side = next;
    }
    levels
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::region::fine_shore::{FineShore, SHORE_NODES};
    use crate::region::grid::encode_river;

    /// A 33-texel field at 1,000 m with wet river texels at `wet` (200 m ground, 210 m water)
    /// and a dry river texel (water under its ground) at `dry`.
    fn field(wet: &[(usize, usize, f32)], dry: (usize, usize)) -> Field {
        let res = 33usize;
        let mut f = Field::dry(
            res as u32,
            crate::region::REGION_SIZE_M,
            vec![1_000.0; res * res],
            vec![[0; 4]; res * res],
        );
        for &(c, r, h) in wet {
            let i = r * res + c;
            f.elevation_m_mut()[i] = h;
            f.water_level_m_mut()[i] = h + 10.0;
            f.river_mut()[i] = encode_river(5.0, 1.0, 0.0, 0.0);
        }
        let i = dry.1 * res + dry.0;
        f.elevation_m_mut()[i] = 50.0;
        f.water_level_m_mut()[i] = 40.0;
        f.river_mut()[i] = encode_river(5.0, 1.0, 0.0, 0.0);
        f
    }

    /// Flat land `land_m` high with a tidal channel one texel wide (its bed 10 m under the sea)
    /// down column 18, in the region's own texels' proportions.
    fn channel(land_m: f32) -> Field {
        let res = 33usize;
        let mut f = Field::dry(
            res as u32,
            crate::region::REGION_SIZE_M,
            vec![land_m; res * res],
            vec![[0; 4]; res * res],
        );
        for row in 0..res {
            let i = row * res + 18;
            f.elevation_m_mut()[i] = -10.0;
            f.water_level_m_mut()[i] = 0.0;
        }
        f
    }

    /// New York from 91 km (2026-12-27): quads wider than a tidal channel bridged it and showed
    /// its bed as sand. Every dry corner whose cells hold the channel now goes under the sea's
    /// level, and the water's mesh there stays over the ground, at every share of the way down.
    #[test]
    fn coarse_corners_beside_a_tidal_channel_sink_under_its_water() {
        let s = LodSettings::region();
        let (_, shift) = texel_cell(&channel(1.0), &s, 0, 0);
        let lod = shift + 2;
        let quad = quad_m(lod);
        let (mut full, mut part) = (0, 0);
        for step in 0..=24 {
            let land = 1.0 + quad * 0.006 * step as f32;
            let f = channel(land);
            let (rivers, shores) = (river_surface_levels(&f), shore_levels(&f));
            for col in [16, 20] {
                let (cell, _) = texel_cell(&f, &s, col, 16);
                assert_eq!(shore_level_m(&f, &s, cell, lod), 0.0);
                let ground = lowered_m(&f, &s, cell, lod, land);
                let share = shore_share(land, 0.0, quad);
                // The water's own corner sits 4 m under dry ground (`DRY_SINK_M`).
                let own = land - 4.0;
                let water = river_surface_m(&f, [&rivers, &shores], &s, cell, lod, own, land);
                if share >= 1.0 {
                    assert!((ground + SHORE_SINK_M).abs() < 1e-2, "{land} m: {ground}");
                    assert!(water.abs() < 1e-2 || land < 4.0, "{land} m: {water}");
                    full += 1;
                } else if share > 0.35 {
                    assert!(water > ground, "{land} m: water {water}, ground {ground}");
                    part += 1;
                }
            }
            // Out of the channel's cells nothing moves.
            let (cell, _) = texel_cell(&f, &s, 8, 16);
            assert_eq!(lowered_m(&f, &s, cell, lod, land), land);
        }
        assert!(
            full > 5 && part > 3,
            "{full} lowered in full, {part} in part"
        );
    }

    /// Bangkok from 9 km (2026-12-29): the river ran between the texels, so quads as wide as a
    /// texel, or half as wide, bridged it. Every corner of a cell with a fine shore's water sinks
    /// under it, the cells beside it keep their height, and so do quads that follow the shore.
    #[test]
    fn quads_do_not_bridge_the_water_of_a_fine_shore() {
        let s = LodSettings::region();
        let mut f = channel(3.0);
        let page = |k: usize| if k % SHORE_NODES == 4 { -2.0 } else { 3.0 };
        let shore = BTreeMap::from([((10, 6), std::array::from_fn(page))]);
        f.set_shore(FineShore::new(&shore));
        let (corner, shift) = texel_cell(&f, &s, 6, 10);
        let (rivers, shores) = (river_surface_levels(&f), shore_levels(&f));
        for lod in [shift - 1, shift] {
            let step = 1u32 << lod;
            let texel = 1u32 << shift;
            for (dx, dz) in (0..=texel)
                .step_by(step as usize)
                .flat_map(|x| (0..=texel).step_by(step as usize).map(move |z| (x, z)))
            {
                let cell = [corner[0] + dx, corner[1] + dz];
                assert_eq!(lowered_m(&f, &s, cell, lod, 3.0), -SHORE_SINK_M);
                // The water's own corner sits 4 m under dry ground.
                let water = river_surface_m(&f, [&rivers, &shores], &s, cell, lod, -1.0, 3.0);
                assert_eq!(water, -1.0);
            }
            for beside in [
                [corner[0] - step, corner[1]],
                [corner[0], corner[1] + texel + step],
            ] {
                assert_eq!(lowered_m(&f, &s, beside, lod, 3.0), 3.0);
            }
        }
        assert_eq!(lowered_m(&f, &s, corner, shift - 2, 3.0), 3.0);
        // Wider quads find it in the mips, as the water's corners do.
        assert_eq!(shore_level_m(&f, &s, corner, shift + 1), 0.0);
        assert_eq!(shores[0][5 * 16 + 3], 0.0);
    }

    /// Ground much higher than the water for its quad's width keeps its height, so a sea cliff's
    /// outline stays; and quads no wider than a texel are drawn as they were.
    #[test]
    fn sea_cliffs_and_fine_quads_keep_their_height() {
        let s = LodSettings::region();
        let (_, shift) = texel_cell(&channel(1.0), &s, 0, 0);
        let lod = shift + 2;
        let cliff = quad_m(lod) * SHORE_RISE_SHARE[1] + 1.0;
        let f = channel(cliff);
        let (cell, _) = texel_cell(&f, &s, 16, 16);
        assert_eq!(lowered_m(&f, &s, cell, lod, cliff), cliff);
        let f = channel(30.0);
        assert_eq!(lowered_m(&f, &s, cell, shift, 30.0), 30.0);
        assert_eq!(shore_level_m(&f, &s, cell, shift), RIVER_FLOOR_NONE);
    }

    /// The shore levels' mips hold what a scan of the texels gives, and rivers count for nothing
    /// in them.
    #[test]
    fn the_shore_mips_match_a_texel_scan() {
        let mut f = field(&[(3, 3, 100.0)], (0, 0));
        for (i, level) in [(17 * 33 + 17, 40.0), (32 * 33 + 32, 7.0)] {
            f.water_level_m_mut()[i] = level;
            f.elevation_m_mut()[i] = level - 3.0;
        }
        let shores = shore_levels(&f);
        let mut held = 0;
        for (k, level) in shores.iter().enumerate() {
            let side = 33usize >> (k + 1);
            for my in 0..side {
                for mx in 0..side {
                    let j = k as u32 + 1;
                    let want = cell_least(&f, standing_level_m, j, mx as i64, my as i64);
                    assert_eq!(level[my * side + mx], want, "level {j} cell ({mx}, {my})");
                    held += usize::from(want < RIVER_FLOOR_NONE);
                }
            }
        }
        assert!(held >= 5, "{held}");
        assert_eq!(shores[0][16 + 1], RIVER_FLOOR_NONE);
    }

    /// Every pyramid cell holds the scanned minimum of its texels, the folded last cell included
    /// (texel 32 of 33 belongs to each level's last cell), and dry rivers and land count for
    /// nothing.
    #[test]
    fn pyramid_cells_hold_the_least_wet_river_ground() {
        let f = field(&[(32, 5, 300.0), (3, 32, 250.0), (17, 17, 120.0)], (9, 9));
        let levels = river_floor_levels(&f);
        assert_eq!(levels.len(), 5, "33 texels: mips 1 to 5");
        for (k, level) in levels.iter().enumerate() {
            let j = k as u32 + 1;
            let size = (33 >> j) as usize;
            assert_eq!(level.len(), size * size);
            for my in 0..size {
                for mx in 0..size {
                    let want = cell_floor(&f, j, mx as i64, my as i64);
                    assert_eq!(level[my * size + mx], want, "level {j} cell ({mx}, {my})");
                }
            }
            let last = size - 1;
            let at = |col: usize, row: usize| level[row.min(last) * size + col.min(last)];
            if j < 5 {
                // Texel 32 sits past `size << j`: only the folded last cell holds it.
                assert_eq!(at(32 >> j, 5 >> j), 300.0, "level {j}: the last column");
                assert_eq!(at(3 >> j, 32 >> j), 250.0, "level {j}: the last row");
                // The dry river at (9, 9) shares no cell with a wet texel below level 5.
                assert_eq!(
                    at(9 >> j, 9 >> j),
                    RIVER_FLOOR_NONE,
                    "level {j}: a dry river"
                );
            } else {
                assert_eq!(
                    level,
                    &vec![120.0],
                    "level 5: one cell, the least wet ground"
                );
            }
        }
    }

    #[test]
    fn a_channel_between_dry_quad_corners_bounds_the_water_at_its_level() {
        let f = field(&[(3, 3, 100.0)], (0, 0));
        // At LOD with four texels per quad the dry (0,0)..(4,4) corners
        // share mip cell (0,0), containing the channel but no wet corner.
        let levels = river_surface_levels(&f);
        assert_eq!(levels[1][0], 110.0);
        assert_eq!(levels[1][1], RIVER_FLOOR_NONE);
        assert_eq!(river_floor_levels(&f)[1][0], 100.0);
    }

    /// The cell, and `log2` of the cells per texel, of texel (`col`, `row`) of `f`.
    fn texel_cell(f: &Field, s: &LodSettings, col: u32, row: u32) -> ([u32; 2], u32) {
        let cells = s.field_cells(f.size_m, f.spacing_m()).expect("whole cells");
        assert!(cells.per_texel.is_power_of_two());
        let at = |t: u32| cells.start + t * cells.per_texel;
        ([at(col), at(row)], cells.per_texel.trailing_zeros())
    }

    /// The least wet river surface over the texels of a vertex's floor cells, scanned texel by
    /// texel (the cells' own ranges, [`cell_texels`]), or [`RIVER_FLOOR_NONE`].
    fn scanned_surface(f: &Field, s: &LodSettings, cell: [u32; 2], lod: u32) -> f32 {
        let Some((j, [xs, ys])) = floor_cells(f, s, cell, lod) else {
            return RIVER_FLOOR_NONE;
        };
        let n = f.res() as usize;
        let mut least = RIVER_FLOOR_NONE;
        for my in ys {
            for mx in xs {
                let (Some((x0, x1)), Some((y0, y1))) =
                    (cell_texels(f.res(), j, mx), cell_texels(f.res(), j, my))
                else {
                    continue;
                };
                for row in y0 as usize..y1 as usize {
                    for col in x0 as usize..x1 as usize {
                        let i = row * n + col;
                        if is_wet_river(f, i) {
                            least = least.min(f.water_level_m()[i]);
                        }
                    }
                }
            }
        }
        least
    }

    /// The CPU twin of the shader's `river_surface` reads the mip pyramid through the shader's
    /// clamped footprint; a texel scan of the same cells agrees at every vertex of every LOD
    /// with a floor, the field's folded last row and column and its outside included.
    #[test]
    fn the_surface_twin_matches_a_texel_scan() {
        let f = field(
            &[
                (32, 5, 300.0),
                (3, 32, 250.0),
                (17, 17, 120.0),
                (31, 31, 80.0),
            ],
            (9, 9),
        );
        let s = LodSettings::region();
        let levels = river_surface_levels(&f);
        let (origin, shift) = texel_cell(&f, &s, 0, 0);
        let (mut bounded, mut kept) = (0, 0);
        for lod in shift + 1..=shift + 6 {
            let step = 1u32 << lod;
            // From three cells before the field to three past it, where only the clamps hold.
            let span = (f.res() << shift) / step + 7;
            for gy in 0..=span {
                for gx in 0..=span {
                    let cell = [
                        (origin[0] + gx * step).saturating_sub(3 * step),
                        (origin[1] + gy * step).saturating_sub(3 * step),
                    ];
                    let height = 1_000.0_f32;
                    let want = height.min(scanned_surface(&f, &s, cell, lod));
                    let got = river_surface_m(&f, [&levels, &[]], &s, cell, lod, height, height);
                    assert_eq!(got, want, "LOD {lod} at {cell:?}");
                    if got < height {
                        bounded += 1;
                    } else {
                        kept += 1;
                    }
                }
            }
            // No floor at or below a texel's width.
            let (cell, _) = texel_cell(&f, &s, 17, 17);
            let got = river_surface_m(&f, [&levels, &[]], &s, cell, shift, 990.0, 994.0);
            assert_eq!(got, 990.0);
        }
        assert!(bounded > 20 && kept > 20, "{bounded} bounded, {kept} kept");
    }

    /// The CPU side of the GPU test `coarse_water_corners_draw_at_the_channel_level`: at a LOD
    /// four texels wide, the four dry corners round a one-texel channel draw at its level, a
    /// lower own level stays, and a corner a quad away keeps its own.
    #[test]
    fn coarse_water_corners_take_the_channel_level() {
        let f = field(&[(3, 3, 100.0)], (20, 20));
        let s = LodSettings::region();
        let levels = river_surface_levels(&f);
        let lod = texel_cell(&f, &s, 0, 0).1 + 2;
        let at = |col, row| {
            let cell = texel_cell(&f, &s, col, row).0;
            river_surface_m(&f, [&levels, &[]], &s, cell, lod, 996.0, 1_000.0)
        };
        assert_eq!([at(0, 0), at(4, 0), at(0, 4), at(4, 4)], [110.0; 4]);
        assert_eq!(at(12, 12), 996.0);
        let (cell, _) = texel_cell(&f, &s, 4, 4);
        let got = river_surface_m(&f, [&levels, &[]], &s, cell, lod, 50.0, 54.0);
        assert_eq!(got, 50.0);
    }

    /// Cells past the last that start inside the field fold into it; cells starting outside it,
    /// or below zero, hold nothing.
    #[test]
    fn cell_ranges_fold_the_remainder_into_the_last_cell() {
        assert_eq!(cell_texels(33, 1, 15), Some((30, 33)));
        assert_eq!(
            cell_texels(33, 1, 16),
            Some((30, 33)),
            "starts at texel 32, inside"
        );
        assert_eq!(cell_texels(33, 1, 17), None, "starts at texel 34");
        assert_eq!(cell_texels(33, 1, -1), None);
        assert_eq!(cell_texels(33, 5, 0), Some((0, 33)));
        assert_eq!(cell_texels(33, 6, 0), None, "no level 6");
        assert_eq!(cell_texels(1025, 10, 0), Some((0, 1025)));
    }
}
