//! The plants of a tile (M4 design §5.2–§5.4, plan Task 9): a pure function of the lattice
//! cells, the era, the region grid's fields at each point and the seed.
//!
//! [`place_tile`] walks a class's lattice cells in a region-local [`TileRect`]
//! ([`lattice_cells`]) and decides each one ([`TilePlacer`] does the same in bounded steps, for
//! the web's time box):
//!
//! 1. **The texel's categories.** The biome (surface byte 0, already the era's effective
//!    climate biome where Task 4 applies) and the continent (ecology byte 1) are categories, so
//!    they are not interpolated: the cell picks one of the four bilinear taps with probability
//!    its bilinear weight (and the inner or apron field by the blend weight), from its own seed.
//!    A biome edge then dithers across its texel as the painted colour blends across it, and the
//!    plants' aggregate follows the paint (design §5.2).
//! 2. **The keep test.** `seed_unit(seed, KEEP) < per_ha × area_ha × factor`: `per_ha` from
//!    [`plant_mix`], `area_ha` the cell's own ground area ([`LatticeCell::area_m2`]; a cube-face
//!    corner's cells are a fifth of a centre's, so the nominal cell area would grow five times
//!    the plants there), and `factor` [`ground_factor`] of the slope (central differences of
//!    [`blended_height_m`] a metre either side), the ice byte, the height, the snowline (from the
//!    point's paleolatitude, the era's sea-level anomaly and the picked texel's dryness raise),
//!    the riparian byte and the effective biome. The continuous bytes are read bilinearly and
//!    blended between the fields as the heights are. Trees and shrubs then keep none in a
//!    parcel the terrain paint farms and enough elsewhere to keep `1 − clearing` of themselves
//!    overall ([`clearing_factor`]; nothing taken where the land use is unknown, M5 Task 9).
//!    On a river's gallery strip ([`gallery_of`], read from the drawn ribbon) they take the
//!    riparian gain in every climate, trees keep at least a riverside wood's density
//!    ([`GALLERY_TREE_PER_HA`]) times the gallery, and the fields and most of the clearing leave
//!    them be.
//! 3. **The kind** by its share, from another seed stream (in the Americas' hot deserts, where
//!    the riparian byte reaches `OASIS_RIPARIAN`, the oasis trees: fan palms; ruling R9-2; on a
//!    gallery strip in open land, with the gallery's chance, the riverside wood's
//!    ([`gallery_trees`]), worn in the riparian green, [`GALLERY_BIOME`]; Iceland's rivers have
//!    no such strip, [`iceland`]), and
//!    its height uniformly in the kind's range from a third (a barrel cactus's own range,
//!    [`variant_height_m`], by the variant the plant draws; a Modern tree where the tree height
//!    map knows its stand, round the stand's height, [`stand_heights`]); the yaw from a fourth.
//! 4. **Water.** A point in drawn water (`blended_surface_m > blended_height_m + 0.05`) grows
//!    nothing, nor does a point the swash washes over at the top of its waves
//!    ([`swash_crest_m`] above 0) nor on a shore's low rock or pebbles, but for the shore plants
//!    below. Trees leave half their height plus two metres clear of the river bank
//!    (beside a creek at most two metres plus [`CREEK_CLEARANCE_PER_HALF_WIDTH`] times its
//!    half-width).
//!    Microbial mats and the early stalked plants grow only within [`SHORE_REACH_M`] of
//!    drawn water ([`near_drawn_water`]). Modern bulrushes replace some ground cover on
//!    gentle riverbanks and low lake margins.
//! 5. **Seating.** The base stands on the full-detail drawn ground (`drawn_ground_m(.., 0)`), set
//!    [`PLANT_EMBED`] of its height into it. Up close, where it matters, the drawn ground
//!    converges to it; further out a coarser ring drops the relief octaves it cannot resolve, so
//!    a plant may float or sink by at most their amplitude there (the
//!    `plants_seat_within_tolerance_on_every_ring` test bounds it).
//!
//! Boulders (Task 10) are decided by [`boulders`]: their density follows the roughness, the
//! mid-size ones come in clusters, they keep clear of drawn water and the rapids' rocks, and each
//! is seated under every terrain LOD that may draw it. Like plants, they keep off settlements'
//! footprints and paths, and also off a town's or a city's whole built-up ground (owner ruling,
//! 2026-12-03).
//!
//! Nothing grows on or under the voxel tier's rock (voxel plan, call C5): a plant whose base, or
//! a boulder whose footprint, lies within [`ROCK_MARGIN_M`] of a rock feature's footprint
//! ([`on_rock`]) is dropped, overhangs included. The features come from the same pure
//! placement the shell draws ([`crate::voxel::place`]).
//!
//! **Determinism.** Every input is a function of the cell (its direction and seed), the era and
//! the grid's fields at the point; nothing depends on the order tiles are placed in, frame
//! timing or the render origin. Two overlapping regions list the same cells with the same seeds
//! and directions bit for bit (ruling R2), and read fields that agree to their interpolation:
//! their texel lattices never coincide on the sphere, so a cell whose keep value lies between
//! the two regions' probabilities, or on a category edge, may differ between them
//! (`overlapping_regions_grow_the_same_plants` checks that every difference is such a cell).
//! The heights differ by the detail relief, which is anchored to each region's own lattice
//! (ruling R1).

use bevy_math::DVec3;

use crate::deep_time::YearsBp;
use crate::hydrology::params::RIBBON_NONE_M;
use crate::landuse::{LANDUSE_UNKNOWN, SHARE_SCALE, orchards, parcels};
use crate::region::biome::{
    BiomeClass, VegetationEra, effective_biome, snowline_with_raise_m, vegetation_era,
};
use crate::region::frame::FrameBasis;
use crate::region::grid::{
    ECOLOGY_CONTINENT, ECOLOGY_RIPARIAN, ECOLOGY_WATER_FADE, ecology_mangrove,
};
use crate::region::grid::{Field, RegionGrid, SURFACE_SHORE, decode_snowline_raise};
use crate::region::grid::{LANDUSE_BUILT, LANDUSE_CLEARING, LANDUSE_CROPLAND, LANDUSE_PASTURE};
use crate::terrain::river_bank::{BANK_SLOPE, bank_width_m, on_bank};
use crate::terrain::strata::smoothstep_f32;
use crate::terrain::swash::swash_crest_m;
use crate::terrain::{
    LodSettings, WaterSample, blend_weight, blended_height_m, blended_surface_m, blended_water,
    drawn_ground_m, river_taps_near, taps,
};
use crate::vegetation::blooms::in_bloom;
use crate::vegetation::cherries::{self, Grove};
use crate::vegetation::continent::{Continent, conifers_native, flora, fly_agaric_native};
use crate::vegetation::flowers::in_flower;
use crate::vegetation::forests::{self, FOREST_COVER, FOREST_KIND};
use crate::vegetation::fruit_trees;
use crate::vegetation::iceland;
use crate::vegetation::kinds::plant_variant;
use crate::vegetation::kinds::{PlantKind, SizeClass};
use crate::vegetation::lattice::{LatticeCell, TileRect, lattice_cells, seed_unit};
use crate::vegetation::mangroves;
use crate::vegetation::mix::{
    ClassMix, GALLERY_BIOME, MANGROVES, MAPPED_TREE_PER_HA, MixEntry, gallery_trees, ground_factor,
    oasis_trees, pick_by_leaf, plant_mix, variant_height_m,
};
use crate::vegetation::params::{
    BARE_SHORE_M, CREEK_CLEARANCE_PER_HALF_WIDTH, FIELD_BANK_BUFFER_M, GALLERY_FULL_HALF_WIDTH_M,
    GALLERY_HALF_WIDTH_CAP_M, GALLERY_HEAD_SHARE, GALLERY_REACH_M, GALLERY_REACH_PER_HALF_WIDTH,
    GALLERY_TREE_PER_HA, MANGROVE_WATER_M, OASIS_RIPARIAN, RIPARIAN_GAIN,
};
use crate::vegetation::tree_heights;
use crate::voxel::RockFeature;
use crate::voxel::place::{RockField, features_near};

/// A plant's base is set this share of its height into the drawn ground.
pub const PLANT_EMBED: f32 = 0.03;
/// A point whose drawn surface stands more than this above its ground is in drawn water (m).
pub const DRAWN_WATER_M: f32 = 0.05;
/// Microbial mats and early stalked plants grow only this near drawn water (m).
pub const SHORE_REACH_M: f64 = 20.0;

/// The seed streams of a cell's decisions ([`seed_unit`]; the jitter uses 0 and 1).
pub const STREAM_KEEP: u32 = 2;
pub const STREAM_KIND: u32 = 3;
pub const STREAM_HEIGHT: u32 = 4;
pub const STREAM_YAW: u32 = 5;
const STREAM_BULRUSH: u32 = 6;
const STREAM_MANGROVE: u32 = 7;
const STREAM_GALLERY: u32 = 8;
const STREAM_FLOWER: u32 = 11;
/// Where the tree height map knows a stand's height (its taller trees'), its trees stand this
/// share of it, from the understorey's younger trees to a few emergents above it
/// ([`stand_heights`]).
pub const STAND_HEIGHT_SHARES: [f32; 2] = [0.6, 1.05];
/// Which field (inner or apron) the categories come from, by the blend weight...
pub use crate::spatial::{STREAM_FIELD, STREAM_TAP};
use crate::spatial::{blended_byte, pick_texel, shore_ground};

/// A class's tile side (m): tiles are squares aligned to multiples of it in region-local
/// metres (plan Global Constraints).
pub fn class_tile_m(class: SizeClass) -> f64 {
    match class {
        SizeClass::Tree => 256.0,
        SizeClass::Shrub => 64.0,
        SizeClass::Ground => 16.0,
        SizeClass::Boulder => 128.0,
    }
}

/// What placement reads: the region grid, its frame, the terrain's LOD lattice (for the drawn
/// ground) and the era's age.
#[derive(Copy, Clone, Debug)]
pub struct PlantField<'a> {
    pub grid: &'a RegionGrid,
    pub basis: FrameBasis,
    pub settings: LodSettings,
    pub age: YearsBp,
    /// Settlements' footprints and paths, which plants keep off (M5 Task 10).
    pub settlements: Option<&'a crate::settlement::SettlementField>,
    /// Whether a planted grove of cherries lies in the region.
    pub groves: bool,
    /// Whether some of its fields are orchards.
    pub orchards: bool,
}

impl<'a> PlantField<'a> {
    /// The field of `grid` at its own snapshot, drawn on `settings`.
    pub fn new(grid: &'a RegionGrid, settings: LodSettings) -> PlantField<'a> {
        PlantField {
            grid,
            basis: grid.spec.frame().basis(),
            settings,
            age: grid.spec.snapshot,
            settlements: None,
            groves: cherries::near(&grid.spec.frame(), grid.spec.snapshot),
            orchards: orchards::near(&grid.spec.frame(), grid.spec.snapshot),
        }
    }

    /// The planted grove whose cherries stand at `dir`, local `(x, z)`.
    fn grove(&self, dir: crate::geo::RenderDir, x: f64, z: f64) -> Option<&'static Grove> {
        if !self.groves {
            return None;
        }
        cherries::grove(self.age, dir)
            .filter(|g| !g.by_water || water_within(self.grid, x, z, cherries::WATERSIDE_M))
    }

    /// The same region, era and settlements, for the voxel tier's rock placement.
    pub fn rocks(&self) -> RockField<'a> {
        RockField {
            grid: self.grid,
            basis: self.basis,
            settings: self.settings,
            age: self.age,
            settlements: self.settlements,
        }
    }
}

/// One placed plant: its kind, its base (region-local metres; `y` the seated height; a boulder's
/// centre, its meshes being centred), its height (m; a boulder's radius), its turn about `+y`
/// (radians), its cell's seed, and the biome and era its colours come from.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Plant {
    pub kind: PlantKind,
    pub local_m: DVec3,
    pub height_m: f32,
    pub yaw: f32,
    pub seed: u32,
    pub biome: BiomeClass,
    pub era: VegetationEra,
}

/// Plants and field boulders keep this far (m) off a rock feature's footprint...
pub const ROCK_MARGIN_M: f32 = 0.3;

/// ...measured from a plant's base, or a boulder's footprint (its radius round its centre).
pub fn on_rock(rocks: &[RockFeature], p: &Plant) -> bool {
    let margin = ROCK_MARGIN_M
        + if p.kind == PlantKind::Boulder {
            p.height_m
        } else {
            0.0
        };
    rocks
        .iter()
        .any(|r| r.covers(p.local_m.x, p.local_m.z, margin))
}

/// The plants of `class` whose lattice points fall in `tile` (module docs), in lattice order, and
/// after a tile's wild trees those of its orchards.
pub fn place_tile(field: &PlantField, class: SizeClass, tile: TileRect) -> Vec<Plant> {
    let mut placer = TilePlacer::new(field, class, tile);
    while !placer.step(field, usize::MAX) {}
    placer.finish()
}

/// [`place_tile`] in bounded steps: [`step`](Self::step) decides at most a given number of
/// cells, so the web's time-boxed placement never spends more than a few cells past its budget.
/// The same tile gives the same plants however it is stepped.
pub struct TilePlacer {
    class: SizeClass,
    cells: Box<dyn Iterator<Item = LatticeCell> + Send + Sync>,
    /// The places in the orchards' rows ([`fruit_trees::rows`]).
    rows: Box<dyn Iterator<Item = orchards::Spot> + Send + Sync>,
    /// The rapids' rocks near the tile (boulder tiles only; [`boulders::rapids_near`]).
    rapids: Vec<boulders::RapidsRock>,
    /// The voxel tier's rock features over the tile, whose footprints nothing grows on.
    rocks: Vec<RockFeature>,
    plants: Vec<Plant>,
    done: bool,
}

impl std::fmt::Debug for TilePlacer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TilePlacer")
            .field("class", &self.class)
            .field("plants", &self.plants.len())
            .field("done", &self.done)
            .finish()
    }
}

impl TilePlacer {
    /// Distant crowns sample three neighboring real tree cells in each coarse lattice
    /// block. The block owns its cells even when their crowns cross a render tile edge.
    pub fn canopy(field: &PlantField, tile: TileRect) -> Self {
        use crate::cube::CubeFace;
        use crate::vegetation::lattice::{cell_at, cells_per_face, lattice_salt};
        let tree = SizeClass::Tree.cell_m();
        let block = tree * 14.0;
        let (fine_n, coarse_n) = (cells_per_face(tree), cells_per_face(block));
        let salt = lattice_salt(tree);
        let cells = lattice_cells(&field.basis, tile, block).flat_map(move |group| {
            // Give each coarse block exclusive fine cells. Wrap the offsets inside
            // this block so groves can reach every edge without duplicating trees.
            let base = group.ij.map(|k| k * fine_n / coarse_n);
            let end = group.ij.map(|k| (k + 1) * fine_n / coarse_n);
            let local = [
                i64::from(group.seed & 255),
                i64::from((group.seed >> 8) & 255),
            ];
            let dx = 2 + i64::from((group.seed >> 16) & 3);
            let dz = 2 + i64::from((group.seed >> 18) & 3);
            [[0, 0], [dx, -1], [-1, dz]].map(|delta| {
                let ij = std::array::from_fn(|axis| {
                    base[axis] + (local[axis] + delta[axis]).rem_euclid(end[axis] - base[axis])
                });
                cell_at(CubeFace::ALL[usize::from(group.face)], ij, fine_n, salt)
            })
        });
        Self {
            class: SizeClass::Tree,
            cells: Box::new(cells),
            // The ground's paint shows an orchard's crowns from here.
            rows: Box::new(std::iter::empty()),
            rapids: Vec::new(),
            rocks: Vec::new(),
            plants: Vec::new(),
            done: false,
        }
    }

    /// Starts placing `class` in `tile`.
    pub fn new(field: &PlantField, class: SizeClass, tile: TileRect) -> TilePlacer {
        let rapids = if class == SizeClass::Boulder {
            boulders::rapids_near(field, tile)
        } else {
            Vec::new()
        };
        TilePlacer {
            class,
            cells: Box::new(lattice_cells(&field.basis, tile, class.cell_m())),
            rows: orchard_rows(field, class, tile.min_m, tile.size_m),
            rapids,
            rocks: features_near(&field.rocks(), tile),
            plants: Vec::new(),
            done: false,
        }
    }

    /// Decides up to `max_cells` more cells; true once every cell is decided.
    pub fn step(&mut self, field: &PlantField, max_cells: usize) -> bool {
        if self.done {
            return true;
        }
        for _ in 0..max_cells {
            let plant = if let Some(cell) = self.cells.next() {
                decide_cell(field, self.class, &cell, &self.rapids, false).plant
            } else if let Some(spot) = self.rows.next() {
                in_orchard(field, &spot)
            } else {
                self.done = true;
                break;
            };
            if let Some(p) = plant
                && !on_rock(&self.rocks, &p)
            {
                self.plants.push(p);
            }
        }
        self.done
    }

    /// Whether every cell is decided.
    pub fn done(&self) -> bool {
        self.done
    }

    /// The plants so far (all of them once [`done`](Self::done)).
    pub fn finish(self) -> Vec<Plant> {
        self.plants
    }
}

/// What a cell's decision rests on, for the tests that explain a difference between regions.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Decision {
    pub biome: BiomeClass,
    pub continent: Continent,
    /// The keep test's probability (`per_ha × area_ha × factor`; 0 where nothing grows; its
    /// upper bound where the keep value already exceeds that, unless asked for exactly).
    pub p: f64,
    /// The cell's keep value: it grows where `keep < p`.
    pub keep: f64,
    pub kind: Option<PlantKind>,
    pub in_water: bool,
    /// Whether the swash washes over the point at its height ([`swash_crest_m`]), or storms keep
    /// its rock or pebbles bare ([`on_bare_shore`]).
    pub in_swash: bool,
    /// Whether the point is near drawn water (shore plants and tree clearances).
    pub near_water: Option<bool>,
    /// A boulder turned away for a rapids rock it would overlap.
    pub near_rapids: bool,
    pub plant: Option<Plant>,
}

impl Decision {
    /// Nothing decided yet, for a cell whose keep value is `keep`.
    pub(crate) fn undecided(keep: f64) -> Decision {
        Decision {
            biome: BiomeClass::IceCap,
            continent: Continent::Unknown,
            p: 0.0,
            keep,
            kind: None,
            in_water: false,
            in_swash: false,
            near_water: None,
            near_rapids: false,
            plant: None,
        }
    }
}

/// Decides one cell of a plant class (module docs; boulders need their rapids rocks,
/// [`decide_cell`]).
#[cfg(any(test, feature = "test-tables"))]
pub fn decide(field: &PlantField, class: SizeClass, cell: &LatticeCell) -> Decision {
    decide_cell(field, class, cell, &[], false)
}

/// Sample the habitat before a plant tile is placed, excluding built ground, fields
/// and active volcanic features. The last value flags snow or ice too deep for plants.
pub(crate) fn survey_habitat(
    grid: &RegionGrid,
    x: f64,
    z: f64,
    dir: crate::geo::RenderDir,
    seed: u32,
) -> Option<(BiomeClass, Continent, bool)> {
    if town_factor(grid, x, z) == 0. || cropland(grid, x, z) || grid.volcanic_at(x, z).excluded() {
        return None;
    }
    let (field, i) = pick_texel(grid, x, z, seed);
    let biome = BiomeClass::from_u8(field.surface()[i][0])?;
    let continent = Continent::of_ecology(field.ecology()[i][ECOLOGY_CONTINENT])?;
    let era = vegetation_era(grid.spec.snapshot);
    let snowy = blended_byte(grid, x, z, |f, i| f.surface()[i][2]) > super::params::MAX_ICE;
    Some((habitat_biome(grid, x, z, dir, era, biome), continent, snowy))
}

/// The biome shared by plant placement and wildlife surveys ahead of the plant tiles.
fn habitat_biome(
    grid: &RegionGrid,
    x: f64,
    z: f64,
    dir: crate::geo::RenderDir,
    era: VegetationEra,
    biome: BiomeClass,
) -> BiomeClass {
    // A mapped wood can stand in a broadly open climate cell. Use a woodland mix
    // there, while keeping the ordinary shoreline, snowline, slope and ice tests.
    let biome = if matches!(
        biome,
        BiomeClass::Steppe | BiomeClass::HotDesert | BiomeClass::ColdDesert
    ) && grid.surveyed_land().at(x, z)
        == Some(crate::region::land_cover::Cover::Forest)
    {
        if dir.0.y.abs() < 0.4 {
            BiomeClass::TropicalRainforest
        } else {
            BiomeClass::TemperateBroadleaf
        }
    } else {
        biome
    };
    effective_biome(era, biome)
}

/// A texel's forest map bytes (`vegetation::forests`), where it holds any and they apply: to the
/// Modern era's trees, other than mangroves.
fn mapped_forest(
    texel: [u8; 4],
    class: SizeClass,
    era: VegetationEra,
    mangrove: bool,
) -> Option<(forests::Forest, u8)> {
    if class != SizeClass::Tree || era != VegetationEra::Modern || mangrove {
        return None;
    }
    Some(forests::of_texel(texel)).filter(|&(_, flags)| flags != 0)
}

/// The height range (m) a plant of `class` in `era` at `dir` draws from: where its texel carries
/// the tree height map's stand ([`forests::texel_height_m`]), a tree in the Modern era takes
/// [`STAND_HEIGHT_SHARES`] of the map's stand height at the plant's own place (not the texel's,
/// so overlapping regions grow the same tree), whatever its kind's own `range`; otherwise
/// `range`. `iceland`'s trees take the same shares of its woods' own stands
/// ([`iceland::stand_height_m`]).
fn stand_heights(
    entry: &MixEntry,
    range: [f32; 2],
    texel: [u8; 4],
    dir: crate::geo::RenderDir,
    era: VegetationEra,
    iceland: Option<YearsBp>,
) -> [f32; 2] {
    if era != VegetationEra::Modern
        || (iceland.is_none() && forests::texel_height_m(texel).is_none())
    {
        return range;
    }
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
    let stand = match iceland {
        Some(age) => Some(iceland::stand_height_m(entry.kind, age, lat, lon)),
        None => tree_heights::at(lat, lon),
    };
    match stand {
        Some(stand) => {
            STAND_HEIGHT_SHARES.map(|share| share * stand.min(forests::FOREST_HEIGHT_MAX_M))
        }
        None => range,
    }
}

/// The trees of `mix` where the forest map holds a forest: a biome whose climate grows few
/// trees grows as many as the map's cover asks (a forest biome's open ground is thinned by the
/// land use's clearing instead).
fn thicken_to_map(
    mut mix: ClassMix,
    mapped: Option<(forests::Forest, u8)>,
    biome: BiomeClass,
) -> ClassMix {
    if let Some((map, flags)) = mapped
        && flags & FOREST_COVER != 0
        && !forests::forest_biome(biome)
    {
        let closed = (1.0 - forests::open_share(map.cover)) as f32;
        mix.per_ha = mix.per_ha.max(MAPPED_TREE_PER_HA * closed);
    }
    mix
}

/// Whether a tree cell (`tree`) of `era` at `dir`, `height_m` above the sea, may grow conifers
/// ([`conifers_native`]): the rule is today's flora, so it holds in the Modern era only, read at
/// the cell's own place (not its texel's, so overlapping regions agree).
fn tree_conifers_native(
    tree: bool,
    era: VegetationEra,
    dir: crate::geo::RenderDir,
    height_m: f32,
) -> bool {
    if !tree || era != VegetationEra::Modern {
        return true;
    }
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
    conifers_native(lat, lon, f64::from(height_m))
}

/// The entry a cell's `pick` (uniform in 0..1) draws from `entries`: by the forest map's
/// needleleaved share where the map knows the forest's kind ([`pick_by_leaf`]), its larch share
/// of the picks ([`forests::Forest::larch`]: the first of the conifer picks, below `needle`)
/// growing larches at the conifers' heights; else by the entries' shares.
///
/// Where conifers are not `native` ([`conifers_native`]) the climate's table grows none: its
/// broadleaved entries share the picks. The map's needleleaved trees there are plantations, so
/// they stand only at the stops the map was made for (its cover is the stop's own,
/// [`FOREST_COVER`]), not at older stops that borrow the 1992 map's kind.
fn pick_entry(
    entries: &[MixEntry],
    pick: f32,
    mapped: Option<(forests::Forest, u8)>,
    native: bool,
) -> MixEntry {
    let kind = mapped.filter(|&(_, flags)| flags & FOREST_KIND != 0);
    if let Some((map, flags)) = kind {
        let planted_now = flags & FOREST_COVER != 0;
        let needle = if native || planted_now {
            map.needle as f32
        } else {
            0.0
        };
        let entry = pick_by_leaf(entries, pick, Some(needle));
        return if entry.kind == PlantKind::ConiferTree && pick < map.larch() as f32 {
            MixEntry {
                kind: PlantKind::Larch,
                ..entry
            }
        } else {
            entry
        };
    }
    if entries.is_empty() {
        return pick_by_leaf(entries, pick, None);
    }
    if !native {
        return pick_by_leaf(entries, pick, Some(0.0));
    }
    let mut acc = 0.0;
    *entries
        .iter()
        .find(|e| {
            acc += e.share;
            pick < acc
        })
        .or(entries.last())
        .expect("a mix that grows has entries")
}

/// Decides one cell, the rapids' rocks near it `rapids` (read for boulders only), with `exact_p`
/// reading the ground rules even where the keep value already exceeds the largest probability
/// they allow (the tests sum the exact probabilities).
pub(crate) fn decide_cell(
    field: &PlantField,
    class: SizeClass,
    cell: &LatticeCell,
    rapids: &[boulders::RapidsRock],
    exact_p: bool,
) -> Decision {
    if class == SizeClass::Boulder {
        return boulder_cell(field, cell, rapids, exact_p);
    }
    let mut d = Decision::undecided(seed_unit(cell.seed, STREAM_KEEP));
    let Some(stand) = Stand::read(field, class, cell, &mut d) else {
        return d;
    };
    let Some(ground) = stand.ground(&mut d, exact_p) else {
        return d;
    };
    stand.place(&ground, &mut d);
    d
}

/// Boulders keep off settled ground, off the fields of crops, whose farmers cleared them, off solar
/// farms, off a town's or a city's built-up ground (but for the bare rock below its waterfront), and off the roofscape the terrain paints, and out of lava lakes and ground an active vent buries.
fn boulder_cell(
    field: &PlantField,
    cell: &LatticeCell,
    rapids: &[boulders::RapidsRock],
    exact_p: bool,
) -> Decision {
    let settled = |(x, z): (f64, f64)| {
        field.settlements.is_some_and(|s| {
            s.reserved(x, z)
                || s.cultivated(x, z)
                || (s.urban(x, z)
                    && !on_bare_shore(field.grid, x, z, blended_height_m(field.grid, x, z)))
        }) || town_factor(field.grid, x, z) < 1.0
            || ploughed(field.grid, x, z)
            || on_solar_farm(field.grid, x, z)
            || field.grid.volcanic_at(x, z).excluded()
    };
    if field.basis.dir_to_local(cell.dir).is_some_and(settled) {
        return Decision::undecided(seed_unit(cell.seed, STREAM_KEEP));
    }
    boulders::decide_boulder(field, cell, rapids, exact_p)
}

/// A cell that may grow its class: where it is, its texel's categories and its mix.
struct Stand<'a> {
    field: &'a PlantField<'a>,
    class: SizeClass,
    cell: &'a LatticeCell,
    x: f64,
    z: f64,
    texel: &'a Field,
    i: usize,
    era: VegetationEra,
    biome: BiomeClass,
    continent: Continent,
    mangrove: bool,
    mix: ClassMix,
    mapped: Option<(forests::Forest, u8)>,
    /// A tree or shrub of Iceland's birch age ([`iceland::holds`]).
    iceland: bool,
    /// The grove of cherries this tree is one of.
    grove: Option<&'static Grove>,
}

/// The ground rules read at a cell that may keep a plant.
struct Ground {
    height: f32,
    slope: f32,
    riparian: f32,
    gallery: f32,
    early_water: Option<WaterSample>,
}

impl<'a> Stand<'a> {
    /// The cell's stand, or `None` (with `d` as far as it got) where nothing of the class grows.
    fn read(
        field: &'a PlantField<'a>,
        class: SizeClass,
        cell: &'a LatticeCell,
        d: &mut Decision,
    ) -> Option<Self> {
        let grid = field.grid;
        let seed = cell.seed;
        let (x, z) = field.basis.dir_to_local(cell.dir)?;
        if field
            .settlements
            .is_some_and(|s| s.reserved(x, z) || s.cultivated(x, z))
        {
            return None;
        }
        // Trees keep off every site's clearing, and far enough beyond it that their crowns stay
        // off its houses: no wood grows through a town or a camp. Shrubs also clear walls.
        if (class == SizeClass::Tree && field.settlements.is_some_and(|s| s.in_crown_reach(x, z)))
            || (class == SizeClass::Shrub
                && field
                    .settlements
                    .is_some_and(|s| s.near_building(x, z, 2.5)))
        {
            return None;
        }
        // The texel's categories.
        let (f, i) = pick_texel(grid, x, z, seed);
        let era = vegetation_era(field.age);
        let biome = BiomeClass::from_u8(f.surface()[i][0])?;
        let biome = habitat_biome(grid, x, z, cell.dir, era, biome);
        let continent =
            Continent::of_ecology(f.ecology()[i][ECOLOGY_CONTINENT]).unwrap_or(Continent::Unknown);
        let continent = if era == VegetationEra::Modern {
            flora(continent, cell.dir)
        } else {
            continent
        };
        (d.biome, d.continent) = (biome, continent);
        // A share of the cells as the stand the texel's mangrove cover makes (the texel picked
        // as the categories are, so the share blends between texels as they do) is mangrove
        // forest: mangroves alone in the tree class, nothing below them on the mud.
        let mangrove = era == VegetationEra::Modern
            && seed_unit(seed, STREAM_MANGROVE)
                < f64::from(mangroves::stand(ecology_mangrove(
                    f.ecology()[i][ECOLOGY_CONTINENT],
                )));
        if mangrove && class != SizeClass::Tree {
            return None;
        }
        // The forest's leaves are the rainforest canopy's dark green, which the terrain paints
        // under them (`terrain.wesl`'s MANGROVE_BIOME); the biome adds no riparian gain.
        let (biome, mix) = if mangrove {
            (BiomeClass::TropicalRainforest, MANGROVES)
        } else {
            (biome, plant_mix(era, biome, continent, field.age, class))
        };
        // The forest map, for the Modern era's trees (not the mangroves').
        let mapped = mapped_forest(f.forest()[i], class, era, mangrove);
        let grove = (class == SizeClass::Tree && era == VegetationEra::Modern && !mangrove)
            .then(|| field.grove(cell.dir, x, z))
            .flatten();
        let mut mix = thicken_to_map(mix, mapped, biome);
        if grove.is_some() {
            mix.per_ha = cherries::GROVE_PER_HA;
        }
        if mix.per_ha <= 0.0 {
            return None;
        }
        let iceland = matches!(class, SizeClass::Tree | SizeClass::Shrub)
            && era == VegetationEra::Modern
            && iceland::holds(field.age, cell.dir);
        Some(Stand {
            field,
            class,
            cell,
            x,
            z,
            texel: f,
            i,
            era,
            biome,
            continent,
            mangrove,
            mix,
            mapped,
            iceland,
            grove,
        })
    }

    /// Sets the keep test's probability `d.p`; the ground rules read where the cell passes it.
    fn ground(&self, d: &mut Decision, exact_p: bool) -> Option<Ground> {
        let (grid, class, x, z) = (self.field.grid, self.class, self.x, self.z);
        let volcanic = grid.volcanic_at(x, z);
        if class == SizeClass::Tree && volcanic.treeless() {
            return None;
        }
        let expected = volcanic.plant_factor()
            * f64::from(self.mix.per_ha)
            * self.cell.area_m2(class.cell_m())
            / 1e4;
        // The ground factor is at most the riparian gain's `1 + RIPARIAN_GAIN`, or a gallery's
        // floor ([`gallery_floor`]) where a river's taps are near: most cells of a sparse mix
        // are decided before reading anything more.
        // Iceland's rivers have no gallery.
        let floor = if self.iceland {
            0.0
        } else {
            gallery_floor(class, self.mix.per_ha)
        };
        if !exact_p && let Some(p) = sparse_bound(grid, x, z, d.keep, expected, floor) {
            // `p` is then only bounded: at most this.
            d.p = p;
            return None;
        }
        // The ground rules.
        let height = blended_height_m(grid, x, z);
        let slope = {
            const E: f64 = 1.0;
            let dx = blended_height_m(grid, x + E, z) - blended_height_m(grid, x - E, z);
            let dz = blended_height_m(grid, x, z + E) - blended_height_m(grid, x, z - E);
            dx.hypot(dz) / (2.0 * E as f32)
        };
        let ice = blended_byte(grid, x, z, |f, i| f.surface()[i][2]);
        let riparian = blended_byte(grid, x, z, |f, i| f.ecology()[i][ECOLOGY_RIPARIAN]);
        let (early_water, gallery) = woody_gallery(class, grid, x, z);
        let gallery = if self.iceland { 0.0 } else { gallery };
        let snowline = self.snowline_m();
        let rule = |riparian| {
            ground_factor(
                class,
                slope,
                ice,
                f64::from(height),
                snowline,
                riparian,
                self.biome,
            )
        };
        let factor = gallery_factor(rule, riparian, gallery, floor);
        // A mapped cemetery keeps its share of the land's trees whatever the land's clearing
        // (HYDE counts all of Brooklyn cleared) and the roofscape round it leave.
        d.p = expected
            * f64::from(factor)
            * if self.grove.is_some() {
                self.clear_of_houses(x, z)
            } else if self.in_cemetery(x, z) {
                CEMETERY_TREE_SHARE
            } else {
                clearing_factor(class, grid, x, z, slope, gallery, || {
                    self.field
                        .settlements
                        .is_some_and(|s| s.grazes_parcel(x, z))
                }) * self.town(x, z)
            };
        (d.keep < d.p).then_some(Ground {
            height,
            slope,
            riparian,
            gallery,
            early_water,
        })
    }

    /// What the town leaves of the class at `(x, z)`: [`town_factor`], but a garden suburb
    /// keeps [`YARD_TREE_SHARE`] of its land's trees in its yards and along its streets, and a
    /// mapped cemetery [`CEMETERY_TREE_SHARE`],
    /// clear of the houses and tombs ([`crate::settlement::field::YARD_TREE_CLEAR_M`]); no
    /// shrub or wild grass grows on their lawns.
    fn town(&self, x: f64, z: f64) -> f64 {
        let town = town_factor(self.field.grid, x, z);
        if self.class != SizeClass::Tree || town >= CEMETERY_TREE_SHARE {
            return town;
        }
        use crate::settlement::field::{Planting, YARD_TREE_CLEAR_M};
        let Some(s) = self.field.settlements else {
            return town;
        };
        if s.near_building(x, z, YARD_TREE_CLEAR_M) {
            return 0.0;
        }
        s.planting(x, z).map_or(town, |planting| {
            town.max(match planting {
                Planting::Yards => YARD_TREE_SHARE,
                Planting::Cemetery => CEMETERY_TREE_SHARE,
            })
        })
    }

    /// 1 where a grove's tree at `(x, z)` stands clear of the houses, else 0.
    fn clear_of_houses(&self, x: f64, z: f64) -> f64 {
        use crate::settlement::field::YARD_TREE_CLEAR_M;
        let by_house =
            |s: &crate::settlement::SettlementField| s.near_building(x, z, YARD_TREE_CLEAR_M);
        f64::from(u8::from(!self.field.settlements.is_some_and(by_house)))
    }

    /// Whether a tree of this class at `(x, z)` stands in a mapped cemetery, clear of its tombs.
    fn in_cemetery(&self, x: f64, z: f64) -> bool {
        use crate::settlement::field::{Planting, YARD_TREE_CLEAR_M};
        self.class == SizeClass::Tree
            && self.field.settlements.is_some_and(|s| {
                s.planting(x, z) == Some(Planting::Cemetery)
                    && !s.near_building(x, z, YARD_TREE_CLEAR_M)
            })
    }

    /// The snowline at the cell's palaeolatitude, raised by its texel's byte.
    fn snowline_m(&self) -> f64 {
        let paleolat = self
            .cell
            .dir
            .0
            .normalize()
            .y
            .clamp(-1.0, 1.0)
            .asin()
            .to_degrees();
        snowline_with_raise_m(
            paleolat,
            self.field.grid.spec.sea_level_anomaly_m,
            decode_snowline_raise(self.texel.surface()[self.i][3]),
        )
    }

    /// The cell's kind, by its share (an oasis's own trees where they differ, ruling R9-2; on a
    /// gallery strip, by its share, the riverside wood's, in the riparian green), and whether it
    /// is the riverside wood's. `tree`: a tree of the dry land, not a mangrove.
    fn pick(&self, ground: &Ground, tree: bool) -> (MixEntry, bool) {
        let seed = self.cell.seed;
        let (entries, riverside) = if tree {
            tree_entries(
                self.era,
                self.biome,
                self.continent,
                self.mix.entries,
                ground.riparian,
                ground.gallery,
                seed,
            )
        } else {
            (self.mix.entries, false)
        };
        let native =
            !self.iceland && tree_conifers_native(tree, self.era, self.cell.dir, ground.height);
        let share = seed_unit(seed, STREAM_KIND) as f32;
        let mut entry = pick_entry(entries, share, self.mapped, native);
        if entry.kind == PlantKind::FlyAgaric {
            let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(self.cell.dir));
            if !fly_agaric_native(lat, lon) {
                entry.kind = PlantKind::Mushroom;
            }
        }
        let flower = seed_unit(seed, STREAM_FLOWER) as f32;
        let entry = if self.class == SizeClass::Tree {
            self.or_cherry(entry, flower)
        } else {
            let (age, dir) = (self.field.age, self.cell.dir);
            let modern_shrub = self.class == SizeClass::Shrub && self.era == VegetationEra::Modern;
            let entry = if modern_shrub {
                fruit_trees::scattered(entry, age, dir, false, 1.0 - flower)
            } else {
                entry
            };
            in_bloom(entry, age, dir, ground.height, flower)
                .unwrap_or_else(|| in_flower(entry, age, self.biome, dir, flower))
        };
        (entry, riverside)
    }

    /// The tree the mix gives, or the cherry or fruit tree that stands there instead, by `roll`.
    fn or_cherry(&self, entry: MixEntry, roll: f32) -> MixEntry {
        if self.mangrove || self.era != VegetationEra::Modern {
            return entry;
        }
        if let Some(grove) = self.grove {
            return if roll < grove.share {
                MixEntry {
                    kind: PlantKind::CherryTree,
                    height_m: cherries::PLANTED_M,
                    ..entry
                }
            } else {
                entry
            };
        }
        let town = self
            .field
            .settlements
            .is_some_and(|s| s.planting(self.x, self.z).is_some());
        let (age, dir) = (self.field.age, self.cell.dir);
        let entry = cherries::wild_or_town(entry, age, dir, town, roll);
        // From the other end of the roll, so that each keeps its share.
        fruit_trees::scattered(entry, age, dir, town, 1.0 - roll)
    }

    /// How low and how high (m) the cell's plant of `entry` may be.
    fn heights(&self, entry: &MixEntry) -> [f32; 2] {
        let range = variant_height_m(entry, plant_variant(self.cell.seed));
        if self.class == SizeClass::Tree && !planted(entry, range) {
            let forest = self.texel.forest()[self.i];
            let iceland = self.iceland.then_some(self.field.age);
            stand_heights(entry, range, forest, self.cell.dir, self.era, iceland)
        } else if self.class == SizeClass::Ground && on_solar_farm(self.field.grid, self.x, self.z)
        {
            [0, 1].map(|k| range[k].min(MOWN_M[k]))
        } else {
            range
        }
    }

    /// Picks the kept cell's kind and, unless water or the swash takes it, its plant.
    fn place(&self, ground: &Ground, d: &mut Decision) {
        let (grid, class, x, z, seed) =
            (self.field.grid, self.class, self.x, self.z, self.cell.seed);
        let tree = class == SizeClass::Tree && !self.mangrove;
        let (entry, riverside) = self.pick(ground, tree);
        let entry = &entry;
        d.kind = Some(entry.kind);
        // Water. Mangroves stand in the shallows on their stilt roots.
        let water = ground
            .early_water
            .unwrap_or_else(|| blended_water(grid, x, z));
        let height = ground.height;
        let wet_m = if self.mangrove { MANGROVE_WATER_M } else { 0.0 } + DRAWN_WATER_M;
        if (water.ribbon_m >= 0.0 && water.level_m > height + wet_m)
            || in_creek(&water, self.mangrove)
        {
            d.in_water = true;
            return;
        }
        // The beach the swash washes over: no tree, shrub or grass stands in its water at the
        // top of each wave (bug shots of 2026-12-03, a forest on a Lake Erie shore). The
        // shore's own plants, which grow only by the water, may. Nor does any root in pebbles or
        // bare rock the storms reach. A grove was planted along a wall that keeps the waves off.
        let standing = water.ribbon_m >= RIBBON_NONE_M as f32;
        let bulrush = self.bulrush(&water, ground.slope) && !on_solar_farm(grid, x, z);
        let shore_plant = matches!(entry.kind, PlantKind::MicrobialMat | PlantKind::EarlyStalk);
        // Standing water only: beside a river the blend of its texels' levels is no shore's.
        if !shore_plant
            && !bulrush
            && !self.mangrove
            && standing
            && self.grove.is_none()
            && (swash_crest_m(grid, x, z) > -0.15 || on_bare_shore(grid, x, z, height))
        {
            d.in_swash = true;
            return;
        }
        let (kind, [lo, hi]) = if bulrush {
            d.near_water = Some(true);
            (PlantKind::Bulrush, [1.2, 2.2])
        } else {
            (entry.kind, self.heights(entry))
        };
        d.kind = Some(kind);
        let height_m = lo + (hi - lo) * seed_unit(seed, STREAM_HEIGHT) as f32;
        if tree && self.too_near_water(&water, height_m, d) {
            return;
        }
        if !tree
            && !bulrush
            && !shore_plant
            && !self.mangrove
            && on_bare_bank(&water, class, seed_unit(seed, STREAM_YAW))
        {
            d.in_water = true;
            return;
        }
        if shore_plant {
            let near = near_drawn_water(grid, x, z);
            d.near_water = Some(near);
            if !near {
                return;
            }
        }
        // Birches are the riverside wood's bright broadleaf green, as the canopy painted under
        // them is, not the dark of the climate's conifers.
        let birch = tree && self.iceland && kind == PlantKind::BroadleafTree;
        // Turn and seat.
        let yaw = (std::f64::consts::TAU * seed_unit(seed, STREAM_YAW)) as f32;
        let seat = drawn_ground_m(grid, &self.field.settings, x, z, 0);
        d.plant = Some(Plant {
            kind,
            local_m: DVec3::new(x, f64::from(seat) - f64::from(PLANT_EMBED * height_m), z),
            height_m,
            yaw,
            seed,
            biome: if riverside || birch {
                GALLERY_BIOME
            } else {
                self.biome
            },
            era: self.era,
        });
    }

    /// Whether the ground class grows bulrushes here instead of its mix. A river's signed
    /// ribbon gives the bank distance directly; at a lake, the height above its surface,
    /// excluding the sea (level zero).
    fn bulrush(&self, water: &WaterSample, slope: f32) -> bool {
        let standing = water.ribbon_m >= RIBBON_NONE_M as f32;
        self.class == SizeClass::Ground
            && self.era == VegetationEra::Modern
            && slope < if standing { 0.15 } else { 1.25 * BANK_SLOPE }
            && water.thickness_m >= -0.35
            && seed_unit(self.cell.seed, STREAM_BULRUSH) < 0.65
            && if standing {
                water.level_m > 0.0 && near_drawn_water(self.field.grid, self.x, self.z)
            } else {
                // The foot of the bank.
                water.ribbon_m >= -0.35 / BANK_SLOPE
            }
    }

    /// Whether a tree `height_m` tall would stand inside its bank clearance (noted in `d`).
    fn too_near_water(&self, water: &WaterSample, height_m: f32, d: &mut Decision) -> bool {
        let clearance_m = bank_clearance_m(height_m, water.half_width_m);
        let near = water.ribbon_m < RIBBON_NONE_M as f32
            && water.ribbon_m >= -clearance_m
            && water.thickness_m >= -clearance_m;
        d.near_water = Some(near);
        near
    }
}

/// Whether a tree keeps the height it is grown to, and not that of the wood about it: a planted
/// cherry's or a fruit tree's.
fn planted(entry: &MixEntry, range: [f32; 2]) -> bool {
    entry.kind == PlantKind::CherryTree && range == cherries::PLANTED_M
        || fruit_trees::grown_for_fruit(entry.kind)
}

fn land_share(grid: &RegionGrid, x: f64, z: f64, channel: usize) -> f32 {
    if let Some(cover) = grid.surveyed_land().at(x, z) {
        return cover.shares()[channel];
    }
    blended_byte(grid, x, z, |f, i| match f.landuse()[i][channel] {
        LANDUSE_UNKNOWN => 0,
        b => b,
    }) * (255.0 / SHARE_SCALE)
}

/// The built shares over which plants thin out to none: from where `terrain.wesl`'s `town_at`
/// starts its roofscape on average (`TOWN_BUILT.x`) to where it covers about half the ground,
/// so no tree or tuft of grass stands on a city's roofs (city fabric, the 1776 London renders)
/// while thinly built suburbs keep theirs.
pub const TOWN_PLANT_BUILT: (f32, f32) = (0.18, 0.35);

/// The share of its land's trees a garden suburb keeps among its houses (`Stand::town`): a
/// few yard and street trees on each block, about one to a lot in wooded country, not the
/// wild wood the land would grow (Tony, 2026-12-16: suburbs read as too wild).
pub const YARD_TREE_SHARE: f64 = 0.15;

/// The share of its land's trees a mapped cemetery keeps among its tombs (Green-Wood's renders,
/// 2026-12-18: a wooded cemetery drawn as open lawn): most of a wood's, its lawns and headstone
/// rows between.
pub const CEMETERY_TREE_SHARE: f64 = 0.6;

/// What a roofscape leaves of the plants at region-local `(x, z)`: 1 where the built share is
/// at most [`TOWN_PLANT_BUILT`]`.0`, falling to 0 at its `.1`.
pub(crate) fn town_factor(grid: &RegionGrid, x: f64, z: f64) -> f64 {
    let built = land_share(grid, x, z, LANDUSE_BUILT);
    let (lo, hi) = TOWN_PLANT_BUILT;
    let t = ((built - lo) / (hi - lo)).clamp(0.0, 1.0);
    f64::from(1.0 - t * t * (3.0 - 2.0 * t))
}

/// The share of region-local `(x, z)` the terrain paint lays out as fields or pasture
/// (`terrain.wesl`'s `fields_at` paints none at or below [`NO_FIELDS_SHARE`]).
pub fn farmland_share(grid: &RegionGrid, x: f64, z: f64) -> f32 {
    land_share(grid, x, z, LANDUSE_CROPLAND) + land_share(grid, x, z, LANDUSE_PASTURE)
}

/// The farmland share at or below which the paint lays no field (`fields_at`).
pub const NO_FIELDS_SHARE: f32 = 0.002;

/// The crop part of the painted fields, excluding pasture and the sea margin.
/// Callers placing small ground details check slope and water at the plant.
pub fn cropland(grid: &RegionGrid, x: f64, z: f64) -> bool {
    if grid.volcanic_at(x, z).excluded() {
        return false;
    }
    let crop = land_share(grid, x, z, LANDUSE_CROPLAND);
    parcels::farmed([x as f32, z as f32], crop, 0.)
        && field_sea_margin(grid, x, z, crop) >= 0.5
        && !keeps_fields_off(&blended_water(grid, x, z))
}

/// Whether region-local `(x, z)` is open country: fields, pasture, or land that grows no forest.
pub fn open_country(grid: &RegionGrid, x: f64, z: f64) -> bool {
    let wooded = |f: &Field, i: usize| {
        let biome = BiomeClass::from_u8(f.surface()[i][0]);
        if biome.is_none_or(super::forests::forest_biome) {
            255
        } else {
            0
        }
    };
    !grid.volcanic_at(x, z).excluded()
        && land_share(grid, x, z, LANDUSE_BUILT) < TOWN_PLANT_BUILT.0
        && (farmland_share(grid, x, z) > 0.25 || blended_byte(grid, x, z, wooded) < 0.5)
}

fn on_solar_farm(grid: &RegionGrid, x: f64, z: f64) -> bool {
    grid.surveyed_land().at(x, z) == Some(crate::region::land_cover::Cover::Solar)
}

/// How high (m) the wild plants of the ground grow on a solar farm, where sheep or mowers keep them
/// under the panels: left tall, the tufts between the rows looked like a crop (Tony, 2026-12-29).
const MOWN_M: [f32; 2] = [0.06, 0.2];

/// The slope from which the paint lays no field: the midpoint of the terrain shader's fade (0.075
/// to 0.16).
const STEEPEST_FIELD: f32 = 0.1175;

/// Whether a crop is grown at a point: [`cropland`] that is not too steep for a field.
pub(super) fn ploughed(grid: &RegionGrid, x: f64, z: f64) -> bool {
    const APART_M: f64 = 4.0;
    let height = |dx: f64, dz: f64| blended_height_m(grid, x + dx, z + dz);
    let rise = |dx: f64, dz: f64| height(dx, dz) - height(-dx, -dz);
    cropland(grid, x, z)
        && rise(APART_M, 0.).hypot(rise(0., APART_M)) < STEEPEST_FIELD * 2. * APART_M as f32
}

/// The pasture part of the painted fields, as [`cropland`] is their crop part: no field that a
/// settlement's edge has turned to grass, and no crop beside a river.
pub fn meadow(grid: &RegionGrid, x: f64, z: f64) -> bool {
    if grid.volcanic_at(x, z).excluded() {
        return false;
    }
    let crop = land_share(grid, x, z, LANDUSE_CROPLAND);
    let share = crop + land_share(grid, x, z, LANDUSE_PASTURE);
    let xz = [x as f32, z as f32];
    parcels::farmed(xz, share, 0.)
        && !parcels::farmed(xz, crop, 0.)
        && field_sea_margin(grid, x, z, share) >= 0.5
        && !keeps_fields_off(&blended_water(grid, x, z))
}

/// How much of a river's gallery strip ([`GALLERY_REACH_M`]) a point with this drawn water lies
/// in: 1 within `[0]` m of the river's edge (and in its channel), none from `[1]` m out, both
/// farther by [`GALLERY_REACH_PER_HALF_WIDTH`] times the river's half-width (at most
/// [`GALLERY_HALF_WIDTH_CAP_M`]) and nearer toward a creek's head (both scaled by its half-width's
/// share of [`GALLERY_FULL_HALF_WIDTH_M`], at least [`GALLERY_HEAD_SHARE`]), by the ribbon's
/// distance to the edge; none by standing water (a ribbon of about
/// [`RIBBON_NONE_M`]) or where no river is near (a dry tap's `−RIBBON_NONE_M`). Mirrored by
/// `terrain.wesl`'s `river_bank_at`.
pub fn gallery_of(water: &WaterSample) -> f32 {
    gallery_reach(water).map_or(0.0, |[near, far]| {
        1.0 - smoothstep_f32(near, far, -water.ribbon_m)
    })
}

/// Whether a point with this drawn water lies too near a river for a crop: within its gallery
/// strip's outer reach ([`gallery_of`]'s `[1]`) and [`FIELD_BANK_BUFFER_M`] beyond it, or in
/// its channel. None by standing water or where no river is near, as [`gallery_of`]. Mirrored
/// by `terrain.wesl`'s `river_bank_at`, where a crop parcel turns to grass.
pub fn keeps_fields_off(water: &WaterSample) -> bool {
    gallery_reach(water).is_some_and(|[_, far]| -water.ribbon_m < far + FIELD_BANK_BUFFER_M)
}

/// The distances from a river's edge (m) at which its gallery strip starts to fade and is gone
/// ([`gallery_of`]); `None` by standing water or where no river is near.
fn gallery_reach(water: &WaterSample) -> Option<[f32; 2]> {
    if water.ribbon_m >= GALLERY_STANDING * RIBBON_NONE_M as f32 {
        return None;
    }
    let out =
        GALLERY_REACH_PER_HALF_WIDTH * water.half_width_m.clamp(0.0, GALLERY_HALF_WIDTH_CAP_M);
    let share = (water.half_width_m / GALLERY_FULL_HALF_WIDTH_M).clamp(GALLERY_HEAD_SHARE, 1.0);
    Some(GALLERY_REACH_M.map(|r| r * share + out))
}

/// The water at a point for the woody classes, read early because a river's gallery strip is
/// theirs, and how much of that strip the point lies in ([`gallery_of`]); none for other classes.
fn woody_gallery(
    class: SizeClass,
    grid: &RegionGrid,
    x: f64,
    z: f64,
) -> (Option<WaterSample>, f32) {
    if !matches!(class, SizeClass::Tree | SizeClass::Shrub) {
        return (None, 0.0);
    }
    let water = blended_water(grid, x, z);
    let gallery = gallery_of(&water);
    (Some(water), gallery)
}

/// A class's ground factor by `rule` at this riparian byte, raised on a gallery strip: the
/// gallery's gain holds in every climate, its trees keep at least `floor` ([`gallery_floor`])
/// times the gallery, and a dry bank keeps the largest.
fn gallery_factor(rule: impl Fn(f32) -> f32, riparian: f32, gallery: f32, floor: f32) -> f32 {
    let factor = rule(riparian);
    if gallery > 0.0 {
        let open = rule(0.0);
        factor
            .max(open * (1.0 + RIPARIAN_GAIN * gallery))
            .max(open * floor * gallery)
    } else {
        factor
    }
}

/// Where a sparse mix's cell is decided before the ground rules, the bound on its `p`: a `keep`
/// at or over the riparian gain's `expected × (1 + RIPARIAN_GAIN)` keeps nothing unless a
/// gallery's `floor` ([`gallery_floor`]) raises it, which it can only where a river's taps are
/// near ([`river_taps_near`]). `None` where the rules must decide.
fn sparse_bound(
    grid: &RegionGrid,
    x: f64,
    z: f64,
    keep: f64,
    expected: f64,
    floor: f32,
) -> Option<f64> {
    let bound = expected * f64::from(1.0 + RIPARIAN_GAIN);
    let most = bound.max(expected * f64::from(floor));
    if keep >= most {
        Some(most)
    } else if keep >= bound && !river_taps_near(grid, x, z) {
        Some(bound)
    } else {
        None
    }
}

/// A tree's entries (the mix's `entries` but where they differ) and whether it is a gallery's
/// own: an American desert oasis's where the riparian byte reaches [`OASIS_RIPARIAN`] (ruling
/// R9-2), else on a gallery strip, with the gallery's chance, the riverside wood's
/// ([`gallery_trees`]).
fn tree_entries(
    era: VegetationEra,
    biome: BiomeClass,
    continent: Continent,
    entries: &'static [MixEntry],
    riparian: f32,
    gallery: f32,
    seed: u32,
) -> (&'static [MixEntry], bool) {
    if let Some(oasis) = oasis_trees(era, biome, continent)
        && riparian >= OASIS_RIPARIAN
    {
        return (oasis, false);
    }
    match gallery_trees(era, biome) {
        Some(wood) if seed_unit(seed, STREAM_GALLERY) < f64::from(gallery) => (wood, true),
        _ => (entries, false),
    }
}

/// How far (m) a tree of `height_m` keeps from the edge of a river `half_width_m` wide: half its
/// height plus two metres, but beside a creek at most two metres plus
/// [`CREEK_CLEARANCE_PER_HALF_WIDTH`] times its half-width. It stands clear of the bank's slope.
fn bank_clearance_m(height_m: f32, half_width_m: f32) -> f32 {
    (2.0 + 0.5 * height_m)
        .min(2.0 + CREEK_CLEARANCE_PER_HALF_WIDTH * half_width_m.max(0.0))
        .max(bank_width_m(half_width_m) + 1.0)
}

/// Whether a shrub or a tuft rooted by a seed `pick` (0 to 1) at `water` would stand on the bare
/// slope of a river's bank ([`crate::terrain::river_bank`]): shrubs keep to its top, and grass
/// comes a little way down it.
fn on_bare_bank(water: &WaterSample, class: SizeClass, pick: f64) -> bool {
    let share = match class {
        SizeClass::Ground => 0.45 + 0.5 * pick as f32,
        _ => 1.0,
    };
    on_bank(water, share)
}

/// The factor over a class's density of `per_ha` that makes a full gallery's trees
/// [`GALLERY_TREE_PER_HA`]: none for the other classes, nor where the land grows no trees.
fn gallery_floor(class: SizeClass, per_ha: f32) -> f32 {
    if class == SizeClass::Tree && per_ha > 0.0 {
        GALLERY_TREE_PER_HA / per_ha
    } else {
        0.0
    }
}

/// Ribbons over this share of [`RIBBON_NONE_M`] are standing water's, not a river's (the wet
/// bank's `WET_BANK_STANDING.x` in `terrain.wesl`).
const GALLERY_STANDING: f32 = 0.3;

/// How far beyond a river's edge (m) a plant's base keeps, so that a tuft's or a shrub's spread
/// stays off the channel the terrain paints ([`in_creek`]).
pub const CREEK_PLANT_MARGIN_M: f32 = 0.5;

/// Whether a plant at `water` stands in a river's channel, or within [`CREEK_PLANT_MARGIN_M`] of
/// its edge, whatever the water's level: a creek narrower than the carve's least width
/// (`PAINTED_STREAM_W_M` in worldgen's rivers) is painted on ground left as it is (the terrain's
/// `stream_line_at` stripe, across the ribbon), so its level need not stand over the ground, yet
/// no plant grows in it (the 2026-12-16 Cameroon bug shot: grass and a succulent mid-creek).
/// Mangroves stand in the shallows ([`MANGROVE_WATER_M`]) and keep the level test alone.
fn in_creek(water: &WaterSample, mangrove: bool) -> bool {
    !mangrove
        && water.ribbon_m >= -CREEK_PLANT_MARGIN_M
        && water.ribbon_m < GALLERY_STANDING * RIBBON_NONE_M as f32
}

/// What land use leaves of a class (M5 Task 9): ground plants and boulders keep their density
/// (fields are the terrain paint's, ruling R17). Trees and shrubs keep none in a parcel the paint
/// farms ([`parcels::farmed`]) nor in the grassy margin where a wood meets one
/// ([`parcels::in_wood_margin`]), and elsewhere `(1 − clearing) / ((1 − farmed)(1 − margin))`
/// ([`parcels::wood_margin_share`]), so that over many parcels they still keep `1 − clearing` of
/// themselves. The shares are read bilinearly and
/// blended between the fields as the paint reads them, unknown texels counting as nothing
/// cleared. On a river's gallery strip (`gallery`, [`gallery_of`]) the paint lays no field where
/// it is at least half, and there the clearing takes only `1 − gallery` of its share: the
/// bank's wood stands. (On the headland past it, [`keeps_fields_off`], a crop parcel is grass,
/// still farmed.) Nor do they keep any in a parcel a village grazes (`grazed`,
/// [`crate::settlement::SettlementField::grazes_parcel`]), which the paint lays as pasture.
pub(crate) fn clearing_factor(
    class: SizeClass,
    grid: &RegionGrid,
    x: f64,
    z: f64,
    slope: f32,
    gallery: f32,
    grazed: impl FnOnce() -> bool,
) -> f64 {
    match class {
        SizeClass::Tree | SizeClass::Shrub => {
            let share = |c| land_share(grid, x, z, c);
            let (crop, pasture) = (share(LANDUSE_CROPLAND), share(LANDUSE_PASTURE));
            let clearing = share(LANDUSE_CLEARING).clamp(0.0, 1.0);
            if gallery >= 0.5 {
                return f64::from(1.0 - clearing * (1.0 - gallery));
            }
            // At the sea's edge the paint lays no field and gives the canopy back
            // (`parcels::sea_margin`): the trees take it back too.
            if slope >= STEEPEST_FIELD || field_sea_margin(grid, x, z, crop + pasture) < 0.5 {
                return f64::from(1.0 - clearing);
            }
            let farmed = (crop + pasture).min(1.0);
            let xz = [x as f32, z as f32];
            if farmed >= 1.0
                || parcels::farmed(xz, crop, pasture)
                || parcels::in_wood_margin(xz, crop, pasture)
                || (crop + pasture > parcels::MIN_FARMED && grazed())
            {
                return 0.0;
            }
            let open = (1.0 - farmed) * (1.0 - parcels::wood_margin_share(farmed));
            f64::from(((1.0 - clearing) / open.max(1e-3)).clamp(0.0, 1.0))
        }
        SizeClass::Ground | SizeClass::Boulder => 1.0,
    }
}

/// How much of the fields the paint keeps at local `(x, z)` on the sea's shore
/// ([`parcels::sea_margin`]), as `terrain.wesl` decides it: only where some land use is farmed,
/// the ground is below [`parcels::FIELD_SEA_CHECK_M`] and a texel round the point carries the
/// shore flag; 1 elsewhere.
pub(crate) fn field_sea_margin(grid: &RegionGrid, x: f64, z: f64, share: f32) -> f32 {
    if share <= parcels::MIN_FARMED || blended_height_m(grid, x, z) >= parcels::FIELD_SEA_CHECK_M {
        return 1.0;
    }
    let shore = blended_byte(grid, x, z, |f: &Field, i: usize| {
        if f.surface()[i][3] & SURFACE_SHORE != 0 {
            255
        } else {
            0
        }
    });
    if shore <= 0.0 {
        return 1.0;
    }
    let t = (shore / 0.35).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    let margin = parcels::sea_margin([x as f32, z as f32], |p| {
        blended_height_m(grid, f64::from(p[0]), f64::from(p[1]))
    });
    1.0 + (margin - 1.0) * smooth
}

/// Probe directions around a point for [`near_drawn_water`].
const SHORE_PROBES: usize = 16;

/// Whether drawn water lies within [`SHORE_REACH_M`] of local `(x, z)`: the point itself or a
/// probe on rings at a quarter, half, three quarters and all of the reach, 16 directions each
/// (the outer ring's probes are under 8 m apart, finer than any drawn river that matters for a
/// shore plant). A cell whose four taps in each field carry the full water fade (the nearest
/// water at least 600 m from each texel, so more than the reach from any point between them,
/// at texels no wider than 1.1 km) is answered without probing.
pub fn near_drawn_water(grid: &RegionGrid, x: f64, z: f64) -> bool {
    water_within(grid, x, z, SHORE_REACH_M)
}

/// [`near_drawn_water`], but within `reach` m.
fn water_within(grid: &RegionGrid, x: f64, z: f64, reach: f64) -> bool {
    let far = |f: &Field| {
        let (idx, _, _) = taps(f, x, z);
        f.spacing_m() <= 1_150.0
            && idx
                .iter()
                .all(|&i| f.ecology()[i][ECOLOGY_WATER_FADE] == 255)
    };
    let s = blend_weight(grid, x, z);
    if far(&grid.inner) && (s == 0.0 || far(&grid.apron)) {
        return false;
    }
    let wet = |px: f64, pz: f64| {
        blended_surface_m(grid, px, pz) > blended_height_m(grid, px, pz) + DRAWN_WATER_M
    };
    if wet(x, z) {
        return true;
    }
    (1..=4).any(|ring| {
        let r = reach * f64::from(ring) / 4.0;
        (0..SHORE_PROBES).any(|k| {
            let a = std::f64::consts::TAU * k as f64 / SHORE_PROBES as f64;
            wet(x + r * a.cos(), z + r * a.sin())
        })
    })
}

pub mod boulders;

/// The sand-sea mask's noise scale (m): sand seas are tens of km across, the rest of the desert
/// is stony plain.
pub const SAND_SEA_SCALE_M: f32 = 40_000.0;
/// The true slopes (rise over run) over which the sand sea fades out: the desert there is stony
/// plain, so the dunes' tilt never rides on a hillside's. Mirrored as `DUNE_SLOPE` in
/// `terrain.wesl`.
pub const DUNE_SLOPE: [f32; 2] = [0.03, 0.07];

/// Broad biome, moisture and ground checks for desert wildlife. The renderer
/// further restricts this to the sand-sea pattern painted by terrain.wesl.
pub fn desert_floor(grid: &RegionGrid, x: f64, z: f64) -> bool {
    use crate::region::biome::sand_sea_weight;
    if blended_byte(grid, x, z, |f, i| {
        if BiomeClass::from_u8(f.surface()[i][0]).is_some_and(|b| sand_sea_weight(b) > 0.) {
            255
        } else {
            0
        }
    }) < 0.8
    {
        return false;
    }
    let w = blended_water(grid, x, z);
    blended_height_m(grid, x, z) > 2.
        && (w.ribbon_m < 0. || w.thickness_m < 0.)
        && blended_byte(grid, x, z, |f, i| f.ecology()[i][ECOLOGY_RIPARIAN]) < 0.12
        && blended_byte(grid, x, z, |f, i| f.surface()[i][2]) < 0.01
        && grid.surveyed_land().at(x, z).map_or_else(
            || {
                blended_byte(grid, x, z, |f, i| match f.landuse()[i][LANDUSE_CLEARING] {
                    LANDUSE_UNKNOWN => 0,
                    value => value,
                })
            },
            |c| c.shares()[LANDUSE_CLEARING],
        ) < 0.2
}

/// Low, gently sloping sea sand for close-up beach scatter: none where the shore is shingle or
/// rock.
pub fn beach_sand(grid: &RegionGrid, x: f64, z: f64) -> bool {
    // A coast that records no ground is painted as sand.
    beach(grid, x, z, SAND_M) && mostly_sand(grid, x, z)
}

fn mostly_sand(grid: &RegionGrid, x: f64, z: f64) -> bool {
    let ground = shore_ground(grid, x, z);
    ground.sand > 0.5 && ground.sand >= ground.shingle + ground.rock
}

/// Low, gently sloping shingle of the sea's shore, for close-up pebbles.
pub fn beach_shingle(grid: &RegionGrid, x: f64, z: f64) -> bool {
    beach(grid, x, z, SHINGLE_M) && shore_ground(grid, x, z).shingle > 0.5
}

/// Whether ground `h` metres above the sea is a shore's rock or pebbles that storm waves keep bare:
/// most of it at the water's edge, less of it higher up.
fn on_bare_shore(grid: &RegionGrid, x: f64, z: f64, h: f32) -> bool {
    let [full, none] = BARE_SHORE_M;
    let reached = 1.0 - smoothstep_f32(full, none, h);
    reached > 0.5 && {
        let ground = shore_ground(grid, x, z);
        (ground.rock + ground.shingle) * reached > 0.5
    }
}

/// The heights (m above the sea) between which a beach shows its sand and its shingle: storms throw
/// stones up the higher, and those under the waves' edge show as each draws back.
const SAND_M: [f32; 2] = [0.015, 2.0];
const SHINGLE_M: [f32; 2] = [-0.6, 4.0];

/// A gently sloping strip of the sea's shore, between the heights `low` and `top` (m). Require a majority
/// coastal footprint so the scatter stays inside the terrain paint's shore band.
fn beach(grid: &RegionGrid, x: f64, z: f64, band: [f32; 2]) -> bool {
    shore_share(grid, x, z) >= 0.251 && gentle_shore(grid, x, z, band)
}

/// How much of the ground round local `(x, z)` its texels take for the sea's shore, up to a half.
fn shore_share(grid: &RegionGrid, x: f64, z: f64) -> f32 {
    blended_byte(grid, x, z, |f, i| f.surface()[i][3] & SURFACE_SHORE)
}

fn gentle_shore(grid: &RegionGrid, x: f64, z: f64, [low, top]: [f32; 2]) -> bool {
    let h = blended_height_m(grid, x, z);
    if !(low..top).contains(&h) || blended_byte(grid, x, z, |f, i| f.surface()[i][2]) > 0.01 {
        return false;
    }
    let water = blended_water(grid, x, z);
    if water.ribbon_m < RIBBON_NONE_M as f32 || water.level_m >= h.max(SAND_M[0]) {
        return false;
    }
    let dx = blended_height_m(grid, x + 1., z) - blended_height_m(grid, x - 1., z);
    let dz = blended_height_m(grid, x, z + 1.) - blended_height_m(grid, x, z - 1.);
    dx.hypot(dz) < 0.32
}

/// Dry, ice-free, non-mangrove sandy sea beach outside the swash zone and polar biomes.
pub fn dry_beach_sand(grid: &RegionGrid, x: f64, z: f64) -> bool {
    beach_sand(grid, x, z) && dry_and_open(grid, x, z)
}

/// [`dry_beach_sand`] as far as any texel of the shore reaches: a narrow beach before a town can
/// have most of its texels inland or at sea.
pub fn sandy_waterfront(grid: &RegionGrid, x: f64, z: f64) -> bool {
    shore_share(grid, x, z) > 0.0
        && gentle_shore(grid, x, z, SAND_M)
        && mostly_sand(grid, x, z)
        && dry_and_open(grid, x, z)
}

fn dry_and_open(grid: &RegionGrid, x: f64, z: f64) -> bool {
    if swash_crest_m(grid, x, z) > 0.0 {
        return false;
    }
    if blended_byte(grid, x, z, |f, i| {
        (ecology_mangrove(f.ecology()[i][ECOLOGY_CONTINENT]) * 255.0).round() as u8
    }) > 0.1
    {
        return false;
    }
    !matches!(
        biome_at(grid, x, z),
        Some(BiomeClass::Tundra | BiomeClass::IceCap)
    )
}

/// The biome of the ground at local `(x, z)`.
pub fn biome_at(grid: &RegionGrid, x: f64, z: f64) -> Option<BiomeClass> {
    let (f, i) = pick_texel(grid, x, z, 0);
    BiomeClass::from_u8(f.surface()[i][0])
}

/// Plate-aware continent at the same texel used to place the anchor plant.
pub fn continent_at_plant(grid: &RegionGrid, p: &Plant) -> Continent {
    let (field, i) = pick_texel(grid, p.local_m.x, p.local_m.z, p.seed);
    Continent::of_ecology(field.ecology()[i][ECOLOGY_CONTINENT]).unwrap_or(Continent::Unknown)
}

const ORCHARD_SEED_SPOT: u32 = 0x0f41_7a11;
const ORCHARD_STREAM_HEIGHT: u32 = 41;
const ORCHARD_STREAM_YAW: u32 = 42;

/// The tree at a `spot` of the parcels' rows, where its parcel is an orchard and the ground there
/// is farmed.
fn in_orchard(field: &PlantField, spot: &crate::landuse::orchards::Spot) -> Option<Plant> {
    let grid = field.grid;
    let roll = crate::landuse::parcels::unit_hash(spot.key, crate::landuse::crops::SEED_CROP);
    let (x, z) = (spot.at.x, spot.at.y);
    let dir = field.basis.local_to_dir(x, z);
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
    let orchard = crate::landuse::orchards::at(field.age, lat, lon).filter(|o| roll < o.share)?;
    let built = |s: &crate::settlement::SettlementField| {
        s.reserved(x, z) || s.cultivated(x, z) || s.in_crown_reach(x, z)
    };
    if field.settlements.is_some_and(built)
        || grid.surveyed_land().at(x, z).is_some()
        || town_factor(grid, x, z) < 1.0
        || !ploughed(grid, x, z)
    {
        return None;
    }
    let tree = orchard.tree(spot.key);
    let salt = ORCHARD_SEED_SPOT
        ^ crate::region::noise::hash3([spot.key[0], spot.key[1], 0], ORCHARD_SEED_SPOT);
    let seed = crate::region::noise::hash3([spot.ij[0], spot.ij[1], 1], salt);
    let (texels, i) = pick_texel(grid, x, z, seed);
    let [lo, hi] = fruit_trees::height_m(tree);
    let height_m = lo + (hi - lo) * seed_unit(seed, ORCHARD_STREAM_HEIGHT) as f32;
    let seat = drawn_ground_m(grid, &field.settings, x, z, 0);
    Some(Plant {
        kind: fruit_trees::kind(tree),
        local_m: DVec3::new(x, f64::from(seat) - f64::from(PLANT_EMBED * height_m), z),
        height_m,
        yaw: (std::f64::consts::TAU * seed_unit(seed, ORCHARD_STREAM_YAW)) as f32,
        seed,
        biome: BiomeClass::from_u8(texels.surface()[i][0])?,
        era: vegetation_era(field.age),
    })
}

/// The places in the rows of the parcels of a tile of trees, where `field`'s region plants
/// orchards at all.
fn orchard_rows(
    field: &PlantField,
    class: SizeClass,
    min_m: [f64; 2],
    size_m: f64,
) -> Box<dyn Iterator<Item = crate::landuse::orchards::Spot> + Send + Sync> {
    if !field.orchards
        || class != SizeClass::Tree
        || vegetation_era(field.age) != VegetationEra::Modern
    {
        return Box::new(std::iter::empty());
    }
    Box::new(crate::landuse::orchards::spots(min_m.into(), size_m))
}

#[cfg(any(test, feature = "test-tables"))]
pub mod fixtures;
#[cfg(test)]
mod tests;
