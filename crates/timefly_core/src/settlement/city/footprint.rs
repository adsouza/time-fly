//! City footprints: the ground occupied by a dated town or a city meeting its era's
//! population threshold ([`city_fabric_min_people`]), and that ground written into the
//! region's land use as built over.
//!
//! - **Atlas maps.** At the 1929 stop, surveyed cities use their historical extent and
//!   block statistics ([`crate::settlement::atlas`]). Local surveys keep priority on shared ground.
//!   Nanjing at the 1950 stop, and Toronto from 1900 to 1950, take the extents traced from maps of
//!   their time (`traced_extents.json`).
//! - **Area from people.** A city covers its people ([`crate::settlement::recorded`]) at its style's density
//!   ([`density_per_ha`]): about 200 people a hectare in a medieval European town, 150 in a
//!   Chinese walled capital with its gardens and open ground, 250 in an Islamic town, 120 in an
//!   industrial city. Tuned on the known walled areas: Beijing's Ming walls held about 62 km² and a
//!   million people, Rome's Aurelian walls and Constantinople's Theodosian walls about 14 km² each.
//!   A Chinese or Korean city in a traced wall packs closer once its people no longer fit
//!   ([`packed_per_ha`]): it filled the wall before it spread over the fields outside.
//! - **Shape from the ground.** The footprint is a grid of [`CELL_M`] cells in the city's own
//!   tangent frame (east and north at its recorded point), so every region lays the same cells.
//!   It grows from the centre outward, cheapest first ([`grow`]): over dry ground it costs the
//!   distance; along a shore or bank it costs less ([`BANK_FACTOR`], so cities string along their
//!   water); steep ground costs more, and water costs [`WATER_FACTOR`] a cell and is never built
//!   (the main streets cross a river on bridges, so the city takes both banks). A slow noise
//!   ([`EDGE_NOISE`]) makes the edge ragged. It stops once it holds the city's area.
//! - **Documented sites** ([`crate::settlement::documented`]) standing at the age keep their own layout: a
//!   recorded city at one of them ([`DOCUMENTED_SAME_M`]) lays no footprint.
//! - **Planned capitals** of the walled-ward style ([`Style::Wards`]) take a rectangle square to
//!   the compass instead, [`WARDS_ASPECT`] times wider east to west than north to south, its dry
//!   cells built.
//! - **Coreness**: each cell keeps how near the core it lies (255 at the centre, falling to 1 at
//!   the edge), which later steps read for the number of houses, their height and the streets'
//!   grain. Here a crossing costs only the walk to a bridge or ferry ([`CROSSING_FACTOR`]), so
//!   the bank across from the centre (Southwark from the City of London) is no outskirt.
//! - **Land use** ([`paint_landuse`]): each inner texel takes the share of its area the cells
//!   cover as cleared, and as built times the city's roof fill ([`CityFootprint::roof_fill`]: a
//!   thinly settled city paints thin roofs), and loses that share of its cropland and pasture, so
//!   fields no longer show between the houses. At the present-day stops the ground a city encloses
//!   (its parks and open ground, which GHSL leaves unbuilt) keeps no farmland
//!   ([`enclosed_farms`]) and only the built share and clearing its cells give it, so HYDE's
//!   metro-wide built share doesn't roof it over, and no lattice village lays its fields there
//!   ([`encloses`]).
//!
//! Like a layout, a footprint is a function of the city, the age and the drawn ground, so
//! overlapping regions agree to their ground's interpolation.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;
use std::sync::Arc;

use futures_lite::future::block_on;

use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::frame::{FrameBasis, RegionFrame};
use crate::region::grid::{
    Field, LANDUSE_BUILT, LANDUSE_CLEARING, LANDUSE_CROPLAND, LANDUSE_PASTURE, LANDUSE_UNKNOWN,
    RegionGrid, decode_landuse_share, encode_landuse_share,
};
use crate::settlement::params::city_fabric_min_people;
use crate::settlement::recorded::{RecordedCity, cities_near};
use crate::settlement::sites::seed_unit_at;
use crate::settlement::styles::style_at;
use crate::settlement::{Style, Tier};
use crate::terrain::{blended_height_m, water_stands_over};
use crate::work::Checkpoint;

/// A footprint cell's side (m): a hectare.
pub const CELL_M: f64 = 100.0;
/// The most cells a footprint grows to; bigger cities take bigger cells ([`cell_m_for`]).
pub const MAX_CELLS: usize = 10_000;
/// Footprints are laid before this year (CE); the modern stops will take theirs from GHSL's
/// built-up surface (plan step 7), and until then keep the land use HYDE gives them.
pub const FOOTPRINTS_UNTIL_CE: YearCe = crate::landuse::BUILT_HELD_UNTIL_CE;
/// A cell is water where the drawn surface stands this far (m) over the ground.
const WET_M: f32 = 0.05;
/// Ground steeper than this takes houses only at a cost.
pub const MAX_BUILT_SLOPE: f32 = 0.08;
/// The slope is read over this baseline (m) either side of a cell's centre.
const SLOPE_BASELINE_M: f64 = 50.0;
/// Each unit of slope beyond [`MAX_BUILT_SLOPE`] multiplies a step's cost by this much more.
const SLOPE_COST: f64 = 25.0;
/// Crossing a water cell costs this many times a dry one (bridges, ferries).
pub const WATER_FACTOR: f64 = 25.0;
/// What a cell of water costs a step instead when it's asked how near the core a cell lies: a
/// little more than its width, for the way round by the bridge or the ferry.
const CROSSING_FACTOR: f64 = 3.0;
/// Dry ground within [`BANK_REACH_M`] of water costs this share of the distance.
pub const BANK_FACTOR: f64 = 0.55;
const BANK_REACH_M: f64 = 500.0;
/// The edge noise's strength (a step costs between `1 − n` and `1 + n` of its distance) and its
/// cell (m).
pub const EDGE_NOISE: f64 = 0.35;
const EDGE_NOISE_CELL_M: f64 = 700.0;
/// Planned capitals' rectangles are this many times wider (east–west) than deep.
pub const WARDS_ASPECT: f64 = 1.2;
/// Growth cost inside a traced wall, and of a step out through it, against open ground
/// (`settlement::walls::traced_interior`).
pub const INSIDE_WALL_FACTOR: f64 = 0.1;
pub const LEAVE_WALL_FACTOR: f64 = 30.0;
/// The growth looks no farther (m) than this from the centre.
pub const MAX_REACH_M: f64 = 25_000.0;
/// Cities whose centre lies this far (m) outside the inner square still lay their footprint.
const OUTSIDE_REACH_M: f64 = 15_000.0;
const NOISE_SALT: u32 = 0xC17F_0071;

/// People a hectare at a city's style (module docs).
pub fn density_per_ha(style: Style) -> f64 {
    match style {
        Style::Medina | Style::Tell | Style::Packed => 250.0,
        Style::TempleTown => 200.0,
        Style::Medieval | Style::Castrum | Style::Hippodamian | Style::Grid | Style::Lagoon => {
            200.0
        }
        Style::Wards | Style::Plaza => 150.0,
        Style::Colonial | Style::Modern | Style::Frontier | Style::Plain => 120.0,
        Style::Metro => 100.0,
        Style::Longhouses
        | Style::Stockade
        | Style::Ring
        | Style::Homesteads
        | Style::Spheres
        | Style::Terraces
        | Style::Malagasy
        | Style::Kampong
        | Style::Machi => 100.0,
    }
}

/// How much ground a walled Chinese or Korean city takes for each hectare inside its wall, once
/// it is full: its suburbs were a street or two outside the gates. Nanjing's took a tenth more
/// (US Army plan of 1955, `traced_extents.json`).
const WALLED_REACH: f64 = 1.15;
/// People a hectare past which such a city spreads beyond its suburbs all the same.
const PACKED_PER_HA: f64 = 450.0;

/// People a hectare in a walled city of `people` whose wall encloses `enclosed` hectares: at
/// least `usual`, and as many more as it takes to fit the wall and its suburbs
/// ([`WALLED_REACH`]), up to [`PACKED_PER_HA`].
fn packed_per_ha(people: f64, enclosed: f64, usual: f64) -> f64 {
    (people / (enclosed * WALLED_REACH))
        .min(PACKED_PER_HA)
        .max(usual)
}

/// One city's footprint in a region.
#[derive(Clone, Debug, PartialEq)]
pub struct CityFootprint {
    pub name: String,
    pub people: f64,
    /// Occupants per hectare used for both growth and the district house count.
    pub people_per_ha: f64,
    pub style: Style,
    /// The city's own frame (east and north at its recorded point).
    pub frame: FrameBasis,
    /// Its seed (from its name and recorded point), for its districts' layouts.
    pub seed: u32,
    /// Its cells' side (m): [`CELL_M`], or more for the biggest cities ([`cell_m_for`]).
    pub cell_m: f64,
    /// The grid's half-width in cells: cell `(i, j)` (east, south) has its centre at
    /// `((i − half + 0.5) × cell_m, (j − half + 0.5) × cell_m)` in the city's frame.
    pub half: u32,
    /// Each cell's coreness, row by row (`j × side + i`): 0 outside the city.
    pub cells: Vec<u8>,
    /// The built cells (by index, as [`Self::cells`]) a skyline plan claims
    /// ([`super::skyline::claims`]): its own towers stand there, so they hold none of the city's
    /// houses (their [`Self::cells`] are 0), but the ground is built over all the same, and the
    /// land use's built share takes them in ([`paint_landuse`]). Left out, Manhattan's ground
    /// under its towers drew as grass, an olive slab from 8 km (renders, 2026-12-10).
    /// In index order.
    pub towers: Vec<u32>,
    /// Atlas street statistics for the old core and subsequent expansion.
    pub atlas: [Option<super::fabric::BlockSurvey>; 2],
    /// Its streets' style at the footprint's date: the side its traffic keeps to and its
    /// signals' mounting ([`super::street_detail::country_style`]).
    pub street_style: super::street_detail::Style,
    /// Whether its country's modern cities have garden suburbs
    /// ([`super::fabric::builds_garden_suburbs`]).
    pub garden_suburbs: bool,
    /// What it covered before its garden suburbs, once asked for.
    pub before_suburbs: super::fabric::BeforeSuburbs,
}

impl CityFootprint {
    pub fn side(&self) -> u32 {
        self.half * 2
    }

    /// The city-frame `(x, z)` of cell `(i, j)`'s centre.
    pub fn cell_centre(&self, i: u32, j: u32) -> (f64, f64) {
        cell_centre(self.cell_m, self.half, i, j)
    }

    /// The built cells as `(i, j, coreness)`.
    pub fn built(&self) -> impl Iterator<Item = (u32, u32, u8)> + '_ {
        let side = self.side();
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, c)| **c > 0)
            .map(move |(k, &c)| (k as u32 % side, k as u32 / side, c))
    }

    /// Whether it is a metro: more than [`MAX_CELLS`] hectares, so it took cells bigger than
    /// [`CELL_M`] ([`cell_m_for`]). A metro's gaps are wider than a town's
    /// ([`METRO_ENCLOSED_REACH_M`]).
    pub fn is_metro(&self) -> bool {
        self.cell_m > CELL_M
    }

    /// The share of its ground's roofscape the paint draws ([`paint_landuse`]): its people a
    /// hectare over its style's density ([`density_per_ha`]), at most 1, as its houses are
    /// thinned to its people. A thinly settled city (Chan Chan's 45 a hectare, a third of a plaza
    /// town's) drew a whole town's roofs and streets under the third of its houses that stand
    /// (medieval-stops renders, 2026-12-21). Present-day cities (metro and modern styles, whose
    /// people come from GHSL and their own counts) paint whole.
    pub fn roof_fill(&self) -> f64 {
        if self.is_metro() || matches!(self.style, Style::Metro | Style::Modern) {
            return 1.0;
        }
        (self.people_per_ha / density_per_ha(self.style)).clamp(0.0, 1.0)
    }

    /// How many hectares it covers.
    pub fn area_ha(&self) -> f64 {
        self.cells.iter().filter(|c| **c > 0).count() as f64 * self.cell_m * self.cell_m / 1e4
    }

    /// Whether the cell under city-frame `(x, z)` is built over: the city's houses or a
    /// skyline's towers.
    pub fn built_over_local(&self, x: f64, z: f64) -> bool {
        self.built_near_local(x, z, 0.0)
    }

    /// Whether the cell under city-frame `(x, z)`, or one within `margin_m` of it, holds the
    /// city's houses.
    pub fn covers_local(&self, x: f64, z: f64, margin_m: f64) -> bool {
        self.any_near(x, z, margin_m, |k| self.cells[k] > 0)
    }

    /// Whether the cell under city-frame `(x, z)`, or one within `margin_m` of it, is built
    /// over: the city's houses or a skyline's towers.
    fn built_near_local(&self, x: f64, z: f64, margin_m: f64) -> bool {
        self.any_near(x, z, margin_m, |k| {
            self.cells[k] > 0 || self.towers.binary_search(&(k as u32)).is_ok()
        })
    }

    /// Whether `is` holds for the cell under city-frame `(x, z)` or one within `margin_m` of it.
    fn any_near(&self, x: f64, z: f64, margin_m: f64, is: impl Fn(usize) -> bool) -> bool {
        let side = i64::from(self.side());
        let reach = (margin_m / self.cell_m).ceil() as i64;
        let ci = (x / self.cell_m + f64::from(self.half)).floor() as i64;
        let cj = (z / self.cell_m + f64::from(self.half)).floor() as i64;
        (cj - reach..=cj + reach).any(|j| {
            (ci - reach..=ci + reach).any(|i| {
                (0..side).contains(&i) && (0..side).contains(&j) && is((j * side + i) as usize)
            })
        })
    }
}

pub(in crate::settlement) fn cell_centre(cell_m: f64, half: u32, i: u32, j: u32) -> (f64, f64) {
    (
        (f64::from(i) - f64::from(half) + 0.5) * cell_m,
        (f64::from(j) - f64::from(half) + 0.5) * cell_m,
    )
}

/// The cell side (m) for a city of `hectares`: [`CELL_M`], or a whole multiple of it for the
/// biggest cities, so no city's growth takes more than about [`MAX_CELLS`] cells.
pub fn cell_m_for(hectares: f64) -> f64 {
    CELL_M
        * (hectares * (CELL_M * CELL_M / 1e4) / MAX_CELLS as f64)
            .sqrt()
            .ceil()
            .max(1.0)
}

/// What a cell of ground is, as the growth reads it.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Ground {
    Water,
    /// Dry: its slope and whether it lies on a bank.
    Dry {
        slope: f32,
        bank: bool,
    },
    /// Outside the region's fields.
    Off,
}

/// Reads the drawn ground at city-frame points.
struct Probe<'a> {
    grid: &'a RegionGrid,
    region: FrameBasis,
    city: FrameBasis,
    half_extent_m: f64,
}

impl Probe<'_> {
    fn local(&self, dir: RenderDir) -> Option<(f64, f64)> {
        let (rx, rz) = self.region.dir_to_local(dir)?;
        (rx.abs() < self.half_extent_m && rz.abs() < self.half_extent_m).then_some((rx, rz))
    }

    fn wet_at(&self, rx: f64, rz: f64) -> bool {
        water_stands_over(self.grid, rx, rz, WET_M)
    }

    /// Whether water fills the `cell_m` cell round city-frame `(x, z)`: its centre is wet, and
    /// so is more than half of it. A narrow river through the middle leaves its banks to build on.
    fn drowned(&self, x: f64, z: f64, cell_m: f64) -> bool {
        let wet = |x: f64, z: f64| {
            self.local(self.city.local_to_dir(x, z))
                .is_none_or(|(rx, rz)| self.wet_at(rx, rz))
        };
        mostly_wet(x, z, cell_m, wet)
    }

    fn ground(&self, x: f64, z: f64) -> Ground {
        let Some((rx, rz)) = self.local(self.city.local_to_dir(x, z)) else {
            return Ground::Off;
        };
        if self.wet_at(rx, rz) {
            return Ground::Water;
        }
        let e = SLOPE_BASELINE_M;
        let h = |dx: f64, dz: f64| blended_height_m(self.grid, rx + dx, rz + dz);
        let slope = (h(e, 0.0) - h(-e, 0.0)).hypot(h(0.0, e) - h(0.0, -e)) / (2.0 * e as f32);
        let r = BANK_REACH_M;
        let bank = [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .iter()
            .any(|&(dx, dz)| self.wet_at(rx + dx, rz + dz));
        Ground::Dry { slope, bank }
    }
}

/// How many points a side a cell is probed at for its share of water ([`mostly_wet`]).
const WET_PROBES: u32 = 5;

/// Whether the `cell_m` cell round `(x, z)` is `wet` at its centre and over more than half of it.
fn mostly_wet(x: f64, z: f64, cell_m: f64, wet: impl Fn(f64, f64) -> bool) -> bool {
    if !wet(x, z) {
        return false;
    }
    let at = |i: u32| ((f64::from(i) + 0.5) / f64::from(WET_PROBES) - 0.5) * cell_m;
    let count = (0..WET_PROBES.pow(2))
        .filter(|k| wet(x + at(k % WET_PROBES), z + at(k / WET_PROBES)))
        .count();
    count * 2 > WET_PROBES.pow(2) as usize
}

/// Builds the gaps a narrow river leaves in a grown city's `cells`: an empty cell that is
/// `crossed` by one, with at least [`RIVERSIDE_NEIGHBOURS`] of its eight neighbours built, takes
/// their mean coreness. Left empty, such a cell had no houses, streets or paving on its dry
/// banks, only the far roofs' paint: a brown square beside Nanjing's Qinhuai (Tony, 2026-12-25).
fn build_riversides(cells: &mut [u8], side: u32, mut crossed: impl FnMut(u32, u32) -> bool) {
    let grown = cells.to_vec();
    let at = |i: u32, j: u32| {
        (i < side && j < side)
            .then(|| grown[(j * side + i) as usize])
            .filter(|&v| v > 0)
    };
    for j in 0..side {
        for i in 0..side {
            if at(i, j).is_some() {
                continue;
            }
            let (mut built, mut core) = (0, 0);
            for dj in [u32::MAX, 0, 1] {
                for di in [u32::MAX, 0, 1] {
                    if let Some(v) = at(i.wrapping_add(di), j.wrapping_add(dj)) {
                        built += 1;
                        core += u32::from(v);
                    }
                }
            }
            if built >= RIVERSIDE_NEIGHBOURS && crossed(i, j) {
                cells[(j * side + i) as usize] = (core / built) as u8;
            }
        }
    }
}

/// How many of a river cell's eight neighbours are built where it lies in the city
/// ([`build_riversides`]): a river along the city's edge has three at most on its one side.
const RIVERSIDE_NEIGHBOURS: u32 = 4;

/// Whether the drawn surface stands over the ground at `dir` in `grid`, as a footprint reads
/// water; `None` outside its fields.
pub(super) fn wet_at(grid: &RegionGrid, dir: RenderDir) -> Option<bool> {
    let probe = Probe {
        grid,
        region: grid.spec.frame().basis(),
        city: grid.spec.frame().basis(),
        half_extent_m: grid.apron.size_m / 2.0,
    };
    let (rx, rz) = probe.local(dir)?;
    Some(probe.wet_at(rx, rz))
}

/// A smooth noise in `[-1, 1]` at city-frame `(x, z)`: bilinear between hashed lattice values.
fn edge_noise(seed: u32, x: f64, z: f64) -> f64 {
    let (u, v) = (x / EDGE_NOISE_CELL_M, z / EDGE_NOISE_CELL_M);
    let (i, j) = (u.floor(), v.floor());
    let (fu, fv) = (u - i, v - j);
    let at = |di: f64, dj: f64| {
        seed_unit_at(
            seed ^ NOISE_SALT,
            (i + di) as i64 as u32,
            (j + dj) as i64 as u64,
        ) * 2.0
            - 1.0
    };
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (su, sv) = (s(fu), s(fv));
    let top = at(0.0, 0.0) + (at(1.0, 0.0) - at(0.0, 0.0)) * su;
    let bottom = at(0.0, 1.0) + (at(1.0, 1.0) - at(0.0, 1.0)) * su;
    top + (bottom - top) * sv
}

/// A stable seed from a city's name and point.
fn city_seed(city: &RecordedCity) -> u32 {
    seed_of(&city.name, city.lat_deg, city.lon_deg)
}

/// [`city_seed`] from a name and point.
fn seed_of(name: &str, lat_deg: f64, lon_deg: f64) -> u32 {
    let mut h = 0x811C_9DC5u32;
    for b in name.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    h ^ ((lat_deg * 1e4) as i32 as u32).rotate_left(7) ^ ((lon_deg * 1e4) as i32 as u32)
}

/// Grows a footprint of `cells_wanted` hectares from the centre over `ground` (module docs);
/// returns each cell's coreness, row by row over a grid `2 × half` cells wide.
fn grow(
    cell_m: f64,
    half: u32,
    cells_wanted: usize,
    seed: u32,
    inside: Option<&[bool]>,
    secondary: Option<(f64, f64)>,
    ground: impl FnMut(f64, f64) -> Ground,
) -> Vec<u8> {
    let side = half * 2;
    let n = (side * side) as usize;
    let mut g = Growth {
        cell_m,
        half,
        side,
        seed,
        inside,
        kind: vec![None; n],
        ground,
    };
    let mut cost = vec![f64::INFINITY; n];
    // The same way's cost with its water at [`CROSSING_FACTOR`]: how far off the core lies.
    let mut far = vec![0.0; n];
    let mut taken = Vec::with_capacity(cells_wanted);
    let mut heap = BinaryHeap::new();
    for k in g.starts(secondary) {
        cost[k] = 0.0;
        heap.push(Reverse((0u64, k)));
    }
    let mut done = vec![false; n];
    while let Some(Reverse((_, k))) = heap.pop() {
        if std::mem::replace(&mut done[k], true) {
            continue;
        }
        let here = g.ground_of(k);
        if matches!(here, Ground::Off) {
            continue;
        }
        if let Ground::Dry { slope, .. } = here
            && slope <= MAX_BUILT_SLOPE * 2.0
        {
            taken.push(k);
            if taken.len() >= cells_wanted {
                break;
            }
        }
        let (i, j) = ((k as u32 % side) as i64, (k as u32 / side) as i64);
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let Some(m) = g.index(i + di, j + dj) else {
                continue;
            };
            if done[m] {
                continue;
            }
            let Some(step) = g.step_cost(k, m, (i, j), (di, dj)) else {
                continue;
            };
            let c = cost[k] + step.growing;
            if c < cost[m] {
                cost[m] = c;
                far[m] = far[k] + step.going;
                // Costs are positive, so their bits order as the values do.
                heap.push(Reverse((c.to_bits(), m)));
            }
        }
    }
    // Stable: without water between, the order the cells were taken in.
    taken.sort_by(|&a, &b| f64::total_cmp(&far[a], &far[b]));
    let mut cells = vec![0u8; n];
    let total = taken.len().max(1) as f64;
    for (rank, &k) in taken.iter().enumerate() {
        cells[k] = (255.0 * (1.0 - rank as f64 / total))
            .round()
            .clamp(1.0, 255.0) as u8;
    }
    cells
}

/// A step's cost from one cell to the next.
struct StepCost {
    /// To the city's growth.
    growing: f64,
    /// To its people, who cross water by the bridge or the ferry.
    going: f64,
}

/// A growing footprint's grid ([`grow`]): each cell's ground, read once when first needed.
struct Growth<'i, G> {
    cell_m: f64,
    half: u32,
    side: u32,
    seed: u32,
    inside: Option<&'i [bool]>,
    kind: Vec<Option<Ground>>,
    ground: G,
}

impl<G: FnMut(f64, f64) -> Ground> Growth<'_, G> {
    fn ground_of(&mut self, k: usize) -> Ground {
        let (cell_m, half, side) = (self.cell_m, self.half, self.side);
        let ground = &mut self.ground;
        *self.kind[k].get_or_insert_with(|| {
            let (x, z) = cell_centre(cell_m, half, k as u32 % side, k as u32 / side);
            ground(x, z)
        })
    }

    /// The cell at column `i`, row `j`, if on the grid.
    fn index(&self, i: i64, j: i64) -> Option<usize> {
        let side = i64::from(self.side);
        ((0..side).contains(&i) && (0..side).contains(&j)).then(|| (j * side + i) as usize)
    }

    /// The cells growth starts from: the centre's four (the growth itself finds dry ground
    /// near them), and a secondary centre's on the grid.
    fn starts(&self, secondary: Option<(f64, f64)>) -> Vec<usize> {
        let (half, side) = (self.half, self.side);
        let mut starts: Vec<usize> = [
            (half - 1, half - 1),
            (half, half - 1),
            (half - 1, half),
            (half, half),
        ]
        .into_iter()
        .map(|(i, j)| (j * side + i) as usize)
        .collect();
        if let Some((x, z)) = secondary {
            let i = (x / self.cell_m + f64::from(half)).floor() as i64;
            let j = (z / self.cell_m + f64::from(half)).floor() as i64;
            starts.extend(self.index(i, j));
        }
        starts
    }

    /// The cost of a step from cell `k` at `(i, j)` to its neighbour `m` at `(i + di, j + dj)`;
    /// `None` where `m` lies off the land the city may take.
    fn step_cost(
        &mut self,
        k: usize,
        m: usize,
        (i, j): (i64, i64),
        (di, dj): (i64, i64),
    ) -> Option<StepCost> {
        let diagonal = di != 0 && dj != 0;
        let step = if diagonal {
            std::f64::consts::SQRT_2
        } else {
            1.0
        };
        let (ni, nj) = (i + di, j + dj);
        let (x, z) = cell_centre(self.cell_m, self.half, ni as u32, nj as u32);
        // A diagonal step past a water cell crosses the water: a river one cell wide running
        // diagonally leaves no dry gap at its corners.
        let side = i64::from(self.side);
        let corner_wet = diagonal && {
            let a = (j * side + ni) as usize;
            let b = (nj * side + i) as usize;
            matches!(self.ground_of(a), Ground::Water) || matches!(self.ground_of(b), Ground::Water)
        };
        let (growing, going) = match self.ground_of(m) {
            Ground::Off => return None,
            Ground::Water => (WATER_FACTOR, CROSSING_FACTOR),
            Ground::Dry { .. } if corner_wet => (WATER_FACTOR, CROSSING_FACTOR),
            Ground::Dry { slope, bank } => {
                let steep = 1.0 + f64::from((slope - MAX_BUILT_SLOPE).max(0.0)) * SLOPE_COST;
                let bank = if bank { BANK_FACTOR } else { 1.0 };
                let dry = steep * bank * (1.0 + EDGE_NOISE * edge_noise(self.seed, x, z));
                (dry, dry)
            }
        };
        // Within a traced wall the city fills its enclosure first; leaving it costs.
        let walled = self
            .inside
            .map_or(1.0, |inside| match (inside[k], inside[m]) {
                (_, true) => INSIDE_WALL_FACTOR,
                (true, false) => LEAVE_WALL_FACTOR,
                (false, false) => 1.0,
            });
        Some(StepCost {
            growing: step * growing * walled,
            going: step * going * walled,
        })
    }
}

/// A planned capital's rectangle (module docs) of `cells_wanted` hectares: its dry cells, with
/// their coreness by how far toward the rectangle's edge they lie.
fn rectangle(
    cell_m: f64,
    half: u32,
    cells_wanted: usize,
    mut ground: impl FnMut(f64, f64) -> Ground,
) -> Vec<u8> {
    let side = half * 2;
    let area_m2 = cells_wanted as f64 * cell_m * cell_m;
    let depth = (area_m2 / WARDS_ASPECT).sqrt();
    let (hx, hz) = (depth * WARDS_ASPECT / 2.0, depth / 2.0);
    let mut cells = vec![0u8; (side * side) as usize];
    for j in 0..side {
        for i in 0..side {
            let (x, z) = cell_centre(cell_m, half, i, j);
            let edge = (x.abs() / hx).max(z.abs() / hz);
            if edge > 1.0 {
                continue;
            }
            if let Ground::Dry { slope, .. } = ground(x, z)
                && slope <= MAX_BUILT_SLOPE * 2.0
            {
                cells[(j * side + i) as usize] =
                    (255.0 * (1.0 - edge)).round().clamp(1.0, 255.0) as u8;
            }
        }
    }
    cells
}

/// Footprints of occupied towns and recorded cities whose ground reaches the inner square.
pub fn footprints(grid: &RegionGrid, cities: &[RecordedCity]) -> Vec<CityFootprint> {
    block_on(footprints_sliced(grid, cities, &mut ()))
}

/// The same, stopping at `checkpoint` between the cities of a present-day region.
async fn footprints_sliced(
    grid: &RegionGrid,
    cities: &[RecordedCity],
    checkpoint: &mut impl Checkpoint,
) -> Vec<CityFootprint> {
    let spec = &grid.spec;
    let age: YearsBp = spec.snapshot;
    let region = spec.frame().basis();
    let inner_half = grid.inner.size_m / 2.0;
    let reach = inner_half * std::f64::consts::SQRT_2 + OUTSIDE_REACH_M;
    let modern = super::ghsl::epoch_for(age.date());
    let atlas = crate::settlement::atlas::surveys(age.date());
    let mut existing: Vec<_> = if let Some(epoch) = modern {
        let mut standing = Vec::new();
        for city in &epoch.cities {
            if !reaches(grid, city.at, city.cell_m, city.half, reach, false) {
                continue;
            }
            let city = city.unpack();
            let fp = mapped_footprint(grid, &city, reach, None);
            standing.extend(fp.map(|fp| with_people(fp, &city, epoch)));
            checkpoint.checkpoint().await;
        }
        standing
    } else {
        let centre = render_to_geo(RenderDir(region.center));
        let mut near = cities_near(cities, centre, reach, age, 1.0);
        // Neighbours that have grown together share no ground: the larger city keeps it.
        near.sort_by(|(a, m), (b, n)| n.total_cmp(m).then_with(|| a.name.cmp(&b.name)));
        let grown = near
            .into_iter()
            .filter(|(city, people)| eligible_record(city, *people, age))
            .filter(|(city, _)| !atlas.iter().any(|s| s.matches(city)))
            .filter(|(c, _)| {
                region
                    .dir_to_local(geo_to_render(c.centre))
                    .is_some_and(|(x, z)| x.abs().max(z.abs()) < inner_half + OUTSIDE_REACH_M)
            })
            .map(|(city, people)| footprint_of(grid, city, people, age));
        in_turn(Vec::new(), grown)
    };
    let year = age.date();
    let mut mapped = Vec::new();
    for dated in crate::settlement::documented::mapped_settlements() {
        if year < dated.start || year >= dated.end {
            continue;
        }
        // Most mapped places are nowhere near: check before unpacking one's cells.
        if !reaches(grid, dated.at, dated.cell_m, dated.half, reach, true) {
            continue;
        }
        let city = &dated.city();
        let Some(fp) = mapped_footprint(grid, city, reach, Some(dated.id)) else {
            continue;
        };
        if modern.is_none() {
            existing.retain(|other| {
                !(other.name.eq_ignore_ascii_case(&fp.name)
                    && crate::settlement::sites::angle_m(other.frame.center, fp.frame.center)
                        < 5000.0)
            });
        }
        let area = dated.built_cells() as f64 * city.cell_m.powi(2);
        mapped.push((area, dated.id, fp));
    }
    // The narrower survey owns shared ground. GHSL takes precedence from its first epoch on.
    if mapped.is_empty() && atlas.is_empty() {
        return existing;
    }
    mapped.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    if modern.is_some() {
        in_turn(existing, mapped.into_iter().map(|(_, _, fp)| fp))
    } else {
        let mut result = in_turn(Vec::new(), mapped.into_iter().map(|(_, _, fp)| fp));
        // Dated local surveys take priority. Replace the matching grown city
        // and clip neighbouring towns against the mapped metro as well.
        for survey in &atlas {
            let city = &survey.city;
            let Some(mut fp) = mapped_footprint(grid, city, reach, None) else {
                continue;
            };
            fp.atlas = survey.blocks;
            if let Some(people) = cities
                .iter()
                .find(|c| survey.matches(c))
                .and_then(|c| c.people_at(age))
                .filter(|&n| n > 0.)
            {
                // Use the entire map for density so clipping at the region edge
                // or reserving a skyline never concentrates the population.
                let hectares = city.cells.iter().filter(|&&v| v != 0).count() as f64
                    * (city.cell_m / 100.).powi(2);
                fp.people = people;
                fp.people_per_ha = people / hectares;
            }
            if let Some(fp) = uncovered(&result, fp) {
                result.push(fp);
            }
        }
        if result.is_empty() {
            return existing;
        }
        // The grown cities share no ground with each other already.
        let baseline: Vec<_> = existing
            .into_iter()
            .filter_map(|fp| uncovered(&result, fp))
            .collect();
        result.extend(baseline);
        result
    }
}

/// Whether a recorded population qualifies for the historical fabric before the terrain fit.
pub fn eligible_record(city: &RecordedCity, people: f64, age: YearsBp) -> bool {
    age.date() < FOOTPRINTS_UNTIL_CE
        && people >= 1.0
        && (people >= city_fabric_min_people(age.date())
            || city
                .occupation
                .as_ref()
                .is_some_and(|o| !o.apply_population_threshold))
        && !documented_holds(city, age)
}

/// Whether a survey footprint at `at` (`[lat, lon]`), `half` cells of `cell_m` each way, can
/// reach this region's inner square ([`mapped_footprint`]'s first test, which needs no cells).
fn reaches(
    grid: &RegionGrid,
    at: [f64; 2],
    cell_m: f64,
    half: u32,
    reach_m: f64,
    ohm: bool,
) -> bool {
    let region = grid.spec.frame().basis();
    let inner_half = grid.inner.size_m / 2.0;
    let centre = crate::geo::latlon_to_geo(at[0], at[1]);
    let Some((x, z)) = region.dir_to_local(geo_to_render(centre)) else {
        return false;
    };
    let outside = if ohm || grid.spec.snapshot.date() < FOOTPRINTS_UNTIL_CE {
        cell_m * f64::from(half) * std::f64::consts::SQRT_2
    } else {
        OUTSIDE_REACH_M
    };
    x.hypot(z) <= reach_m - OUTSIDE_REACH_M + outside && x.abs().max(z.abs()) < inner_half + outside
}

/// Fit a dated OHM, Atlas or GHSL survey to this region. Drawn water clips built
/// cells and skyline plans supply their own buildings. The area left supplies
/// the regional fabric density estimate when population is unknown.
fn mapped_footprint(
    grid: &RegionGrid,
    c: &super::ghsl::ModernCity,
    reach_m: f64,
    ohm_id: Option<u64>,
) -> Option<CityFootprint> {
    if !reaches(grid, c.at, c.cell_m, c.half, reach_m, ohm_id.is_some()) {
        return None;
    }
    let spec = &grid.spec;
    let age: YearsBp = spec.snapshot;
    let region = spec.frame().basis();
    let half_extent_m = grid.apron.size_m / 2.0;
    let centre = crate::geo::latlon_to_geo(c.at[0], c.at[1]);
    let frame = RegionFrame {
        center: geo_to_render(centre),
    }
    .basis();
    let probe = Probe {
        grid,
        region,
        city: frame,
        half_extent_m,
    };
    let side = c.half * 2;
    let mut towers = Vec::new();
    let cells: Vec<u8> = c
        .cells
        .iter()
        .enumerate()
        .map(|(k, &v)| {
            if v == 0 {
                return 0;
            }
            let (x, z) = cell_centre(c.cell_m, c.half, k as u32 % side, k as u32 / side);
            // The survey supplies the built cells. Slope and bank costs are only
            // needed when growing a historical city.
            let dir = frame.local_to_dir(x, z);
            let Some((rx, rz)) = probe.local(dir) else {
                return 0;
            };
            if probe.wet_at(rx, rz) && probe.drowned(x, z, c.cell_m) {
                return 0;
            }
            if super::skyline::claims_fabric(dir, age, c.cell_m) {
                towers.push(k as u32);
                return 0;
            }
            v
        })
        .collect();
    let built = cells.iter().filter(|v| **v > 0).count();
    if built == 0 && towers.is_empty() {
        return None;
    }
    let style = style_at(centre, age, Tier::Town);
    let hectares = built as f64 * c.cell_m * c.cell_m / 1e4;
    Some(CityFootprint {
        name: c.name.clone(),
        people: hectares * density_per_ha(style),
        people_per_ha: density_per_ha(style),
        style,
        frame,
        seed: ohm_id.map_or_else(
            || seed_of(&c.name, c.at[0], c.at[1]),
            crate::settlement::ohm::seed,
        ),
        cell_m: c.cell_m,
        half: c.half,
        cells,
        towers,
        atlas: [None; 2],
        street_style: street_style_near(&c.name, c.at, age.date()),
        garden_suburbs: garden_suburbs_near(c.at),
        before_suburbs: Default::default(),
    })
}

/// The street style of a baked GHSL city named `name` anchored at `at` (`[lat, lon]`) in
/// `year`: its recorded city's country (by name, else the nearest recorded city within
/// [`STYLE_REACH_KM`]), or the default (keep right, signals on posts).
fn street_style_near(name: &str, at: [f64; 2], year: YearCe) -> super::street_detail::Style {
    let cities = crate::settlement::recorded::shipped_cities();
    let km = |c: &RecordedCity| {
        let (lat, lon) = (at[0].to_radians(), at[1].to_radians());
        let (clat, clon) = (c.lat_deg.to_radians(), c.lon_deg.to_radians());
        let cos = lat.sin() * clat.sin() + lat.cos() * clat.cos() * (lon - clon).cos();
        cos.clamp(-1.0, 1.0).acos() * 6371.0
    };
    cities
        .iter()
        .find(|c| c.name == name && km(c) < STYLE_REACH_KM * 4.0)
        .or_else(|| {
            cities
                .iter()
                .map(|c| (c, km(c)))
                .filter(|(_, d)| *d < STYLE_REACH_KM)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(c, _)| c)
        })
        .map_or_else(Default::default, |c| {
            // A district mapped under its own name has its city's lanes.
            super::street_detail::country_style(name, &c.country, year)
                .coloured_as(&c.name, &c.country)
        })
}

/// Whether the modern cities round `at` (`[lat, lon]`) have garden suburbs: the country of the
/// nearest recorded city, however far it is.
fn garden_suburbs_near(at: [f64; 2]) -> bool {
    let here = latlon_to_geo(at[0], at[1]).0;
    crate::settlement::recorded::shipped_cities()
        .iter()
        .max_by(|a, b| a.centre.0.dot(here).total_cmp(&b.centre.0.dot(here)))
        .is_some_and(|c| super::fabric::builds_garden_suburbs(&c.country))
}

/// How far (km) a baked GHSL city looks for the recorded city whose country it takes.
const STYLE_REACH_KM: f64 = 40.0;

/// The most people a hectare a modern footprint's built cells hold ([`with_people`]).
pub const MODERN_MAX_PER_HA: f64 = 1_000.0;

/// `fp` at its city's real density at the epoch where that is the higher: GHS-POP's people over
/// the whole baked map's built hectares ([`super::ghsl::people`]), up to
/// [`MODERN_MAX_PER_HA`]. Every footprint used to take its style's density, so Karachi (a
/// metro, 100 a hectare) held 3 million people in 1991 and 4 million today, against GHS-POP's
/// 7 and 20, and drew sparse rows. A thinner city keeps its style's density: its houses already
/// stand far enough apart.
fn with_people(
    mut fp: CityFootprint,
    city: &super::ghsl::ModernCity,
    epoch: &super::ghsl::Epoch,
) -> CityFootprint {
    let hectares = city.cells.iter().filter(|&&v| v > 0).count() as f64 * city.cell_m.powi(2) / 1e4;
    if let Some(people) = super::ghsl::people(epoch.year, &city.name, city.at)
        && hectares > 0.0
    {
        let real = (people / hectares).min(MODERN_MAX_PER_HA);
        if real > fp.people_per_ha {
            fp.people_per_ha = real;
            fp.people = real * fp.area_ha();
        }
    }
    fp
}

/// Whether region `grid`'s city has garden suburbs ([`super::fabric::garden_suburbs`]): the
/// nearest baked GHSL footprint reaching the region, at its real density as [`with_people`]
/// sets it, in the region centre's town style. Cheap enough for the render thread: it reads
/// the baked tables, not the region's ground, so the terrain look can ask it (the far paint
/// of a garden suburb past the settlement districts' window, 2026-12-16).
pub fn garden_suburb_region(grid: &RegionGrid) -> bool {
    let year = grid.spec.snapshot.date();
    let Some(epoch) = super::ghsl::epoch_for(year) else {
        return false;
    };
    let centre = grid.spec.frame().basis().center;
    let style = style_at(
        render_to_geo(RenderDir(centre)),
        grid.spec.snapshot,
        Tier::Town,
    );
    let reach = grid.inner.size_m / 2.0 * std::f64::consts::SQRT_2 + OUTSIDE_REACH_M;
    let nearest = epoch
        .cities
        .iter()
        .filter(|city| reaches(grid, city.at, city.cell_m, city.half, reach, false))
        .min_by(|a, b| {
            let angle = |at: [f64; 2]| {
                crate::settlement::sites::angle_m(
                    geo_to_render(latlon_to_geo(at[0], at[1])).0,
                    centre,
                )
            };
            angle(a.at).total_cmp(&angle(b.at))
        });
    let Some(city) = nearest else {
        return false;
    };
    let city = city.unpack();
    let hectares = city.cells.iter().filter(|&&v| v > 0).count() as f64 * city.cell_m.powi(2) / 1e4;
    let real = super::ghsl::people(epoch.year, &city.name, city.at)
        .filter(|_| hectares > 0.0)
        .map_or(0.0, |people| (people / hectares).min(MODERN_MAX_PER_HA));
    let per_ha = real.max(density_per_ha(style));
    super::fabric::garden_suburbs(style, year, per_ha as f32) && garden_suburbs_near(city.at)
}

/// `placed`, then each of `next` on the ground those before it leave ([`uncovered`]).
fn in_turn(
    mut placed: Vec<CityFootprint>,
    next: impl IntoIterator<Item = CityFootprint>,
) -> Vec<CityFootprint> {
    for fp in next {
        if let Some(fp) = uncovered(&placed, fp) {
            placed.push(fp);
        }
    }
    placed
}

/// Suppress a second layer of streets and houses in cells already claimed by a survey.
fn uncovered(placed: &[CityFootprint], mut fp: CityFootprint) -> Option<CityFootprint> {
    let radius = |p: &CityFootprint| p.cell_m * f64::from(p.half) * std::f64::consts::SQRT_2;
    let nearby: Vec<_> = placed
        .iter()
        .filter(|other| {
            crate::settlement::sites::angle_m(other.frame.center, fp.frame.center)
                <= radius(other) + radius(&fp)
        })
        .collect();
    if !nearby.is_empty() {
        let side = fp.side();
        for (k, value) in fp.cells.iter_mut().enumerate().filter(|(_, v)| **v > 0) {
            let (x, z) = cell_centre(fp.cell_m, fp.half, k as u32 % side, k as u32 / side);
            let dir = fp.frame.local_to_dir(x, z);
            if nearby.iter().any(|other| {
                other
                    .frame
                    .dir_to_local(dir)
                    .is_some_and(|(x, z)| other.covers_local(x, z, 0.))
            }) {
                *value = 0;
            }
        }
    }
    (fp.cells.iter().any(|&v| v > 0) || !fp.towers.is_empty()).then_some(fp)
}

/// Dated areas where the historical population preferentially fills the old city.
/// They constrain growth in the same way as a wall interior without drawing a wall.
fn historical_core(
    city: &str,
    year: YearCe,
) -> Option<&'static crate::culture::regions::SphericalPolygon> {
    use crate::culture::regions::SphericalPolygon;
    #[derive(serde::Deserialize)]
    struct Core {
        city: String,
        years: [i32; 2],
        ring: Vec<(f64, f64)>,
    }
    type DatedCore = (String, std::ops::Range<YearCe>, SphericalPolygon);
    static CORES: std::sync::LazyLock<Vec<DatedCore>> = std::sync::LazyLock::new(|| {
        let cores: Vec<Core> = serde_json::from_str(include_str!(
            "../../../../../data/culture/cities/historical_cores.json"
        ))
        .expect("historical city cores");
        cores
            .into_iter()
            .map(|c| {
                (
                    c.city,
                    YearCe::year(c.years[0])..YearCe::year(c.years[1]),
                    SphericalPolygon::new(&c.ring).expect("historical city ring"),
                )
            })
            .collect()
    });
    CORES
        .iter()
        .find(|(name, years, _)| name == city && years.contains(&year))
        .map(|(_, _, ring)| ring)
}

/// The footprint `city` of `people` lays at `age` over `grid`'s drawn ground ([`footprints`]),
/// whatever the region's own age: a city wall's outline is the city it enclosed when built.
pub fn footprint_of(
    grid: &RegionGrid,
    city: &RecordedCity,
    people: f64,
    age: YearsBp,
) -> CityFootprint {
    let region = grid.spec.frame().basis();
    let half_extent_m = grid.apron.size_m / 2.0;
    let style = city
        .occupation
        .as_ref()
        .and_then(|o| o.style)
        .unwrap_or_else(|| style_at(city.centre, age, Tier::Town));
    let recorded_per_ha = city.occupation.as_ref().and_then(|o| o.people_per_ha);
    let mut people_per_ha = recorded_per_ha.unwrap_or_else(|| density_per_ha(style));
    let hectares = people / people_per_ha;
    let cell_m = cell_m_for(hectares);
    let cells_for = |hectares: f64| (hectares * 1e4 / (cell_m * cell_m)).ceil().max(1.0) as usize;
    let mut wanted = cells_for(hectares);
    let radius_m = (wanted as f64 / std::f64::consts::PI).sqrt() * cell_m;
    // A traced wall standing round the city: the grid takes it all in, and the city fills
    // what it encloses before it spills past it.
    let walls = super::walls::traced_circuit_for(city, age.date());
    let reach_m = walls
        .iter()
        .map(|&w| super::walls::traced_reach_m(city, w))
        .fold(0.0, f64::max);
    let frame = RegionFrame {
        center: geo_to_render(city.centre),
    }
    .basis();
    let secondary = city
        .occupation
        .as_ref()
        .and_then(|o| o.secondary_centre.as_ref())
        .filter(|core| age.date() >= core.from)
        .and_then(|core| frame.dir_to_local(geo_to_render(latlon_to_geo(core.at[0], core.at[1]))));
    let reach_m = secondary.map_or(reach_m, |(x, z)| reach_m.max(x.hypot(z) + radius_m));
    let half = ((radius_m * 2.5 / cell_m).ceil() as u32 + 4)
        .max((reach_m / cell_m).ceil() as u32 + 2)
        .min((MAX_REACH_M / cell_m) as u32);

    let probe = Probe {
        grid,
        region,
        city: frame,
        half_extent_m,
    };
    let inside = (!walls.is_empty()).then_some(&walls).and_then(|walls| {
        // The drawn water by cell, where a walled shore needs no wall.
        let side = half * 2;
        let water: Vec<bool> = (0..side * side)
            .map(|k| {
                let (x, z) = cell_centre(cell_m, half, k % side, k / side);
                probe
                    .local(frame.local_to_dir(x, z))
                    .is_some_and(|(rx, rz)| probe.wet_at(rx, rz))
            })
            .collect();
        super::walls::traced_interior(walls, &frame, cell_m, half, reach_m, &water)
    });
    if let Some(inside) = &inside
        && style == Style::Wards
        && recorded_per_ha.is_none()
    {
        let enclosed = inside.iter().filter(|&&v| v).count() as f64 * cell_m * cell_m / 1e4;
        people_per_ha = packed_per_ha(people, enclosed, people_per_ha);
        wanted = cells_for(people / people_per_ha);
    }
    let inside = inside.or_else(|| {
        let core = historical_core(&city.name, age.date())?;
        let side = half * 2;
        Some(
            (0..side * side)
                .map(|k| {
                    let (x, z) = cell_centre(cell_m, half, k % side, k / side);
                    core.contains(render_to_geo(frame.local_to_dir(x, z)))
                })
                .collect(),
        )
    });
    let ground = |x: f64, z: f64| probe.ground(x, z);
    let mut cells = if style == Style::Wards && inside.is_none() && secondary.is_none() {
        rectangle(cell_m, half, wanted, ground)
    } else {
        grow(
            cell_m,
            half,
            wanted,
            city_seed(city),
            inside.as_deref(),
            secondary,
            ground,
        )
    };
    build_riversides(&mut cells, half * 2, |i, j| {
        let (x, z) = cell_centre(cell_m, half, i, j);
        probe.ground(x, z) == Ground::Water && !probe.drowned(x, z, cell_m)
    });
    // A skyline standing here (Manhattan's towers by 1929) holds its own ground, as in
    // [`modern_footprints`].
    let side = half * 2;
    let mut towers = Vec::new();
    for (k, v) in cells.iter_mut().enumerate() {
        if *v == 0 {
            continue;
        }
        let (x, z) = cell_centre(cell_m, half, k as u32 % side, k as u32 / side);
        if super::skyline::claims_fabric(frame.local_to_dir(x, z), age, cell_m) {
            towers.push(k as u32);
            *v = 0;
        }
    }
    CityFootprint {
        street_style: super::street_detail::country_style(&city.name, &city.country, age.date()),
        garden_suburbs: super::fabric::builds_garden_suburbs(&city.country),
        before_suburbs: Default::default(),
        name: city.name_in(age.date()).to_owned(),
        people,
        people_per_ha,
        style,
        frame,
        seed: city_seed(city),
        cell_m,
        half,
        cells,
        towers,
        atlas: [None; 2],
    }
}

/// How far (m) beyond a documented site's own radius a recorded city's point may lie and still
/// be that site.
pub const DOCUMENTED_SAME_M: f64 = 3_000.0;

/// Whether a documented site standing at `age` is `city` (its point within the site's radius
/// and [`DOCUMENTED_SAME_M`]): the record of its excavated area outranks the population tables'
/// estimate, so the city keeps its documented layout and lays no footprint (Mohenjo-daro).
fn documented_holds(city: &RecordedCity, age: YearsBp) -> bool {
    let here = geo_to_render(city.centre).0.normalize();
    crate::settlement::documented::curated_sites()
        .iter()
        .any(|s| {
            s.occupied(age)
                && crate::settlement::sites::angle_m(here, geo_to_render(s.centre).0.normalize())
                    < s.radius_m() + DOCUMENTED_SAME_M
        })
}

/// Lattice sites keep this far (m) off a city's built cells: the city draws its own houses.
pub const CITY_CLEARANCE_M: f64 = 300.0;

/// Regions whose footprints [`region_footprints`] keeps.
const KEPT_REGIONS: usize = 4;

/// Both fields contribute to blended heights and water. Their extents
/// are independently editable. Painting land use changes neither.
#[derive(PartialEq)]
pub(super) struct RegionKey {
    spec: crate::region::grid::RegionSpec,
    fields: [(crate::region::grid::GroundId, u32, u64); 2],
}

pub(super) fn region_key(grid: &RegionGrid) -> RegionKey {
    RegionKey {
        spec: grid.spec,
        fields: [&grid.inner, &grid.apron].map(|f| (f.ground_id(), f.res(), f.size_m.to_bits())),
    }
}

thread_local! {
    static KEPT: std::cell::RefCell<Vec<(RegionKey, Arc<Vec<CityFootprint>>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn keep(key: RegionKey, fps: Arc<Vec<CityFootprint>>) {
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        kept.retain(|(k, _)| *k != key);
        kept.push((key, fps));
        if kept.len() > KEPT_REGIONS {
            kept.remove(0);
        }
    });
}

/// The recorded cities' footprints in the region `grid` ([`footprints`] of the shipped table),
/// found once per region and thread. A footprint reads the drawn ground, not the land use, so
/// before and after [`paint_landuse`] alike give the same.
pub fn region_footprints(grid: &RegionGrid) -> Arc<Vec<CityFootprint>> {
    block_on(region_footprints_sliced(grid, &mut ()))
}

/// The same, stopping at `checkpoint` on the way.
async fn region_footprints_sliced(
    grid: &RegionGrid,
    checkpoint: &mut impl Checkpoint,
) -> Arc<Vec<CityFootprint>> {
    let key = region_key(grid);
    let found = KEPT.with(|kept| {
        kept.borrow()
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, fps)| fps.clone())
    });
    if let Some(fps) = found {
        return fps;
    }
    let cities = crate::settlement::recorded::shipped_cities();
    let fps = Arc::new(footprints_sliced(grid, cities, checkpoint).await);
    keep(key, fps.clone());
    fps
}

/// The first footprint built over within `margin_m` of direction `dir`, under its houses or a
/// skyline's towers: the city whose streets run there. The streets of Midtown were left out in
/// 1950 where their middles fell on tower ground, 53rd Street among them (Tony, 2026-12-30).
pub fn covering(fps: &[CityFootprint], dir: RenderDir, margin_m: f64) -> Option<&CityFootprint> {
    fps.iter().find(|fp| {
        fp.frame
            .dir_to_local(dir)
            .is_some_and(|(x, z)| fp.built_near_local(x, z, margin_m))
    })
}

/// Whether a city's houses or a skyline's towers are built over direction `dir`.
pub fn built_over(fps: &[CityFootprint], dir: RenderDir) -> bool {
    fps.iter().any(|fp| {
        fp.frame
            .dir_to_local(dir)
            .is_some_and(|(x, z)| fp.built_over_local(x, z))
    })
}

/// Whether any footprint's built cells lie within `margin_m` of direction `dir`.
pub fn covers(fps: &[CityFootprint], dir: RenderDir, margin_m: f64) -> bool {
    fps.iter().any(|fp| {
        fp.frame
            .dir_to_local(dir)
            .is_some_and(|(x, z)| fp.covers_local(x, z, margin_m))
    })
}

/// How far (m) a present-day city's farmland looks for built ground or water round it
/// ([`enclosed_farms`]).
pub const ENCLOSED_REACH_M: f64 = 2_500.0;
/// How far (m) a metro's open ground looks ([`CityFootprint::is_metro`]): a metro's airport,
/// cantonments and riverbeds leave gaps 3–6 km across that GHSL keeps unbuilt, wider than
/// [`ENCLOSED_REACH_M`], and lattice hamlets farmed them beside Karachi's runways in 1991
/// and today (bug shots, 2026-12-14).
pub const METRO_ENCLOSED_REACH_M: f64 = 5_000.0;
/// Of eight rays, how many must meet built ground or drawn water within [`ENCLOSED_REACH_M`]
/// for a texel to be enclosed, and how many of those must meet built ground.
pub const ENCLOSED_RAYS: usize = 7;
pub const ENCLOSED_BUILT_RAYS: usize = 3;
/// A texel at least this share built stops a ray as the city.
const ENCLOSED_BUILT_SHARE: f64 = 0.5;

/// What a ray of [`rays_enclose`] meets at one step.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ray {
    Open,
    Built,
    Water,
    /// Past the region's edge: the ray meets nothing further.
    Edge,
}

/// Whether [`ENCLOSED_RAYS`] of eight rays from a place meet built ground or water within
/// `steps` steps (diagonal rays take steps/√2 of their √2-long steps), [`ENCLOSED_BUILT_RAYS`]
/// of them built ground; `at(dc, dr, s)` says what the ray along `(dc, dr)` meets `s` steps out.
fn rays_enclose(steps: i32, mut at: impl FnMut(i32, i32, i32) -> Ray) -> bool {
    const RAYS: [(i32, i32); 8] = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let (mut hits, mut built_hits) = (0, 0);
    for (k, &(dc, dr)) in RAYS.iter().enumerate() {
        let reach = if dc != 0 && dr != 0 {
            (f64::from(steps) / std::f64::consts::SQRT_2).ceil() as i32
        } else {
            steps
        };
        for s in 1..=reach {
            match at(dc, dr, s) {
                Ray::Open => continue,
                Ray::Edge => {}
                Ray::Built => {
                    hits += 1;
                    built_hits += 1;
                }
                Ray::Water => hits += 1,
            }
            break;
        }
        // Give up once the rays left can't reach the count.
        if hits + (RAYS.len() - k - 1) < ENCLOSED_RAYS {
            return false;
        }
    }
    hits >= ENCLOSED_RAYS && built_hits >= ENCLOSED_BUILT_RAYS
}

/// The texels (row-major, `res` a side, `texel_m` apart) a present-day city encloses: less
/// than half built, with built ground (`covered`, each texel's built share) or water (`wet`
/// at a texel's column and row) within [`ENCLOSED_REACH_M`] along [`ENCLOSED_RAYS`] of eight
/// rays, [`ENCLOSED_BUILT_RAYS`] of them built. GHSL leaves a city's parks, army posts and
/// waste ground unbuilt, and there HYDE's farmland showed through as squares of crops: San
/// Francisco's Presidio in 1991.
pub fn enclosed_farms(
    res: u32,
    texel_m: f64,
    covered: &[f64],
    wet: impl Fn(u32, u32) -> bool,
) -> Vec<bool> {
    enclosed_within(res, texel_m, ENCLOSED_REACH_M, covered, covered, wet)
}

/// [`enclosed_farms`] with rays `reach_m` long, cast only from texels within that reach of
/// `near`'s built ground (a metro's, for [`METRO_ENCLOSED_REACH_M`]); the rays stop at any
/// city's built ground (`covered`) or water.
pub fn enclosed_within(
    res: u32,
    texel_m: f64,
    reach_m: f64,
    covered: &[f64],
    near: &[f64],
    wet: impl Fn(u32, u32) -> bool,
) -> Vec<bool> {
    let mut search = EnclosedSearch::new(res, texel_m, reach_m, covered, near);
    search.rows(0..res, &wet);
    search.enclosed
}

/// [`enclosed_within`], some rows at a time.
struct EnclosedSearch<'a> {
    res: i32,
    /// The rays' length, in texels.
    steps: i32,
    covered: &'a [f64],
    /// How many of the texels above and left of each corner are `near`'s built ground.
    near_sum: Vec<u32>,
    /// Rays from neighbouring texels cross repeatedly. The drawn water is sampled only on the
    /// first visit to an unbuilt texel, and only where a ray actually reaches it.
    water: Vec<Option<bool>>,
    enclosed: Vec<bool>,
}

impl<'a> EnclosedSearch<'a> {
    fn new(res: u32, texel_m: f64, reach_m: f64, covered: &'a [f64], near: &[f64]) -> Self {
        let n = res as usize;
        let mut near_sum = vec![0u32; (n + 1) * (n + 1)];
        for r in 0..n {
            for c in 0..n {
                let k = (r + 1) * (n + 1) + c + 1;
                near_sum[k] = u32::from(near[r * n + c] >= ENCLOSED_BUILT_SHARE)
                    + near_sum[k - 1]
                    + near_sum[k - (n + 1)]
                    - near_sum[k - (n + 2)];
            }
        }
        Self {
            res: res as i32,
            steps: (reach_m / texel_m).ceil().max(1.0) as i32,
            covered,
            near_sum,
            water: vec![None; n * n],
            enclosed: vec![false; n * n],
        }
    }

    /// Only texels with `near`'s built ground within the reach can be enclosed: the box sum says
    /// which.
    fn near_built(&self, c: i32, r: i32) -> bool {
        let (n, steps) = (self.res, self.steps);
        let (c0, r0) = ((c - steps).max(0), (r - steps).max(0));
        let (c1, r1) = ((c + steps + 1).min(n), (r + steps + 1).min(n));
        let s = |c: i32, r: i32| self.near_sum[(r * (n + 1) + c) as usize];
        s(c1, r1) + s(c0, r0) - s(c0, r1) - s(c1, r0) > 0
    }

    fn rows(&mut self, rows: Range<u32>, wet: &impl Fn(u32, u32) -> bool) {
        let (n, covered) = (self.res, self.covered);
        let at = |c: i32, r: i32| (r * n + c) as usize;
        for r in rows.start as i32..rows.end as i32 {
            for c in 0..n {
                if covered[at(c, r)] >= ENCLOSED_BUILT_SHARE || !self.near_built(c, r) {
                    continue;
                }
                self.enclosed[at(c, r)] = rays_enclose(self.steps, |dc, dr, s| {
                    let (cc, rr) = (c + dc * s, r + dr * s);
                    if !(0..n).contains(&cc) || !(0..n).contains(&rr) {
                        return Ray::Edge;
                    }
                    let k = at(cc, rr);
                    if covered[k] >= ENCLOSED_BUILT_SHARE {
                        Ray::Built
                    } else if *self.water[k].get_or_insert_with(|| wet(cc as u32, rr as u32)) {
                        Ray::Water
                    } else {
                        Ray::Open
                    }
                });
            }
        }
    }
}

/// Whether a present-day city encloses the place at `dir` ([`enclosed_farms`]'s rays, cast from
/// it at the inner field's texel spacing). A lattice village laid there would farm its fields in
/// the city's parks: San Francisco's Presidio drew two crop squares in 1991.
pub fn encloses(grid: &RegionGrid, fps: &[CityFootprint], dir: RenderDir) -> bool {
    if super::ghsl::epoch_for(grid.spec.snapshot.date()).is_none() {
        return false;
    }
    let near_metro = fps.iter().filter(|fp| fp.is_metro()).any(|fp| {
        fp.frame
            .dir_to_local(dir)
            .is_some_and(|(x, z)| fp.covers_local(x, z, METRO_ENCLOSED_REACH_M))
    });
    (covers(fps, dir, ENCLOSED_REACH_M) && encloses_within(grid, fps, dir, ENCLOSED_REACH_M))
        || (near_metro && encloses_within(grid, fps, dir, METRO_ENCLOSED_REACH_M))
}

/// [`encloses`]' rays, `reach_m` long.
fn encloses_within(grid: &RegionGrid, fps: &[CityFootprint], dir: RenderDir, reach_m: f64) -> bool {
    let region = grid.spec.frame().basis();
    let Some((x, z)) = region.dir_to_local(dir) else {
        return false;
    };
    let step_m = grid.inner.size_m / f64::from(grid.inner.res() - 1);
    let half = 0.5 * grid.inner.size_m;
    let steps = (reach_m / step_m).ceil().max(1.0) as i32;
    rays_enclose(steps, |dc, dr, s| {
        let (px, pz) = (
            x + f64::from(dc * s) * step_m,
            z + f64::from(dr * s) * step_m,
        );
        if px.abs() > half || pz.abs() > half {
            return Ray::Edge;
        }
        let here = region.local_to_dir(px, pz);
        let built = fps.iter().any(|fp| {
            fp.frame
                .dir_to_local(here)
                .is_some_and(|(fx, fz)| fp.built_over_local(fx, fz))
        });
        if built {
            Ray::Built
        } else if water_stands_over(grid, px, pz, WET_M) {
            Ray::Water
        } else {
            Ray::Open
        }
    })
}

/// Whether `fp` is a homestead city ([`crate::settlement::maya::lays_no_streets`]): its
/// districts are homesteads of round houses or patio groups, which the paint must not cover with a roofscape of
/// blocks and lanes, so it clears the city's ground of woods and leaves its built share alone.
fn homesteads(fp: &CityFootprint, age: YearsBp) -> bool {
    crate::settlement::maya::lays_no_streets(
        fp.style,
        render_to_geo(fp.frame.local_to_dir(0.0, 0.0)),
        age,
    )
}

/// Writes the footprints into the inner field's land use (module docs).
pub fn paint_landuse(grid: &mut RegionGrid, footprints: &[CityFootprint]) {
    block_on(paint_landuse_sliced(grid, footprints, &mut ()));
}

/// The same, stopping at `checkpoint` on the way.
async fn paint_landuse_sliced(
    grid: &mut RegionGrid,
    footprints: &[CityFootprint],
    checkpoint: &mut impl Checkpoint,
) {
    let mut shares = CityShares::new(grid, footprints);
    for fp in footprints {
        shares.add(fp, grid);
        checkpoint.checkpoint().await;
    }
    // A present-day city's parks and open ground keep no farmland ([`enclosed_farms`]). Not a
    // garden suburb's in the 1975 and 1990 epochs: those layers miss much of a leafy suburb even
    // at their lower cut-offs (`tools/bakers/bake_ghsl_cities.py`), so its gaps are mostly unseen houses,
    // not parks. Taken for parks, they lost HYDE's built share and grew woods up to the cells'
    // straight edges through Sandy Springs in 1991, lawn beyond.
    let modern = super::ghsl::epoch_for(grid.spec.snapshot.date())
        .is_some_and(|epoch| epoch.year > 1990 || !garden_suburb_region(grid));
    let mut enclosed = Vec::new();
    if modern && footprints.iter().any(|fp| fp.built().next().is_some()) {
        enclosed = shares
            .enclosed(grid, ENCLOSED_REACH_M, &shares.covered, checkpoint)
            .await;
        if !shares.metro.is_empty() {
            let wide = shares
                .enclosed(grid, METRO_ENCLOSED_REACH_M, &shares.metro, checkpoint)
                .await;
            for (e, w) in enclosed.iter_mut().zip(wide) {
                *e |= w;
            }
        }
    }
    shares.write(&enclosed, &mut grid.inner);
}

/// Rows of [`EnclosedSearch`] between two checkpoints.
const ENCLOSED_ROWS: u32 = 8;

/// What the footprints cover of each of the inner field's texels.
struct CityShares {
    covered: Vec<f64>,
    /// A homestead city's ground: cleared of woods, but no roofscape ([`homesteads`]).
    cleared: Vec<f64>,
    /// The built share the paint draws: the covered share times each city's roof fill.
    roofed: Vec<f64>,
    /// The metros' share alone, which the wider reach casts its rays from; empty without a metro.
    metro: Vec<f64>,
}

impl CityShares {
    fn new(grid: &RegionGrid, footprints: &[CityFootprint]) -> Self {
        let none = || vec![0.0f64; (grid.inner.res() * grid.inner.res()) as usize];
        let metro = footprints.iter().any(CityFootprint::is_metro);
        Self {
            covered: none(),
            cleared: none(),
            roofed: none(),
            metro: if metro { none() } else { Vec::new() },
        }
    }

    fn add(&mut self, fp: &CityFootprint, grid: &RegionGrid) {
        let region = grid.spec.frame().basis();
        let res = grid.inner.res();
        let size_m = grid.inner.size_m;
        let last = f64::from(res - 1);
        let texel_m = size_m / last;
        let side = fp.side();
        let homestead = homesteads(fp, grid.spec.snapshot);
        let fill = fp.roof_fill();
        let towers = fp.towers.iter().map(|&k| (k % side, k / side, 0));
        // Half a cell's side, in texels.
        let h = 0.5 * fp.cell_m / texel_m;
        for (i, j, _) in fp.built().chain(towers) {
            let (x, z) = fp.cell_centre(i, j);
            let Some((rx, rz)) = region.dir_to_local(fp.frame.local_to_dir(x, z)) else {
                continue;
            };
            // Each texel takes the share of its square the cell's square covers: rounded to
            // the nearest texel, 300 m cells on 293 m texels skipped a row or column every
            // ~40, seams of HYDE's built share through a present-day city.
            let col = (rx / size_m + 0.5) * last;
            let row = (rz / size_m + 0.5) * last;
            let overlap = |centre: f64, k: f64| {
                ((centre + h).min(k + 0.5) - (centre - h).max(k - 0.5)).max(0.0)
            };
            let span = |centre: f64| {
                let lo = (centre - h - 0.5).ceil().max(0.0);
                let hi = (centre + h + 0.5).floor().min(last);
                (lo as i64)..=(hi as i64)
            };
            for r in span(row) {
                let wr = overlap(row, r as f64);
                if wr <= 0.0 {
                    continue;
                }
                for c in span(col) {
                    let w = wr * overlap(col, c as f64);
                    if w > 0.0 {
                        let k = (r as u32 * res + c as u32) as usize;
                        if homestead {
                            self.cleared[k] += w;
                            continue;
                        }
                        self.covered[k] += w;
                        self.roofed[k] += w * fill;
                        if fp.is_metro() {
                            self.metro[k] += w;
                        }
                    }
                }
            }
        }
    }

    /// [`enclosed_within`] of the drawn water, stopping at `checkpoint` on the way.
    async fn enclosed(
        &self,
        grid: &RegionGrid,
        reach_m: f64,
        near: &[f64],
        checkpoint: &mut impl Checkpoint,
    ) -> Vec<bool> {
        let (res, size_m) = (grid.inner.res(), grid.inner.size_m);
        let last = f64::from(res - 1);
        let local = |k: u32| (f64::from(k) / last - 0.5) * size_m;
        let wet = |c: u32, r: u32| water_stands_over(grid, local(c), local(r), WET_M);
        let mut search = EnclosedSearch::new(res, size_m / last, reach_m, &self.covered, near);
        for first in (0..res).step_by(ENCLOSED_ROWS as usize) {
            search.rows(first..(first + ENCLOSED_ROWS).min(res), &wet);
            checkpoint.checkpoint().await;
        }
        search.enclosed
    }

    /// Writes the shares into `field`'s land use, without farmland on `enclosed` texels.
    fn write(&self, enclosed: &[bool], field: &mut Field) {
        for (texel, &n) in field.landuse_mut().iter_mut().zip(&self.cleared) {
            if n > 0.0 {
                let share = n.min(1.0) as f32;
                let was = decode_landuse_share(texel[LANDUSE_CLEARING]).unwrap_or(0.0);
                texel[LANDUSE_CLEARING] = encode_landuse_share(Some(was.max(share)));
            }
        }
        for (k, (texel, &n)) in field
            .landuse_mut()
            .iter_mut()
            .zip(&self.covered)
            .enumerate()
        {
            let roof = self.roofed[k].min(1.0) as f32;
            if enclosed.get(k).copied().unwrap_or(false) {
                // GHSL's ground, not HYDE's: its 15′ built share is a whole metro's mean (0.47 over
                // Montreal at Present), so a park drew as roofs and grew no trees (Mount Royal).
                let share = encode_landuse_share(Some(n.min(1.0) as f32));
                texel[LANDUSE_CROPLAND] = encode_landuse_share(Some(0.0));
                texel[LANDUSE_PASTURE] = encode_landuse_share(Some(0.0));
                texel[LANDUSE_BUILT] = share;
                texel[LANDUSE_CLEARING] = share;
                continue;
            }
            if n <= 0.0 {
                continue;
            }
            let share = n.min(1.0) as f32;
            let keep = |byte: u8| decode_landuse_share(byte).map_or(0.0, |v| v * (1.0 - share));
            let raise =
                |byte: u8, share: f32| decode_landuse_share(byte).map_or(share, |v| v.max(share));
            let unknown = texel.iter().all(|&b| b == LANDUSE_UNKNOWN);
            let mut out = *texel;
            out[LANDUSE_CROPLAND] = encode_landuse_share(Some(if unknown {
                0.0
            } else {
                keep(texel[LANDUSE_CROPLAND])
            }));
            out[LANDUSE_PASTURE] = encode_landuse_share(Some(if unknown {
                0.0
            } else {
                keep(texel[LANDUSE_PASTURE])
            }));
            out[LANDUSE_BUILT] = encode_landuse_share(Some(raise(texel[LANDUSE_BUILT], roof)));
            out[LANDUSE_CLEARING] =
                encode_landuse_share(Some(raise(texel[LANDUSE_CLEARING], share)));
            *texel = out;
        }
    }
}

/// Write the catalogue's footprints into land use. Only the build's immutable
/// catalogue can share the cache used by region_footprints and city walls.
pub fn lay(grid: &mut RegionGrid, cities: &[RecordedCity]) -> Arc<Vec<CityFootprint>> {
    block_on(lay_sliced(grid, cities, &mut ()))
}

/// The same, stopping at `checkpoint` on the way.
pub async fn lay_sliced(
    grid: &mut RegionGrid,
    cities: &[RecordedCity],
    checkpoint: &mut impl Checkpoint,
) -> Arc<Vec<CityFootprint>> {
    let fps = if std::ptr::eq(cities, crate::settlement::recorded::shipped_cities()) {
        region_footprints_sliced(grid, checkpoint).await
    } else {
        Arc::new(footprints_sliced(grid, cities, checkpoint).await)
    };
    checkpoint.checkpoint().await;
    paint_landuse_sliced(grid, &fps, checkpoint).await;
    fps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(_: f64, _: f64) -> Ground {
        Ground::Dry {
            slope: 0.0,
            bank: false,
        }
    }

    /// A built ring 40 texels across round open farmland: its middle is enclosed; farmland
    /// outside it, and in a bay open to one side, is not.
    /// The mapped outline over the middle of a city takes that city's lane colours, and so does a
    /// district there that is mapped under a name of its own.
    #[test]
    fn a_citys_outline_takes_its_own_lane_colours() {
        let year = YearCe(2026.0);
        let epoch = crate::settlement::city::ghsl::epoch_for(year).unwrap();
        for &(name, country, _) in crate::settlement::city::cycle_colours::CITIES {
            let city = crate::settlement::recorded::shipped_cities()
                .iter()
                .find(|c| c.name == name && c.country == country)
                .unwrap();
            let middle = city.centre.0;
            let outline = (epoch.cities.iter())
                .max_by(|a, b| {
                    let near = |c: &crate::settlement::city::ghsl::PackedCity| {
                        latlon_to_geo(c.at[0], c.at[1]).0.dot(middle)
                    };
                    near(a).total_cmp(&near(b))
                })
                .unwrap();
            let own = crate::settlement::city::street_detail::country_style(name, country, year);
            for called in [&outline.name, "Old Town"] {
                let style = street_style_near(called, outline.at, year);
                assert_eq!(style.lanes(), own.lanes(), "{name}, as {called}");
                assert_eq!(style.lane_crossings(), own.lane_crossings());
            }
        }
    }

    #[test]
    fn a_present_day_citys_parks_keep_no_farmland_but_its_fringe_does() {
        let res = 101u32;
        let texel_m = 300.0;
        let mut covered = vec![0.0; (res * res) as usize];
        let centre = 50.0;
        for r in 0..res {
            for c in 0..res {
                let d = (f64::from(c) - centre).hypot(f64::from(r) - centre);
                // The ring, with a gap 6 texels wide to the east (a bay of fields).
                let bay = c > 50 && (r as i32 - 50).abs() <= 3;
                if (4.0..20.0).contains(&d) && !bay {
                    covered[(r * res + c) as usize] = 1.0;
                }
            }
        }
        let enclosed = enclosed_farms(res, texel_m, &covered, |_, _| false);
        let at = |c: u32, r: u32| enclosed[(r * res + c) as usize];
        assert!(at(50, 50), "the park in the middle");
        assert!(at(50, 47), "beside it");
        assert!(!at(50, 20), "outside the ring, open to the north");
        assert!(!at(90, 90), "far outside");
        assert!(!at(65, 50), "in the bay, open to the east");
        // Water closes the sky over the bay as the city does: a shore park is enclosed.
        let sampled = std::cell::RefCell::new(std::collections::HashSet::new());
        let wet = |c: u32, r: u32| {
            assert!(sampled.borrow_mut().insert((c, r)), "resampled {c}, {r}");
            c >= 72
        };
        let enclosed = enclosed_farms(res, texel_m, &covered, wet);
        assert!(
            enclosed[(50 * res + 65) as usize],
            "a bay closed by the sea"
        );
        // Nothing near built ground is enclosed in the open.
        let lone = enclosed_farms(res, texel_m, &vec![0.0; (res * res) as usize], |_, _| true);
        assert!(lone.iter().all(|&e| !e));
    }

    /// Central Park is enclosed by Manhattan's built cells and towers at the present stop, so
    /// no lattice village farms it; in 1929 (before GHSL) and out in the country, nothing is.
    #[test]
    fn a_present_day_park_turns_lattice_villages_away() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let grid = |year: i32| {
            let spec = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(40.78, -73.97)),
                    YearsBp::of_year(year),
                    1,
                )
            };
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n])
            };
            RegionGrid {
                spec,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            }
        };
        let at = |lat, lon| geo_to_render(latlon_to_geo(lat, lon));
        let park = at(40.7812, -73.9665);
        let now = grid(2026);
        let fps = footprints(&now, crate::settlement::recorded::shipped_cities());
        assert!(encloses(&now, &fps, park), "Central Park now");
        assert!(
            !encloses(&now, &fps, at(41.30, -74.40)),
            "the Hudson Highlands' farms"
        );
        let then = grid(1929);
        let fps = footprints(&then, crate::settlement::recorded::shipped_cities());
        assert!(!encloses(&then, &fps, park), "Central Park in 1929");
    }

    /// The browser lays a region's cities between frames, so the work stops often: at least for
    /// every city and every few rows of the search for parks.
    #[test]
    fn a_present_day_region_is_laid_in_many_steps() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        struct Stops(usize);
        impl Checkpoint for Stops {
            async fn checkpoint(&mut self) {
                self.0 += 1;
                futures_lite::future::yield_now().await;
            }
        }
        let spec = RegionSpec {
            inner_res: 257,
            apron_res: 65,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(40.78, -73.97)),
                YearsBp::of_year(2026),
                1,
            )
        };
        let field = |res: u32, size: f64| {
            let n = (res * res) as usize;
            Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n])
        };
        let mut grid = RegionGrid {
            spec,
            inner: field(257, REGION_SIZE_M),
            apron: field(65, APRON_SIZE_M),
            boulders: vec![],
        };
        let mut whole = grid.clone();
        let cities = crate::settlement::recorded::shipped_cities();
        let mut stops = Stops(0);
        let fps = block_on(lay_sliced(&mut grid, cities, &mut stops));
        assert!(fps.len() > 5, "{}", fps.len());
        // Each city found and painted, and both reaches of the search (New York is a metro).
        let least = 2 * fps.len() + 2 * 257usize.div_ceil(ENCLOSED_ROWS as usize);
        assert!(stops.0 >= least, "{} of {least}", stops.0);
        lay(&mut whole, cities);
        assert!(grid.inner.landuse() == whole.inner.landuse());
        assert!(grid.inner.landuse().iter().any(|t| t[LANDUSE_BUILT] > 0));
    }

    /// Karachi's gaps (bug shots, 2026-12-14): GHSL leaves its airport, cantonments and the
    /// Malir riverbed unbuilt, gaps 3–5 km across, so a town's 2.5 km rays found them open and
    /// lattice hamlets farmed them in 1991 and today. A metro's rays reach 5 km; the desert
    /// beyond the city stays open.
    #[test]
    fn a_metros_wide_gaps_are_enclosed_but_the_desert_beyond_is_not() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let grid = |year: i32| {
            let spec = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(24.9065, 67.1608)),
                    YearsBp::of_year(year),
                    1,
                )
            };
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                Field::dry(res, size, vec![20.0; n], vec![[0; 4]; n])
            };
            RegionGrid {
                spec,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            }
        };
        let at = |lat, lon| geo_to_render(latlon_to_geo(lat, lon));
        for (year, gap) in [(1991, at(24.9065, 67.1608)), (2026, at(24.895, 67.18))] {
            let g = grid(year);
            let fps = footprints(&g, crate::settlement::recorded::shipped_cities());
            let karachi = fps.iter().find(|f| f.name == "Karachi").expect("Karachi");
            assert!(karachi.is_metro(), "{year}");
            assert!(!covers(&fps, gap, 0.0), "{year}: the gap is unbuilt");
            assert!(
                !encloses_within(&g, &fps, gap, ENCLOSED_REACH_M),
                "{year}: a town's reach finds it open"
            );
            assert!(encloses(&g, &fps, gap), "{year}: the metro encloses it");
            assert!(
                !encloses(&g, &fps, at(24.95, 67.40)),
                "{year}: the desert east"
            );
        }
    }

    /// Karachi's people (GHS-POP): about 7 million in 1990 and 20 million in 2025 live in its
    /// built cells, not the 3 and 4 million a metro's 100 a hectare gave it, so its districts
    /// fill their blocks. A city thinner than its style keeps the style's density.
    #[test]
    fn a_modern_city_takes_its_real_density_where_that_is_higher() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let grid = |year: i32, lat: f64, lon: f64| {
            let spec = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(lat, lon)),
                    YearsBp::of_year(year),
                    1,
                )
            };
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                Field::dry(res, size, vec![20.0; n], vec![[0; 4]; n])
            };
            RegionGrid {
                spec,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            }
        };
        let city = |year: i32, lat: f64, lon: f64, name: &str| {
            footprints(
                &grid(year, lat, lon),
                crate::settlement::recorded::shipped_cities(),
            )
            .into_iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} at {year}"))
        };
        for (year, millions, per_ha) in [
            (1991, 7.0..7.7, 200.0..260.0),
            (2026, 19.0..21.0, 420.0..500.0),
        ] {
            let k = city(year, 24.9, 67.1, "Karachi");
            assert!(
                millions.contains(&(k.people / 1e6)),
                "{year}: {:.1}M",
                k.people / 1e6
            );
            assert!(
                per_ha.contains(&k.people_per_ha),
                "{year}: {:.0}",
                k.people_per_ha
            );
        }
        let houston = city(2026, 29.76, -95.37, "Houston");
        assert_eq!(
            houston.people_per_ha,
            density_per_ha(houston.style),
            "Houston"
        );
    }

    /// HYDE's 15′ built share is a metro's mean, enough to roof a park over; at the present
    /// stop Central Park keeps only what GHSL builds there, and in 1929 HYDE's shares stand.
    /// Midtown's cells cover all its texels: no seams where 300 m cells fall on 293 m texels.
    #[test]
    fn a_present_day_park_keeps_ghsl_ground_not_hydes_metro_built_share() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let hyde = [
            encode_landuse_share(Some(0.25)),
            encode_landuse_share(Some(0.0)),
            encode_landuse_share(Some(0.47)),
            encode_landuse_share(Some(0.72)),
        ];
        let grid = |year: i32| {
            let spec = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(40.78, -73.97)),
                    YearsBp::of_year(year),
                    1,
                )
            };
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                let mut f = Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n]);
                f.landuse_mut().fill(hyde);
                f
            };
            RegionGrid {
                spec,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            }
        };
        let texel = |g: &RegionGrid, lat: f64, lon: f64| {
            let (x, z) = g
                .spec
                .frame()
                .basis()
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            let last = f64::from(g.inner.res() - 1);
            let col = ((x / g.inner.size_m + 0.5) * last).round() as u32;
            let row = ((z / g.inner.size_m + 0.5) * last).round() as u32;
            (col, row)
        };
        let share = |g: &RegionGrid, (c, r): (u32, u32), ch: usize| {
            decode_landuse_share(g.inner.landuse()[(r * g.inner.res() + c) as usize][ch])
                .unwrap_or_else(|| panic!("unknown {ch} at {c},{r}"))
        };
        let mut now = grid(2026);
        let fps = footprints(&now, crate::settlement::recorded::shipped_cities());
        paint_landuse(&mut now, &fps);
        let park = texel(&now, 40.7812, -73.9665);
        assert!(
            share(&now, park, LANDUSE_BUILT) < 0.05,
            "Central Park's roofs"
        );
        assert!(
            share(&now, park, LANDUSE_CLEARING) < 0.05,
            "Central Park's trees"
        );
        assert_eq!(share(&now, park, LANDUSE_CROPLAND), 0.0);
        let (c0, r0) = texel(&now, 40.752, -73.985);
        let mut thin = Vec::new();
        for dr in -3..=3i32 {
            for dc in -3..=3i32 {
                let t = ((c0 as i32 + dc) as u32, (r0 as i32 + dr) as u32);
                let b = share(&now, t, LANDUSE_BUILT);
                if b < 0.9 {
                    thin.push((dc, dr, b));
                }
            }
        }
        assert!(
            thin.len() <= 3 && thin.iter().all(|t| t.2 >= 0.6),
            "Midtown's thinly built texels: {thin:?}"
        );
        let mut then = grid(1929);
        let fps = footprints(&then, crate::settlement::recorded::shipped_cities());
        paint_landuse(&mut then, &fps);
        let park = texel(&then, 40.7812, -73.9665);
        assert!(share(&then, park, LANDUSE_BUILT) >= 0.46, "HYDE's in 1929");
    }

    /// A thinly settled city paints thin roofs: Chan Chan's 45 people a hectare (a plaza town's
    /// 150) stands a third of its houses, and its built share is a third of its cells' cover,
    /// where it drew a whole town's roofs and streets under them (1350 renders, 2026-12-21). Its
    /// ground is still cleared and unfarmed between the houses, and a full town paints whole.
    #[test]
    fn a_thinly_settled_city_paints_thin_roofs() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let grid = |lat: f64, lon: f64, year: i32| {
            let spec = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(lat, lon)),
                    YearsBp::of_year(year),
                    1,
                )
            };
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                let mut f = Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n]);
                f.landuse_mut()
                    .fill([encode_landuse_share(Some(0.3)), 0, 0, 0]);
                f
            };
            RegionGrid {
                spec,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            }
        };
        let at_centre = |g: &RegionGrid, ch: usize| {
            let mid = g.inner.res() / 2;
            decode_landuse_share(g.inner.landuse()[(mid * g.inner.res() + mid) as usize][ch])
                .unwrap()
        };
        for (name, lat, lon, year, fill) in [
            ("Chanchan", -8.106, -79.07454, 1350, 45.0 / 150.0),
            ("Florence", 43.77103, 11.248, 1450, 1.0),
        ] {
            let mut g = grid(lat, lon, year);
            let fps = footprints(&g, crate::settlement::recorded::shipped_cities());
            let fp = fps.iter().find(|f| f.name == name).expect(name);
            assert!(
                (fp.roof_fill() - fill).abs() < 0.01,
                "{name}: {}",
                fp.roof_fill()
            );
            paint_landuse(&mut g, &fps);
            let built = f64::from(at_centre(&g, LANDUSE_BUILT));
            assert!((built - fill).abs() < 0.02, "{name}'s built share {built}");
            assert!(at_centre(&g, LANDUSE_CLEARING) > 0.98, "{name}'s clearing");
            assert_eq!(at_centre(&g, LANDUSE_CROPLAND), 0.0, "{name}'s fields");
        }
    }

    #[test]
    fn audited_city_cores_follow_their_dated_locations() {
        use crate::geo::latlon_to_geo;
        for (name, centre, exterior) in [
            ("Jaipur", [26.9227, 75.823], [26.91962, 75.78781]),
            ("Surat", [21.19594, 72.83023], [21.19752, 72.80241]),
        ] {
            let ring = historical_core(name, YearCe(1929.0)).unwrap();
            assert!(ring.contains(latlon_to_geo(centre[0], centre[1])), "{name}");
            assert!(
                !ring.contains(latlon_to_geo(exterior[0], exterior[1])),
                "{name}"
            );
            assert!(historical_core(name, YearCe(2026.0)).is_none());
        }
        let age = YearsBp::of_year(1526);
        for (name, lat, lon) in [
            ("Osaka", 34.685, 135.525),
            ("Surabaya", -7.2302, 112.7429),
            ("Munich", 48.13674, 11.57676),
        ] {
            let city = crate::settlement::recorded::shipped_cities()
                .iter()
                .find(|c| c.name == name && c.years.contains(&YearCe(1526.0)))
                .unwrap();
            assert_eq!((city.lat_deg, city.lon_deg), (lat, lon));
            assert!(
                eligible_record(city, city.people_at(age).unwrap(), age),
                "{name}"
            );
        }
    }

    #[test]
    fn growth_on_open_ground_takes_its_area_round_the_centre() {
        let cells = grow(CELL_M, 40, 1_000, 7, None, None, flat);
        let built = cells.iter().filter(|c| **c > 0).count();
        assert_eq!(built, 1_000);
        // Round-ish: nothing farther than twice the disc's radius.
        let r = (1_000.0 / std::f64::consts::PI).sqrt() * CELL_M;
        for (k, &c) in cells.iter().enumerate() {
            if c > 0 {
                let (x, z) = cell_centre(CELL_M, 40, k as u32 % 80, k as u32 / 80);
                assert!(x.hypot(z) < 2.0 * r, "{x} {z}");
            }
        }
        // The centre is the core.
        let centre = cells[(40 * 80 + 40) as usize];
        assert!(centre > 240, "{centre}");
    }

    #[test]
    fn two_centres_share_the_same_occupied_area() {
        let cells = grow(100.0, 40, 80, 7, None, Some((-1900.0, 600.0)), flat);
        assert_eq!(cells.iter().filter(|c| **c > 0).count(), 80);
        assert!(cells[40 * 80 + 40] > 0);
        assert!(cells[46 * 80 + 21] > 0);
    }

    #[test]
    fn a_narrow_river_through_a_city_leaves_no_empty_squares() {
        // A river 25 m wide through the middles of a column of cells, and a lake three cells wide.
        let river = |x: f64, _z: f64| (x - 250.0).abs() < 12.5;
        let lake = |x: f64, z: f64| (x + 550.0).abs() < 150.0 && z.abs() < 150.0;
        let wet = |x: f64, z: f64| river(x, z) || lake(x, z);
        // A city 2 km across on the dry cells of both banks.
        let (half, side) = (20, 40);
        let centre = |k: usize| cell_centre(CELL_M, half, k as u32 % side, k as u32 / side);
        let grown: Vec<u8> = (0..(side * side) as usize)
            .map(|k| {
                let (x, z) = centre(k);
                let dry = x.hypot(z) < 1_000.0 && !wet(x, z);
                if dry { 200 } else { 0 }
            })
            .collect();
        let mut cells = grown.clone();
        build_riversides(&mut cells, side, |i, j| {
            let (x, z) = cell_centre(CELL_M, half, i, j);
            wet(x, z) && !mostly_wet(x, z, CELL_M, wet)
        });
        for (k, (&now, &was)) in cells.iter().zip(&grown).enumerate() {
            let (x, z) = centre(k);
            if river(x, z) && z.abs() < 900.0 {
                assert_eq!(now, 200, "an empty square at {x}, {z}");
            } else if !river(x, z) || z.abs() > 1_050.0 {
                // The lake stays open, and the city goes no farther out along the river.
                assert_eq!(now, was, "{x}, {z}");
            }
        }
    }

    #[test]
    fn growth_crosses_a_river_but_never_builds_on_it() {
        // A river 300 m wide running north–south through the centre.
        let river = |x: f64, _z: f64| {
            if x.abs() < 150.0 {
                Ground::Water
            } else {
                Ground::Dry {
                    slope: 0.0,
                    bank: x.abs() < 450.0,
                }
            }
        };
        let cells = grow(CELL_M, 40, 800, 3, None, None, river);
        let mut east = 0;
        let mut west = 0;
        for (k, &c) in cells.iter().enumerate() {
            if c == 0 {
                continue;
            }
            let (x, _) = cell_centre(CELL_M, 40, k as u32 % 80, k as u32 / 80);
            assert!(x.abs() >= 150.0, "built on the river at {x}");
            if x > 0.0 {
                east += 1;
            } else {
                west += 1;
            }
        }
        assert!(east > 200 && west > 200, "{east} {west}");
    }

    #[test]
    fn the_far_bank_opposite_the_centre_is_no_outskirt() {
        // The centre on the west bank of a river one cell wide.
        let river = |x: f64, _z: f64| {
            if (300.0..400.0).contains(&x) {
                Ground::Water
            } else {
                Ground::Dry {
                    slope: 0.0,
                    bank: false,
                }
            }
        };
        let cells = grow(CELL_M, 40, 3_500, 3, None, None, river);
        let across = cells[40 * 80 + 45];
        assert!(across > 220, "{across}");
        // It still counts as farther off than ground at the same distance on the near bank.
        assert!(across < cells[40 * 80 + 34], "{across}");
    }

    #[test]
    fn growth_strings_along_a_bank() {
        // A shore along z = 0 (sea to the south); the bank is cheaper than inland.
        let shore = |_x: f64, z: f64| {
            if z > 0.0 {
                Ground::Water
            } else {
                Ground::Dry {
                    slope: 0.0,
                    bank: z > -300.0,
                }
            }
        };
        let cells = grow(CELL_M, 60, 600, 5, None, None, shore);
        let (mut wide, mut deep) = (0.0f64, 0.0f64);
        for (k, &c) in cells.iter().enumerate() {
            if c > 0 {
                let (x, z) = cell_centre(CELL_M, 60, k as u32 % 120, k as u32 / 120);
                wide = wide.max(x.abs());
                deep = deep.max(-z);
            }
        }
        assert!(wide > deep * 1.25, "{wide} {deep}");
    }

    #[test]
    fn steep_ground_is_left_out() {
        let hill = |x: f64, _z: f64| Ground::Dry {
            slope: if x > 500.0 { 0.4 } else { 0.0 },
            bank: false,
        };
        let cells = grow(CELL_M, 40, 400, 1, None, None, hill);
        for (k, &c) in cells.iter().enumerate() {
            if c > 0 {
                let (x, _) = cell_centre(CELL_M, 40, k as u32 % 80, k as u32 / 80);
                assert!(x <= 500.0, "{x}");
            }
        }
    }

    #[test]
    fn a_planned_capital_is_a_rectangle_wider_than_deep() {
        let cells = rectangle(CELL_M, 60, 6_200, flat);
        let built = cells.iter().filter(|c| **c > 0).count();
        assert!((6_000..6_500).contains(&built), "{built}");
        let (mut wide, mut deep) = (0.0f64, 0.0f64);
        for (k, &c) in cells.iter().enumerate() {
            if c > 0 {
                let (x, z) = cell_centre(CELL_M, 60, k as u32 % 120, k as u32 / 120);
                wide = wide.max(x.abs());
                deep = deep.max(z.abs());
            }
        }
        assert!((wide / deep - WARDS_ASPECT).abs() < 0.1, "{wide} {deep}");
    }

    #[test]
    fn densities_put_beijing_near_its_walled_area() {
        // About a million people in 1776 at the walled capitals' density: about 62 km².
        let ha = 1_000_000.0 / density_per_ha(Style::Wards);
        assert!((5_500.0..7_500.0).contains(&ha), "{ha}");
    }

    fn dry_region(lat: f64, lon: f64, age: YearsBp) -> RegionGrid {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let spec = RegionSpec {
            inner_res: 129,
            apron_res: 65,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), age, 1)
        };
        let field = |res: u32, size: f64| {
            let n = (res * res) as usize;
            Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n])
        };
        RegionGrid {
            spec,
            inner: field(129, REGION_SIZE_M),
            apron: field(65, APRON_SIZE_M),
            boulders: vec![],
        }
    }

    /// Manila, Quezon City and Caloocan in 1950 (review, 2026-12-22): each grown alone runs
    /// into its neighbours, and together they share no cell.
    #[test]
    fn cities_grown_together_share_no_ground() {
        let age = YearsBp::of_year(1950);
        let grid = dry_region(14.61, 121.0, age);
        let shared = |fps: &[CityFootprint]| {
            let mut cells = 0;
            for (n, fp) in fps.iter().enumerate() {
                for (k, _) in fp.cells.iter().enumerate().filter(|(_, v)| **v > 0) {
                    let side = fp.side();
                    let (x, z) = cell_centre(fp.cell_m, fp.half, k as u32 % side, k as u32 / side);
                    let dir = fp.frame.local_to_dir(x, z);
                    cells += usize::from(fps[..n].iter().any(|o| {
                        o.frame
                            .dir_to_local(dir)
                            .is_some_and(|(x, z)| o.covers_local(x, z, 0.))
                    }));
                }
            }
            cells
        };
        let cities = crate::settlement::recorded::shipped_cities();
        let laid = footprints(&grid, cities);
        assert!(laid.len() >= 3, "{}", laid.len());
        let alone: Vec<_> = laid
            .iter()
            .filter_map(|fp| cities.iter().find(|c| c.name == fp.name))
            .map(|c| footprint_of(&grid, c, c.people_at(age).unwrap(), age))
            .collect();
        assert!(shared(&alone) > 100, "{}", shared(&alone));
        assert_eq!(shared(&laid), 0);
        // The largest keeps all its ground.
        let built = |fp: &CityFootprint| fp.cells.iter().filter(|&&v| v > 0).count();
        assert_eq!(built(&laid[0]), built(&alone[0]));
    }

    #[test]
    fn city_cache_tracks_ground_revisions_in_either_order() {
        let mut grid = dry_region(-20.27, 30.93, YearsBp::of_year(1350));
        let cities = crate::settlement::recorded::shipped_cities();
        let first = lay(&mut grid, cities);
        assert!(first.iter().any(|fp| fp.name == "Zimbabwe"));
        let mut other = grid.clone();
        assert!(Arc::ptr_eq(&first, &region_footprints(&other)));
        let walls = super::super::walls::region_walls(&grid);
        // Flood the city without touching any texel the sampled key read.
        for (i, water) in other.inner.water_level_m_mut().iter_mut().enumerate() {
            if !i.is_multiple_of(97) {
                *water = 200.;
            }
        }
        let changed = region_footprints(&other);
        assert_ne!(*first, *changed);
        assert_eq!(*changed, footprints(&other, cities));
        assert!(!Arc::ptr_eq(
            &walls,
            &super::super::walls::region_walls(&other)
        ));
        assert!(Arc::ptr_eq(&first, &region_footprints(&grid)));
        other.apron.water_level_m_mut()[1] += 2.0;
        assert!(!Arc::ptr_eq(&changed, &region_footprints(&other)));
        let key = region_key(&other);
        other.inner.elevation_m_mut()[1] += 1.;
        assert!(key != region_key(&other));
        let key = region_key(&other);
        other.inner.river_mut()[1] = [0; 4];
        assert!(key != region_key(&other));
        let key = region_key(&other);
        other.inner.ground_features_mut().clear();
        assert!(key != region_key(&other));
        let custom = lay(&mut grid, &[]);
        assert!(!custom.iter().any(|fp| fp.name == "Zimbabwe"));
        assert!(Arc::ptr_eq(&first, &region_footprints(&grid)));
    }

    /// Great Zimbabwe in 1350: a homestead city's footprint clears its ground of woods but
    /// paints no roofscape of blocks and lanes over it (its built share stays HYDE's), where a
    /// city of streets raises its built share.
    #[test]
    fn a_homestead_city_clears_its_ground_but_paints_no_roofscape() {
        use crate::geo::latlon_to_geo;
        let mut grid = dry_region(-20.27, 30.93, YearsBp::of_year(1350));
        let fps = footprints(&grid, crate::settlement::recorded::shipped_cities());
        let zimbabwe = fps
            .iter()
            .find(|f| f.name == "Zimbabwe")
            .expect("Great Zimbabwe lays a footprint");
        assert!(
            homesteads(zimbabwe, YearsBp::of_year(1350)),
            "{:?}",
            zimbabwe.style
        );
        paint_landuse(&mut grid, &fps);
        let (x, z) = grid
            .spec
            .frame()
            .basis()
            .dir_to_local(geo_to_render(latlon_to_geo(-20.2667, 30.9333)))
            .unwrap();
        let last = f64::from(grid.inner.res() - 1);
        let col = ((x / grid.inner.size_m + 0.5) * last).round() as u32;
        let row = ((z / grid.inner.size_m + 0.5) * last).round() as u32;
        let texel = grid.inner.landuse()[(row * grid.inner.res() + col) as usize];
        assert!(decode_landuse_share(texel[LANDUSE_BUILT]).unwrap_or(0.0) < 0.01);
        // 100 m cells on the test grid's 293 m texels: about half of each.
        assert!(decode_landuse_share(texel[LANDUSE_CLEARING]).unwrap() > 0.3);
        // Córdoba's medina in 1026 raises its built share.
        let mut grid = dry_region(37.885, -4.78, YearsBp(1000.0));
        let fps = footprints(&grid, crate::settlement::recorded::shipped_cities());
        assert!(!fps.iter().any(|fp| homesteads(fp, YearsBp(1000.0))));
        paint_landuse(&mut grid, &fps);
        assert!(
            grid.inner
                .landuse()
                .iter()
                .any(|t| decode_landuse_share(t[LANDUSE_BUILT]).unwrap_or(0.0) > 0.5)
        );
    }

    #[test]
    fn atlas_replaces_each_grown_city_only_at_the_interwar_stop() {
        use crate::settlement::city::fabric;
        use crate::settlement::{atlas, recorded};
        // Toronto's traced outline stands from 1920 to 1960.
        for (year, traced) in [(1776., 0), (1928., 1), (1930., 1), (1991., 0), (2026., 0)] {
            assert_eq!(atlas::surveys(YearCe(year)).len(), traced, "{year}");
        }
        let surveys = atlas::surveys(YearCe(1929.));
        assert_eq!(surveys.len(), 11);
        for survey in surveys {
            let [lat, lon] = survey.city.at;
            let grid = dry_region(lat, lon, YearsBp::of_year(1929));
            let records = recorded::shipped_cities();
            assert_eq!(
                records.iter().filter(|c| survey.matches(c)).count(),
                1,
                "{}",
                survey.city.name
            );
            let fps = footprints(&grid, records);
            let mut city = fps.iter().filter(|fp| fp.name == survey.city.name);
            let fp = city.next().expect("mapped city");
            assert!(city.next().is_none(), "double footprint for {}", fp.name);
            assert_eq!(fp.atlas, survey.blocks);
            assert!(fp.area_ha() > 0. && fp.people_per_ha > 0.);
            assert!(
                fp.cells
                    .iter()
                    .zip(&survey.city.cells)
                    .all(|(&actual, &mapped)| actual == 0 || actual == mapped)
            );
            let districts = fabric::districts(fp);
            assert!(
                districts.iter().any(|(_, d)| d.atlas == survey.blocks[1]),
                "{}",
                fp.name
            );
            if fp.name == "London" {
                assert!(
                    districts
                        .iter()
                        .any(|(_, d)| d.atlas.is_some_and(|b| b.hectares == 3.3))
                );
                assert_eq!(fp.atlas[1].unwrap().hectares, 5.6);
            }
            if fp.name == "Accra" {
                assert!(fp.atlas[0].is_none());
                assert_eq!(fp.atlas[1].unwrap().grid_percent, 41);
            }
        }
    }

    /// Toronto's past city stands on its harbour, as wide as the maps of its time show it: the
    /// tables' point is in Davisville, 5.5 km inland, and a city grown there from the usual 120
    /// people a hectare left Liberty Village and the Distillery among fields (Tony, 2026-12-30).
    #[test]
    fn old_toronto_covers_the_ground_its_maps_show() {
        let shipped = crate::settlement::recorded::shipped_cities();
        let davisville = (43.7001, -79.3880);
        let liberty_village = (43.6388, -79.4215);
        let distillery = (43.6503, -79.3596);
        let crescent_town = (43.6950, -79.2930);
        for (year, hectares, city, country) in [
            (
                1900,
                2700.0..3100.0,
                &[liberty_village, distillery][..],
                &[davisville][..],
            ),
            (
                1929,
                9000.0..10_000.0,
                &[liberty_village, distillery, davisville],
                &[crescent_town],
            ),
            (
                1950,
                9000.0..10_000.0,
                &[liberty_village, distillery, davisville],
                &[],
            ),
        ] {
            let grid = dry_region(43.66, -79.39, YearsBp::of_year(year));
            let fps = footprints(&grid, shipped);
            let mut named = fps.iter().filter(|fp| fp.name == "Toronto");
            let fp = named.next().expect("Toronto stands");
            assert!(named.next().is_none(), "one Toronto in {year}");
            let covers = |&(lat, lon): &(f64, f64)| {
                let (x, z) = fp
                    .frame
                    .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                    .expect("near the city");
                fp.built_over_local(x, z)
            };
            assert!(
                hectares.contains(&fp.area_ha()),
                "{year}: {} ha",
                fp.area_ha()
            );
            assert!(
                (60.0..110.0).contains(&fp.people_per_ha),
                "{year}: {}",
                fp.people_per_ha
            );
            assert!(city.iter().all(covers), "{year}: the city's own quarters");
            assert!(!country.iter().any(covers), "{year}: country still");
        }
    }

    #[test]
    fn carthage_has_city_blocks_on_byrsa_in_both_urban_phases() {
        use crate::geo::geo_to_latlon;
        for (year, plan) in [
            (-170, Some(Style::Hippodamian)),
            (-99, None),
            (200, Some(Style::Castrum)),
        ] {
            let grid = dry_region(36.853056, 10.323056, YearsBp::of_year(year));
            let fps = footprints(&grid, crate::settlement::recorded::shipped_cities());
            let mut city = fps.iter().filter(|f| f.name == "Carthage");
            let first = city.next();
            assert_eq!(first.map(|f| f.style), plan, "{year}");
            assert!(city.next().is_none());
            if let Some(f) = first {
                let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(f.frame.center)));
                assert!((lat - 36.853056).abs() < 0.001 && (lon - 10.323056).abs() < 0.001);
                assert!(f.area_ha() > 100., "{} ha", f.area_ha());
            }
        }
    }

    /// Córdoba in 1026 (its caliphate's capital, some 270,000 people) lays a medina's footprint
    /// round the Great Mosque on the Guadalquivir: the city table's point stood 21 km north-west
    /// in the Sierra Morena until `points.json` moved it.
    #[test]
    fn cordoba_in_1026_is_a_medina_round_its_mosque() {
        use crate::geo::geo_to_latlon;
        let grid = dry_region(37.885, -4.78, YearsBp(1000.0));
        let fps = footprints(&grid, crate::settlement::recorded::shipped_cities());
        let cordoba = fps
            .iter()
            .find(|f| f.name == "Cordoba")
            .expect("Córdoba lays a footprint");
        let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(cordoba.frame.center)));
        assert!(
            (lat - 37.879).abs() < 0.01 && (lon + 4.779).abs() < 0.01,
            "{lat}, {lon}"
        );
        assert_eq!(cordoba.style, Style::Medina);
        assert!(cordoba.area_ha() > 800.0, "{} ha", cordoba.area_ha());
    }
    /// Sandy Springs in 1991: the 1990 layer misses most of its leafy streets, so its gaps
    /// keep HYDE's built share (the far lawn) rather than reading as parks; the Present's
    /// footprints still take their enclosed ground for parks.
    #[test]
    fn a_garden_suburbs_1990_gaps_are_not_parks() {
        use crate::geo::latlon_to_geo;
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let hyde = [
            encode_landuse_share(Some(0.25)),
            encode_landuse_share(Some(0.1)),
            encode_landuse_share(Some(0.2)),
            encode_landuse_share(Some(0.3)),
        ];
        let open = |year: i32| {
            let spec = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(33.935, -84.360)),
                    YearsBp::of_year(year),
                    1,
                )
            };
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                let mut f = Field::dry(res, size, vec![300.0; n], vec![[0; 4]; n]);
                f.landuse_mut().fill(hyde);
                f
            };
            let mut grid = RegionGrid {
                spec,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            };
            assert!(garden_suburb_region(&grid), "{year}");
            let fps = footprints(&grid, crate::settlement::recorded::shipped_cities());
            paint_landuse(&mut grid, &fps);
            grid.inner
                .landuse()
                .iter()
                .filter(|t| decode_landuse_share(t[LANDUSE_BUILT]) == Some(0.0))
                .count()
        };
        assert_eq!(open(1991), 0, "1991's gaps took for parks");
        assert!(open(2026) > 0, "the Present's parks");
    }
}
