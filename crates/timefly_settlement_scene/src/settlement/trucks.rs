//! Eighteen-wheelers with shipping containers on the highways about the fly at the Present, and
//! among them, where cities have them, the cars that drive themselves
//! ([`timefly_core::transport::trucks`]): gathers the highways that the settlement tiles draw,
//! and puts the trucks where the core's motion says.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::transport::buses::cars::{Car, robotaxis_at};
use timefly_core::transport::buses::kinds::{Kind, Mix};
use timefly_core::transport::trucks::drive::{Fleet, Pose, REACH_M, Truck, Vehicle, World};
use timefly_core::transport::trucks::liveries;
use timefly_core::transport::trucks::{Manners, Network, Stretch, Tractor};
use timefly_settlement::buses;
use timefly_settlement::trucks::{manners, solid};

use super::tiles::SettlementTiles;
use crate::application::flight::FlyEye;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::{Body, Bounds, TrackOrigin};
use crate::scene::{RegionCamera, TERRAIN_LAYER};
use crate::spotting::Spottable;
use crate::terrain::TerrainScene;

mod lettering;
pub(super) mod look;

use look::{Look, Looks, Painted};

/// The highways of the tiles that reach within this distance (m) of the fly are joined, and
/// looked through for new ones this often (s).
const ROADS_M: f64 = 7_000.0;
const LOOK_EVERY_S: f64 = 0.5;
/// The most trucks at once.
const MOST: usize = if cfg!(target_arch = "wasm32") { 20 } else { 48 };
/// And the most cars.
const MOST_CARS: usize = if cfg!(target_arch = "wasm32") { 8 } else { 18 };
/// How many trucks are heard at once, the nearest: the other sounds need room too.
const HEARD: usize = 3;
/// Trucks fade out over the last of the way (m), and their small parts nearer by.
const FADE_M: f32 = 300.0;
pub(super) const SMALL_PARTS_M: f32 = 700.0;
/// How far off (m) a car is drawn.
const CAR_M: f32 = 1_600.0;
/// Within this distance (m) a truck counts as seen wherever the camera looks, and beyond it if
/// it is less than so far (as a cosine) from the middle of the view.
const BESIDE_M: f64 = 60.0;
const IN_VIEW: f64 = 0.45;

/// A tile's highways, and the tile's key.
type Roads = ((i64, i64), Arc<Vec<Stretch>>);

/// The trucks on the road.
#[derive(Resource, Default)]
pub struct Trucks {
    land: Option<Land>,
}

/// The trucks of the region shown.
struct Land {
    grid: Weak<RegionGrid>,
    roads: Vec<Roads>,
    net: Network,
    manners: Manners,
    /// The cars about the fly.
    cars: Mix,
    fleet: Fleet,
    drawn: HashMap<u32, Drawn>,
    /// How long (s) until the highways are looked through again.
    wait: f64,
}

/// One truck's or car's entities. It is placed about a point near where it came on, for precision.
struct Drawn {
    root: Entity,
    tractor: Entity,
    /// None behind a car.
    trailer: Option<Entity>,
    origin: DVec3,
}

impl Trucks {
    /// Each truck's number, its container's livery, and where its trailer is.
    pub fn poses(&self) -> impl Iterator<Item = (u32, usize, Pose)> + Clone {
        let trucks = self.land.iter().flat_map(|l| l.fleet.of(false));
        trucks.map(|t| (t.id, liveries::of(t.id), t.rig().trailer))
    }

    /// Each car's number, and where its middle is.
    pub fn cars(&self) -> impl Iterator<Item = (u32, Pose)> + Clone {
        let cars = self.land.iter().flat_map(|l| l.fleet.of(true));
        cars.map(|c| (c.id, middle(c)))
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.land.take().into_iter().flat_map(|l| l.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// The highways of the tiles shown near `eye`, in the tiles' order.
fn roads(tiles: &SettlementTiles, eye: DVec2) -> Vec<Roads> {
    let mut found: Vec<Roads> = tiles
        .shown
        .iter()
        .filter(|(_, tile)| !tile.layout.survey.highways.is_empty())
        .filter(|(key, _)| {
            let rect = key.rect();
            let low = DVec2::from(rect.min_m);
            eye.clamp(low, low + rect.size_m).distance(eye) < ROADS_M
        })
        .map(|(key, tile)| ((key.ix, key.iz), tile.layout.survey.highways.clone()))
        .collect();
    found.sort_by_key(|(key, _)| *key);
    found
}

fn same(a: &[Roads], b: &[Roads]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|((k, a), (j, b))| k == j && Arc::ptr_eq(a, b))
}

/// Where a car's middle is.
fn middle(car: &Truck) -> Pose {
    let (pose, shape) = (car.rig().tractor, car.vehicle.shape());
    Pose {
        at: pose.at + pose.ahead * (shape.overhang - shape.length / 2.0),
        ..pose
    }
}

/// Which of `n` paints the truck of number `id` has: each once before any comes again, and every
/// company gets them all.
fn paint(id: u32, n: usize) -> usize {
    (id as usize + id as usize / n) % n
}

/// Where a part's entity goes: its origin on the road, its nose along it.
fn placed(pose: Pose, origin: DVec3) -> Transform {
    let [ahead, right] = [pose.ahead, pose.right].map(|v| v.as_vec3());
    let turn = Mat3::from_cols(ahead, right.cross(ahead), right);
    Transform::from_translation((pose.at - origin).as_vec3())
        .with_rotation(Quat::from_mat3(&turn).normalize())
}

/// A truck's engine: lower than a bus's, rising as it goes. A car's is electric, and hardly
/// heard.
fn engine(vehicle: Vehicle, speed: f64) -> Voice {
    if let Vehicle::Car(_) = vehicle {
        return super::buses::electric(speed);
    }
    Voice::pitched(Cue::DieselTrain, 0.9 + 0.016 * speed as f32).at(-6.0)
}

/// Drives the trucks about the fly at the Present.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn drive(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    fly: FlyEye,
    camera: Query<&GlobalTransform, With<RegionCamera>>,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    (mut trucks, mut looks): (ResMut<Trucks>, ResMut<Looks>),
) {
    let today =
        |scene: &Res<TerrainScene>| scene.grid.spec.snapshot.year() == CalendarYear::PRESENT;
    let Some((scene, fly)) = scene.filter(today).zip(fly.spot()) else {
        if trucks.land.is_some() {
            trucks.clear(&mut commands);
        }
        return;
    };
    let grid = Arc::downgrade(&scene.grid);
    if trucks.land.as_ref().is_some_and(|l| !l.grid.ptr_eq(&grid)) {
        trucks.clear(&mut commands);
    }
    let land = trucks.land.get_or_insert_with(|| {
        let at = scene.grid.spec.frame();
        let at = render_to_geo(at.local_to_dir(fly.pos_m.x, fly.pos_m.z));
        Land {
            grid,
            roads: Vec::new(),
            net: Network::default(),
            manners: manners(at, YearCe(f64::from(CalendarYear::PRESENT.get()))),
            cars: &[],
            fleet: Fleet::new(time.elapsed().as_millis() as u64),
            drawn: HashMap::new(),
            wait: 0.0,
        }
    });
    let ahead = camera.iter().next().map(|c| c.forward().as_dvec3());
    if land.look(time.delta_secs_f64(), fly.pos_m, &tiles) {
        let frame = scene.grid.spec.frame();
        let at = render_to_geo(frame.local_to_dir(fly.pos_m.x, fly.pos_m.z));
        let (lat, lon) = geo_to_latlon(at);
        land.cars = robotaxis_at(lat, lon, CalendarYear::PRESENT);
    }
    land.step(time.delta_secs_f64(), fly.pos_m, ahead);
    if land.fleet.trucks.is_empty() && land.drawn.is_empty() {
        return;
    }
    let mut shop = Shop {
        looks: &mut looks,
        meshes: &mut meshes,
        materials: &mut materials,
        images: &mut images,
    };
    land.draw(&mut commands, &mut shop, fly.pos_m);
}

/// What new trucks and cars are made with.
struct Shop<'a> {
    looks: &'a mut Looks,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
    images: &'a mut Assets<Image>,
}

impl Land {
    /// Looks through the highways of the tiles now and then, `dt` seconds after the last call.
    /// Returns whether it did.
    fn look(&mut self, dt: f64, eye: DVec3, tiles: &SettlementTiles) -> bool {
        self.wait -= dt;
        if self.wait > 0.0 {
            return false;
        }
        self.wait = LOOK_EVERY_S;
        let roads = roads(tiles, eye.xz());
        if !same(&roads, &self.roads) {
            self.net = Network::new(roads.iter().cloned());
            self.roads = roads;
            self.fleet.roads_changed();
        }
        true
    }

    /// Lets `dt` seconds pass, with the eye at `eye` and the camera facing along `looks`.
    fn step(&mut self, dt: f64, eye: DVec3, looks: Option<DVec3>) {
        if self.net.is_empty() && self.fleet.trucks.is_empty() {
            return;
        }
        let seen = |at: DVec3| {
            let (way, far) = (at - eye).normalize_and_length();
            far < BESIDE_M || far < REACH_M && looks.is_none_or(|l| l.dot(way) > IN_VIEW)
        };
        let world = World {
            net: &self.net,
            manners: self.manners,
            most: MOST,
            cars: self.cars,
            most_cars: MOST_CARS,
            seen: &seen,
        };
        self.fleet.step(dt, eye, &world);
    }

    /// Puts each truck's entities where it is, and takes away those of the trucks gone.
    fn draw(&mut self, commands: &mut Commands, shop: &mut Shop, eye: DVec3) {
        let trucks = &self.fleet.trucks;
        self.drawn.retain(|id, drawn| {
            let keep = trucks.iter().any(|t| t.id == *id);
            if !keep {
                commands.entity(drawn.root).try_despawn();
            }
            keep
        });
        let mut near: Vec<(&Truck, f64)> = trucks
            .iter()
            .map(|t| (t, t.rig().tractor.at.distance_squared(eye)))
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (rank, (truck, _)) in near.into_iter().enumerate() {
            let rig = truck.rig();
            let drawn = self
                .drawn
                .entry(truck.id)
                .or_insert_with(|| match truck.vehicle {
                    Vehicle::Truck(tractor) => {
                        let Shop {
                            looks,
                            meshes,
                            materials,
                            images,
                        } = &mut *shop;
                        let look = looks.get(meshes, materials, images);
                        spawn(commands, look, (truck.id, tractor), rig.trailer.at)
                    }
                    Vehicle::Car(car) => spawn_car(commands, shop, car, rig.tractor.at),
                });
            let mut root = commands.entity(drawn.root);
            if rank < HEARD {
                root.insert(SoundLoop {
                    voice: engine(truck.vehicle, truck.speed()),
                    at_m: rig.tractor.at + DVec3::Y * 1.5,
                });
            } else {
                root.remove::<SoundLoop>();
            }
            let front = if truck.vehicle.is_car() {
                middle(truck)
            } else {
                rig.tractor
            };
            let behind = drawn.trailer.map(|t| (t, rig.trailer));
            for (part, pose) in [(drawn.tractor, front)].into_iter().chain(behind) {
                commands.entity(part).insert(placed(pose, drawn.origin));
            }
        }
    }
}

/// Drawn out to `range` metres.
pub(super) fn drawn_to(range: f32) -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: range - FADE_M.min(range * 0.2)..range,
        use_aabb: false,
    }
}

/// The entity that all of a truck's or car's hang from, and the point it stands at.
fn root(commands: &mut Commands, at: DVec3) -> (Entity, DVec3) {
    // At sea level, from which the solid boxes count their heights (`TrackOrigin`).
    let origin = at.with_y(0.);
    let place = (Transform::default(), Visibility::Inherited);
    let root = commands.spawn((ScatterAnchor { local_m: origin }, place));
    (root.id(), origin)
}

/// A part that is steered, with what a fly bumps into.
fn steered(root: Entity, origin: DVec3, solid: [(Vec3, Vec3); 1]) -> impl Bundle {
    let bounds = solid.map(|(centre, half)| Bounds { centre, half });
    (
        ChildOf(root),
        Transform::default(),
        Visibility::Inherited,
        TrackOrigin(origin.xz()),
        Body {
            parts: bounds.into(),
            occupant: None,
            previous: None,
        },
    )
}

fn spawn_car(commands: &mut Commands, shop: &mut Shop, car: Car, at: DVec3) -> Drawn {
    let kind = Kind::Car(car);
    let (root, origin) = root(commands, at);
    let length = kind.build().length_m as f32;
    let body = (
        steered(root, origin, buses::solid(kind)),
        Spottable::new(Find::bus(kind), length),
    );
    let body = commands.spawn(body).id();
    let look = shop.looks.car(car, shop.meshes, shop.materials);
    let turning = look.lidar.as_ref().map(|(parts, at)| {
        let place = (Transform::from_translation(*at), Visibility::Inherited);
        let turning = commands.spawn((ChildOf(body), place, super::buses::Spins));
        (turning.id(), parts)
    });
    for (parent, parts) in [(body, &look.parts)].into_iter().chain(turning) {
        for (mesh, material) in parts {
            commands.spawn((
                ChildOf(parent),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                drawn_to(CAR_M),
            ));
        }
    }
    Drawn {
        root,
        tractor: body,
        trailer: None,
        origin,
    }
}

fn spawn(
    commands: &mut Commands,
    look: &Look,
    (id, tractor_kind): (u32, Tractor),
    at: DVec3,
) -> Drawn {
    let (root, origin) = root(commands, at);
    let kind = look.kind(tractor_kind);
    let painted = &look.paints[paint(id, look.paints.len())];
    let livery = &look.containers[liveries::of(id)];
    let whole = |mesh: &Handle<Mesh>, material: &Handle<_>| (mesh.clone(), material.clone(), false);
    let cab = whole(&kind.paint, painted);
    let load = whole(livery, &look.lettered);
    let mut part = |parts: &[Painted], own: Painted, solid: [(Vec3, Vec3); 1]| {
        let body = commands.spawn(steered(root, origin, solid)).id();
        for (mesh, material, small) in parts.iter().chain([&own]) {
            let range = if *small {
                SMALL_PARTS_M
            } else {
                REACH_M as f32
            };
            commands.spawn((
                ChildOf(body),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                drawn_to(range),
            ));
        }
        body
    };
    let [cab_box, load_box] = solid(tractor_kind);
    let tractor = part(&kind.tractor, cab, cab_box);
    let trailer = part(&kind.trailer, load, load_box);
    let length = tractor_kind.shape().length as f32;
    commands
        .entity(trailer)
        .insert(Spottable::new(Find::container_truck(), length));
    Drawn {
        root,
        tractor,
        trailer: Some(trailer),
        origin,
    }
}

#[cfg(test)]
#[path = "tests/trucks.rs"]
mod tests;
