use timefly_core::render_scale::RENDER_SCALE_MIN;

use super::*;
use crate::args::NoiseMode;

const BUDGET: f32 = 1000.0 / 60.0;

/// A GPU-bound scene: `fixed + pixels × s²`, plus `noise` ms while the terrain paint noise is
/// at full detail (scaled by the pixels too: it is per-pixel shading).
#[derive(Copy, Clone, Debug)]
struct Scene {
    fixed: f32,
    pixels: f32,
    noise: f32,
}

impl Scene {
    fn ms(self, scale: f32, reduction: f32) -> f32 {
        self.fixed + (self.pixels + self.noise * (1.0 - reduction)) * scale * scale
    }
}

/// About the Amazon canopy at 2560 × 1440 (23.5 ms at full scale with the noise simplified).
const HEAVY: Scene = Scene {
    fixed: 5.3,
    pixels: 18.2,
    noise: 1.5,
};
/// A light scene: high over open ground.
const LIGHT: Scene = Scene {
    fixed: 2.0,
    pixels: 5.0,
    noise: 1.0,
};

/// What a run of the ladder saw: every noise switch and scale change, with its time.
#[derive(Default, Debug)]
struct Seen {
    noise: Vec<(f32, Switch)>,
    scale: Vec<(f32, ScaleChange)>,
}

/// Runs both rungs through [`ladder_step`] for `secs` of 60 Hz-ish GPU readings of `scene`, and
/// checks the ladder's order on every frame.
fn run(
    noise: &mut NoiseQuality,
    scale: &mut RenderScale,
    scene: Scene,
    secs: f32,
    seen: &mut Seen,
    start: f32,
) {
    let mut t = 0.0;
    let mut frame = 0u32;
    while t < secs {
        // A little deterministic jitter on the readings.
        let jitter = 1.0 + 0.04 * ((frame * 7919 % 13) as f32 / 6.0 - 1.0);
        let ms = scene.ms(scale.scale(), noise.reduction()) * jitter;
        let dt = ms.max(8.0) / 1000.0;
        let before = (noise.reduction(), scale.scale());
        let step = ladder_step(noise, scale, dt, Some(FrameLoad::gpu(ms)), BUDGET);
        t += dt;
        frame += 1;
        if let Some(s) = step.noise {
            seen.noise.push((start + t, s));
        }
        if let Some(c) = step.scale {
            seen.scale.push((start + t, c));
        }
        let (reduction, s) = (noise.reduction(), scale.scale());
        // Down: the scale drops only with the noise used up (or pinned).
        if s < before.1 {
            assert!(
                noise.is_pinned() || before.0 >= 1.0,
                "the scale dropped at {} with the noise at {}",
                start + t,
                before.0
            );
        }
        // Up: the noise comes back only with the scale at the top (or pinned).
        if reduction < before.0 {
            assert!(
                scale.at_top(),
                "the noise came back at {} with the scale at {s}",
                start + t
            );
        }
    }
}

#[test]
fn the_ladder_simplifies_the_noise_first_and_restores_the_scale_first() {
    let mut noise = NoiseQuality::default();
    let mut scale = RenderScale::default();
    let mut seen = Seen::default();
    run(&mut noise, &mut scale, HEAVY, 30.0, &mut seen, 0.0);
    assert_eq!(noise.reduction(), 1.0);
    let settled = scale.scale();
    assert!((RENDER_SCALE_MIN..1.0).contains(&settled), "{seen:?}");
    assert!(HEAVY.ms(settled, 1.0) <= BUDGET, "{settled}");
    // The noise went first.
    assert!(seen.noise[0].0 < seen.scale[0].0, "{seen:?}");
    // Settled: nothing changes in the last 15 s.
    assert!(seen.scale.iter().all(|(t, _)| *t < 15.0), "{seen:?}");
    assert_eq!(seen.noise.len(), 1, "{seen:?}");

    run(&mut noise, &mut scale, LIGHT, 60.0, &mut seen, 30.0);
    assert_eq!(scale.scale(), 1.0, "{seen:?}");
    assert_eq!(noise.reduction(), 0.0, "{seen:?}");
    // The scale came back before the noise did.
    let last_raise = seen.scale.last().unwrap().0;
    let restore = seen.noise.last().unwrap();
    assert!(!restore.1.reduced && restore.0 > last_raise, "{seen:?}");
    assert_eq!(seen.noise.len(), 2, "one switch each way: {seen:?}");
}

/// Final review Minor 1 (ledger L389): a display slower than the budget (50 Hz at the 60 fps
/// budget) paces every frame at its 20 ms interval however light the scene, and with no GPU
/// readings that is all the ladder sees. At the display's own pace it is not over budget: the
/// noise stays at full detail and the scale at 1.0 (it simplified the noise, then ratcheted the
/// scale down to 0.5). A load over the display's interval still walks down the ladder.
#[test]
fn a_slower_display_at_its_own_pace_keeps_full_noise_and_scale() {
    let display = 20.0;
    let mut noise = NoiseQuality::default();
    let mut scale = RenderScale::default();
    let mut seen = Seen::default();
    let paced = |noise: &mut NoiseQuality,
                 scale: &mut RenderScale,
                 seen: &mut Seen,
                 real: f32,
                 secs: f32| {
        let ms = (real / display).ceil().max(1.0) * display;
        for _ in 0..(secs * 1000.0 / ms) as u32 {
            let load = frame_load(&[], None, ms, Some(display));
            assert_eq!(load, Some(FrameLoad::paced(ms, display)));
            let step = ladder_step(noise, scale, ms / 1000.0, load, BUDGET);
            seen.noise.extend(step.noise.map(|s| (0.0, s)));
            seen.scale.extend(step.scale.map(|c| (0.0, c)));
        }
    };
    paced(&mut noise, &mut scale, &mut seen, LIGHT.ms(1.0, 0.0), 120.0);
    assert_eq!(noise.reduction(), 0.0, "{seen:?}");
    assert_eq!(scale.scale(), 1.0, "{seen:?}");
    assert!(seen.noise.is_empty() && seen.scale.is_empty(), "{seen:?}");
    // Over the display's interval (every frame waits two): simplified, then scaled down.
    paced(&mut noise, &mut scale, &mut seen, 1.5 * display, 10.0);
    assert_eq!(noise.reduction(), 1.0, "{seen:?}");
    assert!(scale.scale() < 1.0, "{seen:?}");
}

#[test]
fn a_pinned_rung_is_skipped_and_the_other_still_adapts() {
    // The noise pinned at full: the scale drops at once.
    let mut noise = NoiseQuality::new(NoiseMode::Full);
    let mut scale = RenderScale::default();
    let mut seen = Seen::default();
    run(&mut noise, &mut scale, HEAVY, 20.0, &mut seen, 0.0);
    assert_eq!(noise.reduction(), 0.0);
    assert!(scale.scale() < 1.0);
    assert!(seen.noise.is_empty());

    // The scale pinned: the noise simplifies under load and comes back without it.
    let mut noise = NoiseQuality::default();
    let mut scale = RenderScale::new(Some(0.9));
    let mut seen = Seen::default();
    run(&mut noise, &mut scale, HEAVY, 20.0, &mut seen, 0.0);
    assert_eq!(noise.reduction(), 1.0);
    assert_eq!(scale.scale(), 0.9);
    run(&mut noise, &mut scale, LIGHT, 20.0, &mut seen, 20.0);
    assert_eq!(noise.reduction(), 0.0);
    assert_eq!(scale.scale(), 0.9);
    assert!(seen.scale.is_empty());
}

#[test]
fn leaving_the_region_resets_the_ladder_but_not_its_pins() {
    let mut app = App::new();
    app.add_message::<crate::terrain::TerrainQualityChanged>()
        .add_systems(Update, update_quality_ladder);
    for (mode, pin, want) in [
        (NoiseMode::Full, None, (0.0, 1.0)),
        (NoiseMode::Simple, Some(0.6), (1.0, 0.6)),
        (NoiseMode::Adaptive, None, (0.0, 1.0)),
    ] {
        let mut noise = NoiseQuality::new(mode);
        let mut scale = RenderScale::new(pin);
        if mode == NoiseMode::Adaptive {
            run(
                &mut noise,
                &mut scale,
                HEAVY,
                20.0,
                &mut Seen::default(),
                0.0,
            );
            assert_eq!(noise.reduction(), 1.0);
            assert!(scale.scale() < 1.0);
        }
        app.insert_resource(noise).insert_resource(scale);
        // No active region camera: the system resets both.
        app.update();
        let noise = app.world().resource::<NoiseQuality>();
        let scale = app.world().resource::<RenderScale>();
        assert_eq!((noise.reduction(), scale.scale()), want, "{mode:?}");
        assert_eq!(noise.mode(), mode, "{mode:?}");
        assert_eq!(scale.is_pinned(), pin.is_some(), "{mode:?}");
    }
}

/// A fast machine's globe started soft: the frames that prepared its graphics had lowered the
/// scale before anything was seen (2026-12-25).
#[test]
fn the_globes_scale_waits_for_the_loading_screen_to_go() {
    let mut app = App::new();
    app.add_message::<crate::terrain::TerrainQualityChanged>()
        .add_systems(Update, update_quality_ladder)
        .init_resource::<NoiseQuality>()
        .insert_resource(RenderScale::default().with_globe())
        .insert_resource(LadderLoad {
            dt_s: 0.5,
            load: Some(FrameLoad::paced(500.0, 1000.0 / 60.0)),
            last_gpu_s: None,
        });
    app.world_mut().spawn((GlobeCamera, Camera::default()));
    for (status, softens) in [
        (GlobeRenderStatus::PreparingGpu, false),
        (GlobeRenderStatus::Interactive { first_frame: 9 }, true),
    ] {
        app.insert_resource(status.clone());
        for _ in 0..12 {
            app.update();
        }
        let scale = app
            .world()
            .resource::<RenderScale>()
            .scale_of(ScaledWorld::Globe);
        assert_eq!(scale < 1.0, softens, "{status:?}: {scale}");
    }
}

#[test]
fn the_load_is_the_gpu_time_while_fresh_else_the_frame_time() {
    let hz60 = Some(1000.0 / 60.0);
    assert_eq!(
        frame_load(&[10.0, 14.0], Some(0.0), 30.0, hz60),
        Some(FrameLoad::gpu(12.0))
    );
    // A reading arrived lately: wait for the next one rather than read the frame.
    assert_eq!(frame_load(&[], Some(0.2), 30.0, hz60), None);
    // None lately, or ever: the frame time, paced as the display paces it.
    assert_eq!(
        frame_load(&[], Some(0.6), 30.0, hz60),
        Some(FrameLoad::paced(30.0, 1000.0 / 60.0))
    );
    assert_eq!(
        frame_load(&[], None, 30.0, None),
        Some(FrameLoad::frame(30.0))
    );
    assert_eq!(frame_load(&[], None, 0.0, None), None);
    if !cfg!(target_arch = "wasm32") {
        assert!((display_interval_ms(Some(120_000)) - 1000.0 / 120.0).abs() < 1e-4);
    }
    assert_eq!(display_interval_ms(None), 1000.0 / 60.0);
    assert_eq!(display_interval_ms(Some(0)), 1000.0 / 60.0);
    assert!(!presents_paced(PresentMode::AutoNoVsync) || cfg!(target_arch = "wasm32"));
    assert!(presents_paced(PresentMode::Fifo));
    assert!(presents_paced(PresentMode::AutoVsync));
}

#[test]
fn sizes_and_window_positions_follow_the_scale() {
    assert_eq!(
        scaled_size(UVec2::new(2560, 1440), 0.75),
        UVec2::new(1920, 1080)
    );
    assert_eq!(
        scaled_size(UVec2::new(2560, 1440), 0.8),
        UVec2::new(2048, 1152)
    );
    assert_eq!(scaled_size(UVec2::new(3, 1), 0.25), UVec2::new(1, 1));
    // A 1280 × 720 logical window (2560 × 1440 physical) over a 1920 × 1080 image.
    let window = Vec2::new(1280.0, 720.0);
    let view = Vec2::new(1920.0, 1080.0);
    assert_eq!(
        window_to_view(Vec2::new(640.0, 360.0), window, view),
        Vec2::new(960.0, 540.0)
    );
    assert_eq!(window_to_view(Vec2::ZERO, window, view), Vec2::ZERO);
    assert_eq!(window_to_view(window, window, view), view);
    assert_eq!(window_to_view(Vec2::ONE, window, window), Vec2::ONE);
}

#[test]
fn a_tally_reports_the_range_median_and_switches() {
    let mut tally = ScaleTally::default();
    assert_eq!(tally.summary(), "no frames");
    for s in [1.0, 1.0, 0.8, 0.75, 0.75, 0.8, 0.8] {
        tally.record(s);
    }
    assert_eq!(tally.frames(), 7);
    assert_eq!(tally.min_median_max(), Some((0.75, 0.8, 1.0)));
    assert_eq!(tally.switches(), 3);
    assert_eq!(
        tally.summary(),
        "min 0.75, median 0.80, max 1.00, 3 switches"
    );
    let mut pinned = ScaleTally::default();
    for _ in 0..5 {
        pinned.record(0.6);
    }
    assert_eq!(
        pinned.summary(),
        "min 0.60, median 0.60, max 0.60, 0 switches"
    );
}

#[test]
fn reports_name_the_scale_mode() {
    assert_eq!(RenderScale::default().label(), "dynamic");
    assert_eq!(RenderScale::new(Some(0.75)).label(), "pinned at 0.75");
    assert_eq!(RenderScale::new(Some(0.1)).label(), "pinned at 0.25");
    assert_eq!(FrameBudget::for_fps(30).ms, 1000.0 / 30.0);
}

/// Headless apps step their clocks by hand; without the game's GPU timer the ladder reads no
/// load at all, and with it (readings or not) the frame time is the fallback.
#[test]
fn the_ladder_reads_a_load_only_where_the_gpu_timer_is_installed() {
    use crate::diagnostics::gpu_time::GpuFrameTime;
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<GpuFrameMeasured>()
        .init_resource::<LadderLoad>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(50),
        ))
        .add_systems(Update, measure_frame_load);
    app.update();
    app.update();
    assert_eq!(app.world().resource::<LadderLoad>().load, None);
    app.insert_resource(GpuFrameTime::unavailable());
    app.update();
    let load = app.world().resource::<LadderLoad>().load.unwrap();
    assert!((load.ms - 50.0).abs() < 1e-3, "{load:?}");
    assert_eq!(load.source, timefly_core::render_scale::LoadSource::Frame);

    let monitor = |rate| Monitor {
        name: None,
        physical_height: 1080,
        physical_width: 1920,
        physical_position: IVec2::ZERO,
        refresh_rate_millihertz: Some(rate),
        scale_factor: 1.0,
        video_modes: Vec::new(),
    };
    let primary = app
        .world_mut()
        .spawn((monitor(120_000), bevy::window::PrimaryMonitor))
        .id();
    let external = app.world_mut().spawn(monitor(75_000)).id();
    let window = app
        .world_mut()
        .spawn((Window::default(), PrimaryWindow, OnMonitor(external)))
        .id();
    for (screen, rate) in [(external, 75_000), (primary, 120_000)] {
        app.world_mut().entity_mut(window).insert(OnMonitor(screen));
        app.update();
        let got = app.world().resource::<LadderLoad>().load.unwrap();
        assert_eq!(
            got,
            FrameLoad::paced(load.ms, display_interval_ms(Some(rate)))
        );
    }
}

#[test]
fn variable_gpu_load_preserves_rung_order() {
    let mut state = 19u32;
    let mut noise = NoiseQuality::default();
    let mut scale = RenderScale::default();
    let mut drops = 0;
    let mut restores = 0;
    for _ in 0..256 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let ms = 4.0 + (state >> 24) as f32 * 0.11;
        for _ in 0..1200 {
            let before_scale = scale.scale();
            let before_noise = noise.reduction();
            ladder_step(
                &mut noise,
                &mut scale,
                1.0 / 60.0,
                Some(FrameLoad::gpu(ms)),
                BUDGET,
            );
            if scale.scale() < before_scale {
                drops += 1;
                assert_eq!(noise.reduction(), 1.0);
            }
            if noise.reduction() < before_noise {
                restores += 1;
                assert_eq!(before_scale, 1.0);
            }
        }
    }
    assert!(drops > 0 && restores > 0);
}

/// An app that moves its world cameras between the window, 1200 by 800 pixels at two a point, and
/// the scaled image.
fn scaling_app() -> App {
    use bevy::render::camera::camera_system;
    use bevy::window::{WindowCreated, WindowResized, WindowResolution, WindowScaleFactorChanged};

    let mut app = App::new();
    app.init_resource::<Assets<Image>>()
        .init_resource::<bevy::render::texture::ManualTextureViews>()
        .add_message::<AssetEvent<Image>>()
        .add_message::<WindowCreated>()
        .add_message::<WindowResized>()
        .add_message::<WindowScaleFactorChanged>()
        .add_systems(PostUpdate, camera_system.in_set(CameraUpdateSystems));
    add_render_scale(&mut app);
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            resolution: WindowResolution::new(1200, 800).with_scale_factor_override(2.0),
            ..default()
        },
    ));
    app
}

#[test]
fn the_region_camera_knows_its_target_whenever_the_scale_changes() {
    let mut app = scaling_app();
    let camera = app
        .world_mut()
        .spawn((RegionCamera, Camera3d::default()))
        .id();
    // A phone's screen: the view keeps the window's logical size.
    for (scale, factor, size) in [
        (1.0, 2.0, UVec2::new(1200, 800)),
        (0.5, 1.0, UVec2::new(600, 400)),
        (0.75, 1.5, UVec2::new(900, 600)),
        (1.0, 2.0, UVec2::new(1200, 800)),
    ] {
        app.insert_resource(RenderScale::dynamic_at(scale));
        app.update();
        let camera = app.world().get::<Camera>(camera).unwrap();
        assert_eq!(camera.target_scaling_factor(), Some(factor), "at {scale}");
        assert_eq!(camera.physical_target_size(), Some(size), "at {scale}");
    }
}

#[test]
fn the_scaled_view_follows_the_active_world_camera() {
    let mut app = scaling_app();
    let inactive = Camera {
        is_active: false,
        ..default()
    };
    let world = app.world_mut();
    let globe = world
        .spawn((GlobeCamera, Camera3d::default(), IsDefaultUiCamera))
        .id();
    let region = world
        .spawn((RegionCamera, Camera3d::default(), inactive))
        .id();
    let mut scale = RenderScale::default().with_globe();
    scale.globe = Some(RenderScaleController::dynamic_at(0.5));
    scale.reset();
    assert_eq!(scale.scale(), 0.5, "a region starts at the globe's scale");
    app.insert_resource(scale);

    let show = |app: &mut App, shown: Entity, hidden: Entity| {
        for (camera, active) in [(shown, true), (hidden, false)] {
            app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = active;
        }
        app.update();
        let world = app.world_mut();
        let ui: Vec<Entity> = world
            .query_filtered::<Entity, With<IsDefaultUiCamera>>()
            .iter(world)
            .collect();
        let stretch: Vec<Entity> = world
            .query_filtered::<Entity, With<RegionStretchCamera>>()
            .iter(world)
            .collect();
        assert_eq!(ui, stretch, "the stretch camera carries the UI");
        assert_eq!(ui.len(), 1);
        let shown = world.get::<Camera>(shown).unwrap();
        assert_eq!(shown.physical_target_size(), Some(UVec2::new(600, 400)));
        assert_eq!(shown.logical_target_size(), Some(Vec2::new(600.0, 400.0)));
        assert!(matches!(
            world.get::<RenderTarget>(hidden),
            Some(RenderTarget::Window(WindowRef::Primary))
        ));
        world.resource::<ScaledView>().world()
    };
    assert_eq!(show(&mut app, globe, region), ScaledWorld::Globe);
    assert_eq!(show(&mut app, region, globe), ScaledWorld::Region);
    assert_eq!(show(&mut app, globe, region), ScaledWorld::Globe);

    // Natively the globe isn't scaled, and has the UI back.
    app.insert_resource(RenderScale::dynamic_at(0.5));
    app.update();
    assert!(!app.world().resource::<ScaledView>().is_stretched());
    assert!(app.world().get::<IsDefaultUiCamera>(globe).is_some());
}

#[test]
fn webgl_render_scale_starts_scaled_on_mobile_and_stays_hasty_across_resets() {
    let mut mobile = RenderScale::for_webgl(None, true, 3.0);
    assert_eq!(mobile.scale(), 0.5);
    assert_eq!(mobile.scale_of(ScaledWorld::Globe), 0.5);
    assert!(mobile.controller.is_hasty());
    assert_eq!(
        mobile.controller.min_scale(),
        timefly_core::render_scale::WEBGL_MOBILE_RENDER_SCALE_MIN
    );
    // Even if the globe adapts upward, entering a region resets back to at most the mobile cap.
    let fast = FrameLoad::paced(1000.0 / 60.0, 1000.0 / 60.0);
    for _ in 0..200 {
        mobile.advance_globe(ScaleInput {
            dt_s: 0.25,
            load: Some(fast),
            budget_ms: 1000.0 / 30.0,
            may_drop: true,
        });
    }
    assert!(mobile.scale_of(ScaledWorld::Globe) > 0.5);
    mobile.reset();
    assert_eq!(mobile.scale(), 0.5);
    assert!(mobile.controller.is_hasty());
    assert_eq!(
        mobile.controller.min_scale(),
        timefly_core::render_scale::WEBGL_MOBILE_RENDER_SCALE_MIN
    );

    let mut desktop = RenderScale::for_webgl(None, false, 2.0);
    assert_eq!(desktop.scale(), 1.0);
    assert!(desktop.controller.is_hasty());
    desktop.reset();
    assert!(desktop.controller.is_hasty());
    assert_eq!(desktop.controller.min_scale(), RENDER_SCALE_MIN);

    let pinned = RenderScale::for_webgl(Some(0.8), true, 3.0);
    assert_eq!(pinned.scale(), 0.8);
    assert!(pinned.is_pinned());
}
