//! Renders one feature of each voxel rock kind, meshed and drawn as the game draws it, each on
//! its own patch of ground, headless to a PNG (the voxel tier's kind sheet, for the owner's
//! look without flying to each).
//!
//! `cargo run -p timefly --example rock_sheet -- <out.png> [width height]`
//!
//! `ROCK_SHEET_PITCH` (degrees, default 28) tilts the camera; `ROCK_SHEET_SEED` changes every
//! feature's seed (its noise and bedding); `ROCK_SHEET_FOCUS=i` frames cell `i` (0–5) alone.
//!
//! - **Layout.** Three cells a row, 60 m apart: a sea stack standing in shallow sea, a coastal
//!   arch across the waterline, a desert arch, an overhang and ledges on their slopes, and a
//!   karst pinnacle. The slopes are planes at the slope the feature was sized for, falling
//!   along its local `+z` (across the view, so they show in profile) as placement has them.
//! - **Look.** The region's sun, exposure, ambient and tonemapping, and the rock's own scatter
//!   materials (`voxel::rock_look`): dry rock takes the palette's rock for its biome and era, rock
//!   in the sea the solid look, wet below its waterline. The ground is the palette's ground for
//!   the cell's biome; the sea a flat translucent plane. A perspective camera looks north.
//! - Prints each feature's triangles and meshing time, and exits once the screenshot is saved.

mod capture_lock;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use bevy::app::PluginsState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{Exposure, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::cluster::ClusterConfig;
use bevy::math::DVec3;
use bevy::mesh::{Indices, Mesh, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly::scatter::{ScatterMaterial, ScatterPlugin, ScatterWater, scatter_material};
use timefly::scene::{
    REGION_AMBIENT, REGION_EV100, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX,
};
use timefly::terrain::material::palette_image;
use timefly::terrain::view::REGION_SKY;
use timefly::voxel::{rock_look, rock_mesh, rock_tag, rock_transform, sea_rock_look};
use timefly_core::region::biome::{self, BiomeClass, VegetationEra};
use timefly_core::voxel::{RockFeature, RockKind};

/// Cells a row, the distance between cell centres and a cell's ground width (m).
const COLUMNS: usize = 3;
const SPACING_M: f32 = 60.0;
const CELL_M: f32 = 54.0;
/// A sloping cell's ground width (m): smaller, so its uphill edge hides nothing behind it.
const SLOPE_CELL_M: f32 = 30.0;
/// Ground mesh quads a side.
const GROUND_QUADS: u32 = 54;
const PITCH_DEG: f32 = 28.0;
const SETTLE_FRAMES: u32 = 20;

/// One cell: its label, feature, the ground's slope along the feature's local `+z` (rise per
/// metre, falling downhill) and the sea level over the cell (relative to the seat), if any.
struct Cell {
    label: &'static str,
    feature: RockFeature,
    slope: f32,
    sea_m: Option<f32>,
}

fn feature(
    kind: RockKind,
    dims: [f32; 9],
    yaw: f32,
    seed: u32,
    biome: BiomeClass,
    foot_m: f32,
    water_m: Option<f32>,
) -> RockFeature {
    RockFeature {
        kind,
        seat_m: DVec3::ZERO,
        yaw,
        dims,
        foot_m,
        seed,
        biome,
        era: VegetationEra::Modern,
        water_m,
    }
}

/// The sheet's cells; `salt` varies the seeds.
fn cells(salt: u32) -> Vec<Cell> {
    let s = |n: u32| n.wrapping_mul(0x9E37_79B9).wrapping_add(salt) & 0x00FF_FFFF;
    let ledge_slope = 0.45f32;
    let rise = 2.6f32;
    let mut ledges = [8.0, 2.0, 0.8, rise, 3.0, 0.0, 0.0, 0.0, 0.0];
    for k in 1..3 {
        ledges[5 + k] = -(k as f32 * rise / ledge_slope);
    }
    vec![
        Cell {
            label: "Sea stack (in 6 m of sea)",
            feature: feature(
                RockKind::SeaStack,
                [5.0, 3.2, 30.0, 0.85, 0., 0., 0., 0., 0.],
                0.4,
                s(1),
                BiomeClass::Mediterranean,
                1.0,
                Some(6.0),
            ),
            slope: 0.0,
            sea_m: Some(6.0),
        },
        Cell {
            label: "Coastal arch (in 2 m of sea)",
            feature: feature(
                RockKind::Arch,
                [14.0, 16.0, 7.5, 10.0, 3.0, 0., 0., 0., 0.],
                1.1,
                s(2),
                BiomeClass::Mediterranean,
                1.0,
                Some(2.0),
            ),
            slope: 0.0,
            sea_m: Some(2.0),
        },
        Cell {
            label: "Desert arch",
            feature: feature(
                RockKind::Arch,
                [9.0, 9.0, 4.5, 5.6, 2.0, 0., 0., 0., 0.],
                -0.7,
                s(3),
                BiomeClass::HotDesert,
                1.0,
                None,
            ),
            slope: 0.0,
            sea_m: None,
        },
        Cell {
            label: "Overhang (slope 0.7)",
            feature: feature(
                RockKind::Overhang,
                [6.0, 5.0, 2.5, 0.8, 0.7, 0., 0., 0., 0.],
                std::f32::consts::FRAC_PI_2 + 0.25,
                s(4),
                BiomeClass::TemperateBroadleaf,
                100.0,
                None,
            ),
            slope: 0.7,
            sea_m: None,
        },
        Cell {
            label: "Ledges (slope 0.45)",
            feature: feature(
                RockKind::Ledges,
                ledges,
                -std::f32::consts::FRAC_PI_2 - 0.25,
                s(5),
                BiomeClass::TemperateBroadleaf,
                100.0,
                None,
            ),
            slope: ledge_slope,
            sea_m: None,
        },
        Cell {
            label: "Karst pinnacle",
            feature: feature(
                RockKind::KarstTower,
                [7.0, 3.5, 28.0, 11.0, 0.4, 0., 0., 0., 0.],
                0.0,
                s(6),
                BiomeClass::MonsoonSavanna,
                1.0,
                None,
            ),
            slope: 0.0,
            sea_m: None,
        },
    ]
}

/// A cell's ground: a square `width` wide round its centre, a plane through the seat falling
/// `slope` along `down` (world xz).
fn ground_mesh(slope: f32, down: Vec2, width: f32) -> Mesh {
    let n = GROUND_QUADS + 1;
    let mut positions = Vec::with_capacity((n * n) as usize);
    for j in 0..n {
        for i in 0..n {
            let x = (i as f32 / GROUND_QUADS as f32 - 0.5) * width;
            let z = (j as f32 / GROUND_QUADS as f32 - 0.5) * width;
            let y = -slope * Vec2::new(x, z).dot(down);
            positions.push([x, y, z]);
        }
    }
    let mut indices = Vec::new();
    for j in 0..GROUND_QUADS {
        for i in 0..GROUND_QUADS {
            let a = j * n + i;
            indices.extend([a, a + n, a + 1, a + 1, a + n, a + n + 1]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args
        .first()
        .ok_or("usage: rock_sheet <out.png> [width height]")?
        .clone();
    let size = |i: usize, d: u32| {
        args.get(i)
            .map_or(Ok(d), |s| s.parse::<u32>().map_err(|e| e.to_string()))
    };
    let (width, height) = (size(1, 2000)?, size(2, 1250)?);
    let pitch_deg = std::env::var("ROCK_SHEET_PITCH")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(PITCH_DEG);
    let salt = std::env::var("ROCK_SHEET_SEED")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);

    let _capture = capture_lock::acquire()?;
    let rows = cells(salt).len().div_ceil(COLUMNS);
    let centre_of = |i: usize| {
        Vec3::new(
            ((i % COLUMNS) as f32 - (COLUMNS as f32 - 1.0) / 2.0) * SPACING_M,
            0.0,
            ((i / COLUMNS) as f32 - (rows as f32 - 1.0) / 2.0) * SPACING_M,
        )
    };
    let mut placed = Vec::new();
    println!(
        "{:<30} {:>9} {:>9} {:>8}",
        "feature", "vertices", "triangles", "mesh ms"
    );
    for (i, mut cell) in cells(salt).into_iter().enumerate() {
        let c = centre_of(i);
        cell.feature.seat_m = c.as_dvec3();
        if let Some(sea) = cell.sea_m {
            cell.feature.water_m = Some(sea);
            // The seat is the seabed: the sea stands `sea` above it.
            cell.feature.seat_m.y = 0.0;
        }
        let start = Instant::now();
        let mesh = timefly_core::voxel::mesh::mesh(&cell.feature);
        let ms = start.elapsed().as_secs_f64() * 1e3;
        println!(
            "{:<30} {:>9} {:>9} {:>8.2}",
            cell.label,
            mesh.positions.len(),
            mesh.indices.len() / 3,
            ms
        );
        placed.push((cell, mesh, c));
    }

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
            .disable::<WinitPlugin>()
            .disable::<bevy::log::LogPlugin>(),
    )
    .add_plugins((timefly::clusters::NoClusteringPlugin, ScatterPlugin));
    // The scatter shader imports the terrain's modules (noise, waves, the CDLOD buffer), which
    // the terrain plugin registers in the game.
    timefly::terrain::material::add_terrain_shaders(
        &mut app.world_mut().resource_mut::<Assets<Shader>>(),
    );
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let world = app.world_mut();
    let mut target = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = world.resource_mut::<Assets<Image>>().add(target);
    let palette = world.resource_mut::<Assets<Image>>().add(palette_image());
    let water = world.resource_scope(|world, mut images: Mut<Assets<Image>>| {
        let mut buffers = world.get_resource_mut::<Assets<ShaderBuffer>>();
        ScatterWater::placeholder(&mut images, buffers.as_deref_mut())
    });
    // In the game the sea rock takes its region's look; here the coast cells' biome.
    let wet_look = sea_rock_look(BiomeClass::Mediterranean, VegetationEra::Modern);
    let (dry, wet) = {
        let mut materials = world.resource_mut::<Assets<ScatterMaterial>>();
        (
            materials.add(scatter_material(&palette, rock_look(None), &water)),
            materials.add(scatter_material(&palette, wet_look, &water)),
        )
    };
    let sea = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::srgba(0.12, 0.32, 0.42, 0.72),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        });
    let sea_plane = world
        .resource_mut::<Assets<Mesh>>()
        .add(Plane3d::default().mesh().size(CELL_M, CELL_M));
    let mut labels = Vec::new();
    for (cell, mesh, c) in &placed {
        let f = &cell.feature;
        let (is_wet, tag) = rock_tag(f);
        let drawn = world.resource_mut::<Assets<Mesh>>().add(rock_mesh(f, mesh));
        world.spawn((
            Mesh3d(drawn),
            MeshMaterial3d(if is_wet { wet.clone() } else { dry.clone() }),
            MeshTag::new(tag),
            rock_transform(f, DVec3::ZERO),
            bevy::light::NotShadowCaster,
        ));
        // Local +z downhill, in world xz (the transform's rotation of local +z).
        let down = Vec2::new(f.yaw.sin(), f.yaw.cos());
        let ground = world.resource_mut::<Assets<Mesh>>().add(ground_mesh(
            cell.slope,
            down,
            if cell.slope > 0.0 {
                SLOPE_CELL_M
            } else {
                CELL_M
            },
        ));
        let g = biome::palette(f.era, f.biome).ground;
        let ground_material =
            world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    base_color: Color::linear_rgb(g[0], g[1], g[2]),
                    perceptual_roughness: 1.0,
                    reflectance: 0.2,
                    ..default()
                });
        world.spawn((
            Mesh3d(ground),
            MeshMaterial3d(ground_material),
            Transform::from_translation(f.seat_m.as_vec3()),
        ));
        if let Some(level) = cell.sea_m {
            world.spawn((
                Mesh3d(sea_plane.clone()),
                MeshMaterial3d(sea.clone()),
                Transform::from_translation(*c + Vec3::Y * level),
            ));
        }
        labels.push((cell.label, *c + Vec3::new(-CELL_M / 2.0, 0.0, CELL_M / 2.0)));
    }

    world.spawn((
        DirectionalLight {
            illuminance: REGION_SUN_LUX,
            color: REGION_SUN_COLOR,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(REGION_SUN_DIRECTION.normalize())
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let pitch = pitch_deg.to_radians();
    // `ROCK_SHEET_FOCUS=i` frames cell `i` alone, close up.
    let focus = std::env::var("ROCK_SHEET_FOCUS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&i| i < placed.len());
    let (look_at, range) = match focus {
        Some(i) => (centre_of(i) + Vec3::Y * 4.0, 42.0),
        None => (Vec3::new(0.0, 8.0, 0.0), 175.0),
    };
    let eye = look_at + Vec3::new(0.0, pitch.sin(), pitch.cos()) * range;
    let camera = world
        .spawn((
            Camera3d::default(),
            Camera {
                clear_color: ClearColorConfig::Custom(REGION_SKY),
                ..default()
            },
            RenderTarget::Image(target.clone().into()),
            Projection::Perspective(PerspectiveProjection {
                fov: 42f32.to_radians(),
                near: 0.5,
                far: 2000.0,
                ..default()
            }),
            ClusterConfig::None,
            Tonemapping::AcesFitted,
            Exposure {
                ev100: REGION_EV100,
            },
            AmbientLight {
                color: REGION_SKY,
                brightness: REGION_AMBIENT,
                ..default()
            },
            Transform::from_translation(eye).looking_at(look_at, Vec3::Y),
        ))
        .id();

    let step = |app: &mut App| {
        app.update();
        if let Some(device) = app.world().get_resource::<RenderDevice>() {
            let _ = device.wgpu_device().poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            });
        }
    };
    step(&mut app);
    step(&mut app);

    // Labels at each cell's front-left corner on screen.
    let world = app.world_mut();
    let (cam, cam_transform) = {
        let mut q = world.query::<(&Camera, &GlobalTransform)>();
        let (c, t) = q.get(world, camera).map_err(|e| e.to_string())?;
        (c.clone(), *t)
    };
    let root = world
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            bevy::ui::UiTargetCamera(camera),
        ))
        .id();
    for (label, at) in labels {
        let Ok(p) = cam.world_to_viewport(&cam_transform, at) else {
            continue;
        };
        let text = world
            .spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.05, 0.05, 0.08)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(p.x + 4.0),
                    top: px(p.y + 4.0),
                    ..default()
                },
            ))
            .id();
        world.entity_mut(root).add_child(text);
    }

    let captured: Arc<Mutex<Option<Image>>> = Arc::default();
    for _ in 0..SETTLE_FRAMES {
        step(&mut app);
    }
    let slot = captured.clone();
    app.world_mut().spawn(Screenshot::image(target)).observe(
        move |shot: On<ScreenshotCaptured>| {
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(shot.image.clone());
            }
        },
    );
    for _ in 0..120 {
        step(&mut app);
        if let Some(image) = captured.lock().ok().and_then(|mut s| s.take()) {
            image
                .try_into_dynamic()
                .map_err(|e| e.to_string())?
                .to_rgb8()
                .save(&out)
                .map_err(|e| e.to_string())?;
            println!("wrote {out}");
            return Ok(());
        }
    }
    Err("the screenshot never arrived".into())
}
