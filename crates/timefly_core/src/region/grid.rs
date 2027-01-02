//! A generated region's data (design spec §5.3–§5.5): the [`RegionGrid`] the generator
//! ([`generate`](super::generate)) writes and everything downstream reads (the drawn surface in
//! [`terrain`](crate::terrain), plant and boulder placement in [`vegetation`](crate::vegetation),
//! the shell's textures), with the byte layouts its texels use.
//!
//! It lives apart from the generator so that readers depend on the data, not on the code that
//! makes it: the generator uses the drawn-surface rules in `terrain`, and `terrain` reads grids.

use std::sync::Arc;

use bevy_math::DVec3;
use half::f16;

use crate::deep_time::YearsBp;
use crate::geo::RenderDir;
use crate::region::frame::RegionFrame;
use crate::region::shore::{SHORE_STEPS, ShoreLevels};
use crate::region::{APRON_RES, REGION_RES};

/// Surface byte 3's top bit: the texel is in the shoreline band (Task 8 tints Barren-era shores
/// with it).
pub const SURFACE_SHORE: u8 = 0x80;
/// Surface byte 3's low 7 bits: the snowline's dryness raise (ruling R27) in steps of
/// [`MAX_SNOWLINE_RAISE_M`] / 127, so the shader paints snow at the same line as the generator.
pub const SURFACE_RAISE_STEPS: u8 = 0x7F;
/// The largest dryness raise either term gives.
pub const MAX_SNOWLINE_RAISE_M: f64 = 1000.0;

/// A dryness raise (m) as surface byte 3's low bits (nearest step, clamped).
pub fn encode_snowline_raise(raise_m: f64) -> u8 {
    let q = (raise_m / MAX_SNOWLINE_RAISE_M * f64::from(SURFACE_RAISE_STEPS)).round();
    if q.is_nan() {
        0
    } else {
        q.clamp(0.0, f64::from(SURFACE_RAISE_STEPS)) as u8
    }
}

/// The dryness raise (m) surface byte 3 holds. Mirrored in `terrain.wesl`'s `texel_surface`.
pub fn decode_snowline_raise(byte: u8) -> f64 {
    f64::from(byte & SURFACE_RAISE_STEPS) / f64::from(SURFACE_RAISE_STEPS) * MAX_SNOWLINE_RAISE_M
}

/// The ecology bytes' positions in a texel.
pub const ECOLOGY_RIPARIAN: usize = 0;
pub const ECOLOGY_CONTINENT: usize = 1;
pub const ECOLOGY_ROUGHNESS: usize = 2;
pub const ECOLOGY_WATER_FADE: usize = 3;
/// Ecology byte 1 holds the continent (`Continent as u8`) in its low three bits and one of two
/// levels in its high nibble: the mangroves' ([`crate::vegetation::mangroves`], 0..=15), or,
/// where [`ECOLOGY_SHORE`] is set, the sea shore's ground ([`super::shore`]: rock in the top two
/// bits, shingle in the next two). No shore is both. The terrain shader reads them
/// (`terrain.wesl`'s `ecology_tints` and `shore_shares`).
pub const ECOLOGY_CONTINENT_MASK: u8 = 0x07;
/// Ecology byte 1's bit for a texel whose high nibble is the shore's ground.
pub const ECOLOGY_SHORE: u8 = 0x08;
/// Where the mangrove level sits in ecology byte 1.
const ECOLOGY_MANGROVE_SHIFT: u8 = 4;
/// Where the shore's shares of rock and of shingle sit in it.
const ECOLOGY_ROCK_SHIFT: u8 = 6;
const ECOLOGY_SHINGLE_SHIFT: u8 = 4;

/// Ecology byte 1 of a texel with continent code `continent` and mangrove level `mangrove`
/// (clamped to 15).
pub fn encode_continent_mangrove(continent: u8, mangrove: u8) -> u8 {
    debug_assert!(continent <= ECOLOGY_CONTINENT_MASK, "continent {continent}");
    (continent & ECOLOGY_CONTINENT_MASK) | (mangrove.min(15) << ECOLOGY_MANGROVE_SHIFT)
}

/// Ecology byte 1 of a texel of the sea's shore with continent code `continent`.
pub fn encode_continent_shore(continent: u8, shore: ShoreLevels) -> u8 {
    debug_assert!(continent <= ECOLOGY_CONTINENT_MASK, "continent {continent}");
    (continent & ECOLOGY_CONTINENT_MASK)
        | ECOLOGY_SHORE
        | (shore.rock.min(SHORE_STEPS) << ECOLOGY_ROCK_SHIFT)
        | (shore.shingle.min(SHORE_STEPS) << ECOLOGY_SHINGLE_SHIFT)
}

/// The continent code ecology byte 1 holds.
pub fn ecology_continent(byte: u8) -> u8 {
    byte & ECOLOGY_CONTINENT_MASK
}

/// The share of the ground under mangroves (0..1) ecology byte 1 holds.
pub fn ecology_mangrove(byte: u8) -> f32 {
    if byte & ECOLOGY_SHORE != 0 {
        return 0.0;
    }
    f32::from(byte >> ECOLOGY_MANGROVE_SHIFT) / 15.0
}

/// The shore's ground ecology byte 1 holds, if it holds one.
pub fn ecology_shore(byte: u8) -> Option<ShoreLevels> {
    (byte & ECOLOGY_SHORE != 0).then_some(ShoreLevels {
        rock: byte >> ECOLOGY_ROCK_SHIFT,
        shingle: byte >> ECOLOGY_SHINGLE_SHIFT & SHORE_STEPS,
    })
}

/// The land-use bytes' positions in a texel (M5 Task 9): each share as `round(share × 254)`,
/// [`LANDUSE_UNKNOWN`] where HYDE gives no value, the step isn't loaded or the age is older than
/// HYDE ([`landuse`](crate::landuse)).
pub const LANDUSE_CROPLAND: usize = 0;
pub const LANDUSE_PASTURE: usize = 1;
pub const LANDUSE_BUILT: usize = 2;
/// Cropland, pasture and built-up together, at most the full scale.
pub const LANDUSE_CLEARING: usize = 3;
/// A land-use texel with nothing known: everything natural.
pub const LANDUSE_NONE: [u8; 4] = [LANDUSE_UNKNOWN; 4];
/// A forest texel with nothing mapped (`Field::forest`): the climate's rules alone
/// (`crate::vegetation::forests`).
pub const FOREST_NONE: [u8; 4] = [0; 4];
/// A land-use byte that is unknown (the land-use grids' own encoding, [`crate::landuse`]).
pub const LANDUSE_UNKNOWN: u8 = 255;
/// A land-use share byte's full scale.
pub const SHARE_SCALE: f32 = 254.0;

/// A share as a land-use byte: scaled to [`SHARE_SCALE`], [`LANDUSE_UNKNOWN`] where unknown.
pub fn encode_landuse_share(v: Option<f32>) -> u8 {
    match v {
        Some(v) if v.is_finite() => (v.clamp(0.0, 1.0) * SHARE_SCALE).round() as u8,
        _ => LANDUSE_UNKNOWN,
    }
}

/// A land-use byte as a share: `None` where unknown.
pub fn decode_landuse_share(byte: u8) -> Option<f32> {
    (byte != LANDUSE_UNKNOWN).then(|| f32::from(byte) / SHARE_SCALE)
}

/// Coarser texels than this (m) are not graded: the globe's own grid, where a runway or a pad is
/// smaller than a texel.
pub const MAX_GRADED_STEP_M: f64 = 320.0;

/// Water levels where a field has no water lie this far below the ground (m).
pub use super::falls_ground::NO_WATER_DROP_M;
/// A river texel's ribbon distance where there is no river (m).
pub const RIBBON_NONE_M: f64 = 1_000.0;
/// A boulder foams when its top is within this of the water's level (m).
pub const FOAM_SITE_DEPTH_M: f32 = 0.5;

/// The river texel of water that is not a river: `[RIBBON_NONE_M, 0, 0, 0]` as f16 bits.
pub const RIVER_NONE: [u16; 4] = [f16::from_f32_const(RIBBON_NONE_M as f32).to_bits(), 0, 0, 0];

/// A boulder in a rapid (inner field only). Every field is a function of the direction and the
/// era's pass, so overlapping regions hold the same boulders where both squares contain them.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Boulder {
    /// Its centre's foot on the channel bed (unit, era frame).
    pub dir: DVec3,
    /// The inner field's carved height at `dir`: the channel bed it rests on.
    pub base_m: f32,
    pub radius_m: f32,
    /// For per-instance variation (hue, shape).
    pub seed: u32,
    /// The fraction of the boulder's height under the water surface:
    /// `clamp((level − base) / (2 × radius), 0, 1)`, for wet-darkening.
    pub wet: f32,
    /// The water level at `dir` (m): the inner field's texel water there.
    pub level_m: f32,
    /// The river's flow at `dir` (m/s), `[east, north]` in `dir`'s own frame, as the river
    /// texel stores it; zero where the water there is not a river.
    pub flow_mps: [f32; 2],
    /// Whether its foam collar is drawn: every foam site where the drawn-water fitting lands it
    /// (the generator's `hold_in_drawn_water`; the collar shader clips its foam at the drawn water, fix round
    /// 5; the region then drops the rocks in its own apron-blend band,
    /// [`region_boulders`](crate::terrain::drawn::region_boulders)).
    pub collar: bool,
    /// Its collar's V wake (radii downstream): the
    /// [`collar_wake_radii`](crate::terrain::drawn::collar_wake_radii) of its flow's speed; 0
    /// without a collar, or for a boil (a rock under the water, whose collar has no V).
    pub wake_radii: f32,
}

impl Boulder {
    /// Its top (m): the bed plus its height.
    pub fn top_m(&self) -> f32 {
        self.base_m + 2.0 * self.radius_m
    }

    /// Its foam site: a boulder standing in the water (its base under the level) whose top is
    /// less than [`FOAM_SITE_DEPTH_M`] under the level, or above it.
    pub fn foam_site(&self) -> Option<FoamSite> {
        (self.base_m < self.level_m && self.top_m() >= self.level_m - FOAM_SITE_DEPTH_M).then_some(
            FoamSite {
                dir: self.dir,
                radius_m: self.radius_m,
                top_m: self.top_m(),
                level_m: self.level_m,
                flow_mps: self.flow_mps,
                seed: self.seed,
            },
        )
    }
}

/// Where the water churns white around a rock at the surface (Task 11c): the shell's foam
/// collars. A function of its boulder, so of the direction and the pass.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FoamSite {
    /// Its boulder's foot (unit, era frame).
    pub dir: DVec3,
    /// Its boulder's radius (m).
    pub radius_m: f32,
    /// Its boulder's top (m).
    pub top_m: f32,
    /// The water level there (m).
    pub level_m: f32,
    /// The flow there (m/s), `[east, north]` in `dir`'s own frame ([`Boulder::flow_mps`]).
    pub flow_mps: [f32; 2],
    pub seed: u32,
}

/// The foam sites of `boulders`, in their order.
pub fn foam_sites(boulders: &[Boulder]) -> impl Iterator<Item = FoamSite> + '_ {
    boulders.iter().filter_map(Boulder::foam_site)
}

/// The f16 bits of a river texel.
pub fn encode_river(
    ribbon_m: f32,
    flow_east_mps: f32,
    flow_north_mps: f32,
    offset_m: f32,
) -> [u16; 4] {
    [ribbon_m, flow_east_mps, flow_north_mps, offset_m].map(|x| f16::from_f32(x).to_bits())
}

/// `[ribbon_m, flow_east_mps, flow_north_mps, offset_m]` from a river texel's bits.
pub fn decode_river(bits: [u16; 4]) -> [f32; 4] {
    bits.map(|b| f16::from_bits(b).to_f32())
}

/// Everything that decides a region: its centre, snapshot, seed and grid resolutions. Sizes are
/// [`REGION_SIZE_M`](super::REGION_SIZE_M) and [`APRON_SIZE_M`](super::APRON_SIZE_M); resolutions below 2 are raised to 2.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RegionSpec {
    /// Centre direction in the era frame.
    pub center: RenderDir,
    /// The snapshot age. The coarse field must be built for the same age
    /// (`snapshot_field(.., snapshot.myr(), ..)`); the generator uses it for the vegetation era
    /// and the era-fixed detail seed.
    pub snapshot: YearsBp,
    pub seed: u32,
    pub inner_res: u32,
    pub apron_res: u32,
    /// The snapshot's sea-level anomaly (m; negative when the sea stood lower):
    /// [`snapshot_sea_level_anomaly_m`](crate::region::coarse::snapshot_sea_level_anomaly_m),
    /// weighted to the bridge endpoint's share in deep brackets that read it, 0 in older ones.
    /// It lowers the snowline in glacial eras (ruling R18, [`snowline_m`](super::biome::snowline_m)); the heights already
    /// carry the sea level through the coarse field.
    pub sea_level_anomaly_m: f64,
}

impl RegionSpec {
    /// A spec at the standard resolutions ([`REGION_RES`], [`APRON_RES`]), with no sea-level
    /// anomaly.
    pub fn new(center: RenderDir, snapshot: YearsBp, seed: u32) -> RegionSpec {
        RegionSpec {
            center,
            snapshot,
            seed,
            inner_res: REGION_RES,
            apron_res: APRON_RES,
            sea_level_anomaly_m: 0.0,
        }
    }

    pub fn frame(&self) -> RegionFrame {
        RegionFrame {
            center: RenderDir(self.center.0.normalize()),
        }
    }
}

/// Clones share a token until a writer requests mutable ground. A key
/// keeps its token alive without retaining the field's large arrays.
#[derive(Clone, Debug, Default)]
pub(crate) struct GroundId(Arc<()>);

impl PartialEq for GroundId {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Process-local cache metadata has no bearing on field equality or encoding.
#[derive(Clone, Debug, Default)]
pub(super) struct GroundRevision {
    id: GroundId,
}

impl PartialEq for GroundRevision {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// One square grid centred on the region, row-major with row 0 at the north edge
/// (`z = −size/2`) and column 0 at the west edge (`x = −size/2`). Each dense
/// layer has `res × res` entries. After [`Self::free_rivers`] only the dense river
/// layer is empty. Its footprint and geometry remain available through [`Self::sampled_river`].
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub(super) revision: GroundRevision,
    pub(super) ground_features: Vec<super::ground_feature::GroundFeature>,
    /// The small level grounds in sloping land ([`super::level_ground`]): the inner field's.
    pub(super) level_ground: super::level_ground::LevelGround,
    /// The rock-layer zones over the field ([`super::strata`]): the inner field's, in eras
    /// drawn from today's terrain; empty elsewhere.
    pub(crate) strata: Vec<super::strata::StrataZone>,
    /// The fine ground along harbour shores ([`super::fine_shore`]): the inner field's; empty
    /// elsewhere.
    pub(crate) shore: super::fine_shore::FineShore,
    /// The surveyed ground at the great waterfalls ([`super::falls_ground`]): the inner field's;
    /// empty elsewhere.
    pub(crate) falls: super::falls_ground::FallsGround,
    /// The rivers' courses where they meet ([`super::river_joins`]): the inner field's; empty
    /// elsewhere.
    pub(crate) river_joins: super::river_joins::RiverJoins,
    pub(crate) res: u32,
    pub size_m: f64,
    /// Effective elevation (m): sea level is 0. Carved by the rivers where there are any.
    pub(super) elevation_m: Vec<f32>,
    /// `[biome class, vegetation era, ice × 255, shore flag]`.
    pub(crate) volcanic: Vec<super::volcano::VolcanicSurface>,
    pub(crate) surface: Vec<[u8; 4]>,
    /// `[riparian, continent, roughness, water fade]` ([`ecology`]): the continent from texel
    /// time, the rest from the ecology post-pass (zero until it runs).
    pub(crate) ecology: Vec<[u8; 4]>,
    /// `[cropland, pasture, built, clearing]` (M5 Task 9; `timefly_worldgen::generate::landuse::encode_landuse`): [`LANDUSE_NONE`]
    /// until a `timefly_worldgen::generate::landuse::LandUsePass` writes what is
    /// known.
    pub(crate) landuse: Vec<[u8; 4]>,
    /// `[tree cover, needleleaved share, deciduous share, flags]` from the forest maps
    /// ([`crate::vegetation::forests::texel`]): [`FOREST_NONE`]
    /// where nothing is mapped.
    pub(crate) forest: Vec<[u8; 4]>,
    pub(crate) surveyed_land: crate::region::land_cover::Survey,
    /// The water surface (m): sea level 0, a lake's level or a river's surface; where there is
    /// no water, [`NO_WATER_DROP_M`] below the ground ([`water`]'s rule).
    pub(super) water_level_m: Vec<f32>,
    /// f16 bits of `[ribbon_m, flow_east_mps, flow_north_mps, offset_m]` where the water is a
    /// river, [`RIVER_NONE`] elsewhere ([`water`]'s encoding).
    pub(super) river: Vec<[u16; 4]>,
    /// One bit per texel, set on a river texel: kept by [`free_rivers`](Self::free_rivers)
    /// when it drops `river`, so readers still tell rivers from standing water
    /// ([`is_river`](Self::is_river)). Empty until then.
    pub(super) river_mask: Vec<u64>,
    /// First packed river in each mask word.
    pub(super) river_starts: Vec<u32>,
    /// Ribbon and offset bits for the set bits of the mask, in texel order.
    pub(super) river_geometry: Vec<[u16; 2]>,
}

impl Field {
    pub(crate) fn ground_id(&self) -> GroundId {
        self.revision.id.clone()
    }

    fn changing_ground(&mut self) {
        // No allocation while generating a field with no observers.
        Arc::make_mut(&mut self.revision.id.0);
    }

    /// A field with no water: every water level [`NO_WATER_DROP_M`] below the ground, no river,
    /// zero ecology bytes (the post-pass not run, the continent unknown) and no land use.
    pub fn dry(res: u32, size_m: f64, elevation_m: Vec<f32>, surface: Vec<[u8; 4]>) -> Field {
        let water_level_m = elevation_m
            .iter()
            .map(|&h| h - NO_WATER_DROP_M as f32)
            .collect();
        let river = vec![RIVER_NONE; elevation_m.len()];
        let ecology = vec![[0; 4]; elevation_m.len()];
        let landuse = vec![LANDUSE_NONE; elevation_m.len()];
        let forest = vec![FOREST_NONE; elevation_m.len()];
        let field = Field {
            revision: Default::default(),
            ground_features: Default::default(),
            level_ground: Default::default(),
            strata: Vec::new(),
            shore: Default::default(),
            falls: Default::default(),
            river_joins: Default::default(),
            volcanic: vec![Default::default(); elevation_m.len()],
            res,
            size_m,
            elevation_m,
            surface,
            ecology,
            landuse,
            forest,
            water_level_m,
            river,
            river_mask: Vec::new(),
            river_starts: Vec::new(),
            river_geometry: Vec::new(),
            surveyed_land: Default::default(),
        };
        field.validate_shape().expect("invalid dry field");
        field
    }

    pub fn res(&self) -> u32 {
        self.res
    }
    /// The rock-layer zones over the field ([`super::strata`]).
    pub fn strata(&self) -> &[super::strata::StrataZone] {
        &self.strata
    }
    pub fn strata_mut(&mut self) -> &mut Vec<super::strata::StrataZone> {
        &mut self.strata
    }
    /// The fine ground along harbour shores ([`super::fine_shore`]).
    pub fn shore(&self) -> &super::fine_shore::FineShore {
        &self.shore
    }
    pub fn set_shore(&mut self, shore: super::fine_shore::FineShore) {
        self.changing_ground();
        self.shore = shore;
    }
    /// The surveyed ground at the great waterfalls ([`super::falls_ground`]).
    pub fn falls(&self) -> &super::falls_ground::FallsGround {
        &self.falls
    }
    pub fn set_falls(&mut self, falls: super::falls_ground::FallsGround) {
        self.changing_ground();
        self.falls = falls;
    }
    /// The rivers' courses where they meet ([`super::river_joins`]).
    pub fn river_joins(&self) -> &super::river_joins::RiverJoins {
        &self.river_joins
    }
    pub fn set_river_joins(&mut self, joins: super::river_joins::RiverJoins) {
        self.changing_ground();
        self.river_joins = joins;
    }
    /// Draws river `river` at texel `i` in place of the generator's own: where rivers meet, the
    /// texel's water counts from now on, not their courses there.
    pub fn redraw_river(&mut self, i: usize, river: [u16; 4]) {
        self.river_mut()[i] = river;
        let (i, n) = (i as u32, self.res);
        self.river_joins.yield_texel(i % n, i / n);
    }
    /// An empty field of `res × res` texels, `size_m` across, for a generator to fill with
    /// [`Field::append_rows`]: room for its rows, land use unset, `ground_features` recorded.
    pub fn for_rows(
        res: u32,
        size_m: f64,
        ground_features: Vec<super::ground_feature::GroundFeature>,
    ) -> Field {
        let total = res as usize * res as usize;
        Field {
            revision: Default::default(),
            ground_features,
            level_ground: Default::default(),
            strata: Vec::new(),
            shore: Default::default(),
            falls: Default::default(),
            river_joins: Default::default(),
            res,
            size_m,
            elevation_m: Vec::with_capacity(total),
            volcanic: Vec::with_capacity(total),
            surface: Vec::with_capacity(total),
            ecology: Vec::with_capacity(total),
            landuse: vec![LANDUSE_NONE; total],
            forest: Vec::with_capacity(total),
            water_level_m: Vec::with_capacity(total),
            river: Vec::with_capacity(total),
            river_mask: Vec::new(),
            river_starts: Vec::new(),
            river_geometry: Vec::new(),
            surveyed_land: Default::default(),
        }
    }
    /// Appends rows a generator built (texel time), unchecked: the caller validates the whole
    /// field's shape once its rows are in.
    pub fn append_rows(&mut self, rows: FieldRows) {
        self.changing_ground();
        self.elevation_m.extend(rows.elevation_m);
        self.surface.extend(rows.surface);
        self.volcanic.extend(rows.volcanic);
        self.ecology.extend(rows.ecology);
        self.water_level_m.extend(rows.water_level_m);
        self.river.extend(rows.river);
        self.forest.extend(rows.forest);
    }
    /// Appends a single texel directly into the field's backing arrays without an intermediate
    /// [`FieldRows`] buffer. Call [`Field::mark_rows_written`] once per batch and validate shape
    /// after all rows are in.
    #[allow(clippy::too_many_arguments)]
    pub fn push_texel(
        &mut self,
        elevation_m: f32,
        surface: [u8; 4],
        volcanic: super::volcano::VolcanicSurface,
        ecology: [u8; 4],
        water_level_m: f32,
        river: [u16; 4],
        forest: [u8; 4],
    ) {
        self.elevation_m.push(elevation_m);
        self.surface.push(surface);
        self.volcanic.push(volcanic);
        self.ecology.push(ecology);
        self.water_level_m.push(water_level_m);
        self.river.push(river);
        self.forest.push(forest);
    }
    /// Records that direct texel writes modified the ground.
    pub fn mark_rows_written(&mut self) {
        self.changing_ground();
    }
    /// The region's ground features, for the generator's passes that record them.
    pub fn ground_features_mut(&mut self) -> &mut Vec<super::ground_feature::GroundFeature> {
        self.changing_ground();
        &mut self.ground_features
    }
    /// The small level grounds in sloping land ([`super::level_ground`]).
    pub fn level_ground(&self) -> &super::level_ground::LevelGround {
        &self.level_ground
    }
    pub fn set_level_ground(&mut self, level: super::level_ground::LevelGround) {
        self.changing_ground();
        self.level_ground = level;
    }
    /// The surveyed land cover projected onto the field.
    pub fn set_surveyed_land(&mut self, survey: crate::region::land_cover::Survey) {
        self.surveyed_land = survey;
    }
    pub fn elevation_m(&self) -> &[f32] {
        &self.elevation_m
    }
    pub fn elevation_m_mut(&mut self) -> &mut [f32] {
        self.changing_ground();
        &mut self.elevation_m
    }
    pub fn volcanic(&self) -> &[super::volcano::VolcanicSurface] {
        &self.volcanic
    }
    pub fn surface(&self) -> &[[u8; 4]] {
        &self.surface
    }
    pub fn surface_mut(&mut self) -> &mut [[u8; 4]] {
        &mut self.surface
    }
    pub fn ecology(&self) -> &[[u8; 4]] {
        &self.ecology
    }
    pub fn ecology_mut(&mut self) -> &mut [[u8; 4]] {
        &mut self.ecology
    }
    pub fn landuse(&self) -> &[[u8; 4]] {
        &self.landuse
    }
    pub fn landuse_mut(&mut self) -> &mut [[u8; 4]] {
        &mut self.landuse
    }
    pub fn forest(&self) -> &[[u8; 4]] {
        &self.forest
    }
    pub fn forest_mut(&mut self) -> &mut [[u8; 4]] {
        &mut self.forest
    }
    pub fn water_level_m(&self) -> &[f32] {
        &self.water_level_m
    }
    pub fn water_level_m_mut(&mut self) -> &mut [f32] {
        self.changing_ground();
        &mut self.water_level_m
    }
    pub fn river(&self) -> &[[u16; 4]] {
        &self.river
    }
    pub fn river_mut(&mut self) -> &mut [[u16; 4]] {
        self.changing_ground();
        &mut self.river
    }

    // Dense terrain layers always contain res² texels. After upload only the dense
    // river layer is released. Its mask then indexes packed geometry through prefix counts.
    pub fn validate_shape(&self) -> Result<(), &'static str> {
        let n = (self.res as usize)
            .checked_mul(self.res as usize)
            .ok_or("field size overflow")?;
        if self.res < 2
            || [
                self.elevation_m.len(),
                self.volcanic.len(),
                self.surface.len(),
                self.ecology.len(),
                self.landuse.len(),
                self.forest.len(),
                self.water_level_m.len(),
            ]
            .iter()
            .any(|&len| len != n)
        {
            return Err("invalid field dimensions or layer length");
        }
        if !self.river.is_empty() {
            return if self.river.len() == n
                && self.river_mask.is_empty()
                && self.river_starts.is_empty()
                && self.river_geometry.is_empty()
            {
                Ok(())
            } else {
                Err("invalid dense river layers")
            };
        }
        let words = n.div_ceil(64);
        if self.river_mask.len() != words || self.river_starts.len() != words {
            return Err("invalid compact river mask length");
        }
        let mut count = 0usize;
        for (&mask, &start) in self.river_mask.iter().zip(&self.river_starts) {
            if start as usize != count {
                return Err("invalid compact river prefix");
            }
            count += mask.count_ones() as usize;
        }
        if count != self.river_geometry.len()
            || (!n.is_multiple_of(64) && self.river_mask[words - 1] >> (n % 64) != 0)
        {
            return Err("invalid compact river geometry");
        }
        Ok(())
    }

    pub fn spacing_m(&self) -> f64 {
        self.size_m / f64::from(self.res - 1)
    }

    /// Drops the river texels (8 B a texel) once the shell has them on the GPU, keeping the packed footprint
    /// for CPU water sampling. Readers then see [`RIVER_NONE`] everywhere
    /// ([`river_at`](Self::river_at)); the levels, and the fly's floor, are unchanged.
    pub fn free_rivers(&mut self) {
        if self.river.is_empty() {
            return;
        }
        let mut mask = vec![0u64; self.river.len().div_ceil(64)];
        let mut count = 0;
        self.river_starts = Vec::with_capacity(mask.len());
        for (word, texels) in mask.iter_mut().zip(self.river.chunks(64)) {
            self.river_starts.push(count);
            for (bit, r) in texels.iter().enumerate() {
                if r[0] != RIVER_NONE[0] || r[3] != RIVER_NONE[3] {
                    *word |= 1 << bit;
                }
            }
            count += word.count_ones();
        }
        self.river_geometry = Vec::with_capacity(count as usize);
        for (word, texels) in mask.iter().zip(self.river.chunks(64)) {
            let mut bits = *word;
            while bits != 0 {
                let r = texels[bits.trailing_zeros() as usize];
                self.river_geometry.push([r[0], r[3]]);
                bits &= bits - 1;
            }
        }
        self.river_mask = mask;
        self.river = Vec::new();
        self.validate_shape().expect("invalid compacted field");
    }

    /// Whether texel `i` is a river texel: its ribbon or offset bits are not [`RIVER_NONE`]'s
    /// (the flow is not looked at, as the water texture's word 2 holds only those two). Read
    /// from the mask once the river texels are freed.
    pub fn is_river(&self, i: usize) -> bool {
        match self.river.get(i) {
            Some(r) => r[0] != RIVER_NONE[0] || r[3] != RIVER_NONE[3],
            None => self
                .river_mask
                .get(i / 64)
                .is_some_and(|w| w >> (i % 64) & 1 == 1),
        }
    }

    /// Texel `i`'s river bits: [`RIVER_NONE`] once [`free_rivers`](Self::free_rivers) ran.
    pub fn river_at(&self, i: usize) -> [u16; 4] {
        self.river.get(i).copied().unwrap_or(RIVER_NONE)
    }

    /// Water geometry for CPU sampling, with flow discarded after upload.
    pub fn sampled_river(&self, i: usize) -> [u16; 4] {
        if let Some(r) = self.river.get(i) {
            return *r;
        }
        if !self.is_river(i) {
            return RIVER_NONE;
        }
        let word = i / 64;
        let below = (1u64 << (i % 64)) - 1;
        let rank = (self.river_mask[word] & below).count_ones();
        let [ribbon, offset] = self.river_geometry[(self.river_starts[word] + rank) as usize];
        [ribbon, 0, 0, offset]
    }

    /// Local `(x, z)` metres of a texel.
    pub fn local_of(&self, row: u32, col: u32) -> (f64, f64) {
        local_of(self.res, self.size_m, row, col)
    }

    /// Bilinear height at local `(x, z)` metres, or `None` outside the field.
    pub fn height_at(&self, x_m: f64, z_m: f64) -> Option<f32> {
        let last = f64::from(self.res - 1);
        let u = (x_m + self.size_m / 2.0) / self.spacing_m();
        let v = (z_m + self.size_m / 2.0) / self.spacing_m();
        if !(0.0..=last).contains(&u) || !(0.0..=last).contains(&v) {
            return None;
        }
        let (c0, r0) = (u.floor().min(last - 1.0), v.floor().min(last - 1.0));
        let (fu, fv) = ((u - c0) as f32, (v - r0) as f32);
        let (c0, r0) = (c0 as usize, r0 as usize);
        let n = self.res as usize;
        let h = |r: usize, c: usize| self.elevation_m[r * n + c];
        let top = h(r0, c0) + (h(r0, c0 + 1) - h(r0, c0)) * fu;
        let bottom = h(r0 + 1, c0) + (h(r0 + 1, c0 + 1) - h(r0 + 1, c0)) * fu;
        Some(top + (bottom - top) * fv)
    }
}

pub fn local_of(res: u32, size_m: f64, row: u32, col: u32) -> (f64, f64) {
    let step = size_m / f64::from(res - 1);
    (
        -size_m / 2.0 + f64::from(col) * step,
        -size_m / 2.0 + f64::from(row) * step,
    )
}

/// A generated region: the 300 km inner field and the 2,400 km apron around it.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionGrid {
    pub spec: RegionSpec,
    pub inner: Field,
    pub apron: Field,
    /// The boulders in the inner field's rapids.
    pub boulders: Vec<Boulder>,
}

impl RegionGrid {
    pub fn volcanic_at(&self, x: f64, z: f64) -> super::volcano::VolcanicSurface {
        let field = if x.abs().max(z.abs()) <= self.inner.size_m * 0.5 {
            &self.inner
        } else {
            &self.apron
        };
        let last = f64::from(field.res - 1);
        let index = |m: f64| ((m / field.size_m + 0.5) * last).round().clamp(0., last) as usize;
        field.volcanic[index(z) * field.res as usize + index(x)]
    }

    pub fn surveyed_land(&self) -> &crate::region::land_cover::Survey {
        &self.inner.surveyed_land
    }

    pub fn ground_features(&self) -> &[super::ground_feature::GroundFeature] {
        &self.inner.ground_features
    }
    /// Keep only the craters `keep` passes: for tools that read the ground some of them raise,
    /// without them (`tools/bakers/fit_hills.py`'s base dumps, `real_bake_region`'s
    /// `hill_base_dump`).
    pub fn retain_ground_features(
        &mut self,
        keep: impl FnMut(&super::ground_feature::GroundFeature) -> bool,
    ) {
        self.inner.ground_features_mut().retain(keep);
    }
    /// The bytes its fields and boulders hold, by capacity.
    pub fn bytes(&self) -> usize {
        [&self.inner, &self.apron]
            .iter()
            .map(|f| {
                f.ground_features.capacity()
                    * std::mem::size_of::<super::ground_feature::GroundFeature>()
                    + f.level_ground.bytes()
                    + f.strata
                        .iter()
                        .map(|z| z.datum_m.capacity() * 4)
                        .sum::<usize>()
                    + f.shore.bytes()
                    + f.falls.bytes()
                    + f.river_joins.bytes()
                    + f.elevation_m.capacity() * 4
                    + f.volcanic.capacity()
                    + f.surface.capacity() * 4
                    + f.ecology.capacity() * 4
                    + f.landuse.capacity() * 4
                    + f.forest.capacity() * 4
                    + std::mem::size_of_val(f.surveyed_land.rows())
                    + f.water_level_m.capacity() * 4
                    + f.river.capacity() * 8
                    + f.river_mask.capacity() * 8
                    + f.river_starts.capacity() * 4
                    + f.river_geometry.capacity() * 4
            })
            .sum::<usize>()
            + self.boulders.capacity() * std::mem::size_of::<Boulder>()
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Inner,
    Apron,
}

impl FieldKind {
    pub fn index(self) -> usize {
        match self {
            FieldKind::Inner => 0,
            FieldKind::Apron => 1,
        }
    }
}

/// A block of consecutive rows of one field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldRows {
    pub elevation_m: Vec<f32>,
    pub surface: Vec<[u8; 4]>,
    pub volcanic: Vec<super::volcano::VolcanicSurface>,
    /// The ecology bytes as texel time sets them: the continent only.
    pub ecology: Vec<[u8; 4]>,
    pub water_level_m: Vec<f32>,
    pub river: Vec<[u16; 4]>,
    /// The forest bytes ([`Field::forest`]).
    pub forest: Vec<[u8; 4]>,
}

impl FieldRows {
    /// The bytes its rows hold, by capacity.
    pub fn bytes(&self) -> usize {
        self.elevation_m.capacity() * 4
            + self.volcanic.capacity()
            + self.surface.capacity() * 4
            + self.ecology.capacity() * 4
            + self.water_level_m.capacity() * 4
            + self.river.capacity() * 8
            + self.forest.capacity() * 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "invalid dry field")]
    fn dry_field_rejects_misaligned_surface() {
        Field::dry(2, 100.0, vec![0.0; 4], vec![[0; 4]; 3]);
    }

    #[test]
    fn river_compaction_preserves_samples_and_rejects_invalid_indices() {
        let mut f = Field::dry(9, 80.0, vec![4.0; 81], vec![[0; 4]; 81]);
        let texel = encode_river(3.0, 1.0, 0.0, -2.0);
        for i in [0, 63, 64, 80] {
            f.river[i] = texel;
            f.water_level_m[i] = 5.0;
        }
        let before = f.clone();
        f.free_rivers();
        f.free_rivers();
        for i in 0..81 {
            assert_eq!(before.is_river(i), f.is_river(i));
            let r = before.sampled_river(i);
            let g = f.sampled_river(i);
            assert_eq!([r[0], r[3]], [g[0], g[3]]);
            assert_eq!(f.water_level_m()[i], before.water_level_m()[i]);
        }
        f.river_starts[1] += 1;
        assert!(f.validate_shape().is_err());
        f.river_starts[1] -= 1;
        f.river_mask[1] |= 1 << 17; // Past the last texel.
        f.river_geometry.push([texel[0], texel[3]]);
        assert!(f.validate_shape().is_err());
        f.river_mask[1] &= !(1 << 17);
        assert!(f.validate_shape().is_err());
    }
}
