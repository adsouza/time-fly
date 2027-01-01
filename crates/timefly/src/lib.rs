use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{PresentMode, WindowResolution};
use timefly_core::deep_time::{StopCatalog, YearsBp};

pub use timefly_bench::bench;
pub use timefly_landforms::{volcano, waterfalls};
pub use timefly_plants::plants;
pub use timefly_settlement_scene::settlement;
#[cfg(target_arch = "wasm32")]
pub use timefly_shell::web_startup;
pub use timefly_shell::{
    application, args, art, asset_retry, audio, bathers, boulders, build_features, caulkers, clock,
    cloud, clusters, creature, data, device_tilt, diagnostics, discoveries, flight_input,
    fly_camera, geolocation, globe, globe_flight, gpu, gpu_table, grid_load, hydro, idle_views,
    landmarks, landuse, navigation, night, people, railways, region, render_origin, resume,
    scatter, scene, session, settings, sky, spotting, storage, swings, tables, terrain, textures,
    time, water, webgl, work,
};
#[cfg(not(target_arch = "wasm32"))]
pub use timefly_shell::{check_data, downloads, ridged_bake, task_pools, updates, window_memory};
pub use timefly_transport::{
    aerialways, airports, airships, balloons, escalators, subway, tanks, warplanes,
};
pub use timefly_ui::ui;
pub use timefly_underwater::underwater;

#[cfg(not(target_arch = "wasm32"))]
pub mod hydro_check;
pub mod ships;
pub mod voxel;
pub mod warmup;
mod wildlife;
/// Every sea animal model with its material (the same example).
pub use wildlife::aquatic::sheet as sea_animal_sheet_models;
/// Every land animal model with its coat material (the `animal_sheet` example).
pub use wildlife::coat::{CoatMaterial, register as register_coat_material};
/// The ducks near the camera, and holding them still, for region_tour's pictures.
pub use wildlife::ducks::{Ducks, HoldDucks};
/// The same for the hippos.
pub use wildlife::hippos::{Hippos, HoldHippos};
/// The same for the monkeys.
pub use wildlife::monkeys::{Bands as MonkeyBands, HoldMonkeys};
pub use wildlife::sheet as animal_sheet_models;
/// The squirrels' rounds near the camera, and holding them still, for region_tour's pictures.
pub use wildlife::squirrels::{HoldSquirrels, Rounds as SquirrelRounds};
#[cfg(test)]
mod world_consistency;

use args::LaunchArgs;
use bench::ScrubBenchPlugin;
use bench::globe::{GlobeBenchConfig, GlobeBenchPlugin};
use bench::journey::{JourneyBenchConfig, JourneyBenchPlugin};
use bench::region::{RegionBenchConfig, RegionBenchPlugin};
use creature::CreaturePlugin;
use data::GlobeDataPlugin;
use diagnostics::{DiagnosticsPlugin, Session};
use fly_camera::FlyCameraPlugin;
use globe::GlobePlugin;
use globe_flight::{GlobeFlightPlugin, opening_globe_flight};
use hydro::HydroPlugin;
use navigation::RegionNavigationPlugin;
use region::RegionPlugin;
use region::launch::LaunchRegion;
use session::snapshot::{ShotPose, ShotRestore, ShotRestorePlugin, link};
use terrain::TerrainCdlodPlugin;
use ui::GameUiPlugins;

/// Reverse-DNS application ID, shared with `packaging/linux` and `packaging/flatpak`.
pub const APP_ID: &str = "io.github.adsouza.TimeFly";

/// The game opens at the stop nearest 12,000 years ago: the oldest cultural stop, 11,995 years
/// ago (9970 BCE), which the time readout shows as "about 12 thousand years ago".
fn opening_age() -> YearsBp {
    StopCatalog::shipped().nearest(YearsBp(12_000.0))
}

/// The primary window for the launch arguments: `--window WxH` sets its size in logical pixels
/// (bevy_winit creates a `LogicalSize`; the OS multiplies it by the display's scale factor),
/// and the benchmarks turn vsync off on native so frame times show the real cost.
pub fn primary_window(args: &LaunchArgs) -> Window {
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unused_mut, reason = "native-only settings")
    )]
    let mut window = Window {
        title: "Time Fly".to_string(),
        // Wayland app ID / X11 WM_CLASS: matches the Linux desktop file and Flatpak app ID, so
        // the shell shows the packaged icon for the window.
        name: Some(APP_ID.to_string()),
        // Web: the canvas follows its parent's size, so the game fills the page on any host
        // page (the dev server's bare one included) instead of sitting at the engine's default
        // size in the top-left corner. No effect natively.
        fit_canvas_to_parent: true,
        ..default()
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some((w, h)) = args.window {
            window.resolution = WindowResolution::new(w, h);
        }
        if args.any_bench() {
            window.present_mode = PresentMode::AutoNoVsync;
        }
        if args.background {
            // No camera draws to a hidden window, so Bevy never acquires its surface; unfocused
            // at creation, so winit does not activate the app on macOS.
            window.visible = false;
            window.focused = false;
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = args;
    window
}

/// The benchmark a launch runs.
#[derive(Clone, Debug, PartialEq)]
pub enum ChosenBench {
    Scrub,
    Region(RegionBenchConfig),
    Journey(JourneyBenchConfig),
    Globe(GlobeBenchConfig),
}

/// The benchmark the launch arguments ask for: the region bench over the low-flight bench over the
/// journey bench over the globe bench over the scrub bench. With `--region`, the region,
/// low-flight, journey and globe benches fly that region (the region and low-flight benches only
/// that one, with no pan or memory cycles; the globe bench holds over it alone); the scrub bench
/// leaves it to the launch.
/// `--keep-going` reaches every bench (the scrub bench's through its plugin).
pub fn chosen_bench(
    args: &LaunchArgs,
    target_fps: u32,
    exit_when_done: bool,
) -> Option<ChosenBench> {
    if args.region_bench {
        Some(ChosenBench::Region(RegionBenchConfig {
            keep_going: args.keep_going,
            ..match args.region {
                Some(region) => RegionBenchConfig::single(target_fps, exit_when_done, region),
                None => RegionBenchConfig::new(target_fps, exit_when_done),
            }
        }))
    } else if args.low_flight_bench {
        Some(ChosenBench::Region(RegionBenchConfig {
            keep_going: args.keep_going,
            ..match args.region {
                Some(region) => {
                    RegionBenchConfig::low_flight_single(target_fps, exit_when_done, region)
                }
                None => RegionBenchConfig::low_flight(target_fps, exit_when_done),
            }
        }))
    } else if args.journey_bench {
        Some(ChosenBench::Journey(JourneyBenchConfig {
            keep_going: args.keep_going,
            ..match args.region {
                Some(region) => JourneyBenchConfig::chosen(target_fps, exit_when_done, region),
                None => JourneyBenchConfig::new(target_fps, exit_when_done),
            }
        }))
    } else if args.globe_bench {
        Some(ChosenBench::Globe(GlobeBenchConfig {
            keep_going: args.keep_going,
            ..match args.region {
                Some(region) => GlobeBenchConfig::chosen(target_fps, exit_when_done, region),
                None => GlobeBenchConfig::new(target_fps, exit_when_done),
            }
        }))
    } else if args.scrub_bench {
        Some(ChosenBench::Scrub)
    } else {
        None
    }
}

/// Where a launch finds the assets that its folder lacks.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum AssetReach {
    /// Nowhere: the benchmarks and headless tools measure only the supplied bake.
    Folder,
    /// In the game's cache or a download, as its pictures ask for them.
    Tool,
    /// In the cache or a download, some of them ahead of need.
    Play,
}

#[cfg(not(target_arch = "wasm32"))]
fn asset_reach(args: &LaunchArgs, bench: bool) -> AssetReach {
    match (bench, args.game_cache, args.background) {
        (true, ..) => AssetReach::Folder,
        (_, true, _) => AssetReach::Tool,
        (_, _, true) => AssetReach::Folder,
        _ => AssetReach::Play,
    }
}

/// The region view's render scale for a launch outside a bug-shot repro: `--render-scale=` pins
/// it; without it the region and journey benches pin 1.0 (ruling F-2: their gates measure raw
/// cost against M3's numbers, and a dynamic scale would pass a high-flight regression at a lower
/// scale). The low-flight bench (its gate needs the ladder), play and the scrub bench adapt.
pub fn launch_render_scale(
    args: &LaunchArgs,
    bench: Option<&ChosenBench>,
) -> terrain::render_scale::RenderScale {
    let bench_pin = match bench {
        Some(ChosenBench::Region(config)) if config.path == bench::region::PathKind::High => {
            Some(1.0)
        }
        Some(ChosenBench::Journey(_)) => Some(1.0),
        _ => None,
    };
    let pin = args.render_scale.map(|s| s.get()).or(bench_pin);
    #[cfg(all(feature = "webgl", target_arch = "wasm32"))]
    {
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio() as f32);
        terrain::render_scale::RenderScale::for_webgl(pin, region::worker::on_mobile(), dpr)
    }
    #[cfg(not(all(feature = "webgl", target_arch = "wasm32")))]
    terrain::render_scale::RenderScale::new(pin)
}

/// The adaptive distant-model LOD scale for a launch: pinned at 1.0 on the high-flight region and
/// journey benches (ruling F-2) so their raw cost stays comparable, dynamic otherwise.
pub fn launch_model_lod_scale(bench: Option<&ChosenBench>) -> scene::ModelLodScale {
    match bench {
        Some(ChosenBench::Region(config)) if config.path == bench::region::PathKind::High => {
            scene::ModelLodScale::pinned(1.0)
        }
        Some(ChosenBench::Journey(_)) => scene::ModelLodScale::pinned(1.0),
        _ if cfg!(all(feature = "webgl", target_arch = "wasm32")) => {
            scene::ModelLodScale::for_webgl(region::worker::on_mobile())
        }
        _ => scene::ModelLodScale::default(),
    }
}

/// Reads `--from-shot`'s sidecar, if given (native only: the web cannot read a file).
fn shot_to_restore(args: &LaunchArgs) -> Option<Result<ShotPose, String>> {
    let path = args.from_shot.as_deref()?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        Some(session::snapshot::load_shot(std::path::Path::new(path)).map_err(|e| e.to_string()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        Some(Err("the web cannot read a shot's file".to_string()))
    }
}

/// Logs what the sender of a shared view saw it with, for whoever looks into a report made as a
/// link: the build, and the terrain quality their machine had stepped down to.
fn log_shared_view(app: &mut App, pose: &ShotPose) {
    let build = pose.build_sha.clone();
    let (noise, scale) = (pose.noise.as_ref().map(|n| n.reduction), pose.render_scale);
    let window = pose.window.logical_size();
    app.add_systems(Startup, move || {
        info!(
            build,
            ?window,
            ?noise,
            ?scale,
            "opening a shared view, as its sender saw it"
        );
    });
}

/// Builds the Time Fly app. Plugins are added here as milestones land.
pub fn app(
    session: &Session,
    #[cfg(target_arch = "wasm32")] _tables: timefly_core::packed::GlobeTables,
) -> App {
    let mut args = session.args().clone();
    // A repro opens a window of its shot's (logical) size unless `--window` chooses another.
    let shot = shot_to_restore(&args);
    // A shared link (`--view`) opens its view; one that cannot be read is reported over the
    // globe, and the launch is a plain one.
    let (shared, unreadable) = match args.view.as_deref().map(link::decode) {
        Some(Ok(view)) => (Some(view), None),
        Some(Err(error)) => (None, Some(error)),
        None => (None, None),
    };
    if unreadable.is_some() {
        args.view = None;
    }
    if let Some(Ok(pose)) = &shot {
        session::snapshot::repro_window(&mut args, pose);
    }
    let mut app = App::new();
    let (flight, look) = opening_globe_flight();
    app.insert_resource(flight).insert_resource(look);
    // Before `DefaultPlugins`: `LogPlugin` takes its layers from the diagnostics resources.
    app.add_plugins(DiagnosticsPlugin::new(session));
    // A plain launch reopens the window where the player left it (`window_memory`).
    #[cfg(not(target_arch = "wasm32"))]
    let remembered = window_memory::remembers_window(&args)
        .then(window_memory::window_file)
        .flatten();
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unused_mut, reason = "native-only window memory")
    )]
    let mut window = primary_window(&args);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(geometry) = remembered.as_deref().and_then(window_memory::load_geometry) {
        if let Some(position) = geometry.position {
            window.position = bevy::window::WindowPosition::At(position.into());
        }
        app.insert_resource(window_memory::PendingWindowRestore(geometry));
    }
    let default_fps = if cfg!(target_arch = "wasm32") {
        timefly_core::render_scale::WEB_TARGET_FPS
    } else {
        timefly_core::render_scale::NATIVE_TARGET_FPS
    };
    let target_fps = args.target_fps.unwrap_or(default_fps);
    let exit_when_done = !cfg!(target_arch = "wasm32");
    let bench = chosen_bench(&args, target_fps, exit_when_done);
    #[cfg(not(target_arch = "wasm32"))]
    match asset_reach(&args, bench.is_some()) {
        AssetReach::Folder => {}
        AssetReach::Tool => downloads::register_for_tool(&mut app),
        AssetReach::Play => downloads::register(&mut app),
    }
    // Each survey collection and the railway tiles have pins of their own in the data repository.
    // Native builds also support local packs and a cache.
    #[cfg(target_arch = "wasm32")]
    {
        use bevy::asset::{AssetApp, io::AssetSourceBuilder};
        for (name, root) in [
            ("osm", osm_assets()),
            ("modern", modern_assets()),
            ("ohm", ohm_assets()),
            ("railways", railway_assets()),
        ] {
            app.register_asset_source(name, AssetSourceBuilder::platform_default(&root, None));
        }
    }
    #[cfg(all(feature = "webgl", target_arch = "wasm32"))]
    {
        web_startup::install_opaque_webgl_context();
        if region::worker::on_mobile() {
            web_startup::cap_mobile_webgl_dpr(2.0);
        }
    }
    let plugins = DefaultPlugins
        .set(diagnostics::log_plugin())
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(AssetPlugin {
            // No asset ships a `.meta` file; without this the web build requests one per asset
            // and gets a 404 for each.
            meta_check: AssetMetaCheck::Never,
            ..default()
        });
    // A wider async compute pool for the era's pass and the region's prep.
    #[cfg(not(target_arch = "wasm32"))]
    let pool_sizes = task_pools::sizes_here(args.async_threads);
    #[cfg(not(target_arch = "wasm32"))]
    let plugins = plugins.set(task_pools::plugin(pool_sizes));
    // Bevy's web panic handler replaces the panic hook; ours chains console_error_panic_hook.
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.disable::<bevy::app::PanicHandlerPlugin>();
    app.add_plugins(plugins);
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(tables::RestPlugin);
    #[cfg(feature = "webgl")]
    app.add_plugins(gpu_table::TablePlugin);
    #[cfg(all(feature = "webgl", target_arch = "wasm32"))]
    app.add_plugins(webgl::WebGlPlugin);
    // A hidden window is never focused: update as fast as a focused one would, not at the
    // unfocused low-power rate.
    #[cfg(not(target_arch = "wasm32"))]
    if args.background {
        app.insert_resource(bevy::winit::WinitSettings::continuous());
    }
    // A tap on the page beside the canvas takes its focus, and Bevy then paces the frames by a
    // timer instead of the display. The browser itself stops a hidden tab.
    #[cfg(target_arch = "wasm32")]
    app.insert_resource(bevy::winit::WinitSettings::continuous());
    #[cfg(not(target_arch = "wasm32"))]
    if args.offscreen {
        app.add_plugins(bench::offscreen::OffscreenPlugin);
    }
    // After `DefaultPlugins`, whose clipboard the notice's copyable text would otherwise add first.
    ui::crash_notice::add_pending_in_game_notice(&mut app);
    app.add_plugins((
        (
            clusters::NoClusteringPlugin,
            idle_views::IdleViewTexturesPlugin,
            idle_views::ReplacedTexturesPlugin,
            scene::EdgesPlugin,
            scene::DrawnOncePlugin,
        ),
        time::TimePlugin,
        GlobeDataPlugin::default(),
        (
            GlobePlugin,
            globe::dive_outline::DiveOutlinePlugin,
            globe::political::PoliticalMapPlugin,
        ),
        // The pass and land use share the region plugin's tile index, frame cache and grid loader.
        (RegionPlugin, HydroPlugin, landuse::LandUsePlugin),
        (
            TerrainCdlodPlugin,
            terrain::landing_mark::LandingMarkPlugin,
            wildlife::marks::WildlifeMarkPlugin,
        ),
        (
            sky::SkyPlugin,
            night::stars::StarsPlugin,
            underwater::UnderwaterPlugin,
            scene::ModelLodPlugin,
        ),
        (
            water::WaterPlugin,
            scatter::ScatterPlugin,
            boulders::BoulderPlugin,
            (railways::RailwayPlugin, subway::SubwayPlugin),
            aerialways::AerialwaysPlugin,
            escalators::EscalatorsPlugin,
            airports::AirportsPlugin,
            (
                airships::AirshipsPlugin,
                balloons::BalloonsPlugin,
                warplanes::WarplanesPlugin,
                tanks::TanksPlugin,
            ),
            (
                landmarks::LandmarksPlugin,
                swings::SwingsPlugin,
                caulkers::CaulkersPlugin,
                bathers::BathersPlugin,
                people::PeoplePlugin,
            ),
            (volcano::VolcanoPlugin, waterfalls::WaterfallsPlugin),
            plants::PlantPlugin,
            voxel::VoxelRockPlugin,
            settlement::SettlementPlugin,
            ships::ShipsPlugin,
            wildlife::WildlifePlugin,
        ),
        warmup::RegionWarmupPlugin,
        GlobeFlightPlugin,
        RegionNavigationPlugin,
        FlyCameraPlugin,
        CreaturePlugin,
        cloud::CloudPlugin,
        GameUiPlugins,
    ));
    application::position::install(&mut app);
    app.add_plugins(ShotRestorePlugin);
    // Plain play makes sound; the benches, headless tools and capture tours stay silent.
    if audio::plays_sound(&args, bench.is_some()) {
        app.add_plugins(audio::SoundPlugin {
            ambient: args.ambient,
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Startup, task_pools::log_sizes(pool_sizes));
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = remembered {
        app.add_plugins(window_memory::WindowMemoryPlugin { path });
    }
    #[cfg(not(target_arch = "wasm32"))]
    if resume::saves_flight(&args) && asset_reach(&args, bench.is_some()) == AssetReach::Play {
        app.add_plugins((updates::UpdatesPlugin, updates::data::MapDataPlugin));
    }
    app.world_mut()
        .resource_mut::<globe::political::PoliticalMap>()
        .language = args.map_language.clone().unwrap_or_else(|| "en".into());
    if args.night {
        app.insert_resource(night::NightPreview);
    }
    app.insert_resource(region::worker::WorkerChoice::from_flag(args.worker));
    // The player's settings (`settings`): loaded for every launch, written only by play ones.
    let play = bench.is_none() && resume::saves_flight(&args);
    let settings = settings::SettingsStore::for_this_machine().map(|store| {
        let loaded = store.load();
        let start =
            settings::startup_settings(loaded, args.controls, play, cfg!(target_arch = "wasm32"));
        let saved = start.save.then(|| store.save(&start.settings));
        let (place, problem) = (store.describe(), start.problem.clone());
        app.add_systems(Startup, move || {
            if let Some(problem) = &problem {
                warn!(settings = %place, %problem, "settings: using the defaults");
            }
            match &saved {
                Some(Err(e)) => warn!(settings = %place, error = %e, "settings: not saved"),
                Some(Ok(())) => info!(settings = %place, "settings saved"),
                None => {}
            }
        });
        if let Some(store) = start.writable(store) {
            app.insert_resource(store);
        }
        start.settings
    });
    let settings = settings.unwrap_or_default();
    // `--controls=minecraft` (or `"controls": "minecraft"` in the settings) flies with
    // Minecraft's keys and a grabbed mouse. The benches script their own flight, so they keep
    // the default.
    let controls = settings::chosen_controls(args.controls, &settings);
    let hud_scale = settings.chosen_hud_scale();
    app.insert_resource(settings);
    if bench.is_none() && controls != flight_input::ControlScheme::default() {
        app.insert_resource(controls);
        app.add_systems(Startup, move || {
            info!(controls = controls.name(), "controls")
        });
    }
    if bench.is_none() && !ui::hud_scale::is_default(hud_scale) {
        app.insert_resource(UiScale(hud_scale));
        app.add_systems(Startup, move || info!(hud_scale, "hud scale"));
    }
    // `--no-dunes` reaches every region's look, in play and in the benches.
    app.insert_resource(terrain::TerrainOptions {
        dunes: !args.no_dunes,
    });
    // `--noise` pins the terrain's noise simplification in play and every bench; a repro of a
    // bug shot pins the shot's own reduction unless `--noise` was given.
    let noise = match &shot {
        Some(Ok(pose)) if bench.is_none() => session::snapshot::repro_noise(args.noise, pose),
        _ if cfg!(all(feature = "webgl", target_arch = "wasm32"))
            && region::worker::on_mobile()
            && bench.is_none()
            && args.noise == args::NoiseMode::Adaptive =>
        {
            terrain::NoiseQuality::new(args::NoiseMode::Simple)
        }
        _ => terrain::NoiseQuality::new(args.noise),
    };
    // The web simplifies the noise below 28 fps, not at its 30 fps budget (owner, 2026-11-30).
    let noise = if cfg!(target_arch = "wasm32") {
        noise.with_simplify_below_fps(terrain::WEB_NOISE_SIMPLIFY_BELOW_FPS)
    } else {
        noise
    };
    app.insert_resource(noise);
    // `--render-scale` pins the region view's render scale the same way (M4 Task 13d), and the
    // region and journey benches pin it at 1.0 without it (ruling F-2); the quality ladder keys
    // both on the frame budget.
    let render_scale = match &shot {
        Some(Ok(pose)) if bench.is_none() => {
            session::snapshot::repro_render_scale(args.render_scale, pose)
        }
        _ => launch_render_scale(&args, bench.as_ref()),
    };
    app.insert_resource(render_scale)
        .insert_resource(launch_model_lod_scale(bench.as_ref()))
        .insert_resource(terrain::render_scale::FrameBudget::for_fps(target_fps));
    // The GPU frame timer feeds the quality ladder in play as well as the benches' reports.
    app.add_plugins(diagnostics::gpu_time::GpuTimePlugin);
    // A plain launch saves the flight as the player flies, and starts where it was left
    // (`resume`); a bug shot's repro or `--region` chooses its own start.
    let store = (bench.is_none() && resume::saves_flight(&args))
        .then(resume::ResumeStore::for_this_machine)
        .flatten();
    let resumed = match (&store, &shot) {
        (Some(store), None) if resume::resumes_flight(&args) => match resume::load(store) {
            Ok(pose) => pose,
            Err(e) => {
                app.add_systems(Startup, move || {
                    warn!(error = %e, "resume: starting at the usual place instead");
                });
                None
            }
        },
        _ => None,
    };
    let uses_default_opening = match &shot {
        Some(shot) => shot.is_err(),
        None => args.region.is_none() && shared.is_none() && resumed.is_none(),
    };
    if let Some(error) = unreadable.filter(|_| bench.is_none()) {
        app.insert_resource(ui::share_link::UnreadableLink(error));
    }
    if bench.is_none() && uses_default_opening {
        time::set_starting_age(&mut app, opening_age());
    }
    if let Some(store) = store {
        app.add_plugins(resume::ResumePlugin { store });
    }
    // What the fly sees counts for the player's tally; the benches keep none.
    if bench.is_none() {
        let store = resume::saves_flight(&args)
            .then(discoveries::SightingsStore::for_this_machine)
            .flatten();
        app.add_plugins((
            discoveries::DiscoveriesPlugin { store },
            spotting::SpottingPlugin,
        ));
    }
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(timefly_shell::usage::UsagePlugin);
    // A choice that can't be kept would have to be asked for at every launch.
    #[cfg(not(target_arch = "wasm32"))]
    if play
        && timefly_shell::usage::native::counts()
        && app.world().contains_resource::<settings::SettingsStore>()
    {
        let choice =
            timefly_shell::usage::native::Choice::of(app.world().resource::<settings::Settings>());
        if choice != Some(timefly_shell::usage::native::Choice::Off) {
            app.add_plugins((
                timefly_shell::usage::UsagePlugin,
                timefly_shell::usage::native::NativeUsagePlugin { choice },
                ui::count_question::CountQuestionPlugin,
            ));
        }
    }
    // The key strip (`ui::key_strip`) is for players: the benches hide it.
    if bench.is_some() {
        app.insert_resource(ui::key_strip::NoKeyStrip);
    }
    // The benches enter their own regions; a `--region` launch region is play or the scrub
    // bench's start.
    match bench {
        Some(ChosenBench::Region(config)) => {
            app.add_plugins(RegionBenchPlugin(config));
        }
        Some(ChosenBench::Journey(config)) => {
            app.add_plugins(JourneyBenchPlugin(config));
        }
        Some(ChosenBench::Globe(config)) => {
            app.add_plugins(GlobeBenchPlugin(config));
        }
        chosen => {
            // `--from-shot` over `--region`.
            match shot {
                Some(Ok(pose)) => {
                    app.insert_resource(ShotRestore::new(pose));
                }
                Some(Err(e)) => {
                    app.add_systems(Startup, move || {
                        error!(error = %e, "--from-shot: starting at the usual place instead");
                    });
                }
                None => {
                    if let Some(view) = shared {
                        time::set_starting_age(&mut app, YearsBp(view.pose.era_years));
                        log_shared_view(&mut app, &view.pose);
                        app.insert_resource(ShotRestore::shared(view));
                    } else if let Some(pose) = resumed {
                        // The saved era from the first frame, so the globe loads it once.
                        time::set_starting_age(&mut app, YearsBp(pose.era_years));
                        app.insert_resource(ShotRestore::resume(pose));
                    } else if let Some(region) = args.region {
                        app.insert_resource(LaunchRegion(region));
                    }
                }
            }
            if chosen == Some(ChosenBench::Scrub) {
                app.add_plugins(ScrubBenchPlugin {
                    target_fps,
                    exit_when_done,
                    keep_going: args.keep_going,
                });
            }
        }
    }
    app
}

#[cfg(target_arch = "wasm32")]
use timefly_shell::{modern_assets, ohm_assets, osm_assets, railway_assets};

#[cfg(test)]
#[path = "tests/mod.rs"]
mod cross_plugin_tests;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_opens_on_the_stop_nearest_12_ka() {
        let age = opening_age();
        assert_eq!(age, YearsBp(11_995.0));
        assert!(
            StopCatalog::shipped()
                .stops()
                .iter()
                .any(|stop| stop.age == age)
        );
    }

    #[test]
    fn the_globe_bench_comes_after_the_journey_bench_and_before_the_scrub_bench() {
        let chosen = |args: LaunchArgs| chosen_bench(&args, 60, true);
        let globe = LaunchArgs {
            scrub_bench: true,
            globe_bench: true,
            ..default()
        };
        assert_eq!(
            chosen(globe.clone()),
            Some(ChosenBench::Globe(GlobeBenchConfig::new(60, true)))
        );
        assert!(matches!(
            chosen(LaunchArgs {
                journey_bench: true,
                ..globe.clone()
            }),
            Some(ChosenBench::Journey(_))
        ));
        // `--region` holds over that place alone; `--keep-going` reaches it.
        let arg = args::parse_region("20,37.5,0").unwrap();
        let Some(ChosenBench::Globe(c)) = chosen(LaunchArgs {
            region: Some(arg),
            keep_going: true,
            ..globe
        }) else {
            panic!("not the globe bench");
        };
        assert_eq!(c.stops.len(), 1);
        assert_eq!(c.stops[0].region, arg);
        assert!(c.keep_going);
    }

    #[test]
    fn the_benches_take_precedence_in_order() {
        use bench::region::CHOSEN_REGION;
        let arg = args::parse_region("20,37.5,0").unwrap();
        let chosen = |args: LaunchArgs| chosen_bench(&args, 60, true);
        // The region bench over the journey bench over the scrub bench.
        let all = LaunchArgs {
            scrub_bench: true,
            region_bench: true,
            journey_bench: true,
            ..default()
        };
        assert_eq!(
            chosen(all.clone()),
            Some(ChosenBench::Region(RegionBenchConfig::new(60, true)))
        );
        let journey = LaunchArgs {
            region_bench: false,
            ..all.clone()
        };
        assert_eq!(
            chosen(journey.clone()),
            Some(ChosenBench::Journey(JourneyBenchConfig::new(60, true)))
        );
        assert_eq!(
            chosen(LaunchArgs {
                journey_bench: false,
                ..journey.clone()
            }),
            Some(ChosenBench::Scrub)
        );
        assert_eq!(chosen(LaunchArgs::default()), None);
        // `--region` names the region either bench flies.
        let Some(ChosenBench::Journey(c)) = chosen(LaunchArgs {
            region: Some(arg),
            ..journey
        }) else {
            panic!("not the journey bench");
        };
        assert_eq!(c.routes.len(), 1);
        assert_eq!(
            (c.routes[0].region.name, c.routes[0].region.arg),
            (CHOSEN_REGION, arg)
        );
        assert_eq!(c.journeys.len(), bench::journey::JOURNEY_CYCLES as usize);
        assert_eq!(
            chosen(LaunchArgs {
                region: Some(arg),
                ..all
            }),
            Some(ChosenBench::Region(RegionBenchConfig::single(
                60, true, arg
            )))
        );
        // A bare `--region` is play, not a bench.
        assert_eq!(
            chosen(LaunchArgs {
                region: Some(arg),
                ..default()
            }),
            None
        );
    }

    /// M4 Task 13: `--low-flight-bench` runs the region bench's machinery over the low path in
    /// the low-flight regions, under the region bench and over the journey bench, and takes
    /// `--region` and `--keep-going` as the region bench does.
    #[test]
    fn the_low_flight_bench_is_chosen_between_the_region_and_journey_benches() {
        let arg = args::parse_region("62,27,0").unwrap();
        let chosen = |args: LaunchArgs| chosen_bench(&args, 60, true);
        let low = LaunchArgs {
            low_flight_bench: true,
            journey_bench: true,
            scrub_bench: true,
            ..default()
        };
        assert_eq!(
            chosen(low.clone()),
            Some(ChosenBench::Region(RegionBenchConfig::low_flight(60, true)))
        );
        assert_eq!(
            chosen(LaunchArgs {
                region_bench: true,
                ..low.clone()
            }),
            Some(ChosenBench::Region(RegionBenchConfig::new(60, true)))
        );
        let Some(ChosenBench::Region(single)) = chosen(LaunchArgs {
            region: Some(arg),
            keep_going: true,
            ..low
        }) else {
            panic!("not the low-flight bench");
        };
        assert_eq!(single.path, bench::region::PathKind::Low);
        assert_eq!(single.single_region(), Some(arg));
        assert!(single.keep_going);
        let full = RegionBenchConfig::low_flight(60, true);
        assert_eq!(full.regions, bench::region::LOW_FLIGHT_REGIONS.to_vec());
        assert_eq!(full.cycles, bench::region::MEMORY_CYCLES);
    }

    /// Ruling F-2: the region and journey benches' gates measure raw cost against M3's numbers,
    /// so they pin the render scale at 1.0 unless `--render-scale=` asks for another (a dynamic
    /// scale would pass a high-flight regression at a lower scale); their header says so. The
    /// low-flight bench's gate needs the ladder: it stays dynamic, as play and the scrub bench do.
    #[test]
    fn the_region_and_journey_benches_pin_the_render_scale_at_full() {
        use bench::region::render_scale_line;
        let scale = |args: LaunchArgs| {
            let bench = chosen_bench(&args, 60, true);
            let scale = launch_render_scale(&args, bench.as_ref());
            (
                scale.is_pinned().then(|| scale.scale()),
                render_scale_line(&scale),
            )
        };
        let pinned = (Some(1.0), "render scale: pinned at 1.00".to_string());
        let dynamic = (None, "render scale: dynamic".to_string());
        let region = args::parse_region("62,27,0").unwrap();
        for (args, want) in [
            (
                LaunchArgs {
                    region_bench: true,
                    ..default()
                },
                &pinned,
            ),
            (
                LaunchArgs {
                    region_bench: true,
                    region: Some(region),
                    ..default()
                },
                &pinned,
            ),
            (
                LaunchArgs {
                    journey_bench: true,
                    ..default()
                },
                &pinned,
            ),
            (
                LaunchArgs {
                    low_flight_bench: true,
                    ..default()
                },
                &dynamic,
            ),
            (
                LaunchArgs {
                    low_flight_bench: true,
                    journey_bench: true,
                    ..default()
                },
                &dynamic,
            ),
            (
                LaunchArgs {
                    scrub_bench: true,
                    ..default()
                },
                &dynamic,
            ),
            (LaunchArgs::default(), &dynamic),
        ] {
            assert_eq!(&scale(args.clone()), want, "{args:?}");
        }
        // `--render-scale=` wins everywhere.
        let at = args::parse_launch_args(["--render-scale=0.75".to_string()]).render_scale;
        assert!(at.is_some());
        for args in [
            LaunchArgs {
                region_bench: true,
                render_scale: at,
                ..default()
            },
            LaunchArgs {
                journey_bench: true,
                render_scale: at,
                ..default()
            },
            LaunchArgs {
                low_flight_bench: true,
                render_scale: at,
                ..default()
            },
        ] {
            assert_eq!(
                scale(args.clone()),
                (Some(0.75), "render scale: pinned at 0.75".to_string()),
                "{args:?}"
            );
        }
    }

    #[test]
    fn keep_going_reaches_the_benches() {
        let arg = args::parse_region("20,37.5,0").unwrap();
        for keep_going in [false, true] {
            for region in [None, Some(arg)] {
                let args = |region_bench, journey_bench| LaunchArgs {
                    region_bench,
                    journey_bench,
                    keep_going,
                    region,
                    ..default()
                };
                let Some(ChosenBench::Region(r)) = chosen_bench(&args(true, false), 60, true)
                else {
                    panic!("not the region bench");
                };
                assert_eq!(r.keep_going, keep_going);
                let Some(ChosenBench::Journey(j)) = chosen_bench(&args(false, true), 60, true)
                else {
                    panic!("not the journey bench");
                };
                assert_eq!(j.keep_going, keep_going);
            }
        }
    }

    #[test]
    fn the_canvas_fills_its_page() {
        // On the web the canvas follows its parent's size, so any page (the dev server's bare
        // one or `packaging/web/index.html`) shows the game across the whole window, not at the
        // engine's default size in the top-left corner. Natively the setting does nothing.
        assert!(primary_window(&LaunchArgs::default()).fit_canvas_to_parent);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_background_launch_opens_its_window_hidden_and_unfocused() {
        // The capture tours render offscreen: the window must neither show nor take the focus
        // (on macOS an unfocused first window also keeps winit from activating the app).
        let shown = primary_window(&LaunchArgs::default());
        assert!(shown.visible && shown.focused);
        let hidden = primary_window(&LaunchArgs {
            background: true,
            window: Some((800, 600)),
            ..LaunchArgs::default()
        });
        assert!(!hidden.visible && !hidden.focused);
        assert_eq!(hidden.resolution.width(), 800.0);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn only_play_and_a_tour_that_asks_look_past_the_assets_folder() {
        let reach = |background, game_cache, bench| {
            let args = LaunchArgs {
                background,
                game_cache,
                ..default()
            };
            asset_reach(&args, bench)
        };
        assert_eq!(reach(false, false, false), AssetReach::Play);
        assert_eq!(reach(true, false, false), AssetReach::Folder);
        assert_eq!(reach(true, true, false), AssetReach::Tool);
        assert_eq!(reach(false, true, false), AssetReach::Tool);
        assert_eq!(reach(false, false, true), AssetReach::Folder);
        assert_eq!(reach(true, true, true), AssetReach::Folder);
    }

    #[test]
    fn launch_model_lod_scale_pins_high_flight_and_journey_benches() {
        assert!(!launch_model_lod_scale(None).is_pinned());
        let high = chosen_bench(
            &LaunchArgs {
                region_bench: true,
                ..default()
            },
            60,
            true,
        );
        let pinned_high = launch_model_lod_scale(high.as_ref());
        assert!(pinned_high.is_pinned());
        assert_eq!(pinned_high.scale(), 1.0);

        let low = chosen_bench(
            &LaunchArgs {
                low_flight_bench: true,
                ..default()
            },
            60,
            true,
        );
        assert!(!launch_model_lod_scale(low.as_ref()).is_pinned());

        let journey = chosen_bench(
            &LaunchArgs {
                journey_bench: true,
                ..default()
            },
            60,
            true,
        );
        let pinned_journey = launch_model_lod_scale(journey.as_ref());
        assert!(pinned_journey.is_pinned());
        assert_eq!(pinned_journey.scale(), 1.0);
    }
}
