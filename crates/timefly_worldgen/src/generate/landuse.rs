//! The land-use field (M5 plan, Task 9): per texel, `[cropland, pasture, built, clearing]`
//! ([`encode_landuse`]), from HYDE's steps at the region's snapshot age
//! ([`values`](timefly_core::landuse::values)).
//!
//! - Each texel reads the land use at its own direction (the era frame taken as today's
//!   geography, as the culture lookups do; HYDE's ages are all Holocene), so the field is a
//!   function of the direction and the age: overlapping regions agree to their interpolation.
//! - Where nothing is known (HYDE gives no value there, the steps the age reads aren't loaded, or
//!   the age is older than HYDE) the texel holds [`LANDUSE_NONE`] and the region stays natural.
//! - The pass runs in row strips ([`LandUsePass::step`]) for the web's time box; with nothing
//!   loaded for the age it writes [`LANDUSE_NONE`] everywhere in one step.
//! - **Fields gather round villages.** HYDE spreads a cell's cropland evenly, so a thin share
//!   (5% round Şanlıurfa in 3400 BCE) was painted as lone plots kilometres from anyone (the
//!   owner's bug shot, 2026-12-08). Farmers lived in villages and walked out to their fields, so
//!   each texel's cropland is weighted by `exp(−(d / GATHER_REACH_M)²)`, `d` the distance to the
//!   nearest settlement lattice cell its land use could keep a site in
//!   ([`keep_bound`](timefly_core::settlement::sites::keep_bound): the cells the villages and hamlets
//!   are drawn from), and divided by that weight's expected value where such cells fall at the
//!   texel's own rate, `ρπR² / (1 + ρπR²)`, so the share over a wide area still follows HYDE.
//!   Thick farmland (cells everywhere) is left almost as it was. The anchors are a function of
//!   the direction and the age, so overlapping regions agree. A field whose texels are coarser
//!   than the reach (the apron) is left as HYDE has it. Pasture is grazed far out and stays
//!   spread; the clearing moves with the cropland.
//! - **Dry lands farm their rivers.** HYDE spreads a 0.25° cell's cropland over desert cliffs
//!   and the valley floor alike, so the Nile, the Indus and the Euphrates were painted with
//!   fields kilometres out in the sand and hardly any on their flood plains (the owner, 2026-12-14:
//!   "cropland ignores rivers; it should cling to floodplains"). Each texel's *pull*
//!   ([`FarmWater`], from the ecology pass's river reach) is `(1 − smoothstep(0, 1, d / B)) ·
//!   (1 − smoothstep(FLOODPLAIN_RISE_M, h))`: `d` the path to the river or lake whose floodplain
//!   band `B` governs it, `h` its height over that water (0 under water and at sea). Each
//!   texel keeps `1 − a` of its cropland, `a = dryness · M / (M + WATER_MEAN_SOFT)` with `M`
//!   the pull's mean over a tent about a HYDE cell across ([`WATER_BOX_M`]), and sends the rest
//!   over the same tent to the texels there in proportion to their pull. HYDE's cropland is
//!   taken as even over the tent (its cells are 28 km), so a texel receives `pull · Q`, `Q` the
//!   tent's mean of `dryness / (M + WATER_MEAN_SOFT)`, and its cropland is multiplied by
//!   `(1 − a) + pull · Q`. In dry land the cell's fields move onto the flats by its water and
//!   the share over the window still follows HYDE; wet biomes (dryness 0) are left as they were.
//!   Fields are only moved, never added (the owner's ruling, 2026-12-15), so where HYDE farms
//!   little (the Nile valley, about 2% before our era) the flats stay thinly farmed. The pull
//!   comes from the region's own rivers and the canals that water fields, so overlapping regions
//!   agree where the water within a window of a texel lies inside both (as the ecology bytes do).
//! - **Fields stand on dry ground.** HYDE's shares are of a cell's *land*, so a texel under
//!   drawn water (a lake, the sea, a river whose ribbon covers its centre) holds no cropland or
//!   pasture, and sends none to the flats by its water. Nor does ground no farmer could reach
//!   or keep: an *islet*, a patch of land with water all round (4-connected, not reaching the
//!   field's edge) of under [`ISLET_MAX_M2`], and a lake's *beach*, ground beside a lake standing
//!   less than [`LAKE_SHORE_FLAT_M`] over its level, which the swash and the lake's rise and fall
//!   wash over. Both found by the ecology pass ([`Islets`], [`FarmWater`]'s bare texels). The
//!   owner's bug shot (Qinghai Lake, 2026-12-15) showed fields on shoals a metre out of the water,
//!   drawn as islands of farmland, where the pull above had drawn the shore's fields onto the
//!   flattest ground by the lake (and the lake's own texels held a third of HYDE's cropland).
//! - **Nobody farms the mangroves.** Where the ecology field holds mangroves, the cropland and
//!   pasture shrink by their share ([`under_mangroves`]).
//! - **Forests stand where the satellites saw them.** At a stop with a forest map (1991 and
//!   Present, [`forests::map_for`]) the forest field holds the map's tree cover, and a texel's
//!   *open* share is the ground out of the forest ([`forests::open_share`]). HYDE's farmland
//!   is fitted to it ([`fit_to_forest`]): multiplied by the texel's open share over its HYDE
//!   cell's mean ([`forests::OpenMeans`]), so a cell's fields move out of its forests onto its
//!   open ground and their total still follows HYDE, and never more than the open ground holds.
//!   In a forest biome ([`forests::forest_biome`]) the clearing is then at least the ground out
//!   of the forest, so the plants and the painted canopy thin to the map's cover there too;
//!   elsewhere (steppe, savanna) the climate's open land keeps its own canopy and grass.
//!   Iceland's texels hold the cover of its woods' own history at every stop
//!   ([`timefly_core::vegetation::iceland`]), and are cleared to it alike, even at stops whose
//!   land use is otherwise unknown.

use std::collections::HashMap;

use super::Field;
use super::detail::smoothstep;
use super::ecology::under_drawn_water;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::geo_to_latlon;
use timefly_core::geo::render_to_geo;
use timefly_core::landmarks::canals;
use timefly_core::landuse::{LANDUSE_UNKNOWN, LandUseSample, LandUseSteps, values};
use timefly_core::region::biome::{BiomeClass, dryness};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::{
    ECOLOGY_CONTINENT, ECOLOGY_WATER_FADE, LANDUSE_CLEARING, LANDUSE_NONE, RegionSpec,
    ecology_mangrove, encode_landuse_share, local_of,
};
use timefly_core::settlement::params::SITE_CELL_M;
use timefly_core::settlement::sites::{STREAM_KEEP, keep_bound, site_salt};
use timefly_core::spatial::{TileRect, lattice_cells_seeded, seed_unit};
use timefly_core::vegetation::forests::{self, FOREST_COVER, OpenMeans};
use timefly_core::vegetation::iceland;

/// How far (m) a village's fields reach: the weight falls to 1/e here (Uruk-period villagers
/// farmed within a kilometre or two of home).
pub const GATHER_REACH_M: f64 = 1_200.0;
/// Anchors further than this many reaches count as none (the weight is under 0.002 there).
const GATHER_SEARCH_REACHES: f64 = 2.5;
/// The anchors are found in bands of rows this deep (m), each once.
const GATHER_BAND_M: f64 = 6_000.0;
/// The most the weight raises a texel's cropland, so a lone anchor in near-empty land doesn't
/// paint its texel solid.
const GATHER_MAX_GAIN: f32 = 12.0;

/// The pull's coarse grid has blocks about this wide (m): fine against [`WATER_BOX_M`], and a
/// small grid to smooth (205 blocks across an inner field, a millisecond or two).
const WATER_BLOCK_M: f64 = 1_500.0;
/// The pull's mean is a tent of two boxes this far (m) either side, so it reaches twice as far
/// (16 km): about a HYDE cell (0.25°, 28 km) across, over which the fields are moved.
pub const WATER_BOX_M: f64 = 8_000.0;
/// A window holding this mean pull moves half its fields: one with only a stream's thin band at
/// its edge moves few, so the change fades out smoothly where the water leaves the window.
pub const WATER_MEAN_SOFT: f32 = 0.02;
/// The most the pull raises a texel's cropland.
const WATER_MAX_GAIN: f32 = 8.0;
/// Land with water all round smaller than this (m²) holds no fields (module docs): about twelve
/// texels of an inner field, far smaller than the farmed islands of Lake Titicaca (Taquile,
/// 5.7 km²).
pub const ISLET_MAX_M2: f64 = 1.0e6;
/// Ground beside a lake standing less than this (m) over the lake's level is its beach and holds
/// no fields (module docs).
pub const LAKE_SHORE_FLAT_M: f32 = 1.0;

/// The 4-connected patches of land in a field, found a row at a time (a union-find over the
/// texels, union by size), so the ecology pass can tell an islet from the mainland without a
/// pass of its own. Each patch knows its size and whether it reaches the field's edge (land
/// beyond the edge may join it, so such a patch is never an islet).
#[derive(Clone, Debug, Default)]
pub struct Islets {
    res: u32,
    /// Each land texel's parent (itself at a patch's root); [`Islets::WATER`] off the land.
    parent: Vec<u32>,
    /// At a root: the patch's texels.
    size: Vec<u32>,
    /// At a root: whether the patch reaches the field's edge.
    edge: Vec<bool>,
}

impl Islets {
    const WATER: u32 = u32::MAX;

    /// No rows yet over a field `res` texels across.
    pub fn new(res: u32) -> Islets {
        let n = (res as usize) * (res as usize);
        Islets {
            res,
            parent: vec![Self::WATER; n],
            size: vec![0; n],
            edge: vec![false; n],
        }
    }

    /// Adds row `row` (rows in order from 0), `land(col)` telling whether each texel is land.
    pub fn add_row(&mut self, row: u32, land: impl Fn(u32) -> bool) {
        let n = self.res;
        for col in 0..n {
            if !land(col) {
                continue;
            }
            let i = (row * n + col) as usize;
            self.parent[i] = i as u32;
            self.size[i] = 1;
            self.edge[i] = row == 0 || col == 0 || row + 1 == n || col + 1 == n;
            if col > 0 && self.parent[i - 1] != Self::WATER {
                self.union(i, i - 1);
            }
            if row > 0 && self.parent[i - n as usize] != Self::WATER {
                self.union(i, i - n as usize);
            }
        }
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] as usize != i {
            let up = self.parent[i] as usize;
            self.parent[i] = self.parent[up];
            i = up;
        }
        i
    }

    fn union(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a as u32;
        self.size[a] += self.size[b];
        self.edge[a] |= self.edge[b];
    }

    /// Whether texel `i` (once every row is added) is land on a patch of fewer than
    /// `max_texels` texels with water all round.
    pub fn islet(&mut self, i: usize, max_texels: f64) -> bool {
        if self.parent.get(i).is_none_or(|&p| p == Self::WATER) {
            return false;
        }
        let root = self.find(i);
        !self.edge[root] && f64::from(self.size[root]) < max_texels
    }
}

/// How strongly each texel of a field draws a dry land's fields to its water (module docs), and
/// the pull summed over blocks of [`WATER_BLOCK_M`]. The ecology pass writes it
/// ([`EcologyPass::take_farm_water`](super::ecology::EcologyPass::take_farm_water)), row by
/// row; [`LandUsePass::with_water`] reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FarmWater {
    res: u32,
    /// Texels per block side.
    block: u32,
    /// Blocks per side.
    blocks: u32,
    /// The field's spacing (m).
    spacing_m: f64,
    /// Each texel's pull, 0..=255.
    pull: Vec<u8>,
    /// Each texel's dryness, 0..=255.
    dry: Vec<u8>,
    /// Whether each texel is bare land: an islet or a lake's beach (module docs).
    bare: Vec<bool>,
    /// Each block's pull and dryness summed.
    sums: Vec<u32>,
    dry_sums: Vec<u32>,
}

impl FarmWater {
    /// No pull yet over a field of `res × res` texels `spacing_m` apart.
    pub fn new(res: u32, spacing_m: f64) -> FarmWater {
        let block = ((WATER_BLOCK_M / spacing_m).round() as u32).clamp(1, res.max(1));
        let blocks = res.div_ceil(block);
        FarmWater {
            res,
            block,
            blocks,
            spacing_m,
            pull: vec![0; (res * res) as usize],
            dry: vec![0; (res * res) as usize],
            bare: vec![false; (res * res) as usize],
            sums: vec![0; (blocks * blocks) as usize],
            dry_sums: vec![0; (blocks * blocks) as usize],
        }
    }

    /// The pull of a texel `d_m` from the water whose floodplain band is `band_m`, standing
    /// `rise_m` over its level (module docs), as a byte.
    pub fn pull_byte(d_m: f64, band_m: f64, rise_m: f64) -> u8 {
        use super::ecology::FLOODPLAIN_RISE_M;
        if band_m <= 0.0 || !d_m.is_finite() {
            return 0;
        }
        let near = 1.0 - smoothstep(0.0, 1.0, d_m / band_m);
        let low = 1.0 - smoothstep(FLOODPLAIN_RISE_M.0, FLOODPLAIN_RISE_M.1, rise_m);
        (near * low * 255.0).round() as u8
    }

    /// The dryness byte of a texel whose surface bytes are `surface`.
    pub fn dry_byte(surface: [u8; 4]) -> u8 {
        let dry = BiomeClass::from_u8(surface[0]).map_or(0.0, dryness);
        (dry.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    /// Writes row `row`'s pulls, dryness and bare texels (once each row).
    pub fn set_row(&mut self, row: u32, pulls: &[u8], dry: &[u8], bare: &[bool]) {
        let n = self.res as usize;
        debug_assert_eq!(pulls.len(), n);
        debug_assert_eq!(dry.len(), n);
        debug_assert_eq!(bare.len(), n);
        self.pull[row as usize * n..(row as usize + 1) * n].copy_from_slice(pulls);
        self.dry[row as usize * n..(row as usize + 1) * n].copy_from_slice(dry);
        self.bare[row as usize * n..(row as usize + 1) * n].copy_from_slice(bare);
        let base = (row / self.block * self.blocks) as usize;
        for c in 0..n {
            let j = base + c / self.block as usize;
            self.sums[j] += u32::from(pulls[c]);
            self.dry_sums[j] += u32::from(dry[c]);
        }
    }

    /// Over the blocks: the pull's mean `M` over the tent about each, and the tent's mean of
    /// `dryness / (M + WATER_MEAN_SOFT)` (`Q`, module docs). The tent is two box means
    /// [`WATER_BOX_M`] either side, each over the blocks inside the field.
    fn smoothed(&self) -> (Vec<f32>, Vec<f32>) {
        let (b, k) = (self.blocks as usize, self.block as usize);
        let res = self.res as usize;
        let count = |i: usize| (k.min(res - i * k)) as f32;
        let block_mean = |sums: &[u32]| -> Vec<f32> {
            (0..b * b)
                .map(|j| sums[j] as f32 / 255.0 / (count(j / b) * count(j % b)))
                .collect()
        };
        let radius = ((WATER_BOX_M / (self.block as f64 * self.spacing_m)).round() as usize).max(1);
        let tent = |mut v: Vec<f32>| {
            for _ in 0..2 {
                v = boxed(&v, b, radius, 1, b);
                v = boxed(&v, b, radius, b, 1);
            }
            v
        };
        let mean = tent(block_mean(&self.sums));
        let dry = block_mean(&self.dry_sums);
        let spread = tent(
            dry.iter()
                .zip(&mean)
                .map(|(d, m)| d / (m + WATER_MEAN_SOFT))
                .collect(),
        );
        (mean, spread)
    }
}

/// The `n × n` grid `v` averaged over `radius` cells either side along one axis, the cells past
/// the edges left out: along rows with `step` 1 and `line` `n`, along columns with `step` `n`
/// and `line` 1.
fn boxed(v: &[f32], n: usize, radius: usize, step: usize, line: usize) -> Vec<f32> {
    let mut out = vec![0.0; v.len()];
    // Prefix sums in f64: exact enough over a line.
    let mut prefix = vec![0.0f64; n + 1];
    for l in 0..n {
        let at = |k: usize| l * line + k * step;
        for k in 0..n {
            prefix[k + 1] = prefix[k] + f64::from(v[at(k)]);
        }
        for k in 0..n {
            let (lo, hi) = (k.saturating_sub(radius), (k + radius + 1).min(n));
            out[at(k)] = ((prefix[hi] - prefix[lo]) / (hi - lo) as f64) as f32;
        }
    }
    out
}

/// A field's pull with its smoothed means, ready to read per texel.
#[derive(Clone, Debug)]
struct Watered {
    water: FarmWater,
    mean: Vec<f32>,
    spread: Vec<f32>,
}

/// What [`watered`] reads at a texel.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WaterAt {
    /// The texel's pull (0..1).
    pub pull: f32,
    /// The pull's mean over the tent about it, `M`.
    pub mean: f32,
    /// The tent's mean of `dryness / (M + WATER_MEAN_SOFT)`, `Q`.
    pub spread: f32,
    /// The texel's dryness (0..1).
    pub dry: f32,
}

impl Watered {
    fn new(water: FarmWater) -> Watered {
        let (mean, spread) = water.smoothed();
        Watered {
            water,
            mean,
            spread,
        }
    }

    /// Texel `(row, col)`'s pull and dryness, and the means about it (bilinear between block
    /// centres).
    fn at(&self, row: u32, col: u32) -> WaterAt {
        let w = &self.water;
        let i = (row * w.res + col) as usize;
        if w.dry[i] == 0 {
            // Wet land keeps its fields; the means aren't read.
            return WaterAt {
                pull: 0.0,
                mean: 0.0,
                spread: 0.0,
                dry: 0.0,
            };
        }
        let b = w.blocks as usize;
        let last = (w.blocks - 1) as f64;
        let coarse = |t: u32| ((f64::from(t) + 0.5) / f64::from(w.block) - 0.5).clamp(0.0, last);
        let (v, u) = (coarse(row), coarse(col));
        let (r0, c0) = (v.floor() as usize, u.floor() as usize);
        let (r1, c1) = ((r0 + 1).min(b - 1), (c0 + 1).min(b - 1));
        let (fv, fu) = ((v - r0 as f64) as f32, (u - c0 as f64) as f32);
        let lerp = |v: &[f32]| {
            let at = |r: usize, c: usize| v[r * b + c];
            let top = at(r0, c0) + (at(r0, c1) - at(r0, c0)) * fu;
            let bottom = at(r1, c0) + (at(r1, c1) - at(r1, c0)) * fu;
            top + (bottom - top) * fv
        };
        WaterAt {
            pull: f32::from(w.pull[i]) / 255.0,
            mean: lerp(&self.mean),
            spread: lerp(&self.spread),
            dry: f32::from(w.dry[i]) / 255.0,
        }
    }
}

/// `lu` with no fields: no cropland or pasture where they are known (module docs, fields stand
/// on dry ground). The built-up share and the unknowns stay as they were.
pub fn unfarmed(lu: &LandUseSample) -> LandUseSample {
    LandUseSample {
        cropland: lu.cropland.map(|_| 0.0),
        pasture: lu.pasture.map(|_| 0.0),
        ..*lu
    }
}

/// `lu` with its cropland drawn to the water (module docs) as `w` gives it at the texel.
pub fn watered(lu: &LandUseSample, w: WaterAt) -> LandUseSample {
    let Some(crop) = lu.cropland.filter(|&c| c > 0.0) else {
        return *lu;
    };
    let dry = w.dry.clamp(0.0, 1.0);
    let a = dry * w.mean.max(0.0) / (w.mean.max(0.0) + WATER_MEAN_SOFT);
    let gain = (1.0 - a) + w.pull * w.spread;
    LandUseSample {
        cropland: Some((crop * gain.min(WATER_MAX_GAIN)).min(1.0)),
        ..*lu
    }
}

/// A texel's land use where `mangrove` (0..1) of its ground is mangrove forest: its cropland
/// and pasture shrink by that share. The mangrove map is today's forest, standing where nobody
/// farms or grazes, and HYDE's 0.25° cells spread a delta's fields over its mangrove islands too
/// (the Indus delta's creeks were painted with fields).
pub fn under_mangroves(lu: &LandUseSample, mangrove: f32) -> LandUseSample {
    let keep = 1.0 - mangrove.clamp(0.0, 1.0);
    LandUseSample {
        cropland: lu.cropland.map(|c| c * keep),
        pasture: lu.pasture.map(|p| p * keep),
        ..*lu
    }
}

/// The open share's mean below which a HYDE cell counts as this open in [`fit_to_forest`]: a
/// cell the map shows all but closed still farms its few glades, not without end.
pub const MIN_OPEN_MEAN: f64 = 0.05;
/// The most [`fit_to_forest`] multiplies a texel's farmland by.
pub const FOREST_MAX_GAIN: f64 = 4.0;

/// A texel's land use fitted to the forest map (module docs): `open` the texel's share of
/// ground out of the forest, `mean_open` its HYDE cell's mean. Its cropland and pasture are
/// multiplied alike by `open / mean_open` (at most [`FOREST_MAX_GAIN`]) and capped together at
/// the open ground the built share leaves.
pub fn fit_to_forest(lu: &LandUseSample, open: f64, mean_open: f64) -> LandUseSample {
    let (Some(crop), Some(pasture)) = (lu.cropland, lu.pasture) else {
        return *lu;
    };
    let farmed = crop + pasture;
    if farmed <= 0.0 {
        return *lu;
    }
    let room = (open as f32 - lu.built.unwrap_or(0.0)).max(0.0);
    let gain = (open / mean_open.max(MIN_OPEN_MEAN)).min(FOREST_MAX_GAIN) as f32;
    let k = (farmed * gain).min(room) / farmed;
    LandUseSample {
        cropland: Some(crop * k),
        pasture: Some(pasture * k),
        ..*lu
    }
}

/// The anchors of a field's rows: the settlement lattice cells whose land use could keep a site,
/// in bands [`GATHER_BAND_M`] deep along `z`, each sorted by `x`.
#[derive(Clone, Debug, Default)]
struct Gather {
    bands: HashMap<i64, Vec<[f64; 2]>>,
}

impl Gather {
    /// Band `k`'s anchors, found on first use: the cells in it (and across the field's width,
    /// plus the search reach) that pass their keep test against [`keep_bound`].
    fn band(
        &mut self,
        k: i64,
        basis: &FrameBasis,
        half_width_m: f64,
        steps: &LandUseSteps,
        age: YearsBp,
    ) -> &[[f64; 2]] {
        self.bands.entry(k).or_insert_with(|| {
            let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
            let x0 = -half_width_m - reach;
            let width = 2.0 * (half_width_m + reach);
            let mut found = Vec::new();
            // Square tiles across the band (lattice_cells takes squares).
            let n = (width / GATHER_BAND_M).ceil() as i64;
            for i in 0..n {
                let tile = TileRect {
                    min_m: [x0 + i as f64 * GATHER_BAND_M, k as f64 * GATHER_BAND_M],
                    size_m: GATHER_BAND_M,
                };
                let bound = tile_bound(basis, tile, steps, age);
                if bound <= 0.0 {
                    continue;
                }
                let pick = move |seed| seed_unit(seed, STREAM_KEEP) < bound;
                for cell in lattice_cells_seeded(basis, tile, SITE_CELL_M, site_salt(), pick) {
                    let lu = values(steps, render_to_geo(cell.dir), age);
                    if !lu.cropland.is_some_and(|c| c > 0.0) {
                        continue;
                    }
                    let area_km2 = cell.area_m2(SITE_CELL_M) / 1e6;
                    if seed_unit(cell.seed, STREAM_KEEP) < keep_bound(&lu, true, area_km2)
                        && let Some((x, z)) = basis.dir_to_local(cell.dir)
                    {
                        found.push([x, z]);
                    }
                }
            }
            found.sort_by(|a, b| a[0].total_cmp(&b[0]));
            found
        })
    }

    /// The distance (m) from local `(x, z)` to the nearest anchor within the search reach.
    fn nearest_m(
        &mut self,
        x: f64,
        z: f64,
        basis: &FrameBasis,
        half_width_m: f64,
        steps: &LandUseSteps,
        age: YearsBp,
    ) -> Option<f64> {
        let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
        let (k0, k1) = (
            ((z - reach) / GATHER_BAND_M).floor() as i64,
            ((z + reach) / GATHER_BAND_M).floor() as i64,
        );
        // The band holding `z` first, then outward, each skipped once it lies further than the
        // nearest anchor found (where anchors are thick, one or two bands decide it).
        let home = (z / GATHER_BAND_M).floor() as i64;
        let span = (k1 - home).max(home - k0);
        let order = (0..=2 * span)
            .map(|i| home + if i % 2 == 0 { i / 2 } else { -(i + 1) / 2 })
            .filter(|k| (k0..=k1).contains(k));
        let mut best = reach;
        let mut found = false;
        for k in order {
            let (lo, hi) = (k as f64 * GATHER_BAND_M, (k + 1) as f64 * GATHER_BAND_M);
            if (lo - z).max(z - hi) >= best {
                continue;
            }
            let band = self.band(k, basis, half_width_m, steps, age);
            let from = band.partition_point(|a| a[0] < x - best);
            for a in &band[from..] {
                if a[0] > x + best {
                    break;
                }
                let d = (a[0] - x).hypot(a[1] - z);
                if d <= best {
                    best = d;
                    found = true;
                }
            }
        }
        found.then_some(best)
    }

    /// Drops the bands wholly before local `z` less the search reach (the pass moves down the
    /// rows, so they are not read again).
    fn forget_before(&mut self, z: f64) {
        let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
        let k = ((z - reach) / GATHER_BAND_M).floor() as i64;
        self.bands.retain(|&b, _| b >= k);
    }
}

/// A bound on [`keep_bound`] over the cells of `tile`, from the land use at its centre and
/// corners, so most cells are turned away on their keep draw alone. A farming cell's site is a
/// village or larger (the farming density floor is past the village threshold), so its chance
/// is at most its density over a village's people, or its outlying hamlet's area of cropland;
/// no cell is larger than a face-centre cell. HYDE's 5′ cells (9 km) vary little across the 6 km tile,
/// and the bound takes half again for what the five samples miss.
fn tile_bound(basis: &FrameBasis, tile: TileRect, steps: &LandUseSteps, age: YearsBp) -> f64 {
    use timefly_core::settlement::params::{FALLBACK_FARMING_DENSITY, MAX_SITE_P, PEOPLE_PER_SITE};
    let [x0, z0] = tile.min_m;
    let s = tile.size_m;
    let (mut density, mut crop) = (0.0f32, 0.0f32);
    for (u, v) in [(0.5, 0.5), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let lu = values(
            steps,
            render_to_geo(basis.local_to_dir(x0 + u * s, z0 + v * s)),
            age,
        );
        if let Some(c) = lu.cropland.filter(|&c| c > 0.0) {
            crop = crop.max(c);
            density = density.max(
                lu.density_per_km2
                    .unwrap_or(0.0)
                    .max(FALLBACK_FARMING_DENSITY),
            );
        }
    }
    if crop <= 0.0 {
        return 0.0;
    }
    let area_km2 = SITE_CELL_M * SITE_CELL_M / 1e6;
    let village = f64::from(density) * area_km2 / f64::from(PEOPLE_PER_SITE[2]);
    let rural = area_km2 * f64::from(crop.min(1.0));
    (1.5 * village.max(rural)).min(MAX_SITE_P)
}

/// `lu` with its cropland gathered toward the nearest anchor `nearest_m` away (module docs), and
/// its clearing following it.
pub fn gathered(lu: &LandUseSample, nearest_m: Option<f64>, area_km2: f64) -> LandUseSample {
    let Some(crop) = lu.cropland.filter(|&c| c > 0.0) else {
        return *lu;
    };
    // The anchors' rate (per m²) where this texel's land use holds.
    let rho = keep_bound(lu, true, area_km2) / (area_km2 * 1e6);
    let cover = rho * std::f64::consts::PI * GATHER_REACH_M * GATHER_REACH_M;
    if cover <= 0.0 {
        return *lu;
    }
    let weight = nearest_m.map_or(0.0, |d| (-(d / GATHER_REACH_M).powi(2)).exp());
    let gain = (weight * (1.0 + cover) / cover) as f32;
    LandUseSample {
        cropland: Some((crop * gain.min(GATHER_MAX_GAIN)).min(1.0)),
        ..*lu
    }
}

/// The land-use pass over one field, in row strips. The result does not depend on the strip
/// sizes.
#[derive(Clone, Debug)]
pub struct LandUsePass {
    basis: FrameBasis,
    age: YearsBp,
    /// The next row to write.
    row: u32,
    /// Whether the steps the age reads are loaded; otherwise one step writes nothing known.
    ready: bool,
    /// The anchors the cropland gathers round (module docs), found as the rows need them.
    gather: Gather,
    /// The pull toward the field's water, when the ecology pass gave it.
    water: Option<Watered>,
    /// The bare texels (islets and lake beaches) the ecology pass found; empty without it.
    bare: Vec<bool>,
    /// The forest map's open ground per HYDE cell, at a stop with a map.
    forest: Option<OpenMeans>,
}

impl LandUsePass {
    /// A pass for a field of the region `spec` (its frame and snapshot age), reading `steps`.
    pub fn new(spec: &RegionSpec, steps: &LandUseSteps) -> LandUsePass {
        LandUsePass {
            basis: spec.frame().basis(),
            age: spec.snapshot,
            row: 0,
            ready: steps.ready(spec.snapshot),
            gather: Gather::default(),
            water: None,
            bare: Vec::new(),
            forest: forests::map_for(spec.snapshot).map(OpenMeans::new),
        }
    }

    /// [`new`](Self::new), with the fields of dry land drawn to the water `water` (the ecology
    /// pass's over the same field) holds.
    pub fn with_water(
        spec: &RegionSpec,
        steps: &LandUseSteps,
        mut water: FarmWater,
    ) -> LandUsePass {
        let mut pass = LandUsePass::new(spec, steps);
        pass.bare = std::mem::take(&mut water.bare);
        if pass.ready && water.res >= 1 && !water.pull.is_empty() {
            pass.water = Some(Watered::new(water));
        }
        pass
    }

    /// Writes up to `max_rows` more rows (all of them when nothing is known); true once done.
    pub fn step(&mut self, field: &mut Field, steps: &LandUseSteps, max_rows: u32) -> bool {
        let res = field.res();
        if !self.ready {
            field.landuse_mut().fill(LANDUSE_NONE);
            self.clear_to_woods(field);
            self.row = res;
            return true;
        }
        let end = self.row.saturating_add(max_rows.max(1)).min(res);
        let spacing = field.size_m / f64::from(res.max(2) - 1);
        let gather = spacing <= GATHER_REACH_M;
        let half = field.size_m / 2.0;
        let area_km2 = SITE_CELL_M * SITE_CELL_M / 1e6;
        for row in self.row..end {
            for col in 0..res {
                let (x, z) = local_of(res, field.size_m, row, col);
                let dir = self.basis.local_to_dir(x, z);
                let geo = render_to_geo(dir);
                let mut lu = values(steps, geo, self.age);
                if gather && lu.cropland.is_some_and(|c| c > 0.0) {
                    let nearest = self
                        .gather
                        .nearest_m(x, z, &self.basis, half, steps, self.age);
                    lu = gathered(&lu, nearest, area_km2);
                }
                if let Some(water) = &self.water
                    && lu.cropland.is_some_and(|c| c > 0.0)
                {
                    lu = watered(&lu, water.at(row, col));
                }
                let i = (row * res + col) as usize;
                let mangrove = ecology_mangrove(field.ecology()[i][ECOLOGY_CONTINENT]);
                if mangrove > 0.0 {
                    lu = under_mangroves(&lu, mangrove);
                }
                let (forest, flags) = forests::of_texel(field.forest()[i]);
                let mut cleared = None;
                if flags & FOREST_COVER != 0 {
                    let open = forests::open_share(forest.cover);
                    // Without a map to say where a HYDE cell's open ground lies, its fields only
                    // keep off the woods.
                    let mean_open = self.forest.as_mut().map_or(open, |means| {
                        let (lat, lon) = geo_to_latlon(geo);
                        means.at(lat, lon)
                    });
                    lu = fit_to_forest(&lu, open, mean_open);
                    if BiomeClass::from_u8(field.surface()[i][0]).is_some_and(forests::forest_biome)
                    {
                        cleared = Some(encode_landuse_share(Some(open as f32)));
                    }
                }
                if under_drawn_water(field, i) || self.bare.get(i).is_some_and(|&b| b) {
                    lu = unfarmed(&lu);
                }
                field.landuse_mut()[i] = encode_landuse(&lu);
                if let Some(built) = lu.built
                    && built > 0.05
                {
                    let urban = smoothstep(0.05, 0.35, f64::from(built));
                    let fade = &mut field.ecology_mut()[i][ECOLOGY_WATER_FADE];
                    *fade = (f64::from(*fade) * (1.0 - urban)).round().clamp(0.0, 255.0) as u8;
                }
                let clearing = &mut field.landuse_mut()[i][LANDUSE_CLEARING];
                if let Some(cleared) = cleared {
                    if *clearing != LANDUSE_UNKNOWN {
                        *clearing = (*clearing).max(cleared);
                    } else if iceland::holds(self.age, dir) {
                        *clearing = cleared;
                    }
                }
            }
            if gather {
                self.gather
                    .forget_before(local_of(res, field.size_m, row, 0).1);
            }
        }
        self.row = end;
        self.row >= res
    }

    /// Where nothing is known of the land's use, clears a forest biome's texels to the cover of
    /// the woods whose history is known all the same (Iceland's, long before HYDE).
    fn clear_to_woods(&self, field: &mut Field) {
        for i in 0..field.forest().len() {
            let (forest, flags) = forests::of_texel(field.forest()[i]);
            if flags & FOREST_COVER != 0
                && BiomeClass::from_u8(field.surface()[i][0]).is_some_and(forests::forest_biome)
            {
                let open = forests::open_share(forest.cover) as f32;
                field.landuse_mut()[i][LANDUSE_CLEARING] = encode_landuse_share(Some(open));
            }
        }
    }
}

/// The whole pass over `field` at once, without water (as over a field the ecology pass has not
/// run on).
pub fn landuse_pass(field: &mut Field, spec: &RegionSpec, steps: &LandUseSteps) {
    let mut pass = LandUsePass::new(spec, steps);
    while !pass.step(field, steps, u32::MAX) {}
}

/// The ecology pass and then the land-use pass over `field`, its fields drawn to its water and
/// to the canals that water fields.
pub fn ecology_and_landuse_pass(field: &mut Field, spec: &RegionSpec, steps: &LandUseSteps) {
    let canals = canals::for_region(canals::shipped_courses(), spec);
    let mut eco = super::ecology::EcologyPass::new(field).with_canals(field, &canals);
    while !eco.step(field, u32::MAX) {}
    let mut pass = LandUsePass::with_water(spec, steps, eco.take_farm_water());
    while !pass.step(field, steps, u32::MAX) {}
}

/// A land-use texel's bytes for a sample: each share and the clearing scaled to 254, 255 where
/// unknown ([`encode_landuse_share`]).
pub fn encode_landuse(s: &timefly_core::landuse::LandUseSample) -> [u8; 4] {
    [
        encode_landuse_share(s.cropland),
        encode_landuse_share(s.pasture),
        encode_landuse_share(s.built),
        encode_landuse_share(timefly_core::landuse::clearing(s)),
    ]
}

#[cfg(test)]
mod tests;
