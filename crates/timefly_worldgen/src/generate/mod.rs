//! The region generator (design spec §5.3–§5.5): coarse truth, amplified.
//!
//! Terrain combines three inputs:
//! - `coarse` is the coarse field upsampled bilinearly from a lattice of coarse nodes;
//! - `D` is detail noise seeded by the texel's canonical crust-space position (its
//!   [`LatticeKey`](timefly_core::region::coarse::LatticeKey)), with only the octaves finer than the source data;
//! - `corners` are the coarse field at `(±spacing/2, ±spacing/2)` along the texel's own east and
//!   north. Where all four agree on land or sea, `h` keeps their side of sea level
//!   ([`coastline_clamp`]), so detail draws fractal coastlines only inside the data's own
//!   uncertainty band and never lifts open ocean. On PaleoDEM terrain with continental
//!   hydrology, the centre also constrains relief so narrow inlets between land corners survive.
//!
//! **The coarse lattice is global, not the region's.** Nodes are the texel centres of a cube map
//! whose face-centre texel spans `max(spacing/4, texel)`, and upsampling is
//! [`bilinear_taps`](timefly_core::cube::bilinear_taps) on that cube. Every texel is therefore a pure function of its era-frame
//! direction, the snapshot field, the seed and the field's resolution: overlapping regions agree
//! exactly, and a grid texel equals [`RegionGenerator::sample_point`] at its direction. A region
//! only decides which nodes it precomputes; any other node is computed on demand.
//!
//! **Source levels (ruling R7).** The apron's lattice reads present-day data only from the
//! global overview (never tiles), so apron texels stay a function of direction whatever tiles
//! are loaded. A separate inner lattice reads tiles. When both fields share one lattice (the
//! source is coarser than the apron's texels, as in deep time) it is the overview-level one.
//!
//! **Incremental construction (ruling R8).** [`RegionPrep`] does the precompute in bounded
//! steps: planning which nodes the region touches, sampling them, the apron's coarse land mask,
//! and finally the coast-distance transform in a step of its own. [`RegionGenerator::new`] is
//! all of it at once.
//!
//! Why a lattice at all: the deep source is about 110 km, and resolving plates (every candidate
//! plate's rotation, footprint and endpoint samples) at every 293 m texel would be wasted work.
//! The detail and the lattice key are per texel; only the plate comes from the nearest node.
//!
//! **Water (rivers and lakes, Task 6).** Given the era's continental pass
//! ([`EraHydrology`]), each field's rivers are refined ([`rivers`]) in [`RegionPrep`]'s rivers
//! phases, and every texel's height is carved and its water chosen by [`water`]'s rule: the
//! stored height, a water level and a river texel, plus boulders in the inner field's rapids.
//! Water point samples agree exactly for a shared direction and pass. The boulder
//! list excludes the blend band and can be truncated by the per-region cap.
//! Without a pass the heights and surface codes are M3's, bit for bit.
//!
//! **Ecology (M4 Task 3).** Each texel also gets four ecology bytes ([`ecology`]): its
//! continent at texel time, from its lattice key, and its riparian weight, roughness and water
//! fade from a post-pass over the assembled field ([`ecology::EcologyPass`]), which
//! [`RegionGenerator::assemble`] runs whole and the web's time-boxed run steps in row strips
//! after [`RegionGenerator::join_rows`].
//!
//! **Climate biome (M4 Task 4).** Given the era's climate grids ([`RegionClimate`]), a texel's
//! biome is [`era_biome`] of today's Köppen (or zonal) biome and its 1° climate today and in
//! the era, for `0 < age <=` [`CLIMATE_MAX_KA`] only. Surface byte 0 is then the one biome the
//! paint, the ecology pass and the plants all read. The snowline, ice and cap rules follow
//! unchanged, and the shoreline and ice still come from the coarse field (ICE-6G).

use std::ops::{Not, Range};
use timefly_core::work::{Checkpoint, Doing, Step};

use tracing::instrument;

use timefly_core::geo::{RenderDir, geo_to_latlon, render_to_geo};
use timefly_core::hydrology::climate::RegionClimate;
use timefly_core::hydrology::lakemap::reservoir_shores;
use timefly_core::hydrology::params::{
    APRON_RIVER_MIN_DISCHARGE_M3S, CLIMATE_MAX_KA, MAX_BOULDERS, RIVER_MIN_DISCHARGE_M3S,
    SUBPOINT_M,
};
use timefly_core::hydrology::{EraHydrology, LakeTap};
use timefly_core::region::biome::{
    BiomeClass, VegetationEra, effective_biome, snowline_raise_m, snowline_with_raise_m,
    surface_biome, vegetation_era,
};
use timefly_core::region::coarse::{CoarseField, KeyKind, LatticeKey};
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis, RegionFrame};
use timefly_core::region::glaciers::{self, GlacierIce};
use timefly_core::region::ice_shelves;
use timefly_core::region::tiles::SourceLevel;
use timefly_core::region::{APRON_RES, APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::vegetation::continent::{Continent, continent_of_key};
use timefly_core::vegetation::{forests, iceland, mangroves};

mod city_ground;
mod detail;
pub mod ecology;
mod falls;
pub mod fine;
mod harbour_ground;
mod join;
pub mod lakefit;
pub mod landuse;
mod lattice;
pub mod rivers;
mod survey;
mod surveyed_valleys;
pub mod water;
mod waterways;

pub use detail::coastline_clamp;
pub use rivers::river_tile_margin_m;
pub use timefly_core::region::grid::{
    Boulder, Field, FieldKind, FieldRows, FoamSite, MAX_SNOWLINE_RAISE_M, RIVER_NONE, RegionGrid,
    RegionSpec, SURFACE_RAISE_STEPS, SURFACE_SHORE, decode_snowline_raise, encode_snowline_raise,
    foam_sites,
};
use timefly_core::region::grid::{encode_continent_mangrove, encode_continent_shore, local_of};
use timefly_core::region::shore::{self, ShoreLevels};

/// What the globe's continuous detail (`globe.wesl`, `detail_m`) mirrors of the region's
/// detail noise, so the relief seen from the globe is the relief a dive arrives in.
pub mod detail_mirror {
    pub use super::detail::{
        MOUNTAIN_FULL_M, MOUNTAIN_RELIEF, MOUNTAIN_START_M, PLAINS_FLOOR, PLAINS_FULL_M,
        PLAINS_RELIEF, RIDGE_SALT, RIDGED_MEAN, SLOPE_FULL, SLOPE_START, tracked_seed,
    };
    /// The warp a region gives its class reads, which the globe's handoff paint gives its
    /// lookup (`globe.wesl`, `paint_warp`).
    pub use super::{CLASS_WARP, CLASS_WARP_SEED};
}
use detail::{Detail, octaves_for, smoothstep};
use fine::{FineGround, FineKey, FineNode};
use lattice::{Coarse, Lattice};
use rivers::{RegionRivers, RiverBuilder, RiverHit};
use water::Water;

/// Heights within this many metres of sea level count as shoreline, where the sea may stand
/// (the texel's coarse cell has a corner below sea level, joined to the ocean).
pub const SHORE_BAND_M: f64 = 15.0;
/// How far (m) past the inner square's corners a fine relief box still joins the inner
/// lattice's reads: its planned footprint reaches a few nodes past the square.
const FINE_RELIEF_MARGIN_M: f64 = 50_000.0;
/// Coast distance where the apron holds no coast at all.
pub const COAST_UNKNOWN_KM: f32 = 1.0e6;
/// Snow fades in over this many metres either side of the snowline.
const SNOW_RAMP_M: f64 = 150.0;
/// The rise (m per m) of the ground from a surveyed coastline the survey cuts into the DEM's
/// land, on both sides of it ([`Sampler::survey_ramp_m`]).
const SURVEY_RAMP: f64 = 0.05;
/// How far (m) from such a line the land's ramp reaches.
const SURVEY_RAMP_M: f64 = 600.0;
/// Keep the synthetic bed below the four-metre surf band beyond the beach.
const SURVEY_RAMP_DEPTH_M: f64 = 5.0;
/// Surveyed water over ground from [`SURVEYED_CHANNEL_GROUND_M`] up to this height (m) lowers it
/// part of the way, all of it at the bottom of the band and none at the top. Inside a harbour box
/// the band starts at the box's higher limit
/// ([`channel_ground_m`](timefly_core::hydrology::coastmask::channel_ground_m)) and is as wide.
///
/// [`SURVEYED_CHANNEL_GROUND_M`]: timefly_core::hydrology::coastmask::SURVEYED_CHANNEL_GROUND_M
const SURVEY_HILL_M: f64 = 70.0;

/// Minimum carved depth (m) for a dry texel wetted by `harbour_bridge` so bilinear interpolation
/// against adjacent bank texels keeps narrow sub-texel channels continuously below sea level.
const BRIDGED_CHANNEL_DEPTH_M: f64 = 3.5;

/// Continue the beach slope underwater. Returning to a shallow shelf offshore
/// made the foam shader draw a second shoreline across open water. A named tidal river goes on
/// down to its channel.
fn survey_bed_m(dir: RenderDir, year: timefly_core::deep_time::CalendarYear) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let deepest = timefly_core::region::tidal_rivers::channel_depth_m(lat, lon)
        .map_or(SURVEY_RAMP_DEPTH_M, |channel| {
            channel.max(SURVEY_RAMP_DEPTH_M)
        });
    let reach = deepest / SURVEY_RAMP;
    let away = timefly_core::hydrology::coastmask::surveyed_coast(dir, reach, year)
        .map_or(reach, |coast| -coast.margin_m);
    (-SURVEY_RAMP * away).clamp(-deepest, -0.25)
}
/// Dry interior height of surveyed land the DEM reads as sea floor.
const SURVEYED_LAND_FLOOR_M: f64 = 1.0;
/// A river this little above the sea (m) where the survey holds water over land the DEM reads
/// as land has reached its estuary: the sea's water, not a river's (`texel`).
const ESTUARY_RIVER_RISE_M: f32 = 2.0;
/// How near its estuary's surveyed water (m) such a river is the estuary's.
const ESTUARY_REACH_M: f64 = 600.0;
/// Grade of a beach where the shoreline survey raises land out of a deep DEM cell: matches
/// [`SURVEY_RAMP`] and `water::RESERVOIR_SHORE_SLOPE`.
const RAISED_BEACH_SLOPE: f64 = SURVEY_RAMP;
/// Minimum rise (m) of raised surveyed land at the shoreline, and matching step below sea level
/// on the wet side: matches `water::RESERVOIR_SHORE_RISE_M`.
const RAISED_SHORE_RISE_M: f64 = 1.0;
/// Cap (m) on the sloped rise of raised surveyed land above [`RAISED_SHORE_RISE_M`]: matches
/// `water::RESERVOIR_SHORE_MAX_M`.
const RAISED_LAND_MAX_M: f64 = 12.0;

/// Whether a texel's river has reached its estuary: within ESTUARY_RIVER_RISE_M of the sea,
/// beside its estuary's surveyed water, in its channel or under its level. Its channel and the
/// ground under its level there are the sea's water. The survey's estuary and the pass's course
/// rarely line up, and the river ran a metre over the estuary's pieces as a slow, silty strip
/// with dry holes beside it (the Sanaga's mouth, Tony's bug shot 2026-12-16).
fn at_estuary(
    hydro: &EraHydrology,
    carved: &Carved,
    year: timefly_core::deep_time::CalendarYear,
) -> bool {
    hydro.data_lakes
        && !carved.sea
        && carved.lake.is_none()
        && carved.hit.is_some_and(|r| {
            r.fade > 0.0
                && r.level_m <= ESTUARY_RIVER_RISE_M
                && (r.ribbon_m > 0.0 || carved.h < f64::from(r.level_m))
        })
        && timefly_core::hydrology::coastmask::surveyed_coast(carved.dir, ESTUARY_REACH_M, year)
            .is_some()
        && water::surveyed_inlet(hydro, carved.dir, true)
}

/// Depths (m) below the sea between which inland ground passes from polder, raised as land the
/// DEM reads as sea floor, to a hollow that keeps the DEM's ground.
const INLAND_HOLLOW_M: [f64; 2] = [10.0, 30.0];

/// The least height of surveyed land away from the sea: `floor`, but in a hollow of the DEM's
/// (`h0`) deeper than any polder the `ground` there, which may be a lake's bank cut lower than
/// the DEM's. Raised to the sea's level, the Jordan's valley was a plain 370 m too high with the
/// river in a trench, which flooded wall to wall (the baptism site at 640 CE, 2026-12-23).
fn inland_floor_m(floor: f64, h0: f64, ground: f64) -> f64 {
    let [shallow, deep] = INLAND_HOLLOW_M;
    let hollow = ((-shallow - h0) / (deep - shallow)).clamp(0.0, 1.0);
    floor + (ground.min(floor) - floor) * hollow
}

/// Continue one signed slope across the coastline, rejoining the DEM or dry shelf farther out.
fn raised_beach_height(margin: f64, interior: f64) -> f64 {
    let rise = margin.abs() * RAISED_BEACH_SLOPE;
    let slope = if margin >= 0.0 {
        RAISED_SHORE_RISE_M + rise.min(RAISED_LAND_MAX_M)
    } else {
        -(RAISED_SHORE_RISE_M + rise)
    };
    let weight = smoothstep(SURVEY_RAMP_M, 2.0 * SURVEY_RAMP_M, margin.abs());
    slope + (interior - slope) * weight
}

/// The ice cover above which an ice sheet's edge holds the sea back.
pub(crate) const ICE_HOLDS_LAND: f64 = 0.5;

/// How deep the DEM's ground may lie under the sea and still be an ice sheet's edge where the
/// ice covers it. Deeper is open water beyond the ice front.
pub(crate) const ICE_EDGE_DEPTH_M: f64 = 10.0;

/// How much of the detail noise a glacier's ice fills in: a tongue lies smooth between its walls.
const GLACIER_SMOOTHS: f64 = 0.85;

/// Whether an ice sheet keeps the sea off a texel the DEM or the survey would flood. The
/// one-arcminute DEM reads an ice-covered coast a few metres either side of the sea, and the
/// survey's coast does not follow the ice: in East Antarctica 3,000 years ago (67.3S 58.6E, the
/// owner's shot at 3,115 years ago, 2026-12-08) the globe drew the coast as ice while the region
/// flooded it as a wedge of shallow sand-coloured sea with teal pools. Ground near the sea under
/// the ice is the ice; the sea starts where the DEM's sea floor falls away.
fn ice_holds_land(h0: f64, ice: f64) -> bool {
    ice >= ICE_HOLDS_LAND && h0 > -ICE_EDGE_DEPTH_M
}

/// The most (m) [`Sampler::shelf_dir`] moves the point a bare shelf's coarse field is read at,
/// where its noise peaks (it reaches about 0.85 of this).
const SHELF_WARP_M: f64 = 6_000.0;
/// The coarsest of the move's noise octaves (m): bays and headlands a few kilometres across.
const SHELF_WARP_CELL_M: f64 = 16_000.0;
/// Its octaves, each half the last, down to coves 500 m across.
const SHELF_WARP_OCTAVES: u32 = 6;
const SHELF_WARP_SALT: u32 = 0x5E1F_C0A5;
/// The move fades in as the sea falls from the first to the second of these (m) below today's.
const SHELF_SEA_FALL_M: [f64; 2] = [10.0, 30.0];
/// ... and out as the coarse ground stands from the first to the second of these (m) above or
/// below the era's sea.
const SHELF_COAST_BAND_M: [f64; 2] = [20.0, 60.0];
/// ... and in as today's sea floor there lies from the first to the second of these (m) deep,
/// so today's land and its coast stay where they are.
const SHELF_TODAY_DEPTH_M: [f64; 2] = [5.0, 15.0];

/// Everything a field stores at one texel, as [`RegionGenerator::sample_texel_in`] gives it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Texel {
    /// The stored (carved) height.
    pub h: f32,
    pub surface: [u8; 4],
    pub volcanic: timefly_core::region::volcano::VolcanicSurface,
    pub water_level_m: f32,
    pub river: [u16; 4],
    /// The continent of its crust (ecology byte 1's low bits). The other ecology bytes come
    /// from the post-pass, so they are no function of the point alone.
    pub continent: Continent,
    /// Its mangrove level (ecology byte 1's high nibble, [`mangroves::texel_level`]).
    pub mangrove: u8,
    /// What the sea's shore is made of there ([`shore::texel_levels`]): on the coast, off the
    /// mangroves (ecology byte 1's high nibble instead of theirs).
    pub shore: Option<ShoreLevels>,
    /// Its forest bytes ([`forests::texel`]; [`forests::FOREST_NONE`] off the present-day map).
    pub forest: [u8; 4],
}

/// Per-field constants.
#[derive(Copy, Clone, Debug)]
struct Layer {
    res: u32,
    size_m: f64,
    /// Index into the lattices.
    lattice: usize,
    octaves: u32,
    /// The texel spacing, `size / (res − 1)`.
    texel_m: f64,
    /// The rivers' sub-point spacing: `max(SUBPOINT_M, texel / 2)`, so texel queries stay within
    /// twice it.
    subpoint_m: f64,
    /// The smallest discharge the field's rivers refine.
    min_q: f32,
}

/// Where a [`RegionPrep`] is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Phase {
    /// Planning which nodes lattice `i` touches.
    Plan(usize),
    /// Sampling lattice `i`'s nodes.
    Fill(usize),
    /// Checking the lakes near the inner square against the fine ground, a lake per unit
    /// ([`lakefit`]).
    Lakes,
    /// Refining field `k`'s rivers (0 inner, 1 apron), in sub-point units.
    Rivers(usize),
    /// The inner field's boulders, one unit each.
    Boulders,
    /// The apron's coarse land mask, texel by texel.
    Mask,
    /// The coast-distance transform, in a step of its own.
    Chamfer,
    Done,
}

/// What a region's prep is doing ([`RegionPrep::stage`]): the shell times each
/// [`RegionPrep::step`] by the stage it ran in, since a step never crosses from one stage into
/// the next.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PrepStage {
    /// Planning which lattice nodes the fields touch.
    Plan,
    /// Sampling those nodes.
    Fill,
    /// Checking the lakes near the inner square against the fine ground.
    Lakes,
    /// Refining the inner field's rivers.
    InnerRivers,
    /// Refining the apron's rivers.
    ApronRivers,
    /// The inner field's boulders.
    Boulders,
    /// The apron's coarse land mask.
    Mask,
    /// The coast-distance transform.
    Chamfer,
    Done,
}

impl PrepStage {
    /// Every stage that does work, in order.
    pub const ALL: [PrepStage; 8] = [
        PrepStage::Plan,
        PrepStage::Fill,
        PrepStage::Lakes,
        PrepStage::InnerRivers,
        PrepStage::ApronRivers,
        PrepStage::Boulders,
        PrepStage::Mask,
        PrepStage::Chamfer,
    ];

    /// The stage's place in [`ALL`](Self::ALL) (`None` for [`Done`](Self::Done)).
    pub fn index(self) -> Option<usize> {
        Self::ALL.iter().position(|&s| s == self)
    }

    /// A short name for logs and summaries.
    pub fn name(self) -> &'static str {
        match self {
            PrepStage::Plan => "plan",
            PrepStage::Fill => "fill",
            PrepStage::Lakes => "lakes",
            PrepStage::InnerRivers => "inner rivers",
            PrepStage::ApronRivers => "apron rivers",
            PrepStage::Boulders => "boulders",
            PrepStage::Mask => "mask",
            PrepStage::Chamfer => "chamfer",
            PrepStage::Done => "done",
        }
    }
}

/// How much of the rivers' step ([`RegionPrep::doing`]) the inner field's headwaters are (%).
const TRACED_PERCENT: u64 = 85;

/// A region generator under construction (ruling R8). [`new`](Self::new) samples nothing;
/// [`step`](Self::step) does about `max_nodes` units of work (one unit is a planning point, a
/// lattice node, a river sub-point, a boulder or an apron mask texel; a river node's relaxation
/// counts four and may finish a step a few units over), except the final coast-distance step,
/// which runs alone; [`finish`](Self::finish) completes whatever is left. The result is
/// identical for any step sizes.
pub struct RegionPrep<'a, F: CoarseField> {
    spec: RegionSpec,
    field: &'a F,
    hydro: Option<&'a EraHydrology>,
    climate: Option<&'a RegionClimate>,
    basis: FrameBasis,
    spacing_m: f64,
    lattices: Vec<Lattice>,
    layers: [Layer; 2],
    detail: Detail,
    phase: Phase,
    /// The lakes still to check (`None` before they are listed), and each checked lake's fit,
    /// by lake.
    lake_domains: Option<Vec<lakefit::LakeDomain>>,
    /// The flood under way in the last of them.
    lake_flood: Option<lakefit::LakeFlood>,
    lake_fits: Vec<(u16, lakefit::LakeFit)>,
    /// Each field's rivers while they are refined, then once they are done.
    builders: [Option<RiverBuilder<'a>>; 2],
    rivers: [Option<RegionRivers>; 2],
    /// The inner field's boulder sites still to read (`None` before they are listed), and the
    /// boulders read so far.
    boulder_sites: Option<Vec<water::BoulderCluster>>,
    boulders: Vec<Boulder>,
    boulders_dropped: u32,
    /// The drawn-water lattices' texels read for the current sub-segment's clusters.
    drawn_cache: water::DrawnCache,
    /// The chamfer's input: 0 at sea, infinity on land, filled texel by texel.
    coast: Vec<f32>,
    units_done: u64,
}

/// One run of a region's lattice fill ([`RegionPrep::fill_runs`]): nodes of one lattice's face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FillRun {
    lattice: usize,
    face: usize,
    nodes: Range<usize>,
}

/// A [`FillRun`]'s nodes, sampled ([`FillSampler::sample`]), for [`RegionPrep::add_fill`].
pub struct FilledRun {
    run: FillRun,
    nodes: Vec<lattice::Node>,
}

/// Samples [`FillRun`]s from a region's planned lattices; it reads only the field, so runs can be
/// sampled side by side ([`RegionPrep::fill_sampler`]).
pub struct FillSampler<'p, F: CoarseField> {
    field: &'p F,
    lattices: &'p [Lattice],
}

impl<F: CoarseField> FillSampler<'_, F> {
    /// The run's nodes, exactly as the prep's own fill samples them.
    pub fn sample(&self, run: &FillRun) -> FilledRun {
        FilledRun {
            run: run.clone(),
            nodes: self.lattices[run.lattice].sample_run(self.field, run.face, run.nodes.clone()),
        }
    }
}

/// A region's lattices once planned and filled ([`RegionPrep::into_filled`]): the prep's
/// field-only work, which a later prep of the same spec and field takes up
/// ([`RegionPrep::with_filled`]) instead of sampling again. The region job does it while the
/// era's continental pass runs, since neither needs the other.
#[derive(Clone)]
pub struct FilledLattices {
    spec: RegionSpec,
    lattices: Vec<Lattice>,
}

impl FilledLattices {
    /// Returns a clone tagged with `spec` so a cached fill can be reused for the same region at a
    /// different snapshot year when the underlying coarse frames and tiles are identical.
    pub fn retargeted(&self, spec: RegionSpec) -> FilledLattices {
        FilledLattices {
            spec,
            lattices: self.lattices.clone(),
        }
    }
}

impl<'a, F: CoarseField> RegionPrep<'a, F> {
    /// Sizes the lattices. Cheap: no field samples. `hydro` is the era's continental pass; with
    /// `None` the region has no rivers, lakes or boulders, and its heights are M3's. `climate` is
    /// today's and the era's climate grids (M4 Task 4), read only for `0 < age <=`
    /// [`CLIMATE_MAX_KA`]: with it the biome follows [`era_biome`]; without it (or at the
    /// present) the surface codes are bit for bit as before.
    pub fn new(
        spec: RegionSpec,
        field: &'a F,
        hydro: Option<&'a EraHydrology>,
        climate: Option<&'a RegionClimate>,
    ) -> RegionPrep<'a, F> {
        let spec = RegionSpec {
            inner_res: spec.inner_res.max(2),
            apron_res: spec.apron_res.max(2),
            ..spec
        };
        let basis = spec.frame().basis();
        let spacing_m = field.source_spacing_m().max(1.0);
        let layer_params = |res: u32, size_m: f64| {
            let texel_m = size_m / f64::from(res - 1);
            let lattice_m = (spacing_m / 4.0).max(texel_m);
            let n = (2.0 * EARTH_RADIUS_M / lattice_m)
                .ceil()
                .clamp(1.0, f64::from(1u32 << 24)) as u32;
            // Corners reach half a spacing past the edge; taps one node beyond that.
            let half_m = size_m / 2.0 + spacing_m / 2.0 + 2.0 * lattice_m;
            (n, octaves_for(spacing_m, texel_m), half_m)
        };
        let (apron_n, apron_octaves, apron_half) = layer_params(spec.apron_res, APRON_SIZE_M);
        let (inner_n, inner_octaves, inner_half) = layer_params(spec.inner_res, REGION_SIZE_M);
        let mut lattices = vec![Lattice::new(apron_n, SourceLevel::Overview, apron_half)];
        let inner_lattice = if inner_n == apron_n {
            0
        } else {
            // Fine relief boxes only where the ground is today's terrain (module docs there),
            // and only those the inner lattice can reach: its square's corners and a margin.
            let relief =
                if spec.snapshot.0 <= timefly_core::region::fine_relief::FINE_RELIEF_MAX_YEARS {
                    timefly_core::region::fine_relief::shipped().near(
                        spec.center,
                        inner_half * std::f64::consts::SQRT_2 + FINE_RELIEF_MARGIN_M,
                    )
                } else {
                    Vec::new()
                };
            lattices.push(
                Lattice::new(inner_n, SourceLevel::Tiles, inner_half).with_fine_relief(relief),
            );
            1
        };
        let layer = |res: u32, size_m: f64, lattice: usize, octaves: u32, min_q: f64| {
            let texel_m = size_m / f64::from(res - 1);
            Layer {
                res,
                size_m,
                lattice,
                octaves,
                texel_m,
                subpoint_m: SUBPOINT_M.max(texel_m / 2.0),
                min_q: min_q as f32,
            }
        };
        let layers = [
            layer(
                spec.inner_res,
                REGION_SIZE_M,
                inner_lattice,
                inner_octaves,
                RIVER_MIN_DISCHARGE_M3S,
            ),
            layer(
                spec.apron_res,
                APRON_SIZE_M,
                0,
                apron_octaves,
                APRON_RIVER_MIN_DISCHARGE_M3S,
            ),
        ];
        // The present snapshot paints exactly as before, and beyond the baked climate the deep
        // rule is unchanged (design §5.6).
        let ka = spec.snapshot.0 / 1000.0;
        let climate = climate.filter(|_| ka > 0.0 && ka <= CLIMATE_MAX_KA);
        RegionPrep {
            spec,
            field,
            hydro,
            climate,
            basis,
            spacing_m,
            lattices,
            layers,
            detail: Detail::new(spacing_m, spec.seed, spec.snapshot),
            phase: Phase::Plan(0),
            lake_domains: None,
            lake_flood: None,
            lake_fits: Vec::new(),
            builders: [None, None],
            rivers: [None, None],
            boulder_sites: None,
            boulders: Vec::new(),
            boulders_dropped: 0,
            drawn_cache: water::DrawnCache::default(),
            coast: Vec::with_capacity((spec.apron_res * spec.apron_res) as usize),
            units_done: 0,
        }
    }

    fn sampler(&self) -> Sampler<'_, F> {
        Sampler {
            snapshot: self.spec.snapshot,
            sea_level_anomaly_m: self.spec.sea_level_anomaly_m,
            field: self.field,
            spacing_m: self.spacing_m,
            basis: self.basis,
            lattices: &self.lattices,
            layers: &self.layers,
            detail: &self.detail,
            hydro: self.hydro,
            rivers: &self.rivers,
            lake_fits: &self.lake_fits,
        }
    }

    /// The fill's remaining nodes in runs of at most `chunk` nodes, in the order its own steps
    /// would sample them; empty outside [`PrepStage::Fill`]. Sample them in any order (and side
    /// by side) with [`fill_sampler`](Self::fill_sampler), then hand them back in this order to
    /// [`add_fill`](Self::add_fill): the lattices come out exactly as [`step`](Self::step) fills
    /// them.
    pub fn fill_runs(&self, chunk: usize) -> Vec<FillRun> {
        let Phase::Fill(first) = self.phase else {
            return Vec::new();
        };
        (first..self.lattices.len())
            .flat_map(|lattice| {
                self.lattices[lattice]
                    .fill_runs(chunk)
                    .into_iter()
                    .map(move |(face, nodes)| FillRun {
                        lattice,
                        face,
                        nodes,
                    })
            })
            .collect()
    }

    /// Samples [`fill_runs`](Self::fill_runs)' runs.
    pub fn fill_sampler(&self) -> FillSampler<'_, F> {
        FillSampler {
            field: self.field,
            lattices: &self.lattices,
        }
    }

    /// Stores a sampled run; runs go back in [`fill_runs`](Self::fill_runs)' order. Once the
    /// last is in, the prep moves on to [`PrepStage::Lakes`].
    pub fn add_fill(&mut self, filled: FilledRun) {
        let FilledRun { run, nodes } = filled;
        self.lattices[run.lattice].add_run(run.face, run.nodes.start, nodes);
        while let Phase::Fill(i) = self.phase {
            if !self.lattices[i].filled() {
                break;
            }
            self.phase = if i + 1 < self.lattices.len() {
                Phase::Fill(i + 1)
            } else {
                Phase::Lakes
            };
        }
    }

    /// The planned and filled lattices, for a later prep of the same spec and field; `None`
    /// before the fill is done.
    pub fn into_filled(self) -> Option<FilledLattices> {
        matches!(self.phase, Phase::Plan(_) | Phase::Fill(_))
            .not()
            .then_some(FilledLattices {
                spec: self.spec,
                lattices: self.lattices,
            })
    }

    /// Takes up `filled` (from a prep of the same spec, over the same field) in place of its own
    /// plan and fill, so its first step checks the lakes. A prep that has started, or `filled`
    /// from another spec, keeps its own.
    #[must_use]
    pub fn with_filled(mut self, filled: FilledLattices) -> Self {
        let same = filled.spec == self.spec
            && filled.lattices.len() == self.lattices.len()
            && filled
                .lattices
                .iter()
                .zip(&self.lattices)
                .all(|(a, b)| a.same_layout(b));
        if same && self.phase == Phase::Plan(0) && self.units_done == 0 {
            self.lattices = filled.lattices;
            self.phase = Phase::Lakes;
        }
        self
    }

    /// The stage the next [`step`](Self::step) works in.
    pub fn stage(&self) -> PrepStage {
        match self.phase {
            Phase::Plan(_) => PrepStage::Plan,
            Phase::Fill(_) => PrepStage::Fill,
            Phase::Lakes => PrepStage::Lakes,
            Phase::Rivers(0) => PrepStage::InnerRivers,
            Phase::Rivers(_) => PrepStage::ApronRivers,
            Phase::Boulders => PrepStage::Boulders,
            Phase::Mask => PrepStage::Mask,
            Phase::Chamfer => PrepStage::Chamfer,
            Phase::Done => PrepStage::Done,
        }
    }

    /// What the prep is at, for the player waiting on it. With a pass its rivers take longest,
    /// nearly all of it for the inner field's headwaters, so those are counted; the stages after
    /// them share the last of the count.
    pub fn doing(&self) -> Doing {
        let rivers = |percent| match self.hydro {
            Some(_) => Doing::counted(Step::Valleys, percent, 100),
            None => Step::Valleys.into(),
        };
        match self.stage() {
            PrepStage::Plan | PrepStage::Fill | PrepStage::Lakes => Step::Hills.into(),
            PrepStage::InnerRivers => {
                match self.builders[0].as_ref().and_then(RiverBuilder::traced) {
                    Some((traced, of)) => rivers(TRACED_PERCENT * traced / of.max(1)),
                    None => Step::Valleys.into(),
                }
            }
            PrepStage::ApronRivers => rivers(TRACED_PERCENT),
            PrepStage::Boulders => rivers(TRACED_PERCENT + 5),
            PrepStage::Mask | PrepStage::Chamfer | PrepStage::Done => rivers(TRACED_PERCENT + 12),
        }
    }

    /// Does up to `max_nodes` units of work; returns true when construction is complete. A
    /// step works in one [`stage`](Self::stage) only: it returns once that stage is done, with
    /// budget to spare (and may then have done no units, finishing a stage with nothing to
    /// do). The coast-distance transform runs in a step of its own, whatever `max_nodes`.
    pub fn step(&mut self, max_nodes: u32) -> bool {
        let start = max_nodes.max(1);
        let mut budget = start;
        let done = self.run(&mut budget);
        self.units_done += u64::from(start - budget);
        done
    }

    fn run(&mut self, budget: &mut u32) -> bool {
        let mut used_any = false;
        let stage = self.stage();
        while *budget > 0 {
            if self.stage() != stage {
                return self.phase == Phase::Done;
            }
            match self.phase {
                Phase::Plan(i) => self.plan_step(i, budget, &mut used_any),
                Phase::Fill(i) => self.fill_step(i, budget, &mut used_any),
                Phase::Lakes => {
                    if self.lakes_step(budget, &mut used_any) {
                        self.phase = Phase::Rivers(0);
                    }
                }
                Phase::Rivers(k) => {
                    if self.rivers_step(k, budget, &mut used_any) {
                        self.phase = if k == 0 {
                            Phase::Rivers(1)
                        } else {
                            Phase::Boulders
                        };
                    }
                }
                Phase::Boulders => {
                    if self.boulders_step(budget, &mut used_any) {
                        self.phase = if self.hydro.is_some_and(EraHydrology::has_coast_distances) {
                            Phase::Done
                        } else {
                            Phase::Mask
                        };
                    }
                }
                Phase::Mask => self.mask_step(budget, &mut used_any),
                Phase::Chamfer => {
                    if used_any {
                        return false;
                    }
                    let mask = std::mem::take(&mut self.coast);
                    self.coast = chamfer_km(mask, self.spec.apron_res);
                    self.phase = Phase::Done;
                    return true;
                }
                Phase::Done => return true,
            }
        }
        self.phase == Phase::Done
    }

    /// Plan lattice `i`'s nodes within `budget`, moving on to the next lattice (then to filling)
    /// once it is planned.
    fn plan_step(&mut self, i: usize, budget: &mut u32, used_any: &mut bool) {
        let used = self.lattices[i].plan(&self.basis, *budget);
        *budget -= used;
        *used_any |= used > 0;
        if self.lattices[i].planned() {
            self.phase = if i + 1 < self.lattices.len() {
                Phase::Plan(i + 1)
            } else {
                Phase::Fill(0)
            };
        }
    }

    /// Fill lattice `i`'s heights within `budget`, moving on to the next lattice (then to the
    /// lakes) once it is filled.
    fn fill_step(&mut self, i: usize, budget: &mut u32, used_any: &mut bool) {
        let used = self.lattices[i].fill(self.field, *budget);
        *budget -= used;
        *used_any |= used > 0;
        if self.lattices[i].filled() {
            self.phase = if i + 1 < self.lattices.len() {
                Phase::Fill(i + 1)
            } else {
                Phase::Lakes
            };
        }
    }

    /// Mark the apron's texels land (infinite distance) or sea (0) within `budget`, moving on
    /// to the chamfer once every texel is marked.
    fn mask_step(&mut self, budget: &mut u32, used_any: &mut bool) {
        let res = self.spec.apron_res;
        let total = (res * res) as usize;
        while *budget > 0 && self.coast.len() < total {
            let k = self.coast.len() as u32;
            let (x, z) = local_of(res, APRON_SIZE_M, k / res, k % res);
            let dir = self.basis.local_to_dir(x, z);
            let land = self.lattices[0].elevation(self.field, dir) > 0.0;
            self.coast.push(if land { f32::INFINITY } else { 0.0 });
            *budget -= 1;
            *used_any = true;
        }
        if self.coast.len() == total {
            self.phase = Phase::Chamfer;
        }
    }

    /// The lakes near the inner square checked against the fine ground, one node of a lake's
    /// flood per unit of `budget`, through the era's cache; true once they are done
    /// (at once without a pass). A lake too large to check stays as planned.
    fn lakes_step(&mut self, budget: &mut u32, used_any: &mut bool) -> bool {
        let Some(hydro) = self.hydro else {
            return true;
        };
        let domains = self.lake_domains.get_or_insert_with(|| {
            let mut d = lakefit::lakes_near(hydro, &self.basis);
            d.reverse();
            d
        });
        while *budget > 0 {
            let Some(domain) = domains.last() else {
                break;
            };
            *used_any = true;
            let fit = if domain.checkable() {
                let sampler = Sampler {
                    snapshot: self.spec.snapshot,
                    sea_level_anomaly_m: self.spec.sea_level_anomaly_m,
                    field: self.field,
                    spacing_m: self.spacing_m,
                    basis: self.basis,
                    lattices: &self.lattices,
                    layers: &self.layers,
                    detail: &self.detail,
                    hydro: self.hydro,
                    rivers: &self.rivers,
                    lake_fits: &[],
                };
                let mut fine = fine_ground(
                    &self.spec,
                    self.spacing_m,
                    self.basis,
                    self.hydro,
                    self.field.share_fine_ground(),
                )
                .expect("a pass");
                let (key, cache) = (fine.key(), fine.cache());
                match cache.and_then(|c| c.lake(&key, domain.lake)) {
                    Some(fit) => fit,
                    None => {
                        let grid = fine.grid();
                        let flood = self.lake_flood.get_or_insert_with(|| {
                            lakefit::LakeFlood::new(domain.level_m, domain.seeds(hydro, &grid))
                        });
                        // Without the era's cache, a later slice would compute the ground again.
                        let mut nodes = if cache.is_some() { *budget } else { u32::MAX };
                        let given = nodes;
                        let fit = flood.step(
                            &grid,
                            |v| domain.contains(hydro, grid.dir(v)),
                            |v| Some(fine.height_anywhere(&sampler, v)),
                            &mut nodes,
                        );
                        *budget -= (given - nodes).min(*budget);
                        let Some(fit) = fit else {
                            break;
                        };
                        if let Some(c) = cache {
                            c.put_lake(key, domain.lake, fit);
                        }
                        fit
                    }
                }
            } else {
                lakefit::LakeFit::Unknown
            };
            self.lake_fits.push((domain.lake, fit));
            self.lake_flood = None;
            domains.pop();
            *budget = budget.saturating_sub(1);
        }
        let done = self.lake_domains.as_ref().is_some_and(Vec::is_empty);
        if done {
            self.lake_fits.sort_unstable_by_key(|f| f.0);
        }
        done
    }

    /// Field `k`'s rivers, within `budget`; true once they are done (at once without a pass).
    fn rivers_step(&mut self, k: usize, budget: &mut u32, used_any: &mut bool) -> bool {
        let Some(hydro) = self.hydro else {
            return true;
        };
        if self.rivers[k].is_some() {
            return true;
        }
        let layer = self.layers[k];
        let Some(builder) = self.builders[k].as_mut() else {
            // The gather reads no terrain: one unit.
            let floor_spacing_m = self.lattices[layer.lattice].spacing_m();
            let (frame, half) = (self.spec.frame(), layer.size_m / 2.0);
            // The inner rivers' beds fit the fine ground (water-fit Task 4); the apron's, seen
            // only from afar and reaching past the fine ground's reach, keep the coarse floor.
            let builder = if k == 0 {
                let bank_m =
                    timefly_core::hydrology::params::CHANNEL_MIN_TEXELS * layer.texel_m / 2.0;
                RiverBuilder::new_fine(hydro, &frame, half, layer.subpoint_m, layer.min_q, bank_m)
            } else {
                RiverBuilder::new(hydro, &frame, half, layer.subpoint_m, layer.min_q)
            };
            self.builders[k] = Some(
                builder
                    .with_floor_spacing_m(floor_spacing_m)
                    .with_lake_fits(&self.lake_fits),
            );
            *budget -= 1;
            *used_any = true;
            return false;
        };
        let lattice = &self.lattices[layer.lattice];
        let (field, detail) = (self.field, &self.detail);
        let floor_at = |d: RenderDir| lattice.elevation(field, d);
        let key_at =
            |d: RenderDir| detail.noise_input(&field.lattice_key(d, lattice.kind_at(field, d)));
        let before = builder.units_done();
        let fine = if k == 0 {
            fine_ground(
                &self.spec,
                self.spacing_m,
                self.basis,
                self.hydro,
                self.field.share_fine_ground(),
            )
        } else {
            None
        };
        let done = match fine {
            Some(mut fine) => {
                let sampler = Sampler {
                    snapshot: self.spec.snapshot,
                    sea_level_anomaly_m: self.spec.sea_level_anomaly_m,
                    field: self.field,
                    spacing_m: self.spacing_m,
                    basis: self.basis,
                    lattices: &self.lattices,
                    layers: &self.layers,
                    detail: &self.detail,
                    hydro: self.hydro,
                    rivers: &self.rivers,
                    lake_fits: &self.lake_fits,
                };
                let grid = fine.grid();
                let mut fine_at =
                    |d: RenderDir| fine.height_sparse(&sampler, grid.nearest(d)).map(f64::from);
                builder.step_fine(&floor_at, &key_at, &mut fine_at, *budget)
            }
            None => builder.step(&floor_at, &key_at, *budget),
        };
        let used = builder.units_done() - before;
        *budget -= u32::try_from(used).unwrap_or(u32::MAX).min(*budget);
        *used_any |= used > 0;
        if let Some(rim) = builder.opened() {
            self.lattices[layer.lattice].keep_around(&rim);
        }
        if done {
            self.lattices[layer.lattice].keep_none();
            let mut builder = self.builders[k].take().expect("a builder ran");
            if hydro.data_lakes {
                let (field, anomaly) = (self.field, self.spec.sea_level_anomaly_m);
                let year = self.spec.snapshot.year();
                builder.end_in_harbours(|d| {
                    (timefly_core::hydrology::coastmask::harbour_water(d, year)
                        || timefly_core::hydrology::coastmask::delta_water(d, year)
                        || timefly_core::hydrology::coastmask::city_water(d, year))
                        && field.coast_shift_m(d, anomaly).is_none_or(|shift| {
                            shift <= timefly_core::hydrology::coastmask::SURVEYED_WATER_DEPTH_M
                        })
                });
            }
            if k == 0 {
                builder.yield_to_channels();
            }
            self.rivers[k] = Some(builder.finish());
        }
        done
    }

    /// The inner field's boulders, a cluster at a time, one unit of `budget` per bed read (a
    /// cluster may overrun the budget by its last few); true once they are done. A cluster reads
    /// its centre's bed, spreads its members by the water there
    /// ([`BoulderCluster::spread_m`](water::BoulderCluster::spread_m)), reads theirs and is
    /// sized by the deepest ([`water::size_cluster`]); its boulders inside the square are kept.
    /// Once all are placed, the [`MAX_BOULDERS`] guard applies.
    fn boulders_step(&mut self, budget: &mut u32, used_any: &mut bool) -> bool {
        let Some(rivers) = &self.rivers[0] else {
            return true;
        };
        let half = self.layers[0].size_m / 2.0;
        if self.boulder_sites.is_none() {
            // Hashes only, no terrain: listed with the first cluster's units.
            let mut clusters = water::boulder_clusters(rivers, &self.basis, half);
            clusters.reverse();
            self.boulders =
                Vec::with_capacity(clusters.iter().map(|c| c.members.len()).sum::<usize>());
            self.boulder_sites = Some(clusters);
            self.boulders_dropped = 0;
        }
        while *budget > 0 {
            let Some(cluster) = self.boulder_sites.as_mut().and_then(Vec::pop) else {
                break;
            };
            for b in self.cluster_boulders(&cluster) {
                let inside = self
                    .basis
                    .dir_to_local(RenderDir(b.dir))
                    .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half);
                if inside {
                    self.boulders.push(b);
                }
            }
            let units = u32::try_from(cluster.members.len()).unwrap_or(u32::MAX);
            *budget -= units.min(*budget);
            *used_any = true;
        }
        let done = self.boulder_sites.as_ref().is_some_and(Vec::is_empty);
        if done {
            // The guard: the keep fraction keeps every bench region well under it.
            self.boulders_dropped = water::cap_boulders(&mut self.boulders, MAX_BOULDERS as usize);
        }
        done
    }

    /// A cluster's boulders that the drawn water holds (all its members, in or out of the
    /// square): its centre's bed read first, its members spread by the water there, then sized
    /// by the deepest; then fitted to the water every lattice of [`water::DRAWN_LATTICES`]
    /// draws, and given a collar where they draw its footprint wet
    /// ([`water::hold_in_drawn_water`], Task 11c fix rounds 2–4). The lattices' texels are kept
    /// for the next cluster of the same sub-segment.
    fn cluster_boulders(&mut self, cluster: &water::BoulderCluster) -> Vec<Boulder> {
        let mut cache = std::mem::take(&mut self.drawn_cache);
        cache.start((cluster.river, cluster.k));
        let bed = |dir: bevy_math::DVec3| {
            let (carved, water) = self.sampler().texel(FieldKind::Inner, RenderDir(dir));
            water::BoulderBed {
                base_m: carved.h as f32,
                level_m: water.level_m,
                river: water.river,
            }
        };
        let centre = bed(cluster.centre());
        let spread = cluster.spread_m(centre.depth_m());
        let dirs = cluster.member_dirs(spread);
        let beds: Vec<water::BoulderBed> = std::iter::once(centre)
            .chain(dirs[1..].iter().map(|&d| bed(d)))
            .collect();
        let sized = water::size_cluster(cluster, spread, &dirs, &beds);
        let texel_m = self.layers[0].size_m / f64::from(self.layers[0].res - 1);
        let held = {
            let mut lattices =
                water::DrawnLattices::new(cluster.origin(), texel_m, &bed, &mut cache);
            let with_beds = sized.into_iter().zip(beds.iter().copied()).collect();
            water::hold_in_drawn_water(&mut lattices, cluster, with_beds)
        };
        self.drawn_cache = cache;
        held
    }

    /// Work units done so far (planning points, lattice nodes, river sub-points, boulders and
    /// mask texels): a progress measure. The final coast-distance step adds none.
    pub fn units_done(&self) -> u64 {
        self.units_done
    }

    /// Completes any remaining work and returns the generator.
    #[instrument(level = "debug", skip_all, fields(inner_res = self.spec.inner_res, apron_res = self.spec.apron_res))]
    pub fn finish(mut self) -> RegionGenerator<'a, F> {
        while !self.step(u32::MAX) {}
        let spec = self.spec;
        RegionGenerator {
            spec,
            field: self.field,
            hydro: self.hydro,
            climate: self.climate,
            basis: self.basis,
            spacing_m: self.spacing_m,
            lattices: self.lattices,
            layers: self.layers,
            coast_km: self.coast,
            era: vegetation_era(spec.snapshot),
            detail: self.detail,
            rivers: self.rivers,
            lake_fits: self.lake_fits,
            boulders: self.boulders,
            boulders_dropped: self.boulders_dropped,
            next_row: [0, 0],
            done: [Vec::new(), Vec::new()],
        }
    }
}

/// Generates a region's fields from a coarse field. Built by [`RegionPrep`] (or `new`, which is
/// a whole [`RegionPrep`] at once): the coarse lattice nodes, their plates and the coast
/// distance are precomputed. [`rows`](Self::rows) then produces any block of rows of either
/// field, independently and in any order (Task 5 runs blocks in parallel on native and
/// time-boxed on the web); [`assemble`](Self::assemble) joins blocks into a [`RegionGrid`].
/// [`generate_rows`](Self::generate_rows) and [`finish`](Self::finish) are the sequential
/// convenience: inner rows first, then the apron.
pub struct RegionGenerator<'a, F: CoarseField> {
    spec: RegionSpec,
    field: &'a F,
    hydro: Option<&'a EraHydrology>,
    climate: Option<&'a RegionClimate>,
    basis: FrameBasis,
    spacing_m: f64,
    lattices: Vec<Lattice>,
    layers: [Layer; 2],
    /// Distance to the coast (km) over the apron's texels, from its coarse land mask.
    coast_km: Vec<f32>,
    era: VegetationEra,
    detail: Detail,
    rivers: [Option<RegionRivers>; 2],
    /// The checked lakes' fits, by lake ([`lakefit`]).
    lake_fits: Vec<(u16, lakefit::LakeFit)>,
    boulders: Vec<Boulder>,
    boulders_dropped: u32,
    next_row: [u32; 2],
    done: [Vec<FieldRows>; 2],
}

impl<'a, F: CoarseField> RegionGenerator<'a, F> {
    /// Builds the generator in one go: [`RegionPrep`] run to completion.
    pub fn new(
        spec: RegionSpec,
        field: &'a F,
        hydro: Option<&'a EraHydrology>,
    ) -> RegionGenerator<'a, F> {
        RegionPrep::new(spec, field, hydro, None).finish()
    }

    fn sampler(&self) -> Sampler<'_, F> {
        Sampler {
            snapshot: self.spec.snapshot,
            sea_level_anomaly_m: self.spec.sea_level_anomaly_m,
            field: self.field,
            spacing_m: self.spacing_m,
            basis: self.basis,
            lattices: &self.lattices,
            layers: &self.layers,
            detail: &self.detail,
            hydro: self.hydro,
            rivers: &self.rivers,
            lake_fits: &self.lake_fits,
        }
    }

    /// The fine ground ([`fine`]) at `nodes`, read through the era's cache: `None` past the
    /// region's reach, and everywhere without a pass. Any region of the same snapshot field,
    /// seed and inner resolution that reaches a node reads the same bits there.
    pub fn fine_heights(&self, nodes: &[FineNode]) -> Vec<Option<f32>> {
        let sampler = self.sampler();
        match self.fine_ground(true) {
            Some(mut fine) => nodes.iter().map(|&v| fine.height(&sampler, v)).collect(),
            None => vec![None; nodes.len()],
        }
    }

    /// The region's view of the fine ground, through the era's cache when `shared` (`None`
    /// without a pass).
    fn fine_ground(&self, shared: bool) -> Option<FineGround<'a>> {
        fine_ground(
            &self.spec,
            self.spacing_m,
            self.basis,
            self.hydro,
            shared && self.field.share_fine_ground(),
        )
    }

    /// A field's refined rivers (`None` without a pass).
    pub fn rivers(&self, kind: FieldKind) -> Option<&RegionRivers> {
        self.rivers[kind.index()].as_ref()
    }

    /// The lakes the region checked against the fine ground, by lake, with their fits
    /// ([`lakefit`]); every other lake is drawn as planned.
    pub fn lake_fits(&self) -> &[(u16, lakefit::LakeFit)] {
        &self.lake_fits
    }

    /// Boulders past [`MAX_BOULDERS`](timefly_core::hydrology::params::MAX_BOULDERS) that the region
    /// dropped: the shell warns when there are any.
    pub fn boulders_dropped(&self) -> u32 {
        self.boulders_dropped
    }

    pub fn spec(&self) -> &RegionSpec {
        &self.spec
    }

    /// The coarse field's source spacing (m), which sets the coastline corners and the octaves.
    pub fn source_spacing_m(&self) -> f64 {
        self.spacing_m
    }

    /// Rows in a field.
    pub fn rows_in(&self, kind: FieldKind) -> u32 {
        self.layers[kind.index()].res
    }

    /// The size in bytes of each allocation holding lattice nodes.
    pub fn node_allocation_bytes(&self) -> Vec<usize> {
        self.lattices
            .iter()
            .flat_map(|l| l.blocks.iter().flatten())
            .flat_map(|b| b.nodes.allocation_bytes())
            .collect()
    }

    /// The bytes the precomputation holds while the generator lives: the lattices' stored nodes,
    /// the coast-distance field, the refined rivers and the boulders, by capacity. For memory
    /// diagnostics.
    pub fn working_bytes(&self) -> usize {
        let nodes: usize = self.node_allocation_bytes().iter().sum();
        let rivers: usize = self.rivers.iter().flatten().map(RegionRivers::bytes).sum();
        nodes
            + self.coast_km.capacity() * std::mem::size_of::<f32>()
            + rivers
            + self.boulders.capacity() * std::mem::size_of::<Boulder>()
    }

    /// The inner field's height and surface at an era-frame direction. Grid texels equal this at
    /// their own directions, and any region with the same snapshot field, seed and inner
    /// resolution gives the same result at the same direction.
    pub fn sample_point(&self, era_dir: RenderDir) -> (f32, [u8; 4]) {
        self.sample_point_in(FieldKind::Inner, era_dir)
    }

    /// [`sample_point`](Self::sample_point) for either field.
    pub fn sample_point_in(&self, kind: FieldKind, era_dir: RenderDir) -> (f32, [u8; 4]) {
        let t = self.point(kind, era_dir);
        (t.h, t.surface)
    }

    /// Everything either field stores at an era-frame direction: grid texels equal this at their
    /// own directions, and any region with the same snapshot field, seed, resolutions and pass
    /// gives the same bits.
    pub fn sample_texel_in(&self, kind: FieldKind, era_dir: RenderDir) -> Texel {
        self.point(kind, era_dir)
    }

    fn ecology_byte(t: &Texel) -> [u8; 4] {
        [
            0,
            match t.shore {
                Some(levels) => encode_continent_shore(t.continent as u8, levels),
                None => encode_continent_mangrove(t.continent as u8, t.mangrove),
            },
            0,
            0,
        ]
    }

    fn field_ground_features(
        &self,
        kind: FieldKind,
    ) -> Vec<timefly_core::region::ground_feature::GroundFeature> {
        if kind == FieldKind::Inner {
            timefly_core::region::volcano::ground_features(self.spec, |dir| {
                self.sampler().terrain(kind, dir).stamp.map(|s| s.height)
            })
        } else {
            Default::default()
        }
    }

    /// Allocates an empty [`Field`] for `kind` ready to be filled directly via
    /// [`Self::write_rows_into`] and finalized with [`Self::finish_fields`].
    pub fn begin_field(&self, kind: FieldKind) -> Field {
        let layer = self.layers[kind.index()];
        Field::for_rows(layer.res, layer.size_m, self.field_ground_features(kind))
    }

    /// Samples rows `range` of `kind` directly into `out`, avoiding intermediate [`FieldRows`]
    /// allocations.
    pub fn write_rows_into(&self, kind: FieldKind, range: Range<u32>, out: &mut Field) {
        let layer = self.layers[kind.index()];
        let range = range.start.min(layer.res)..range.end.min(layer.res);
        if range.is_empty() {
            return;
        }
        out.mark_rows_written();
        for row in range {
            for col in 0..layer.res {
                let (x, z) = local_of(layer.res, layer.size_m, row, col);
                let t = self.point(kind, self.basis.local_to_dir(x, z));
                out.push_texel(
                    t.h,
                    t.surface,
                    t.volcanic,
                    Self::ecology_byte(&t),
                    t.water_level_m,
                    t.river,
                    t.forest,
                );
            }
        }
    }

    /// Rows `range` of a field (clamped to the field). Pure: any block, any order, any thread.
    pub fn rows(&self, kind: FieldKind, range: Range<u32>) -> FieldRows {
        let layer = self.layers[kind.index()];
        let range = range.start.min(layer.res)..range.end.min(layer.res);
        let count = (range.end - range.start) as usize * layer.res as usize;
        let mut out = FieldRows {
            elevation_m: Vec::with_capacity(count),
            volcanic: Vec::with_capacity(count),
            surface: Vec::with_capacity(count),
            ecology: Vec::with_capacity(count),
            water_level_m: Vec::with_capacity(count),
            river: Vec::with_capacity(count),
            forest: Vec::with_capacity(count),
        };
        for row in range {
            for col in 0..layer.res {
                let (x, z) = local_of(layer.res, layer.size_m, row, col);
                let t = self.point(kind, self.basis.local_to_dir(x, z));
                out.elevation_m.push(t.h);
                out.surface.push(t.surface);
                out.volcanic.push(t.volcanic);
                out.ecology.push(Self::ecology_byte(&t));
                out.water_level_m.push(t.water_level_m);
                out.river.push(t.river);
                out.forest.push(t.forest);
            }
        }
        out
    }

    fn finalize_joined(&self, inner: Field, apron: Field) -> RegionGrid {
        inner.validate_shape().expect("invalid assembled field");
        apron.validate_shape().expect("invalid assembled field");
        let mut grid = RegionGrid {
            spec: self.spec,
            inner,
            apron,
            boulders: Vec::new(),
        };
        timefly_core::region::volcano::mark_landscapes(&mut grid);
        if let Some(rivers) = &self.rivers[FieldKind::Inner.index()] {
            let joins = rivers.joins(&grid.inner, grid.apron.spacing_m());
            grid.inner.set_river_joins(joins);
        }
        // Not where the river fades into the apron's (Task 11c fix round 2).
        grid.boulders = timefly_core::terrain::drawn::region_boulders(&grid, &self.boulders);
        grid
    }

    /// Consumes the generator once both fields have been filled with [`Self::write_rows_into`],
    /// releasing lattice/river/boulder scratch allocations before post-passes run.
    pub fn finish_fields(self, inner: Field, apron: Field) -> RegionGrid {
        self.finalize_joined(inner, apron)
    }

    /// Joins row blocks, each field's in order, into the region grid, and runs the ecology
    /// post-pass ([`ecology::ecology_pass`]) over both fields.
    ///
    /// Panics if a field's blocks do not hold exactly its `res × res` texels.
    pub fn assemble(&self, inner: Vec<FieldRows>, apron: Vec<FieldRows>) -> RegionGrid {
        let mut grid = self.join_rows(inner, apron);
        ecology::ecology_pass(&mut grid.inner);
        ecology::ecology_pass(&mut grid.apron);
        grid
    }

    /// [`assemble`](Self::assemble) without the ecology post-pass: the ecology bytes hold only
    /// the continent until an [`ecology::EcologyPass`] runs over each field (the web steps it
    /// in row strips).
    ///
    /// Panics if a field's blocks do not hold exactly its `res × res` texels.
    pub fn join_rows(&self, inner: Vec<FieldRows>, apron: Vec<FieldRows>) -> RegionGrid {
        let join = |kind: FieldKind, blocks: Vec<FieldRows>| {
            let layer = self.layers[kind.index()];
            let mut field = self.begin_field(kind);
            for b in blocks {
                let n = b.elevation_m.len();
                assert!(
                    n.is_multiple_of(layer.res as usize)
                        && [
                            b.surface.len(),
                            b.ecology.len(),
                            b.water_level_m.len(),
                            b.river.len(),
                            b.forest.len()
                        ]
                        .into_iter()
                        .all(|len| len == n),
                    "misaligned {kind:?} field rows"
                );
                field.append_rows(b);
            }
            field
        };
        self.finalize_joined(join(FieldKind::Inner, inner), join(FieldKind::Apron, apron))
    }

    /// Rows not yet produced by [`generate_rows`](Self::generate_rows), over both fields.
    pub fn rows_remaining(&self) -> u32 {
        (0..2).map(|k| self.layers[k].res - self.next_row[k]).sum()
    }

    /// Produces up to `max_rows` more rows: the inner field first, then the apron.
    pub fn generate_rows(&mut self, max_rows: u32) {
        let mut budget = max_rows;
        for kind in [FieldKind::Inner, FieldKind::Apron] {
            let k = kind.index();
            let left = self.layers[k].res - self.next_row[k];
            let take = left.min(budget);
            if take > 0 {
                let start = self.next_row[k];
                let block = self.rows(kind, start..start + take);
                self.done[k].push(block);
                self.next_row[k] += take;
                budget -= take;
            }
        }
    }

    /// Produces any remaining rows and returns the grid.
    pub fn finish(mut self) -> RegionGrid {
        self.generate_rows(u32::MAX);
        let [inner, apron] = std::mem::take(&mut self.done);
        self.assemble(inner, apron)
    }

    /// The coarse value and the four coastline corners at a direction.
    #[cfg(test)]
    fn coarse_and_corners(&self, kind: FieldKind, dir: RenderDir) -> (Coarse, [f64; 4]) {
        self.sampler().coarse_and_corners(kind, dir)
    }

    /// The inner field's boulders (they go into the grid at [`assemble`](Self::assemble)).
    pub fn boulders(&self) -> &[Boulder] {
        &self.boulders
    }

    fn point(&self, kind: FieldKind, era_dir: RenderDir) -> Texel {
        let (carved, water) = self.sampler().texel(kind, era_dir);
        let key = self.field.lattice_key(carved.dir, carved.coarse.kind);
        let (mangrove, forest) = self.mapped_plants(&key, carved.h);
        let mut surface = self.surface(carved.dir, carved.h, &carved.coarse, carved.sea);
        surface[2] = carved.glacier.ice_byte(surface[2]);
        let shore = (mangrove == 0)
            .then(|| self.shore(kind, &key, &carved, surface))
            .flatten();
        Texel {
            h: carved.h as f32,
            volcanic: carved.volcanic,
            surface,
            water_level_m: water.level_m,
            river: water.river,
            continent: continent_of_key(&key),
            mangrove,
            shore,
            forest,
        }
    }

    /// What the sea's shore is made of at a texel with surface bytes `surface`: on the coast,
    /// where its ground could stand as a shore, once plants tell one shore from another (the bare
    /// land before them is all rock and grit).
    fn shore(
        &self,
        kind: FieldKind,
        key: &LatticeKey,
        carved: &Carved,
        surface: [u8; 4],
    ) -> Option<ShoreLevels> {
        let [low, high] = shore::SHORE_GROUND_M;
        if !carved.sea || !(low..high).contains(&carved.h) || self.era == VegetationEra::Barren {
            return None;
        }
        let biome = BiomeClass::from_u8(surface[0])?;
        let present = match *key {
            LatticeKey::Geographic(present) => {
                Some(geo_to_latlon(render_to_geo(RenderDir(present))))
            }
            _ => None,
        };
        let sampler = self.sampler();
        shore::texel_levels(
            self.spec.snapshot,
            present,
            biome,
            || sampler.relief_behind(kind, carved.dir),
            carved.dir.0,
        )
    }

    /// A texel's mangrove level and forest bytes, read from the present-day maps where its
    /// lattice is the present-day globe (elsewhere none).
    fn mapped_plants(&self, key: &LatticeKey, h: f64) -> (u8, [u8; 4]) {
        let (mangrove, forest) = match *key {
            LatticeKey::Geographic(present) => {
                let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(present)));
                let age = self.spec.snapshot;
                // Iceland's river beds at the sea's level too, or a forest is painted along them.
                let forest = if h > 0.0 || iceland::holds(age, RenderDir(present)) {
                    forests::texel(age, lat, lon, h)
                } else {
                    forests::FOREST_NONE
                };
                (mangroves::texel_level(age, lat, lon, h), forest)
            }
            _ => (0, forests::FOREST_NONE),
        };
        (mangrove, forest)
    }

    /// The texel's surface bytes. `sea`: the sea may stand there (a coarse corner below sea
    /// level, joined to the ocean where there is a pass): the texel's water rule's own test.
    fn surface(&self, dir: RenderDir, h: f64, coarse: &Coarse, sea: bool) -> [u8; 4] {
        let lat = self.field.paleolat(dir);
        let coast_km = f64::from(self.coast_km_at(dir));
        // The dryness raise (ruling R27), at the step the surface byte stores, so the generator
        // and the shader draw the same snowline.
        let raise_byte = encode_snowline_raise(snowline_raise_m(coarse.koppen, coast_km));
        let raise_m = decode_snowline_raise(raise_byte);
        let biome = surface_biome(
            coarse.koppen,
            || self.field.paleolat(class_warp(dir)),
            h,
            coast_km,
            self.spec.sea_level_anomaly_m,
            raise_m,
            self.climate.is_some(),
            || {
                self.climate
                    .map(|c| c.climates(class_warp(dir)))
                    .unwrap_or_default()
            },
        );
        let biome = effective_biome(self.era, biome);
        let snow = if h > 0.0 {
            let line = snowline_with_raise_m(lat, self.spec.sea_level_anomaly_m, raise_m);
            smoothstep(line - SNOW_RAMP_M, line + SNOW_RAMP_M, h)
        } else {
            0.0
        };
        let cap = if biome == BiomeClass::IceCap {
            1.0
        } else {
            0.0
        };
        let ice = coarse.ice.max(snow).max(cap).clamp(0.0, 1.0);
        // The sea's shore only: a coast's coarse cell, where its texel's water rule lets the sea
        // stand. A low plain inland (Kanto's along the Tone) is no shore, however near sea level.
        let steep_coast = self.hydro.is_some_and(|hy| hy.has_coast_distances()) && coast_km <= 0.35;
        let shore = sea && h > -SHORE_BAND_M && (h <= SHORE_BAND_M || steep_coast);
        let shore = if shore && !self.river_bank(dir) {
            SURFACE_SHORE
        } else {
            0
        };
        [
            biome as u8,
            self.era as u8,
            (ice * 255.0).round() as u8,
            shore | raise_byte,
        ]
    }

    /// Whether the shore at `dir` is a tidal river's bank
    /// ([`river_bank`](timefly_core::hydrology::coastmask::harbours::river_bank)),
    /// as it has been since the sea came up to it.
    fn river_bank(&self, dir: RenderDir) -> bool {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        self.spec.snapshot.0 <= shore::SHORE_MAP_MAX_AGE_Y
            && timefly_core::hydrology::coastmask::harbours::river_bank(lat, lon)
    }

    /// Distance to the coast (km) at a direction, bilinear from the apron's transform.
    fn coast_km_at(&self, dir: RenderDir) -> f32 {
        if let Some(hydro) = self.hydro.filter(|h| h.has_coast_distances()) {
            return hydro.coast_km(dir);
        }
        let res = self.layers[1].res;
        let Some((x, z)) = self.basis.dir_to_local(dir) else {
            return COAST_UNKNOWN_KM;
        };
        let step = APRON_SIZE_M / f64::from(res - 1);
        let last = f64::from(res - 1);
        let u = (x + APRON_SIZE_M / 2.0) / step;
        let v = (z + APRON_SIZE_M / 2.0) / step;
        if !(0.0..=last).contains(&u) || !(0.0..=last).contains(&v) {
            return COAST_UNKNOWN_KM;
        }
        let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
        let (fu, fv) = ((u - c0) as f32, (v - r0) as f32);
        let (c0, r0, n) = (c0 as usize, r0 as usize, res as usize);
        let d = |r: usize, c: usize| self.coast_km[r * n + c];
        let top = d(r0, c0) + (d(r0, c0 + 1) - d(r0, c0)) * fu;
        let bottom = d(r0 + 1, c0) + (d(r0 + 1, c0 + 1) - d(r0 + 1, c0)) * fu;
        top + (bottom - top) * fv
    }
}

/// The octaves of `class_warp`: (noise cell, amplitude) in metres.
pub const CLASS_WARP: [(f64, f64); 4] = [
    (90_000.0, 30_000.0),
    (30_000.0, 12_000.0),
    (9_000.0, 4_000.0),
    (3_000.0, 1_200.0),
];
/// The seed of `class_warp`'s first octave; octave `k` takes `3k` to `3k + 2` past it.
pub const CLASS_WARP_SEED: u32 = 0x5EED_C1A5;

/// Where a texel reads the coarse class fields: the half-degree climate grids (the era's biome)
/// and, in deep time, the zonal rule's paleolatitude. Both vary smoothly over tens of
/// kilometres (a climate cell is about 55 km), so a class read at the texel itself changes along
/// straight lines: a dune sea met a green plain along one diagonal tens of kilometres long at
/// Harappa, 4,285 years ago (bench shots, 2026-12-04). Displaced by planet-fixed noise (up to
/// about 35 km at 90 km, with finer octaves) the boundaries wander, as the grids cannot resolve
/// them anyway. A function of the direction alone, so overlapping regions agree. Today's Köppen
/// class, the snowline and the ice stay at the texel.
fn class_warp(dir: RenderDir) -> RenderDir {
    use timefly_core::region::noise::{gradient_noise3, lattice_split};
    let p = dir.0.normalize() * EARTH_RADIUS_M;
    let mut d = bevy_math::DVec3::ZERO;
    for (k, &(cell_m, amp_m)) in CLASS_WARP.iter().enumerate() {
        let (cell, frac) = lattice_split(p, cell_m);
        let seed = CLASS_WARP_SEED.wrapping_add(3 * k as u32);
        d += amp_m
            * bevy_math::DVec3::new(
                f64::from(gradient_noise3(cell, frac, seed)),
                f64::from(gradient_noise3(cell, frac, seed + 1)),
                f64::from(gradient_noise3(cell, frac, seed + 2)),
            );
    }
    RenderDir((p + d).normalize())
}

/// The fine ground of the region `spec` with frame `basis` (`None` without a pass): its key, its
/// reach on the era's lattice, and the era's cache when `shared`.
fn fine_ground<'c>(
    spec: &RegionSpec,
    spacing_m: f64,
    basis: FrameBasis,
    hydro: Option<&'c EraHydrology>,
    shared: bool,
) -> Option<FineGround<'c>> {
    let hydro = hydro?;
    let key = FineKey {
        snapshot_bits: spec.snapshot.0.to_bits(),
        seed: spec.seed,
        inner_res: spec.inner_res,
        spacing_bits: spacing_m.to_bits(),
    };
    Some(FineGround::new(
        key,
        shared.then(|| fine::fine_cache(hydro)),
        basis,
        FineGround::reach_m(&hydro.lattice),
    ))
}

/// What a texel reads, borrowed from a [`RegionPrep`] or a [`RegionGenerator`].
struct Sampler<'s, F: CoarseField> {
    snapshot: timefly_core::deep_time::YearsBp,
    sea_level_anomaly_m: f64,
    field: &'s F,
    spacing_m: f64,
    /// The region's frame: texels lie on its grid.
    basis: FrameBasis,
    lattices: &'s [Lattice],
    layers: &'s [Layer; 2],
    detail: &'s Detail,
    hydro: Option<&'s EraHydrology>,
    rivers: &'s [Option<RegionRivers>; 2],
    /// The checked lakes' fits, by lake ([`lakefit`]); every other lake as planned.
    lake_fits: &'s [(u16, lakefit::LakeFit)],
}

/// The ground at a direction before any lake or river.
struct Terrain {
    coarse: Coarse,
    h: f64,
    /// Whether the sea may stand there.
    sea: bool,
    stamp: Option<timefly_core::region::volcano::Stamp>,
    glacier: GlacierIce,
}

/// A texel's terrain after the lakes and rivers.
struct Carved {
    glacier: GlacierIce,
    volcanic: timefly_core::region::volcano::VolcanicSurface,
    dir: RenderDir,
    /// The stored height: M3's `h0` without a pass.
    h: f64,
    coarse: Coarse,
    sea: bool,
    lake: Option<LakeTap>,
    hit: Option<RiverHit>,
}

impl Carved {
    /// Whether ground at `h` lies under the texel's sea or lake water.
    fn submerges(&self, h: f64) -> bool {
        (self.sea && h < 0.0) || self.lake.is_some_and(|l| h < f64::from(l.level_m))
    }
}

/// A texel being sampled ([`Sampler::texel`]): where, at what spacing, and its DEM ground.
struct TexelAt {
    kind: FieldKind,
    dir: RenderDir,
    /// `dir`'s latitude and longitude (degrees).
    lat_lon: (f64, f64),
    /// Whether it is land where the survey's shore is far away
    /// ([`settled`](timefly_core::hydrology::coastmask::settled)); `None` nearer one.
    settled: Option<bool>,
    texel_m: f64,
    h0: f64,
    below_sea: bool,
    year: timefly_core::deep_time::CalendarYear,
}

impl TexelAt {
    /// The highest ground the survey's water floods here
    /// ([`channel_ground_m`](timefly_core::hydrology::coastmask::channel_ground_m)).
    fn channel_ground_m(&self) -> f64 {
        use timefly_core::hydrology::coastmask;
        match self.settled {
            Some(_) => coastmask::SURVEYED_CHANNEL_GROUND_M,
            None => coastmask::channel_ground_m(self.dir),
        }
    }
}

/// A texel's ground before any river's carve, and whether it is a beach the sea plane runs
/// on beneath.
struct Ground {
    m: f64,
    beach: bool,
}

/// Surveyed water over ground just above what it floods: lowered part of the way, so the
/// flooding fades out over a band of heights rather than stepping at one.
fn surveyed_water_bed(at: &TexelAt, channel_m: f64, carved: &mut Carved, ground: &mut Ground) {
    let top =
        channel_m + SURVEY_HILL_M - timefly_core::hydrology::coastmask::SURVEYED_CHANNEL_GROUND_M;
    let keep = smoothstep(channel_m, top, at.h0);
    let lowered = ground.m.min(survey_bed_m(at.dir, at.year));
    // Start with the DEM's own gradient. Blending directly from a flat
    // bed to the full hill over 10 m amplified slopes into cliffs.
    let rise = at.h0 - channel_m;
    let beach = (lowered + rise).min(ground.m);
    ground.m = beach + (ground.m - beach) * keep;
    carved.h = carved.h.min(ground.m);
}

impl<F: CoarseField> Sampler<'_, F> {
    /// The coarse value and the four coastline corners at a direction.
    fn coarse_and_corners(&self, kind: FieldKind, dir: RenderDir) -> (Coarse, [f64; 4]) {
        let lattice = &self.lattices[self.layers[kind.index()].lattice];
        let coarse = lattice.interp(self.field, dir);
        let corners = self
            .corner_dirs(dir)
            .map(|d| lattice.elevation(self.field, d));
        (coarse, corners)
    }

    /// How high the coarse ground stands round a shore (m), [`shore::RELIEF_REACH_M`] away.
    fn relief_behind(&self, kind: FieldKind, dir: RenderDir) -> f64 {
        let lattice = &self.lattices[self.layers[kind.index()].lattice];
        let (north, east) = RegionFrame { center: dir }.north_east();
        let ways = [north, east, -north, -east];
        shore::RELIEF_REACH_M
            .iter()
            .flat_map(|&d_m| ways.map(|way| (way, d_m / EARTH_RADIUS_M)))
            .map(|(way, off)| {
                lattice.elevation(self.field, RenderDir((dir.0 + way * off).normalize()))
            })
            .fold(0.0, f64::max)
    }

    fn corner_dirs(&self, dir: RenderDir) -> [RenderDir; 4] {
        let (north, east) = RegionFrame { center: dir }.north_east();
        let off = self.spacing_m / (2.0 * EARTH_RADIUS_M);
        [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
            .map(|(x, z)| RenderDir((dir.0 + (east * x + north * z) * off).normalize()))
    }

    fn paleo_coast(&self) -> bool {
        self.spacing_m == timefly_core::region::coarse::DEEP_SPACING_M
            && self.hydro.is_some_and(|h| !h.data_lakes)
    }

    /// Where a fallen sea has laid a shelf bare, the direction the coarse field is read at
    /// instead of `dir`: moved up to [`SHELF_WARP_M`] by fractal noise, so the era's coast bends
    /// into bays and headlands. The one-arcminute DEM's sea floor is smooth (soundings
    /// interpolated between survey lines), and its contour at the ice age's sea ran straight for
    /// tens of kilometres, a ruled line with a beach (the owner's shot off Hainan at 21,000 years
    /// ago, 2026-12-07). The move fades in as the sea falls by [`SHELF_SEA_FALL_M`], and out
    /// away from the era's coast ([`SHELF_COAST_BAND_M`]) and over today's land, so the coasts
    /// of today and of high seas are untouched. It is a smooth function of the direction alone,
    /// so overlapping regions agree, and it moves the coast without folding it.
    fn shelf_dir(&self, kind: FieldKind, dir: RenderDir) -> RenderDir {
        let fall = -self.sea_level_anomaly_m;
        if fall <= SHELF_SEA_FALL_M[0] || self.paleo_coast() {
            return dir;
        }
        let lattice = &self.lattices[self.layers[kind.index()].lattice];
        let e = lattice.elevation(self.field, dir);
        let weight = smoothstep(SHELF_SEA_FALL_M[0], SHELF_SEA_FALL_M[1], fall)
            * (1.0 - smoothstep(SHELF_COAST_BAND_M[0], SHELF_COAST_BAND_M[1], e.abs()))
            * smoothstep(SHELF_TODAY_DEPTH_M[0], SHELF_TODAY_DEPTH_M[1], fall - e);
        if weight <= 0.0 {
            return dir;
        }
        let p = dir.0 * EARTH_RADIUS_M;
        let warp = |seed| {
            f64::from(timefly_core::region::noise::fbm(
                p,
                SHELF_WARP_CELL_M,
                SHELF_WARP_OCTAVES,
                2.0,
                0.5,
                seed,
            ))
        };
        let (north, east) = RegionFrame { center: dir }.north_east();
        let shift = (east * warp(SHELF_WARP_SALT) + north * warp(SHELF_WARP_SALT ^ 0xA511_E9B3))
            * (SHELF_WARP_M * weight / EARTH_RADIUS_M);
        RenderDir((dir.0 + shift).normalize())
    }

    /// Whether the survey's water still stands at `dir` in this era: the survey (Natural Earth)
    /// holds water there, and the sea has fallen no more than
    /// [`coastmask::SURVEYED_WATER_DEPTH_M`](timefly_core::hydrology::coastmask::SURVEYED_WATER_DEPTH_M)
    /// since (the coast mask's own rule). On a shelf the ice age laid bare, today's water drew
    /// the era's coast as the survey's: every texel with a corner below the sea was flattened to
    /// the survey's bed at −5 m, and the coast ran ruler-straight along the coarse cells for
    /// 15 km (the owner's shot off Hainan at 21,000 years ago, 2026-12-07).
    fn survey_holds(&self, dir: RenderDir) -> bool {
        self.survey_holds_if(
            dir,
            timefly_core::hydrology::coastmask::surveyed_water(dir, self.snapshot.year()),
        )
    }

    /// [`survey_holds`](Self::survey_holds) where the survey holds water if `surveyed`.
    fn survey_holds_if(&self, dir: RenderDir, surveyed: bool) -> bool {
        surveyed
            && self
                .field
                .coast_shift_m(dir, self.sea_level_anomaly_m)
                .is_none_or(|shift| {
                    shift <= timefly_core::hydrology::coastmask::SURVEYED_WATER_DEPTH_M
                })
    }

    fn terrain(&self, kind: FieldKind, dir: RenderDir) -> Terrain {
        let layer = self.layers[kind.index()];
        let read = self.shelf_dir(kind, dir);
        let (mut coarse, c) = self.coarse_and_corners(kind, read);
        let glacier = self.glacier(dir, &mut coarse);
        let s = self.spacing_m;
        let gx = ((c[0] + c[2]) - (c[1] + c[3])) / (2.0 * s);
        let gz = ((c[0] + c[1]) - (c[2] + c[3])) / (2.0 * s);
        let slope = gx.hypot(gz);
        let levelled = self.lattices[layer.lattice].levelled(read);
        let smooth = (1.0 - levelled) * (1.0 - GLACIER_SMOOTHS * glacier.share);
        let detail = smooth * self.blended_detail_m(dir, &coarse, slope, layer.octaves);
        let h0 = if self.paleo_coast() {
            detail::paleo_height(coarse.elevation_m, detail, c)
        } else {
            coastline_clamp(coarse.elevation_m + detail, c)
        };
        let h0 = if h0.is_finite() { h0 } else { -1.0 };
        let below_sea =
            c.iter().any(|&x| x < 0.0) || (self.paleo_coast() && coarse.elevation_m < 0.0);
        // Upsampling the deep DEM can move a mixed cell seaward. Check the
        // original DEM before letting its detail raise an entirely offshore cell.
        let h0 = if h0 >= 0.0
            && below_sea
            && coarse.kind != KeyKind::Geographic
            && self
                .corner_dirs(read)
                .into_iter()
                .all(|d| self.field.sample_overview(d).elevation_m < 0.0)
        {
            -1.0
        } else {
            h0
        };
        let (h0, below_sea) = if h0 < ice_shelves::TOP_M && self.lost_shelf(dir, coarse.kind) {
            coarse.ice = 1.0;
            (ice_shelves::TOP_M, false)
        } else {
            (h0, below_sea)
        };
        let stamp = if coarse.kind == KeyKind::Geographic && coarse.ice < 0.5 {
            timefly_core::region::volcano::stamp(
                dir,
                self.snapshot,
                |center| {
                    self.field
                        .coast_shift_m(center, self.sea_level_anomaly_m)
                        .unwrap_or(0.)
                },
                h0,
            )
        } else {
            None
        };
        Terrain {
            coarse,
            h: stamp.as_ref().map_or(h0, |s| s.height),
            sea: stamp.as_ref().and_then(|s| s.sea).unwrap_or(below_sea),
            stamp,
            glacier,
        }
    }

    /// Whether an ice shelf that has since broken up floats at `dir`: the DEM has the sea there.
    fn lost_shelf(&self, dir: RenderDir, kind: KeyKind) -> bool {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        kind == KeyKind::Geographic && ice_shelves::stood(self.snapshot, lat, lon)
    }

    /// The mapped glacier's ice at `dir`: none on a deep age's own plates, nor on a volcano whose
    /// ice has an outline of its own at this age. Takes the coarse ice off mountains that the map
    /// draws better.
    fn glacier(&self, dir: RenderDir, coarse: &mut Coarse) -> GlacierIce {
        if coarse.kind != KeyKind::Geographic {
            return GlacierIce::default();
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        if coarse.ice > 0.0 {
            coarse.ice *= glaciers::ice_sheet_share(self.snapshot, lat, lon);
        }
        let ice = glaciers::ice(self.snapshot, lat, lon, self.sea_level_anomaly_m)
            .under_sheet(coarse.ice);
        if ice.share > 0.0 && timefly_core::region::volcano::has_dated_ice(dir, self.snapshot) {
            return GlacierIce::default();
        }
        ice
    }

    /// The level lake `l` is drawn at, after the region's check ([`lakefit`]); `None` where
    /// the check found no lake.
    fn lake_level(&self, hydro: &EraHydrology, l: u16) -> Option<f32> {
        let planned = hydro.lakes[l as usize].level_m;
        match self.lake_fits.binary_search_by_key(&l, |f| f.0) {
            Ok(k) => self.lake_fits[k].1.level_m(planned),
            Err(_) => Some(planned),
        }
    }

    /// [`lake_level`](Self::lake_level) at a texel: none past a perched reservoir's bank.
    fn lake_level_at(&self, at: &TexelAt, hydro: &EraHydrology, l: u16) -> Option<f32> {
        let (lat, lon) = at.lat_lon;
        self.lake_level(hydro, l).filter(|&level_m| {
            reservoir_shores::perched_bank(lat, lon, level_m).is_none_or(|b| b > 0.0)
        })
    }

    /// The most a land texel may stand (m) beside water the survey cuts into the DEM's land
    /// (`surveyed_sea` in [`texel`](Self::texel)): it rises from the surveyed line at
    /// [`SURVEY_RAMP`] and steepens without bound by [`SURVEY_RAMP_M`]. `None` where no such
    /// water lies across the line, or the line is farther.
    ///
    /// The survey flooded whole texels down to −0.25 m beside land the one-arcminute DEM holds
    /// at up to 30 m, so the drawn coast ran along texel edges, with square jogs where the line
    /// crossed a row (the Strait of Gibraltar at 500 years ago, bench shots, 2026-12-04). With
    /// heights near the line about proportional to the distance from it on both sides, the
    /// bilinear terrain meets the sea on the line itself.
    fn survey_ramp_m(
        &self,
        kind: FieldKind,
        dir: RenderDir,
        hydro: &EraHydrology,
        texel_m: f64,
    ) -> Option<f64> {
        use timefly_core::hydrology::coastmask;
        let coast = coastmask::surveyed_coast(dir, SURVEY_RAMP_M, self.snapshot.year())?;
        let m = coast.margin_m;
        if !(0.0..SURVEY_RAMP_M).contains(&m) {
            return None;
        }
        // Water the survey cut into the DEM's land: half a texel across the line, or at a
        // neighbouring texel.
        let cut = |q: RenderDir| {
            if !self.survey_holds(q) {
                return false;
            }
            let Terrain {
                h: h0, sea: below, ..
            } = self.terrain(kind, q);
            if h0 <= -0.25 {
                return false;
            }
            let correction = coastmask::water(q, self.snapshot.year(), below, || {
                self.field.coast_shift_m(q, self.sea_level_anomaly_m)
            });
            let surveyed =
                (correction == Some(true) || below) && h0 < coastmask::channel_ground_m(q);
            surveyed && water::ocean_near(hydro, q)
        };
        let p = dir.0.normalize();
        let toward = |t: bevy_math::DVec3, d_m: f64| {
            let angle = d_m / EARTH_RADIUS_M;
            RenderDir((p * angle.cos() + t * angle.sin()).normalize())
        };
        let (north, east) = RegionFrame { center: dir }.north_east();
        let near = [coast.seaward, east, -east, north, -north];
        let across = [m + 0.5 * texel_m, texel_m, texel_m, texel_m, texel_m];
        near.into_iter()
            .zip(across)
            .any(|(t, d)| cut(toward(t, d)))
            .then(|| SURVEY_RAMP * m / (1.0 - m / SURVEY_RAMP_M))
    }

    /// The texel `dx` columns east and `dz` rows south of the one at `dir`, in a grid
    /// `texel_m` apart on the region's frame.
    fn grid_neighbour(&self, dir: RenderDir, texel_m: f64, dx: i32, dz: i32) -> RenderDir {
        let (x, z) = self.basis.dir_to_local(dir).unwrap_or_default();
        self.basis
            .local_to_dir(x + f64::from(dx) * texel_m, z + f64::from(dz) * texel_m)
    }

    /// Depth beside land which the shore survey raised from the DEM's sea floor.
    /// Interpolating from that one-metre land shelf straight to a deep sounding
    /// puts the zero contour on texel corners. Give both sides the same slope
    /// for at least a texel diagonal, then rejoin the original bathymetry.
    fn raised_shore_bed(&self, kind: FieldKind, dir: RenderDir, depth: f64) -> f64 {
        use timefly_core::hydrology::coastmask;
        let year = self.snapshot.year();
        let Some(coast) = coastmask::surveyed_coast(dir, 2.0 * SURVEY_RAMP_M, year) else {
            return depth;
        };
        let offshore = -coast.margin_m;
        if !(0.0..2.0 * SURVEY_RAMP_M).contains(&offshore) {
            return depth;
        }
        let angle = (offshore + 0.5 * self.layers[kind.index()].texel_m) / EARTH_RADIUS_M;
        let land = RenderDir(dir.0 * angle.cos() - coast.seaward * angle.sin());
        if coastmask::surveyed_water(land, year)
            || self.terrain(kind, land).h >= 0.0
            || coastmask::water_if(false, true, || {
                self.field.coast_shift_m(land, self.sea_level_anomaly_m)
            }) != Some(false)
        {
            return depth;
        }
        depth.max(raised_beach_height(coast.margin_m, depth))
    }

    /// The texel at a direction: its terrain and its water.
    fn texel(&self, kind: FieldKind, era_dir: RenderDir) -> (Carved, Water) {
        let dir = RenderDir(era_dir.0.normalize());
        let Terrain {
            coarse,
            h: h0,
            sea: below_sea,
            stamp,
            glacier,
        } = self.terrain(kind, dir);
        let mut carved = Carved {
            volcanic: stamp
                .as_ref()
                .and_then(|s| {
                    s.deposit.map(|(kind, years)| {
                        kind.pack(years, matches!(coarse.koppen, Some(1 | 2)), s.buried)
                    })
                })
                .unwrap_or_else(|| glacier.surface()),
            glacier,
            dir,
            h: h0,
            coarse,
            sea: below_sea,
            lake: None,
            hit: None,
        };
        if let Some(s) = stamp.filter(|s| s.owns_water) {
            // Dry samples must stay below even the sub-texel crater floor.
            let drop = if s.small_crater {
                500.
            } else {
                timefly_core::hydrology::params::NO_WATER_DROP_M
            };
            let level_m = if s.sea.is_some() {
                0.
            } else {
                s.lake.unwrap_or(h0 - drop) as f32
            };
            let water = Water {
                level_m,
                river: RIVER_NONE,
            };
            return (carved, water);
        }
        // The ground before any river's carve, and whether it is a beach under the sea plane.
        let mut ground = Ground {
            m: h0,
            beach: false,
        };
        if let Some(hydro) = self.hydro {
            let (lat, lon) = geo_to_latlon(render_to_geo(dir));
            let at = TexelAt {
                kind,
                dir,
                lat_lon: (lat, lon),
                settled: timefly_core::hydrology::coastmask::settled(lat, lon),
                texel_m: self.layers[kind.index()].texel_m,
                h0,
                below_sea,
                year: self.snapshot.year(),
            };
            self.carve_water(&at, hydro, &mut carved, &mut ground);
        }
        let water = water::choose_water(
            carved.h as f32,
            ground.m as f32,
            carved.sea || ground.beach,
            carved.lake.as_ref(),
            carved.hit.as_ref(),
        );
        (carved, water)
    }

    /// The hydrology's water at a texel: its lake, the sea's reach, the river's carve and the
    /// surveyed shore's corrections.
    fn carve_water(
        &self,
        at: &TexelAt,
        hydro: &EraHydrology,
        carved: &mut Carved,
        ground: &mut Ground,
    ) {
        let dir = at.dir;
        let (harbour_lakes, surveyed) = self.harbour_water(at, hydro);
        carved.lake = hydro
            .lake_tap_at_levels(dir, |l| self.lake_level_at(at, hydro, l))
            .filter(|_| !harbour_lakes);
        let correction = self.sea_correction(at, hydro, surveyed, carved.coarse.ice);
        carved.sea = self.reaches_sea(at, hydro, correction.unwrap_or(at.below_sea), surveyed);
        let h1 = self.lake_ground(at, hydro, harbour_lakes, carved);
        ground.m = h1;
        let (h, hit) = self.river_carve(at, h1, carved);
        carved.h = if h.is_finite() { h } else { -1.0 };
        carved.hit = hit;
        if at_estuary(hydro, carved, at.year) {
            carved.sea = true;
            ground.m = ground.m.min(survey_bed_m(dir, at.year));
            carved.h = carved.h.min(ground.m);
        }
        let may_ramp = self.survey_beds(at, hydro, surveyed, correction, carved, ground);
        // Land beside water the survey cut into the DEM's land ramps down to it.
        if may_ramp
            && hydro.data_lakes
            && correction != Some(true)
            && carved.lake.is_none()
            && carved.h > 0.0
            && at.settled.is_none()
            && let Some(cap) = self.survey_ramp_m(at.kind, dir, hydro, at.texel_m)
        {
            ground.m = ground.m.min(cap);
            carved.h = carved.h.min(cap);
        }
    }

    /// Whether a harbour box draws its own lakes at the texel, and whether the shore survey
    /// marks it water (a harbour's water joined across it counts, where it would meet only at a
    /// corner).
    fn harbour_water(&self, at: &TexelAt, hydro: &EraHydrology) -> (bool, bool) {
        use timefly_core::hydrology::coastmask;
        let (dir, (lat, lon)) = (at.dir, at.lat_lon);
        if let Some(land) = at.settled
            && at.texel_m * std::f64::consts::SQRT_2 <= coastmask::SETTLED_REACH_M
        {
            return (false, !land);
        }
        // A harbour box that draws its lakes holds all the standing water here: the
        // hydrology's lakes, three arc-minute lumps, are not drawn.
        let harbour_lakes = hydro.data_lakes && coastmask::harbours::draws_lakes(lat, lon);
        let bridged = hydro.data_lakes
            && !at.below_sea
            && coastmask::harbour_bridge(dir, at.year, |dx, dz| {
                self.grid_neighbour(dir, at.texel_m, dx, dz)
            });
        (
            harbour_lakes,
            bridged || coastmask::surveyed_water(dir, at.year),
        )
    }

    /// Lay the surveyed sea bed, a surveyed channel's bed or surveyed land where the shore
    /// survey decides the texel. Returns whether land beside the survey's water may still ramp
    /// down to it: not on its sea bed, nor under a fading river.
    fn survey_beds(
        &self,
        at: &TexelAt,
        hydro: &EraHydrology,
        surveyed: bool,
        correction: Option<bool>,
        carved: &mut Carved,
        ground: &mut Ground,
    ) -> bool {
        use timefly_core::hydrology::coastmask;
        let (dir, h0, hit) = (at.dir, at.h0, carved.hit);
        // Apply the same height limit on both sides of a DEM corner sign change.
        // Otherwise all-positive cells are flooded even on hills while neighbouring
        // mixed cells stay dry, cutting a rectangular channel behind the coast.
        let surveyed_water = carved.sea && hydro.data_lakes && self.survey_holds_if(dir, surveyed);
        let channel_m = at.channel_ground_m();
        let surveyed_sea = surveyed_water && h0 < channel_m;
        let fading = hit.is_some_and(|r| r.fade > 0.0);
        if surveyed_sea {
            self.surveyed_sea_bed(at, correction, carved, ground);
        } else if surveyed_water
            && carved.lake.is_none()
            && !fading
            && h0 < channel_m + SURVEY_HILL_M - coastmask::SURVEYED_CHANNEL_GROUND_M
        {
            surveyed_water_bed(at, channel_m, carved, ground);
        } else if correction == Some(false)
            && carved.lake.is_none()
            && !hit.is_some_and(|r| r.fade > 0.0 && r.ribbon_m > 0.0)
        {
            let inland = !water::ocean_near(hydro, dir);
            self.surveyed_land(at, surveyed, inland, carved, ground);
        }
        !surveyed_sea && !fading
    }

    /// The shore survey's verdict on a texel: water (`Some(true)`), land (`Some(false)`), or
    /// the DEM's own (`None`). Ice holding land up keeps it land.
    fn sea_correction(
        &self,
        at: &TexelAt,
        hydro: &EraHydrology,
        surveyed: bool,
        ice: f64,
    ) -> Option<bool> {
        let correction = if hydro.data_lakes {
            timefly_core::hydrology::coastmask::water_if(surveyed, at.below_sea, || {
                self.field.coast_shift_m(at.dir, self.sea_level_anomaly_m)
            })
        } else {
            None
        };
        if (at.below_sea || correction == Some(true)) && ice_holds_land(at.h0, ice) {
            Some(false)
        } else {
            correction
        }
    }

    /// Whether water at the texel (`wet`) is the sea's: open ocean near it, or an inlet the
    /// sea reaches.
    fn reaches_sea(&self, at: &TexelAt, hydro: &EraHydrology, wet: bool, surveyed: bool) -> bool {
        let (dir, h0) = (at.dir, at.h0);
        wet && (water::ocean_near(hydro, dir)
            || (self.paleo_coast()
                && h0 < 0.0
                && water::submerged_inlet(hydro, dir, |d| self.terrain(at.kind, d).h))
            || (hydro.data_lakes
                && h0 < at.channel_ground_m()
                && water::surveyed_inlet(hydro, dir, surveyed)
                && self.survey_holds_if(dir, surveyed)))
    }

    /// The ground under the texel's lake (set in `carved`), spread or dammed past its reach,
    /// or a reservoir's surveyed shore.
    fn lake_ground(
        &self,
        at: &TexelAt,
        hydro: &EraHydrology,
        harbour_lakes: bool,
        carved: &mut Carved,
    ) -> f64 {
        let level = |l: u16| self.lake_level_at(at, hydro, l);
        let mut h1 = water::lake_bed_m(at.h0, carved.lake.as_ref());
        // The lake whose cells, spread or dam hold the texel.
        let mut own = carved.lake;
        // Past a lake's reach its water spreads over lower ground, and is dammed where the
        // spread ends: ground above its level there, and no water.
        if carved.lake.is_none() && !harbour_lakes {
            match water::lake_spread(hydro, at.dir, h1, at.texel_m, level) {
                water::Spread::Dry => {}
                water::Spread::Lake(tap) => {
                    carved.lake = Some(tap);
                    own = Some(tap);
                }
                water::Spread::Dam(tap) => {
                    h1 = water::dam_m(h1, &tap);
                    own = Some(tap);
                }
            }
        }
        if !hydro.data_lakes {
            return h1;
        }
        // The land a shore box raises: the terrain, but a mapped lake's bank where it is shaped.
        let mut land_m = at.h0;
        // A mapped lake's own shoreline in place of its cells' squares.
        if !harbour_lakes && let Some(o) = self.outlined_lake(at, h1, hydro, own) {
            h1 = o.ground_m;
            land_m = h1;
            carved.lake = o.lake;
        }
        // Historical drained lakes (e.g. the Basin of Mexico lake system prior to the Desagüe).
        if let Some(h) = water::historical_lake_ground(at.lat_lon, h1, at.year, &mut carved.lake) {
            return h;
        }
        // A reservoir lake's surveyed shore beside a landmark (Abu Simbel's promontory, the
        // High Dam's neck), or a natural lake's round its islands (the Thousand Islands,
        // Toronto's): its water where the survey holds it, even past the lake's reach.
        // It wins over a lower lake's tap there (a pool in the old river's valley).
        let boxed = water::shore_box_holds(at.lat_lon.0, at.lat_lon.1);
        if !harbour_lakes
            && boxed
            && let Some(tap) = water::reservoir_water(hydro, at.dir, level, at.year)
            && carved.lake.is_none_or(|t| t.level_m < tap.level_m)
        {
            carved.lake = Some(tap);
        }
        match carved.lake {
            Some(tap) if boxed => {
                // Where a perched reservoir's bank falls away the lake has raised its last ground.
                let (lat, lon) = at.lat_lon;
                carved.lake = carved.lake.filter(|t| {
                    reservoir_shores::perched_bank(lat, lon, t.level_m).is_none_or(|b| b >= 1.0)
                });
                water::reservoir_shore_m(at.dir, land_m, h1, &tap, at.year)
            }
            _ => h1,
        }
    }

    /// The texel by the mapped lakes' shorelines ([`water::outlined_lake`]), over the bed `bed_m`
    /// that the lattice gives it. On land in one of the shore boxes surveyed by hand the lake
    /// (`own`) stays, for the box to raise its land.
    fn outlined_lake(
        &self,
        at: &TexelAt,
        bed_m: f64,
        hydro: &EraHydrology,
        own: Option<LakeTap>,
    ) -> Option<water::Outlined> {
        let mut o = water::outlined_lake(
            hydro,
            (at.dir, at.lat_lon),
            (at.h0, bed_m),
            own,
            |l| self.lake_level_at(at, hydro, l),
            || {
                self.field
                    .coast_shift_m(at.dir, self.sea_level_anomaly_m)
                    .unwrap_or(0.0)
            },
            |d| {
                let lattice = &self.lattices[self.layers[at.kind.index()].lattice];
                lattice.interp(self.field, d).elevation_m
            },
        )?;
        if o.lake.is_none()
            && let Some(tap) = own
        {
            let (lat, lon) = at.lat_lon;
            o.lake = water::fine_shore_m(lat, lon, tap.level_m, at.year).map(|_| tap);
        }
        Some(o)
    }

    /// The river's carve into `h1`, and its hit.
    fn river_carve(&self, at: &TexelAt, h1: f64, carved: &Carved) -> (f64, Option<RiverHit>) {
        let Some(rivers) = &self.rivers[at.kind.index()] else {
            return (h1, None);
        };
        // Meltwater runs under the ice: the river starts at the snout.
        if carved.glacier.share >= 0.5 {
            return (h1, None);
        }
        let t = rivers.texel(at.dir, h1, at.texel_m);
        // A river can cross standing water other than its own outlet.
        // Keep the submerged lake or sea bed when grading the channel.
        let h = if carved.submerges(h1) {
            h1.min(t.h_m)
        } else {
            t.h_m
        };
        (h, t.hit)
    }

    /// Surveyed sea over ground the DEM holds low enough to flood.
    fn surveyed_sea_bed(
        &self,
        at: &TexelAt,
        correction: Option<bool>,
        carved: &mut Carved,
        ground: &mut Ground,
    ) {
        // A wide river may also be a hole in the land polygon. Keep its
        // carved channel through the estuary; lay down a shallow bed
        // where only the mapped tidal water covers the sampled ground.
        // Only where the survey overrode the DEM (ground it reads as land) and the
        // river stands above the sea. Where both read sea the river has reached the sea:
        // its last segment runs on to the lattice's ocean node, and it drew a channel
        // across the sea floor (2026-12-04: the Indus 16 km past its delta's coast). A
        // river below the sea is the sea's water too (dashes off Bangladesh's coast),
        // and so is one within ESTUARY_RIVER_RISE_M of it: it has reached its estuary,
        // whose surveyed water stands beside it at the sea's level. Kept as a river it
        // was a slow, silty strip a metre over the estuary's water, through its pieces
        // (the Sanaga's mouth, Tony's bug shot 2026-12-16).
        if correction == Some(true)
            && carved.hit.is_some_and(|r| {
                r.fade > 0.0 && r.ribbon_m > 0.0 && r.level_m > ESTUARY_RIVER_RISE_M
            })
        {
            carved.sea = false;
            return;
        }
        // Deeper away from the surveyed line, as the land beside it rises
        // (survey_ramp_m), so the drawn shore follows the line, not the texels.
        let mut bed = ground.m.min(survey_bed_m(at.dir, at.year));
        if correction == Some(true)
            && !timefly_core::hydrology::coastmask::surveyed_water(at.dir, at.year)
        {
            bed = bed.min(-BRIDGED_CHANNEL_DEPTH_M);
        }
        if at.h0 < 0.0 && carved.lake.is_none() && carved.hit.is_none() {
            ground.m = self.raised_shore_bed(at.kind, at.dir, bed);
            carved.h = ground.m;
        } else {
            ground.m = bed;
            carved.h = carved.h.min(ground.m);
        }
    }

    /// Surveyed land the DEM reads as sea floor (a barrier island a cell wide): stood above
    /// the sea, or the sea's surface cuts its edges into teeth along the mesh. Far `inland` a
    /// deep hollow is no sea floor: it keeps the DEM's ground (the Dead Sea's valley).
    fn surveyed_land(
        &self,
        at: &TexelAt,
        surveyed: bool,
        inland: bool,
        carved: &mut Carved,
        ground: &mut Ground,
    ) {
        let mut floor = SURVEYED_LAND_FLOOR_M;
        if at.h0 < 0.0
            && !surveyed
            && !ice_holds_land(at.h0, carved.coarse.ice)
            && let Some(coast) = timefly_core::hydrology::coastmask::surveyed_coast(
                at.dir,
                2.0 * SURVEY_RAMP_M,
                at.year,
            )
        {
            let raised = raised_beach_height(coast.margin_m, floor).max(0.001);
            let raised = timefly_core::hydrology::coastmask::harbours::low_land_m(at.dir, raised);
            let raised = timefly_core::hydrology::coastmask::lost_land_m(at.dir, raised, at.year);
            floor = raised;
            // Continue the sea plane beneath the beach. Dry vertices otherwise
            // pull the water triangles below the rising ground at oblique shores.
            ground.beach = coast.margin_m < SURVEY_RAMP_M;
        }
        if inland {
            floor = inland_floor_m(floor, at.h0, ground.m);
        }
        ground.m = ground.m.max(floor);
        // A river's dish (a small river's lies on texels outside its own width) is carved
        // again into the raised ground. Raised whole, it buried a stream held at the
        // sea's level under the floor: its water never drew and only its wet bank
        // showed, a dark band half a kilometre wide (New Orleans at 100 years ago,
        // 2026-12-08). A mapped channel's bed hid its river from far off, where the
        // ground is drawn without the channel's own cut (New Orleans, 2026-12-30).
        let hit = carved.hit.is_some_and(|r| r.fade > 0.0);
        let dish = self.rivers[at.kind.index()]
            .as_ref()
            .map(|rivers| rivers.texel(at.dir, ground.m, at.texel_m))
            .filter(|t| hit || t.channel)
            .map(|t| t.h_m);
        carved.h = match dish {
            Some(h) if h.is_finite() => h,
            _ => carved.h.max(floor),
        };
    }
    /// The detail at a texel. Detail is seeded per lattice key (a plate's fixed frame, or the
    /// era-fixed key), so two keys give independent noise: where the cell's four taps carry
    /// different keys (a plate boundary, a footprint crack), each key's detail is weighted by
    /// its taps' bilinear weights, so detail crossfades over one lattice cell instead of
    /// stepping by hundreds of metres along the boundary (the 10 Ma Task 8 shot's straight dark
    /// lines). Cells with one key take that key's detail alone.
    fn blended_detail_m(&self, dir: RenderDir, coarse: &Coarse, slope: f64, octaves: u32) -> f64 {
        let detail = |kind| {
            let key = self.field.lattice_key(dir, kind);
            self.detail
                .detail_m(&key, coarse.elevation_m, slope, octaves)
        };
        let first = coarse.taps[0].0;
        if octaves == 0 || coarse.taps.iter().all(|&(k, _)| k == first) {
            return detail(coarse.kind);
        }
        let mut kinds: Vec<(KeyKind, f64)> = Vec::with_capacity(4);
        for &(k, w) in &coarse.taps {
            match kinds.iter_mut().find(|(kk, _)| *kk == k) {
                Some((_, total)) => *total += w,
                None => kinds.push((k, w)),
            }
        }
        let total: f64 = kinds.iter().map(|&(_, w)| w).sum();
        if total <= 0.0 {
            return detail(coarse.kind);
        }
        kinds
            .iter()
            .filter(|&&(_, w)| w > 0.0)
            .map(|&(k, w)| w * detail(k))
            .sum::<f64>()
            / total
    }
}

/// A two-pass chamfer distance transform (weights 1 and √2) over the apron's coarse land mask
/// (`mask`: 0 at sea, infinity on land): each land texel's distance (km) to the nearest sea
/// texel; 0 at sea; [`COAST_UNKNOWN_KM`] everywhere if the apron holds no sea.
///
/// Known limitation, accepted for M2 (ruling R9): the distance comes from each region's own
/// apron window, so the deep-era zonal biome near a threshold can differ between overlapping
/// regions. Heights and every other surface byte are window-independent.
fn chamfer_km(mut d: Vec<f32>, res: u32) -> Vec<f32> {
    let n = res as usize;
    let diag = std::f32::consts::SQRT_2;
    let at = |d: &[f32], r: isize, c: isize| -> f32 {
        if r < 0 || c < 0 || r >= n as isize || c >= n as isize {
            f32::INFINITY
        } else {
            d[r as usize * n + c as usize]
        }
    };
    for r in 0..n as isize {
        for c in 0..n as isize {
            let best = at(&d, r, c)
                .min(at(&d, r - 1, c - 1) + diag)
                .min(at(&d, r - 1, c) + 1.0)
                .min(at(&d, r - 1, c + 1) + diag)
                .min(at(&d, r, c - 1) + 1.0);
            d[r as usize * n + c as usize] = best;
        }
    }
    for r in (0..n as isize).rev() {
        for c in (0..n as isize).rev() {
            let best = at(&d, r, c)
                .min(at(&d, r + 1, c + 1) + diag)
                .min(at(&d, r + 1, c) + 1.0)
                .min(at(&d, r + 1, c - 1) + diag)
                .min(at(&d, r, c + 1) + 1.0);
            d[r as usize * n + c as usize] = best;
        }
    }
    let km_per_texel = (APRON_SIZE_M / f64::from(res - 1) / 1000.0) as f32;
    d.into_iter()
        .map(|t| {
            if t.is_finite() {
                t * km_per_texel
            } else {
                COAST_UNKNOWN_KM
            }
        })
        .collect()
}

/// Applies built-works grading, navigation canals (when supplied), recorded-city footprints and
/// airport grounds to a region grid after the ecology and land-use post-passes, in canonical order.
pub fn finalize_grid(
    grid: &mut RegionGrid,
    canal_courses: Option<&timefly_core::landmarks::canals::Courses>,
) {
    futures_lite::future::block_on(finalize_grid_sliced(grid, canal_courses, &mut ()));
}

/// Applies the same final passes, returning to the frame scheduler between them.
pub async fn finalize_grid_sliced(
    grid: &mut RegionGrid,
    canal_courses: Option<&timefly_core::landmarks::canals::Courses>,
    checkpoint: &mut impl Checkpoint,
) {
    checkpoint.checkpoint().await;
    waterways::grade(grid);
    checkpoint.checkpoint().await;
    surveyed_valleys::grade(grid);
    // Before the landmarks, whose pads are cut from it.
    city_ground::lay(grid, checkpoint).await;
    timefly_core::works::grade(grid, &timefly_core::terrain::drawn::field_wet);
    checkpoint.checkpoint().await;
    if let Some(courses) = canal_courses {
        timefly_core::landmarks::canals::grade(grid, courses);
    }
    harbour_ground::lay(grid, checkpoint).await;
    falls::lay(grid, checkpoint).await;
    if let Some(courses) = canal_courses {
        timefly_core::landmarks::canals::dredge(
            grid,
            courses,
            &timefly_core::terrain::drawn::sounding,
        );
    }
    let beds = timefly_core::landmarks::wrecks::beds(&grid.spec, |p| {
        f64::from(timefly_core::terrain::blended_height_m(grid, p.x, p.y))
    });
    grid.inner.ground_features_mut().extend(beds);
    checkpoint.checkpoint().await;
    let cities = timefly_core::settlement::recorded::shipped_cities();
    timefly_core::settlement::city::lay_sliced(grid, cities, checkpoint).await;
    timefly_core::works::clear_airport_grounds(grid);
    checkpoint.checkpoint().await;
    timefly_core::region::strata::lay(grid);
    timefly_core::settlement::city::level_courts::lay(grid);
    checkpoint.checkpoint().await;
    let survey = survey::project(&grid.spec, grid.inner.size_m, checkpoint).await;
    grid.inner.set_surveyed_land(survey);
}

#[cfg(test)]
mod tests;
