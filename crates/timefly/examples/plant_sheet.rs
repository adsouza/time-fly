//! Renders every plant kind and variant, full and low LOD side by side, on flat ground in the
//! region's look, headless to a PNG (M4 Task 8's kind sheet, for the owner's look).
//!
//! `cargo run -p timefly --example plant_sheet -- <out.png> [width height]`
//!
//! `PLANT_SHEET_KINDS` (kind names, comma-separated, e.g. `BroadleafTree,PalmTree`) limits the
//! sheet to those kinds; `PLANT_SHEET_PITCH` (degrees, default 30; 90 looks straight down)
//! tilts the camera.
//!
//! - **Layout.** One block per kind, in `PlantKind` order from the top left, two blocks a row: the three full
//!   variants, a gap, then the three low ones (ground kinds have only the full). Each plant is
//!   scaled to fit its cell (a unit tall, or narrower for wide mats and moss), so kinds are not
//!   to scale with each other. Boulders show the fine (full) and coarse (low) shapes, drawn
//!   here with the plants' rock part as a stand-in for the scatter material.
//! - **Look.** The region's sun, exposure, ambient and tonemapping (`terrain::view`), the
//!   plants' material over the terrain palette. Modern kinds are tagged temperate broadleaf in
//!   the Modern era; deep-time kinds in the same biome at the era they grow in, each block's
//!   ground the palette's ground for its era. An orthographic camera looks north, 30° down.
//! - Exits itself once the screenshot (taken about 20 frames after the scene settles) is saved.

mod capture_lock;

use std::sync::{Arc, Mutex};

use bevy::app::PluginsState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{Exposure, RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::cluster::ClusterConfig;
use bevy::mesh::{Mesh, MeshTag, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly::boulders::{boulder_meshes, boulder_meshes_fine};
use timefly::plants::material::plant_vertex_colour;
use timefly::plants::meshes::{PLANT_VARIANTS, PlantVariantMeshes, plant_lods, plant_meshes};
use timefly::plants::{PlantMaterialPlugin, PlantPart, PlantSurface, plant_material};
use timefly::scene::PlantLod;
use timefly::scene::plant_tag;
use timefly::scene::{
    REGION_AMBIENT, REGION_EV100, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX,
};
use timefly::terrain::material::palette_image;
use timefly::terrain::view::REGION_SKY;
use timefly_core::region::biome::{self, BiomeClass, VegetationEra};
use timefly_core::vegetation::kinds::PlantKind;

/// Blocks a row.
const COLUMNS: usize = 2;
/// A plant's cell (m): its width, and the depth between rows.
const CELL: f32 = 1.15;
const ROW: f32 = 2.2;
/// Cells a block spans: three full, a gap, three mid, a gap, three low, a gap.
const BLOCK_CELLS: f32 = 11.0;
const PITCH_DEG: f32 = 30.0;
const SETTLE_FRAMES: u32 = 20;

/// The era a kind is shown in: the Modern era if it grows then, else the era it belongs to.
fn era_of(kind: PlantKind) -> VegetationEra {
    use PlantKind::*;
    match kind {
        TreeFern | Cycad | Ginkgo => VegetationEra::ConiferAge,
        GiantClubmoss | GiantHorsetail | SeedFern => VegetationEra::FirstForests,
        Prototaxites | EarlyStalk => VegetationEra::EarlyPlants,
        MicrobialMat => VegetationEra::Barren,
        _ => VegetationEra::Modern,
    }
}

const BIOME: BiomeClass = BiomeClass::TemperateBroadleaf;

/// A boulder mesh (positions and normals, centred) in the plants' layout as rock.
fn boulder_as_plant(mut mesh: Mesh) -> Mesh {
    let n = mesh.count_vertices();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; n]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![plant_vertex_colour(PlantPart::Rock, 0.0, false); n],
    );
    mesh
}

/// The widest a mesh reaches from its axis, and its triangles.
fn reach_and_triangles(mesh: &Mesh) -> (f32, usize) {
    let reach = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(p)) => p
            .iter()
            .map(|q| Vec2::new(q[0], q[2]).length())
            .fold(0.0, f32::max),
        _ => 0.0,
    };
    let triangles = mesh.indices().map_or(mesh.count_vertices(), |i| i.len()) / 3;
    (reach, triangles)
}

/// What a block's two halves show.
fn lods_note(kind: PlantKind) -> &'static str {
    match kind {
        PlantKind::Boulder => "fine x3 | coarse x3",
        k if plant_lods(k).contains(&PlantLod::Mid) => "full x3 | mid x3 | low x3",
        k if plant_lods(k).contains(&PlantLod::Low) => "full x3 | low x3",
        _ => "full x3 (one LOD)",
    }
}

/// One plant to draw: its meshes, where, at what scale, how tagged.
struct Placed {
    meshes: PlantVariantMeshes,
    at: Vec3,
    scale: f32,
    tag: u32,
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args
        .first()
        .ok_or("usage: plant_sheet <out.png> [width height]")?
        .clone();
    let size = |i: usize, d: u32| {
        args.get(i)
            .map_or(Ok(d), |s| s.parse::<u32>().map_err(|e| e.to_string()))
    };
    let (width, height) = (size(1, 2000)?, size(2, 1300)?);

    let _capture = capture_lock::acquire()?;
    // The sheet's plants, and a table of triangle counts.
    let mut placed = Vec::new();
    let mut blocks = Vec::new();
    println!("{:<14} triangles a variant, finest LOD first", "kind");
    let only = std::env::var("PLANT_SHEET_KINDS").ok();
    let kinds: Vec<PlantKind> = PlantKind::ALL
        .iter()
        .copied()
        .filter(|k| {
            only.as_deref()
                .is_none_or(|o| o.split(',').any(|n| n.trim() == format!("{k:?}")))
        })
        .collect();
    let pitch_deg = std::env::var("PLANT_SHEET_PITCH")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(PITCH_DEG);
    for (b, kind) in kinds.iter().copied().enumerate() {
        let origin = Vec3::new(
            (b % COLUMNS) as f32 * BLOCK_CELLS * CELL,
            0.0,
            (b / COLUMNS) as f32 * ROW,
        );
        let era = era_of(kind);
        blocks.push((kind, origin, era));
        let mut counts = Vec::new();
        for (l, lod) in [PlantLod::Full, PlantLod::Mid, PlantLod::Low]
            .into_iter()
            .enumerate()
        {
            let variants: Vec<(PlantVariantMeshes, bool)> = if kind == PlantKind::Boulder {
                let shapes: Vec<Mesh> = match lod {
                    PlantLod::Full => boulder_meshes_fine().into_iter().collect(),
                    PlantLod::Mid => Vec::new(),
                    PlantLod::Low => boulder_meshes().into_iter().collect(),
                };
                shapes
                    .into_iter()
                    .take(PLANT_VARIANTS)
                    .map(|m| {
                        (
                            PlantVariantMeshes {
                                close: None,
                                opaque: Some(boulder_as_plant(m)),
                                foliage: None,
                            },
                            true,
                        )
                    })
                    .collect()
            } else if plant_lods(kind).contains(&lod) {
                plant_meshes(kind, lod)
                    .into_iter()
                    .map(|v| (v, false))
                    .collect()
            } else {
                Vec::new()
            };
            for (k, (v, centred)) in variants.into_iter().enumerate() {
                let parts: Vec<(f32, usize)> = v
                    .opaque
                    .iter()
                    .chain(&v.foliage)
                    .map(reach_and_triangles)
                    .collect();
                let reach = parts.iter().map(|p| p.0).fold(0.0f32, f32::max);
                counts.push(parts.iter().map(|p| p.1).sum::<usize>());
                let tall: f32 = if centred { 2.0 } else { 1.0 };
                let scale = (0.9f32 / tall).min(0.47 * CELL / reach.max(1e-3));
                let x = (l as f32 * 3.4 + k as f32) * CELL + CELL / 2.0;
                let lift = if centred { scale * 0.8 } else { 0.0 };
                let seed = 0x0012_3457u32.wrapping_mul(b as u32 * 7 + l as u32 * 3 + k as u32 + 1)
                    & 0x00FF_F000
                    | (k as u32) << 12;
                // Near the front of the block's ground, leaving its back for the label.
                placed.push(Placed {
                    meshes: v,
                    at: origin + Vec3::new(x, lift, ROW / 2.0 - 0.35),
                    scale,
                    tag: plant_tag(BIOME, era, seed),
                });
            }
        }
        let counts: Vec<String> = counts.iter().map(|c| format!("{c:>5}")).collect();
        println!("{:<14} {}", format!("{kind:?}"), counts.join(" "));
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
    .add_plugins((timefly::clusters::NoClusteringPlugin, PlantMaterialPlugin));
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
    let solid = world
        .resource_mut::<Assets<timefly::plants::PlantMaterial>>()
        .add(plant_material(&palette, PlantSurface::Solid));
    let foliage = world
        .resource_mut::<Assets<timefly::plants::PlantMaterial>>()
        .add(plant_material(&palette, PlantSurface::Foliage));
    for p in placed {
        let transform = Transform::from_translation(p.at).with_scale(Vec3::splat(p.scale));
        for (mesh, material) in [(p.meshes.opaque, &solid), (p.meshes.foliage, &foliage)] {
            if let Some(mesh) = mesh {
                let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
                world.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    MeshTag::new(p.tag),
                    transform,
                ));
            }
        }
    }
    // Each block's ground: the palette's ground for its era, a little wider than the block.
    let ground_mesh = world.resource_mut::<Assets<Mesh>>().add(
        Plane3d::default()
            .mesh()
            .size(BLOCK_CELLS * CELL - 0.1, ROW - 0.1),
    );
    for &(_, origin, era) in &blocks {
        let c = biome::palette(era, BIOME).ground;
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::linear_rgb(c[0], c[1], c[2]),
                perceptual_roughness: 1.0,
                reflectance: 0.2,
                ..default()
            });
        let centre = origin + Vec3::new(BLOCK_CELLS * CELL / 2.0 - 0.1, 0.0, 0.0);
        world.spawn((
            Mesh3d(ground_mesh.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(centre),
        ));
    }

    // The region's light, and an orthographic camera over the whole sheet.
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
    let rows = kinds.len().div_ceil(COLUMNS);
    let sheet_w = COLUMNS as f32 * BLOCK_CELLS * CELL;
    let sheet_d = rows as f32 * ROW;
    let centre = Vec3::new(sheet_w / 2.0, 0.0, (sheet_d - ROW) / 2.0);
    let pitch = pitch_deg.to_radians();
    let eye = centre + Vec3::new(0.0, pitch.sin(), pitch.cos()) * 60.0;
    let view_h = sheet_d * pitch.sin().max(0.3) + 0.5 + if pitch_deg > 60.0 { ROW } else { 0.0 };
    let view_w = sheet_w + 0.4;
    let aspect = width as f32 / height as f32;
    let (vw, vh) = if view_w / view_h > aspect {
        (view_w, view_w / aspect)
    } else {
        (view_h * aspect, view_h)
    };
    let camera = world
        .spawn((
            Camera3d::default(),
            // Foliage draws over its depth prepass, as on the region camera (M4 Task 13c).
            bevy::core_pipeline::prepass::DepthPrepass,
            Camera {
                clear_color: ClearColorConfig::Custom(REGION_SKY),
                ..default()
            },
            RenderTarget::Image(target.clone().into()),
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: vw,
                    height: vh,
                },
                near: 0.0,
                far: 200.0,
                ..OrthographicProjection::default_3d()
            }),
            ClusterConfig::None,
            Tonemapping::AcesFitted,
            // The plants' shader reads the region's haze; none of it reaches this near.
            DistanceFog {
                falloff: FogFalloff::Linear {
                    start: 1e6,
                    end: 2e6,
                },
                ..default()
            },
            Exposure {
                ev100: REGION_EV100,
            },
            AmbientLight {
                color: REGION_SKY,
                brightness: REGION_AMBIENT,
                ..default()
            },
            Transform::from_translation(eye).looking_at(
                centre,
                if pitch_deg > 80.0 {
                    Vec3::NEG_Z
                } else {
                    Vec3::Y
                },
            ),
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

    // Labels: each block's kind, at its front-left corner on screen.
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
    for &(kind, origin, era) in &blocks {
        let at = origin + Vec3::new(0.05, 0.0, -ROW / 2.0 + 0.05);
        let Ok(p) = cam.world_to_viewport(&cam_transform, at) else {
            continue;
        };
        let era_note = if era == VegetationEra::Modern {
            String::new()
        } else {
            format!(" ({era:?})")
        };
        let label = world
            .spawn((
                Text::new(format!("{kind:?}{era_note}   {}", lods_note(kind))),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.08, 0.08, 0.1)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(p.x),
                    top: px(p.y),
                    ..default()
                },
            ))
            .id();
        world.entity_mut(root).add_child(label);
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
