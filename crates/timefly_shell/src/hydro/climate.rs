//! The climate the continental pass and the region biome read (rivers and lakes design §4.1,
//! "Input"; M4 design §5.6): the owner's compiled-in table ([`climate_table`]) and the baked
//! Beyer et al. 2020 grids (`data/climate/`, Task 1), listed by a [`ClimateManifest`] that loads
//! once the globe data is ready, whether or not the pass is enabled.
//!
//! Every grid load goes through the session's [`ClimateGridCache`], shared by the pass and the
//! region jobs' climate stage ([`ClimateGate`]), which reads today's grid and the era's two.
//!
//! A missing or corrupt manifest disables historical climate for the session. A grid failure
//! only affects consumers of that file. Transient failures can retry on a later request.

use crate::asset_retry::{AssetRetry, LoadStep, load_step, retryable_manifest_error};
use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use serde::Deserialize;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::Grid;
use timefly_core::hydrology::climate::{
    BIOME_ORDER, CLIMATE_GRID_COLS, CLIMATE_GRID_ROWS, Climate, ClimateTable, RegionClimate,
    climate_bracket, is_climate_grid,
};
use timefly_core::hydrology::params::CLIMATE_MAX_KA;

use crate::clock::LoadClock;
use crate::data::{GlobeData, describe_load_error};
use crate::grid_load::{GridLoad, admit};
use crate::region::frames::{CpuGrid, CpuGridSettings};

/// The climate manifest, relative to the asset root.
pub const CLIMATE_MANIFEST_PATH: &str = "data/climate/manifest.json";
/// The climate manifest version this build reads.
pub const CLIMATE_MANIFEST_VERSION: u32 = 1;
/// The owner's climate table, compiled in (Task 11's Python and `timefly_core`'s tests read the
/// same file).
pub const CLIMATE_TABLE_JSON: &str = include_str!("../../../../data/hydrology/climate_table.json");

#[derive(Deserialize)]
struct TableFile {
    pet_mm: Vec<(f32, f32)>,
    lake_evaporation_mm: Vec<(f32, f32)>,
    turc_pike_n: f32,
    tropical_turc_pike_n: Option<f32>,
    floodplain_width_channels: f32,
    ice_melt_runoff_mm: f32,
    biome_climate: std::collections::HashMap<String, (f32, f32)>,
}

#[derive(Debug, thiserror::Error)]
pub enum ClimateTableError {
    #[error("invalid climate table: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no biome_climate row for {0}")]
    MissingBiome(String),
    #[error("{0} is not an ascending breakpoint list")]
    Breakpoints(&'static str),
    #[error("floodplain_width_channels must be finite and nonnegative")]
    FloodplainWidth,
    #[error("{0} must be finite and positive")]
    Exponent(&'static str),
}

/// Parses a climate table: breakpoint lists of `[°C, mm/yr]`, the Turc-Pike exponent, the ice
/// melt runoff and `biome_climate` rows of `[precipitation mm/yr, temperature °C]` keyed by the
/// [`BIOME_ORDER`] names.
pub fn parse_climate_table(json: &str) -> Result<ClimateTable, ClimateTableError> {
    let file: TableFile = serde_json::from_str(json)?;
    let mut biome_climate = [Climate {
        precip_mm: 0.0,
        temp_c: 0.0,
    }; 12];
    for (k, biome) in BIOME_ORDER.iter().enumerate() {
        let name = format!("{biome:?}");
        let &(precip_mm, temp_c) = file
            .biome_climate
            .get(&name)
            .ok_or(ClimateTableError::MissingBiome(name))?;
        biome_climate[k] = Climate { precip_mm, temp_c };
    }
    for (key, points) in [
        ("pet_mm", &file.pet_mm),
        ("lake_evaporation_mm", &file.lake_evaporation_mm),
    ] {
        if points.is_empty() || points.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err(ClimateTableError::Breakpoints(key));
        }
    }
    if !file.floodplain_width_channels.is_finite() || file.floodplain_width_channels < 0.0 {
        return Err(ClimateTableError::FloodplainWidth);
    }
    if !(file.turc_pike_n.is_finite() && file.turc_pike_n > 0.0) {
        return Err(ClimateTableError::Exponent("turc_pike_n"));
    }
    let tropical_n = file.tropical_turc_pike_n.unwrap_or(file.turc_pike_n);
    if !(tropical_n.is_finite() && tropical_n > 0.0) {
        return Err(ClimateTableError::Exponent("tropical_turc_pike_n"));
    }
    Ok(ClimateTable {
        pet_mm: file.pet_mm,
        lake_evaporation_mm: file.lake_evaporation_mm,
        turc_pike_n: file.turc_pike_n,
        tropical_turc_pike_n: tropical_n,
        floodplain_width_channels: file.floodplain_width_channels,
        ice_melt_runoff_mm: file.ice_melt_runoff_mm,
        biome_climate,
    })
}

/// The shipped climate table. Its test guarantees it parses.
pub fn climate_table() -> ClimateTable {
    parse_climate_table(CLIMATE_TABLE_JSON).expect("the shipped climate table parses")
}

/// One baked age's grid in the manifest.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ClimateFile {
    pub age_ka: f64,
    /// The file name inside `data/climate/`.
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
}

impl ClimateFile {
    /// The loader settings that check the file against this entry.
    pub fn settings(&self) -> CpuGridSettings {
        CpuGridSettings {
            bytes: Some(self.bytes),
            sha256: Some(self.sha256.clone()),
        }
    }

    /// The grid's asset path.
    pub fn path(&self) -> String {
        format!("data/climate/{}", self.file)
    }
}

/// The parsed `data/climate/manifest.json`: the baked ages (ka, ascending) and their files.
#[derive(Asset, TypePath, Clone, Debug, PartialEq)]
pub struct ClimateManifest {
    pub manifest_sha256: String,
    pub ages_ka: Vec<f64>,
    pub files: Vec<ClimateFile>,
}

#[derive(Deserialize)]
struct ManifestFile {
    version: u32,
    grid: GridShape,
    ages_ka: Vec<f64>,
    files: Vec<ClimateFile>,
}

#[derive(Deserialize)]
struct GridShape {
    rows: u32,
    cols: u32,
}

/// Why the climate manifest could not be used.
#[derive(Debug, thiserror::Error)]
pub enum ClimateManifestError {
    #[error("invalid climate manifest: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("climate manifest version {0} is not supported (expected {CLIMATE_MANIFEST_VERSION})")]
    Version(u32),
    #[error(
        "a {0} x {1} climate grid is not supported (expected {CLIMATE_GRID_ROWS} x {CLIMATE_GRID_COLS})"
    )]
    Shape(u32, u32),
    #[error("the climate ages are not finite and ascending")]
    Ages,
    #[error("the climate files do not match the ages")]
    FileAges,
    #[error("{0:?} is not a plain file name")]
    Filename(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ClimateManifestLoadError {
    #[error("could not read: {0}")]
    Io(#[source] std::io::Error),
    #[error(transparent)]
    Invalid(#[from] ClimateManifestError),
}

impl ClimateManifest {
    /// Parses and checks a manifest: version [`CLIMATE_MANIFEST_VERSION`], the 1° grid, ages
    /// finite and strictly ascending, one plain file name per age.
    pub fn parse(bytes: &[u8]) -> Result<ClimateManifest, ClimateManifestError> {
        let file: ManifestFile = serde_json::from_slice(bytes)?;
        if file.version != CLIMATE_MANIFEST_VERSION {
            return Err(ClimateManifestError::Version(file.version));
        }
        if (file.grid.rows, file.grid.cols) != (CLIMATE_GRID_ROWS, CLIMATE_GRID_COLS) {
            return Err(ClimateManifestError::Shape(file.grid.rows, file.grid.cols));
        }
        let ascending = file.ages_ka.windows(2).all(|w| w[0] < w[1]);
        if file.ages_ka.is_empty() || !ascending || file.ages_ka.iter().any(|a| !a.is_finite()) {
            return Err(ClimateManifestError::Ages);
        }
        let matches = file.files.len() == file.ages_ka.len()
            && file
                .files
                .iter()
                .zip(&file.ages_ka)
                .all(|(f, &a)| f.age_ka == a);
        if !matches {
            return Err(ClimateManifestError::FileAges);
        }
        if let Some(f) = file
            .files
            .iter()
            .find(|f| f.file.is_empty() || f.file.contains(['/', '\\']) || f.file.starts_with('.'))
        {
            return Err(ClimateManifestError::Filename(f.file.clone()));
        }
        Ok(ClimateManifest {
            manifest_sha256: timefly_core::sha256::sha256_hex(bytes),
            ages_ka: file.ages_ka,
            files: file.files,
        })
    }

    /// The files around `age` and the older one's weight, or `None` past the baked range
    /// ([`climate_bracket`]), where the zonal rule applies.
    pub fn bracket(&self, age: YearsBp) -> Option<([&ClimateFile; 2], f64)> {
        let (younger, older, w) = climate_bracket(&self.ages_ka, age)?;
        Some(([&self.files[younger], &self.files[older]], w))
    }

    /// The present-day (0 ka) file, if the manifest holds one: past passes anchor their closed
    /// basins to today's lake map under it.
    pub fn today(&self) -> Option<&ClimateFile> {
        (self.ages_ka.first() == Some(&0.0)).then(|| &self.files[0])
    }
}

#[derive(Default, TypePath)]
pub struct ClimateManifestLoader;

impl AssetLoader for ClimateManifestLoader {
    type Asset = ClimateManifest;
    type Settings = ();
    type Error = ClimateManifestLoadError;

    #[tracing::instrument(level = "debug", skip_all, fields(path = %load_context.path()), err)]
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<ClimateManifest, ClimateManifestLoadError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(ClimateManifestLoadError::Io)?;
        Ok(ClimateManifest::parse(&bytes)?)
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
        handle: Handle<ClimateManifest>,
        started_s: f64,
    },
    Ready(Arc<ClimateManifest>),
    /// Use fallback climate until a later request can retry.
    Failed,
}

/// The session's climate data: the manifest, loaded once the globe data is ready, and whether
/// the climate has failed (then every pass uses the zonal rule).
#[derive(Resource, Default)]
pub struct ClimateIndex {
    state: ManifestState,
    retry: AssetRetry,
}

impl ClimateIndex {
    /// Whether the manifest is ready or fallback climate should be used: it failed, or is loading
    /// again after a failure (no job waits on a retry).
    pub fn settled(&self) -> bool {
        match self.state {
            ManifestState::Ready(_) | ManifestState::Failed => true,
            ManifestState::Idle | ManifestState::Loading { .. } => self.retry.failed_before(),
        }
    }

    /// The manifest, unless the climate failed.
    pub fn manifest(&self) -> Option<&Arc<ClimateManifest>> {
        match &self.state {
            ManifestState::Ready(m) => Some(m),
            _ => None,
        }
    }

    /// Mark the climate index unavailable for the session and report its first permanent failure.
    pub fn fail(
        &mut self,
        path: &str,
        why: &str,
        fallback: &mut Option<ResMut<Messages<super::ClimateFallback>>>,
    ) {
        if matches!(self.state, ManifestState::Failed) && self.retry.retry_at_s.is_none() {
            return;
        }
        self.record_failure(path, why, false, 0.0, fallback);
    }

    fn failed_load(
        &mut self,
        why: &str,
        transient: bool,
        now_s: f64,
        fallback: &mut Option<ResMut<Messages<super::ClimateFallback>>>,
    ) {
        self.record_failure(CLIMATE_MANIFEST_PATH, why, transient, now_s, fallback);
    }

    fn record_failure(
        &mut self,
        path: &str,
        why: &str,
        transient: bool,
        now_s: f64,
        fallback: &mut Option<ResMut<Messages<super::ClimateFallback>>>,
    ) {
        self.retry.record(transient, now_s);
        self.state = ManifestState::Failed;
        if let Some(fallback) = fallback.as_mut() {
            fallback.write(super::ClimateFallback::ManifestUnavailable {
                path: path.to_owned(),
                error: why.to_owned(),
                retry_at_s: self.retry.retry_at_s,
            });
        }
    }
}

/// Starts the climate manifest's load once the globe data is ready and takes it in. A failure or
/// a timeout ([`crate::grid_load::LOAD_TIMEOUT_S`]) emits a climate warning. It loads with the pass
/// disabled too: the regions' biome reads the climate (M4 Task 4).
pub(super) fn poll_climate_manifest(
    mut index: ResMut<ClimateIndex>,
    server: Res<AssetServer>,
    mut manifests: ResMut<Assets<ClimateManifest>>,
    globe: Option<Res<GlobeData>>,
    clock: Res<LoadClock>,
    mut fallback: Option<ResMut<Messages<super::ClimateFallback>>>,
) {
    let now_s = clock.elapsed_s;
    // A due retry of a temporary failure starts in the background.
    if matches!(index.state, ManifestState::Failed) && index.retry.due(now_s) {
        index.state = ManifestState::Idle;
    }
    match &index.state {
        ManifestState::Idle if globe.is_some() => {
            index.state = ManifestState::Loading {
                handle: server.load(CLIMATE_MANIFEST_PATH),
                started_s: now_s,
            };
        }
        ManifestState::Loading { handle, started_s } => {
            match load_step(&server, handle, *started_s, now_s, None) {
                LoadStep::Loaded => match manifests.remove(handle) {
                    Some(manifest) => {
                        debug!(ages = manifest.ages_ka.len(), "climate manifest loaded");
                        index.state = ManifestState::Ready(Arc::new(manifest));
                    }
                    None => index.failed_load(
                        "the manifest vanished after loading",
                        true,
                        now_s,
                        &mut fallback,
                    ),
                },
                LoadStep::Failed(e) => {
                    let why = describe_load_error(CLIMATE_MANIFEST_PATH, &e);
                    index.failed_load(
                        why.trim_end(),
                        retryable_manifest_error(&e, |cause| {
                            matches!(cause, ClimateManifestLoadError::Io(_))
                        }),
                        now_s,
                        &mut fallback,
                    );
                }
                LoadStep::TimedOut(limit_s) => index.failed_load(
                    &format!("the load timed out after {limit_s:.0} s"),
                    true,
                    now_s,
                    &mut fallback,
                ),
                LoadStep::Waiting => {}
            }
        }
        _ => {}
    }
}

/// Grids [`ClimateGridCache`] keeps loaded: an era's two baked ages and today's (M4 Task 4).
pub const CLIMATE_CACHE_GRIDS: usize = 3;

/// A climate grid as [`ClimateGridCache::fetch`] finds it.
pub(crate) enum GridFetch {
    Ready(Arc<Grid>),
    Pending,
    /// This consumer should use its fallback.
    Failed,
}

/// The session's climate grids, shared by the continental pass and the region jobs (M4 Task 4):
/// the last [`CLIMATE_CACHE_GRIDS`] loaded (least recently fetched dropped first) and the loads
/// in flight. Every climate grid load goes through it, so two jobs reading one file share its
/// load instead of taking it from each other (`take_grid` removes the asset).
#[derive(Resource, Default)]
pub struct ClimateGridCache {
    /// Most recently fetched last.
    ready: Vec<(String, Arc<Grid>)>,
    loading: Vec<GridLoad<()>>,
    // Paths come exclusively from the session’s validated climate manifest.
    failures: HashMap<String, AssetRetry>,
}

pub(super) fn release_abandoned_grids(mut cache: ResMut<ClimateGridCache>) {
    if !cache.loading.is_empty() {
        GridLoad::release_abandoned(&mut cache.loading);
    }
}

impl ClimateGridCache {
    /// The asset paths of the grids it holds.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.ready.iter().map(|(p, _)| p.as_str())
    }

    /// Whether it holds the grid at `path`.
    pub(crate) fn holds(&self, path: &str) -> bool {
        self.paths().any(|p| p == path)
    }

    /// The grid of `file`: held, or its load (started on the first fetch) finished now, still in
    /// flight, or unavailable. A later consumer can retry a transient failure after backoff.
    pub(crate) fn fetch(
        &mut self,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        file: &ClimateFile,
        now_s: f64,
    ) -> GridFetch {
        let path = file.path();
        if let Some(k) = self.ready.iter().position(|(p, _)| *p == path) {
            let entry = self.ready.remove(k);
            let grid = entry.1.clone();
            self.ready.push(entry);
            return GridFetch::Ready(grid);
        }
        let k = match self.loading.iter().position(|l| l.path == path) {
            Some(k) => k,
            None => {
                if let Some(failure) = self.failures.get(&path)
                    && !failure.due(now_s)
                {
                    return GridFetch::Failed;
                }
                self.loading
                    .push(GridLoad::start(server, (), path, file.settings(), now_s));
                self.loading.len() - 1
            }
        };
        let problem = match self.loading[k].poll_validated(
            server,
            grids,
            now_s,
            is_climate_grid,
            "not a 1-degree, two-channel climate grid",
        ) {
            Ok(None) => return GridFetch::Pending,
            Ok(Some(grid)) => {
                let load = self.loading.remove(k);
                self.failures.remove(&load.path);
                admit::<_, CLIMATE_CACHE_GRIDS>(&mut self.ready, (load.path, grid.clone()));
                return GridFetch::Ready(grid);
            }
            Err(e) => e,
        };
        let load = self.loading.remove(k);
        let failure = self.failures.entry(load.path.clone()).or_default();
        problem.recover(
            &load.path,
            crate::grid_load::GridFallback::Today,
            failure,
            now_s,
        );
        GridFetch::Failed
    }
}

/// A region job's climate grids as they arrive ([`ClimateGate::region_climate`]): today's, then
/// the era's younger and older ages, and the result once settled. Each grid is kept once
/// fetched, so the cache may drop it.
#[derive(Debug, Default)]
pub struct ClimateWait {
    bracket_years: Option<[f64; 2]>,
    fallback: timefly_flow::Fallback,
    got: [Option<Arc<Grid>>; 3],
    settled: Option<Option<RegionClimate>>,
}

impl ClimateWait {
    pub(crate) fn source(&self) -> timefly_flow::Input<[f64; 2]> {
        if let (Some(Some(_)), Some(ages)) = (&self.settled, self.bracket_years) {
            timefly_flow::Input::Used(ages)
        } else {
            timefly_flow::Input::Fallback(self.fallback)
        }
    }
}

/// What a region job needs for its climate (M4 Task 4). Works without the
/// [`HydroPlugin`](super::HydroPlugin): then a region never waits and has no climate.
#[derive(SystemParam)]
pub struct ClimateGate<'w> {
    index: Option<ResMut<'w, ClimateIndex>>,
    cache: Option<ResMut<'w, ClimateGridCache>>,
    fallback: Option<ResMut<'w, Messages<super::ClimateFallback>>>,
}

impl ClimateGate<'_> {
    pub(crate) fn manifest_revision(&self) -> Option<String> {
        self.index
            .as_ref()?
            .manifest()
            .map(|m| m.manifest_sha256.clone())
    }
    /// `Some(climate)` once the job may generate: today's grid and the era's bracket, or `None`
    /// at the present, beyond [`CLIMATE_MAX_KA`], or when a required climate input is unavailable. `None`
    /// while the manifest or a grid is loading; every load is bounded by its timeout. The job
    /// polls it from its tiles stage on (ruling R4-3), so the loads overlap the tiles and the
    /// era's pass; once settled, the result stays in `wait`.
    pub fn region_climate(
        &mut self,
        age: YearsBp,
        wait: &mut ClimateWait,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now_s: f64,
    ) -> Option<Option<RegionClimate>> {
        if let Some(settled) = &wait.settled {
            return Some(settled.clone());
        }
        let settled = self.poll(age, wait, server, grids, now_s)?;
        wait.settled = Some(settled.clone());
        Some(settled)
    }

    /// The hop exhausted its own hold budget. Other jobs can still use these loads.
    pub fn give_up(&mut self, wait: &mut ClimateWait, why: &str) {
        if let Some(fallback) = self.fallback.as_mut() {
            fallback.write(super::ClimateFallback::TodayBiomes {
                reason: why.to_owned(),
            });
        }
        wait.fallback = timefly_flow::Fallback::Deadline;
        wait.settled = Some(None);
    }

    fn poll(
        &mut self,
        age: YearsBp,
        wait: &mut ClimateWait,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now_s: f64,
    ) -> Option<Option<RegionClimate>> {
        let ka = age.0 / 1000.0;
        let (Some(index), Some(cache)) = (self.index.as_mut(), self.cache.as_mut()) else {
            return Some(None);
        };
        wait.fallback = timefly_flow::Fallback::OutsideCoverage;
        if !(ka > 0.0 && ka <= CLIMATE_MAX_KA) {
            return Some(None);
        }
        if !index.settled() {
            return None;
        }
        wait.fallback = timefly_flow::Fallback::Manifest;
        let Some(manifest) = index.manifest().cloned() else {
            return Some(None);
        };
        let Some(([younger, older], older_weight)) = manifest.bracket(age) else {
            return Some(None);
        };
        let Some(today) = manifest.files.iter().find(|f| f.age_ka == 0.0) else {
            index.fail(
                CLIMATE_MANIFEST_PATH,
                "the climate manifest has no present-day grid",
                &mut self.fallback,
            );
            return Some(None);
        };
        wait.fallback = timefly_flow::Fallback::Grid;
        wait.bracket_years = Some([younger.age_ka * 1000.0, older.age_ka * 1000.0]);
        for (slot, file) in [today, younger, older].into_iter().enumerate() {
            if wait.got[slot].is_some() {
                continue;
            }
            match cache.fetch(server, grids, file, now_s) {
                GridFetch::Ready(grid) => wait.got[slot] = Some(grid),
                GridFetch::Pending => {}
                GridFetch::Failed => return Some(None),
            }
        }
        match &wait.got {
            [Some(today), Some(young), Some(old)] => Some(Some(RegionClimate {
                today: today.clone(),
                bracket: [young.clone(), old.clone()],
                older_weight,
            })),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::biome::BiomeClass;

    #[test]
    fn a_grid_gets_two_delayed_retries_and_permanent_errors_stop_immediately() {
        let mut failure = AssetRetry::default();
        for (now, expected) in [(1.0, Some(3.0)), (4.0, Some(12.0)), (13.0, None)] {
            failure.record(true, now);
            assert_eq!(failure.retry_at_s, expected);
        }
        let mut permanent = AssetRetry::default();
        permanent.record(false, 1.0);
        assert_eq!(permanent.retry_at_s, None);
    }

    #[test]
    fn the_shipped_climate_table_parses() {
        let t = climate_table();
        assert_eq!(t.turc_pike_n, 2.0);
        assert_eq!(t.ice_melt_runoff_mm, 300.0);
        assert_eq!(t.pet_mm.len(), 6);
        assert_eq!(t.pet_mm[1], (-10.0, 120.0));
        assert_eq!(t.lake_evaporation_mm.last(), Some(&(30.0, 2200.0)));
        let c = |precip_mm, temp_c| Climate { precip_mm, temp_c };
        assert_eq!(t.biome(BiomeClass::HotDesert), c(60.0, 26.0));
        assert_eq!(t.biome(BiomeClass::Boreal), c(550.0, -2.0));
        assert_eq!(t.biome(BiomeClass::Alpine), c(900.0, -2.0));
    }

    #[test]
    fn bad_climate_tables_are_errors() {
        use ClimateTableError::*;
        assert!(matches!(parse_climate_table("{"), Err(Json(_))));
        let mut table: serde_json::Value = serde_json::from_str(CLIMATE_TABLE_JSON).unwrap();
        let invalid = |key: &str, value| {
            let mut input = table.clone();
            input[key] = value;
            parse_climate_table(&input.to_string()).unwrap_err()
        };
        for key in ["pet_mm", "lake_evaporation_mm"] {
            assert!(
                matches!(invalid(key, serde_json::json!([[0, 1], [0, 2]])), Breakpoints(k) if k == key)
            );
        }
        for key in ["turc_pike_n", "tropical_turc_pike_n"] {
            assert!(matches!(invalid(key, 0.into()), Exponent(k) if k == key));
        }
        assert!(matches!(
            invalid("floodplain_width_channels", (-1).into()),
            FloodplainWidth
        ));
        table["biome_climate"]
            .as_object_mut()
            .unwrap()
            .remove("Alpine");
        assert!(
            matches!(parse_climate_table(&table.to_string()), Err(MissingBiome(name)) if name == "Alpine")
        );
    }

    fn manifest_json(edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
        let mut v: serde_json::Value = serde_json::from_str(include_str!(
            "../../../timefly/tests/assets/data/climate/manifest.json"
        ))
        .unwrap();
        edit(&mut v);
        serde_json::to_vec(&v).unwrap()
    }

    #[test]
    fn a_hop_deadline_allows_the_next_region_to_use_climate() {
        let manifest = Arc::new(ClimateManifest::parse(&manifest_json(|_| {})).unwrap());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<CpuGrid>()
            .init_resource::<ClimateGridCache>()
            .insert_resource(ClimateIndex {
                state: ManifestState::Ready(manifest.clone()),
                retry: AssetRetry::default(),
            });
        let server = app.world().resource::<AssetServer>().clone();
        let mut grids = Assets::default();
        let world = app.world_mut();
        let mut params = bevy::ecs::system::SystemState::<ClimateGate>::new(world);
        let mut first = ClimateWait::default();
        let age = YearsBp(21_000.0);
        params
            .get_mut(world)
            .unwrap()
            .give_up(&mut first, "hop deadline");

        // The session's grid loads complete after the first hop's deadline.
        for file in &manifest.files {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../timefly/tests/assets")
                .join(file.path());
            let bytes = std::fs::read(path).unwrap();
            let grid = timefly_core::formats::read_tfgrid(&bytes).unwrap();
            world
                .resource_mut::<ClimateGridCache>()
                .ready
                .push((file.path(), Arc::new(grid)));
        }
        let mut gate = params.get_mut(world).unwrap();
        assert!(matches!(
            gate.region_climate(age, &mut first, &server, &mut grids, 1.0),
            Some(None)
        ));
        assert!(matches!(
            gate.region_climate(age, &mut ClimateWait::default(), &server, &mut grids, 1.0),
            Some(Some(_))
        ));
    }

    #[test]
    fn the_climate_manifest_parses_and_brackets_ages() {
        let m = ClimateManifest::parse(&manifest_json(|_| {})).unwrap();
        assert_eq!(m.ages_ka, [0.0, 10.0, 21.0, 26.0]);
        assert!(m.files[2].path().starts_with("data/climate/bio_21ka."));
        assert_eq!(m.files[0].settings().bytes, Some(1553));
        let ([y, o], w) = m.bracket(YearsBp(21.0e3)).unwrap();
        assert_eq!((y.age_ka, o.age_ka, w), (21.0, 21.0, 0.0));
        let ([y, o], w) = m.bracket(YearsBp(15.0e3)).unwrap();
        assert_eq!((y.age_ka, o.age_ka), (10.0, 21.0));
        assert!((w - 5.0 / 11.0).abs() < 1e-12, "{w}");
        // Past the baked range of Beyer et al. (120 ka): the zonal rule.
        assert!(m.bracket(YearsBp(1.0e6)).is_none());
    }

    #[test]
    fn bad_climate_manifests_are_errors() {
        let bad = |edit: fn(&mut serde_json::Value), says: &str| {
            let e = ClimateManifest::parse(&manifest_json(edit)).unwrap_err();
            assert!(e.to_string().contains(says), "{e}");
        };
        bad(|v| v["version"] = 2.into(), "version 2");
        bad(|v| v["grid"]["rows"] = 90.into(), "90 x 360");
        bad(|v| v["ages_ka"][1] = 30.0.into(), "ascending");
        bad(|v| v["files"][1]["age_ka"] = 11.0.into(), "do not match");
        bad(
            |v| v["files"][0]["file"] = "../x.tfgrid".into(),
            "plain file name",
        );
        assert!(ClimateManifest::parse(b"{").is_err());
    }
}
