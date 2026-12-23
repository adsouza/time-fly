//! Land use in the shell (M5 plan, Task 8): HYDE 3.3's baked steps (`landuse/`, `timefly-bake
//! landuse`), listed by a [`LandUseManifest`] that loads once the globe data is ready, and the
//! steps a region's age reads, loaded on demand ([`LandUse::fetch`]).
//!
//! - **Where the files are:** `assets/landuse/`, committed beside the shaders. CI can't download
//!   HYDE (its host answers automated clients with a bot check), so the owner's machine bakes the
//!   steps and the small output is checked in (ruling R21).
//! - **What loads:** the one or two steps bracketing a region's age
//!   ([`LandUseSteps::needed`]); the last [`LANDUSE_CACHE_STEPS`] stay loaded. Each load is
//!   checked against the manifest's size and hash and bounded by the region loads' timeout.
//! - **Failures:** a missing or corrupt manifest leaves land use unknown for the session (every
//!   region natural), with one warning; a step that fails leaves the regions that read it natural.
//!   Temporary failures retry on a later request, as the climate grids do.
//! - **Who reads it:** the region job ([`LandUseGate`]) before generating, and the settlement
//!   tiles (their population density) through [`LandUse::steps_for`].

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use serde::Deserialize;
use timefly_core::deep_time::YearsBp;
use timefly_core::landuse::{LandUseSteps, is_landuse_grid};

use crate::asset_retry::{AssetRetry, LoadStep, load_step, retryable_manifest_error};
use crate::clock::LoadClock;
use crate::data::{GlobeData, describe_load_error};
use crate::grid_load::{GridLoad, admit};
use crate::region::RegionSystems;
use crate::region::frames::{CpuGrid, CpuGridSettings};

/// The land-use manifest, relative to the asset root.
pub const LANDUSE_MANIFEST_PATH: &str = "landuse/manifest.json";
/// The manifest version this build reads.
pub const LANDUSE_MANIFEST_VERSION: u32 = 1;
/// The grid resolution this build reads (cells per degree).
pub const LANDUSE_CELLS_PER_DEG: u32 = 4;
/// The channels this build reads, in order.
pub const LANDUSE_CHANNELS: [&str; 4] = ["density", "cropland", "grazing", "built"];
/// Steps kept loaded: a stop's two and the previous stop's two. Each is about 4 MB in memory.
pub const LANDUSE_CACHE_STEPS: usize = 4;

/// One baked step in the manifest.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LandUseFile {
    /// HYDE's label, such as `2000BC`.
    pub label: String,
    /// The game age, years before 2026 CE.
    #[serde(rename = "age_years")]
    pub age: YearsBp,
    /// The file name inside `landuse/`.
    pub file: String,
    pub sha256: String,
    pub bytes: u64,
}

impl LandUseFile {
    /// The loader settings that check the file against this entry.
    pub fn settings(&self) -> CpuGridSettings {
        CpuGridSettings {
            bytes: Some(self.bytes),
            sha256: Some(self.sha256.clone()),
        }
    }

    /// The grid's asset path.
    pub fn path(&self) -> String {
        format!("landuse/{}", self.file)
    }
}

/// The parsed `landuse/manifest.json`.
#[derive(Asset, TypePath, Clone, Debug, PartialEq)]
pub struct LandUseManifest {
    pub manifest_sha256: String,
    pub density_scale: f32,
    /// In the manifest's order (the bake writes the oldest first).
    pub steps: Vec<LandUseFile>,
}

#[derive(Deserialize)]
struct ManifestFile {
    version: u32,
    cells_per_deg: u32,
    density_scale: f32,
    channels: Vec<String>,
    steps: Vec<LandUseFile>,
}

/// Why the land-use manifest could not be used.
#[derive(Debug, thiserror::Error)]
pub enum LandUseManifestError {
    #[error("invalid land-use manifest: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("land-use manifest version {0} is not supported (expected {LANDUSE_MANIFEST_VERSION})")]
    Version(u32),
    #[error("{0} cells per degree is not supported (expected {LANDUSE_CELLS_PER_DEG})")]
    Resolution(u32),
    #[error("the channels {0:?} are not supported (expected {LANDUSE_CHANNELS:?})")]
    Channels(Vec<String>),
    #[error("the density scale must be finite and positive")]
    DensityScale,
    #[error("the land-use manifest lists no steps")]
    Empty,
    #[error("the land-use ages are not finite, nonnegative and distinct")]
    Ages,
    #[error("{0:?} is not a plain file name")]
    Filename(String),
}

#[derive(Debug, thiserror::Error)]
pub enum LandUseManifestLoadError {
    #[error("could not read: {0}")]
    Io(#[source] std::io::Error),
    #[error(transparent)]
    Invalid(#[from] LandUseManifestError),
}

impl LandUseManifest {
    /// Parses and checks a manifest: version [`LANDUSE_MANIFEST_VERSION`], the 0.25° grid and
    /// [`LANDUSE_CHANNELS`], a positive density scale, at least one step, ages finite, not
    /// negative and all different, and plain file names.
    pub fn parse(bytes: &[u8]) -> Result<LandUseManifest, LandUseManifestError> {
        let file: ManifestFile = serde_json::from_slice(bytes)?;
        if file.version != LANDUSE_MANIFEST_VERSION {
            return Err(LandUseManifestError::Version(file.version));
        }
        if file.cells_per_deg != LANDUSE_CELLS_PER_DEG {
            return Err(LandUseManifestError::Resolution(file.cells_per_deg));
        }
        if file.channels != LANDUSE_CHANNELS {
            return Err(LandUseManifestError::Channels(file.channels));
        }
        if !(file.density_scale.is_finite() && file.density_scale > 0.0) {
            return Err(LandUseManifestError::DensityScale);
        }
        if file.steps.is_empty() {
            return Err(LandUseManifestError::Empty);
        }
        let mut ages: Vec<f64> = file.steps.iter().map(|s| s.age.0).collect();
        ages.sort_by(f64::total_cmp);
        if ages.iter().any(|a| !a.is_finite() || *a < 0.0) || ages.windows(2).any(|w| w[0] == w[1])
        {
            return Err(LandUseManifestError::Ages);
        }
        if let Some(s) = file
            .steps
            .iter()
            .find(|s| s.file.is_empty() || s.file.contains(['/', '\\']) || s.file.starts_with('.'))
        {
            return Err(LandUseManifestError::Filename(s.file.clone()));
        }
        Ok(LandUseManifest {
            manifest_sha256: timefly_core::sha256::sha256_hex(bytes),
            density_scale: file.density_scale,
            steps: file.steps,
        })
    }

    /// The steps with none loaded.
    pub fn empty_steps(&self) -> LandUseSteps {
        let ages: Vec<YearsBp> = self.steps.iter().map(|s| s.age).collect();
        LandUseSteps::new(&ages, self.density_scale)
    }

    /// The step at `age`.
    pub fn file_at(&self, age: YearsBp) -> Option<&LandUseFile> {
        self.steps.iter().find(|s| s.age == age)
    }
}

#[derive(Default, TypePath)]
pub struct LandUseManifestLoader;

impl AssetLoader for LandUseManifestLoader {
    type Asset = LandUseManifest;
    type Settings = ();
    type Error = LandUseManifestLoadError;

    #[tracing::instrument(level = "debug", skip_all, fields(path = %load_context.path()), err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<LandUseManifest, LandUseManifestLoadError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(LandUseManifestLoadError::Io)?;
        Ok(LandUseManifest::parse(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        &["json"]
    }
}

#[derive(Default)]
enum ManifestState {
    #[default]
    Idle,
    Loading {
        handle: Handle<LandUseManifest>,
        started_s: f64,
    },
    Ready(Arc<LandUseManifest>),
    /// Land use is unknown until a later request can retry.
    Failed,
}

/// What [`LandUse::fetch`] finds for an age.
#[derive(Clone, Debug)]
pub enum LandUseFetch {
    /// Every step the age reads is loaded.
    Ready(LandUseSteps),
    /// The manifest or a step is still loading.
    Pending,
    /// Nothing can be known there: no manifest, a failed step, or an age older than HYDE.
    Unavailable,
}

/// The session's land use: the manifest, the steps loaded so far and the loads in flight.
#[derive(Resource, Default)]
pub struct LandUse {
    state: ManifestState,
    retry: AssetRetry,
    /// The manifest's steps; grids in place as they load.
    steps: LandUseSteps,
    /// The loaded steps' ages, most recently fetched last.
    recent: Vec<YearsBp>,
    loading: Vec<GridLoad<YearsBp>>,
    failures: HashMap<String, AssetRetry>,
}

impl LandUse {
    /// Whether the manifest is ready or land use should count as unknown: it failed, or is
    /// loading again after a failure (no job waits on a retry).
    pub fn settled(&self) -> bool {
        match self.state {
            ManifestState::Ready(_) | ManifestState::Failed => true,
            ManifestState::Idle | ManifestState::Loading { .. } => self.retry.failed_before(),
        }
    }

    /// The manifest, unless it failed.
    pub fn manifest(&self) -> Option<&Arc<LandUseManifest>> {
        match &self.state {
            ManifestState::Ready(m) => Some(m),
            _ => None,
        }
    }

    /// Land use with `steps` in place and no manifest or loads (tests).
    #[cfg(test)]
    pub(crate) fn with_steps(steps: LandUseSteps) -> LandUse {
        LandUse { steps, ..default() }
    }

    /// The steps with whatever is loaded now, for a reader that can't wait (the settlement
    /// tiles, whose region already waited for the steps its age reads).
    pub fn steps_for(&self, age: YearsBp) -> LandUseSteps {
        if self.steps.ready(age) {
            self.steps.clone()
        } else {
            LandUseSteps::default()
        }
    }

    fn failed_manifest(&mut self, why: &str, transient: bool, now_s: f64) {
        self.retry.record(transient, now_s);
        self.state = ManifestState::Failed;
        warn!(
            path = LANDUSE_MANIFEST_PATH,
            error = why,
            retry_at_s = self.retry.retry_at_s,
            "land-use data unavailable; regions stay natural"
        );
    }

    /// The steps `age` reads: loaded, loading (each load starts on the first fetch), or
    /// unavailable. A transient failure can retry after its backoff.
    pub fn fetch(
        &mut self,
        age: YearsBp,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now_s: f64,
    ) -> LandUseFetch {
        if !self.settled() {
            return LandUseFetch::Pending;
        }
        let Some(manifest) = self.manifest().cloned() else {
            return LandUseFetch::Unavailable;
        };
        let needed = self.steps.needed(age);
        self.loading.retain(|load| needed.contains(&load.key));
        if needed.is_empty() {
            return LandUseFetch::Unavailable;
        }
        // Protect both brackets before inserting either one, even if the other fails.
        self.recent.retain(|a| !needed.contains(a));
        self.recent
            .extend(needed.iter().copied().filter(|a| self.steps.loaded(*a)));
        let mut pending = false;
        for &step in &needed {
            if self.steps.loaded(step) {
                continue;
            }
            match self.poll_step(&manifest, step, server, grids, now_s) {
                StepPoll::Loaded => {
                    if let Some(old) = admit::<_, LANDUSE_CACHE_STEPS>(&mut self.recent, step) {
                        self.steps.remove(old);
                    }
                }
                StepPoll::Pending => pending = true,
                StepPoll::Failed => {
                    self.loading.clear();
                    return LandUseFetch::Unavailable;
                }
            }
        }
        if pending {
            return LandUseFetch::Pending;
        }
        LandUseFetch::Ready(self.steps.clone())
    }

    fn poll_step(
        &mut self,
        manifest: &LandUseManifest,
        age: YearsBp,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now_s: f64,
    ) -> StepPoll {
        let k = match self.loading.iter().position(|l| l.key == age) {
            Some(k) => k,
            None => {
                let Some(file) = manifest.file_at(age) else {
                    return StepPoll::Failed;
                };
                let path = file.path();
                if let Some(failure) = self.failures.get(&path)
                    && !failure.due(now_s)
                {
                    return StepPoll::Failed;
                }
                self.loading
                    .push(GridLoad::start(server, age, path, file.settings(), now_s));
                self.loading.len() - 1
            }
        };
        let problem = match self.loading[k].poll_validated(
            server,
            grids,
            now_s,
            is_landuse_grid,
            "not a four-channel u8 land-use grid",
        ) {
            Ok(None) => return StepPoll::Pending,
            Ok(Some(grid)) => {
                let load = self.loading.remove(k);
                self.failures.remove(&load.path);
                self.steps.insert(load.key, grid);
                debug!(path=%load.path,"land-use step loaded");
                return StepPoll::Loaded;
            }
            Err(e) => e,
        };
        let load = self.loading.remove(k);
        let failure = self.failures.entry(load.path.clone()).or_default();
        problem.recover(
            &load.path,
            crate::grid_load::GridFallback::Natural,
            failure,
            now_s,
        );
        StepPoll::Failed
    }
}

enum StepPoll {
    Loaded,
    Pending,
    Failed,
}

/// Starts the manifest's load once the globe data is ready and takes it in. A failure or a
/// timeout ([`crate::grid_load::LOAD_TIMEOUT_S`]) logs one warning.
pub fn poll_landuse_manifest(
    mut landuse: ResMut<LandUse>,
    server: Res<AssetServer>,
    mut manifests: ResMut<Assets<LandUseManifest>>,
    globe: Option<Res<GlobeData>>,
    clock: Res<LoadClock>,
) {
    let now_s = clock.elapsed_s;
    if matches!(landuse.state, ManifestState::Failed) && landuse.retry.due(now_s) {
        landuse.state = ManifestState::Idle;
    }
    match &landuse.state {
        ManifestState::Idle if globe.is_some() => {
            landuse.state = ManifestState::Loading {
                handle: server.load(LANDUSE_MANIFEST_PATH),
                started_s: now_s,
            };
        }
        ManifestState::Loading { handle, started_s } => {
            match load_step(&server, handle, *started_s, now_s, None) {
                LoadStep::Loaded => match manifests.remove(handle) {
                    Some(manifest) => {
                        info!(steps = manifest.steps.len(), "land-use manifest loaded");
                        landuse.steps = manifest.empty_steps();
                        landuse.recent.clear();
                        landuse.state = ManifestState::Ready(Arc::new(manifest));
                    }
                    None => {
                        landuse.failed_manifest("the manifest vanished after loading", true, now_s)
                    }
                },
                LoadStep::Failed(e) => {
                    let why = describe_load_error(LANDUSE_MANIFEST_PATH, &e);
                    landuse.failed_manifest(
                        why.trim_end(),
                        retryable_manifest_error(&e, |cause| {
                            matches!(cause, LandUseManifestLoadError::Io(_))
                        }),
                        now_s,
                    );
                }
                LoadStep::TimedOut(limit_s) => landuse.failed_manifest(
                    &format!("the load timed out after {limit_s:.0} s"),
                    true,
                    now_s,
                ),
                LoadStep::Waiting => {}
            }
        }
        _ => {}
    }
}

/// A region job's land use once settled ([`LandUseGate::region_landuse`]).
#[derive(Debug, Default)]
pub struct LandUseWait {
    settled: Option<Option<Arc<LandUseSteps>>>,
    fallback: timefly_flow::Fallback,
}

impl LandUseWait {
    pub(crate) fn source(&self, age: YearsBp) -> timefly_flow::Input<Vec<f64>> {
        match &self.settled {
            Some(Some(steps)) => {
                timefly_flow::Input::Used(steps.needed(age).into_iter().map(|a| a.0).collect())
            }
            _ => timefly_flow::Input::Fallback(self.fallback),
        }
    }
}

/// What a region job needs for its land use. Works without the [`LandUsePlugin`]: then a region
/// never waits and stays natural.
#[derive(SystemParam)]
pub struct LandUseGate<'w> {
    landuse: Option<ResMut<'w, LandUse>>,
}

impl LandUseGate<'_> {
    pub(crate) fn manifest_revision(&self) -> Option<String> {
        self.landuse
            .as_ref()?
            .manifest()
            .map(|m| m.manifest_sha256.clone())
    }
    /// `Some(steps)` once the steps the age reads are loaded, `Some(None)` where nothing can be
    /// known (no plugin, no manifest, a failed step, an age older than HYDE), `None` while
    /// loading. Once settled, the result stays in `wait`.
    pub fn region_landuse(
        &mut self,
        age: YearsBp,
        wait: &mut LandUseWait,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now_s: f64,
    ) -> Option<Option<Arc<LandUseSteps>>> {
        if let Some(settled) = &wait.settled {
            return Some(settled.clone());
        }
        let Some(landuse) = self.landuse.as_mut() else {
            wait.settled = Some(None);
            return Some(None);
        };
        let settled = match landuse.fetch(age, server, grids, now_s) {
            LandUseFetch::Ready(steps) => Some(Arc::new(steps)),
            LandUseFetch::Unavailable => {
                wait.fallback = if landuse.manifest().is_none() {
                    timefly_flow::Fallback::Manifest
                } else if landuse.steps.needed(age).is_empty() {
                    timefly_flow::Fallback::OutsideCoverage
                } else {
                    timefly_flow::Fallback::Grid
                };
                None
            }
            LandUseFetch::Pending => return None,
        };
        wait.settled = Some(settled.clone());
        Some(settled)
    }

    /// The hop's hold ran out first: the region goes natural; unclaimed loads are released after polling stops.
    pub fn give_up(&self, wait: &mut LandUseWait, why: &str) {
        warn!(reason = why, "region entered without land use");
        wait.fallback = timefly_flow::Fallback::Deadline;
        wait.settled = Some(None);
    }
}

/// A cancelled job stops polling. Drop its strong handles even if no other region follows.
fn release_abandoned_steps(mut landuse: ResMut<LandUse>) {
    if !landuse.loading.is_empty() {
        GridLoad::release_abandoned(&mut landuse.loading);
    }
}

/// Loads the land-use manifest and the steps regions read. Add it after `RegionPlugin`, whose
/// grid loader it shares.
pub struct LandUsePlugin;

impl Plugin for LandUsePlugin {
    #[tracing::instrument(name = "LandUsePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_asset::<LandUseManifest>()
            .init_asset_loader::<LandUseManifestLoader>()
            .init_resource::<LandUse>()
            .add_systems(Update, poll_landuse_manifest.before(RegionSystems))
            .add_systems(Last, release_abandoned_steps);
        crate::clock::add_load_clock(app);
    }
}

#[cfg(test)]
mod tests;
