//! Counts the draw calls a dense town of plain boxes adds, before any kit art (M5 plan, riskiest
//! checks: "a draw-call and frame-time test of a dense town pose drawn as plain boxes").
//!
//! `cargo run -p timefly --example town_draws -- <scene> [out.png] [no-prepass]`
//!
//! - **What it counts.** The renderer runs as on the web: the device is created without
//!   `INDIRECT_FIRST_INSTANCE`, immediates or binding arrays, so Bevy drops to GPU preprocessing
//!   without culling or multi-draw and to one bind group per material, as it does under WebGPU,
//!   and every bin (one mesh with one material and pipeline) is one draw call. After each frame's queue the example sums the bins of the camera's opaque pass, its
//!   depth prepass and every shadow cascade's pass, and prints them. Natively (Metal) a
//!   multi-draw is a loop of indirect draws, so the native count is at most the same.
//! - **The pose.** The region's sun with [`region_cascades`] at a 300 m camera, the region
//!   camera's depth prepass, 2560×1440. The camera stands 300 m up at the town's south edge,
//!   looking north and down over all of it.
//! - **Scenes.** `base` (the ground alone, subtracted from the others), and towns of
//!   [`TOWN_BUILDINGS`] boxes on a jittered grid over a 50 ha disc (the Town tier's top,
//!   `DOCUMENTED_BUILDINGS_PER_HA` = 30): `town-1` (one box mesh, one material), `town-4` (four
//!   form meshes, a kit family's forms in one site), `town-8` (eight
//!   form meshes, one material: the kit's materials in one texture array), `town-8x3` (eight
//!   forms in three materials), `town-8-noshadow` (eight forms, casting no shadows), and the
//!   block tier's two options for [`FAR_SITES`] villages within 12 km: `far-merged` (one merged
//!   mesh per site) and `far-instanced` (one unit box, instanced).
//! - `kit` (M5 Task 12): the shipped Indus kit as the game draws it ([`spawn_tile`]): a Town
//!   of [`TOWN_BUILDINGS`] courtyard houses, two villages on 2 m platforms (R23), a camp and [`FAR_KIT_SITES`] villages
//!   out to 12 km, every form of the kit in view, its blocks beyond 600 m. It fails when the
//!   settlements add more than [`WEB_SETTLEMENT_DRAWS`] draws (the plan's web budget).
//! - `no-prepass` drops the camera's depth prepass, to count a settlement material that opts
//!   out of it (as the scatter material does).
//! - Exits after [`FRAMES`] frames; with `out.png` (anything ending `.png`), saves a screenshot
//!   first.

mod capture_lock;

use std::sync::{Arc, Mutex};

use bevy::app::PluginsState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::core_3d::Opaque3d;
use bevy::core_pipeline::prepass::{DepthPrepass, Opaque3dPrepass};
use bevy::light::NotShadowCaster;
use bevy::light::cluster::ClusterConfig;
use bevy::pbr::Shadow;
use bevy::prelude::*;
use bevy::render::render_phase::{BinnedPhaseItem, ViewBinnedRenderPhases};
use bevy::render::render_resource::{TextureFormat, WgpuFeatures};
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::render::{Render, RenderApp, RenderPlugin, RenderSystems};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly::scene::TERRAIN_LAYER;
use timefly::scene::{
    REGION_AMBIENT, REGION_EV100, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX,
};
use timefly::terrain::view::{REGION_SKY, region_cascades, view_ranges};

/// Buildings in the town scenes: 50 ha at 30 a hectare.
const TOWN_BUILDINGS: usize = 1_500;
/// The town's area (ha).
const TOWN_HA: f32 = 50.0;
/// Villages in the far scenes, and their buildings each.
const FAR_SITES: usize = 100;
const FAR_BUILDINGS: usize = 40;
/// Villages beyond the full-mesh range in the kit scene.
const FAR_KIT_SITES: usize = 12;
/// The settlements' draw budget on the web (plan, Budgets).
const WEB_SETTLEMENT_DRAWS: usize = 24;
/// The ground-only scene's draws, with and without the camera's prepass (`town-draws.md`).
const BASE_DRAWS: [usize; 2] = [6, 5];
/// The camera's height (m).
const CAMERA_M: f32 = 300.0;
/// Frames rendered; counts are printed from the last.
const FRAMES: u32 = 12;
const WIDTH: u32 = 2560;
const HEIGHT: u32 = 1440;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scene {
    Base,
    Town {
        forms: usize,
        materials: usize,
        shadows: bool,
    },
    FarMerged,
    FarInstanced,
    Kit,
}

fn scene(name: &str) -> Option<Scene> {
    Some(match name {
        "base" => Scene::Base,
        "town-1" => Scene::Town {
            forms: 1,
            materials: 1,
            shadows: true,
        },
        "town-4" => Scene::Town {
            forms: 4,
            materials: 1,
            shadows: true,
        },
        "town-8" => Scene::Town {
            forms: 8,
            materials: 1,
            shadows: true,
        },
        "town-8x3" => Scene::Town {
            forms: 8,
            materials: 3,
            shadows: true,
        },
        "town-8-noshadow" => Scene::Town {
            forms: 8,
            materials: 1,
            shadows: false,
        },
        "far-merged" => Scene::FarMerged,
        "far-instanced" => Scene::FarInstanced,
        "kit" => Scene::Kit,
        _ => return None,
    })
}

/// A small deterministic generator, so every run places the same boxes.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Footprint centres on a jittered grid over a disc of `ha` hectares at `centre`, `n` of them.
fn layout(centre: Vec2, ha: f32, n: usize, rng: &mut Lcg) -> Vec<Vec2> {
    let radius = (ha * 10_000.0 / std::f32::consts::PI).sqrt();
    let step = (std::f32::consts::PI * radius * radius / n as f32).sqrt();
    let cells = (radius / step).ceil() as i32;
    let mut out = Vec::new();
    for j in -cells..=cells {
        for i in -cells..=cells {
            let p = Vec2::new(i as f32, j as f32) * step
                + Vec2::new(rng.next() - 0.5, rng.next() - 0.5) * step * 0.3;
            if p.length() <= radius && out.len() < n {
                out.push(centre + p);
            }
        }
    }
    out
}

/// What the last frame's queue held, per pass: (bins, instances).
#[derive(Default, Clone, Copy, Debug)]
struct Pass {
    bins: usize,
    instances: usize,
}

#[derive(Default, Clone, Debug)]
struct Counts {
    opaque: Pass,
    prepass: Pass,
    shadow: Vec<Pass>,
}

#[derive(Resource, Clone, Default)]
struct Shared(Arc<Mutex<Counts>>);

fn count<P: BinnedPhaseItem>(phases: &ViewBinnedRenderPhases<P>) -> Vec<Pass> {
    phases
        .0
        .values()
        .map(|phase| {
            let mut pass = Pass::default();
            assert!(
                phase.multidrawable_meshes.is_empty(),
                "multi-draw bins present: the web emulation did not take"
            );
            for bin in phase.batchable_meshes.values() {
                pass.bins += 1;
                pass.instances += bin.entities().len();
            }
            for bin in phase.unbatchable_meshes.values() {
                pass.bins += bin.entities.len();
                pass.instances += bin.entities.len();
            }
            pass
        })
        .collect()
}

fn record(
    shared: Res<Shared>,
    opaque: Res<ViewBinnedRenderPhases<Opaque3d>>,
    prepass: Res<ViewBinnedRenderPhases<Opaque3dPrepass>>,
    shadow: Res<ViewBinnedRenderPhases<Shadow>>,
) {
    let sum = |v: Vec<Pass>| {
        v.into_iter().fold(Pass::default(), |a, p| Pass {
            bins: a.bins + p.bins,
            instances: a.instances + p.instances,
        })
    };
    let mut c = shared.0.lock().unwrap();
    c.opaque = sum(count(&opaque));
    c.prepass = sum(count(&prepass));
    c.shadow = count(&shadow);
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: town_draws <base|town-1|town-4|town-8|town-8x3|town-8-noshadow|far-merged|far-instanced|kit> [out.png]";
    let which = scene(args.first().ok_or(usage)?).ok_or(usage)?;
    let out = args.iter().skip(1).find(|a| a.ends_with(".png")).cloned();
    let prepass = !args.iter().any(|a| a == "no-prepass");

    let _capture = capture_lock::acquire()?;
    let shared = Shared::default();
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
                render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                    // As under WebGPU: no first-instance indirect draws or immediates, so no
                    // GPU culling and no multi-draw (one draw per bin), and no binding arrays,
                    // so no bindless materials (each material its own bin).
                    disabled_features: Some(
                        WgpuFeatures::INDIRECT_FIRST_INSTANCE
                            | WgpuFeatures::IMMEDIATES
                            | WgpuFeatures::TEXTURE_BINDING_ARRAY
                            | WgpuFeatures::BUFFER_BINDING_ARRAY
                            | WgpuFeatures::STORAGE_RESOURCE_BINDING_ARRAY
                            | WgpuFeatures::PARTIALLY_BOUND_BINDING_ARRAY
                            | WgpuFeatures::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING,
                    ),
                    ..default()
                })),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::log::LogPlugin>(),
    )
    .add_plugins((
        timefly::clusters::NoClusteringPlugin,
        timefly::settlement::material::SettlementMaterialPlugin,
    ));
    app.sub_app_mut(RenderApp)
        .insert_resource(shared.clone())
        .add_systems(Render, record.in_set(RenderSystems::PrepareResources));
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let world = app.world_mut();
    let mut target = Image::new_target_texture(WIDTH, HEIGHT, TextureFormat::Rgba8UnormSrgb, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = world.resource_mut::<Assets<Image>>().add(target);

    // The ground: one plane under everything, as the terrain stands in for here.
    let ground = world
        .resource_mut::<Assets<Mesh>>()
        .add(Plane3d::default().mesh().size(30_000.0, 30_000.0));
    let ground_material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.48, 0.36),
            perceptual_roughness: 1.0,
            ..default()
        });
    world.spawn((
        Mesh3d(ground),
        MeshMaterial3d(ground_material),
        Transform::default(),
    ));

    let mut rng = Lcg(0x5E77_1E00);
    let mut buildings = 0usize;
    let mut meshes_made = 0usize;
    match which {
        Scene::Base => {}
        Scene::Town {
            forms,
            materials,
            shadows,
        } => {
            // Forms: boxes of different proportions, each its own mesh asset, as each kit form is.
            let form_meshes: Vec<Handle<Mesh>> = (0..forms)
                .map(|f| {
                    let f = f as f32;
                    world.resource_mut::<Assets<Mesh>>().add(Cuboid::new(
                        8.0 + f,
                        3.0 + 0.5 * f,
                        6.0 + 0.7 * f,
                    ))
                })
                .collect();
            meshes_made = form_meshes.len();
            let mats: Vec<Handle<StandardMaterial>> = (0..materials)
                .map(|m| {
                    world
                        .resource_mut::<Assets<StandardMaterial>>()
                        .add(StandardMaterial {
                            base_color: Color::srgb(0.70 - 0.1 * m as f32, 0.45, 0.33),
                            perceptual_roughness: 0.9,
                            ..default()
                        })
                })
                .collect();
            let centre = Vec2::new(0.0, -600.0);
            for (k, p) in layout(centre, TOWN_HA, TOWN_BUILDINGS, &mut rng)
                .into_iter()
                .enumerate()
            {
                let mesh = form_meshes[k % forms].clone();
                let material = mats[(k / forms) % materials].clone();
                let yaw = rng.next() * 0.2;
                let mut e = world.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_xyz(p.x, 2.0, p.y).with_rotation(Quat::from_rotation_y(yaw)),
                ));
                if !shadows {
                    e.insert(NotShadowCaster);
                }
                buildings += 1;
            }
        }
        Scene::Kit => {
            let (n, forms) = kit_scene(world);
            buildings = n;
            meshes_made = forms;
        }
        Scene::FarMerged | Scene::FarInstanced => {
            let material = world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    base_color: Color::srgb(0.66, 0.50, 0.38),
                    perceptual_roughness: 1.0,
                    ..default()
                });
            let unit = world
                .resource_mut::<Assets<Mesh>>()
                .add(Cuboid::new(1.0, 1.0, 1.0));
            for s in 0..FAR_SITES {
                // Villages from 600 m to 12 km ahead, in the camera's view.
                let d = 600.0 + 11_400.0 * (s as f32 + 0.5) / FAR_SITES as f32;
                let a = (rng.next() - 0.5) * 1.2;
                let centre = Vec2::new(d * a.sin(), -d * a.cos());
                let feet = layout(centre, 2.0, FAR_BUILDINGS, &mut rng);
                if which == Scene::FarMerged {
                    // One mesh per site: its blocks merged.
                    let mut merged: Option<Mesh> = None;
                    for p in &feet {
                        let m = Mesh::from(Cuboid::new(8.0, 3.0, 6.0)).translated_by(Vec3::new(
                            p.x - centre.x,
                            1.5,
                            p.y - centre.y,
                        ));
                        match merged.as_mut() {
                            None => merged = Some(m),
                            Some(acc) => acc.merge(&m).map_err(|e| e.to_string())?,
                        }
                    }
                    let mesh = world.resource_mut::<Assets<Mesh>>().add(merged.unwrap());
                    meshes_made += 1;
                    world.spawn((
                        Mesh3d(mesh),
                        MeshMaterial3d(material.clone()),
                        Transform::from_xyz(centre.x, 0.0, centre.y),
                        NotShadowCaster,
                    ));
                } else {
                    for p in &feet {
                        world.spawn((
                            Mesh3d(unit.clone()),
                            MeshMaterial3d(material.clone()),
                            Transform::from_xyz(p.x, 1.5, p.y).with_scale(Vec3::new(8.0, 3.0, 6.0)),
                            NotShadowCaster,
                        ));
                    }
                    meshes_made = 1;
                }
                buildings += feet.len();
            }
        }
    }

    // The region's sun and cascades at this height, and the region camera's prepass.
    world.spawn((
        DirectionalLight {
            illuminance: REGION_SUN_LUX,
            color: REGION_SUN_COLOR,
            shadow_maps_enabled: true,
            ..default()
        },
        region_cascades(&view_ranges(CAMERA_M)),
        // The game's buildings and terrain are on the terrain layer; the boxes here on the default.
        RenderLayers::from_layers(&[0, TERRAIN_LAYER]),
        Transform::from_translation(REGION_SUN_DIRECTION.normalize())
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let eye = Vec3::new(0.0, CAMERA_M, 0.0);
    let look = Vec3::new(0.0, 0.0, -700.0);
    let mut camera = world.spawn((
        Camera3d::default(),
        RenderLayers::from_layers(&[0, TERRAIN_LAYER]),
        Camera {
            clear_color: ClearColorConfig::Custom(REGION_SKY),
            ..default()
        },
        RenderTarget::Image(target.clone().into()),
        Projection::Perspective(PerspectiveProjection {
            fov: 60f32.to_radians(),
            near: 0.5,
            far: 20_000.0,
            ..default()
        }),
        ClusterConfig::None,
        bevy::camera::Exposure {
            ev100: REGION_EV100,
        },
        AmbientLight {
            color: REGION_SKY,
            brightness: REGION_AMBIENT,
            ..default()
        },
        Transform::from_translation(eye).looking_at(look, Vec3::Y),
    ));
    if prepass {
        camera.insert(DepthPrepass);
    }

    for frame in 0..FRAMES {
        app.update();
        if frame + 1 == FRAMES
            && let Some(path) = &out
        {
            app.world_mut()
                .spawn(Screenshot::image(target.clone()))
                .observe(save_to_disk(path.clone()));
            for _ in 0..4 {
                app.update();
            }
        }
    }
    let c = shared.0.lock().unwrap().clone();
    let shadow_bins: usize = c.shadow.iter().map(|p| p.bins).sum();
    let total = c.opaque.bins + c.prepass.bins + shadow_bins;
    println!(
        "scene {:?}{}: {} buildings, {} meshes; draws: opaque {} ({} instances), prepass {} ({} instances), shadow {} over {} cascade views {:?}; total {}",
        which,
        if prepass { "" } else { " (no prepass)" },
        buildings,
        meshes_made,
        c.opaque.bins,
        c.opaque.instances,
        c.prepass.bins,
        c.prepass.instances,
        shadow_bins,
        c.shadow.len(),
        c.shadow.iter().map(|p| p.bins).collect::<Vec<_>>(),
        total
    );
    if which == Scene::Kit {
        let added = total.saturating_sub(BASE_DRAWS[usize::from(!prepass)]);
        if added > WEB_SETTLEMENT_DRAWS {
            return Err(format!(
                "the kit adds {added} draws, over the web's {WEB_SETTLEMENT_DRAWS}"
            ));
        }
        println!("the kit adds {added} draws (web budget {WEB_SETTLEMENT_DRAWS})");
    }
    Ok(())
}

/// The kit scene (module docs): the settlement assets as the game builds them, and one tile of
/// laid-out sites drawn through [`spawn_tile`]. Returns the buildings and the form meshes.
fn kit_scene(world: &mut World) -> (usize, usize) {
    use timefly::settlement::SettlementAssets;
    use timefly::settlement::kits::shipped_kits;
    use timefly::settlement::material::settlement_material;
    use timefly::settlement::meshes::{block_mesh, form_meshes, platform_mesh};
    use timefly::settlement::pools::spawn_tile;
    use timefly::settlement::textures::kit_texture_arrays;
    use timefly::settlement::tiles::{Band, PlacedBuilding, TileLayout};
    use timefly_core::geo::RenderDir;
    use timefly_core::settlement::{KitId, Site, SiteOrigin, Tier, layout};

    let start = std::time::Instant::now();
    let (colour, normal) = kit_texture_arrays();
    println!(
        "kit textures generated in {:.0} ms",
        start.elapsed().as_secs_f64() * 1e3
    );
    let (colour, normal) = {
        let mut images = world.resource_mut::<Assets<Image>>();
        (images.add(colour), images.add(normal))
    };
    let forms: Vec<Handle<Mesh>> = {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        form_meshes().into_iter().map(|m| meshes.add(m)).collect()
    };
    let block = world.resource_mut::<Assets<Mesh>>().add(block_mesh());
    let platform = world.resource_mut::<Assets<Mesh>>().add(platform_mesh());
    let materials: Vec<_> = {
        let mut m =
            world.resource_mut::<Assets<timefly::settlement::material::SettlementMaterial>>();
        shipped_kits()
            .families
            .iter()
            .map(|f| m.add(settlement_material(f, &colour, &normal)))
            .collect()
    };
    let assets = SettlementAssets {
        finishes: Vec::new(),
        balconies: Vec::new(),
        forms: forms.clone(),
        city_block: block.clone(),
        round_block: block.clone(),
        detached: block.clone(),
        rowhouses: Default::default(),
        town_houses: Default::default(),
        aerial: Default::default(),
        street_blocks: Vec::new(),
        block,
        chimney: platform.clone(),
        foundation: [platform.clone(), platform.clone()],
        platform,
        block_materials: materials.clone(),
        block_finishes: Vec::new(),
        crowd_materials: materials.clone(),
        crowd_finishes: Vec::new(),
        materials,
    };
    let site = |tier: Tier, seed: u32, buildings: u32| Site {
        origin: SiteOrigin::Documented(0),
        tier,
        kit: KitId(0),
        centre: RenderDir(bevy::math::DVec3::Y),
        seed,
        buildings,
        city: false,
        farming: false,
        platform_top_m: None,
        setting: timefly_core::settlement::Setting::OPEN,
        style: timefly_core::settlement::Style::Grid,
        room_m: None,
    };
    // (site, centre (x, z)): the town south of the camera, villages either side, a camp near,
    // and villages ahead out to 12 km.
    let mut sites = vec![
        (site(Tier::Town, 1, TOWN_BUILDINGS as u32), [0.0, -600.0]),
        (site(Tier::Village, 2, 60), [-450.0, -350.0]),
        (site(Tier::Village, 3, 60), [450.0, -350.0]),
        (site(Tier::Camp, 4, 6), [0.0, -150.0]),
    ];
    let mut rng = Lcg(0x1D05);
    for k in 0..FAR_KIT_SITES {
        let d = 1_500.0 + 10_000.0 * (k as f64 + 0.5) / FAR_KIT_SITES as f64;
        let a = f64::from(rng.next() - 0.5) * 1.0;
        sites.push((
            site(Tier::Village, 10 + k as u32, 50),
            [d * a.sin(), -d * a.cos()],
        ));
    }
    let mut placed = TileLayout::default();
    for (s, [cx, cz]) in sites {
        // The two near villages stand on platforms 2 m high (R23), so the count includes them.
        let raised = s.tier == Tier::Village && cz == -350.0;
        for mut b in layout(&s).buildings {
            b.footprint.centre[0] += cx;
            b.footprint.centre[1] += cz;
            let seed = (placed.buildings.len() as u32).wrapping_mul(2_654_435_761);
            placed.buildings.push(PlacedBuilding {
                building: b,
                ground_m: if raised { 2.0 } else { 0.0 },
                seed,
                kit: s.kit,
                mesh: timefly::settlement::meshes::form_index(b.form) as u16,
                platform_base_m: raised.then_some(-0.3),
                platform: timefly_settlement::tiles::PlatformFace::Walls,
                temperate: true,
                band: Band::Any,
                block_offset: [0.0; 3],
                chimney: None,
            });
        }
    }
    let n = placed.buildings.len();
    let mut commands = world.commands();
    spawn_tile(&mut commands, &assets, bevy::math::DVec3::ZERO, &placed);
    world.flush();
    (n, forms.len())
}
