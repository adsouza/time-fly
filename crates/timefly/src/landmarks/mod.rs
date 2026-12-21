//! Landmarks in region worlds (M6, landmark plan Task 6): the stages that
//! [`timefly_core::landmarks`] resolves for the region drawn from [`models`] (the
//! `timefly_landmarks` crate, re-exported here), in three tiers by distance, seated on the drawn
//! ground, with colliders for the fly.
//!
//! - **Gather:** the terrain scene's grid and the fly's position.
//! - **Decide:** [`timefly_core::landmarks::for_region`] (which landmarks, in what stage, where)
//!   and [`models::lod_at`] (which tier).
//! - **Apply:** one entity per drawn landmark, anchored at its footprint's centre
//!   ([`ScatterAnchor`]) and lowered by the Earth's curvature as seen from the fly, as airfields
//!   are, with a child per look (colour and finish) of its model ([`Model::looks`]); the
//!   children are swapped as the tier changes. Each look's material carries the shade floor
//!   ([`crate::scene::shade_floor_emissive`]), so faces turned from the sun are not black; glass
//!   ([`glass`]) also mirrors the sky.
//!
//! Where a landmark stands on the drawn ground is the crate's [`seat`] and [`seat_of`].

pub use timefly_landmarks::*;

pub mod glass;
pub mod surface;
pub mod wall_scene;

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::RenderLayers;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::{self, Placed};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::curvature_drop_m;
use timefly_landmarks::models::{Finish, Lod, Look};

use crate::application::flight::FlyEye;
use crate::scatter::ScatterAnchor;
use crate::scene::ModelLodScale;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::LandmarkObstacles;
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// Colliders are handed to the fly within this distance (m) of a footprint.
pub const COLLIDER_RANGE_M: f64 = 400.0;

/// Draws the region's landmarks.
pub struct LandmarksPlugin;

impl Plugin for LandmarksPlugin {
    #[tracing::instrument(name = "LandmarksPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        glass::register(app);
        surface::register(app);
        app.init_resource::<LandmarkObstacles>()
            .init_asset::<wall_scene::WallAsset>()
            .init_asset_loader::<wall_scene::WallLoader>()
            .add_systems(Startup, wall_scene::load_wall)
            .add_systems(
                Update,
                (sync, animate_eye, wall_scene::sync)
                    .chain()
                    .after(TerrainSceneSystems)
                    .after(crate::scene::ModelLodSystems),
            );
    }
}

/// One landmark of the region: where it stands and what is drawn of it.
struct Shown {
    placed: Placed,
    /// The footprint's longest side (m).
    size_m: f64,
    /// The base height (m), seated on the drawn ground.
    base_m: f64,
    /// What the model is told of the drawn ground under a landmark on fixed ground
    /// ([`seat_of`]).
    seat: Seat,
    drawn: Option<(Lod, Entity)>,
    /// The colliders of its full model, in model space.
    colliders: Arc<Vec<models::Collider>>,
}

/// A model's meshes, one per look (colour, sRGB, and finish).
type ColourMeshes = Vec<(Look, Handle<Mesh>)>;

/// A model's meshes before upload, by colour alone (for the colour-keyed water blends).
type ColourParts = [([u8; 3], Mesh)];

/// The meshes and the three kinds of material the landmarks draw with.
type ModelAssets<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<glass::GlassMaterial>>,
    ResMut<'w, Assets<surface::SurfaceMaterial>>,
);

/// The depth bias of a causeway's materials (Mont-Saint-Michel's, Tenochtitlan's): a road a
/// metre or two above a lake stays drawn over the water, whose depth `water.wesl` pulls toward
/// the eye by [`crate::water::WATER_DEPTH_PULL`] of the distance. On the reverse-Z float depth buffer a
/// constant bias of `b` moves a fragment between `b / 2^24` and `b / 2^23` of its distance
/// nearer, so this keeps at least that share: from the medieval stops' 1450 render of
/// Tenochtitlan (2026-12-21), the southern causeway, 1.8 m above the lake and 4 to 7 km
/// off, had vanished under the water.
pub const AFLOAT_DEPTH_BIAS: f32 = 12_000.0;

/// The landmarks' materials, one per look, shared by every landmark.
#[derive(Default)]
struct Materials {
    matte: HashMap<[u8; 3], Handle<StandardMaterial>>,
    /// Matte looks with [`AFLOAT_DEPTH_BIAS`], for the parts of models that stand on water.
    afloat: HashMap<[u8; 3], Handle<StandardMaterial>>,
    glass: HashMap<[u8; 3], Handle<glass::GlassMaterial>>,
    surface: HashMap<Look, Handle<surface::SurfaceMaterial>>,
}

#[derive(Default)]
struct Scene {
    grid: Weak<RegionGrid>,
    shown: Vec<Shown>,
    meshes: HashMap<(usize, Lod), ColourMeshes>,
    materials: Materials,
    eye_parts: HashMap<Lod, Vec<(london_eye::Motion, ColourMeshes)>>,
}

/// A moving part of the London Eye, posed each frame by [`animate_eye`].
#[derive(Component, Copy, Clone)]
struct EyePart(london_eye::Motion);

/// The planted tops of a paddy landmark, for the crop tiles near it
/// ([`landscapes::PaddySurface`]).
#[derive(Component, Deref)]
pub struct PaddySurface(landscapes::PaddySurface);

/// One broadleaf tree placement inside a `Lod::Full` park landmark.
#[derive(Copy, Clone, Debug)]
pub struct ParkTreeInstance {
    pub offset_m: Vec3,
    pub height_m: f32,
    pub seed: u32,
}

/// Real broadleaf tree placements for a `Lod::Full` park landmark, consumed by
/// `crate::plants::park`.
#[derive(Component, Debug)]
pub struct ParkTrees {
    pub anchor: DVec3,
    pub instances: Vec<ParkTreeInstance>,
}

fn animate_eye(time: Res<Time<Virtual>>, mut moving: Query<(&EyePart, &mut Transform)>) {
    let phase = london_eye::phase(time.elapsed_secs_f64());
    for (part, mut transform) in &mut moving {
        let (translation, rotation) = part.0.pose(phase);
        *transform = Transform::from_translation(translation).with_rotation(rotation);
    }
}

/// The Eye's moving parts at `lod` with their meshes: the rim, then every cabin sharing one
/// set of meshes.
fn eye_parts(lod: Lod, meshes: &mut Assets<Mesh>) -> Vec<(london_eye::Motion, ColourMeshes)> {
    let mut cache = |m: models::Model| {
        m.looks()
            .into_iter()
            .map(|(c, mesh)| (c, meshes.add(mesh)))
            .collect::<ColourMeshes>()
    };
    let (rim, cabin) = london_eye::moving_parts(lod);
    let mut parts = vec![(london_eye::Motion::Rim, cache(rim))];
    let capsule = cache(cabin);
    parts.extend(london_eye::cabins().map(|motion| (motion, capsule.clone())));
    parts
}

/// The material of one colour (sRGB) of a landmark, with the shade floor.
pub fn material([r, g, b]: [u8; 3]) -> StandardMaterial {
    let colour = Color::srgb_u8(r, g, b);
    StandardMaterial {
        base_color: colour,
        emissive: crate::scene::shade_floor_emissive(colour),
        perceptual_roughness: 0.92,
        reflectance: 0.2,
        ..default()
    }
}

/// Whether a stage's model stands on water and draws with [`AFLOAT_DEPTH_BIAS`].
fn afloat(params: &Params) -> bool {
    matches!(params, Params::Causeway(_))
}

fn spawn_meshes(
    commands: &mut Commands,
    parent: Entity,
    parts: &ColourMeshes,
    afloat: bool,
    looks: &mut Materials,
    (matte, glass, surface): (
        &mut Assets<StandardMaterial>,
        &mut Assets<glass::GlassMaterial>,
        &mut Assets<surface::SurfaceMaterial>,
    ),
) {
    for (look, mesh) in parts {
        let mut child = commands.spawn((
            Mesh3d(mesh.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
        let colour = look.colour;
        match look.finish {
            Finish::Matte if afloat => child.insert(MeshMaterial3d(
                looks
                    .afloat
                    .entry(colour)
                    .or_insert_with(|| {
                        matte.add(StandardMaterial {
                            depth_bias: AFLOAT_DEPTH_BIAS,
                            ..material(colour)
                        })
                    })
                    .clone(),
            )),
            Finish::Matte => child.insert(MeshMaterial3d(
                looks
                    .matte
                    .entry(colour)
                    .or_insert_with(|| matte.add(material(colour)))
                    .clone(),
            )),
            Finish::Glass => child.insert(MeshMaterial3d(
                looks
                    .glass
                    .entry(colour)
                    .or_insert_with(|| glass.add(glass::material(colour)))
                    .clone(),
            )),
            finish => child.insert(MeshMaterial3d(
                looks
                    .surface
                    .entry(*look)
                    .or_insert_with(|| surface.add(surface::material(finish, colour)))
                    .clone(),
            )),
        };
    }
}

/// Computes region-anchored `BroadleafTree` placements for a `Params::Park` at `Lod::Full`.
fn park_trees_of(
    scene: &TerrainScene,
    placed: &Placed,
    params: &timefly_core::landmarks::params::modern::Park,
) -> Option<ParkTrees> {
    let trees = park::tree_placements(params);
    if trees.is_empty() {
        return None;
    }
    let anchor = DVec3::new(placed.centre.x, 0.0, placed.centre.y);
    let instances = trees
        .into_iter()
        .map(|t| {
            let at = placed.point(f64::from(t.local_xz.x), f64::from(t.local_xz.y));
            let y =
                timefly_core::terrain::drawn_ground_m(&scene.grid, &scene.settings, at.x, at.y, 0);
            ParkTreeInstance {
                offset_m: Vec3::new((at.x - anchor.x) as f32, y, (at.y - anchor.z) as f32),
                height_m: 3.0 + 1.6 * t.crown_r_m,
                seed: t.seed,
            }
        })
        .collect();
    Some(ParkTrees { anchor, instances })
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    (mut meshes, mut materials, mut glass, mut surface): ModelAssets,
    mut state: Local<Scene>,
    mut obstacles_out: ResMut<LandmarkObstacles>,
    time: Res<Time<Virtual>>,
    lod_scale: Option<Res<ModelLodScale>>,
) {
    let scale = f64::from(lod_scale.as_deref().map_or(1.0, ModelLodScale::scale));
    let fly = fly.spot();
    let s = &mut *state;
    let current = scene.as_ref().map(|v| Arc::downgrade(&v.grid));
    if current.as_ref().is_none_or(|g| !s.grid.ptr_eq(g)) {
        for e in s.shown.drain(..).filter_map(|x| x.drawn.map(|d| d.1)) {
            commands.entity(e).despawn();
        }
        s.meshes.clear();
        s.grid = Weak::new();
        if let Some(v) = scene.as_ref() {
            s.grid = Arc::downgrade(&v.grid);
            for placed in landmarks::for_region(&v.grid.spec) {
                let (base_m, ends) = seat(&v.grid, &v.settings, &placed);
                let seat = seat_of(&v.grid, &v.settings, &placed, base_m, ends);
                let Some(full) = model_of(&placed, Lod::Full, &seat) else {
                    warn!(id = %placed.entry.id, model = %placed.stage.model(), "no generator for this landmark's model");
                    continue;
                };
                s.shown.push(Shown {
                    size_m: 2.0 * placed.half.max_element(),
                    base_m,
                    seat,
                    colliders: Arc::new(full.colliders),
                    placed,
                    drawn: None,
                });
            }
        }
    }
    if !obstacles_out.0.is_empty() {
        obstacles_out.0.clear();
    }
    let Some(fly) = fly else { return };
    let eye = fly.pos_m.xz();
    for (i, shown) in s.shown.iter_mut().enumerate() {
        let p = &shown.placed;
        let d = (p.centre - eye).length() - p.half.length();
        let want = models::lod_at_scaled(d.max(0.0), shown.size_m, scale);
        if shown.drawn.map(|x| x.0) != want {
            if let Some((_, e)) = shown.drawn.take() {
                commands.entity(e).despawn();
            }
            if let Some(lod) = want {
                let parts = s.meshes.entry((i, lod)).or_insert_with(|| {
                    model_of(p, lod, &shown.seat)
                        .map(|m| {
                            // The water's colour bands blend by colour; these sites have no
                            // glass.
                            let blended = |blend: &dyn Fn(&mut ColourParts)| {
                                let mut parts = m.meshes();
                                blend(&mut parts);
                                parts
                                    .into_iter()
                                    .map(|(c, mesh)| (Look::matte(c), mesh))
                                    .collect()
                            };
                            match &p.stage.params {
                                Params::SemucChampey(_) => blended(&semuc::blend_water),
                                Params::TerracedWater(t) => {
                                    blended(&|parts| terraces::blend_water(&t.site, parts))
                                }
                                _ => m.looks(),
                            }
                        })
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(c, m)| (c, meshes.add(m)))
                        .collect()
                });
                let e = commands
                    .spawn((
                        Transform::default(),
                        Visibility::default(),
                        ScatterAnchor::default(),
                        Name::new(format!("landmark {}", p.entry.id)),
                    ))
                    .id();
                if lod == Lod::Full
                    && let Some(surface) =
                        landscapes::PaddySurface::at_site(p, &shown.seat, shown.base_m)
                {
                    commands.entity(e).insert(PaddySurface(surface));
                }
                if lod == Lod::Full
                    && let Params::Park(park_params) = &p.stage.params
                    && let Some(v) = scene.as_deref()
                    && let Some(trees) = park_trees_of(v, p, park_params)
                {
                    commands.entity(e).insert(trees);
                }
                spawn_meshes(
                    &mut commands,
                    e,
                    parts,
                    afloat(&p.stage.params),
                    &mut s.materials,
                    (&mut materials, &mut glass, &mut surface),
                );
                if matches!(p.stage.params, Params::LondonEye(_)) {
                    let moving = s
                        .eye_parts
                        .entry(lod)
                        .or_insert_with(|| eye_parts(lod, &mut meshes));
                    for (motion, parts) in moving.iter() {
                        let piece = commands
                            .spawn((
                                EyePart(*motion),
                                Transform::default(),
                                Visibility::default(),
                                ChildOf(e),
                            ))
                            .id();
                        spawn_meshes(
                            &mut commands,
                            piece,
                            parts,
                            false,
                            &mut s.materials,
                            (&mut materials, &mut glass, &mut surface),
                        );
                    }
                }
                shown.drawn = Some((lod, e));
            }
        }
        if let Some((_, e)) = shown.drawn {
            // Lowered and tilted by the curvature as the fly sees it, as airfields are.
            let r = timefly_core::region::frame::EARTH_RADIUS_M;
            let off = p.centre - eye;
            let dist = off.length();
            let tilt = off / r;
            commands.entity(e).insert((
                ScatterAnchor {
                    local_m: DVec3::new(
                        p.centre.x,
                        shown.base_m - curvature_drop_m(dist),
                        p.centre.y,
                    ),
                },
                Transform::from_rotation(
                    Quat::from_rotation_z(-tilt.x as f32)
                        * Quat::from_rotation_x(tilt.y as f32)
                        * Quat::from_rotation_y(yaw_of(p)),
                ),
            ));
        }
        if d < COLLIDER_RANGE_M {
            obstacles_out
                .0
                .extend(obstacles(p, shown.base_m, &shown.colliders));
            if matches!(p.stage.params, Params::LondonEye(_)) {
                let pods = london_eye::pod_colliders(london_eye::phase(time.elapsed_secs_f64()));
                obstacles_out.0.extend(obstacles(p, shown.base_m, &pods));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causeways_draw_over_the_waters_depth_pull() {
        // The least share of the distance the bias moves a fragment nearer beats the water's
        // pull, and the most stays within a few metres a kilometre.
        let least = AFLOAT_DEPTH_BIAS / 2f32.powi(24);
        assert!(least > 1.1 * crate::water::WATER_DEPTH_PULL, "{least}");
        assert!(AFLOAT_DEPTH_BIAS / 2f32.powi(23) < 0.002);
        let stage = |id: &str| {
            &landmarks::narrow_land::shipped()
                .entries
                .iter()
                .find(|e| e.id == id)
                .expect("a strip of narrow land")
                .stages[0]
                .params
        };
        assert!(afloat(stage("tenochtitlan-tlacopan-causeway")));
        assert!(afloat(stage("houtribdijk")));
        assert!(!afloat(stage("roosevelt-island")));
    }
    use crate::fly_camera::FlyState;
    use crate::terrain::tests::scene::{region, scene_app};

    /// A headless app in a flat region round `id`'s anchor, with the landmark systems; the
    /// landmark as placed there.
    fn app_round(id: &str, lat: f64, lon: f64, ground_m: f32) -> (App, Placed) {
        let grid = region(lat, lon, 2026, move |_, _| ground_m);
        let mut app = scene_app(&grid);
        app.init_asset::<glass::GlassMaterial>()
            .init_asset::<surface::SurfaceMaterial>()
            .init_resource::<LandmarkObstacles>()
            .add_systems(Update, (sync, animate_eye).chain());
        let placed = landmarks::for_region(&grid.spec)
            .into_iter()
            .find(|p| p.entry.id == id)
            .expect("the landmark stands in its own region");
        (app, placed)
    }

    fn named(app: &mut App, name: &str) -> Vec<Entity> {
        app.world_mut()
            .query::<(Entity, &Name)>()
            .iter(app.world())
            .filter(|(_, n)| n.as_str() == name)
            .map(|(e, _)| e)
            .collect()
    }

    fn fly_to(app: &mut App, x: f64, y: f64, z: f64) {
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(x, y, z);
        app.update();
    }

    #[test]
    fn sync_draws_the_london_eye_by_distance_with_its_pods_and_colliders() {
        let (mut app, eye) = app_round("london-eye", 51.503342, -0.119676, 5.0);
        app.update();
        // No fly, nothing drawn.
        assert!(named(&mut app, "landmark london-eye").is_empty());
        app.init_resource::<FlyState>();
        let (x, z) = (eye.centre.x, eye.centre.y);
        fly_to(&mut app, x, 60.0, z + 150.0);
        let near = named(&mut app, "landmark london-eye");
        assert_eq!(near.len(), 1);
        let parts = app
            .world_mut()
            .query::<&EyePart>()
            .iter(app.world())
            .count();
        assert!(parts > 0, "the wheel's moving parts are drawn");
        // The rim, the pods and their glass hand the fly colliders.
        assert!(!app.world().resource::<LandmarkObstacles>().0.is_empty());
        let anchor = app.world().get::<ScatterAnchor>(near[0]).unwrap().local_m;
        assert!((anchor.x - x).abs() < 1e-6 && (anchor.z - z).abs() < 1e-6);
        // From 3 km the wheel is drawn coarser, as a new entity.
        fly_to(&mut app, x + 3_000.0, 400.0, z);
        let far = named(&mut app, "landmark london-eye");
        assert_eq!(far.len(), 1);
        assert_ne!(far, near);
        assert!(app.world().get_entity(near[0]).is_err());
        // Leaving the region takes every landmark down.
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        for _ in 0..3 {
            app.update();
        }
        assert!(named(&mut app, "landmark london-eye").is_empty());
    }

    #[test]
    fn sync_draws_semuc_champeys_pools_in_their_water_colours() {
        let (mut app, pools) = app_round("semuc-champey", 15.53347, -89.95926, 300.0);
        app.init_resource::<FlyState>();
        fly_to(&mut app, pools.centre.x, 400.0, pools.centre.y);
        let drawn = named(&mut app, "landmark semuc-champey");
        assert_eq!(drawn.len(), 1);
        let meshes = app
            .world_mut()
            .query::<(&ChildOf, &Mesh3d)>()
            .iter(app.world())
            .filter(|(c, _)| c.parent() == drawn[0])
            .count();
        assert!(
            meshes > 1,
            "the pools' water bands are drawn ({meshes} meshes)"
        );
    }
}
