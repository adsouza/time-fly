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

use super::cdlod::LodSettings;
use crate::worldgen::generate::Field;

/// A cell with no wet river texel: `min(h, RIVER_FLOOR_NONE) = h`, and finite, so a blend
/// between two lowered heights stays finite.
pub const RIVER_FLOOR_NONE: f32 = f32::MAX;

/// Whether texel `i` is a river with its water over its ground.
pub fn is_wet_river(field: &Field, i: usize) -> bool {
    field.is_river(i) && field.water_level_m()[i] > field.elevation_m()[i]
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
            if is_wet_river(field, i) {
                least = least.min(field.elevation_m()[i]);
            }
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

/// The level the coarse water draws at a LOD `lod` corner at `cell` whose own level is
/// `height`: the least wet river surface in its floor footprint ([`river_mip`]) read from
/// `levels` ([`river_surface_levels`] of `field`), or `height` where that is lower or there is
/// none. The CPU twin of `river_surface` in `terrain_cdlod.wesl`, through the same pyramid; the
/// manual GPU test `coarse_water_corners_draw_at_the_channel_level` compares the two.
pub fn river_surface_m(
    field: &Field,
    levels: &[Vec<f32>],
    settings: &LodSettings,
    cell: [u32; 2],
    lod: u32,
    height: f32,
) -> f32 {
    let Some(mip) = river_mip(field, settings, cell, lod) else {
        return height;
    };
    let Some(level) = levels.get(mip.level as usize - 1) else {
        return height;
    };
    let side = (field.res() >> mip.level) as usize;
    let mut least = height;
    for y in mip.first[1]..=mip.last[1] {
        for x in mip.first[0]..=mip.last[0] {
            least = least.min(level[y as usize * side + x as usize]);
        }
    }
    least
}

/// Mip levels `1..=floor(log2(res))` of the field's height texture: element `j − 1` is level `j`,
/// `res >> j` cells a side in row-major order (row 0 north, as the heights), each the least
/// elevation of a wet river texel in its cell, or [`RIVER_FLOOR_NONE`].
pub fn river_floor_levels(field: &Field) -> Vec<Vec<f32>> {
    river_min_levels(field, field.elevation_m())
}

/// The least wet river surface at each mip cell, using the same footprint as the bed.
pub fn river_surface_levels(field: &Field) -> Vec<Vec<f32>> {
    river_min_levels(field, field.water_level_m())
}

fn river_min_levels(field: &Field, values: &[f32]) -> Vec<Vec<f32>> {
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
                    None if is_wet_river(field, i) => values[i],
                    None => continue,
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
    use super::*;
    use crate::worldgen::generate::water::encode_river;

    /// A 33-texel field at 1,000 m with wet river texels at `wet` (200 m ground, 210 m water)
    /// and a dry river texel (water under its ground) at `dry`.
    fn field(wet: &[(usize, usize, f32)], dry: (usize, usize)) -> Field {
        let res = 33usize;
        let mut f = Field::dry(
            res as u32,
            crate::worldgen::REGION_SIZE_M,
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
                    let got = river_surface_m(&f, &levels, &s, cell, lod, height);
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
            assert_eq!(river_surface_m(&f, &levels, &s, cell, shift, 990.0), 990.0);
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
        let at =
            |col, row| river_surface_m(&f, &levels, &s, texel_cell(&f, &s, col, row).0, lod, 996.0);
        assert_eq!([at(0, 0), at(4, 0), at(0, 4), at(4, 4)], [110.0; 4]);
        assert_eq!(at(12, 12), 996.0);
        let (cell, _) = texel_cell(&f, &s, 4, 4);
        assert_eq!(river_surface_m(&f, &levels, &s, cell, lod, 50.0), 50.0);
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
