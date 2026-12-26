//! The generation runner: builds a region's coarse field from owned inputs and runs Task 4's
//! generator, either across [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) tasks
//! (native) or in slices of at most about [`WEB_GEN_BUDGET_MS`](super::WEB_GEN_BUDGET_MS) per
//! frame (the web, where the pool runs on the main thread).
//!
//! Inputs are owned (`Arc`s and a [`TileSet`] of `Arc`s), so a run can leave the main thread;
//! the field, the prep and the generator borrow from them inside one future or task.

#[cfg(test)]
use crate::work::YieldOnce;
use crate::work::{SharedBudget, Slice};
use std::future::Future;
use std::pin::Pin;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use crate::work::Watch;
use bevy::platform::time::Instant;
#[cfg(not(target_arch = "wasm32"))]
use timefly_core::region::coarse::CoarseField;
use timefly_core::region::grid::RegionGrid;
#[cfg(not(target_arch = "wasm32"))]
use timefly_core::region::tiles::TileSet;
use timefly_core::work::Doing;
#[cfg(not(target_arch = "wasm32"))]
use timefly_core::work::Step;
#[cfg(not(target_arch = "wasm32"))]
use timefly_worldgen::generate::{FieldKind, FieldRows, PrepStage, RegionPrep};
pub use timefly_worldgen::run::{
    GenError, GenInputs, PostPass, PrepTimes, WEB_ECOLOGY_ROWS, WEB_LANDUSE_ROWS, WEB_PREP_STEP,
    boulder_cap_warning, lake_tiles_needed, row_blocks, tile_margin_m, tiles_needed,
};
#[cfg(not(target_arch = "wasm32"))]
use tracing::instrument;
use tracing::{info, warn};

/// Rows per parallel task on native: small enough to balance the pool's threads.
pub const NATIVE_BLOCK_ROWS: u32 = 16;

/// Milliseconds since a fixed origin, for the core run's stage times.
pub(crate) fn clock_ms() -> f64 {
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_secs_f64() * 1e3
}

/// Warns once when the region had more boulders than the cap (core does not log).
pub(crate) fn warn_dropped_boulders(warning: Option<String>) {
    if let Some(msg) = warning {
        warn!("{msg}");
    }
}

/// Generates the region on the calling thread for the prep, then across the
/// [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) for the rows: disjoint row
/// blocks, each task reading the one shared (`Sync`) generator. Blocks come back in spawn
/// order, which is the order [`RegionGenerator::assemble`] needs.
///
/// [`RegionGenerator::assemble`]: timefly_worldgen::generate::RegionGenerator::assemble
#[cfg(not(target_arch = "wasm32"))]
#[instrument(level = "debug", skip_all, fields(snapshot_myr = inputs.spec.snapshot.myr(), fallback = inputs.fallback), err)]
pub fn generate_parallel(inputs: &GenInputs) -> Result<RegionGrid, GenError> {
    let cancel = std::sync::atomic::AtomicBool::new(false);
    generate_until_cancelled(inputs, None, &cancel, &Watch::default()).map(|g| g.0)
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
    pub(super) spec: timefly_core::region::grid::RegionSpec,
    pub(super) lattices: timefly_worldgen::generate::FilledLattices,
    pub(super) tiles: TileSet,
    pub(super) needed: Vec<(u8, u8)>,
    pub(super) frame_ptrs: Vec<Option<usize>>,
    pub(super) fallback: bool,
    pub(super) took: Duration,
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn frame_ptrs(inputs: &GenInputs) -> Vec<Option<usize>> {
    inputs
        .frames
        .iter()
        .map(|f| f.as_ref().map(|g| Arc::as_ptr(g) as usize))
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn same_fill_spec(
    a: &timefly_core::region::grid::RegionSpec,
    b: &timefly_core::region::grid::RegionSpec,
) -> bool {
    let max_fine = timefly_core::region::fine_relief::FINE_RELIEF_MAX_YEARS;
    a.center == b.center
        && a.seed == b.seed
        && a.inner_res == b.inner_res
        && a.apron_res == b.apron_res
        && a.sea_level_anomaly_m == b.sea_level_anomaly_m
        && (a.snapshot.0 <= max_fine) == (b.snapshot.0 <= max_fine)
}

#[cfg(not(target_arch = "wasm32"))]
impl EarlyFill {
    /// Whether this fill can be reused for `inputs` (allowing extra disjoint lake tiles and
    /// same-region historical year jumps with identical coarse frames and tiles).
    pub(super) fn matches(&self, inputs: &GenInputs) -> bool {
        self.fallback == inputs.fallback
            && same_fill_spec(&self.spec, &inputs.spec)
            && self.frame_ptrs == frame_ptrs(inputs)
            && inputs.tiles.covers_same_inputs(&self.tiles)
            && self.tiles.missing(&self.needed) == inputs.tiles.missing(&self.needed)
    }
}

/// The plan and fill of [`generate_until_cancelled`] alone, on `inputs` (their pass, climate and
/// land use unread); `None` if cancelled or the field cannot be built.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn fill_until_cancelled(
    inputs: &GenInputs,
    needed: Vec<(u8, u8)>,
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
        spec: inputs.spec,
        lattices: prep.into_filled()?,
        tiles: inputs.tiles.clone(),
        needed,
        frame_ptrs: frame_ptrs(inputs),
        fallback: inputs.fallback,
        took: started.elapsed(),
    })
}

/// [`generate_parallel`] until `cancel` is set, with the prep's time in each stage. `early` is
/// this region's [`fill_until_cancelled`], taken up only for matching tile and overview inputs and `fallback`;
/// its time is logged apart, as it overlapped the wait for the era's pass.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn generate_until_cancelled(
    inputs: &GenInputs,
    early: Option<Arc<EarlyFill>>,
    cancel: &std::sync::atomic::AtomicBool,
    watch: &Watch,
) -> Result<(RegionGrid, PrepTimes), GenError> {
    use bevy::tasks::AsyncComputeTaskPool;

    use crate::diagnostics::hop_memory::trace_generation;

    let started = Instant::now();
    let field = inputs.field()?;
    let mut prep = RegionPrep::new(
        inputs.spec,
        &field,
        inputs.hydro.as_deref(),
        inputs.climate.as_ref(),
    );
    let early = early.filter(|e| e.matches(inputs));
    let early_fill_ms = early.as_ref().map(|e| e.took.as_secs_f64() * 1e3);
    if let Some(early) = early {
        let filled = if early.spec == inputs.spec {
            early.lattices.clone()
        } else {
            early.lattices.retargeted(inputs.spec)
        };
        prep = prep.with_filled(filled);
    }
    let mut times = PrepTimes::default();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(GenError::Cancelled);
        }
        watch.set(prep.doing());
        if prep.stage() == PrepStage::Fill {
            let started = Instant::now();
            if !fill_in_parallel(&mut prep, cancel) {
                return Err(GenError::Cancelled);
            }
            times.add(PrepStage::Fill, started.elapsed());
            continue;
        }
        if times.step(&mut prep, WEB_PREP_STEP * 16, &clock_ms) {
            break;
        }
    }
    let owned = prep.finish();
    let prep_ms = started.elapsed().as_secs_f64() * 1e3;
    warn_dropped_boulders(timefly_worldgen::run::dropped_boulders_warning(&owned));
    trace_generation("prep done: lattice and coast field", || {
        owned.working_bytes()
    });
    let generator = &owned;
    let inner = row_blocks(generator.rows_in(FieldKind::Inner), NATIVE_BLOCK_ROWS);
    let apron = row_blocks(generator.rows_in(FieldKind::Apron), NATIVE_BLOCK_ROWS);
    let inner_blocks = inner.len();
    let total = (inner_blocks + apron.len()) as u64;
    let made = &AtomicU64::new(0);
    watch.set(Doing::counted(Step::Ground, 0, total));
    let blocks = AsyncComputeTaskPool::get().scope(|s| {
        for (kind, ranges) in [(FieldKind::Inner, &inner), (FieldKind::Apron, &apron)] {
            for range in ranges.iter().cloned() {
                s.spawn(async move {
                    let rows =
                        (!cancel.load(Ordering::Relaxed)).then(|| generator.rows(kind, range));
                    let done = made.fetch_add(1, Ordering::Relaxed) + 1;
                    watch.set(Doing::counted(Step::Ground, done, total));
                    rows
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
    let mut grid = generator.join_rows(blocks, apron_blocks);
    let canals =
        timefly_core::landmarks::canals::for_region(crate::region::canals::courses(), &grid.spec);
    let canals_ref = &canals;
    let run_post = |field: &mut timefly_core::region::grid::Field| {
        let mut pass = PostPass::start(field, canals_ref);
        let mut local = PrepTimes::default();
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(GenError::Cancelled);
            }
            watch.set(Step::Fields.into());
            if pass.step(field, inputs, &mut local, &clock_ms) {
                break;
            }
        }
        Ok(local)
    };
    let (inner_field, apron_field) = (&mut grid.inner, &mut grid.apron);
    let post_results = AsyncComputeTaskPool::get().scope(|s| {
        s.spawn(async move { run_post(inner_field) });
        s.spawn(async move { run_post(apron_field) });
    });
    for result in post_results {
        let local = result?;
        times.ecology_ms += local.ecology_ms;
        times.land_use_ms += local.land_use_ms;
    }
    watch.set(Step::Finish.into());
    timefly_worldgen::generate::finalize_grid(&mut grid, Some(crate::region::canals::courses()));
    times.grid_bytes = grid.bytes();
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

/// `earlier` is main-thread work for this region done before the run (the tile probe), which
/// counts as a slice of its own.
async fn run_budgeted(
    inputs: GenInputs,
    budget: SharedBudget,
    earlier: Duration,
    times: Arc<Mutex<PrepTimes>>,
    watch: Watch,
) -> Result<RegionGrid, GenError> {
    let started = Instant::now();
    let mut slice = Slice::new(budget);
    slice.watch = watch;
    slice.longest = earlier;
    let run =
        timefly_worldgen::run::run_region(inputs, WEB_PREP_STEP, &mut slice, clock_ms).await?;
    warn_dropped_boulders(run.boulder_warning);
    if let Some(year) = run.city_footprints_year {
        info!(year, "city footprints decoded");
    }
    slice.record();
    let mut stages = run.times;
    stages.slice_overruns = slice.overruns;
    *times
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = stages;
    info!(
        slices = slice.count,
        longest_ms = format!("{:.1}", slice.longest.as_secs_f64() * 1e3),
        total_ms = format!("{:.0}", started.elapsed().as_secs_f64() * 1e3),
        prep_ms = format!("{:.0}", stages.total_ms()),
        stages_ms = %stages,
        "region generated in time-boxed slices"
    );
    Ok(run.grid)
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
    watch: Watch,
}

impl BudgetedRun {
    /// `earlier` is main-thread time already spent on this region in an earlier frame (the tile
    /// probe), reported with the slices.
    pub fn new(inputs: GenInputs, budget: Duration, earlier: Duration) -> BudgetedRun {
        let shared = SharedBudget::new(budget);
        let times = Arc::new(Mutex::new(PrepTimes::default()));
        let watch = Watch::default();
        BudgetedRun {
            future: Mutex::new(Box::pin(run_budgeted(
                inputs,
                shared.clone(),
                earlier,
                times.clone(),
                watch.clone(),
            ))),
            base: budget,
            budget: shared,
            times,
            watch,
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

    /// What the run does now; `None` before its first slice.
    pub fn doing(&self) -> Option<Doing> {
        self.watch.get()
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
