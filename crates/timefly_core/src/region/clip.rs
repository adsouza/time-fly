//! The globe's tile clipmap (Plan B step 1): present-day ETOPO 1′ tiles near the fly, laid into
//! two fixed-size windows on the tiles' node lattice, so the globe can shade with the data the
//! region reads instead of the 5′ overview as the fly descends toward the dive.
//!
//! Level `k` takes every `CLIP_STRIDES[k]`-th tile node (1′ and 2′). Its node `(R, C)` sits at
//! `lat = 90 − R·s/60`, `lon = −180 + C·s/60` (`s` the stride) and is stored at texel
//! `(R mod CLIP_SIZE, C mod CLIP_SIZE)`: a toroidal window, so a move rewrites only the strips it
//! uncovers, and `globe.wesl` addresses a node without knowing where the window is. Columns wrap
//! around the globe (`CLIP_SIZE` divides both levels' column counts); rows do not.
//!
//! The fine level copies tile nodes; the coarse one is a [1, 2, 1]² tent of them, so it does
//! not alias where the fine level would. A node whose tile is not loaded takes the overview's
//! bilinear elevation, and that tile counts as not filled ([`Clipmap::is_filled`]): the shader
//! weighs the clip by a per-tile weight, so such nodes never show.
//!
//! Each level keeps a **valid** rectangle, the part of its window that holds data for that
//! window. A move shrinks it to what the old and new windows share and queues the rest in
//! bands; [`Clipmap::step`] fills bands within a budget and then refills tiles that arrived
//! since their nodes were written.

use std::collections::{BTreeSet, VecDeque};

use half::f16;

use crate::formats::Grid;
use crate::region::frame::EARTH_RADIUS_M;
use crate::region::tiles::{TILE_COLS, TILE_DEG, TILE_ROWS, TILE_SAMPLES, TileSet, wrap_lon};

/// Texels per side of each level's texture (18° of 1′ nodes, 36° of 2′ ones).
pub const CLIP_SIZE: u32 = 1080;
/// Window origins snap to multiples of this many level nodes.
pub const CLIP_STEP: i64 = 60;
/// Each level's stride in tile nodes: 1′ and 2′.
pub const CLIP_STRIDES: [u32; 2] = [1, 2];
/// Valid rectangles thinner than this many nodes read as empty: the shader's edge fade needs
/// room inside them.
pub const MIN_VALID_NODES: i64 = 64;
/// What one coarse-level node costs against a [`Clipmap::step`] budget (its tent's reads); a
/// fine node costs 1.
pub const COARSE_NODE_COST: u64 = 9;

const SIZE: i64 = CLIP_SIZE as i64;
const BASE_PER_DEG: i64 = 60;
/// The last tile-node row (the south pole).
const BASE_LAST_ROW: i64 = 180 * BASE_PER_DEG;
/// Tile-node columns around the globe (column 21600 is column 0).
const BASE_COLS: i64 = 360 * BASE_PER_DEG;
/// Tile nodes per tile side (its samples share their last row and column with the next tile).
const TILE_NODES: i64 = TILE_SAMPLES as i64 - 1;
/// A window moves once the fly's own window would start this many level nodes away.
const RECENTRE_NODES: i64 = SIZE / 8;
/// Pending fills are cut into bands of at most this many rows.
const BAND_ROWS: i64 = 20;

/// A rectangle of one level's nodes: rows `row0 .. row0 + rows` and columns `col0 .. col0 +
/// cols`, the columns taken around the globe (`col0` in `0 .. level_cols`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NodeRect {
    pub row0: i64,
    pub col0: i64,
    pub rows: i64,
    pub cols: i64,
}

/// Node rows of the level with `stride` (both poles included).
pub fn level_rows(stride: u32) -> i64 {
    BASE_LAST_ROW / i64::from(stride) + 1
}

/// Node columns around the globe of the level with `stride`.
pub fn level_cols(stride: u32) -> i64 {
    BASE_COLS / i64::from(stride)
}

/// `x` wrapped into `-n/2 .. n/2`.
fn signed_wrap(x: i64, n: i64) -> i64 {
    (x + n / 2).rem_euclid(n) - n / 2
}

/// The fractional node `(row, col)` of a latitude and longitude on the level with `stride`.
pub fn node_of(stride: u32, lat_deg: f64, lon_deg: f64) -> (f64, f64) {
    let per_deg = BASE_PER_DEG as f64 / f64::from(stride);
    (
        (90.0 - lat_deg.clamp(-90.0, 90.0)) * per_deg,
        (wrap_lon(lon_deg) + 180.0) * per_deg,
    )
}

/// The window of the level with `stride` that centres on a latitude and longitude, its origin
/// snapped to [`CLIP_STEP`] and kept inside the poles.
pub fn window_around(stride: u32, lat_deg: f64, lon_deg: f64) -> NodeRect {
    let (r, c) = node_of(stride, lat_deg, lon_deg);
    let half = SIZE as f64 / 2.0;
    let snap = |x: f64| (x / CLIP_STEP as f64).round() as i64 * CLIP_STEP;
    NodeRect {
        row0: snap(r - half).clamp(0, level_rows(stride) - SIZE),
        col0: snap(c - half).rem_euclid(level_cols(stride)),
        rows: SIZE,
        cols: SIZE,
    }
}

/// The nodes `a` and `b` share, if any (columns compared around a globe of `ncols`).
pub fn intersect(a: &NodeRect, b: &NodeRect, ncols: i64) -> Option<NodeRect> {
    let r0 = a.row0.max(b.row0);
    let r1 = (a.row0 + a.rows).min(b.row0 + b.rows);
    let d = signed_wrap(b.col0 - a.col0, ncols);
    let lo = d.max(0);
    let hi = (d + b.cols).min(a.cols);
    (r1 > r0 && hi > lo).then(|| NodeRect {
        row0: r0,
        col0: (a.col0 + lo).rem_euclid(ncols),
        rows: r1 - r0,
        cols: hi - lo,
    })
}

/// `outer` without `inner` (which lies inside it), as up to four rectangles.
fn minus(outer: &NodeRect, inner: &NodeRect, ncols: i64) -> Vec<NodeRect> {
    let d = signed_wrap(inner.col0 - outer.col0, ncols);
    let inner_end = inner.row0 + inner.rows;
    let outer_end = outer.row0 + outer.rows;
    let mut out = Vec::new();
    let mut push = |row0: i64, rows: i64, col_off: i64, cols: i64| {
        if rows > 0 && cols > 0 {
            out.push(NodeRect {
                row0,
                col0: (outer.col0 + col_off).rem_euclid(ncols),
                rows,
                cols,
            });
        }
    };
    push(outer.row0, inner.row0 - outer.row0, 0, outer.cols);
    push(inner_end, outer_end - inner_end, 0, outer.cols);
    push(inner.row0, inner.rows, 0, d);
    push(
        inner.row0,
        inner.rows,
        d + inner.cols,
        outer.cols - d - inner.cols,
    );
    out
}

/// `rect` cut into bands of at most [`BAND_ROWS`] rows.
fn bands(rect: NodeRect) -> impl Iterator<Item = NodeRect> {
    (0..rect.rows)
        .step_by(BAND_ROWS as usize)
        .map(move |r| NodeRect {
            row0: rect.row0 + r,
            rows: BAND_ROWS.min(rect.rows - r),
            ..rect
        })
}

/// Reads tile nodes, remembering the last tile it opened.
struct NodeReader<'a> {
    tiles: &'a TileSet,
    last: Option<((u8, u8), Option<&'a Grid>)>,
}

impl<'a> NodeReader<'a> {
    fn new(tiles: &'a TileSet) -> NodeReader<'a> {
        NodeReader { tiles, last: None }
    }

    fn grid(&mut self, key: (u8, u8)) -> Option<&'a Grid> {
        match self.last {
            Some((k, g)) if k == key => g,
            _ => {
                let g = self.tiles.grid(key.0, key.1);
                self.last = Some((key, g));
                g
            }
        }
    }

    /// The elevation of tile node `(row, col)` (row clamped to the poles, column wrapped), or
    /// the tile that holds it when that tile is not loaded. A node on a tile edge is read from
    /// whichever tile sharing it is loaded.
    fn read(&mut self, row: i64, col: i64) -> Result<f32, (u8, u8)> {
        let row = row.clamp(0, BASE_LAST_ROW);
        let col = col.rem_euclid(BASE_COLS);
        let tr = (row / TILE_NODES).min(i64::from(TILE_ROWS) - 1);
        let tc = col / TILE_NODES;
        let (i, j) = (row - tr * TILE_NODES, col - tc * TILE_NODES);
        let key = (tr as u8, tc as u8);
        if let Some(g) = self.grid(key) {
            return Ok(g.texel_f32(0, i as u32, j as u32, 0));
        }
        // The same node as the last row or column of the tile above or to the west.
        let up = (i == 0 && tr > 0).then_some(tr - 1);
        let west = (j == 0).then(|| (tc - 1).rem_euclid(i64::from(TILE_COLS)));
        let candidates = [
            up.map(|r| (r, tc, TILE_NODES, j)),
            west.map(|c| (tr, c, i, TILE_NODES)),
            up.zip(west).map(|(r, c)| (r, c, TILE_NODES, TILE_NODES)),
        ];
        for (r, c, i, j) in candidates.into_iter().flatten() {
            if let Some(g) = self.grid((r as u8, c as u8)) {
                return Ok(g.texel_f32(0, i as u32, j as u32, 0));
            }
        }
        Err(key)
    }

    /// The overview's bilinear elevation at tile node `(row, col)`, or 0 without one.
    fn overview(&self, row: i64, col: i64) -> f32 {
        let lat = 90.0 - row as f64 / BASE_PER_DEG as f64;
        let lon = -180.0 + col as f64 / BASE_PER_DEG as f64;
        self.tiles.sample_overview(lat, lon).map_or(0.0, |(e, _)| e)
    }
}

/// One level of the clipmap.
#[derive(Clone, Debug)]
struct ClipLevel {
    stride: u32,
    window: Option<NodeRect>,
    valid: Option<NodeRect>,
    pending: VecDeque<NodeRect>,
    /// `CLIP_SIZE²` f16 elevations (m), row-major, as the texture holds them.
    data: Vec<u16>,
    dirty: bool,
}

impl ClipLevel {
    fn new(stride: u32) -> ClipLevel {
        ClipLevel {
            stride,
            window: None,
            valid: None,
            pending: VecDeque::new(),
            data: vec![0; (SIZE * SIZE) as usize],
            dirty: false,
        }
    }

    fn cost(&self) -> u64 {
        if self.stride == 1 {
            1
        } else {
            COARSE_NODE_COST
        }
    }

    /// Moves the window to `next`: keeps what the old valid nodes share with it and queues the
    /// rest.
    fn move_to(&mut self, next: NodeRect) {
        let ncols = level_cols(self.stride);
        let keep = self
            .valid
            .and_then(|v| intersect(&next, &v, ncols))
            .filter(|v| v.rows >= MIN_VALID_NODES && v.cols >= MIN_VALID_NODES);
        self.pending.clear();
        let missing = match keep {
            Some(v) => minus(&next, &v, ncols),
            None => vec![next],
        };
        self.pending.extend(missing.into_iter().flat_map(bands));
        self.valid = keep;
        self.window = Some(next);
        self.dirty = true;
    }

    /// Writes `rect`'s nodes from the tiles (the overview where a node's tile is missing,
    /// recording that tile in `missing`). Returns the cost spent.
    fn fill(&mut self, rect: &NodeRect, tiles: &TileSet, missing: &mut BTreeSet<(u8, u8)>) -> u64 {
        let mut reader = NodeReader::new(tiles);
        let s = i64::from(self.stride);
        let ncols = level_cols(self.stride);
        let last_row = level_rows(self.stride) - 1;
        let mut count = 0u64;
        for r in rect.row0.max(0)..(rect.row0 + rect.rows).min(last_row + 1) {
            let texel_row = r.rem_euclid(SIZE) * SIZE;
            for k in 0..rect.cols {
                let c = (rect.col0 + k).rem_euclid(ncols);
                let (br, bc) = (r * s, c * s);
                let e = if s == 1 {
                    reader.read(br, bc)
                } else {
                    tent(&mut reader, br, bc)
                };
                let e = e.unwrap_or_else(|key| {
                    missing.insert(key);
                    reader.overview(br, bc)
                });
                self.data[(texel_row + c.rem_euclid(SIZE)) as usize] = f16::from_f32(e).to_bits();
                count += 1;
            }
        }
        self.dirty |= count > 0;
        count * self.cost()
    }
}

/// The [1, 2, 1]² tent of tile nodes around `(row, col)`, renormalised over the nodes whose
/// tiles are loaded; the centre node's tile when that one is missing.
fn tent(reader: &mut NodeReader, row: i64, col: i64) -> Result<f32, (u8, u8)> {
    let centre = reader.read(row, col)?;
    let mut sum = 4.0 * centre;
    let mut weight = 4.0;
    for dr in -1..=1i64 {
        for dc in -1..=1i64 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let w = f32::from(((2 - dr.abs()) * (2 - dc.abs())) as u8);
            if let Ok(e) = reader.read(row + dr, col + dc) {
                sum += w * e;
                weight += w;
            }
        }
    }
    Ok(sum / weight)
}

/// The tile rows and columns that tile `key` covers on a level: its nodes, widened by one tile
/// node on every side for the coarse level's tent.
fn tile_rect(stride: u32, key: (u8, u8)) -> NodeRect {
    let s = i64::from(stride);
    let pad = if stride == 1 { 0 } else { 1 };
    let (r0, c0) = (i64::from(key.0) * TILE_NODES, i64::from(key.1) * TILE_NODES);
    let (lo_r, hi_r) = (r0 - pad, r0 + TILE_NODES + pad);
    let (lo_c, hi_c) = (c0 - pad, c0 + TILE_NODES + pad);
    let row0 = lo_r.div_euclid(s) + i64::from(lo_r.rem_euclid(s) != 0);
    let col0 = lo_c.div_euclid(s) + i64::from(lo_c.rem_euclid(s) != 0);
    NodeRect {
        row0,
        col0: col0.rem_euclid(level_cols(stride)),
        rows: hi_r.div_euclid(s) - row0 + 1,
        cols: hi_c.div_euclid(s) - col0 + 1,
    }
}

/// Great-circle distance (m) between two latitude–longitude points (degrees).
fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = p2 - p1;
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * a.sqrt().min(1.0).asin()
}

/// The distance (m) from a point to the nearest point of tile `key` (near enough: the point
/// clamped into the tile's latitude and longitude ranges).
pub fn tile_distance_m(key: (u8, u8), lat_deg: f64, lon_deg: f64) -> f64 {
    let lat_n = 90.0 - TILE_DEG * f64::from(key.0);
    let lon_w = -180.0 + TILE_DEG * f64::from(key.1);
    let lat = lat_deg.clamp(lat_n - TILE_DEG, lat_n);
    let centre = lon_w + TILE_DEG / 2.0;
    let rel = wrap_lon(lon_deg - centre).clamp(-TILE_DEG / 2.0, TILE_DEG / 2.0);
    distance_m(lat_deg, lon_deg, lat, centre + rel)
}

/// A tile being written into the windows: its bands left, by level.
#[derive(Clone, Debug)]
struct Refill {
    key: (u8, u8),
    bands: VecDeque<(usize, NodeRect)>,
}

/// Both clip levels, and which tiles they hold in full.
#[derive(Clone, Debug)]
pub struct Clipmap {
    levels: [ClipLevel; 2],
    /// Tiles whose nodes, wherever a level's window holds them, are the tile's own.
    filled: BTreeSet<(u8, u8)>,
    refill: Option<Refill>,
    /// The latitude and longitude the windows last followed (nearest tiles refill first).
    focus: Option<(f64, f64)>,
}

impl Default for Clipmap {
    fn default() -> Self {
        Clipmap::new()
    }
}

impl Clipmap {
    pub fn new() -> Clipmap {
        Clipmap {
            levels: CLIP_STRIDES.map(ClipLevel::new),
            filled: BTreeSet::new(),
            refill: None,
            focus: None,
        }
    }

    /// Centres the windows on a latitude and longitude (degrees), moving a level only once its
    /// own window would start [`CLIP_SIZE`]` / 8` nodes away (or at the first call).
    pub fn follow(&mut self, lat_deg: f64, lon_deg: f64) {
        for level in &mut self.levels {
            let next = window_around(level.stride, lat_deg, lon_deg);
            let ncols = level_cols(level.stride);
            let far = level.window.is_none_or(|w| {
                (next.row0 - w.row0).abs() >= RECENTRE_NODES
                    || signed_wrap(next.col0 - w.col0, ncols).abs() >= RECENTRE_NODES
            });
            if far {
                level.move_to(next);
                // A refill's bands belong to the old window.
                self.refill = None;
            }
        }
        self.focus = Some((lat_deg, lon_deg));
    }

    /// Fills pending bands, then refills loaded tiles that are not yet filled, until `budget`
    /// is spent (one band at least). Returns the cost spent.
    pub fn step(&mut self, tiles: &TileSet, budget: u64) -> u64 {
        let mut spent = 0;
        let mut missing = BTreeSet::new();
        for level in &mut self.levels {
            while spent < budget {
                let Some(band) = level.pending.pop_front() else {
                    break;
                };
                spent += level.fill(&band, tiles, &mut missing);
            }
            if level.pending.is_empty() && level.valid != level.window {
                level.valid = level.window;
                level.dirty = true;
            }
        }
        if self.settled() {
            spent += self.refill_tiles(tiles, budget.saturating_sub(spent), &mut missing);
        }
        for key in &missing {
            self.filled.remove(key);
        }
        spent
    }

    /// Writes loaded tiles that are not filled into the windows, nearest the focus first, band
    /// by band within `budget`. Returns the cost spent.
    fn refill_tiles(
        &mut self,
        tiles: &TileSet,
        budget: u64,
        missing: &mut BTreeSet<(u8, u8)>,
    ) -> u64 {
        let mut spent = 0;
        while spent < budget {
            // A refill whose tile left the cache, or whose own nodes fell back, stops.
            if let Some(r) = &self.refill
                && (!tiles.contains(r.key.0, r.key.1) || missing.contains(&r.key))
            {
                self.refill = None;
            }
            if self.refill.is_none() {
                let (lat, lon) = self.focus.unwrap_or((0.0, 0.0));
                let next = tiles
                    .keys()
                    .filter(|k| !self.filled.contains(k) && self.in_window(*k))
                    .min_by(|a, b| {
                        tile_distance_m(*a, lat, lon)
                            .total_cmp(&tile_distance_m(*b, lat, lon))
                            .then(a.cmp(b))
                    });
                let Some(key) = next else {
                    break;
                };
                let bands = self
                    .levels
                    .iter()
                    .enumerate()
                    .filter_map(|(k, l)| {
                        let w = l.window?;
                        intersect(&w, &tile_rect(l.stride, key), level_cols(l.stride))
                            .map(|rect| (k, rect))
                    })
                    .flat_map(|(k, rect)| bands(rect).map(move |b| (k, b)))
                    .collect();
                self.refill = Some(Refill { key, bands });
            }
            let refill = self.refill.as_mut().expect("set above");
            match refill.bands.pop_front() {
                Some((k, band)) => spent += self.levels[k].fill(&band, tiles, missing),
                None => {
                    self.filled.insert(refill.key);
                    self.refill = None;
                }
            }
        }
        spent
    }

    /// Whether every level's window is valid in full.
    pub fn settled(&self) -> bool {
        self.levels.iter().all(|l| l.pending.is_empty())
    }

    /// Whether any level's window holds a node of tile `key`.
    fn in_window(&self, key: (u8, u8)) -> bool {
        self.levels.iter().any(|l| {
            l.window.is_some_and(|w| {
                intersect(&w, &tile_rect(l.stride, key), level_cols(l.stride)).is_some()
            })
        })
    }

    /// Whether tile `key`'s nodes in the windows are its own (it loaded and was written since).
    pub fn is_filled(&self, key: (u8, u8)) -> bool {
        self.filled.contains(&key)
    }

    /// Level `k`'s texels: `CLIP_SIZE²` f16 elevations (m), row-major.
    pub fn data(&self, k: usize) -> &[u16] {
        &self.levels[k].data
    }

    /// Level `k`'s valid rectangle.
    pub fn valid(&self, k: usize) -> Option<NodeRect> {
        self.levels[k].valid
    }

    /// Level `k`'s window.
    pub fn window(&self, k: usize) -> Option<NodeRect> {
        self.levels[k].window
    }

    /// Whether level `k`'s texels or valid rectangle changed since the last call.
    pub fn take_dirty(&mut self, k: usize) -> bool {
        std::mem::take(&mut self.levels[k].dirty)
    }

    /// The tiles the windows can show within `radius_m` of a latitude and longitude, nearest
    /// first, at most `max`. Uses the windows the point would get when there are none yet.
    pub fn tiles_wanted(
        &self,
        lat_deg: f64,
        lon_deg: f64,
        radius_m: f64,
        max: usize,
    ) -> Vec<(u8, u8)> {
        // The coarse level's window spans the fine one's.
        let stride = CLIP_STRIDES[1];
        let window = self.levels[1]
            .window
            .unwrap_or_else(|| window_around(stride, lat_deg, lon_deg));
        let s = i64::from(stride);
        let row_lo = (window.row0 * s / TILE_NODES).clamp(0, i64::from(TILE_ROWS) - 1);
        let row_hi =
            ((window.row0 + window.rows - 1) * s / TILE_NODES).clamp(0, i64::from(TILE_ROWS) - 1);
        let col_lo = window.col0 * s / TILE_NODES;
        let col_span = (window.cols * s + TILE_NODES - 1) / TILE_NODES + 1;
        let mut out: Vec<((u8, u8), f64)> = (row_lo..=row_hi)
            .flat_map(|r| {
                (col_lo..=col_lo + col_span)
                    .map(move |c| (r as u8, c.rem_euclid(i64::from(TILE_COLS)) as u8))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|&key| {
                intersect(&window, &tile_rect(stride, key), level_cols(stride)).is_some()
            })
            .map(|key| (key, tile_distance_m(key, lat_deg, lon_deg)))
            .filter(|&(_, d)| d <= radius_m)
            .collect();
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        out.into_iter().take(max).map(|(k, _)| k).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::{DType, GridKind};
    use crate::region::tiles::fixtures::tile_from;

    /// A global overview (1° nodes) whose elevation is `f(lat, lon)`.
    fn overview_from(f: impl Fn(f64, f64) -> f32) -> Grid {
        let (h, w) = (181u32, 361u32);
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for i in 0..h {
            for j in 0..w {
                let e = f(90.0 - f64::from(i), -180.0 + f64::from(j));
                data.extend_from_slice(&f16::from_f32(e).to_le_bytes());
                data.extend_from_slice(&f16::from_f32(0.0).to_le_bytes());
            }
        }
        Grid {
            kind: GridKind::LatLon,
            dtype: DType::F16,
            channels: 2,
            width: w,
            height: h,
            data,
        }
    }

    /// The level-`k` texel value of node `(row, col)`.
    fn texel(map: &Clipmap, k: usize, row: i64, col: i64) -> f32 {
        let i = row.rem_euclid(SIZE) * SIZE + col.rem_euclid(SIZE);
        f16::from_bits(map.data(k)[i as usize]).to_f32()
    }

    fn settle(map: &mut Clipmap, tiles: &TileSet) -> usize {
        let mut steps = 0;
        while map.step(tiles, 400_000) > 0 {
            steps += 1;
            assert!(steps < 1000, "the clipmap never settles");
        }
        steps
    }

    #[test]
    fn windows_centre_snap_and_stay_inside_the_poles() {
        let w = window_around(1, 46.0, 8.0);
        assert_eq!((w.rows, w.cols), (SIZE, SIZE));
        assert_eq!(w.row0 % CLIP_STEP, 0);
        assert_eq!(w.col0 % CLIP_STEP, 0);
        let (r, c) = node_of(1, 46.0, 8.0);
        assert!((r - (w.row0 as f64 + 540.0)).abs() <= 30.0);
        assert!((c - (w.col0 as f64 + 540.0)).abs() <= 30.0);
        let north = window_around(2, 89.9, 0.0);
        assert_eq!(north.row0, 0);
        let south = window_around(2, -89.9, 0.0);
        assert_eq!(south.row0 + south.rows, level_rows(2));
        // Across the antimeridian the window wraps.
        let east = window_around(1, 0.0, 179.0);
        assert!(east.col0 + east.cols > level_cols(1));
    }

    #[test]
    fn rectangles_intersect_and_subtract_around_the_globe() {
        let n = level_cols(1);
        let a = NodeRect {
            row0: 0,
            col0: n - 100,
            rows: 200,
            cols: 300,
        };
        let b = NodeRect {
            row0: 50,
            col0: 50,
            rows: 500,
            cols: 500,
        };
        let i = intersect(&a, &b, n).unwrap();
        assert_eq!(
            i,
            NodeRect {
                row0: 50,
                col0: 50,
                rows: 150,
                cols: 150
            }
        );
        let parts = minus(&a, &i, n);
        let area: i64 = parts.iter().map(|r| r.rows * r.cols).sum();
        assert_eq!(area, a.rows * a.cols - i.rows * i.cols);
        for p in &parts {
            assert_eq!(intersect(p, &i, n), None);
            assert_eq!(intersect(&a, p, n), Some(*p));
        }
        assert_eq!(
            intersect(
                &a,
                &NodeRect {
                    row0: 0,
                    col0: 1000,
                    rows: 10,
                    cols: 10
                },
                n
            ),
            None
        );
    }

    #[test]
    fn the_fine_level_copies_tile_nodes_and_falls_back_to_the_overview() {
        // Tile r09c37 holds 40–45°N, 5–10°E; its east neighbour is missing.
        let f = |lat: f64, lon: f64| (1000.0 + 50.0 * lat + 20.0 * lon) as f32;
        let mut tiles = TileSet::new();
        tiles
            .insert(9, 37, tile_from(9, 37, |lat, lon| (f(lat, lon), 3)))
            .unwrap();
        tiles.set_overview(overview_from(|_, _| -7.0)).unwrap();
        let mut map = Clipmap::new();
        map.follow(42.5, 7.5);
        settle(&mut map, &tiles);
        assert!(map.is_filled((9, 37)));
        assert!(!map.is_filled((9, 38)));
        assert_eq!(map.valid(0), map.window(0));
        // Node at 42.5°N 7.5°E: row (90 − 42.5)·60, col 187.5·60.
        let (r, c) = (2850, 11250);
        let want = f16::from_f32(f(42.5, 7.5)).to_f32();
        assert_eq!(texel(&map, 0, r, c), want);
        // 11°E is in the missing tile: the overview.
        assert_eq!(texel(&map, 0, r, 191 * 60), -7.0);
        // The shared edge at 10°E reads from the loaded tile.
        let edge = f16::from_f32(f(42.5, 10.0)).to_f32();
        assert_eq!(texel(&map, 0, r, 190 * 60), edge);
    }

    #[test]
    fn the_coarse_level_is_a_tent_of_tile_nodes() {
        let f = |lat: f64, lon: f64| (100.0 * lat + 10.0 * lon) as f32;
        let mut tiles = TileSet::new();
        tiles
            .insert(9, 37, tile_from(9, 37, |lat, lon| (f(lat, lon), 3)))
            .unwrap();
        let mut map = Clipmap::new();
        map.follow(42.5, 7.5);
        settle(&mut map, &tiles);
        // A tent of a linear field is the field at the centre (to f16 rounding of the inputs).
        let (r, c) = (2850 / 2, 11250 / 2);
        let got = texel(&map, 1, r, c);
        assert!((got - f(42.5, 7.5)).abs() < 4.0, "{got}");
    }

    #[test]
    fn a_move_keeps_the_shared_nodes_and_fills_only_the_rest() {
        let mut tiles = TileSet::new();
        for (r, c) in [(9, 36), (9, 37), (9, 38), (10, 37)] {
            tiles
                .insert(r, c, tile_from(r, c, |lat, lon| ((lat + lon) as f32, 3)))
                .unwrap();
        }
        let mut map = Clipmap::new();
        map.follow(42.5, 7.5);
        settle(&mut map, &tiles);
        let before = map.window(0).unwrap();
        // A small move keeps the window.
        map.follow(42.5, 8.5);
        assert_eq!(map.window(0), Some(before));
        // A far one moves it; the valid part shrinks to the overlap until the bands are filled.
        map.follow(42.5, 12.0);
        let after = map.window(0).unwrap();
        assert_ne!(after, before);
        let v = map.valid(0).unwrap();
        assert_eq!(intersect(&after, &before, level_cols(1)), Some(v));
        let spent = map.step(&tiles, 1);
        assert!(spent > 0 && spent < (SIZE * SIZE) as u64);
        settle(&mut map, &tiles);
        assert_eq!(map.valid(0), Some(after));
        for key in [(9, 36), (9, 37), (9, 38), (10, 37)] {
            assert!(map.is_filled(key), "{key:?}");
        }
    }

    #[test]
    fn a_tile_that_arrives_later_is_refilled() {
        let mut tiles = TileSet::new();
        tiles.set_overview(overview_from(|_, _| 5.0)).unwrap();
        let mut map = Clipmap::new();
        map.follow(42.5, 7.5);
        settle(&mut map, &tiles);
        assert_eq!(texel(&map, 0, 2850, 11250), 5.0);
        map.take_dirty(0);
        tiles
            .insert(9, 37, tile_from(9, 37, |_, _| (321.0, 3)))
            .unwrap();
        assert!(!map.is_filled((9, 37)));
        settle(&mut map, &tiles);
        assert!(map.is_filled((9, 37)));
        assert!(map.take_dirty(0));
        assert_eq!(texel(&map, 0, 2850, 11250), 321.0);
        assert_eq!(texel(&map, 1, 2850 / 2, 11250 / 2), 321.0);
    }

    #[test]
    fn wanted_tiles_are_near_first_and_inside_the_window() {
        let map = Clipmap::new();
        let want = map.tiles_wanted(42.5, 7.5, 1_500_000.0, 48);
        assert_eq!(want.first(), Some(&(9, 37)));
        assert!(want.len() <= 48 && want.len() > 9);
        let d: Vec<f64> = want
            .iter()
            .map(|&k| tile_distance_m(k, 42.5, 7.5))
            .collect();
        assert!(d.windows(2).all(|w| w[0] <= w[1]));
        assert!(d.iter().all(|&d| d <= 1_500_000.0));
        // Across the antimeridian.
        let want = map.tiles_wanted(0.0, 179.9, 600_000.0, 48);
        assert!(want.contains(&(18, 71)) && want.contains(&(18, 0)));
    }

    /// Zero inside a tile, else the way to its nearest edge or corner, also across the
    /// antimeridian.
    #[test]
    fn a_tiles_distance_is_to_its_nearest_point() {
        let deg = EARTH_RADIUS_M.to_radians();
        // Tile (9, 37): 40–45° N, 5–10° E.
        let key = (9, 37);
        for (lat, lon) in [(42.5, 7.5), (40.1, 5.1), (44.9, 9.9)] {
            assert!(tile_distance_m(key, lat, lon) < 1e-3, "{lat} {lon}");
        }
        assert!((tile_distance_m(key, 47.0, 7.0) - 2.0 * deg).abs() < 1.0);
        assert!((tile_distance_m(key, 39.0, 9.0) - deg).abs() < 1.0);
        for (lon, off) in [(4.0, 1.0f64), (13.0, 3.0)] {
            let at = tile_distance_m(key, 42.0, lon);
            let want = off * deg * 42f64.to_radians().cos();
            assert!((at / want - 1.0).abs() < 1e-3, "{lon}: {at} {want}");
        }
        // Tile (18, 0) starts at 180° W: a degree east of 179° E.
        assert!((tile_distance_m((18, 0), -2.0, 179.0) - deg).abs() < 200.0);
    }
}
