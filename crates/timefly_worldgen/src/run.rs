//! A region's whole run from owned inputs ([`GenInputs`]): the coarse field, the prep, the rows,
//! the ecology and land-use passes, the city footprints and the finishing grades, in one async
//! function ([`run_region`]) that yields at every [`Checkpoint`].
//!
//! The shell drives it in time-boxed slices on the web's main thread, and the web's generation
//! worker drives it at full speed on its own core; both get the same grid, because they run this
//! one function on the same inputs. Native generation spreads the fill and the rows across a
//! thread pool and reuses the pieces here ([`PostPass`], [`PrepTimes`], [`row_blocks`]).
//!
//! Core keeps no clock: the caller passes one that reads milliseconds from any fixed origin, so
//! the stage times work on every target.

use std::ops::Range;
use std::sync::Arc;

use crate::generate::ecology::EcologyPass;
use crate::generate::landuse::LandUsePass;
use crate::generate::{
    Field, FieldKind, PrepStage, RegionGenerator, RegionGrid, RegionPrep, RegionSpec,
    river_tile_margin_m,
};
use timefly_core::formats::Grid;
use timefly_core::geodynamics::CrustModel;
use timefly_core::hydrology::climate::RegionClimate;
use timefly_core::hydrology::params::MAX_BOULDERS;
use timefly_core::hydrology::{EraHydrology, LatticeSizes, hydro_lattice_for};
use timefly_core::landmarks::canals;
use timefly_core::landuse::LandUseSteps;
use timefly_core::region::coarse::{
    CoarseField, FieldError, SnapshotField, frames_needed, snapshot_field,
};
use timefly_core::region::grid_codec::{GridDecodeError, Reader, Writer};
use timefly_core::region::tiles::{TILE_MARGIN_M, TileSet};
use timefly_core::surface::Timeline;
use timefly_core::work::{Checkpoint, Doing, Step};

/// Lattice units per [`RegionPrep::step`] in a time-boxed slice. The largest measured step is
/// about 0.45 ms on an M4 (Task 4). A lake's flood and a headwater's grid count a unit a node, so
/// they stop between steps too.
pub const WEB_PREP_STEP: u32 = 256;
/// Rows of the ecology post-pass per step in a time-boxed slice (M4 Task 3): a strip of the
/// chamfer's sweeps or of the bytes, a few integer or float operations a texel (and, at a wide
/// river's texels, a line of them across it), against a
/// generated row's full texel sampling, so a strip costs no more than the one-row steps the
/// rows already take.
pub const WEB_ECOLOGY_ROWS: u32 = 16;
/// Rows of the land-use pass per step in a time-boxed slice (M5 Task 9): each texel samples two
/// steps' four channels bilinearly, a few dozen operations, so a strip of 8 rows costs about a
/// generated row.
pub const WEB_LANDUSE_ROWS: u32 = 8;

/// Everything a run needs, owned.
#[derive(Clone)]
pub struct GenInputs {
    pub spec: RegionSpec,
    pub timeline: Arc<Timeline>,
    pub crust: Arc<CrustModel>,
    /// The cached tiles of the region's needed set, and the overview.
    pub tiles: TileSet,
    /// Timeline frame `i`'s CPU grid at index `i`, for every frame
    /// [`frames_needed`] lists; other entries may be `None`.
    pub frames: Vec<Option<Arc<Grid>>>,
    /// Some needed tile is missing (`tiles.missing(&needed)` is not empty).
    pub fallback: bool,
    /// The era's continental pass, or `None` when it is disabled or failed. The generator
    /// refines its rivers and lakes on the region's terrain (`RegionPrep::new`'s `hydro`); with
    /// `None` the region has M3's heights and only the sea for water.
    pub hydro: Option<Arc<EraHydrology>>,
    /// The climate grids the region's biome reads (M4 Task 4): `None` at the present, beyond
    /// [`CLIMATE_MAX_KA`](timefly_core::hydrology::params::CLIMATE_MAX_KA) or when the climate is
    /// unavailable, and then the biome is today's Köppen or zonal one.
    pub climate: Option<RegionClimate>,
    /// The land-use steps the region's age reads (M5 Task 8), loaded; `None` where nothing is
    /// known (no data, a failed step, older than HYDE), and then the region stays natural.
    pub landuse: Option<Arc<LandUseSteps>>,
}

impl GenInputs {
    /// The region's coarse field from its inputs.
    pub fn field(&self) -> Result<SnapshotField<'_>, GenError> {
        field(
            &self.spec,
            &self.timeline,
            &self.crust,
            &self.tiles,
            &self.frames,
            self.fallback,
        )
    }
}

/// Why a region could not be generated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenError {
    /// Timeline frame `frame`, which the snapshot reads, is not loaded.
    MissingFrame(usize),
    Cancelled,
    Field(FieldError),
}

impl std::fmt::Display for GenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenError::MissingFrame(i) => write!(f, "timeline frame {i} is not loaded"),
            GenError::Cancelled => f.write_str("region generation cancelled"),
            GenError::Field(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for GenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            GenError::Field(e) => Some(e),
            GenError::MissingFrame(_) | GenError::Cancelled => None,
        }
    }
}

/// How long a region's prep spent in each of its stages ([`PrepStage::ALL`]), summed over its
/// steps: the time inside [`RegionPrep::step`] only, so a time-boxed run's yields between
/// frames don't count. A step works in one stage only, so each step's time is that stage's.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PrepTimes {
    ms: [f64; PrepStage::ALL.len()],
    pub ecology_ms: f64,
    pub land_use_ms: f64,
    pub grid_bytes: usize,
    pub slice_overruns: u32,
}

impl PrepTimes {
    /// Runs one prep step of `budget` units, timed by `clock` (milliseconds); true once the
    /// prep is complete.
    pub fn step<F: CoarseField>(
        &mut self,
        prep: &mut RegionPrep<'_, F>,
        budget: u32,
        clock: &impl Fn() -> f64,
    ) -> bool {
        let stage = prep.stage();
        let started = clock();
        let done = prep.step(budget);
        self.add_ms(stage, clock() - started);
        done
    }

    /// Adds `spent` to `stage` (nothing for [`PrepStage::Done`]).
    pub fn add(&mut self, stage: PrepStage, spent: std::time::Duration) {
        self.add_ms(stage, spent.as_secs_f64() * 1e3);
    }

    /// Adds `ms` milliseconds to `stage` (nothing for [`PrepStage::Done`]).
    pub fn add_ms(&mut self, stage: PrepStage, ms: f64) {
        if let Some(i) = stage.index() {
            self.ms[i] += ms;
        }
    }

    /// The milliseconds spent in `stage`.
    pub fn ms(&self, stage: PrepStage) -> f64 {
        stage.index().map_or(0.0, |i| self.ms[i])
    }

    /// The milliseconds spent in every stage.
    pub fn total_ms(&self) -> f64 {
        self.ms.iter().sum()
    }

    pub(crate) fn write(&self, w: &mut Writer) {
        w.len(self.ms.len());
        for ms in self.ms {
            w.f64(ms);
        }
        w.f64(self.ecology_ms);
        w.f64(self.land_use_ms);
        w.u64(self.grid_bytes as u64);
        w.u32(self.slice_overruns);
    }

    pub(crate) fn read(r: &mut Reader) -> Result<PrepTimes, GridDecodeError> {
        let mut times = PrepTimes::default();
        if r.len(8)? != times.ms.len() {
            return Err(GridDecodeError::Invalid("prep stage count"));
        }
        for ms in &mut times.ms {
            *ms = r.f64()?;
        }
        times.ecology_ms = r.f64()?;
        times.land_use_ms = r.f64()?;
        times.grid_bytes =
            usize::try_from(r.u64()?).map_err(|_| GridDecodeError::Invalid("grid bytes"))?;
        times.slice_overruns = r.u32()?;
        Ok(times)
    }
}

/// `plan 12, fill 340, lakes 0, ...` (whole milliseconds, every stage in order).
impl std::fmt::Display for PrepTimes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (k, stage) in PrepStage::ALL.into_iter().enumerate() {
            if k > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{} {:.0}", stage.name(), self.ms(stage))?;
        }
        Ok(())
    }
}

/// The passes after the rows, in order, one strip per [`step`](Self::step): the ecology pass
/// supplies the natural field before the optional historical land-use overlay.
pub enum PostPass {
    Ecology(Box<EcologyPass>),
    LandUse(Box<LandUsePass>),
    Done,
}

impl PostPass {
    /// Over `field`, with the region's `canals` watering the fields beside them.
    pub fn start(field: &Field, canals: &[canals::Piece]) -> Self {
        Self::Ecology(Box::new(EcologyPass::new(field).with_canals(field, canals)))
    }

    /// One strip of the current pass, timed by `clock` into `times`; true once every pass is
    /// done.
    pub fn step(
        &mut self,
        field: &mut Field,
        inputs: &GenInputs,
        times: &mut PrepTimes,
        clock: &impl Fn() -> f64,
    ) -> bool {
        let started = clock();
        match self {
            Self::Ecology(pass) => {
                if pass.step(field, WEB_ECOLOGY_ROWS) {
                    let water = pass.take_farm_water();
                    *self = inputs.landuse.as_deref().map_or(Self::Done, |steps| {
                        Self::LandUse(Box::new(LandUsePass::with_water(
                            &inputs.spec,
                            steps,
                            water,
                        )))
                    });
                }
                times.ecology_ms += clock() - started;
            }
            Self::LandUse(pass) => {
                let steps = inputs
                    .landuse
                    .as_deref()
                    .expect("land-use stage requires steps");
                if pass.step(field, steps, WEB_LANDUSE_ROWS) {
                    *self = Self::Done;
                }
                times.land_use_ms += clock() - started;
            }
            Self::Done => {}
        }
        matches!(self, Self::Done)
    }
}

/// The coarse field of the region `spec` from its inputs; an error names a frame it reads that
/// is not loaded.
pub fn field<'a>(
    spec: &RegionSpec,
    timeline: &Timeline,
    crust: &'a CrustModel,
    tiles: &'a TileSet,
    frames: &'a [Option<Arc<Grid>>],
    fallback: bool,
) -> Result<SnapshotField<'a>, GenError> {
    let age_myr = spec.snapshot.myr();
    for i in frames_needed(timeline, age_myr) {
        if frames.get(i).is_none_or(Option::is_none) {
            return Err(GenError::MissingFrame(i));
        }
    }
    snapshot_field(timeline, crust, tiles, fallback, age_myr, |i| {
        frames[i].as_deref().expect("checked above")
    })
    .map_err(GenError::Field)
}

/// The tiles the region's inner field reads, widened by `margin_m` beyond the inner square
/// ([`tile_margin_m`]), from a probe field built without tiles (`tiles_needed` does not depend
/// on the tiles loaded or on `fallback`).
#[tracing::instrument(level = "debug", skip_all, fields(snapshot_myr = spec.snapshot.myr(), margin_m), err)]
pub fn tiles_needed(
    spec: &RegionSpec,
    timeline: &Timeline,
    crust: &CrustModel,
    frames: &[Option<Arc<Grid>>],
    margin_m: f64,
) -> Result<Vec<(u8, u8)>, GenError> {
    let empty = TileSet::new();
    let probe = field(spec, timeline, crust, &empty, frames, false)?;
    Ok(probe.tiles_needed_with_margin(&spec.frame(), margin_m))
}

/// The tiles under the lakes near the region that its lake check reads, whole (water-fit
/// Task 3, [`lake_fit_tiles`](crate::generate::lakefit::lake_fit_tiles)), from a
/// probe field built without tiles. Known only once the era's pass is in.
pub fn lake_tiles_needed(
    spec: &RegionSpec,
    timeline: &Timeline,
    crust: &CrustModel,
    frames: &[Option<Arc<Grid>>],
    hydro: &EraHydrology,
) -> Result<Vec<(u8, u8)>, GenError> {
    let empty = TileSet::new();
    let probe = field(spec, timeline, crust, &empty, frames, false)?;
    Ok(crate::generate::lakefit::lake_fit_tiles(
        &probe,
        hydro,
        &spec.frame(),
    ))
}

/// How far beyond the inner square a region reads its tiles: [`TILE_MARGIN_M`], or with the
/// era's pass enabled (`hydro_sizes`), the reach of its rivers' refinement on the era's lattice
/// ([`river_tile_margin_m`], about 244 km on the recent lattice), whichever is wider.
pub fn tile_margin_m(timeline: &Timeline, age_myr: f64, hydro_sizes: Option<LatticeSizes>) -> f64 {
    hydro_sizes.map_or(TILE_MARGIN_M, |sizes| {
        let (lattice, _) = hydro_lattice_for(timeline, age_myr, sizes);
        TILE_MARGIN_M.max(river_tile_margin_m(&lattice))
    })
}

/// The warning for a region with `dropped` boulders past [`MAX_BOULDERS`], if any: the region
/// (its centre and age) and the overflow. The cap is a guard (Task 11c fix round 1): the keep
/// fraction keeps every bench region under it, and a region past it disagrees with its
/// neighbours where they overlap. Core does not log; the shell warns with this.
pub fn boulder_cap_warning(spec: &RegionSpec, dropped: u32) -> Option<String> {
    (dropped > 0).then(|| {
        let (lat, lon) =
            timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(spec.center));
        format!(
            "region {lat:.3},{lon:.3} at {} years has {dropped} boulders past the cap of \
             {MAX_BOULDERS}; dropped them (its rapids overflow the keep fraction, so it disagrees \
             with its neighbours there)",
            spec.snapshot.0
        )
    })
}

/// [`boulder_cap_warning`] for a finished prep.
pub fn dropped_boulders_warning<F: CoarseField>(
    generator: &RegionGenerator<'_, F>,
) -> Option<String> {
    boulder_cap_warning(generator.spec(), generator.boulders_dropped())
}

/// Consecutive row ranges of at most `block` rows covering `0..rows`, in order.
pub fn row_blocks(rows: u32, block: u32) -> Vec<Range<u32>> {
    let block = block.max(1);
    (0..rows.div_ceil(block))
        .map(|b| b * block..((b + 1) * block).min(rows))
        .collect()
}

/// What a finished [`run_region`] hands back.
pub struct RegionRun {
    pub grid: RegionGrid,
    /// The prep's time in each stage and the post-passes' times.
    pub times: PrepTimes,
    /// The boulder cap's warning, if the region went past it ([`boulder_cap_warning`]).
    pub boulder_warning: Option<String>,
    /// The year whose city footprints this run decoded, if it decoded any.
    pub city_footprints_year: Option<u16>,
    /// The milliseconds the prep took, from the run's start to its last prep step.
    pub prep_ms: f64,
}

impl std::fmt::Debug for RegionRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegionRun")
            .field("times", &self.times)
            .field("boulder_warning", &self.boulder_warning)
            .field("city_footprints_year", &self.city_footprints_year)
            .field("prep_ms", &self.prep_ms)
            .finish_non_exhaustive()
    }
}

/// The region from `inputs`, yielding at `checkpoint` between steps: the field, the prep in
/// steps of `prep_step` lattice units, one row at a time, then the post-passes in strips, the
/// city footprints and the finishing grades. Stage times are read from `clock` (milliseconds).
///
/// The time-boxed web run passes [`WEB_PREP_STEP`] and a checkpoint that yields once its
/// slice is spent; the worker passes a larger step and a checkpoint that yields to its event
/// loop now and then. The grid is the same either way.
pub async fn run_region(
    inputs: GenInputs,
    prep_step: u32,
    checkpoint: &mut impl Checkpoint,
    clock: impl Fn() -> f64,
) -> Result<RegionRun, GenError> {
    let started = clock();
    checkpoint.doing(Step::Hills.into());
    let (mut grid, mut times, boulder_warning, prep_ms) = {
        let field = inputs.field()?;
        checkpoint.checkpoint().await;
        let mut prep = RegionPrep::new(
            inputs.spec,
            &field,
            inputs.hydro.as_deref(),
            inputs.climate.as_ref(),
        );
        let mut times = PrepTimes::default();
        while !times.step(&mut prep, prep_step, &clock) {
            checkpoint.doing(prep.doing());
            checkpoint.checkpoint().await;
        }
        let prep_ms = clock() - started;
        checkpoint.checkpoint().await;
        // Done stepping, so this does no lattice work.
        let generator = prep.finish();
        let boulder_warning = dropped_boulders_warning(&generator);
        checkpoint.checkpoint().await;
        let total_rows: u64 = [FieldKind::Inner, FieldKind::Apron]
            .into_iter()
            .map(|kind| u64::from(generator.rows_in(kind)))
            .sum();
        let mut inner = generator.begin_field(FieldKind::Inner);
        let mut apron = generator.begin_field(FieldKind::Apron);
        let mut made = 0u64;
        for (kind, out) in [
            (FieldKind::Inner, &mut inner),
            (FieldKind::Apron, &mut apron),
        ] {
            for range in row_blocks(generator.rows_in(kind), 1) {
                let count = u64::from(range.end - range.start);
                checkpoint.doing(Doing::counted(Step::Ground, made, total_rows));
                generator.write_rows_into(kind, range, out);
                made += count;
                checkpoint.checkpoint().await;
            }
        }
        let grid = generator.finish_fields(inner, apron);
        (grid, times, boulder_warning, prep_ms)
    };
    checkpoint.checkpoint().await;
    let pieces = canals::for_region(canals::shipped_courses(), &grid.spec);
    for field in [&mut grid.inner, &mut grid.apron] {
        let mut pass = PostPass::start(field, &pieces);
        checkpoint.doing(Step::Fields.into());
        while !pass.step(field, &inputs, &mut times, &clock) {
            checkpoint.doing(Step::Fields.into());
            checkpoint.checkpoint().await;
        }
    }
    checkpoint.doing(Step::Finish.into());
    let city_footprints_year =
        timefly_core::settlement::city::prepare_epoch(grid.spec.snapshot.date(), checkpoint).await;
    crate::generate::finalize_grid_sliced(&mut grid, Some(canals::shipped_courses()), checkpoint)
        .await;
    times.grid_bytes = grid.bytes();
    Ok(RegionRun {
        grid,
        times,
        boulder_warning,
        city_footprints_year,
        prep_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::testkit::{ice_frame, paleo_frame, rift, timeline};

    /// A small region on the rift fixture at 100 Ma: land of 500 m where the plates are.
    fn inputs() -> GenInputs {
        let frames = (0..7)
            .map(|i| {
                Some(Arc::new(if i < 4 {
                    ice_frame(0.0, 0.0)
                } else {
                    paleo_frame(|_| (500.0, true))
                }))
            })
            .collect();
        GenInputs {
            spec: RegionSpec {
                inner_res: 33,
                apron_res: 17,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(10.0, 20.0)),
                    YearsBp::from_myr(100.0),
                    7,
                )
            },
            timeline: Arc::new(timeline()),
            crust: Arc::new(rift(0)),
            tiles: TileSet::new(),
            frames,
            fallback: false,
            hydro: None,
            climate: None,
            landuse: None,
        }
    }

    fn run(inputs: GenInputs) -> RegionRun {
        let clock = || 0.0;
        futures_lite::future::block_on(run_region(inputs, WEB_PREP_STEP, &mut (), clock))
            .expect("the fixture region generates")
    }

    /// The worker hands its region over as bytes: a real run's grid reads back equal, and a
    /// second run on the same inputs gives the same grid (what makes the worker's region the
    /// one the main thread would have made).
    #[test]
    fn a_run_region_survives_its_bytes_and_repeats() {
        let first = run(inputs());
        assert!(first.grid.inner.elevation_m().iter().any(|&h| h != 0.0));
        let bytes = first.grid.to_bytes();
        assert_eq!(RegionGrid::from_bytes(&bytes).as_ref(), Ok(&first.grid));
        assert_eq!(run(inputs()).grid.to_bytes(), bytes);
    }

    #[test]
    fn direct_rows_match_rows_and_join_rows() {
        let i = inputs();
        let field = i.field().unwrap();
        let mut prep = RegionPrep::new(i.spec, &field, i.hydro.as_deref(), i.climate.as_ref());
        let mut times = PrepTimes::default();
        while !times.step(&mut prep, WEB_PREP_STEP, &|| 0.0) {}
        let generator = prep.finish();
        let inner_rows = row_blocks(generator.rows_in(FieldKind::Inner), 3)
            .into_iter()
            .map(|r| generator.rows(FieldKind::Inner, r))
            .collect();
        let apron_rows = row_blocks(generator.rows_in(FieldKind::Apron), 3)
            .into_iter()
            .map(|r| generator.rows(FieldKind::Apron, r))
            .collect();
        let joined = generator.join_rows(inner_rows, apron_rows);

        let mut inner = generator.begin_field(FieldKind::Inner);
        let mut apron = generator.begin_field(FieldKind::Apron);
        for (kind, out) in [
            (FieldKind::Inner, &mut inner),
            (FieldKind::Apron, &mut apron),
        ] {
            for r in row_blocks(generator.rows_in(kind), 3) {
                generator.write_rows_into(kind, r, out);
            }
        }
        let direct = generator.finish_fields(inner, apron);
        assert_eq!(direct.to_bytes(), joined.to_bytes());
    }

    #[test]
    fn a_missing_frame_is_named() {
        let mut i = inputs();
        let needed = frames_needed(&i.timeline, i.spec.snapshot.myr())[0];
        i.frames[needed] = None;
        let e = futures_lite::future::block_on(run_region(i, WEB_PREP_STEP, &mut (), || 0.0));
        assert_eq!(e.err(), Some(GenError::MissingFrame(needed)));
    }

    #[test]
    fn row_blocks_cover_in_order() {
        assert_eq!(row_blocks(5, 2), vec![0..2, 2..4, 4..5]);
        assert_eq!(row_blocks(4, 2), vec![0..2, 2..4]);
        assert_eq!(row_blocks(3, 0), vec![0..1, 1..2, 2..3]);
        assert!(row_blocks(0, 4).is_empty());
        let blocks = row_blocks(1025, 16);
        assert_eq!(blocks.first().unwrap().start, 0);
        assert_eq!(blocks.last().unwrap().end, 1025);
        assert!(blocks.windows(2).all(|w| w[0].end == w[1].start));
    }

    /// The boulder cap is a guard (Task 11c fix round 1): forced past it, the warning names the
    /// region and the overflow; within it, nothing.
    #[test]
    fn the_boulder_cap_guard_warns_when_forced() {
        let spec = RegionSpec::new(geo_to_render(latlon_to_geo(28.0, 86.9)), YearsBp(0.0), 1);
        let msg = boulder_cap_warning(&spec, 8_580).expect("a warning past the cap");
        assert!(msg.contains("28.000") && msg.contains("86.900"), "{msg}");
        assert!(
            msg.contains("8580") && msg.contains(&MAX_BOULDERS.to_string()),
            "{msg}"
        );
        assert_eq!(boulder_cap_warning(&spec, 0), None);
    }
}
