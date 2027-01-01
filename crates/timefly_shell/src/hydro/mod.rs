//! The continental water pass in the shell (rivers and lakes design §4.1, Task 4): Task 3's
//! [`HydroPrep`](timefly_core::hydrology::HydroPrep) run once per era and kept in a
//! [`HydroCache`] of [`CACHE_ERAS`] eras.
//!
//! - **Prefetch.** On the globe, once the snapshot nearest [`GlobeTime`] has not changed for
//!   [`HYDRO_SETTLE_S`] on the [`LoadClock`], the plugin asks for its pass
//!   ([`HydroPurpose::Prefetch`]), unless it is cached, running or suppressed after a failure. A slider drag through
//!   many eras therefore runs one pass, for the era it settles on.
//! - **Region jobs** reaching their tiles stage wait for their era's pass ([`HydroGate`]): an
//!   absent era is asked for once ([`HydroPurpose::Region`]); a failed one generates with
//!   `hydro: None`; a wait longer than [`HYDRO_WAIT_MAX_S`] gives up the same way,
//!   so a dive or a hop's hold never waits on the pass past M3's bounds.
//! - **Recovery.** A transient load failure can retry after 2 and 8 running seconds while the
//!   era is in demand. A settled globe, a new region job, or a region already showing that
//!   era can request recovery. In normal flight a shown region that missed its pass regenerates
//!   around the fly once the pass is ready.
//! - **One pass at a time** ([`admit`]): a region request replaces a prefetch (or a region pass
//!   for another era); a prefetch replaces only a prefetch. A replaced native task is cancelled
//!   (it stops within one sample block or one step) and the next pass's run waits until it has
//!   stopped ([`job::HydroTasks`]), so two passes never run at once.
//! - **The run.** Native: an [`AsyncComputeTaskPool`](bevy::tasks::AsyncComputeTaskPool) task
//!   that samples the lattice in parallel blocks, then steps the pass. Web: time-boxed slices of
//!   [`WEB_HYDRO_BUDGET_MS`] per frame, or
//!   [`WEB_GEN_LARGE_BUDGET_MS`](crate::region::WEB_GEN_LARGE_BUDGET_MS) while
//!   [`LargeGenBudget`](crate::region::LargeGenBudget) says no region is on screen
//!   ([`job::HydroRun`]).
//! - **Shipped passes** ([`shipped`]): the site carries every stop's pass worked out ahead
//!   ([`timefly_worldgen::ready`]). A web run opens its era's file; it works the pass out only
//!   where there is none, or while a region waits and the file is still on its way.
//! - **Climate** ([`climate`]): the Beyer et al. 2020 grids up to 120 ka, the zonal rule beyond;
//!   a missing manifest means zonal for every age. A failed grid affects passes using that file.
//!
//! Each pass sends [`HydroPassFinished`] (and logs `continental pass done` at `info`) or
//! [`HydroPassFailed`], and warns once for each lake level table entry it could not place.

pub mod climate;
mod events;
pub mod job;
#[cfg(target_arch = "wasm32")]
mod saved;
mod shipped;

use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::hydrology::params::{HYDRO_CACHE_ERAS, HYDRO_CACHE_ERAS_WEB, HYDRO_SETTLE_S};
use timefly_core::hydrology::{EraHydrology, LatticeSizes};

use crate::asset_retry::{AssetRetry, FailurePolicy};
use crate::clock::LoadClock;
use crate::data::GlobeData;
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::grid_load::classify_grid_load_error;
use crate::region::{ActiveRegion, LOAD_TIMEOUT_S, RegionState, RegionSystems};
use crate::time::{GlobeTime, nearest_stop};
use climate::{ClimateGridCache, ClimateIndex, ClimateManifest, ClimateManifestLoader};

/// The web's slice budget per frame for the continental pass on the globe. While
/// [`LargeGenBudget`](crate::region::LargeGenBudget) is true (an opaque cloud, no region on
/// screen) the pass takes [`WEB_GEN_LARGE_BUDGET_MS`](crate::region::WEB_GEN_LARGE_BUDGET_MS)
/// instead.
pub const WEB_HYDRO_BUDGET_MS: f64 = 6.0;
/// The longest a region job waits for its era's pass, on the [`LoadClock`] *(call: the region
/// job's own load timeout)*. Past it the region generates without the era's hydrology and a
/// `warn`, leaving M3's hold bound (`HOLD_MAX_S`, twice this) the time to generate.
pub const HYDRO_WAIT_MAX_S: f64 = LOAD_TIMEOUT_S;

/// Who asked for an era's pass.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HydroPurpose {
    /// The globe time settled on the era ([`HYDRO_SETTLE_S`]).
    Prefetch,
    /// A region job waits for it.
    Region,
}

/// Request: run the continental pass for `age` (a standard snapshot). Applied by [`admit`].
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct HydroRequested {
    pub age: YearsBp,
    pub purpose: HydroPurpose,
}

/// Domain event: an era's pass is done and in the [`HydroCache`]. `wall_ms` runs from the
/// request to the result (the frame and climate loads included); `cpu_ms` is the pass's own
/// compute (natively the task's time, its parallel sampling counted once; on the web the sum of
/// its slices); `slices` is 1 for a native task; `nodes` is the lattice's size.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct HydroPassFinished {
    pub age: YearsBp,
    pub wall_ms: u32,
    pub cpu_ms: u32,
    pub slices: u32,
    pub nodes: u32,
    pub river_nodes: u32,
    pub lakes: u32,
    /// The pass used the baked Beyer rainfall grids.
    pub beyer_rainfall: bool,
    /// `"native"` or `"web"`.
    pub platform: &'static str,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum HydroFailure {
    #[error("{0}")]
    Frame(#[from] crate::region::frames::FrameLoadError),
    #[error("the globe data is gone")]
    GlobeUnavailable,
    #[error("{0}")]
    Pass(#[from] job::PassError),
}

impl HydroFailure {
    /// Stable diagnostic kind and whether another load can reasonably succeed.
    fn classification(&self) -> FailurePolicy {
        use crate::region::frames::FrameLoadError;
        match self {
            Self::Frame(FrameLoadError::TimedOut { .. }) => {
                FailurePolicy::new("frame_timeout", true)
            }
            Self::Frame(FrameLoadError::Vanished { .. }) => {
                FailurePolicy::new("frame_vanished", true)
            }
            Self::Frame(FrameLoadError::Asset { source, .. }) => classify_grid_load_error(source),
            Self::GlobeUnavailable => FailurePolicy::new("globe_unavailable", true),
            Self::Pass(job::PassError::MissingFrame(_)) => {
                FailurePolicy::new("missing_frame", false)
            }
            Self::Pass(job::PassError::Field(_)) => FailurePolicy::new("invalid_field", false),
            Self::Pass(job::PassError::Cancelled { .. }) => FailurePolicy::new("cancelled", false),
        }
    }
}

/// Domain event: an era's pass failed (a frame that will not load, an invalid field). Logged
/// at `warn`; regions of the era generate without its hydrology.
#[derive(Message, Clone, Debug)]
pub struct HydroPassFailed {
    pub age: YearsBp,
    pub reason: HydroFailure,
    /// Earliest retry on the load clock, if this failure has retries left.
    pub retry_at_s: Option<f64>,
}

pub use events::{ClimateFallback, HydroPassMetrics, HydroPassNotice};

/// Continental pass settings (default on, at the plan's lattice sizes). Disabled, no pass runs
/// and a region never waits: it generates with `hydro: None`. Tests lower the sizes.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct HydroSettings {
    pub enabled: bool,
    pub sizes: LatticeSizes,
    /// Whether a run opens the pass shipped for its stop ([`timefly_worldgen::ready`]): on the
    /// web, whose site carries them.
    pub shipped: bool,
}

impl Default for HydroSettings {
    fn default() -> Self {
        HydroSettings {
            enabled: true,
            sizes: LatticeSizes::default(),
            shipped: cfg!(target_arch = "wasm32"),
        }
    }
}

/// An era's pass, as the cache knows it.
#[derive(Clone, Debug, PartialEq)]
pub enum HydroStatus {
    Ready(Arc<EraHydrology>),
    /// The pass in flight is this era's.
    Running,
    /// The most recent pass failed and has no result available.
    Failed,
    Absent,
}

/// The pass in flight.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RunningPass {
    pub age: YearsBp,
    pub purpose: HydroPurpose,
}

/// Inputs an era's pass did without because they were unavailable when it ran (it used the
/// globe frames or zonal rainfall instead). A fallback must not outlive its cause: once any of
/// them loads, the next entry into the era gets a pass on it, as a fresh session's would
/// ([`HydroCache::drop_recovered`]). While a region of the era is shown, its neighbours keep the
/// pass it was generated from, so a hop shows no river seam.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MissingInputs {
    /// The terrain overview, for a pass whose source reads present-day terrain.
    pub(crate) overview: bool,
    /// The climate manifest.
    pub(crate) climate_manifest: bool,
    /// The era's climate grids that failed, by asset path.
    pub(crate) climate_grids: Vec<String>,
}

impl MissingInputs {
    /// Whether the pass did without anything.
    pub(crate) fn any(&self) -> bool {
        self.overview || self.climate_manifest || !self.climate_grids.is_empty()
    }

    /// Whether an input the pass did without has loaded since: the overview is in, the manifest
    /// is in and gives the era climate grids (`climate_bracket`), or every grid that failed is
    /// held now. A pass that runs again on what is available records what is still missing, so
    /// recovery never loops.
    pub(crate) fn recovered(
        &self,
        overview: bool,
        climate_bracket: bool,
        grid_held: impl Fn(&str) -> bool,
    ) -> bool {
        (self.overview && overview)
            || (self.climate_manifest && climate_bracket)
            || (!self.climate_grids.is_empty() && self.climate_grids.iter().all(|p| grid_held(p)))
    }
}

#[derive(Debug)]
struct CachedEra {
    key: u64,
    hydrology: Arc<EraHydrology>,
    last_used: u64,
    missing: MissingInputs,
    /// The pass's own inputs, for the globe's paint ([`HydroCache::with_inputs`]).
    inputs: Option<Arc<job::HydroInputs>>,
    /// An input it did without has loaded, but a region of its era was shown: kept for that
    /// region's neighbours, dropped for any other job ([`HydroCache::drop_stale`]) and once the
    /// era is no longer shown.
    stale: bool,
}

/// What [`HydroCache::drop_recovered`] did with a recovered pass.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Recovery {
    /// Dropped: the era's next region gets a pass on the recovered input.
    Dropped,
    /// Kept for the shown region's neighbours, marked stale.
    KeptForShown,
}

/// Failed eras remembered (so a failure is not retried every frame); the oldest is forgotten.
const FAILED_ERAS: usize = 8;

#[derive(Debug)]
struct FailedEra {
    key: u64,
    /// The session's one retry policy ([`AssetRetry`]), per era.
    retry: AssetRetry,
}

/// The eras [`HydroCache`] keeps: [`HYDRO_CACHE_ERAS`] natively, [`HYDRO_CACHE_ERAS_WEB`] on the
/// web.
pub const CACHE_ERAS: usize = if cfg!(target_arch = "wasm32") {
    HYDRO_CACHE_ERAS_WEB
} else {
    HYDRO_CACHE_ERAS
};

/// Finished passes, least recently used first out, at most [`CACHE_ERAS`] eras keyed by
/// `age.0.to_bits()`; plus the pass in flight and the eras whose pass failed.
#[derive(Resource, Default, Debug)]
pub struct HydroCache {
    eras: Vec<CachedEra>,
    clock: u64,
    running: Option<RunningPass>,
    failed: Vec<FailedEra>,
}

fn key(age: YearsBp) -> u64 {
    age.0.to_bits()
}

impl HydroCache {
    /// The era's status, without marking it used.
    pub fn status(&self, age: YearsBp) -> HydroStatus {
        let k = key(age);
        if let Some(e) = self.eras.iter().find(|e| e.key == k) {
            HydroStatus::Ready(e.hydrology.clone())
        } else if self.running.is_some_and(|r| key(r.age) == k) {
            HydroStatus::Running
        } else if self.failed.iter().any(|f| f.key == k) {
            HydroStatus::Failed
        } else {
            HydroStatus::Absent
        }
    }

    /// The era's result with the inputs its pass ran on, where it kept them (a pass this
    /// session ran), without marking it used.
    pub fn with_inputs(&self, age: YearsBp) -> Option<(Arc<EraHydrology>, Arc<job::HydroInputs>)> {
        let e = self.eras.iter().find(|e| e.key == key(age))?;
        Some((e.hydrology.clone(), e.inputs.clone()?))
    }

    /// The era's result, marked as just used.
    pub fn get(&mut self, age: YearsBp) -> Option<Arc<EraHydrology>> {
        self.touch(age).map(|e| e.hydrology.clone())
    }

    fn touch(&mut self, age: YearsBp) -> Option<&CachedEra> {
        let era = self.eras.iter_mut().find(|e| e.key == key(age))?;
        self.clock += 1;
        era.last_used = self.clock;
        Some(era)
    }

    fn for_region(&mut self, age: YearsBp, wait: &mut HydroWait) -> Option<Arc<EraHydrology>> {
        let era = self.touch(age)?;
        wait.missing = era.missing.clone();
        Some(era.hydrology.clone())
    }

    /// Adds an era's result (keyed by its age), then evicts the least recently used eras down
    /// to [`CACHE_ERAS`].
    pub fn insert(&mut self, hydrology: Arc<EraHydrology>) {
        self.insert_missing(hydrology, MissingInputs::default());
    }

    /// [`Self::insert`] for a pass that did without `missing`.
    pub(crate) fn insert_missing(&mut self, hydrology: Arc<EraHydrology>, missing: MissingInputs) {
        self.insert_with_inputs(hydrology, missing, None);
    }

    /// [`Self::insert_missing`], keeping the pass's own `inputs` with it.
    pub(crate) fn insert_with_inputs(
        &mut self,
        hydrology: Arc<EraHydrology>,
        missing: MissingInputs,
        inputs: Option<Arc<job::HydroInputs>>,
    ) {
        self.clock += 1;
        let k = key(hydrology.age);
        self.eras.retain(|e| e.key != k);
        self.failed.retain(|f| f.key != k);
        self.eras.push(CachedEra {
            key: k,
            hydrology,
            last_used: self.clock,
            missing,
            inputs,
            stale: false,
        });
        while self.eras.len() > CACHE_ERAS {
            let oldest = (0..self.eras.len())
                .min_by_key(|&i| self.eras[i].last_used)
                .expect("not empty");
            self.eras.remove(oldest);
        }
    }

    /// Cached eras.
    pub fn len(&self) -> usize {
        self.eras.len()
    }

    pub fn is_empty(&self) -> bool {
        self.eras.is_empty()
    }

    /// The pass in flight.
    pub fn running(&self) -> Option<RunningPass> {
        self.running
    }

    /// Drops the eras whose pass did without an input that `recovered` says has loaded since,
    /// and returns what it did with each: the next request for a dropped era runs its pass
    /// again. The pass of the `shown` region's era is kept for its neighbours instead, marked
    /// stale, and dropped on a later call once that era is no longer shown.
    pub(crate) fn drop_recovered(
        &mut self,
        shown: Option<YearsBp>,
        recovered: impl Fn(YearsBp, &MissingInputs) -> bool,
    ) -> Vec<(YearsBp, Recovery)> {
        let shown = shown.map(key);
        let mut done = Vec::new();
        self.eras.retain_mut(|e| {
            let age = e.hydrology.age;
            if !e.stale && !(e.missing.any() && recovered(age, &e.missing)) {
                return true;
            }
            if Some(e.key) == shown {
                if !e.stale {
                    e.stale = true;
                    done.push((age, Recovery::KeptForShown));
                }
                return true;
            }
            done.push((age, Recovery::Dropped));
            false
        });
        done
    }

    /// Drops the era's pass if it is stale ([`Self::drop_recovered`]), for a job that is not
    /// the shown region's neighbour; returns whether it did.
    pub(crate) fn drop_stale(&mut self, age: YearsBp) -> bool {
        let k = key(age);
        let before = self.eras.len();
        self.eras.retain(|e| !(e.key == k && e.stale));
        self.eras.len() != before
    }

    fn mark_failed(&mut self, age: YearsBp, reason: &HydroFailure, now_s: f64) -> Option<f64> {
        let key = key(age);
        let mut retry = self
            .failed
            .iter()
            .position(|f| f.key == key)
            .map_or_else(AssetRetry::default, |i| self.failed.remove(i).retry);
        retry.record(reason.classification().retryable, now_s);
        let retry_at_s = retry.retry_at_s;
        self.failed.push(FailedEra { key, retry });
        if self.failed.len() > FAILED_ERAS {
            self.failed.remove(0);
        }
        retry_at_s
    }

    fn retry_due(&self, age: YearsBp, now_s: f64) -> bool {
        self.failed
            .iter()
            .find(|f| f.key == key(age))
            .is_some_and(|f| f.retry.due(now_s))
    }

    /// A consumer may request an eligible retry through the usual admission path.
    fn request_status(&self, age: YearsBp, now_s: f64) -> HydroStatus {
        match self.status(age) {
            HydroStatus::Failed if self.retry_due(age, now_s) => HydroStatus::Absent,
            status => status,
        }
    }
}

/// What a [`HydroRequested`] does to the pass in flight.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Admit {
    /// Start the requested era's pass, replacing any in flight.
    Start,
    /// The pass in flight is the requested era's: a region now waits for it.
    Upgrade,
    Ignore,
}

/// The one-pass-at-a-time rule. A request for an era that is cached or failed (`settled`), or
/// already running, starts nothing. A region request replaces any other pass; a prefetch
/// replaces only a prefetch (the slider settled elsewhere), never a region's pass.
pub fn admit(running: Option<RunningPass>, settled: bool, request: &HydroRequested) -> Admit {
    use HydroPurpose::{Prefetch, Region};
    if settled {
        return Admit::Ignore;
    }
    match running {
        None => Admit::Start,
        Some(r) if key(r.age) == key(request.age) => match (r.purpose, request.purpose) {
            (Prefetch, Region) => Admit::Upgrade,
            _ => Admit::Ignore,
        },
        Some(_) if request.purpose == Region => Admit::Start,
        Some(r) if r.purpose == Prefetch => Admit::Start,
        Some(_) => Admit::Ignore,
    }
}

/// A region job's wait for its era's pass ([`HydroGate::wait`]).
#[derive(Debug, Default)]
pub struct HydroWait {
    pub(crate) fallback: timefly_flow::Fallback,
    pub(crate) missing: MissingInputs,
    /// When the wait began (wall clock, and [`LoadClock`] seconds for its bound).
    since: Option<(Instant, f64)>,
    /// The era's pass is asked for and has not been seen gone again.
    requested: bool,
    /// The era's pass was seen in flight.
    running: bool,
    waited: Duration,
    waited_s: f64,
}

impl HydroWait {
    /// Whether the job is waiting now.
    pub fn waiting(&self) -> bool {
        self.since.is_some()
    }

    /// How long the finished wait took (wall clock; zero when the era was ready at once).
    pub fn waited(&self) -> Duration {
        self.waited
    }

    /// How long the finished wait took on the [`LoadClock`] (the clock the hop's hold counts).
    pub fn waited_s(&self) -> f64 {
        self.waited_s
    }

    fn finish(
        &mut self,
        hydro: Option<Arc<EraHydrology>>,
        now_s: f64,
    ) -> Option<Arc<EraHydrology>> {
        if let Some((since, since_s)) = self.since.take() {
            self.waited = since.elapsed();
            self.waited_s = now_s - since_s;
        }
        hydro
    }
}

/// What a region job needs to wait for its era's pass. Works without the [`HydroPlugin`]: then
/// a region never waits.
#[derive(SystemParam)]
pub struct HydroGate<'w> {
    settings: Option<Res<'w, HydroSettings>>,
    cache: Option<ResMut<'w, HydroCache>>,
    requests: Option<ResMut<'w, Messages<HydroRequested>>>,
    notices: Option<ResMut<'w, Messages<HydroPassNotice>>>,
}

impl HydroGate<'_> {
    /// `Some(hydro)` once the job may generate: the era's result, or `None` when the pass is
    /// disabled, failed, or took longer than [`HYDRO_WAIT_MAX_S`] (`now_s` on the
    /// [`LoadClock`]). `None` while it waits; an absent era, or one only a prefetch is running, is
    /// asked for once, and again if its pass was dropped before the job read it. A pass kept stale
    /// for the shown region's neighbours is theirs (`shown_neighbour`): any other job drops it
    /// and waits for the pass to run again.
    pub fn wait(
        &mut self,
        age: YearsBp,
        wait: &mut HydroWait,
        now_s: f64,
        shown_neighbour: bool,
    ) -> Option<Option<Arc<EraHydrology>>> {
        let enabled = self.settings.as_ref().is_some_and(|s| s.enabled);
        let Some(cache) = self.cache.as_mut().filter(|_| enabled) else {
            return Some(wait.finish(None, now_s));
        };
        if !shown_neighbour
            && cache.drop_stale(age)
            && let Some(notices) = self.notices.as_mut()
        {
            notices.write(HydroPassNotice::StaleDroppedForRegion { age });
        }
        match cache.request_status(age, now_s) {
            HydroStatus::Ready(_) => {
                let hydro = cache.for_region(age, wait);
                Some(wait.finish(hydro, now_s))
            }
            HydroStatus::Failed => {
                wait.fallback = timefly_flow::Fallback::PassFailed;
                Some(wait.finish(None, now_s))
            }
            status => {
                let (_, since_s) = *wait.since.get_or_insert((Instant::now(), now_s));
                if status == HydroStatus::Running {
                    wait.running = true;
                } else if wait.running && cache.running().is_none() {
                    // It finished and was dropped before this job read it (an input it did
                    // without had loaded: `drop_passes_with_recovered_inputs`): ask again,
                    // unless another era's pass took its place.
                    (wait.running, wait.requested) = (false, false);
                }
                // An absent era is asked for; so is one a prefetch is running, which makes the
                // pass the region's, safe from the next prefetch ([`Admit::Upgrade`]).
                let ours = cache
                    .running()
                    .is_some_and(|r| r.purpose == HydroPurpose::Region);
                if (status == HydroStatus::Absent || !ours)
                    && !wait.requested
                    && let Some(requests) = self.requests.as_mut()
                {
                    requests.write(HydroRequested {
                        age,
                        purpose: HydroPurpose::Region,
                    });
                    wait.requested = true;
                }
                if now_s - since_s >= HYDRO_WAIT_MAX_S {
                    wait.fallback = timefly_flow::Fallback::Deadline;
                    if let Some(notices) = self.notices.as_mut() {
                        notices.write(HydroPassNotice::WaitDeadline {
                            age,
                            wait_s: HYDRO_WAIT_MAX_S,
                        });
                    }
                    return Some(wait.finish(None, now_s));
                }
                None
            }
        }
    }
}

/// Drops a cached pass that did without an input that has loaded since ([`MissingInputs`]), so
/// the next region of its era gets a pass on it; while a region of the era is shown, keeps it
/// for that region's neighbours ([`HydroCache::drop_recovered`]). Runs before the region jobs
/// read the cache; the region whose own load brought a climate grid back may already hold the
/// old pass.
fn drop_passes_with_recovered_inputs(
    mut cache: ResMut<HydroCache>,
    active: Option<Res<ActiveRegion>>,
    tiles: Option<Res<crate::region::tiles::TileCache>>,
    climate: Res<ClimateIndex>,
    grids: Res<ClimateGridCache>,
    mut notices: MessageWriter<HydroPassNotice>,
) {
    let overview = tiles.is_some_and(|t| t.overview().is_some());
    let shown = active.map(|a| a.grid.spec.snapshot);
    let done = cache.drop_recovered(shown, |age, missing| {
        let bracket = climate.manifest().is_some_and(|m| m.bracket(age).is_some());
        missing.recovered(overview, bracket, |path| grids.holds(path))
    });
    for (age, recovery) in done {
        match recovery {
            Recovery::Dropped => {
                notices.write(HydroPassNotice::RecoveredDropped { age });
            }
            Recovery::KeptForShown => {
                notices.write(HydroPassNotice::RecoveredKeptForShown { age });
            }
        }
    }
}

/// The snapshot the globe time stood on and since when ([`LoadClock`] seconds).
#[derive(Resource, Default)]
struct Settle(Option<(YearsBp, f64)>);

/// Prefetches the settled globe era or retries a failed pass for the active region.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn prefetch_settled_era(
    time: Option<Res<GlobeTime>>,
    state: Option<Res<State<RegionState>>>,
    region: Option<Res<ActiveRegion>>,
    globe: Option<Res<GlobeData>>,
    settings: Res<HydroSettings>,
    cache: Res<HydroCache>,
    clock: Res<LoadClock>,
    mut settle: ResMut<Settle>,
    mut requests: MessageWriter<HydroRequested>,
) {
    if globe.is_none() || !settings.enabled {
        return;
    }
    let now_s = clock.elapsed_s;
    let settled = time.and_then(|time| {
        let snapshot = nearest_stop(time.years());
        let since_s = match settle.0 {
            Some((s, since_s)) if s == snapshot => since_s,
            _ => {
                settle.0 = Some((snapshot, now_s));
                now_s
            }
        };
        (now_s - since_s >= HYDRO_SETTLE_S).then_some(snapshot)
    });
    let age = match state.as_deref().map(State::get) {
        Some(RegionState::Globe) | None => settled,
        Some(RegionState::InRegion) => region
            .map(|region| region.grid.spec.snapshot)
            .filter(|age| cache.retry_due(*age, now_s)),
        _ => None,
    };
    let Some(age) = age else { return };
    let busy = cache
        .running()
        .is_some_and(|r| r.purpose == HydroPurpose::Region);
    if !busy && cache.request_status(age, now_s) == HydroStatus::Absent {
        requests.write(HydroRequested {
            age,
            purpose: HydroPurpose::Prefetch,
        });
    }
}

/// The continental pass's systems: after the region job's, so a region's request starts its
/// pass in the same frame.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HydroSystems;

/// Runs the continental pass per era. Add it after `RegionPlugin`, whose tile index, frame cache
/// and grid loader it shares.
pub struct HydroPlugin;

impl Plugin for HydroPlugin {
    #[tracing::instrument(name = "HydroPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_asset::<ClimateManifest>()
            .init_asset_loader::<ClimateManifestLoader>()
            .init_asset::<shipped::ShippedPass>()
            .init_asset_loader::<shipped::ShippedPassLoader>()
            .init_resource::<shipped::ShippedFile>()
            .init_resource::<HydroSettings>()
            .init_resource::<HydroCache>()
            .init_resource::<ClimateIndex>()
            .init_resource::<ClimateGridCache>()
            .add_systems(Last, climate::release_abandoned_grids)
            .init_resource::<Settle>()
            .init_resource::<job::HydroTasks>()
            .add_domain_event::<HydroRequested>()
            .add_domain_event::<HydroPassFinished>()
            .add_structured_domain_event(HydroPassFailed::log)
            .add_structured_domain_event(HydroPassMetrics::log)
            .add_structured_domain_event(HydroPassNotice::log)
            .add_structured_domain_event(ClimateFallback::log)
            .configure_sets(Update, HydroSystems.after(RegionSystems))
            .add_systems(
                Update,
                drop_passes_with_recovered_inputs.before(RegionSystems),
            )
            .add_systems(
                Update,
                (
                    climate::poll_climate_manifest,
                    prefetch_settled_era,
                    job::start_hydro_requests,
                    shipped::fetch_shipped,
                    job::poll_replaced,
                    job::advance_hydro_job,
                    job::open_late_file,
                    job::poll_hydro_run,
                )
                    .chain()
                    .in_set(HydroSystems)
                    // The pass reads the world's tables.
                    .run_if(timefly_core::packed::all_in),
            );
        crate::clock::add_load_clock(app);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;
    use timefly_core::geo::RenderDir;
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{CubeLattice, HydroPrep, NodeSample, NodeSource};

    use super::*;

    struct Plain;

    impl NodeSource for Plain {
        fn node(&self, dir: RenderDir) -> NodeSample {
            NodeSample {
                elevation_m: (500.0 * dir.0.x) as f32,
                ice: 0.0,
            }
        }

        fn data_lakes(&self) -> bool {
            false
        }
    }

    pub(crate) fn era(years: f64) -> Arc<EraHydrology> {
        let table = climate::climate_table();
        let zonal = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        let mut prep = HydroPrep::new(CubeLattice { n: 4 }, YearsBp(years));
        while !prep.step(&Plain, &zonal, &table, u32::MAX) {}
        Arc::new(prep.finish())
    }

    #[test]
    fn transient_failures_have_a_per_era_retry_limit_and_success_clears_it() {
        let mut cache = HydroCache::default();
        let age = YearsBp(0.0);
        let timeout = crate::region::frames::FrameLoadError::TimedOut {
            frame: 0,
            path: "frame".into(),
        }
        .into();
        for (failed, due) in [(3.0, 5.0), (10.0, 18.0)] {
            assert_eq!(cache.mark_failed(age, &timeout, failed), Some(due));
            assert_eq!(cache.request_status(age, due - 0.01), HydroStatus::Failed);
            assert_eq!(cache.request_status(age, due), HydroStatus::Absent);
        }
        assert_eq!(cache.mark_failed(age, &timeout, 20.0), None);
        assert_eq!(cache.request_status(age, 10_000.0), HydroStatus::Failed);
        cache.insert(era(age.0));
        assert!(cache.failed.is_empty());
    }

    /// A pass is dropped only once something it did without has loaded, and a pass that did
    /// without nothing is never dropped (so recovery never loops).
    #[test]
    fn only_a_recovered_input_drops_a_pass() {
        let grids = |paths: &[&str]| MissingInputs {
            climate_grids: paths.iter().map(|p| p.to_string()).collect(),
            ..default()
        };
        let none = |_: &str| false;
        let held = |held: &'static [&'static str]| move |p: &str| held.contains(&p);
        let overview = MissingInputs {
            overview: true,
            ..default()
        };
        assert!(overview.recovered(true, false, none));
        assert!(!overview.recovered(false, true, held(&["a"])));
        let manifest = MissingInputs {
            climate_manifest: true,
            ..default()
        };
        assert!(manifest.recovered(false, true, none));
        assert!(
            !manifest.recovered(true, false, none),
            "a manifest without the era's grids"
        );
        let two = grids(&["a", "b"]);
        assert!(!two.recovered(true, true, held(&["a"])), "one of two grids");
        assert!(two.recovered(false, false, held(&["a", "b"])));
        assert!(!MissingInputs::default().any());

        let mut cache = HydroCache::default();
        let (kept, dropped) = (YearsBp(0.0), YearsBp(21.0e3));
        cache.insert(era(kept.0));
        cache.insert_missing(era(dropped.0), grids(&["a"]));
        assert_eq!(
            cache.drop_recovered(None, |_, _| true),
            [(dropped, Recovery::Dropped)]
        );
        assert_eq!(cache.status(dropped), HydroStatus::Absent);
        assert!(matches!(cache.status(kept), HydroStatus::Ready(_)));
    }

    /// A recovered pass of the shown region's era stays for its neighbours (a hop shows no
    /// river seam); any other job drops it, and so does the first call once the era is no
    /// longer shown (the review of #36).
    #[test]
    fn a_recovered_pass_of_the_shown_era_waits_for_the_next_entry() {
        let missing = || MissingInputs {
            climate_grids: vec!["a".into()],
            ..default()
        };
        let (shown, other) = (YearsBp(21.0e3), YearsBp(26.0e3));
        let mut cache = HydroCache::default();
        cache.insert_missing(era(shown.0), missing());
        cache.insert_missing(era(other.0), missing());
        let mut wait = HydroWait::default();
        assert!(cache.for_region(shown, &mut wait).is_some());
        assert_eq!(wait.missing, missing());
        assert_eq!(
            cache.drop_recovered(Some(shown), |_, _| true),
            [(shown, Recovery::KeptForShown), (other, Recovery::Dropped)]
        );
        assert!(matches!(cache.status(shown), HydroStatus::Ready(_)));
        assert_eq!(cache.status(other), HydroStatus::Absent);
        // Reported once; still kept while shown.
        assert_eq!(cache.drop_recovered(Some(shown), |_, _| true), []);
        assert!(matches!(cache.status(shown), HydroStatus::Ready(_)));
        // Not stale passes are not dropped by a job.
        cache.insert_missing(era(other.0), missing());
        assert!(!cache.drop_stale(other));
        // The era no longer shown: dropped, even with nothing newly recovered.
        assert_eq!(
            cache.drop_recovered(None, |_, _| false),
            [(shown, Recovery::Dropped)]
        );
        // A job that is not the shown region's neighbour drops a stale pass.
        cache.insert_missing(era(shown.0), missing());
        cache.drop_recovered(Some(shown), |_, _| true);
        assert!(cache.drop_stale(shown));
        assert_eq!(cache.status(shown), HydroStatus::Absent);
    }

    /// A region whose era's pass finishes and is dropped before it reads it asks again (its
    /// climate manifest came in while the pass ran without it), and never over another era's
    /// pass. Until 2026-12-22 it waited out its limit and appeared without rivers.
    #[test]
    fn a_region_asks_again_for_a_pass_dropped_before_it_read_it() {
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        world.insert_resource(HydroSettings {
            enabled: true,
            ..default()
        });
        world.init_resource::<HydroCache>();
        world.init_resource::<Messages<HydroRequested>>();
        let mut state: SystemState<HydroGate> = SystemState::new(&mut world);
        let mut wait = HydroWait::default();
        let age = YearsBp(21.0e3);
        let mut asks = |running: Option<YearsBp>, now_s: f64| {
            world.resource_mut::<HydroCache>().running = running.map(|age| RunningPass {
                age,
                purpose: HydroPurpose::Region,
            });
            let mut gate = state.get_mut(&mut world).expect("the gate's resources");
            assert_eq!(gate.wait(age, &mut wait, now_s, false), None);
            world
                .resource_mut::<Messages<HydroRequested>>()
                .drain()
                .count()
        };
        assert_eq!(asks(None, 0.0), 1, "an absent era is asked for");
        assert_eq!(asks(None, 0.1), 0, "once");
        assert_eq!(asks(Some(age), 0.2), 0, "its pass runs");
        assert_eq!(asks(Some(YearsBp(0.0)), 1.0), 0, "another era's took over");
        assert_eq!(asks(None, 2.0), 1, "gone: asked for again");
        assert_eq!(asks(None, 2.1), 0, "once");
    }

    /// A region waiting on a pass a prefetch started asks for it as its own, once, so the next
    /// prefetch can't take the pass's place.
    #[test]
    fn a_region_makes_a_prefetched_pass_its_own() {
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        world.insert_resource(HydroSettings {
            enabled: true,
            ..default()
        });
        world.init_resource::<HydroCache>();
        world.init_resource::<Messages<HydroRequested>>();
        let mut state: SystemState<HydroGate> = SystemState::new(&mut world);
        let mut wait = HydroWait::default();
        let age = YearsBp(21.0e3);
        let mut asks = |purpose: HydroPurpose, now_s: f64| {
            world.resource_mut::<HydroCache>().running = Some(RunningPass { age, purpose });
            let mut gate = state.get_mut(&mut world).expect("the gate's resources");
            assert_eq!(gate.wait(age, &mut wait, now_s, false), None);
            let mut requests = world.resource_mut::<Messages<HydroRequested>>();
            requests.drain().map(|r| r.purpose).collect::<Vec<_>>()
        };
        assert_eq!(asks(HydroPurpose::Prefetch, 0.0), [HydroPurpose::Region]);
        assert_eq!(asks(HydroPurpose::Prefetch, 0.1), [], "once");
        assert_eq!(asks(HydroPurpose::Region, 0.2), [], "its own by now");
    }

    #[test]
    fn retry_only_temporary_http_failures() {
        use crate::region::frames::FrameLoadError;
        use bevy::asset::{AssetLoadError, io::AssetReaderError};
        for (code, retry) in [(403, false), (408, true), (429, true), (503, true)] {
            let failure = HydroFailure::Frame(FrameLoadError::Asset {
                frame: 1,
                path: "frame".into(),
                source: Arc::new(AssetLoadError::AssetReaderError(
                    AssetReaderError::HttpError(code),
                )),
            });
            assert_eq!(
                failure.classification(),
                FailurePolicy::new("frame_http", retry)
            );
        }
    }

    #[test]
    fn the_cache_keeps_its_eras() {
        assert_eq!(CACHE_ERAS, 8);
        let mut cache = HydroCache::default();
        let (a, b, c) = (YearsBp(0.0), YearsBp(21.0e3), YearsBp(1.0e6));
        let more: Vec<YearsBp> = (0..CACHE_ERAS - 2)
            .map(|i| YearsBp(6.0e3 + i as f64 * 1.0e3))
            .collect();
        assert_eq!(cache.status(a), HydroStatus::Absent);
        cache.insert(era(a.0));
        cache.insert(era(b.0));
        for &m in &more {
            cache.insert(era(m.0));
        }
        // `a` is used again, so `b` is the least recently used.
        assert!(cache.get(a).is_some());
        cache.insert(era(c.0));
        assert_eq!(cache.len(), CACHE_ERAS);
        assert!(matches!(cache.status(a), HydroStatus::Ready(h) if h.age == a));
        assert_eq!(cache.status(b), HydroStatus::Absent);
        assert!(matches!(cache.status(c), HydroStatus::Ready(_)));
        assert!(
            more.iter()
                .all(|&m| matches!(cache.status(m), HydroStatus::Ready(_)))
        );
        // Re-inserting an era replaces it rather than holding it twice.
        cache.insert(era(c.0));
        assert_eq!(cache.len(), CACHE_ERAS);
        // Running and failed eras.
        cache.running = Some(RunningPass {
            age: b,
            purpose: HydroPurpose::Prefetch,
        });
        assert_eq!(cache.status(b), HydroStatus::Running);
        cache.running = None;
        cache.mark_failed(b, &HydroFailure::Pass(job::PassError::MissingFrame(0)), 0.0);
        assert_eq!(cache.status(b), HydroStatus::Failed);
        cache.insert(era(b.0));
        assert!(matches!(cache.status(b), HydroStatus::Ready(_)));
        assert!(cache.failed.is_empty());
    }

    fn request(age: u8, region: bool) -> HydroRequested {
        HydroRequested {
            age: YearsBp(f64::from(age) * 1000.0),
            purpose: if region {
                HydroPurpose::Region
            } else {
                HydroPurpose::Prefetch
            },
        }
    }

    /// A request, or the pass in flight finishing (and joining the settled eras).
    #[derive(Clone, Debug)]
    enum Event {
        Request(u8, bool),
        Finish,
    }

    fn event() -> impl Strategy<Value = Event> {
        prop_oneof![
            4 => (0u8..5, any::<bool>()).prop_map(|(a, r)| Event::Request(a, r)),
            1 => Just(Event::Finish),
        ]
    }

    proptest! {
        /// Review Focus 2's rules over any sequence of requests and finished passes (a slider
        /// dragged and keys mashed while regions come and go): a prefetch never touches a
        /// region's pass; a region request for an unsettled era is always the pass in flight
        /// afterwards; the newest prefetch wins over older ones; a settled era never runs.
        #[test]
        fn one_pass_runs_and_a_region_always_gets_its_era(
            events in prop::collection::vec(event(), 1..60)
        ) {
            let mut running: Option<RunningPass> = None;
            let mut settled: Vec<u64> = Vec::new();
            for e in events {
                let Event::Request(age, region) = e else {
                    if let Some(r) = running.take() {
                        settled.push(key(r.age));
                    }
                    continue;
                };
                let req = request(age, region);
                let is_settled = settled.contains(&key(req.age));
                let before = running;
                match admit(running, is_settled, &req) {
                    Admit::Start => running = Some(RunningPass { age: req.age, purpose: req.purpose }),
                    Admit::Upgrade => {
                        running.as_mut().expect("upgrades a pass in flight").purpose =
                            HydroPurpose::Region;
                    }
                    Admit::Ignore => {}
                }
                if req.purpose == HydroPurpose::Prefetch
                    && before.is_some_and(|b| b.purpose == HydroPurpose::Region)
                {
                    prop_assert_eq!(running, before, "a prefetch touched a region's pass");
                }
                if !is_settled {
                    let r = running.expect("an unsettled request leaves a pass in flight");
                    if req.purpose == HydroPurpose::Region {
                        prop_assert_eq!(r, RunningPass { age: req.age, purpose: HydroPurpose::Region });
                    } else if before.is_none_or(|b| b.purpose == HydroPurpose::Prefetch) {
                        prop_assert_eq!(key(r.age), key(req.age), "the newest prefetch wins");
                    }
                } else {
                    prop_assert_eq!(running, before, "a settled era started a pass");
                }
                if let Some(r) = running {
                    prop_assert!(!settled.contains(&key(r.age)));
                }
            }
        }
    }
}
