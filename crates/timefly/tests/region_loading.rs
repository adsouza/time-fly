//! Headless tests for `RegionPlugin` on the tiny globe bake (`tests/assets/data/globe`) plus
//! four fixture tiles and a small overview (`tests/assets/data/tiles`, written by
//! `write_region_fixtures` below; ruling R3). No window, no renderer.
//!
//! Rewrite the fixtures with
//! `cargo test -p timefly --test region_loading -- --ignored write_region_fixtures`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use bevy::asset::AssetMetaCheck;
use bevy::asset::io::file::FileAssetReader;
use bevy::asset::io::{
    AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader,
};
use bevy::log::tracing::{self, Subscriber};
use bevy::log::tracing_subscriber::filter::LevelFilter;
use bevy::log::tracing_subscriber::layer::{Context, SubscriberExt};
use bevy::log::tracing_subscriber::{Layer, Registry};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use timefly::data::{GlobeData, GlobeDataPlugin, GlobeLoadState};
use timefly::hydro::climate::{ClimateGate, ClimateWait};
use timefly::hydro::{
    HydroCache, HydroPassFailed, HydroPassFinished, HydroPlugin, HydroPurpose, HydroRequested,
    HydroSettings, HydroStatus,
};
use timefly::region::frames::{CpuGrid, FRAME_CACHE_SLOTS, FrameCache};
use timefly::region::generate::{BudgetedRun, GenInputs, generate_parallel, tiles_needed};
use timefly::region::tiles::{OVERVIEW_PATH, TILE_MANIFEST_PATH, TileCache, tile_path};
use timefly::region::{
    ActiveRegion, GenMode, LOAD_TIMEOUT_S, LargeGenBudget, LoadClock, PendingRegion, RegionEntered,
    RegionGenerated, RegionJobError, RegionLeaveRequested, RegionPlugin,
    RegionPreloadCancelRequested, RegionPreloadFailed, RegionRequested, RegionSettings,
    RegionSnapshotChanged, RegionState, RegionSwapRequested, RequestPurpose,
};
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::{Grid, read_tfgrid};
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::hydrology::{EraHydrology, LatticeSizes};
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::region::tiles::{TILE_MARGIN_M, TILE_SAMPLES, TileSet};
use timefly_core::sha256::sha256_hex;
use timefly_worldgen::generate::river_tile_margin_m;

/// How long a test waits in wall time for anything (a region, a pass, a load) before calling it
/// a hang. This binary's tests run four at a time on CI's 4 vCPUs at `ci-test`'s unoptimized
/// dependencies, each region job and continental pass spreading over every core, so a wait's
/// wall time follows the other tests and the runner's load, not the game: at 20 s (the brief's
/// bound for a native generation, which the bench jobs time) waits for a 0 ka pass and for
/// regions failed on about half of `check`'s runs (2026-12-11), a different test each time,
/// while the binary passed in about 90 s. A wait that never ends still fails here, three times
/// the old limit, and the game's own load timeouts (`LOAD_TIMEOUT_S` on the load clock) are
/// unchanged.
const REGION_TIMEOUT: Duration = Duration::from_secs(60);
/// The fixture tiles: the four around (0°, 0°).
const FIXTURE_TILES: [(u8, u8); 4] = [(17, 35), (17, 36), (18, 35), (18, 36)];
/// The fixture overview's nodes per degree (the bake uses 12).
const OVERVIEW_PER_DEG: u32 = 1;
/// Small grids for the tests that are not about resolution.
const SMALL: RegionSettings = RegionSettings {
    inner_res: 129,
    apron_res: 65,
    mode: GenMode::Parallel,
};

/// [`SMALL`] generated in time-boxed slices of 1 ns: one slice per frame, so a job's progress
/// counts frames, not wall time.
const ONE_SLICE_A_FRAME: RegionSettings = RegionSettings {
    mode: GenMode::Budgeted {
        budget: Duration::from_nanos(1),
    },
    ..SMALL
};

// ---------------------------------------------------------------------------------------------
// Fixtures (ruling R3)

/// The synthetic present day: a plane tilted up to the north-east, in 25 m steps (so the files
/// compress well), coast through (0°, 0°).
fn fixture_elevation(lat: f64, lon: f64) -> f32 {
    let h = 150.0 * lat + 100.0 * lon;
    (25.0 * (h / 25.0).round()) as f32
}

/// Köppen code: 0 at sea, 1 (Af) north of the equator, 3 (Aw) south of it.
fn fixture_koppen(lat: f64, lon: f64) -> f32 {
    if fixture_elevation(lat, lon) <= 0.0 {
        0.0
    } else if lat >= 0.0 {
        1.0
    } else {
        3.0
    }
}

/// A 2-channel f16 lat-lon `.tfgrid` whose node `(i, j)` sits at `(lat0 − i·step, lon0 + j·step)`.
fn latlon_tfgrid(width: u32, height: u32, lat0: f64, lon0: f64, step: f64) -> Vec<u8> {
    let mut raw = Vec::with_capacity((width * height * 4) as usize);
    for i in 0..height {
        for j in 0..width {
            let (lat, lon) = (lat0 - f64::from(i) * step, lon0 + f64::from(j) * step);
            for v in [fixture_elevation(lat, lon), fixture_koppen(lat, lon)] {
                raw.extend_from_slice(&half::f16::from_f32(v).to_le_bytes());
            }
        }
    }
    let z =
        ruzstd::encoding::compress_to_vec(&raw[..], ruzstd::encoding::CompressionLevel::Fastest);
    let mut out = b"TFGRID01".to_vec();
    out.extend_from_slice(&[1, 0, 2, 0]); // lat-lon, f16, 2 channels
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&(z.len() as u32).to_le_bytes());
    out.extend_from_slice(&z);
    out
}

fn fixture_tile(row: u8, col: u8) -> Vec<u8> {
    let lat_n = 90.0 - 5.0 * f64::from(row);
    let lon_w = -180.0 + 5.0 * f64::from(col);
    latlon_tfgrid(TILE_SAMPLES, TILE_SAMPLES, lat_n, lon_w, 1.0 / 60.0)
}

fn fixture_overview() -> Vec<u8> {
    let k = OVERVIEW_PER_DEG;
    latlon_tfgrid(360 * k + 1, 180 * k + 1, 90.0, -180.0, 1.0 / f64::from(k))
}

/// Every fixture file, by path under the asset root, with the manifest last.
fn fixture_files() -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = FIXTURE_TILES
        .iter()
        .map(|&(r, c)| (tile_path(r, c), fixture_tile(r, c)))
        .collect();
    files.push((OVERVIEW_PATH.to_string(), fixture_overview()));
    let entry =
        |bytes: &[u8]| serde_json::json!({"bytes": bytes.len(), "sha256": sha256_hex(bytes)});
    let tiles: Vec<serde_json::Value> = FIXTURE_TILES
        .iter()
        .zip(&files)
        .map(|(&(row, col), (_, bytes))| {
            let mut e = entry(bytes);
            e["row"] = row.into();
            e["col"] = col.into();
            e
        })
        .collect();
    let manifest = serde_json::json!({
        "version": 1,
        "tile_deg": 5,
        "samples": TILE_SAMPLES,
        "sources": {"etopo": "synthetic (tests/region_loading.rs)", "koppen": "synthetic"},
        "overview": entry(&files[4].1),
        "tiles": tiles,
    });
    let mut json = serde_json::to_string_pretty(&manifest).unwrap();
    json.push('\n');
    files.push((TILE_MANIFEST_PATH.to_string(), json.into_bytes()));
    files
}

#[test]
#[ignore = "writes the committed fixtures; run by hand after changing the generator"]
fn write_region_fixtures() {
    for (path, bytes) in fixture_files() {
        let path = tiny_root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
    }
}

#[test]
fn region_fixtures_match_their_generator() {
    for (path, bytes) in fixture_files() {
        let committed = fs::read(tiny_root().join(&path))
            .unwrap_or_else(|e| panic!("{path}: {e} (run write_region_fixtures)"));
        if path.ends_with(".json") {
            assert_eq!(committed, bytes, "{path} is stale");
        } else {
            // Compare contents, not compressed bytes.
            assert_eq!(
                read_tfgrid(&committed).unwrap(),
                read_tfgrid(&bytes).unwrap(),
                "{path} is stale"
            );
        }
    }
    // The four tiles are exactly what a present-day region at (0°, 0°) reads.
    let frame = RegionSpec::new(dir(0.0, 0.0), YearsBp(0.0), 0).frame();
    assert_eq!(TileSet::needed_for(&frame), FIXTURE_TILES);
}

// ---------------------------------------------------------------------------------------------
// Log capture

/// Every `info` and louder event of this test binary, formatted. Tests run in parallel, so each
/// asserts on lines naming its own tile.
fn logs() -> Arc<Mutex<Vec<String>>> {
    static LOGS: OnceLock<Arc<Mutex<Vec<String>>>> = OnceLock::new();
    LOGS.get_or_init(|| {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let layer = Capture(lines.clone()).with_filter(LevelFilter::INFO);
        tracing::subscriber::set_global_default(Registry::default().with(layer))
            .expect("no other global subscriber in this test binary");
        lines
    })
    .clone()
}

struct Capture(Arc<Mutex<Vec<String>>>);

impl<S: Subscriber> Layer<S> for Capture {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        let mut line = format!("{} ", event.metadata().level());
        event.record(
            &mut |field: &tracing::field::Field, value: &dyn std::fmt::Debug| {
                line.push_str(&format!("{}={value:?} ", field.name()));
            },
        );
        self.0.lock().unwrap().push(line);
    }
}

fn warnings_naming(needle: &str) -> Vec<String> {
    logs()
        .lock()
        .unwrap()
        .iter()
        .filter(|l| l.starts_with("WARN") && l.contains(needle))
        .cloned()
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Harness

fn tiny_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets")
}

/// A copy of the tiny bake and fixtures in a fresh asset root, to break on purpose.
fn tiny_copy(test: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("region_loading-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_dir(&tiny_root(), &root);
    root
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn dir(lat: f64, lon: f64) -> RenderDir {
    geo_to_render(latlon_to_geo(lat, lon))
}

#[derive(Resource, Default)]
struct Seen {
    outcomes: Vec<timefly::region::RegionOutcome>,
    generated: Vec<RegionGenerated>,
    entered: Vec<RegionEntered>,
    changed: Vec<RegionSnapshotChanged>,
    failed: Vec<RegionPreloadFailed>,
    states: Vec<RegionState>,
}

fn record(
    mut seen: ResMut<Seen>,
    mut outcomes: MessageReader<timefly::region::RegionOutcome>,
    mut generated: MessageReader<RegionGenerated>,
    mut entered: MessageReader<RegionEntered>,
    mut changed: MessageReader<RegionSnapshotChanged>,
    mut failed: MessageReader<RegionPreloadFailed>,
    state: Res<State<RegionState>>,
) {
    seen.outcomes.extend(outcomes.read().cloned());
    seen.failed.extend(failed.read().cloned());
    seen.generated.extend(generated.read().copied());
    seen.entered.extend(entered.read().copied());
    seen.changed.extend(changed.read().copied());
    if seen.states.last() != Some(state.get()) {
        seen.states.push(*state.get());
    }
}

/// Asset paths (relative to the asset root) whose reads do not finish while listed: a stalled
/// fetch, not a 404. Shared with the reader, so a test can stall a path after the globe has
/// loaded, or release it.
type Stalls = Arc<Mutex<Vec<PathBuf>>>;

/// The file reader, except that reads of the [`Stalls`] paths hang forever.
struct StallingReader {
    inner: FileAssetReader,
    stalls: Stalls,
}

/// The reads each [`StallingReader`] is holding, keyed by its [`Stalls`] list's address: tests
/// run in parallel, each with its own list.
static HELD: Mutex<Vec<(usize, PathBuf)>> = Mutex::new(Vec::new());

fn held_key(stalls: &Stalls) -> usize {
    Arc::as_ptr(stalls) as usize
}

/// Whether a read of `path` has started and is held by the reader behind `stalls`.
fn read_held(stalls: &Stalls, path: &Path) -> bool {
    let key = held_key(stalls);
    HELD.lock()
        .unwrap()
        .iter()
        .any(|(k, p)| *k == key && p == path)
}

impl AssetReader for StallingReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let key = held_key(&self.stalls);
        let mut held = false;
        while self.stalls.lock().unwrap().iter().any(|p| p == path) {
            if !held {
                HELD.lock().unwrap().push((key, path.to_path_buf()));
                held = true;
            }
            std::thread::sleep(Duration::from_millis(1));
            bevy::tasks::futures_lite::future::yield_now().await;
        }
        if held {
            HELD.lock()
                .unwrap()
                .retain(|(k, p)| !(*k == key && p == path));
        }
        self.inner.read(path).await
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        self.inner.read_meta(path).await
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        self.inner.read_directory(path).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.inner.is_directory(path).await
    }
}

/// Run on the test thread so libtest includes the timeline in failures. Sample once per
/// update, printing only transitions and a heartbeat for stages that stop making progress.
fn loading_timeline() -> impl FnMut(&mut World) {
    use timefly::hydro::job::HydroJob;
    use timefly::region::region_job_progress;

    let start = Instant::now();
    let mut last_update = start;
    let mut last_log = start;
    let mut longest_gap = Duration::ZERO;
    let mut previous = None;
    let mut updates = 0_u64;
    move |world| {
        let now = Instant::now();
        longest_gap = longest_gap.max(now - last_update);
        last_update = now;
        updates += 1;
        let globe = world.resource::<State<GlobeLoadState>>().get();
        let region = world.resource::<State<RegionState>>().get();
        let job = region_job_progress(world);
        let hydro = world.get_resource::<HydroJob>().map(HydroJob::progress);
        let progress = (*globe, *region, job, hydro);
        if previous != Some(progress) || now - last_log >= Duration::from_secs(5) {
            let load = world.resource::<LoadClock>().elapsed_s;
            eprintln!(
                "[loading] wall={:.3}s load={load:.3}s updates={updates} max_gap={longest_gap:.3?} globe={globe:?} region={region:?} job={job:?} hydro={hydro:?}",
                (now - start).as_secs_f64()
            );
            previous = Some(progress);
            last_log = now;
            longest_gap = Duration::ZERO;
        }
    }
}

/// A headless app with the globe data and regions, the globe data loaded.
fn region_app(asset_root: &Path, settings: RegionSettings) -> App {
    region_app_with(asset_root, settings, None, |_| {})
}

/// [`region_app`] reading through a [`StallingReader`]; returns the paths to stall.
fn stalling_region_app(asset_root: &Path, settings: RegionSettings) -> (App, Stalls) {
    let stalls = Stalls::default();
    let app = region_app_with(asset_root, settings, Some(stalls.clone()), |_| {});
    (app, stalls)
}

/// `more` adds plugins before the first update (so their startup systems run).
fn region_app_with(
    asset_root: &Path,
    settings: RegionSettings,
    stalls: Option<Stalls>,
    more: impl FnOnce(&mut App),
) -> App {
    logs();
    let mut app = App::new();
    if let Some(stalls) = stalls {
        let root = asset_root.to_path_buf();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || {
                Box::new(StallingReader {
                    inner: FileAssetReader::new(root.clone()),
                    stalls: stalls.clone(),
                })
            }),
        );
    }
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: asset_root.to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
        ImagePlugin::default(),
        StatesPlugin,
        GlobeDataPlugin::default(),
        RegionPlugin,
    ))
    .insert_resource(settings)
    .init_resource::<Seen>()
    .add_systems(Last, (record, loading_timeline()).chain());
    more(&mut app);
    let deadline = Instant::now() + REGION_TIMEOUT;
    loop {
        app.update();
        match *app.world().resource::<State<GlobeLoadState>>().get() {
            GlobeLoadState::Ready => break,
            GlobeLoadState::Failed => panic!("the tiny bake failed to load"),
            GlobeLoadState::Loading => {}
        }
        assert!(Instant::now() < deadline, "globe data still loading");
        std::thread::sleep(Duration::from_millis(1));
    }
    app
}

fn request(app: &mut App, lat: f64, lon: f64, years: f64) {
    request_for(app, RequestPurpose::Enter, lat, lon, years);
}

fn request_for(app: &mut App, purpose: RequestPurpose, lat: f64, lon: f64, years: f64) {
    eprintln!("[request] {purpose:?} lat={lat} lon={lon} years_bp={years}");
    app.world_mut().write_message(RegionRequested {
        era_dir: dir(lat, lon),
        snapshot: YearsBp(years),
        purpose,
    });
}

/// Whether the region is centred on (`lat`, `lon`): the spec normalises its centre.
fn centred(region: &ActiveRegion, lat: f64, lon: f64) -> bool {
    region.grid.spec.center.0.dot(dir(lat, lon).0) > 1.0 - 1e-12
}

fn neighbour(app: &mut App, lat: f64, lon: f64) {
    request_for(app, RequestPurpose::Neighbour, lat, lon, 0.0);
}

fn pending(app: &App) -> Option<ActiveRegion> {
    app.world().resource::<PendingRegion>().region.clone()
}

/// Updates until the neighbour is ready in [`PendingRegion`].
fn run_until_pending(app: &mut App) {
    let deadline = Instant::now() + REGION_TIMEOUT;
    while pending(app).is_none() {
        app.update();
        assert!(Instant::now() < deadline, "no neighbour after the timeout");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Updates for `ms` of wall time, long enough for anything wrongly in flight to land.
fn settle(app: &mut App, ms: u64) {
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until {
        app.update();
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// An app in a region at (0°, 0°), present day, with the state history cleared.
fn app_in_region(settings: RegionSettings) -> App {
    let mut app = region_app(&tiny_root(), settings);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    app.world_mut().resource_mut::<Seen>().states.clear();
    app
}

fn state(app: &App) -> RegionState {
    *app.world().resource::<State<RegionState>>().get()
}

/// Updates until the region state is `target` after a generation: a `Generating` phase seen, or
/// a new `RegionGenerated`. A job whose frames and tiles are all cached can admit, generate and
/// finish in the frame it starts (its tiny generation done on the async pool before the same
/// frame's poll), so the state goes straight to `target` and `Generating` is never applied.
/// Returns the number of updates spent generating.
fn run_until(app: &mut App, target: RegionState) -> u32 {
    run_until_with_timeout(app, target, REGION_TIMEOUT)
}

fn run_until_with_timeout(app: &mut App, target: RegionState, timeout: Duration) -> u32 {
    let start = Instant::now();
    let deadline = start + timeout;
    let generated_before = app.world().resource::<Seen>().generated.len();
    let mut updates = 0;
    loop {
        app.update();
        updates += 1;
        let seen = app.world().resource::<Seen>();
        let generated = seen.states.contains(&RegionState::Generating)
            || seen.generated.len() > generated_before;
        if state(app) == target && generated {
            return updates;
        }
        assert!(
            Instant::now() < deadline,
            "waiting for {target:?}, still {:?} after {:.3?} ({timeout:?} limit, {updates} updates, states {:?})",
            state(app),
            start.elapsed(),
            seen.states
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn generated(app: &App) -> RegionGenerated {
    let seen = app.world().resource::<Seen>();
    assert_eq!(seen.generated.len(), 1, "{:?}", seen.generated);
    seen.generated[0]
}

fn active(app: &App) -> ActiveRegion {
    app.world()
        .get_resource::<ActiveRegion>()
        .expect("an active region")
        .clone()
}

fn assert_finite(region: &ActiveRegion) {
    for field in [&region.grid.inner, &region.grid.apron] {
        assert_eq!(
            field.elevation_m().len(),
            (field.res() * field.res()) as usize
        );
        assert!(field.elevation_m().iter().all(|h| h.is_finite()));
    }
}

// ---------------------------------------------------------------------------------------------
// Tests

#[test]
fn region_loads_all_payloads_from_the_published_generation() {
    let root = tiny_copy("versioned");
    let dir = root.join("data/tiles");
    let generation = "b".repeat(64);
    let payloads = dir.join(&generation);
    fs::create_dir(&payloads).unwrap();
    for entry in fs::read_dir(&dir).unwrap() {
        let file = entry.unwrap();
        if file.path().extension().is_some_and(|ext| ext == "tfgrid") {
            fs::rename(file.path(), payloads.join(file.file_name())).unwrap();
        }
    }
    let path = dir.join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest["version"] = 2.into();
    manifest["generation"] = generation.into();
    fs::write(path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let mut app = region_app(&root, SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    assert!(!generated(&app).fallback);
    assert_eq!(generated(&app).tiles_fetched, 4);
    assert!(app.world().resource::<TileCache>().overview().is_some());
}

#[test]
fn generates_a_region_from_the_tiny_bake() {
    let mut app = region_app(&tiny_root(), RegionSettings::default());
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);

    let seen = app.world().resource::<Seen>();
    assert_eq!(
        seen.states,
        [
            RegionState::Globe,
            RegionState::Generating,
            RegionState::InRegion
        ]
    );
    let event = generated(&app);
    assert!(!event.fallback, "{event:?}");
    assert_eq!(event.tiles_fetched, 4);
    let tile_bytes: u64 = FIXTURE_TILES
        .iter()
        .map(|&(r, c)| {
            fs::metadata(tiny_root().join(tile_path(r, c)))
                .unwrap()
                .len()
        })
        .sum();
    assert_eq!(
        event.bytes_fetched, tile_bytes,
        "the four tiles' file bytes"
    );
    assert!(event.millis > 0 && event.millis < 20_000, "{event:?}");
    assert_eq!(seen.entered.len(), 1);
    assert_eq!(seen.entered[0].spec, event.spec);
    assert!(seen.changed.is_empty());

    let region = active(&app);
    assert_eq!(region.grid.spec, event.spec);
    assert_eq!(region.frame, event.spec.frame());
    let inner = &region.grid.inner;
    assert_eq!((inner.res(), region.grid.apron.res()), (1025, 513));
    assert_finite(&region);
    // The fixture coast runs through the centre, land to the north-east: row 0 is north and
    // column 0 west.
    let n = inner.res() as usize;
    let ne = inner.elevation_m()[n - 1];
    let sw = inner.elevation_m()[(n - 1) * n];
    assert!(ne > 100.0 && sw < -100.0, "NE {ne} m, SW {sw} m");

    let cache = app.world().resource::<TileCache>();
    assert_eq!(cache.len(), 4);
    assert!(FIXTURE_TILES.iter().all(|&k| cache.contains(k)));
    assert!(cache.overview().is_some());
}

#[test]
fn missing_tile_falls_back_with_warning() {
    let root = tiny_copy("missing");
    fs::remove_file(root.join(tile_path(17, 35))).unwrap();
    let mut app = region_app(&root, SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);

    let event = generated(&app);
    assert!(event.fallback, "{event:?}");
    assert_eq!(event.tiles_fetched, 3);
    assert_finite(&active(&app));
    let warnings = warnings_naming("data/tiles/r17c35.tfgrid");
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("terrain tile unavailable") && w.contains("file not found")),
        "{warnings:?}"
    );
    // The redacted form: the asset path, never the file system path.
    let root = root.to_string_lossy();
    assert!(warnings.iter().all(|w| !w.contains(&*root)), "{warnings:?}");
}

/// Each update advances `Time<Real>` by a second, so the loads' 20 s timeout passes in about
/// 20 updates.
fn one_second_per_update(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)));
}

/// The load clock moves only when the test moves it. A test that retries a stalled input needs
/// this: on a moving clock a slow machine's first region takes many updates, each background
/// retry times out against the still-stalled read, and the retries run out before the test
/// releases it (the CI failure of #40).
fn frozen_load_clock(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
}

/// Times out the first load of the stalled `path` on a frozen load clock: waits until its read is
/// in flight and the other inputs that load with the globe (the terrain overview, the climate
/// manifest) are in, then moves the clock past the load timeout. Its first retry is due 2 s
/// later. Moving the clock while another of those reads is still in flight times that one out
/// too: on a busy runner the overview could still be loading behind a stalled climate manifest,
/// and the recovered region then drew its apron without it (CI run 47436935076).
fn time_out_first_load(app: &mut App, path: &str) {
    update_until(app, "the stalled read in flight", |app| {
        let server = app.world().resource::<AssetServer>();
        let stalled = server.get_path_id(path.to_string()).is_some_and(|id| {
            matches!(
                server.get_load_state(id),
                Some(bevy::asset::LoadState::Loading)
            )
        });
        // The overview waits on the tile manifest, so a stall of either holds it back.
        let overview = path == OVERVIEW_PATH
            || path == TILE_MANIFEST_PATH
            || app.world().resource::<TileCache>().overview().is_some();
        let climate = path == timefly::hydro::climate::CLIMATE_MANIFEST_PATH
            || app
                .world()
                .get_resource::<timefly::hydro::climate::ClimateIndex>()
                .is_none_or(|index| index.settled());
        stalled && overview && climate
    });
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += LOAD_TIMEOUT_S;
    app.update();
}

#[test]
fn a_stalled_tile_times_out_and_falls_back() {
    let (mut app, stalls) = stalling_region_app(&tiny_root(), SMALL);
    stalls.lock().unwrap().push(tile_path(18, 36).into());
    one_second_per_update(&mut app);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    let event = generated(&app);
    assert!(event.fallback, "{event:?}");
    assert_eq!(event.tiles_fetched, 3);
    assert_finite(&active(&app));
    let source = app.world().resource::<timefly::region::RegionProvenance>();
    assert_eq!(
        source.tile_fallbacks.get(&(18, 36)),
        Some(&timefly::region::TileFallback::TimedOut)
    );
    assert!(!app.world().resource::<TileCache>().contains((18, 36)));
}

/// A paused page (a hidden tab, or a host that stops `requestAnimationFrame`) delivers two 60 s
/// frames while one of a region's inputs is still being read. Each loader measures its deadline
/// on the load clock, which counts those frames as half a second, so none times out and the
/// region enters as if there had been no pause. Returns the app in the region.
fn pause_mid_load(path: impl Into<PathBuf>, years: f64, globe_reads_it: bool) -> App {
    let path = path.into();
    let stalls = Stalls::default();
    // The manifest and the overview start loading with the globe, so they stall from the
    // start; a file the globe itself reads (a frame) stalls only once the globe has it.
    if !globe_reads_it {
        stalls.lock().unwrap().push(path.clone());
    }
    let mut app = region_app_with(&tiny_root(), SMALL, Some(stalls.clone()), |app| {
        add_hydro(app, false);
    });
    stalls.lock().unwrap().push(path.clone());
    let frame = |ms| TimeUpdateStrategy::ManualDuration(Duration::from_millis(ms));
    app.insert_resource(frame(16));
    request(&mut app, 0.0, 0.0, years);
    update_until(&mut app, "the stalled read in flight", |_| {
        read_held(&stalls, &path)
    });
    app.insert_resource(frame(60_000));
    app.update();
    app.update();
    // A few ordinary frames with the read still held: a loader that had timed out would now
    // give up on it (a retry only comes 2 s later) and the region would do without it.
    app.insert_resource(frame(16));
    for _ in 0..10 {
        app.update();
    }
    assert!(read_held(&stalls, &path), "{path:?}");
    stalls.lock().unwrap().clear();
    // From here on the frames are 1 ms: `run_until` sleeps at least that long between them, so
    // the load clock can't run ahead of the wall clock. At 16 ms a frame, a busy runner that
    // spends 3 s generating the region spins 1,300 frames and the clock passes the timeout
    // after every input is in (CI, 2026-12-09: 22.2 s on the clock after 3.4 s of wall time).
    app.insert_resource(frame(1));
    run_until(&mut app, RegionState::InRegion);
    assert!(
        app.world().resource::<LoadClock>().elapsed_s < LOAD_TIMEOUT_S,
        "{path:?}"
    );
    app
}

#[test]
fn a_long_pause_does_not_time_out_a_tile() {
    let event = generated(&pause_mid_load(tile_path(18, 36), 0.0, false));
    assert!(!event.fallback, "{event:?}");
    assert_eq!(event.tiles_fetched, 4);
}

#[test]
fn a_long_pause_does_not_time_out_the_tile_manifest() {
    let event = generated(&pause_mid_load(TILE_MANIFEST_PATH, 0.0, false));
    assert!(!event.fallback && event.apron_uses_overview, "{event:?}");
}

#[test]
fn a_long_pause_does_not_time_out_the_overview() {
    let event = generated(&pause_mid_load(OVERVIEW_PATH, 0.0, false));
    assert!(event.apron_uses_overview, "{event:?}");
}

#[test]
fn a_long_pause_does_not_time_out_a_frame() {
    // The 540 Ma frame's CPU copy, as `a_stalled_frame_times_out_back_to_the_globe` stalls it.
    let path = {
        let app = region_app(&tiny_root(), SMALL);
        let data = app.world().resource::<GlobeData>();
        data.frame_path(data.timeline.frames().len() - 1)
            .to_string()
    };
    let app = pause_mid_load(path, 400.0e6, true);
    assert!(app.world().get_resource::<ActiveRegion>().is_some());
}

#[test]
fn a_long_pause_does_not_time_out_a_climate_grid() {
    let path = Path::new("data/climate").join(climate_file(&tiny_root(), 21.0));
    let event = generated(&pause_mid_load(path, 21_000.0, false));
    assert!(event.historical_biomes, "{event:?}");
}

#[test]
fn a_stalled_overview_times_out_and_the_region_still_loads() {
    recover_terrain_input(OVERVIEW_PATH);
}

#[test]
fn a_stalled_tile_manifest_recovers_its_tiles_and_overview() {
    recover_terrain_input(TILE_MANIFEST_PATH);
}

fn recover_terrain_input(path: &str) {
    let stalls = Stalls::default();
    stalls.lock().unwrap().push(path.into());
    let mut app = region_app_with(&tiny_root(), SMALL, Some(stalls.clone()), frozen_load_clock);
    time_out_first_load(&mut app, path);
    let first = region_at(&mut app, 0.0);
    let event = generated(&app);
    assert_eq!(event.fallback, path == TILE_MANIFEST_PATH);
    assert!(!event.apron_uses_overview);
    assert_finite(&active(&app));
    assert!(app.world().resource::<TileCache>().overview().is_none());

    // The retry runs in the background once due; a region after it lands reads the input.
    stalls.lock().unwrap().clear();
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += 2.0;
    update_until(&mut app, "the retried input", |app| {
        app.world().resource::<TileCache>().overview().is_some()
    });
    app.world_mut().write_message(RegionLeaveRequested);
    let recovered = region_at(&mut app, 0.0);
    let event = app.world().resource::<Seen>().generated.last().unwrap();
    assert!(event.apron_uses_overview && !event.fallback, "{event:?}");
    assert_ne!(first.apron.elevation_m(), recovered.apron.elevation_m());
    assert!(recovered == region_at(&mut region_app(&tiny_root(), SMALL), 0.0));
}

#[test]
fn a_stalled_frame_times_out_back_to_the_globe() {
    let (mut app, stalls) = stalling_region_app(&tiny_root(), SMALL);
    // The globe has its images; the CPU copy of the 540 Ma frame now never arrives.
    let path = {
        let data = app.world().resource::<GlobeData>();
        let last = data.timeline.frames().len() - 1;
        data.frame_path(last).to_string()
    };
    stalls.lock().unwrap().push(path.clone().into());
    one_second_per_update(&mut app);
    request(&mut app, 0.0, 0.0, 400.0e6);
    run_until(&mut app, RegionState::Globe);
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert!(app.world().resource::<Seen>().generated.is_empty());
    let warnings = warnings_naming(&path);
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("region generation failed") && w.contains("timed out")),
        "{warnings:?}"
    );
}

/// Review Focus 2: a region that falls back shows "terrain detail unavailable here" for about
/// 3 s after it appears; a complete one never does.
#[test]
fn the_fallback_notice_shows_only_when_a_tile_is_missing() {
    use timefly::fly_camera::FlyCameraPlugin;
    use timefly::navigation::{FALLBACK_NOTICE_S, RegionNavigationPlugin};
    use timefly::time::TimePlugin;
    use timefly::ui::notices::{FallbackNotice, NavNoticeUiPlugin};

    for missing in [true, false] {
        let root = tiny_copy(if missing {
            "notice-missing"
        } else {
            "notice-complete"
        });
        if missing {
            fs::remove_file(root.join(tile_path(18, 35))).unwrap();
        }
        let mut app = region_app_with(&root, SMALL, None, |app| {
            app.init_resource::<ButtonInput<KeyCode>>().add_plugins((
                TimePlugin,
                RegionNavigationPlugin,
                NavNoticeUiPlugin,
                FlyCameraPlugin,
            ));
        });
        let shown = |app: &mut App| {
            let mut q = app
                .world_mut()
                .query_filtered::<&Node, With<FallbackNotice>>();
            q.single(app.world()).unwrap().display == Display::Flex
        };
        app.update();
        assert!(!shown(&mut app), "before any region");
        // The notice's three seconds don't run while the region loads, however slow the machine.
        frozen_load_clock(&mut app);
        request(&mut app, 0.0, 0.0, 0.0);
        run_until(&mut app, RegionState::InRegion);
        assert_eq!(generated(&app).fallback, missing);
        assert_eq!(shown(&mut app), missing, "missing tile: {missing}");
        // About three seconds later it is gone.
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )));
        for _ in 0..(FALLBACK_NOTICE_S / 0.25) as usize + 2 {
            app.update();
        }
        assert!(!shown(&mut app), "after {FALLBACK_NOTICE_S} s");
    }
}

#[test]
fn corrupt_tile_falls_back_with_warning() {
    // (tile, how it is broken, what the warning says)
    let cases: [((u8, u8), &str, &str); 2] = [
        ((17, 36), "truncated", "does not match the manifest's"),
        ((18, 35), "sha", "sha256"),
    ];
    for ((row, col), how, says) in cases {
        let root = tiny_copy(&format!("corrupt-{how}"));
        let path = root.join(tile_path(row, col));
        let mut bytes = fs::read(&path).unwrap();
        match how {
            "truncated" => bytes.truncate(bytes.len() - 100),
            _ => *bytes.last_mut().unwrap() ^= 0x55, // same size, different hash
        }
        fs::write(&path, bytes).unwrap();

        let mut app = region_app(&root, SMALL);
        request(&mut app, 0.0, 0.0, 0.0);
        run_until(&mut app, RegionState::InRegion);
        let event = generated(&app);
        assert!(event.fallback, "{how}: {event:?}");
        assert_eq!(event.tiles_fetched, 3, "{how}");
        assert_finite(&active(&app));
        let warnings = warnings_naming(&tile_path(row, col));
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("terrain tile unavailable") && w.contains(says)),
            "{how}: {warnings:?}"
        );
        assert!(!app.world().resource::<TileCache>().contains((row, col)));
    }
}

#[test]
fn each_request_has_one_correlated_terminal_outcome() {
    use timefly::region::{RegionProvenance, RegionResult, RequestId};
    let mut app = region_app(&tiny_root(), SMALL);
    app.init_resource::<timefly::application::ReplayTrace>();
    let send = |app: &mut App, era_dir| {
        RequestId(
            app.world_mut()
                .write_message(RegionRequested {
                    era_dir,
                    snapshot: YearsBp(0.0),
                    purpose: RequestPurpose::Enter,
                })
                .unwrap()
                .id,
        )
    };
    let first = send(&mut app, dir(0.0, 0.0));
    let invalid = send(&mut app, RenderDir(bevy::math::DVec3::ZERO));
    app.update();
    let cancelled = send(&mut app, dir(0.0, 0.0));
    app.update();
    app.world_mut()
        .write_message(timefly::region::RegionCancelRequested(cancelled));
    app.update();
    let good = send(&mut app, dir(1.0, 1.0));
    app.update();
    app.world_mut()
        .write_message(timefly::region::RegionCancelRequested(cancelled));
    run_until(&mut app, RegionState::InRegion);
    let results = &app.world().resource::<Seen>().outcomes;
    assert_eq!(results.len(), 4);
    let result = |id| &results.iter().find(|r| r.id == id).unwrap().result;
    assert!(matches!(
        result(first),
        RegionResult::Rejected(RegionJobError::Superseded)
    ));
    assert!(matches!(
        result(invalid),
        RegionResult::Rejected(RegionJobError::InvalidDirection)
    ));
    assert!(matches!(result(cancelled), RegionResult::Cancelled));
    let RegionResult::Shown(inputs) = result(good) else {
        panic!("no shown result")
    };
    assert_eq!(inputs, app.world().resource::<RegionProvenance>());
    assert_eq!(inputs.spec, active(&app).grid.spec);
    assert!(!inputs.frame_indices.is_empty());
    assert_eq!(
        inputs.contract.generator,
        timefly::region::GENERATOR_VERSION
    );
    assert_eq!(
        inputs.contract.globe_sha256,
        app.world().resource::<GlobeData>().revision.manifest_sha256
    );
    assert_eq!(inputs.contract.terrain_sha256.as_ref().unwrap().len(), 64);
    assert!(
        inputs
            .terrain_tiles
            .iter()
            .all(|t| !inputs.missing_tiles.contains(t))
    );
    let trace = app.world().resource::<timefly::application::ReplayTrace>();
    assert_eq!(
        timefly_flow::replay::replay(trace.events()).first(),
        Some(&timefly_flow::replay::Decision::Request(Some((
            1,
            timefly_flow::Admission::InvalidDirection
        ))))
    );
    assert_eq!(
        inputs.land_use,
        timefly_flow::Input::Fallback(timefly_flow::Fallback::Disabled)
    );
}

#[test]
fn leaving_frees_the_region() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    let grid = Arc::downgrade(&active(&app).grid);
    type Left = bevy::ecs::message::Messages<timefly::region::RegionLeft>;
    app.world_mut().write_message(RegionLeaveRequested);
    assert!(app.world().resource::<Left>().is_empty());
    app.update();
    assert_eq!(app.world().resource::<Left>().len(), 1);
    app.update();
    assert_eq!(state(&app), RegionState::Globe);
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert!(
        app.world()
            .get_resource::<timefly::region::RegionProvenance>()
            .is_none()
    );
    assert!(grid.upgrade().is_none(), "something still holds the grid");
    assert_eq!(app.world().resource::<Assets<CpuGrid>>().len(), 0);
    let server = app.world().resource::<AssetServer>();
    let data = app.world().resource::<GlobeData>();
    let mut paths: Vec<String> = data.frame_paths.iter().map(|p| p.to_string()).collect();
    paths.extend(FIXTURE_TILES.iter().map(|&(r, c)| tile_path(r, c)));
    paths.push(OVERVIEW_PATH.to_string());
    for path in paths {
        assert!(
            server.get_handle::<CpuGrid>(path.clone()).is_none(),
            "{path} still has a strong handle"
        );
    }
    // The tile and frame caches stay, bounded, for the next region (ruling R11): the frame
    // cache holds the present-day request's one frame file, not the region's own grids.
    assert_eq!(app.world().resource::<TileCache>().len(), 4);
    let frames = app.world().resource::<FrameCache>();
    assert!(frames.len() <= FRAME_CACHE_SLOTS);
    assert_eq!(frames.len(), 1);
}

#[test]
fn an_invalid_neighbour_field_preserves_the_cause_and_the_active_grid() {
    use std::error::Error;
    use timefly::region::generate::GenError;
    use timefly_core::region::coarse::FieldError;
    let root = tiny_copy("neighbour-field-error");
    let mut app = region_app(&root, SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    let before = active(&app);
    let data = app.world().resource::<GlobeData>();
    let frame = data.timeline.frames().len() - 1;
    // The CPU loader accepts this grid, but a lat/lon overview cannot be a timeline cube.
    fs::copy(
        root.join("data/tiles/overview.tfgrid"),
        root.join(data.frame_path(frame).to_string()),
    )
    .unwrap();
    request_for(&mut app, RequestPurpose::Neighbour, 0.0, 0.3, 400.0e6);
    update_until(&mut app, "invalid neighbour field", |app| {
        !app.world().resource::<Seen>().failed.is_empty()
    });
    let failures = &app.world().resource::<Seen>().failed;
    assert_eq!(failures.len(), 1);
    let cause = failures[0]
        .reason
        .source()
        .unwrap()
        .downcast_ref::<GenError>()
        .unwrap();
    assert_eq!(
        cause.source().unwrap().downcast_ref::<FieldError>(),
        Some(&FieldError::BadFrame { frame })
    );
    assert_eq!(state(&app), RegionState::InRegion);
    assert!(Arc::ptr_eq(&active(&app).grid, &before.grid));
    assert!(pending(&app).is_none());
}

#[test]
fn a_frame_that_will_not_load_returns_to_the_globe() {
    let root = tiny_copy("frame");
    let mut app = region_app(&root, SMALL);
    // The globe has its images; the CPU copy of the 540 Ma frame now fails to decode.
    let path = {
        let data = app.world().resource::<GlobeData>();
        let last = data.timeline.frames().len() - 1;
        data.frame_path(last).to_string()
    };
    fs::write(root.join(&path), b"TFGRID01 truncated").unwrap();
    request(&mut app, 0.0, 0.0, 400.0e6);
    run_until(&mut app, RegionState::Globe);
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert!(app.world().resource::<Seen>().generated.is_empty());
    let failures = app
        .world()
        .resource::<Messages<timefly::region::RegionGenerationFailed>>();
    let mut reader = failures.get_cursor();
    let failure = reader
        .read(failures)
        .next()
        .expect("entry failure is observable");
    assert!(matches!(failure.reason, RegionJobError::Frame(_)));
    assert_eq!(failure.purpose, RequestPurpose::Enter);
    let warnings = warnings_naming(&path);
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("region generation failed")),
        "{warnings:?}"
    );
}

#[test]
fn leaving_while_generating_cancels_the_job() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    app.update();
    app.update();
    assert_eq!(state(&app), RegionState::Generating);
    app.world_mut().write_message(RegionLeaveRequested);
    let until = Instant::now() + Duration::from_secs(2);
    while Instant::now() < until {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(state(&app), RegionState::Globe);
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert!(app.world().resource::<Seen>().generated.is_empty());
}

/// Updates until the overview's load is in flight (a live `CpuGrid` handle to it), so a test
/// can cancel the job at exactly that point.
fn until_overview_in_flight(app: &mut App) {
    let deadline = Instant::now() + REGION_TIMEOUT;
    loop {
        app.update();
        let server = app.world().resource::<AssetServer>();
        if server.get_handle::<CpuGrid>(OVERVIEW_PATH).is_some() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the overview never started loading"
        );
    }
}

#[test]
fn a_cancelled_job_keeps_the_overview() {
    for cancel in ["leave", "supersede"] {
        // The overview loads with the globe data; held in flight until the job is cancelled.
        let stalls = Stalls::default();
        stalls.lock().unwrap().push(OVERVIEW_PATH.into());
        let mut app = region_app_with(&tiny_root(), SMALL, Some(stalls.clone()), |_| {});
        request(&mut app, 0.0, 0.0, 0.0);
        until_overview_in_flight(&mut app);
        match cancel {
            "leave" => {
                app.world_mut().write_message(RegionLeaveRequested);
                // State changes apply in the next update's transition schedule.
                app.update();
                app.update();
                assert_eq!(state(&app), RegionState::Globe, "{cancel}");
                request(&mut app, 0.0, 0.0, 0.0);
            }
            _ => request(&mut app, 0.0, 0.0, 400.0e6),
        }
        stalls.lock().unwrap().clear();
        run_until(&mut app, RegionState::InRegion);
        let cache = app.world().resource::<TileCache>();
        assert!(
            cache.overview().is_some(),
            "{cancel}: the overview was lost"
        );
        assert_eq!(
            app.world().resource::<Seen>().generated.len(),
            1,
            "{cancel}"
        );
    }
}

#[test]
fn a_superseding_request_wins() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    app.update();
    app.update();
    assert_eq!(state(&app), RegionState::Generating);
    request(&mut app, 1.0, 1.0, 400.0e6);
    run_until(&mut app, RegionState::InRegion);
    let event = generated(&app);
    assert_eq!(event.spec.snapshot, YearsBp(400.0e6));
    assert_eq!(event.spec.center, dir(1.0, 1.0));
    assert_eq!(active(&app).grid.spec, event.spec);

    // A leave in the middle of a load leaves no CPU grid behind once the loads settle.
    request(&mut app, 0.0, 0.0, 10.0e3);
    app.update();
    app.world_mut().write_message(RegionLeaveRequested);
    let until = Instant::now() + Duration::from_secs(1);
    while Instant::now() < until {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(state(&app), RegionState::Globe);
    assert_eq!(app.world().resource::<Assets<CpuGrid>>().len(), 0);
    assert_eq!(app.world().resource::<Seen>().generated.len(), 1);
}

/// M5 Task 14: in a region at 2260 BCE, a date change to 2610 BCE is still generating when 3410
/// BCE supersedes it. 2610 BCE's region is never shown, generated or announced, so nothing that
/// reads the shown region (the settlement tiles, the boats) ever sees it: every frame shows
/// 2260 BCE until 3410 BCE replaces it, and the one change announced goes from 2260 to 3410 BCE.
#[test]
fn a_superseded_date_change_is_never_shown() {
    use timefly_core::settlement::bce_age;
    let [shown, superseded, wanted] = [2260.0, 2610.0, 3410.0].map(bce_age);
    let mut app = region_app(&tiny_root(), ONE_SLICE_A_FRAME);
    request(&mut app, 0.0, 0.0, shown.0);
    run_until(&mut app, RegionState::InRegion);
    *app.world_mut().resource_mut::<Seen>() = Seen::default();
    request(&mut app, 0.0, 0.0, superseded.0);
    // The old date stays shown while the new one generates.
    for _ in 0..3 {
        app.update();
        assert_eq!(active(&app).grid.spec.snapshot, shown);
    }
    request(&mut app, 0.0, 0.0, wanted.0);
    let deadline = Instant::now() + REGION_TIMEOUT;
    while active(&app).grid.spec.snapshot != wanted {
        app.update();
        assert!(
            [shown, wanted].contains(&active(&app).grid.spec.snapshot),
            "{:?} shown",
            active(&app).grid.spec.snapshot
        );
        assert!(Instant::now() < deadline, "3410 BCE never shown");
        std::thread::sleep(Duration::from_millis(1));
    }
    settle(&mut app, 200);
    let seen = app.world().resource::<Seen>();
    assert_eq!(seen.changed.len(), 1, "{:?}", seen.changed);
    assert_eq!((seen.changed[0].from, seen.changed[0].to), (shown, wanted));
    assert!(
        seen.generated.iter().all(|g| g.spec.snapshot == wanted),
        "{:?}",
        seen.generated
    );
    assert!(seen.entered.is_empty());
    assert_eq!(active(&app).grid.spec.snapshot, wanted);
}

/// A region at the snapshot just left (the bench's Beringia → Rockies pan, both 21 ka) takes its
/// frames from the frame cache: `RegionGenerated::frames_fetched` is 0.
#[test]
fn a_same_snapshot_entry_fetches_no_frames() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 21.0e3);
    run_until(&mut app, RegionState::InRegion);
    let first = generated(&app);
    assert!(first.frames_fetched > 0, "{first:?}");
    app.world_mut().write_message(RegionLeaveRequested);
    app.update();
    app.update();
    app.world_mut().resource_mut::<Seen>().generated.clear();
    app.world_mut().resource_mut::<Seen>().states.clear();
    request(&mut app, 2.0, 3.0, 21.0e3);
    run_until(&mut app, RegionState::InRegion);
    assert_eq!(generated(&app).frames_fetched, 0);
}

#[test]
fn repeated_requests_reuse_decoded_frames() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    let frame = app
        .world()
        .resource::<GlobeData>()
        .frame_path(0)
        .to_string();
    app.world_mut().resource_mut::<Seen>().states.clear();
    request(&mut app, 0.5, 0.5, 0.0);
    let deadline = Instant::now() + REGION_TIMEOUT;
    loop {
        app.update();
        let server = app.world().resource::<AssetServer>();
        assert!(
            server.get_handle::<CpuGrid>(frame.clone()).is_none(),
            "{frame} was loaded again"
        );
        let seen = app.world().resource::<Seen>();
        if state(&app) == RegionState::InRegion && seen.states.contains(&RegionState::Generating) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the second region never finished"
        );
    }
    assert_eq!(app.world().resource::<Seen>().generated.len(), 2);
}

#[test]
fn a_new_snapshot_replaces_the_region() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    app.world_mut().resource_mut::<Seen>().states.clear();
    request(&mut app, 0.0, 0.0, 100.0e6);
    run_until(&mut app, RegionState::InRegion);
    let seen = app.world().resource::<Seen>();
    assert_eq!(seen.generated.len(), 2);
    assert_eq!(seen.entered.len(), 1);
    assert_eq!(seen.changed.len(), 1);
    assert_eq!(seen.changed[0].from, YearsBp(0.0));
    assert_eq!(seen.changed[0].to, YearsBp(100.0e6));
    assert_eq!(active(&app).grid.spec.snapshot, YearsBp(100.0e6));
}

/// Fix round 1, critical 1: `[` then `]` while the first region is still generating. The
/// second request is back at the snapshot already shown, so the job sends `RegionEntered`, not
/// `RegionSnapshotChanged` (Task 5's semantics). Navigation must still finish the fade and fly
/// on at the original snapshot, never hold the haze forever.
#[test]
fn stepping_back_mid_generation_finishes_the_fade() {
    use timefly::fly_camera::{FlyCameraPlugin, FlyState};
    use timefly::navigation::{NavPhase, Navigation, RegionNavigationPlugin};
    use timefly::time::{GlobeTime, OLDER_KEY, TimePlugin, YOUNGER_KEY};

    let budgeted = RegionSettings {
        mode: GenMode::Budgeted {
            budget: Duration::from_micros(500),
        },
        ..SMALL
    };
    let mut app = region_app(&tiny_root(), budgeted);
    app.init_resource::<ButtonInput<KeyCode>>().add_plugins((
        TimePlugin,
        RegionNavigationPlugin,
        FlyCameraPlugin,
    ));
    let phase = |app: &App| app.world().resource::<Navigation>().phase;
    let press = |app: &mut App, key: KeyCode| {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    };
    let run = |app: &mut App, done: &dyn Fn(&App) -> bool, what: &str| {
        let deadline = Instant::now() + REGION_TIMEOUT;
        while !done(app) {
            app.update();
            assert!(
                Instant::now() < deadline,
                "{what}: still {:?} in {:?}",
                phase(app),
                state(app)
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    };

    request(&mut app, 0.0, 0.0, 0.0);
    run(&mut app, &|a| phase(a) == NavPhase::Flying, "entering");
    // Fly 20 km east, so the carried centre is not the region's own.
    app.world_mut().resource_mut::<FlyState>().pos_m.x = 20_000.0;
    app.update();

    press(&mut app, OLDER_KEY);
    assert!(
        matches!(phase(&app), NavPhase::ChangingSnapshot { .. }),
        "{:?}",
        phase(&app)
    );
    run(
        &mut app,
        &|a| state(a) == RegionState::Generating,
        "the 100-year region starting",
    );
    press(&mut app, YOUNGER_KEY);
    assert_eq!(app.world().resource::<GlobeTime>().years(), YearsBp(0.0));
    run(
        &mut app,
        &|a| phase(a) == NavPhase::Flying,
        "back at the present",
    );
    assert_eq!(state(&app), RegionState::InRegion);
    let region = active(&app);
    assert_eq!(region.grid.spec.snapshot, YearsBp(0.0));
    // Recentred on the camera's crust position (geographic frame: the camera's direction).
    let camera_dir = RegionSpec::new(dir(0.0, 0.0), YearsBp(0.0), 0)
        .frame()
        .local_to_dir(20_000.0, 0.0);
    assert!(region.grid.spec.center.0.distance(camera_dir.0) < 1e-9);
    let fly = *app.world().resource::<FlyState>();
    assert_eq!((fly.pos_m.x, fly.pos_m.z), (0.0, 0.0));
    let seen = app.world().resource::<Seen>();
    assert!(seen.entered.len() >= 2, "{:?}", seen.entered);
}

/// M5 Task 4: the time keys step a shown region through the cultural stops between snapshots:
/// 1 ka, then 940 CE (1,086 years), then 850 CE (1,176), each regenerated at its stop.
#[test]
fn keys_step_a_region_through_the_cultural_stops() {
    use timefly::fly_camera::FlyCameraPlugin;
    use timefly::navigation::{NavPhase, Navigation, RegionNavigationPlugin};
    use timefly::time::{GlobeTime, OLDER_KEY, TimePlugin};

    let mut app = region_app(&tiny_root(), SMALL);
    app.insert_resource(GlobeTime::at(YearsBp(1.0e3)));
    app.init_resource::<ButtonInput<KeyCode>>().add_plugins((
        TimePlugin,
        RegionNavigationPlugin,
        FlyCameraPlugin,
    ));
    let phase = |app: &App| app.world().resource::<Navigation>().phase;
    let flying_at = |app: &mut App, age: YearsBp, what: &str| {
        let deadline = Instant::now() + REGION_TIMEOUT;
        while !(phase(app) == NavPhase::Flying
            && state(app) == RegionState::InRegion
            && active(app).grid.spec.snapshot == age)
        {
            app.update();
            assert!(
                Instant::now() < deadline,
                "{what}: still {:?} in {:?}",
                phase(app),
                state(app)
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    request(&mut app, 0.0, 0.0, 1.0e3);
    flying_at(&mut app, YearsBp(1.0e3), "entering at 1 ka");
    for (age, what) in [(1086.0, "940 CE"), (1176.0, "850 CE")] {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(OLDER_KEY);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(OLDER_KEY);
        keys.clear();
        assert_eq!(app.world().resource::<GlobeTime>().years(), YearsBp(age));
        flying_at(&mut app, YearsBp(age), what);
        assert_finite(&active(&app));
    }
}

#[test]
fn generates_bridge_and_deep_snapshots() {
    // 10 ka crossfades ICE-6G into the bridge frame, 30 ka is the bridge frame (modern
    // terrain carried by the plates), 100 Ma is a deep bracket still mostly that frame (ETOPO
    // weight 0.81 in the tiny timeline), and 400 Ma is mostly the 540 Ma PaleoDEM (no tiles).
    for years in [10.0e3, 30.0e3, 100.0e6, 400.0e6] {
        let mut app = region_app(&tiny_root(), SMALL);
        request(&mut app, 0.0, 0.0, years);
        run_until(&mut app, RegionState::InRegion);
        let event = generated(&app);
        assert_eq!(event.spec.snapshot, YearsBp(years));
        assert_finite(&active(&app));
        if years == 400.0e6 {
            assert_eq!(event.tiles_fetched, 0);
            assert!(!event.fallback);
        }
    }
}

#[test]
fn budgeted_generation_matches_parallel() {
    let mut grids = Vec::new();
    let mut updates = Vec::new();
    for mode in [GenMode::Parallel, GenMode::web()] {
        let mut app = region_app(&tiny_root(), RegionSettings { mode, ..SMALL });
        request(&mut app, 0.0, 0.0, 0.0);
        updates.push(run_until(&mut app, RegionState::InRegion));
        let grid = active(&app).grid;
        assert_eq!(generated(&app).prep_ms.grid_bytes, grid.bytes());
        grids.push(grid);
    }
    assert_eq!(grids[0], grids[1]);
    assert!(
        updates[1] > 3,
        "the time-boxed run should span frames ({updates:?})"
    );
}

/// A player waiting on a region is told what it is at, in order, natively and in the web's
/// slices, and nothing once it is there.
#[test]
fn a_region_in_flight_says_what_it_is_at() {
    use timefly::region::RegionDoing;
    use timefly_core::work::Step;

    #[derive(Resource, Default)]
    struct Said(Vec<timefly_core::work::Doing>);
    fn hear(doing: Res<RegionDoing>, mut said: ResMut<Said>) {
        said.0.extend(doing.0);
    }

    for mode in [GenMode::Parallel, GenMode::web()] {
        let settings = RegionSettings { mode, ..SMALL };
        let mut app = region_app_with(&tiny_root(), settings, None, |app| {
            app.init_resource::<Said>().add_systems(Last, hear);
        });
        assert_eq!(app.world().resource::<RegionDoing>().0, None);
        request(&mut app, 0.0, 0.0, 0.0);
        run_until(&mut app, RegionState::InRegion);
        app.update();
        assert_eq!(app.world().resource::<RegionDoing>().0, None);
        let said = &app.world().resource::<Said>().0;
        assert!(said.is_sorted(), "{said:?}");
        assert_eq!(said[0], Step::Maps.into());
        if mode != GenMode::Parallel {
            // Sliced over many frames, the longest step is seen counting up.
            let ground = said.iter().filter(|d| d.step == Step::Ground);
            let counts: std::collections::BTreeSet<_> = ground.map(|d| d.percent).collect();
            assert!(counts.len() > 1, "{said:?}");
        }
    }
}

/// The job applies the large budget to a time-boxed run's slices while `LargeGenBudget` says so
/// (navigation sets it during first entries and covered snapshot changes).
#[test]
fn the_large_budget_reaches_the_time_boxed_slices() {
    let tiny_budget = RegionSettings {
        mode: GenMode::Budgeted {
            budget: Duration::from_micros(200),
        },
        ..SMALL
    };
    let mut updates = Vec::new();
    for large in [false, true] {
        let mut app = region_app(&tiny_root(), tiny_budget);
        app.insert_resource(LargeGenBudget(large));
        request(&mut app, 0.0, 0.0, 0.0);
        updates.push(run_until(&mut app, RegionState::InRegion));
    }
    println!(
        "updates to generate: small budget {}, large {}",
        updates[0], updates[1]
    );
    assert!(
        updates[1] * 3 < updates[0],
        "a 12 ms slice should need far fewer frames than a 0.2 ms one: {updates:?}"
    );
}

/// The generation inputs for a present-day region at (0°, 0°), read straight from the files.
fn inputs(app: &App, spec: RegionSpec) -> GenInputs {
    inputs_with(app, spec, None)
}

/// [`inputs`] with the era's pass, and the tiles its rivers read.
fn inputs_with(app: &App, spec: RegionSpec, hydro: Option<Arc<EraHydrology>>) -> GenInputs {
    let data = app.world().resource::<GlobeData>();
    let frames: Vec<Option<Arc<Grid>>> = (0..data.timeline.frames().len())
        .map(|f| {
            let path = tiny_root().join(data.frame_path(f).path());
            Some(Arc::new(read_tfgrid(&fs::read(path).unwrap()).unwrap()))
        })
        .collect();
    let margin = hydro.as_deref().map_or(TILE_MARGIN_M, |h| {
        TILE_MARGIN_M.max(river_tile_margin_m(&h.lattice))
    });
    let needed = tiles_needed(&spec, &data.timeline, &data.crust, &frames, margin).unwrap();
    let mut tiles = TileSet::new();
    for &(r, c) in &needed {
        // The fixture holds four tiles; a wider set falls back outside them.
        let Ok(bytes) = fs::read(tiny_root().join(tile_path(r, c))) else {
            continue;
        };
        tiles.insert(r, c, read_tfgrid(&bytes).unwrap()).unwrap();
    }
    let overview = fs::read(tiny_root().join(OVERVIEW_PATH)).unwrap();
    tiles.set_overview(read_tfgrid(&overview).unwrap()).unwrap();
    GenInputs {
        spec,
        timeline: data.timeline.clone(),
        crust: data.crust.clone(),
        fallback: !tiles.missing(&needed).is_empty(),
        tiles,
        frames,
        hydro,
        climate: None,
        landuse: None,
    }
}

#[test]
fn budgeted_run_is_time_boxed() {
    let app = region_app(&tiny_root(), SMALL);
    let spec = RegionSpec {
        inner_res: 257,
        apron_res: 129,
        ..RegionSpec::new(dir(0.0, 0.0), YearsBp(0.0), 7)
    };
    let inputs = inputs(&app, spec);
    let expected = generate_parallel(&inputs).unwrap();
    let budget = Duration::from_millis(6);
    let mut run = BudgetedRun::new(inputs, budget, Duration::ZERO);
    let mut slices = Vec::new();
    let grid = loop {
        let t = Instant::now();
        let done = run.poll_slice();
        slices.push(t.elapsed());
        if let Some(result) = done {
            break result.unwrap();
        }
    };
    assert_eq!(grid, expected);
    let longest = *slices.iter().max().unwrap();
    println!("{} slices, longest {longest:?}", slices.len());
    assert!(slices.len() > 3, "{slices:?}");
    // One slice overshoots its budget by at most one prep step or one row; generous for
    // unoptimised builds.
    assert!(longest < budget + Duration::from_millis(30), "{longest:?}");
}

/// Task 6's refinement runs the same in time-boxed slices as across the pool: a region with
/// the era's rivers and lakes generates bit for bit the same grid under the web's budget.
#[test]
fn a_region_with_rivers_generates_the_same_on_the_web_budget() {
    use timefly_core::region::grid::RIVER_NONE;
    let mut app = hydro_app(&tiny_root(), None, |_| {});
    update_until(&mut app, "the 0 ka pass", |app| {
        !hydro_seen(app).finished().is_empty()
    });
    let hydro = app
        .world_mut()
        .resource_mut::<HydroCache>()
        .get(YearsBp(0.0))
        .expect("the 0 ka pass");
    let spec = RegionSpec {
        inner_res: 257,
        apron_res: 129,
        ..RegionSpec::new(dir(0.0, 0.0), YearsBp(0.0), 7)
    };
    let inputs = inputs_with(&app, spec, Some(hydro));
    let expected = generate_parallel(&inputs).unwrap();
    // Not vacuous: the region has rivers (and the refinement carved them).
    let rivers = |f: &timefly_core::region::grid::Field| {
        f.river().iter().filter(|&&r| r != RIVER_NONE).count()
    };
    let (inner, apron) = (rivers(&expected.inner), rivers(&expected.apron));
    println!("river texels: {inner} inner, {apron} apron");
    assert!(inner + apron > 0, "the test needs a region with rivers");
    let dry = generate_parallel(&inputs_with(&app, spec, None)).unwrap();
    assert_ne!(dry.inner.elevation_m(), expected.inner.elevation_m());
    let mut run = BudgetedRun::new(inputs, Duration::from_millis(6), Duration::ZERO);
    let mut slices = 0;
    let grid = loop {
        slices += 1;
        if let Some(result) = run.poll_slice() {
            break result.unwrap();
        }
    };
    assert!(slices > 3, "{slices} slices");
    assert_eq!(grid, expected);
}

/// M4 Task 3: the web's run steps the ecology post-pass in row strips after joining the rows,
/// and writes the same ecology bytes as the native run, whose assembly runs it whole; with the
/// era's rivers, so the water distances have rivers, lakes and the sea to reach.
#[test]
fn a_budgeted_region_writes_the_same_ecology_as_a_parallel_one() {
    let mut app = hydro_app(&tiny_root(), None, |_| {});
    update_until(&mut app, "the 0 ka pass", |app| {
        !hydro_seen(app).finished().is_empty()
    });
    let hydro = app
        .world_mut()
        .resource_mut::<HydroCache>()
        .get(YearsBp(0.0))
        .expect("the 0 ka pass");
    let spec = RegionSpec {
        inner_res: 257,
        apron_res: 129,
        // South of the equator, where the fixture's Köppen is Aw (monsoon savanna: rocky enough
        // for roughness), on the coast.
        ..RegionSpec::new(dir(-0.6, 1.0), YearsBp(0.0), 7)
    };
    let inputs = inputs_with(&app, spec, Some(hydro));
    let expected = generate_parallel(&inputs).unwrap();
    // Not vacuous: the pass wrote the water fade and the roughness, with water near and far. (At
    // these resolutions, 1.2 and 19 km texels, the 600 m fade mostly falls within a texel.)
    for f in [&expected.inner, &expected.apron] {
        let bytes = |k: usize| f.ecology().iter().map(move |e| e[k]);
        assert!(
            bytes(3).any(|v| v == 0) && bytes(3).any(|v| v == 255),
            "water near and far"
        );
        assert!(bytes(2).any(|v| v > 0), "some roughness");
    }
    // No riparian check: with the sea no source (ruling R3-1) this fixture has none to show (no
    // inner river; the apron's rivers lie on 19 km texels, beyond any band). The same pass writes
    // all three bytes, and strip sizes leave its riparian unchanged
    // (`strips_are_invisible_and_keep_the_continent` in timefly_core).
    let mut run = BudgetedRun::new(inputs, Duration::from_millis(6), Duration::ZERO);
    let grid = loop {
        if let Some(result) = run.poll_slice() {
            break result.unwrap();
        }
    };
    for (kind, got, want) in [
        ("inner", &grid.inner, &expected.inner),
        ("apron", &grid.apron, &expected.apron),
    ] {
        let differ = got
            .ecology()
            .iter()
            .zip(want.ecology())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(differ, 0, "{kind}: {differ} texels differ");
    }
    assert_eq!(grid, expected);
}

/// The last "region tiles ready" log line's `bytes` and `needed` fields.
fn last_tile_stats() -> (u64, u64) {
    let logs = logs();
    let lines = logs.lock().unwrap();
    let line = lines
        .iter()
        .rev()
        .find(|l| l.contains("region tiles ready"))
        .expect("a tile summary");
    let field = |name: &str| -> u64 {
        let at = line.find(&format!("{name}=")).unwrap() + name.len() + 1;
        line[at..].split(' ').next().unwrap().parse().unwrap()
    };
    (field("bytes"), field("needed"))
}

#[test]
#[ignore = "needs the real bake and tiles under assets/; prints timings for performance.md"]
fn real_region_timing() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let mut app = region_app(&root, RegionSettings::default());
    println!(
        "async compute threads: {}",
        bevy::tasks::AsyncComputeTaskPool::get().thread_num()
    );
    let sequential = GenMode::Budgeted {
        budget: Duration::from_secs(3600),
    };
    let cases: [(&str, f64, f64, f64, GenMode); 8] = [
        ("Alps 0 ka, cold", 46.5, 10.0, 0.0, GenMode::Parallel),
        ("Alps 0 ka, warm", 46.5, 10.0, 0.0, GenMode::Parallel),
        ("Alps 0 ka, warm, sequential", 46.5, 10.0, 0.0, sequential),
        ("Scandinavia 21 ka", 63.0, 15.0, 21.0e3, GenMode::Parallel),
        (
            "Alps 1 Ma (deep, ETOPO)",
            46.5,
            10.0,
            1.0e6,
            GenMode::Parallel,
        ),
        ("Alps 1 Ma, warm", 46.5, 10.0, 1.0e6, GenMode::Parallel),
        ("Alps 1 Ma, warm, sequential", 46.5, 10.0, 1.0e6, sequential),
        ("Pangaea 250 Ma", 0.0, 20.0, 250.0e6, GenMode::Parallel),
    ];
    for (name, lat, lon, years, mode) in cases {
        app.world_mut().resource_mut::<RegionSettings>().mode = mode;
        app.world_mut().resource_mut::<Seen>().generated.clear();
        request(&mut app, lat, lon, years);
        run_until(&mut app, RegionState::InRegion);
        let event = app.world().resource::<Seen>().generated[0];
        let (bytes, needed) = last_tile_stats();
        println!(
            "{name}: {} ms, needed {needed}, fetched {} tiles ({bytes} B), fallback {}",
            event.millis, event.tiles_fetched, event.fallback
        );
        if let Some(line) = logs()
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|l| l.contains("region generated"))
        {
            println!("    {line}");
        }
        if let Some(line) = logs()
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|l| l.contains("region tiles ready"))
        {
            println!("    {line}");
        }
        app.world_mut().write_message(RegionLeaveRequested);
        app.update();
    }
}

/// The Aegean at 1 Ma (the slowest bench region) through the web's time-boxed path, natively, at
/// the small and the large slice budgets: the slice counts behind the web first-entry
/// projection (slices × 16.7 ms at 60 Hz). Prints for performance.md.
#[test]
#[ignore = "needs the real bake and tiles under assets/; prints slice counts"]
fn aegean_time_boxed_slices() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let mut app = region_app(&root, RegionSettings::default());
    // Warm the tile cache and overview first, so both runs time the generation alone.
    request(&mut app, 38.0, 24.5, 1.0e6);
    run_until(&mut app, RegionState::InRegion);
    let mut counts = Vec::new();
    for budget_ms in [6.0, 12.0] {
        app.world_mut().write_message(RegionLeaveRequested);
        app.update();
        app.world_mut().resource_mut::<RegionSettings>().mode = GenMode::Budgeted {
            budget: Duration::from_secs_f64(budget_ms / 1000.0),
        };
        app.world_mut().resource_mut::<Seen>().states.clear();
        request(&mut app, 38.0, 24.5, 1.0e6);
        let updates = run_until(&mut app, RegionState::InRegion);
        let line = logs()
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|l| l.contains("time-boxed slices"))
            .cloned()
            .expect("a time-boxed run");
        println!("{budget_ms} ms slices: {updates} updates; {line}");
        counts.push(updates);
    }
    println!(
        "projected wall time at 60 Hz: {:.1} s (6 ms), {:.1} s (12 ms)",
        counts[0] as f64 * 16.7e-3,
        counts[1] as f64 * 16.7e-3
    );
}

// ---------------------------------------------------------------------------------------------
// Task 8: preloading a neighbour

#[test]
fn a_neighbour_generates_without_replacing_the_active_region() {
    let mut app = app_in_region(SMALL);
    let before = active(&app);
    neighbour(&mut app, 0.0, 0.3);
    run_until_pending(&mut app);
    // The region is untouched: same grid, same state, never `Generating`, no `RegionEntered`.
    assert!(Arc::ptr_eq(&active(&app).grid, &before.grid));
    assert_eq!(state(&app), RegionState::InRegion);
    assert_eq!(
        app.world().resource::<Seen>().states,
        vec![RegionState::InRegion]
    );
    assert_eq!(app.world().resource::<Seen>().entered.len(), 1);
    let ready = pending(&app).unwrap();
    assert_eq!(
        app.world()
            .resource::<timefly::region::RegionProvenance>()
            .spec,
        before.grid.spec
    );
    assert_eq!(
        app.world()
            .resource::<PendingRegion>()
            .provenance
            .as_ref()
            .unwrap()
            .spec,
        ready.grid.spec
    );
    assert!(centred(&ready, 0.0, 0.3));
    assert!(!centred(&before, 0.0, 0.3));

    app.world_mut().write_message(RegionSwapRequested);
    app.update();
    assert_eq!(
        app.world()
            .resource::<timefly::region::RegionProvenance>()
            .spec,
        ready.grid.spec
    );
    // The promote happens in the frame the message is read.
    assert!(centred(&active(&app), 0.0, 0.3));
    assert!(pending(&app).is_none());
    assert_eq!(state(&app), RegionState::InRegion);
    let seen = app.world().resource::<Seen>();
    assert_eq!(seen.entered.len(), 2);
    assert_eq!(seen.entered[1].spec, ready.grid.spec);
    assert!(seen.changed.is_empty());
}

#[test]
fn neighbour_requests_and_swaps_preserve_the_active_region() {
    let mut app = app_in_region(SMALL);
    let original = active(&app);
    app.world_mut().write_message(RegionSwapRequested);
    app.update();
    assert!(Arc::ptr_eq(&active(&app).grid, &original.grid));
    neighbour(&mut app, 0.0, 0.3);
    run_until_pending(&mut app);
    neighbour(&mut app, 0.0, 0.6);
    app.update();
    run_until_pending(&mut app);
    assert!(centred(&pending(&app).unwrap(), 0.0, 0.6));
    request(&mut app, 0.0, 0.2, 0.0);
    neighbour(&mut app, 0.0, 0.8);
    app.update();
    let deadline = Instant::now() + REGION_TIMEOUT;
    while !app
        .world()
        .get_resource::<ActiveRegion>()
        .is_some_and(|r| centred(r, 0.0, 0.2))
    {
        app.update();
        assert!(Instant::now() < deadline, "enter request did not win");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(pending(&app).is_none());
}

#[test]
fn cancelling_a_preload_keeps_the_region() {
    // One slice a frame: the job moves only with updates. With `SMALL`'s pool the 129² neighbour,
    // its tiles cached, is spawned in the first update and polled in the second, so on a busy
    // machine it finished between them and landed before the cancel (a flake in full-suite runs).
    let mut app = app_in_region(ONE_SLICE_A_FRAME);
    let before = active(&app);
    neighbour(&mut app, 0.0, 0.3);
    app.update();
    // The busy machine: wall time passes between the two frames. With the pool this fails.
    std::thread::sleep(Duration::from_millis(300));
    app.update();
    assert!(
        pending(&app).is_none(),
        "the neighbour must still be in flight when it is cancelled"
    );
    app.world_mut().write_message(RegionPreloadCancelRequested);
    settle(&mut app, 500);
    assert!(pending(&app).is_none(), "a cancelled job must not land");
    assert_eq!(app.world().resource::<Seen>().generated.len(), 1);
    assert!(Arc::ptr_eq(&active(&app).grid, &before.grid));
    assert_eq!(state(&app), RegionState::InRegion);

    // A cancel after the neighbour is ready drops it too: it is never promoted later.
    neighbour(&mut app, 0.0, 0.3);
    run_until_pending(&mut app);
    let weak = Arc::downgrade(&pending(&app).unwrap().grid);
    app.world_mut().write_message(RegionPreloadCancelRequested);
    app.update();
    assert!(pending(&app).is_none());
    assert!(weak.upgrade().is_none(), "the cancelled grid leaked");
    app.world_mut().write_message(RegionSwapRequested);
    app.update();
    assert!(Arc::ptr_eq(&active(&app).grid, &before.grid));
}

#[test]
fn a_preload_that_times_out_reports_failure() {
    let (mut app, stalls) = stalling_region_app(&tiny_root(), SMALL);
    stalls.lock().unwrap().push(tile_path(18, 36).into());
    one_second_per_update(&mut app);
    // The active region itself falls back on the stalled tile, after its own timeout.
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    let before = active(&app);
    app.world_mut().resource_mut::<Seen>().states.clear();

    neighbour(&mut app, 0.0, 0.3);
    let deadline = Instant::now() + REGION_TIMEOUT;
    while app.world().resource::<Seen>().failed.is_empty() {
        app.update();
        assert!(Instant::now() < deadline, "no failure reported");
        std::thread::sleep(Duration::from_millis(1));
    }
    let seen = app.world().resource::<Seen>();
    assert_eq!(seen.failed.len(), 1);
    assert!(
        matches!(&seen.failed[0].reason, RegionJobError::TileTimedOut { path, .. } if path.ends_with(&tile_path(18, 36))),
        "{:?}",
        seen.failed
    );
    assert_eq!(seen.generated.len(), 1, "only the active region");
    assert!(pending(&app).is_none());
    assert!(Arc::ptr_eq(&active(&app).grid, &before.grid));
    assert_eq!(state(&app), RegionState::InRegion);
    assert_eq!(
        app.world().resource::<Seen>().states,
        vec![RegionState::InRegion]
    );
    let warnings = warnings_naming("preload");
    assert!(
        warnings.iter().any(|w| w.contains("timed out")),
        "{warnings:?}"
    );
}

#[test]
fn a_hop_holds_two_grids_at_most() {
    let mut app = app_in_region(SMALL);
    let old = Arc::downgrade(&active(&app).grid);
    neighbour(&mut app, 0.0, 0.3);
    run_until_pending(&mut app);
    let new = Arc::downgrade(&pending(&app).unwrap().grid);
    // Two grids live: the active one and the neighbour.
    assert_eq!(old.strong_count(), 1);
    assert_eq!(new.strong_count(), 1);
    app.world_mut().write_message(RegionSwapRequested);
    app.update();
    app.update();
    assert!(pending(&app).is_none());
    assert!(old.upgrade().is_none(), "the old grid is still held");
    assert_eq!(new.strong_count(), 1, "the new grid is the active region's");
    assert_eq!(Arc::as_ptr(&active(&app).grid), new.as_ptr());
}

#[test]
fn leaving_drops_a_neighbour_in_flight_and_a_ready_one() {
    // In flight.
    let mut app = app_in_region(SMALL);
    neighbour(&mut app, 0.0, 0.3);
    app.update();
    app.world_mut().write_message(RegionLeaveRequested);
    settle(&mut app, 500);
    assert_eq!(state(&app), RegionState::Globe);
    assert!(pending(&app).is_none(), "a stale neighbour landed");
    assert_eq!(app.world().resource::<Seen>().generated.len(), 1);

    // Ready.
    let mut app = app_in_region(SMALL);
    neighbour(&mut app, 0.0, 0.3);
    run_until_pending(&mut app);
    let weak = Arc::downgrade(&pending(&app).unwrap().grid);
    app.world_mut().write_message(RegionLeaveRequested);
    app.update();
    app.update();
    assert!(pending(&app).is_none());
    assert!(weak.upgrade().is_none(), "the neighbour's grid leaked");
    // A swap after leaving has nothing to promote.
    app.world_mut().write_message(RegionSwapRequested);
    app.update();
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert_eq!(state(&app), RegionState::Globe);
}

/// The concurrency rule: a neighbour request is ignored while an enter or snapshot job runs.
#[test]
fn a_neighbour_is_ignored_while_an_enter_job_runs() {
    let mut app = region_app(&tiny_root(), SMALL);
    request(&mut app, 0.0, 0.0, 0.0);
    app.update();
    app.update();
    assert_eq!(state(&app), RegionState::Generating);
    neighbour(&mut app, 0.0, 0.3);
    run_until(&mut app, RegionState::InRegion);
    settle(&mut app, 500);
    assert!(pending(&app).is_none());
    assert_eq!(app.world().resource::<Seen>().generated.len(), 1);
    assert!(centred(&active(&app), 0.0, 0.0));

    // And while a snapshot change runs.
    app.world_mut().resource_mut::<Seen>().states.clear();
    request_for(&mut app, RequestPurpose::Snapshot, 0.0, 0.0, 100.0e6);
    app.update();
    app.update();
    assert_eq!(state(&app), RegionState::Generating);
    neighbour(&mut app, 0.0, 0.3);
    run_until(&mut app, RegionState::InRegion);
    settle(&mut app, 500);
    assert!(pending(&app).is_none());
    assert_eq!(app.world().resource::<Seen>().generated.len(), 2);
}

/// The concurrency rule: a newer neighbour request cancels an older one.
#[test]
fn a_newer_neighbour_cancels_an_older_one() {
    let slow = RegionSettings {
        mode: GenMode::Budgeted {
            budget: Duration::from_micros(200),
        },
        ..SMALL
    };
    let mut app = app_in_region(slow);
    neighbour(&mut app, 0.0, 0.3);
    app.update();
    neighbour(&mut app, 0.3, 0.0);
    run_until_pending(&mut app);
    settle(&mut app, 300);
    assert!(centred(&pending(&app).unwrap(), 0.3, 0.0));
    // The active region and the newer neighbour only: the older one never landed.
    assert_eq!(app.world().resource::<Seen>().generated.len(), 2);
}

/// A new enter or snapshot request invalidates a ready neighbour (it may be at another
/// snapshot), so a later swap cannot promote it.
#[test]
fn a_snapshot_request_drops_the_ready_neighbour() {
    let mut app = app_in_region(SMALL);
    neighbour(&mut app, 0.0, 0.3);
    run_until_pending(&mut app);
    request_for(&mut app, RequestPurpose::Snapshot, 0.0, 0.0, 100.0e6);
    app.update();
    assert!(pending(&app).is_none());
    run_until(&mut app, RegionState::InRegion);
    app.world_mut().write_message(RegionSwapRequested);
    app.update();
    assert_eq!(active(&app).grid.spec.snapshot, YearsBp(100.0e6));
    assert!(centred(&active(&app), 0.0, 0.0));
}

// ---------------------------------------------------------------------------------------------
// Task 9: a hop never waits on a neighbour request that gets no answer

/// A neighbour request the job will not take (no region to be a neighbour of, an enter or
/// snapshot job running, or another request winning the same frame) answers with
/// `RegionPreloadFailed`, so whoever asked never waits for "ready or failed" in vain.
#[test]
fn an_ignored_neighbour_reports_failure() {
    let failures = |app: &App| app.world().resource::<Seen>().failed.len();
    // No active region.
    let mut app = region_app(&tiny_root(), SMALL);
    neighbour(&mut app, 0.0, 0.3);
    app.update();
    assert_eq!(failures(&app), 1);
    assert!(pending(&app).is_none());

    // While an enter job runs.
    request(&mut app, 0.0, 0.0, 0.0);
    app.update();
    app.update();
    assert_eq!(state(&app), RegionState::Generating);
    neighbour(&mut app, 0.0, 0.3);
    app.update();
    assert_eq!(failures(&app), 2);
    run_until(&mut app, RegionState::InRegion);
    assert!(pending(&app).is_none());

    // In the same frame as a snapshot request, which wins.
    neighbour(&mut app, 0.0, 0.3);
    request_for(&mut app, RequestPurpose::Snapshot, 0.0, 0.0, 100.0e6);
    app.update();
    assert_eq!(failures(&app), 3);
    run_until(&mut app, RegionState::InRegion);
    settle(&mut app, 300);
    assert!(pending(&app).is_none());
    assert_eq!(
        failures(&app),
        3,
        "{:?}",
        app.world().resource::<Seen>().failed
    );
    let reasons: Vec<_> = app
        .world()
        .resource::<Seen>()
        .failed
        .iter()
        .map(|f| f.reason.clone())
        .collect();
    assert!(
        matches!(
            reasons.as_slice(),
            [
                RegionJobError::NoActiveRegion,
                RegionJobError::Busy,
                RegionJobError::Superseded
            ]
        ),
        "{reasons:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Neighbours made early and kept on the worker's disk

mod early {
    use std::cell::RefCell;
    use std::rc::Rc;

    use bevy::ecs::schedule::SingleThreadedExecutor;

    use super::hops::{enter, fly_east, navigation_app, phase};
    use super::*;
    use timefly::fly_camera::FlyState;
    use timefly::navigation::NavPhase;
    use timefly::region::early::{FlightOutlook, KeptRegions};
    use timefly::region::region_job_progress;
    use timefly::region::worker::{Incoming, Link, Port, install, uninstall};
    use timefly_core::flight::hop::{Crossing, EDGE_M, MadeRegions, neighbour_centre};
    use timefly_worker::{Disk, Engine, MemoryDisk};

    /// The worker in this thread: it takes messages at once and works when it is asked for its
    /// replies, unless it is held.
    struct Worker {
        engine: Engine,
        replies: Vec<Vec<u8>>,
        held: bool,
    }

    /// What it has on disk, to look at.
    struct Shared(Rc<RefCell<MemoryDisk>>);

    impl Disk for Shared {
        fn slots(&self) -> usize {
            self.0.borrow().slots()
        }
        fn write(&mut self, slot: usize, bytes: &[u8]) -> bool {
            self.0.borrow_mut().write(slot, bytes)
        }
        fn write_at(&mut self, slot: usize, offset: usize, bytes: &[u8]) -> bool {
            self.0.borrow_mut().write_at(slot, offset, bytes)
        }
        fn read(&mut self, slot: usize, len: usize) -> Option<Vec<u8>> {
            self.0.borrow_mut().read(slot, len)
        }
        fn clear(&mut self, slot: usize) {
            self.0.borrow_mut().clear(slot);
        }
    }

    struct WorkerPort(Rc<RefCell<Worker>>);

    impl Port for WorkerPort {
        fn post(&mut self, bytes: Vec<u8>) {
            let mut w = self.0.borrow_mut();
            let replies = w.engine.receive(&bytes);
            w.replies.extend(replies);
        }
        fn take(&mut self) -> Vec<Incoming> {
            let mut w = self.0.borrow_mut();
            if !w.held {
                let replies = w.engine.run_all();
                w.replies.extend(replies);
            }
            std::mem::take(&mut w.replies)
                .into_iter()
                .map(Incoming::Message)
                .collect()
        }
    }

    #[derive(Clone)]
    struct Rig {
        worker: Rc<RefCell<Worker>>,
        disk: Rc<RefCell<MemoryDisk>>,
    }

    impl Rig {
        /// Gives the app's thread a worker with room for `slots` regions.
        fn install(app: &mut App, slots: usize) -> Rig {
            // Its link is this thread's, so every system runs here, as on the web.
            for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
                schedule.set_executor(SingleThreadedExecutor::new());
            }
            let globe = app.world().resource::<GlobeData>();
            let root = tiny_root().join("data/globe");
            let setup = timefly_worldgen::remote::setup_bytes(
                globe.timeline.frames(),
                globe.timeline.sea_level_knots(),
                &fs::read(root.join("plates.tfplates")).unwrap(),
                &fs::read(root.join("rotations.tfrot")).unwrap(),
                std::iter::empty(),
            );
            let disk = Rc::new(RefCell::new(MemoryDisk::new(slots)));
            let mut engine = Engine::new();
            let shelf = engine.open_shelf(Box::new(Shared(disk.clone())));
            let worker = Rc::new(RefCell::new(Worker {
                engine,
                replies: Vec::new(),
                held: false,
            }));
            let link = Link::new(Box::new(WorkerPort(worker.clone())), setup);
            worker.borrow_mut().replies.push(shelf);
            install(link);
            Rig { worker, disk }
        }

        fn on_disk(&self) -> usize {
            let disk = self.disk.borrow();
            disk.slots.iter().filter(|s| !s.is_empty()).count()
        }

        fn hold(&self, held: bool) {
            self.worker.borrow_mut().held = held;
        }
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            uninstall();
        }
    }

    fn kept(app: &App) -> usize {
        app.world().resource::<KeptRegions>().len()
    }

    /// The fixed neighbour a fly in the middle of `region` heading along `heading` hops to.
    fn ahead(region: &ActiveRegion, heading: Vec2) -> RenderDir {
        let crossing = Crossing::ahead(Vec2::ZERO, heading);
        neighbour_centre(&region.frame, crossing, &MadeRegions::default())
    }

    fn ask(app: &mut App, centre: RenderDir) {
        app.world_mut().write_message(RegionRequested {
            era_dir: centre,
            snapshot: YearsBp(0.0),
            purpose: RequestPurpose::Neighbour,
        });
    }

    fn stage(app: &App) -> Option<&'static str> {
        region_job_progress(app.world()).map(|(_, stage)| stage)
    }

    /// In the region at (0°, 0°), made by a worker, its fly heading east from the middle.
    fn app_with_worker(slots: usize) -> (App, Rig) {
        let mut app = region_app(&tiny_root(), SMALL);
        let rig = Rig::install(&mut app, slots);
        app.update();
        request(&mut app, 0.0, 0.0, 0.0);
        run_until(&mut app, RegionState::InRegion);
        app.insert_resource(FlightOutlook(Some((Vec2::ZERO, Vec2::X))));
        (app, rig)
    }

    #[test]
    fn the_neighbours_are_made_early_and_a_hop_reads_one_from_disk() {
        let (mut app, rig) = app_with_worker(4);
        assert_eq!(kept(&app), 1, "the region shown");
        update_until(&mut app, "three neighbours", |a| kept(a) == 4);
        settle(&mut app, 50);
        assert_eq!((kept(&app), stage(&app)), (4, None), "no room for more");
        assert_eq!(rig.on_disk(), 4);
        // No one was told of them, and nothing changed on screen.
        assert_eq!(app.world().resource::<Seen>().generated.len(), 1);
        assert!(pending(&app).is_none());

        // The hop's own request: the region comes from disk, as the page would have made it.
        let before = active(&app);
        let east = ahead(&before, Vec2::X);
        let made = rig.worker.borrow().engine.finished();
        ask(&mut app, east);
        run_until_pending(&mut app);
        assert_eq!(rig.worker.borrow().engine.finished(), made);
        let ready = pending(&app).unwrap();
        let expected = generate_parallel(&inputs(&app, ready.grid.spec)).unwrap();
        assert_eq!(ready.grid.inner.elevation_m(), expected.inner.elevation_m());
        app.world_mut().write_message(RegionSwapRequested);
        app.update();
        assert!(active(&app).grid.spec.center.0.dot(east.0) > 1.0 - 1e-12);

        // The region just left waits there too.
        ask(&mut app, before.grid.spec.center);
        run_until_pending(&mut app);
        assert_eq!(pending(&app).unwrap().grid.spec, before.grid.spec);
        assert!(app.world().resource::<Seen>().failed.is_empty());
    }

    #[test]
    fn a_hop_takes_over_the_neighbour_being_made_and_leaves_it_to_finish() {
        let (mut app, rig) = app_with_worker(4);
        rig.hold(true);
        let at_work = |a: &App| stage(a) == Some("early/running");
        update_until(&mut app, "the first neighbour", at_work);
        let region = active(&app);
        // A hop has begun: nothing else is begun meanwhile.
        app.insert_resource(FlightOutlook(None));
        ask(&mut app, ahead(&region, Vec2::X));
        app.update();
        assert_eq!(stage(&app), Some("neighbour/running"));
        // Turned back: it goes on, unasked for.
        app.world_mut().write_message(RegionPreloadCancelRequested);
        app.update();
        assert_eq!(stage(&app), Some("early/running"));
        ask(&mut app, ahead(&region, Vec2::X));
        app.update();
        rig.hold(false);
        run_until_pending(&mut app);
        assert_eq!(rig.worker.borrow().engine.finished(), 2);
        assert_eq!(kept(&app), 2);

        // Dropped once ready, it is still on disk.
        app.world_mut().write_message(RegionPreloadCancelRequested);
        app.update();
        assert!(pending(&app).is_none());
        assert_eq!(kept(&app), 2);

        // A hop to a place not begun goes first, and what gave way is made after all.
        rig.hold(true);
        app.insert_resource(FlightOutlook(Some((Vec2::ZERO, Vec2::X))));
        update_until(&mut app, "the next neighbour", at_work);
        ask(&mut app, ahead(&region, Vec2::NEG_X));
        app.update();
        assert!(stage(&app).is_some_and(|s| s.starts_with("neighbour/")));
        rig.hold(false);
        run_until_pending(&mut app);
        app.world_mut().write_message(RegionPreloadCancelRequested);
        update_until(&mut app, "the rest", |a| kept(a) == 4);
    }

    #[test]
    fn the_kept_regions_go_with_the_place_and_the_time() {
        let (mut app, rig) = app_with_worker(4);
        for go in 0..3 {
            update_until(&mut app, "the neighbours", |a| kept(a) == 4);
            app.insert_resource(FlightOutlook(None));
            match go {
                0 => request_for(&mut app, RequestPurpose::Snapshot, 0.0, 0.0, 21_000.0),
                1 => request(&mut app, 0.0, 0.3, 0.0),
                _ => {
                    app.world_mut().write_message(RegionLeaveRequested);
                    settle(&mut app, 50);
                    assert_eq!((kept(&app), rig.on_disk()), (0, 0));
                    return;
                }
            }
            let generated = app.world().resource::<Seen>().generated.len();
            update_until(&mut app, "the next region", |a| {
                a.world().resource::<Seen>().generated.len() > generated
            });
            settle(&mut app, 50);
            assert_eq!((kept(&app), rig.on_disk()), (1, 1), "the region shown");
            app.insert_resource(FlightOutlook(Some((Vec2::ZERO, Vec2::X))));
        }
    }

    #[test]
    fn a_region_gone_from_disk_is_made_again() {
        let (mut app, rig) = app_with_worker(2);
        update_until(&mut app, "the neighbour ahead", |a| kept(a) == 2);
        for slot in &mut rig.disk.borrow_mut().slots {
            slot.clear();
        }
        let east = ahead(&active(&app), Vec2::X);
        ask(&mut app, east);
        run_until_pending(&mut app);
        assert!(pending(&app).unwrap().grid.spec.center.0.dot(east.0) > 1.0 - 1e-12);
        assert_eq!(rig.worker.borrow().engine.finished(), 3);
        assert!(app.world().resource::<Seen>().failed.is_empty());
    }

    #[test]
    fn without_room_on_disk_nothing_is_made_early() {
        let (mut app, rig) = app_with_worker(0);
        settle(&mut app, 100);
        assert_eq!((kept(&app), stage(&app)), (0, None));
        assert_eq!(rig.worker.borrow().engine.finished(), 1);
        neighbour(&mut app, 0.0, 0.3);
        run_until_pending(&mut app);
    }

    /// The whole way through navigation: the hop east goes to the neighbour made while the fly was
    /// still in the middle, and the hop back to the very region it left.
    #[test]
    fn a_hop_there_and_back_waits_for_nothing() {
        let step = Duration::from_millis(50);
        let mut app = navigation_app(None, 0.0, step, |_| {});
        let _rig = Rig::install(&mut app, 7);
        enter(&mut app, 0.0);
        update_until(&mut app, "the neighbours", |a| {
            kept(a) == 7 && stage(a).is_none()
        });
        let before = active(&app);
        let swapped = |a: &App| matches!(phase(a), NavPhase::Hopping { swapped: true, .. });
        // All that is asked of the worker from here on is what it has.
        let kept_now = |a: &App| a.world().resource::<KeptRegions>().specs();
        let made = kept_now(&app);
        fly_east(&mut app, 10_000.0, step, swapped);
        assert!(made.contains(&active(&app).grid.spec));
        update_until(&mut app, "the clear sky", |a| phase(a) == NavPhase::Flying);
        {
            let mut fly = app.world_mut().resource_mut::<FlyState>();
            // Back the way it came, north or south of this region's middle as it may be.
            fly.pos_m.x = f64::from(25_000.0 - EDGE_M);
            fly.yaw = std::f32::consts::FRAC_PI_2;
        }
        assert!(kept_now(&app).contains(&before.grid.spec));
        app.update();
        let deadline = Instant::now() + REGION_TIMEOUT;
        while !swapped(&app) {
            let share = phase(&app).fly_controls().map_or(0.0, |c| c.horizontal);
            let dx = f64::from(10_000.0 * share * step.as_secs_f32());
            app.world_mut().resource_mut::<FlyState>().pos_m.x -= dx;
            app.update();
            assert!(Instant::now() < deadline, "still {:?}", phase(&app));
        }
        assert_eq!(active(&app).grid.spec, before.grid.spec);
        assert!(app.world().resource::<Seen>().failed.is_empty());
    }
}

// ---------------------------------------------------------------------------------------------
// Task 9, fix round 1: hops through the real region job

mod hops {
    use super::*;
    use timefly::fly_camera::FlyState;
    use timefly::navigation::{NavPhase, Navigation, RegionNavigationPlugin};
    use timefly::time::{GlobeTime, TimePlugin};
    use timefly_core::flight::hop::EDGE_M;

    /// Navigation over the tiny bake, in the region at (0°, 0°) at `years`, flying (the fly's
    /// pose is scripted, as the bench writes it), `step` a frame.
    fn hop_app(stalls: Option<Stalls>, years: f64, step: Duration) -> App {
        hop_app_with(stalls, years, step, |_| {})
    }

    /// [`hop_app`], with `more` plugins (added after navigation, before the first update).
    pub(super) fn hop_app_with(
        stalls: Option<Stalls>,
        years: f64,
        step: Duration,
        more: impl FnOnce(&mut App),
    ) -> App {
        let mut app = navigation_app(stalls, years, step, more);
        enter(&mut app, years);
        app
    }

    /// Navigation over the tiny bake, still at the globe.
    pub(super) fn navigation_app(
        stalls: Option<Stalls>,
        years: f64,
        step: Duration,
        more: impl FnOnce(&mut App),
    ) -> App {
        let mut app = region_app_with(&tiny_root(), SMALL, stalls, |app| {
            app.init_resource::<ButtonInput<KeyCode>>()
                .add_plugins((TimePlugin, RegionNavigationPlugin));
            more(app);
        });
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
        app.insert_resource(GlobeTime::at(YearsBp(years)));
        app
    }

    /// Flies in the region at (0°, 0°).
    pub(super) fn enter(app: &mut App, years: f64) {
        request(app, 0.0, 0.0, years);
        let deadline = Instant::now() + REGION_TIMEOUT * 2;
        while phase(app) != NavPhase::Flying {
            app.update();
            assert!(Instant::now() < deadline, "never flying: {:?}", phase(app));
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub(super) fn phase(app: &App) -> NavPhase {
        app.world().resource::<Navigation>().phase
    }

    /// Flies the fly east from 25 km short of the edge at `speed` (at its controls' share of
    /// it, as the fly camera would), until `done`.
    pub(super) fn fly_east(app: &mut App, speed: f32, step: Duration, done: impl Fn(&App) -> bool) {
        {
            let mut fly = app.world_mut().resource_mut::<FlyState>();
            fly.pos_m = bevy::math::DVec3::new(f64::from(EDGE_M - 25_000.0), 3_000.0, 0.0);
            fly.yaw = -std::f32::consts::FRAC_PI_2;
        }
        app.update();
        let deadline = Instant::now() + REGION_TIMEOUT * 2;
        while !done(app) {
            let share = phase(app).fly_controls().map_or(0.0, |c| c.horizontal);
            let dx = speed * share * step.as_secs_f32();
            app.world_mut().resource_mut::<FlyState>().pos_m.x += f64::from(dx);
            app.update();
            assert!(Instant::now() < deadline, "still {:?}", phase(app));
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// At a deep era the neighbour is an era-frame direction like the region's own: no crust
    /// position is resolved for it, so it generates and the hop swaps there as at the present
    /// (missing crust cannot fail a hop; spec §5.2, era-fixed points stay explorable).
    #[test]
    fn a_deep_era_hop_swaps_without_resolving_crust() {
        let step = Duration::from_millis(50);
        let mut app = hop_app(None, 100.0e6, step);
        let before = active(&app);
        fly_east(&mut app, 10_000.0, step, |a| {
            matches!(phase(a), NavPhase::Hopping { swapped: true, .. })
        });
        assert_eq!(
            app.world().resource::<timefly::cloud::CloudDensity>().0,
            1.0
        );
        let after = active(&app);
        assert_eq!(after.grid.spec.snapshot, YearsBp(100.0e6));
        let (x, z) = before.frame.dir_to_local(after.frame.center).unwrap();
        assert!(
            (x - 250_000.0).abs() < 5_000.0 && z.abs() < 5_000.0,
            "({x}, {z})"
        );
        assert!(app.world().resource::<Seen>().failed.is_empty());
    }

    /// A neighbour the real job fails (its tile load stalls past the timeout) turns the fly round
    /// 10 km inside the edge under the opaque cloud; the region stays.
    #[test]
    fn a_hop_whose_neighbour_times_out_turns_back() {
        let stalls = Stalls::default();
        stalls.lock().unwrap().push(tile_path(18, 36).into());
        let step = Duration::from_secs(1);
        let mut app = hop_app(Some(stalls), 0.0, step);
        let before = active(&app);
        fly_east(&mut app, 10_000.0, step, |a| {
            matches!(
                phase(a),
                NavPhase::Hopping {
                    turned_back: true,
                    ..
                }
            )
        });
        assert_eq!(
            app.world().resource::<timefly::cloud::CloudDensity>().0,
            1.0
        );
        let seen = app.world().resource::<Seen>();
        assert_eq!(seen.failed.len(), 1, "{:?}", seen.failed);
        assert!(
            matches!(&seen.failed[0].reason, RegionJobError::TileTimedOut { path, .. } if path.ends_with(&tile_path(18, 36))),
            "{:?}",
            seen.failed
        );
        assert!(Arc::ptr_eq(&active(&app).grid, &before.grid));
        let fly = *app.world().resource::<FlyState>();
        assert_eq!(fly.pos_m.x, f64::from(EDGE_M - 10_000.0));
        assert!(
            (fly.yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-5,
            "{}",
            fly.yaw
        );
        assert_eq!(state(&app), RegionState::InRegion);
    }
}

// ---------------------------------------------------------------------------------------------
// Rivers and lakes, Task 4: the continental pass in the shell

/// Lattices small enough for a test: 6 × 16² nodes in recent eras, 6 × 8² in deep ones.
const HYDRO_SIZES: LatticeSizes = LatticeSizes {
    recent_n: 16,
    deep_n: 8,
};

/// The pass's messages and the regions generated, in the order they were sent.
#[derive(Clone, Debug)]
enum HydroEvent {
    Requested(HydroRequested),
    Finished(HydroPassFinished),
    Failed(HydroPassFailed),
    Generated(RegionGenerated),
}

#[derive(Resource, Default)]
struct HydroSeen(Vec<HydroEvent>);

impl HydroSeen {
    fn requested(&self) -> Vec<HydroRequested> {
        self.0
            .iter()
            .filter_map(|e| match e {
                HydroEvent::Requested(r) => Some(*r),
                _ => None,
            })
            .collect()
    }

    fn finished(&self) -> Vec<HydroPassFinished> {
        self.0
            .iter()
            .filter_map(|e| match e {
                HydroEvent::Finished(f) => Some(*f),
                _ => None,
            })
            .collect()
    }

    fn generated(&self) -> Vec<RegionGenerated> {
        self.0
            .iter()
            .filter_map(|e| match e {
                HydroEvent::Generated(g) => Some(*g),
                _ => None,
            })
            .collect()
    }

    fn position(&self, f: impl Fn(&HydroEvent) -> bool) -> Option<usize> {
        self.0.iter().position(f)
    }
}

/// Read in `Last` (`MinimalPlugins` swaps message buffers only after a fixed update).
fn record_hydro(
    mut seen: ResMut<HydroSeen>,
    mut requested: MessageReader<HydroRequested>,
    mut finished: MessageReader<HydroPassFinished>,
    mut failed: MessageReader<HydroPassFailed>,
    mut generated: MessageReader<RegionGenerated>,
) {
    seen.0
        .extend(requested.read().map(|r| HydroEvent::Requested(*r)));
    seen.0
        .extend(failed.read().map(|f| HydroEvent::Failed(f.clone())));
    seen.0
        .extend(finished.read().map(|f| HydroEvent::Finished(*f)));
    seen.0
        .extend(generated.read().map(|g| HydroEvent::Generated(*g)));
}

/// Adds the pass at the test sizes, globe time and the recorder.
fn add_hydro(app: &mut App, enabled: bool) {
    add_hydro_sized(app, enabled, HYDRO_SIZES);
}

fn add_hydro_sized(app: &mut App, enabled: bool, sizes: LatticeSizes) {
    use timefly::time::TimePlugin;
    if !app.is_plugin_added::<TimePlugin>() {
        app.add_plugins(TimePlugin);
    }
    app.add_plugins(HydroPlugin)
        .insert_resource(HydroSettings {
            enabled,
            sizes,
            ..default()
        })
        .init_resource::<HydroSeen>()
        .add_systems(Last, record_hydro);
}

/// A headless app with the globe data, regions and the continental pass, the globe data loaded.
fn hydro_app(root: &Path, stalls: Option<Stalls>, more: impl FnOnce(&mut App)) -> App {
    region_app_with(root, SMALL, stalls, |app| {
        add_hydro(app, true);
        more(app);
    })
}

fn hydro_seen(app: &App) -> &HydroSeen {
    app.world().resource::<HydroSeen>()
}

/// A game whose site ships passes.
fn shipping_app(root: &Path, stalls: Option<Stalls>) -> App {
    hydro_app(root, stalls, |app| {
        app.world_mut().resource_mut::<HydroSettings>().shipped = true;
    })
}

fn todays_pass(app: &mut App) -> EraHydrology {
    update_until(app, "the 0 ka pass", |app| {
        !hydro_seen(app).finished().is_empty()
    });
    let mut cache = app.world_mut().resource_mut::<HydroCache>();
    (*cache.get(YearsBp(0.0)).expect("the 0 ka pass")).clone()
}

/// Ships a pass of the present at `root`, told apart from the worked out one by a name no pass
/// gives. The worked out one, the shipped one as its file reads back and the file's path.
fn ship_todays_pass(root: &Path) -> (EraHydrology, EraHydrology, PathBuf) {
    use timefly_worldgen::ready;

    let worked_out = todays_pass(&mut shipping_app(&tiny_root(), None));
    let mut shipped = worked_out.clone();
    shipped.unplaced_lake_levels.push("shipped".to_owned());
    let path = Path::new(&ready::folder()).join(ready::file_name(YearsBp(0.0)));
    fs::create_dir_all(root.join(&path).parent().unwrap()).unwrap();
    let level = ruzstd::encoding::CompressionLevel::Fastest;
    let packed = shipped.pack();
    let file = ruzstd::encoding::compress_to_vec(&packed[..], level);
    fs::write(root.join(&path), file).unwrap();
    let read = EraHydrology::unpack(&packed).unwrap();
    assert!(shipped.reads_back_as(&read));
    (worked_out, read, path)
}

/// The pass shipped beside the other data is the era's; without one the pass is worked out.
#[test]
fn a_pass_shipped_with_the_site_is_used() {
    let root = tiny_copy("shipped-pass");
    let (_, shipped, _) = ship_todays_pass(&root);
    assert!(todays_pass(&mut shipping_app(&root, None)) == shipped);
    let _ = fs::remove_dir_all(&root);
}

/// The shipped pass is asked for as the game starts. A prefetch waits for it; a region that needs
/// the era first gets the pass worked out.
#[test]
fn a_region_does_not_wait_for_a_shipped_pass_still_on_its_way() {
    let root = tiny_copy("late-shipped-pass");
    let (worked_out, _, path) = ship_todays_pass(&root);
    let stalls = Stalls::default();
    stalls.lock().unwrap().push(path.clone());
    let mut app = shipping_app(&root, Some(stalls.clone()));
    update_until(&mut app, "the file is asked for", |_| {
        read_held(&stalls, &path)
    });
    assert!(app.world().resource::<HydroCache>().running().is_none());
    update_until(&mut app, "the prefetch", |app| {
        app.world().resource::<HydroCache>().running().is_some()
    });
    for _ in 0..50 {
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(hydro_seen(&app).finished().is_empty());
    request(&mut app, 0.0, 0.0, 0.0);
    assert!(todays_pass(&mut app) == worked_out);
    stalls.lock().unwrap().clear();
    let _ = fs::remove_dir_all(&root);
}

/// Updates until `done`, failing after the timeout.
fn update_until(app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let deadline = Instant::now() + REGION_TIMEOUT;
    while !done(app) {
        app.update();
        assert!(
            Instant::now() < deadline,
            "{what}: not after {REGION_TIMEOUT:?}"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Like [`update_until`], but puts the [`LoadClock`] back after every update, so each frame
/// sees it at most one frame's step past where it stood and no load deadline can pass.
fn update_with_load_clock_held(app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let held = app.world().resource::<LoadClock>().elapsed_s;
    let deadline = Instant::now() + REGION_TIMEOUT;
    while !done(app) {
        app.update();
        app.world_mut().resource_mut::<LoadClock>().elapsed_s = held;
        assert!(
            Instant::now() < deadline,
            "{what}: not after {REGION_TIMEOUT:?}"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn ka(k: f64) -> YearsBp {
    YearsBp(k * 1000.0)
}

#[test]
fn a_stalled_hydrology_frame_recovers_for_the_same_era_after_backoff() {
    stalled_hydrology_recovers(false);
}

#[test]
fn a_stalled_pass_recovers_while_the_player_remains_in_the_region() {
    stalled_hydrology_recovers(true);
}

fn stalled_hydrology_recovers(in_region: bool) {
    use timefly::clock::{LOAD_CLOCK_MAX_DELTA_S, LoadClock};
    use timefly::time::GlobeTime;
    let stalls = Stalls::default();
    let mut app = hydro_app(&tiny_root(), Some(stalls.clone()), |_| {});
    let age = YearsBp(400.0e6);
    let original_grid = in_region.then(|| {
        app.world_mut().resource_mut::<HydroSettings>().enabled = false;
        request(&mut app, 0.0, 0.0, age.0);
        run_until(&mut app, RegionState::InRegion);
        app.insert_resource(FrameCache::default());
        app.world_mut().resource_mut::<HydroSettings>().enabled = true;
        active(&app).grid
    });
    let globe = app.world().resource::<GlobeData>();
    let path = globe
        .frame_path(globe.timeline.frames().len() - 1)
        .to_string();
    stalls.lock().unwrap().push(path.into());
    one_second_per_update(&mut app);
    if in_region {
        app.world_mut().write_message(HydroRequested {
            age,
            purpose: HydroPurpose::Region,
        });
    } else {
        app.insert_resource(GlobeTime::at(age));
    }
    update_until(&mut app, "stalled frame times out", |app| {
        matches!(
            app.world().resource::<HydroCache>().status(age),
            HydroStatus::Failed
        )
    });
    let due = hydro_seen(&app)
        .0
        .iter()
        .find_map(|e| match e {
            HydroEvent::Failed(f) if f.age == age => f.retry_at_s,
            _ => None,
        })
        .expect("the timeout scheduled a retry");
    stalls.lock().unwrap().clear();
    let requests = |app: &App| {
        hydro_seen(app)
            .requested()
            .iter()
            .filter(|r| r.age == age)
            .count()
    };
    assert!(due > app.world().resource::<LoadClock>().elapsed_s);
    while app.world().resource::<LoadClock>().elapsed_s + LOAD_CLOCK_MAX_DELTA_S < due {
        app.update();
        assert_eq!(requests(&app), 1);
    }
    update_until(&mut app, "automatic hydrology retry", |app| {
        matches!(
            app.world().resource::<HydroCache>().status(age),
            HydroStatus::Ready(_)
        )
    });
    assert_eq!(requests(&app), 2);
    if let Some(grid) = original_grid {
        assert!(Arc::ptr_eq(&grid, &active(&app).grid));
    }
    assert_eq!(
        hydro_seen(&app)
            .finished()
            .iter()
            .filter(|e| e.age == age)
            .count(),
        1
    );
}

#[test]
fn a_failed_hydrology_frame_reports_its_identity_and_marks_only_its_era_failed() {
    use timefly::hydro::HydroFailure;
    use timefly::region::frames::FrameLoadError;
    let root = tiny_copy("hydro-frame-error");
    let mut app = hydro_app(&root, None, |_| {});
    let globe = app.world().resource::<GlobeData>();
    let frame = globe.timeline.frames().len() - 1;
    let path = globe.frame_path(frame).to_string();
    let original = fs::read(root.join(&path)).unwrap();
    fs::write(root.join(&path), b"TFGRID01 truncated").unwrap();
    let age = YearsBp(400.0e6);
    app.world_mut().write_message(HydroRequested {
        age,
        purpose: HydroPurpose::Region,
    });
    update_until(&mut app, "failed hydrology frame", |app| {
        app.world().resource::<HydroCache>().status(age) == HydroStatus::Failed
    });
    let failures: Vec<_> = hydro_seen(&app)
        .0
        .iter()
        .filter_map(|e| match e {
            HydroEvent::Failed(f) => Some(f),
            _ => None,
        })
        .collect();
    assert!(
        matches!(failures.as_slice(), [f] if f.age == age &&
        matches!(&f.reason, HydroFailure::Frame(FrameLoadError::Asset { frame: i, path: p, .. }) if *i == frame && *p == path)),
        "{failures:?}"
    );
    assert_ne!(
        app.world().resource::<HydroCache>().status(ka(0.0)),
        HydroStatus::Failed
    );
    // Even if the file returns, a decoding failure is suppressed while the era is demanded.
    assert_eq!(failures[0].retry_at_s, None);
    fs::write(root.join(&path), original).unwrap();
    one_second_per_update(&mut app);
    app.insert_resource(timefly::time::GlobeTime::at(age));
    for _ in 0..100 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<HydroCache>().status(age),
        HydroStatus::Failed
    );
    assert_eq!(
        hydro_seen(&app)
            .requested()
            .iter()
            .filter(|r| r.age == age)
            .count(),
        1
    );
}

/// The tile manifest and the overview load once the globe data is ready, with no region
/// requested: the continental pass reads the overview on the globe.
#[test]
fn the_tile_index_loads_with_the_globe() {
    let mut app = region_app(&tiny_root(), SMALL);
    update_until(&mut app, "the overview", |app| {
        app.world().resource::<TileCache>().overview().is_some()
    });
    assert_eq!(state(&app), RegionState::Globe);
    assert!(app.world().resource::<Seen>().generated.is_empty());
    assert!(
        app.world().resource::<TileCache>().is_empty(),
        "no tiles yet"
    );
}

/// The present day's pass runs on the globe once the globe data is ready and the time has
/// settled, with no region job.
#[test]
fn the_pass_runs_once_the_globe_data_is_ready() {
    let mut app = hydro_app(&tiny_root(), None, |_| {});
    update_until(&mut app, "the 0 ka pass", |app| {
        !hydro_seen(app).finished().is_empty()
    });
    let seen = hydro_seen(&app);
    assert_eq!(
        seen.requested(),
        [HydroRequested {
            age: YearsBp(0.0),
            purpose: HydroPurpose::Prefetch
        }]
    );
    let done = seen.finished()[0];
    assert_eq!(done.age, YearsBp(0.0));
    assert_eq!(done.nodes, 6 * 16 * 16);
    assert_eq!((done.slices, done.platform), (1, "native"));
    assert!(done.wall_ms >= done.cpu_ms, "{done:?}");
    assert!(seen.generated().is_empty());
    assert_eq!(state(&app), RegionState::Globe);
    let cache = app.world().resource::<HydroCache>();
    assert!(matches!(cache.status(YearsBp(0.0)), HydroStatus::Ready(h) if h.age == YearsBp(0.0)));
    assert!(cache.running().is_none());
}

/// M5 Task 4: on the globe, a time held between snapshots settles on the nearest stop, here the
/// 1620 BCE cultural stop for 1555 BCE, and prefetches that stop's pass.
#[test]
fn the_globe_prefetch_settles_on_a_cultural_stop() {
    use timefly::time::GlobeTime;
    // The load clock stands still while the globe loads, so the present never settles.
    let mut app = hydro_app(&tiny_root(), None, |app| {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    });
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        16,
    )));
    app.insert_resource(GlobeTime::at(YearsBp(3580.0)));
    update_until(&mut app, "the 1620 BCE pass", |app| {
        !hydro_seen(app).finished().is_empty()
    });
    let stop = YearsBp(3645.0);
    assert_eq!(
        hydro_seen(&app).requested(),
        [HydroRequested {
            age: stop,
            purpose: HydroPurpose::Prefetch
        }]
    );
    assert_eq!(hydro_seen(&app).finished()[0].age, stop);
}

/// A dive at 21 ka waits for its era's pass, which it asks for once, and generates with it.
#[test]
fn a_dive_waits_for_its_eras_pass() {
    let mut app = hydro_app(&tiny_root(), None, |_| {});
    request(&mut app, 0.0, 0.0, 21.0e3);
    run_until(&mut app, RegionState::InRegion);
    let seen = hydro_seen(&app);
    let finished = seen
        .position(|e| matches!(e, HydroEvent::Finished(f) if f.age == ka(21.0)))
        .expect("the 21 ka pass finished");
    let generated = seen
        .position(|e| matches!(e, HydroEvent::Generated(_)))
        .expect("the region generated");
    assert!(finished < generated, "{:?}", seen.0);
    let region = seen.generated()[0];
    assert!(region.hydrology, "{region:?}");
    assert!(region.hydro_wait_ms > 0, "{region:?}");
    let asked = seen
        .requested()
        .into_iter()
        .filter(|r| r.purpose == HydroPurpose::Region)
        .collect::<Vec<_>>();
    assert_eq!(
        asked,
        [HydroRequested {
            age: ka(21.0),
            purpose: HydroPurpose::Region
        }]
    );
}

/// A missing manifest triggers zonal rainfall for both eras, with one warning per session.
/// Freeze the load clock so neither pass can succeed by waiting out a timeout. The worker
/// still runs on wall time, so give it a separate hang guard on busy CI runners.
#[test]
fn missing_climate_falls_back_to_the_zonal_rule() {
    const HANG_GUARD: Duration = Duration::from_secs(120);
    let root = tiny_copy("no-climate");
    fs::remove_dir_all(root.join("data/climate")).unwrap();
    let mut app = hydro_app(&root, None, frozen_load_clock);
    request(&mut app, 0.0, 0.0, 21.0e3);
    run_until_with_timeout(&mut app, RegionState::InRegion, HANG_GUARD);
    // Another era, so a second pass also meets the missing climate.
    app.world_mut().write_message(RegionLeaveRequested);
    request(&mut app, 0.0, 0.0, 10.0e3);
    app.world_mut().resource_mut::<Seen>().states.clear();
    run_until_with_timeout(&mut app, RegionState::InRegion, HANG_GUARD);
    // Tests run in parallel and the log is global: another test fails a grid, not the manifest.
    let warnings: Vec<String> = warnings_naming("climate data unavailable")
        .into_iter()
        .filter(|w| w.contains("data/climate/manifest.json") && w.contains("file not found"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let seen = hydro_seen(&app);
    let ages: Vec<YearsBp> = seen.finished().iter().map(|f| f.age).collect();
    assert!(
        ages.contains(&ka(21.0)) && ages.contains(&ka(10.0)),
        "{ages:?}"
    );
    let regions = seen.generated();
    assert_eq!(regions.len(), 2, "{regions:?}");
    for region in regions {
        assert!(region.hydrology, "{region:?}");
    }
    assert!(seen.finished().iter().all(|event| !event.beyer_rainfall));
}

// ---------------------------------------------------------------------------------------------
// M4 Task 4: the ice-age climate decides the biome up to 120 ka

/// The (0°, 0°) region `app` generates at `years`.
fn region_at(app: &mut App, years: f64) -> RegionGrid {
    app.world_mut().resource_mut::<Seen>().states.clear();
    request(app, 0.0, 0.0, years);
    run_until(app, RegionState::InRegion);
    (*active(app).grid).clone()
}

/// An app with the climate (the pass's plugin, the pass itself off so only the biome reads the
/// grids).
fn climate_app(root: &Path, settings: RegionSettings) -> App {
    region_app_with(root, settings, None, |app| add_hydro(app, false))
}

/// Where two regions differ, field by field (texels that differ), for an assertion's message.
fn grid_diff(a: &RegionGrid, b: &RegionGrid) -> String {
    fn count<T: PartialEq>(x: &[T], y: &[T]) -> String {
        if x.len() == y.len() {
            x.iter().zip(y).filter(|(p, q)| p != q).count().to_string()
        } else {
            format!("lengths {} and {}", x.len(), y.len())
        }
    }
    let field = |name: &str,
                 f: &timefly_core::region::grid::Field,
                 g: &timefly_core::region::grid::Field| {
        format!(
            "{name}: elevation {}, surface {}, ecology {}, landuse {}, water {}, river {}",
            count(f.elevation_m(), g.elevation_m()),
            count(f.surface(), g.surface()),
            count(f.ecology(), g.ecology()),
            count(f.landuse(), g.landuse()),
            count(f.water_level_m(), g.water_level_m()),
            count(f.river(), g.river()),
        )
    };
    format!(
        "regions differ ({}; {}; boulders {} and {}; specs equal: {})",
        field("inner", &a.inner, &b.inner),
        field("apron", &a.apron, &b.apron),
        a.boulders.len(),
        b.boulders.len(),
        a.spec == b.spec,
    )
}

/// The region a healthy climate app generates at `years`, to compare a recovered one with. Its
/// load clock is frozen, as the recovering apps' are: on the real clock a slow runner's grid
/// loads can outlast the hop's hold (`climate_wait_max_s`), and the reference then gives up on
/// the era's climate and draws today's biomes (CI run 47436935076 failed that way).
fn climate_reference(root: &Path, settings: RegionSettings, years: f64) -> RegionGrid {
    let mut app = region_app_with(root, settings, None, |app| {
        add_hydro(app, false);
        frozen_load_clock(app);
    });
    let grid = region_at(&mut app, years);
    assert!(
        generated(&app).historical_biomes,
        "the reference region reads the era's climate"
    );
    grid
}

/// Review Focus 4: a climate grid that will not load (a failed fetch, an older bake) leaves paint
/// and plants on the same path as no climate at all, with one `warn` for the session. The
/// fixture's grids do repaint the region at 21 ka (its synthetic temperature drops 5.25 °C:
/// boreal to tundra), and a time-boxed run paints the same.
#[test]
fn missing_climate_keeps_today_biomes_for_paint_and_plants() {
    // No climate at all: regions without the pass's plugin.
    let none = |years: f64| region_at(&mut region_app(&tiny_root(), SMALL), years);
    let (none_21, none_10) = (none(21.0e3), none(10.0e3));
    let era = climate_reference(&tiny_root(), SMALL, 21.0e3);
    let changed = era
        .inner
        .surface()
        .iter()
        .zip(none_21.inner.surface())
        .filter(|(a, b)| a[0] != b[0])
        .count();
    assert!(changed > 0, "the hazard: the grids repaint 21 ka");
    let web = RegionSettings {
        mode: GenMode::web(),
        ..SMALL
    };
    assert!(
        climate_reference(&tiny_root(), web, 21.0e3) == era,
        "the time-boxed run paints another ice age"
    );

    let root = tiny_copy("bad-climate-grid");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("data/climate/manifest.json")).unwrap())
            .unwrap();
    let present = manifest["files"][0]["file"].as_str().unwrap().to_string();
    assert!(present.starts_with("bio_0ka"));
    fs::write(root.join("data/climate").join(&present), b"not a grid").unwrap();
    let mut app = climate_app(&root, SMALL);
    assert!(
        region_at(&mut app, 21.0e3) == none_21,
        "21 ka took another path"
    );
    app.world_mut().write_message(RegionLeaveRequested);
    assert!(
        region_at(&mut app, 10.0e3) == none_10,
        "10 ka took another path"
    );
    let warnings: Vec<String> = warnings_naming("climate data unavailable")
        .into_iter()
        // The log is global: the stalled-grid test's timeout names the same file.
        .filter(|w| w.contains(&present) && !w.contains("timed out"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_later_historical_visit_recovers_a_stalled_climate_manifest() {
    let stalls = Stalls::default();
    stalls
        .lock()
        .unwrap()
        .push(timefly::hydro::climate::CLIMATE_MANIFEST_PATH.into());
    let root = tiny_root();
    let mut app = region_app_with(&root, SMALL, Some(stalls.clone()), |app| {
        add_hydro(app, false);
        frozen_load_clock(app);
    });
    time_out_first_load(&mut app, timefly::hydro::climate::CLIMATE_MANIFEST_PATH);
    let first = region_at(&mut app, 21_000.0);
    assert!(!generated(&app).historical_biomes);
    // A slow machine's updates while the read is still stalled spend no retry.
    for _ in 0..200 {
        app.update();
    }
    // The retry runs in the background once due; a visit after it lands reads the climate.
    stalls.lock().unwrap().clear();
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += 2.0;
    update_until(&mut app, "the retried climate manifest", |app| {
        app.world()
            .resource::<timefly::hydro::climate::ClimateIndex>()
            .manifest()
            .is_some()
    });
    app.world_mut().write_message(RegionLeaveRequested);
    let recovered = region_at(&mut app, 21_000.0);
    let event = app.world().resource::<Seen>().generated.last().unwrap();
    assert!(
        event.historical_biomes && event.apron_uses_overview && !event.fallback,
        "{event:?}"
    );
    assert!(first != recovered);
    let reference = climate_reference(&root, SMALL, 21_000.0);
    assert!(
        recovered == reference,
        "{}",
        grid_diff(&recovered, &reference)
    );
}

#[test]
fn an_unsupported_climate_manifest_stays_on_fallback_after_backoff() {
    use timefly::hydro::climate::CLIMATE_MANIFEST_PATH;
    let root = tiny_copy("unsupported-climate-manifest");
    let path = root.join(CLIMATE_MANIFEST_PATH);
    let original = fs::read(&path).unwrap();
    let mut bad: serde_json::Value = serde_json::from_slice(&original).unwrap();
    bad["version"] = 999.into();
    fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
    let mut app = climate_app(&root, SMALL);
    one_second_per_update(&mut app);
    region_at(&mut app, 21_000.0);
    assert!(!generated(&app).historical_biomes);
    fs::write(&path, original).unwrap();
    for _ in 0..40 {
        app.update();
    }
    app.world_mut().write_message(RegionLeaveRequested);
    region_at(&mut app, 10_000.0);
    assert!(
        !app.world()
            .resource::<Seen>()
            .generated
            .last()
            .unwrap()
            .historical_biomes
    );
    fs::remove_dir_all(root).unwrap();
}

/// Losing one historical file leaves other ages usable, and a later visit can recover.
#[test]
fn transient_climate_grid_failure_is_local_and_recovers_on_revisit() {
    use timefly::hydro::climate::{ClimateGridCache, ClimateIndex};
    let root = tiny_root();
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("data/climate/manifest.json")).unwrap())
            .unwrap();
    let path = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["age_ka"] == 21.0)
        .unwrap()["file"]
        .as_str()
        .unwrap();
    let stalls = Stalls::default();
    stalls
        .lock()
        .unwrap()
        .push(Path::new("data/climate").join(path));
    let mut app = region_app_with(&root, SMALL, Some(stalls.clone()), |app| {
        add_hydro(app, false);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    });
    // Warm the shared terrain inputs before exercising the historical climate load.
    region_at(&mut app, 0.0);
    app.world_mut().write_message(RegionLeaveRequested);
    app.world_mut().resource_mut::<Seen>().states.clear();
    let start = app.world().resource::<LoadClock>().elapsed_s;
    request(&mut app, 0.0, 0.0, 21_000.0);
    // Both climate reads start in the same poll. Wait until the job has finished
    // loading frames and tiles and is waiting in `enter/climate` with today's grid
    // cached, so advancing the clock times out only the stalled historical climate
    // read (never `enter/frames`). Worker scheduling consumes no simulated time.
    update_until(&mut app, "climate stage with present grid loaded", |app| {
        let in_climate = matches!(
            timefly::region::region_job_progress(app.world()),
            Some((_, "enter/climate"))
        );
        let present = app
            .world()
            .resource::<ClimateGridCache>()
            .paths()
            .any(|p| p.contains("bio_0ka"));
        in_climate && present
    });
    let timeout = start + LOAD_TIMEOUT_S;
    app.world_mut().resource_mut::<LoadClock>().elapsed_s = timeout - 0.25;
    app.update();
    assert_eq!(state(&app), RegionState::Generating);
    app.world_mut().resource_mut::<LoadClock>().elapsed_s = timeout;
    run_until(&mut app, RegionState::InRegion);
    let degraded = (*active(&app).grid).clone();
    assert_eq!(
        app.world()
            .resource::<timefly::region::RegionProvenance>()
            .climate,
        timefly_flow::Input::Fallback(timefly_flow::Fallback::Grid)
    );
    assert!(
        warnings_naming("climate data unavailable for this grid")
            .iter()
            .any(|w| w.contains(path) && w.contains("timed out"))
    );
    assert!(degraded == region_at(&mut region_app(&root, SMALL), 21_000.0));
    assert!(app.world().resource::<ClimateIndex>().manifest().is_some());

    app.world_mut().write_message(RegionLeaveRequested);
    let healthy = region_at(&mut app, 10_000.0);
    let reference = climate_reference(&root, SMALL, 10_000.0);
    assert!(healthy == reference, "{}", grid_diff(&healthy, &reference));
    assert!(
        app.world()
            .resource::<ClimateGridCache>()
            .paths()
            .any(|p| p.contains("bio_10ka"))
    );

    stalls.lock().unwrap().clear();
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += 2.0;
    app.world_mut().write_message(RegionLeaveRequested);
    let recovered = region_at(&mut app, 21_000.0);
    assert!(recovered != degraded);
    let reference = climate_reference(&root, SMALL, 21_000.0);
    assert!(
        recovered == reference,
        "{}",
        grid_diff(&recovered, &reference)
    );
}

/// The climate manifest's file for `age_ka`.
fn climate_file(root: &Path, age_ka: f64) -> String {
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("data/climate/manifest.json")).unwrap())
            .unwrap();
    manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["age_ka"] == age_ka)
        .unwrap()["file"]
        .as_str()
        .unwrap()
        .to_string()
}

/// A pass that did without a climate grid that failed only for now is not kept for its era once
/// the grid loads: a later region of that era gets a pass on the recovered grid, as a fresh
/// session's does. Before, the zonal pass stayed cached and paired its rivers with the recovered
/// grid's biomes until the era left the cache.
#[test]
fn a_pass_that_did_without_a_failed_climate_grid_runs_again_once_it_loads() {
    let root = tiny_root();
    let stalls = Stalls::default();
    stalls
        .lock()
        .unwrap()
        .push(Path::new("data/climate").join(climate_file(&root, 21.0)));
    let mut app = hydro_app(&root, Some(stalls.clone()), |_| {});
    one_second_per_update(&mut app);
    app.world_mut().write_message(HydroRequested {
        age: ka(21.0),
        purpose: HydroPurpose::Region,
    });
    update_until(&mut app, "the zonal pass", |app| {
        matches!(
            app.world().resource::<HydroCache>().status(ka(21.0)),
            HydroStatus::Ready(_)
        )
    });
    let passes = |app: &App| -> Vec<bool> {
        hydro_seen(app)
            .finished()
            .iter()
            .filter(|p| p.age == ka(21.0))
            .map(|p| p.beyer_rainfall)
            .collect()
    };
    assert_eq!(passes(&app), [false], "the hazard: the grid timed out");

    // The grid's retry is due; a region of the era loads it for its biome.
    stalls.lock().unwrap().clear();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += 2.0;
    region_at(&mut app, 21_000.0);
    app.world_mut().write_message(RegionLeaveRequested);
    let later = region_at(&mut app, 21_000.0);
    assert_eq!(passes(&app).last(), Some(&true), "{:?}", passes(&app));
    assert!(later == region_at(&mut hydro_app(&root, None, |_| {}), 21_000.0));
}

/// Polls the 21 ka climate as a region job does; true once the era's grids are in.
fn poll_21ka_climate(
    mut wait: Local<ClimateWait>,
    mut gate: ClimateGate,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    clock: Res<LoadClock>,
) -> bool {
    matches!(
        gate.region_climate(ka(21.0), &mut wait, &server, &mut grids, clock.elapsed_s),
        Some(Some(_))
    )
}

/// A recovery waits for the next entry: while a region of the era is shown, its neighbours keep
/// the inputs it was generated from, so a hop shows no seam (the review of #36). Entered with a
/// climate grid failed, the region has the zonal pass and today's biomes; the grid then loads
/// (a neighbour's own climate poll fetches it), and a later neighbour of the era still gets that
/// pass and today's biomes. Leaving and entering again gets the pass run on the grid, and the
/// era's biomes. Before, the recovered pass was dropped at once: the neighbour waited for the
/// new pass, and paired its rivers and era biomes with the shown region's zonal ones.
#[test]
fn neighbours_keep_the_shown_regions_inputs_until_the_next_entry() {
    use timefly::hydro::climate::ClimateGridCache;
    let root = tiny_root();
    let grid = climate_file(&root, 21.0);
    let stalls = Stalls::default();
    stalls
        .lock()
        .unwrap()
        .push(Path::new("data/climate").join(&grid));
    let mut app = hydro_app(&root, Some(stalls.clone()), |_| {});
    one_second_per_update(&mut app);
    app.world_mut().write_message(HydroRequested {
        age: ka(21.0),
        purpose: HydroPurpose::Region,
    });
    update_until(&mut app, "the zonal pass", |app| {
        matches!(
            app.world().resource::<HydroCache>().status(ka(21.0)),
            HydroStatus::Ready(_)
        )
    });
    let passes = |app: &App| -> Vec<bool> {
        hydro_seen(app)
            .finished()
            .iter()
            .filter(|p| p.age == ka(21.0))
            .map(|p| p.beyer_rainfall)
            .collect()
    };
    assert_eq!(passes(&app), [false], "the hazard: the grid timed out");
    // The grid still stalls, so the region enters with today's biomes.
    region_at(&mut app, 21_000.0);
    let last = |app: &App| *app.world().resource::<Seen>().generated.last().unwrap();
    assert!(!last(&app).historical_biomes);

    // The clock stands still from here, past every retry's backoff. Another reader of the era's
    // climate (as the next region's poll would be) loads the grid while the region is shown.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    stalls.lock().unwrap().clear();
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += 10.0;
    let deadline = Instant::now() + REGION_TIMEOUT;
    while !app
        .world_mut()
        .run_system_cached(poll_21ka_climate)
        .unwrap()
    {
        app.update();
        assert!(Instant::now() < deadline, "the recovered grid: not loaded");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        app.world()
            .resource::<ClimateGridCache>()
            .paths()
            .any(|p| p.ends_with(grid.as_str()))
    );
    // A neighbour asked for after the recovery matches the shown region.
    request_for(&mut app, RequestPurpose::Neighbour, 0.0, 0.3, 21_000.0);
    run_until_pending(&mut app);
    let neighbour = last(&app);
    assert_eq!(neighbour.spec.snapshot, ka(21.0));
    assert!(neighbour.hydrology);
    assert!(
        !neighbour.historical_biomes,
        "the neighbour's biomes differ"
    );
    assert_eq!(passes(&app), [false], "the neighbour's rivers differ");

    // The next entry gets the recovered inputs.
    app.world_mut().write_message(RegionLeaveRequested);
    region_at(&mut app, 21_000.0);
    assert_eq!(passes(&app), [false, true]);
    assert!(last(&app).historical_biomes);
}

/// A retry of a terrain input never holds up a region, for whatever era: while the retry is in
/// flight a region uses the fallback, as it does while the input is failed, and a later one
/// reads the input once the retry lands. Before, a request reset the failed input and every job
/// waited for its reload, even a deep era's that never reads it, past a hop's hold.
#[test]
fn a_terrain_retry_in_flight_never_holds_up_a_region() {
    let stalls = Stalls::default();
    stalls.lock().unwrap().push(OVERVIEW_PATH.into());
    let mut app = region_app_with(&tiny_root(), SMALL, Some(stalls.clone()), frozen_load_clock);
    time_out_first_load(&mut app, OVERVIEW_PATH);
    region_at(&mut app, 0.0);
    assert!(
        !generated(&app).apron_uses_overview,
        "the overview timed out"
    );

    // Past the first retry's delay: the retry starts, stalls too and stays in flight.
    app.world_mut().resource_mut::<LoadClock>().elapsed_s += 2.0;
    let last = |app: &App| *app.world().resource::<Seen>().generated.last().unwrap();
    for years in [100.0e6, 0.0] {
        app.world_mut().write_message(RegionLeaveRequested);
        region_at(&mut app, years);
        let region = last(&app);
        assert_eq!(region.spec.snapshot, YearsBp(years));
        assert!(!region.apron_uses_overview, "{years}");
    }

    stalls.lock().unwrap().clear();
    update_until(&mut app, "the retried overview", |app| {
        app.world().resource::<TileCache>().overview().is_some()
    });
    app.world_mut().write_message(RegionLeaveRequested);
    region_at(&mut app, 0.0);
    assert!(last(&app).apron_uses_overview);
}

#[test]
fn a_pass_with_a_corrupt_climate_grid_leaves_other_passes_their_climate() {
    use timefly::hydro::climate::ClimateGridCache;
    let root = tiny_copy("bad-historical-climate");
    let climate = root.join("data/climate");
    let bad_file = fs::read_dir(&climate)
        .unwrap()
        .map(Result::unwrap)
        .find(|entry| entry.file_name().to_str().unwrap().starts_with("bio_26ka."))
        .unwrap();
    fs::write(bad_file.path(), b"not a grid").unwrap();
    let mut app = hydro_app(&root, None, |_| {});
    for age in [ka(26.0), ka(21.0)] {
        app.world_mut().write_message(HydroRequested {
            age,
            purpose: HydroPurpose::Region,
        });
        update_until(&mut app, "pass completed", |app| {
            matches!(
                app.world().resource::<HydroCache>().status(age),
                HydroStatus::Ready(_)
            )
        });
    }
    for pass in hydro_seen(&app).finished() {
        assert_eq!(pass.beyer_rainfall, pass.age != ka(26.0), "{pass:?}");
    }
    assert!(
        app.world()
            .resource::<ClimateGridCache>()
            .paths()
            .any(|p| p.contains("bio_21ka"))
    );
    fs::remove_dir_all(root).unwrap();
}

/// The era a region asked for the pass of, which starts its wait for it.
#[derive(Resource, Default)]
struct PassAskedFor(Option<YearsBp>);

/// Drops every [`HydroRequested`], so the era's pass never comes and a region waits its whole
/// [`timefly::hydro::HYDRO_WAIT_MAX_S`]; notes the era a region asked for.
fn drop_and_note_hydro_requests(
    mut requests: ResMut<bevy::ecs::message::Messages<HydroRequested>>,
    mut asked: ResMut<PassAskedFor>,
) {
    for request in requests.drain() {
        if request.purpose == HydroPurpose::Region {
            asked.0 = Some(request.age);
        }
    }
}

/// Fix round 1, ruling R4-3: a stalled climate grid never pushes a region past the hop's hold.
/// The era's pass never comes (the region waits its full 20 s for it) and today's grid stalls:
/// the climate fetch, started with the tiles, has timed out by the time the pass wait ends, so
/// generation starts within `HOLD_MAX_S - EXPECTED_GEN_S` of the request. Before the fix the
/// fetch started after the pass wait and added its own 20 s.
///
/// The load clock moves only when the test moves it (the review of #39: on a moving clock the
/// frames' wall-time loads counted against the hold under CI load). Once the region waits for
/// its pass, the clock goes to the end of that wait in one step; the region must then enter with
/// no more load-clock time, which it cannot if the climate fetch began after the wait.
#[test]
fn a_stalled_climate_grid_fits_in_the_hops_hold() {
    use timefly::hydro::{HYDRO_WAIT_MAX_S, HydroSystems};
    use timefly::navigation::{EXPECTED_GEN_S, HOLD_MAX_S};
    use timefly::region::RegionSystems;
    use timefly::time::GlobeTime;
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(tiny_root().join("data/climate/manifest.json")).unwrap())
            .unwrap();
    let present = format!(
        "data/climate/{}",
        manifest["files"][0]["file"].as_str().unwrap()
    );
    assert!(present.contains("bio_0ka"));
    let stalls = Stalls::default();
    stalls.lock().unwrap().push(present.clone().into());
    let mut app = region_app_with(&tiny_root(), SMALL, Some(stalls.clone()), |app| {
        add_hydro(app, true);
        frozen_load_clock(app);
        app.init_resource::<PassAskedFor>().add_systems(
            Update,
            drop_and_note_hydro_requests
                .after(RegionSystems)
                .before(HydroSystems),
        );
    });
    // The globe's own prefetch is for a deep era, which reads no climate grid.
    app.insert_resource(GlobeTime::at(YearsBp(1.0e6)));
    // Wait for the climate manifest that loads with the globe, so `ClimateGate` starts
    // fetching the stalled grid when the hop begins instead of after the clock jumps.
    update_until(&mut app, "the climate manifest loaded", |app| {
        app.world()
            .resource::<timefly::hydro::climate::ClimateIndex>()
            .settled()
    });
    let clock = |app: &App| app.world().resource::<LoadClock>().elapsed_s;
    let start = clock(&app);
    request(&mut app, 0.0, 0.0, 21.0e3);
    update_until(&mut app, "the region's wait for its pass", |app| {
        app.world().resource::<PassAskedFor>().0 == Some(ka(21.0))
    });
    app.world_mut().resource_mut::<LoadClock>().elapsed_s = start + HYDRO_WAIT_MAX_S;
    run_until(&mut app, RegionState::InRegion);
    let took = clock(&app) - start;
    let region = generated(&app);
    println!("entered after {took:.1} s on the load clock: {region:?}");
    assert!(
        !region.hydrology && took >= HYDRO_WAIT_MAX_S,
        "the hazard: the region waited its whole pass wait"
    );
    assert!(
        took <= f64::from(HOLD_MAX_S - EXPECTED_GEN_S),
        "{took} s from the request to the region"
    );
    let warnings: Vec<String> = warnings_naming("climate data unavailable")
        .into_iter()
        .filter(|w| w.contains(&present) && w.contains("timed out"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    stalls.lock().unwrap().clear();
}

/// The region reads the grids the era's pass loaded (and today's) through the session's grid
/// cache: neither takes the other's load away.
#[test]
fn a_region_shares_its_eras_climate_grids_with_the_pass() {
    use timefly::hydro::climate::ClimateGridCache;
    let mut app = hydro_app(&tiny_root(), None, |_| {});
    let era = region_at(&mut app, 21.0e3);
    let seen = hydro_seen(&app);
    assert!(seen.generated()[0].hydrology);
    let cache = app.world().resource::<ClimateGridCache>();
    let held: Vec<&str> = cache.paths().collect();
    assert!(
        held.iter().any(|p| p.contains("bio_0ka")) && held.iter().any(|p| p.contains("bio_21ka")),
        "{held:?}"
    );
    assert!(warnings_naming("vanished").is_empty());
    // Painted with the era's climate: today's rainforest is the fixture's tundra.
    assert!(
        era.inner
            .surface()
            .iter()
            .any(|s| s[0] == BiomeClass::Tundra as u8),
        "the region kept today's biomes"
    );
}

/// Review Focus 2: the slider dragged through ten snapshots, one per frame, then held: one pass
/// runs, for the era it settled on.
#[test]
fn dragging_the_slider_runs_one_pass_for_the_settled_era() {
    use timefly::time::GlobeTime;
    use timefly_core::deep_time::STANDARD_SNAPSHOTS;
    // The load clock stands still while the globe loads, so the present never settles.
    let mut app = hydro_app(&tiny_root(), None, |app| {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    });
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        16,
    )));
    for &years in &STANDARD_SNAPSHOTS[1..=10] {
        app.insert_resource(GlobeTime::at(YearsBp(years)));
        app.update();
    }
    let held = YearsBp(STANDARD_SNAPSHOTS[10]);
    assert_eq!(held, YearsBp(1.0e6));
    update_until(&mut app, "the held era's pass", |app| {
        !hydro_seen(app).finished().is_empty()
    });
    // Long enough for anything else wrongly asked for to finish too.
    settle(&mut app, 500);
    let seen = hydro_seen(&app);
    assert_eq!(
        seen.requested(),
        [HydroRequested {
            age: held,
            purpose: HydroPurpose::Prefetch
        }]
    );
    let finished = seen.finished();
    assert_eq!(finished.len(), 1, "{finished:?}");
    assert_eq!(finished[0].age, held);
    assert_eq!(finished[0].nodes, 6 * 8 * 8, "a deep era's lattice");
    assert!(app.world().resource::<HydroCache>().len() <= 2);
}

/// Review Focus 2: a region's request replaces a prefetch in flight, so the region's era
/// finishes first (here the prefetch is held by a stalled climate grid and never finishes).
#[test]
fn a_region_request_preempts_a_prefetch() {
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(tiny_root().join("data/climate/manifest.json")).unwrap())
            .unwrap();
    let present = format!(
        "data/climate/{}",
        manifest["files"][0]["file"].as_str().unwrap()
    );
    assert!(present.contains("bio_0ka"));
    let stalls = Stalls::default();
    stalls.lock().unwrap().push(present.into());
    let mut app = hydro_app(&tiny_root(), Some(stalls.clone()), |_| {});
    update_until(&mut app, "the present day's prefetch in flight", |app| {
        app.world().resource::<HydroCache>().status(YearsBp(0.0)) == HydroStatus::Running
    });
    request(&mut app, 0.0, 0.0, 21.0e3);
    // The region's own climate stage reads today's grid too (M4 Task 4): released once the
    // prefetch has been replaced by the region's pass, so the region does not wait on it.
    update_until(
        &mut app,
        "the region's pass replacing the prefetch",
        |app| app.world().resource::<HydroCache>().status(ka(21.0)) != HydroStatus::Absent,
    );
    stalls.lock().unwrap().clear();
    run_until(&mut app, RegionState::InRegion);
    settle(&mut app, 300);
    let seen = hydro_seen(&app);
    assert_eq!(
        seen.requested(),
        [
            HydroRequested {
                age: YearsBp(0.0),
                purpose: HydroPurpose::Prefetch
            },
            HydroRequested {
                age: ka(21.0),
                purpose: HydroPurpose::Region
            }
        ]
    );
    let ages: Vec<YearsBp> = seen.finished().iter().map(|f| f.age).collect();
    assert_eq!(ages, [ka(21.0)], "the prefetch was replaced");
    assert!(seen.generated()[0].hydrology);
    let cache = app.world().resource::<HydroCache>();
    assert_eq!(cache.status(YearsBp(0.0)), HydroStatus::Absent);
    stalls.lock().unwrap().clear();
}

/// Review fix round 1: a region request that replaces a prefetch already running natively
/// cancels its task, and the region's pass starts only once that task has stopped: never two
/// passes at once. The lattice is large enough (6 × 320² nodes) for the prefetch to be caught
/// mid-run.
#[test]
fn replacing_a_running_pass_stops_it_before_the_next_starts() {
    use timefly::hydro::job::HydroTasks;
    let sizes = LatticeSizes {
        recent_n: 320,
        deep_n: 8,
    };
    let mut app = region_app_with(&tiny_root(), SMALL, None, |app| {
        add_hydro_sized(app, true, sizes);
    });
    update_until(&mut app, "the present day's prefetch running", |app| {
        app.world().resource::<HydroTasks>().live() == 1
    });
    assert_eq!(
        app.world().resource::<HydroCache>().status(YearsBp(0.0)),
        HydroStatus::Running
    );
    request(&mut app, 0.0, 0.0, 21.0e3);
    // The 21 ka pass on this big lattice can take longer than HYDRO_WAIT_MAX_S on a busy
    // runner; the region would then generate without it. Hold the load clock so only the wall
    // limit applies.
    update_with_load_clock_held(&mut app, "the 21 ka region with its pass", |app| {
        state(app) == RegionState::InRegion && !hydro_seen(app).generated().is_empty()
    });
    assert_eq!(
        app.world().resource::<HydroCache>().status(YearsBp(0.0)),
        HydroStatus::Absent
    );
    assert!(
        !hydro_seen(&app)
            .0
            .iter()
            .any(|e| matches!(e, HydroEvent::Failed(f) if f.age == YearsBp(0.0)))
    );
    let tasks = app.world().resource::<HydroTasks>();
    assert_eq!(tasks.replaced(), 1);
    assert_eq!(tasks.peak(), 1, "two passes ran at once");
    assert_eq!(
        (tasks.cancelled(), tasks.completed_after_replace()),
        (1, 0),
        "the replaced task did not stop early"
    );
    assert!(!tasks.draining() && tasks.live() == 0);
    let seen = hydro_seen(&app);
    let ages: Vec<YearsBp> = seen.finished().iter().map(|f| f.age).collect();
    assert_eq!(ages, [ka(21.0)]);
    assert!(seen.generated()[0].hydrology);
}

/// Disabled, no pass runs, not even on the settled globe, and a region never waits.
#[test]
fn a_disabled_pass_never_holds_a_region() {
    let mut app = region_app_with(&tiny_root(), SMALL, None, |app| add_hydro(app, false));
    settle(&mut app, 700);
    request(&mut app, 0.0, 0.0, 21.0e3);
    run_until(&mut app, RegionState::InRegion);
    let seen = hydro_seen(&app);
    let region = seen.generated()[0];
    assert!(!region.hydrology, "{region:?}");
    assert_eq!(region.hydro_wait_ms, 0);
    assert!(
        seen.requested().is_empty() && seen.finished().is_empty(),
        "{:?}",
        seen.0
    );
    assert!(app.world().resource::<HydroCache>().is_empty());
}

/// A hop's neighbour waits for its era's pass like a dive (here the cache was emptied in
/// flight), and the hop swaps to a neighbour that has it.
#[test]
fn a_hop_neighbour_waits_for_its_eras_pass() {
    use hops::{fly_east, hop_app_with, phase};
    use timefly::navigation::NavPhase;
    // The worker runs on wall time. Advancing 50 ms per 1 ms poll can force
    // the timeout fallback under CI load before this ordering test sees the pass.
    let step = Duration::from_millis(5);
    let mut app = hop_app_with(None, 0.0, step, |app| add_hydro(app, true));
    let entered = hydro_seen(&app).generated();
    assert_eq!(entered.len(), 1);
    assert!(entered[0].hydrology, "{entered:?}");
    app.insert_resource(HydroCache::default());
    let before = hydro_seen(&app).0.len();
    fly_east(&mut app, 10_000.0, step, |a| {
        matches!(phase(a), NavPhase::Hopping { swapped: true, .. })
    });
    let seen = &hydro_seen(&app).0[before..];
    let asked = seen
        .iter()
        .position(|e| {
            matches!(e, HydroEvent::Requested(r)
                if *r == HydroRequested { age: YearsBp(0.0), purpose: HydroPurpose::Region })
        })
        .expect("the neighbour asked for its era");
    let finished = seen
        .iter()
        .position(|e| matches!(e, HydroEvent::Finished(f) if f.age == YearsBp(0.0)))
        .expect("the era's pass ran again");
    let swapped_spec = active(&app).grid.spec;
    let generated = seen
        .iter()
        .rposition(|e| matches!(e, HydroEvent::Generated(g) if g.spec == swapped_spec))
        .expect("the swapped neighbour generated");
    assert!(asked < finished && finished < generated, "{seen:?}");
    let HydroEvent::Generated(neighbour) = &seen[generated] else {
        unreachable!()
    };
    // A replacement preload can find the pass already cached. Its own blocked time is zero.
    assert!(neighbour.hydrology, "{neighbour:?}");
    assert!(app.world().resource::<Seen>().failed.is_empty());
}

/// The folder with the real bake, or `None` (printed) where this checkout has none: point
/// `TIMEFLY_REAL_ASSET_ROOT` at a folder whose `data` links to one that has.
fn real_asset_root() -> Option<PathBuf> {
    let root = std::env::var_os("TIMEFLY_REAL_ASSET_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real data under {}; skipped", root.display());
        return None;
    }
    Some(root)
}

/// The app over the real bake once the globe's 0 ka prefetch has finished the present day's
/// pass at the plan's sizes (n = 900).
fn app_after_the_real_pass(root: &std::path::Path) -> App {
    let mut app = region_app_with(root, RegionSettings::default(), None, |app| {
        add_hydro_sized(app, true, LatticeSizes::default());
    });
    let deadline = Instant::now() + Duration::from_secs(120);
    while hydro_seen(&app).finished().is_empty() {
        app.update();
        assert!(Instant::now() < deadline, "no pass after 120 s");
        std::thread::sleep(Duration::from_millis(1));
    }
    app
}

/// The pass's inputs at `age` at the plan's sizes, read from the files under `root`.
fn real_hydro_inputs(
    app: &App,
    root: &std::path::Path,
    age: YearsBp,
) -> timefly::hydro::job::HydroInputs {
    use timefly::hydro::climate::{CLIMATE_MANIFEST_PATH, ClimateManifest, climate_table};
    let data = app.world().resource::<GlobeData>();
    let read = |path: &str| Arc::new(read_tfgrid(&fs::read(root.join(path)).unwrap()).unwrap());
    let mut tiles = TileSet::new();
    tiles
        .set_overview(
            app.world()
                .resource::<TileCache>()
                .overview()
                .unwrap()
                .clone(),
        )
        .unwrap();
    let climate =
        ClimateManifest::parse(&fs::read(root.join(CLIMATE_MANIFEST_PATH)).unwrap()).unwrap();
    let ([y, o], w) = climate.bracket(age).unwrap();
    timefly::hydro::job::HydroInputs {
        age,
        sizes: LatticeSizes::default(),
        timeline: data.timeline.clone(),
        crust: data.crust.clone(),
        tiles,
        frames: (0..data.timeline.frames().len())
            .map(|f| Some(read(data.frame_path(f).path().to_str().unwrap())))
            .collect(),
        climate: Some(([read(&y.path()), read(&o.path())], w)),
        climate_today: climate.today().map(|t| read(&t.path())),
        table: climate_table(),
        ready: None,
    }
}

/// The web's time-boxed pass over the real bake at the last glacial maximum is the native
/// threaded one, bit for bit.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_time_boxed_pass_is_the_threaded_one_on_the_real_bake() {
    use std::sync::atomic::AtomicBool;
    use timefly::hydro::job::{HydroRun, run_parallel};
    let Some(root) = real_asset_root() else {
        return;
    };
    let app = app_after_the_real_pass(&root);
    let inputs = real_hydro_inputs(&app, &root, YearsBp(21_000.0));
    let parallel = run_parallel(&inputs, &AtomicBool::new(false)).unwrap();
    let mut run = HydroRun::new(inputs, Duration::from_millis(12));
    let boxed = loop {
        if let Some(r) = run.poll_slice() {
            break r.unwrap();
        }
    };
    assert!(boxed.slices > 1, "the pass ran in one slice");
    assert!(boxed.hydrology == parallel.hydrology, "the passes differ");
}

/// The real present day's pass at the plan's sizes (n = 900), natively: the in-app task (the
/// globe's 0 ka prefetch: loads, parallel sampling and the pass), then the same inputs through
/// the web's time-boxed path at 6 and 12 ms on one thread. Prints for the Task 4 report.
#[test]
#[ignore = "needs the real bake, tiles and climate; prints the pass's native timing"]
fn real_continental_pass_timing() {
    use std::sync::atomic::AtomicBool;
    use timefly::hydro::job::{HydroRun, run_parallel};

    let Some(root) = real_asset_root() else {
        return;
    };
    let app = app_after_the_real_pass(&root);
    println!(
        "async compute threads: {}",
        bevy::tasks::AsyncComputeTaskPool::get().thread_num()
    );
    println!("in-app: {:?}", hydro_seen(&app).finished()[0]);
    for line in logs().lock().unwrap().iter() {
        if line.contains("continental pass done") || line.contains("lake level table") {
            println!("    {line}");
        }
    }

    // The same inputs, read from the files, for the time-boxed path.
    for age in [YearsBp(0.0), YearsBp(21_000.0)] {
        let inputs = real_hydro_inputs(&app, &root, age);
        println!("== {} years", age.0);
        let t = Instant::now();
        let parallel = run_parallel(&inputs, &AtomicBool::new(false)).unwrap();
        println!(
            "run_parallel again: {:?} (sampling {:?}, longest step {:?} ({}), peak {:.1} MiB, result {:.1} MiB)",
            t.elapsed(),
            parallel.sampling,
            parallel.longest_step,
            parallel.longest_step_stage,
            parallel.peak_bytes as f64 / 1048576.0,
            parallel.hydrology.bytes() as f64 / 1048576.0
        );
        for budget_ms in [6u64, 12] {
            let mut run = HydroRun::new(inputs.clone(), Duration::from_millis(budget_ms));
            let t = Instant::now();
            let out = loop {
                if let Some(r) = run.poll_slice() {
                    break r.unwrap();
                }
            };
            assert_eq!(out.hydrology, parallel.hydrology);
            println!(
                "time-boxed at {budget_ms} ms: {:?} wall, {} slices, cpu {:?}, longest slice {:?}, \
                 longest step {:?} ({}); at 60 Hz ≈ {:.1} s",
                t.elapsed(),
                out.slices,
                out.cpu,
                out.longest_slice,
                out.longest_step,
                out.longest_step_stage,
                f64::from(out.slices) * 16.7e-3
            );
            // Rivers and lakes Task 10, fix round 1: on the web a slice overruns its budget by
            // up to one step, so no step may be long (release builds only: a debug build is
            // several times slower).
            if budget_ms == 6 && !cfg!(debug_assertions) {
                assert!(
                    out.longest_step <= Duration::from_millis(2),
                    "{} years: longest step {:?} in {}",
                    age.0,
                    out.longest_step,
                    out.longest_step_stage
                );
            }
        }
    }
}

/// M5 Task 5: three cultural stops over the real bake (2260 BCE near Mohenjo-daro, 3410 BCE at
/// Uruk, 850 CE on the Ecuador coast). At each, the globe's pass for the stop finishes, a region
/// dived into there generates with it and the era's climate grids, and two regions 100 km apart
/// agree bit for bit where they overlap, rivers included, as at the standard stops.
///
/// The worktree has no globe data: point `TIMEFLY_REAL_ASSET_ROOT` at a folder whose `data`
/// links to the main checkout's `crates/timefly/assets/data`.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn regions_at_the_cultural_stops_take_their_pass_and_agree() {
    use timefly::region::tiles::TileManifest;
    use timefly::time::GlobeTime;
    use timefly_core::region::coarse::{snapshot_field, snapshot_sea_level_anomaly_m};
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::region::grid::{RIVER_NONE, SURFACE_RAISE_STEPS, SURFACE_SHORE};
    use timefly_worldgen::generate::{FieldKind, RegionGenerator, Texel};

    // The last field is a volcano (latitude, longitude) the overlap must carry (M5 Task 22,
    // spec §15: volcanic terrain in the overlap checks). The dive is 50 km west of it, so the
    // cone stands in the middle of the overlap, 50 km inside both regions.
    type Stop = (&'static str, f64, f64, f64, Option<(f64, f64)>);
    let west_of = |lat: f64, lon: f64| lon - 50.0 / (111.32 * lat.to_radians().cos());
    let stops: [Stop; 5] = [
        ("Mohenjo-daro, 2260 BCE", 27.33, 68.14, 4285.0, None),
        ("Uruk, 3410 BCE", 31.32, 45.64, 5435.0, None),
        ("Ecuador coast, 850 CE", -0.95, -80.72, 1176.0, None),
        (
            "Mount St. Helens, 1991",
            46.2,
            west_of(46.2, -122.18),
            35.0,
            Some((46.2, -122.18)),
        ),
        (
            "Parícutin, 1991",
            19.49306,
            west_of(19.49306, -102.25139),
            35.0,
            Some((19.49306, -102.25139)),
        ),
    ];
    // A real pass and a full-size region take seconds each in the unoptimized test build.
    const DEADLINE: Duration = Duration::from_secs(300);
    let root = std::env::var_os("TIMEFLY_REAL_ASSET_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real data under {}; skipped", root.display());
        return;
    }
    let manifest = TileManifest::parse(&fs::read(root.join(TILE_MANIFEST_PATH)).unwrap()).unwrap();
    // The load clock stands still while the globe loads, so the present's pass never settles.
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        add_hydro_sized(app, true, LatticeSizes::default());
    });
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        16,
    )));
    let update_for = |app: &mut App, what: &str, done: &dyn Fn(&App) -> bool| {
        let deadline = Instant::now() + DEADLINE;
        while !done(app) {
            app.update();
            assert!(Instant::now() < deadline, "{what}: not after {DEADLINE:?}");
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    for (name, lat, lon, years, volcano) in stops {
        let age = YearsBp(years);
        // The globe settles on the stop and runs its pass.
        app.insert_resource(GlobeTime::at(age));
        update_for(&mut app, name, &|app| {
            hydro_seen(app).finished().iter().any(|f| f.age == age)
        });
        let pass = *hydro_seen(&app)
            .finished()
            .iter()
            .find(|f| f.age == age)
            .unwrap();
        assert!(
            pass.river_nodes > 0 && pass.beyer_rainfall,
            "{name}: {pass:?}"
        );
        // A dive there generates with the pass and the era's climate.
        app.world_mut().resource_mut::<Seen>().generated.clear();
        request(&mut app, lat, lon, years);
        update_for(&mut app, name, &|app| {
            state(app) == RegionState::InRegion
                && !app.world().resource::<Seen>().generated.is_empty()
        });
        let region = app.world().resource::<Seen>().generated[0];
        assert_eq!(region.spec.snapshot, age, "{name}");
        assert!(
            region.hydrology && region.historical_biomes && !region.fallback,
            "{name}: {region:?}"
        );
        println!("{name}: {pass:?}; region {} ms", region.millis);

        // Two regions 100 km apart over the same snapshot field and pass agree in the overlap.
        let hydro = app
            .world_mut()
            .resource_mut::<HydroCache>()
            .get(age)
            .expect("the stop's pass is cached");
        let data = app.world().resource::<GlobeData>();
        let (timeline, crust) = (data.timeline.clone(), data.crust.clone());
        let read =
            |path: &Path| Arc::new(read_tfgrid(&fs::read(root.join(path)).unwrap()).unwrap());
        let frames: Vec<Option<Arc<Grid>>> = (0..timeline.frames().len())
            .map(|f| Some(read(data.frame_path(f).path())))
            .collect();
        let a = dir(lat, lon);
        let b = RegionFrame { center: a }.local_to_dir(100_000.0, 0.0);
        let spec_at = |c: RenderDir| RegionSpec {
            center: c,
            ..region.spec
        };
        let margin = TILE_MARGIN_M.max(river_tile_margin_m(&hydro.lattice));
        let mut tiles = TileSet::new();
        for c in [a, b] {
            for key in tiles_needed(&spec_at(c), &timeline, &crust, &frames, margin).unwrap() {
                // The bake writes no tile where there is only ocean; the region reads the
                // overview there, as the game does.
                if tiles.contains(key.0, key.1) || !manifest.tiles.contains_key(&key) {
                    continue;
                }
                let path = manifest.payload_path(&tile_path(key.0, key.1));
                let grid = read(Path::new(&path)).as_ref().clone();
                tiles.insert(key.0, key.1, grid).unwrap();
            }
        }
        let overview = manifest.payload_path(OVERVIEW_PATH);
        tiles
            .set_overview(read(Path::new(&overview)).as_ref().clone())
            .unwrap();
        let field = snapshot_field(&timeline, &crust, &tiles, false, age.myr(), |i| {
            frames[i].as_deref().unwrap()
        })
        .unwrap();
        assert_eq!(
            region.spec.sea_level_anomaly_m,
            snapshot_sea_level_anomaly_m(&timeline, age.myr()),
            "{name}"
        );
        let ga = RegionGenerator::new(spec_at(a), &field, Some(&hydro));
        let gb = RegionGenerator::new(spec_at(b), &field, Some(&hydro));
        let mut rivers = 0;
        for k in 0..=40 {
            for z in [-30_000.0, 0.0, 30_000.0] {
                let p =
                    RegionFrame { center: a }.local_to_dir(30_000.0 + 1_000.0 * f64::from(k), z);
                for kind in [FieldKind::Inner, FieldKind::Apron] {
                    let (ta, tb) = (ga.sample_texel_in(kind, p), gb.sample_texel_in(kind, p));
                    let bits = |t: &Texel| (t.h.to_bits(), t.water_level_m.to_bits(), t.river);
                    assert_eq!(bits(&ta), bits(&tb), "{name}: {kind:?} probe {k}, {z}");
                    // As `assert_same_surface_but_dryness` in the generator's tests: the biome
                    // and the snowline's dryness raise read each region's own apron (R9, R27).
                    let (sa, sb) = (ta.surface, tb.surface);
                    assert_eq!(sa[1], sb[1], "{name}: era byte, probe {k}");
                    assert_eq!(
                        sa[3] & SURFACE_SHORE,
                        sb[3] & SURFACE_SHORE,
                        "{name}: shore"
                    );
                    if sa[3] & SURFACE_RAISE_STEPS == sb[3] & SURFACE_RAISE_STEPS {
                        assert_eq!(sa[2], sb[2], "{name}: ice, probe {k}");
                    }
                    rivers += usize::from(ta.river != RIVER_NONE);
                }
            }
        }
        println!("    {rivers} overlap probes on a river");
        if let Some((vlat, vlon)) = volcano {
            // A line of probes 100 m apart across the cone, east-west and north-south: both
            // regions read the same stamped ground, and the line does climb the edifice.
            let v = dir(vlat, vlon);
            let (vx, vz) = RegionFrame { center: a }.dir_to_local(v).unwrap();
            assert!(
                (vx - 50_000.0).abs() < 2_000.0 && vz.abs() < 2_000.0,
                "{name}: {vx}, {vz}"
            );
            let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
            for k in -50..=50 {
                let d = 100.0 * f64::from(k);
                for (x, z) in [(vx + d, vz), (vx, vz + d)] {
                    let p = RegionFrame { center: a }.local_to_dir(x, z);
                    let (ta, tb) = (
                        ga.sample_texel_in(FieldKind::Inner, p),
                        gb.sample_texel_in(FieldKind::Inner, p),
                    );
                    let bits = |t: &Texel| (t.h.to_bits(), t.water_level_m.to_bits(), t.river);
                    assert_eq!(bits(&ta), bits(&tb), "{name}: volcano probe {x}, {z}");
                    low = low.min(ta.h);
                    high = high.max(ta.h);
                }
            }
            println!("    volcano line: {low:.0} to {high:.0} m");
            assert!(
                high - low > 150.0,
                "{name}: the line misses the cone ({low} to {high} m)"
            );
        } else {
            assert!(rivers > 0, "{name}: no river in the overlap to compare");
        }
        app.world_mut().write_message(RegionLeaveRequested);
        app.update();
    }
}

/// M5 Task 5, Step 4: the holds of six time steps in a region over the real bake, younger from
/// the 2260 BCE stop near Mohenjo-daro through six consecutive cultural stops (1930 BCE to
/// 630 BCE), with the continental pass on and real (wall) time. Each step is a key press: the
/// view fades to full cover, holds until the stop's region (and its era's pass) is ready, and
/// fades back. Prints, per step, the hold (first frame at full cover to the first below it, as
/// the journey bench's `HoldClock`), the press to the region's generation, its wait for the
/// pass, and the pass's own wall time, for `docs/testing/m5/stops.md`. No renderer: the holds
/// are the CPU's part of the native ones.
///
/// The worktree has no globe data: point `TIMEFLY_REAL_ASSET_ROOT` at a folder whose `data`
/// links to the main checkout's `crates/timefly/assets/data`.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/; prints the cultural stops' holds"]
fn cultural_stop_holds_on_the_real_bake() {
    use timefly::cloud::CloudDensity;
    use timefly::fly_camera::FlyCameraPlugin;
    use timefly::navigation::{NavPhase, Navigation, RegionNavigationPlugin};
    use timefly::time::{GlobeTime, YOUNGER_KEY};

    let root = std::env::var_os("TIMEFLY_REAL_ASSET_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real data under {}; skipped", root.display());
        return;
    }
    let start = YearsBp(4285.0);
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        app.insert_resource(GlobeTime::at(start));
        add_hydro_sized(app, true, LatticeSizes::default());
    });
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_plugins((RegionNavigationPlugin, FlyCameraPlugin));
    let phase = |app: &App| app.world().resource::<Navigation>().phase;
    let deadline = |app: &App, since: Instant, what: &str| {
        assert!(
            since.elapsed() < Duration::from_secs(300),
            "{what}: still {:?} in {:?}",
            phase(app),
            state(app)
        );
    };
    let since = Instant::now();
    request(&mut app, 27.33, 68.14, start.0);
    while !(phase(&app) == NavPhase::Flying
        && state(&app) == RegionState::InRegion
        && active(&app).grid.spec.snapshot == start)
    {
        app.update();
        deadline(&app, since, "entering at 2260 BCE");
        std::thread::sleep(Duration::from_millis(1));
    }
    println!("entered at 2260 BCE in {:?}", since.elapsed());
    let mut holds = Vec::new();
    for step in 1..=6 {
        let generated_before = app.world().resource::<Seen>().generated.len();
        let finished_before = hydro_seen(&app).finished().len();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(YOUNGER_KEY);
        let pressed = Instant::now();
        app.update();
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(YOUNGER_KEY);
            keys.clear();
        }
        let age = app.world().resource::<GlobeTime>().years();
        let mut clock = timefly::bench::journey::HoldClock::default();
        let mut generated_at = None;
        loop {
            app.update();
            let now = pressed.elapsed().as_secs_f64();
            clock.observe(now, app.world().resource::<CloudDensity>().0);
            if generated_at.is_none()
                && app.world().resource::<Seen>().generated.len() > generated_before
            {
                generated_at = Some(now);
            }
            if phase(&app) == NavPhase::Flying && active(&app).grid.spec.snapshot == age {
                break;
            }
            deadline(&app, pressed, &format!("step {step} to {} years", age.0));
            std::thread::sleep(Duration::from_millis(1));
        }
        let region = *app.world().resource::<Seen>().generated.last().unwrap();
        let pass = hydro_seen(&app).finished()[finished_before..]
            .iter()
            .find(|f| f.age == age)
            .copied();
        let hold_ms = clock.hold_ms().unwrap_or(0.0);
        println!(
            "step {step} to {} years: hold {hold_ms:.0} ms; generated {:.0} ms after the press \
             (pass wait {} ms, region {} ms, hydrology {}); the stop's pass {}; back flying {:.0} ms",
            age.0,
            generated_at.unwrap_or(f64::NAN) * 1000.0,
            region.hydro_wait_ms,
            region.millis,
            region.hydrology,
            pass.map_or("cached or prefetched".to_string(), |p| format!(
                "{} ms wall",
                p.wall_ms
            )),
            pressed.elapsed().as_secs_f64() * 1000.0
        );
        holds.push(hold_ms);
    }
    println!(
        "holds: {:?} ms; the longest {:.0} ms",
        holds.iter().map(|h| h.round()).collect::<Vec<_>>(),
        holds.iter().copied().fold(0.0, f64::max)
    );
}

/// M5 Task 15: where the Indus low-flight skims go. Generates the real region at Mohenjo-daro in
/// 2260 BCE with its rivers and HYDE, places the settlement tiles round it, and prints every
/// site of a village or larger within 25 km (its place, tier and buildings), and where the
/// low-flight path is at the start, middle and end of its 5 m weave, for `bench/region`'s
/// `LOW_FLIGHT_REGIONS` and `docs/testing/m5/indus.md`.
#[test]
#[ignore = "needs the real bake, climate and tiles under assets/; prints the Indus bench poses"]
fn indus_bench_poses() {
    use timefly::bench::region::{LowPath, SCRIPT_SECS};
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::tiles::{SettlementSource, SettlementTileKey, place_settlement_tile};
    use timefly_core::geo::{geo_to_latlon, render_to_geo};
    use timefly_core::settlement::{Tier, bce_age};
    use timefly_core::terrain::LodSettings;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        use timefly::time::TimePlugin;
        app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
    });
    let age = bce_age(2260.0);
    request(&mut app, 27.32917, 68.13889, age.0);
    let deadline = Instant::now() + Duration::from_secs(900);
    while state(&app) != RegionState::InRegion {
        app.update();
        assert!(Instant::now() < deadline, "no region");
        std::thread::sleep(Duration::from_millis(2));
    }
    let region = active(&app);
    let grid = region.grid.clone();
    println!("hydrology: {:?}", generated(&app).hydrology);
    let steps = app.world().resource::<LandUse>().steps_for(age);
    let source = SettlementSource::of(grid.clone(), LodSettings::region(), steps, None);
    let basis = grid.spec.frame().basis();
    let latlon = |x: f64, z: f64| geo_to_latlon(render_to_geo(basis.local_to_dir(x, z)));
    let mut found = Vec::new();
    for iz in -7..7 {
        for ix in -7..7 {
            let layout = place_settlement_tile(&source, SettlementTileKey { ix, iz });
            for (site, _) in &layout.sites {
                if site.tier < Tier::Village {
                    continue;
                }
                let Some((x, z)) = basis.dir_to_local(site.centre) else {
                    continue;
                };
                if x.hypot(z) > 25_000.0 {
                    continue;
                }
                let buildings = layout
                    .buildings
                    .iter()
                    .filter(|b| {
                        (b.building.footprint.centre[0] - x)
                            .hypot(b.building.footprint.centre[1] - z)
                            < 2_000.0
                    })
                    .count();
                found.push((
                    x.hypot(z),
                    x,
                    z,
                    site.tier,
                    buildings,
                    site.buildings,
                    format!("{:?}", site.origin),
                ));
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (d, x, z, tier, near, buildings, origin) in &found {
        let (lat, lon) = latlon(*x, *z);
        println!(
            "site {origin} {tier:?} at x {x:.0} z {z:.0} ({d:.0} m; {lat:.5}, {lon:.5}), {buildings} buildings, {near} drawn within 2 km"
        );
    }
    let path = LowPath::plan();
    for t in [0.0, 15.0, 30.0, 37.5, 45.0, SCRIPT_SECS] {
        let p = path.at(t, |_, _| 0.0).pos_m;
        println!("low path at {t} s: x {:.0} z {:.0}", p.x, p.z);
    }
}

/// M5 Task 17: the settlements nearest a place on the real data, with the kit family and the
/// mesh each draws with, for the kit families' `region_tour` renders. `TIMEFLY_KIT_POSES` lists
/// `LAT,LON,AGE_YEARS` places separated by `;` (default: the camps' three climates).
#[test]
#[ignore = "probe: prints the settlements near a place; reads the real bake"]
fn kit_poses() {
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::meshes::MESHES;
    use timefly::settlement::tiles::{SettlementSource, SettlementTileKey, place_settlement_tile};
    use timefly_core::geo::{geo_to_latlon, render_to_geo};
    use timefly_core::terrain::LodSettings;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let places = std::env::var("TIMEFLY_KIT_POSES")
        .unwrap_or_else(|_| "48.9,16.6,26000;-12.5,131.0,6025;40.8,140.7,5025".to_string());
    for place in places.split(';') {
        let v: Vec<f64> = place
            .split(',')
            .map(|x| x.trim().parse().unwrap())
            .collect();
        let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
            use timefly::time::TimePlugin;
            app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
        });
        let age = YearsBp(v[2]);
        request(&mut app, v[0], v[1], age.0);
        let deadline = Instant::now() + Duration::from_secs(900);
        while state(&app) != RegionState::InRegion {
            app.update();
            assert!(Instant::now() < deadline, "no region");
            std::thread::sleep(Duration::from_millis(2));
        }
        let grid = active(&app).grid.clone();
        let steps = app.world().resource::<LandUse>().steps_for(age);
        let source = SettlementSource::of(grid.clone(), LodSettings::region(), steps, None);
        let basis = grid.spec.frame().basis();
        let mut found = Vec::new();
        for iz in -6..6 {
            for ix in -6..6 {
                let layout = place_settlement_tile(&source, SettlementTileKey { ix, iz });
                for (site, _) in &layout.sites {
                    let Some((x, z)) = basis.dir_to_local(site.centre) else {
                        continue;
                    };
                    let mut meshes: Vec<&str> = layout
                        .buildings
                        .iter()
                        .filter(|b| {
                            (b.building.footprint.centre[0] - x)
                                .hypot(b.building.footprint.centre[1] - z)
                                < 300.0
                        })
                        .map(|b| MESHES[usize::from(b.mesh)])
                        .collect();
                    meshes.sort_unstable();
                    meshes.dedup();
                    let family = &source.kits.family(site.kit).id;
                    found.push((x.hypot(z), x, z, site.tier, family.clone(), meshes));
                }
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("== {place}: {} sites", found.len());
        for (d, x, z, tier, family, meshes) in found.iter().take(12) {
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(*x, *z)));
            println!(
                "site {tier:?} {family} {meshes:?} at x {x:.0} z {z:.0} ({d:.0} m; {lat:.5},{lon:.5})"
            );
        }
    }
}

/// M5 Task 18: the densest market towns near candidate places on the real data, for the town
/// pose of the budgets. `TIMEFLY_DENSE_POSES` lists `LAT,LON,AGE_YEARS` places separated by `;`.
/// For each it places the 12 × 12 settlement tiles round the centre, times each placement (the
/// web places a tile on the main thread), and prints the tiers' counts, the slowest and busiest
/// tiles, and the market towns with the most buildings within the block tier's 2 km and the
/// full tier's 600 m.
#[test]
#[ignore = "probe: prints the densest market towns near a place; reads the real bake"]
fn dense_town_poses() {
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::tiles::{SettlementSource, SettlementTileKey, place_settlement_tile};
    use timefly_core::geo::{geo_to_latlon, render_to_geo};
    use timefly_core::settlement::Tier;
    use timefly_core::terrain::LodSettings;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let places = std::env::var("TIMEFLY_DENSE_POSES").unwrap_or_else(|_| "23.7,90.4,0".into());
    for place in places.split(';') {
        let v: Vec<f64> = place
            .split(',')
            .map(|x| x.trim().parse().unwrap())
            .collect();
        let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
            use timefly::time::TimePlugin;
            app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
        });
        let age = YearsBp(v[2]);
        request(&mut app, v[0], v[1], age.0);
        let deadline = Instant::now() + Duration::from_secs(900);
        while state(&app) != RegionState::InRegion {
            app.update();
            assert!(Instant::now() < deadline, "no region");
            std::thread::sleep(Duration::from_millis(2));
        }
        let grid = active(&app).grid.clone();
        let steps = app.world().resource::<LandUse>().steps_for(age);
        let source = SettlementSource::of(grid.clone(), LodSettings::region(), steps, None);
        let basis = grid.spec.frame().basis();
        let mut towns = Vec::new();
        let mut all: Vec<[f64; 2]> = Vec::new();
        let mut tiers = [0usize; 5];
        let mut times = Vec::new();
        for iz in -6..6 {
            for ix in -6..6 {
                let t0 = Instant::now();
                let layout = place_settlement_tile(&source, SettlementTileKey { ix, iz });
                let ms = t0.elapsed().as_secs_f64() * 1e3;
                times.push((ms, layout.buildings.len(), layout.sites.len(), ix, iz));
                for (site, _) in &layout.sites {
                    tiers[site.tier as usize] += 1;
                    if site.tier >= Tier::MarketTown
                        && let Some((x, z)) = basis.dir_to_local(site.centre)
                    {
                        towns.push((x, z, site.tier, site.buildings));
                    }
                }
                all.extend(layout.buildings.iter().map(|b| b.building.footprint.centre));
            }
        }
        times.sort_by(|a, b| b.0.total_cmp(&a.0));
        let total: f64 = times.iter().map(|t| t.0).sum();
        println!(
            "== {place}: {} buildings; tiers (camp..town) {tiers:?}; placing {total:.0} ms, \
             median {:.1} ms",
            all.len(),
            times[times.len() / 2].0
        );
        for (ms, b, s, ix, iz) in times.iter().take(3) {
            println!("slow tile ({ix}, {iz}): {ms:.1} ms, {s} sites, {b} buildings");
        }
        let busiest = times.iter().map(|t| t.1).max().unwrap_or(0);
        println!("busiest tile: {busiest} buildings");
        let near = |x: f64, z: f64, r: f64| {
            all.iter()
                .filter(|c| (c[0] - x).hypot(c[1] - z) < r)
                .count()
        };
        let mut ranked: Vec<_> = towns
            .iter()
            .map(|&(x, z, tier, b)| (near(x, z, 2_000.0), near(x, z, 600.0), x, z, tier, b))
            .collect();
        ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
        for (n2, n6, x, z, tier, b) in ranked.iter().take(4) {
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(*x, *z)));
            println!(
                "town {tier:?} ({b} buildings) at x {x:.0} z {z:.0} ({lat:.5},{lon:.5}): \
                 {n2} within 2 km, {n6} within 600 m"
            );
        }
    }
}

/// M5 Task 18: the web's settlement placement keeps within `WEB_SETTLEMENT_BUDGET_MS` at the
/// densest poses. The web places tiles a step at a time on the main thread ([`TileJob`]), each
/// frame stepping while the budget lasts and stopping before a step as long as the longest of
/// late would overrun it (`STEP_ESTIMATE_DECAY`, `STEP_HEADROOM`). This replays that over the 6 × 6 tiles round
/// each pose, timing every step natively (a long one again on copies of the job, keeping the
/// least, as the cloud's shared CPU interrupts some), and prints the frames' times and the
/// longest steps.
/// It fails if a frame's placement exceeds the budget, except for a frame that lays out a
/// documented city's plan in its one step (ruling R36), which must stay within
/// `CITY_LAYOUT_MS`. `TIMEFLY_WEB_POSES` lists `LAT,LON,AGE_YEARS` places separated by `;`
/// (default: the Ganges town of today and Mohenjo-daro).
#[test]
#[ignore = "needs the real bake, climate and tiles under assets/; times the web's placement"]
fn web_settlement_budget() {
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::tiles::{
        STEP_ESTIMATE_DECAY, STEP_HEADROOM, SettlementSource, SettlementTileKey, TileJob,
        WEB_SETTLEMENT_BUDGET_MS,
    };
    // A documented city's plan in one step (ruling R36), at most (ms).
    const CITY_LAYOUT_MS: f64 = 6.0;
    use timefly_core::terrain::LodSettings;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let places = std::env::var("TIMEFLY_WEB_POSES")
        .unwrap_or_else(|_| "25.68683,85.09301,0;27.29365,68.13889,4285".into());
    let budget = Duration::from_secs_f64(WEB_SETTLEMENT_BUDGET_MS / 1000.0);
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    // As the app does at startup.
    let t = Instant::now();
    timefly::settlement::warm_settlement_tables();
    println!("tables warmed in {:.0} ms", ms(t.elapsed()));
    let mut over = Vec::new();
    for place in places.split(';') {
        let v: Vec<f64> = place
            .split(',')
            .map(|x| x.trim().parse().unwrap())
            .collect();
        let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
            use timefly::time::TimePlugin;
            app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
        });
        let age = YearsBp(v[2]);
        request(&mut app, v[0], v[1], age.0);
        let deadline = Instant::now() + Duration::from_secs(900);
        while state(&app) != RegionState::InRegion {
            app.update();
            assert!(Instant::now() < deadline, "no region");
            std::thread::sleep(Duration::from_millis(2));
        }
        let grid = active(&app).grid.clone();
        let steps = app.world().resource::<LandUse>().steps_for(age);
        let source = SettlementSource::of(grid.clone(), LodSettings::region(), steps, None);
        // The region's own background work would time-share the steps (the web has no other
        // threads): drop it and let the pools drain.
        drop(app);
        std::thread::sleep(Duration::from_secs(2));
        let mut frames: Vec<Duration> = Vec::new();
        let mut longest_step = Duration::ZERO;
        let mut estimate = Duration::ZERO;
        let mut city_frames = Vec::new();
        let mut buildings = 0;
        let mut worst_tile = (0, SettlementTileKey { ix: 0, iz: 0 });
        for iz in -3..3 {
            for ix in -3..3 {
                let key = SettlementTileKey { ix, iz };
                let mut job: Option<TileJob> = None;
                let mut tile_frames = 0;
                // One frame: steps while the budget lasts, as `update_settlement_tiles` does.
                'frames: loop {
                    tile_frames += 1;
                    // The frame's time: its steps' (each as retimed).
                    let mut spent = Duration::ZERO;
                    let mut longest = estimate.mul_f64(STEP_ESTIMATE_DECAY);
                    let (mut city, mut stepped, mut done) = (false, false, false);
                    loop {
                        if spent >= budget
                            || (stepped && spent + longest.mul_f64(STEP_HEADROOM) > budget)
                        {
                            break;
                        }
                        stepped = true;
                        let fresh = job.is_none();
                        let j = job.get_or_insert_with(|| TileJob::new(&source, key));
                        let stage = if fresh { "new" } else { j.stage() };
                        let before = j.clone();
                        let t = Instant::now();
                        done = j.step(&source);
                        let mut step = t.elapsed();
                        // The cloud's CPU is shared, so a step the host interrupted reads long:
                        // a long step is timed again on copies of the job, keeping the least.
                        if step > budget / 4 {
                            for _ in 0..3 {
                                let mut again = before.clone();
                                let t = Instant::now();
                                again.step(&source);
                                step = step.min(t.elapsed());
                            }
                        }
                        if step > budget / 2 {
                            println!("long step: {key:?} {stage} {:.3} ms", ms(step));
                        }
                        // A documented city's plan (more buildings than any lattice site).
                        city |= stage == "layout" && step > budget;
                        spent += step;
                        longest = longest.max(step);
                        longest_step = longest_step.max(step);
                        if done {
                            buildings += job.take().unwrap().finish().buildings.len();
                            break;
                        }
                    }
                    estimate = longest;
                    if city {
                        city_frames.push(spent);
                    } else {
                        frames.push(spent);
                    }
                    if done {
                        break 'frames;
                    }
                }
                worst_tile = worst_tile.max((tile_frames, key));
            }
        }
        frames.sort();
        let p95 = frames[frames.len() * 95 / 100];
        let worst = *frames.last().unwrap();
        println!(
            "== {place}: {buildings} buildings over {} frames; frame p95 {:.3} ms, worst {:.3} ms; \
             longest step {:.3} ms; slowest tile {:?} over {} frames",
            frames.len(),
            ms(p95),
            ms(worst),
            ms(longest_step),
            worst_tile.1,
            worst_tile.0
        );
        if worst > budget {
            over.push(format!("{place}: worst frame {:.3} ms", ms(worst)));
        }
        for f in &city_frames {
            println!("a city's plan: {:.3} ms", ms(*f));
            if ms(*f) > CITY_LAYOUT_MS {
                over.push(format!("{place}: a city's plan took {:.3} ms", ms(*f)));
            }
        }
    }
    assert!(over.is_empty(), "over the web's budget: {over:?}");
}

/// Playgrounds (2026-12-14): the playgrounds that stand round each pose's centre, with a
/// `region_tour --batch` line looking at the one nearest [`PLAY_SHOT_M`] away.
/// `TIMEFLY_PLAY_POSES` is `LAT,LON,AGE_YEARS;…` (default: London's East End at 1929).
#[test]
#[ignore = "probe: prints a region's playgrounds and shot lines; reads the real bake"]
fn playground_spots() {
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::tiles::{SettlementSource, SettlementTileKey, place_settlement_tile};
    use timefly_core::terrain::LodSettings;
    /// How far from the centre the shot's playground should be, about its eye height.
    const PLAY_SHOT_M: f64 = 160.0;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let poses = std::env::var("TIMEFLY_PLAY_POSES").unwrap_or_else(|_| "51.5205,-0.0590,97".into());
    for (n, pose) in poses
        .split(';')
        .filter(|p| !p.trim().is_empty())
        .enumerate()
    {
        let v: Vec<f64> = pose.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
            use timefly::time::TimePlugin;
            app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
        });
        let age = YearsBp(v[2]);
        request(&mut app, v[0], v[1], age.0);
        let deadline = Instant::now() + Duration::from_secs(900);
        while state(&app) != RegionState::InRegion {
            app.update();
            assert!(Instant::now() < deadline, "no region");
            std::thread::sleep(Duration::from_millis(2));
        }
        let grid = active(&app).grid.clone();
        let steps = app.world().resource::<LandUse>().steps_for(age);
        let source = SettlementSource::of(grid, LodSettings::region(), steps, None);
        let mut spots = Vec::new();
        for iz in -2..2 {
            for ix in -2..2 {
                let tile = place_settlement_tile(&source, SettlementTileKey { ix, iz });
                spots.extend(tile.playgrounds.into_iter().map(|p| p.play));
            }
        }
        println!("pose {pose}: {} playgrounds", spots.len());
        for p in &spots {
            let [x, z] = p.park.centre;
            let bearing = x.atan2(-z).to_degrees().rem_euclid(360.0);
            println!(
                "  {:?} at x {x:.0} z {z:.0}: {:.0} m, bearing {bearing:.0}",
                p.era,
                x.hypot(z)
            );
        }
        let best = spots.iter().min_by(|a, b| {
            let off = |p: &&timefly_core::settlement::city::playgrounds::Playground| {
                (p.park.centre[0].hypot(p.park.centre[1]) - PLAY_SHOT_M).abs()
            };
            off(a).total_cmp(&off(b))
        });
        if let Some(p) = best {
            let [x, z] = p.park.centre;
            let bearing = x.atan2(-z).to_degrees().rem_euclid(360.0);
            let agl = x.hypot(z).clamp(80.0, 300.0);
            println!(
                "shot: target/claude-renders/playgrounds 1280x720 {},{},{} play-{n} shaded {agl:.0} --heading={bearing:.0} --pitch=-50",
                v[0], v[1], v[2]
            );
        }
    }
}

/// M5 Task 17 follow-up (the Fiji render showed trunks among the houses): the plants placed in
/// the clearing of the site nearest a place, by class and height. `TIMEFLY_CLEARING_POSE` is
/// `LAT,LON,AGE_YEARS` (default: the Fiji render's village).
#[test]
#[ignore = "probe: prints the plants in a site's clearing; reads the real bake"]
fn clearing_plants() {
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::tiles::{SettlementSource, SettlementTileKey, place_settlement_tile};
    use timefly_core::settlement::SettlementField;
    use timefly_core::terrain::LodSettings;
    use timefly_core::vegetation::kinds::SizeClass;
    use timefly_core::vegetation::place::{PlantField, class_tile_m, place_tile};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let pose =
        std::env::var("TIMEFLY_CLEARING_POSE").unwrap_or_else(|_| "-17.87037,177.97474,725".into());
    let v: Vec<f64> = pose.split(',').map(|x| x.trim().parse().unwrap()).collect();
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        use timefly::time::TimePlugin;
        app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
    });
    let age = YearsBp(v[2]);
    request(&mut app, v[0], v[1], age.0);
    let deadline = Instant::now() + Duration::from_secs(900);
    while state(&app) != RegionState::InRegion {
        app.update();
        assert!(Instant::now() < deadline, "no region");
        std::thread::sleep(Duration::from_millis(2));
    }
    let grid = active(&app).grid.clone();
    let steps = app.world().resource::<LandUse>().steps_for(age);
    let source = SettlementSource::of(grid.clone(), LodSettings::region(), steps, None);
    let basis = grid.spec.frame().basis();
    let mut sites = Vec::new();
    for iz in -2..2 {
        for ix in -2..2 {
            sites.extend(place_settlement_tile(&source, SettlementTileKey { ix, iz }).sites);
        }
    }
    let field = SettlementField::new(&basis, &sites);
    let nearest = field
        .buildings()
        .iter()
        .min_by(|a, b| {
            let d = |b: &&timefly_core::settlement::Building| {
                b.footprint.centre[0].hypot(b.footprint.centre[1])
            };
            d(a).total_cmp(&d(b))
        })
        .expect("a building near the centre");
    let [cx, cz] = nearest.footprint.centre;
    println!(
        "{} sites; nearest building at x {cx:.0} z {cz:.0}",
        sites.len()
    );
    let plain = PlantField::new(&grid, LodSettings::region());
    let with = PlantField {
        settlements: Some(&field),
        ..plain
    };
    for class in [SizeClass::Tree, SizeClass::Shrub] {
        let step = class_tile_m(class);
        let (mut cleared, mut near, mut tall, mut total) = (0, 0, 0, 0);
        let mut kinds = std::collections::BTreeMap::new();
        let k0 = ((cx - 400.0) / step).floor() as i64;
        let j0 = ((cz - 400.0) / step).floor() as i64;
        for k in k0..k0 + (800.0 / step) as i64 + 1 {
            for j in j0..j0 + (800.0 / step) as i64 + 1 {
                let t = timefly_core::vegetation::lattice::TileRect {
                    min_m: [step * k as f64, step * j as f64],
                    size_m: step,
                };
                for p in place_tile(&with, class, t) {
                    let (x, z) = (p.local_m.x, p.local_m.z);
                    if (x - cx).hypot(z - cz) > 400.0 {
                        continue;
                    }
                    total += 1;
                    if field.cleared(x, z) {
                        cleared += 1;
                        *kinds.entry(format!("{:?}", p.kind)).or_insert(0) += 1;
                        if p.height_m > 4.0 {
                            tall += 1;
                        }
                    }
                    if field.buildings_near(x, z, 15.0).next().is_some() {
                        near += 1;
                    }
                }
            }
        }
        println!(
            "{class:?}: {total} within 400 m, {cleared} in clearings ({tall} over 4 m), {near} within 15 m of a building; in clearings by kind {kinds:?}"
        );
    }
}

/// M5 Task 15 (the owner saw the town skim slam into a wall): the low-flight bench's
/// Mohenjo-daro town skim over the real layout. Generates the bench region, places the
/// settlement tiles under the low path, flies the path's frames at 60 fps through
/// `follow_low_path` against the buildings near the fly, as the bench does, and prints the
/// bounces and the height profile over the skim and the weave: how high above the ground, and
/// whether below the roofs round it (dipped into a yard or street).
#[test]
#[ignore = "needs the real bake, climate and tiles under assets/; prints the town skim's profile"]
fn indus_town_low_path() {
    use timefly::bench::region::path::{SEGMENT_SECS, follow_low_path};
    use timefly::bench::region::{LowPath, SCRIPT_SECS};
    use timefly::fly_camera::{Obstacle, flight_surface_m};
    use timefly::landuse::{LandUse, LandUsePlugin};
    use timefly::settlement::tiles::{SettlementSource, SettlementTileKey, place_settlement_tile};
    use timefly_core::settlement::bce_age;
    use timefly_core::terrain::LodSettings;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        use timefly::time::TimePlugin;
        app.add_plugins((TimePlugin, HydroPlugin, LandUsePlugin));
    });
    let age = bce_age(2260.0);
    // `LOW_FLIGHT_REGIONS`' Mohenjo-daro town.
    request(&mut app, 27.29365, 68.13889, age.0);
    let deadline = Instant::now() + Duration::from_secs(900);
    while state(&app) != RegionState::InRegion {
        app.update();
        assert!(Instant::now() < deadline, "no region");
        std::thread::sleep(Duration::from_millis(2));
    }
    let grid = active(&app).grid.clone();
    let settings = LodSettings::region();
    let surface = |x: f64, z: f64| flight_surface_m(&grid, &settings, x, z);
    let path = LowPath::plan();
    let track: Vec<_> = (0..=(SCRIPT_SECS * 4.0) as u32)
        .map(|i| path.at(i as f32 / 4.0, |_, _| 0.0).pos_m)
        .collect();
    let steps = app.world().resource::<LandUse>().steps_for(age);
    let source = SettlementSource::of(grid.clone(), settings, steps, None);
    let mut buildings: Vec<Obstacle> = Vec::new();
    for iz in -7..7 {
        for ix in -7..7 {
            let layout = place_settlement_tile(&source, SettlementTileKey { ix, iz });
            for b in &layout.buildings {
                let c = b.building.footprint.centre;
                if track.iter().any(|p| (p.x - c[0]).hypot(p.z - c[1]) < 80.0) {
                    buildings.extend(b.obstacles());
                }
            }
        }
    }
    println!(
        "{} building parts within 80 m of the track",
        buildings.len()
    );
    let dt = 1.0 / 60.0;
    let mut state_ = path.at(0.0, surface);
    let (mut t, mut bumps, mut dipped, mut low_frames) = (0.0f32, 0usize, 0usize, 0usize);
    let mut last_print = -1.0f32;
    while t < SCRIPT_SECS {
        t = (t + dt).min(SCRIPT_SECS);
        let near: Vec<Obstacle> = buildings
            .iter()
            .copied()
            .filter(|o| o.xz().distance(state_.pos_m.xz()) <= 50.0)
            .collect();
        let (next, bump) = follow_low_path(&path, state_, t, dt, surface, &near, &[]);
        bumps += usize::from(bump.is_some());
        let p = next.pos_m;
        let ground = surface(p.x, p.z);
        // The tallest roof within 10 m that the fly is not over.
        let roof_round = near
            .iter()
            .filter(|o| o.ground_distance_m(p.xz()) < 10.0)
            .map(|o| o.top_m())
            .fold(f64::NEG_INFINITY, f64::max);
        let over = near.iter().any(|o| o.ground_distance_m(p.xz()) == 0.0);
        let below_roofs = !over && p.y < roof_round;
        if (SEGMENT_SECS..3.0 * SEGMENT_SECS).contains(&t) {
            low_frames += 1;
            dipped += usize::from(below_roofs);
            if t - last_print >= 0.5 {
                last_print = t;
                println!(
                    "{t:5.1} s: {:5.2} m above the ground, roofs round {}, {}{}",
                    p.y - ground,
                    if roof_round.is_finite() {
                        format!("{:5.2} m", roof_round - ground)
                    } else {
                        "none".to_string()
                    },
                    if over { "over a roof" } else { "in the open" },
                    if below_roofs { ", below the roofs" } else { "" }
                );
            }
        }
        state_ = next;
    }
    println!(
        "bounces {bumps}; below the roofs round it in {dipped} of {low_frames} skim and weave frames"
    );
}

/// M5 Task 21 (owner, 2026-12-05: "Both: fast in CI, regions by hand"): every vessel table
/// entry drawn in a region, in one run. For each entry, youngest stop of its era first, the
/// region at its water's start (a river's `from`, a lane's first waypoint, a lake's point) is
/// generated, the entry's route found on the era's pass and traced as the region draws it
/// ([`trace_routes`]); the entry passes where some path is drawn and its boats, sampled every
/// 100 m along every path, lie on drawn water. `TIMEFLY_VESSELS` (comma-separated ids) limits
/// the run. Prints one line per entry and the failures at the end; on the MANUAL list.
#[test]
#[ignore = "needs the real bake, climate and tiles under assets/; every vessel drawn in a region"]
fn every_vessel_is_drawn_on_water_in_its_region() {
    use timefly::ships::{VesselRoutes, route_in_region, trace_routes, vessel_route};
    use timefly_core::deep_time::StopCatalog;
    use timefly_core::maritime::drawn::{DrawnWater, drawn_water_at};
    use timefly_core::maritime::{Water, shipped_vessels};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let only: Option<Vec<String>> = std::env::var("TIMEFLY_VESSELS")
        .ok()
        .map(|s| s.split(',').map(|x| x.trim().to_string()).collect());
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        use timefly::time::TimePlugin;
        app.add_plugins((TimePlugin, HydroPlugin));
    });
    let vessels = shipped_vessels();
    let mut stops: Vec<YearsBp> = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    let latlon = |g: timefly_core::geo::GeoDir| timefly_core::geo::geo_to_latlon(g);
    let mut failed = Vec::new();
    let started = Instant::now();
    // Youngest first stop first, so consecutive entries share the era's pass.
    let mut order: Vec<usize> = (0..vessels.len()).collect();
    let first_stop = |v: &timefly_core::maritime::Vessel| {
        stops
            .iter()
            .find(|a| v.in_era(**a))
            .map_or(f64::MAX, |a| a.0)
    };
    order.sort_by(|&a, &b| first_stop(&vessels[a]).total_cmp(&first_stop(&vessels[b])));
    for k in order {
        let v = &vessels[k];
        if only.as_ref().is_some_and(|o| !o.contains(&v.id)) {
            continue;
        }
        let at = match &v.water {
            // On canals dated by their own table, or a harbour's own routes.
            Water::Boating { .. } | Water::Ferries { .. } => continue,
            Water::River { from, .. } => *from,
            Water::Lake { at, .. } => *at,
            Water::Coast { points, .. } | Water::SeaLane { points, .. } => points[0],
        };
        let (lat, lon) = latlon(at);
        let mut verdict: Option<String> = None;
        let mut why = Vec::new();
        for &stop in stops.iter().filter(|&&a| v.in_era(a)).take(4) {
            if state(&app) != RegionState::Globe {
                app.world_mut().write_message(RegionLeaveRequested);
                let deadline = Instant::now() + Duration::from_secs(60);
                while state(&app) != RegionState::Globe {
                    app.update();
                    assert!(Instant::now() < deadline, "{} was not left", v.id);
                }
            }
            request(&mut app, lat, lon, stop.0);
            let deadline = Instant::now() + Duration::from_secs(900);
            while state(&app) != RegionState::InRegion {
                app.update();
                assert!(
                    Instant::now() < deadline,
                    "{}: no region at {}",
                    v.id,
                    stop.0
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            let grid = active(&app).grid.clone();
            let era = loop {
                match app.world().resource::<HydroCache>().status(stop) {
                    timefly::hydro::HydroStatus::Ready(e) => break e,
                    timefly::hydro::HydroStatus::Failed => panic!("{}: pass failed", v.id),
                    _ => {
                        app.update();
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
            };
            let route = match vessel_route(v, &era) {
                Ok(r) => r,
                Err(e) => {
                    why.push(format!("{:.0} ya: no route ({e:?})", stop.0));
                    continue;
                }
            };
            let km = route.length_m() / 1e3;
            // The route's length inside the region's inner field, short of the trace's margin.
            let half = timefly_core::region::REGION_SIZE_M / 2.0 - timefly::ships::EDGE_MARGIN_M;
            let within = |p: bevy::math::DVec2| p.x.abs().max(p.y.abs()) < half;
            let inside_km = route_in_region(&grid, &route)
                .iter()
                .flat_map(|pts| pts.windows(2))
                .filter(|w| within(w[0]) && within(w[1]))
                .map(|w| w[0].distance(w[1]))
                .sum::<f64>()
                / 1e3;
            let routes = VesselRoutes {
                age: Some(stop),
                routes: vec![(k, Ok(route))],
            };
            let shown = trace_routes(&grid, &routes);
            let (mut samples, mut dry, mut drawn_m) = (0usize, 0usize, 0.0);
            let mut first_dry = None;
            for s in &shown {
                let len = s.path.length_m();
                drawn_m += len;
                let n = (len / 100.0).ceil().max(1.0) as usize;
                for i in 0..=n {
                    let (p, _) = s.path.at(len * i as f64 / n as f64);
                    samples += 1;
                    if drawn_water_at(&grid, p) == DrawnWater::Dry {
                        dry += 1;
                        first_dry.get_or_insert(p);
                    }
                }
            }
            let line = format!(
                "{:.0} ya: {} path(s), {:.1} km drawn of a {km:.0} km route ({inside_km:.0} km \
                 of it in the region), {dry} of {samples} samples on dry ground",
                stop.0,
                shown.len(),
                drawn_m / 1e3
            );
            // A river drawn along less than half its course through the region (the Thames
            // at London, 2026-12-05) shows its boats on a stub.
            let short = matches!(v.water, Water::River { .. })
                && inside_km > 10.0
                && drawn_m / 1e3 < 0.5 * inside_km;
            if short {
                failed.push(format!(
                    "{}: {line}; drawn along under half its course",
                    v.id
                ));
            }
            if dry * 50 > samples {
                let basis = grid.spec.frame().basis();
                let where_dry = first_dry.map(|p| {
                    timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
                        basis.local_to_dir(p.x, p.y),
                    ))
                });
                failed.push(format!("{}: {line}; first dry at {where_dry:?}", v.id));
            }
            verdict = Some(line);
            break;
        }
        match verdict {
            Some(line) => println!("{} ({}): {line}", v.id, v.water.kind()),
            None => {
                println!(
                    "{} ({}): NOT DRAWN: {}",
                    v.id,
                    v.water.kind(),
                    why.join("; ")
                );
                failed.push(format!(
                    "{}: not drawn at any stop: {}",
                    v.id,
                    why.join("; ")
                ));
            }
        }
    }
    println!(
        "{} entries in {:.0} s; {} failures",
        vessels.len(),
        started.elapsed().as_secs_f64(),
        failed.len()
    );
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Landmark plan Task 23 follow-up: why a surface laid on a pad (St. Peter's piazza) doesn't
/// show. `TIMEFLY_SEAT_PROBE` lists `LAT,LON,AGE_YEARS,ID` places separated by `;`. For each it
/// enters the region and prints the landmark's pad (grid-graded or analytic, its level), its seat,
/// and the drawn ground over its footprint at LODs 0, 3 and 5, with the detail ecology.
#[test]
#[ignore = "probe: prints a landmark's pad, seat and drawn ground; reads the real bake"]
fn landmark_seat_probe() {
    use timefly_core::terrain::drawn_ground::detail_ecology;
    use timefly_core::terrain::{LodSettings, drawn_ground_m};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let places = std::env::var("TIMEFLY_SEAT_PROBE")
        .unwrap_or_else(|_| "41.896,12.474,0,st-peters-basilica".to_string());
    for place in places.split(';') {
        let v: Vec<&str> = place.split(',').map(str::trim).collect();
        let (lat, lon, years, id) = (
            v[0].parse::<f64>().unwrap(),
            v[1].parse::<f64>().unwrap(),
            v[2].parse::<f64>().unwrap(),
            v[3],
        );
        let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
            use timefly::time::TimePlugin;
            app.add_plugins((TimePlugin, HydroPlugin));
        });
        request(&mut app, lat, lon, years);
        let deadline = Instant::now() + Duration::from_secs(900);
        while state(&app) != RegionState::InRegion {
            app.update();
            assert!(Instant::now() < deadline, "no region");
            std::thread::sleep(Duration::from_millis(2));
        }
        let grid = active(&app).grid.clone();
        let settings = LodSettings::region();
        let placed = timefly_core::landmarks::for_region(&grid.spec);
        let Some(p) = placed.iter().find(|p| p.entry.id == id) else {
            println!("== {place}: {id} not placed");
            continue;
        };
        let step = grid.inner.size_m / f64::from(grid.inner.res() - 1);
        println!(
            "== {place}: {id} stage {} centre {:.1},{:.1} half {:.1},{:.1} step {step:.1} grid-graded {}",
            p.stage.from,
            p.centre.x,
            p.centre.y,
            p.half.x,
            p.half.y,
            2.0 * p.half.min_element() >= timefly_core::works::GRID_PAD_TEXELS * step
        );
        for c in grid.ground_features() {
            let [x, z] = c.centre;
            let (r, rim) = (c.half_span_m, c.elevation_m);
            if c.is_pad() && (f64::from(x) - p.centre.x).hypot(f64::from(z) - p.centre.y) < 50.0 {
                println!(
                    "pad crater at {x:.1},{z:.1} r {r:.1} level {rim:.2} shape {:?}",
                    c.shape
                );
            }
        }
        let near = grid
            .ground_features()
            .iter()
            .filter(|c| {
                let [x, z] = c.centre;
                (f64::from(x) - p.centre.x)
                    .abs()
                    .max((f64::from(z) - p.centre.y).abs())
                    <= f64::from(c.reach())
            })
            .count();
        println!("craters reaching the centre: {near}");
        let seat = timefly::landmarks::seat_m(&grid, &settings, p);
        println!("seat {seat:.2}");
        for v in [-0.9, -0.5, 0.0, 0.5, 0.9] {
            for u in [-0.9, -0.5, 0.0, 0.3, 0.64, 0.9] {
                let q = p.centre + p.axis * (u * p.half.x) + p.axis.perp() * (v * p.half.y);
                let g: Vec<String> = [0u32, 3, 5]
                    .iter()
                    .map(|&l| {
                        format!(
                            "{:+.2}",
                            f64::from(drawn_ground_m(&grid, &settings, q.x, q.y, l)) - seat
                        )
                    })
                    .collect();
                let [rough, fade] = detail_ecology(&grid, q.x, q.y);
                println!(
                    "u {u:+.2} v {v:+.2}: ground over seat lod0/3/5 {} rough {rough:.2} fade {fade:.2}",
                    g.join(" ")
                );
            }
        }
    }
}

/// A probe of the drawn ground and water over a lattice of places (the Black Canyon gorge,
/// 2026-12-11): `TIMEFLY_GROUND_PROBE` is `LAT,LON,AGE_YEARS,HALF_M,STEP_M,OUT` — the region
/// at `LAT,LON` and that age, and a square lattice `HALF_M` either side of it every `STEP_M`
/// metres (east and north), written to the CSV `OUT` as `lat,lon,ground_m,water_m` (the drawn
/// ground at LOD 0 and the blended water surface).
#[test]
#[ignore = "probe: writes the drawn ground and water round a place; reads the real bake"]
fn ground_profile_probe() {
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::terrain::{LodSettings, blended_surface_m, drawn_ground_m};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if !root.join(TILE_MANIFEST_PATH).exists() {
        eprintln!("no real tiles under {}; skipped", root.display());
        return;
    }
    let Ok(spec) = std::env::var("TIMEFLY_GROUND_PROBE") else {
        eprintln!("TIMEFLY_GROUND_PROBE unset; skipped");
        return;
    };
    let v: Vec<&str> = spec.split(',').map(str::trim).collect();
    let num = |i: usize| v[i].parse::<f64>().unwrap();
    let (lat, lon, years, half, step, out) = (num(0), num(1), num(2), num(3), num(4), v[5]);
    let mut app = region_app_with(&root, RegionSettings::default(), None, |app| {
        use timefly::time::TimePlugin;
        app.add_plugins((TimePlugin, HydroPlugin));
    });
    request(&mut app, lat, lon, years);
    let deadline = Instant::now() + Duration::from_secs(900);
    while state(&app) != RegionState::InRegion {
        app.update();
        assert!(Instant::now() < deadline, "no region");
        std::thread::sleep(Duration::from_millis(2));
    }
    let grid = active(&app).grid.clone();
    let settings = LodSettings::region();
    let basis = grid.spec.frame().basis();
    let (m_lat, m_lon) = (111_195.0, 111_195.0 * lat.to_radians().cos());
    let n = (half / step).round() as i64;
    let mut csv = String::from("lat,lon,ground_m,water_m\n");
    for j in -n..=n {
        for i in -n..=n {
            let (plat, plon) = (lat + j as f64 * step / m_lat, lon + i as f64 * step / m_lon);
            let dir = geo_to_render(latlon_to_geo(plat, plon));
            let Some((x, z)) = basis.dir_to_local(dir) else {
                continue;
            };
            let g = drawn_ground_m(&grid, &settings, x, z, 0);
            let w = blended_surface_m(&grid, x, z);
            csv.push_str(&format!("{plat:.6},{plon:.6},{g:.1},{w:.1}\n"));
        }
    }
    std::fs::write(out, csv).unwrap();
    println!("ground probe: wrote {out}");
}

/// The approach (a descending globe fly's region, owner's ask 2026-12-13) generates in the
/// background on the globe, and the dive's enter request for the same spec shows it without a
/// second generation: from `PendingRegion` once it is ready.
#[test]
fn a_dive_shows_its_ready_approach_without_generating_again() {
    let mut app = region_app(&tiny_root(), SMALL);
    request_for(&mut app, RequestPurpose::Approach, 0.0, 0.0, 0.0);
    run_until_pending(&mut app);
    assert_eq!(state(&app), RegionState::Globe, "the globe stays on screen");
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert!(app.world().resource::<Seen>().entered.is_empty());

    request(&mut app, 0.0, 0.0, 0.0);
    let deadline = Instant::now() + REGION_TIMEOUT;
    while state(&app) != RegionState::InRegion {
        app.update();
        assert!(Instant::now() < deadline, "the approach was never shown");
    }
    settle(&mut app, 50);
    let seen = app.world().resource::<Seen>();
    assert_eq!(
        seen.generated.len(),
        1,
        "one generation: {:?}",
        seen.generated
    );
    assert_eq!(seen.entered.len(), 1);
    assert!(centred(&active(&app), 0.0, 0.0));
    assert!(pending(&app).is_none());
    assert!(
        seen.outcomes
            .iter()
            .any(|o| o.purpose == RequestPurpose::Enter
                && matches!(o.result, timefly::region::RegionResult::Shown(_))),
        "{:?}",
        seen.outcomes
    );
}

/// ...and the job itself, while it still generates: it carries on as the dive's.
#[test]
fn a_dive_adopts_its_approach_in_flight() {
    let mut app = region_app(&tiny_root(), SMALL);
    request_for(&mut app, RequestPurpose::Approach, 0.0, 0.0, 0.0);
    app.update();
    request(&mut app, 0.0, 0.0, 0.0);
    run_until(&mut app, RegionState::InRegion);
    settle(&mut app, 50);
    let seen = app.world().resource::<Seen>();
    assert_eq!(
        seen.generated.len(),
        1,
        "one generation: {:?}",
        seen.generated
    );
    assert_eq!(seen.entered.len(), 1);
    assert!(centred(&active(&app), 0.0, 0.0));
}

/// A dive somewhere else replaces the approach: its job or region goes, the dive's own comes.
#[test]
fn a_dive_elsewhere_replaces_the_approach() {
    let mut app = region_app(&tiny_root(), SMALL);
    request_for(&mut app, RequestPurpose::Approach, 0.0, 0.0, 0.0);
    run_until_pending(&mut app);
    request(&mut app, 0.0, 0.3, 0.0);
    run_until(&mut app, RegionState::InRegion);
    assert!(centred(&active(&app), 0.0, 0.3));
    assert!(pending(&app).is_none(), "the approach's region is dropped");
}

/// Cancelling the approach (a climb, a new snapshot) drops its region and leaves the globe be.
#[test]
fn a_cancelled_approach_leaves_nothing_behind() {
    let mut app = region_app(&tiny_root(), SMALL);
    request_for(&mut app, RequestPurpose::Approach, 0.0, 0.0, 0.0);
    app.update();
    app.world_mut()
        .write_message(timefly::region::RegionPreloadCancelRequested);
    settle(&mut app, 300);
    assert_eq!(state(&app), RegionState::Globe);
    assert!(pending(&app).is_none());
    assert!(app.world().get_resource::<ActiveRegion>().is_none());
    assert!(app.world().resource::<Seen>().entered.is_empty());
}
