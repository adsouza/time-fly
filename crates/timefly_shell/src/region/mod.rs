//! Regions in the shell (design spec §6.1): turning a [`RegionRequested`] into an
//! [`ActiveRegion`].
//!
//! A request runs through three stages, one job at a time (a new request replaces the job in
//! flight, which cancels it; a [`RequestPurpose::Neighbour`] request is the exception, see
//! [`RegionRequested`]):
//!
//! 1. **Frames.** The globe frames the snapshot's coarse field reads (`frames_needed`), from the
//!    bounded [`FrameCache`] or loaded again as [`CpuGrid`]s ([`frames::FrameLoads`], shared
//!    with the continental pass).
//! 2. **Tiles.** A probe field gives the tiles the inner field reads (`tiles_needed`, which
//!    follows plate rotations). Tiles not in the [`TileCache`] load through the asset server,
//!    checked against the manifest. The manifest and the overview start loading as
//!    soon as the globe data is ready and outside any job, so cancelling a request never
//!    cancels them. A later request can retry transient failures. A missing or corrupt tile is a `warn` and makes the region fall back
//!    (`fallback == true`), never a failure. With the tiles in, the job waits for its era's
//!    continental pass ([`crate::hydro::HydroGate`]; [`RegionGenerated::hydro_wait_ms`]).
//!    Then, for `0 < age <= 120 ka`, it reads today's and the era's climate grids for its
//!    biome ([`crate::hydro::climate::ClimateGate`], M4 Task 4), shared with the pass through
//!    the session's grid cache. If a required grid is unavailable, that region keeps today's biomes.
//! 3. **Generation.** Native: the prep on an
//!    [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) task, then the rows
//!    across the pool. Web: time-boxed slices of [`WEB_GEN_BUDGET_MS`] per frame, or
//!    [`WEB_GEN_LARGE_BUDGET_MS`] while no region is on screen to keep smooth: a first entry
//!    from the globe, or a snapshot change held under the opaque cloud ([`LargeGenBudget`],
//!    [`gen_budget`]).
//!
//! Then [`ActiveRegion`] is inserted, [`RegionGenerated`] and [`RegionEntered`] (or
//! [`RegionSnapshotChanged`], when it replaces a region at another snapshot) are sent, and the
//! state enters [`RegionState::InRegion`]. A [`RegionLeaveRequested`] removes the region (or cancels the
//! job) and returns to [`RegionState::Globe`]. A failure (a frame that will not load, an
//! invalid field) logs a `warn` and also returns to the globe.
//!
//! A [`RequestPurpose::Neighbour`] request generates a region beside the current one without
//! leaving it: the result waits in [`PendingRegion`], the state stays `InRegion`, and a failure
//! is a [`RegionPreloadFailed`] (never a return to the globe). [`RegionSwapRequested`] promotes
//! it; whoever sends that gates it on an opaque cloud. In the web's region worker neighbours are
//! made before any request, too, and kept on disk ([`early`]).

pub mod canals;
pub mod early;
pub mod frames;
pub mod generate;
pub mod globe_tiles;
mod job;
mod job_events;
pub mod launch;
mod worker_events;
pub use worker_events::RegionWorkerEvent;
pub mod tiles;
pub mod worker;

use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::RenderDir;
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::region::{APRON_RES, REGION_RES};

pub use crate::clock::{LOAD_CLOCK_MAX_DELTA_S, LoadClock, advance_load_clock};
use crate::diagnostics::aspects::DiagnosticsAppExt;
pub use crate::grid_load::LOAD_TIMEOUT_S;
use frames::{CpuGrid, CpuGridLoader, FrameCache};
pub use job::{RegionDoing, region_job_progress};
pub use job::{RegionJob, TileIndex, swap_region};
use job::{
    advance_climate, advance_frames, advance_tiles, cancel_preload, leave_region, poll_generation,
    poll_overview, poll_tile_manifest, publish_doing, start_region_request,
};
pub use job_events::{RegionDataFallback, RegionGenerationMetrics, RegionJobProgress, TilesReady};
use tiles::{TileCache, TileManifest, TileManifestLoader};

/// The web's generation budget per frame (design spec §6.1).
pub const WEB_GEN_BUDGET_MS: f64 = 6.0;
/// The web's generation budget per frame while no region is on screen to keep smooth (a first
/// entry, generated while the globe stays in view, or a snapshot change held under the opaque
/// cloud): the run takes most of a 60 Hz frame. At 6 ms a slice gets about a third of each
/// 16.7 ms frame (wall time ≈ 2.8 × CPU time); at 12 ms about two thirds (≈ 1.4 ×). The
/// Aegean's first entry took 628 slices of 6 ms in Chrome (≈ 10.5 s); at 12 ms about half as
/// many.
pub const WEB_GEN_LARGE_BUDGET_MS: f64 = 12.0;
/// The large budget's share of a frame that takes longer than a computer's: at a fixed 12 ms a
/// frame a region's 630 slices took minutes on an iPad whose frames took half a second each (the
/// owner's, 2026-12-25), and a frame that waits for the graphics chip leaves the page idle.
const LARGE_BUDGET_SHARE: f64 = 1.0 / 3.0;
/// The most a slow frame's share grows to: the sound queue bridges a hold of 350 ms at most
/// (`web_startup.js`).
const MOST_GEN_BUDGET_MS: f64 = 100.0;
/// The web's generation budget per frame while a neighbour preloads during flight
/// ([`RequestPurpose::Neighbour`]): the region on screen is being flown, so the slice is half the
/// usual one. The large budget still wins under an opaque cloud.
pub const WEB_FLIGHT_GEN_BUDGET_MS: f64 = 3.0;
/// The detail seed of every region: a region is a function of its centre and snapshot.
pub const REGION_SEED: u32 = 0x7F1E_0002;

/// Where the player is.
#[derive(States, Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum RegionState {
    #[default]
    Globe,
    /// A region is being prepared (frames, tiles, generation). An [`ActiveRegion`] being
    /// replaced stays until the new one is ready.
    Generating,
    /// [`ActiveRegion`] holds the current region.
    InRegion,
}

pub use timefly_flow::{RequestId, RequestPurpose};

/// Bump when an identical spec and bake intentionally produce a different world.
pub const GENERATOR_VERSION: u32 = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GenerationContract {
    pub generator: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_digest: Option<String>,
    pub hydrology_resolution: Option<u32>,
    /// Missing when the pass ran, even if the region later acquired these inputs.
    #[serde(default)]
    pub hydrology_missing: crate::hydro::MissingInputs,
    pub historical_climate: bool,
    pub land_use_loaded: bool,
    pub overview_used: bool,
    pub missing_tiles: Vec<(u8, u8)>,
    pub globe_sha256: String,
    pub terrain_sha256: Option<String>,
    pub climate_sha256: Option<String>,
    pub land_use_sha256: Option<String>,
}

/// Abandon just this foreground request, leaving any replacement alone.
#[derive(Message, Copy, Clone, Debug)]
pub struct RegionCancelRequested(pub RequestId);

/// One terminal result for the message ID returned by writing RegionRequested.
#[derive(Message, Clone, Debug)]
pub struct RegionOutcome {
    pub id: RequestId,
    pub purpose: RequestPurpose,
    pub result: RegionResult,
}

impl RegionOutcome {
    /// The outcome's logger (spec §20, registered with the event). One line per command: a
    /// rejected foreground request is a `warn`; a neighbour's rejection is logged by
    /// [`RegionPreloadFailed`] and a failure by [`RegionGenerationFailed`], so those, and the
    /// routine outcomes, are `debug`. Never the provenance's debug form, which is long.
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        let (id, purpose) = (self.id.0, self.purpose);
        match &self.result {
            RegionResult::Rejected(reason) if !purpose.is_background() => {
                warn!(event, request_id = id, ?purpose, error = %reason, "region request rejected");
            }
            RegionResult::Rejected(reason) | RegionResult::Failed(reason) => {
                debug!(event, request_id = id, ?purpose, error = %reason, "region request ended");
            }
            RegionResult::Shown(_) => debug!(event, request_id = id, ?purpose, "region shown"),
            RegionResult::Preloaded(_) => {
                debug!(event, request_id = id, ?purpose, "region preloaded")
            }
            RegionResult::Cancelled => {
                debug!(event, request_id = id, ?purpose, "region request cancelled")
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum RegionResult {
    Shown(RegionProvenance),
    Preloaded(RegionProvenance),
    Rejected(RegionJobError),
    Cancelled,
    Failed(RegionJobError),
}

/// Why a region used coarse terrain for an individual tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileFallback {
    ManifestUnavailable,
    Unlisted,
    TimedOut,
    Vanished,
    InvalidTile,
    AssetLoad,
}

pub type TileFallbacks = std::collections::BTreeMap<(u8, u8), TileFallback>;

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct RegionProvenance {
    pub contract: GenerationContract,
    pub spec: RegionSpec,
    /// Timeline frames and full-resolution terrain tiles supplied to the generator.
    pub frame_indices: Vec<usize>,
    pub terrain_tiles: Vec<(u8, u8)>,
    pub missing_tiles: Vec<(u8, u8)>,
    pub tile_fallbacks: TileFallbacks,
    pub overview: bool,
    /// Climate bracket, land-use steps and hydrology age in years before present.
    pub climate: timefly_flow::Input<[f64; 2]>,
    pub land_use: timefly_flow::Input<Vec<f64>>,
    pub hydrology: timefly_flow::Input<f64>,
}

/// Request: generate the region centred on `era_dir` (an era-frame direction) at `snapshot`.
/// Accepted in any state. An [`Enter`](RequestPurpose::Enter) or
/// [`Snapshot`](RequestPurpose::Snapshot) request replaces any job in flight (a
/// [`Neighbour`](RequestPurpose::Neighbour) one included) and drops a ready [`PendingRegion`].
/// A `Neighbour` request replaces an older `Neighbour` job, and is ignored while an enter or
/// snapshot job runs, or when no region is active. Several requests in one frame: the last
/// enter or snapshot one wins over any neighbour one.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct RegionRequested {
    pub era_dir: RenderDir,
    pub snapshot: YearsBp,
    pub purpose: RequestPurpose,
}

impl From<timefly_flow::navigate::RegionRequest> for RegionRequested {
    fn from(r: timefly_flow::navigate::RegionRequest) -> Self {
        RegionRequested {
            era_dir: r.era_dir,
            snapshot: r.snapshot,
            purpose: r.purpose,
        }
    }
}

impl From<RegionState> for timefly_flow::navigate::RegionStage {
    fn from(state: RegionState) -> Self {
        use timefly_flow::navigate::RegionStage;
        match state {
            RegionState::Globe => RegionStage::Globe,
            RegionState::Generating => RegionStage::Generating,
            RegionState::InRegion => RegionStage::InRegion,
        }
    }
}

pub fn shown_fixture(id: usize, spec: RegionSpec) -> RegionOutcome {
    use timefly_flow::{Fallback, Input};
    RegionOutcome {
        id: RequestId(id),
        purpose: RequestPurpose::Enter,
        result: RegionResult::Shown(RegionProvenance {
            spec,
            contract: GenerationContract::default(),
            frame_indices: Vec::new(),
            terrain_tiles: Vec::new(),
            missing_tiles: Vec::new(),
            tile_fallbacks: Default::default(),
            overview: false,
            climate: Input::Fallback(Fallback::Disabled),
            land_use: Input::Fallback(Fallback::Disabled),
            hydrology: Input::Fallback(Fallback::Disabled),
        }),
    }
}

/// The neighbour generated by a [`RequestPurpose::Neighbour`] request, ready to be promoted by a
/// [`RegionSwapRequested`]. Cleared by a swap, a [`RegionPreloadCancelRequested`], a [`RegionLeaveRequested`], a
/// newer neighbour request and any enter or snapshot request, so a stale neighbour is never
/// promoted and no grid outlives its use.
#[derive(Resource, Clone, Debug, Default)]
pub struct PendingRegion {
    pub provenance: Option<RegionProvenance>,
    pub region: Option<ActiveRegion>,
    /// Whether the ready neighbour fell back (its [`RegionGenerated::fallback`]): the swap's
    /// [`RegionEntered`] carries it, so the notice starts at the swap, not at the preload.
    pub fallback: bool,
    /// Whether the ready neighbour's biomes came from its era's climate (its
    /// [`RegionGenerated::historical_biomes`]): the swap hands it to [`ShownBiomes`].
    pub historical_biomes: bool,
}

/// Whether the shown region's biomes came from its era's climate, with the region's spec. A
/// neighbour of its era that would have the era's climate while the shown region has today's
/// (a climate grid failed for it, then loaded) takes today's too, so a hop shows no biome seam;
/// the next entry or snapshot change gets the era's climate. Set where a generated region is
/// shown: the enter or snapshot change, and the swap.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct ShownBiomes(pub Option<(RegionSpec, bool)>);

impl ShownBiomes {
    /// Whether a neighbour of `active`'s era at `snapshot` keeps today's biomes because `active`
    /// has them. A region this resource did not record (put in place by a tool) constrains
    /// nothing.
    pub fn neighbour_keeps_today(&self, active: Option<&ActiveRegion>, snapshot: YearsBp) -> bool {
        active.is_some_and(|a| {
            a.grid.spec.snapshot == snapshot && self.0 == Some((a.grid.spec, false))
        })
    }
}

/// Drops the neighbour: the [`RequestPurpose::Neighbour`] job in flight and a ready
/// [`PendingRegion`]. [`ActiveRegion`] and [`RegionState`] are untouched; an enter or snapshot
/// job is not a preload and keeps running.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct RegionPreloadCancelRequested;

/// Promotes [`PendingRegion`] to [`ActiveRegion`] in the frame this message is read, and sends
/// [`RegionEntered`] for it; the old grid is dropped. With no pending region it is a `warn` and
/// nothing else.
///
/// The caller is responsible for the opacity gate: the global rule is that a world swap happens
/// only on a frame where the cloud's density is exactly 1.0, and this plugin does not check it.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct RegionSwapRequested;

/// Admission and execution failures that may be reported by a neighbour preload.
#[derive(Clone, Debug, thiserror::Error)]
pub enum RegionJobError {
    #[error("another region request took priority")]
    Superseded,
    #[error("an enter or snapshot job is running")]
    Busy,
    #[error("no region is active")]
    NoActiveRegion,
    #[error("the globe data is not loaded")]
    GlobeUnavailable,
    #[error("the region direction is invalid")]
    InvalidDirection,
    #[error("{0}")]
    Frame(#[from] frames::FrameLoadError),
    #[error("{path}: the load timed out after {timeout_s:.0} s")]
    TileTimedOut { path: String, timeout_s: f64 },
    #[error("{0}")]
    Generation(#[from] generate::GenError),
}

/// Failed entry or snapshot replacement. The active region is discarded.
#[derive(Message, Clone, Debug)]
pub struct RegionGenerationFailed {
    pub purpose: RequestPurpose,
    pub reason: RegionJobError,
}
impl RegionGenerationFailed {
    fn log(&self) {
        warn!(
            event = std::any::type_name::<Self>(),
            purpose = ?self.purpose,
            error = %self.reason,
            "region generation failed; back to the globe"
        );
    }
}

/// Domain event: a [`RequestPurpose::Neighbour`] job failed or timed out (a frame that will not
/// load, an invalid field, a tile load that timed out, an unusable request). Logged at `warn`.
/// The active region and the state are untouched.
#[derive(Message, Clone, Debug)]
pub struct RegionPreloadFailed {
    pub reason: RegionJobError,
}

impl RegionPreloadFailed {
    /// Logs the event once, with the reason's cleaned text: never its debug form, which names the
    /// absolute asset path. A load or generation failure is a `warn`; a request the job would not
    /// take (superseded, busy, no region, no globe data, a bad direction) is routine, `info`.
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match &self.reason {
            RegionJobError::Frame(_)
            | RegionJobError::TileTimedOut { .. }
            | RegionJobError::Generation(_) => {
                warn!(event, error = %self.reason, "neighbour preload failed; the region stays");
            }
            _ => info!(event, reason = %self.reason, "neighbour preload not taken"),
        }
    }
}
/// Domain event: a region's grid is ready. `millis` runs from the request to the grid being
/// ready, less the wait for the era's continental pass (`hydro_wait_ms`, reported apart: the
/// generation-time targets bound the region's own work); `tiles_fetched` counts tiles loaded
/// for it (cache hits excluded) and `bytes_fetched` their file bytes (the session's one-time
/// manifest and overview not included); `fallback` says some tile it needs is missing, so part
/// of the inner field uses globe-resolution data.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct RegionGenerated {
    pub spec: RegionSpec,
    pub millis: u32,
    pub tiles_fetched: u32,
    pub bytes_fetched: u64,
    /// Globe frame files loaded for it (0 when the frame cache held them all).
    pub frames_fetched: u32,
    pub fallback: bool,
    /// How long the job waited for its era's continental pass (0 when it was cached, disabled
    /// or failed), rounded up to whole milliseconds.
    pub hydro_wait_ms: u32,
    /// Whether the region generated with its era's hydrology ([`GenInputs::hydro`]).
    ///
    /// [`GenInputs::hydro`]: generate::GenInputs::hydro
    pub hydrology: bool,
    /// The apron field used the terrain overview as a source for present-day geography.
    pub apron_uses_overview: bool,
    /// The biome pass received historical climate grids.
    pub historical_biomes: bool,
    /// How long the prep took in each of its stages ([`generate::PrepTimes`]).
    pub prep_ms: generate::PrepTimes,
}

/// Domain event: the player entered a region from the globe (or from a region at the same
/// snapshot), sent with [`RegionGenerated`] when [`ActiveRegion`] is inserted; or a hop's
/// neighbour was promoted ([`RegionSwapRequested`]). `fallback` is the region's
/// [`RegionGenerated::fallback`] (for a neighbour, sent at its preload and carried in
/// [`PendingRegion`]).
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct RegionEntered {
    pub spec: RegionSpec,
    pub fallback: bool,
}

/// The active region has been removed following a leave command.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct RegionLeft;

/// Leaving the region, written by whoever leaves (Task 9's `Backspace`, once the view is back on
/// the globe). The plugin then removes [`ActiveRegion`], cancels any job and enters
/// [`RegionState::Globe`]; the logger records it as a domain event.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct RegionLeaveRequested;

/// Domain event: a region replaced the active one at another snapshot (a snapshot change inside
/// a region, design spec §6.2).
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct RegionSnapshotChanged {
    pub from: YearsBp,
    pub to: YearsBp,
    pub spec: RegionSpec,
}

/// The current region: its grid and its frame (local metres ↔ era directions).
#[derive(Resource, Clone, Debug)]
pub struct ActiveRegion {
    pub grid: Arc<RegionGrid>,
    pub frame: RegionFrame,
}

/// How rows are generated.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GenMode {
    /// Across the async compute pool (native only; the web uses `Budgeted` instead).
    Parallel,
    /// Time-boxed slices on the main thread, `budget` per frame.
    Budgeted { budget: Duration },
}

/// [`WEB_GEN_BUDGET_MS`] as a duration.
pub fn web_budget() -> Duration {
    Duration::from_secs_f64(WEB_GEN_BUDGET_MS / 1000.0)
}

/// The slice budget for a time-boxed run started with `base`, when the last frame took `frame`: at
/// least [`WEB_GEN_LARGE_BUDGET_MS`], or its share of a slow frame ([`LARGE_BUDGET_SHARE`]), when
/// it may take the large budget; else at most [`WEB_FLIGHT_GEN_BUDGET_MS`] for a neighbour
/// preloading during flight (`flight_preload`); `base` otherwise. Native runs are not time-boxed,
/// so none of this applies to them.
pub fn gen_budget(base: Duration, large: bool, flight_preload: bool, frame: Duration) -> Duration {
    let ms = |ms: f64| Duration::from_secs_f64(ms / 1000.0);
    if large {
        let share = frame.mul_f64(LARGE_BUDGET_SHARE);
        base.max(ms(WEB_GEN_LARGE_BUDGET_MS))
            .max(share.min(ms(MOST_GEN_BUDGET_MS)))
    } else if flight_preload {
        base.min(ms(WEB_FLIGHT_GEN_BUDGET_MS))
    } else {
        base
    }
}

/// Whether a time-boxed generation may take the large budget ([`gen_budget`]): no region is on
/// screen to keep smooth. Written by region navigation each frame
/// (`NavPhase::allows_large_gen_budget`); `false` without it.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LargeGenBudget(pub bool);

/// What sets a time-boxed run's budget each frame ([`gen_budget`]).
#[derive(SystemParam)]
pub(crate) struct GenPace<'w> {
    large: Option<Res<'w, LargeGenBudget>>,
    time: Option<Res<'w, Time<Real>>>,
}

impl GenPace<'_> {
    /// Whether the large budget holds.
    pub(crate) fn is_large(&self) -> bool {
        self.large.as_ref().is_some_and(|large| large.0)
    }

    pub(crate) fn budget(&self, base: Duration, flight_preload: bool) -> Duration {
        let frame = self
            .time
            .as_ref()
            .map_or(Duration::ZERO, |time| time.delta());
        gen_budget(base, self.is_large(), flight_preload, frame)
    }
}

impl GenMode {
    /// The web's time box.
    pub fn web() -> GenMode {
        GenMode::Budgeted {
            budget: web_budget(),
        }
    }
}

impl Default for GenMode {
    fn default() -> Self {
        if cfg!(target_arch = "wasm32") {
            GenMode::web()
        } else {
            GenMode::Parallel
        }
    }
}

/// Region generation settings. The resolutions default to the standard ones; tests lower them.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct RegionSettings {
    pub inner_res: u32,
    pub apron_res: u32,
    pub mode: GenMode,
}

impl Default for RegionSettings {
    fn default() -> Self {
        RegionSettings {
            inner_res: REGION_RES,
            apron_res: APRON_RES,
            mode: GenMode::default(),
        }
    }
}

/// The region job's systems (requests, loading, generation). They insert [`ActiveRegion`] and
/// send the region events; region navigation orders itself after them, so it sees a new region
/// in the same frame it is inserted.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegionSystems;

/// The region swap: [`RegionSwapRequested`] promotes [`PendingRegion`]. After
/// [`RegionSystems`]; region navigation, which sends it, orders it after itself and before the
/// terrain scene and the fly camera, so a swap is one frame: the message, the fly carried into
/// the new region, the new region active and the terrain scene on its grid.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegionSwapSystems;

pub struct RegionPlugin;

impl Plugin for RegionPlugin {
    #[tracing::instrument(name = "RegionPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_asset::<CpuGrid>()
            .init_asset_loader::<CpuGridLoader>()
            .init_asset::<TileManifest>()
            .init_asset_loader::<TileManifestLoader>()
            .init_resource::<TileCache>()
            .init_resource::<FrameCache>()
            .init_resource::<job::CachedLatticeFill>()
            .init_resource::<TileIndex>()
            .init_resource::<globe_tiles::GlobeTileWants>()
            .init_resource::<globe_tiles::GlobeTileLoads>()
            .init_resource::<RegionSettings>()
            .init_resource::<LargeGenBudget>()
            .init_resource::<RegionDoing>()
            .init_resource::<PendingRegion>()
            .init_resource::<early::KeptRegions>()
            .init_resource::<early::FlightOutlook>()
            .init_resource::<ShownBiomes>()
            .init_resource::<crate::application::view::Canals>()
            .add_logged_state::<RegionState>()
            .add_structured_domain_event(RegionOutcome::log)
            .add_domain_event::<RegionRequested>()
            .add_domain_event::<RegionCancelRequested>()
            .add_domain_event::<RegionGenerated>()
            .add_domain_event::<RegionEntered>()
            .add_domain_event::<RegionLeaveRequested>()
            .add_domain_event::<RegionLeft>()
            .add_domain_event::<RegionSnapshotChanged>()
            .add_domain_event::<RegionPreloadCancelRequested>()
            .add_domain_event::<RegionSwapRequested>()
            .add_structured_domain_event(RegionPreloadFailed::log)
            .add_structured_domain_event(RegionGenerationFailed::log)
            .add_structured_domain_event(RegionDataFallback::log)
            .add_structured_domain_event(RegionJobProgress::log)
            .add_structured_domain_event(RegionGenerationMetrics::log)
            .add_structured_domain_event(RegionWorkerEvent::log)
            .add_systems(PostUpdate, worker::drain_worker_events)
            .add_systems(
                Update,
                // A nymph that travels through time is put in the new region's canal at once.
                canals::trace_channels
                    .after(RegionSystems)
                    .before(crate::application::schedule::NavigationSystems),
            )
            .add_systems(
                Update,
                (
                    leave_region,
                    job::cancel_request,
                    cancel_preload,
                    start_region_request,
                    early::make_neighbours_early,
                    poll_tile_manifest,
                    poll_overview,
                    globe_tiles::stream_globe_tiles,
                    advance_frames,
                    advance_tiles,
                    advance_climate,
                    job::poll_early,
                    poll_generation,
                    publish_doing,
                )
                    .chain()
                    .in_set(RegionSystems),
            )
            .configure_sets(Update, RegionSwapSystems.after(RegionSystems))
            .add_systems(Update, swap_region.in_set(RegionSwapSystems));
        #[cfg(target_arch = "wasm32")]
        app.add_systems(
            Update,
            (worker::start_worker, worker::pump_worker)
                .chain()
                .before(RegionSystems),
        );
        crate::clock::add_load_clock(app);
        launch::add_launch_systems(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A computer's frame.
    const FRAME: Duration = Duration::from_micros(16_667);

    #[test]
    fn the_large_budget_is_a_share_of_a_slow_frame() {
        let ms = |v: f64| Duration::from_secs_f64(v / 1000.0);
        let budget = |large, frame| gen_budget(web_budget(), large, false, ms(frame));
        assert_eq!(budget(true, 60.0), ms(60.0).mul_f64(LARGE_BUDGET_SHARE));
        assert!(budget(true, 60.0) > ms(WEB_GEN_LARGE_BUDGET_MS));
        assert_eq!(budget(true, 1_000.0), ms(MOST_GEN_BUDGET_MS));
        // A region on screen keeps its frames.
        assert_eq!(budget(false, 1_000.0), web_budget());
    }

    #[test]
    fn the_large_budget_doubles_the_web_budget() {
        let ms = |v: f64| Duration::from_secs_f64(v / 1000.0);
        assert_eq!(
            gen_budget(web_budget(), false, false, FRAME),
            ms(WEB_GEN_BUDGET_MS)
        );
        assert_eq!(
            gen_budget(web_budget(), true, false, FRAME),
            ms(WEB_GEN_LARGE_BUDGET_MS)
        );
        assert_eq!(WEB_GEN_LARGE_BUDGET_MS, 2.0 * WEB_GEN_BUDGET_MS);
        // A larger base (a test's) is never shrunk.
        assert_eq!(gen_budget(ms(20.0), true, false, FRAME), ms(20.0));
        assert_eq!(gen_budget(ms(0.5), false, false, FRAME), ms(0.5));
    }

    #[test]
    fn the_flight_budget_is_smaller_on_the_web() {
        let ms = |v: f64| Duration::from_secs_f64(v / 1000.0);
        assert_eq!(WEB_FLIGHT_GEN_BUDGET_MS, 3.0);
        // A preload during flight takes half the usual web slice.
        assert_eq!(
            gen_budget(web_budget(), false, true, FRAME),
            ms(WEB_FLIGHT_GEN_BUDGET_MS)
        );
        // Under an opaque cloud (no region to keep smooth) the large budget wins.
        assert_eq!(
            gen_budget(web_budget(), true, true, FRAME),
            ms(WEB_GEN_LARGE_BUDGET_MS)
        );
        // Native generation is unaffected: a flight preload never changes the other cases.
        assert_eq!(gen_budget(web_budget(), false, false, FRAME), web_budget());
        // A base already below it (a test's) is never grown.
        assert_eq!(gen_budget(ms(0.5), false, true, FRAME), ms(0.5));
    }
}
