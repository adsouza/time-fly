//! Renders a contact sheet of the time step's hourglass (`ui::notices::time_glass`) headless, with
//! no window, through the real shader and the bake's era frames, for visual review.
//!
//! `cargo run --release -p timefly --example time_glass_sheet -- <asset_root> <out.png>`
//!
//! Rows are steps (21 ka to the present, back again, 66 Ma to the present, 250 Ma to 66 Ma);
//! columns are how much of the world has passed through the neck (none, 15 %, 40 %, 65 %, 90 %,
//! all). The background is the reconstruction cloud's light grey, which the glass sits over.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bevy::app::PluginsState;
use bevy::asset::{AssetMetaCheck, RenderAssetUsages};
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly::data::{GlobeData, GlobeDataPlugin};
use timefly::time::TimePlugin;
use timefly::ui::notices::{
    TimeGlassMaterial, TimeGlassMaterialPlugin, TimeGlassParams, era_frame, era_params, lower_share,
};
use timefly_core::deep_time::YearsBp;

/// Each row's step: (from, to) years before the present.
const STEPS: [(f64, f64); 4] = [
    (21_000.0, 0.0),
    (0.0, 21_000.0),
    (66.0e6, 0.0),
    (250.0e6, 66.0e6),
];
/// Each column's share of the world through the neck.
const STAGES: [f32; 6] = [0.0, 0.15, 0.4, 0.65, 0.9, 1.0];
const TILE_PX: u32 = 240;
const TIMEOUT: Duration = Duration::from_secs(120);

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [root, out] = args.as_slice() else {
        return Err("usage: time_glass_sheet <asset_root> <out.png>".into());
    };
    let out = std::path::absolute(PathBuf::from(out)).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&out);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .set(AssetPlugin {
                file_path: root.clone(),
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .disable::<WinitPlugin>(),
    )
    .add_plugins((
        TimePlugin,
        GlobeDataPlugin::default(),
        TimeGlassMaterialPlugin,
    ));
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let (width, height) = (TILE_PX * STAGES.len() as u32, TILE_PX * STEPS.len() as u32);
    let mut target = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
    app.world_mut().spawn((
        Camera2d,
        IsDefaultUiCamera,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.86, 0.88, 0.91)),
            ..default()
        },
        RenderTarget::Image(target.clone().into()),
    ));

    // Wait for the timeline and every frame image the sheet shows.
    let deadline = Instant::now() + TIMEOUT;
    let frames = loop {
        app.update();
        let world = app.world();
        if let Some(globe) = world.get_resource::<GlobeData>() {
            let images = world.resource::<Assets<Image>>();
            let frames: Vec<_> = STEPS
                .iter()
                .map(|&(from, to)| {
                    let older = YearsBp(from.max(to));
                    let newer = YearsBp(from.min(to));
                    let (anomaly, facing) = era_params(globe, older, newer);
                    (
                        globe
                            .frame_image(era_frame(&globe.timeline, older).0)
                            .clone(),
                        globe
                            .frame_image(era_frame(&globe.timeline, newer).0)
                            .clone(),
                        anomaly,
                        facing,
                    )
                })
                .collect();
            if frames
                .iter()
                .all(|(o, n, _, _)| images.get(o).is_some() && images.get(n).is_some())
            {
                break frames;
            }
        }
        if Instant::now() > deadline {
            return Err("timed out waiting for the globe's frames".into());
        }
    };

    let mut tiles = Vec::new();
    {
        let mut materials = app.world_mut().resource_mut::<Assets<TimeGlassMaterial>>();
        for (&(from, to), (older, newer, anomaly, facing)) in STEPS.iter().zip(&frames) {
            let (from, to) = (YearsBp(from), YearsBp(to));
            let down = if to.0 < from.0 { 1.0 } else { -1.0 };
            for &stage in &STAGES {
                tiles.push(materials.add(TimeGlassMaterial {
                    params: TimeGlassParams {
                        flow: Vec4::new(lower_share(from, to, stage), down, 0.0, 1.0),
                        anomaly: *anomaly,
                        facing: *facing,
                    },
                    older: older.clone(),
                    newer: newer.clone(),
                }));
            }
        }
    }
    app.world_mut()
        .spawn(Node {
            width: px(width),
            height: px(height),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|sheet| {
            for tile in tiles {
                sheet.spawn((
                    MaterialNode(tile),
                    Node {
                        width: px(TILE_PX),
                        height: px(TILE_PX),
                        ..default()
                    },
                ));
            }
        });
    for _ in 0..30 {
        app.update();
    }
    app.world_mut()
        .spawn(Screenshot::image(target))
        .observe(save_to_disk(out.clone()));
    let deadline = Instant::now() + TIMEOUT;
    while !out.exists() {
        app.update();
        if Instant::now() > deadline {
            return Err("timed out saving the sheet".into());
        }
    }
    // Let the writer finish the file.
    for _ in 0..10 {
        app.update();
    }
    println!("time glass sheet: {}", out.display());
    Ok(())
}
