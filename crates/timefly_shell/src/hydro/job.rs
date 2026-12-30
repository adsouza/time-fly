//! The pass in flight: its loads (the era's globe frames, its climate grids and the session's
//! overview), then the run, natively on an
//! [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) task ([`run_parallel`]) and on the
//! web in time-boxed slices ([`HydroRun`]). Inputs are owned ([`HydroInputs`]), so a run can
//! leave the main thread.

use std::future::Future;
#[cfg(not(target_arch = "wasm32"))]
use std::ops::Range;
use std::pin::Pin;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use super::climate::{ClimateFile, ClimateGridCache, ClimateIndex, GridFetch, climate_table};
use super::shipped::ShippedFile;
use super::{
    Admit, HydroCache, HydroFailure, HydroPassFailed, HydroPassFinished, HydroPurpose,
    HydroRequested, HydroSettings, MissingInputs, RunningPass, WEB_HYDRO_BUDGET_MS, admit,
};
use crate::clock::LoadClock;
use crate::data::GlobeData;
use crate::region::frames::{CpuGrid, FrameCache, FrameLoads};
use crate::region::tiles::TileCache;
use crate::region::{GenPace, TileIndex};
#[cfg(not(target_arch = "wasm32"))]
use crate::work::CancelOnDrop;
use crate::work::Watch;
use crate::work::{SharedBudget, Slice};
use bevy::platform::time::Instant;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::Task;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::hydrology::climate::{ClimateSource, ClimateTable};
use timefly_core::hydrology::{
    EraHydrology, HydroGraph, HydroPrep, NodeSource, SnapshotSource, SourceMode, hydro_lattice_for,
};
use timefly_core::work::{Doing, Step};
pub use timefly_worldgen::pass::{HydroInputs, PassError};
use timefly_worldgen::ready::ReadyError;

/// Nodes per parallel sampling block on native.
pub const SAMPLE_BLOCK_NODES: u32 = 4096;
/// Units per [`HydroPrep::step`] on native: the task checks for cancellation between steps
/// (about 180 checks at n = 900, each step at most about 40 ms there, the pass's final build
/// being the longest) and is otherwise one long run.
pub const NATIVE_STEP_UNITS: u32 = 1 << 18;
/// The native task measures [`HydroPrep::working_bytes`] (which walks the basins) every this
/// many steps, and at the end.
pub const NATIVE_BYTES_EVERY: u32 = 4;
/// A time-boxed run's first step, in units; later steps aim at an eighth of the slice budget
/// (0.75 ms of a 6 ms slice, leaving room for a stage change's own work, about 0.7 ms
/// natively) from the measured rate, at most doubling from one step to the next, between
/// [`SLICED_MIN_UNITS`] and [`SLICED_MAX_UNITS`].
pub const SLICED_FIRST_UNITS: u32 = SLICED_MIN_UNITS;
pub const SLICED_MIN_UNITS: u32 = 64;
/// The cap: a unit's cost varies about 25× inside one stage (3–110 ns natively on the M4, real
/// data at 0 ka; sampling about 107 ns), so a step sized from cheap units overran when they
/// turned costly (20–30 ms steps). At 110 ns a unit this cap is about 0.9 ms natively; with
/// a stage change in the step the longest steps on real data read 1.1–1.3 ms (0 ka and 21 ka,
/// release; the run's total time is unchanged).
pub const SLICED_MAX_UNITS: u32 = 1 << 13;

/// A finished pass and what it cost.
#[derive(Debug)]
pub struct PassOutput {
    pub hydrology: EraHydrology,
    /// The pass's own compute: natively the task's time from the field to the result (the
    /// parallel sampling counted once, as wall time); time-boxed, the sum of its slices.
    pub cpu: Duration,
    /// The part of `cpu` spent sampling the lattice.
    pub sampling: Duration,
    /// The longest sampling step on the main thread. Native sampling runs in parallel blocks.
    pub longest_sample_step: Option<Duration>,
    pub slices: u32,
    pub longest_slice: Duration,
    /// The longest single [`HydroPrep::step`]: what a slice may overshoot its budget by.
    pub longest_step: Duration,
    /// Where that step went: the stage it started in, or `from→to` when it crossed stages
    /// ([`HydroPrep::stage_name`]).
    pub longest_step_stage: String,
    /// The largest [`HydroPrep::working_bytes`] seen between steps.
    pub peak_bytes: usize,
    pub units: u64,
    /// Whether the climate was Beyer's (else the zonal rule).
    pub beyer: bool,
    /// Why the shipped pass wasn't used, where there was one.
    pub refused: Option<ReadyError>,
}

/// Consecutive node ranges of at most `block` nodes covering `0..len`, in order.
#[cfg(not(target_arch = "wasm32"))]
fn node_blocks(len: u32, block: u32) -> Vec<Range<u32>> {
    let block = block.max(1);
    (0..len.div_ceil(block))
        .map(|b| b * block..((b + 1) * block).min(len))
        .collect()
}

/// The longest step so far and the stage (or stages) it ran in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LongestStep {
    pub time: Duration,
    /// `stage`, or `from→to` for a step that crossed stages.
    pub stage: String,
}

impl LongestStep {
    /// A step from stage `from` to stage `to` that took `spent`.
    pub fn observe(&mut self, from: &'static str, to: &'static str, spent: Duration) {
        if spent > self.time || self.stage.is_empty() {
            self.time = spent;
            self.stage = if from == to {
                from.to_string()
            } else {
                format!("{from}→{to}")
            };
        }
    }
}

/// Steps the pass to the end in [`NATIVE_STEP_UNITS`] steps; `false` if cancelled.
#[cfg(not(target_arch = "wasm32"))]
fn step_native<S: NodeSource, C: ClimateSource>(
    prep: &mut HydroPrep,
    source: &S,
    climate: &C,
    table: &ClimateTable,
    (cancel, watch): (&AtomicBool, &Watch),
    peak: &mut usize,
    longest: &mut LongestStep,
) -> bool {
    let mut steps = 0u32;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        watch.set(prep.doing());
        let from = prep.stage_name();
        let t = Instant::now();
        let done = prep.step(source, climate, table, NATIVE_STEP_UNITS);
        longest.observe(from, prep.stage_name(), t.elapsed());
        steps += 1;
        if done || steps.is_multiple_of(NATIVE_BYTES_EVERY) {
            *peak = (*peak).max(prep.working_bytes());
        }
        if done {
            return true;
        }
    }
}

/// The pass on the calling thread, its sampling in parallel [`SAMPLE_BLOCK_NODES`] blocks
/// across the [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool). `cancel` stops it
/// within one sample block (each block checks it first, and sampling checks it once more at
/// the end) or one step.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_parallel(inputs: &HydroInputs, cancel: &AtomicBool) -> Result<PassOutput, PassError> {
    run_watched(inputs, cancel, &Watch::default())
}

/// [`run_parallel`], telling `watch` what it does.
#[cfg(not(target_arch = "wasm32"))]
fn run_watched(
    inputs: &HydroInputs,
    cancel: &AtomicBool,
    watch: &Watch,
) -> Result<PassOutput, PassError> {
    use bevy::tasks::AsyncComputeTaskPool;
    use timefly_core::hydrology::NodeBlock;

    let started = Instant::now();
    let refused = match bevy::tasks::block_on(inputs.ready_era(&mut ())) {
        Some(Ok(era)) => return Ok(opened(era, started.elapsed(), inputs)),
        Some(Err(why)) => Some(why),
        None => None,
    };
    let field = inputs.field()?;
    let (lattice, mode) = inputs.lattice();
    let source = SnapshotSource::new(
        &field,
        &inputs.tiles,
        &inputs.timeline,
        inputs.age.myr(),
        mode,
    );
    let mut prep = HydroPrep::new(lattice, inputs.age);
    let shared = &source;
    let sampled = &AtomicU32::new(0);
    watch.set(prep.doing());
    let blocks = AsyncComputeTaskPool::get().scope(|s| {
        for range in node_blocks(lattice.len(), SAMPLE_BLOCK_NODES) {
            s.spawn(async move {
                if cancel.load(Ordering::Relaxed) {
                    // Skipped: the run is abandoned after the scope.
                    return NodeBlock {
                        start: range.start,
                        samples: Vec::new(),
                        coast_corrections: Vec::new(),
                        data_lakes: false,
                        mapped: Vec::new(),
                        reservoirs: Vec::new(),
                    };
                }
                let nodes = range.end - range.start;
                let block = HydroPrep::sample_range(&lattice, shared, range);
                let done = sampled.fetch_add(nodes, Ordering::Relaxed) + nodes;
                watch.set(Doing::counted(
                    Step::Continents,
                    u64::from(done),
                    u64::from(lattice.len()),
                ));
                block
            });
        }
    });
    // The flag only ever turns on, so a block that skipped is always seen here.
    if cancel.load(Ordering::Relaxed) {
        return Err(PassError::Cancelled {
            nodes_sampled: blocks.iter().map(|b| b.samples.len() as u64).sum(),
            units: 0,
        });
    }
    for block in blocks {
        prep.add_samples(block);
    }
    let sampling = started.elapsed();
    let mut peak = prep.working_bytes();
    let mut longest = LongestStep::default();
    let zonal = inputs.zonal();
    let beyer = inputs.beyer();
    let done = match &beyer {
        Some(b) => step_native(
            &mut prep,
            &source,
            b,
            &inputs.table,
            (cancel, watch),
            &mut peak,
            &mut longest,
        ),
        None => step_native(
            &mut prep,
            &source,
            &zonal,
            &inputs.table,
            (cancel, watch),
            &mut peak,
            &mut longest,
        ),
    };
    if !done {
        return Err(PassError::Cancelled {
            nodes_sampled: u64::from(lattice.len()),
            units: prep.units_done() - u64::from(lattice.len()),
        });
    }
    let units = prep.units_done();
    let cpu = started.elapsed();
    Ok(PassOutput {
        hydrology: prep.finish(),
        cpu,
        sampling,
        longest_sample_step: None,
        slices: 1,
        longest_slice: cpu,
        longest_step: longest.time,
        longest_step_stage: longest.stage,
        peak_bytes: peak,
        units,
        beyer: beyer.is_some(),
        refused,
    })
}

/// A pass opened from its shipped file ([`timefly_worldgen::ready`]) in `cpu`.
fn opened(hydrology: EraHydrology, cpu: Duration, inputs: &HydroInputs) -> PassOutput {
    PassOutput {
        hydrology,
        cpu,
        sampling: Duration::ZERO,
        longest_sample_step: None,
        slices: 1,
        longest_slice: cpu,
        longest_step: Duration::ZERO,
        longest_step_stage: "shipped".to_owned(),
        peak_bytes: 0,
        units: 0,
        beyer: inputs.climate.is_some(),
        refused: None,
    }
}

/// A time-boxed run's step size, adapted to the measured rate.
struct Stepper {
    budget: SharedBudget,
    units: u32,
    longest: LongestStep,
    sampling: Duration,
    longest_sample: Duration,
    steps: u32,
    peak: usize,
}

/// On the M4 a real-bake sample took about 0.14 µs at present, 5.3 µs at 3 Ma and
/// 8.4 µs at 250 Ma. Budget reference nodes at the upper measured ratio. Reported pass
/// units still count actual nodes, as they do on the parallel native path.
fn sample_unit_cost(mode: SourceMode) -> u32 {
    if mode == SourceMode::Reference { 64 } else { 1 }
}

impl Stepper {
    fn new(budget: SharedBudget) -> Self {
        Self {
            budget,
            units: SLICED_FIRST_UNITS,
            longest: LongestStep::default(),
            sampling: Duration::ZERO,
            longest_sample: Duration::ZERO,
            steps: 0,
            peak: 0,
        }
    }

    fn observe(&mut self, units: u64, spent: Duration) {
        let target = self.budget.get().as_secs_f64() / 8.0;
        let grown = f64::from(self.units) * 2.0;
        let next = if spent.is_zero() {
            grown
        } else {
            (units as f64 * target / spent.as_secs_f64()).min(grown)
        };
        self.units = next.clamp(f64::from(SLICED_MIN_UNITS), f64::from(SLICED_MAX_UNITS)) as u32;
    }
}

/// Steps the pass to the end, yielding whenever the slice's budget is spent.
async fn step_sliced<S: NodeSource, C: ClimateSource>(
    prep: &mut HydroPrep,
    source: &S,
    climate: &C,
    table: &ClimateTable,
    slice: &mut Slice<impl Fn() -> Instant>,
    stepper: &mut Stepper,
    sample_cost: u32,
) {
    loop {
        let before = prep.units_done();
        let from = prep.stage_name();
        let t = slice.now();
        let remaining = prep.remaining_samples();
        let (done, work) = if remaining > 0 {
            let nodes = stepper.units.div_ceil(sample_cost).min(remaining);
            let check_every = 32_u32.div_ceil(sample_cost);
            let target = stepper.budget.get() / 8;
            let mut sampled = 0;
            while sampled < nodes {
                let batch = (nodes - sampled).min(check_every);
                prep.step(source, climate, table, batch);
                sampled += batch;
                if sampled < nodes && slice.now() - t >= target {
                    break;
                }
            }
            (false, u64::from(sampled) * u64::from(sample_cost))
        } else {
            let done = prep.step(source, climate, table, stepper.units);
            (done, prep.units_done() - before)
        };
        let spent = slice.now() - t;
        if remaining > 0 {
            stepper.sampling += spent;
            stepper.longest_sample = stepper.longest_sample.max(spent);
        }
        stepper.longest.observe(from, prep.stage_name(), spent);
        stepper.observe(work, spent);
        stepper.steps += 1;
        slice.watch.set(prep.doing());
        // The working bytes walk the basins: measured every 16th step and at the end.
        if done || stepper.steps.is_multiple_of(16) {
            stepper.peak = stepper.peak.max(prep.working_bytes());
        }
        if done {
            return;
        }
        slice.yield_if_spent().await;
    }
}

async fn run_sliced(
    inputs: HydroInputs,
    budget: SharedBudget,
    watch: Watch,
    now: impl Fn() -> Instant + Sync,
) -> Result<PassOutput, PassError> {
    let mut slice = Slice::with_clock(budget.clone(), &now);
    slice.watch = watch;
    let refused = match inputs.ready_era(&mut slice).await {
        Some(Ok(era)) => {
            slice.record();
            return Ok(PassOutput {
                slices: slice.count,
                longest_slice: slice.longest,
                ..opened(era, slice.total, &inputs)
            });
        }
        Some(Err(why)) => Some(why),
        None => None,
    };
    let field = inputs.field()?;
    let (lattice, mode) = inputs.lattice();
    let source = SnapshotSource::new(
        &field,
        &inputs.tiles,
        &inputs.timeline,
        inputs.age.myr(),
        mode,
    );
    let mut prep = HydroPrep::new(lattice, inputs.age);
    let mut stepper = Stepper::new(budget);
    let zonal = inputs.zonal();
    let beyer = inputs.beyer();
    match &beyer {
        Some(b) => {
            step_sliced(
                &mut prep,
                &source,
                b,
                &inputs.table,
                &mut slice,
                &mut stepper,
                sample_unit_cost(mode),
            )
            .await
        }
        None => {
            step_sliced(
                &mut prep,
                &source,
                &zonal,
                &inputs.table,
                &mut slice,
                &mut stepper,
                sample_unit_cost(mode),
            )
            .await
        }
    }
    let units = prep.units_done();
    let hydrology = prep.finish();
    slice.record();
    Ok(PassOutput {
        hydrology,
        cpu: slice.total,
        sampling: stepper.sampling,
        longest_sample_step: Some(stepper.longest_sample),
        slices: slice.count,
        longest_slice: slice.longest,
        longest_step: stepper.longest.time,
        longest_step_stage: stepper.longest.stage,
        peak_bytes: stepper.peak,
        units,
        beyer: beyer.is_some(),
        refused,
    })
}

type RunFuture = Pin<Box<dyn Future<Output = Result<PassOutput, PassError>> + Send>>;

/// A time-boxed pass, like [`BudgetedRun`](crate::region::generate::BudgetedRun): each
/// [`poll_slice`](Self::poll_slice) steps the pass until about its budget has passed (plus at
/// most one step), then returns. Built for the web, where it is polled once per frame; it runs
/// the same on native and is tested there. The result equals [`run_parallel`]'s.
pub struct HydroRun {
    // A `Mutex` only to make the run `Sync` for a Bevy resource; it is never contended.
    future: Mutex<RunFuture>,
    base: Duration,
    budget: SharedBudget,
    watch: Watch,
}

impl HydroRun {
    pub fn new(inputs: HydroInputs, budget: Duration) -> HydroRun {
        Self::with_clock(inputs, budget, Instant::now)
    }

    fn with_clock(
        inputs: HydroInputs,
        budget: Duration,
        now: impl Fn() -> Instant + Send + Sync + 'static,
    ) -> HydroRun {
        let shared = SharedBudget::new(budget);
        let watch = Watch::default();
        HydroRun {
            future: Mutex::new(Box::pin(run_sliced(
                inputs,
                shared.clone(),
                watch.clone(),
                now,
            ))),
            base: budget,
            budget: shared,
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

    pub fn budget(&self) -> Duration {
        self.budget.get()
    }

    /// Runs one slice; `Some` when the pass has finished.
    pub fn poll_slice(&mut self) -> Option<Result<PassOutput, PassError>> {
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

enum Run {
    #[cfg(not(target_arch = "wasm32"))]
    Task {
        task: Task<Result<PassOutput, PassError>>,
        cancel: CancelOnDrop,
        watch: Watch,
    },
    Sliced(HydroRun),
    /// The web's region worker runs it at full speed and sends the era back; the page runs no
    /// pass of its own (2026-12-15: its time-boxed copy took 6–9 s of slices and 130–180 MB of
    /// peak memory, alongside the worker's own).
    Remote(RemoteRun),
}

/// A pass the region worker runs for the page ([`crate::region::worker::start_pass`]).
struct RemoteRun {
    id: u32,
}

impl Drop for RemoteRun {
    fn drop(&mut self) {
        crate::region::worker::forget_era(self.id);
    }
}

/// Native pass tasks running now and the most that ever ran at once.
#[derive(Debug, Default)]
struct TaskGauge {
    live: AtomicU32,
    peak: AtomicU32,
}

/// Counts a task as running until dropped (when its closure returns).
#[cfg(not(target_arch = "wasm32"))]
struct Live(Arc<TaskGauge>);

#[cfg(not(target_arch = "wasm32"))]
impl Live {
    fn enter(gauge: Arc<TaskGauge>) -> Live {
        let now = gauge.live.fetch_add(1, Ordering::SeqCst) + 1;
        gauge.peak.fetch_max(now, Ordering::SeqCst);
        Live(gauge)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Live {
    fn drop(&mut self) {
        self.0.live.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The native pass tasks. A replaced pass's task is cancelled and kept here until it has
/// stopped (within one sample block or one step); the next pass's run starts only then, so two
/// passes never share the pool or hold their working memory at once. On the web a replaced
/// run is a sliced future on the main thread and simply dropped.
#[derive(Resource, Default)]
pub struct HydroTasks {
    gauge: Arc<TaskGauge>,
    draining: Vec<Run>,
    replaced: u32,
    cancelled: u32,
    completed_after_replace: u32,
}

impl HydroTasks {
    /// Pass tasks running now.
    pub fn live(&self) -> u32 {
        self.gauge.live.load(Ordering::SeqCst)
    }

    /// The most pass tasks that ever ran at once.
    pub fn peak(&self) -> u32 {
        self.gauge.peak.load(Ordering::SeqCst)
    }

    /// Running passes replaced by another era's request.
    pub fn replaced(&self) -> u32 {
        self.replaced
    }

    /// Replaced passes that stopped early.
    pub fn cancelled(&self) -> u32 {
        self.cancelled
    }

    /// Replaced passes that finished anyway (their result discarded).
    pub fn completed_after_replace(&self) -> u32 {
        self.completed_after_replace
    }

    /// Cancels a native run and keeps it until it has stopped.
    #[cfg(not(target_arch = "wasm32"))]
    fn stop(&mut self, run: Run) {
        if let Run::Task { cancel, .. } = &run {
            cancel.cancel();
        }
        self.replaced += 1;
        self.draining.push(run);
    }

    /// Whether a replaced task is still stopping.
    pub fn draining(&self) -> bool {
        !self.draining.is_empty()
    }
}

enum ClimateLoads {
    /// For the climate manifest to settle.
    Manifest,
    /// Through the session's [`ClimateGridCache`]: `[younger, older]`, then today's (0 ka) file
    /// for a past age, and each grid once in.
    Grids {
        files: [ClimateFile; 2],
        today: Option<ClimateFile>,
        grids: [Option<Arc<Grid>>; 3],
        weight: f64,
    },
    /// The bracket and its weight, and today's grid.
    Ready(Option<([Arc<Grid>; 2], f64)>, Option<Arc<Grid>>),
}

enum Stage {
    Loading {
        frames: FrameLoads,
        ready: Option<Vec<Option<Arc<Grid>>>>,
        climate: Box<ClimateLoads>,
    },
    Running(Run),
    /// Its run moved to [`HydroTasks`] to stop; the job is being replaced.
    #[cfg(not(target_arch = "wasm32"))]
    Replaced,
}

/// The pass in flight. Replacing or removing it drops its loads and its run (a native task
/// stops at its next step).
#[derive(Resource)]
pub struct HydroJob {
    age: YearsBp,
    started: Instant,
    stage: Stage,
    /// The inputs it does without, cached with its result.
    missing: MissingInputs,
    /// The run's own inputs, kept with its result for the globe's paint
    /// ([`HydroInputs::globe_biomes`]).
    inputs: Option<Arc<HydroInputs>>,
}

impl HydroJob {
    /// Snapshot and stage of the continental pass for diagnostics.
    pub fn progress(&self) -> (YearsBp, &'static str) {
        let stage = match &self.stage {
            Stage::Loading { ready: None, .. } => "loading frames",
            Stage::Loading { climate, .. } if !matches!(**climate, ClimateLoads::Ready(..)) => {
                "loading climate"
            }
            Stage::Loading { .. } => "waiting for overview, shipped pass or previous task",
            Stage::Running(_) => "running",
            #[cfg(not(target_arch = "wasm32"))]
            Stage::Replaced => "replaced",
        };
        (self.age, stage)
    }

    /// What the pass of `age` does now, for the player whose region waits on it; `None` for
    /// another era's.
    pub(crate) fn doing(&self, age: YearsBp) -> Option<Doing> {
        if super::key(age) != super::key(self.age) {
            return None;
        }
        let said = match &self.stage {
            Stage::Running(run) => run.doing(),
            _ => None,
        };
        Some(said.unwrap_or(Step::Maps.into()))
    }
}

impl Run {
    fn doing(&self) -> Option<Doing> {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Run::Task { watch, .. } => watch.get(),
            Run::Sliced(run) => run.watch.get(),
            Run::Remote(remote) => crate::region::worker::doing(remote.id),
        }
    }
}

/// Applies this frame's [`HydroRequested`] messages in order ([`admit`]) and starts the
/// admitted pass's loads.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn start_hydro_requests(
    mut requests: MessageReader<HydroRequested>,
    settings: Res<HydroSettings>,
    mut cache: ResMut<HydroCache>,
    globe: Option<Res<GlobeData>>,
    server: Res<AssetServer>,
    mut frame_cache: ResMut<FrameCache>,
    clock: Res<LoadClock>,
    mut commands: Commands,
    job: Option<ResMut<HydroJob>>,
    mut tasks: ResMut<HydroTasks>,
    mut shipped: ResMut<ShippedFile>,
) {
    let mut start = None;
    for request in requests.read() {
        if !settings.enabled || globe.is_none() {
            debug!(
                ?request,
                "continental pass requested while disabled or before the globe data; ignored"
            );
            continue;
        }
        let settled = matches!(
            cache.request_status(request.age, clock.elapsed_s),
            super::HydroStatus::Ready(_) | super::HydroStatus::Failed
        );
        match admit(cache.running, settled, request) {
            Admit::Start => {
                cache.running = Some(RunningPass {
                    age: request.age,
                    purpose: request.purpose,
                });
                start = Some(request.age);
            }
            Admit::Upgrade => {
                if let Some(r) = cache.running.as_mut() {
                    r.purpose = HydroPurpose::Region;
                }
            }
            Admit::Ignore => {}
        }
    }
    let (Some(age), Some(globe)) = (start, globe) else {
        return;
    };
    // A running native task is cancelled and kept until it stops ([`HydroTasks`]).
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(mut old) = job
        && matches!(old.stage, Stage::Running(Run::Task { .. }))
        && let Stage::Running(run) = std::mem::replace(&mut old.stage, Stage::Replaced)
    {
        debug!(
            age_years = old.age.0,
            "continental pass replaced; its task is stopping"
        );
        tasks.stop(run);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (job, &mut tasks);
    if settings.shipped {
        shipped.want(&server, age, clock.elapsed_s);
    }
    let frames = FrameLoads::start(
        &globe,
        age.myr(),
        &server,
        &mut frame_cache,
        clock.elapsed_s,
    );
    commands.insert_resource(HydroJob {
        age,
        started: Instant::now(),
        stage: Stage::Loading {
            frames,
            ready: None,
            climate: Box::new(ClimateLoads::Manifest),
        },
        missing: MissingInputs::default(),
        inputs: None,
    });
}

/// Ends the job as failed: a `warn`, [`HydroPassFailed`], and the era marked failed.
fn fail(
    commands: &mut Commands,
    cache: &mut HydroCache,
    failed: &mut MessageWriter<HydroPassFailed>,
    age: YearsBp,
    reason: HydroFailure,
    now_s: f64,
) {
    commands.remove_resource::<HydroJob>();
    cache.running = None;
    let retry_at_s = cache.mark_failed(age, &reason, now_s);
    failed.write(HydroPassFailed {
        age,
        reason,
        retry_at_s,
    });
}

/// Takes in replaced tasks that have stopped.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn poll_replaced(mut tasks: ResMut<HydroTasks>) {
    let tasks = &mut *tasks;
    let (mut cancelled, mut completed) = (0, 0);
    tasks.draining.retain_mut(|run| match run {
        Run::Task { task, .. } => match bevy::tasks::futures::check_ready(task) {
            None => true,
            Some(Err(PassError::Cancelled {
                nodes_sampled,
                units,
            })) => {
                debug!(nodes_sampled, units, "replaced continental pass stopped");
                cancelled += 1;
                false
            }
            Some(Ok(_)) => {
                completed += 1;
                false
            }
            Some(Err(PassError::Field(_) | PassError::MissingFrame(_))) => false,
        },
        Run::Sliced(_) | Run::Remote(_) => false,
    });
    tasks.cancelled += cancelled;
    tasks.completed_after_replace += completed;
}

/// The web drops a replaced sliced run at once: nothing is ever kept to stop.
#[cfg(target_arch = "wasm32")]
pub(super) fn poll_replaced(mut tasks: ResMut<HydroTasks>) {
    tasks.draining.clear();
}

/// Moves the climate loads on; an unavailable manifest or a grid that fails makes this pass use
/// zonal climate, recorded in `missing`.
#[expect(clippy::too_many_arguments, reason = "the loads and their sources")]
fn advance_climate(
    loads: &mut ClimateLoads,
    missing: &mut MissingInputs,
    age: YearsBp,
    index: &ClimateIndex,
    cache: &mut ClimateGridCache,
    server: &AssetServer,
    grids: &mut Assets<CpuGrid>,
    now_s: f64,
) {
    if let ClimateLoads::Manifest = loads {
        if !index.settled() {
            return;
        }
        let Some(manifest) = index.manifest() else {
            missing.climate_manifest = true;
            *loads = ClimateLoads::Ready(None, None);
            return;
        };
        *loads = match manifest.bracket(age) {
            None => ClimateLoads::Ready(None, None),
            Some(([younger, older], weight)) => ClimateLoads::Grids {
                files: [younger.clone(), older.clone()],
                today: manifest.today().filter(|_| age.0 > 0.0).cloned(),
                grids: [None, None, None],
                weight,
            },
        };
    }
    let ClimateLoads::Grids {
        files,
        today,
        grids: got,
        weight,
    } = loads
    else {
        return;
    };
    for (slot, file) in files.iter().chain(today.as_ref()).enumerate() {
        if got[slot].is_some() {
            continue;
        }
        match cache.fetch(server, grids, file, now_s) {
            GridFetch::Ready(grid) => got[slot] = Some(grid),
            GridFetch::Pending => {}
            GridFetch::Failed => {
                missing.climate_grids.push(file.path());
                *loads = ClimateLoads::Ready(None, None);
                return;
            }
        }
    }
    if let [Some(young), Some(old), now] = &*got
        && (today.is_none() || now.is_some())
    {
        *loads = ClimateLoads::Ready(Some(([young.clone(), old.clone()], *weight)), now.clone());
    }
}

/// Moves the job's loads on and, once the frames, the climate and the overview are in, starts
/// its run.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn advance_hydro_job(
    job: Option<ResMut<HydroJob>>,
    mut commands: Commands,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut frame_cache: ResMut<FrameCache>,
    mut tile_cache: ResMut<TileCache>,
    index: Res<TileIndex>,
    climate_index: Res<ClimateIndex>,
    mut climate_grids: ResMut<ClimateGridCache>,
    globe: Option<Res<GlobeData>>,
    settings: Res<HydroSettings>,
    mut cache: ResMut<HydroCache>,
    mut failed: MessageWriter<HydroPassFailed>,
    clock: Res<LoadClock>,
    tasks: Res<HydroTasks>,
    mut shipped: ResMut<ShippedFile>,
) {
    let now_s = clock.elapsed_s;
    let Some(mut job) = job else { return };
    let age = job.age;
    let HydroJob {
        stage,
        missing,
        inputs: kept,
        ..
    } = &mut *job;
    let Stage::Loading {
        frames,
        ready,
        climate,
    } = stage
    else {
        return;
    };
    if ready.is_none() {
        match frames.poll(&server, &mut grids, &mut frame_cache, now_s) {
            None => {}
            Some(Ok(f)) => *ready = Some(f),
            Some(Err(why)) => {
                return fail(
                    &mut commands,
                    &mut cache,
                    &mut failed,
                    age,
                    why.into(),
                    now_s,
                );
            }
        }
    }
    advance_climate(
        climate,
        missing,
        age,
        &climate_index,
        &mut climate_grids,
        &server,
        &mut grids,
        now_s,
    );
    let ClimateLoads::Ready(beyer, beyer_today) = &mut **climate else {
        return;
    };
    // Nobody waits for a prefetch, so it waits for its file.
    let region_waits = cache
        .running
        .is_some_and(|r| r.purpose == HydroPurpose::Region);
    let for_file = shipped.coming(age) && !region_waits;
    // Never two passes at once: a replaced task must have stopped first.
    if ready.is_none() || for_file || !index.overview_settled() || tasks.draining() {
        return;
    }
    let Some(globe) = globe else {
        return fail(
            &mut commands,
            &mut cache,
            &mut failed,
            age,
            HydroFailure::GlobeUnavailable,
            now_s,
        );
    };
    let tiles = tile_cache.tile_set(&[]);
    // Only the oldest eras sample the globe's reference surface instead of present-day terrain.
    missing.overview = !tiles.has_overview()
        && hydro_lattice_for(&globe.timeline, age.myr(), settings.sizes).1 != SourceMode::Reference;
    let inputs = HydroInputs {
        age,
        sizes: settings.sizes,
        timeline: globe.timeline.clone(),
        crust: globe.crust.clone(),
        tiles,
        frames: ready.take().expect("checked above"),
        climate: beyer.take(),
        climate_today: beyer_today.take(),
        table: climate_table(),
        ready: shipped.take(age),
    };
    *kept = Some(Arc::new(inputs.clone()));
    *stage = Stage::Running(start_run(inputs, &tasks));
}

/// Starts the run: in the region worker or in slices on the web, a task natively.
fn start_run(inputs: HydroInputs, tasks: &HydroTasks) -> Run {
    if cfg!(target_arch = "wasm32")
        && let Some(id) = crate::region::worker::start_pass(&inputs)
    {
        return Run::Remote(RemoteRun { id });
    }
    start_task(inputs, tasks)
}

/// Opens an era's shipped file that came while its pass was being worked out for a region: the
/// run starts over on it, which takes a small part of a second.
pub(super) fn open_late_file(
    job: Option<ResMut<HydroJob>>,
    mut shipped: ResMut<ShippedFile>,
    mut tasks: ResMut<HydroTasks>,
) {
    let Some(mut job) = job else { return };
    let age = job.age;
    let HydroJob { stage, inputs, .. } = &mut *job;
    let (Stage::Running(run), Some(inputs)) = (stage, inputs) else {
        return;
    };
    // A run that started with its file has taken it.
    let Some(file) = shipped.take(age) else {
        return;
    };
    debug!(age_years = age.0, "the shipped pass came; opening it");
    let inputs = Arc::make_mut(inputs);
    inputs.ready = Some(file);
    let old = std::mem::replace(run, start_run(inputs.clone(), &tasks));
    // The old task has at most a block left to do, beside a run that only opens a file.
    #[cfg(not(target_arch = "wasm32"))]
    tasks.stop(old);
    #[cfg(target_arch = "wasm32")]
    let _ = (old, &mut tasks);
}

/// A pass the region worker ran, as the page's own runs report theirs: its compute is the
/// worker's (`ms`), with no slices on the page.
fn remote_output(era: Arc<EraHydrology>, ms: f64, inputs: Option<&HydroInputs>) -> PassOutput {
    let cpu = Duration::from_secs_f64(ms.max(0.0) / 1e3);
    PassOutput {
        // The page decoded its own copy, so it holds the only reference.
        hydrology: Arc::try_unwrap(era).unwrap_or_else(|era| (*era).clone()),
        cpu,
        sampling: Duration::ZERO,
        longest_sample_step: None,
        slices: 0,
        longest_slice: Duration::ZERO,
        longest_step: Duration::ZERO,
        longest_step_stage: "in the worker".to_owned(),
        peak_bytes: 0,
        units: 0,
        beyer: inputs.is_some_and(|i| i.climate.is_some()),
        refused: None,
    }
}

/// The native run: a task on the async compute pool.
#[cfg(not(target_arch = "wasm32"))]
fn start_task(inputs: HydroInputs, tasks: &HydroTasks) -> Run {
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let gauge = tasks.gauge.clone();
    let watch = Watch::default();
    let told = watch.clone();
    Run::Task {
        task: bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
            let _live = Live::enter(gauge);
            run_watched(&inputs, &flag, &told)
        }),
        cancel: CancelOnDrop(cancel),
        watch,
    }
}

/// The web's page has no task pool threads: it runs the pass in slices.
#[cfg(target_arch = "wasm32")]
fn start_task(inputs: HydroInputs, _tasks: &HydroTasks) -> Run {
    Run::Sliced(HydroRun::new(
        inputs,
        Duration::from_secs_f64(WEB_HYDRO_BUDGET_MS / 1000.0),
    ))
}

/// Polls the run (one slice on the web, at the large budget while no region is on screen) and
/// takes in its result.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn poll_hydro_run(
    job: Option<ResMut<HydroJob>>,
    mut commands: Commands,
    mut cache: ResMut<HydroCache>,
    mut finished: MessageWriter<HydroPassFinished>,
    mut failed: MessageWriter<HydroPassFailed>,
    mut metrics: Option<ResMut<Messages<super::HydroPassMetrics>>>,
    mut notices: Option<ResMut<Messages<super::HydroPassNotice>>>,
    clock: Res<LoadClock>,
    pace: GenPace,
) {
    let Some(mut job) = job else { return };
    let age = job.age;
    let HydroJob { stage, inputs, .. } = &mut *job;
    let Stage::Running(run) = stage else {
        return;
    };
    let mut platform = if cfg!(target_arch = "wasm32") {
        "web"
    } else {
        "native"
    };
    let result = match run {
        #[cfg(not(target_arch = "wasm32"))]
        Run::Task { task, .. } => bevy::tasks::futures::check_ready(task),
        Run::Remote(remote) => match crate::region::worker::take_era(remote.id) {
            None => return,
            Some(Ok((era, ms))) => {
                platform = "web worker";
                Some(Ok(remote_output(era, ms, inputs.as_deref())))
            }
            Some(Err(why)) => {
                // The page runs it after all, from the start.
                if let Some(notices) = notices.as_mut() {
                    notices.write(super::HydroPassNotice::WorkerFallback {
                        age,
                        error: why.clone(),
                    });
                }
                let Some(inputs) = inputs.as_deref() else {
                    return;
                };
                *run = Run::Sliced(HydroRun::new(
                    inputs.clone(),
                    Duration::from_secs_f64(WEB_HYDRO_BUDGET_MS / 1000.0),
                ));
                return;
            }
        },
        Run::Sliced(run) => {
            let budget = pace.budget(run.base_budget(), false);
            if run.budget() != budget {
                trace!(
                    budget_ms = budget.as_secs_f64() * 1e3,
                    large = pace.is_large(),
                    "continental pass budget"
                );
                run.set_budget(budget);
            }
            run.poll_slice()
        }
    };
    let Some(result) = result else { return };
    let out = match result {
        Ok(out) => out,
        Err(PassError::Cancelled {
            nodes_sampled,
            units,
        }) => {
            debug!(nodes_sampled, units, "continental pass cancelled");
            commands.remove_resource::<HydroJob>();
            cache.running = None;
            return;
        }
        Err(why) => {
            return fail(
                &mut commands,
                &mut cache,
                &mut failed,
                age,
                why.into(),
                clock.elapsed_s,
            );
        }
    };
    let wall = job.started.elapsed();
    let ms = |d: Duration| u32::try_from(d.as_millis()).unwrap_or(u32::MAX);
    let h = &out.hydrology;
    let event = HydroPassFinished {
        age,
        wall_ms: ms(wall),
        beyer_rainfall: out.beyer,
        cpu_ms: ms(out.cpu),
        slices: out.slices,
        nodes: h.lattice.len(),
        river_nodes: u32::try_from(h.rivers.nodes().len()).unwrap_or(u32::MAX),
        lakes: u32::try_from(h.lakes.len()).unwrap_or(u32::MAX),
        platform,
    };
    if let Some(metrics) = metrics.as_mut() {
        metrics.write(super::HydroPassMetrics {
            age,
            wall_ms: event.wall_ms,
            cpu_ms: event.cpu_ms,
            sampling_ms: ms(out.sampling),
            longest_sample_step_ms: out.longest_sample_step.map(|d| d.as_secs_f64() * 1e3),
            slices: event.slices,
            longest_slice_ms: out.longest_slice.as_secs_f64() * 1e3,
            longest_step_ms: out.longest_step.as_secs_f64() * 1e3,
            longest_step_stage: out.longest_step_stage.clone(),
            nodes: event.nodes,
            river_nodes: event.river_nodes,
            lakes: event.lakes,
            units: out.units,
            working_bytes: out.peak_bytes,
            result_bytes: h.bytes(),
            beyer_rainfall: out.beyer,
            platform,
        });
    }
    if let Some(notices) = notices.as_mut() {
        if let Some(why) = &out.refused {
            notices.write(super::HydroPassNotice::ShippedRefused {
                age,
                error: why.to_string(),
            });
        }
        for name in &h.unplaced_lake_levels {
            notices.write(super::HydroPassNotice::UnplacedLakeLevel {
                age,
                lake: name.clone(),
            });
        }
    }
    cache.running = None;
    #[cfg(target_arch = "wasm32")]
    {
        let had_file = job.inputs.as_ref().is_some_and(|i| i.ready.is_some());
        if (!had_file || out.refused.is_some()) && !job.missing.any() {
            super::saved::keep(h);
        }
    }
    if job.missing.any()
        && let Some(notices) = notices.as_mut()
    {
        notices.write(super::HydroPassNotice::MissingInputs {
            age,
            missing: format!("{:?}", job.missing),
        });
    }
    // The cache needn't hold the file too.
    let mut inputs = job.inputs.take();
    if let Some(inputs) = &mut inputs {
        Arc::make_mut(inputs).ready = None;
    }
    cache.insert_with_inputs(
        Arc::new(out.hydrology),
        std::mem::take(&mut job.missing),
        inputs,
    );
    finished.write(event);
    commands.remove_resource::<HydroJob>();
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    use bevy::asset::AssetMetaCheck;
    use bevy::state::app::StatesPlugin;
    use timefly_core::formats::read_tfgrid;
    use timefly_core::geodynamics::CrustModel;
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{CubeLattice, LatticeSizes};
    use timefly_core::region::coarse::{FieldError, frames_needed};
    use timefly_core::region::tiles::TileSet;
    use timefly_core::surface::Timeline;

    use super::*;
    use crate::data::{GlobeDataPlugin, GlobeLoadState};
    use crate::hydro::climate::ClimateManifest;

    fn tiny_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../timefly/tests/assets")
    }

    /// The tiny bake's timeline and plates, through the globe data plugin.
    fn tiny_globe() -> (Arc<Timeline>, Arc<CrustModel>) {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: tiny_root().to_string_lossy().into_owned(),
                meta_check: AssetMetaCheck::Never,
                ..default()
            },
            ImagePlugin::default(),
            StatesPlugin,
            GlobeDataPlugin::default(),
        ));
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        loop {
            app.update();
            match *app.world().resource::<State<GlobeLoadState>>().get() {
                GlobeLoadState::Ready => break,
                GlobeLoadState::Failed => panic!("the tiny bake failed to load"),
                GlobeLoadState::Loading => {}
            }
            assert!(std::time::Instant::now() < deadline, "globe still loading");
            std::thread::sleep(Duration::from_millis(1));
        }
        let data = app.world().resource::<GlobeData>();
        (data.timeline.clone(), data.crust.clone())
    }

    fn read(path: &str) -> Grid {
        read_tfgrid(&std::fs::read(tiny_root().join(path)).unwrap()).unwrap()
    }

    /// The tiny bake's inputs for `years`, read straight from the files, with Beyer's climate.
    pub(crate) fn tiny_inputs(years: f64, sizes: LatticeSizes) -> HydroInputs {
        let (timeline, crust) = tiny_globe();
        let manifest: serde_json::Value = serde_json::from_slice(
            &std::fs::read(tiny_root().join("data/globe/manifest.json")).unwrap(),
        )
        .unwrap();
        let frames = manifest["frames"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let file = f["file"].as_str().unwrap();
                Some(Arc::new(read(&format!("data/globe/{file}"))))
            })
            .collect();
        let mut tiles = TileSet::new();
        tiles
            .set_overview(read(crate::region::tiles::OVERVIEW_PATH))
            .unwrap();
        let climate = ClimateManifest::parse(
            &std::fs::read(tiny_root().join(crate::hydro::climate::CLIMATE_MANIFEST_PATH)).unwrap(),
        )
        .unwrap();
        let ([y, o], w) = climate.bracket(YearsBp(years)).unwrap();
        HydroInputs {
            age: YearsBp(years),
            sizes,
            timeline,
            crust,
            tiles,
            frames,
            climate: Some(([Arc::new(read(&y.path())), Arc::new(read(&o.path()))], w)),
            climate_today: climate.today().map(|t| Arc::new(read(&t.path()))),
            table: climate_table(),
            ready: None,
        }
    }

    /// `era` as the site ships it.
    pub(crate) fn shipped_file(era: &EraHydrology) -> Arc<[u8]> {
        let level = ruzstd::encoding::CompressionLevel::Fastest;
        ruzstd::encoding::compress_to_vec(&era.pack()[..], level).into()
    }

    /// `era` with a name that no pass gives, to tell a shipped one from the pass's own, and its
    /// anchors as a file holds them.
    pub(crate) fn as_shipped(mut era: EraHydrology) -> EraHydrology {
        era.unplaced_lake_levels.push("shipped".to_owned());
        EraHydrology::unpack(&era.pack()).unwrap()
    }

    /// Every run opens the pass shipped for its age, and works the pass out where the file is
    /// broken or another age's.
    #[test]
    fn a_shipped_pass_is_opened_and_a_wrong_one_worked_out() {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let sizes = LatticeSizes {
            recent_n: 16,
            deep_n: 8,
        };
        let mut inputs = tiny_inputs(0.0, sizes);
        let run = |inputs: &HydroInputs| {
            let native = run_parallel(inputs, &AtomicBool::new(false)).unwrap();
            let mut sliced = HydroRun::new(inputs.clone(), Duration::from_micros(50));
            let sliced: PassOutput = std::iter::repeat_with(|| sliced.poll_slice())
                .find_map(|done| done)
                .unwrap()
                .unwrap();
            assert_eq!(native.hydrology, sliced.hydrology);
            assert_eq!(native.units, sliced.units);
            native
        };
        let worked_out = run(&inputs);
        assert!(worked_out.units > 0);
        let shipped = as_shipped(worked_out.hydrology.clone());
        assert!(!shipped.rivers.nodes().is_empty());
        inputs.ready = Some(shipped_file(&shipped));
        let opened = run(&inputs);
        assert_eq!(opened.hydrology, shipped);
        assert_eq!(opened.units, 0);
        // As a browser saves one.
        inputs.ready = Some(shipped.to_bytes().into());
        assert_eq!(run(&inputs).hydrology, shipped);

        let mut other = shipped.clone();
        other.age = YearsBp(35.0);
        let whole = shipped_file(&shipped);
        for wrong in [
            shipped_file(&other),
            whole[..whole.len() / 2].into(),
            Arc::from(&b"<!doctype html>"[..]),
        ] {
            inputs.ready = Some(wrong);
            let out = run(&inputs);
            assert_eq!(out.hydrology, worked_out.hydrology);
            assert!(out.refused.is_some());
        }
    }

    /// A shipped file that comes while the pass is worked out is opened instead, and the cache
    /// keeps no copy of it.
    #[test]
    fn a_late_shipped_pass_takes_over_the_run() {
        use bevy::ecs::system::RunSystemOnce;

        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let sizes = LatticeSizes {
            recent_n: 64,
            deep_n: 8,
        };
        let inputs = tiny_inputs(0.0, sizes);
        let age = inputs.age;
        let worked_out = run_parallel(&inputs, &AtomicBool::new(false)).unwrap();
        let era = as_shipped(worked_out.hydrology);
        let mut world = World::new();
        world.init_resource::<HydroCache>();
        world.init_resource::<LoadClock>();
        world.init_resource::<Messages<HydroPassFinished>>();
        world.init_resource::<Messages<HydroPassFailed>>();
        let tasks = HydroTasks::default();
        world.insert_resource(HydroJob {
            age,
            started: Instant::now(),
            stage: Stage::Running(start_task(inputs.clone(), &tasks)),
            missing: MissingInputs::default(),
            inputs: Some(Arc::new(inputs)),
        });
        world.insert_resource(tasks);
        world.insert_resource(ShippedFile::arrived(age, shipped_file(&era)));
        world.run_system_once(open_late_file).unwrap();
        assert_eq!(world.resource::<HydroTasks>().replaced(), 1);
        // Once only: the file is taken.
        world.run_system_once(open_late_file).unwrap();
        assert_eq!(world.resource::<HydroTasks>().replaced(), 1);

        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        while world.contains_resource::<HydroJob>() {
            world.run_system_once(poll_hydro_run).unwrap();
            assert!(std::time::Instant::now() < deadline, "the file isn't open");
            std::thread::sleep(Duration::from_millis(1));
        }
        let cache = world.resource::<HydroCache>();
        let (hydrology, inputs) = cache.with_inputs(age).unwrap();
        assert_eq!(*hydrology, era);
        assert!(inputs.ready.is_none());
    }

    #[test]
    fn node_blocks_cover_in_order() {
        assert_eq!(node_blocks(10, 4), vec![0..4, 4..8, 8..10]);
        assert!(node_blocks(0, 4).is_empty());
        assert_eq!(node_blocks(3, 0), vec![0..1, 1..2, 2..3]);
    }

    /// A time-boxed run at 2 ms: no slice runs past the budget by more than one step's
    /// measured maximum, and the result is the native task's, bit for bit.
    #[test]
    fn web_slices_respect_the_budget() {
        // 15 ka: a bridge era of the tiny timeline, on a lattice big enough to span many 2 ms
        // slices, with Beyer's climate between the 10 and 21 ka grids.
        let sizes = LatticeSizes {
            recent_n: 128,
            deep_n: 16,
        };
        let inputs = tiny_inputs(15.0e3, sizes);
        assert!(inputs.climate.as_ref().is_some_and(|(_, w)| *w > 0.0));
        let expected = run_parallel(&inputs, &AtomicBool::new(false)).unwrap();
        let budget = Duration::from_millis(2);
        // One clock tick per observation, including step start, step end, and the budget
        // check. Only the run advances this clock, so time descheduled cannot extend a poll.
        let tick = Duration::from_micros(250);
        let ticks = Arc::new(AtomicU32::new(0));
        let clock_ticks = ticks.clone();
        let epoch = Instant::now();
        let mut run = HydroRun::with_clock(inputs, budget, move || {
            epoch + tick * clock_ticks.fetch_add(1, Ordering::Relaxed)
        });
        let mut polls = 0;
        let out = loop {
            let before = ticks.load(Ordering::Relaxed);
            let result = run.poll_slice();
            polls += 1;
            // The first observation starts the slice. Sampling checks the time inside
            // the step too. A pending poll returns at the first exhausted slice check.
            let spent = tick * (ticks.load(Ordering::Relaxed) - before - 1);
            assert!(spent < budget + 3 * tick, "poll {polls} spent {spent:?}");
            if let Some(result) = result {
                break result.unwrap();
            }
            assert!(spent >= budget, "poll {polls} yielded early at {spent:?}");
        };
        assert_eq!(out.hydrology, expected.hydrology);
        assert!(!out.hydrology.rivers.nodes().is_empty());
        assert!(polls > 3);
        assert_eq!(out.slices, polls);
        // A clock read costs one tick. At this budget the first inner sample check
        // reaches the step deadline, followed by the end-of-step reading.
        assert_eq!(out.longest_step, 2 * tick);
        assert_eq!(out.longest_sample_step, Some(2 * tick));
        assert!(out.sampling >= 2 * tick && out.sampling <= out.cpu);
        assert_eq!(out.units, expected.units);
    }

    /// The first part of the lattice is cheap enough for the stepper to ramp up. From
    /// node 8192 onward a sample takes 100 times longer, including mid-step.
    #[test]
    fn sample_steps_stop_on_time_when_the_source_turns_costly() {
        use timefly_core::geo::RenderDir;
        use timefly_core::hydrology::NodeSample;

        #[derive(Default)]
        struct TimedSource {
            calls: AtomicU32,
            nanos: AtomicU32,
        }

        impl NodeSource for TimedSource {
            fn node(&self, _: RenderDir) -> NodeSample {
                let call = self.calls.fetch_add(1, Ordering::Relaxed);
                let nanos = if call < 8192 { 500 } else { 50_000 };
                self.nanos.fetch_add(nanos, Ordering::Relaxed);
                NodeSample {
                    elevation_m: 10.0,
                    ice: 0.0,
                }
            }

            fn data_lakes(&self) -> bool {
                false
            }
        }

        let lattice = CubeLattice { n: 64 };
        let age = YearsBp(250e6);
        let table = climate_table();
        let climate = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        let mut reference = HydroPrep::new(lattice, age);
        let source = TimedSource::default();
        while !reference.step(&source, &climate, &table, NATIVE_STEP_UNITS) {}
        let units = reference.units_done();
        let expected = reference.finish();

        for mode in [SourceMode::Recent, SourceMode::Reference] {
            let source = TimedSource::default();
            let epoch = Instant::now();
            let now =
                || epoch + Duration::from_nanos(u64::from(source.nanos.load(Ordering::Relaxed)));
            let budget = Duration::from_millis(6);
            let shared = SharedBudget::new(budget);
            let mut slice = Slice::with_clock(shared.clone(), now);
            let mut stepper = Stepper::new(shared);
            let mut prep = HydroPrep::new(lattice, age);
            {
                let mut future = std::pin::pin!(step_sliced(
                    &mut prep,
                    &source,
                    &climate,
                    &table,
                    &mut slice,
                    &mut stepper,
                    sample_unit_cost(mode),
                ));
                let mut cx = Context::from_waker(Waker::noop());
                while future.as_mut().poll(&mut cx).is_pending() {}
            }
            assert!(slice.count > 1);
            assert!(stepper.longest.time > Duration::ZERO);
            assert!(
                stepper.longest.time <= budget / 2,
                "{mode:?}: {:?}",
                stepper.longest
            );
            assert_eq!(prep.units_done(), units);
            assert_eq!(prep.finish(), expected);
        }
    }

    #[test]
    fn both_passes_say_what_they_are_at_as_they_go() {
        let sizes = LatticeSizes {
            recent_n: 16,
            deep_n: 8,
        };
        let mut run = HydroRun::new(tiny_inputs(0.0, sizes), Duration::ZERO);
        assert_eq!(run.watch.get(), None);
        let mut said = Vec::new();
        while run.poll_slice().is_none() {
            said.extend(run.watch.get());
        }
        assert!(said.is_sorted(), "{said:?}");
        let steps: std::collections::BTreeSet<_> = said.iter().map(|d| d.step).collect();
        for step in [Step::Continents, Step::Slopes, Step::Rain, Step::Rivers] {
            assert!(steps.contains(&step), "{step:?}: {steps:?}");
        }
        let mut sampling = said.iter().filter(|d| d.step == Step::Continents);
        assert!(sampling.clone().all(|d| d.percent.is_some()));
        assert!(sampling.next_back().unwrap().percent > said[0].percent);

        let watch = Watch::default();
        run_watched(&tiny_inputs(0.0, sizes), &AtomicBool::new(false), &watch).unwrap();
        assert!(watch.get().unwrap().step > Step::Continents);
    }

    #[test]
    fn native_and_sliced_passes_preserve_field_errors_through_completion() {
        use std::error::Error;
        let mut inputs = tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let frame = frames_needed(&inputs.timeline, 0.0)[0];
        let mut bad = inputs.frames[frame].take().unwrap();
        Arc::make_mut(&mut bad).channels = 0;
        for (grid, want) in [
            (None, PassError::MissingFrame(frame)),
            (Some(bad), PassError::Field(FieldError::BadFrame { frame })),
        ] {
            inputs.frames[frame] = grid;
            assert_eq!(
                run_parallel(&inputs, &AtomicBool::new(false)).unwrap_err(),
                want
            );
            let age = inputs.age;
            let mut app = App::new();
            app.init_resource::<LoadClock>()
                .init_resource::<HydroCache>()
                .add_message::<HydroPassFinished>()
                .add_message::<HydroPassFailed>()
                .insert_resource(HydroJob {
                    age,
                    started: Instant::now(),
                    stage: Stage::Running(Run::Sliced(HydroRun::new(
                        inputs.clone(),
                        Duration::from_millis(2),
                    ))),
                    missing: MissingInputs::default(),
                    inputs: None,
                })
                .add_systems(Update, poll_hydro_run);
            app.update();
            assert!(!app.world().contains_resource::<HydroJob>());
            assert_eq!(
                app.world().resource::<HydroCache>().status(age),
                crate::hydro::HydroStatus::Failed
            );
            let events = app.world().resource::<Messages<HydroPassFailed>>();
            let mut failures = events.iter_current_update_messages();
            let failure = failures.next().unwrap();
            assert_eq!(failure.age, age);
            let pass = failure
                .reason
                .source()
                .unwrap()
                .downcast_ref::<PassError>()
                .unwrap();
            assert_eq!(pass, &want);
            if let PassError::Field(field) = &want {
                assert_eq!(
                    pass.source().unwrap().downcast_ref::<FieldError>(),
                    Some(field)
                );
            }
            assert!(failures.next().is_none());
        }
    }

    /// The diagnostics name each stage a pass goes through.
    #[test]
    fn progress_names_the_pass_stage() {
        let inputs = tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let age = inputs.age;
        let job = |stage| HydroJob {
            age,
            started: Instant::now(),
            stage,
            missing: MissingInputs::default(),
            inputs: None,
        };
        let loading = |ready, climate| Stage::Loading {
            frames: FrameLoads::default(),
            ready,
            climate: Box::new(climate),
        };
        let stages = [
            (
                loading(None, ClimateLoads::Ready(None, None)),
                "loading frames",
            ),
            (
                loading(Some(Vec::new()), ClimateLoads::Manifest),
                "loading climate",
            ),
            (
                loading(Some(Vec::new()), ClimateLoads::Ready(None, None)),
                "waiting for overview, shipped pass or previous task",
            ),
            (
                Stage::Running(Run::Sliced(HydroRun::new(inputs, Duration::from_millis(2)))),
                "running",
            ),
            #[cfg(not(target_arch = "wasm32"))]
            (Stage::Replaced, "replaced"),
        ];
        for (stage, name) in stages {
            assert_eq!(job(stage).progress(), (age, name));
        }
    }

    /// A running pass whose own task reports `Cancelled` leaves the era absent (a later request
    /// may run it), never failed, and sends no failure. The review of #34 found the old test of
    /// this arm could not reach it: a replaced task is polled by `poll_replaced` instead.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_cancelled_running_pass_leaves_its_era_absent() {
        let inputs = tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 16,
                deep_n: 8,
            },
        );
        let age = inputs.age;
        let flag = Arc::new(AtomicBool::new(true));
        let cancelled = flag.clone();
        let pool = bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let task = pool.spawn(async move { run_parallel(&inputs, &cancelled) });
        let mut app = App::new();
        app.init_resource::<LoadClock>()
            .init_resource::<HydroCache>()
            .add_message::<HydroPassFinished>()
            .add_message::<HydroPassFailed>()
            .insert_resource(HydroJob {
                age,
                started: Instant::now(),
                stage: Stage::Running(Run::Task {
                    task,
                    cancel: CancelOnDrop(flag),
                    watch: Watch::default(),
                }),
                missing: MissingInputs::default(),
                inputs: None,
            })
            .add_systems(Update, poll_hydro_run);
        app.world_mut().resource_mut::<HydroCache>().running = Some(RunningPass {
            age,
            purpose: HydroPurpose::Region,
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while app.world().contains_resource::<HydroJob>() {
            app.update();
            assert!(std::time::Instant::now() < deadline, "the task never ended");
            std::thread::sleep(Duration::from_millis(1));
        }
        let cache = app.world().resource::<HydroCache>();
        assert_eq!(cache.status(age), crate::hydro::HydroStatus::Absent);
        assert!(cache.running().is_none());
        assert_eq!(app.world().resource::<Messages<HydroPassFailed>>().len(), 0);
    }

    /// A cancelled run samples nothing more: each block checks the flag before sampling.
    #[test]
    fn a_cancelled_task_stops_before_sampling() {
        let inputs = tiny_inputs(
            0.0,
            LatticeSizes {
                recent_n: 64,
                deep_n: 8,
            },
        );
        let err = run_parallel(&inputs, &AtomicBool::new(true)).unwrap_err();
        assert_eq!(
            err,
            PassError::Cancelled {
                nodes_sampled: 0,
                units: 0
            }
        );
        assert_eq!(err.to_string(), "cancelled");
    }

    /// Rivers and lakes Task 10, fix round 1: on real data a unit's cost varies about 25×
    /// inside one stage (3–110 ns natively), so a step sized from cheap units ran 20–30 ms
    /// when they turned costly. The step may at most double, and never passes the cap.
    #[test]
    fn a_time_boxed_step_stays_short_when_units_turn_costly() {
        let mut s = Stepper::new(SharedBudget::new(Duration::from_millis(6)));
        // Cheap units, 1 ns each: each step at most doubles the last, up to the cap.
        for _ in 0..40 {
            let before = s.units;
            s.observe(u64::from(before), Duration::from_nanos(u64::from(before)));
            assert!(s.units <= 2 * before, "{before} -> {}", s.units);
        }
        assert_eq!(s.units, SLICED_MAX_UNITS);
        // At the costliest units measured (about 110 ns), the cap's step is under 1 ms.
        assert!(
            f64::from(SLICED_MAX_UNITS) * 110e-9 <= 1.0e-3,
            "{SLICED_MAX_UNITS}"
        );
        // A slow step shrinks the next to an eighth of the budget at its rate.
        s.observe(u64::from(s.units), Duration::from_micros(1_500));
        assert_eq!(s.units, SLICED_MAX_UNITS / 2);
        // An empty step (nothing measured) doubles, within the cap.
        let before = s.units;
        s.observe(u64::from(before), Duration::ZERO);
        assert_eq!(s.units, (2 * before).min(SLICED_MAX_UNITS));
    }
}
