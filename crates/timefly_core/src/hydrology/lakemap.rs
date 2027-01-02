//! The present-day lake map (rivers Task 8b, owner ruling 2026-11-25 "check against today"):
//! Natural Earth 1:10m lakes, reservoirs dropped, rasterised at cell centres onto a 3′
//! equirectangular grid. Surface elevations come from the cited lake table, the compact
//! HydroLAKES match table, or ETOPO for unmatched lakes. Only the resulting map is compiled in.
//!
//! The pass reads it through [`NodeSource::mapped_surface_m`](super::NodeSource), only where the
//! terrain is today's ([`NodeSource::data_lakes`](super::NodeSource)).

use crate::deep_time::CalendarYear;
use crate::table_read::{Fault, ReadError};
use std::sync::OnceLock;

use super::params::HYDRO_RECENT_N;
use super::{CubeLattice, HydroGraph};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};

/// The shipped map's bytes.
pub const LAKE_MAP: &[u8] = include_bytes!("../../../../data/hydrology/lake_map.bin");

const MAGIC: &[u8; 4] = b"TFLM";
const VERSION: u32 = 1;
const HEADER_BYTES: usize = 20;
const RUN_BYTES: usize = 6;

/// A decoded lake map: per row, runs of cells `[start, end)` holding one lake.
#[derive(Clone, Debug, PartialEq)]
pub struct LakeMap {
    width: u32,
    height: u32,
    /// Lake id `k + 1` has `levels[k]` (m above present sea level).
    levels: Vec<f32>,
    /// Row `r`'s runs are `runs[row_start[r]..row_start[r + 1]]`.
    row_start: Vec<u32>,
    /// `(col_start, col_end exclusive, lake id)`, ascending `col_start` within a row.
    runs: Vec<(u16, u16, u16)>,
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, Fault> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().expect("four bytes")))
        .ok_or(Fault::Truncated { at })
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

impl LakeMap {
    /// Decodes a lake map file, checking its structure.
    pub fn parse(bytes: &[u8]) -> Result<LakeMap, ReadError> {
        if bytes.get(..4) != Some(MAGIC.as_slice()) {
            return Err(Fault::Header("lake map").into());
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(Fault::Version {
                found: version,
                expected: VERSION,
            }
            .into());
        }
        let (width, height, lakes) = (u32_at(bytes, 8)?, u32_at(bytes, 12)?, u32_at(bytes, 16)?);
        if width == 0 || width > 65_535 || height == 0 || lakes > 65_535 {
            return Err(Fault::rule(format!("bad size {width} x {height}, {lakes} lakes")).into());
        }
        let mut at = HEADER_BYTES;
        let levels = (0..lakes as usize)
            .map(|k| u32_at(bytes, at + 4 * k).map(f32::from_bits))
            .collect::<Result<Vec<f32>, _>>()?;
        at += 4 * lakes as usize;
        let row_start = (0..=height as usize)
            .map(|r| u32_at(bytes, at + 4 * r))
            .collect::<Result<Vec<u32>, _>>()?;
        at += 4 * (height as usize + 1);
        let n = *row_start.last().expect("height + 1 entries") as usize;
        if row_start[0] != 0 || row_start.windows(2).any(|w| w[0] > w[1]) {
            return Err(Fault::Order("the row starts").into());
        }
        if bytes.len() != at + RUN_BYTES * n {
            return Err(Fault::Length {
                found: bytes.len(),
                expected: at + RUN_BYTES * n,
            }
            .into());
        }
        let runs: Vec<(u16, u16, u16)> = (0..n)
            .map(|k| {
                let p = at + RUN_BYTES * k;
                (u16_at(bytes, p), u16_at(bytes, p + 2), u16_at(bytes, p + 4))
            })
            .collect();
        for r in 0..height as usize {
            let row = &runs[row_start[r] as usize..row_start[r + 1] as usize];
            let mut last_end = 0;
            for &(s, e, id) in row {
                if s < last_end
                    || e <= s
                    || u32::from(e) > width
                    || id == 0
                    || u32::from(id) > lakes
                {
                    return Err(Fault::rule(format!("bad run ({s}, {e}, {id})"))
                        .at(format_args!("row {r}")));
                }
                last_end = e;
            }
        }
        Ok(LakeMap {
            width,
            height,
            levels,
            row_start,
            runs,
        })
    }

    /// The number of lakes.
    pub fn lakes(&self) -> usize {
        self.levels.len()
    }

    /// The lake id (1-based) of the cell holding (lat, lon) degrees, if a lake holds it:
    /// a binary search of the row's runs.
    pub fn lake_at(&self, lat: f64, lon: f64) -> Option<u16> {
        let step = 360.0 / f64::from(self.width);
        let row = ((90.0 - lat) / step)
            .floor()
            .clamp(0.0, f64::from(self.height - 1)) as usize;
        let col = ((lon + 180.0) / step)
            .floor()
            .rem_euclid(f64::from(self.width)) as u32;
        let col = col.min(self.width - 1) as u16;
        let runs = &self.runs[self.row_start[row] as usize..self.row_start[row + 1] as usize];
        let k = runs.partition_point(|&(s, _, _)| s <= col);
        let &(_, end, id) = runs.get(k.checked_sub(1)?)?;
        (col < end).then_some(id)
    }

    /// The centres (lat, lon degrees) of the cells lake `id` holds, row by row from the north.
    pub fn cells(&self, id: u16) -> impl Iterator<Item = (f64, f64)> + '_ {
        let step = 360.0 / f64::from(self.width);
        (0..self.height as usize).flat_map(move |row| {
            let lat = 90.0 - (row as f64 + 0.5) * step;
            self.runs[self.row_start[row] as usize..self.row_start[row + 1] as usize]
                .iter()
                .filter(move |r| r.2 == id)
                .flat_map(move |&(s, e, _)| {
                    (s..e).map(move |c| (lat, -180.0 + (f64::from(c) + 0.5) * step))
                })
        })
    }

    /// Lake `id`'s surface level (m above present sea level). Panics on an id the map lacks.
    pub fn level(&self, id: u16) -> f32 {
        self.levels[usize::from(id) - 1]
    }

    /// The surface level (m above present sea level) of the lake holding (lat, lon), if any.
    pub fn level_at(&self, lat: f64, lon: f64) -> Option<f32> {
        self.lake_at(lat, lon)
            .map(|id| self.levels[usize::from(id) - 1])
    }

    /// The lake id at cell (`row`, `col`), if a lake holds it.
    fn id_at_cell(&self, row: usize, col: u32) -> Option<u16> {
        let runs = &self.runs[self.row_start[row] as usize..self.row_start[row + 1] as usize];
        let col = col as u16;
        let k = runs.partition_point(|&(s, _, _)| s <= col);
        let &(_, end, id) = runs.get(k.checked_sub(1)?)?;
        (col < end).then_some(id)
    }

    /// Cell (`row`, `col`)'s centre (lat, lon) in degrees.
    fn cell_centre(&self, row: usize, col: u32) -> (f64, f64) {
        let step = 360.0 / f64::from(self.width);
        (
            90.0 - (row as f64 + 0.5) * step,
            -180.0 + (f64::from(col) + 0.5) * step,
        )
    }

    /// Each lake's footprint and its shoreline ring (Task 11d fix round 5, the map's audit): its
    /// cell count, the mean of its cells' centres, and the cells outside every lake that touch
    /// it (8-neighbours, longitudes wrapping), as centres, in row and column order. Lake `id`
    /// is entry `id − 1`.
    pub fn rings(&self) -> Vec<LakeRing> {
        let n = self.levels.len();
        let mut cells = vec![0u32; n];
        let mut sum = vec![(0.0f64, 0.0f64); n];
        let mut ring: Vec<Vec<(u32, u32)>> = vec![Vec::new(); n];
        let w = self.width;
        for r in 0..self.height as usize {
            let runs = &self.runs[self.row_start[r] as usize..self.row_start[r + 1] as usize];
            for &(s, e, id) in runs {
                let k = usize::from(id) - 1;
                for c in u32::from(s)..u32::from(e) {
                    let (lat, lon) = self.cell_centre(r, c);
                    cells[k] += 1;
                    sum[k].0 += lat;
                    sum[k].1 += lon;
                }
                let (s, e) = (u32::from(s), u32::from(e));
                let rows = r.saturating_sub(1)..=(r + 1).min(self.height as usize - 1);
                for rr in rows {
                    // The run's own row needs only its two ends; the rows beside it, its span
                    // and a cell either side.
                    let cols: Vec<u32> = if rr == r {
                        vec![(s + w - 1) % w, e % w]
                    } else {
                        (s + w - 1..=e + w).map(|c| c % w).collect()
                    };
                    for c in cols {
                        if self.id_at_cell(rr, c).is_none() {
                            ring[k].push((rr as u32, c));
                        }
                    }
                }
            }
        }
        ring.iter_mut()
            .enumerate()
            .map(|(k, cs)| {
                cs.sort_unstable();
                cs.dedup();
                let m = f64::from(cells[k].max(1));
                LakeRing {
                    id: (k + 1) as u16,
                    cells: cells[k],
                    centre: (sum[k].0 / m, sum[k].1 / m),
                    ring: cs
                        .iter()
                        .map(|&(r, c)| self.cell_centre(r as usize, c))
                        .collect(),
                }
            })
            .collect()
    }

    /// The bytes the map holds, by capacity.
    pub fn bytes(&self) -> usize {
        4 * (self.levels.capacity() + self.row_start.capacity()) + RUN_BYTES * self.runs.capacity()
    }
}

/// One lake's footprint and shoreline ring ([`LakeMap::rings`]).
#[derive(Clone, Debug, PartialEq)]
pub struct LakeRing {
    pub id: u16,
    /// The footprint's cells.
    pub cells: u32,
    /// The mean of its cells' centres (lat, lon) in degrees.
    pub centre: (f64, f64),
    /// The centres of the cells outside every lake that touch the footprint.
    pub ring: Vec<(f64, f64)>,
}

/// The shipped map, decoded once. Its tests guarantee it decodes.
pub fn shipped_lake_map() -> &'static LakeMap {
    static MAP: OnceLock<LakeMap> = OnceLock::new();
    MAP.get_or_init(|| LakeMap::parse(LAKE_MAP).expect("the shipped lake map decodes"))
}

/// The lakes a canal filled (`data/hydrology/canal_lakes.json`): lakes of the shipped map that
/// were dry basins before their canal let the sea in (the Great Bitter Lake, from the Suez
/// Canal's opening in 1869) or ponded its water (Weishan Lake, from the Grand Canal's new
/// course of 1567). Each is found by a point inside it.
pub const CANAL_LAKES_JSON: &str = include_str!("../../../../data/hydrology/canal_lakes.json");

/// The fill year (CE) of lake map lake `id` if a canal filled it ([`CANAL_LAKES_JSON`]): before
/// it the basin is a past era's dry ground, as a reservoir before its dam.
pub fn canal_lake_year(id: u16) -> Option<CalendarYear> {
    #[derive(serde::Deserialize)]
    struct Table {
        lakes: Vec<Row>,
    }
    #[derive(serde::Deserialize)]
    struct Row {
        at: [f64; 2],
        fill_year: CalendarYear,
    }
    static LAKES: OnceLock<Vec<(u16, CalendarYear)>> = OnceLock::new();
    LAKES
        .get_or_init(|| {
            let table: Table =
                serde_json::from_str(CANAL_LAKES_JSON).expect("the canal lake table parses");
            table
                .lakes
                .iter()
                .map(|r| {
                    let id = shipped_lake_map()
                        .lake_at(r.at[0], r.at[1])
                        .expect("each canal lake's point lies in a mapped lake");
                    (id, r.fill_year)
                })
                .collect()
        })
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, y)| *y)
}

/// The harbour boxes (`data/hydrology/harbours.json`, baked into the harbour shores by
/// `tools/bakers/bake_harbours.py`): the game reads each box's `river_mouth_m` and `draws_lakes`
/// ([`super::coastmask`]).
pub const HARBOURS_JSON: &str = include_str!("../../../../data/hydrology/harbours.json");

/// The shipped reservoir map's bytes (water-fit Task 8, `timefly-bake reservoirs`,
/// `tools/bake/timefly_bake/reservoirmap.py`): Natural Earth 1:10m reservoirs that are not
/// regulated natural lakes, grown by one cell, in the lake map's format with each reservoir's
/// dam year (CE; 0 where unknown) in place of a level.
pub const RESERVOIR_MAP: &[u8] = include_bytes!("../../../../data/hydrology/reservoir_map.bin");

/// Today's reservoirs and their dam years. The terrain the pass reads where it is today's holds
/// each reservoir's flat surface and the gorge its dam closes, which the lattice cannot see; a
/// past era before the dam must not hold the water ([`super::lakes`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ReservoirMap(LakeMap);

impl ReservoirMap {
    /// Decodes a reservoir map file, checking its structure.
    pub fn parse(bytes: &[u8]) -> Result<ReservoirMap, ReadError> {
        LakeMap::parse(bytes).map(ReservoirMap)
    }

    /// The number of reservoirs.
    pub fn reservoirs(&self) -> usize {
        self.0.lakes()
    }

    /// The reservoir id (1-based) of the cell holding (lat, lon) degrees, if any.
    pub fn reservoir_at(&self, lat: f64, lon: f64) -> Option<u16> {
        self.0.lake_at(lat, lon)
    }

    /// Reservoir `id`'s dam year (CE), `None` where unknown. Panics on an id the map lacks.
    pub fn year(&self, id: u16) -> Option<CalendarYear> {
        let year = self.0.level(id) as i32;
        (year > 0).then_some(CalendarYear(year))
    }

    /// Whether reservoir `id` is yet to fill in the year `year_ce`: its dam is later, or its
    /// year is unknown (taken to postdate every past era).
    pub fn unfilled_in(&self, id: u16, year: CalendarYear) -> bool {
        self.year(id).is_none_or(|y| y > year)
    }
}

/// The shipped reservoir map, decoded once. Its tests guarantee it decodes.
pub fn shipped_reservoir_map() -> &'static ReservoirMap {
    static MAP: OnceLock<ReservoirMap> = OnceLock::new();
    MAP.get_or_init(|| {
        ReservoirMap::parse(RESERVOIR_MAP).expect("the shipped reservoir map decodes")
    })
}

/// The shipped reservoir lakes' outlines (M6 landmarks Task 20, `timefly-bake reservoir-lakes`,
/// `tools/bake/timefly_bake/reservoirlakes.py`): the reservoirs listed in
/// [`RESERVOIR_LAKES_JSON`], from Global Dam Watch's polygons, in the lake map's format with each
/// one's table level.
pub const RESERVOIR_LAKES: &[u8] = include_bytes!("../../../../data/hydrology/reservoir_lakes.bin");

/// The reservoir lake table: each listed reservoir's GDW id, name, fill year and level, entry `k`
/// holding id `k + 1` in [`RESERVOIR_LAKES`].
pub const RESERVOIR_LAKES_JSON: &str =
    include_str!("../../../../data/hydrology/reservoir_lakes.json");

/// Fine shores for the reservoir lakes beside landmarks (`data/hydrology/reservoir_shores.bin`,
/// baked from Copernicus GLO-30 by `timefly-bake reservoir-shores`): the boxes listed under each
/// reservoir's `shores` in [`RESERVOIR_LAKES_JSON`], in the harbour shores' layout
/// ([`super::coastmask`]). A reservoir lake's nodes lie three arc-minutes apart and ETOPO smooths
/// the bluffs on its shore below its surface: Lake Nasser covered the promontory under Abu
/// Simbel's new site, and the temples stood a kilometre out in the lake (Aswan round 1).
pub mod reservoir_shores {
    use std::sync::OnceLock;

    use super::RESERVOIR_LAKES_JSON;
    use crate::hydrology::coastmask::harbours::{Harbour, parse_boxes};
    use crate::table_read::{Fault, ReadError};

    const MAGIC: &[u8; 4] = b"TFR1";
    const BYTES: &[u8] = include_bytes!("../../../../data/hydrology/reservoir_shores.bin");
    const _: () = assert!(BYTES.len() <= 80 * 1024, "the shore boxes stay small");
    /// How far (m) a lake's drawn level may stand from its reservoir's table level for the
    /// reservoir's shore to hold: the era's terrain shift moves it a little.
    pub const LEVEL_TOL_M: f32 = 5.0;
    /// How far (m) from its shore the bank of a perched reservoir stands over its water, wide enough
    /// for a texel of a region's inner field to lie on it, and over what length past that the
    /// terrain takes over ([`perched_bank`]).
    const BANK_M: f64 = 450.0;
    const BANK_FALLS_M: f64 = 450.0;

    #[derive(serde::Deserialize)]
    struct Table {
        reservoirs: Vec<Row>,
    }

    #[derive(serde::Deserialize)]
    struct Row {
        level_m: f32,
        #[serde(default)]
        shores: Vec<Shore>,
    }

    #[derive(serde::Deserialize)]
    struct Shore {
        id: String,
        /// Whether the reservoir stands over the country round it, held up by dikes: its box
        /// covers all that its nodes reach, and past its bank there is none of its water.
        #[serde(default)]
        perched: bool,
    }

    /// One box: its reservoir's id (1-based, as [`super::ReservoirLakes::reservoir_at`]) and
    /// level, and its shore.
    pub struct ShoreBox {
        pub reservoir: u16,
        pub level_m: f32,
        pub perched: bool,
        pub shore: Harbour,
    }

    /// The boxes with their reservoirs, checked against the table's ids in order.
    pub(crate) fn parse(bytes: &'static [u8], json: &str) -> Result<Vec<ShoreBox>, ReadError> {
        let table: Table = serde_json::from_str(json)?;
        let want: Vec<(&Shore, u16, f32)> = table
            .reservoirs
            .iter()
            .enumerate()
            .flat_map(|(k, r)| {
                let id = u16::try_from(k + 1).expect("under 65,535 reservoirs");
                r.shores.iter().map(move |s| (s, id, r.level_m))
            })
            .collect();
        let boxes = parse_boxes(bytes, MAGIC);
        let got: Vec<&str> = boxes.iter().map(|b| b.0.as_str()).collect();
        let listed: Vec<&str> = want.iter().map(|w| w.0.id.as_str()).collect();
        if got != listed {
            return Err(Fault::Mismatch(format!(
                "shore boxes {got:?} against the table's {listed:?}"
            ))
            .into());
        }
        Ok(boxes
            .into_iter()
            .zip(want)
            .map(|((_, shore), (row, reservoir, level_m))| ShoreBox {
                reservoir,
                level_m,
                perched: row.perched,
                shore,
            })
            .collect())
    }

    /// The shipped boxes, read on first use (each grid inflates at its first lookup).
    pub(crate) fn all() -> &'static [ShoreBox] {
        static ALL: OnceLock<Vec<ShoreBox>> = OnceLock::new();
        ALL.get_or_init(|| {
            parse(BYTES, RESERVOIR_LAKES_JSON).expect("the shipped reservoir shores decode")
        })
    }

    /// Whether any box holds the point: a cheap test before a search for the lake.
    pub fn any_holds(lat: f64, lon: f64) -> bool {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all().iter().any(|b| b.shore.holds(lat, lon))
    }

    /// The reservoirs (id, level) whose boxes hold the point.
    pub fn holding(lat: f64, lon: f64) -> impl Iterator<Item = (u16, f32)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all()
            .iter()
            .filter(move |b| b.shore.holds(lat, lon))
            .map(|b| (b.reservoir, b.level_m))
    }

    /// How much of a perched reservoir's bank stands at a point, for a lake at about `level_m`: 1 in
    /// its water and on the bank round it, then falling away to 0, where the ground is the terrain's
    /// and the lake is not, however near its nodes lie. The West Forebay's, 10 km apart, spread it
    /// over the gorge of Churchill Falls, 160 m deep and 4 km away. `None` off every such box.
    pub fn perched_bank(lat: f64, lon: f64, level_m: f32) -> Option<f64> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        let held = |b: &&ShoreBox| {
            b.perched && (b.level_m - level_m).abs() <= LEVEL_TOL_M && b.shore.holds(lat, lon)
        };
        let (off_m, _) = all().iter().find(held)?.shore.at(lat, lon)?;
        let t = ((off_m - BANK_M) / BANK_FALLS_M).clamp(0.0, 1.0);
        Some(1.0 - t * t * (3.0 - 2.0 * t))
    }

    /// The distance (m, positive on land) to the surveyed shore of a reservoir whose level
    /// stands within [`LEVEL_TOL_M`] of `level_m`, at a point one of its boxes holds, with the
    /// box's weight: 0 on its edge, 1 from the harbours' blend inside it on.
    pub fn shore_m(lat: f64, lon: f64, level_m: f32) -> Option<(f64, f64)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all().iter().find_map(|b| {
            ((b.level_m - level_m).abs() <= LEVEL_TOL_M && b.shore.holds(lat, lon))
                .then(|| b.shore.at(lat, lon))
                .flatten()
        })
    }
}

#[derive(serde::Deserialize)]
struct ReservoirTable {
    reservoirs: Vec<ReservoirRow>,
}

#[derive(serde::Deserialize)]
struct ReservoirRow {
    gdw_id: u32,
    name: String,
    fill_year: CalendarYear,
    level_m: f32,
    #[serde(default)]
    replaces_lake_map: bool,
}

/// One listed reservoir.
#[derive(Clone, Debug, PartialEq)]
pub struct ReservoirLake {
    /// Its Global Dam Watch id.
    pub gdw_id: u32,
    pub name: String,
    /// The year (CE) it first holds water in the game.
    pub fill_year: CalendarYear,
    /// Its drawn surface (m above present sea level): today's terrain's flat surface over it.
    pub level_m: f32,
    /// Whether the lake map draws it as a natural lake: on its outline the table decides, so
    /// that it is dry before its fill year (Mangla, Pong, Koka and others).
    pub replaces_lake_map: bool,
}

/// Reservoirs drawn as lakes from their fill year (M6 landmarks plan D8). The lake map drops
/// reservoirs, so today's terrain holds each one's flat surface with no lake on it; a listed
/// reservoir is a mapped lake in every era from its fill year. Before it, the reservoir map
/// ([`ReservoirMap`]) keeps the basin dry.
#[derive(Clone, Debug, PartialEq)]
pub struct ReservoirLakes {
    map: LakeMap,
    lakes: Vec<ReservoirLake>,
}

impl ReservoirLakes {
    /// Decodes the outlines and the table, checking that they agree: one table entry per id,
    /// at the outline's level.
    pub fn parse(bytes: &[u8], json: &str) -> Result<ReservoirLakes, ReadError> {
        let map = LakeMap::parse(bytes)?;
        let table: ReservoirTable = serde_json::from_str(json)?;
        if table.reservoirs.len() != map.lakes() {
            return Err(Fault::Mismatch(format!(
                "{} table entries for {} outlines",
                table.reservoirs.len(),
                map.lakes()
            ))
            .into());
        }
        let lakes = table
            .reservoirs
            .into_iter()
            .enumerate()
            .map(|(k, r)| {
                let baked = map.levels[k];
                if baked != r.level_m {
                    return Err(
                        Fault::Mismatch(format!("level {} baked as {baked}", r.level_m))
                            .at(&r.name),
                    );
                }
                Ok(ReservoirLake {
                    gdw_id: r.gdw_id,
                    name: r.name,
                    fill_year: r.fill_year,
                    level_m: r.level_m,
                    replaces_lake_map: r.replaces_lake_map,
                })
            })
            .collect::<Result<Vec<_>, ReadError>>()?;
        Ok(ReservoirLakes { map, lakes })
    }

    /// The listed reservoirs, entry `k` holding id `k + 1`.
    pub fn lakes(&self) -> &[ReservoirLake] {
        &self.lakes
    }

    /// Reservoir `id`'s entry. Panics on an id the table lacks.
    pub fn lake(&self, id: u16) -> &ReservoirLake {
        &self.lakes[usize::from(id) - 1]
    }

    /// The id (1-based) of the reservoir holding (lat, lon) degrees, filled or not.
    pub fn reservoir_at(&self, lat: f64, lon: f64) -> Option<u16> {
        self.map.lake_at(lat, lon)
    }

    /// The lattice nodes whose texel centres lie on reservoir `id`'s outline, ascending: the
    /// nodes the pass can make its lake ([`super::pass`] reads the outline at node centres).
    /// A node in a cell lies within one step of the node holding the cell's centre: the cells
    /// (3′) are finer than any lattice the reservoirs are drawn on.
    pub fn outline_nodes(&self, lattice: CubeLattice, id: u16) -> Vec<u32> {
        let mut out = Vec::new();
        for (lat, lon) in self.map.cells(id) {
            let centre = lattice.nearest(geo_to_render(latlon_to_geo(lat, lon)));
            for node in std::iter::once(Some(centre)).chain(lattice.neighbours(centre)) {
                let Some(node) = node else { continue };
                let (a, b) = geo_to_latlon(render_to_geo(lattice.dir(node)));
                if self.reservoir_at(a, b) == Some(id) {
                    out.push(node);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The reservoir holding water at (lat, lon) in the year `year`: its id and level, if
    /// one holds the cell and has filled by then.
    pub fn filled_at(&self, lat: f64, lon: f64, year: CalendarYear) -> Option<(u16, f32)> {
        let id = self.reservoir_at(lat, lon)?;
        let lake = self.lake(id);
        (lake.fill_year <= year).then_some((id, lake.level_m))
    }
}

/// The shipped reservoir lakes, decoded once. Their tests guarantee they decode.
pub fn shipped_reservoir_lakes() -> &'static ReservoirLakes {
    static LAKES: OnceLock<ReservoirLakes> = OnceLock::new();
    LAKES.get_or_init(|| {
        ReservoirLakes::parse(RESERVOIR_LAKES, RESERVOIR_LAKES_JSON)
            .expect("the shipped reservoir lakes decode")
    })
}

/// [`ReservoirLakes::outline_nodes`] of the shipped table on the recent eras' lattice
/// ([`HYDRO_RECENT_N`], the only one with data lakes), for the reservoirs with shore boxes
/// ([`reservoir_shores`]), worked out once. Empty for any other lattice or reservoir.
pub fn shipped_outline_nodes(lattice: CubeLattice, id: u16) -> &'static [u32] {
    static NODES: OnceLock<Vec<(u16, Vec<u32>)>> = OnceLock::new();
    if lattice.n != HYDRO_RECENT_N {
        return &[];
    }
    let nodes = NODES.get_or_init(|| {
        let mut ids: Vec<u16> = reservoir_shores::all()
            .iter()
            .map(|b| b.reservoir)
            .collect();
        ids.dedup();
        ids.into_iter()
            .map(|r| (r, shipped_reservoir_lakes().outline_nodes(lattice, r)))
            .collect()
    });
    nodes
        .iter()
        .find(|(r, _)| *r == id)
        .map_or(&[], |(_, v)| v.as_slice())
}

/// The natural lakes' shore boxes: their table (`data/hydrology/lake_shores.json`), each box's
/// lake, level and seeds, and the made land dated on its shore.
pub const LAKE_SHORES_JSON: &str = include_str!("../../../../data/hydrology/lake_shores.json");

/// Fine shores for natural lakes and the rivers leaving them (`data/hydrology/lake_shores.bin`,
/// baked from OpenStreetMap by `tools/bakers/bake_lake_shores.py`; ODbL 1.0, see
/// `data/README.md`): the boxes of [`LAKE_SHORES_JSON`], in the harbour shores' layout
/// ([`super::coastmask`]). The lake map's cells lie three arc-minutes (about 5.5 km) apart and
/// ETOPO smooths a low island under its lake, so the islands in a lake cannot show: the St
/// Lawrence's Thousand Islands and Toronto's islands were open water (2026-12-11). Inside a box
/// the lake's shore is drawn from it, as a reservoir's shore box draws its reservoir's
/// ([`reservoir_shores`]), for a lake whose level stands within [`LEVEL_TOL_M`] of the box's.
///
/// A box's `pieces` (the made land table's pieces, [`super::made_land`]) date its shore: a
/// filled piece is the lake's water before its year, a dug piece land (Toronto's Port Lands,
/// filled through the 1920s, and the Eastern Gap, cut by the storm of 1858). They are kept out
/// of the made land table, which dates the coast mask's sea: the coast mask holds the lake as
/// land, so a piece there would let the sea in.
///
/// [`LEVEL_TOL_M`]: reservoir_shores::LEVEL_TOL_M
pub mod lake_shores {
    use std::sync::OnceLock;

    use super::{LAKE_SHORES_JSON, shipped_lake_map};
    use crate::hydrology::coastmask::harbours::{Harbour, parse_boxes};
    use crate::hydrology::made_land::{self, Piece};
    use crate::table_read::{Fault, ReadError};

    use super::reservoir_shores::LEVEL_TOL_M;

    /// The file's magic: "Time Fly lake shores", version 1.
    const MAGIC: &[u8; 4] = b"TFS1";
    pub(crate) fn bytes() -> &'static [u8] {
        crate::packed::packed_bytes!("hydrology/lake_shores.bin")
    }

    #[derive(serde::Deserialize)]
    struct Table {
        boxes: Vec<Row>,
    }

    #[derive(serde::Deserialize)]
    struct Row {
        id: String,
        level_m: f32,
        lake_at: [f64; 2],
        #[serde(default)]
        pieces: Vec<Piece>,
    }

    /// One box: its id, its lake (the lake map's id) and level, the made land on its shore, and
    /// its shore.
    pub struct ShoreBox {
        #[cfg_attr(not(test), allow(dead_code))]
        pub id: String,
        pub lake: u16,
        pub level_m: f32,
        pub pieces: Vec<Piece>,
        pub shore: Harbour,
    }

    /// The boxes with their lakes, checked against the table's ids in order; each `lake_at` must
    /// lie in a lake of the shipped map.
    pub(crate) fn parse(bytes: &'static [u8], json: &str) -> Result<Vec<ShoreBox>, ReadError> {
        let table: Table = serde_json::from_str(json)?;
        let boxes = parse_boxes(bytes, MAGIC);
        let got: Vec<&str> = boxes.iter().map(|b| b.0.as_str()).collect();
        let want: Vec<&str> = table.boxes.iter().map(|r| r.id.as_str()).collect();
        if got != want {
            return Err(Fault::Mismatch(format!(
                "shore boxes {got:?} against the table's {want:?}"
            ))
            .into());
        }
        boxes
            .into_iter()
            .zip(table.boxes)
            .map(|((id, shore), row)| {
                let [lat, lon] = row.lake_at;
                let lake = shipped_lake_map().lake_at(lat, lon).ok_or_else(|| {
                    Fault::Mismatch(format!("no lake at {:?}", row.lake_at)).at(&id)
                })?;
                Ok(ShoreBox {
                    id,
                    lake,
                    level_m: row.level_m,
                    pieces: made_land::checked(row.pieces)?,
                    shore,
                })
            })
            .collect()
    }

    /// The shipped boxes, decoded on first use.
    pub fn all() -> &'static [ShoreBox] {
        static ALL: OnceLock<Vec<ShoreBox>> = OnceLock::new();
        ALL.get_or_init(|| {
            parse(bytes(), LAKE_SHORES_JSON).expect("the shipped lake shores decode")
        })
    }

    fn wrapped(lon: f64) -> f64 {
        (lon + 180.0).rem_euclid(360.0) - 180.0
    }

    /// Whether the point (longitude wrapped) lies within the boxes' joint bounds: a region asks
    /// at every texel under a lake, and most lie far from any box.
    fn near(lat: f64, lon: f64) -> bool {
        static BOUNDS: OnceLock<[f64; 4]> = OnceLock::new();
        let [w, s, e, n] = *BOUNDS.get_or_init(|| {
            all().iter().map(|b| b.shore.bbox()).fold(
                [
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ],
                |a, b| {
                    [
                        a[0].min(b[0]),
                        a[1].min(b[1]),
                        a[2].max(b[2]),
                        a[3].max(b[3]),
                    ]
                },
            )
        });
        (s..=n).contains(&lat) && (w..=e).contains(&lon)
    }

    /// Whether any box holds the point: a cheap test before a search for the lake.
    pub fn any_holds(lat: f64, lon: f64) -> bool {
        let lon = wrapped(lon);
        near(lat, lon) && all().iter().any(|b| b.shore.holds(lat, lon))
    }

    /// The boxes holding the point.
    pub fn holding(lat: f64, lon: f64) -> impl Iterator<Item = &'static ShoreBox> {
        let lon = wrapped(lon);
        let boxes = if near(lat, lon) { all() } else { &[] };
        boxes.iter().filter(move |b| b.shore.holds(lat, lon))
    }

    /// The distance (m, positive on land) to the surveyed shore in `year` of a lake whose
    /// level stands within [`LEVEL_TOL_M`] of `level_m`, at a point one of its boxes holds, with
    /// the box's weight: 0 on its edge, 1 from the harbours' blend inside it on. Where boxes
    /// overlap, the one the point lies deepest inside.
    pub fn shore_m(
        lat: f64,
        lon: f64,
        level_m: f32,
        year: crate::deep_time::CalendarYear,
    ) -> Option<(f64, f64)> {
        let lon = wrapped(lon);
        if !near(lat, lon) {
            return None;
        }
        all()
            .iter()
            .filter(|b| (b.level_m - level_m).abs() <= LEVEL_TOL_M && b.shore.holds(lat, lon))
            .filter_map(|b| {
                let (d, weight) = b.shore.at(lat, lon)?;
                Some((made_land::dated_m(&b.pieces, d, lat, lon, year), weight))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// The lattice nodes on the lake map's cells of each lake shore box's lake inside the box (and
/// a tenth of a degree round it), on the recent eras' lattice ([`HYDRO_RECENT_N`]): the nodes
/// the pass can make that lake, where a box's water lies past every node's reach (the St
/// Lawrence below the lake's last cells). Entry `k` is box `k`'s; empty for any other lattice.
pub fn shipped_lake_shore_nodes(lattice: CubeLattice, k: usize) -> &'static [u32] {
    static NODES: OnceLock<Vec<Vec<u32>>> = OnceLock::new();
    if lattice.n != HYDRO_RECENT_N {
        return &[];
    }
    let nodes = NODES.get_or_init(|| {
        let map = shipped_lake_map();
        lake_shores::all()
            .iter()
            .map(|b| {
                let [w, s, e, n] = b.shore.bbox();
                let mut out = Vec::new();
                for (lat, lon) in map.cells(b.lake) {
                    if !(s - 0.1..=n + 0.1).contains(&lat) || !(w - 0.1..=e + 0.1).contains(&lon) {
                        continue;
                    }
                    let centre = lattice.nearest(geo_to_render(latlon_to_geo(lat, lon)));
                    for node in std::iter::once(Some(centre)).chain(lattice.neighbours(centre)) {
                        let Some(node) = node else { continue };
                        let (a, c) = geo_to_latlon(render_to_geo(lattice.dir(node)));
                        if map.lake_at(a, c) == Some(b.lake) {
                            out.push(node);
                        }
                    }
                }
                out.sort_unstable();
                out.dedup();
                out
            })
            .collect()
    });
    nodes.get(k).map_or(&[], |v| v.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The present year, for the lake shores' dates.
    const TODAY: crate::deep_time::CalendarYear = crate::hydrology::coastmask::TODAY_CE;

    #[test]
    fn lake_shores_hold_their_lakes_at_the_lake_maps_level() {
        let map = shipped_lake_map();
        let ids: Vec<&str> = lake_shores::all().iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "thousand-islands",
                "toronto",
                "lake-ohrid",
                "schwerin",
                "chicago",
            ]
        );
        for b in lake_shores::all() {
            assert!((map.level(b.lake) - b.level_m).abs() < 0.5, "{}", b.id);
        }
        // A table out of step with the file, or a lake point off every lake, is an error.
        let renamed = LAKE_SHORES_JSON.replace("\"thousand-islands\"", "\"elsewhere\"");
        assert!(lake_shores::parse(lake_shores::bytes(), &renamed).is_err());
        let dry = LAKE_SHORES_JSON.replace("[43.7, -77.9]", "[45.0, -75.0]");
        assert_ne!(dry, LAKE_SHORES_JSON);
        assert!(lake_shores::parse(lake_shores::bytes(), &dry).is_err());
    }

    /// The church at Kaneo stands on a cliff 40 m from the lake: its ground is kept land for more
    /// than the distance, so it never falls into the water between a region's texels.
    #[test]
    fn the_cliff_at_kaneo_is_land_wherever_a_texel_falls() {
        let shore = |lat, lon| lake_shores::shore_m(lat, lon, 689.0, TODAY).unwrap().0;
        assert!(shore(41.111127, 20.788763) > 60.0);
        // The bay below it is still the lake.
        assert!(shore(41.1080, 20.7880) < 0.0);
    }

    /// Schwerin's castle stands on its island, with the Burgsee west of it and the big lake east.
    #[test]
    fn schwerin_castle_has_water_on_both_sides() {
        let shore = |lat, lon| lake_shores::shore_m(lat, lon, 34.0, TODAY).unwrap().0;
        assert!(shore(53.624506, 11.418658) > 60.0);
        assert!(shore(53.6230, 11.4134) < 0.0);
        assert!(shore(53.6245, 11.4235) < 0.0);
    }

    /// Land pieces (4-connected) of a box's shore at `year_ce` on a region's 293 m grid over
    /// [west, south, east, north].
    fn lake_islands_on_grid(bbox: [f64; 4], year: crate::deep_time::CalendarYear) -> usize {
        let [w, s, e, n] = bbox;
        let step_lat = 293.0 / 111_195.0;
        let step_lon = step_lat / ((s + n) / 2.0).to_radians().cos();
        let (cols, rows) = (((e - w) / step_lon) as usize, ((n - s) / step_lat) as usize);
        let land: Vec<bool> = (0..rows * cols)
            .map(|k| {
                let (lat, lon) = (
                    s + (k / cols) as f64 * step_lat,
                    w + (k % cols) as f64 * step_lon,
                );
                lake_shores::shore_m(lat, lon, 74.0, year).is_some_and(|(d, _)| d > 0.0)
            })
            .collect();
        let mut seen = vec![false; land.len()];
        let mut pieces = 0;
        for start in 0..land.len() {
            if !land[start] || seen[start] {
                continue;
            }
            pieces += 1;
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(k) = stack.pop() {
                let (r, c) = (k / cols, k % cols);
                let near = [
                    (r > 0).then(|| k - cols),
                    (r + 1 < rows).then(|| k + cols),
                    (c > 0).then(|| k - 1),
                    (c + 1 < cols).then(|| k + 1),
                ];
                for m in near.into_iter().flatten() {
                    if land[m] && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
        }
        pieces
    }

    /// The Thousand Islands, open water in the lake map's 3′ cells, stand in the St Lawrence
    /// at Lake Ontario's level, and its channels stay water (2026-12-11).
    #[test]
    fn the_thousand_islands_stand_in_the_st_lawrence() {
        let d = |lat: f64, lon: f64| {
            lake_shores::shore_m(lat, lon, 74.0, TODAY)
                .expect("the box holds it")
                .0
        };
        for (name, lat, lon) in [
            ("Wolfe Island", 44.20, -76.40),
            ("Amherst Island", 44.14, -76.72),
            ("Howe Island", 44.27, -76.27),
            ("Grindstone Island", 44.275, -76.11),
            ("Wellesley Island", 44.316, -75.984),
            ("Hill Island", 44.36, -75.96),
        ] {
            assert!(d(lat, lon) > 100.0, "{name}: {}", d(lat, lon));
        }
        for (name, lat, lon) in [
            ("Lake Ontario off Wolfe Island", 44.15, -76.33),
            ("the American Narrows", 44.335, -75.93),
            ("the channel off Grindstone Island", 44.30, -76.10),
        ] {
            assert!(d(lat, lon) < -100.0, "{name}: {}", d(lat, lon));
        }
        // Another lake's level: the box is not its shore.
        assert!(lake_shores::shore_m(44.20, -76.40, 100.0, TODAY).is_none());
        let pieces = lake_islands_on_grid([-76.85, 44.10, -75.85, 44.53], TODAY);
        assert!(pieces >= 60, "{pieces} islands");
    }

    /// Toronto's shore by date (Tony, 2026-12-11, "Dated shore"): the peninsula until the
    /// storm of 1858 cut the Eastern Gap, the Port Lands from the 1920s, Front Street's harbour
    /// fill, the island airport from 1939 and the Leslie Street Spit after 1929.
    #[test]
    fn torontos_shore_follows_its_dates() {
        let d = |lat: f64, lon: f64, year: crate::deep_time::CalendarYear| {
            lake_shores::shore_m(lat, lon, 74.0, year)
                .expect("the box holds it")
                .0
        };
        for year in [
            crate::deep_time::CalendarYear(1526),
            crate::deep_time::CalendarYear(1776),
            crate::deep_time::CalendarYear(1857),
            crate::deep_time::CalendarYear(1929),
            crate::deep_time::CalendarYear(1991),
            TODAY,
        ] {
            assert!(d(43.617, -79.382, year) > 100.0, "Centre Island in {year}");
            assert!(d(43.6325, -79.353, year) > 100.0, "Ward's Island in {year}");
            assert!(d(43.63, -79.37, year) < -100.0, "the harbour in {year}");
            assert!(
                d(43.6499, -79.3607, year) > 60.0,
                "the Distillery in {year}"
            );
        }
        let changes = [
            ("the Eastern Gap", 43.6338, -79.3505, 1776.0, 1929.0, false),
            ("the Port Lands", 43.646, -79.342, 1900.0, 1929.0, true),
            (
                "Front Street's harbour fill",
                43.642,
                -79.385,
                1776.0,
                1929.0,
                true,
            ),
            (
                "the island airport over Hanlan's Lagoon",
                43.626,
                -79.393,
                1929.0,
                1991.0,
                true,
            ),
            (
                "the Leslie Street Spit",
                43.6215,
                -79.3365,
                1960.0,
                1991.0,
                true,
            ),
        ];
        for (name, lat, lon, before, after, made) in changes {
            let (was, is) = (
                d(lat, lon, crate::deep_time::CalendarYear(before as i32)),
                d(lat, lon, crate::deep_time::CalendarYear(after as i32)),
            );
            assert_eq!(
                (was > 0.0, is > 0.0),
                (!made, made),
                "{name}: {was} then {is}"
            );
            assert!(
                was.abs() > 50.0 && is.abs() > 50.0,
                "{name}: {was} then {is}"
            );
        }
    }

    #[test]
    fn chicagos_shore_follows_its_dates() {
        let d = |lat: f64, lon: f64, year: crate::deep_time::CalendarYear| {
            lake_shores::shore_m(lat, lon, 176.0, year)
                .expect("the box holds it")
                .0
        };
        for year in [
            crate::deep_time::CalendarYear(1850),
            crate::deep_time::CalendarYear(1890),
            crate::deep_time::CalendarYear(1910),
            crate::deep_time::CalendarYear(1922),
            TODAY,
        ] {
            assert!(d(41.8789, -87.6359, year) > 500.0, "the Loop in {year}");
            assert!(
                d(41.8796, -87.6248, year) > 20.0,
                "Michigan Ave in {year}: {}",
                d(41.8796, -87.6248, year)
            );
            assert!(
                d(41.8800, -87.5500, year) < -500.0,
                "Lake Michigan in {year}"
            );
        }
        let changes = [
            ("Grant Park West", 41.8790, -87.6215, 1850, 1890, 20.0),
            ("Streeterville", 41.8940, -87.6180, 1890, 1910, 50.0),
            ("Navy Pier", 41.8906, -87.6100, 1910, 1922, 10.0),
            ("Grant Park East", 41.8840, -87.6180, 1910, 1922, 50.0),
            ("Northerly Island", 41.8608, -87.6082, 1922, 2026, 20.0),
            ("Lincoln Park North", 41.9640, -87.6360, 1922, 2026, 50.0),
        ];
        for (name, lat, lon, before, after, least) in changes {
            let (was, is) = (
                d(lat, lon, crate::deep_time::CalendarYear(before)),
                d(lat, lon, crate::deep_time::CalendarYear(after)),
            );
            assert!(was < 0.0 && is > 0.0, "{name}: {was} then {is}");
            assert!(
                was.abs() > least && is.abs() > least,
                "{name}: {was} then {is}"
            );
        }
    }

    #[test]
    fn the_great_bitter_lake_fills_with_the_suez_canal() {
        let map = shipped_lake_map();
        let bitter = map
            .lake_at(30.33, 32.38)
            .expect("the Great Bitter Lake is mapped");
        assert_eq!(canal_lake_year(bitter), Some(CalendarYear(1869)));
        let victoria = map.lake_at(-1.0, 33.0).expect("Lake Victoria is mapped");
        assert_eq!(canal_lake_year(victoria), None);
    }

    #[test]
    fn weishan_lake_forms_with_the_grand_canals_new_course() {
        let weishan = shipped_lake_map()
            .lake_at(34.62, 117.25)
            .expect("Weishan Lake is mapped");
        assert_eq!(canal_lake_year(weishan), Some(CalendarYear(1567)));
    }

    #[test]
    fn the_shipped_reservoir_map_dates_todays_dams() {
        let map = shipped_reservoir_map();
        assert!(
            RESERVOIR_MAP.len() <= 128 * 1024,
            "{} bytes",
            RESERVOIR_MAP.len()
        );
        assert!(map.reservoirs() > 150, "{} reservoirs", map.reservoirs());
        let at = |lat, lon| map.reservoir_at(lat, lon).expect("a reservoir there");
        // Lake Powell (Glen Canyon Dam, 1966) and Gatun Lake (1913).
        let powell = at(37.06, -111.25);
        assert_eq!(map.year(powell), Some(CalendarYear(1966)));
        assert!(map.unfilled_in(powell, crate::deep_time::CalendarYear(2026 - 2000)));
        assert!(!map.unfilled_in(powell, CalendarYear(1966)));
        assert_eq!(map.year(at(9.2, -79.9)), Some(CalendarYear(1913)));
        // Not a natural lake, regulated or not: Lake Superior, Mjøsa.
        assert_eq!(map.reservoir_at(47.5, -87.5), None);
        assert_eq!(map.reservoir_at(60.8, 10.7), None);
    }

    #[test]
    fn the_shipped_map_holds_todays_lakes_at_their_baked_surface() {
        let map = shipped_lake_map();
        assert!(LAKE_MAP.len() <= 512 * 1024, "{} bytes", LAKE_MAP.len());
        assert!(map.lakes() > 1000, "{} lakes", map.lakes());
        // Titicaca, Victoria and the Great Salt Lake; the fine data's level at each.
        for (lat, lon, level) in [
            (-15.8, -69.4, 3815.0),
            (-1.0, 33.0, 1134.0),
            (41.1, -112.5, 1282.0),
            // The Dead Sea at the fine surface, not the 10 km overview's -276 m.
            (31.5, 35.5, -415.0),
            (53.5, 108.0, 455.5),
            (46.65, -84.86, 183.4),
        ] {
            let got = map.level_at(lat, lon).expect("a lake there");
            assert!(
                (got - level).abs() < 0.01,
                "({lat}, {lon}): {got} vs {level}"
            );
        }
        // Manaus (the Amazon's flats) and Skardu (the Indus valley) hold none.
        assert_eq!(map.level_at(-3.1, -60.0), None);
        assert_eq!(map.level_at(35.3, 75.6), None);
        // Longitudes wrap; the poles clamp.
        assert_eq!(map.lake_at(-1.0, 33.0), map.lake_at(-1.0, 33.0 - 360.0));
        assert_eq!(map.lake_at(90.0, 0.0), None);
        assert_eq!(map.lake_at(-90.0, 180.0), None);
    }

    /// A 4 x 2 map with lakes 1 (level 10) and 2 (level -5).
    fn tiny() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"TFLM");
        for x in [1u32, 4, 2, 2] {
            b.extend_from_slice(&x.to_le_bytes());
        }
        for l in [10.0f32, -5.0] {
            b.extend_from_slice(&l.to_le_bytes());
        }
        for s in [0u32, 2, 3] {
            b.extend_from_slice(&s.to_le_bytes());
        }
        // Row 0: cols 0 (lake 1) and 2..4 (lake 2); row 1: cols 1..3 (lake 1).
        for (s, e, id) in [(0u16, 1u16, 1u16), (2, 4, 2), (1, 3, 1)] {
            for v in [s, e, id] {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        b
    }

    /// Task 11d fix round 5: each lake's ring is the cells outside every lake that touch it,
    /// across the longitude seam.
    #[test]
    fn a_lakes_ring_is_the_land_around_its_footprint() {
        let map = LakeMap::parse(&tiny()).unwrap();
        let rings = map.rings();
        assert_eq!(rings.len(), 2);
        // Cells are 90 degrees; the only non-lake cells are (0, 1), (1, 0) and (1, 3).
        let free = vec![(45.0, -45.0), (-45.0, -135.0), (-45.0, 135.0)];
        assert_eq!((rings[0].id, rings[0].cells), (1, 3));
        assert_eq!(rings[0].ring, free);
        // Lake 2 (cols 2 and 3 of row 0) touches (1, 0) across the seam.
        assert_eq!((rings[1].id, rings[1].cells), (2, 2));
        assert_eq!(rings[1].ring, free);
        assert_eq!(rings[1].centre, (45.0, 90.0));
    }

    #[test]
    fn lookups_follow_the_runs_and_bad_files_are_errors() {
        let map = LakeMap::parse(&tiny()).unwrap();
        // Cells are 90 degrees: row 0 is the north half.
        let at = |lat, lon| map.level_at(lat, lon);
        assert_eq!(at(45.0, -135.0), Some(10.0));
        assert_eq!(at(45.0, -45.0), None);
        assert_eq!(at(45.0, 45.0), Some(-5.0));
        assert_eq!(at(45.0, 135.0), Some(-5.0));
        assert_eq!(at(-45.0, -135.0), None);
        assert_eq!(at(-45.0, -45.0), Some(10.0));
        assert_eq!(at(-45.0, 45.0), Some(10.0));
        assert_eq!(at(-45.0, 135.0), None);

        let good = tiny();
        assert!(LakeMap::parse(&good[..good.len() - 1]).is_err());
        let mut bad = good.clone();
        bad[0] = b'X';
        assert!(LakeMap::parse(&bad).is_err());
        // An id past the lake count, and overlapping runs.
        let mut bad = good.clone();
        let last = bad.len() - 2;
        bad[last] = 3;
        assert!(
            LakeMap::parse(&bad)
                .unwrap_err()
                .to_string()
                .contains("bad run")
        );
        let mut bad = good;
        let second_start = bad.len() - 6 - 6;
        bad[second_start] = 0;
        assert!(
            LakeMap::parse(&bad)
                .unwrap_err()
                .to_string()
                .contains("bad run")
        );
    }

    #[test]
    fn the_shipped_reservoir_lakes_hold_lake_nasser_from_1970() {
        let lakes = shipped_reservoir_lakes();
        assert!(
            RESERVOIR_LAKES.len() <= 64 * 1024,
            "{} bytes",
            RESERVOIR_LAKES.len()
        );
        let (id, level) = lakes
            .filled_at(22.5, 31.8, CalendarYear(1991))
            .expect("Lake Nasser in 1991");
        let nasser = lakes.lake(id);
        assert_eq!((nasser.name.as_str(), nasser.gdw_id), ("Lake Nasser", 59));
        assert_eq!(level, 171.0);
        assert_eq!(
            lakes.filled_at(23.5, 32.8, CalendarYear(2026)).map(|l| l.0),
            Some(id)
        );
        // Not before the dam; not below it at Aswan.
        assert_eq!(lakes.filled_at(22.5, 31.8, CalendarYear(1929)), None);
        assert_eq!(lakes.reservoir_at(22.5, 31.8), Some(id));
        assert_eq!(lakes.reservoir_at(24.1, 32.9), None);
    }

    /// The worldwide table (M6 Task 21): the plan's checks on Volta, Kariba and Three Gorges,
    /// one reservoir per GDW id, every fill year in the dam era and at most today, and the
    /// artificial lakes the lake map drew in every era (Mangla) taken over by the table.
    #[test]
    fn the_shipped_reservoir_table_holds_the_worlds_large_reservoirs() {
        let lakes = shipped_reservoir_lakes();
        assert!(
            lakes.lakes().len() > 300,
            "{} reservoirs",
            lakes.lakes().len()
        );
        let named = |name: &str| {
            let k = lakes.lakes().iter().position(|l| l.name == name);
            u16::try_from(k.unwrap_or_else(|| panic!("{name} listed")) + 1).unwrap()
        };
        let volta = named("Volta");
        let kariba = named("Kariba");
        let gorges = named("Three Gorges Reservoir");
        for (r, filled_1991) in [(volta, true), (kariba, true), (gorges, false)] {
            let lake = lakes.lake(r);
            assert_eq!(
                f64::from(lake.fill_year) <= 1991.0,
                filled_1991,
                "{}",
                lake.name
            );
            assert!(lake.fill_year <= CalendarYear(2026), "{}", lake.name);
        }
        // Lake Volta began filling at closure in May 1964.
        assert_eq!(
            lakes
                .filled_at(7.375, 0.225, CalendarYear(1964))
                .map(|l| l.0),
            Some(volta)
        );
        assert_eq!(lakes.filled_at(7.375, 0.225, CalendarYear(1963)), None);
        let renaissance = named("Grand Ethiopian Renaissance Reservoir");
        assert_eq!(lakes.filled_at(11.125, 35.225, CalendarYear(2019)), None);
        assert_eq!(
            lakes.filled_at(11.125, 35.225, CalendarYear(2026)),
            Some((renaissance, 640.))
        );
        let mut ids: Vec<u32> = lakes.lakes().iter().map(|l| l.gdw_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), lakes.lakes().len(), "a GDW id listed twice");
        for lake in lakes.lakes() {
            assert!(
                (CalendarYear(1800)..=CalendarYear(2026)).contains(&lake.fill_year),
                "{}",
                lake.name
            );
            assert!((-30.0..=4_000.0).contains(&lake.level_m), "{}", lake.name);
        }
        let mangla = lakes.lake(named("Mangla"));
        assert!(mangla.replaces_lake_map);
        assert!(!lakes.lake(volta).replaces_lake_map);
    }

    #[test]
    fn the_shipped_reservoir_lakes_hold_guanting_reservoir_from_1954() {
        let lakes = shipped_reservoir_lakes();
        let (lat, lon) = (40.375, 115.775);
        assert_eq!(lakes.filled_at(lat, lon, CalendarYear(1950)), None);
        let (id, level_m) = lakes
            .filled_at(lat, lon, CalendarYear(1954))
            .expect("Guanting Reservoir filled in 1954");
        assert_eq!(lakes.lake(id).gdw_id, 5196);
        assert_eq!(level_m, 473.0);
        assert_eq!(
            lakes.filled_at(lat, lon, CalendarYear(1991)),
            Some((id, 473.0))
        );
    }

    #[test]
    fn reservoir_lakes_must_match_their_table() {
        let json = |rows: &str| format!(r#"{{"reservoirs": [{rows}]}}"#);
        let a = r#"{"gdw_id": 1, "name": "A", "fill_year": 1950, "level_m": 10.0}"#;
        let b = r#"{"gdw_id": 2, "name": "B", "fill_year": 1960, "level_m": -5.0}"#;
        let lakes = ReservoirLakes::parse(&tiny(), &json(&format!("{a}, {b}"))).unwrap();
        assert_eq!(
            lakes.filled_at(45.0, -135.0, CalendarYear(1950)),
            Some((1, 10.0))
        );
        assert_eq!(lakes.filled_at(45.0, 45.0, CalendarYear(1959)), None);
        assert_eq!(
            lakes.filled_at(45.0, 45.0, CalendarYear(1960)),
            Some((2, -5.0))
        );
        assert!(ReservoirLakes::parse(&tiny(), &json(a)).is_err());
        let wrong = b.replace("-5.0", "-4.0");
        assert!(ReservoirLakes::parse(&tiny(), &json(&format!("{a}, {wrong}"))).is_err());
    }

    /// Abu Simbel's new site stands on Lake Nasser's surveyed shore, its water a few hundred
    /// metres out, and the shore holds only for a lake at Nasser's level.
    #[test]
    fn the_reservoir_shores_hold_abu_simbel_above_lake_nasser() {
        use reservoir_shores::{LEVEL_TOL_M, shore_m};
        let (lat, lon) = (22.337467, 31.625537);
        let (d, weight) = shore_m(lat, lon, 171.0).expect("the Abu Simbel box");
        assert!((50.0..300.0).contains(&d), "{d} m inland");
        assert_eq!(weight, 1.0);
        let (d, _) = shore_m(lat - 12.0 / 3600.0, lon + 15.0 / 3600.0, 171.0).unwrap();
        assert!(d < -200.0, "{d} m out");
        assert!(shore_m(lat, lon, 171.0 + LEVEL_TOL_M + 1.0).is_none());
        assert!(shore_m(lat, lon - 1.0, 171.0).is_none());
        // Behind the High Dam: water upstream of its crest, its crest on land.
        let (d, _) = shore_m(23.96, 32.876, 171.0).expect("the High Dam box");
        assert!(d < 0.0, "{d}");
        assert!(shore_m(23.9709, 32.876, 171.0).unwrap().0 > 0.0);
    }

    /// The West Forebay stands on its dikes over the gorge of Churchill Falls: its bank holds in its
    /// water and beside it, and is gone at the falls, in the gorge and for a lake at another level.
    #[test]
    fn a_perched_reservoir_ends_at_its_bank() {
        use reservoir_shores::{perched_bank, shore_m};
        let level_m = 444.0;
        let (wet, falls, gorge) = ((53.60, -64.0), (53.5944, -64.3078), (53.53, -64.15));
        assert!(shore_m(wet.0, wet.1, level_m).unwrap().0 < 0.0);
        assert_eq!(perched_bank(wet.0, wet.1, level_m), Some(1.0));
        for (lat, lon) in [falls, gorge] {
            assert!(shore_m(lat, lon, level_m).unwrap().0 > 900.0);
            assert_eq!(perched_bank(lat, lon, level_m), Some(0.0));
        }
        assert_eq!(perched_bank(wet.0, wet.1, 420.0), None, "another level");
        assert_eq!(
            perched_bank(22.337467, 31.625537, 171.0),
            None,
            "Lake Nasser"
        );
        // Across the bank the share only falls, and by no more than a few hundredths in 20 m.
        let shares: Vec<f64> = (0..400)
            .filter_map(|k| perched_bank(53.60 + f64::from(k) * 0.0002, -64.0, level_m))
            .collect();
        assert!(shares.iter().any(|s| (0.2..0.8).contains(s)));
        assert!(shares.windows(2).all(|w| (w[0] - w[1]).abs() < 0.15));
    }

    /// The nodes the pass can make a reservoir's lake: every node centre on the outline, and
    /// only those (Three Gorges at the hydrology's recent lattice).
    #[test]
    fn a_reservoirs_outline_nodes_are_the_nodes_on_its_cells() {
        let lakes = shipped_reservoir_lakes();
        let lattice = CubeLattice { n: HYDRO_RECENT_N };
        let id = lakes.lakes().iter().position(|l| l.gdw_id == 316).unwrap() as u16 + 1;
        let nodes = lakes.outline_nodes(lattice, id);
        let on = |v: u32| {
            let (lat, lon) = geo_to_latlon(render_to_geo(lattice.dir(v)));
            lakes.reservoir_at(lat, lon) == Some(id)
        };
        assert!(!nodes.is_empty() && nodes.iter().all(|&v| on(v)));
        assert!(nodes.windows(2).all(|w| w[0] < w[1]));
        // Every node over the reservoir's span is found.
        let missed: Vec<u32> = (0..lattice.len())
            .filter(|&v| {
                let (lat, lon) = geo_to_latlon(render_to_geo(lattice.dir(v)));
                (29.0..31.5).contains(&lat) && (105.5..111.5).contains(&lon)
            })
            .filter(|&v| on(v) && nodes.binary_search(&v).is_err())
            .collect();
        assert!(missed.is_empty(), "{missed:?}");
        assert_eq!(shipped_outline_nodes(lattice, id), nodes.as_slice());
        assert!(shipped_outline_nodes(CubeLattice { n: 180 }, id).is_empty());
    }

    #[test]
    fn surveyed_walls_hold_back_the_lake_at_their_downstream_toes() {
        for (level, headwater, tailwater) in [
            (467., [34.09495, 72.69443], [34.09121, 72.69068]),
            (640., [11.212489, 35.095915], [11.21513, 35.08975]),
            (483.5, [-16.52302, 28.76006], [-16.52024, 28.76422]),
            (384., [47.95443, -118.98229], [47.95693, -118.98395]),
        ] {
            let signed =
                |[lat, lon]: [f64; 2]| reservoir_shores::shore_m(lat, lon, level).unwrap().0;
            assert!(signed(headwater) < -30., "{level} upstream");
            assert!(signed(tailwater) > 30., "{level} downstream");
        }
    }

    #[test]
    fn reservoir_shores_must_match_their_table() {
        let bytes = include_bytes!("../../../../data/hydrology/reservoir_shores.bin");
        assert!(reservoir_shores::parse(bytes, RESERVOIR_LAKES_JSON).is_ok());
        let swapped = RESERVOIR_LAKES_JSON
            .replace("\"abu-simbel\"", "\"x\"")
            .replace("\"aswan-high-dam\"", "\"abu-simbel\"")
            .replace("\"x\"", "\"aswan-high-dam\"");
        assert!(reservoir_shores::parse(bytes, &swapped).is_err());
    }

    #[test]
    fn the_shipped_reservoir_lakes_hold_hoa_binh_reservoir_from_1988() {
        let lakes = shipped_reservoir_lakes();
        let (lat, lon) = (21.025, 104.875);
        assert_eq!(lakes.filled_at(lat, lon, CalendarYear(1987)), None);
        let (id, level_m) = lakes
            .filled_at(lat, lon, CalendarYear(1988))
            .expect("Hòa Bình Reservoir filled in 1988");
        assert_eq!(lakes.lake(id).gdw_id, 5782);
        assert_eq!(level_m, 116.0);
        assert_eq!(
            lakes.filled_at(lat, lon, CalendarYear(2026)),
            Some((id, 116.0))
        );
    }
}
