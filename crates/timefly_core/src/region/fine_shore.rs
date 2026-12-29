//! The fine ground along a harbour's shore: cells of the inner field whose drawn height comes
//! from a page of 9 × 9 heights rather than their four texels.
//!
//! The drawn sea shore is where the ground crosses 0 m, and between texels 293 m apart the
//! ground is bilinear, so an island a few texels wide got straight shores with sharp corners, up
//! to 60 m inside its real ones, and roads that ran into the water (Governors Island and the
//! Battery, 2026-12-27). A page's nodes lie 36.6 m apart, on the cell's own grid: along an edge
//! shared with a cell that has no page they hold the texels' bilinear height, so the ground has
//! no step there.
//!
//! Every page holds sea at 0 m where its height is below 0, and dry ground elsewhere. The
//! generator fills them (`timefly_worldgen::generate::harbour_ground`); [`crate::terrain`] reads
//! them, and `fine_shore` in `terrain_cdlod.wesl` mirrors [`FineShore::height`].

use super::grid_codec::{GridDecodeError, Reader, Writer};
use std::collections::BTreeMap;

/// A page's cells to a side of its texel cell.
pub const SHORE_CELLS: usize = 8;
/// A page's nodes to a side: its cells' corners.
pub const SHORE_NODES: usize = SHORE_CELLS + 1;
/// A page's heights, row by row from the north-west.
pub const SHORE_PAGE: usize = SHORE_NODES * SHORE_NODES;

/// The pages of a field's shore cells, found through a directory of the rectangle of cells that
/// holds them all.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FineShore {
    /// The rectangle's first `[column, row]`.
    first: [u32; 2],
    /// Its `[columns, rows]`.
    size: [u32; 2],
    /// Per cell of the rectangle, row by row: 0 with no page, else its page's number plus 1.
    pages: Vec<u32>,
    /// [`SHORE_PAGE`] heights (m) a page.
    heights: Vec<f32>,
}

/// The lowest height (m) of a page.
fn lowest(page: &[f32]) -> f32 {
    page.iter().copied().fold(f32::INFINITY, f32::min)
}

impl FineShore {
    /// The pages of `cells`, by `(row, column)`: a cell's texel at its north-west corner.
    pub fn new(cells: &BTreeMap<(u32, u32), [f32; SHORE_PAGE]>) -> Self {
        let Some((&(top, _), _)) = cells.first_key_value() else {
            return Self::default();
        };
        let bottom = cells.last_key_value().map_or(top, |(k, _)| k.0);
        let left = cells.keys().map(|k| k.1).min().unwrap_or(0);
        let right = cells.keys().map(|k| k.1).max().unwrap_or(0);
        let size = [right - left + 1, bottom - top + 1];
        let mut out = Self {
            first: [left, top],
            size,
            pages: vec![0; size[0] as usize * size[1] as usize],
            heights: Vec::with_capacity(cells.len() * SHORE_PAGE),
        };
        for (n, (&(row, col), page)) in (1..).zip(cells) {
            out.pages[((row - top) * size[0] + col - left) as usize] = n;
            out.heights.extend_from_slice(page);
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.heights.is_empty()
    }

    /// The page of the cell whose north-west texel is at `(col, row)`.
    pub fn page(&self, col: u32, row: u32) -> Option<&[f32]> {
        let (x, z) = (
            col.checked_sub(self.first[0])?,
            row.checked_sub(self.first[1])?,
        );
        if x >= self.size[0] || z >= self.size[1] {
            return None;
        }
        let n = (self.pages[(z * self.size[0] + x) as usize] as usize).checked_sub(1)?;
        self.heights.get(n * SHORE_PAGE..(n + 1) * SHORE_PAGE)
    }

    /// The height (m) in the cell at `(col, row)`, `fu` and `fv` of the way across it;
    /// `None` where the cell has no page.
    pub fn height(&self, col: u32, row: u32, fu: f32, fv: f32) -> Option<f32> {
        let page = self.page(col, row)?;
        let last = (SHORE_CELLS - 1) as f32;
        let (u, v) = (fu * SHORE_CELLS as f32, fv * SHORE_CELLS as f32);
        let (i, j) = (u.floor().clamp(0.0, last), v.floor().clamp(0.0, last));
        let (fx, fz) = (u - i, v - j);
        let at = j as usize * SHORE_NODES + i as usize;
        let (h00, h10) = (page[at], page[at + 1]);
        let (h01, h11) = (page[at + SHORE_NODES], page[at + SHORE_NODES + 1]);
        let top = h00 + (h10 - h00) * fx;
        let bottom = h01 + (h11 - h01) * fx;
        Some(top + (bottom - top) * fz)
    }

    /// Whether the cell at `(col, row)` has a page with ground under the sea in it. Mirrored by
    /// `page_wet` in `terrain_cdlod.wesl`.
    pub fn wet(&self, col: u32, row: u32) -> bool {
        self.page(col, row).is_some_and(|page| lowest(page) < 0.0)
    }

    /// Every cell with a page: its `(column, row)` and the page.
    pub fn cells(&self) -> impl Iterator<Item = ((u32, u32), &[f32])> {
        self.pages.iter().enumerate().filter_map(|(i, &n)| {
            let i = i as u32;
            let page = (n as usize).checked_sub(1)?;
            let cell = (
                self.first[0] + i % self.size[0],
                self.first[1] + i / self.size[0],
            );
            Some((cell, &self.heights[page * SHORE_PAGE..][..SHORE_PAGE]))
        })
    }

    /// The highest height in the pages of the cells from `lo` to `hi` (`[column, row]`, both
    /// included).
    pub fn highest(&self, lo: [u32; 2], hi: [u32; 2]) -> f32 {
        if self.is_empty() {
            return f32::NEG_INFINITY;
        }
        (lo[1]..=hi[1])
            .flat_map(|row| (lo[0]..=hi[0]).filter_map(move |col| self.page(col, row)))
            .flatten()
            .fold(f32::NEG_INFINITY, |a, &h| a.max(h))
    }

    /// The bytes it holds, by capacity.
    pub fn bytes(&self) -> usize {
        (self.pages.capacity() + self.heights.capacity()) * 4
    }

    /// The pages as the shader reads them (`fine_shore`), for a buffer whose next row is
    /// `start`: `[first column, first row, columns, rows]`, then the directory, four cells to a
    /// row, each 0 or its page's first row, then the pages, four heights to a row, with a page's
    /// lowest height after its last.
    pub fn rows(&self, start: usize) -> Vec<[f32; 4]> {
        const PAGE_ROWS: usize = SHORE_PAGE.div_ceil(4);
        let four = |v: &[f32]| {
            let mut row = [0.0; 4];
            row[..v.len()].copy_from_slice(v);
            row
        };
        let [x, z] = self.first.map(|v| v as f32);
        let mut rows = vec![[x, z, self.size[0] as f32, self.size[1] as f32]];
        let pages = start + 1 + self.pages.len().div_ceil(4);
        let entries: Vec<f32> = self
            .pages
            .iter()
            .map(|&n| match n {
                0 => 0.0,
                n => (pages + (n as usize - 1) * PAGE_ROWS) as f32,
            })
            .collect();
        rows.extend(entries.chunks(4).map(four));
        for page in self.heights.chunks(SHORE_PAGE) {
            rows.extend(page.chunks(4).map(four));
            if let Some(last) = rows.last_mut() {
                last[SHORE_PAGE % 4] = lowest(page);
            }
        }
        rows
    }

    pub(super) fn write(&self, w: &mut Writer) {
        for v in self.first.into_iter().chain(self.size) {
            w.u32(v);
        }
        w.u32s(&self.pages);
        w.f32s(&self.heights);
    }

    pub(super) fn read(r: &mut Reader) -> Result<Self, GridDecodeError> {
        let out = Self {
            first: [r.u32()?, r.u32()?],
            size: [r.u32()?, r.u32()?],
            pages: r.u32s()?,
            heights: r.f32s()?,
        };
        let cells = u64::from(out.size[0]) * u64::from(out.size[1]);
        let pages = out.heights.len() / SHORE_PAGE;
        if out.pages.len() as u64 != cells
            || !out.heights.len().is_multiple_of(SHORE_PAGE)
            || out.pages.iter().any(|&n| n as usize > pages)
        {
            return Err(GridDecodeError::Invalid("fine shore"));
        }
        Ok(out)
    }
}

/// Two pages with a gap between them, for byte round trips and the shader's checks: a shore
/// running aslant.
#[cfg(any(test, feature = "test-tables"))]
pub fn test_shore(col: u32, row: u32) -> FineShore {
    let page = |shift: f32| {
        std::array::from_fn(|k| {
            let (i, j) = ((k % SHORE_NODES) as f32, (k / SHORE_NODES) as f32);
            (0.9 * i - 0.7 * j + shift) * 0.61
        })
    };
    FineShore::new(&BTreeMap::from([
        ((row, col), page(-0.3)),
        ((row + 1, col + 2), page(0.8)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_found_and_read_between_their_nodes() {
        let shore = test_shore(5, 9);
        assert_eq!(shore.cells().count(), 2);
        assert_eq!(
            shore.cells().map(|c| c.0).collect::<Vec<_>>(),
            [(5, 9), (7, 10)]
        );
        let page = shore.page(7, 10).unwrap();
        for (k, &h) in page.iter().enumerate() {
            let at = |n: usize| n as f32 / SHORE_CELLS as f32;
            let (fu, fv) = (at(k % SHORE_NODES), at(k / SHORE_NODES));
            assert_eq!(shore.height(7, 10, fu, fv), Some(h));
        }
        // Halfway between two nodes, their mean.
        let mid = shore.height(7, 10, 0.5 / 8.0, 0.0).unwrap();
        assert!((mid - 0.5 * (page[0] + page[1])).abs() < 1e-6);
        for (col, row) in [(6, 9), (5, 10), (4, 9), (8, 10), (5, 8), (5, 11)] {
            assert_eq!(shore.height(col, row, 0.5, 0.5), None, "{col} {row}");
        }
        assert_eq!(
            shore.highest([0, 0], [6, 20]),
            shore
                .page(5, 9)
                .unwrap()
                .iter()
                .copied()
                .fold(f32::MIN, f32::max)
        );
        assert_eq!(shore.highest([0, 0], [4, 20]), f32::NEG_INFINITY);
    }

    #[test]
    fn an_empty_shore_has_no_pages() {
        let none = FineShore::new(&BTreeMap::new());
        assert!(none.is_empty() && none.cells().next().is_none());
        assert_eq!(none.height(0, 0, 0.0, 0.0), None);
        assert_eq!(none.highest([0, 0], [1024, 1024]), f32::NEG_INFINITY);
    }

    #[test]
    fn the_shaders_rows_lead_to_every_height() {
        let shore = test_shore(5, 9);
        let start = 40;
        let rows = shore.rows(start);
        assert_eq!(rows[0], [5.0, 9.0, 3.0, 2.0]);
        for ((col, row), page) in shore.cells() {
            let i = ((row - 9) * 3 + col - 5) as usize;
            let first = rows[1 + i / 4][i % 4] as usize - start;
            for (k, &h) in page.iter().enumerate() {
                assert_eq!(rows[first + k / 4][k % 4], h);
            }
        }
        assert_eq!(rows[1][1], 0.0, "no page between the two");
    }

    #[test]
    fn a_damaged_shore_is_refused() {
        let mut shore = test_shore(5, 9);
        shore.pages[0] = 3;
        let mut w = Writer(Vec::new());
        shore.write(&mut w);
        assert!(FineShore::read(&mut Reader::new(&w.0)).is_err());
    }
}
