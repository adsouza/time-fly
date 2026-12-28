//! London's buses at the Present, driving the streets about the fly
//! ([`timefly_core::transport::buses`]): puts them where the core's motion says, on the roads the
//! settlement tiles draw. The traffic lights they change are drawn with the rest of the street
//! detail ([`super::street_detail`]).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Weak;

use bevy::camera::visibility::RenderLayers;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::transport::buses::drive::{Bus, Fleet, LENGTH_M, Pose, Roads, World};
use timefly_core::transport::buses::lights::Lights;
use timefly_core::transport::buses::{covers, london};
use timefly_settlement::buses::{ROUTES, displays, model, solid};
use timefly_settlement::roads::surface::Surface;
use timefly_settlement::survey::CHUNK_M;

use super::tiles::{SettlementTileKey, SettlementTiles};
use crate::application::flight::FlyEye;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::mobile::{Body, Bounds, TrackOrigin};
use crate::spotting::Spottable;
use crate::terrain::TerrainScene;

/// No buses drive while the fly is higher than this (m).
const CEILING_M: f64 = 1_000.0;
/// The most survey chunks whose road surface is kept, and looked up afresh in one frame.
const MOST_CHUNKS: usize = 64;
const CHUNKS_PER_FRAME: u32 = 2;
/// A strip of road is filed under the chunk that holds its middle: it reaches this far (m) into
/// the next.
const STRIP_REACH_M: f64 = 24.0;
/// How many buses are heard at once, the nearest: the other sounds need room too.
const HEARD: usize = 2;

type ChunkId = (Entity, IVec2);

/// The buses on the road.
#[derive(Resource, Default)]
pub struct Buses {
    town: Option<Town>,
    look: Option<Look>,
}

/// The buses of the region shown.
struct Town {
    grid: Weak<RegionGrid>,
    basis: FrameBasis,
    fleet: Fleet,
    drawn: HashMap<u32, Drawn>,
    surfaces: HashMap<ChunkId, Surface>,
}

/// One bus's entities. It is placed about a point near where it came on, for precision.
struct Drawn {
    root: Entity,
    body: Entity,
    origin: DVec3,
}

type Painted = Vec<(Handle<Mesh>, Handle<StandardMaterial>)>;

/// What every bus is drawn with, and each route's displays.
struct Look {
    parts: Painted,
    routes: Painted,
}

impl Look {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Look {
        let parts = model().into_iter().map(|(colour, mesh)| {
            let material = StandardMaterial {
                // Paint and glass shine a little.
                perceptual_roughness: 0.45,
                ..crate::landmarks::material(colour)
            };
            (meshes.add(mesh), materials.add(material))
        });
        let parts = parts.collect();
        let mut lit = None;
        let routes = (0..ROUTES.len()).map(|route| {
            let ([r, g, b], mesh) = displays(route);
            let material = lit.get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb_u8(r, g, b),
                    unlit: true,
                    ..default()
                })
            });
            (meshes.add(mesh), material.clone())
        });
        let routes = routes.collect();
        Look { parts, routes }
    }
}

impl Buses {
    /// The traffic lights the buses have come to.
    pub(super) fn lights(&self) -> Option<&Lights> {
        self.town.as_ref().map(|t| &t.fleet.lights)
    }

    /// Each bus's number and where it is.
    pub fn poses(&self) -> impl Iterator<Item = (u32, Pose)> + Clone {
        let buses = self.town.iter().flat_map(|t| &t.fleet.buses);
        buses.map(|b| (b.id, b.pose()))
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.town.take().into_iter().flat_map(|t| t.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// The road surface of the tiles shown, worked out chunk by chunk as it is asked for.
struct DrawnRoads<'a> {
    tiles: &'a SettlementTiles,
    surfaces: RefCell<&'a mut HashMap<ChunkId, Surface>>,
    left: Cell<u32>,
}

impl DrawnRoads<'_> {
    /// Hands the surface of the chunk `cell`, if its tile is shown, to `look`.
    fn chunk<T>(&self, cell: IVec2, look: impl FnOnce(&Surface) -> Option<T>) -> Option<T> {
        let key = SettlementTileKey::containing((cell.as_dvec2() + 0.5) * CHUNK_M);
        let tile = self.tiles.shown.get(&key)?;
        let id = (tile.entity, cell);
        let mut surfaces = self.surfaces.borrow_mut();
        let surface = match surfaces.entry(id) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(free) => {
                self.left.set(self.left.get().checked_sub(1)?);
                let chunk = tile.layout.survey.chunks.get(&(cell.x, cell.y));
                free.insert(chunk.map(Surface::new).unwrap_or_default())
            }
        };
        look(surface)
    }
}

impl Roads for DrawnRoads<'_> {
    fn height_m(&self, at: DVec2, way: DVec2, from: Option<f64>) -> Option<f64> {
        let cell = |p: DVec2| (p / CHUNK_M).floor().as_ivec2();
        let here = cell(at);
        let height = |c| self.chunk(c, |s| s.height_m(at, way, from));
        height(here).or_else(|| {
            let (low, high) = (cell(at - STRIP_REACH_M), cell(at + STRIP_REACH_M));
            [
                low,
                high,
                IVec2::new(low.x, high.y),
                IVec2::new(high.x, low.y),
            ]
            .into_iter()
            .filter(|c| *c != here)
            .find_map(height)
        })
    }
}

/// Where a bus's entity goes: its middle on the road, its nose along it.
fn placed(pose: Pose, origin: DVec3) -> Transform {
    let ahead = pose.ahead.as_vec3();
    let yaw = (-ahead.z).atan2(ahead.x);
    let pitch = ahead.y.clamp(-1.0, 1.0).asin();
    Transform::from_translation((pose.at - origin).as_vec3())
        .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(pitch))
}

/// A bus's engine: deeper as it stands, rising as it goes.
fn engine(speed: f64) -> Voice {
    Voice::pitched(Cue::DieselTrain, 1.05 + 0.05 * speed as f32).at(-9.0)
}

/// Drives the buses about the fly over London at the Present.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn drive(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    fly: FlyEye,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut buses: ResMut<Buses>,
) {
    let over = scene.zip(fly.spot()).filter(|(scene, fly)| {
        let at = scene
            .grid
            .spec
            .frame()
            .local_to_dir(fly.pos_m.x, fly.pos_m.z);
        let (lat, lon) = geo_to_latlon(render_to_geo(at));
        scene.grid.spec.snapshot.year() == CalendarYear::PRESENT
            && fly.pos_m.y < CEILING_M
            && covers(lat, lon)
    });
    let Some((scene, fly)) = over else {
        // Not touched needlessly: the street detail redraws its lights when this changes.
        if buses.town.is_some() {
            buses.clear(&mut commands);
        }
        return;
    };
    let grid = std::sync::Arc::downgrade(&scene.grid);
    if buses.town.as_ref().is_some_and(|t| !t.grid.ptr_eq(&grid)) {
        buses.clear(&mut commands);
    }
    let Buses { town, look } = &mut *buses;
    let look = look.get_or_insert_with(|| Look::new(&mut meshes, &mut materials));
    let town = town.get_or_insert_with(|| Town {
        grid,
        basis: scene.grid.spec.frame().basis(),
        fleet: Fleet::new(time.elapsed().as_millis() as u64),
        drawn: HashMap::new(),
        surfaces: HashMap::new(),
    });
    town.step(time.delta_secs_f64(), fly.pos_m, &tiles);
    town.draw(&mut commands, look, fly.pos_m);
}

impl Town {
    fn step(&mut self, dt: f64, eye: DVec3, tiles: &SettlementTiles) {
        if self.surfaces.len() > MOST_CHUNKS {
            self.surfaces.clear();
        }
        let world = World {
            net: london(),
            basis: &self.basis,
            roads: &DrawnRoads {
                tiles,
                surfaces: RefCell::new(&mut self.surfaces),
                left: Cell::new(CHUNKS_PER_FRAME),
            },
        };
        self.fleet.step(dt, eye.xz(), &world);
    }

    /// Puts each bus's entity where the bus is, and takes away those of the buses gone.
    fn draw(&mut self, commands: &mut Commands, look: &Look, eye: DVec3) {
        let buses = &self.fleet.buses;
        self.drawn.retain(|id, drawn| {
            let keep = buses.iter().any(|b| b.id == *id);
            if !keep {
                commands.entity(drawn.root).try_despawn();
            }
            keep
        });
        let mut heard: Vec<&Bus> = buses.iter().collect();
        heard.sort_by(|a, b| {
            let far = |b: &Bus| b.pose().at.distance_squared(eye);
            far(a).total_cmp(&far(b))
        });
        for (rank, bus) in heard.into_iter().enumerate() {
            let pose = bus.pose();
            let drawn = self
                .drawn
                .entry(bus.id)
                .or_insert_with(|| spawn(commands, look, bus.id, pose.at));
            let mut root = commands.entity(drawn.root);
            if rank < HEARD {
                root.insert(SoundLoop {
                    voice: engine(bus.speed()),
                    at_m: pose.at + DVec3::Y,
                });
            } else {
                root.remove::<SoundLoop>();
            }
            commands
                .entity(drawn.body)
                .insert(placed(pose, drawn.origin));
        }
    }
}

fn spawn(commands: &mut Commands, look: &Look, id: u32, origin: DVec3) -> Drawn {
    let root = commands
        .spawn((
            ScatterAnchor { local_m: origin },
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    let parts = solid().map(|(centre, half)| Bounds { centre, half });
    let body = commands
        .spawn((
            ChildOf(root),
            Transform::default(),
            Visibility::Inherited,
            TrackOrigin(origin.xz()),
            Body {
                parts: parts.into(),
                occupant: None,
                previous: None,
            },
            Spottable::new(Find::bus(), LENGTH_M as f32),
        ))
        .id();
    let route = &look.routes[id as usize % look.routes.len()];
    for (mesh, material) in look.parts.iter().chain([route]) {
        commands.spawn((
            ChildOf(body),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
        ));
    }
    Drawn { root, body, origin }
}

#[cfg(test)]
#[path = "tests/buses.rs"]
mod tests;
