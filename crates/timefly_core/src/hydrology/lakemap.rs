//! The present-day lake map (rivers Task 8b, owner ruling 2026-11-25 "check against today"):
//! Natural Earth 1:10m lakes, reservoirs dropped, rasterised at cell centres onto a 3′
//! equirectangular grid. Surface elevations come from the cited lake table, the compact
//! HydroLAKES match table, or ETOPO for unmatched lakes. Only the resulting map is compiled in.
//!
//! The pass reads it through [`NodeSource::mapped_surface_m`](super::NodeSource), only where the
//! terrain is today's ([`NodeSource::data_lakes`](super::NodeSource)).

use std::sync::OnceLock;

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
    use std::collections::HashMap;
    use std::sync::OnceLock;

    use super::RESERVOIR_LAKES_JSON;
    use crate::hydrology::coastmask::harbours::{Harbour, parse_boxes};

    const MAGIC: &[u8; 4] = b"TFR1";
    const BYTES: &[u8] = include_bytes!("../../../../data/hydrology/reservoir_shores.bin");
    /// The landmark boxes from GLO-30 and one box from the GDW outline at each generated dam
    /// wall (Task 21, ~4 KB each).
    const _: () = assert!(BYTES.len() <= 2 * 1024 * 1024, "the shore boxes stay small");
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
        /// How far (m) inside its edge the box takes over entirely; the harbours' blend when
        /// absent. The boxes at generated walls blend in over 250 m, so the wall's own valley
        /// a few hundred metres below it keeps the coarse terrain.
        #[serde(default)]
        blend_m: Option<f64>,
        /// A generated dam wall in the box: [lat, lon, yaw, length]; the reservoir lies at yaw
        /// + 90°.
        #[serde(default)]
        wall: Option<[f64; 4]>,
    }

    /// A generated dam wall in a shore box: the box's land below it holds no lake ([`below_wall`]).
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub(crate) struct Wall {
        lat: f64,
        lon: f64,
        /// The reservoir's direction (east, north), a unit vector.
        up: (f64, f64),
    }

    impl Wall {
        fn new([lat, lon, yaw_deg, _length_m]: [f64; 4]) -> Self {
            let up = (yaw_deg + 90.0).to_radians();
            Self {
                lat,
                lon,
                up: (up.sin(), up.cos()),
            }
        }

        /// Whether a point (longitude in [-180, 180)) lies on the wall's downstream side.
        fn below(&self, lat: f64, lon: f64) -> bool {
            let north = lat - self.lat;
            let east = (lon - self.lon) * self.lat.to_radians().cos();
            east * self.up.0 + north * self.up.1 < 0.0
        }
    }
    /// One box: its reservoir's level, its distances and its wall, if any.
    pub(crate) type ShoreBox = (f32, Harbour, Option<Wall>);

    /// The boxes with their reservoir's level, checked against the table's ids in order.
    pub(crate) fn parse(bytes: &[u8], json: &str) -> Result<Vec<ShoreBox>, String> {
        let table: Table = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let want: Vec<(&Shore, f32)> = table
            .reservoirs
            .iter()
            .flat_map(|r| r.shores.iter().map(move |s| (s, r.level_m)))
            .collect();
        let boxes = parse_boxes(bytes, MAGIC);
        let got: Vec<&str> = boxes.iter().map(|b| b.0.as_str()).collect();
        if got != want.iter().map(|w| w.0.id.as_str()).collect::<Vec<_>>() {
            let want: Vec<&str> = want.iter().map(|w| w.0.id.as_str()).collect();
            return Err(format!("shore boxes {got:?} against the table's {want:?}"));
        }
        if let Some((s, _)) = want
            .iter()
            .find(|(s, _)| s.blend_m.is_some_and(|m| m.is_nan() || m <= 0.0))
        {
            return Err(format!("shore box {}: blend {:?}", s.id, s.blend_m));
        }
        Ok(boxes
            .into_iter()
            .zip(want)
            .map(|((_, h), (s, level))| {
                let h = match s.blend_m {
                    Some(m) => h.with_blend_m(m),
                    None => h,
                };
                (level, h, s.wall.map(Wall::new))
            })
            .collect())
    }

    /// The boxes, with the boxes touching each whole-degree cell.
    pub(crate) struct Shores {
        boxes: Vec<ShoreBox>,
        cells: HashMap<(i32, i32), Vec<u32>>,
    }

    impl Shores {
        fn new(boxes: Vec<ShoreBox>) -> Self {
            let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
            for (k, (_, h, _)) in boxes.iter().enumerate() {
                let [w, s, e, n] = h.bounds();
                for lat in s.floor() as i32..=n.floor() as i32 {
                    for lon in w.floor() as i32..=e.floor() as i32 {
                        cells.entry((lat, lon)).or_default().push(k as u32);
                    }
                }
            }
            Self { boxes, cells }
        }

        /// The boxes that may hold a point (longitude in [-180, 180)), in the table's order.
        fn near(&self, lat: f64, lon: f64) -> impl Iterator<Item = &ShoreBox> {
            let ks = self.cells.get(&(lat.floor() as i32, lon.floor() as i32));
            ks.into_iter().flatten().map(|&k| &self.boxes[k as usize])
        }
    }

    /// The shipped boxes, decoded on first use.
    pub(crate) fn all() -> &'static Shores {
        static ALL: OnceLock<Shores> = OnceLock::new();
        ALL.get_or_init(|| {
            Shores::new(
                parse(BYTES, RESERVOIR_LAKES_JSON).expect("the shipped reservoir shores decode"),
            )
        })
    }

    /// Whether any box holds the point: a cheap test before a search for the lake.
    pub(crate) fn any_holds(lat: f64, lon: f64) -> bool {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all().near(lat, lon).any(|(_, h, _)| h.holds(lat, lon))
    }

    /// The distance (m, positive on land) to the surveyed shore of a reservoir whose level
    /// stands within [`LEVEL_TOL_M`] of `level_m`, at a point one of its boxes holds, with the
    /// box's weight: 0 on its edge, 1 from the box's blend inside it on.
    pub(crate) fn shore_m(lat: f64, lon: f64, level_m: f32) -> Option<(f64, f64)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all().near(lat, lon).find_map(|(level, h, _)| {
            ((level - level_m).abs() <= LEVEL_TOL_M && h.holds(lat, lon))
                .then(|| h.at(lat, lon))
                .flatten()
        })
    }

    /// The weight of a box whose wall the point lies below, where the box holds land there and
    /// its reservoir stands within [`LEVEL_TOL_M`] of `level_m`: the lake's coarse footprint
    /// straddles the dam, and Itaipu's lake ran 4 to 5 km on past its wall (Task 21 round 2).
    pub(crate) fn below_wall(lat: f64, lon: f64, level_m: f32) -> Option<f64> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        all().near(lat, lon).find_map(|(level, h, wall)| {
            let wall = wall.as_ref()?;
            if (level - level_m).abs() > LEVEL_TOL_M || !h.holds(lat, lon) {
                return None;
            }
            let (d, weight) = h.at(lat, lon)?;
            (d >= 0.0 && wall.below(lat, lon)).then_some(weight)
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

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn every_generated_wall_has_a_shore_box_with_water_above_it() {
        use reservoir_shores::{below_wall, shore_m};
        let walls: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/landmarks/dam_walls.json"))
                .unwrap();
        let lakes = shipped_reservoir_lakes();
        let level = |id: u64| {
            lakes
                .lakes()
                .iter()
                .find(|l| u64::from(l.gdw_id) == id)
                .expect("every wall's reservoir is listed")
                .level_m
        };
        let walls = walls["walls"].as_array().unwrap();
        let (mut watered, mut dry_below) = (0, 0);
        for w in walls {
            let (lat, lon) = (
                w["anchor"][0].as_f64().unwrap(),
                w["anchor"][1].as_f64().unwrap(),
            );
            let level_m = level(w["gdw_id"].as_u64().unwrap());
            let (_, weight) = shore_m(lat, lon, level_m).expect("a box at every wall");
            assert!(weight > 0.9, "{}: weight {weight} at the wall", w["dam"]);
            // The water's side (yaw + 90°) holds surveyed water within 1.5 km.
            let up = (w["yaw_deg"].as_f64().unwrap() + 90.0).to_radians();
            let m = 111_195.0;
            let found = (0..=30).any(|t| {
                (-6..=6).any(|o| {
                    let (t, o) = (f64::from(t) * 50.0, f64::from(o) * 50.0);
                    let (east, north) = (up.sin() * t + up.cos() * o, up.cos() * t - up.sin() * o);
                    let at = (lat + north / m, lon + east / (m * lat.to_radians().cos()));
                    shore_m(at.0, at.1, level_m).is_some_and(|(d, _)| d < 0.0)
                })
            });
            watered += usize::from(found);
            // A kilometre below the wall the box holds land, and no lake; above it, none of that.
            let at = |k: f64| {
                let (north, east) = (k * up.cos() / m, k * up.sin() / m);
                (lat + north, lon + east / lat.to_radians().cos())
            };
            let (b_lat, b_lon) = at(-1000.0);
            if below_wall(b_lat, b_lon, level_m).is_some_and(|w| w > 0.5) {
                dry_below += 1;
            }
            let (a_lat, a_lon) = at(1000.0);
            assert!(below_wall(a_lat, a_lon, level_m).is_none(), "{}", w["dam"]);
        }
        assert!(
            dry_below + 5 >= walls.len(),
            "{dry_below} of {} walls",
            walls.len()
        );
        assert!(
            watered + 2 >= walls.len(),
            "{watered} of {} walls",
            walls.len()
        );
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
