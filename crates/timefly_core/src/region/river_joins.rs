//! Where rivers meet: cells of the inner field that hold the rivers' own courses, because their
//! four texels cannot tell them.
//!
//! A river texel keeps its distance to the nearest river alone ([`crate::terrain`] rebuilds the
//! water's edge between texels from it), which draws one river well. In a cell whose texels
//! belong to two rivers the interpolated distance is neither's: a tributary stopped about a
//! texel, 200 m or more, short of the river it joins (the Tungnaá, the Mohawk, the Green River;
//! Tony, 2027-01-01). The cells round such a meeting list the straight pieces of both rivers
//! that run through them, and the water is drawn at its true distance from those. Each corner of
//! a listed cell weighs them against the texels, 1 at the middle and 0 at the rim, so the water
//! has no step where the texels take over.
//!
//! The generator fills them (`timefly_worldgen::generate::river_joins`); [`crate::terrain`] reads
//! them, and `river_join` in `terrain_cdlod.wesl` mirrors [`RiverJoins::read`].

use std::collections::BTreeMap;

/// The directory's blocks are this many cells to a side.
pub const JOIN_BLOCK: u32 = 8;
const BLOCK_CELLS: usize = (JOIN_BLOCK * JOIN_BLOCK) as usize;

/// A straight piece of a river's centreline, in a cell's own axes: `[east, south]` of its
/// north-west texel, in texels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoinPiece {
    pub from: [f32; 2],
    pub to: [f32; 2],
    /// The river's half-width (m) at either end.
    pub half_width_m: [f32; 2],
}

/// What a listed cell holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JoinCell {
    /// Whether the pieces draw the water alone at each corner, in [`crate::terrain::taps`]' order.
    pub corners: [bool; 4],
    pub pieces: Vec<JoinPiece>,
}

/// The rivers' water at a point of a listed cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JoinedRiver {
    pub half_width_m: f32,
    /// The distance (m) to the centreline, positive on the left bank looking downstream, as a
    /// river texel's.
    pub offset_m: f32,
    /// How much it counts against the texels' own, 0 to 1.
    pub weight: f32,
}

impl JoinedRiver {
    /// The half-width and the offset from the centreline (m), once the texels' own are weighed in.
    pub fn over(&self, half_width_m: f32, offset_m: f32) -> [f32; 2] {
        [
            half_width_m + (self.half_width_m - half_width_m) * self.weight,
            offset_m + (self.offset_m - offset_m) * self.weight,
        ]
    }
}

/// A field's listed cells, found through a directory of blocks of [`JOIN_BLOCK`]² cells.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiverJoins {
    /// The directory's first `[column, row]`, in blocks.
    pub(super) first: [u32; 2],
    /// Its `[columns, rows]`.
    pub(super) size: [u32; 2],
    /// Per block, row by row: 0 with no cell listed, else its page's number plus 1.
    pub(super) blocks: Vec<u32>,
    /// A page per such block: per cell, row by row, 0 or its first piece's number plus 1.
    pub(super) cells: Vec<u32>,
    /// Two rows a piece: `[from east, from south, to east, to south]`, then the half-width at
    /// either end, 1 on a cell's last piece, and the cell's corners as bits.
    pub(super) pieces: Vec<[f32; 4]>,
}

impl RiverJoins {
    /// The cells by `(row, column)`, a cell's texel at its north-west corner. Those without
    /// pieces are left out.
    pub fn new(cells: &BTreeMap<(u32, u32), JoinCell>) -> Self {
        let listed = || cells.iter().filter(|(_, c)| !c.pieces.is_empty());
        let block = |&(row, col): &(u32, u32)| [col / JOIN_BLOCK, row / JOIN_BLOCK];
        let Some((lo, hi)) =
            listed()
                .map(|(k, _)| (block(k), block(k)))
                .reduce(|(lo, hi), (a, b)| {
                    (
                        [lo[0].min(a[0]), lo[1].min(a[1])],
                        [hi[0].max(b[0]), hi[1].max(b[1])],
                    )
                })
        else {
            return Self::default();
        };
        let size = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1];
        let mut out = Self {
            first: lo,
            size,
            blocks: vec![0; size[0] as usize * size[1] as usize],
            ..Self::default()
        };
        for (key, cell) in listed() {
            let [x, z] = block(key);
            let at = ((z - lo[1]) * size[0] + x - lo[0]) as usize;
            if out.blocks[at] == 0 {
                out.cells.resize(out.cells.len() + BLOCK_CELLS, 0);
                out.blocks[at] = (out.cells.len() / BLOCK_CELLS) as u32;
            }
            let page = (out.blocks[at] as usize - 1) * BLOCK_CELLS;
            let inside = (key.0 % JOIN_BLOCK) * JOIN_BLOCK + key.1 % JOIN_BLOCK;
            out.cells[page + inside as usize] = (out.pieces.len() / 2) as u32 + 1;
            let bits = (0..4).fold(0u8, |bits, k| bits | u8::from(cell.corners[k]) << k);
            for (k, piece) in cell.pieces.iter().enumerate() {
                let [[x0, z0], [x1, z1]] = [piece.from, piece.to];
                let last = f32::from(u8::from(k + 1 == cell.pieces.len()));
                let [w0, w1] = piece.half_width_m;
                out.pieces
                    .extend([[x0, z0, x1, z1], [w0, w1, last, f32::from(bits)]]);
            }
        }
        out.pieces.shrink_to_fit();
        out
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// The rows of the pieces of the cell whose north-west texel is at `(col, row)`.
    fn rows_of(&self, col: u32, row: u32) -> Option<&[[f32; 4]]> {
        self.pieces.get(self.first_row(col, row)?..)
    }

    fn first_row(&self, col: u32, row: u32) -> Option<usize> {
        let x = (col / JOIN_BLOCK).checked_sub(self.first[0])?;
        let z = (row / JOIN_BLOCK).checked_sub(self.first[1])?;
        if x >= self.size[0] || z >= self.size[1] {
            return None;
        }
        let page = (self.blocks[(z * self.size[0] + x) as usize] as usize).checked_sub(1)?;
        let inside = (row % JOIN_BLOCK) * JOIN_BLOCK + col % JOIN_BLOCK;
        let first = self.cells[page * BLOCK_CELLS + inside as usize].checked_sub(1)?;
        Some(2 * first as usize)
    }

    /// The water in the cell at `(col, row)`, `fu` and `fv` of the way across it, of texels
    /// `spacing_m` apart: the river the point lies deepest in, or nearest to the water of.
    /// `None` where the cell is not listed.
    pub fn read(
        &self,
        col: u32,
        row: u32,
        [fu, fv]: [f32; 2],
        spacing_m: f32,
    ) -> Option<JoinedRiver> {
        let rows = self.rows_of(col, row)?;
        let bits = rows[1][3] as u8;
        let corner = |k: u8| f32::from(bits >> k & 1);
        let mut best = JoinedRiver {
            half_width_m: 0.0,
            offset_m: f32::MAX,
            weight: {
                let along = |k: u8| corner(k) + (corner(k + 1) - corner(k)) * fu;
                along(0) + (along(2) - along(0)) * fv
            },
        };
        for [line, end] in rows.as_chunks::<2>().0 {
            let [x0, z0, x1, z1] = *line;
            let (dx, dz) = (x1 - x0, z1 - z0);
            let (px, pz) = (fu - x0, fv - z0);
            let t = ((px * dx + pz * dz) / (dx * dx + dz * dz).max(1e-12)).clamp(0.0, 1.0);
            let (ex, ez) = (px - t * dx, pz - t * dz);
            let distance_m = (ex * ex + ez * ez).sqrt() * spacing_m;
            let half_width_m = end[0] + (end[1] - end[0]) * t;
            if half_width_m - distance_m > best.half_width_m - best.offset_m.abs() {
                best.half_width_m = half_width_m;
                // South is down the cell, so the left bank is where the cross product is negative.
                let left = dx * pz - dz * px <= 0.0;
                best.offset_m = if left { distance_m } else { -distance_m };
            }
            if end[2] != 0.0 {
                break;
            }
        }
        Some(best)
    }

    /// Gives the texel at `(col, row)` back to the texels' own water: another pass has drawn there.
    pub fn yield_texel(&mut self, col: u32, row: u32) {
        for (k, (dx, dz)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
            if col < dx || row < dz {
                continue;
            }
            let Some(at) = self.first_row(col - dx, row - dz) else {
                continue;
            };
            let bits = &mut self.pieces[at + 1][3];
            *bits = f32::from(*bits as u8 & !(1 << k));
        }
    }

    /// Whether the texel at `(col, row)` is drawn from the rivers' courses in any cell round it.
    pub fn draws_texel(&self, col: u32, row: u32) -> bool {
        let round = [(0, 0), (1, 0), (0, 1), (1, 1)];
        (0..).zip(round).any(|(k, (dx, dz))| {
            let cell = col.checked_sub(dx).zip(row.checked_sub(dz));
            let first = cell.and_then(|(c, r)| self.first_row(c, r));
            first.is_some_and(|at| self.pieces[at + 1][3] as u8 >> k & 1 == 1)
        })
    }

    /// Every listed cell's `(column, row)`.
    pub fn cells(&self) -> impl Iterator<Item = (u32, u32)> {
        self.blocks.iter().enumerate().flat_map(move |(i, &page)| {
            let i = i as u32;
            let (x, z) = (
                self.first[0] + i % self.size[0],
                self.first[1] + i / self.size[0],
            );
            let cells = (page as usize)
                .checked_sub(1)
                .map_or(&[][..], |p| &self.cells[p * BLOCK_CELLS..][..BLOCK_CELLS]);
            (0..)
                .zip(cells)
                .filter(|(_, n)| **n > 0)
                .map(move |(k, _)| {
                    (
                        x * JOIN_BLOCK + k % JOIN_BLOCK,
                        z * JOIN_BLOCK + k / JOIN_BLOCK,
                    )
                })
        })
    }

    /// The bytes it holds, by capacity.
    pub fn bytes(&self) -> usize {
        (self.blocks.capacity() + self.cells.capacity() + 4 * self.pieces.capacity()) * 4
    }

    /// The cells as the shader reads them (`river_join`), for a buffer whose next row is `start`:
    /// `[first column, first row, columns, rows]` in blocks, then the directory, four blocks to a
    /// row, each 0 or its page's first row, then the pages, four cells to a row, each 0 or its
    /// pieces' first row, then the pieces.
    pub fn rows(&self, start: usize) -> Vec<[f32; 4]> {
        let four = |v: &[u32], row_of: &dyn Fn(usize) -> usize| {
            let mut row = [0.0; 4];
            for (out, &n) in row.iter_mut().zip(v) {
                *out = (n as usize).checked_sub(1).map_or(0, row_of) as f32;
            }
            row
        };
        let [x, z] = self.first.map(|v| v as f32);
        let mut rows = vec![[x, z, self.size[0] as f32, self.size[1] as f32]];
        let pages = start + 1 + self.blocks.len().div_ceil(4);
        let pieces = pages + self.cells.len() / 4;
        let page_row = |n: usize| pages + n * BLOCK_CELLS / 4;
        rows.extend(self.blocks.chunks(4).map(|v| four(v, &page_row)));
        rows.extend(self.cells.chunks(4).map(|v| four(v, &|n| pieces + 2 * n)));
        rows.extend_from_slice(&self.pieces);
        rows
    }

    /// What is wrong with it, read from bytes.
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        let blocks = u64::from(self.size[0]) * u64::from(self.size[1]);
        let (pages, pieces) = (self.cells.len() / BLOCK_CELLS, self.pieces.len() / 2);
        let whole = self.blocks.len() as u64 == blocks
            && self.cells.len().is_multiple_of(BLOCK_CELLS)
            && self.pieces.len().is_multiple_of(2)
            && self.pieces.last().is_none_or(|row| row[2] != 0.0);
        let within = self.blocks.iter().all(|&n| n as usize <= pages)
            && self.cells.iter().all(|&n| n as usize <= pieces);
        if whole && within {
            Ok(())
        } else {
            Err("river joins")
        }
    }
}

/// A brook running into a river across three cells, for byte round trips and the shader's checks.
#[cfg(any(test, feature = "test-tables"))]
pub fn test_joins(col: u32, row: u32) -> RiverJoins {
    let cell = |shift: f32, corners: [bool; 4]| JoinCell {
        corners,
        pieces: vec![
            JoinPiece {
                from: [-0.5 - shift, 0.2],
                to: [1.9 - shift, 0.8],
                half_width_m: [70.0, 80.0],
            },
            JoinPiece {
                from: [0.7 - shift, 1.6],
                to: [0.6 - shift, 0.5],
                half_width_m: [12.0, 15.0],
            },
        ],
    };
    RiverJoins::new(&BTreeMap::from([
        ((row, col), cell(0.0, [true; 4])),
        ((row, col + 1), cell(1.0, [true, false, true, false])),
        ((row + 9, col + 17), cell(0.1, [false, false, true, true])),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: f32 = 293.0;

    #[test]
    fn a_listed_cell_gives_the_river_a_point_lies_deepest_in() {
        let joins = test_joins(5, 9);
        assert_eq!(
            joins.cells().collect::<Vec<_>>(),
            [(5, 9), (6, 9), (22, 18)]
        );
        // On the brook, clear of the river: its own width, no distance.
        let brook = joins.read(5, 9, [0.69, 0.98], T).unwrap();
        assert!((12.0..15.0).contains(&brook.half_width_m), "{brook:?}");
        assert!(brook.offset_m.abs() < 15.0, "{brook:?}");
        assert_eq!(brook.weight, 1.0);
        // Where it has run into the river, the river's.
        let river = joins.read(5, 9, [0.6, 0.48], T).unwrap();
        assert!(river.half_width_m > 70.0, "{river:?}");
        for (col, row) in [(4, 9), (5, 8), (7, 9), (0, 0), (900, 900), (22, 19)] {
            assert_eq!(joins.read(col, row, [0.5; 2], T), None, "{col} {row}");
        }
    }

    #[test]
    fn the_water_runs_on_from_one_listed_cell_to_the_next() {
        let joins = test_joins(5, 9);
        for k in 0..=10 {
            let v = k as f32 / 10.0;
            let [a, b] = [(5, 1.0), (6, 0.0)].map(|(c, u)| joins.read(c, 9, [u, v], T).unwrap());
            assert!((a.offset_m - b.offset_m).abs() < 1e-2, "{a:?} {b:?}");
            assert!((a.half_width_m - b.half_width_m).abs() < 1e-3);
            assert_eq!(a.weight, b.weight);
        }
        // The far rim of the second weighs nothing, so the texels draw on from there.
        let rim = joins.read(6, 9, [1.0, 0.4], T).unwrap();
        assert_eq!(rim.over(33.0, 44.0), [33.0, 44.0]);
    }

    #[test]
    fn a_texel_is_drawn_from_the_courses_until_it_is_given_back() {
        let mut joins = test_joins(5, 9);
        let drawn = |joins: &RiverJoins| -> Vec<(u32, u32)> {
            (8..12)
                .flat_map(|r| (4..9).map(move |c| (c, r)))
                .filter(|&(c, r)| joins.draws_texel(c, r))
                .collect()
        };
        assert_eq!(drawn(&joins), [(5, 9), (6, 9), (5, 10), (6, 10)]);
        joins.yield_texel(6, 9);
        assert_eq!(drawn(&joins), [(5, 9), (5, 10), (6, 10)]);
        assert!(!joins.draws_texel(0, 0) && !joins.draws_texel(900, 900));
    }

    #[test]
    fn no_cells_list_nothing() {
        let none = RiverJoins::new(&BTreeMap::from([((3, 4), JoinCell::default())]));
        assert!(none.is_empty() && none.cells().next().is_none());
        assert_eq!(none.read(4, 3, [0.5; 2], T), None);
        assert_eq!(none, RiverJoins::default());
    }

    #[test]
    fn the_shaders_rows_lead_to_every_piece() {
        let joins = test_joins(5, 9);
        let start = 40;
        let rows = joins.rows(start);
        let [x, z, w, _] = rows[0].map(|v| v as u32);
        let at = |first: usize, k: u32| rows[first + k as usize / 4][k as usize % 4] as usize;
        for (col, row) in joins.cells() {
            let page = at(1, (row / JOIN_BLOCK - z) * w + col / JOIN_BLOCK - x) - start;
            let first = at(page, (row % JOIN_BLOCK) * JOIN_BLOCK + col % JOIN_BLOCK) - start;
            assert_eq!(
                rows[first..first + 4],
                joins.rows_of(col, row).unwrap()[..4]
            );
        }
    }
}
