//! Where forests stood at the 1991 and Present stops, and what kind of trees they held: the tree
//! cover and its needleleaved and deciduous shares, from `data/vegetation/forests.bin`
//! (`packaging/bake_forests.py`: ESA CCI Land Cover's plant functional type maps of 1992 and
//! 2020, on 60″ cells).
//!
//! The generator reads the map at each texel of a Holocene region ([`texel`]) and keeps it in
//! the forest field ([`Field::forest`](crate::region::grid::Field::forest)):
//!
//! - At a stop the map was made for ([`map_for`]: 1991 reads 1992, Present reads 2020) the
//!   texel carries the map's tree cover ([`FOREST_COVER`]). The land-use pass then fits HYDE's
//!   fields round the mapped forest and clears the rest of a forest biome to the map's cover
//!   (`worldgen::generate::landuse::fit_to_forest`), so trees and the painted canopy stand where
//!   the satellites saw them.
//! - At every Holocene stop the texel carries the kind of trees of the 1992 forest where that
//!   map has one ([`FOREST_KIND`]): conifers or broadleaf trees, evergreen or deciduous. The
//!   kind of a forest follows its climate and soil more than its clearing, so a forest that
//!   stood in 1776 gets the mix its surviving stand shows. Plant placement shares a biome's
//!   trees out by it, and the terrain paints the canopy's colour by it.
//!
//! The maps are © ESA Climate Change Initiative - Land Cover led by UCLouvain (2017).

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use crate::deep_time::{CalendarYear, YearsBp};
use crate::region::biome::BiomeClass;
use crate::vegetation::params::tree_per_ha;

/// The file's magic: "Time Fly forests", version 1.
const MAGIC: &[u8; 4] = b"TFF1";
/// A full cover's level (the bake's `LEVELS`): level `l` is a tree cover of `(l / 15)²`.
pub const LEVELS: u8 = 15;
/// The shares' steps (the bake's `SHARE_STEPS`).
pub const SHARE_STEPS: u8 = 3;
/// The forest texel's flags byte: the texel carries its stop's mapped tree cover.
pub const FOREST_COVER: u8 = 1;
/// The forest texel's flags byte: the texel carries the 1992 forest's kind of trees.
pub const FOREST_KIND: u8 = 2;
/// The flags byte's bits the flags take; the bits above hold the trees' height
/// ([`texel_height_m`]).
pub const FOREST_FLAG_BITS: u8 = FOREST_COVER | FOREST_KIND;
/// The flags byte's trees' height ([`super::tree_heights`]): whole metres from this bit up, 0
/// where unknown, up to [`FOREST_HEIGHT_MAX_M`].
pub const FOREST_HEIGHT_SHIFT: u8 = 2;
pub const FOREST_HEIGHT_MAX_M: f32 = (u8::MAX >> FOREST_HEIGHT_SHIFT) as f32;
/// The forest texel's bytes: tree cover, needleleaved share, deciduous share (each 0..1 as
/// `round(x × 255)`) and the flags, with the trees' height above them.
pub const FOREST_TEXEL_COVER: usize = 0;
pub const FOREST_TEXEL_NEEDLE: usize = 1;
pub const FOREST_TEXEL_DECIDUOUS: usize = 2;
pub const FOREST_TEXEL_FLAGS: usize = 3;
pub use crate::region::grid::FOREST_NONE;
/// Forests' kinds are drawn back to this age (years): the Holocene, whose climates the present
/// forests' kinds follow.
pub const FOREST_MAX_AGE_Y: f64 = 11_700.0;
/// The tree cover below which the 1992 map's kind is not borrowed: a few scattered trees say
/// little about the forest the climate would grow there.
pub const KIND_MIN_COVER: f64 = 0.05;
/// The tree cover of a closed forest: where the map shows this much or more, a forest biome
/// grows its full density of trees and the paint closes its canopy (`landuse::fit_to_forest`).
pub const CLOSED_COVER: f64 = 0.6;
/// A stop stands in a map's forests when the map was made within this many years of it.
pub const MAP_REACH_Y: f64 = 15.0;
/// The land-use maps' cell (degrees): HYDE's, over whose cells [`OpenMeans`] averages the
/// map's open ground.
pub const LANDUSE_CELL_DEG: f64 = 0.25;

/// Biomes growing at least this many trees per hectare ([`tree_per_ha`]) are forest biomes: the
/// map's open ground there is cleared of the trees and canopy the climate would grow.
pub const FOREST_BIOME_PER_HA: f32 = 80.0;

/// Whether the climate's trees in `biome` make a forest (module docs): where the map shows open
/// ground in one, the land use clears it.
pub fn forest_biome(biome: BiomeClass) -> bool {
    tree_per_ha(biome) >= FOREST_BIOME_PER_HA
}

/// The share of a place's ground out of the forest, where the map shows `cover` of it under
/// trees: none at a closed forest's [`CLOSED_COVER`] or more.
pub fn open_share(cover: f64) -> f64 {
    1.0 - (cover / CLOSED_COVER).clamp(0.0, 1.0)
}

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("vegetation/forests.bin")
}

struct Tile {
    packed: &'static [u8],
    /// Each year's cells in turn, rows south to north: inflated at the tile's first lookup.
    cells: OnceLock<Vec<u8>>,
}

struct Map {
    /// Cells per degree.
    per_deg: usize,
    /// The maps' calendar years, oldest first.
    years: Vec<CalendarYear>,
    tiles: HashMap<(i16, i16), Tile>,
}

fn parse(bytes: &'static [u8]) -> Map {
    assert_eq!(&bytes[..4], MAGIC, "the forest map's magic");
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let i32_at = |at: usize| i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let i16_at = |at: usize| i16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let cell_arcsec = u32_at(4);
    assert!(
        cell_arcsec > 0 && 3600 % cell_arcsec == 0,
        "forest cell {cell_arcsec}″"
    );
    let year_count = u32_at(8);
    let years: Vec<CalendarYear> = (0..year_count)
        .map(|k| CalendarYear(i32_at(12 + 4 * k)))
        .collect();
    let mut at = 12 + 4 * year_count;
    let count = u32_at(at);
    at += 4;
    let mut tiles = HashMap::with_capacity(count);
    for _ in 0..count {
        let (south, west, len) = (i16_at(at), i16_at(at + 2), u32_at(at + 4));
        at += 8;
        tiles.insert(
            (south, west),
            Tile {
                packed: &bytes[at..at + len],
                cells: OnceLock::new(),
            },
        );
        at += len;
    }
    assert_eq!(at, bytes.len(), "the forest map's length");
    Map {
        per_deg: 3600 / cell_arcsec,
        years,
        tiles,
    }
}

fn map() -> &'static Map {
    static MAP: OnceLock<Map> = OnceLock::new();
    MAP.get_or_init(|| parse(bytes()))
}

/// One place's forest: the tree cover (0..1) and the needleleaved and deciduous shares of its
/// trees (0..1, 0 where there are none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Forest {
    pub cover: f64,
    pub needle: f64,
    pub deciduous: f64,
}

impl Forest {
    /// A cell byte's forest (the bake's layout).
    fn of_byte(byte: u8) -> Forest {
        let level = f64::from(byte >> 4) / f64::from(LEVELS);
        let share = |bits: u8| f64::from(bits & 3) / f64::from(SHARE_STEPS);
        Forest {
            cover: level * level,
            needle: share(byte >> 2),
            deciduous: share(byte),
        }
    }

    /// The share of its trees that are deciduous needleleaved trees (larch), as far as the two
    /// shares tell: the deciduous trees are counted broadleaved first, since deciduous conifers
    /// are rare outside Siberia's larch taiga.
    pub fn larch(&self) -> f64 {
        (self.deciduous - (1.0 - self.needle)).clamp(0.0, self.needle)
    }
}

impl Map {
    /// The byte of global cell `(i, j)` in map `year` (index into `years`): `i` eastward from
    /// −180°, `j` northward from −90°.
    fn byte(&self, year: usize, i: i64, j: i64) -> u8 {
        let n = self.per_deg as i64;
        let i = i.rem_euclid(360 * n);
        if !(0..180 * n).contains(&j) {
            return 0;
        }
        let key = (
            (j.div_euclid(n) - 90) as i16,
            (i.div_euclid(n) - 180) as i16,
        );
        let Some(tile) = self.tiles.get(&key) else {
            return 0;
        };
        let per_year = self.per_deg * self.per_deg;
        let cells = tile.cells.get_or_init(|| {
            let mut out = Vec::with_capacity(per_year * self.years.len());
            ruzstd::decoding::StreamingDecoder::new(tile.packed)
                .expect("forest zstd")
                .read_to_end(&mut out)
                .expect("forest zstd");
            assert_eq!(out.len(), per_year * self.years.len(), "forest tile size");
            out
        });
        cells[year * per_year + (j.rem_euclid(n) * n + i.rem_euclid(n)) as usize]
    }

    /// The forest at a point, bilinear between the four cells round it. The shares are
    /// weighted by each cell's cover, so a forest's edge keeps its kind of trees.
    fn at(&self, year: usize, lat: f64, lon: f64) -> Forest {
        let n = self.per_deg as f64;
        let x = (lon + 180.0) * n - 0.5;
        let y = (lat + 90.0) * n - 0.5;
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let (mut cover, mut needle, mut deciduous) = (0.0, 0.0, 0.0);
        for (di, dj, w) in [
            (0, 0, (1.0 - fx) * (1.0 - fy)),
            (1, 0, fx * (1.0 - fy)),
            (0, 1, (1.0 - fx) * fy),
            (1, 1, fx * fy),
        ] {
            let f = Forest::of_byte(self.byte(year, i + di, j + dj));
            cover += w * f.cover;
            needle += w * f.cover * f.needle;
            deciduous += w * f.cover * f.deciduous;
        }
        if cover <= 0.0 {
            return Forest::default();
        }
        Forest {
            cover,
            needle: needle / cover,
            deciduous: deciduous / cover,
        }
    }

    fn year_index(&self, year: CalendarYear) -> usize {
        self.years
            .iter()
            .position(|&y| y == year)
            .unwrap_or_else(|| panic!("no forest map of {year:?}"))
    }
}

/// The mean [`open_share`] of one map's cells over each land-use cell ([`LANDUSE_CELL_DEG`]),
/// found as the cells are first read, and read bilinearly between the cells' centres as HYDE's
/// shares are, so a texel's share of its cell's open ground varies smoothly.
#[derive(Clone, Debug)]
pub struct OpenMeans {
    year: usize,
    cells: HashMap<(i64, i64), f64>,
}

impl OpenMeans {
    /// The means of map `year` (one of [`map_years`]).
    pub fn new(year: CalendarYear) -> OpenMeans {
        OpenMeans {
            year: map().year_index(year),
            cells: HashMap::new(),
        }
    }

    /// The mean open share of land-use cell `(i, j)`: `i` eastward from −180°, `j` northward
    /// from −90°.
    fn cell(&mut self, i: i64, j: i64) -> f64 {
        let year = self.year;
        *self.cells.entry((i, j)).or_insert_with(|| {
            let m = map();
            let n = (m.per_deg as f64 * LANDUSE_CELL_DEG).round() as i64;
            let mut sum = 0.0;
            for dj in 0..n {
                for di in 0..n {
                    let byte = m.byte(year, i * n + di, j * n + dj);
                    sum += open_share(Forest::of_byte(byte).cover);
                }
            }
            sum / (n * n) as f64
        })
    }

    /// The mean open share round a latitude and longitude (degrees).
    pub fn at(&mut self, lat: f64, lon: f64) -> f64 {
        let x = (lon + 180.0) / LANDUSE_CELL_DEG - 0.5;
        let y = (lat + 90.0) / LANDUSE_CELL_DEG - 0.5;
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let wrap = (360.0 / LANDUSE_CELL_DEG) as i64;
        let mut cell = |di: i64, dj: i64| self.cell((i + di).rem_euclid(wrap), j + dj);
        let (a, b, c, d) = (cell(0, 0), cell(1, 0), cell(0, 1), cell(1, 1));
        (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy
    }
}

/// The calendar years the maps were made for, oldest first.
pub fn map_years() -> &'static [CalendarYear] {
    &map().years
}

/// The forest of map `year` (one of [`map_years`]) at a latitude and longitude (degrees).
pub fn at(year: CalendarYear, lat: f64, lon: f64) -> Forest {
    let m = map();
    m.at(m.year_index(year), lat, lon)
}

/// The map whose forests a stop at `age` stands in: the nearest in time, if it was made within
/// [`MAP_REACH_Y`] of the stop (1991 reads 1992, Present reads 2020), else none.
pub fn map_for(age: YearsBp) -> Option<CalendarYear> {
    let year = age.calendar_year();
    let gap = |y: CalendarYear| (f64::from(y.get()) - year).abs();
    map_years()
        .iter()
        .copied()
        .min_by(|a, b| gap(*a).total_cmp(&gap(*b)))
        .filter(|&y| gap(y) <= MAP_REACH_Y)
}

/// A forest texel's bytes (module docs) at a Holocene region's texel at `age`, at a present-day
/// latitude and longitude, with the trees' height ([`super::tree_heights`]) above the flags:
/// [`FOREST_NONE`] before the Holocene ([`FOREST_MAX_AGE_Y`]).
pub fn texel(age: YearsBp, lat: f64, lon: f64) -> [u8; 4] {
    if age.0 > FOREST_MAX_AGE_Y {
        return FOREST_NONE;
    }
    let byte = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    let oldest = map_years()[0];
    let kind = at(oldest, lat, lon);
    let (mut out, mut flags) = (FOREST_NONE, 0);
    if kind.cover >= KIND_MIN_COVER {
        out[FOREST_TEXEL_NEEDLE] = byte(kind.needle);
        out[FOREST_TEXEL_DECIDUOUS] = byte(kind.deciduous);
        flags |= FOREST_KIND;
    }
    if let Some(year) = map_for(age) {
        let now = at(year, lat, lon);
        out[FOREST_TEXEL_COVER] = byte(now.cover);
        flags |= FOREST_COVER;
        // The stop's own map's kind where it has a forest.
        if now.cover >= KIND_MIN_COVER {
            out[FOREST_TEXEL_NEEDLE] = byte(now.needle);
            out[FOREST_TEXEL_DECIDUOUS] = byte(now.deciduous);
            flags |= FOREST_KIND;
        }
    }
    let height = super::tree_heights::at(lat, lon)
        .map_or(0, |h| h.round().clamp(1.0, FOREST_HEIGHT_MAX_M) as u8);
    out[FOREST_TEXEL_FLAGS] = flags | height << FOREST_HEIGHT_SHIFT;
    out
}

/// A forest texel's trees' height (m), where the height map knows it.
pub fn texel_height_m(t: [u8; 4]) -> Option<f32> {
    let height = t[FOREST_TEXEL_FLAGS] >> FOREST_HEIGHT_SHIFT;
    (height > 0).then_some(f32::from(height))
}

/// A forest texel's forest and flags (without the height): `(forest, flags)`.
pub fn of_texel(t: [u8; 4]) -> (Forest, u8) {
    let share = |b: u8| f64::from(b) / 255.0;
    (
        Forest {
            cover: share(t[FOREST_TEXEL_COVER]),
            needle: share(t[FOREST_TEXEL_NEEDLE]),
            deciduous: share(t[FOREST_TEXEL_DECIDUOUS]),
        },
        t[FOREST_TEXEL_FLAGS] & FOREST_FLAG_BITS,
    )
}

#[cfg(test)]
mod tests;
