//! Natural Earth 1:10m land at one arcminute. The run table stays in the compiled bytes.
//!
//! Harbours and straits narrower than its rows (1.85 km apart) take OpenStreetMap's shore
//! instead ([`harbours`]): Port Jackson under the Sydney Harbour Bridge, the East River, the
//! Golden Horn and the Bosporus, the tidal Thames, the Venetian Lagoon. Small-island coasts it
//! loses take OpenStreetMap's shore too ([`islands`]): the Ten Thousand Islands, the Florida
//! Keys. All of them are today's shore;
//! ground filled out of a harbour is water before the year it was made ([`super::made_land`]),
//! so the survey's functions that a region reads take the year (CE) it stands in.
use bevy_math::{DVec2, DVec3};
use std::io::Read;
use std::sync::OnceLock;

use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};

mod cities;
mod indexed_boxes;
mod settled;

pub use settled::{REACH_M as SETTLED_REACH_M, settled};

fn mask() -> &'static [u8] {
    crate::packed::packed_bytes!("hydrology/coast_mask.bin")
}
const WIDTH: usize = 21600;
const HEIGHT: usize = 10800;

fn offset(row: usize) -> usize {
    let pos = 8 + 4 * row;
    u32::from_le_bytes(mask()[pos..pos + 4].try_into().unwrap()) as usize
}

const LON_UNITS: f64 = 3.0;
const WORLD: f64 = WIDTH as f64 * LON_UNITS;
/// The most the land function counts, either way, in [`LON_UNITS`] of longitude.
const LIMIT: f64 = 4.0 * LON_UNITS;

/// Run `i` of the mask: where its land starts and ends, in [`LON_UNITS`] from 180° W.
fn run(i: usize) -> (f64, f64) {
    let p = 8 + 4 * (HEIGHT + 1 + i);
    let u16_at = |k| f64::from(u16::from_le_bytes([mask()[k], mask()[k + 1]]));
    (u16_at(p), u16_at(p + 2))
}

/// The land runs of a row, from west to east.
fn runs(row: usize) -> impl Iterator<Item = (f64, f64)> {
    (offset(row)..offset(row + 1)).map(run)
}

/// Signed east-west distance to the nearest crossing. Limit the interpolation
/// to a few cells where a ring ends between two scanlines.
fn edge_distance(row: usize, x: f64) -> f64 {
    let (first, stop) = (offset(row), offset(row + 1));
    if first == stop {
        return -LIMIT;
    }
    let mut lo = first;
    let mut hi = stop;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if run(mid).1 <= x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let (start, end) = if lo == stop {
        let (a, b) = run(first);
        (a + WORLD, b + WORLD)
    } else {
        run(lo)
    };
    if x < start {
        let prev = if lo == first {
            run(stop - 1).1 - WORLD
        } else {
            run(lo - 1).1
        };
        return -((x - prev).min(start - x)).min(LIMIT);
    }
    let mut left = x - start;
    let mut right = end - x;
    if start == 0.0 && run(stop - 1).1 == WORLD {
        left += WORLD - run(stop - 1).0;
    }
    if end == WORLD && run(first).0 == 0.0 {
        right += run(first).1;
    }
    left.min(right).min(LIMIT)
}

/// The coast mask's signed land function at a point, in [`LON_UNITS`] of longitude: positive on
/// land, negative in water, zero on the coastline; continuous, and clamped to four units.
fn land_units(lat: f64, lon: f64) -> f64 {
    let y = ((90.0 - lat) * 60.0 - 0.5).clamp(0.0, (HEIGHT - 1) as f64);
    let row = y.floor() as usize;
    let x = ((lon + 180.0) * 60.0 * LON_UNITS).rem_euclid(WORLD);
    let a = edge_distance(row, x);
    let b = edge_distance((row + 1).min(HEIGHT - 1), x);
    a + (b - a) * y.fract()
}

/// Whether today's survey holds land at a point.
pub(crate) fn land_at(lat: f64, lon: f64) -> bool {
    land_metres(lat, lon, TODAY_CE) > 0.0
}

use crate::deep_time::CalendarYear;

/// The year (CE) of today's shore: every piece of made land made, but for an island drawn as
/// narrow land (made in 9999).
pub const TODAY_CE: CalendarYear = CalendarYear::PRESENT;

/// The survey's land function in metres, positive on land: the coast mask's east-west
/// distance ([`land_units`]), and the distance to OpenStreetMap's shore where a harbour box holds
/// the point ([`harbours::shore_m`]) over an island box's ([`islands::shore_m`]) over a city
/// box's ([`cities::shore_m`]), each blended across its box's edge; in `year`,
/// no more than minus the distance into made land not yet made ([`super::made_land`]).
fn land_metres(lat: f64, lon: f64, year: CalendarYear) -> f64 {
    match settled(lat, lon) {
        Some(true) => coarse_metres(LIMIT, lat),
        Some(false) => coarse_metres(-LIMIT, lat),
        None => land_metres_searching(lat, lon, year, Boxes::ALL),
    }
}

/// The coast mask's `units` ([`land_units`]) in metres at `lat`.
fn coarse_metres(units: f64, lat: f64) -> f64 {
    units * (1852.0 / LON_UNITS) * lat.to_radians().cos().max(0.01)
}

/// Which boxes' shores lie over the coast mask's, beside the island boxes'.
#[derive(Copy, Clone)]
struct Boxes {
    harbours: bool,
    cities: bool,
}

impl Boxes {
    const ALL: Boxes = Boxes {
        harbours: true,
        cities: true,
    };
}

/// [`land_metres`] where a shore may be near, with the shores of `boxes`.
fn land_metres_searching(lat: f64, lon: f64, year: CalendarYear, boxes: Boxes) -> f64 {
    let coarse = coarse_metres(land_units(lat, lon), lat);
    let blend = |under: f64, over: Option<(f64, f64)>| match over {
        Some((fine, weight)) => under + (fine - under) * weight,
        None => under,
    };
    // A harbour box over an island box (the IJsselmeer's in the Wadden's) blends into the
    // island shore across its edge, not into the coast mask.
    let mut today = coarse;
    if boxes.cities {
        today = blend(today, cities::shore_m(lat, lon));
    }
    today = blend(today, islands::shore_m(lat, lon));
    if boxes.harbours {
        today = blend(today, harbours::shore_m(lat, lon));
    }
    unmade(today, lat, lon, year)
}

/// The land function `land` at a point, in `year` ([`dated_m`](super::made_land::dated_m)).
fn unmade(land: f64, lat: f64, lon: f64, year: CalendarYear) -> f64 {
    if !super::made_land::any_near(lat, lon) {
        return land;
    }
    super::made_land::dated_m(super::made_land::shipped(), land, lat, lon, year)
}

/// `rise_m`, the height (m) given to land that the elevation grid reads as sea floor, at `dir` in
/// `year`: no higher than land the sea has since taken stood there
/// ([`low_land_m`](super::made_land::low_land_m)).
pub fn lost_land_m(dir: RenderDir, rise_m: f64, year: CalendarYear) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    super::made_land::low_land_m(super::made_land::shipped(), rise_m, lat, lon, year)
}

/// The survey's land function at `dir` in metres, positive on land ([`land_metres`]).
fn land_m(dir: DVec3, year: CalendarYear) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(dir)));
    land_metres(lat, lon, year)
}

/// Fine shores for harbours and straits (`data/hydrology/harbours.bin`, baked from
/// OpenStreetMap by `tools/bakers/bake_harbours.py`; ODbL 1.0, a separate database, see
/// data/README.md "Harbour shores"). The coast mask's rows lie 1.85 km apart, so a harbour or
/// strait narrower than that read as land: the Sydney Harbour Bridge and the Opera House stood
/// on dry ground 15 to 21 m up, and the Brooklyn Bridge crossed no East River (landmarks,
/// 2026-12-09). Each box holds the signed distance (m) to the shore on a grid two arcseconds
/// apart, positive on land; water narrower than 60 m (a creek) and land narrower than that (a
/// pier) are left out.
pub mod harbours {
    use super::*;
    use crate::hydrology::squares::Squares;

    /// The file's magic: "Time Fly harbours", version 1.
    const MAGIC: &[u8; 4] = b"TFH1";
    fn bytes() -> &'static [u8] {
        crate::packed::packed_bytes!("hydrology/harbours.bin")
    }
    /// The stored distance's unit (m).
    const STEP_M: f64 = 8.0;
    /// How far (m) inside a box's edge its shore takes over from the coast mask entirely. The
    /// two surveys draw a shore up to a kilometre apart; across the band the drawn one slides
    /// from one to the other, without a step at the edge.
    pub(crate) const BLEND_M: f64 = 1_500.0;

    /// One box's distances.
    pub struct Harbour {
        id: String,
        west: f64,
        south: f64,
        cell: f64,
        cols: usize,
        rows: usize,
        /// The box's zstd stream of [`Self::distance`].
        packed: &'static [u8],
        /// Rows south to north, each west to east, in [`STEP_M`]: inflated from [`Self::packed`]
        /// at the box's first lookup. The island table inflates to 95 MB, a second of work in
        /// CI's unoptimized zstd, and decoding it all at once inside the continental pass, on the
        /// compute pool every test shares, timed out region_loading's 0 ka pass (PR 424).
        distance: OnceLock<Tiles>,
    }

    /// A box's distances in [`TILE`]-cell square tiles: a tile far from any shore holds one
    /// value (the distance saturates at ±1 km) and is kept as that value alone. All the boxes
    /// inflate to about 105 MB whole and about 27 MB tiled; the continental pass reads nearly
    /// every box, so the whole grids stayed in memory for the rest of the game.
    struct Tiles {
        /// Tiles per row.
        across: usize,
        /// Per tile, south to north and west to east: [`UNIFORM`] plus its one value as a byte,
        /// or the index of its cells' first entry in `cells`.
        tiles: Vec<u32>,
        /// The mixed tiles' cells, [`TILE`] × [`TILE`] each, row by row (cells past the box's
        /// edge repeat nothing and read 0).
        cells: Vec<i8>,
    }

    /// A tile's side in cells.
    const TILE: usize = 16;
    /// Marks a tile of one value.
    const UNIFORM: u32 = 1 << 31;

    impl Tiles {
        fn new(grid: &[u8], cols: usize, rows: usize) -> Self {
            let across = cols.div_ceil(TILE);
            let down = rows.div_ceil(TILE);
            let mut tiles = Vec::with_capacity(across * down);
            let mut cells = Vec::new();
            for ty in 0..down {
                for tx in 0..across {
                    let (x0, y0) = (tx * TILE, ty * TILE);
                    let (x1, y1) = ((x0 + TILE).min(cols), (y0 + TILE).min(rows));
                    let first = grid[y0 * cols + x0];
                    let uniform = (y0..y1).all(|y| {
                        grid[y * cols + x0..y * cols + x1]
                            .iter()
                            .all(|&v| v == first)
                    });
                    if uniform {
                        tiles.push(UNIFORM | u32::from(first));
                        continue;
                    }
                    let at = u32::try_from(cells.len()).expect("shore tiles under 2 GB");
                    assert!(at < UNIFORM, "shore tiles under 2 GB");
                    tiles.push(at);
                    for y in y0..y0 + TILE {
                        for x in x0..x0 + TILE {
                            let v = if x < x1 && y < y1 {
                                grid[y * cols + x]
                            } else {
                                0
                            };
                            cells.push(v as i8);
                        }
                    }
                }
            }
            cells.shrink_to_fit();
            Self {
                across,
                tiles,
                cells,
            }
        }

        /// The distance at cell `(i, j)` (in [`STEP_M`]).
        fn get(&self, i: usize, j: usize) -> i8 {
            let tile = self.tiles[(j / TILE) * self.across + i / TILE];
            if tile & UNIFORM != 0 {
                tile as u8 as i8
            } else {
                self.cells[tile as usize + (j % TILE) * TILE + i % TILE]
            }
        }
    }

    #[cfg(test)]
    #[test]
    fn tiles_read_back_every_cell() {
        for (cols, rows) in [(2, 2), (16, 16), (17, 33), (50, 41)] {
            // Saturated land and water with a mixed shore band and a lone odd cell.
            let grid: Vec<u8> = (0..cols * rows)
                .map(|k| {
                    let (x, y) = (k % cols, k / cols);
                    match (x + y) as i32 - 30 {
                        d if d < -4 => 127,
                        d if d > 4 => (-128i8) as u8,
                        d => (-d * 20) as i8 as u8,
                    }
                })
                .enumerate()
                .map(|(k, v)| if k == cols * rows / 2 { 3 } else { v })
                .collect();
            let tiles = Tiles::new(&grid, cols, rows);
            for j in 0..rows {
                for i in 0..cols {
                    assert_eq!(
                        tiles.get(i, j),
                        grid[j * cols + i] as i8,
                        "{cols}x{rows} ({i}, {j})"
                    );
                }
            }
        }
    }

    impl Harbour {
        /// Inflates the box's distances now.
        pub(crate) fn inflate(&self) {
            self.distance();
        }
        fn distance(&self) -> &Tiles {
            self.distance.get_or_init(|| {
                let mut out = Vec::with_capacity(self.cols * self.rows);
                ruzstd::decoding::StreamingDecoder::new(self.packed)
                    .expect("harbour zstd")
                    .read_to_end(&mut out)
                    .expect("harbour zstd");
                assert_eq!(out.len(), self.cols * self.rows, "harbour {} size", self.id);
                Tiles::new(&out, self.cols, self.rows)
            })
        }

        pub(crate) fn west(&self) -> f64 {
            self.west
        }

        pub(crate) fn south(&self) -> f64 {
            self.south
        }

        pub(crate) fn east(&self) -> f64 {
            self.west + (self.cols - 1) as f64 * self.cell
        }

        pub(crate) fn north(&self) -> f64 {
            self.south + (self.rows - 1) as f64 * self.cell
        }

        /// `[west, south, east, north]` degrees: the outer cells' centres.
        pub(crate) fn bbox(&self) -> [f64; 4] {
            [self.west, self.south, self.east(), self.north()]
        }

        /// Whether the box holds a point (longitude in [-180, 180)).
        pub(crate) fn holds(&self, lat: f64, lon: f64) -> bool {
            lat >= self.south && lat <= self.north() && lon >= self.west && lon <= self.east()
        }

        /// The bilinear distance (m) and the box's weight at a point inside the box.
        pub(crate) fn at(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
            let x = (lon - self.west) / self.cell;
            let y = (lat - self.south) / self.cell;
            let last_x = (self.cols - 1) as f64;
            let last_y = (self.rows - 1) as f64;
            if !(0.0..=last_x).contains(&x) || !(0.0..=last_y).contains(&y) {
                return None;
            }
            let (i, j) = (
                (x.floor() as usize).min(self.cols - 2),
                (y.floor() as usize).min(self.rows - 2),
            );
            let (fx, fy) = (x - i as f64, y - j as f64);
            let distance = self.distance();
            let v = |i: usize, j: usize| f64::from(distance.get(i, j)) * STEP_M;
            let south = v(i, j) + (v(i + 1, j) - v(i, j)) * fx;
            let north = v(i, j + 1) + (v(i + 1, j + 1) - v(i, j + 1)) * fx;
            let metres_per_cell = self.cell.to_radians() * crate::region::frame::EARTH_RADIUS_M;
            let edge_cells = (x.min(last_x - x) * lat.to_radians().cos()).min(y.min(last_y - y));
            let t = (edge_cells * metres_per_cell / BLEND_M).clamp(0.0, 1.0);
            Some((south + (north - south) * fy, t * t * (3.0 - 2.0 * t)))
        }
    }

    /// Boxes in the harbours' layout under `magic` (the reservoir shores share it), with their
    /// ids. Each box's grid inflates at its first lookup ([`Harbour::at`]).
    pub(crate) fn parse_boxes(bytes: &'static [u8], magic: &[u8; 4]) -> Vec<(String, Harbour)> {
        assert_eq!(&bytes[..4], magic, "shore boxes' magic");
        let mut at = 4;
        let mut take = |n: usize| {
            let s = &bytes[at..at + n];
            at += n;
            s
        };
        let u32_at = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap()) as usize;
        let f64_at = |b: &[u8]| f64::from_le_bytes(b.try_into().unwrap());
        let count = u32_at(take(4));
        (0..count)
            .map(|_| {
                let len = take(1)[0] as usize;
                let id = String::from_utf8(take(len).to_vec()).expect("harbour id");
                let (west, south, cell) = (f64_at(take(8)), f64_at(take(8)), f64_at(take(8)));
                let (cols, rows, packed) = (u32_at(take(4)), u32_at(take(4)), u32_at(take(4)));
                assert!(cols >= 2 && rows >= 2, "harbour {id} size");
                let h = Harbour {
                    id: id.clone(),
                    west,
                    south,
                    cell,
                    cols,
                    rows,
                    packed: take(packed),
                    distance: OnceLock::new(),
                };
                (id, h)
            })
            .collect()
    }

    fn parse(bytes: &'static [u8]) -> Vec<Harbour> {
        parse_boxes(bytes, MAGIC).into_iter().map(|b| b.1).collect()
    }

    /// The baked boxes, read on first use (each grid inflates at its first lookup).
    pub(crate) fn all() -> &'static [Harbour] {
        static ALL: OnceLock<Vec<Harbour>> = OnceLock::new();
        ALL.get_or_init(|| parse(bytes()))
    }

    /// The boxes' settings that the game reads from `data/hydrology/harbours.json` (the rest
    /// is the bake's): each box's bounds, its `river_mouth_m`, whether it `draws_lakes`, its
    /// `land_top_m`, its `channel_ground_m`, whether it `routes_by_mask` and its `river_bank`.
    struct Setting {
        bbox: [f64; 4],
        river_mouth_m: f64,
        draws_lakes: bool,
        land_top_m: Option<f64>,
        channel_ground_m: Option<f64>,
        routes_by_mask: bool,
        river_bank: Option<[f64; 4]>,
    }

    fn settings() -> &'static [Setting] {
        #[derive(serde::Deserialize)]
        struct Config {
            boxes: Vec<Row>,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            bbox: [f64; 4],
            #[serde(default)]
            river_mouth_m: f64,
            #[serde(default)]
            draws_lakes: bool,
            land_top_m: Option<f64>,
            channel_ground_m: Option<f64>,
            #[serde(default)]
            routes_by_mask: bool,
            river_bank: Option<[f64; 4]>,
        }
        static SETTINGS: OnceLock<Vec<Setting>> = OnceLock::new();
        SETTINGS.get_or_init(|| {
            let config: Config = serde_json::from_str(crate::hydrology::lakemap::HARBOURS_JSON)
                .expect("the harbour boxes parse");
            config
                .boxes
                .into_iter()
                .filter(|b| {
                    b.river_mouth_m > 0.0
                        || b.draws_lakes
                        || b.land_top_m.is_some()
                        || b.channel_ground_m.is_some()
                        || b.routes_by_mask
                        || b.river_bank.is_some()
                })
                .map(|b| Setting {
                    bbox: b.bbox,
                    river_mouth_m: b.river_mouth_m,
                    draws_lakes: b.draws_lakes,
                    land_top_m: b.land_top_m,
                    channel_ground_m: b.channel_ground_m,
                    routes_by_mask: b.routes_by_mask,
                    river_bank: b.river_bank,
                })
                .collect()
        })
    }

    fn setting(lat: f64, lon: f64) -> Option<&'static Setting> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        static SQUARES: OnceLock<Squares> = OnceLock::new();
        if !SQUARES
            .get_or_init(|| Squares::of(settings().iter().map(|b| b.bbox)))
            .touched(lat, lon)
        {
            return None;
        }
        settings().iter().find(|b| {
            let [w, s, e, n] = b.bbox;
            lat >= s && lat <= n && lon >= w && lon <= e
        })
    }

    /// How far (m) into a box's water a river drawn through it must run to end there (the box's
    /// `river_mouth_m`, else 0), at a point inside the box's bounds. The Mississippi crosses the
    /// New Orleans box as a river, left out of the box's water, and ended where it brushed the
    /// Bonnet Carré Spillway, leaving the river below undrawn (2026-12-11).
    pub(crate) fn river_mouth_m(lat: f64, lon: f64) -> f64 {
        setting(lat, lon).map_or(0.0, |b| b.river_mouth_m)
    }

    /// The highest ground (m) the box's water floods: its `channel_ground_m`, else
    /// [`HARBOUR_CHANNEL_GROUND_M`]. The Hudson's gorge through the Highlands, 400 to 600 m
    /// wide between hills of 300 m and more, averages with them into cells of 80 to 120 m
    /// (ETOPO 2022), which left dry necks across the river at Anthony's Nose and West Point.
    pub(crate) fn channel_ground_m(lat: f64, lon: f64) -> f64 {
        setting(lat, lon)
            .and_then(|b| b.channel_ground_m)
            .unwrap_or(HARBOUR_CHANNEL_GROUND_M)
    }

    /// Whether the point is in the part of a box that its `river_bank` bounds: the water there is
    /// a tidal river's, whose banks are no beach of the sea's. Bangkok had 300 m of sand along
    /// both sides of the Chao Phraya, over the city (2026-12-29).
    pub fn river_bank(lat: f64, lon: f64) -> bool {
        let part = setting(lat, lon).and_then(|b| b.river_bank);
        part.is_some_and(|[w, s, e, n]| (s..=n).contains(&lat) && (w..=e).contains(&lon))
    }

    /// Whether the hydrology's lattice keeps to the coast mask inside the box at the point
    /// ([`surveyed_node_water`]).
    pub(crate) fn routes_by_mask(lat: f64, lon: f64) -> bool {
        setting(lat, lon).is_some_and(|b| b.routes_by_mask)
    }

    /// Whether a box that `draws_lakes` holds the point past its edge band's middle: there its
    /// shore is all the standing water a region draws, and the hydrology's lakes are not drawn.
    /// The lake map's cells lie three arc-minutes apart: at the present day they drew Lake
    /// Maurepas and Lake Salvador as square lumps twice their size, and in every past era the
    /// lakes were gone (New Orleans, 2026-12-11).
    pub fn draws_lakes(lat: f64, lon: f64) -> bool {
        setting(lat, lon).is_some_and(|b| b.draws_lakes)
            && shore_m(lat, lon).is_some_and(|(_, weight)| weight > 0.5)
    }

    /// `rise_m`, the height (m) given to land that the elevation grid reads as sea floor, held
    /// under the box's `land_top_m`, fully so past the box's edge band. A beach climbs from the
    /// shore to 13 m before it levels, which stood all of Venice on a plateau and made a gorge
    /// with jagged walls of the Grand Canal at the Rialto (Tony's canal shot, 2026-12-23).
    pub fn low_land_m(dir: RenderDir, rise_m: f64) -> f64 {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        let Some(top) = setting(lat, lon).and_then(|b| b.land_top_m) else {
            return rise_m;
        };
        let weight = shore_m(lat, lon).map_or(0.0, |(_, weight)| weight);
        rise_m + (rise_m.min(top) - rise_m) * weight
    }

    /// The distance (m, positive on land) to OpenStreetMap's shore at a point a harbour box
    /// holds, with the box's weight: 0 on its edge, 1 from [`BLEND_M`] inside it on.
    pub(crate) fn shore_m(lat: f64, lon: f64) -> Option<(f64, f64)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        static SQUARES: OnceLock<Squares> = OnceLock::new();
        if !SQUARES
            .get_or_init(|| Squares::of(all().iter().map(Harbour::bbox)))
            .touched(lat, lon)
        {
            return None;
        }
        all()
            .iter()
            .find_map(|h| h.holds(lat, lon).then(|| h.at(lat, lon)).flatten())
    }
}

/// Fine shores for small-island coasts (`data/hydrology/islands.bin`, baked from OpenStreetMap
/// by `tools/bakers/bake_islands.py`; ODbL 1.0, a separate database, see data/README.md "Island
/// shores"), in the harbours' layout. Natural Earth merges an archipelago of islets into a few
/// lumps and the coast mask's rows lie 1.85 km apart, so the Ten Thousand Islands' 1,200
/// mangrove islands were six smooth blobs and the Florida Keys broke up between Long Key and
/// Marathon, with Key West in specks (2026-12-11). Each box holds the signed distance (m) to the
/// shore, positive on land, on its own grid; islands narrower than about 100 m are left out.
///
/// Unlike a harbour box, an island box only redraws the shore: it floods no higher ground
/// ([`channel_ground_m`]) and joins no water across a texel's corner ([`harbour_bridge`]),
/// which would cut a chain of keys running aslant at every step. It ends no rivers either,
/// unless it gives a `river_mouth_m` ([`delta_water`]): a delta whose channels OpenStreetMap
/// draws as tidal water.
/// Inflates every harbour and island box now rather than at its first lookup. The continental
/// pass reads nearly every box anyway; the web's region worker calls this before its first pass.
/// It reads no city box ([`surveyed_node_water`]): those inflate as a region reaches them.
pub fn inflate_boxes() {
    for h in harbours::all() {
        h.inflate();
    }
    for (_, h) in islands::all() {
        h.inflate();
    }
}

pub(crate) mod islands {
    use super::harbours::{Harbour, parse_boxes};
    use super::indexed_boxes::IndexedBoxes;
    use std::sync::OnceLock;

    /// The file's magic: "Time Fly islands", version 1.
    const MAGIC: &[u8; 4] = b"TFI1";
    fn bytes() -> &'static [u8] {
        crate::packed::packed_bytes!("hydrology/islands.bin")
    }

    /// The baked boxes, read on first use (each grid inflates at its first lookup).
    pub(super) fn table() -> &'static IndexedBoxes {
        static TABLE: OnceLock<IndexedBoxes> = OnceLock::new();
        TABLE.get_or_init(|| IndexedBoxes::new(parse_boxes(bytes(), MAGIC)))
    }

    /// The baked boxes with their ids.
    pub(crate) fn all() -> &'static [(String, Harbour)] {
        table().all()
    }

    /// The distance (m, positive on land) to OpenStreetMap's shore at a point an island box
    /// holds, with the box's weight ([`IndexedBoxes::shore_m`]).
    pub(crate) fn shore_m(lat: f64, lon: f64) -> Option<(f64, f64)> {
        table().shore_m(lat, lon)
    }

    /// The island boxes (`data/hydrology/islands.json`, baked into `islands.bin` by
    /// `tools/bakers/bake_islands.py`): the game reads each box's `river_mouth_m`.
    const ISLANDS_JSON: &str = include_str!("../../../../data/hydrology/islands.json");

    /// The boxes whose water ends the rivers drawn into it: each box's bounds and its
    /// `river_mouth_m`, for the boxes that give one.
    fn river_mouths() -> &'static [([f64; 4], f64)] {
        #[derive(serde::Deserialize)]
        struct Config {
            boxes: Vec<Row>,
        }
        #[derive(serde::Deserialize)]
        struct Row {
            bbox: [f64; 4],
            #[serde(default)]
            river_mouth_m: f64,
        }
        static MOUTHS: OnceLock<Vec<([f64; 4], f64)>> = OnceLock::new();
        MOUTHS.get_or_init(|| {
            let config: Config =
                serde_json::from_str(ISLANDS_JSON).expect("the island boxes parse");
            config
                .boxes
                .into_iter()
                .filter(|b| b.river_mouth_m > 0.0)
                .map(|b| (b.bbox, b.river_mouth_m))
                .collect()
        })
    }

    /// How far (m) into an island box's water a river drawn through it must run to end there,
    /// at a point inside the bounds of a box that gives one (a delta's: the Indus's): `None`
    /// elsewhere, where island boxes end no rivers.
    pub(crate) fn river_mouth_m(lat: f64, lon: f64) -> Option<f64> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        river_mouths()
            .iter()
            .find(|([w, s, e, n], _)| lat >= *s && lat <= *n && lon >= *w && lon <= *e)
            .map(|&(_, m)| m)
    }
}

/// The surveyed coastline near a point ([`surveyed_coast`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SurveyedCoast {
    /// About the distance (m) to the surveyed coastline: positive on land, negative in water.
    pub margin_m: f64,
    /// The unit tangent toward the surveyed water.
    pub seaward: DVec3,
}

/// The step (m) of [`surveyed_coast`]'s gradient.
const MARGIN_STEP_M: f64 = 50.0;

/// The surveyed coastline near `dir`, where it lies within about `reach_m`: the survey's land
/// function divided by its gradient, so a distance to the line wherever the line is straight
/// over a step, whichever way it runs (the function itself measures east-west, and between
/// scanlines a coast running east-west reads a few times its distance). `None` farther off.
pub fn surveyed_coast(dir: RenderDir, reach_m: f64, year: CalendarYear) -> Option<SurveyedCoast> {
    let p = dir.0.normalize();
    let f = land_m(p, year);
    // The function rises at most about five times faster than the distance (a coast running
    // east-west between scanlines a minute apart, its crossings clamped to four units).
    if f.abs() > 6.0 * reach_m {
        return None;
    }
    let (north, east) = crate::region::frame::RegionFrame { center: dir }.north_east();
    let step = MARGIN_STEP_M / crate::region::frame::EARTH_RADIUS_M;
    let at = |t: DVec3| land_m((p + t * step).normalize(), year);
    let gradient = DVec2::new(at(east) - f, at(north) - f) / MARGIN_STEP_M;
    let g = gradient.length();
    if g < 1e-3 {
        return None;
    }
    let margin_m = f / g;
    if margin_m.abs() > reach_m {
        return None;
    }
    let down = -gradient / g;
    Some(SurveyedCoast {
        margin_m,
        seaward: (east * down.x + north * down.y).normalize(),
    })
}

/// Whether the survey (Natural Earth's land) holds water at `dir` in `year`.
pub fn surveyed_water(dir: RenderDir, year: CalendarYear) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    land_metres(lat, lon, year) <= 0.0
}

/// [`surveyed_water`] for a node of the hydrology's lattice: inside a harbour box that
/// `routes_by_mask`, the shore beneath the box's own. The nodes lie 10 km apart, and the
/// Hudson's course ends at the one past Peekskill: 2 km from the river in OpenStreetMap, it
/// read as land, so the pass ran the Hudson on overland into the Hackensack's valley and the
/// region lost the Hackensack (2026-12-27). A city box never counts: it moves a shore by less
/// than a node could tell, and leaves every river's course as it is.
pub(crate) fn surveyed_node_water(dir: RenderDir, year: CalendarYear) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    if let Some(land) = settled(lat, lon) {
        return !land;
    }
    let boxes = Boxes {
        harbours: !harbours::routes_by_mask(lat, lon),
        cities: false,
    };
    land_metres_searching(lat, lon, year, boxes) <= 0.0
}

/// The survey's land function (m, positive on land: the distance to the shore) at `dir` in
/// `year`, where a harbour or city box holds the point: the one that tells the region's texels
/// land from water there. `None` outside those boxes.
pub fn fine_land_m(dir: RenderDir, year: CalendarYear) -> Option<f64> {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    harbours::shore_m(lat, lon).or_else(|| cities::shore_m(lat, lon))?;
    Some(land_metres(lat, lon, year))
}

/// `[west, south, east, north]` (degrees) of every box [`fine_land_m`] reads.
pub fn fine_boxes() -> impl Iterator<Item = [f64; 4]> {
    harbours::all()
        .iter()
        .map(harbours::Harbour::bbox)
        .chain(cities::bboxes())
}

/// How deep surveyed water stands where the one-arcminute DEM reads it as ground. A channel
/// a cell or two wide (the Hudson and East River at New York, Newark Bay, the Arthur Kill) is
/// averaged with its banks into a cell at about 0 m, though it is 10 to 20 m deep. Sea level
/// must fall further than this before the survey's water becomes dry ground; a few metres of
/// fall (New York's 3 m at 1.8 ka) no longer drains every estuary.
pub const SURVEYED_WATER_DEPTH_M: f64 = 10.0;

/// The highest ground a region still floods where the survey holds water: a channel a cell or
/// two wide reads up to about this beside its bluffs (the Hudson under the Palisades, 10 to
/// 20 m). Higher ground is a hill the survey and the DEM disagree about, and stays dry.
pub const SURVEYED_CHANNEL_GROUND_M: f64 = 25.0;

/// The highest ground a region floods where a harbour box's survey ([`harbours`]) holds water,
/// in place of [`SURVEYED_CHANNEL_GROUND_M`]. Its water is OpenStreetMap's, traced to within
/// tens of metres, so a channel a few hundred metres wide between steep banks is no hill the
/// survey disagrees about: the one-arcminute DEM averages Port Jackson under the Harbour Bridge
/// with its headlands into cells of 22 to 36 m, and the Bosporus at the Rumeli Fortress with its
/// slopes into cells of 54 to 78 m (ETOPO 2022), which left the harbour speckled with land.
pub(crate) const HARBOUR_CHANNEL_GROUND_M: f64 = 80.0;

/// The highest ground a region floods where a city box's shore ([`cities`]) holds water: under
/// Nice's and Wellington's hills the DEM's cells read the water beside them as 25 to 80 m high, and
/// over a marina up a steep inlet as 200 to 300 m (Dubrovnik, Flekkefjord). A city box's water
/// joins the sea, so none of it is a lake up a hill.
const CITY_CHANNEL_GROUND_M: f64 = 300.0;

/// Whether a harbour box's shore ([`harbours`]) holds water at `dir`, with the box's weight past
/// a half (inside its edge band's middle), at least the box's river mouth depth from its shore
/// ([`harbours::river_mouth_m`]): where a region's rivers end (the river builder's
/// `end_in_harbours`), in `year`.
pub fn harbour_water(dir: RenderDir, year: CalendarYear) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    harbours::shore_m(lat, lon).is_some_and(|(fine, weight)| {
        weight > 0.5 && unmade(fine, lat, lon, year) < -harbours::river_mouth_m(lat, lon)
    })
}

/// Whether a delta's island box (one with a [`islands::river_mouth_m`]) holds water at `dir`,
/// with the box's weight past a half, at least that depth from its shore, where no harbour box
/// holds the point: where a region's rivers end too (the river builder's `end_in_harbours`), in
/// `year`.
///
/// OpenStreetMap draws the Indus's last 30 km as tidal water between the mangrove islands, a
/// channel a kilometre wide that bends where it bends; the pass's course, from lattice nodes
/// 10 km apart, ran on beside it and across its bends as a second river over the land (the
/// owner's bug shots at the Indus mouth, 2026-12-15).
pub fn delta_water(dir: RenderDir, year: CalendarYear) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let Some(mouth_m) = islands::river_mouth_m(lat, lon) else {
        return false;
    };
    harbours::shore_m(lat, lon).is_none()
        && islands::shore_m(lat, lon)
            .is_some_and(|(fine, weight)| weight > 0.5 && unmade(fine, lat, lon, year) < -mouth_m)
}

/// Whether a city box holds water at `dir` at least [`CITY_MOUTH_M`] from its shore, with the
/// box's weight past a half, where no harbour or island box holds the point: where a region's
/// rivers end too, in `year`. The box's water joins the sea, and a course drawn on through it
/// from the pass's nodes, 10 km apart, left a river's bed dry between the banks of the tidal one
/// (the Delaware at Philadelphia, the Pearl at Guangzhou).
pub fn city_water(dir: RenderDir, year: CalendarYear) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    cities::shore_m(lat, lon)
        .is_some_and(|(fine, weight)| weight > 0.5 && unmade(fine, lat, lon, year) < -CITY_MOUTH_M)
        && harbours::shore_m(lat, lon).is_none()
        && islands::shore_m(lat, lon).is_none()
}

/// How far (m) from a city box's shore a river's course must come to end there: past a creek or
/// a dock it only clips.
const CITY_MOUTH_M: f64 = 40.0;

/// Whether a harbour box's land texel at `dir` joins harbour water that would otherwise meet
/// only at a corner. `neighbour(dx, dz)` is the texel `dx` columns east and `dz` rows south of
/// it in the region's grid.
///
/// A channel narrower than a texel or two (the Thames through the City, 250 to 350 m against
/// texels 293 m apart) reads water at one texel per row, so where it runs aslant two wet texels
/// often touch only at a corner. The terrain is bilinear, so between them the two dry corners
/// raise a land neck across the water: the Thames stopped 600 m west of Tower Bridge and went
/// on from the next row up (renders, 2026-12-09). Of the two dry texels beside such a corner,
/// the one nearer the water (less [`land_metres`], both if equal) is water too. Both texels
/// read the same four points, so they agree on which one it is.
pub fn harbour_bridge(
    dir: RenderDir,
    year: CalendarYear,
    neighbour: impl Fn(i32, i32) -> RenderDir,
) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let in_harbour = harbours::shore_m(lat, lon).is_some_and(|(_, weight)| weight > 0.5);
    let here = land_metres(lat, lon, year);
    if here <= 0.0 {
        return false;
    }
    let land = |dx: i32, dz: i32| land_m(neighbour(dx, dz).0, year);
    // East, south, west, north: each with the next is a corner's two sides.
    const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let side_land = SIDES.map(|(dx, dz)| land(dx, dz));
    let wet = side_land.map(|v| v <= 0.0);
    if (0..4).any(|k| {
        let (a, b) = (SIDES[k], SIDES[(k + 1) % 4]);
        wet[k] && wet[(k + 1) % 4] && {
            let across = land(a.0 + b.0, a.1 + b.1);
            across > 0.0 && here <= across
        }
    }) {
        return true;
    }
    if !in_harbour {
        return false;
    }
    // A harbour channel slightly narrower than one texel (e.g. the Harlem River, 234-281 m
    // against 293 m texels) can slip cleanly between two dry columns. Sample along each dry
    // orthogonal edge; when water crosses between them, wet whichever endpoint is nearer it.
    (0..4).any(|k| {
        let other = side_land[k];
        if other <= 0.0 || here > other {
            return false;
        }
        let (dx, dz) = SIDES[k];
        let nb = neighbour(dx, dz).0;
        [0.25, 0.5, 0.75].into_iter().any(|t| {
            let mid = dir.0.lerp(nb, t).normalize();
            let (mlat, mlon) = geo_to_latlon(render_to_geo(RenderDir(mid)));
            land_metres(mlat, mlon, year) <= 0.0
        })
    })
}

/// The highest ground a region floods where the survey holds water at `dir`:
/// [`SURVEYED_CHANNEL_GROUND_M`], rising to [`CITY_CHANNEL_GROUND_M`] inside a city box, and from
/// there to the box's own limit ([`harbours::channel_ground_m`]) inside a harbour box, each across
/// the box's edge band with its weight, as their shores are laid over each other. Mergellina's
/// marina lies under Posillipo's hill in Naples's city box, 500 m inside its harbour box's edge.
pub fn channel_ground_m(dir: RenderDir) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let over = |below_m: f64, limit_m: f64, weight: f64| below_m + (limit_m - below_m) * weight;
    let city = cities::shore_m(lat, lon).map_or(SURVEYED_CHANNEL_GROUND_M, |(_, weight)| {
        over(SURVEYED_CHANNEL_GROUND_M, CITY_CHANNEL_GROUND_M, weight)
    });
    harbours::shore_m(lat, lon).map_or(city, |(_, weight)| {
        over(city, harbours::channel_ground_m(lat, lon), weight)
    })
}

/// How far the sea must stand above today's before surveyed land the DEM reads as sea floor
/// floods. Tidal flats and polders (the Indus delta, the Fens) sit a metre or two below the
/// sea on the one-arcminute DEM; when any rise at all flooded them, a 6 mm rise at 100 years
/// ago gave the Indus mouth square pools of the DEM's cells, with no surf on their straight
/// edges, beside the survey's curved coast (2026-12-04). It matches the coastline clamp's 1 m.
pub(crate) const SURVEYED_LAND_RISE_M: f64 = 1.0;

/// Reconcile a surveyed coastline with DEM sign. Preserve flooding where relative sea
/// level has risen by more than [`SURVEYED_LAND_RISE_M`], and exposed shelves where it has
/// fallen since the survey by more than [`SURVEYED_WATER_DEPTH_M`]. The survey's shore is the
/// one of `year` ([`surveyed_water`]).
pub fn water(
    dir: RenderDir,
    year: CalendarYear,
    below: bool,
    shift: impl FnOnce() -> Option<f64>,
) -> Option<bool> {
    water_if(surveyed_water(dir, year), below, shift)
}

/// [`water`] where the survey holds water if `surveyed`.
pub fn water_if(surveyed: bool, below: bool, shift: impl FnOnce() -> Option<f64>) -> Option<bool> {
    if surveyed == below {
        return None;
    }
    let shift = shift()?;
    let water = if surveyed {
        shift <= SURVEYED_WATER_DEPTH_M
    } else {
        shift < -SURVEYED_LAND_RISE_M
    };
    (water != below).then_some(water)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    /// The owner, 2026-12-29: "Why are rivers in the wrong place for Bangkok and Brisbane?" Both
    /// cities' boxes hold their river between its banks. The Chao Phraya ran round Thonburi and
    /// west of Nonthaburi until it moved into the cuts of 1542 and 1636, and Ko Kret was an
    /// island only from 1722.
    #[test]
    fn bangkok_and_brisbane_have_their_rivers_where_they_ran() {
        let wet = |lat, lon, year| {
            surveyed_water(
                geo_to_render(latlon_to_geo(lat, lon)),
                CalendarYear::from_chronology(year).unwrap(),
            )
        };
        for (name, (lat, lon), from, until) in [
            ("the Grand Palace", (13.7515, 100.4877), 1542, 9999),
            ("Thonburi's bend", (13.7665, 100.4534), 0, 1542),
            ("below Nonthaburi", (13.8372, 100.4919), 1636, 9999),
            ("Nonthaburi's bend", (13.8542, 100.4244), 0, 1636),
            ("Ko Kret's cut", (13.9064, 100.4910), 1722, 9999),
            ("Rattanakosin", (13.7510, 100.4950), 9999, 9999),
            ("Kangaroo Point", (-27.4700, 153.0325), 0, 9999),
            ("Brisbane's city hall", (-27.4690, 153.0235), 9999, 9999),
        ] {
            for year in [1526, 1600, 1655, 1728, 1929, 2026] {
                let there = (from..until).contains(&year);
                assert_eq!(wet(lat, lon, year), there, "{name} in {year}");
            }
        }
        // Their banks are a river's, and the bays' shores the sea's.
        for (lat, lon, river) in [
            (13.7515, 100.4900, true),
            (13.5300, 100.6000, false),
            (-27.4700, 153.0310, true),
            (-27.4000, 153.1700, false),
        ] {
            assert_eq!(harbours::river_bank(lat, lon), river, "{lat} {lon}");
        }
        // The old river's banks tell the shore's distance on both sides of it.
        let off = land_metres(13.7665, 100.4552, CalendarYear(1526));
        assert!((50.0..120.0).contains(&off), "{off}");
    }

    #[test]
    fn survey_distinguishes_polders_and_water_and_respects_sea_level_changes() {
        assert_eq!(&mask()[..4], b"TFC2");
        assert_eq!(mask().len(), 8 + 4 * (HEIGHT + 1 + offset(HEIGHT)));
        // Lelystad in reclaimed Flevoland and open water off Louisiana.
        assert!(land_at(52.50, 5.48));
        // The sloping Kujukuri coast crosses the interior of one arcminute cell.
        assert!(!land_at(35.434, 140.405));
        assert!(land_at(35.448, 140.405));
        let sea = geo_to_render(latlon_to_geo(29.0, -89.0));
        let polder = geo_to_render(latlon_to_geo(52.50, 5.48));
        assert_eq!(water(polder, TODAY_CE, true, || Some(0.0)), Some(false));
        assert_eq!(water(polder, TODAY_CE, true, || Some(-10.0)), None);
        // A rise of millimetres (the Indus delta at 100 years ago) keeps the survey's land.
        assert_eq!(water(polder, TODAY_CE, true, || Some(-0.006)), Some(false));
        assert_eq!(
            water(polder, TODAY_CE, true, || Some(-SURVEYED_LAND_RISE_M)),
            Some(false)
        );
        assert_eq!(
            water(polder, TODAY_CE, true, || Some(-SURVEYED_LAND_RISE_M - 0.1)),
            None
        );
        assert_eq!(water(sea, TODAY_CE, false, || Some(0.0)), Some(true));
        // A few metres of fall keep a channel the DEM averaged away; a shelf-scale fall
        // exposes it.
        assert_eq!(water(sea, TODAY_CE, false, || Some(3.0)), Some(true));
        assert_eq!(
            water(sea, TODAY_CE, false, || Some(SURVEYED_WATER_DEPTH_M)),
            Some(true)
        );
        assert_eq!(
            water(sea, TODAY_CE, false, || Some(SURVEYED_WATER_DEPTH_M + 0.5)),
            None
        );
        assert_eq!(water(sea, TODAY_CE, false, || Some(120.0)), None);
        // The Hudson beside Manhattan, which the DEM reads as ground.
        let hudson = geo_to_render(latlon_to_geo(40.75, -74.015));
        assert_eq!(water(hudson, TODAY_CE, false, || Some(3.0)), Some(true));
        assert_eq!(land_at(-16.4, 179.3), land_at(-16.4, -180.7));
    }

    /// The New Orleans box draws its own lakes and lets the Mississippi run through its canals'
    /// mouths; the other boxes keep the hydrology's lakes and end rivers at their water.
    #[test]
    fn the_new_orleans_box_draws_its_lakes_and_keeps_the_river() {
        // Lake Maurepas and Lake Salvador, well inside the box.
        for (lat, lon) in [(30.25, -90.50), (29.74, -90.26)] {
            assert!(harbours::draws_lakes(lat, lon), "{lat} {lon}");
            assert_eq!(harbours::river_mouth_m(lat, lon), 150.0);
        }
        // The IJsselmeer and Sydney Harbour.
        for (lat, lon) in [(52.8093, 5.3748), (-33.85, 151.23)] {
            assert!(!harbours::draws_lakes(lat, lon), "{lat} {lon}");
            assert_eq!(harbours::river_mouth_m(lat, lon), 0.0);
        }
    }
}

#[cfg(test)]
mod coast_tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    /// Across the Strait of Gibraltar's north shore (the 500-year bench shot), the margin keeps
    /// the survey's sign, changes smoothly (no texel-sized steps) and points the seaward tangent
    /// down the land function.
    #[test]
    fn the_surveyed_margin_is_a_smooth_signed_distance() {
        let lon = -5.50;
        let mut last: Option<f64> = None;
        let mut crossed = false;
        for i in 0..400 {
            let lat = 36.06 - f64::from(i) * 0.0001;
            let dir = geo_to_render(latlon_to_geo(lat, lon));
            let Some(coast) = surveyed_coast(dir, 600.0, TODAY_CE) else {
                last = None;
                continue;
            };
            let land = land_at(lat, lon);
            if coast.margin_m.abs() > 20.0 {
                assert_eq!(
                    coast.margin_m > 0.0,
                    land,
                    "margin {} at {lat}",
                    coast.margin_m
                );
            }
            if let Some(prev) = last {
                // 11 m apart: a distance may change by about that much, never by a texel.
                assert!(
                    (coast.margin_m - prev).abs() < 40.0,
                    "margin jumps {prev} -> {} at {lat}",
                    coast.margin_m
                );
                crossed |= (prev > 0.0) != (coast.margin_m > 0.0);
            }
            let ahead = (dir.0.normalize() + coast.seaward * (30.0 / 6_371_000.0)).normalize();
            assert!(
                land_m(ahead, TODAY_CE) < land_m(dir.0.normalize(), TODAY_CE),
                "seaward climbs at {lat}"
            );
            last = Some(coast.margin_m);
        }
        assert!(crossed, "the line never crossed the coast");
        let inland = geo_to_render(latlon_to_geo(37.5, -4.0));
        assert_eq!(surveyed_coast(inland, 600.0, TODAY_CE), None);
    }
}

#[cfg(test)]
mod harbour_tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    #[test]
    fn mapped_skyline_sites_are_on_land_beside_open_water() {
        // Overture part centres that the one-arcminute shoreline put offshore.
        // Pair each with a point in the adjacent water to catch overfilling.
        for (place, (lat, lon), (sea_lat, sea_lon)) in [
            ("Doha West Bay", (25.31386, 51.52128), (25.312, 51.531)),
            ("Auckland", (-36.84847, 174.76218), (-36.834, 174.763)),
            ("Miami", (25.76311, -80.1904), (25.762, -80.173)),
            ("Manama", (26.23747, 50.5728), (26.26, 50.5728)),
            ("Bahrain Bay", (26.24524, 50.57519), (26.247, 50.584)),
            ("Hangzhou", (30.24418, 120.20556), (30.2449, 120.2207)),
            ("Colombo", (6.91593, 79.84771), (6.91593, 79.82)),
            ("Miyajima", (34.2940, 132.3220), (34.2973, 132.3181)),
            ("Kotor", (42.42417, 18.77154), (42.4275, 18.7670)),
            ("Le Havre", (49.4910, 0.1012), (49.4910, 0.0750)),
            ("Baltimore", (39.2870, -76.6120), (39.2835, -76.6105)),
            ("Fells Point", (39.2830, -76.5925), (39.2795, -76.5930)),
            ("Fort McHenry", (39.2632, -76.5799), (39.2600, -76.5760)),
            ("Middle Branch", (39.2700, -76.6130), (39.2560, -76.6200)),
        ] {
            assert!(land_at(lat, lon), "water at {place} tower");
            assert!(!land_at(sea_lat, sea_lon), "land offshore at {place}");
        }
    }

    #[test]
    fn saadiyat_guggenheim_headland_joins_the_island_after_reclamation() {
        let lon = 54.39896;
        assert!(land_metres(24.54018, lon, CalendarYear(1991)) < 0.0);
        assert!(land_metres(24.5375, lon, CalendarYear(1991)) > 0.0);
        // Walk south from the museum onto Saadiyat.
        for i in 0..=14 {
            let lat = 24.54018 - f64::from(i) * 0.0002;
            assert!(land_at(lat, lon), "water at {lat}, {lon}");
        }
        // Channel to the west, open Gulf and the inlet to the east.
        for (lat, lon) in [(24.54018, 54.395), (24.544, lon), (24.54018, 54.404)] {
            assert!(!land_at(lat, lon), "land at {lat}, {lon}");
        }
    }

    /// Lower Manhattan's waterfront by date ([`super::super::made_land`]): the East River shore on
    /// Pearl Street until 1730, Water Street until 1780, Front Street until 1800; the Hudson
    /// shore on Greenwich Street until the 19th century's fill out to West Street, and Battery
    /// Park City river until 1976.
    #[test]
    fn lower_manhattan_stands_on_its_old_shore_before_the_fill() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        // Along 74.006° W: Pearl Street at 40.7071° N, Water 40.7062, Front 40.7054, South
        // 40.7043 (today's shore).
        let (pearl_to_water, front_to_south, inland) = (40.7066, 40.7049, 40.7080);
        let lon = -74.006;
        for year in [CalendarYear(1526), CalendarYear(1700)] {
            assert!(water(pearl_to_water, lon, year), "{year}");
            assert!(!water(inland, lon, year), "{year}");
        }
        assert!(!water(pearl_to_water, lon, CalendarYear(1776)));
        assert!(water(front_to_south, lon, CalendarYear(1776)));
        for year in [CalendarYear(1929), TODAY_CE] {
            assert!(!water(front_to_south, lon, year), "{year}");
            assert!(!water(pearl_to_water, lon, year), "{year}");
        }
        // Along 40.7095° N: Greenwich Street at 74.0130° W, West Street 74.0154; Battery Park
        // City out to today's shore.
        let (greenwich_to_west, battery_park_city) = (-74.0142, -74.0165);
        assert!(water(40.7095, greenwich_to_west, CalendarYear(1776)));
        assert!(!water(40.7095, greenwich_to_west, CalendarYear(1929)));
        assert!(water(40.7095, battery_park_city, CalendarYear(1929)));
        for year in [CalendarYear(1991), TODAY_CE] {
            assert!(!water(40.7095, battery_park_city, year), "{year}");
        }
        // The far bank never floods: Brooklyn Heights in 1526.
        assert!(!water(40.6990, -73.9950, CalendarYear(1526)));
    }

    #[test]
    fn the_delta_barriers_stand_on_their_tidal_channels() {
        let water = |lat, lon| surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), TODAY_CE);
        assert!(water(51.91658, 4.57917), "Hollandse IJssel lifting gates");
        assert!(water(51.95481, 4.16310), "Maeslant gates");
        assert!(water(51.86611, 4.30944), "Hartel gates");
        assert!(
            water(51.5413, 3.8600),
            "Veerse Meer beside the Zandkreekdam"
        );
        assert!(water(51.55114, 3.82853), "the interior of Veerse Meer");
        assert!(water(51.5413, 3.8715), "the Zandkreekdam's tidal east side");
        assert!(water(51.64815, 4.16139), "Slaak at the Philipsdam");
        assert!(
            water(51.47736, 4.22429),
            "the eastern side of the Oesterdam"
        );
        assert!(water(51.8260, 4.0760), "Haringvliet inside the sluice dam");
        assert!(water(51.71296, 4.02133), "Grevelingenmeer");

        assert!(
            !water(51.9184, 4.5765),
            "the quay on the IJssel's west bank"
        );
    }

    #[test]
    fn the_rotterdam_shipping_cuts_open_before_their_barriers() {
        for (lat, lon, year) in [
            (51.968, 4.1368, CalendarYear(1872)),
            (51.9557, 4.1465, CalendarYear(1964)),
            (51.8661, 4.3094, CalendarYear(1968)),
        ] {
            let at = geo_to_render(latlon_to_geo(lat, lon));
            assert!(!surveyed_water(at, year - 1), "{lat}, {lon} before {year}");
            assert!(surveyed_water(at, year), "{lat}, {lon} in {year}");
        }
    }

    /// The Zuiderzee polders are sea until they fell dry ([`super::super::made_land`]): the
    /// Wieringermeer in 1930, the Noordoostpolder in 1942, East Flevoland in 1957 and South
    /// Flevoland in 1968; Urk and Schokland, islands until then, and the old shore stay land.
    #[test]
    fn the_zuiderzee_polders_are_sea_until_they_fell_dry() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        let polders = [
            ("Wieringerwerf", 52.85, 5.03, CalendarYear(1930)),
            ("Emmeloord", 52.71, 5.75, CalendarYear(1942)),
            ("Dronten", 52.525, 5.72, CalendarYear(1957)),
            ("Lelystad", 52.51, 5.47, CalendarYear(1957)),
            ("Almere", 52.37, 5.22, CalendarYear(1968)),
        ];
        for (town, lat, lon, dry) in polders {
            for year in [CalendarYear(1526), CalendarYear(1929), dry - 1] {
                assert!(water(lat, lon, year), "{town} in {year}");
            }
            for year in [dry, CalendarYear(1991), TODAY_CE] {
                assert!(!water(lat, lon, year), "{town} in {year}");
            }
        }
        let old_land = [
            ("Urk", 52.664, 5.605),
            ("Schokland's Middelbuurt", 52.6385, 5.7750),
            ("Schokland's old Emmeloord", 52.6557, 5.7790),
            ("Lemmer", 52.845, 5.71),
            ("Kampen", 52.555, 5.91),
            ("Medemblik", 52.77, 5.10),
            ("Den Oever", 52.935, 5.03),
            ("Harderwijk", 52.35, 5.62),
        ];
        for (town, lat, lon) in old_land {
            assert!(!water(lat, lon, CalendarYear(1929)), "{town}");
        }
        // The Zuiderzee either side of Schokland, a hole in the Noordoostpolder.
        for (lat, lon) in [(52.6385, 5.7640), (52.6385, 5.7880)] {
            assert!(
                water(lat, lon, CalendarYear(1929)),
                "beside Schokland at {lat}, {lon}"
            );
        }
        // The IJsselmeer and the Markermeer are water at every stop (OpenStreetMap's lakes in
        // the `ijsselmeer` harbour box); their dikes and islands are sea before they were built.
        for (lake, lat, lon) in [
            ("the IJsselmeer", 52.80, 5.30),
            ("the Markermeer", 52.55, 5.25),
        ] {
            for year in [
                CalendarYear(1526),
                CalendarYear(1929),
                CalendarYear(1991),
                TODAY_CE,
            ] {
                assert!(water(lat, lon, year), "{lake} in {year}");
            }
        }
        for (work, lat, lon, built) in [
            ("the Afsluitdijk", 53.0039, 5.1744, CalendarYear(1932)),
            ("the Houtribdijk", 52.6200, 5.4289, CalendarYear(1975)),
            ("the Marker Wadden", 52.5783, 5.3944, CalendarYear(2018)),
        ] {
            assert!(water(lat, lon, built - 1), "{work} before {built}");
            assert!(!water(lat, lon, TODAY_CE), "{work} today");
        }
    }

    /// Cities that filled their harbours draw today's shore from OpenStreetMap: the coast mask
    /// filled in Victoria Harbour, the Charles River basin and Mumbai's Back Bay, and drowned
    /// Chek Lap Kok, Logan Airport and Haneda's fill under the sea.
    #[test]
    fn reclaiming_cities_draw_todays_shore() {
        let water =
            |lat: f64, lon: f64| surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), TODAY_CE);
        for (place, lat, lon) in [
            ("Victoria Harbour", 22.290, 114.170),
            ("the Charles River basin", 42.356, -71.090),
            ("Boston Harbor", 42.345, -71.020),
            ("Mumbai's Back Bay", 18.940, 72.815),
            ("Mumbai harbour", 18.950, 72.880),
            ("the Gulf off the Palm Jumeirah", 25.120, 55.100),
            ("Tokyo Bay", 35.550, 139.900),
        ] {
            assert!(water(lat, lon), "{place}");
        }
        for (place, lat, lon) in [
            ("Kowloon", 22.310, 114.170),
            ("Central, Hong Kong", 22.282, 114.158),
            ("Chek Lap Kok", 22.310, 113.920),
            ("Back Bay, Boston", 42.350, -71.080),
            ("Logan Airport", 42.365, -71.010),
            ("Nariman Point", 18.926, 72.822),
            ("the Palm Jumeirah's trunk", 25.110, 55.140),
            ("Odaiba", 35.625, 139.775),
            ("Haneda", 35.550, 139.780),
        ] {
            assert!(!water(lat, lon), "{place}");
        }
    }

    #[test]
    fn carthage_stays_on_the_peninsula_above_the_gulf_of_tunis() {
        for year in [CalendarYear(-230), CalendarYear(250), TODAY_CE] {
            for (site, lat, lon) in [
                ("Byrsa", 36.853056, 10.323056),
                ("Punic workshops", 36.85225, 10.3242),
                ("Antonine Baths", 36.85432, 10.3351),
                ("Sidi Bou Said", 36.871, 10.348),
            ] {
                assert!(land_metres(lat, lon, year) > 0.0, "{site} in {year}");
            }
            assert!(land_metres(36.854, 10.35, year) < 0.0, "gulf in {year}");
        }
    }

    #[test]
    fn surveyed_pier_waterfronts_have_an_open_approach_and_a_dry_bank() {
        for (place, approach, bank) in [
            ("Yokohama", (35.455, 139.65), (35.446, 139.64)),
            ("Cape Town", (-33.90, 18.43), (-33.92, 18.42)),
            ("Rio", (-22.90, -43.17), (-22.903, -43.18)),
            ("Los Angeles", (33.710, -118.245), (33.755, -118.285)),
            ("Vancouver", (49.295, -123.117), (49.28, -123.12)),
            ("Durban", (-29.877, 31.02), (-29.855, 31.02)),
            ("Honolulu", (21.278, -157.85), (21.29, -157.83)),
            ("Barcelona", (41.37, 2.205), (41.385, 2.17)),
        ] {
            for ((lat, lon), wet) in [(approach, true), (bank, false)] {
                let (_, weight) = harbours::shore_m(lat, lon).expect(place);
                assert_eq!(weight, 1., "{place}");
                let point = geo_to_render(latlon_to_geo(lat, lon));
                assert_eq!(surveyed_water(point, TODAY_CE), wet, "{place} {lat},{lon}");
            }
        }
    }

    /// Dubai's islands are sea before they were built ([`super::super::made_land`]): the Palm
    /// Jumeirah (2006), the Palm Jebel Ali and The World (2008), the Deira Islands (2015),
    /// Bluewaters Island (2018).
    #[test]
    fn dubais_islands_are_sea_before_they_were_built() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (island, lat, lon, built) in [
            (
                "the Palm Jumeirah's trunk",
                25.110,
                55.140,
                CalendarYear(2006),
            ),
            (
                "a Palm Jumeirah frond",
                25.1256,
                55.1239,
                CalendarYear(2006),
            ),
            ("the Palm Jebel Ali", 24.9922, 54.9978, CalendarYear(2008)),
            (
                "an island of The World",
                25.2111,
                55.1350,
                CalendarYear(2008),
            ),
            ("Bluewaters Island", 25.0806, 55.1222, CalendarYear(2018)),
            ("a Deira Island", 25.3300, 55.3150, CalendarYear(2015)),
        ] {
            for year in [CalendarYear(1929), CalendarYear(1991), built - 1] {
                assert!(water(lat, lon, year), "{island} in {year}");
            }
            assert!(!water(lat, lon, TODAY_CE), "{island} today");
        }
        // The beach behind them stays land: Jumeirah at Umm Suqeim, Jebel Ali.
        assert!(!water(25.150, 55.205, CalendarYear(1929)));
        assert!(!water(24.975, 55.060, CalendarYear(1929)));
        // Deira behind the Deira Islands, across the channel.
        assert!(!water(25.2800, 55.3200, CalendarYear(1929)));
    }

    /// Dubai Creek's dug reaches are ground before they were dug ([`super::super::made_land`]'s
    /// dug pieces): the Business Bay reach (2007) and the Water Canal on to the sea (2016).
    #[test]
    fn dubais_dug_creek_is_ground_before_it_was_dug() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (reach, lat, lon, dug) in [
            ("the Water Canal", 25.1930, 55.2413, CalendarYear(2016)),
            ("Business Bay", 25.1835, 55.2751, CalendarYear(2007)),
        ] {
            assert!(water(lat, lon, TODAY_CE), "{reach} today");
            for year in [CalendarYear(1929), CalendarYear(1991), dug - 1] {
                assert!(!water(lat, lon, year), "{reach} in {year}");
            }
        }
        // Business Bay was water before the Water Canal was dug on from it; the creek at
        // Ras Al Khor was always water.
        assert!(water(25.1835, 55.2751, CalendarYear(2010)));
        assert!(water(25.2050, 55.3400, CalendarYear(1929)));
    }

    /// The land under Abu Qir Bay goes down in steps ([`super::super::made_land`]): the outer plain
    /// by 500, Canopus after the flood of 741 to 742, Thonis-Heracleion by 786. The lagoon before
    /// Thonis was always water, and what is shore today always land.
    #[test]
    fn canopus_and_thonis_stand_on_ground_until_they_sink() {
        let dir = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let water = |at, year| surveyed_water(at, CalendarYear(year));
        let canopus = dir(31.3147, 30.0892);
        // Thonis's own islands are its model's: this is the ground by its lagoon.
        let thonis = dir(31.3280, 30.1240);
        let plain = dir(31.3560, 30.1000);
        for (at, sank) in [(plain, 500), (canopus, 742), (thonis, 786)] {
            assert!(!water(at, -419) && !water(at, sank - 1), "before {sank}");
            assert!(water(at, sank) && water(at, 2026), "from {sank}");
            assert!(lost_land_m(at, 13.0, CalendarYear(-419)) < 2.5);
            assert_eq!(lost_land_m(at, 13.0, CalendarYear(sank)), 13.0);
        }
        assert!(water(dir(31.3129, 30.1278), -419));
        assert!(!water(dir(31.3000, 30.0600), -419) && !water(dir(31.3000, 30.0600), 2026));
    }

    /// Boston's filled land is water before it was filled ([`super::super::made_land`]): the
    /// South End (1870) either side of the Neck, the Back Bay (1882), the South Bay (1900), the
    /// South Boston Flats (1915) and Logan Airport (1970); the Shawmut peninsula and the Neck
    /// itself stay land.
    #[test]
    fn bostons_filled_land_is_water_before_it_was_filled() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, filled) in [
            ("Copley Square", 42.3499, -71.0773, 1882.0),
            (
                "the South End off Tremont Street",
                42.3420,
                -71.0760,
                1870.0,
            ),
            ("the South Bay", 42.3360, -71.0620, 1900.0),
            ("the Seaport", 42.3480, -71.0400, 1915.0),
            ("Logan Airport", 42.3650, -71.0100, 1970.0),
        ] {
            assert!(water(lat, lon, CalendarYear(1776)), "{place} in 1776");
            assert!(
                water(lat, lon, CalendarYear(filled as i32 - 1)),
                "{place} before {filled}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Beacon Hill", 42.3588, -71.0675),
            ("Boston Common", 42.3550, -71.0660),
            ("the Neck at Blackstone Square", 42.3395, -71.0738),
            ("the Neck at Union Park Street", 42.3419, -71.0683),
            ("the Neck at Dover Street", 42.3449, -71.0654),
            ("Dorchester Heights", 42.3330, -71.0450),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    /// Hong Kong's newer fill is sea before it was made ([`super::super::made_land`]): Kai
    /// Tak's runway (1958), the West Kowloon Reclamation (1995) and the Chek Lap Kok airport
    /// platform (1998); Tsim Sha Tsui and Kowloon City stay land.
    #[test]
    fn hong_kongs_newer_fill_is_sea_before_it_was_made() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Kai Tak's runway", 22.3110, 114.2070, 1958.0),
            ("West Kowloon", 22.3050, 114.1600, 1995.0),
            ("Chek Lap Kok", 22.3100, 113.9200, 1998.0),
        ] {
            assert!(water(lat, lon, CalendarYear(1929)), "{place} in 1929");
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Tsim Sha Tsui", 22.2975, 114.1720),
            ("Kowloon City", 22.3290, 114.1900),
        ] {
            assert!(!water(lat, lon, CalendarYear(1929)), "{place} in 1929");
        }
    }

    #[test]
    fn hong_kongs_old_harbour_fronts_are_sea_before_their_fill() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Des Voeux Road Central", 22.2830, 114.1560, 1900.0),
            ("Ferry Street, Yau Ma Tei", 22.3060, 114.1675, 1905.0),
            ("Lockhart Road, Wan Chai", 22.2795, 114.1750, 1930.0),
            ("Victoria Park", 22.2825, 114.1890, 1955.0),
            ("City Hall", 22.2826, 114.1614, 1965.0),
            ("Kowloon Bay", 22.3195, 114.2083, 1965.0),
            (
                "the Science Museum, Tsim Sha Tsui East",
                22.3010,
                114.1775,
                1975.0,
            ),
            ("Tamar", 22.2830, 114.1655, 1997.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("St John's Cathedral", 22.2789, 114.1592),
            ("Hong Kong Park", 22.2775, 114.1615),
            ("Nathan Road at Jordan", 22.3045, 114.1717),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    #[test]
    fn new_yorks_later_fill_is_water_before_it_was_made() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("the West Side Yard", 40.7520, -74.0055, 1870.0),
            ("the Javits Center", 40.7577, -74.0026, 1870.0),
            ("West Street in the Village", 40.7330, -74.0100, 1835.0),
            ("Avenue D at 10th Street", 40.7260, -73.9755, 1840.0),
            ("the United Nations", 40.7489, -73.9680, 1870.0),
            ("Governors Island's south half", 40.6870, -74.0220, 1910.0),
            ("LaGuardia's terminals", 40.7740, -73.8720, 1939.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        // Too small for the terrain: `landmarks::narrow_land` draws it.
        for year in [CalendarYear(1857), CalendarYear(1950), TODAY_CE] {
            assert!(water(40.69944, -74.03972, year), "Ellis Island's station");
            assert!(water(40.6980, -74.0420, year), "Ellis Island's south side");
        }
        for (place, lat, lon) in [
            ("Fort Jay", 40.6905, -74.0155),
            ("Union Square", 40.7359, -73.9906),
            ("Stuyvesant Town", 40.7316, -73.9780),
            ("Tudor City", 40.7490, -73.9715),
        ] {
            assert!(!water(lat, lon, CalendarYear(1526)), "{place} in 1526");
        }
    }

    /// Staten Island's west shore runs along the Arthur Kill, not up to a kilometre inland of it,
    /// where the coast mask had it (Tony's bug shot, 2026-12-27).
    #[test]
    fn staten_islands_west_shore_follows_the_arthur_kill() {
        let water =
            |lat: f64, lon: f64| surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), TODAY_CE);
        for (place, lat, lon) in [
            ("the Arthur Kill off Gulfport", 40.6215, -74.2045),
            ("the Arthur Kill at Carteret", 40.5790, -74.2089),
            ("Newark Bay", 40.6700, -74.1400),
            ("Raritan Bay", 40.4900, -74.2000),
        ] {
            assert!(water(lat, lon), "{place}");
        }
        for (place, lat, lon) in [
            ("the Gulfport reach of the west shore", 40.6130, -74.1940),
            ("the warehouse on Gulf Avenue", 40.6146, -74.1902),
            ("Tottenville", 40.5080, -74.2350),
            ("Linden", 40.6250, -74.2400),
        ] {
            assert!(!water(lat, lon), "{place}");
        }
    }

    /// Hedeby stood on the Haddebyer Noor, an arm of the Schlei, which runs 40 km in from the Baltic.
    #[test]
    fn the_schlei_reaches_hedeby() {
        let water =
            |lat: f64, lon: f64| surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), TODAY_CE);
        for (place, lat, lon) in [
            ("the Haddebyer Noor", 54.4915, 9.5735),
            ("the Schlei off Schleswig", 54.5050, 9.5800),
            ("the Schlei's mouth", 54.7000, 10.0200),
        ] {
            assert!(water(lat, lon), "{place}");
        }
        assert!(!water(54.491244, 9.567032), "Hedeby");
    }

    /// The St. Lawrence round Montreal and Laval lies between its own banks, without the canals
    /// dug beside it, and Ile Notre-Dame is river before Expo 67 (2026-12-30: none of it was
    /// drawn).
    #[test]
    fn the_st_lawrence_runs_round_montreal_to_quebec() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon) in [
            ("Lac Saint-Louis", 45.4000, -73.8000),
            ("the Lachine Rapids", 45.4250, -73.5900),
            ("the La Prairie Basin", 45.4500, -73.5200),
            ("the river off the Old Port", 45.5100, -73.5420),
            ("Lac des Deux Montagnes", 45.4600, -73.9900),
            ("the Riviere des Prairies", 45.5667, -73.6700),
            ("the river at Sorel", 46.0600, -73.1000),
            ("Lac Saint-Pierre", 46.2000, -72.8300),
            ("the river at Trois-Rivieres", 46.3340, -72.5400),
            ("the river at Quebec", 46.8100, -71.1950),
        ] {
            assert!(water(lat, lon, TODAY_CE), "{place}");
        }
        for (place, lat, lon) in [
            ("Place Ville Marie", 45.5015, -73.5695),
            ("Mount Royal", 45.5048, -73.5874),
            ("Laval", 45.5800, -73.7400),
            ("Ile Sainte-Helene", 45.5170, -73.5345),
            ("the Beauharnois Canal", 45.2650, -73.9900),
            ("Quebec's upper town", 46.8120, -71.2110),
        ] {
            assert!(!water(lat, lon, TODAY_CE), "{place}");
        }
        let notre_dame = |year| water(45.5060, -73.5250, CalendarYear(year));
        assert!(notre_dame(1950) && !notre_dame(1974));
        // The harbour's quays and the pier that shelters them were built in the river.
        for (lat, lon) in [(45.5052, -73.5500), (45.5030, -73.5440)] {
            let pier = |year| water(lat, lon, CalendarYear(year));
            assert!(pier(1776) && pier(1857) && !pier(1929), "{lat} {lon}");
        }
    }

    /// The Hudson runs unbroken from Yonkers to West Point, and its water floods the
    /// ground the elevation grid averages with the gorge's hills; other boxes keep the usual
    /// limit (sandy necks across the river past Peekskill and at Hastings, 2026-12-27). The
    /// pass still ends the river at its node by Peekskill, which lies on land.
    #[test]
    fn the_hudson_floods_its_gorge_through_the_highlands() {
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        for (place, lat, lon) in [
            ("off Yonkers", 40.9400, -73.9070),
            ("off Hastings", 40.9950, -73.8900),
            ("the Tappan Zee", 41.0700, -73.8850),
            ("Haverstraw Bay", 41.2150, -73.9300),
            ("Peekskill Bay", 41.2830, -73.9450),
            ("off Anthony's Nose", 41.3140, -73.9800),
            ("the Bear Mountain Bridge", 41.3203, -73.9832),
            ("off Garrison", 41.3800, -73.9520),
        ] {
            assert!(surveyed_water(at(lat, lon), TODAY_CE), "{place}");
            assert_eq!(channel_ground_m(at(lat, lon)), 160.0, "{place}");
        }
        assert!(
            !surveyed_water(at(41.3225, -73.9700), TODAY_CE),
            "Anthony's Nose"
        );
        let node = at(41.30835, -73.94535);
        assert!(!surveyed_water(node, TODAY_CE) && surveyed_node_water(node, TODAY_CE));
        let manhattan = at(40.7500, -74.0150);
        assert_eq!(channel_ground_m(manhattan), HARBOUR_CHANNEL_GROUND_M);
    }

    #[test]
    fn a_harbour_boxs_edge_floods_the_ground_its_city_box_does() {
        // Mergellina's marina at Naples, then the middle of the same harbour box.
        let limit = |lat, lon| channel_ground_m(geo_to_render(latlon_to_geo(lat, lon)));
        assert!(limit(40.8275, 14.2225) > 200.0);
        assert_eq!(limit(40.83, 14.25), HARBOUR_CHANNEL_GROUND_M);
    }

    #[test]
    fn venices_new_islands_are_lagoon_before_they_were_built() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Venezia Marittima", 45.4340, 12.3110, 1880.0),
            ("Sant'Elena", 45.4290, 12.3600, 1900.0),
            ("Tronchetto", 45.4420, 12.3070, 1961.0),
            ("Sacca Fisola", 45.4265, 12.3130, 1965.0),
            ("Sacca Sessola", 45.4060, 12.3210, 1870.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Piazza San Marco", 45.4341, 12.3384),
            ("the Molino Stucky", 45.4275, 12.3200),
            ("Sant'Elena's church", 45.4276, 12.3640),
        ] {
            assert!(!water(lat, lon, CalendarYear(1526)), "{place} in 1526");
        }
    }

    #[test]
    fn san_franciscos_fill_is_bay_before_it_was_made() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("the Ferry Building", 37.7940, -122.3950, 1860.0),
            ("Mission Bay", 37.7665, -122.3920, 1900.0),
            ("the Marina", 37.8040, -122.4380, 1915.0),
            ("Treasure Island", 37.8250, -122.3700, 1937.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Telegraph Hill", 37.8024, -122.4058),
            ("Fort Mason", 37.8050, -122.4250),
            ("Yerba Buena Island", 37.8100, -122.3650),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    #[test]
    fn seattles_fill_is_bay_before_it_was_made() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Harbor Island", 47.5800, -122.3530, 1909.0),
            ("SoDo", 47.5850, -122.3350, 1915.0),
            ("the waterfront", 47.6083, -122.3436, 1934.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Beacon Hill", 47.5800, -122.3150),
            ("First Hill", 47.6080, -122.3250),
            ("West Seattle", 47.5800, -122.3700),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    #[test]
    fn mont_saint_michels_polders_are_bay_before_they_were_diked() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("the west polders", 48.6150, -1.5700, 1880.0),
            ("the east polders", 48.6100, -1.4850, 1900.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Roz-sur-Couesnon", 48.5960, -1.5920),
            ("Pontorson", 48.5530, -1.5080),
            ("Huisnes-sur-Mer", 48.6100, -1.4430),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    #[test]
    fn sydneys_fill_is_harbour_before_it_was_made() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Circular Quay", -33.8622, 151.2105, 1845.0),
            ("the head of Darling Harbour", -33.8765, 151.2015, 1880.0),
            ("the Captain Cook Graving Dock", -33.8645, 151.2270, 1945.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("The Rocks", -33.8590, 151.2070),
            ("Garden Island", -33.8595, 151.2292),
            ("Potts Point", -33.8690, 151.2260),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    #[test]
    fn yenikapi_is_sea_before_it_was_filled() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        assert!(
            water(40.9995, 28.9450, CalendarYear(2014)),
            "Yenikapı before 2015"
        );
        assert!(!water(40.9995, 28.9450, TODAY_CE), "Yenikapı today");
        for (place, lat, lon) in [
            ("Aksaray", 41.0070, 28.9500),
            ("Sultanahmet", 41.0055, 28.9768),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
        assert!(
            water(41.000, 29.0175, CalendarYear(1902)),
            "Haydarpaşa port before 1903"
        );
        assert!(!water(41.000, 29.0175, TODAY_CE), "Haydarpaşa port today");
        assert!(
            water(40.9295, 29.1170, CalendarYear(2013)),
            "Maltepe park before 2014"
        );
        assert!(!water(40.9295, 29.1170, TODAY_CE), "Maltepe park today");
        assert!(
            !water(40.9310, 29.1220, CalendarYear(1776)),
            "Maltepe inland in 1776"
        );
        assert!(
            !water(40.9310, 29.1220, CalendarYear(2013)),
            "Maltepe inland in 2013"
        );
    }

    /// The Collect Pond and Jersey City's coves are water before they were filled
    /// ([`super::super::made_land`]): the pond until 1811, Harsimus Cove until 1880, and
    /// Communipaw Cove with the Central Railroad's terminal until 1900; Werpoes, Paulus Hook,
    /// Harsimus and City Hall Park stay land.
    #[test]
    fn the_collect_pond_and_jersey_citys_coves_are_water_before_they_were_filled() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("the Collect Pond", 40.7168, -74.0012, 1811.0),
            ("Harsimus Cove", 40.7290, -74.0340, 1880.0),
            ("Liberty State Park", 40.7000, -74.0520, 1900.0),
            ("the Central Railroad's terminal", 40.7075, -74.0370, 1900.0),
        ] {
            assert!(water(lat, lon, CalendarYear(1526)), "{place} in 1526");
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Werpoes, east of the Collect", 40.7150, -73.9990),
            ("Aressick on Paulus Hook", 40.7148, -74.0335),
            ("Harsimus", 40.7240, -74.0410),
            ("City Hall Park", 40.7127, -74.0059),
        ] {
            assert!(!water(lat, lon, CalendarYear(1526)), "{place} in 1526");
        }
    }

    #[test]
    fn east_river_park_and_brooklyns_basins_are_water_before_they_were_filled() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("East River Park", 40.7200, -73.9742, 1939.0),
            (
                "the Brooklyn Navy Yard over Wallabout Bay",
                40.7010,
                -73.9680,
                1900.0,
            ),
            ("the Atlantic Basin's piers", 40.6803, -74.0120, 1850.0),
            ("the Erie Basin's shore", 40.6720, -74.0130, 1870.0),
        ] {
            assert!(water(lat, lon, CalendarYear(1776)), "{place} in 1776");
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        // The Lower East Side behind the FDR Drive was land by 1929, and Flushing Avenue was the
        // bay's shore.
        assert!(!water(40.7160, -73.9790, CalendarYear(1929)));
        assert!(!water(40.6965, -73.9700, CalendarYear(1776)));
    }

    /// Rikers Island was about 90 acres until landfill grew it to about 415 by 1943: the
    /// island of 1891 stands at every stop, the fill round it is the East River's before 1935.
    #[test]
    fn rikers_island_is_its_old_self_before_the_landfill() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon) in [
            ("the old island's north end", 40.7965, -73.8865),
            ("the old island's south end", 40.7890, -73.8865),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("the fill's east end", 40.7900, -73.8750),
            ("the fill east of the old island", 40.7930, -73.8810),
        ] {
            assert!(water(lat, lon, CalendarYear(1929)), "{place} in 1929");
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
    }

    #[test]
    fn marina_bay_has_water_up_to_the_sands_waterfront() {
        let (bay, _) = harbours::shore_m(1.2842, 103.8565).unwrap();
        let (hotel, _) = harbours::shore_m(1.28373, 103.86067).unwrap();
        assert!(bay < -100. && hotel > 100., "{bay} {hotel}");
    }

    #[test]
    fn singapores_fill_is_sea_before_it_was_made() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            (
                "Raffles Quay, beyond Telok Ayer Street",
                1.2810,
                103.8500,
                1890.0,
            ),
            (
                "Marina Boulevard, beyond Shenton Way",
                1.2770,
                103.8520,
                1985.0,
            ),
            ("Marina South", 1.2800, 103.8650, 1985.0),
            (
                "Nicoll Highway, beyond Beach Road",
                1.2980,
                103.8620,
                1965.0,
            ),
            ("Marine Parade", 1.3010, 103.9050, 1975.0),
            ("East Coast Park off Bedok", 1.3120, 103.9450, 1975.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Fort Canning", 1.2950, 103.8460),
            ("the Raffles Hotel", 1.2949, 103.8545),
            ("Katong", 1.3080, 103.9000),
            ("Bedok", 1.3240, 103.9450),
        ] {
            assert!(!water(lat, lon, CalendarYear(1776)), "{place} in 1776");
        }
    }

    /// Boston's and Singapore's boxes reach past the shores whose dates they draw, so no shore
    /// there falls in a box's blend over the coast mask, whose rows (1.85 km apart) drew
    /// Dorchester Bay's and the East Coast's shores in steps.
    #[test]
    fn dorchester_and_the_east_coast_lie_wholly_inside_their_boxes() {
        for (place, lat, lon) in [
            ("Dorchester Bay", 42.3050, -71.0300),
            ("the Neponset's mouth", 42.2850, -71.0350),
            ("Marine Parade", 1.3000, 103.9100),
            ("Bedok's shore", 1.3100, 103.9450),
        ] {
            let (_, weight) = harbours::shore_m(lat, lon).expect(place);
            assert_eq!(weight, 1.0, "{place}");
        }
    }

    #[test]
    fn bombays_seven_islands_stand_apart_until_the_flats_were_filled() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Byculla", 18.9767, 72.8331, 1845.0),
            ("the Mahalaxmi racecourse", 18.9826, 72.8190, 1845.0),
            ("Lower Parel", 18.9950, 72.8300, 1845.0),
            ("Marine Drive", 18.9440, 72.8230, 1940.0),
            ("Nariman Point", 18.9255, 72.8215, 1975.0),
            ("Cuffe Parade", 18.9150, 72.8170, 1975.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        for (place, lat, lon) in [
            ("Malabar Hill", 18.952, 72.800),
            ("the Fort", 18.932, 72.836),
            ("Mazagaon", 18.970, 72.844),
            ("Parel", 19.005, 72.845),
            ("Worli", 19.010, 72.817),
            ("Mahim", 19.038, 72.842),
            ("Colaba", 18.903, 72.815),
        ] {
            assert!(!water(lat, lon, CalendarYear(1526)), "{place} in 1526");
        }
    }

    #[test]
    fn tokyo_bays_fill_is_sea_before_each_era_made_it() {
        let water = |lat: f64, lon: f64, year: CalendarYear| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), year)
        };
        for (place, lat, lon, made) in [
            ("Ginza", 35.6717, 139.7650, 1620.0),
            ("Tsukuda-jima", 35.6685, 139.7850, 1644.0),
            ("Tsukiji", 35.6655, 139.7725, 1658.0),
            ("Tsukishima", 35.6635, 139.7825, 1920.0),
            ("Ariake", 35.6340, 139.7900, 1970.0),
            ("Kasai Rinkai", 35.6440, 139.8600, 1970.0),
            ("Benten, Urayasu", 35.6420, 139.8950, 1970.0),
            ("the Central Breakwater", 35.5980, 139.8150, 1970.0),
            ("Goi's waterfront, Ichihara", 35.5386, 140.0819, 1970.0),
            ("Haneda's runway D", 35.5365, 139.8167, 2000.0),
        ] {
            assert!(
                water(lat, lon, CalendarYear(made as i32 - 1)),
                "{place} before {made}"
            );
            assert!(!water(lat, lon, TODAY_CE), "{place} today");
        }
        // Edo's Hibiya inlet reached the castle at the 1600 stop and was streets by 1655's.
        assert!(
            water(35.6717, 139.7650, CalendarYear(1600))
                && !water(35.6717, 139.7650, CalendarYear(1655)),
            "Ginza in 1600 and 1655"
        );
        for (place, lat, lon) in [
            ("the Imperial Palace", 35.6852, 139.7528),
            ("Nihonbashi Muromachi", 35.6866, 139.7735),
            ("Funabashi", 35.7017, 139.9850),
            ("Chiba", 35.6130, 140.1135),
        ] {
            assert!(!water(lat, lon, CalendarYear(1526)), "{place} in 1526");
        }
    }

    /// The shores the 1655 stop shows: Fort Amsterdam and the houses round it stand dry on
    /// Manhattan's tip, and the sea reaches Batavia's castle, whose ground today's shore has
    /// left behind.
    #[test]
    fn dutch_forts_of_1655_stand_on_their_shores() {
        let water = |lat: f64, lon: f64, year: i32| {
            surveyed_water(geo_to_render(latlon_to_geo(lat, lon)), CalendarYear(year))
        };
        for (place, lat, lon) in [
            ("Fort Amsterdam", 40.7040, -74.0137),
            ("its south-west bastion", 40.7036, -74.0147),
            ("the strand", 40.7029, -74.0135),
            ("the weigh house", 40.7027, -74.0130),
        ] {
            assert!(!water(lat, lon, 1655), "{place}");
        }
        assert!(water(40.7030, -74.0170, 1655), "the Hudson off the fort");
        assert!(water(40.7015, -74.0135, 1655), "the bay off the strand");
        assert!(!water(-6.1290, 106.8120, 1655), "Batavia's castle");
        for year in [1600, 1655] {
            assert!(water(-6.1240, 106.8120, year), "Batavia's roads in {year}");
        }
        assert!(!water(-6.1240, 106.8120, 1776), "the later shore");
    }

    /// Landmarks on harbours and straits the coast mask's rows are too far apart to see stand
    /// beside water: the Sydney Harbour Bridge and the Opera House, the Brooklyn Bridge, Tower
    /// Bridge, the Golden Horn and the Bosporus (landmarks, 2026-12-09).
    /// Venice's raised land stays at its quays' height, nobody else's; toward the box's edge the
    /// limit fades out.
    #[test]
    fn venices_raised_land_is_held_down_to_its_quays() {
        use crate::geo::latlon_to_geo;
        let rise = |lat, lon, h| harbours::low_land_m(geo_to_render(latlon_to_geo(lat, lon)), h);
        for (lat, lon) in [(45.4372, 12.3320), (45.4340, 12.3390), (45.4850, 12.4170)] {
            assert_eq!(rise(lat, lon, 13.0), 1.5, "{lat} {lon}");
            assert_eq!(rise(lat, lon, 1.0), 1.0, "{lat} {lon}");
        }
        let edge = rise(45.4400, 12.1580, 13.0);
        assert!(edge > 1.5 && edge < 13.0, "{edge}");
        for (lat, lon) in [(45.4400, 12.1400), (52.3730, 4.8930), (29.9500, -90.0700)] {
            assert_eq!(rise(lat, lon, 13.0), 13.0, "{lat} {lon}");
        }
    }

    #[test]
    fn narrow_harbours_hold_water_beside_their_landmarks() {
        let water = [
            ("west of Megaride, Naples", 40.8288, 14.24675),
            ("east of Megaride, Naples", 40.82777, 14.24955),
            ("the Neva off the Palace Embankment", 59.9463, 30.317),
            ("Port Jackson under the Harbour Bridge", -33.8510, 151.2105),
            ("Port Jackson off the Opera House", -33.8555, 151.2185),
            ("the lagoon north of Isale Eko", 6.473, 3.388),
            (
                "the East River under the Brooklyn Bridge",
                40.7055,
                -73.9975,
            ),
            ("the Thames under Tower Bridge", 51.5055, -0.0754),
            ("the Thames at Westminster Bridge", 51.5008, -0.1216),
            ("the Golden Horn at the Galata Bridge", 41.0203, 28.9730),
            ("the Bosporus at the Rumeli Fortress", 41.0845, 29.0620),
            ("the Giudecca Canal, Venice", 45.4290, 12.3260),
            ("the Golden Gate under its bridge", 37.8170, -122.4780),
            (
                "the Firth of Forth under the Forth Bridge",
                56.0030,
                -3.3880,
            ),
            ("the Huangpu off the Bund", 31.2390, 121.4890),
            ("the Hudson beside Manhattan", 40.7500, -74.0150),
        ];
        for (name, lat, lon) in water {
            assert!(
                !land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as land: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        let land = [
            (
                "Peter and Paul Cathedral on Hare Island",
                59.950207,
                30.316464,
            ),
            ("the Okhta trading village", 59.944, 30.407),
            ("Observatory Hill, Sydney", -33.8590, 151.2040),
            ("the Iga quarter, Lagos Island", 6.46512, 3.39038),
            ("Lower Manhattan", 40.7100, -74.0060),
            ("the Tower of London", 51.5081, -0.0759),
            ("Sultanahmet, Istanbul", 41.0055, 28.9770),
            ("Venice's San Marco", 45.4340, 12.3390),
            // Venice's canals are drawn as canals at their true width
            // (`landmarks::canals`), not in the shore: the region's texels fell on the
            // widened Grand Canal only here and there, a string of round pools (2026-12-09).
            ("the Grand Canal at the Rialto", 45.4381, 12.3359),
            ("the Grand Canal at Ca' Foscari", 45.4345, 12.3265),
        ];
        for (name, lat, lon) in land {
            assert!(
                land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as water: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
    }

    /// On the fine shore's nodes, 37 m apart ([`crate::region::fine_shore`]), the Thames through
    /// the City and the Harlem River read as one channel however the grid falls, joined along
    /// its sides.
    #[test]
    fn a_narrow_channel_stays_joined_on_any_grid() {
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::region::fine_shore::SHORE_CELLS;
        use crate::region::frame::RegionFrame;
        use std::collections::{HashSet, VecDeque};
        let step = 300_000.0 / 1024.0 / SHORE_CELLS as f64;
        for (name, from, to) in [
            ("Thames", (51.5008, -0.1216), (51.5055, -0.0754)),
            ("Harlem River", (40.8045, -73.9295), (40.8282, -73.9338)),
        ] {
            let frame = RegionFrame::at(to.0, to.1).basis();
            let node = |(lat, lon): (f64, f64)| {
                let dir = geo_to_render(latlon_to_geo(lat, lon));
                let (x, z) = frame.dir_to_local(dir).unwrap();
                ((x / step).round() as i32, (z / step).round() as i32)
            };
            let (start, goal) = (node(from), node(to));
            for k in 0..9 {
                let (ox, oz) = (f64::from(k % 3) / 3.0, f64::from(k / 3) / 3.0);
                let wet = |(i, j): (i32, i32)| {
                    let (x, z) = ((f64::from(i) + ox) * step, (f64::from(j) + oz) * step);
                    surveyed_water(frame.local_to_dir(x, z), TODAY_CE)
                };
                let mut seen = HashSet::from([start]);
                let mut queue = VecDeque::from([start]);
                while let Some((i, j)) = queue.pop_front() {
                    for t in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                        let near = t.0.abs_diff(start.0) < 150 && t.1.abs_diff(start.1) < 150;
                        if near && wet(t) && seen.insert(t) {
                            queue.push_back(t);
                        }
                    }
                }
                assert!(seen.contains(&goal), "the {name} breaks, grid {k}");
            }
        }
    }

    #[test]
    fn goa_mandovi_mouth_stays_four_connected_across_grid_phases() {
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::region::frame::RegionFrame;
        use std::collections::VecDeque;
        let texel = 300_000.0 / 1024.0;
        let frame = RegionFrame::at(15.500, 73.811).basis();
        let local = |lat: f64, lon: f64| {
            frame
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap()
        };
        let (west, east) = (local(15.500, 73.790).0, local(15.500, 73.840).0);
        let (north, south) = (local(15.520, 73.811).1, local(15.480, 73.811).1);
        let cols = ((east - west) / texel).ceil() as usize + 1;
        let rows = ((south - north) / texel).ceil() as usize + 1;
        for phase in 0..5 {
            let ox = f64::from(phase) / 5.0 * texel;
            let oz = f64::from(phase) / 5.0 * texel;
            let at = |i: i32, j: i32| {
                frame.local_to_dir(
                    west + ox + f64::from(i) * texel,
                    north + oz + f64::from(j) * texel,
                )
            };
            let mut wet = vec![vec![false; cols]; rows];
            for (j, row) in wet.iter_mut().enumerate() {
                for (i, cell) in row.iter_mut().enumerate() {
                    let d = at(i as i32, j as i32);
                    *cell = surveyed_water(d, TODAY_CE)
                        || harbour_bridge(d, TODAY_CE, |dx, dz| at(i as i32 + dx, j as i32 + dz));
                }
            }
            // Start from wet cells along the western sea boundary; verify a 4-connected path
            // reaches the eastern river bay boundary inside the Mandovi mouth.
            let mut seen = vec![vec![false; cols]; rows];
            let mut q = VecDeque::new();
            for j in 0..rows {
                if wet[j][0] {
                    seen[j][0] = true;
                    q.push_back((0usize, j));
                }
            }
            let mut reached_east = false;
            while let Some((x, y)) = q.pop_front() {
                if x + 1 == cols {
                    reached_east = true;
                    break;
                }
                for (dx, dy) in [(1i32, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && ny >= 0 && (nx as usize) < cols && (ny as usize) < rows {
                        let (ux, uy) = (nx as usize, ny as usize);
                        if wet[uy][ux] && !seen[uy][ux] {
                            seen[uy][ux] = true;
                            q.push_back((ux, uy));
                        }
                    }
                }
            }
            assert!(
                reached_east,
                "Goa Mandovi mouth lost 4-connected channel at phase={phase}"
            );
        }
    }

    /// Across every box's edge the land function changes smoothly: the blend leaves no step
    /// where the coast mask's shore meets OpenStreetMap's.
    #[test]
    fn harbour_boxes_meet_the_coast_mask_without_a_step() {
        let boxes = harbours::all()
            .iter()
            .chain(islands::all().iter().map(|(_, h)| h))
            .chain(cities::table().all().iter().map(|(_, h)| h));
        for (b, h) in boxes.enumerate() {
            let (w, s) = (h.west(), h.south());
            // Walk west to east across the box's west edge and south to north across its south
            // edge, every 20 m, along a few lines through the box.
            for k in 1..8 {
                let f = f64::from(k) / 8.0;
                let lat = s + f * 0.1;
                let lon = w + f * 0.1;
                let step = 20.0 / 111_320.0;
                let mut prev_x: Option<f64> = None;
                let mut prev_y: Option<f64> = None;
                for i in -200..200 {
                    let t = f64::from(i) * step;
                    let x = land_metres(lat, w + t / lat.to_radians().cos(), TODAY_CE);
                    let y = land_metres(s + t, lon, TODAY_CE);
                    for (p, v, what) in [(&mut prev_x, x, "west"), (&mut prev_y, y, "south")] {
                        if let Some(q) = *p {
                            assert!(
                                (v - q).abs() < 250.0,
                                "box {b} {what} edge steps {q} -> {v} at {t}"
                            );
                        }
                        *p = Some(v);
                    }
                }
            }
        }
    }

    /// The small islands the coast mask lost stand as land, and the channels between them stay
    /// water (Florida, 2026-12-11).
    #[test]
    fn small_islands_stand_where_the_coast_mask_lost_them() {
        let land = [
            ("Key West's Old Town", 24.5560, -81.8000),
            ("Key West's airport", 24.5536, -81.7570),
            ("Stock Island", 24.5680, -81.7380),
            ("Vaca Key, Marathon", 24.7136, -81.0900),
            ("Duck Key", 24.7740, -80.9130),
            ("Long Key", 24.8170, -80.8200),
            ("Upper Matecumbe Key", 24.9200, -80.6300),
            ("Key Largo", 25.0900, -80.4400),
            ("Chokoloskee Island", 25.8126, -81.3612),
            ("Kice Island", 25.9050, -81.6750),
            ("Loggerhead Key, Dry Tortugas", 24.6333, -82.9200),
        ];
        for (name, lat, lon) in land {
            assert!(
                land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as water: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        let water = [
            (
                "Moser Channel under the Seven Mile Bridge",
                24.6980,
                -81.1690,
            ),
            ("Channel Five", 24.8420, -80.7550),
            ("Key West's Northwest Channel", 24.5800, -81.8300),
            ("Hawk Channel off Marathon", 24.6900, -81.0600),
            ("Chokoloskee Bay", 25.8300, -81.3800),
            ("the Gulf off Pavilion Key", 25.6800, -81.4000),
        ];
        for (name, lat, lon) in water {
            assert!(
                !land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as land: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
    }

    /// Pieces of land (4-connected) on a region's grid of texels 293 m apart over a box.
    fn islands_on_grid(south: f64, west: f64, north: f64, east: f64) -> usize {
        let texel = 300_000.0 / 1024.0;
        let d_lat = texel / 111_200.0;
        let d_lon = d_lat / ((south + north) / 2.0).to_radians().cos();
        let (rows, cols) = (
            ((north - south) / d_lat) as usize,
            ((east - west) / d_lon) as usize,
        );
        let dry: Vec<bool> = (0..rows * cols)
            .map(|n| {
                let (i, j) = (n % cols, n / cols);
                land_at(south + j as f64 * d_lat, west + i as f64 * d_lon)
            })
            .collect();
        let mut seen = vec![false; dry.len()];
        let mut count = 0;
        for start in 0..dry.len() {
            if !dry[start] || seen[start] {
                continue;
            }
            count += 1;
            seen[start] = true;
            let mut stack = vec![start];
            while let Some(n) = stack.pop() {
                let (i, j) = (n % cols, n / cols);
                let mut next = Vec::with_capacity(4);
                if i > 0 {
                    next.push(n - 1);
                }
                if i + 1 < cols {
                    next.push(n + 1);
                }
                if j > 0 {
                    next.push(n - cols);
                }
                if j + 1 < rows {
                    next.push(n + cols);
                }
                for m in next {
                    if dry[m] && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
        }
        count
    }

    /// On a region's grid of texels 293 m apart, the Ten Thousand Islands are many islands,
    /// not the coast mask's five lumps, and the Keys more than its 25 pieces.
    #[test]
    fn island_boxes_draw_many_islands_on_a_regions_grid() {
        let ten_thousand = islands_on_grid(25.60, -81.75, 25.95, -81.25);
        assert!(
            ten_thousand >= 80,
            "{ten_thousand} pieces of land in the Ten Thousand Islands"
        );
        let keys = islands_on_grid(24.52, -81.85, 25.10, -80.40);
        assert!(keys >= 150, "{keys} pieces of land along the Keys");
    }

    /// Every archipelago's island box draws many times the coast mask's pieces of land on a
    /// region's grid: (the area, its sample box south, west, north, east, the coast mask's own
    /// count there, and at least how many the island shore draws, about 60% of its 2026-12-11
    /// count).
    #[test]
    fn archipelagos_draw_their_islands_on_a_regions_grid() {
        let areas: [(&str, [f64; 4], usize, usize); 35] = [
            (
                "Stockholm archipelago",
                [59.00, 18.30, 59.80, 19.30],
                41,
                430,
            ),
            (
                "Turku and Åland archipelago",
                [59.90, 20.80, 60.50, 22.40],
                70,
                840,
            ),
            ("Exuma Cays, Bahamas", [23.60, -76.90, 24.60, -76.00], 6, 83),
            (
                "Belize barrier reef cays",
                [16.80, -88.30, 17.90, -87.70],
                13,
                70,
            ),
            (
                "Maldives, North and South Malé atolls",
                [3.80, 73.20, 4.70, 73.80],
                2,
                43,
            ),
            (
                "Dalmatian islands (Kornati to Šibenik)",
                [43.50, 15.00, 44.10, 16.10],
                19,
                104,
            ),
            (
                "Cyclades islets, Greece",
                [36.60, 24.80, 37.50, 25.80],
                13,
                17,
            ),
            (
                "Hạ Long Bay and Bái Tử Long",
                [20.60, 106.90, 21.10, 107.70],
                32,
                208,
            ),
            (
                "Raja Ampat (Wayag to Misool)",
                [-0.50, 130.00, 0.30, 131.00],
                5,
                73,
            ),
            ("Palau's Rock Islands", [7.00, 134.20, 7.45, 134.60], 7, 57),
            (
                "El Nido and the Calamian Islands, Philippines",
                [11.00, 119.20, 12.30, 120.40],
                22,
                163,
            ),
            ("Phang Nga Bay, Thailand", [7.90, 98.30, 8.40, 98.80], 4, 7),
            (
                "Seto Inland Sea (Shiwaku and Geiyo islands)",
                [34.00, 132.80, 34.50, 133.90],
                23,
                21,
            ),
            (
                "Zhoushan archipelago",
                [29.60, 121.90, 30.60, 122.80],
                33,
                126,
            ),
            (
                "Lofoten and Vesterålen skerries",
                [67.80, 13.00, 68.60, 15.50],
                17,
                168,
            ),
            (
                "Helgeland coast skerries, Norway",
                [65.50, 11.80, 66.40, 12.90],
                22,
                306,
            ),
            ("Outer Hebrides", [57.00, -7.70, 58.00, -6.70], 9, 63),
            (
                "San Juan and Gulf Islands",
                [48.40, -123.40, 49.00, -122.70],
                24,
                72,
            ),
            (
                "Maine coast islands (Penobscot Bay to Mount Desert)",
                [43.90, -69.20, 44.50, -68.10],
                14,
                148,
            ),
            (
                "Chiloé inner archipelago, Chile",
                [-42.80, -73.80, -42.00, -72.80],
                10,
                34,
            ),
            (
                "Whitsunday Islands",
                [-20.50, 148.60, -19.90, 149.30],
                8,
                42,
            ),
            (
                "Torres Strait islands",
                [-10.80, 142.00, -9.90, 142.90],
                10,
                54,
            ),
            (
                "Bijagós Archipelago",
                [10.80, -16.40, 11.70, -15.40],
                16,
                49,
            ),
            (
                "Sundarbans delta islands",
                [21.50, 88.80, 22.20, 89.80],
                4,
                28,
            ),
            (
                "Los Roques, Venezuela",
                [11.70, -66.95, 12.00, -66.55],
                10,
                41,
            ),
            (
                "Guna Yala (San Blas) cays, Panama",
                [9.20, -79.20, 9.65, -78.40],
                1,
                22,
            ),
            (
                "Bocas del Toro, Panama",
                [9.10, -82.40, 9.50, -81.90],
                7,
                34,
            ),
            (
                "Thousand Islands (Kepulauan Seribu), Jakarta",
                [-5.95, 106.40, -5.40, 106.75],
                0,
                30,
            ),
            (
                "Yasawa and Mamanuca islands, Fiji",
                [-17.90, 176.90, -16.80, 177.60],
                5,
                34,
            ),
            (
                "Lamu archipelago, Kenya",
                [-2.40, 40.70, -1.90, 41.40],
                2,
                54,
            ),
            (
                "Pine Island Sound and Charlotte Harbor, Florida",
                [26.40, -82.35, 26.95, -81.95],
                9,
                78,
            ),
            (
                "Louisiana marsh islands (Barataria to Chandeleur)",
                [29.00, -90.20, 29.90, -88.80],
                20,
                240,
            ),
            (
                "Wadden islands (Dutch and German)",
                [53.00, 4.70, 53.80, 7.20],
                18,
                22,
            ),
            (
                "Broughton Archipelago, British Columbia",
                [50.50, -127.00, 51.00, -126.00],
                14,
                79,
            ),
            (
                "Kvarken archipelago, Finland",
                [63.00, 21.00, 63.60, 22.00],
                11,
                166,
            ),
        ];
        let short: Vec<String> = areas
            .iter()
            .filter_map(|&(name, [s, w, n, e], mask, least)| {
                let got = islands_on_grid(s, w, n, e);
                (got < least).then(|| format!("{name}: {got} (coast mask {mask}, want {least})"))
            })
            .collect();
        assert!(short.is_empty(), "too few islands: {short:?}");
    }

    /// The Indus delta draws OpenStreetMap's creeks and mangrove islands, not the coast mask's
    /// slots one arcminute tall (the owner's bug shots at the Indus mouth, 2026-12-15): the
    /// mangrove islands, mapped outside OSM's coastline as wetland, stand as land, the main
    /// channel is tidal water that ends the Indus drawn into it, and island boxes without a
    /// river mouth end no rivers.
    #[test]
    fn the_indus_delta_draws_its_creeks_and_ends_the_indus_in_its_channel() {
        let dir = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        for (name, lat, lon) in [
            ("Keti Bandar", 24.144, 67.451),
            ("Thatta", 24.747, 67.924),
            (
                "the Indus delta's mangrove islands west of the mouth",
                24.03,
                67.40,
            ),
        ] {
            assert!(
                land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as water: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        for (name, lat, lon) in [
            ("the Indus's mouth", 24.012, 67.458),
            ("the Indus's tidal channel", 24.075, 67.58),
            ("Sir Creek's mouth", 23.65, 68.2),
        ] {
            assert!(
                !land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as land: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        assert!(delta_water(dir(24.075, 67.58), TODAY_CE));
        // The coast mask filled the channel in: its sea reached the river only through slots
        // a row of the mask tall, with straight shores and square corners.
        assert!(land_units(24.075, 67.58) > 0.0);
        // Dry land, and other island boxes' water, end no rivers.
        assert!(!delta_water(dir(24.3, 67.7), TODAY_CE));
        assert!(!delta_water(dir(22.0, 89.0), TODAY_CE));
        assert_eq!(islands::river_mouth_m(25.0, -81.5), None);
    }

    /// Named islands across the boxes stand as land, and estuaries the coast mask draws inside
    /// OSM's coastline land (the Ems below Emden) stay water.
    #[test]
    fn named_islands_stand_and_estuaries_stay_water() {
        let land = [
            ("Vaxholm, Stockholm archipelago", 59.4025, 18.3510),
            ("Koror, Palau", 7.3400, 134.4750),
            ("Lamu town", -2.2700, 40.9020),
            ("Caye Caulker, Belize", 17.7450, -88.0250),
            ("Staniel Cay, Exumas", 24.1720, -76.4400),
            ("Bocas Town, Bocas del Toro", 9.3400, -82.2410),
            ("Thursday Island, Torres Strait", -10.5800, 142.2200),
            ("Hamilton Island, Whitsundays", -20.3500, 148.9560),
            ("Malé", 4.1755, 73.5093),
            ("Cát Bà town", 20.7270, 107.0480),
            ("Nuuk centre", 64.1751612, -51.7356927),
            ("Nuuk Kolonihavnen", 64.179, -51.744),
            // The coast mask drew Kilwa Kisiwani's north shore as sea: its Great Mosque stood in water.
            ("the Great Mosque of Kilwa", -8.95919, 39.498287),
            // OSM's outline of the Aegean covered every small island in it.
            ("the Terrace of the Lions, Delos", 37.402296, 25.266889),
            // The coast mask's shore ran 1 km inland here.
            ("Kerkuane, Cap Bon", 36.9465, 11.0987),
            // The coast mask's shore ran inland of it.
            ("the Shore Temple, Mahabalipuram", 12.6164, 80.1992),
            ("the Five Rathas, Mahabalipuram", 12.6088, 80.1896),
            ("Elephanta's great cave", 18.9631, 72.9315),
            // The coast mask left most of the headland under the sea.
            ("the Moon Bastion, Galle Fort", 6.0305, 80.2151),
            ("the lighthouse, Galle Fort", 6.0246, 80.2189),
            // The coast mask drew the headland of Chersonese as sea.
            ("the 1935 Basilica, Chersonese", 44.61356, 33.49335),
            ("St Vladimir's Cathedral, Chersonese", 44.612107, 33.493309),
            // The coast mask drew the quays of George Town as sea.
            ("Khoo Kongsi, George Town", 5.4144, 100.3374),
            // The coast mask had no Kulangsu, and drew Xiamen's west side as sea.
            ("the Bagua Mansion, Kulangsu", 24.45013, 118.06323),
            ("Xiamen's old waterfront", 24.4550, 118.0850),
        ];
        for (name, lat, lon) in land {
            assert!(
                land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as water: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        let water = [
            // The coast mask had the reefs south of Aqaba 900 m inland.
            ("the Japanese Garden reef, Aqaba", 29.43087, 34.9737),
            ("Galle harbour", 6.0300, 80.2250),
            ("the Ems below Emden", 53.3230, 7.2940),
            ("the Ems at Knock", 53.3350, 7.0300),
            ("Hạ Long Bay among its towers", 20.8800, 107.1000),
            ("fjord west of Nuuk", 64.175, -51.780),
        ];
        for (name, lat, lon) in water {
            assert!(
                !land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as land: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
    }

    #[test]
    fn the_track_5_harbours_and_tidal_rivers_match_the_survey() {
        let land = [
            ("Umeda, Osaka", 34.702, 135.498),
            ("Microcentro, Buenos Aires", -34.604, -58.374),
            ("Intramuros, Manila", 14.590, 120.974),
            ("Kota Tua, Jakarta", -6.135, 106.813),
            ("National Mall, Washington D.C.", 38.889, -77.035),
            ("Theodore Roosevelt Island, D.C.", 38.896, -77.062),
            ("Melbourne CBD", -37.814, 144.963),
            ("Yeouido Island, Seoul", 37.526, 126.924),
            ("Seoul City Hall", 37.566, 126.978),
        ];
        for (name, lat, lon) in land {
            assert!(
                land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as water: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        let water = [
            ("Osaka Bay", 34.62, 135.38),
            ("Yodo River mouth, Osaka", 34.6919, 135.4448),
            ("Puerto Madero dock, Buenos Aires", -34.609, -58.365),
            ("Manila Bay", 14.58, 120.92),
            ("Jakarta Bay", -6.08, 106.85),
            ("Potomac by Memorial Bridge", 38.887, -77.056),
            ("Anacostia by Navy Yard", 38.871, -76.996),
            ("Hobsons Bay, Melbourne", -37.86, 144.91),
            ("Docklands, Melbourne", -37.819, 144.940),
            ("Han River north of Yeouido", 37.535, 126.924),
            ("Han River at Banpo, Seoul", 37.515, 126.995),
        ];
        for (name, lat, lon) in water {
            assert!(
                !land_at(lat, lon),
                "{name} ({lat}, {lon}) reads as land: {}",
                land_metres(lat, lon, TODAY_CE)
            );
        }
        for (lat, lon) in [
            (34.6919, 135.4448),
            (-34.609, -58.365),
            (14.585, 120.9621),
            (38.887, -77.056),
            (-37.819, 144.940),
            (37.535, 126.924),
        ] {
            assert!(harbours::river_bank(lat, lon), "{lat}, {lon} river_bank");
        }
    }
}
