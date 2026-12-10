//! The present-day lake map (rivers Task 8b, owner ruling 2026-11-25 "check against today"):
//! Natural Earth 1:10m lakes, reservoirs dropped, rasterised at cell centres onto a 3′
//! equirectangular grid. Surface elevations come from the cited lake table, the compact
//! HydroLAKES match table, or ETOPO for unmatched lakes. Only the resulting map is compiled in.
//!
//! The pass reads it through [`NodeSource::mapped_surface_m`](super::NodeSource), only where the
//! terrain is today's ([`NodeSource::data_lakes`](super::NodeSource)).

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

fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().expect("four bytes")))
        .ok_or_else(|| format!("truncated at byte {at}"))
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

impl LakeMap {
    /// Decodes a lake map file, checking its structure.
    pub fn parse(bytes: &[u8]) -> Result<LakeMap, String> {
        if bytes.get(..4) != Some(MAGIC.as_slice()) {
            return Err("not a lake map (bad magic)".into());
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(format!("lake map version {version}, expected {VERSION}"));
        }
        let (width, height, lakes) = (u32_at(bytes, 8)?, u32_at(bytes, 12)?, u32_at(bytes, 16)?);
        if width == 0 || width > 65_535 || height == 0 || lakes > 65_535 {
            return Err(format!("bad size {width} x {height}, {lakes} lakes"));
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
            return Err("row starts do not ascend from 0".into());
        }
        if bytes.len() != at + RUN_BYTES * n {
            return Err(format!(
                "{} bytes, expected {} for {n} runs",
                bytes.len(),
                at + RUN_BYTES * n
            ));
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
                    return Err(format!("bad run ({s}, {e}, {id}) in row {r}"));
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
/// Canal's opening in 1869). Each is found by a point inside it.
pub const CANAL_LAKES_JSON: &str = include_str!("../../../../data/hydrology/canal_lakes.json");

/// The fill year (CE) of lake map lake `id` if a canal filled it ([`CANAL_LAKES_JSON`]): before
/// it the basin is a past era's dry ground, as a reservoir before its dam.
pub fn canal_lake_year(id: u16) -> Option<i32> {
    #[derive(serde::Deserialize)]
    struct Table {
        lakes: Vec<Row>,
    }
    #[derive(serde::Deserialize)]
    struct Row {
        at: [f64; 2],
        fill_year: i32,
    }
    static LAKES: OnceLock<Vec<(u16, i32)>> = OnceLock::new();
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
    pub fn parse(bytes: &[u8]) -> Result<ReservoirMap, String> {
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
    pub fn year(&self, id: u16) -> Option<i32> {
        let year = self.0.level(id) as i32;
        (year > 0).then_some(year)
    }

    /// Whether reservoir `id` is yet to fill in the year `year_ce`: its dam is later, or its
    /// year is unknown (taken to postdate every past era).
    pub fn unfilled_in(&self, id: u16, year_ce: f64) -> bool {
        self.year(id).is_none_or(|y| f64::from(y) > year_ce)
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
pub(crate) mod reservoir_shores {
    use std::sync::OnceLock;

    use super::RESERVOIR_LAKES_JSON;
    use crate::hydrology::coastmask::harbours::{Harbour, parse_boxes};

    const MAGIC: &[u8; 4] = b"TFR1";
    const BYTES: &[u8] = include_bytes!("../../../../data/hydrology/reservoir_shores.bin");
    const _: () = assert!(BYTES.len() <= 64 * 1024, "the shore boxes stay small");
    /// How far (m) a lake's drawn level may stand from its reservoir's table level for the
    /// reservoir's shore to hold: the era's terrain shift moves it a little.
    pub(crate) const LEVEL_TOL_M: f32 = 5.0;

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
    }

    /// One box: its reservoir's id (1-based, as [`super::ReservoirLakes::reservoir_at`]) and
    /// level, and its shore.
    pub(crate) struct ShoreBox {
        pub reservoir: u16,
        pub level_m: f32,
        pub shore: Harbour,
    }

    /// The boxes with their reservoirs, checked against the table's ids in order.
    pub(crate) fn parse(bytes: &[u8], json: &str) -> Result<Vec<ShoreBox>, String> {
        let table: Table = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let want: Vec<(&str, u16, f32)> = table
            .reservoirs
            .iter()
            .enumerate()
            .flat_map(|(k, r)| {
                let id = u16::try_from(k + 1).expect("under 65,535 reservoirs");
                r.shores.iter().map(move |s| (s.id.as_str(), id, r.level_m))
            })
            .collect();
        let boxes = parse_boxes(bytes, MAGIC);
        let got: Vec<&str> = boxes.iter().map(|b| b.0.as_str()).collect();
        if got != want.iter().map(|w| w.0).collect::<Vec<_>>() {
            return Err(format!("shore boxes {got:?} against the table's {want:?}"));
        }
        Ok(boxes
            .into_iter()
            .zip(want)
            .map(|((_, shore), (_, reservoir, level_m))| ShoreBox {
                reservoir,
                level_m,
                shore,
            })
            .collect())
    }

    /// The shipped boxes, decoded on first use.
    pub(crate) fn all() -> &'static [ShoreBox] {
        static ALL: OnceLock<Vec<ShoreBox>> = OnceLock::new();
        ALL.get_or_init(|| {
            parse(BYTES, RESERVOIR_LAKES_JSON).expect("the shipped reservoir shores decode")
        })
    }

    /// Whether any box holds the point: a cheap test before a search for the lake.
    pub(crate) fn any_holds(lat: f64, lon: f64) -> bool {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all().iter().any(|b| b.shore.holds(lat, lon))
    }

    /// The reservoirs (id, level) whose boxes hold the point.
    pub(crate) fn holding(lat: f64, lon: f64) -> impl Iterator<Item = (u16, f32)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all()
            .iter()
            .filter(move |b| b.shore.holds(lat, lon))
            .map(|b| (b.reservoir, b.level_m))
    }

    /// The distance (m, positive on land) to the surveyed shore of a reservoir whose level
    /// stands within [`LEVEL_TOL_M`] of `level_m`, at a point one of its boxes holds, with the
    /// box's weight: 0 on its edge, 1 from the harbours' blend inside it on.
    pub(crate) fn shore_m(lat: f64, lon: f64, level_m: f32) -> Option<(f64, f64)> {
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
    fill_year: i32,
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
    pub fill_year: i32,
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
    pub fn parse(bytes: &[u8], json: &str) -> Result<ReservoirLakes, String> {
        let map = LakeMap::parse(bytes)?;
        let table: ReservoirTable = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if table.reservoirs.len() != map.lakes() {
            return Err(format!(
                "{} table entries for {} outlines",
                table.reservoirs.len(),
                map.lakes()
            ));
        }
        let lakes = table
            .reservoirs
            .into_iter()
            .enumerate()
            .map(|(k, r)| {
                let baked = map.levels[k];
                if baked != r.level_m {
                    return Err(format!("{}: level {} baked as {baked}", r.name, r.level_m));
                }
                Ok(ReservoirLake {
                    gdw_id: r.gdw_id,
                    name: r.name,
                    fill_year: r.fill_year,
                    level_m: r.level_m,
                    replaces_lake_map: r.replaces_lake_map,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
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

    /// The reservoir holding water at (lat, lon) in the year `year_ce`: its id and level, if
    /// one holds the cell and has filled by then.
    pub fn filled_at(&self, lat: f64, lon: f64, year_ce: f64) -> Option<(u16, f32)> {
        let id = self.reservoir_at(lat, lon)?;
        let lake = self.lake(id);
        (f64::from(lake.fill_year) <= year_ce).then_some((id, lake.level_m))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_great_bitter_lake_fills_with_the_suez_canal() {
        let map = shipped_lake_map();
        let bitter = map
            .lake_at(30.33, 32.38)
            .expect("the Great Bitter Lake is mapped");
        assert_eq!(canal_lake_year(bitter), Some(1869));
        let victoria = map.lake_at(-1.0, 33.0).expect("Lake Victoria is mapped");
        assert_eq!(canal_lake_year(victoria), None);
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
        assert_eq!(map.year(powell), Some(1966));
        assert!(map.unfilled_in(powell, 2026.0 - 2000.0));
        assert!(!map.unfilled_in(powell, 1966.0));
        assert_eq!(map.year(at(9.2, -79.9)), Some(1913));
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
        assert!(LakeMap::parse(&bad).unwrap_err().contains("bad run"));
        let mut bad = good;
        let second_start = bad.len() - 6 - 6;
        bad[second_start] = 0;
        assert!(LakeMap::parse(&bad).unwrap_err().contains("bad run"));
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
            .filled_at(22.5, 31.8, 1991.0)
            .expect("Lake Nasser in 1991");
        let nasser = lakes.lake(id);
        assert_eq!((nasser.name.as_str(), nasser.gdw_id), ("Lake Nasser", 59));
        assert_eq!(level, 171.0);
        assert_eq!(lakes.filled_at(23.5, 32.8, 2026.0).map(|l| l.0), Some(id));
        // Not before the dam; not below it at Aswan.
        assert_eq!(lakes.filled_at(22.5, 31.8, 1929.0), None);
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
            assert!(lake.fill_year <= 2026, "{}", lake.name);
        }
        // Lake Volta's water at its heart, from 1965.
        assert_eq!(
            lakes.filled_at(7.375, 0.225, 1991.0).map(|l| l.0),
            Some(volta)
        );
        assert_eq!(lakes.filled_at(7.375, 0.225, 1929.0), None);
        let mut ids: Vec<u32> = lakes.lakes().iter().map(|l| l.gdw_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), lakes.lakes().len(), "a GDW id listed twice");
        for lake in lakes.lakes() {
            assert!((1800..=2026).contains(&lake.fill_year), "{}", lake.name);
            assert!((-30.0..=4_000.0).contains(&lake.level_m), "{}", lake.name);
        }
        let mangla = lakes.lake(named("Mangla"));
        assert!(mangla.replaces_lake_map);
        assert!(!lakes.lake(volta).replaces_lake_map);
    }

    #[test]
    fn reservoir_lakes_must_match_their_table() {
        let json = |rows: &str| format!(r#"{{"reservoirs": [{rows}]}}"#);
        let a = r#"{"gdw_id": 1, "name": "A", "fill_year": 1950, "level_m": 10.0}"#;
        let b = r#"{"gdw_id": 2, "name": "B", "fill_year": 1960, "level_m": -5.0}"#;
        let lakes = ReservoirLakes::parse(&tiny(), &json(&format!("{a}, {b}"))).unwrap();
        assert_eq!(lakes.filled_at(45.0, -135.0, 1950.0), Some((1, 10.0)));
        assert_eq!(lakes.filled_at(45.0, 45.0, 1959.0), None);
        assert_eq!(lakes.filled_at(45.0, 45.0, 1960.0), Some((2, -5.0)));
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
    fn reservoir_shores_must_match_their_table() {
        let bytes = include_bytes!("../../../../data/hydrology/reservoir_shores.bin");
        assert!(reservoir_shores::parse(bytes, RESERVOIR_LAKES_JSON).is_ok());
        let swapped = RESERVOIR_LAKES_JSON
            .replace("\"abu-simbel\"", "\"x\"")
            .replace("\"aswan-high-dam\"", "\"abu-simbel\"")
            .replace("\"x\"", "\"aswan-high-dam\"");
        assert!(reservoir_shores::parse(bytes, &swapped).is_err());
    }
}
