//! The generation runner: builds a region's coarse field from owned inputs and runs Task 4's
//! generator, either across [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) tasks
//! (native) or in slices of at most about [`WEB_GEN_BUDGET_MS`](super::WEB_GEN_BUDGET_MS) per
//! frame (the web, where the pool runs on the main thread).
//!
//! Inputs are owned (`Arc`s and a [`TileSet`] of `Arc`s), so a run can leave the main thread;
//! the field, the prep and the generator borrow from them inside one future or task.

use std::future::Future;
use std::ops::Range;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use bevy::platform::time::Instant;
use timefly_core::formats::Grid;
use timefly_core::geodynamics::CrustModel;
use timefly_core::hydrology::climate::RegionClimate;
#[cfg(doc)]
use timefly_core::hydrology::params::CLIMATE_MAX_KA;
use timefly_core::hydrology::params::MAX_BOULDERS;
use timefly_core::hydrology::{EraHydrology, LatticeSizes, hydro_lattice_for, river_tile_margin_m};
use timefly_core::landuse::LandUseSteps;
use timefly_core::surface::Timeline;
use timefly_core::worldgen::coarse::{
    CoarseField, FieldError, SnapshotField, frames_needed, snapshot_field,
};
use timefly_core::worldgen::generate::ecology::EcologyPass;
use timefly_core::worldgen::generate::landuse::LandUsePass;
use timefly_core::worldgen::generate::{
    FieldKind, FieldRows, PrepStage, RegionGenerator, RegionGrid, RegionPrep, RegionSpec,
};
use timefly_core::worldgen::tiles::{TILE_MARGIN_M, TileSet};
use tracing::{info, instrument, warn};

/// Rows per parallel task on native: small enough to balance the pool's threads.
pub const NATIVE_BLOCK_ROWS: u32 = 16;
/// Lattice units per [`RegionPrep::step`] in a time-boxed slice. The largest measured step is
/// about 0.45 ms on an M4 (Task 4).
pub const WEB_PREP_STEP: u32 = 256;
/// Rows of the ecology post-pass per step in a time-boxed slice (M4 Task 3): a strip of the
/// chamfer's sweeps or of the bytes, a few integer or float operations a texel, against a
/// generated row's full texel sampling, so a strip costs no more than the one-row steps the
/// rows already take.
pub const WEB_ECOLOGY_ROWS: u32 = 16;

/// Rows of the land-use pass per step in a time-boxed slice (M5 Task 9): each texel samples two
/// steps' four channels bilinearly, a few dozen operations, so a strip of 8 rows costs about a
/// generated row.
pub const WEB_LANDUSE_ROWS: u32 = 8;

/// Why a region could not be generated.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq)]
pub enum GenError {
    /// Timeline frame `frame`, which the snapshot reads, is not loaded.
    MissingFrame(usize),
    Cancelled,
    Field(#[source] FieldError),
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
    /// The era's continental pass ([`crate::hydro`]), or `None` when it is disabled or failed.
    /// The generator refines its rivers and lakes on the region's terrain (`RegionPrep::new`'s
    /// `hydro`); with `None` the region has M3's heights and only the sea for water.
    pub hydro: Option<Arc<EraHydrology>>,
    /// The climate grids the region's biome reads (M4 Task 4): `None` at the present, beyond
    /// [`CLIMATE_MAX_KA`] or when the climate is unavailable, and then the biome is today's
    /// Köppen or zonal one, as before.
    pub climate: Option<RegionClimate>,
    /// The land-use steps the region's age reads (M5 Task 8), loaded; `None` where nothing is
    /// known (no data, a failed step, older than HYDE), and then the region stays natural.
    pub landuse: Option<Arc<LandUseSteps>>,
}

/// How long a region's prep spent in each of its stages ([`PrepStage::ALL`]), summed over its
/// steps: the time inside [`RegionPrep::step`] only, so a time-boxed run's yields between
/// frames don't count. A step works in one stage only, so each step's time is that stage's.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PrepTimes {
    ms: [f64; PrepStage::ALL.len()],
}

impl PrepTimes {
    /// Runs one prep step of `budget` units, timing it; true once the prep is complete.
    pub fn step<F: CoarseField>(&mut self, prep: &mut RegionPrep<'_, F>, budget: u32) -> bool {
        let stage = prep.stage();
        let started = Instant::now();
        let done = prep.step(budget);
        self.add(stage, started.elapsed());
        done
    }

    /// Adds `spent` to `stage` (nothing for [`PrepStage::Done`]).
    pub fn add(&mut self, stage: PrepStage, spent: Duration) {
        if let Some(i) = stage.index() {
            self.ms[i] += spent.as_secs_f64() * 1e3;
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

fn field<'a>(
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
#[instrument(level = "debug", skip_all, fields(snapshot_myr = spec.snapshot.myr(), margin_m), err)]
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
/// Task 3, [`lake_fit_tiles`](timefly_core::worldgen::generate::lakefit::lake_fit_tiles)), from a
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
    Ok(timefly_core::worldgen::generate::lakefit::lake_fit_tiles(
        &probe,
        hydro,
        &spec.frame(),
    ))
}

/// How far beyond the inner square a region reads its tiles: [`TILE_MARGIN_M`], or with the
/// era's pass enabled ([`HydroSettings`](crate::hydro::HydroSettings), `hydro_sizes`), the reach
/// of its rivers' refinement on the era's lattice ([`river_tile_margin_m`], about 116 km on the
/// recent lattice), whichever is wider.
pub fn tile_margin_m(timeline: &Timeline, age_myr: f64, hydro_sizes: Option<LatticeSizes>) -> f64 {
    hydro_sizes.map_or(TILE_MARGIN_M, |sizes| {
        let (lattice, _) = hydro_lattice_for(timeline, age_myr, sizes);
        TILE_MARGIN_M.max(river_tile_margin_m(&lattice))
    })
}

impl GenInputs {
    fn field(&self) -> Result<SnapshotField<'_>, GenError> {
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

/// Warns once when the region had more boulders than [`MAX_BOULDERS`] (core does not log).
/// The cap is a guard (Task 11c fix round 1): the keep fraction keeps every bench region under
/// it, and a region past it disagrees with its neighbours where they overlap.
fn warn_dropped_boulders<F: CoarseField>(generator: &RegionGenerator<'_, F>) {
    if let Some(msg) = boulder_cap_warning(generator.spec(), generator.boulders_dropped()) {
        warn!("{msg}");
    }
}

/// The boulder cap's warning for a region with `dropped` boulders past it, if any: the region
/// (its centre and age) and the overflow.
fn boulder_cap_warning(spec: &RegionSpec, dropped: u32) -> Option<String> {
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

/// Consecutive row ranges of at most `block` rows covering `0..rows`, in order.
pub fn row_blocks(rows: u32, block: u32) -> Vec<Range<u32>> {
    let block = block.max(1);
    (0..rows.div_ceil(block))
        .map(|b| b * block..((b + 1) * block).min(rows))
        .collect()
}

/// Generates the region on the calling thread for the prep, then across the
/// [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) for the rows: disjoint row
/// blocks, each task reading the one shared (`Sync`) generator. Blocks come back in spawn
/// order, which is the order [`RegionGenerator::assemble`] needs.
///
/// [`RegionGenerator::assemble`]: timefly_core::worldgen::generate::RegionGenerator::assemble
#[cfg(not(target_arch = "wasm32"))]
#[instrument(level = "debug", skip_all, fields(snapshot_myr = inputs.spec.snapshot.myr(), fallback = inputs.fallback), err)]
pub fn generate_parallel(inputs: &GenInputs) -> Result<RegionGrid, GenError> {
    generate_until_cancelled(inputs, None, &std::sync::atomic::AtomicBool::new(false)).map(|g| g.0)
}

/// Lattice nodes per run of a parallel fill: about 1 to 4 ms of sampling each, and a region's
/// up to 4 million nodes in at most about 130 runs.
#[cfg(not(target_arch = "wasm32"))]
const FILL_RUN_NODES: usize = 32_768;

/// Samples the rest of `prep`'s lattice fill in runs across the
/// [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool), then stores them in order, so
/// the lattices are exactly what its own steps would fill; false if `cancel` was set first.
#[cfg(not(target_arch = "wasm32"))]
fn fill_in_parallel<F: CoarseField + Sync>(
    prep: &mut RegionPrep<'_, F>,
    cancel: &std::sync::atomic::AtomicBool,
) -> bool {
    use bevy::tasks::AsyncComputeTaskPool;

    let runs = prep.fill_runs(FILL_RUN_NODES);
    let filled = {
        let sampler = prep.fill_sampler();
        let sampler = &sampler;
        AsyncComputeTaskPool::get().scope(|s| {
            for run in &runs {
                s.spawn(
                    async move { (!cancel.load(Ordering::Relaxed)).then(|| sampler.sample(run)) },
                );
            }
        })
    };
    let Some(filled) = filled.into_iter().collect::<Option<Vec<_>>>() else {
        return false;
    };
    for run in filled {
        prep.add_fill(run);
    }
    true
}

/// A region's lattices planned and filled ahead of its run, from its inputs before the era's
/// continental pass is in: the fill reads only the field, so the job does it while the pass
/// runs. `fallback` is the inputs' own, since it shapes the field.
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct EarlyFill {
    pub(super) lattices: timefly_core::worldgen::generate::FilledLattices,
    pub(super) fallback: bool,
    pub(super) took: Duration,
}

/// The plan and fill of [`generate_until_cancelled`] alone, on `inputs` (their pass, climate and
/// land use unread); `None` if cancelled or the field cannot be built.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn fill_until_cancelled(
    inputs: &GenInputs,
    cancel: &std::sync::atomic::AtomicBool,
) -> Option<EarlyFill> {
    let started = Instant::now();
    let field = inputs.field().ok()?;
    let mut prep = RegionPrep::new(inputs.spec, &field, None, None);
    while prep.stage() == PrepStage::Plan {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        prep.step(WEB_PREP_STEP * 16);
    }
    if !fill_in_parallel(&mut prep, cancel) {
        return None;
    }
    Some(EarlyFill {
        lattices: prep.into_filled()?,
        fallback: inputs.fallback,
        took: started.elapsed(),
    })
}

/// [`generate_parallel`] until `cancel` is set, with the prep's time in each stage. `early` is
/// this region's [`fill_until_cancelled`], taken up when it was filled with the same `fallback`;
/// its time is logged apart, as it overlapped the wait for the era's pass.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn generate_until_cancelled(
    inputs: &GenInputs,
    early: Option<EarlyFill>,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<(RegionGrid, PrepTimes), GenError> {
    use bevy::tasks::AsyncComputeTaskPool;
    use timefly_core::worldgen::generate::landuse::landuse_pass;

    use crate::diagnostics::hop_memory::trace_generation;

    let started = Instant::now();
    let field = inputs.field()?;
    let mut prep = RegionPrep::new(
        inputs.spec,
        &field,
        inputs.hydro.as_deref(),
        inputs.climate.as_ref(),
    );
    let early = early.filter(|e| e.fallback == inputs.fallback);
    let early_fill_ms = early.as_ref().map(|e| e.took.as_secs_f64() * 1e3);
    if let Some(early) = early {
        prep = prep.with_filled(early.lattices);
    }
    let mut times = PrepTimes::default();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(GenError::Cancelled);
        }
        if prep.stage() == PrepStage::Fill {
            let started = Instant::now();
            if !fill_in_parallel(&mut prep, cancel) {
                return Err(GenError::Cancelled);
            }
            times.add(PrepStage::Fill, started.elapsed());
            continue;
        }
        if times.step(&mut prep, WEB_PREP_STEP * 16) {
            break;
        }
    }
    let owned = prep.finish();
    let prep_ms = started.elapsed().as_secs_f64() * 1e3;
    warn_dropped_boulders(&owned);
    trace_generation("prep done: lattice and coast field", || {
        owned.working_bytes()
    });
    let generator = &owned;
    let inner = row_blocks(generator.rows_in(FieldKind::Inner), NATIVE_BLOCK_ROWS);
    let apron = row_blocks(generator.rows_in(FieldKind::Apron), NATIVE_BLOCK_ROWS);
    let inner_blocks = inner.len();
    let blocks = AsyncComputeTaskPool::get().scope(|s| {
        for (kind, ranges) in [(FieldKind::Inner, &inner), (FieldKind::Apron, &apron)] {
            for range in ranges.iter().cloned() {
                s.spawn(async move {
                    (!cancel.load(Ordering::Relaxed)).then(|| generator.rows(kind, range))
                });
            }
        }
    });
    if cancel.load(Ordering::Relaxed) {
        return Err(GenError::Cancelled);
    }
    let mut blocks: Vec<_> = blocks
        .into_iter()
        .collect::<Option<_>>()
        .ok_or(GenError::Cancelled)?;
    trace_generation("rows done: row blocks", || {
        blocks.iter().map(FieldRows::bytes).sum()
    });
    let apron_blocks = blocks.split_off(inner_blocks);
    let mut grid = generator.assemble(blocks, apron_blocks);
    if let Some(steps) = inputs.landuse.as_deref() {
        landuse_pass(&mut grid.inner, &inputs.spec, steps);
        landuse_pass(&mut grid.apron, &inputs.spec, steps);
    }
    trace_generation("assembled: grid", || grid.bytes());
    drop(owned);
    trace_generation("generator dropped", || 0);
    info!(
        prep_ms = format!("{prep_ms:.0}"),
        rows_ms = format!("{:.0}", started.elapsed().as_secs_f64() * 1e3 - prep_ms),
        threads = AsyncComputeTaskPool::get().thread_num(),
        stages_ms = %times,
        early_fill_ms = early_fill_ms.map(|ms| format!("{ms:.0}")),
        "region generated in parallel"
    );
    Ok((grid, times))
}

/// A future that is pending once: it hands control back to whoever polls the run.
pub(crate) struct YieldOnce(pub(crate) bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            Poll::Pending
        }
    }
}

/// A slice budget the run reads at every check and its owner may change between slices
/// ([`BudgetedRun::set_budget`]), in nanoseconds.
#[derive(Clone, Debug)]
pub(crate) struct SharedBudget(Arc<AtomicU64>);

impl SharedBudget {
    pub(crate) fn new(budget: Duration) -> SharedBudget {
        let b = SharedBudget(Arc::new(AtomicU64::new(0)));
        b.set(budget);
        b
    }

    pub(crate) fn set(&self, budget: Duration) {
        let nanos = u64::try_from(budget.as_nanos()).unwrap_or(u64::MAX);
        self.0.store(nanos, Ordering::Relaxed);
    }

    pub(crate) fn get(&self) -> Duration {
        Duration::from_nanos(self.0.load(Ordering::Relaxed))
    }
}

/// The time spent in the current slice, and the slices so far.
pub(crate) struct Slice<N = fn() -> Instant> {
    now: N,
    budget: SharedBudget,
    started: Instant,
    pub(crate) count: u32,
    pub(crate) longest: Duration,
    /// The time of every slice so far, the current one up to its last [`Slice::record`].
    pub(crate) total: Duration,
    /// The time of the finished slices.
    done: Duration,
}

impl Slice {
    pub(crate) fn new(budget: SharedBudget) -> Slice {
        Slice::with_clock(budget, Instant::now)
    }
}

impl<N: Fn() -> Instant> Slice<N> {
    pub(crate) fn with_clock(budget: SharedBudget, now: N) -> Self {
        let started = now();
        Slice {
            budget,
            now,
            started,
            count: 1,
            longest: Duration::ZERO,
            total: Duration::ZERO,
            done: Duration::ZERO,
        }
    }

    pub(crate) fn now(&self) -> Instant {
        (self.now)()
    }

    /// Counts the time spent so far in this slice towards the longest slice and the total.
    pub(crate) fn record(&mut self) -> Duration {
        let spent = self.now() - self.started;
        self.longest = self.longest.max(spent);
        self.total = self.done + spent;
        spent
    }

    /// Yields when the slice's budget is spent and starts the next slice on resuming.
    pub(crate) async fn yield_if_spent(&mut self) {
        let spent = self.record();
        if spent >= self.budget.get() {
            self.done += spent;
            YieldOnce(false).await;
            self.started = self.now();
            self.count += 1;
        }
    }
}

/// `earlier` is main-thread work for this region done before the run (the tile probe), which
/// counts as a slice of its own.
async fn run_budgeted(
    inputs: GenInputs,
    budget: SharedBudget,
    earlier: Duration,
    times: Arc<Mutex<PrepTimes>>,
) -> Result<RegionGrid, GenError> {
    let started = Instant::now();
    let mut slice = Slice::new(budget);
    slice.longest = earlier;
    let field = inputs.field()?;
    slice.yield_if_spent().await;
    let mut prep = RegionPrep::new(
        inputs.spec,
        &field,
        inputs.hydro.as_deref(),
        inputs.climate.as_ref(),
    );
    let mut stages = PrepTimes::default();
    while !stages.step(&mut prep, WEB_PREP_STEP) {
        slice.yield_if_spent().await;
    }
    *times
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = stages;
    slice.yield_if_spent().await;
    // Done stepping, so this does no lattice work; timed like everything else.
    let generator = prep.finish();
    warn_dropped_boulders(&generator);
    slice.yield_if_spent().await;
    let mut done: [Vec<FieldRows>; 2] = [Vec::new(), Vec::new()];
    for (k, kind) in [FieldKind::Inner, FieldKind::Apron].into_iter().enumerate() {
        for range in row_blocks(generator.rows_in(kind), 1) {
            done[k].push(generator.rows(kind, range));
            slice.yield_if_spent().await;
        }
    }
    let [inner, apron] = done;
    let mut grid = generator.join_rows(inner, apron);
    slice.yield_if_spent().await;
    // The ecology post-pass in row strips (`assemble` runs it whole on native).
    for field in [&mut grid.inner, &mut grid.apron] {
        let mut pass = EcologyPass::new(field);
        while !pass.step(field, WEB_ECOLOGY_ROWS) {
            slice.yield_if_spent().await;
        }
    }
    // The land-use pass in row strips (M5 Task 9), as native runs it whole.
    if let Some(steps) = inputs.landuse.as_deref() {
        for field in [&mut grid.inner, &mut grid.apron] {
            let mut pass = LandUsePass::new(&inputs.spec, steps);
            while !pass.step(field, steps, WEB_LANDUSE_ROWS) {
                slice.yield_if_spent().await;
            }
        }
    }
    slice.record();
    info!(
        slices = slice.count,
        longest_ms = format!("{:.1}", slice.longest.as_secs_f64() * 1e3),
        total_ms = format!("{:.0}", started.elapsed().as_secs_f64() * 1e3),
        prep_ms = format!("{:.0}", stages.total_ms()),
        stages_ms = %stages,
        "region generated in time-boxed slices"
    );
    Ok(grid)
}

type RunFuture = Pin<Box<dyn Future<Output = Result<RegionGrid, GenError>> + Send>>;

/// A time-boxed run: each [`poll_slice`](Self::poll_slice) works until about its budget has
/// passed (plus at most one prep step, one row, joining the rows, or one strip of
/// [`WEB_ECOLOGY_ROWS`] of the ecology post-pass), then returns. The budget
/// can change between slices ([`set_budget`](Self::set_budget)). Built for
/// the web, where it is polled once per frame; it runs the same on native (and is tested
/// there). Its closing log line's `longest_ms` covers every slice, the field build,
/// `prep.finish()`, joining the rows, the ecology strips and the tile probe that preceded the
/// run.
pub struct BudgetedRun {
    // A `Mutex` only to make the run `Sync` for a Bevy resource; it is never contended.
    future: Mutex<RunFuture>,
    /// The budget it was started with.
    base: Duration,
    budget: SharedBudget,
    /// The prep's time in each stage, once the prep is done.
    times: Arc<Mutex<PrepTimes>>,
}

impl BudgetedRun {
    /// `earlier` is main-thread time already spent on this region in an earlier frame (the tile
    /// probe), reported with the slices.
    pub fn new(inputs: GenInputs, budget: Duration, earlier: Duration) -> BudgetedRun {
        let shared = SharedBudget::new(budget);
        let times = Arc::new(Mutex::new(PrepTimes::default()));
        BudgetedRun {
            future: Mutex::new(Box::pin(run_budgeted(
                inputs,
                shared.clone(),
                earlier,
                times.clone(),
            ))),
            base: budget,
            budget: shared,
            times,
        }
    }

    /// The budget the run was started with.
    pub fn base_budget(&self) -> Duration {
        self.base
    }

    /// The budget of the slices from the next [`poll_slice`](Self::poll_slice) on.
    pub fn set_budget(&self, budget: Duration) {
        self.budget.set(budget);
    }

    /// The budget the next slice gets.
    pub fn budget(&self) -> Duration {
        self.budget.get()
    }

    /// The prep's time in each stage: all zero until the prep is done.
    pub fn prep_times(&self) -> PrepTimes {
        *self
            .times
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Runs one slice; `Some` when the run has finished.
    pub fn poll_slice(&mut self) -> Option<Result<RegionGrid, GenError>> {
        let future = self
            .future
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut cx = Context::from_waker(Waker::noop());
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(result) => Some(result),
            Poll::Pending => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_blocks_cover_in_order() {
        assert_eq!(row_blocks(5, 2), vec![0..2, 2..4, 4..5]);
        assert_eq!(row_blocks(4, 2), vec![0..2, 2..4]);
        assert_eq!(row_blocks(3, 0), vec![0..1, 1..2, 2..3]);
        assert!(row_blocks(0, 4).is_empty());
        let blocks = row_blocks(1025, NATIVE_BLOCK_ROWS);
        assert_eq!(blocks.first().unwrap().start, 0);
        assert_eq!(blocks.last().unwrap().end, 1025);
        assert!(blocks.windows(2).all(|w| w[0].end == w[1].start));
    }

    #[test]
    fn a_shared_budget_changes_between_slices() {
        let budget = SharedBudget::new(Duration::from_millis(6));
        let seen_by_run = budget.clone();
        assert_eq!(seen_by_run.get(), Duration::from_millis(6));
        budget.set(Duration::from_millis(12));
        assert_eq!(seen_by_run.get(), Duration::from_millis(12));
        budget.set(Duration::from_secs(u64::MAX));
        assert_eq!(seen_by_run.get(), Duration::from_nanos(u64::MAX));
    }

    #[test]
    fn yield_once_is_pending_once() {
        let mut y = std::pin::pin!(YieldOnce(false));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(y.as_mut().poll(&mut cx).is_pending());
        assert!(y.as_mut().poll(&mut cx).is_ready());
    }
}

#[cfg(test)]
mod cap_tests {
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};

    use super::*;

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
