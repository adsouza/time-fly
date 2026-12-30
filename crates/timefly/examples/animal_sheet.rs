//! Renders every land animal model at rest with its coat material, then every farm animal in
//! each coat and pose with the stockyards' material, the birds of the telephone wires, the
//! ducks, the hippos, the monkeys, the dumpsters' raccoons, the cities' squirrels, the stick nests and every sea animal with its own, headless to a PNG (the 2026-12-07 model
//! review's check on the painted coats, smooth shading and livestock).
//!
//! `cargo run -p timefly --example animal_sheet -- <out.png> [width height]`
//!
//! `ANIMAL_SHEET_ONLY` (comma-separated parts of model names, e.g. `Zebra,Tiger`) limits the
//! sheet to those models; `ANIMAL_SHEET_YAW` (degrees, default 35) turns every animal from
//! side-on toward the camera; `ANIMAL_SHEET_COLUMNS` (default 8) sets the cells a row.
//!
//! - **Layout.** One cell per model in `wildlife`'s order, [`COLUMNS`] a row, each scaled to fit
//!   its cell (so models are not to scale with each other), on a plain ground strip per row;
//!   the rows stack downward.
//! - **Look.** The region's sun, exposure, ambient and tonemapping (`terrain::view`), an
//!   orthographic camera looking north, 15° down.
//! - Exits itself once the screenshot (taken about 20 frames after the scene settles) is saved.

mod capture_lock;

use std::sync::{Arc, Mutex};

use bevy::app::PluginsState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{Exposure, RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::cluster::ClusterConfig;
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly::scene::{
    REGION_AMBIENT, REGION_EV100, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX,
};
use timefly::settlement::livestock_sheet;
use timefly::terrain::view::REGION_SKY;
use timefly::{CoatMaterial, animal_sheet_models, register_coat_material, sea_animal_sheet_models};
use timefly_wildlife::ducks::{self, Plumage as DuckPlumage};
use timefly_wildlife::hippos;
use timefly_wildlife::monkeys;
use timefly_wildlife::nests::Nest;
use timefly_wildlife::raccoons::{self, Stance};
use timefly_wildlife::squirrels::{self, Coat};
use timefly_wildlife::wire_birds::{self, Plumage};

/// A model's material: a wild animal's coat, a sea animal's skin, or the stockyards'
/// vertex-coloured hide.
enum Paint {
    Coat(Box<CoatMaterial>),
    Skin(Box<StandardMaterial>),
    Hide,
}

/// Cells a row (`ANIMAL_SHEET_COLUMNS` overrides it).
const COLUMNS: usize = 8;
/// A cell's width, and the drop from one row to the next (m): rows stack downward, each on its
/// own strip of ground, so the low camera sees every row whole.
const CELL: f32 = 1.3;
const ROW: f32 = 1.5;
/// The ground strips' depth (m).
const STRIP: f32 = 1.2;
const PITCH_DEG: f32 = 15.0;
const YAW_DEG: f32 = 35.0;
const SETTLE_FRAMES: u32 = 20;

/// The lowest and highest corner over all of `meshes`.
fn bounds(meshes: &[&Mesh]) -> (Vec3, Vec3) {
    meshes
        .iter()
        .filter_map(|m| match m.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => Some(p),
            _ => None,
        })
        .flatten()
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
            (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)))
        })
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args
        .first()
        .ok_or("usage: animal_sheet <out.png> [width height]")?
        .clone();
    let size = |i: usize, d: u32| {
        args.get(i)
            .map_or(Ok(d), |s| s.parse::<u32>().map_err(|e| e.to_string()))
    };
    let (width, height) = (size(1, 2400)?, size(2, 2000)?);
    let only = std::env::var("ANIMAL_SHEET_ONLY").ok();
    let yaw = std::env::var("ANIMAL_SHEET_YAW")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(YAW_DEG)
        .to_radians();
    let columns = std::env::var("ANIMAL_SHEET_COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(COLUMNS)
        .max(1);
    let _capture = capture_lock::acquire()?;
    let wild = animal_sheet_models().into_iter().map(|(name, parts)| {
        let parts: Vec<(Mesh, Paint)> = parts
            .into_iter()
            .map(|(mesh, coat)| (mesh, Paint::Coat(Box::new(coat))))
            .collect();
        (name, parts)
    });
    let wires = Plumage::ALL.map(|plumage| {
        let bird = wire_birds::model(plumage);
        let parts = [bird.body, bird.head].map(|mesh| (mesh, Paint::Hide));
        (format!("Wire{plumage:?}"), Vec::from(parts))
    });
    let ducks = DuckPlumage::all().flat_map(|plumage| {
        let duck = ducks::model(plumage);
        let name = match plumage {
            DuckPlumage::Drake(kind) => format!("Duck{kind:?}Drake"),
            DuckPlumage::Plain(kind) => format!("Duck{kind:?}"),
            DuckPlumage::Duckling => "Duckling".to_string(),
        };
        let [afloat, ashore] = duck.necks;
        let head = duck.head;
        let asleep = (head.clone())
            .translated_by(-afloat)
            .rotated_by(ducks::tucked())
            .translated_by(afloat);
        let raised = head.clone().translated_by(ashore - afloat);
        [
            ("", duck.afloat.clone(), head),
            ("Ashore", duck.ashore, raised),
            ("Asleep", duck.afloat, asleep),
        ]
        .map(|(how, body, head)| {
            let parts = [body, head].map(|mesh| (mesh, Paint::Hide));
            (format!("{name}{how}"), Vec::from(parts))
        })
    });
    let raccoons = Stance::ALL.map(|stance| {
        let head = raccoons::head().translated_by(stance.neck());
        let parts = [raccoons::body(stance), head].map(|mesh| (mesh, Paint::Hide));
        (format!("Raccoon{stance:?}"), Vec::from(parts))
    });
    let squirrels = Coat::all().flat_map(|coat| {
        ["", "Leaping"]
            .into_iter()
            .enumerate()
            .map(move |(k, how)| {
                let squirrel = squirrels::model(coat);
                let [body, tail] = [squirrel.bodies, squirrel.tails].map(|pair| pair[k].clone());
                let head = squirrel.head.translated_by(squirrel.necks[k]);
                let parts = [body, head, tail.translated_by(squirrel.rumps[k])];
                let name = match coat {
                    Coat::Usual(kind) => format!("Squirrel{kind:?}{how}"),
                    Coat::Black => format!("SquirrelBlack{how}"),
                };
                (name, parts.map(|mesh| (mesh, Paint::Hide)).into())
            })
    });
    let hippos = hippos::Coat::ALL.map(|coat| {
        let parts = hippos::parts(coat).into_iter().zip(hippos::standing());
        let parts = parts.map(|(mesh, place)| (mesh.transformed_by(place), Paint::Hide));
        let name = match coat {
            hippos::Coat::Grown(kind) => format!("Hippo{kind:?}"),
            hippos::Coat::Calf => "HippoCalf".to_string(),
        };
        (name, parts.collect())
    });
    let monkeys = monkeys::Coat::all().flat_map(|coat| {
        ["", "Reaching", "Resting"].map(|how| {
            let posed = monkeys::shown(coat, how);
            let parts = monkeys::parts(coat).into_iter().zip(posed);
            let parts = parts.map(|(mesh, place)| (mesh.transformed_by(place), Paint::Hide));
            let dark = if coat.dark { "Dark" } else { "" };
            (format!("Monkey{:?}{dark}{how}", coat.kind), parts.collect())
        })
    });
    let nests = Nest::ALL.map(|nest| {
        let parts = vec![(nest.model(true), Paint::Hide)];
        (format!("Nest{nest:?}"), parts)
    });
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
            .set(bevy::log::LogPlugin {
                level: bevy::log::Level::WARN,
                ..default()
            }),
    )
    .add_plugins(timefly::clusters::NoClusteringPlugin);
    register_coat_material(&mut app);
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let world = app.world_mut();
    let mut target = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = world.resource_mut::<Assets<Image>>().add(target);
    let farm = livestock_sheet(&mut world.resource_mut::<Assets<Image>>())
        .into_iter()
        .map(|(name, parts)| {
            let paint = |look: Option<_>| look.map_or(Paint::Hide, |l| Paint::Skin(Box::new(l)));
            let parts = parts.into_iter().map(|(mesh, look)| (mesh, paint(look)));
            (name, parts.collect())
        });
    let sea = sea_animal_sheet_models(&mut world.resource_mut::<Assets<Image>>())
        .into_iter()
        .map(|(name, parts)| {
            let parts = parts.into_iter();
            let skinned = parts.map(|(mesh, skin)| (mesh, Paint::Skin(Box::new(skin))));
            (name, skinned.collect())
        });
    let models: Vec<(String, Vec<(Mesh, Paint)>)> = wild
        .chain(farm)
        .chain(wires)
        .chain(ducks)
        .chain(raccoons)
        .chain(squirrels)
        .chain(hippos)
        .chain(monkeys)
        .chain(nests)
        .chain(sea)
        .filter(|(name, _)| {
            only.as_deref()
                .is_none_or(|o| o.split(',').any(|n| name.contains(n.trim())))
        })
        .collect();
    let turn = Quat::from_rotation_y(yaw);
    // As the stockyards' animals are drawn (settlement/livestock.rs).
    let hide = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            perceptual_roughness: 0.9,
            emissive: timefly::scene::shade_floor_emissive(Color::srgb(0.45, 0.4, 0.35)),
            ..default()
        });
    let mut labels = Vec::new();
    for (i, (name, parts)) in models.into_iter().enumerate() {
        let meshes: Vec<&Mesh> = parts.iter().map(|(m, _)| m).collect();
        let (lo, hi) = bounds(&meshes);
        let extent = hi - lo;
        let scale = (0.9 * CELL / extent.x.max(extent.z)).min(1.1 / extent.y.max(1e-3));
        // Land animals have the ground at 0, sea animals their middles: those are put on it whole.
        let mid = Vec3::new((lo.x + hi.x) / 2., lo.y.min(0.), (lo.z + hi.z) / 2.);
        let origin = Vec3::new(
            (i % columns) as f32 * CELL + CELL / 2.,
            -((i / columns) as f32) * ROW,
            0.,
        );
        let transform = Transform::from_translation(origin - turn * mid * scale)
            .with_rotation(turn)
            .with_scale(Vec3::splat(scale));
        for (mesh, paint) in parts {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            match paint {
                Paint::Coat(coat) => {
                    let material = world.resource_mut::<Assets<CoatMaterial>>().add(*coat);
                    world.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                }
                Paint::Skin(skin) => {
                    let material = world.resource_mut::<Assets<StandardMaterial>>().add(*skin);
                    world.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                }
                Paint::Hide => {
                    let material = hide.clone();
                    world.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                }
            }
        }
        labels.push((name, origin + Vec3::new(-CELL / 2. + 0.04, 0., STRIP / 2.)));
    }
    let rows = labels.len().div_ceil(columns);
    let ground = world.resource_mut::<Assets<Mesh>>().add(
        Plane3d::default()
            .mesh()
            .size(columns as f32 * CELL - 0.1, STRIP),
    );
    let earth = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.40, 0.33),
            perceptual_roughness: 1.0,
            reflectance: 0.2,
            ..default()
        });
    for r in 0..rows {
        world.spawn((
            Mesh3d(ground.clone()),
            MeshMaterial3d(earth.clone()),
            Transform::from_xyz(columns as f32 * CELL / 2., -(r as f32) * ROW, 0.),
        ));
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
    let sheet_w = columns as f32 * CELL;
    let pitch = PITCH_DEG.to_radians();
    let centre = Vec3::new(sheet_w / 2., 0.55 - (rows as f32 - 1.) * ROW / 2., 0.);
    let eye = centre + Vec3::new(0., pitch.sin(), pitch.cos()) * 60.;
    let view_h = rows as f32 * ROW * pitch.cos() + 0.4;
    let view_w = sheet_w + 0.3;
    let aspect = width as f32 / height as f32;
    let (vw, vh) = if view_w / view_h > aspect {
        (view_w, view_w / aspect)
    } else {
        (view_h * aspect, view_h)
    };
    let camera = world
        .spawn((
            Camera3d::default(),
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
            Exposure {
                ev100: REGION_EV100,
            },
            AmbientLight {
                color: REGION_SKY,
                brightness: REGION_AMBIENT,
                ..default()
            },
            // The coats read the daylight from the fog; it starts far behind the sheet.
            DistanceFog {
                falloff: FogFalloff::Linear {
                    start: 1.0e6,
                    end: 2.0e6,
                },
                ..default()
            },
            Transform::from_translation(eye).looking_at(centre, Vec3::Y),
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
    for (name, at) in labels {
        let Ok(p) = cam.world_to_viewport(&cam_transform, at) else {
            continue;
        };
        let label = world
            .spawn((
                Text::new(name),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.95, 0.9)),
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
