//! The region bench, headless, on the tiny globe bake and its four fixture tiles: the real
//! region plugin and navigation, no window and no renderer. Time advances by a fixed step per
//! update, the path plays in 6 s and the memory cycles are cut to two.
//!
//! The bench regions sit outside the fixture tiles, so they fall back to the overview (a `warn`
//! each; in the tiny timeline even 250 Ma leans on the ETOPO-backed bridge frame). The
//! continental pass runs at test lattice sizes.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use timefly::args::NoiseMode;
use timefly::args::RegionArg;
use timefly::bench::region::banner::BenchBannerText;
use timefly::bench::region::{
    BENCH_REGIONS, BenchRegion, LOW_FLIGHT_REGIONS, RegionBench, RegionBenchConfig,
    RegionBenchPlugin,
};
use timefly::bench::{bench_exit, record_summary};
use timefly::data::{GlobeDataPlugin, GlobeLoadState};
use timefly::hydro::{HydroCache, HydroPlugin, HydroSettings};
use timefly::navigation::RegionNavigationPlugin;
use timefly::region::{GenMode, LoadClock, RegionPlugin, RegionSettings};
use timefly::scene::GlobeRenderStatus;
use timefly::terrain::{NoiseQuality, TerrainOptions};
use timefly::time::TimePlugin;
use timefly_core::hydrology::LatticeSizes;

const STEP: Duration = Duration::from_micros(16_667);
/// A hang guard, not a gate. The bench runs fixed-step, but its region jobs run in wall time, so
/// a run's length follows the machine: `keep_going_runs_every_stop` (8 stops, 2 cycles) takes
/// about 30 s on the M4's dev profile and passed 120 s on CI's `ci-test` profile (dependencies
/// at opt-level 0) with the rivers milestone's heavier regions. 10 minutes stays well inside
/// CI's 45-minute job timeout.
const WALL_LIMIT: Duration = Duration::from_secs(600);
/// Continental pass lattices small enough for a test: 6 × 16² nodes in recent eras, 6 × 8² in
/// deep ones.
const HYDRO_SIZES: LatticeSizes = LatticeSizes {
    recent_n: 16,
    deep_n: 8,
};

fn tiny_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets")
}

/// Every `AppExit` written, read in `Last` (with `MinimalPlugins`, message buffers swap only
/// after a fixed update, so `iter_current_update_messages` can show stale messages).
#[derive(Resource, Default)]
struct Exits(Vec<AppExit>);

fn record_exits(mut exits: ResMut<Exits>, mut reader: MessageReader<AppExit>) {
    exits.0.extend(reader.read().cloned());
}

/// Runs the [`LoadClock`] on wall time, and stops it while a continental pass runs. The fixed
/// step would move it 16.7 ms an update, and an update takes about 1 ms here, so the 20 s a region
/// waits for its pass (`HYDRO_WAIT_MAX_S`) were over in about 2 s. The pass runs in wall time on
/// the pool that all the tests share, so on a busy CI machine the region went ahead without its
/// rivers and the bench ended before the pass had. A pass that never ends meets [`WALL_LIMIT`].
fn pace_the_load_clock(
    mut clock: ResMut<LoadClock>,
    passes: Res<HydroCache>,
    mut last: Local<Option<Instant>>,
    mut elapsed_s: Local<f64>,
) {
    let now = Instant::now();
    let since = now - last.replace(now).unwrap_or(now);
    if passes.running().is_none() {
        *elapsed_s += since.as_secs_f64();
    }
    clock.elapsed_s = *elapsed_s;
}

fn bench_app(config: RegionBenchConfig) -> App {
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
        RegionPlugin,
    ))
    .init_resource::<ButtonInput<KeyCode>>()
    .add_plugins((
        TimePlugin,
        RegionNavigationPlugin,
        RegionBenchPlugin(config),
        HydroPlugin,
    ))
    .insert_resource(HydroSettings {
        enabled: true,
        sizes: HYDRO_SIZES,
        ..default()
    })
    .insert_resource(RegionSettings {
        inner_res: 129,
        apron_res: 65,
        mode: GenMode::Parallel,
    })
    .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
    .init_resource::<Exits>()
    .init_resource::<BannerTexts>()
    .add_systems(Last, (record_exits, record_banner, pace_the_load_clock))
    // Stands in for the globe's renderer.
    .insert_resource(GlobeRenderStatus::LoadingData);
    app
}

/// Every distinct text the bench banner showed, in order.
#[derive(Resource, Default)]
struct BannerTexts(Vec<String>);

fn record_banner(
    mut seen: ResMut<BannerTexts>,
    texts: Query<&Text, (With<BenchBannerText>, Changed<Text>)>,
) {
    for t in &texts {
        if seen.0.last() != Some(&t.0) {
            seen.0.push(t.0.clone());
        }
    }
}

fn exits(app: &mut App) -> Vec<AppExit> {
    std::mem::take(&mut app.world_mut().resource_mut::<Exits>().0)
}

#[test]
fn region_bench_reports_all_regions() {
    let mut config = RegionBenchConfig::new(60, true);
    config.path_secs = 6.0;
    config.cycles = 2;
    config.timeout_secs = 1.0e6;
    let mut app = bench_app(config);
    let deadline = Instant::now() + WALL_LIMIT;
    let mut exit = Vec::new();
    while app.world().resource::<RegionBench>().summary().is_none() {
        app.update();
        if *app.world().resource::<State<GlobeLoadState>>().get() == GlobeLoadState::Ready {
            app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        }
        exit.extend(exits(&mut app));
        assert!(Instant::now() < deadline, "the bench did not finish");
        std::thread::sleep(Duration::from_millis(1));
    }
    let bench = app.world().resource::<RegionBench>();
    let reports = bench.reports();
    assert_eq!(reports.len(), BENCH_REGIONS.len(), "{reports:#?}");
    for (report, region) in reports.iter().zip(&BENCH_REGIONS) {
        let title = format!("===== Time Fly region bench: {} (", region.name);
        assert!(report.starts_with(&title), "{report}");
        assert!(report.ends_with("===== end region bench ====="), "{report}");
        for line in [
            "bake: manifest v2, sha256 ",
            "generation: ",
            " ms; tiles fetched ",
            "\n  continental pass wait: ",
            "\n  sources: apron from the ",
            "load (request to first path frame",
            "coast: ",
            "memory (",
            "target: 60 fps",
            "flight (75 s path): frames ",
            "  low pass: frames ",
            "  apron sweep: frames ",
            "  high pass: frames ",
            "result: ",
        ] {
            assert!(report.contains(line), "missing {line:?} in\n{report}");
        }
        assert!(!report.contains("result: FAIL ("), "{report}");
        // 6 s of path at 60 updates a second.
        assert!(report.contains("flight (75 s path): frames 36"), "{report}");
    }
    assert!(
        reports[0].contains("first-region worst frame (R11"),
        "{}",
        reports[0]
    );
    // None of the bench regions has a fixture tile, except that Pangaea's tile reads (rotated
    // to today's frame, and widened by the rivers' read margin) reach the four fixture tiles.
    // Each reports its first-entry generation (gated on the web only).
    for (report, region) in reports.iter().zip(&BENCH_REGIONS) {
        if region.name != "Pangaea interior" {
            assert!(report.contains("tiles fetched 0 (0 bytes)"), "{report}");
        }
        assert!(
            report.contains("first-entry generation: reported only natively"),
            "{report}"
        );
        // Host stalls are reported for the load window and the flight, none here.
        assert!(
            report.contains(
                "host stalls in the load window (frames > 1000 ms; page paused or throttled?): 0"
            ),
            "{report}"
        );
        assert!(
            report.contains("host stalls in the flight (frames > 1000 ms"),
            "{report}"
        );
    }
    // The globe pan into each panned region (ruling R25): 8 s at 60 updates a second, and the
    // same snapshot as the region before it, so no frame is fetched again.
    for (report, region) in reports.iter().zip(&BENCH_REGIONS) {
        let pan = report.contains("globe pan from ");
        assert_eq!(pan, region.pan_from_previous, "{report}");
        if pan {
            assert!(
                report.contains("(8 s, great circle): frames 48"),
                "{report}"
            );
            assert!(report.contains("frames fetched 0;"), "{report}");
            assert!(report.contains("host stalls in the pan (frames > 1000 ms"));
        }
    }

    let summary = bench.summary().unwrap();
    record_summary("region_bench_reports_all_regions", summary);
    assert!(
        summary.starts_with("===== Time Fly region bench summary ====="),
        "{summary}"
    );
    for line in [
        "regions (R14 frame rate): Pangaea interior PASS (flight PASS, reported only), Red Sea PASS (flight PASS, reported only), Himalayas PASS, Indus tributaries PASS, Sundaland PASS, Japan PASS, Beringia PASS, Rockies ice margin PASS, Panama PASS, Indus at Mohenjo-daro, Mature Harappan PASS, Harappa on the Ravi, Mature Harappan PASS (flight PASS, reported only)",
        "first-region worst frame (R11",
        "warm generation (2 re-entries of Himalayas",
        "first entries (cold tiles; reported only natively): Pangaea interior ",
        "Himalayas load-window worst frame (cold tiles; reported only): ",
        "memory cycles",
        // Every era the bench visits runs its pass: 250 Ma, 0 ka, 21 ka, 1 Ma and 3 Ma.
        "\ncontinental pass (250 Ma): ",
        "\ncontinental pass (0 ka): ",
        "\ncontinental pass (21 ka): ",
        "\ncontinental pass (1 Ma): ",
        "\ncontinental pass (3 Ma): ",
        "\ngpu time: unavailable\n",
        "result: ",
    ] {
        assert!(summary.contains(line), "missing {line:?} in\n{summary}");
    }
    assert!(summary.ends_with("===== end region bench summary ====="));
    let pass = summary.contains("\nresult: PASS\n");
    assert_eq!(exit, vec![bench_exit(pass)], "{summary}");

    // Reported once.
    app.update();
    assert!(exits(&mut app).is_empty());

    // The banner followed the stops, the pan and the result, and kept the result.
    let shown = &app.world().resource::<BannerTexts>().0;
    for text in [
        "Next: Pangaea interior · 250 million years ago · 1 of 14",
        "Pangaea interior · 250 million years ago · 1 of 14",
        "Indus tributaries · Present · 4 of 14",
        "Sundaland · 21 thousand years ago · 5 of 14",
        "Globe · Beringia to Rockies ice margin",
        "Panama · 3 million years ago · 10 of 14",
        "Harappa on the Ravi, Mature Harappan · about 4,300 years ago · 12 of 14",
        "Strait of Dover · Present · 14 of 14",
        "Memory cycles · Himalayas · 1 of 2",
    ] {
        assert!(
            shown.iter().any(|s| s == text),
            "{text:?} not in {shown:#?}"
        );
    }
    let last = shown.last().unwrap();
    assert_eq!(
        *last,
        format!(
            "Region bench finished: {}",
            if pass { "PASS" } else { "FAIL" }
        )
    );
    // Written only on change: a few dozen texts over thousands of frames.
    assert!(shown.len() < 60, "{}", shown.len());
}

/// Runs a single-region bench over the Red Sea stop's centre to its summary, with `options` if
/// given (otherwise the app has no `TerrainOptions`, as a test app may not).
/// Runs one region to its summary, recorded as `test`'s ([`record_summary`]: only when
/// `TIMEFLY_BENCH_SUMMARY_DIR` is set).
fn run_single(options: Option<TerrainOptions>, test: &str) -> (App, Vec<AppExit>) {
    run_single_with(options, None, test)
}

/// [`run_single`] with a `NoiseQuality` too, if given.
fn run_single_with(
    options: Option<TerrainOptions>,
    noise: Option<NoiseQuality>,
    test: &str,
) -> (App, Vec<AppExit>) {
    let arg = RegionArg {
        lat_deg: 20.0,
        lon_deg: 37.5,
        years: 0.0,
    };
    let mut config = RegionBenchConfig::single(60, true, arg);
    config.path_secs = 6.0;
    config.timeout_secs = 1.0e6;
    let mut app = bench_app(config);
    if let Some(options) = options {
        app.insert_resource(options);
    }
    if let Some(noise) = noise {
        app.insert_resource(noise);
    }
    let deadline = Instant::now() + WALL_LIMIT;
    let mut exit = Vec::new();
    while app.world().resource::<RegionBench>().summary().is_none() {
        app.update();
        if *app.world().resource::<State<GlobeLoadState>>().get() == GlobeLoadState::Ready {
            app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        }
        exit.extend(exits(&mut app));
        assert!(Instant::now() < deadline, "the bench did not finish");
        std::thread::sleep(Duration::from_millis(1));
    }
    record_summary(
        test,
        app.world().resource::<RegionBench>().summary().unwrap(),
    );
    (app, exit)
}

#[test]
fn a_single_region_run_reaches_the_summary() {
    let (app, exit) = run_single(None, "a_single_region_run_reaches_the_summary");
    let bench = app.world().resource::<RegionBench>();
    let reports = bench.reports();
    assert_eq!(reports.len(), 1, "{reports:#?}");
    // Without the option, the dunes are on, and every block says so after the spans line.
    for text in [&reports[0], bench.summary().unwrap()] {
        let lines: Vec<&str> = text.lines().collect();
        let spans = lines
            .iter()
            .position(|l| l.starts_with("system spans: "))
            .unwrap();
        assert_eq!(lines[spans + 1], "dunes: on", "{text}");
        assert_eq!(lines[spans + 2], "noise: adaptive", "{text}");
    }
    assert!(
        reports[0].starts_with("===== Time Fly region bench: Chosen region (20, 37.5 at 0 years)"),
        "{}",
        reports[0]
    );
    assert!(
        reports[0].contains("first-region worst frame (R11"),
        "{}",
        reports[0]
    );
    assert!(!reports[0].contains("globe pan from "), "{}", reports[0]);
    let summary = bench.summary().unwrap();
    for line in [
        "regions: single (20, 37.5 at 0 years)",
        "regions (R14 frame rate): Chosen region ",
        "warm generation (target <= ",
        "not measured (single-region run)",
        "memory cycles: not measured (single-region run)",
    ] {
        assert!(summary.contains(line), "missing {line:?} in\n{summary}");
    }
    assert!(!summary.contains("Himalayas load-window"), "{summary}");
    let pass = summary.contains("\nresult: PASS\n");
    assert_eq!(exit, vec![bench_exit(pass)], "{summary}");
    let shown = &app.world().resource::<BannerTexts>().0;
    assert!(
        shown
            .iter()
            .any(|s| s == "Chosen region · Present · 1 of 1"),
        "{shown:#?}"
    );
    assert!(!shown.iter().any(|s| s.contains("of 10")), "{shown:#?}");
}

#[test]
fn the_region_bench_reports_the_continental_pass() {
    let (app, _) = run_single(None, "the_region_bench_reports_the_continental_pass");
    let bench = app.world().resource::<RegionBench>();
    let summary = bench.summary().unwrap();
    let line = summary
        .lines()
        .find(|l| l.starts_with("continental pass (0 ka): "))
        .unwrap_or_else(|| panic!("no 0 ka pass line in\n{summary}\n{:#?}", bench.reports()));
    assert!(
        line.contains(" ms wall, ") && line.contains(" ms CPU, "),
        "{line}"
    );
    assert!(
        line.ends_with(" slices on native (target <= 1000 ms, reported)"),
        "{line}"
    );
    // The region's block keeps the pass wait out of its generation, on a line of its own.
    let block = &bench.reports()[0];
    assert!(block.contains("\n  continental pass wait: "), "{block}");
    // No renderer here, so no GPU timestamps.
    for text in [block.as_str(), summary] {
        assert!(text.contains("\ngpu time: unavailable\n"), "{text}");
    }
}

#[test]
fn a_no_dunes_run_says_so() {
    let (app, _) = run_single(
        Some(TerrainOptions { dunes: false }),
        "a_no_dunes_run_says_so",
    );
    let bench = app.world().resource::<RegionBench>();
    for text in [&bench.reports()[0], bench.summary().unwrap()] {
        assert!(text.contains("\ndunes: off\n"), "{text}");
        assert!(!text.contains("dunes: on"), "{text}");
    }
}

#[test]
fn a_pinned_noise_run_says_so_in_every_block() {
    let (app, _) = run_single_with(
        None,
        Some(NoiseQuality::new(NoiseMode::Simple)),
        "a_pinned_noise_run_says_so_in_every_block",
    );
    let bench = app.world().resource::<RegionBench>();
    for text in [&bench.reports()[0], bench.summary().unwrap()] {
        assert!(text.contains("\nnoise: simple (pinned)\n"), "{text}");
    }
    // Pinned simplified: on for every flight frame, no switches.
    let block = &bench.reports()[0];
    assert!(
        block.contains(
            "\n  noise simplification: on for 100% of flight frames, mean 1.00, 0 switches\n"
        ),
        "{block}"
    );
}

/// Eight stops with no pan: Pangaea first (its flight reported only), then the gated regions,
/// the Red Sea last. Against a 120 fps target the fixed 16.67 ms step fails every gated flight
/// (R14, display-paced: the median over the interval), so the first failed gate is stop 2's.
fn failing_from_stop_2(keep_going: bool) -> RegionBenchConfig {
    let at = |name: &str| *BENCH_REGIONS.iter().find(|r| r.name == name).unwrap();
    let mut config = RegionBenchConfig::new(120, true);
    config.regions = [
        "Pangaea interior",
        "Himalayas",
        "Sundaland",
        "Japan",
        "Beringia",
        "Rockies ice margin",
        "Panama",
        "Red Sea",
    ]
    .map(|name| BenchRegion {
        pan_from_previous: false,
        ..at(name)
    })
    .to_vec();
    config.path_secs = 2.0;
    config.cycles = 2;
    config.timeout_secs = 1.0e6;
    config.keep_going = keep_going;
    config
}

/// Runs a bench to its summary: `(the summary, the exits written)`.
fn run_to_summary(app: &mut App, test: &str) -> (String, Vec<AppExit>) {
    let deadline = Instant::now() + WALL_LIMIT;
    let mut exit = Vec::new();
    while app.world().resource::<RegionBench>().summary().is_none() {
        app.update();
        if *app.world().resource::<State<GlobeLoadState>>().get() == GlobeLoadState::Ready {
            app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        }
        exit.extend(exits(app));
        assert!(Instant::now() < deadline, "the bench did not finish");
        std::thread::sleep(Duration::from_millis(1));
    }
    let summary = app.world().resource::<RegionBench>().summary().unwrap();
    record_summary(test, summary);
    (summary.to_string(), exit)
}

#[test]
fn a_failed_gate_stops_the_region_bench() {
    let mut app = bench_app(failing_from_stop_2(false));
    let (summary, exit) = run_to_summary(&mut app, "a_failed_gate_stops_the_region_bench");
    println!("{summary}");
    let bench = app.world().resource::<RegionBench>();
    // Stop 1 passed (its failing flight is reported only); stop 2's block is out, then the run
    // ended: no third region, no memory cycles.
    let reports = bench.reports();
    assert_eq!(reports.len(), 2, "{reports:#?}");
    assert!(reports[0].contains("\nresult: PASS ("), "{}", reports[0]);
    assert!(reports[1].contains(": Himalayas ("), "{}", reports[1]);
    assert!(reports[1].contains("\nresult: FAIL ("), "{}", reports[1]);
    for line in [
        "\non a failed gate: stop (--keep-going runs every stop)\n",
        "\nregions (R14 frame rate): Pangaea interior PASS (flight FAIL, reported only), Himalayas FAIL, Sundaland not run, Japan not run, Beringia not run, Rockies ice margin not run, Panama not run, Red Sea not run\n",
        "\nstopped early at stop 2 of 8, Himalayas: R14 flight frame rate (display-paced rule) FAIL; --keep-going runs every stop\n",
        "\nstops run: 2 of 8: Pangaea interior, Himalayas\n",
        "\nstops skipped: 6: Sundaland, Japan, Beringia, Rockies ice margin, Panama, Red Sea; and the 2 memory cycles\n",
        "\nwarm generation (target <= 3000 ms): not measured",
        "\nresult: FAIL\n",
    ] {
        assert!(summary.contains(line), "missing {line:?} in\n{summary}");
    }
    assert!(summary.ends_with("===== end region bench summary ====="));
    assert_eq!(exit, vec![bench_exit(false)], "{summary}");
    // Reported once.
    app.update();
    assert!(exits(&mut app).is_empty());
    let shown = &app.world().resource::<BannerTexts>().0;
    assert!(
        !shown.iter().any(|s| s.starts_with("Sundaland")),
        "{shown:#?}"
    );
    assert_eq!(shown.last().unwrap(), "Region bench finished: FAIL");
}

#[test]
fn keep_going_runs_every_stop() {
    let mut app = bench_app(failing_from_stop_2(true));
    let (summary, exit) = run_to_summary(&mut app, "keep_going_runs_every_stop");
    println!("{summary}");
    let bench = app.world().resource::<RegionBench>();
    assert_eq!(bench.reports().len(), 8);
    for line in [
        "\non a failed gate: keep going (--keep-going)\n",
        "\nregions (R14 frame rate): Pangaea interior PASS (flight FAIL, reported only), Himalayas FAIL, Sundaland FAIL, Japan FAIL, Beringia FAIL, Rockies ice margin FAIL, Panama FAIL, Red Sea PASS (flight FAIL, reported only)\n",
        "\nwarm generation (2 re-entries of Himalayas",
        "\nmemory cycles",
        "\nresult: FAIL\n",
    ] {
        assert!(summary.contains(line), "missing {line:?} in\n{summary}");
    }
    assert!(!summary.contains("stopped early"), "{summary}");
    assert!(!summary.contains("stops skipped"), "{summary}");
    assert_eq!(exit, vec![bench_exit(false)], "{summary}");
}

#[test]
fn a_failed_globe_ends_the_region_bench() {
    let mut app = bench_app(RegionBenchConfig::new(60, true));
    app.insert_resource(GlobeRenderStatus::Failed("no adapter".into()));
    app.update();
    let bench = app.world().resource::<RegionBench>();
    let summary = bench.summary().expect("a summary");
    record_summary("a_failed_globe_ends_the_region_bench", summary);
    assert!(
        summary.contains("result: FAIL (the globe failed: no adapter)"),
        "{summary}"
    );
    assert_eq!(exits(&mut app), vec![bench_exit(false)]);
}

/// The low-flight bench's app: [`bench_app`] with the plants' and the rock's headless systems,
/// their view at the fly as the terrain scene's camera would put it (M4 Task 13).
fn low_bench_app(config: RegionBenchConfig) -> App {
    use timefly::plants::{PlantMaterial, add_headless_plant_systems};
    use timefly::scatter::ScatterMaterial;
    use timefly::scene::PlantTileSystems;
    let mut app = bench_app(config);
    app.init_asset::<Mesh>()
        .init_asset::<PlantMaterial>()
        .init_asset::<ScatterMaterial>();
    add_headless_plant_systems(&mut app);
    // The rock on top streams from the same view (voxel tier Task 5).
    timefly::voxel::add_rock_systems(&mut app);
    app.add_systems(PostUpdate, plant_view_at_the_fly.before(PlantTileSystems))
        .init_resource::<PlantHold>()
        .add_systems(Last, hold_the_clock_for_plants);
    app
}

/// The longest the clock is held for one region's plants (wall time), so a region whose
/// tiles never settle still runs to its summary.
const PLANT_HOLD_LIMIT: Duration = Duration::from_secs(60);

/// [`hold_the_clock_for_plants`]'s state: the region it last saw, when its tiles started being
/// placed, and whether they are done.
#[derive(Resource, Default)]
struct PlantHold {
    grid: Option<usize>,
    since: Option<Instant>,
    done: bool,
}

/// Stops the fixed-step clock while a newly entered region's first plant tiles are being placed:
/// from the first tile in flight or placed until [`PlantTiles::settled`] with none in flight, at
/// most [`PLANT_HOLD_LIMIT`] of wall time. (`settled` alone is true before any tile is needed, so
/// it cannot start the hold; a region that never needs a tile is never held.) The bench's clock
/// is fixed-step but the tiles are placed by wall-time jobs on the shared pool, so on a slow or
/// loaded runner the settle and the whole path could pass before a tile landed (CI's bench job,
/// 2026-12-01: `tiles shown peak 0`). A real-time run gives the jobs that time, so this makes the
/// test behave like one; the bench itself is unchanged.
fn hold_the_clock_for_plants(
    region: Option<Res<timefly::region::ActiveRegion>>,
    tiles: Option<Res<timefly::plants::PlantTiles>>,
    mut hold: ResMut<PlantHold>,
    mut strategy: ResMut<TimeUpdateStrategy>,
) {
    let grid = region.map(|r| std::sync::Arc::as_ptr(&r.grid) as usize);
    if grid != hold.grid {
        *hold = PlantHold { grid, ..default() };
    }
    let working = tiles
        .as_ref()
        .is_some_and(|t| t.in_flight() > 0 || t.placed().next().is_some());
    if grid.is_some() && !hold.done && (hold.since.is_some() || working) {
        let since = *hold.since.get_or_insert_with(Instant::now);
        let settled = tiles
            .as_ref()
            .is_some_and(|t| t.settled() && t.in_flight() == 0);
        hold.done = settled || since.elapsed() >= PLANT_HOLD_LIMIT;
    }
    let step = if hold.since.is_some() && !hold.done {
        Duration::ZERO
    } else {
        STEP
    };
    if !matches!(*strategy, TimeUpdateStrategy::ManualDuration(d) if d == step) {
        *strategy = TimeUpdateStrategy::ManualDuration(step);
    }
}

/// The plants' view at the fly while a region is up (the headless app has no terrain scene).
fn plant_view_at_the_fly(
    mut commands: Commands,
    region: Option<Res<timefly::region::ActiveRegion>>,
    fly: Option<Res<timefly::fly_camera::FlyState>>,
) {
    use timefly::scene::PlantView;
    use timefly_core::terrain::LodSettings;
    match (region, fly) {
        (Some(region), Some(fly)) => commands.insert_resource(PlantView {
            grid: region.grid.clone(),
            settings: LodSettings::region(),
            camera_local_m: fly.pos_m,
            heading: bevy::math::DVec2::NEG_Y,
        }),
        _ => commands.remove_resource::<PlantView>(),
    }
}

/// M4 Task 13: the low-flight bench flies its five low segments in each of its regions,
/// then the memory cycles over its first, and reports under its own titles with the same gates.
#[test]
fn low_flight_bench_reports_all_regions() {
    let mut config = RegionBenchConfig::low_flight(60, true);
    config.path_secs = 6.0;
    config.cycles = 2;
    config.timeout_secs = 1.0e6;
    let mut app = low_bench_app(config);
    let (summary, exit) = run_to_summary(&mut app, "low_flight_bench_reports_all_regions");
    let bench = app.world().resource::<RegionBench>();
    let reports = bench.reports();
    assert_eq!(reports.len(), LOW_FLIGHT_REGIONS.len(), "{reports:#?}");
    for (report, region) in reports.iter().zip(&LOW_FLIGHT_REGIONS) {
        let title = format!("===== Time Fly low-flight bench: {} (", region.name);
        assert!(report.starts_with(&title), "{report}");
        assert!(
            report.ends_with("===== end low-flight bench ====="),
            "{report}"
        );
        for line in [
            "generation: ",
            "load (request to first path frame",
            "\npath: low (",
            "memory (",
            "target: 60 fps",
            "\n  descend: frames ",
            "\n  skim: frames ",
            "\n  weave: frames ",
            "\n  treetop: frames ",
            "\n  climb: frames ",
            "\nplants (native tier",
            "\nrock (window 256 m): ",
            "\nresult: ",
        ] {
            assert!(report.contains(line), "missing {line:?} in\n{report}");
        }
        let frames = |label: &str| -> usize {
            let prefix = format!("{label}: frames ");
            report
                .lines()
                .find_map(|line| line.trim().strip_prefix(&prefix))
                .and_then(|rest| rest.split(',').next())
                .and_then(|count| count.parse().ok())
                .expect("reported frame count")
        };
        let segments = ["descend", "skim", "weave", "treetop", "climb"].map(frames);
        assert!(segments.iter().all(|&n| n > 0), "{segments:?}");
        assert_eq!(segments.iter().sum::<usize>(), frames("flight (75 s path)"));
        assert!(
            (359..=362).contains(&frames("flight (75 s path)")),
            "{report}"
        );
        // The high path's segments and coast are not the low path's.
        for line in ["coast: ", "low pass: ", "apron sweep: "] {
            assert!(!report.contains(line), "{line:?} in\n{report}");
        }
        assert!(!report.contains("result: FAIL ("), "{report}");
    }
    assert!(
        summary.starts_with("===== Time Fly low-flight bench summary ====="),
        "{summary}"
    );
    for line in [
        "\nregions: all 13 (low-flight)\n",
        "\nregions (R14 frame rate): Boreal Finland PASS, Amazon PASS, Sonoran PASS, Alps scree PASS, Carboniferous swamp PASS, Ice-age Europe PASS, Village near Mohenjo-daro PASS, Mohenjo-daro town PASS, Ganges town near Patna PASS, New Orleans harbour, 1929 PASS (flight PASS, reported only), Strait of Dover PASS (flight PASS, reported only), Fuji crater PASS, Crater Lake PASS\n",
        "\nwarm generation (2 re-entries of Boreal Finland",
        "\nmemory cycles",
        "\ncontinental pass (0 ka): ",
        "\ncontinental pass (21 ka): ",
        "\ncontinental pass (310 Ma): ",
    ] {
        assert!(summary.contains(line), "missing {line:?} in\n{summary}");
    }
    assert!(summary.ends_with("===== end low-flight bench summary ====="));
    let pass = summary.contains("\nresult: PASS\n");
    assert_eq!(exit, vec![bench_exit(pass)], "{summary}");
    let shown = &app.world().resource::<BannerTexts>().0;
    for text in [
        "Next: Boreal Finland · Present · 1 of 13",
        "Carboniferous swamp · 310 million years ago · 5 of 13",
        "Ice-age Europe · 21 thousand years ago · 6 of 13",
        "Memory cycles · Boreal Finland · 1 of 2",
    ] {
        assert!(
            shown.iter().any(|s| s == text),
            "{text:?} not in {shown:#?}"
        );
    }
    assert_eq!(
        *shown.last().unwrap(),
        format!(
            "Low-flight bench finished: {}",
            if pass { "PASS" } else { "FAIL" }
        )
    );
}

/// M4 Task 13: a low-flight block's `plants` line: the tier and its caps, the tiles and each
/// class's instances, the caps hit and the main thread's placement time, here from plants
/// placed around the low path in the boreal stop.
#[test]
fn a_low_flight_report_has_a_plants_line() {
    let boreal = LOW_FLIGHT_REGIONS[0];
    let mut config = RegionBenchConfig::low_flight_single(60, true, boreal.arg);
    config.path_secs = 6.0;
    config.timeout_secs = 1.0e6;
    let mut app = low_bench_app(config);
    let (summary, _) = run_to_summary(&mut app, "a_low_flight_report_has_a_plants_line");
    let bench = app.world().resource::<RegionBench>();
    let block = &bench.reports()[0];
    assert!(
        block.starts_with("===== Time Fly low-flight bench: Chosen region (62, 27 at 0 years)"),
        "{block}"
    );
    let line = block
        .lines()
        .find(|l| l.starts_with("plants ("))
        .unwrap_or_else(|| panic!("no plants line in\n{block}"));
    for part in [
        "plants (native tier: ranges tree 1200, shrub 250, ground 35, boulder 400 m; caps tree 12000, shrub 12000, ground 30000, boulder 6000): ",
        "tiles shown peak ",
        "; instances drawn peak tree ",
        ", shrub ",
        ", ground ",
        ", boulder ",
        "; caps hit: ",
        "; placement (main thread) median ",
        " ms, worst ",
    ] {
        assert!(line.contains(part), "missing {part:?} in {line}");
    }
    // Plants grew around the path (the fixture's fallback ground is still boreal land).
    let peak: u32 = line
        .split("tiles shown peak ")
        .nth(1)
        .and_then(|r| r.split(';').next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("{line}"));
    assert!(peak > 0, "{line}");
    for part in [
        "\n  plant streaming (main thread, every flight frame): ",
        "\n  pool writes (plants and boulders): ",
        "\n  tile placement (",
        "\n  plant tiles settled ",
    ] {
        assert!(block.contains(part), "missing {part:?} in\n{block}");
    }
    assert!(
        summary.contains("\nregions: single (62, 27 at 0 years), low-flight\n"),
        "{summary}"
    );
}

/// The plants line still shows plants when the shared compute pool is busy while the region's
/// plants are placed (CI's bench job, 2026-12-01, `tiles shown peak 0`): the bench's clock is
/// fixed-step while the plant tiles are placed by wall-time jobs, so a slow or loaded runner can
/// fly the whole path before a tile lands. Here every pool thread is held for [`BUSY_POOL`] of
/// wall time from the moment the region is entered (holding it earlier would hold the region's
/// own generation too, which the bench waits for); [`low_bench_app`] holds the bench's clock
/// until the region's tiles have settled, as a real-time run would. Ignored because it saturates
/// the pool the other tests in this binary share: `cargo test -p timefly --test region_bench --
/// --ignored --exact the_plants_line_survives_a_busy_compute_pool`.
#[test]
#[ignore = "saturates the shared compute pool; run alone"]
fn the_plants_line_survives_a_busy_compute_pool() {
    use bevy::tasks::AsyncComputeTaskPool;
    use timefly::region::RegionEntered;
    const BUSY_POOL: Duration = Duration::from_secs(8);
    fn busy_pool_on_entry(mut entered: MessageReader<RegionEntered>, mut done: Local<bool>) {
        if entered.read().count() > 0 && !*done {
            *done = true;
            let pool = AsyncComputeTaskPool::get();
            for _ in 0..pool.thread_num() {
                pool.spawn(async { std::thread::sleep(BUSY_POOL) }).detach();
            }
        }
    }
    let boreal = LOW_FLIGHT_REGIONS[0];
    let mut config = RegionBenchConfig::low_flight_single(60, true, boreal.arg);
    config.path_secs = 6.0;
    config.timeout_secs = 1.0e6;
    let mut app = low_bench_app(config);
    app.add_systems(Last, busy_pool_on_entry);
    let (_, _) = run_to_summary(&mut app, "the_plants_line_survives_a_busy_compute_pool");
    let bench = app.world().resource::<RegionBench>();
    let line = bench.reports()[0]
        .lines()
        .find(|l| l.starts_with("plants ("))
        .expect("a plants line")
        .to_string();
    let peak: u32 = line
        .split("tiles shown peak ")
        .nth(1)
        .and_then(|r| r.split(';').next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("{line}"));
    assert!(peak > 0, "{line}");
}

/// Every bench region, generated from the real bake at full resolution: wherever the bench path
/// finds the nearest coast inside the inner field, its coast run must fly along a real coast
/// (ruling R22's check, first made on the Aegean). At least one region must have such a coast,
/// so the check cannot pass on apron views alone. Iterating the list, rather than naming a
/// region, keeps it valid when the bench changes (ruling R26 removed the Aegean and broke the
/// named version). Needs the real bake and tiles under `assets/`: CI's `real-data` job bakes
/// them and runs it (see `tools/dev/real-data-tests.sh`); by hand,
/// `cargo test -p timefly --test region_bench -- --ignored`.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn bench_coast_runs_follow_real_coasts() {
    use timefly::bench::region::path::coast_run_distance;
    use timefly::bench::region::{BenchPath, Coast};
    use timefly::region::launch::launch_request;
    use timefly::region::{ActiveRegion, RegionLeaveRequested, RegionState};
    use timefly_core::terrain::{blended_height_m, blended_surface_m};

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    assert!(
        root.join("data/tiles/manifest.json").exists(),
        "no real bake under {}",
        root.display()
    );
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: root.to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
        ImagePlugin::default(),
        StatesPlugin,
        GlobeDataPlugin::default(),
        RegionPlugin,
    ));
    let region_state = |app: &App| *app.world().resource::<State<RegionState>>().get();
    let deadline = Instant::now() + WALL_LIMIT;
    while *app.world().resource::<State<GlobeLoadState>>().get() != GlobeLoadState::Ready {
        app.update();
        assert!(Instant::now() < deadline, "the globe data did not load");
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut in_field = Vec::new();
    let mut far = Vec::new();
    for region in &BENCH_REGIONS {
        let deadline = Instant::now() + WALL_LIMIT;
        if region_state(&app) != RegionState::Globe {
            app.world_mut().write_message(RegionLeaveRequested);
            while region_state(&app) != RegionState::Globe {
                app.update();
                assert!(Instant::now() < deadline, "{} was not left", region.name);
            }
        }
        app.world_mut().write_message(launch_request(&region.arg));
        while region_state(&app) != RegionState::InRegion {
            app.update();
            assert!(
                Instant::now() < deadline,
                "{} did not generate",
                region.name
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        let grid = app.world().resource::<ActiveRegion>().grid.clone();
        let ground = |x: f32, z: f32| blended_height_m(&grid, f64::from(x), f64::from(z));
        let surface = |x: f32, z: f32| blended_surface_m(&grid, f64::from(x), f64::from(z));
        let path = BenchPath::plan(ground, surface);
        let Coast::InField { point, .. } = path.coast else {
            println!("{}: {}", region.name, path.coast.describe());
            far.push(region.name);
            continue;
        };
        let worst = coast_run_distance(&path, ground).expect("a coast near the run");
        println!(
            "{}: coast {:.1} km from the centre; the run stays within {worst:.0} m of a coastline",
            region.name,
            point.length() / 1000.0,
        );
        assert!(
            worst <= 10_000.0,
            "{}: {worst} m from the coast",
            region.name
        );
        in_field.push(region.name);
    }
    println!("coast in the field: {in_field:?}; apron or none: {far:?}");
    assert!(
        !in_field.is_empty(),
        "no bench region has its coast in the inner field: {far:?}"
    );
}

/// M4 Task 13 (F1 review carry): after a hop, the return drops the fly from about 1.6 km to its
/// skimming height of about 1 m in a few seconds (`return_step_m`). Do the plant tiles keep up?
/// Boreal Finland generated from the real bake at full resolution, then the plants' systems
/// (natively on the worker pool; and time-boxed at the web's 1.5 ms a frame, as the web places
/// them) with the camera dropping along the return's own profile at 60 frames a second in real
/// time. Prints, for each mode, when the drop arrives, what is placed then, and when the tiles
/// settle. Reported, not gated. Needs the real bake (`TIMEFLY_REAL_ASSETS`, a folder holding
/// `data/`, default this crate's `assets/`); run by hand with
/// `cargo test -p timefly --test region_bench -- --ignored --nocapture plant_tiles_after`.
#[test]
#[ignore = "needs the real bake and tiles"]
fn plant_tiles_after_a_hops_fast_drop() {
    use bevy::math::{DVec2, DVec3};
    use timefly::navigation::return_step_m;
    use timefly::plants::tiles::{PlantTiles, web_plant_budget};
    use timefly::plants::{PlantMaterial, PlantSettings, add_headless_plant_systems};
    use timefly::region::launch::launch_request;
    use timefly::region::{ActiveRegion, RegionState};
    use timefly::scatter::ScatterMaterial;
    use timefly::scene::PlantTier;
    use timefly::scene::PlantView;
    use timefly_core::terrain::LodSettings;
    use timefly_core::vegetation::kinds::SizeClass;

    let root = std::env::var_os("TIMEFLY_REAL_ASSETS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));
    assert!(
        root.join("data/tiles/manifest.json").exists(),
        "no real bake under {}",
        root.display()
    );
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: root.to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
        ImagePlugin::default(),
        StatesPlugin,
        GlobeDataPlugin::default(),
        RegionPlugin,
    ));
    let deadline = Instant::now() + WALL_LIMIT;
    while *app.world().resource::<State<GlobeLoadState>>().get() != GlobeLoadState::Ready {
        app.update();
        assert!(Instant::now() < deadline, "the globe data did not load");
        std::thread::sleep(Duration::from_millis(1));
    }
    let boreal = LOW_FLIGHT_REGIONS[0];
    app.world_mut().write_message(launch_request(&boreal.arg));
    loop {
        app.update();
        if *app.world().resource::<State<RegionState>>().get() == RegionState::InRegion {
            break;
        }
        assert!(Instant::now() < deadline, "the region did not generate");
        std::thread::sleep(Duration::from_millis(1));
    }
    let grid = app.world().resource::<ActiveRegion>().grid.clone();
    let settings = LodSettings::region();
    let ground = |x: f64, z: f64| {
        f64::from(timefly_core::terrain::drawn_ground_m(
            &grid, &settings, x, z, 0,
        ))
    };
    let natively = PlantSettings::default();
    let web_like = PlantSettings {
        tier: PlantTier::Web,
        mode: GenMode::Budgeted {
            budget: web_plant_budget(),
        },
        caps: PlantTier::Web.caps(),
        crowds: false,
    };
    for (label, plant_settings) in [
        ("native", natively),
        ("web tier, time-boxed 1.5 ms (native CPU)", web_like),
    ] {
        let mut plants = App::new();
        plants
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<PlantMaterial>()
            .init_asset::<ScatterMaterial>();
        add_headless_plant_systems(&mut plants);
        plants.insert_resource(plant_settings);
        // Over the centre, heading north, from 1.6 km: the return's profile at 60 frames a
        // second, each frame paced to 16.7 ms of wall time.
        let at = DVec2::new(0.0, 0.0);
        let floor = ground(at.x, at.y);
        let (start_agl, target_agl) = (1_600.0, 1.0);
        let mut agl: f64 = start_agl;
        let frame = Duration::from_micros(16_667);
        let t0 = Instant::now();
        let (mut arrived, mut settled_at) = (None, None);
        let mut at_arrival = String::new();
        let mut frames = 0u32;
        while settled_at.is_none() && t0.elapsed() < Duration::from_secs(60) {
            let start = Instant::now();
            agl += return_step_m(agl, target_agl, frame.as_secs_f64());
            plants.insert_resource(PlantView {
                grid: grid.clone(),
                settings,
                camera_local_m: DVec3::new(at.x, floor + agl, at.y),
                heading: DVec2::NEG_Y,
            });
            plants.update();
            frames += 1;
            let tiles = plants.world().resource::<PlantTiles>();
            if arrived.is_none() && agl <= target_agl + 1.0 {
                let now = t0.elapsed().as_secs_f64();
                arrived = Some(now);
                at_arrival = format!(
                    "{} tiles placed, {} in flight, settled {}; drawn tree {}, shrub {}, ground {}, boulder {}",
                    tiles.placed().count(),
                    tiles.in_flight(),
                    tiles.settled(),
                    tiles.drawn(SizeClass::Tree),
                    tiles.drawn(SizeClass::Shrub),
                    tiles.drawn(SizeClass::Ground),
                    tiles.drawn(SizeClass::Boulder),
                );
            }
            if arrived.is_some() && tiles.settled() {
                settled_at = Some(t0.elapsed().as_secs_f64());
            }
            if let Some(rest) = frame.checked_sub(start.elapsed()) {
                std::thread::sleep(rest);
            }
        }
        let tiles = plants.world().resource::<PlantTiles>();
        println!(
            "fast drop ({label}): 1,600 m -> 1 m over the boreal centre; arrived at {:.2} s ({frames} frames in all); at arrival: {at_arrival}; settled {}; then: {} tiles, drawn tree {}, shrub {}, ground {}, boulder {}",
            arrived.unwrap_or(f64::NAN),
            match (arrived, settled_at) {
                (Some(a), Some(s)) => format!("{:.2} s after arriving", s - a),
                _ => "not within 60 s".to_string(),
            },
            tiles.placed().count(),
            tiles.drawn(SizeClass::Tree),
            tiles.drawn(SizeClass::Shrub),
            tiles.drawn(SizeClass::Ground),
            tiles.drawn(SizeClass::Boulder),
        );
        assert!(arrived.is_some(), "the drop never arrived");
    }
}
