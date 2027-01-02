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
//!   ([`glass`]) also mirrors the sky, falling water ([`falls`]) runs, fountains
//!   ([`fountain`]) dance, and the Sphere
//!   ([`led_sphere`]) shows its pictures.
//!
//! Where a landmark stands on the drawn ground is the crate's [`seat`] and [`seat_of`].

pub use timefly_landmarks::*;

pub mod ball_grounds;
pub mod eyes;
pub mod falls;
pub mod flag;
pub mod fountain;
pub mod glass;
pub mod lamps;
pub mod led_sphere;
pub mod paintings;
pub mod pond;
mod power_signs;
pub mod surface;
pub mod wall_scene;

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::discoveries::watch::visit_margin_m;
use timefly_core::flight::underground::Cavity;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::{self, Placed, pools};
use timefly_core::region::grid::RegionGrid;
use timefly_core::region::wind::wind_axis;
use timefly_core::terrain::curvature_drop_m;
use timefly_landmarks::models::{Finish, Lod, Look};
use timefly_landmarks::wheels::{Motion, Wheel};
use timefly_people::bathers::Bather;
use timefly_people::caulkers::Caulker;
use timefly_people::swings::Swing;

use self::ball_grounds::{BallGround, BallGrounds};
use self::eyes::{Beckon, Beckons};
use self::lamps::{Lights, Lit, animate_lights};
use crate::application::flight::FlyEye;
use crate::bathers::Bathers;
use crate::caulkers::Crew;
use crate::scatter::ScatterAnchor;
use crate::scene::ModelLodScale;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::{LandmarkObstacles, LandmarkRooms, Underground};
use crate::spotting::AtLandmarks;
use crate::swings::Swings;
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// Colliders are handed to the fly within this distance (m) of a footprint.
pub const COLLIDER_RANGE_M: f64 = 400.0;

/// Draws the region's landmarks.
pub struct LandmarksPlugin;

impl Plugin for LandmarksPlugin {
    #[tracing::instrument(name = "LandmarksPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        falls::register(app);
        pond::register(app);
        led_sphere::register(app);
        fountain::register(app);
        flag::register(app);
        glass::register(app);
        surface::register(app);
        lamps::register(app);
        eyes::register(app);
        app.init_resource::<LandmarkObstacles>()
            .init_resource::<LandmarkRooms>()
            .init_resource::<Underground>()
            .init_resource::<Openings>()
            .init_resource::<Lights>()
            .init_resource::<Beckons>()
            .init_resource::<eyes::WaterBeckon>()
            .init_resource::<eyes::WreckBeckons>()
            .init_resource::<AtLandmarks>()
            .init_asset::<wall_scene::WallAsset>()
            .init_asset_loader::<wall_scene::WallLoader>()
            .init_asset_loader::<paintings::FrescoLoader>()
            .add_systems(Startup, wall_scene::load_wall)
            .add_systems(Update, (wall_scene::retry_wall, paintings::retry_pictures))
            .add_systems(
                Update,
                (
                    sync,
                    animate_eye,
                    animate_pumpjacks,
                    animate_moving,
                    (animate_lights, (paintings::ask, paintings::unveil).chain()),
                    eyes::sync,
                    wall_scene::sync,
                )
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
    /// The way the wind blows, in the model's own frame.
    wind: Vec2,
    drawn: Option<(Lod, Entity)>,
    /// Its rooms under the ground, in region metres.
    rooms: Cavity,
    /// The colliders of its full model, in model space: its generator's until the fly comes near,
    /// then cut back to what is drawn (`fitted`, [`solid_model_of`]).
    colliders: Arc<Vec<models::Collider>>,
    fitted: bool,
    /// Whether its full-detail model has been generated and its metadata populated.
    full_loaded: bool,
    /// What of it opens for the fly.
    movers: Vec<moving::Mover>,
    /// The seats of its swings, if it is a playground.
    swings: Vec<Swing>,
    /// The people at work on a ship in it, if it is a shipyard.
    crew: Vec<Caulker>,
    /// The people at its swimming pools.
    bathers: Vec<Bather>,
    /// The ball fields in it.
    ball_grounds: Vec<BallGround>,
    /// The lamps that light its rooms, if the fly may enter it.
    lamps: Vec<doors::Lamp>,
    /// How daylight dies away in it, if it is a mine.
    dusk: Option<models::Dusk>,
    /// Where its eye hovers, if it has a way in, or its spade, if it is a mine.
    beckoner: Option<beckon::Beckoner>,
}

impl Shown {
    /// Populates metadata and colliders from a generated `Lod::Full` model.
    fn populate_full(&mut self, full: &models::Model) {
        self.rooms = Cavity(timefly_landmarks::rooms(
            &self.placed,
            self.base_m,
            &full.rooms,
        ));
        self.movers = moving::movers(&self.placed.stage.params, full);
        self.beckoner = beckon::Beckoner::of(full).or_else(|| {
            let reach_m = self.placed.half.max_element() as f32;
            timefly_landmarks::is_open_mine(self.placed.stage)
                .then(|| beckon::Beckoner::over_works(full, reach_m))
        });
        self.swings = full.swings.clone();
        self.crew = full.crew.clone();
        self.bathers = full.bathers.clone();
        let grounds = full.infields.iter();
        self.ball_grounds = grounds.map(|f| BallGround::new(*f, &self.placed)).collect();
        self.lamps = full.lamps.clone();
        self.dusk = full.dusk;
        self.colliders = Arc::new(full.colliders.clone());
        self.full_loaded = true;
    }

    /// The fly at `pos_m` (region-local) in the landmark's model space.
    fn fly_in_model(&self, pos_m: DVec3) -> Vec3 {
        let p = &self.placed;
        let off = pos_m.xz() - p.centre;
        DVec3::new(
            off.dot(p.axis),
            pos_m.y - self.base_m,
            off.dot(p.axis.perp()),
        )
        .as_vec3()
    }

    /// Opens and closes what opens of it, lights its lamps and moves its eye, `dt` seconds on for
    /// a fly at `fly_m` (region-local). `i` is its place in the region's list.
    fn welcome(
        &self,
        i: usize,
        fly_m: DVec3,
        dt: f32,
        (openings, lights, beckons, visits): (
            &mut Openings,
            &mut Lights,
            &mut Beckons,
            &mut AtLandmarks,
        ),
    ) {
        let fly = self.fly_in_model(fly_m);
        let mut widest = 0.0_f32;
        for (k, mover) in self.movers.iter().enumerate() {
            let open = openings.0.entry((i, k)).or_default();
            *open = mover.trigger.step(*open, mover.trigger.distance_m(fly), dt);
            widest = widest.max(*open);
        }
        if let Some(beckon) = self.beckon(fly, widest) {
            beckons.0.insert(i, beckon);
        }
        if !self.lamps.is_empty() {
            let level = lights.0.entry(i).or_default();
            let away_m = doors::distance_to_rooms(&self.lamps, fly);
            *level = doors::LIGHTS.step(*level, away_m, dt);
        }
        visits.0.extend(self.visit(fly_m, fly));
    }

    /// What a fly at `fly_m` (region-local; `fly` in model space) is visiting here, and whether
    /// it is inside: in one of the lit rooms, or down in the mine.
    fn visit(&self, fly_m: DVec3, fly: Vec3) -> Option<(Find, bool)> {
        let find = Find::landmark(self.placed.entry)?;
        let inside = self.rooms.contains(fly_m)
            || (!self.lamps.is_empty() && doors::distance_to_rooms(&self.lamps, fly) == 0.0);
        let half_m = self.placed.half.min_element();
        let margin_m = visit_margin_m(half_m);
        // A landmark with no listed top is taken for as high as it is wide.
        let top_m = self.placed.stage.top_m.unwrap_or(half_m.min(100.0));
        let by =
            self.placed.contains(fly_m.xz(), margin_m) && fly_m.y - self.base_m < top_m + margin_m;
        (inside || by).then_some((find, inside))
    }

    /// Its eye for a fly at `fly` (model space), its doors as far `open` as its widest open one.
    fn beckon(&self, fly: Vec3, open: f32) -> Option<Beckon> {
        let eye = self.beckoner.as_ref()?.eye(fly, open);
        let at = self.placed.point(f64::from(eye.at.x), f64::from(eye.at.z));
        let away_m = f64::from(fly.xz().distance(eye.at.xz()));
        Some(Beckon {
            at: DVec3::new(
                at.x,
                self.base_m + f64::from(eye.at.y) - curvature_drop_m(away_m),
                at.y,
            ),
            shows: eye.shows,
            arrow: eye.arrow,
            sign: eye.sign,
        })
    }
}

/// A model's meshes, one per look (colour, sRGB, and finish).
type ColourMeshes = Vec<(Look, Handle<Mesh>)>;

/// A model's meshes before upload, by colour alone (for the colour-keyed water blends).
type ColourParts = [([u8; 3], Mesh)];

/// The meshes and the kinds of material the landmarks draw with.
type ModelAssets<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<glass::GlassMaterial>>,
    ResMut<'w, Assets<falls::FallsMaterial>>,
    ResMut<'w, Assets<pond::PondMaterial>>,
    ResMut<'w, Assets<surface::SurfaceMaterial>>,
    ResMut<'w, Assets<lamps::LampMaterial>>,
    ResMut<'w, Assets<led_sphere::ScreenMaterial>>,
    ResMut<'w, Assets<fountain::FountainMaterial>>,
    ResMut<'w, Assets<flag::FlagMaterial>>,
    Option<ResMut<'w, Assets<Image>>>,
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
    stained: HashMap<([u8; 3], models::Side), Handle<glass::GlassMaterial>>,
    falls: HashMap<[u8; 3], Handle<falls::FallsMaterial>>,
    pond: HashMap<models::Look, Handle<pond::PondMaterial>>,
    screen: HashMap<[u8; 3], Handle<led_sphere::ScreenMaterial>>,
    /// Emissive gas flare materials, visible day and night without Bevy point lights (R28).
    flare: HashMap<[u8; 3], Handle<StandardMaterial>>,
    /// Textured looks, afloat (with [`AFLOAT_DEPTH_BIAS`]) or not.
    surface: HashMap<(Look, bool), Handle<surface::SurfaceMaterial>>,
    /// The power plants' logo and steam.
    power: power_signs::Looks,
    /// Cached flag materials, by pattern.
    flags: flag::Looks,
    /// Matte looks lit by a landmark's lamps, by the landmark's place in the region's list and
    /// whether they are those of its parts that turn.
    lit: HashMap<(usize, bool, [u8; 3]), Handle<lamps::LampMaterial>>,
}

/// How a landmark's meshes draw, beyond their looks.
#[derive(Copy, Clone, Default)]
struct Dress<'a> {
    /// It stands on water ([`AFLOAT_DEPTH_BIAS`]).
    afloat: bool,
    /// Its place in the region's list and the lamps that light it.
    lit: Option<(usize, &'a [doors::Lamp], Option<models::Dusk>)>,
    /// It turns, and `lit` holds lamps of its own.
    turns: bool,
}

#[derive(Default)]
struct Scene {
    grid: Weak<RegionGrid>,
    shown: Vec<Shown>,
    meshes: HashMap<(usize, Lod), ColourMeshes>,
    materials: Materials,
    eye_parts: HashMap<(Wheel, Lod), Vec<(Motion, ColourMeshes)>>,
    /// The moving parts' meshes, by landmark, mover and tier.
    moving_parts: HashMap<(usize, usize, Lod), Vec<ColourMeshes>>,
    /// The pictures on the landmarks' walls, by landmark and tier.
    paintings: HashMap<(usize, Lod), paintings::Gallery>,
    /// The landmarks' dancing fountains, by landmark and tier.
    fountains: HashMap<(usize, Lod), fountain::Drawn>,
    /// The power plants' logos and steam, by landmark and tier.
    power: HashMap<(usize, Lod), power_signs::Drawn>,
    /// The landmarks' waving flags, by landmark and tier.
    flags: HashMap<(usize, Lod), flag::Drawn>,
    /// Reusable scratch buffers for change-guarded obstacle/room publishing.
    obstacles_scratch: Vec<timefly_core::flight::obstacles::Obstacle>,
    rooms_scratch: Vec<timefly_core::flight::obstacles::Obstacle>,
}

impl Scene {
    /// Takes down what is drawn of the region it was in, and forgets that region.
    fn leave(&mut self, commands: &mut Commands) {
        for e in self.shown.drain(..).filter_map(|x| x.drawn.map(|d| d.1)) {
            commands.entity(e).despawn();
        }
        self.meshes.clear();
        self.moving_parts.clear();
        self.paintings.clear();
        self.fountains.clear();
        self.power.clear();
        self.flags.clear();
        self.materials.lit.clear();
        self.grid = Weak::new();
    }

    /// Lists the landmarks of `scene`'s region, deferring `Lod::Full` meshing until approached
    /// (except open mines, whose underground cavities must exist immediately on entry).
    fn enter(&mut self, scene: &TerrainScene) {
        self.grid = Arc::downgrade(&scene.grid);
        let wind = wind_axis(&scene.grid.spec.frame()).0;
        for placed in landmarks::for_region(&scene.grid.spec) {
            let (base_m, ends) = seat(&scene.grid, &scene.settings, &placed);
            let seat = seat_of(&scene.grid, &scene.settings, &placed, base_m, ends);
            let mut shown = Shown {
                size_m: 2.0 * placed.half.max_element(),
                base_m,
                seat,
                wind: DVec2::new(wind.dot(placed.axis), wind.dot(placed.axis.perp())).as_vec2(),
                rooms: Cavity::default(),
                movers: Vec::new(),
                swings: Vec::new(),
                crew: Vec::new(),
                bathers: Vec::new(),
                ball_grounds: Vec::new(),
                beckoner: None,
                lamps: Vec::new(),
                dusk: None,
                colliders: Arc::default(),
                fitted: false,
                full_loaded: false,
                placed,
                drawn: None,
            };
            if timefly_landmarks::is_open_mine(shown.placed.stage) {
                if let Some(full) = model_of(&shown.placed, Lod::Full, &shown.seat) {
                    shown.populate_full(&full);
                } else {
                    warn!(id = %shown.placed.entry.id, model = %shown.placed.stage.model(), "no generator for this landmark's model");
                    continue;
                }
            }
            self.shown.push(shown);
        }
    }
}

/// How far each landmark's movers ([`moving`]) have opened, 0 closed to 1, by the landmark's place
/// in the region's list and the mover's in the landmark's.
#[derive(Resource, Default)]
struct Openings(HashMap<(usize, usize), f32>);

/// A part of a landmark that opens for the fly, posed each frame by [`animate_moving`].
#[derive(Component, Copy, Clone)]
struct MovingPart {
    mover: moving::Mover,
    part: usize,
    /// Its mover's key in [`Openings`].
    key: (usize, usize),
}

/// A moving part of the London Eye, posed each frame by [`animate_eye`].
#[derive(Component, Copy, Clone)]
struct EyePart(Wheel, Motion);

/// An oscillating pumpjack walking beam, posed each frame by [`animate_pumpjacks`].
#[derive(Component, Copy, Clone)]
struct PumpjackBeam {
    pivot: Vec3,
    phase_offset: f32,
    speed_rad_s: f32,
}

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

impl ParkTreeInstance {
    /// How it is turned about its trunk (rad).
    pub fn yaw(&self) -> f32 {
        let of_turn = (self.seed.wrapping_mul(0x9E37_79B9) >> 8) as f32 / 16_777_216.0;
        of_turn * std::f32::consts::TAU
    }
}

/// Real broadleaf tree placements for a `Lod::Full` park landmark, consumed by
/// `crate::plants::park`.
#[derive(Component, Debug)]
pub struct ParkTrees {
    pub anchor: DVec3,
    pub instances: Vec<ParkTreeInstance>,
}

/// A rock at the water's edge that turtles may sun themselves on, in the space of the entity that
/// draws it.
#[derive(Copy, Clone, Debug)]
pub struct BaskingRock {
    /// The middle of its flat top.
    pub top: Vec3,
    pub half_m: f32,
    /// The way to the open water, along `x` and `z`.
    pub toward: Vec2,
    pub seed: u32,
}

/// The rocks along the shore this entity draws, for `crate::wildlife::basking`.
#[derive(Component, Debug)]
pub struct BaskingRocks(pub Vec<BaskingRock>);

/// The rocks round the dug lakes of a park drawn in full; `None` where there are none.
fn basking_rocks(params: &Params, lod: Lod) -> Option<BaskingRocks> {
    let Params::Park(stage) = params else {
        return None;
    };
    let rocks: Vec<BaskingRock> = pools::dug(stage)
        .filter(|_| lod == Lod::Full)
        .flat_map(|(outline, _)| pools::rocks(outline))
        .map(|rock| BaskingRock {
            top: Vec3::new(rock.at.x, park::rock_top_y(&rock), rock.at.y),
            half_m: rock.half_m,
            toward: rock.toward,
            seed: rock.seed,
        })
        .collect();
    (!rocks.is_empty()).then_some(BaskingRocks(rocks))
}

fn animate_eye(time: Res<Time<Virtual>>, mut moving: Query<(&EyePart, &mut Transform)>) {
    let phase = wheels::phase(time.elapsed_secs_f64());
    for (part, mut transform) in &mut moving {
        let (translation, rotation) = part.0.pose(part.1, phase);
        *transform = Transform::from_translation(translation).with_rotation(rotation);
    }
}

fn animate_pumpjacks(time: Res<Time<Virtual>>, mut beams: Query<(&PumpjackBeam, &mut Transform)>) {
    let t = time.elapsed_secs_f64() as f32;
    for (beam, mut transform) in &mut beams {
        let pitch = 0.28 * (t * beam.speed_rad_s + beam.phase_offset).sin();
        *transform =
            Transform::from_translation(beam.pivot).with_rotation(Quat::from_rotation_z(pitch));
    }
}

fn animate_moving(
    time: Res<Time<Virtual>>,
    openings: Res<Openings>,
    mut parts: Query<(&MovingPart, &mut Transform)>,
) {
    let clock_s = time.elapsed_secs_f64();
    for (p, mut transform) in &mut parts {
        let open = openings.0.get(&p.key).copied().unwrap_or(0.0);
        let (translation, rotation) = p.mover.pose(p.part, open, clock_s);
        let posed = Transform::from_translation(translation).with_rotation(rotation);
        transform.set_if_neq(posed);
    }
}

/// A wheel's moving parts at `lod` with their meshes: the rim, then every cabin sharing one
/// set of meshes.
fn eye_parts(wheel: Wheel, lod: Lod, meshes: &mut Assets<Mesh>) -> Vec<(Motion, ColourMeshes)> {
    let mut cache = |m: models::Model| {
        m.looks()
            .into_iter()
            .map(|(c, mesh)| (c, meshes.add(mesh)))
            .collect::<ColourMeshes>()
    };
    let (rim, cabin) = wheel.moving_parts(lod);
    let mut parts = vec![(Motion::Rim, cache(rim))];
    let capsule = cache(cabin);
    parts.extend(wheel.cabins().map(|motion| (motion, capsule.clone())));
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
    match params {
        Params::Causeway(_) => true,
        Params::Lighthouse(p) => p.style == landmarks::lighthouses::Style::Lightship,
        _ => false,
    }
}

/// Where the materials of each finish are kept: matte, glass, falling water, lakes, surfaces,
/// lamplight, the Sphere's screen.
type Finishes<'a> = (
    &'a mut Assets<StandardMaterial>,
    &'a mut Assets<glass::GlassMaterial>,
    &'a mut Assets<falls::FallsMaterial>,
    &'a mut Assets<pond::PondMaterial>,
    &'a mut Assets<surface::SurfaceMaterial>,
    &'a mut Assets<lamps::LampMaterial>,
    &'a mut Assets<led_sphere::ScreenMaterial>,
);

fn spawn_meshes(
    commands: &mut Commands,
    parent: Entity,
    parts: &ColourMeshes,
    dress: Dress,
    looks: &mut Materials,
    (matte, glass, falls, pond, surface, lamplit, screen): Finishes,
) {
    for (look, mesh) in parts {
        let mut child = commands.spawn((
            Mesh3d(mesh.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
        if let Some((landmark, ..)) = dress.lit {
            child.insert(Lit(landmark));
        }
        let colour = look.colour;
        match (look.finish, dress.lit) {
            (Finish::Matte, Some((landmark, lamps, dusk))) => child.insert(MeshMaterial3d(
                looks
                    .lit
                    .entry((landmark, dress.turns, colour))
                    .or_insert_with(|| lamplit.add(lamps::material(colour, lamps, dusk)))
                    .clone(),
            )),
            (Finish::Matte, _) if dress.afloat => child.insert(MeshMaterial3d(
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
            (Finish::Matte, _) => child.insert(MeshMaterial3d(
                looks
                    .matte
                    .entry(colour)
                    .or_insert_with(|| matte.add(material(colour)))
                    .clone(),
            )),
            (Finish::Glass, _) => child.insert(MeshMaterial3d(
                looks
                    .glass
                    .entry(colour)
                    .or_insert_with(|| glass.add(glass::material(colour)))
                    .clone(),
            )),
            (Finish::Stained(side), _) => child.insert((
                MeshMaterial3d(
                    looks
                        .stained
                        .entry((colour, side))
                        .or_insert_with(|| glass.add(glass::stained(colour, side)))
                        .clone(),
                ),
                NotShadowCaster,
            )),
            (Finish::Falls, _) => child.insert(MeshMaterial3d(
                looks
                    .falls
                    .entry(colour)
                    .or_insert_with(|| falls.add(falls::material(colour)))
                    .clone(),
            )),
            (Finish::Pond | Finish::Pool, _) => child.insert((
                MeshMaterial3d(
                    looks
                        .pond
                        .entry(*look)
                        .or_insert_with(|| {
                            pond.add(if look.finish == Finish::Pool {
                                pond::clear(colour)
                            } else {
                                pond::material(colour)
                            })
                        })
                        .clone(),
                ),
                NotShadowCaster,
            )),
            (Finish::Screen, _) => child.insert(MeshMaterial3d(
                looks
                    .screen
                    .entry(colour)
                    .or_insert_with(|| screen.add(led_sphere::material(colour)))
                    .clone(),
            )),
            (Finish::Flare, _) => child.insert((
                MeshMaterial3d(
                    looks
                        .flare
                        .entry(colour)
                        .or_insert_with(|| {
                            matte.add(StandardMaterial {
                                base_color: Color::srgb_u8(colour[0], colour[1], colour[2]),
                                emissive: LinearRgba::new(14.0, 5.2, 0.9, 1.0),
                                unlit: true,
                                ..default()
                            })
                        })
                        .clone(),
                ),
                NotShadowCaster,
            )),
            (finish, _) => child.insert(MeshMaterial3d(
                looks
                    .surface
                    .entry((*look, dress.afloat))
                    .or_insert_with(|| {
                        let mut material = surface::material(finish, colour);
                        if dress.afloat {
                            material.base.depth_bias = AFLOAT_DEPTH_BIAS;
                        }
                        surface.add(material)
                    })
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
            let ground =
                timefly_core::terrain::drawn_ground_m(&scene.grid, &scene.settings, at.x, at.y, 0);
            let y = ground + t.lift_m;
            ParkTreeInstance {
                offset_m: Vec3::new((at.x - anchor.x) as f32, y, (at.y - anchor.z) as f32),
                height_m: 3.0 + 1.6 * t.crown_r_m,
                seed: t.seed,
            }
        })
        .collect();
    Some(ParkTrees { anchor, instances })
}

/// What the landmarks tell the fly, the camera and their own moving parts.
type Published<'w> = (
    ResMut<'w, LandmarkObstacles>,
    ResMut<'w, LandmarkRooms>,
    ResMut<'w, Underground>,
    ResMut<'w, Openings>,
    ResMut<'w, Lights>,
    ResMut<'w, Beckons>,
    ResMut<'w, AtLandmarks>,
);

/// Where what is drawn apart from a model's parts is kept: its paintings, its fountains, and a
/// power plant's logos and steam.
type Apart<'a> = (
    &'a mut HashMap<(usize, Lod), paintings::Gallery>,
    &'a mut HashMap<(usize, Lod), fountain::Drawn>,
    &'a mut HashMap<(usize, Lod), power_signs::Drawn>,
    &'a mut HashMap<(usize, Lod), flag::Drawn>,
);

/// The materials of what is drawn apart: the paintings' and the fountains'.
type ApartLooks<'a> = (
    &'a mut Assets<lamps::LampMaterial>,
    &'a mut Assets<fountain::FountainMaterial>,
);

fn cache_model_meshes(
    key: (usize, Lod),
    shown: &Shown,
    m: models::Model,
    meshes: &mut Assets<Mesh>,
    (lamplit, water): ApartLooks<'_>,
    (paintings, fountains, power, flags): Apart<'_>,
) -> ColourMeshes {
    let hung = paintings::hang(&m.paintings, &shown.lamps, shown.dusk, meshes, lamplit);
    paintings.insert(key, hung);
    fountains.insert(key, fountain::upload(&m.jets, meshes, water));
    if !m.logos.is_empty() || !m.plumes.is_empty() {
        power.insert(key, power_signs::upload(&m, key.1, shown.wind, meshes));
    }
    if !m.flags.is_empty() {
        flags.insert(key, flag::upload(&m.flags, key.1, shown.wind, meshes));
    }
    // The water's colour bands blend by colour; these sites have no glass.
    let blended = |blend: &dyn Fn(&mut ColourParts)| {
        let mut parts = m.meshes();
        blend(&mut parts);
        parts
            .into_iter()
            .map(|(c, mesh)| (Look::matte(c), mesh))
            .collect()
    };
    let looks = match &shown.placed.stage.params {
        Params::SemucChampey(_) => blended(&semuc::blend_water),
        Params::TerracedWater(t) => blended(&|parts| terraces::blend_water(&t.site, parts)),
        _ => m.looks(),
    };
    looks
        .into_iter()
        .map(|(c, mesh)| (c, meshes.add(mesh)))
        .collect()
}

fn ensure_full(
    index: usize,
    shown: &mut Shown,
    underground: &mut Underground,
    meshes: &mut Assets<Mesh>,
    looks: ApartLooks<'_>,
    cache: &mut HashMap<(usize, Lod), ColourMeshes>,
    apart: Apart<'_>,
) {
    if shown.full_loaded {
        return;
    }
    let Some(full) = model_of(&shown.placed, Lod::Full, &shown.seat) else {
        warn!(id = %shown.placed.entry.id, model = %shown.placed.stage.model(), "no generator for this landmark's model");
        shown.full_loaded = true;
        return;
    };
    shown.populate_full(&full);
    underground.mines.0.extend(shown.rooms.0.iter().cloned());
    let key = (index, Lod::Full);
    cache
        .entry(key)
        .or_insert_with(|| cache_model_meshes(key, shown, full, meshes, looks, apart));
}

fn collect_landmark_obstacles(
    i: usize,
    shown: &Shown,
    elapsed_secs_f64: f64,
    openings: &Openings,
    obstacles_out: &mut Vec<timefly_core::flight::obstacles::Obstacle>,
    rooms_out: &mut Vec<timefly_core::flight::obstacles::Obstacle>,
) {
    let p = &shown.placed;
    obstacles_out.extend(obstacles(p, shown.base_m, &shown.colliders));
    let rooms: Vec<_> = shown.lamps.iter().map(|l| l.room).collect();
    rooms_out.extend(obstacles(p, shown.base_m, &rooms));
    if let Some(wheel) = Wheel::of(&p.stage.params) {
        let pods = wheel.pod_colliders(wheels::phase(elapsed_secs_f64));
        obstacles_out.extend(obstacles(p, shown.base_m, &pods));
    }
    for (k, mover) in shown.movers.iter().enumerate() {
        let open = openings.0.get(&(i, k)).copied().unwrap_or(0.0);
        let boxes = mover.colliders(open);
        obstacles_out.extend(obstacles(p, shown.base_m, &boxes));
    }
}

struct DrawCaches<'a> {
    meshes: &'a mut HashMap<(usize, Lod), ColourMeshes>,
    materials: &'a mut Materials,
    eye_parts: &'a mut HashMap<(Wheel, Lod), Vec<(Motion, ColourMeshes)>>,
    moving_parts: &'a mut HashMap<(usize, usize, Lod), Vec<ColourMeshes>>,
    apart: Apart<'a>,
}

fn spawn_drawn_landmark(
    commands: &mut Commands,
    i: usize,
    shown: &Shown,
    lod: Lod,
    scene: Option<&TerrainScene>,
    caches: &mut DrawCaches<'_>,
    assets: &mut ModelAssets<'_>,
) -> Entity {
    let (meshes, materials, glass, falls, pond, surface, lamplit, screen, water, flag_mats, images) =
        assets;
    let p = &shown.placed;
    let parts = caches.meshes.entry((i, lod)).or_insert_with(|| {
        model_of(p, lod, &shown.seat)
            .map(|m| {
                let (pictures, jets, power, flags) = &mut caches.apart;
                let apart = (&mut **pictures, &mut **jets, &mut **power, &mut **flags);
                cache_model_meshes(
                    (i, lod),
                    shown,
                    m,
                    meshes,
                    (&mut **lamplit, &mut **water),
                    apart,
                )
            })
            .unwrap_or_default()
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
        && let Some(surface) = landscapes::PaddySurface::at_site(p, &shown.seat, shown.base_m)
    {
        commands.entity(e).insert(PaddySurface(surface));
    }
    if lod == Lod::Full
        && let Params::Park(park_params) = &p.stage.params
        && let Some(v) = scene
        && let Some(trees) = park_trees_of(v, p, park_params)
    {
        commands.entity(e).insert(trees);
    }
    if let Some(rocks) = basking_rocks(&p.stage.params, lod) {
        commands.entity(e).insert(rocks);
    }
    spawn_meshes(
        commands,
        e,
        parts,
        Dress {
            afloat: afloat(&p.stage.params),
            lit: (lod != Lod::Far && !shown.lamps.is_empty()).then_some((
                i,
                &shown.lamps[..],
                shown.dusk,
            )),
            turns: false,
        },
        caches.materials,
        (materials, glass, falls, pond, surface, lamplit, screen),
    );
    paintings::spawn(commands, e, i, caches.apart.0.get(&(i, lod)));
    if lod != Lod::Far && !shown.swings.is_empty() {
        commands.entity(e).insert(Swings(shown.swings.clone()));
    }
    if lod != Lod::Far && !shown.crew.is_empty() {
        commands.entity(e).insert(Crew(shown.crew.clone()));
    }
    if lod != Lod::Far
        && !shown.bathers.is_empty()
        && let Some(v) = scene
    {
        let bathers = Bathers::at(&v.grid, p.centre, &shown.bathers);
        commands.entity(e).insert(bathers);
    }
    if lod != Lod::Far && !shown.ball_grounds.is_empty() {
        commands
            .entity(e)
            .insert(BallGrounds(shown.ball_grounds.clone()));
    }
    fountain::spawn(commands, e, caches.apart.1.get(&(i, lod)));
    power_signs::spawn(
        commands,
        e,
        caches.apart.2.get(&(i, lod)),
        &mut caches.materials.power,
        materials,
        images.as_deref_mut(),
    );
    flag::spawn(
        commands,
        e,
        caches.apart.3.get(&(i, lod)),
        &mut caches.materials.flags,
        flag_mats,
        images.as_deref_mut(),
    );
    if let Some(wheel) = Wheel::of(&p.stage.params) {
        let moving = caches
            .eye_parts
            .entry((wheel, lod))
            .or_insert_with(|| eye_parts(wheel, lod, meshes));
        for (motion, parts) in moving.iter() {
            let piece = commands
                .spawn((
                    EyePart(wheel, *motion),
                    Transform::default(),
                    Visibility::default(),
                    ChildOf(e),
                ))
                .id();
            spawn_meshes(
                commands,
                piece,
                parts,
                Dress::default(),
                caches.materials,
                (materials, glass, falls, pond, surface, lamplit, screen),
            );
        }
    }
    if let Params::OilRig(rig) = &p.stage.params
        && let Some((pivot, beam)) = oil_rigs::pumpjack_motion_part(rig, &shown.seat, lod)
    {
        let beam_parts: ColourMeshes = beam
            .looks()
            .into_iter()
            .map(|(look, mesh)| (look, meshes.add(mesh)))
            .collect();
        let speed_rad_s = 1.05 + (rig.seed % 40) as f32 * 0.01;
        let phase_offset = (rig.seed % 628) as f32 * 0.01;
        let piece = commands
            .spawn((
                PumpjackBeam {
                    pivot,
                    phase_offset,
                    speed_rad_s,
                },
                Transform::from_translation(pivot),
                Visibility::default(),
                ChildOf(e),
            ))
            .id();
        spawn_meshes(
            commands,
            piece,
            &beam_parts,
            Dress::default(),
            caches.materials,
            (materials, glass, falls, pond, surface, lamplit, screen),
        );
    }
    for (k, mover) in shown.movers.iter().enumerate() {
        let parts = caches.moving_parts.entry((i, k, lod)).or_insert_with(|| {
            mover
                .parts(lod)
                .into_iter()
                .map(|m| {
                    m.looks()
                        .into_iter()
                        .map(|(c, mesh)| (c, meshes.add(mesh)))
                        .collect()
                })
                .collect()
        });
        for (part, &mesh) in mover.draws(lod, parts.len()).iter().enumerate() {
            let piece = commands
                .spawn((
                    MovingPart {
                        mover: *mover,
                        part,
                        key: (i, k),
                    },
                    Transform::default(),
                    Visibility::default(),
                    ChildOf(e),
                ))
                .id();
            spawn_meshes(
                commands,
                piece,
                &parts[mesh],
                Dress {
                    afloat: false,
                    lit: mover.lamps().map(|lamps| (i, lamps, None)),
                    turns: true,
                },
                caches.materials,
                (materials, glass, falls, pond, surface, lamplit, screen),
            );
        }
    }
    e
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    mut assets: ModelAssets,
    mut state: Local<Scene>,
    (
        mut obstacles_out,
        mut rooms_out,
        mut underground,
        mut openings,
        mut lights,
        mut beckons,
        mut visits,
    ): Published,
    time: Res<Time<Virtual>>,
    lod_scale: Option<Res<ModelLodScale>>,
) {
    let scale = f64::from(lod_scale.as_deref().map_or(1.0, ModelLodScale::scale));
    let fly = fly.spot();
    visits.0.clear();
    let s = &mut *state;
    let current = scene.as_ref().map(|v| Arc::downgrade(&v.grid));
    if current.as_ref().is_none_or(|g| !s.grid.ptr_eq(g)) {
        s.leave(&mut commands);
        openings.0.clear();
        lights.0.clear();
        beckons.0.clear();
        underground.mines.0.clear();
        if let Some(v) = scene.as_deref() {
            s.enter(v);
            let rooms = s.shown.iter().flat_map(|x| &x.rooms.0);
            underground.mines.0.extend(rooms.cloned());
        }
    }
    s.obstacles_scratch.clear();
    s.rooms_scratch.clear();
    let Some(fly) = fly else {
        if !obstacles_out.0.is_empty() {
            obstacles_out.0.clear();
        }
        if !rooms_out.0.is_empty() {
            rooms_out.0.clear();
        }
        return;
    };
    let eye = fly.pos_m.xz();
    let mut bg_full_budget = 1u32;
    let mut fit_budget = 1u32;
    for (i, shown) in s.shown.iter_mut().enumerate() {
        // A mine reaches far from its mouth, which is all its footprint covers.
        let d = if shown.rooms.contains(fly.pos_m) {
            0.0
        } else {
            (shown.placed.centre - eye).length() - shown.placed.half.length()
        };
        let want = models::lod_at_scaled(d.max(0.0), shown.size_m, scale);
        if !shown.full_loaded {
            let urgent = d < COLLIDER_RANGE_M || want == Some(Lod::Full);
            let preload = !urgent && d < 2.0 * COLLIDER_RANGE_M && bg_full_budget > 0;
            if urgent || preload {
                if preload {
                    bg_full_budget -= 1;
                }
                ensure_full(
                    i,
                    shown,
                    &mut underground,
                    &mut assets.0,
                    (&mut *assets.6, &mut *assets.8),
                    &mut s.meshes,
                    (
                        &mut s.paintings,
                        &mut s.fountains,
                        &mut s.power,
                        &mut s.flags,
                    ),
                );
            }
        }
        if !shown.fitted && d < 2.0 * COLLIDER_RANGE_M && shown.full_loaded && fit_budget > 0 {
            fit_budget -= 1;
            shown.fitted = true;
            if let Some(solid) = solid_model_of(&shown.placed, &shown.seat) {
                shown.colliders = Arc::new(solid.colliders);
            }
        }
        let p = &shown.placed;
        if shown.drawn.map(|x| x.0) != want {
            if let Some((_, e)) = shown.drawn.take() {
                commands.entity(e).despawn();
            }
            if let Some(lod) = want {
                let mut caches = DrawCaches {
                    meshes: &mut s.meshes,
                    materials: &mut s.materials,
                    eye_parts: &mut s.eye_parts,
                    moving_parts: &mut s.moving_parts,
                    apart: (
                        &mut s.paintings,
                        &mut s.fountains,
                        &mut s.power,
                        &mut s.flags,
                    ),
                };
                let e = spawn_drawn_landmark(
                    &mut commands,
                    i,
                    shown,
                    lod,
                    scene.as_deref(),
                    &mut caches,
                    &mut assets,
                );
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
        shown.welcome(
            i,
            fly.pos_m,
            time.delta_secs(),
            (&mut openings, &mut lights, &mut beckons, &mut visits),
        );
        if d < COLLIDER_RANGE_M {
            collect_landmark_obstacles(
                i,
                shown,
                time.elapsed_secs_f64(),
                &openings,
                &mut s.obstacles_scratch,
                &mut s.rooms_scratch,
            );
        }
    }
    if obstacles_out.0 != s.obstacles_scratch {
        obstacles_out.0.clone_from(&s.obstacles_scratch);
    }
    if rooms_out.0 != s.rooms_scratch {
        rooms_out.0.clone_from(&s.rooms_scratch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod giza;
    mod mine;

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
    use crate::terrain::testkit::{region, scene_app};
    use bevy::math::DVec2;

    /// A headless app in a flat region round `id`'s anchor, with the landmark systems; the
    /// landmark as placed there.
    fn app_round(id: &str, lat: f64, lon: f64, ground_m: f32) -> (App, Placed) {
        app_in(&region(lat, lon, 2026, move |_, _| ground_m), id)
    }

    /// [`app_round`] in `grid`.
    fn app_in(grid: &Arc<RegionGrid>, id: &str) -> (App, Placed) {
        let mut app = scene_app(grid);
        app.init_asset::<glass::GlassMaterial>()
            .init_asset::<falls::FallsMaterial>()
            .init_asset::<pond::PondMaterial>()
            .init_asset::<led_sphere::ScreenMaterial>()
            .init_asset::<fountain::FountainMaterial>()
            .init_asset::<flag::FlagMaterial>()
            .init_asset::<surface::SurfaceMaterial>()
            .init_resource::<LandmarkObstacles>()
            .init_resource::<LandmarkRooms>()
            .init_resource::<Underground>()
            .init_asset::<lamps::LampMaterial>()
            .init_resource::<Openings>()
            .init_resource::<Lights>()
            .init_resource::<Beckons>()
            .init_resource::<AtLandmarks>()
            .init_asset::<eyes::EyeMaterial>()
            .add_systems(
                Update,
                (
                    sync,
                    animate_eye,
                    animate_pumpjacks,
                    animate_moving,
                    animate_lights,
                    eyes::sync,
                )
                    .chain(),
            );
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

    /// SkyDome's roof stands closed for a far fly, opens for one that comes near, and lets it
    /// down to the field; then closes behind it.
    #[test]
    fn skydomes_roof_opens_for_the_fly() {
        let (mut app, dome) = app_round("toronto-skydome", 43.6415399, -79.3891486, 80.0);
        app.init_resource::<FlyState>();
        let (x, z) = (dome.centre.x, dome.centre.y);
        let opening = |app: &App| {
            let openings = &app.world().resource::<Openings>().0;
            openings.values().copied().sum::<f32>()
        };
        fly_to(&mut app, x + 2_000.0, 300.0, z);
        assert_eq!(opening(&app), 0.0);
        let boxes_over_the_field = |app: &App| {
            app.world()
                .resource::<LandmarkObstacles>()
                .0
                .iter()
                .filter(|o| o.ground_distance_m(DVec2::new(x + 7.0, z + 5.0)) == 0.0)
                .count()
        };
        fly_to(&mut app, x, 300.0, z);
        assert!(boxes_over_the_field(&app) > 0, "closed, it stops the fly");
        let tick = std::time::Duration::from_millis(100);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(tick));
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(opening(&app), 1.0);
        assert_eq!(boxes_over_the_field(&app), 0, "open, the way down is clear");
        // Other landmarks near by have moving parts of their own (the MuchMusic truck's wheels).
        let turned = app
            .world_mut()
            .query::<(&MovingPart, &Transform)>()
            .iter(app.world())
            .filter(|(p, _)| matches!(p.mover.kind, moving::Kind::Roof(_)))
            .filter(|(_, t)| **t != Transform::default())
            .count();
        assert_eq!(turned, 3, "one panel stands still");
    }

    /// A stadium's ball field is where its model has it, near by and not from far away.
    #[test]
    fn a_stadiums_ball_field_is_open() {
        let (mut app, stadium) = app_round("stadium-citi-field", 40.75704, -73.84578, 4.0);
        app.init_resource::<FlyState>();
        let DVec2 { x, y: z } = stadium.centre;
        fly_to(&mut app, x + 200.0, 150.0, z);
        let world = app.world_mut();
        let mut open = world.query::<(&BallGrounds, &Transform)>();
        let (grounds, at) = open.single(world).expect("one stadium");
        let [ground] = grounds.0[..] else {
            panic!("{:?}", grounds.0)
        };
        let place = at.mul_transform(ground.place());
        // Home plate, and the way from there to centre field, in the region.
        let home = ground.home - stadium.centre;
        assert!((home.length() - 48.0).abs() < 5.0, "{home}");
        let off = place.translation.xz().as_dvec2() - home;
        assert!(off.length() < 0.05, "{off}");
        let turned = place.rotation * Vec3::X;
        let ahead = Quat::from_rotation_y(ground.yaw) * Vec3::X;
        assert!(turned.distance(ahead) < 1e-3, "{turned} {ahead}");
        fly_to(&mut app, x + 6_000.0, 150.0, z);
        let world = app.world_mut();
        assert!(world.query::<&BallGrounds>().single(world).is_err());
    }

    /// Grand Central stands shut and dark for a far fly; for one before its street doors, the
    /// lamps come on and the doors stop blocking the way in; both go back once it has left.
    #[test]
    fn grand_centrals_doors_open_and_its_lamps_light_for_the_fly() {
        let (mut app, station) = app_round("grand-central", 40.7528, -73.9772, 15.0);
        app.init_resource::<FlyState>();
        let tick = std::time::Duration::from_millis(100);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(tick));
        let full = model_of(&station, Lod::Full, &Seat::default()).expect("a model");
        let door = full.doors[1];
        let base_m = {
            fly_to(
                &mut app,
                station.centre.x + 2_000.0,
                300.0,
                station.centre.y,
            );
            let drawn = named(&mut app, "landmark grand-central")[0];
            let anchor = app.world().get::<ScatterAnchor>(drawn).unwrap().local_m;
            anchor.y + curvature_drop_m(2_000.0)
        };
        // Before the door, `out_m` from it, and in the doorway, both at head height.
        let at = |out_m: f32| {
            let p = door.at - door.inward * out_m;
            let g = station.point(f64::from(p.x), f64::from(p.y));
            DVec3::new(g.x, base_m + 3.0, g.y)
        };
        let settle = |app: &mut App, p: DVec3| {
            for _ in 0..40 {
                fly_to(app, p.x, p.y, p.z);
            }
        };
        let tags = |app: &mut App| {
            let drawn = named(app, "landmark grand-central")[0];
            let mut lit = app.world_mut().query::<(&ChildOf, &bevy::mesh::MeshTag)>();
            let mut tags: Vec<u32> = lit
                .iter(app.world())
                .filter(|(of, _)| of.parent() == drawn)
                .map(|(_, t)| t.value)
                .collect();
            tags.sort_unstable();
            tags.dedup();
            tags
        };
        // Whether a box stands across the doorway's middle.
        let shut = |app: &App| {
            let p = at(0.0);
            app.world()
                .resource::<LandmarkObstacles>()
                .0
                .iter()
                .any(|o| {
                    let timefly_core::flight::obstacles::Obstacle::OrientedBox {
                        centre_m,
                        half_m,
                        yaw,
                    } = o
                    else {
                        return false;
                    };
                    let d = (p - *centre_m).as_vec3();
                    let local = Quat::from_rotation_y(-*yaw) * d;
                    (local.abs() - half_m).max_element() < 0.05
                })
        };
        let far = at(300.0);
        settle(&mut app, far);
        let eye = |app: &App| {
            let from = |b: &Beckon| (b.at.xz() - station.centre).length();
            let eyes = app.world().resource::<Beckons>().0.values().copied();
            eyes.min_by(|a, b| from(a).total_cmp(&from(b)))
        };
        let beckons = eye(&app).expect("an eye before the station");
        assert_eq!((beckons.shows, beckons.arrow), (1.0, 1.0));
        assert!(!named(&mut app, "beckoning eye").is_empty());
        assert_eq!(tags(&mut app), [0], "dark from afar");
        assert!(shut(&app), "shut from afar");
        settle(&mut app, at(30.0));
        assert_eq!(tags(&mut app), [255], "lit for a near fly");
        assert!(!shut(&app), "open for a near fly");
        assert_eq!(eye(&app).unwrap().shows, 0.0, "the eye has done its work");
        // Its lit rooms tell the fly where it is indoors.
        let indoors = |app: &App, p: DVec3| {
            let rooms = app.world().resource::<LandmarkRooms>();
            rooms.0.iter().any(|room| room.holds(p, 0.0))
        };
        assert!(indoors(&app, at(-6.0)) && !indoors(&app, at(30.0)));
        settle(&mut app, far);
        assert_eq!(tags(&mut app), [0], "dark again");
        assert!(shut(&app), "shut again");
    }

    #[test]
    fn the_difference_engine_at_albany_works_on_by_lamplight() {
        let grid = region(42.667_392_7, -73.756_065_1, 1857, |_, _| 60.0);
        let (mut app, dudley) = app_in(&grid, "albany-dudley-observatory");
        app.init_resource::<FlyState>();
        let tick = std::time::Duration::from_millis(100);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(tick));
        // Every turning piece the engine is made of, with how it lies.
        let engine = |app: &mut App| -> HashMap<Entity, Transform> {
            app.world_mut()
                .query::<(Entity, &MovingPart, &Transform)>()
                .iter(app.world())
                .filter(|(_, p, _)| p.mover.lamps().is_some())
                .map(|(e, _, t)| (e, *t))
                .collect()
        };
        let near = |app: &mut App| {
            fly_to(app, dudley.centre.x, 70.0, dudley.centre.y + 30.0);
        };
        near(&mut app);
        let before = engine(&mut app);
        assert!(before.len() > 60, "{} pieces", before.len());
        for _ in 0..5 {
            near(&mut app);
        }
        let after = engine(&mut app);
        let turned = after.iter().filter(|(e, t)| before[*e] != **t).count();
        assert!(turned > 0, "its flywheel turns, at the least");
        // The lamp over its table lights the wheels too, so each piece has lamplit meshes.
        let mut lit = app
            .world_mut()
            .query::<(&ChildOf, &MeshMaterial3d<lamps::LampMaterial>)>();
        let lit: std::collections::HashSet<Entity> =
            lit.iter(app.world()).map(|(of, _)| of.parent()).collect();
        assert!(after.keys().all(|e| lit.contains(e)));
    }

    #[test]
    fn a_mine_with_no_way_in_has_a_spade_and_no_arrow_until_the_fly_is_there() {
        let (mut app, hole) = app_round("kimberley-big-hole", -28.739095, 24.75849, 1219.5);
        app.init_resource::<FlyState>();
        let mut spade = |off_m: f64, up_m: f64| {
            let x = hole.centre.x + off_m;
            fly_to(&mut app, x, 1219.5 + up_m, hole.centre.y);
            let all = &app.world().resource::<Beckons>().0;
            let near = |b: &&Beckon| b.at.xz().distance(hole.centre) < 1.0;
            *all.values().find(near).expect("a spade over the hole")
        };
        let far = spade(2_000.0, 300.0);
        assert_eq!(
            (far.sign, far.shows, far.arrow),
            (beckon::Sign::Spade, 1.0, 0.0)
        );
        assert!(far.at.y > 1219.5, "over the rim, not down in the water");
        assert_eq!(spade(400.0, 60.0).arrow, 0.0);
        assert_eq!(spade(0.0, 30.0).shows, 0.0);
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

    #[test]
    fn sync_draws_fort_mchenrys_waving_flag() {
        let (mut app, fort) = app_round("baltimore-fort-mchenry", 39.2632, -76.5799, 10.0);
        app.init_resource::<FlyState>();
        fly_to(&mut app, fort.centre.x, 40.0, fort.centre.y);
        let drawn = named(&mut app, "landmark baltimore-fort-mchenry");
        assert_eq!(drawn.len(), 1);
        let flag_meshes = app
            .world_mut()
            .query::<(&ChildOf, &MeshMaterial3d<flag::FlagMaterial>)>()
            .iter(app.world())
            .filter(|(c, _)| c.parent() == drawn[0])
            .count();
        assert_eq!(flag_meshes, 1);
    }
}
