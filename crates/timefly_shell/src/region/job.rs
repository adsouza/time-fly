//! The request in flight and the systems that move it through its stages (frames → tiles →
//! the era's pass → its climate grids → generation), plus the session-wide tile manifest and
//! overview loads, which live in [`TileIndex`] so that cancelling a job never cancels them.

use std::sync::Arc;
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use crate::work::Watch;
use bevy::platform::time::Instant;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::Task;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::geo::RenderDir;
use timefly_core::packed;
use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
#[cfg(not(target_arch = "wasm32"))]
use timefly_core::region::grid::RegionGrid;
use timefly_core::region::grid::RegionSpec;
use timefly_core::surface::Timeline;
use timefly_core::work::{Doing, Step};
use tracing::instrument;

use super::early::{KeptRegion, KeptRegions};
use super::frames::{CpuGrid, FrameCache, FrameLoads, take_grid};
use super::generate::{self, BudgetedRun, GenInputs};
#[cfg(not(target_arch = "wasm32"))]
use super::generate::{GenError, PrepTimes};
use super::job_events::{
    RegionDataFallback, RegionGenerationMetrics, RegionJobProgress, TilesReady,
};
use super::tiles::{OVERVIEW_PATH, TILE_MANIFEST_PATH, TileCacheWriter, TileManifest, tile_path};
use super::worker::{self, WorkerPoll, WorkerRun};
use super::{
    ActiveRegion, GenMode, GenPace, PendingRegion, REGION_SEED, RegionEntered, RegionGenerated,
    RegionJobError, RegionLeaveRequested, RegionPreloadCancelRequested, RegionPreloadFailed,
    RegionRequested, RegionSettings, RegionSnapshotChanged, RegionState, RegionSwapRequested,
    RequestPurpose, ShownBiomes, web_budget,
};
use super::{
    RegionOutcome, RegionProvenance, RegionResult, RequestId, TileFallback, TileFallbacks,
};
use crate::application::ReplayTrace;
use crate::asset_retry::{AssetRetry, LoadStep, WaitedLoad, load_step, retryable_manifest_error};
use crate::clock::LoadClock;
#[cfg(test)]
use crate::clock::{LOAD_CLOCK_MAX_DELTA_S, advance_load_clock};
use crate::data::{GlobeData, describe_load_error};
use crate::grid_load::{GridLoad, classify_grid_load_error, load_checked, load_timeout_s};
use crate::hydro::climate::{ClimateGate, ClimateWait};
use crate::hydro::job::HydroJob;
use crate::hydro::{HydroGate, HydroSettings, HydroWait};
use crate::landuse::{LandUseGate, LandUseWait};
use timefly_flow::navigate::{EXPECTED_GEN_S, HOLD_MAX_S, same_region};
use timefly_flow::replay::Event as ReplayEvent;
use timefly_flow::{ClimateStep, Fallback, Input, climate_step};

// ---- The job's policy: pure decisions over what its systems gather each frame. ----

use timefly_flow::{Announce, Finish, TileLoad, TileStep, finish_step};

/// The step for a tile that never failed, by its times alone.
#[cfg(test)]
pub(crate) fn tile_step(
    purpose: RequestPurpose,
    load: TileLoad,
    started_s: f64,
    bytes: u64,
    now_s: f64,
) -> TileStep {
    let late = crate::grid_load::load_timed_out(started_s, now_s, Some(bytes));
    timefly_flow::decide_tile(purpose, load, late)
}

/// A load in flight: its handle and when it started ([`LoadClock`] seconds).
struct Loading<A: Asset> {
    handle: Handle<A>,
    started_s: f64,
}

/// The tile manifest, loaded once the globe data is ready and kept.
#[derive(Default)]
enum ManifestState {
    #[default]
    Idle,
    Loading(Loading<TileManifest>),
    Ready(Arc<TileManifest>),
    /// Unavailable for the current request.
    Failed,
}

/// The overview, loaded once the manifest is ready and kept in the [`TileCache`].
#[derive(Default)]
enum OverviewState {
    #[default]
    Idle,
    /// With the file's size from the manifest.
    Loading(GridLoad<()>),
    /// In the [`TileCache`].
    Ready,
    /// Unavailable for this job: aprons use the
    /// globe frames.
    Failed,
}

/// Session-wide tile data loads, started once the globe data is ready (the continental pass
/// reads the overview with no region requested). They belong to no job, so a superseded or
/// abandoned request never cancels them.
#[derive(Resource, Default)]
pub struct TileIndex {
    manifest: ManifestState,
    overview: OverviewState,
    manifest_retry: AssetRetry,
    overview_retry: AssetRetry,
}

impl TileIndex {
    /// Starts a due retry of a failed load, in the background: no job waits on it.
    fn start_due_retry(&mut self, now_s: f64) {
        if matches!(self.manifest, ManifestState::Failed) && self.manifest_retry.due(now_s) {
            self.manifest = ManifestState::Idle;
            self.overview = OverviewState::Idle;
        } else if matches!(self.overview, OverviewState::Failed) && self.overview_retry.due(now_s) {
            self.overview = OverviewState::Idle;
        }
    }

    /// Whether the manifest is ready, or unavailable for now: failed, or loading again after a
    /// failure (a job never waits on a retry, whatever its era).
    fn manifest_settled(&self) -> bool {
        match self.manifest {
            ManifestState::Ready(_) | ManifestState::Failed => true,
            ManifestState::Idle | ManifestState::Loading(_) => self.manifest_retry.failed_before(),
        }
    }

    /// Whether the overview is in the [`TileCache`], or unavailable for now: failed, or loading
    /// again after its own or the manifest's failure.
    pub(crate) fn overview_settled(&self) -> bool {
        match self.overview {
            OverviewState::Ready | OverviewState::Failed => true,
            OverviewState::Idle | OverviewState::Loading(..) => {
                self.overview_retry.failed_before() || self.manifest_retry.failed_before()
            }
        }
    }

    pub(crate) fn manifest(&self) -> Option<&TileManifest> {
        match &self.manifest {
            ManifestState::Ready(m) => Some(m),
            _ => None,
        }
    }
}

/// A tile loading.
struct PendingTile {
    key: (u8, u8),
    path: String,
    bytes: u64,
    settings: crate::grid_load::CpuGridSettings,
    handle: Handle<CpuGrid>,
    load: WaitedLoad,
}

#[cfg(not(target_arch = "wasm32"))]
type GenTaskOutput = Result<(RegionGrid, PrepTimes, Option<Arc<generate::EarlyFill>>), GenError>;

enum Running {
    #[cfg(not(target_arch = "wasm32"))]
    Task {
        task: Task<GenTaskOutput>,
        _cancel: crate::work::CancelOnDrop,
        watch: Watch,
    },
    Budgeted(BudgetedRun),
    /// In the web's region worker ([`super::worker`]); back to `Budgeted` if it can't.
    Worker(Box<WorkerRun>),
}

impl Running {
    fn doing(&self) -> Option<Doing> {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Running::Task { watch, .. } => watch.get(),
            Running::Budgeted(run) => run.doing(),
            Running::Worker(run) => run.doing(),
        }
    }
}

/// A region's lattice fill running ahead of its run ([`generate::fill_until_cancelled`]), from
/// the tiles stage on: it reads only the tiles and frames, so it overlaps the waits for the era's
/// pass and the climate. Dropping it (the job replaced) cancels it.
/// The last completed region's filled lattices, reused on same-region historical year jumps
/// whose coarse frames and tiles are identical (native parallel runs only).
#[derive(Resource, Default)]
pub(crate) struct CachedLatticeFill {
    #[cfg(not(target_arch = "wasm32"))]
    entry: Option<Arc<generate::EarlyFill>>,
}

#[cfg(not(target_arch = "wasm32"))]
struct EarlyFillTask {
    task: Option<Task<Option<Arc<generate::EarlyFill>>>>,
    /// Shared with the run that takes the fill up, so cancelling either stops both.
    cancel: crate::work::CancelOnDrop,
}

enum Stage {
    /// To be made from the beginning: it could not be read back from disk.
    Restart,
    Frames {
        loads: FrameLoads,
        /// The wait for the era's continental pass, carried into `Tiles`.
        hydro: HydroWait,
        /// The era's climate grids, started alongside the globe frames.
        climate: ClimateWait,
        /// The land-use steps the age reads, started alongside the globe frames.
        landuse: LandUseWait,
    },
    Tiles {
        frames: Vec<Option<Arc<Grid>>>,
        needed: Vec<(u8, u8)>,
        /// Main-thread time spent finding `needed` (the probe field).
        probe: Duration,
        pending: Vec<PendingTile>,
        tile_fallbacks: TileFallbacks,
        /// Whether the tiles under the lakes near the region (its lake check, water-fit Task 3)
        /// have been added to `needed`, once the era's pass is in.
        lake_tiles_asked: bool,
        fetched: u32,
        bytes: u64,
        /// The wait for the era's continental pass, once the tiles are in.
        hydro: HydroWait,
        /// The era's climate grids, loading from the start of this stage (ruling R4-3).
        climate: ClimateWait,
        /// The land-use steps the age reads, loading alongside the climate (M5 Task 8).
        landuse: LandUseWait,
        /// The lattice fill, started once the tiles are in (native, parallel runs).
        #[cfg(not(target_arch = "wasm32"))]
        early: Option<EarlyFillTask>,
    },
    /// The era's climate grids for its biome (M4 Task 4), once the pass is in: today's and the
    /// era's two, through the session's grid cache.
    Climate {
        inputs: GenInputs,
        needed_tiles: Vec<(u8, u8)>,
        missing_tiles: Vec<(u8, u8)>,
        tile_fallbacks: TileFallbacks,
        hydro_source: Input<f64>,
        hydro_missing: crate::hydro::MissingInputs,
        probe: Duration,
        tiles_fetched: u32,
        bytes_fetched: u64,
        hydro_wait: Duration,
        wait: ClimateWait,
        landuse: LandUseWait,
        /// When this stage began and how long it may last ([`LoadClock`] seconds,
        /// [`climate_wait_max_s`]).
        since_s: f64,
        max_s: f64,
        #[cfg(not(target_arch = "wasm32"))]
        early: Option<EarlyFillTask>,
    },
    Running {
        run: Running,
        provenance: RegionProvenance,
        tiles_fetched: u32,
        bytes_fetched: u64,
        fallback: bool,
        /// How long the job waited for the era's continental pass.
        hydro_wait: Duration,
        hydrology: bool,
        apron_uses_overview: bool,
        historical_biomes: bool,
    },
}

/// The request in flight. Replacing or removing it drops its handles and task, which cancels
/// its loads and its run.
#[derive(Resource)]
pub struct RegionJob {
    /// The request it answers; `None` for a neighbour made early ([`super::early`]).
    id: Option<RequestId>,
    spec: RegionSpec,
    purpose: RequestPurpose,
    started: Instant,
    /// The snapshot of the active region this job replaces.
    replaces: Option<YearsBp>,
    /// Frame files it loads (not in the frame cache).
    frames_fetched: u32,
    stage: Stage,
}

impl RegionJob {
    /// Whether it generates in the background (a neighbour, an approach), with the world on
    /// screen still flown.
    pub(crate) fn is_background(&self) -> bool {
        self.purpose.is_background()
    }

    /// The worker's id for its region, once it is there.
    pub(super) fn worker_id(&self) -> Option<u32> {
        match &self.stage {
            Stage::Running {
                run: Running::Worker(run),
                ..
            } => Some(run.id()),
            _ => None,
        }
    }

    /// A job at its first stage: with its `loads`, or before them while the world's tables are
    /// still to come.
    fn new(
        id: Option<RequestId>,
        spec: RegionSpec,
        purpose: RequestPurpose,
        replaces: Option<YearsBp>,
        loads: Option<FrameLoads>,
    ) -> RegionJob {
        RegionJob {
            id,
            spec,
            purpose,
            started: Instant::now(),
            replaces,
            frames_fetched: loads.as_ref().map_or(0, FrameLoads::fetched),
            stage: loads.map_or(Stage::Restart, Stage::loading),
        }
    }

    /// The neighbour with this `spec`, made before any request for it.
    pub(super) fn early(spec: RegionSpec, loads: FrameLoads) -> RegionJob {
        RegionJob::new(None, spec, RequestPurpose::Neighbour, None, Some(loads))
    }

    /// The request `id` for a neighbour the worker keeps on disk; `None` if it has lost it.
    fn recalled(id: RequestId, kept: &KeptRegion) -> Option<RegionJob> {
        let spec = kept.spec();
        Some(RegionJob {
            id: Some(id),
            spec,
            purpose: RequestPurpose::Neighbour,
            started: Instant::now(),
            replaces: None,
            frames_fetched: 0,
            stage: Stage::Running {
                run: Running::Worker(Box::new(WorkerRun::recall(kept.id, spec)?)),
                tiles_fetched: 0,
                bytes_fetched: 0,
                fallback: false,
                hydro_wait: Duration::ZERO,
                hydrology: matches!(kept.provenance.hydrology, Input::Used(_)),
                apron_uses_overview: kept.provenance.overview,
                historical_biomes: kept.historical_biomes,
                provenance: kept.provenance.clone(),
            },
        })
    }

    /// Whether the worker is to send the region when it is made, not just keep it.
    fn is_wanted(&self) -> bool {
        self.id.is_some()
    }

    /// Whether it can go on with no request waiting for it: only the worker keeps such a region.
    fn can_be_early(&self) -> bool {
        let there = match &self.stage {
            Stage::Restart => false,
            Stage::Running { run, .. } => matches!(run, Running::Worker(_)),
            _ => true,
        };
        there && self.purpose == RequestPurpose::Neighbour && worker::shelf_slots() > 0
    }

    /// The hop's request `id` takes over the neighbour being made early.
    fn take_over(&mut self, id: RequestId) {
        self.id = Some(id);
        if let Stage::Running {
            run: Running::Worker(run),
            ..
        } = &self.stage
        {
            // One that can't be sent any more fails when polled.
            run.want();
        }
    }
}

impl Stage {
    fn loading(loads: FrameLoads) -> Stage {
        Stage::Frames {
            loads,
            hydro: HydroWait::default(),
            climate: ClimateWait::default(),
            landuse: LandUseWait::default(),
        }
    }
}

/// What the region job in flight does now ([`RegionJob::doing`]), for the line shown over a
/// long hold; `None` without one.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionDoing(pub Option<Doing>);

pub(super) fn publish_doing(
    job: Option<Res<RegionJob>>,
    pass: Option<Res<HydroJob>>,
    mut doing: ResMut<RegionDoing>,
) {
    let now = job.map(|job| job.doing(pass.as_deref()));
    doing.set_if_neq(RegionDoing(now));
}

/// Snapshot and stage of the in-flight request for diagnostics, without exposing its handles.
pub fn region_job_progress(world: &World) -> Option<(YearsBp, &'static str)> {
    world
        .get_resource::<RegionJob>()
        .map(|job| (job.spec.snapshot, job.describe()))
}

impl RegionJob {
    fn cancel(&self, commands: &mut Commands) {
        let Some(id) = self.id else { return };
        commands.write_message(RegionOutcome {
            id,
            purpose: self.purpose,
            result: RegionResult::Cancelled,
        });
    }

    /// Its purpose and stage, for diagnostics: `neighbour/frames`, `enter/running`,
    /// `snapshot/hydro` (waiting for the era's continental pass) and so on.
    pub fn describe(&self) -> &'static str {
        let row = match self.id {
            Some(_) => self.purpose as usize,
            None => EARLY_ROW,
        };
        JOB_STAGE_NAMES[row][self.stage_column()]
    }

    /// What the job does now, for the player waiting on its region: its own loads and run, or
    /// what the era's `pass` does while it waits for that.
    fn doing(&self, pass: Option<&HydroJob>) -> Doing {
        match &self.stage {
            Stage::Tiles { hydro, pending, .. } if pending.is_empty() && hydro.waiting() => pass
                .and_then(|job| job.doing(self.spec.snapshot))
                .unwrap_or(Step::Maps.into()),
            Stage::Tiles {
                lake_tiles_asked: true,
                ..
            } => Step::LakeBeds.into(),
            Stage::Restart if !packed::all_in() => {
                let (done, total) = crate::tables::rest_arrived();
                Doing::counted(Step::World, done, total)
            }
            Stage::Restart | Stage::Frames { .. } | Stage::Tiles { .. } => Step::Maps.into(),
            Stage::Climate { .. } => Step::Climate.into(),
            Stage::Running { run, .. } => run.doing().unwrap_or(Step::Hills.into()),
        }
    }

    /// The column of [`JOB_STAGE_NAMES`] for the job's stage.
    fn stage_column(&self) -> usize {
        match &self.stage {
            Stage::Restart | Stage::Frames { .. } => 0,
            Stage::Tiles { pending, .. } if !pending.is_empty() => 2,
            Stage::Tiles { hydro, .. } if hydro.waiting() => 1,
            Stage::Tiles { .. } => 2,
            Stage::Climate { .. } => 3,
            Stage::Running { .. } => 4,
        }
    }
}

/// [`RegionJob::describe`]'s names, by purpose (in [`RequestPurpose`]'s order) and stage
/// (`hydro` is the tiles stage waiting for the era's continental pass), and last those of a
/// neighbour made early.
const JOB_STAGE_NAMES: [[&str; 5]; 5] = [
    [
        "enter/frames",
        "enter/hydro",
        "enter/tiles",
        "enter/climate",
        "enter/running",
    ],
    [
        "snapshot/frames",
        "snapshot/hydro",
        "snapshot/tiles",
        "snapshot/climate",
        "snapshot/running",
    ],
    [
        "neighbour/frames",
        "neighbour/hydro",
        "neighbour/tiles",
        "neighbour/climate",
        "neighbour/running",
    ],
    [
        "approach/frames",
        "approach/hydro",
        "approach/tiles",
        "approach/climate",
        "approach/running",
    ],
    [
        "early/frames",
        "early/hydro",
        "early/tiles",
        "early/climate",
        "early/running",
    ],
];
const EARLY_ROW: usize = 4;

/// The spec a request asks for, or `None` for a direction that is not one. Its sea-level
/// anomaly (for the glacial snowline, ruling R18) is the one its heights carry
/// ([`snapshot_sea_level_anomaly_m`]: weighted by the bridge endpoint in deep brackets that
/// read it, 0 from the first PaleoDEM bracket on).
pub(super) fn spec_for(
    request: &RegionRequested,
    settings: &RegionSettings,
    timeline: &Timeline,
) -> Option<RegionSpec> {
    let center = request.era_dir.0.normalize_or_zero();
    (center != bevy::math::DVec3::ZERO && center.is_finite()).then_some(RegionSpec {
        center: RenderDir(center),
        snapshot: request.snapshot,
        seed: REGION_SEED,
        inner_res: settings.inner_res,
        apron_res: settings.apron_res,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(timeline, request.snapshot.myr()),
    })
}

pub(super) fn cancel_request(
    mut cancellations: MessageReader<super::RegionCancelRequested>,
    job: Option<Res<RegionJob>>,
    active: Option<Res<ActiveRegion>>,
    mut commands: Commands,
    mut next: ResMut<NextState<RegionState>>,
) {
    let Some(job) = job.filter(|j| !j.purpose.is_background()) else {
        cancellations.clear();
        return;
    };
    if cancellations.read().any(|c| Some(c.0) == job.id) {
        job.cancel(&mut commands);
        commands.remove_resource::<RegionJob>();
        next.set_if_different(if active.is_some() {
            RegionState::InRegion
        } else {
            RegionState::Globe
        });
    }
}

pub(super) fn leave_region(
    mut left: MessageReader<RegionLeaveRequested>,
    job: Option<Res<RegionJob>>,
    mut commands: Commands,
    mut pending: ResMut<PendingRegion>,
    mut kept: ResMut<KeptRegions>,
    cached_fill: Option<ResMut<CachedLatticeFill>>,
    mut next: ResMut<NextState<RegionState>>,
) {
    if left.read().count() == 0 {
        return;
    }
    kept.clear();
    commands.remove_resource::<ActiveRegion>();
    commands.remove_resource::<RegionProvenance>();
    if let Some(job) = job {
        job.cancel(&mut commands);
    }
    // Any job: an enter or snapshot one, or a neighbour's. A ready neighbour goes too.
    commands.remove_resource::<RegionJob>();
    pending.region = None;
    pending.provenance = None;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(mut fill) = cached_fill {
        fill.entry = None;
    }
    #[cfg(target_arch = "wasm32")]
    let _ = &cached_fill;
    next.set_if_different(RegionState::Globe);
    commands.write_message(super::RegionLeft);
}

/// [`RegionPreloadCancelRequested`]: drops the background job in flight (a neighbour's or an
/// approach's; never an enter or snapshot job) and a ready [`PendingRegion`]. A neighbour the
/// worker can keep on disk is made to the end all the same: the fly may head for it again. The
/// active region and the state are untouched.
pub(super) fn cancel_preload(
    mut cancelled: MessageReader<RegionPreloadCancelRequested>,
    job: Option<ResMut<RegionJob>>,
    mut pending: ResMut<PendingRegion>,
    mut kept: ResMut<KeptRegions>,
    mut commands: Commands,
) {
    if cancelled.read().count() == 0 {
        return;
    }
    if let Some(mut job) = job.filter(|j| j.purpose.is_background()) {
        job.cancel(&mut commands);
        if job.can_be_early() {
            job.id = None;
            kept.started(job.spec.center);
        } else {
            commands.remove_resource::<RegionJob>();
        }
    }
    pending.region = None;
    pending.provenance = None;
}

/// [`RegionSwapRequested`]: promotes the pending neighbour to the active region in this frame
/// and sends [`RegionEntered`]. The caller gates it on an opaque cloud.
pub fn swap_region(
    mut swaps: MessageReader<RegionSwapRequested>,
    mut pending: ResMut<PendingRegion>,
    mut shown: ResMut<ShownBiomes>,
    mut commands: Commands,
    mut entered: MessageWriter<RegionEntered>,
    mut next: ResMut<NextState<RegionState>>,
) {
    if swaps.read().count() == 0 {
        return;
    }
    let Some(region) = pending.region.take() else {
        commands.write_message(RegionJobProgress::SwapIgnored);
        return;
    };
    entered.write(RegionEntered {
        spec: region.grid.spec,
        fallback: pending.fallback,
    });
    shown.0 = Some((region.grid.spec, pending.historical_biomes));
    if let Some(inputs) = pending.provenance.take() {
        commands.insert_resource(inputs);
    } else {
        commands.remove_resource::<RegionProvenance>();
    }
    commands.insert_resource(region);
    next.set_if_different(RegionState::InRegion);
}

/// How a dive's [`RequestPurpose::Enter`] request takes over its approach.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Adopt {
    /// The approach's job, still generating, becomes the dive's.
    Job,
    /// The approach's region, ready in [`PendingRegion`], is shown.
    Ready,
}

/// Whether an enter request for `spec` adopts an approach: its job in flight, or the region it
/// finished, for exactly this spec (the dive requests the approach's own centre and snapshot).
fn adopt_approach(
    job: Option<&RegionJob>,
    pending: &PendingRegion,
    spec: &RegionSpec,
) -> Option<Adopt> {
    match job {
        Some(j) if j.purpose == RequestPurpose::Approach && j.spec == *spec => Some(Adopt::Job),
        Some(_) => None,
        None => pending
            .region
            .as_ref()
            .filter(|r| r.grid.spec == *spec)
            .map(|_| Adopt::Ready),
    }
}

/// The approach's job carries on as the dive's request `id`: its own request ends superseded,
/// and from now on it is a foreground job (tile timeouts fall back, the region is shown).
fn adopt_job(job: &mut RegionJob, id: RequestId, commands: &mut Commands) {
    if let Some(old) = job.id {
        commands.write_message(RegionOutcome {
            id: old,
            purpose: job.purpose,
            result: RegionResult::Rejected(RegionJobError::Superseded),
        });
    }
    job.id = Some(id);
    job.purpose = RequestPurpose::Enter;
}

/// How a hop's request gets a neighbour made, or being made, before it asked.
enum Early {
    /// The job making it answers the request now.
    TakenOver,
    /// It is read back from disk.
    Recalled(Box<RegionJob>),
}

/// The neighbour with this `spec` for the request `id`, if it was started early. `keeps_today` is
/// whether it must have today's biomes, as the region shown has.
fn started_early(
    id: RequestId,
    spec: &RegionSpec,
    job: Option<&mut RegionJob>,
    kept: &KeptRegions,
    keeps_today: bool,
    commands: &mut Commands,
) -> Option<Early> {
    if let Some(job) = job
        && job.id.is_none()
        && same_region(
            job.spec.center,
            job.spec.snapshot,
            spec.center,
            spec.snapshot,
        )
    {
        let stage = Some(job.describe());
        commands.write_message(RegionJobProgress::EarlyAdopted { stage });
        job.take_over(id);
        return Some(Early::TakenOver);
    }
    let region = kept
        .find(spec.center, spec.snapshot)
        .filter(|k| !(keeps_today && k.historical_biomes))?;
    let job = RegionJob::recalled(id, region)?;
    commands.write_message(RegionJobProgress::EarlyAdopted { stage: None });
    Some(Early::Recalled(Box::new(job)))
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn start_region_request(
    trace: Option<ResMut<ReplayTrace>>,
    mut requests: MessageReader<RegionRequested>,
    mut commands: Commands,
    globe: Option<Res<GlobeData>>,
    server: Res<AssetServer>,
    settings: Res<RegionSettings>,
    mut frame_cache: ResMut<FrameCache>,
    active: Option<Res<ActiveRegion>>,
    mut job: Option<ResMut<RegionJob>>,
    mut pending: ResMut<PendingRegion>,
    (mut kept, shown): (ResMut<KeptRegions>, Res<ShownBiomes>),
    mut failed: MessageWriter<RegionPreloadFailed>,
    mut next: ResMut<NextState<RegionState>>,
    clock: Res<LoadClock>,
) {
    let now_s = clock.elapsed_s;
    use timefly_flow::{Admission, admit, winner};
    let batch: Vec<_> = requests
        .read_with_id()
        .map(|(r, id)| (*r, RequestId(id.id)))
        .collect();
    let Some(selected) = winner(batch.iter().map(|(r, _)| r.purpose)) else {
        return;
    };
    let (request, id) = batch[selected];
    let purpose = request.purpose;
    let preload = purpose.is_background();
    for (i, (other, other_id)) in batch.iter().copied().enumerate() {
        if i == selected {
            continue;
        }
        commands.write_message(RegionOutcome {
            id: other_id,
            purpose: other.purpose,
            result: RegionResult::Rejected(RegionJobError::Superseded),
        });
        // A replacement neighbour still satisfies the legacy preload notification contract.
        if !preload && other.purpose == RequestPurpose::Neighbour {
            failed.write(RegionPreloadFailed {
                reason: RegionJobError::Superseded,
            });
        }
    }
    let spec = globe
        .as_ref()
        .and_then(|g| spec_for(&request, &settings, &g.timeline));
    let busy = job.as_ref().is_some_and(|j| !j.purpose.is_background());
    if let Some(mut trace) = trace {
        trace.record(ReplayEvent::Requests {
            purposes: batch.iter().map(|(r, _)| r.purpose).collect(),
            busy,
            active: active.is_some(),
            globe: globe.is_some(),
            valid: spec.is_some(),
        });
    }
    let admission = admit(
        purpose,
        busy,
        active.is_some(),
        globe.is_some(),
        spec.is_some(),
    );
    let (Admission::Start, Some(globe), Some(spec)) = (admission, globe, spec) else {
        let reason = match admission {
            Admission::Busy => RegionJobError::Busy,
            Admission::NoActiveRegion => RegionJobError::NoActiveRegion,
            Admission::GlobeUnavailable => RegionJobError::GlobeUnavailable,
            Admission::InvalidDirection => RegionJobError::InvalidDirection,
            Admission::Start => unreachable!("admission requires globe data and a valid spec"),
        };
        commands.write_message(RegionOutcome {
            id,
            purpose,
            result: RegionResult::Rejected(reason.clone()),
        });
        // The outcome's logger reports a foreground rejection (spec §20).
        if preload {
            failed.write(RegionPreloadFailed { reason });
        }
        return;
    };
    // The dive adopts its approach: the job generating this very region carries on as the
    // dive's, or the region it finished is shown now (`swap_region`).
    if purpose == RequestPurpose::Enter {
        match adopt_approach(job.as_deref(), &pending, &spec) {
            Some(Adopt::Job) => {
                let mut job = job.expect("adopting a job needs one");
                commands.write_message(RegionJobProgress::ApproachAdopted {
                    stage: Some(job.describe()),
                });
                adopt_job(&mut job, id, &mut commands);
                next.set_if_different(RegionState::Generating);
                return;
            }
            Some(Adopt::Ready) => {
                commands.write_message(RegionJobProgress::ApproachAdopted { stage: None });
                if let Some(provenance) = pending.provenance.clone() {
                    commands.write_message(RegionOutcome {
                        id,
                        purpose,
                        result: RegionResult::Shown(provenance),
                    });
                }
                commands.write_message(RegionSwapRequested);
                return;
            }
            None => {}
        }
    }
    kept.interrupted();
    let early = match purpose {
        RequestPurpose::Neighbour => started_early(
            id,
            &spec,
            job.as_deref_mut(),
            &kept,
            shown.neighbour_keeps_today(active.as_deref(), spec.snapshot),
            &mut commands,
        ),
        // Another place or time.
        _ => {
            kept.clear();
            None
        }
    };
    if !matches!(early, Some(Early::TakenOver))
        && let Some(job) = job
    {
        job.cancel(&mut commands);
    }
    // A new job supersedes any ready neighbour, which may be at another snapshot.
    pending.region = None;
    pending.provenance = None;
    match early {
        Some(Early::TakenOver) => return,
        Some(Early::Recalled(job)) => {
            commands.insert_resource(*job);
            return;
        }
        None => {}
    }
    // They would time out while the world's tables take the whole connection.
    let loads = packed::all_in().then(|| {
        FrameLoads::start(
            &globe,
            spec.snapshot.myr(),
            &server,
            &mut frame_cache,
            now_s,
        )
    });
    let replaces = active
        .filter(|_| !preload)
        .map(|a| a.grid.spec.snapshot)
        .filter(|&s| s != spec.snapshot);
    commands.insert_resource(RegionJob::new(Some(id), spec, purpose, replaces, loads));
    if !preload {
        next.set_if_different(RegionState::Generating);
    }
}

/// Starts the tile manifest's load once the globe data is ready (before any region request:
/// the continental pass reads the overview), and takes it in when it arrives.
pub(super) fn poll_tile_manifest(
    mut cache: TileCacheWriter,
    mut index: ResMut<TileIndex>,
    server: Res<AssetServer>,
    mut manifests: ResMut<Assets<TileManifest>>,
    globe: Option<Res<GlobeData>>,
    clock: Res<LoadClock>,
    mut fallbacks: MessageWriter<RegionDataFallback>,
) {
    index.start_due_retry(clock.elapsed_s);
    if matches!(index.manifest, ManifestState::Idle) && globe.is_some() {
        index.manifest = ManifestState::Loading(Loading {
            handle: server.load(TILE_MANIFEST_PATH),
            started_s: clock.elapsed_s,
        });
    }
    let ManifestState::Loading(Loading { handle, started_s }) = &index.manifest else {
        return;
    };
    index.manifest = match load_step(&server, handle, *started_s, clock.elapsed_s, None) {
        LoadStep::Loaded => match manifests.remove(handle) {
            Some(manifest) => {
                debug!(
                    tiles = manifest.tiles.len(),
                    overview = manifest.overview.is_some(),
                    "tile manifest loaded"
                );
                let manifest = Arc::new(manifest);
                if cache.reconcile(manifest.clone()) {
                    index.overview = OverviewState::Idle;
                    index.overview_retry = AssetRetry::default();
                }
                ManifestState::Ready(manifest)
            }
            None => {
                index.manifest_retry.record(true, clock.elapsed_s);
                ManifestState::Failed
            }
        },
        LoadStep::Failed(e) => {
            index.manifest_retry.record(
                retryable_manifest_error(&e, |cause| {
                    matches!(cause, super::tiles::TileManifestError::Io(_))
                }),
                clock.elapsed_s,
            );
            fallbacks.write(RegionDataFallback::ManifestUnavailable {
                error: describe_load_error(TILE_MANIFEST_PATH, &e),
            });
            ManifestState::Failed
        }
        LoadStep::TimedOut(_) => {
            index.manifest_retry.record(true, clock.elapsed_s);
            fallbacks.write(RegionDataFallback::ManifestTimedOut);
            ManifestState::Failed
        }
        LoadStep::Waiting => return,
    };
}

/// Starts the overview's load once the manifest is ready, and stores it in the [`TileCache`]
/// when it arrives. A later request can retry a transient failure.
///
/// The loader checks the overview's SHA-256 (12.4 MB) and decodes it (37 MB) in one piece. On
/// the web that runs on the main thread during the first region's load. Task 10 gates it (ruling
/// R11): in Chrome WebGPU on the M4, no single frame of the first region's load may exceed
/// 250 ms; if one does, the overview is split into latitude bands or decoded in chunks.
pub(super) fn poll_overview(
    mut index: ResMut<TileIndex>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut cache: TileCacheWriter,
    clock: Res<LoadClock>,
    mut fallbacks: MessageWriter<RegionDataFallback>,
) {
    let now_s = clock.elapsed_s;
    let next = match &index.overview {
        OverviewState::Idle => match &index.manifest {
            ManifestState::Ready(manifest) => match &manifest.overview {
                Some(entry) => OverviewState::Loading(GridLoad::start(
                    &server,
                    (),
                    manifest.payload_path(OVERVIEW_PATH),
                    entry.settings(),
                    now_s,
                )),
                None => {
                    fallbacks.write(RegionDataFallback::NoOverview);
                    OverviewState::Failed
                }
            },
            ManifestState::Failed => OverviewState::Failed,
            _ => return,
        },
        OverviewState::Loading(load) => match load.poll(&server, &mut grids, now_s) {
            Ok(None) => return,
            Ok(Some(grid)) => match cache.set_overview(grid) {
                Ok(()) => OverviewState::Ready,
                Err(error) => {
                    index.overview_retry.record(false, now_s);
                    fallbacks.write(RegionDataFallback::InvalidOverview {
                        error: error.to_string(),
                    });
                    OverviewState::Failed
                }
            },
            Err(error) => {
                error.recover(
                    OVERVIEW_PATH,
                    crate::grid_load::GridFallback::GlobeFrames,
                    &mut index.overview_retry,
                    now_s,
                );
                OverviewState::Failed
            }
        },
        OverviewState::Ready | OverviewState::Failed => return,
    };
    index.overview = next;
}

/// Abandons the job: a `warn`, and back to the globe (never a stale region or a stuck
/// "descending…"). A neighbour job only reports [`RegionPreloadFailed`]: the region the player
/// is in stays.
fn fail(
    commands: &mut Commands,
    next: &mut NextState<RegionState>,
    preload_failed: &mut MessageWriter<RegionPreloadFailed>,
    id: Option<RequestId>,
    purpose: RequestPurpose,
    why: RegionJobError,
) {
    commands.remove_resource::<RegionJob>();
    let Some(id) = id else {
        // No one waits for a neighbour made early.
        debug!(error = %why, "a neighbour could not be made early");
        return;
    };
    commands.write_message(RegionOutcome {
        id,
        purpose,
        result: RegionResult::Failed(why.clone()),
    });
    if purpose == RequestPurpose::Neighbour {
        // Logged once, by the event's own logger.
        preload_failed.write(RegionPreloadFailed { reason: why });
        return;
    }
    if purpose == RequestPurpose::Approach {
        // The globe flies on; the dive requests its region afresh.
        debug!(request_id = id.0, error = %why, "the dive's approach region failed");
        return;
    }
    commands.write_message(super::RegionGenerationFailed {
        purpose,
        reason: why,
    });
    commands.remove_resource::<ActiveRegion>();
    commands.remove_resource::<RegionProvenance>();
    next.set_if_different(RegionState::Globe);
}

/// Starts loading each of `tiles` the cache lacks; a tile missing from the manifest is warned
/// about and left out (the region then falls back to globe-resolution data).
fn queue_tiles(
    server: &AssetServer,
    index: &TileIndex,
    cache: &mut TileCacheWriter,
    tiles: &[(u8, u8)],
    now_s: f64,
    fallbacks: &mut TileFallbacks,
    commands: &mut Commands,
) -> Vec<PendingTile> {
    cache.touch(tiles);
    let mut pending = Vec::new();
    let Some(manifest) = index.manifest() else {
        fallbacks.extend(
            tiles
                .iter()
                .filter(|key| !cache.contains(**key))
                .map(|key| (*key, TileFallback::ManifestUnavailable)),
        );
        return pending;
    };
    for &(row, col) in tiles {
        if cache.contains((row, col)) {
            continue;
        }
        let path = manifest.payload_path(&tile_path(row, col));
        match manifest.tiles.get(&(row, col)) {
            Some(entry) => pending.push(PendingTile {
                key: (row, col),
                handle: load_checked(server, &path, entry.settings()),
                path,
                settings: entry.settings(),
                bytes: entry.bytes,
                load: WaitedLoad::new(now_s, Some(entry.bytes)),
            }),
            None => {
                fallbacks.insert((row, col), TileFallback::Unlisted);
                commands.write_message(RegionDataFallback::TileUnlisted { tile: path });
            }
        }
    }
    pending
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn advance_frames(
    job: Option<ResMut<RegionJob>>,
    mut commands: Commands,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut frame_cache: ResMut<FrameCache>,
    globe: Option<Res<GlobeData>>,
    index: Res<TileIndex>,
    mut cache: TileCacheWriter,
    mut next: ResMut<NextState<RegionState>>,
    mut preload_failed: MessageWriter<RegionPreloadFailed>,
    clock: Res<LoadClock>,
    hydro: Option<Res<HydroSettings>>,
    mut climate_gate: ClimateGate,
    mut landuse_gate: LandUseGate,
) {
    let now_s = clock.elapsed_s;
    let Some(mut job) = job.filter(|_| packed::all_in()) else {
        return;
    };
    let spec = job.spec;
    let id = job.id;
    let purpose = job.purpose;
    if matches!(job.stage, Stage::Restart)
        && let Some(globe) = &globe
    {
        let loads = FrameLoads::start(globe, spec.snapshot.myr(), &server, &mut frame_cache, now_s);
        job.stage = Stage::loading(loads);
    }
    let Stage::Frames {
        loads,
        hydro: hydro_wait,
        climate,
        landuse,
    } = &mut job.stage
    else {
        return;
    };
    // Start downloading the era's climate and land-use grids alongside the globe frames.
    let _ = climate_gate.region_climate(spec.snapshot, climate, &server, &mut grids, now_s);
    let _ = landuse_gate.region_landuse(spec.snapshot, landuse, &server, &mut grids, now_s);
    // The manifest loads with the globe, so it has almost always settled by now.
    if !index.manifest_settled() {
        return;
    }
    let frames = match loads.poll(&server, &mut grids, &mut frame_cache, now_s) {
        None => return,
        Some(Err(why)) => {
            return fail(
                &mut commands,
                &mut next,
                &mut preload_failed,
                id,
                purpose,
                why.into(),
            );
        }
        Some(Ok(frames)) => frames,
    };
    let Some(globe) = globe else {
        return fail(
            &mut commands,
            &mut next,
            &mut preload_failed,
            id,
            purpose,
            RegionJobError::GlobeUnavailable,
        );
    };
    let probe_started = Instant::now();
    // The rivers' reads reach past the inner square when the era's pass will refine them; a
    // pass that later fails or times out leaves the extra tiles unread.
    let sizes = hydro.as_deref().filter(|h| h.enabled).map(|h| h.sizes);
    let margin_m = generate::tile_margin_m(&globe.timeline, spec.snapshot.myr(), sizes);
    let needed =
        match generate::tiles_needed(&spec, &globe.timeline, &globe.crust, &frames, margin_m) {
            Ok(needed) => needed,
            Err(e) => {
                return fail(
                    &mut commands,
                    &mut next,
                    &mut preload_failed,
                    id,
                    purpose,
                    e.into(),
                );
            }
        };
    let probe = probe_started.elapsed();
    let mut tile_fallbacks = TileFallbacks::new();
    let pending = queue_tiles(
        &server,
        &index,
        &mut cache,
        &needed,
        now_s,
        &mut tile_fallbacks,
        &mut commands,
    );
    cache.pin(&needed);
    job.stage = Stage::Tiles {
        frames,
        needed,
        probe,
        pending,
        tile_fallbacks,
        lake_tiles_asked: false,
        fetched: 0,
        bytes: 0,
        hydro: std::mem::take(hydro_wait),
        climate: std::mem::take(climate),
        landuse: std::mem::take(landuse),
        #[cfg(not(target_arch = "wasm32"))]
        early: None,
    };
}

#[derive(Debug, thiserror::Error)]
enum ReceiveTileError {
    #[error("the load timed out after {0:.0} s")]
    TimedOut(f64),
    #[error("the grid vanished after loading")]
    Vanished,
    #[error(transparent)]
    Invalid(#[from] timefly_core::region::tiles::TileError),
    #[error("{}", describe_load_error(path, source).trim_end())]
    Asset {
        path: String,
        source: Arc<bevy::asset::AssetLoadError>,
    },
}

impl ReceiveTileError {
    fn fallback(&self) -> TileFallback {
        match self {
            Self::TimedOut(_) => TileFallback::TimedOut,
            Self::Vanished => TileFallback::Vanished,
            Self::Invalid(_) => TileFallback::InvalidTile,
            Self::Asset { .. } => TileFallback::AssetLoad,
        }
    }
}

#[instrument(level = "debug", skip_all, fields(path = %tile.path), err)]
fn receive_tile(
    tile: &PendingTile,
    state: LoadStep,
    grids: &mut Assets<CpuGrid>,
    cache: &mut TileCacheWriter,
    needed: &[(u8, u8)],
) -> Result<(), ReceiveTileError> {
    match state {
        LoadStep::TimedOut(limit_s) => Err(ReceiveTileError::TimedOut(limit_s)),
        LoadStep::Loaded => {
            match take_grid(grids, &tile.handle) {
                Some(grid) => Ok(cache.insert(tile.key, grid, needed)?),
                // The globe's tile stream loaded the same file and took it first.
                None if cache.contains(tile.key) => Ok(()),
                None => Err(ReceiveTileError::Vanished),
            }
        }
        LoadStep::Failed(source) => Err(ReceiveTileError::Asset {
            path: tile.path.clone(),
            source,
        }),
        LoadStep::Waiting => unreachable!("called only for finished or timed-out loads"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn start_early_fill(
    spec: RegionSpec,
    globe: &GlobeData,
    cache: &mut TileCacheWriter,
    needed: &[(u8, u8)],
    frames: &[Option<Arc<Grid>>],
    cached_fill: Option<&CachedLatticeFill>,
) -> EarlyFillTask {
    let tiles = cache.tile_set(needed);
    let fallback = !tiles.missing(needed).is_empty();
    let inputs = GenInputs {
        spec,
        timeline: globe.timeline.clone(),
        crust: globe.crust.clone(),
        tiles,
        frames: frames.to_vec(),
        fallback,
        hydro: None,
        climate: None,
        landuse: None,
    };
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let reused = cached_fill
        .and_then(|c| c.entry.as_ref())
        .filter(|e| e.matches(&inputs))
        .cloned();
    let task = match reused {
        Some(fill) => bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { Some(fill) }),
        None => {
            let worker_cancel = cancel.clone();
            let needed_copy = needed.to_vec();
            bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                generate::fill_until_cancelled(&inputs, needed_copy, &worker_cancel).map(Arc::new)
            })
        }
    };
    EarlyFillTask {
        task: Some(task),
        cancel: crate::work::CancelOnDrop(cancel),
    }
}

fn step_tile_load(
    tile: &mut PendingTile,
    server: &AssetServer,
    now_s: f64,
    purpose: RequestPurpose,
    trace: &mut Option<ResMut<ReplayTrace>>,
) -> (LoadStep, TileStep) {
    let path = tile.handle.path().cloned();
    let settings = tile.settings.clone();
    let state = tile.load.step(
        server,
        &mut tile.handle,
        now_s,
        |e| classify_grid_load_error(e).retryable,
        || match path {
            Some(path) => load_checked(server, &path.to_string(), settings),
            None => Handle::default(),
        },
    );
    let load = match state {
        LoadStep::Loaded => TileLoad::Loaded,
        LoadStep::Failed(_) => TileLoad::Failed,
        LoadStep::Waiting | LoadStep::TimedOut(_) => TileLoad::Loading,
    };
    let timed_out = matches!(state, LoadStep::TimedOut(_));
    let step = timefly_flow::decide_tile(purpose, load, timed_out);
    if step != TileStep::Wait
        && let Some(trace) = trace.as_deref_mut()
    {
        trace.record(ReplayEvent::Tile {
            purpose,
            load,
            timed_out,
        });
    }
    (state, step)
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn advance_tiles(
    mut trace: Option<ResMut<ReplayTrace>>,
    job: Option<ResMut<RegionJob>>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut cache: TileCacheWriter,
    index: Res<TileIndex>,
    globe: Option<Res<GlobeData>>,
    mut commands: Commands,
    mut next: ResMut<NextState<RegionState>>,
    mut preload_failed: MessageWriter<RegionPreloadFailed>,
    clock: Res<LoadClock>,
    mut hydro_gate: HydroGate,
    mut climate_gate: ClimateGate,
    mut landuse_gate: LandUseGate,
    settings: Res<RegionSettings>,
    cached_fill: Option<Res<CachedLatticeFill>>,
) {
    let now_s = clock.elapsed_s;
    let Some(mut job) = job else {
        cache.clear_pins();
        return;
    };
    let spec = job.spec;
    let id = job.id;
    let purpose = job.purpose;
    let Stage::Tiles {
        frames,
        needed,
        probe,
        pending,
        tile_fallbacks,
        lake_tiles_asked,
        fetched,
        bytes,
        hydro,
        climate,
        landuse,
        #[cfg(not(target_arch = "wasm32"))]
        early,
    } = &mut job.stage
    else {
        cache.clear_pins();
        return;
    };
    // The climate grids and the land-use steps load alongside the tiles and the era's pass
    // (ruling R4-3).
    let _ = climate_gate.region_climate(spec.snapshot, climate, &server, &mut grids, now_s);
    let _ = landuse_gate.region_landuse(spec.snapshot, landuse, &server, &mut grids, now_s);
    let mut failure = None;
    pending.retain_mut(|tile| {
        let (state, step) = step_tile_load(tile, &server, now_s, purpose, &mut trace);
        match step {
            TileStep::Wait => return true,
            TileStep::FailJob => {
                failure = Some(RegionJobError::TileTimedOut {
                    path: tile.path.clone(),
                    timeout_s: load_timeout_s(Some(tile.bytes)),
                });
            }
            TileStep::Take { .. } => {
                if let Err(error) = receive_tile(tile, state, &mut grids, &mut cache, needed) {
                    tile_fallbacks.insert(tile.key, error.fallback());
                    commands.write_message(RegionDataFallback::TileUnavailable {
                        tile: tile.path.clone(),
                        error: error.to_string(),
                    });
                } else {
                    *fetched += 1;
                    *bytes += tile.bytes;
                }
            }
        }
        false
    });
    if let Some(why) = failure {
        return fail(
            &mut commands,
            &mut next,
            &mut preload_failed,
            id,
            purpose,
            why,
        );
    }
    // Kick off the era's continental pass concurrently with the tile downloads.
    let shown_neighbour = purpose == RequestPurpose::Neighbour;
    let hydrology = hydro_gate.wait(spec.snapshot, hydro, now_s, shown_neighbour);
    if !pending.is_empty() || !index.overview_settled() {
        return;
    }
    // The lattice fill needs only the tiles and frames: start it now, alongside the era's pass,
    // or reuse the cached fill from a same-region historical year jump.
    #[cfg(not(target_arch = "wasm32"))]
    if early.is_none()
        && settings.mode == GenMode::Parallel
        && let Some(globe) = globe.as_deref()
    {
        *early = Some(start_early_fill(
            spec,
            globe,
            &mut cache,
            needed,
            frames,
            cached_fill.as_deref(),
        ));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (&settings, &cached_fill);
    let Some(hydrology) = hydrology else {
        return;
    };
    let (hydro_wait, hydro_wait_s) = (hydro.waited(), hydro.waited_s());
    let Some(globe) = globe else {
        return fail(
            &mut commands,
            &mut next,
            &mut preload_failed,
            id,
            purpose,
            RegionJobError::GlobeUnavailable,
        );
    };
    // The lake check reads the ground under every lake near the region, whole, so that each
    // region checking a lake reads the same heights (water-fit Task 3): load those tiles too.
    if !*lake_tiles_asked {
        *lake_tiles_asked = true;
        if let Some(h) = hydrology.as_deref() {
            match generate::lake_tiles_needed(&spec, &globe.timeline, &globe.crust, frames, h) {
                Ok(extra) => {
                    let new: Vec<(u8, u8)> =
                        extra.into_iter().filter(|t| !needed.contains(t)).collect();
                    if !new.is_empty() {
                        commands
                            .write_message(RegionJobProgress::LakeTilesQueued { tiles: new.len() });
                        needed.extend(new.iter().copied());
                        cache.pin(needed);
                        *pending = queue_tiles(
                            &server,
                            &index,
                            &mut cache,
                            &new,
                            now_s,
                            tile_fallbacks,
                            &mut commands,
                        );
                        if !pending.is_empty() {
                            return;
                        }
                    }
                }
                Err(e) => {
                    commands.write_message(RegionDataFallback::LakeTilesUnlisted {
                        error: e.to_string(),
                    });
                }
            }
        }
    }
    let tiles = cache.tile_set(needed);
    cache.clear_pins();
    let missing = tiles.missing(needed);
    let fallback = !missing.is_empty();
    commands.write_message(RegionJobProgress::TilesReady(TilesReady {
        needed: needed.len(),
        fetched: *fetched,
        bytes: *bytes,
        missing: missing.len(),
        overview: tiles.has_overview(),
        cached: cache.len(),
        probe_ms: probe.as_secs_f64() * 1e3,
    }));
    let inputs = GenInputs {
        spec,
        timeline: globe.timeline.clone(),
        crust: globe.crust.clone(),
        tiles,
        frames: std::mem::take(frames),
        fallback,
        hydro: hydrology,
        climate: None,
        landuse: None,
    };
    job.stage = Stage::Climate {
        needed_tiles: std::mem::take(needed),
        missing_tiles: missing,
        tile_fallbacks: std::mem::take(tile_fallbacks),
        hydro_missing: std::mem::take(&mut hydro.missing),
        hydro_source: if inputs.hydro.is_some() {
            Input::Used(spec.snapshot.0)
        } else {
            Input::Fallback(hydro.fallback)
        },
        inputs,
        probe: *probe,
        tiles_fetched: *fetched,
        bytes_fetched: *bytes,
        hydro_wait,
        wait: std::mem::take(climate),
        landuse: std::mem::take(landuse),
        since_s: now_s,
        max_s: climate_wait_max_s(hydro_wait_s),
        #[cfg(not(target_arch = "wasm32"))]
        early: early.take(),
    };
}

/// The longest a job waits for its climate grids once the era's pass is in (ruling R4-3): what
/// the hop's hold ([`HOLD_MAX_S`]) leaves after the pass wait (`hydro_wait_s`, on the
/// [`LoadClock`]) and the platform's expected generation ([`EXPECTED_GEN_S`]), never negative.
/// The grids have been loading since the tiles stage began, so this only bounds the rest.
pub(crate) fn climate_wait_max_s(hydro_wait_s: f64) -> f64 {
    (f64::from(HOLD_MAX_S) - hydro_wait_s - f64::from(EXPECTED_GEN_S)).max(0.0)
}

/// Only a neighbour crossing the same era must match a fallback already
/// visible on screen. An explicit entry or time change can retry the era.
fn keep_shown_biomes(purpose: RequestPurpose, neighbour_keeps_today: bool) -> bool {
    purpose == RequestPurpose::Neighbour && neighbour_keeps_today
}

/// The timeout applies to both loads, but only a still-pending source falls
/// back. An already resolved source (even an intentional absence) is kept.
#[derive(Debug, PartialEq)]
enum ClimatePlan {
    Wait,
    Start,
    Timeout { climate: bool, landuse: bool },
}

fn climate_plan(
    climate_ready: bool,
    landuse_ready: bool,
    since_s: f64,
    max_s: f64,
    now_s: f64,
) -> ClimatePlan {
    match climate_step(climate_ready && landuse_ready, since_s, max_s, now_s) {
        ClimateStep::Wait => ClimatePlan::Wait,
        ClimateStep::Start => ClimatePlan::Start,
        ClimateStep::GiveUp => ClimatePlan::Timeout {
            climate: !climate_ready,
            landuse: !landuse_ready,
        },
    }
}

/// The climate stage (M4 Task 4): once the era's climate grids are in (or the region has none:
/// the present, beyond 120 ka, or the climate unavailable), starts the run. It waits only on
/// asset loads, each bounded by its timeout and the whole wait by [`climate_wait_max_s`], and
/// never blocks a frame.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn advance_climate(
    globe: Option<Res<GlobeData>>,
    index: Res<TileIndex>,
    trace: Option<ResMut<ReplayTrace>>,
    job: Option<ResMut<RegionJob>>,
    active: Option<Res<ActiveRegion>>,
    shown: Res<ShownBiomes>,
    settings: Res<RegionSettings>,
    clock: Res<LoadClock>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut gate: ClimateGate,
    mut landuse_gate: LandUseGate,
    hydro_cache: Option<Res<crate::hydro::HydroCache>>,
) {
    let Some(mut job) = job else { return };
    let spec = job.spec;
    let wanted = job.is_wanted();
    let keeps_today = keep_shown_biomes(
        job.purpose,
        shown.neighbour_keeps_today(active.as_deref(), spec.snapshot),
    );
    let Stage::Climate {
        needed_tiles,
        missing_tiles,
        tile_fallbacks,
        hydro_source,
        hydro_missing,
        inputs,
        probe,
        tiles_fetched,
        bytes_fetched,
        hydro_wait,
        wait,
        landuse,
        since_s,
        max_s,
        #[cfg(not(target_arch = "wasm32"))]
        early,
    } = &mut job.stage
    else {
        return;
    };
    let now_s = clock.elapsed_s;
    let climate_ready = if keeps_today {
        // The shown region has today's biomes: so does its neighbour, whatever loaded since.
        debug!(
            age_years = spec.snapshot.0,
            "neighbour keeps the shown region's biomes"
        );
        Some(None)
    } else {
        gate.region_climate(spec.snapshot, wait, &server, &mut grids, now_s)
    };
    // Land use is the same for a neighbour that keeps today's biomes: it reads the age.
    let landuse_ready =
        landuse_gate.region_landuse(spec.snapshot, landuse, &server, &mut grids, now_s);
    let plan = climate_plan(
        climate_ready.is_some(),
        landuse_ready.is_some(),
        *since_s,
        *max_s,
        now_s,
    );
    if let Some(mut trace) = trace {
        trace.record(ReplayEvent::Climate {
            ready: plan == ClimatePlan::Start,
            since_s: *since_s,
            max_s: *max_s,
            now_s,
        });
    }
    match plan {
        ClimatePlan::Wait => return,
        ClimatePlan::Start => {}
        ClimatePlan::Timeout {
            climate,
            landuse: missing_landuse,
        } => {
            let why = format!(
                "did not load within the {max_s:.1} s the hop's hold leaves after the era's pass"
            );
            if climate {
                gate.give_up(wait, &format!("the climate grids {why}"));
            }
            if missing_landuse {
                landuse_gate.give_up(landuse, &format!("the land-use steps {why}"));
            }
        }
    }
    let (climate, landuse_steps) = (climate_ready.flatten(), landuse_ready.flatten());
    debug!(
        age_years = spec.snapshot.0,
        climate = if climate.is_some() { "era" } else { "today" },
        landuse = landuse_steps.is_some(),
        "region climate ready"
    );
    let mut inputs = inputs.clone();
    inputs.climate = climate;
    inputs.landuse = landuse_steps;
    let (probe, fallback, hydrology) = (*probe, inputs.fallback, inputs.hydro.is_some());
    let historical_biomes = inputs.climate.is_some();
    let apron_uses_overview = inputs.tiles.has_overview()
        && timefly_core::region::coarse::apron_reads_present_terrain(
            &inputs.timeline,
            spec.snapshot.myr(),
        );
    let provenance = RegionProvenance {
        contract: super::GenerationContract {
            generator: super::GENERATOR_VERSION,
            generation_digest: Some(timefly_worldgen::generation_digest()),
            hydrology_resolution: inputs.hydro.as_ref().map(|h| h.lattice.n),
            hydrology_missing: hydro_missing.clone(),
            historical_climate: historical_biomes,
            land_use_loaded: inputs.landuse.is_some(),
            overview_used: apron_uses_overview,
            missing_tiles: missing_tiles.clone(),
            globe_sha256: globe
                .as_ref()
                .map(|g| g.revision.manifest_sha256.clone())
                .unwrap_or_default(),
            terrain_sha256: index.manifest().map(|m| m.manifest_sha256.clone()),
            climate_sha256: gate.manifest_revision(),
            land_use_sha256: landuse_gate.manifest_revision(),
        },
        spec,
        frame_indices: inputs
            .frames
            .iter()
            .enumerate()
            .filter_map(|(i, grid)| grid.as_ref().map(|_| i))
            .collect(),
        terrain_tiles: std::mem::take(needed_tiles)
            .into_iter()
            .filter(|&(row, col)| inputs.tiles.contains(row, col))
            .collect(),
        missing_tiles: std::mem::take(missing_tiles),
        tile_fallbacks: std::mem::take(tile_fallbacks),
        overview: apron_uses_overview,
        hydrology: hydro_source.clone(),
        climate: if keeps_today {
            Input::Fallback(Fallback::KeepShownBiomes)
        } else {
            wait.source()
        },
        land_use: landuse.source(spec.snapshot),
    };
    #[cfg(not(target_arch = "wasm32"))]
    let early = early.take();
    let run = start_generation(
        settings.mode,
        inputs,
        probe,
        #[cfg(not(target_arch = "wasm32"))]
        early,
        hydro_cache.as_deref(),
        wanted,
    );
    job.stage = Stage::Running {
        provenance,
        run,
        tiles_fetched: *tiles_fetched,
        bytes_fetched: *bytes_fetched,
        fallback,
        hydro_wait: *hydro_wait,
        hydrology,
        apron_uses_overview,
        historical_biomes,
    };
}

/// Hands a region to the worker, if there is one; `wanted` is whether it is sent when made. The
/// inputs come back if not.
fn send_to_worker(
    inputs: GenInputs,
    probe: Duration,
    hydro_cache: Option<&crate::hydro::HydroCache>,
    wanted: bool,
) -> Result<Running, Box<GenInputs>> {
    // The era's pass inputs, for the worker to run its own pass on.
    let pass = inputs.hydro.as_ref().and_then(|h| {
        let (kept, pass) = hydro_cache?.with_inputs(h.age)?;
        Arc::ptr_eq(&kept, h).then_some(pass)
    });
    worker::submit(inputs, pass.as_deref(), probe, wanted).map(|run| Running::Worker(Box::new(run)))
}

// Native builds have no worker outside tests.
#[cfg(not(target_arch = "wasm32"))]
fn start_generation(
    mode: GenMode,
    inputs: GenInputs,
    probe: Duration,
    early: Option<EarlyFillTask>,
    hydro_cache: Option<&crate::hydro::HydroCache>,
    wanted: bool,
) -> Running {
    let inputs = match send_to_worker(inputs, probe, hydro_cache, wanted) {
        Ok(run) => return run,
        Err(inputs) => *inputs,
    };
    match mode {
        GenMode::Parallel => {
            // The run takes up the lattice fill started with the tiles, waiting for it if need
            // be, and shares its cancel flag.
            let (fill, cancel) = match early {
                Some(e) => (e.task, e.cancel),
                None => (None, crate::work::CancelOnDrop(Arc::default())),
            };
            let worker_cancel = cancel.0.clone();
            let watch = Watch::default();
            let told = watch.clone();
            let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                let early = match fill {
                    Some(fill) => fill.await,
                    None => None,
                };
                let (grid, times) = generate::generate_until_cancelled(
                    &inputs,
                    early.clone(),
                    &worker_cancel,
                    &told,
                )?;
                Ok((grid, times, early))
            });
            Running::Task {
                task,
                _cancel: cancel,
                watch,
            }
        }
        GenMode::Budgeted { budget } => Running::Budgeted(BudgetedRun::new(inputs, budget, probe)),
    }
}

// On the web the worker makes every region while it runs, whatever the mode (the web's is
// time-boxed); the time-boxed run on the main thread is the fallback.
#[cfg(target_arch = "wasm32")]
fn start_generation(
    mode: GenMode,
    inputs: GenInputs,
    probe: Duration,
    hydro_cache: Option<&crate::hydro::HydroCache>,
    wanted: bool,
) -> Running {
    let budget = match mode {
        GenMode::Budgeted { budget } => budget,
        GenMode::Parallel => web_budget(),
    };
    match send_to_worker(inputs, probe, hydro_cache, wanted) {
        Ok(run) => run,
        Err(inputs) => Running::Budgeted(BudgetedRun::new(*inputs, budget, probe)),
    }
}

/// Takes in a neighbour made early once the worker has it on disk. One it could not make is left
/// for a hop to ask for.
pub(super) fn poll_early(
    job: Option<ResMut<RegionJob>>,
    mut commands: Commands,
    mut kept: ResMut<KeptRegions>,
) {
    let Some(mut job) = job.filter(|j| j.id.is_none()) else {
        return;
    };
    let Stage::Running {
        run,
        provenance,
        historical_biomes,
        ..
    } = &mut job.stage
    else {
        return;
    };
    if let Running::Worker(run) = run {
        match run.poll() {
            WorkerPoll::Pending => return,
            // Done: a hop asked for it and turned back.
            WorkerPoll::Kept | WorkerPoll::Done(_) => kept.note(KeptRegion {
                id: run.id(),
                provenance: provenance.clone(),
                historical_biomes: *historical_biomes,
            }),
            WorkerPoll::Lost | WorkerPoll::Fallback(..) => {}
        }
    }
    commands.remove_resource::<RegionJob>();
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn poll_generation(
    job: Option<ResMut<RegionJob>>,
    mut commands: Commands,
    mut generated: MessageWriter<RegionGenerated>,
    mut entered: MessageWriter<RegionEntered>,
    mut changed: MessageWriter<RegionSnapshotChanged>,
    mut preload_failed: MessageWriter<RegionPreloadFailed>,
    mut pending: ResMut<PendingRegion>,
    mut shown: ResMut<ShownBiomes>,
    mut next: ResMut<NextState<RegionState>>,
    pace: GenPace,
    mut cached_fill: Option<ResMut<CachedLatticeFill>>,
    mut kept: ResMut<KeptRegions>,
) {
    let Some(mut job) = job else { return };
    let job = &mut *job;
    let Some(id) = job.id else { return };
    let purpose = job.purpose;
    let Stage::Running {
        provenance,
        run,
        tiles_fetched,
        bytes_fetched,
        fallback,
        hydro_wait,
        hydrology,
        apron_uses_overview,
        historical_biomes,
    } = &mut job.stage
    else {
        return;
    };
    let result = match run {
        #[cfg(not(target_arch = "wasm32"))]
        Running::Task { task, .. } => bevy::tasks::futures::check_ready(task).map(|r| {
            r.map(|(grid, times, fill)| {
                if let Some(fill) = fill
                    && let Some(cache) = cached_fill.as_deref_mut()
                {
                    cache.entry = Some(fill);
                }
                (grid, times)
            })
        }),
        Running::Budgeted(run) => {
            #[cfg(target_arch = "wasm32")]
            let _ = &mut cached_fill;
            let flight_preload = purpose.is_background();
            let budget = pace.budget(run.base_budget(), flight_preload);
            if run.budget() != budget {
                trace!(
                    budget_ms = budget.as_secs_f64() * 1e3,
                    large = pace.is_large(),
                    flight_preload,
                    "region generation budget"
                );
                run.set_budget(budget);
            }
            run.poll_slice()
                .map(|r| r.map(|grid| (grid, run.prep_times())))
        }
        Running::Worker(remote) => match remote.poll() {
            WorkerPoll::Pending | WorkerPoll::Kept => None,
            WorkerPoll::Done(done) => {
                kept.note(KeptRegion {
                    id: remote.id(),
                    provenance: provenance.clone(),
                    historical_biomes: *historical_biomes,
                });
                Some(Ok(*done))
            }
            WorkerPoll::Fallback(inputs, probe) => {
                *run = Running::Budgeted(BudgetedRun::new(*inputs, web_budget(), probe));
                None
            }
            WorkerPoll::Lost => {
                job.stage = Stage::Restart;
                return;
            }
        },
    };
    let Some(result) = result else { return };
    let (grid, prep_ms) = match result {
        Ok(done) => done,
        Err(e) => {
            return fail(
                &mut commands,
                &mut next,
                &mut preload_failed,
                Some(id),
                purpose,
                e.into(),
            );
        }
    };
    let spec = job.spec;
    // The region's own time: the wait for the era's continental pass is reported apart.
    let own = job.started.elapsed().saturating_sub(*hydro_wait);
    let millis = u32::try_from(own.as_millis()).unwrap_or(u32::MAX);
    let hydro_wait_ms = u32::try_from(hydro_wait.as_micros().div_ceil(1000)).unwrap_or(u32::MAX);
    let region = ActiveRegion {
        frame: spec.frame(),
        grid: Arc::new(grid),
    };
    let finish = finish_step(purpose, job.replaces);
    match finish {
        Finish::Stash => {
            pending.provenance = Some(provenance.clone());
            pending.region = Some(region);
            pending.fallback = *fallback;
            pending.historical_biomes = *historical_biomes;
        }
        Finish::Show(_) => {
            commands.insert_resource(provenance.clone());
            shown.0 = Some((spec, *historical_biomes));
            commands.insert_resource(region);
        }
    }
    commands.write_message(RegionOutcome {
        id,
        purpose,
        result: match finish {
            Finish::Stash => RegionResult::Preloaded(provenance.clone()),
            Finish::Show(_) => RegionResult::Shown(provenance.clone()),
        },
    });
    commands.write_message(RegionGenerationMetrics {
        id,
        purpose,
        millis,
        cache_hits: provenance
            .terrain_tiles
            .len()
            .saturating_sub(*tiles_fetched as usize),
        fetched: *tiles_fetched,
        missing: provenance.missing_tiles.len(),
        fallback: *fallback,
        prep: prep_ms,
        climate: provenance.climate.clone(),
        land_use: provenance.land_use.clone(),
        hydro: provenance.hydrology.clone(),
    });
    generated.write(RegionGenerated {
        spec,
        millis,
        tiles_fetched: *tiles_fetched,
        bytes_fetched: *bytes_fetched,
        frames_fetched: job.frames_fetched,
        fallback: *fallback,
        hydro_wait_ms,
        hydrology: *hydrology,
        apron_uses_overview: *apron_uses_overview,
        historical_biomes: *historical_biomes,
        prep_ms,
    });
    commands.remove_resource::<RegionJob>();
    let Finish::Show(announce) = finish else {
        return;
    };
    match announce {
        Announce::Changed { from } => {
            changed.write(RegionSnapshotChanged {
                from,
                to: spec.snapshot,
                spec,
            });
        }
        Announce::Entered => {
            entered.write(RegionEntered {
                spec,
                fallback: *fallback,
            });
        }
    }
    next.set_if_different(RegionState::InRegion);
}

#[cfg(test)]
mod tests {
    use crate::grid_load::{LOAD_TIMEOUT_S, load_timed_out};
    use bevy::math::DVec3;
    use proptest::prelude::*;
    use timefly_core::surface::{FrameMeta, FrameSource};

    use super::*;

    #[test]
    fn streaming_climate_keeps_shown_biomes_only_for_neighbours() {
        assert!(keep_shown_biomes(RequestPurpose::Neighbour, true));
        assert!(!keep_shown_biomes(RequestPurpose::Neighbour, false));
        for purpose in [
            RequestPurpose::Enter,
            RequestPurpose::Snapshot,
            RequestPurpose::Approach,
        ] {
            assert!(!keep_shown_biomes(purpose, true));
        }
    }

    #[test]
    fn streaming_climate_falls_back_only_for_unresolved_inputs() {
        use ClimatePlan::*;
        let plan = |climate, landuse, now| climate_plan(climate, landuse, 2., 3., now);
        assert_eq!(plan(true, false, 4.9), Wait);
        assert_eq!(
            plan(false, true, 5.),
            Timeout {
                climate: true,
                landuse: false
            }
        );
        assert_eq!(
            plan(true, false, 5.),
            Timeout {
                climate: false,
                landuse: true
            }
        );
        assert_eq!(
            plan(false, false, 6.),
            Timeout {
                climate: true,
                landuse: true
            }
        );
        assert_eq!(plan(true, true, 5.), Start);
    }

    /// ICE-6G frames at 0 and 21 ka, the bridge at 30 ka and a PaleoDEM at 100 Ma; the sea
    /// stood 120 m lower at 21 ka.
    fn timeline() -> Timeline {
        let frame = |i: u32, age_myr: f64, source| FrameMeta {
            age_myr,
            source,
            image_slot: i,
        };
        let deep = |age| FrameSource::PaleoDem {
            source_rotation_age_myr: age,
        };
        Timeline::new(
            vec![
                frame(0, 0.0, FrameSource::Ice6g),
                frame(1, 0.021, FrameSource::Ice6g),
                frame(2, 0.03, deep(0.0)),
                frame(3, 100.0, deep(100.0)),
            ],
            vec![(0.0, 0.0), (0.021, -120.0), (0.03, -100.0)],
        )
        .unwrap()
    }

    #[test]
    fn the_load_clock_counts_running_frames_not_stalls() {
        assert_eq!(advance_load_clock(10.0, 0.016), 10.016);
        // A 60 s stall (a paused page) counts as one long frame at most.
        assert_eq!(
            advance_load_clock(10.0, 60.0),
            10.0 + LOAD_CLOCK_MAX_DELTA_S
        );
        assert_eq!(advance_load_clock(10.0, -1.0), 10.0);
        // 20 s of 60 Hz frames still reach the timeout.
        let mut t = 0.0;
        for _ in 0..(LOAD_TIMEOUT_S * 60.0) as usize + 1 {
            t = advance_load_clock(t, 1.0 / 60.0);
        }
        assert!(load_timed_out(0.0, t, None));
        assert!(!load_timed_out(0.0, advance_load_clock(0.0, 60.0), None));
    }

    #[test]
    fn loads_time_out_after_their_limit() {
        assert_eq!(load_timeout_s(None), LOAD_TIMEOUT_S);
        assert_eq!(load_timeout_s(Some(100_000)), LOAD_TIMEOUT_S);
        // The 12.4 MB overview: 24.8 s at 4 Mbit/s.
        assert!((load_timeout_s(Some(12_400_000)) - 24.8).abs() < 1e-9);
        assert!(!load_timed_out(10.0, 10.0 + LOAD_TIMEOUT_S - 0.01, None));
        assert!(load_timed_out(10.0, 10.0 + LOAD_TIMEOUT_S, None));
        assert!(!load_timed_out(0.0, 24.0, Some(12_400_000)));
        assert!(load_timed_out(0.0, 25.0, Some(12_400_000)));
        // A clock that went backwards (it cannot) never times out.
        assert!(!load_timed_out(30.0, 0.0, None));
    }

    fn any_purpose() -> impl Strategy<Value = RequestPurpose> {
        prop_oneof![
            Just(RequestPurpose::Enter),
            Just(RequestPurpose::Snapshot),
            Just(RequestPurpose::Neighbour),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(256)))]

        /// Over any frames, a tile stage's loads (any size, finishing at any time or never,
        /// loaded or failed) are each taken the first frame after they finish or time out and
        /// never before; once every limit has passed nothing is pending; and only a
        /// neighbour's preload fails, and only on a load still running at its limit.
        #[test]
        fn a_tile_stage_settles_within_its_timeouts(
            purpose in any_purpose(),
            tiles in prop::collection::vec(
                (0u64..30_000_000, prop::option::of((0.0f64..90.0, any::<bool>()))),
                0..12,
            ),
            frames in prop::collection::vec(0.001f64..2.0, 1..300),
            started_s in 0.0f64..1000.0,
        ) {
            let limit = |k: usize| load_timeout_s(Some(tiles[k].0));
            let longest = (0..tiles.len()).map(limit).fold(0.0, f64::max);
            let mut pending: Vec<usize> = (0..tiles.len()).collect();
            let mut now_s = started_s;
            for dt in frames {
                now_s += dt;
                let waited = now_s - started_s;
                pending.retain(|&k| {
                    let load = match tiles[k].1 {
                        Some((at, true)) if waited >= at => TileLoad::Loaded,
                        Some((at, false)) if waited >= at => TileLoad::Failed,
                        _ => TileLoad::Loading,
                    };
                    let step = tile_step(purpose, load, started_s, tiles[k].0, now_s);
                    let late = load == TileLoad::Loading && waited >= limit(k);
                    match step {
                        TileStep::Wait => assert!(load == TileLoad::Loading && !late),
                        TileStep::Take { timed_out } => {
                            assert_eq!(timed_out, load == TileLoad::Loading);
                            assert!(!timed_out || (late && purpose != RequestPurpose::Neighbour));
                        }
                        TileStep::FailJob => {
                            assert!(late && purpose == RequestPurpose::Neighbour);
                        }
                    }
                    step == TileStep::Wait
                });
                if waited >= longest {
                    prop_assert!(pending.is_empty(), "{:?} pending at {}", pending, waited);
                }
            }
        }

        /// Over any frames, the climate stage starts the first frame its climate is in, gives
        /// up the first frame its wait reaches the hold's remainder, and waits otherwise; the
        /// pass's wait, the climate's and the expected generation never exceed the hold.
        #[test]
        fn the_climate_stage_waits_no_longer_than_the_hold_leaves(
            since_s in 0.0f64..1000.0,
            hydro_wait_s in 0.0f64..60.0,
            ready_after in prop::option::of(0.0f64..60.0),
            frames in prop::collection::vec(0.001f64..1.0, 1..200),
        ) {
            let max_s = climate_wait_max_s(hydro_wait_s);
            prop_assert!(max_s >= 0.0);
            if max_s > 0.0 {
                let total = hydro_wait_s + max_s + f64::from(EXPECTED_GEN_S);
                prop_assert!((total - f64::from(HOLD_MAX_S)).abs() < 1e-9, "{}", total);
            }
            let mut now_s = since_s;
            for dt in frames {
                now_s += dt;
                let waited = now_s - since_s;
                let ready = ready_after.is_some_and(|r| waited >= r);
                match climate_step(ready, since_s, max_s, now_s) {
                    ClimateStep::Wait => prop_assert!(!ready && waited < max_s),
                    ClimateStep::Start => {
                        prop_assert!(ready);
                        break;
                    }
                    ClimateStep::GiveUp => {
                        prop_assert!(!ready && waited >= max_s);
                        break;
                    }
                }
            }
        }

        /// A neighbour's region always waits for its swap and is never announced; any other
        /// is shown, as a snapshot change from the snapshot it replaces or as an entry.
        #[test]
        fn only_a_shown_request_shows_its_region(
            purpose in any_purpose(),
            replaces in prop::option::of(0.0f64..1e9),
        ) {
            let replaces = replaces.map(YearsBp);
            let finish = finish_step(purpose, replaces);
            prop_assert_eq!(finish == Finish::Stash, purpose == RequestPurpose::Neighbour);
            if let Finish::Show(announce) = finish {
                match announce {
                    Announce::Changed { from } => prop_assert_eq!(Some(from), replaces),
                    Announce::Entered => prop_assert_eq!(replaces, None),
                }
            }
        }
    }

    #[test]
    fn requests_become_specs_only_at_real_directions() {
        let settings = RegionSettings::default();
        let timeline = timeline();
        let at = |v: DVec3| RegionRequested {
            era_dir: RenderDir(v),
            snapshot: YearsBp(21.0e3),
            purpose: RequestPurpose::Enter,
        };
        let spec = spec_for(&at(DVec3::new(0.0, 0.0, 2.0)), &settings, &timeline).unwrap();
        assert_eq!(spec.center, RenderDir(DVec3::Z));
        assert_eq!(spec.snapshot, YearsBp(21.0e3));
        assert_eq!(spec.seed, REGION_SEED);
        assert_eq!((spec.inner_res, spec.apron_res), (1025, 513));
        // The glacial snowline's anomaly: the timeline's at 21 ka, none at 100 Ma.
        assert_eq!(spec.sea_level_anomaly_m, -120.0);
        let deep = RegionRequested {
            snapshot: YearsBp(100.0e6),
            ..at(DVec3::Z)
        };
        assert_eq!(
            spec_for(&deep, &settings, &timeline)
                .unwrap()
                .sea_level_anomaly_m,
            0.0
        );
        assert!(spec_for(&at(DVec3::ZERO), &settings, &timeline).is_none());
        assert!(spec_for(&at(DVec3::new(f64::NAN, 0.0, 1.0)), &settings, &timeline).is_none());
    }
}

#[cfg(test)]
mod describe_tests {
    use super::*;

    #[test]
    fn each_purpose_names_its_own_row() {
        for (purpose, name) in [
            (RequestPurpose::Enter, "enter"),
            (RequestPurpose::Snapshot, "snapshot"),
            (RequestPurpose::Neighbour, "neighbour"),
            (RequestPurpose::Approach, "approach"),
        ] {
            let row = JOB_STAGE_NAMES[purpose as usize];
            let stages = row.map(|n| n.strip_prefix(&format!("{name}/")).unwrap_or(n));
            assert_eq!(stages, ["frames", "hydro", "tiles", "climate", "running"]);
        }
    }
}
