//! The request in flight and the systems that move it through its stages (frames → tiles →
//! the era's pass → its climate grids → generation), plus the session-wide tile manifest and
//! overview loads, which live in [`TileIndex`] so that cancelling a job never cancels them.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::LoadState;
use bevy::platform::time::Instant;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::Task;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::geo::RenderDir;
use timefly_core::surface::Timeline;
use timefly_core::worldgen::coarse::snapshot_sea_level_anomaly_m;
#[cfg(not(target_arch = "wasm32"))]
use timefly_core::worldgen::generate::RegionGrid;
use timefly_core::worldgen::generate::RegionSpec;
use tracing::instrument;

use super::frames::{CpuGrid, CpuGridSettings, FrameCache, FrameLoads, take_grid};
use super::generate::{self, BudgetedRun, GenInputs};
#[cfg(not(target_arch = "wasm32"))]
use super::generate::{GenError, PrepTimes};
use super::tiles::{OVERVIEW_PATH, TILE_MANIFEST_PATH, TileCache, TileManifest, tile_path};
#[cfg(target_arch = "wasm32")]
use super::web_budget;
use super::{
    ActiveRegion, GenMode, LargeGenBudget, PendingRegion, REGION_SEED, RegionEntered,
    RegionGenerated, RegionJobError, RegionLeft, RegionPreloadCancelled, RegionPreloadFailed,
    RegionRequested, RegionSettings, RegionSnapshotChanged, RegionState, RegionSwapRequested,
    RequestPurpose, ShownBiomes, gen_budget,
};
use crate::asset_retry::{AssetRetry, retryable_asset_error};
use crate::clock::LoadClock;
#[cfg(test)]
use crate::clock::{LOAD_CLOCK_MAX_DELTA_S, advance_load_clock};
use crate::data::{GlobeData, describe_load_error};
use crate::hydro::climate::{ClimateGate, ClimateWait};
use crate::hydro::{HydroGate, HydroSettings, HydroWait};
use crate::landuse::{LandUseGate, LandUseWait};
use crate::region::navigate::{EXPECTED_GEN_S, HOLD_MAX_S};

/// A load that has not finished after this long is abandoned, so a stalled fetch (not a 404,
/// which fails at once) never leaves "Descending..." up: a tile or the overview counts as
/// missing, the manifest as unavailable, and a frame fails the request. Measured on the
/// [`LoadClock`]: 20 s of running frames, so a paused or throttled page (a hidden tab, a laptop
/// asleep, a host that stops `requestAnimationFrame`) does not time out its loads.
pub const LOAD_TIMEOUT_S: f64 = 20.0;
/// The slowest transfer a large file is allowed before it times out (bytes per second, about
/// 4 Mbit/s): the 12.4 MB overview gets about 25 s, the tiles (about 100 kB) the plain
/// [`LOAD_TIMEOUT_S`].
pub const MIN_LOAD_RATE_BYTES_PER_S: f64 = 500_000.0;

/// How long a load of a `bytes`-long file may take (unknown size: [`LOAD_TIMEOUT_S`]).
pub fn load_timeout_s(bytes: Option<u64>) -> f64 {
    bytes.map_or(LOAD_TIMEOUT_S, |b| {
        LOAD_TIMEOUT_S.max(b as f64 / MIN_LOAD_RATE_BYTES_PER_S)
    })
}

/// Whether a load started at `started_s` has timed out at `now_s` ([`LoadClock`] seconds).
pub fn load_timed_out(started_s: f64, now_s: f64, bytes: Option<u64>) -> bool {
    now_s - started_s >= load_timeout_s(bytes)
}

// ---- The job's policy: pure decisions over what its systems gather each frame. ----

/// A pending tile's load, as the tiles stage sees it this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum TileLoad {
    Loading,
    Loaded,
    Failed,
}

/// What the tiles stage does with a pending tile this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum TileStep {
    /// Leave it loading.
    Wait,
    /// Take it in: into the cache when it loaded; when it failed or timed out, as a gap the
    /// region fills with globe-resolution data.
    Take { timed_out: bool },
    /// Fail the job: a neighbour that fell back would pop in at the swap with coarse
    /// terrain, so a slow preload is a failed one, not a degraded one.
    FailJob,
}

/// What the tiles stage does with a tile `bytes` long whose load started at `started_s`, at
/// `now_s` ([`LoadClock`] seconds). A finished load is taken whatever the clock says.
pub(crate) fn tile_step(
    purpose: RequestPurpose,
    load: TileLoad,
    started_s: f64,
    bytes: u64,
    now_s: f64,
) -> TileStep {
    if load != TileLoad::Loading {
        return TileStep::Take { timed_out: false };
    }
    if !load_timed_out(started_s, now_s, Some(bytes)) {
        TileStep::Wait
    } else if purpose == RequestPurpose::Neighbour {
        TileStep::FailJob
    } else {
        TileStep::Take { timed_out: true }
    }
}

/// What the climate stage does this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum ClimateStep {
    Wait,
    /// Start the run with the climate in hand (the era's grids, or none needed).
    Start,
    /// Start the run with today's biomes: the grids took longer than the hold allows.
    GiveUp,
}

/// What the climate stage, begun at `since_s` and allowed `max_s` ([`climate_wait_max_s`]),
/// does at `now_s` when its climate is `ready` (in, or not needed) or not.
pub(crate) fn climate_step(ready: bool, since_s: f64, max_s: f64, now_s: f64) -> ClimateStep {
    if ready {
        ClimateStep::Start
    } else if now_s - since_s >= max_s {
        ClimateStep::GiveUp
    } else {
        ClimateStep::Wait
    }
}

/// What a finished run does with its region.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Finish {
    /// Keep it in [`PendingRegion`] for a [`RegionSwapRequested`]: the region and the state
    /// stay.
    Stash,
    /// Show it as the [`ActiveRegion`], announce it, and be in the region.
    Show(Announce),
}

/// How a shown region is announced.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Announce {
    /// [`RegionEntered`].
    Entered,
    /// [`RegionSnapshotChanged`] from the snapshot the job replaces.
    Changed { from: YearsBp },
}

/// What a finished run for `purpose` does, replacing the shown snapshot `replaces` (if any).
pub(crate) fn finish_step(purpose: RequestPurpose, replaces: Option<YearsBp>) -> Finish {
    match (purpose, replaces) {
        (RequestPurpose::Neighbour, _) => Finish::Stash,
        (_, Some(from)) => Finish::Show(Announce::Changed { from }),
        (_, None) => Finish::Show(Announce::Entered),
    }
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
    Loading(Loading<CpuGrid>, u64),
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
pub(crate) struct TileIndex {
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

    fn manifest(&self) -> Option<&TileManifest> {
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
    handle: Handle<CpuGrid>,
    started_s: f64,
}

enum Running {
    #[cfg(not(target_arch = "wasm32"))]
    Task {
        task: Task<Result<(RegionGrid, PrepTimes), GenError>>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
    },
    Budgeted(BudgetedRun),
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Running {
    fn drop(&mut self) {
        if let Self::Task { cancel, .. } = self {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// A region's lattice fill running ahead of its run ([`generate::fill_until_cancelled`]), from
/// the tiles stage on: it reads only the tiles and frames, so it overlaps the waits for the era's
/// pass and the climate. Dropping it (the job replaced) cancels it.
#[cfg(not(target_arch = "wasm32"))]
struct EarlyFillTask {
    task: Option<Task<Option<generate::EarlyFill>>>,
    /// Shared with the run that takes the fill up, so cancelling either stops both.
    cancel: Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for EarlyFillTask {
    fn drop(&mut self) {
        if self.task.is_some() {
            self.cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

enum Stage {
    Frames(FrameLoads),
    Tiles {
        frames: Vec<Option<Arc<Grid>>>,
        needed: Vec<(u8, u8)>,
        /// Main-thread time spent finding `needed` (the probe field).
        probe: Duration,
        pending: Vec<PendingTile>,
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
pub(crate) struct RegionJob {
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
    /// Its purpose and stage, for diagnostics: `neighbour/frames`, `enter/running`,
    /// `snapshot/hydro` (waiting for the era's continental pass) and so on.
    pub(crate) fn describe(&self) -> &'static str {
        use RequestPurpose::{Enter, Neighbour, Snapshot};
        let waiting = matches!(&self.stage, Stage::Tiles { hydro, .. } if hydro.waiting());
        match (self.purpose, &self.stage) {
            (Enter, Stage::Frames(_)) => "enter/frames",
            (Enter, Stage::Tiles { .. }) if waiting => "enter/hydro",
            (Enter, Stage::Tiles { .. }) => "enter/tiles",
            (Enter, Stage::Climate { .. }) => "enter/climate",
            (Enter, Stage::Running { .. }) => "enter/running",
            (Snapshot, Stage::Frames(_)) => "snapshot/frames",
            (Snapshot, Stage::Tiles { .. }) if waiting => "snapshot/hydro",
            (Snapshot, Stage::Tiles { .. }) => "snapshot/tiles",
            (Snapshot, Stage::Climate { .. }) => "snapshot/climate",
            (Snapshot, Stage::Running { .. }) => "snapshot/running",
            (Neighbour, Stage::Frames(_)) => "neighbour/frames",
            (Neighbour, Stage::Tiles { .. }) if waiting => "neighbour/hydro",
            (Neighbour, Stage::Tiles { .. }) => "neighbour/tiles",
            (Neighbour, Stage::Climate { .. }) => "neighbour/climate",
            (Neighbour, Stage::Running { .. }) => "neighbour/running",
        }
    }
}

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

pub(super) fn leave_region(
    mut left: MessageReader<RegionLeft>,
    mut commands: Commands,
    mut pending: ResMut<PendingRegion>,
    mut next: ResMut<NextState<RegionState>>,
) {
    if left.read().count() == 0 {
        return;
    }
    commands.remove_resource::<ActiveRegion>();
    // Any job: an enter or snapshot one, or a neighbour's. A ready neighbour goes too.
    commands.remove_resource::<RegionJob>();
    pending.region = None;
    next.set_if_different(RegionState::Globe);
}

/// [`RegionPreloadCancelled`]: drops the neighbour job in flight (never an enter or snapshot
/// job) and a ready [`PendingRegion`]. The active region and the state are untouched.
pub(super) fn cancel_preload(
    mut cancelled: MessageReader<RegionPreloadCancelled>,
    job: Option<Res<RegionJob>>,
    mut pending: ResMut<PendingRegion>,
    mut commands: Commands,
) {
    if cancelled.read().count() == 0 {
        return;
    }
    if job.is_some_and(|j| j.purpose == RequestPurpose::Neighbour) {
        commands.remove_resource::<RegionJob>();
    }
    pending.region = None;
}

/// [`RegionSwapRequested`]: promotes the pending neighbour to the active region in this frame
/// and sends [`RegionEntered`]. The caller gates it on an opaque cloud.
pub(super) fn swap_region(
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
        warn!("a region swap was requested with no neighbour ready; ignored");
        return;
    };
    entered.write(RegionEntered {
        spec: region.grid.spec,
        fallback: pending.fallback,
    });
    shown.0 = Some((region.grid.spec, pending.historical_biomes));
    commands.insert_resource(region);
    next.set_if_different(RegionState::InRegion);
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn start_region_request(
    mut requests: MessageReader<RegionRequested>,
    mut commands: Commands,
    globe: Option<Res<GlobeData>>,
    server: Res<AssetServer>,
    settings: Res<RegionSettings>,
    mut frame_cache: ResMut<FrameCache>,
    active: Option<Res<ActiveRegion>>,
    job: Option<Res<RegionJob>>,
    mut pending: ResMut<PendingRegion>,
    mut failed: MessageWriter<RegionPreloadFailed>,
    mut next: ResMut<NextState<RegionState>>,
    clock: Res<LoadClock>,
) {
    let now_s = clock.elapsed_s;
    // The last enter or snapshot request wins over any neighbour one in the same frame; else the
    // last neighbour request.
    let (mut main, mut neighbour) = (None, None);
    for request in requests.read().copied() {
        match request.purpose {
            RequestPurpose::Neighbour => neighbour = Some(request),
            _ => main = Some(request),
        }
    }
    // Every neighbour request is answered, ready or failed: one the job will not take fails
    // at once, so whoever asked (a hop) never waits on it.
    if main.is_some()
        && let Some(dropped) = neighbour
    {
        debug!(request = ?dropped, "neighbour requested with an enter or snapshot request; dropped");
        failed.write(RegionPreloadFailed {
            reason: RegionJobError::Superseded,
        });
    }
    let Some(request) = main.or(neighbour) else {
        return;
    };
    let purpose = request.purpose;
    let preload = purpose == RequestPurpose::Neighbour;
    if preload {
        // The concurrency rule: a neighbour never competes with an enter or snapshot job, and
        // needs a region to be a neighbour of. A neighbour job in flight is replaced below.
        let busy = job.is_some_and(|j| j.purpose != RequestPurpose::Neighbour);
        if busy || active.is_none() {
            debug!(
                ?request,
                "neighbour requested while a region job runs or no region is active; ignored"
            );
            failed.write(RegionPreloadFailed {
                reason: if busy {
                    RegionJobError::Busy
                } else {
                    RegionJobError::NoActiveRegion
                },
            });
            return;
        }
    }
    let Some(globe) = globe else {
        warn!(
            ?request,
            "region requested before the globe data loaded; ignored"
        );
        if preload {
            failed.write(RegionPreloadFailed {
                reason: RegionJobError::GlobeUnavailable,
            });
        }
        return;
    };
    let Some(spec) = spec_for(&request, &settings, &globe.timeline) else {
        warn!(
            ?request,
            "region requested at an invalid direction; ignored"
        );
        if preload {
            failed.write(RegionPreloadFailed {
                reason: RegionJobError::InvalidDirection,
            });
        }
        return;
    };
    // A new job supersedes any ready neighbour, which may be at another snapshot.
    pending.region = None;
    let loads = FrameLoads::start(
        &globe,
        spec.snapshot.myr(),
        &server,
        &mut frame_cache,
        now_s,
    );
    let replaces = active
        .filter(|_| !preload)
        .map(|a| a.grid.spec.snapshot)
        .filter(|&s| s != spec.snapshot);
    commands.insert_resource(RegionJob {
        spec,
        purpose,
        started: Instant::now(),
        replaces,
        frames_fetched: loads.fetched(),
        stage: Stage::Frames(loads),
    });
    if !preload {
        next.set_if_different(RegionState::Generating);
    }
}

/// Starts the tile manifest's load once the globe data is ready (before any region request:
/// the continental pass reads the overview), and takes it in when it arrives.
pub(super) fn poll_tile_manifest(
    mut index: ResMut<TileIndex>,
    server: Res<AssetServer>,
    mut manifests: ResMut<Assets<TileManifest>>,
    globe: Option<Res<GlobeData>>,
    clock: Res<LoadClock>,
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
    index.manifest = match server.load_state(handle) {
        LoadState::Loaded => match manifests.remove(handle) {
            Some(manifest) => {
                debug!(
                    tiles = manifest.tiles.len(),
                    overview = manifest.overview.is_some(),
                    "tile manifest loaded"
                );
                ManifestState::Ready(Arc::new(manifest))
            }
            None => {
                index.manifest_retry.record(true, clock.elapsed_s);
                ManifestState::Failed
            }
        },
        LoadState::Failed(e) => {
            index
                .manifest_retry
                .record(retryable_asset_error(&e), clock.elapsed_s);
            let error = describe_load_error(TILE_MANIFEST_PATH, &e);
            warn!(
                path = TILE_MANIFEST_PATH,
                error = error.trim_end(),
                "tile manifest unavailable; regions use globe-resolution data"
            );
            ManifestState::Failed
        }
        _ if load_timed_out(*started_s, clock.elapsed_s, None) => {
            index.manifest_retry.record(true, clock.elapsed_s);
            warn!(
                path = TILE_MANIFEST_PATH,
                timeout_s = LOAD_TIMEOUT_S,
                "tile manifest load timed out; regions use globe-resolution data"
            );
            ManifestState::Failed
        }
        _ => return,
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
    mut cache: ResMut<TileCache>,
    clock: Res<LoadClock>,
) {
    let now_s = clock.elapsed_s;
    let next = match &index.overview {
        OverviewState::Idle => match &index.manifest {
            ManifestState::Ready(manifest) => match &manifest.overview {
                Some(entry) => OverviewState::Loading(
                    Loading {
                        handle: load_checked(
                            &server,
                            &manifest.payload_path(OVERVIEW_PATH),
                            entry.settings(),
                        ),
                        started_s: now_s,
                    },
                    entry.bytes,
                ),
                None => {
                    warn!(
                        "the tile manifest lists no overview; region aprons use the globe frames"
                    );
                    OverviewState::Failed
                }
            },
            ManifestState::Failed => OverviewState::Failed,
            _ => return,
        },
        OverviewState::Loading(Loading { handle, started_s }, bytes) => {
            let problem = match server.load_state(handle) {
                LoadState::Loaded => match take_grid(&mut grids, handle) {
                    Some(grid) => match cache.set_overview(grid) {
                        Ok(()) => None,
                        Err(e) => Some((e.to_string(), false)),
                    },
                    None => Some(("the grid vanished after loading".to_string(), true)),
                },
                LoadState::Failed(e) => Some((
                    describe_load_error(OVERVIEW_PATH, &e)
                        .trim_end()
                        .to_string(),
                    retryable_asset_error(&e),
                )),
                _ if load_timed_out(*started_s, now_s, Some(*bytes)) => Some((
                    format!(
                        "the load timed out after {:.0} s",
                        load_timeout_s(Some(*bytes))
                    ),
                    true,
                )),
                _ => return,
            };
            match problem {
                None => OverviewState::Ready,
                Some((error, transient)) => {
                    index.overview_retry.record(transient, now_s);
                    warn!(
                        path = OVERVIEW_PATH,
                        error, "terrain overview unavailable; region aprons use the globe frames"
                    );
                    OverviewState::Failed
                }
            }
        }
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
    purpose: RequestPurpose,
    why: RegionJobError,
) {
    commands.remove_resource::<RegionJob>();
    if purpose == RequestPurpose::Neighbour {
        // Logged once, by the event's own logger.
        preload_failed.write(RegionPreloadFailed { reason: why });
        return;
    }
    warn!(error = %why, "region generation failed; back to the globe");
    commands.remove_resource::<ActiveRegion>();
    next.set_if_different(RegionState::Globe);
}

/// Starts loading each of `tiles` the cache lacks; a tile missing from the manifest is warned
/// about and left out (the region then falls back to globe-resolution data).
fn queue_tiles(
    server: &AssetServer,
    index: &TileIndex,
    cache: &TileCache,
    tiles: &[(u8, u8)],
    now_s: f64,
) -> Vec<PendingTile> {
    let mut pending = Vec::new();
    let Some(manifest) = index.manifest() else {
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
                bytes: entry.bytes,
                started_s: now_s,
            }),
            None => warn!(
                tile = path,
                "terrain tile is not in the tile manifest; this region falls back to \
                 globe-resolution data"
            ),
        }
    }
    pending
}

fn load_checked(server: &AssetServer, path: &str, settings: CpuGridSettings) -> Handle<CpuGrid> {
    server
        .load_builder()
        .with_settings(move |s: &mut CpuGridSettings| *s = settings.clone())
        .load::<CpuGrid>(path.to_string())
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
    cache: Res<TileCache>,
    mut next: ResMut<NextState<RegionState>>,
    mut preload_failed: MessageWriter<RegionPreloadFailed>,
    clock: Res<LoadClock>,
    hydro: Option<Res<HydroSettings>>,
) {
    let now_s = clock.elapsed_s;
    let Some(mut job) = job else { return };
    let spec = job.spec;
    let purpose = job.purpose;
    let Stage::Frames(loads) = &mut job.stage else {
        return;
    };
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
                    purpose,
                    e.into(),
                );
            }
        };
    let probe = probe_started.elapsed();
    let pending = queue_tiles(&server, &index, &cache, &needed, now_s);
    job.stage = Stage::Tiles {
        frames,
        needed,
        probe,
        pending,
        lake_tiles_asked: false,
        fetched: 0,
        bytes: 0,
        hydro: HydroWait::default(),
        climate: ClimateWait::default(),
        landuse: LandUseWait::default(),
        #[cfg(not(target_arch = "wasm32"))]
        early: None,
    };
}

/// Takes in one finished (or timed-out) tile load; `true` if the tile is now in the cache.
#[instrument(level = "debug", skip_all, fields(path = %tile.path, timed_out = timed_out), ret)]
fn receive_tile(
    tile: &PendingTile,
    state: LoadState,
    timed_out: bool,
    grids: &mut Assets<CpuGrid>,
    cache: &mut TileCache,
    needed: &[(u8, u8)],
) -> bool {
    let problem = match state {
        _ if timed_out => format!(
            "the load timed out after {:.0} s",
            load_timeout_s(Some(tile.bytes))
        ),
        LoadState::Loaded => match take_grid(grids, &tile.handle) {
            None => "the grid vanished after loading".to_string(),
            Some(grid) => match cache.insert(tile.key, grid, needed) {
                Ok(()) => return true,
                Err(e) => e.to_string(),
            },
        },
        LoadState::Failed(e) => describe_load_error(&tile.path, &e).trim_end().to_string(),
        _ => unreachable!("called only for finished or timed-out loads"),
    };
    warn!(
        tile = tile.path,
        error = problem,
        "terrain tile unavailable; this region falls back to globe-resolution data"
    );
    false
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn advance_tiles(
    job: Option<ResMut<RegionJob>>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut cache: ResMut<TileCache>,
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
) {
    let now_s = clock.elapsed_s;
    let Some(mut job) = job else { return };
    let spec = job.spec;
    let purpose = job.purpose;
    let Stage::Tiles {
        frames,
        needed,
        probe,
        pending,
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
        return;
    };
    // The climate grids and the land-use steps load alongside the tiles and the era's pass
    // (ruling R4-3).
    let _ = climate_gate.region_climate(spec.snapshot, climate, &server, &mut grids, now_s);
    let _ = landuse_gate.region_landuse(spec.snapshot, landuse, &server, &mut grids, now_s);
    let mut failure = None;
    pending.retain(|tile| {
        let state = server.load_state(&tile.handle);
        let load = match state {
            LoadState::Loaded => TileLoad::Loaded,
            LoadState::Failed(_) => TileLoad::Failed,
            _ => TileLoad::Loading,
        };
        match tile_step(purpose, load, tile.started_s, tile.bytes, now_s) {
            TileStep::Wait => return true,
            TileStep::FailJob => {
                failure = Some(RegionJobError::TileTimedOut {
                    path: tile.path.clone(),
                    timeout_s: load_timeout_s(Some(tile.bytes)),
                });
            }
            TileStep::Take { timed_out } => {
                if receive_tile(tile, state, timed_out, &mut grids, &mut cache, needed) {
                    *fetched += 1;
                    *bytes += tile.bytes;
                }
            }
        }
        false
    });
    if let Some(why) = failure {
        return fail(&mut commands, &mut next, &mut preload_failed, purpose, why);
    }
    if !pending.is_empty() || !index.overview_settled() {
        return;
    }
    // The lattice fill needs only the tiles and frames: start it now, alongside the era's pass.
    #[cfg(not(target_arch = "wasm32"))]
    if early.is_none()
        && settings.mode == GenMode::Parallel
        && let Some(globe) = globe.as_deref()
    {
        let tiles = cache.tile_set(needed);
        let fallback = !tiles.missing(needed).is_empty();
        let inputs = GenInputs {
            spec,
            timeline: globe.timeline.clone(),
            crust: globe.crust.clone(),
            tiles,
            frames: frames.clone(),
            fallback,
            hydro: None,
            climate: None,
            landuse: None,
        };
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let task = bevy::tasks::AsyncComputeTaskPool::get()
            .spawn(async move { generate::fill_until_cancelled(&inputs, &worker_cancel) });
        *early = Some(EarlyFillTask {
            task: Some(task),
            cancel,
        });
    }
    #[cfg(target_arch = "wasm32")]
    let _ = &settings;
    // The era's continental pass: ready, or this job waits for it (and asks for it once).
    let shown_neighbour = purpose == RequestPurpose::Neighbour;
    let Some(hydrology) = hydro_gate.wait(spec.snapshot, hydro, now_s, shown_neighbour) else {
        return;
    };
    let (hydro_wait, hydro_wait_s) = (hydro.waited(), hydro.waited_s());
    let Some(globe) = globe else {
        return fail(
            &mut commands,
            &mut next,
            &mut preload_failed,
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
                        info!(tiles = new.len(), "tiles under nearby lakes");
                        needed.extend(new.iter().copied());
                        *pending = queue_tiles(&server, &index, &cache, &new, now_s);
                        if !pending.is_empty() {
                            return;
                        }
                    }
                }
                Err(e) => warn!(error = %e, "the lakes' tiles could not be listed"),
            }
        }
    }
    let tiles = cache.tile_set(needed);
    let missing = tiles.missing(needed);
    let fallback = !missing.is_empty();
    info!(
        needed = needed.len(),
        fetched = *fetched,
        bytes = *bytes,
        missing = missing.len(),
        overview = tiles.has_overview(),
        cached = cache.len(),
        probe_ms = format!("{:.1}", probe.as_secs_f64() * 1e3),
        "region tiles ready"
    );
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

/// The climate stage (M4 Task 4): once the era's climate grids are in (or the region has none:
/// the present, beyond 120 ka, or the climate unavailable), starts the run. It waits only on
/// asset loads, each bounded by its timeout and the whole wait by [`climate_wait_max_s`], and
/// never blocks a frame.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn advance_climate(
    job: Option<ResMut<RegionJob>>,
    active: Option<Res<ActiveRegion>>,
    shown: Res<ShownBiomes>,
    settings: Res<RegionSettings>,
    clock: Res<LoadClock>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    mut gate: ClimateGate,
    mut landuse_gate: LandUseGate,
) {
    let Some(mut job) = job else { return };
    let spec = job.spec;
    let keeps_today = job.purpose == RequestPurpose::Neighbour
        && shown.neighbour_keeps_today(active.as_deref(), spec.snapshot);
    let Stage::Climate {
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
    let ready = climate_ready.is_some() && landuse_ready.is_some();
    let (climate, landuse_steps) = match climate_step(ready, *since_s, *max_s, now_s) {
        ClimateStep::Wait => return,
        ClimateStep::Start => (climate_ready.flatten(), landuse_ready.flatten()),
        ClimateStep::GiveUp => {
            let why = format!(
                "did not load within the {max_s:.1} s the hop's hold leaves after the era's pass"
            );
            if climate_ready.is_none() {
                gate.give_up(wait, &format!("the climate grids {why}"));
            }
            if landuse_ready.is_none() {
                landuse_gate.give_up(landuse, &format!("the land-use steps {why}"));
            }
            (climate_ready.flatten(), landuse_ready.flatten())
        }
    };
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
        && timefly_core::worldgen::coarse::apron_reads_present_terrain(
            &inputs.timeline,
            spec.snapshot.myr(),
        );
    let run = match settings.mode {
        #[cfg(not(target_arch = "wasm32"))]
        GenMode::Parallel => {
            // The run takes up the lattice fill started with the tiles, waiting for it if need
            // be, and shares its cancel flag.
            let (fill, cancel) = match early.take() {
                Some(mut e) => (e.task.take(), e.cancel.clone()),
                None => (None, Arc::new(std::sync::atomic::AtomicBool::new(false))),
            };
            let worker_cancel = cancel.clone();
            let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                let early = match fill {
                    Some(fill) => fill.await,
                    None => None,
                };
                generate::generate_until_cancelled(&inputs, early, &worker_cancel)
            });
            Running::Task { task, cancel }
        }
        #[cfg(target_arch = "wasm32")]
        GenMode::Parallel => Running::Budgeted(BudgetedRun::new(inputs, web_budget(), probe)),
        GenMode::Budgeted { budget } => Running::Budgeted(BudgetedRun::new(inputs, budget, probe)),
    };
    job.stage = Stage::Running {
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
    large_budget: Option<Res<LargeGenBudget>>,
) {
    let Some(mut job) = job else { return };
    let job = &mut *job;
    let purpose = job.purpose;
    let Stage::Running {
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
        Running::Task { task, .. } => bevy::tasks::futures::check_ready(task),
        Running::Budgeted(run) => {
            let large = large_budget.is_some_and(|c| c.0);
            let flight_preload = purpose == RequestPurpose::Neighbour;
            let budget = gen_budget(run.base_budget(), large, flight_preload);
            if run.budget() != budget {
                debug!(
                    budget_ms = budget.as_secs_f64() * 1e3,
                    large, flight_preload, "region generation budget"
                );
                run.set_budget(budget);
            }
            run.poll_slice()
                .map(|r| r.map(|grid| (grid, run.prep_times())))
        }
    };
    let Some(result) = result else { return };
    let (grid, prep_ms) = match result {
        Ok(done) => done,
        Err(e) => {
            return fail(
                &mut commands,
                &mut next,
                &mut preload_failed,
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
            pending.region = Some(region);
            pending.fallback = *fallback;
            pending.historical_biomes = *historical_biomes;
        }
        Finish::Show(_) => {
            shown.0 = Some((spec, *historical_biomes));
            commands.insert_resource(region);
        }
    }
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
    use bevy::math::DVec3;
    use proptest::prelude::*;
    use timefly_core::surface::{FrameMeta, FrameSource};

    use super::*;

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
        #![proptest_config(ProptestConfig::with_cases(256))]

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
