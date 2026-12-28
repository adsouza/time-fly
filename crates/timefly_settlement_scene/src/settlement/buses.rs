//! London's and Karachi's buses and New York's ambulances, of the kinds that drove in the year
//! shown, driving the streets about the fly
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
use timefly_core::transport::buses::Town;
use timefly_core::transport::buses::drive::{Bus, Fleet, Pose, Roads, World};
use timefly_core::transport::buses::kinds::Kind;
use timefly_core::transport::buses::lights::Lights;
use timefly_settlement::buses::horses;
use timefly_settlement::buses::{Paint, Parts, displays, livery, model, routes, solid};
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
/// How long (s) one half of an ambulance's lamps shine before the other half do.
const BEAT_S: f64 = 0.33;

/// A junction has traffic lights where a signal is drawn within this distance (m) of its middle.
const SIGNAL_REACH_M: f64 = 20.0;

type ChunkId = (Entity, IVec2);

/// The buses on the road.
#[derive(Resource, Default)]
pub struct Buses {
    local: Option<Local>,
    looks: Looks,
}

/// The buses of the region shown.
struct Local {
    town: Town,
    grid: Weak<RegionGrid>,
    basis: FrameBasis,
    /// Whether the traffic lights are those of today's map, or only those drawn.
    mapped_lights: bool,
    fleet: Fleet,
    drawn: HashMap<u32, Drawn>,
    surfaces: HashMap<ChunkId, Surface>,
}

/// One bus's entities. It is placed about a point near where it came on, for precision.
struct Drawn {
    root: Entity,
    body: Entity,
    lamps: Lamps,
    team: Option<DrawnTeam>,
    origin: DVec3,
}

/// An ambulance's lamps, each with its turn, and whose turn it is: no one's off a call.
struct Lamps {
    all: Vec<(Entity, bool)>,
    shining: Option<bool>,
}

/// A horse bus's horses and wheels.
struct DrawnTeam {
    root: Entity,
    /// The horses' legs, one entity for each paint, and which of their poses shows.
    legs: Vec<Entity>,
    gait: usize,
    /// The front and the back pair.
    wheels: [Entity; 2],
}

type Painted = Vec<(Handle<Mesh>, Paint)>;

/// What every bus of a kind is drawn with.
struct Look {
    parts: Painted,
    /// Its signs for each route.
    signs: Painted,
    team: Option<TeamLook>,
}

struct TeamLook {
    horses: Painted,
    legs: Vec<Painted>,
    /// Each pair, and where its axle is.
    wheels: [(Painted, Vec3); 2],
}

/// How paint shines.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
enum Finish {
    Gloss,
    Matt,
    Lit,
}

/// The kinds drawn so far, and their paints.
#[derive(Default)]
struct Looks {
    kinds: HashMap<Kind, Look>,
    paints: HashMap<([u8; 3], Finish), Handle<StandardMaterial>>,
}

impl Look {
    fn new(kind: Kind, meshes: &mut Assets<Mesh>) -> Look {
        let mut add = |parts: Parts| -> Painted {
            let parts = parts.into_iter();
            parts.map(|(paint, m)| (meshes.add(m), paint)).collect()
        };
        let signs = (0..routes(kind).len()).map(|r| displays(kind, r));
        Look {
            parts: add(model(kind)),
            signs: add(signs.collect()),
            team: horses::team(kind).map(|team| TeamLook {
                horses: add(team.horses),
                wheels: team.wheels.map(|w| (add(w.parts), w.axle)),
                legs: team.legs.into_iter().map(add).collect(),
            }),
        }
    }
}

/// The colour and finish of `paint` on the bus `id` of `kind`.
fn finish(paint: Paint, kind: Kind, id: u32) -> ([u8; 3], Finish) {
    let id = id as usize;
    let coat = horses::COATS[id / 2 % horses::COATS.len()];
    match paint {
        Paint::Fixed(colour) => (colour, Finish::Gloss),
        Paint::Lit(colour) | Paint::Flash(colour, _) => (colour, Finish::Lit),
        Paint::Livery => (livery(kind, id)[0], Finish::Gloss),
        Paint::Trim => (livery(kind, id)[1], Finish::Gloss),
        Paint::Coat => (coat.0, Finish::Matt),
        Paint::Mane => (coat.1, Finish::Matt),
    }
}

fn material((colour, finish): ([u8; 3], Finish)) -> StandardMaterial {
    let plain = crate::landmarks::material(colour);
    match finish {
        Finish::Matt => plain,
        // Paint and glass shine a little.
        Finish::Gloss => StandardMaterial {
            perceptual_roughness: 0.45,
            ..plain
        },
        Finish::Lit => StandardMaterial {
            base_color: plain.base_color,
            unlit: true,
            ..default()
        },
    }
}

impl Buses {
    /// The traffic lights the buses have come to.
    pub(super) fn lights(&self) -> Option<&Lights> {
        self.local.as_ref().map(|t| &t.fleet.lights)
    }

    /// Each bus's number and where it is.
    pub fn poses(&self) -> impl Iterator<Item = (u32, Pose)> + Clone {
        let buses = self.local.iter().flat_map(|t| &t.fleet.buses);
        buses.map(|b| (b.id, b.pose()))
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.local.take().into_iter().flat_map(|t| t.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// The road surface of the tiles shown, worked out chunk by chunk as it is asked for.
struct DrawnRoads<'a> {
    tiles: &'a SettlementTiles,
    mapped_lights: bool,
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

    /// Hands the surfaces about `at` to `look`, one by one, until it finds something: a strip is
    /// drawn with the chunk its middle lies in.
    fn about<T>(&self, at: DVec2, look: impl Fn(&Surface) -> Option<T>) -> Option<T> {
        let cell = |p: DVec2| (p / CHUNK_M).floor().as_ivec2();
        let here = cell(at);
        self.chunk(here, &look).or_else(|| {
            let (low, high) = (cell(at - STRIP_REACH_M), cell(at + STRIP_REACH_M));
            [
                low,
                high,
                IVec2::new(low.x, high.y),
                IVec2::new(high.x, low.y),
            ]
            .into_iter()
            .filter(|c| *c != here)
            .find_map(|c| self.chunk(c, &look))
        })
    }
}

impl Roads for DrawnRoads<'_> {
    fn height_m(&self, at: DVec2, way: DVec2, from: Option<f64>) -> Option<f64> {
        self.about(at, |s| s.height_m(at, way, from))
    }

    fn runs(&self, at: DVec2, way: DVec2) -> bool {
        self.about(at, |s| s.runs(at, way).then_some(())).is_some()
    }

    fn lit(&self, at: DVec2) -> Option<bool> {
        if self.mapped_lights {
            return None;
        }
        let near = |s: &Surface| s.signal_near(at, SIGNAL_REACH_M).then_some(());
        let [low, high] =
            [-SIGNAL_REACH_M, SIGNAL_REACH_M].map(|m| ((at + m) / CHUNK_M).floor().as_ivec2());
        let lit = (low.x..=high.x)
            .flat_map(|x| (low.y..=high.y).map(move |z| IVec2::new(x, z)))
            .any(|cell| self.chunk(cell, near).is_some());
        Some(lit)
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

/// How a bus of `kind` sounds at `speed` m/s: an engine, deeper as it stands and rising as it
/// goes, or its horses' hooves, silent as they stand.
fn voice(kind: Kind, speed: f64) -> Option<Voice> {
    let speed = speed as f32;
    if kind.has_horses() {
        let trot = Voice::pitched(Cue::HorseTeam, 0.7 + 0.1 * speed);
        return (speed > 0.3).then(|| trot.at(-4.0));
    }
    let idle = match kind {
        // A petrol engine, lighter than the diesels.
        Kind::Ns => 1.3,
        Kind::Rt | Kind::Routemaster => 0.95,
        // A small truck's, that works hard.
        Kind::Minibus => 1.35,
        _ => 1.05,
    };
    Some(Voice::pitched(Cue::DieselTrain, idle + 0.05 * speed).at(-9.0))
}

/// What a bus of `kind` plays as it comes toward the listener at `closing` m/s: Karachi's
/// minibuses play film songs, and an ambulance on a call its siren. They fall in pitch as they
/// race by.
fn music(kind: Kind, on_call: bool, closing: f64) -> Option<Voice> {
    const SOUND_MS: f64 = 343.0;
    let rate = SOUND_MS / (SOUND_MS - closing);
    let cue = match kind {
        Kind::Minibus => Cue::FilmSong,
        _ if on_call => Cue::Siren,
        _ => return None,
    };
    Some(Voice::pitched(cue, rate as f32))
}

/// Drives the buses about the fly over a town, in the years that had any.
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
    let over = scene.zip(fly.spot()).and_then(|(scene, fly)| {
        let at = scene
            .grid
            .spec
            .frame()
            .local_to_dir(fly.pos_m.x, fly.pos_m.z);
        let (lat, lon) = geo_to_latlon(render_to_geo(at));
        let town = Town::at(lat, lon).filter(|_| fly.pos_m.y < CEILING_M)?;
        let mix = town.buses(scene.grid.spec.snapshot.year());
        (!mix.is_empty()).then_some((scene, fly, town, mix))
    });
    let Some((scene, fly, town, mix)) = over else {
        // Not touched needlessly: the street detail redraws its lights when this changes.
        if buses.local.is_some() {
            buses.clear(&mut commands);
        }
        return;
    };
    let grid = std::sync::Arc::downgrade(&scene.grid);
    let stays = |l: &Local| l.town == town && l.grid.ptr_eq(&grid);
    if buses.local.as_ref().is_some_and(|l| !stays(l)) {
        buses.clear(&mut commands);
    }
    let Buses { local, looks } = &mut *buses;
    let year = scene.grid.spec.snapshot.year();
    let local = local.get_or_insert_with(|| Local {
        town,
        grid,
        basis: scene.grid.spec.frame().basis(),
        mapped_lights: year == CalendarYear::PRESENT,
        fleet: Fleet::new(time.elapsed().as_millis() as u64, mix, town.most()),
        drawn: HashMap::new(),
        surfaces: HashMap::new(),
    });
    local.step(time.delta_secs_f64(), fly.pos_m, &tiles);
    let mut paintshop = Paintshop {
        looks,
        meshes: &mut meshes,
        materials: &mut materials,
    };
    let beat = ((time.elapsed_secs_f64() / BEAT_S) as u64).is_multiple_of(2);
    local.draw(&mut commands, &mut paintshop, fly.pos_m, beat);
}

impl Local {
    fn step(&mut self, dt: f64, eye: DVec3, tiles: &SettlementTiles) {
        if self.surfaces.len() > MOST_CHUNKS {
            self.surfaces.clear();
        }
        let world = World {
            net: self.town.streets(),
            basis: &self.basis,
            roads: &DrawnRoads {
                tiles,
                mapped_lights: self.mapped_lights,
                surfaces: RefCell::new(&mut self.surfaces),
                left: Cell::new(CHUNKS_PER_FRAME),
            },
        };
        self.fleet.step(dt, eye.xz(), &world);
    }

    /// Puts each bus's entity where the bus is, and takes away those of the buses gone.
    /// `beat` is the turn of the lamps that shine.
    fn draw(&mut self, commands: &mut Commands, shop: &mut Paintshop, eye: DVec3, beat: bool) {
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
                .or_insert_with(|| shop.spawn(commands, bus, pose.at));
            let mut root = commands.entity(drawn.root);
            match voice(bus.kind, bus.speed()).filter(|_| rank < HEARD) {
                Some(voice) => root.insert(SoundLoop {
                    voice,
                    at_m: pose.at + DVec3::Y,
                }),
                None => root.remove::<SoundLoop>(),
            };
            let mut body = commands.entity(drawn.body);
            body.insert(placed(pose, drawn.origin));
            let closing = pose.ahead.dot((eye - pose.at).normalize_or_zero()) * bus.speed();
            match music(bus.kind, bus.on_call(), closing).filter(|_| rank < HEARD) {
                Some(voice) => body.insert(SoundLoop {
                    voice,
                    at_m: pose.at + DVec3::Y * 2.0,
                }),
                None => body.remove::<SoundLoop>(),
            };
            drawn.lamps.shine(commands, bus.on_call().then_some(beat));
            if let Some((team, at)) = drawn.team.as_mut().zip(bus.team()) {
                commands.entity(team.root).insert(placed(at, drawn.origin));
                let look = shop.looks.kinds.get(&bus.kind);
                if let Some(look) = look.and_then(|l| l.team.as_ref()) {
                    team.step(commands, look, bus);
                }
            }
        }
    }
}

impl Lamps {
    fn shine(&mut self, commands: &mut Commands, now: Option<bool>) {
        if self.shining == now {
            return;
        }
        self.shining = now;
        for (lamp, turn) in &self.all {
            let look = if now == Some(*turn) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            commands.entity(*lamp).insert(look);
        }
    }
}

impl DrawnTeam {
    /// Has the horses step and the wheels roll as far as the bus has come.
    fn step(&mut self, commands: &mut Commands, look: &TeamLook, bus: &Bus) {
        let gait = horses::gait(bus.driven_m(), bus.speed());
        if gait != self.gait {
            self.gait = gait;
            for (leg, (mesh, _)) in self.legs.iter().zip(&look.legs[gait]) {
                commands.entity(*leg).insert(Mesh3d(mesh.clone()));
            }
        }
        for (wheels, (_, axle)) in self.wheels.iter().zip(&look.wheels) {
            let turned = Quat::from_rotation_z(horses::rolled(axle.y, bus.driven_m()));
            let at = Transform::from_translation(*axle).with_rotation(turned);
            commands.entity(*wheels).insert(at);
        }
    }
}

/// What new buses are made with.
struct Paintshop<'a> {
    looks: &'a mut Looks,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
}

fn part(parent: Entity) -> impl Bundle {
    let place = (Transform::default(), Visibility::Inherited);
    (ChildOf(parent), place)
}

fn body(boxes: impl IntoIterator<Item = (Vec3, Vec3)>) -> Body {
    let boxes = boxes.into_iter();
    Body {
        parts: boxes
            .map(|(centre, half)| Bounds { centre, half })
            .collect(),
        occupant: None,
        previous: None,
    }
}

impl Paintshop<'_> {
    fn spawn(&mut self, commands: &mut Commands, bus: &Bus, at: DVec3) -> Drawn {
        // At sea level, from which the solid boxes count their heights (`TrackOrigin`).
        let origin = at.with_y(0.);
        let (kind, id) = (bus.kind, bus.id);
        let Looks { kinds, paints } = &mut *self.looks;
        let look = kinds
            .entry(kind)
            .or_insert_with(|| Look::new(kind, self.meshes));
        let mut paint = |commands: &mut Commands, parent, parts: &[(Handle<Mesh>, Paint)]| {
            let add = |(mesh, paint): &(Handle<Mesh>, Paint)| {
                let look = finish(*paint, kind, id);
                let material = paints
                    .entry(look)
                    .or_insert_with(|| self.materials.add(material(look)));
                let shape = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
                let layer = RenderLayers::layer(TERRAIN_LAYER);
                commands.spawn((part(parent), shape, layer)).id()
            };
            parts.iter().map(add).collect::<Vec<Entity>>()
        };
        let root = commands
            .spawn((
                ScatterAnchor { local_m: origin },
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        let track = TrackOrigin(origin.xz());
        let size = kind.build().length_m as f32;
        let found = Spottable::new(Find::bus(kind), size);
        let bus = (part(root), track, body(solid(kind)), found);
        let bus = commands.spawn(bus).id();
        let parts = paint(commands, bus, &look.parts);
        let lamps = parts.into_iter().zip(&look.parts);
        let mut lamps = Lamps {
            all: lamps
                .filter_map(|(part, (_, paint))| match paint {
                    Paint::Flash(_, turn) => Some((part, *turn)),
                    _ => None,
                })
                .collect(),
            // So that they go out first.
            shining: Some(true),
        };
        lamps.shine(commands, None);
        let route = id as usize % look.signs.len();
        paint(commands, bus, &look.signs[route..=route]);
        let team = look.team.as_ref().map(|look| {
            let track = TrackOrigin(origin.xz());
            let team = (part(root), track, body([horses::solid(kind)]));
            let team = commands.spawn(team).id();
            paint(commands, team, &look.horses);
            let gait = look.legs.len() - 1;
            let legs = paint(commands, team, &look.legs[gait]);
            // The front wheels turn with the horses.
            let mut pair = |under, k: usize| {
                let wheels = commands.spawn(part(under)).id();
                paint(commands, wheels, &look.wheels[k].0);
                wheels
            };
            DrawnTeam {
                root: team,
                legs,
                gait,
                wheels: [pair(team, 0), pair(bus, 1)],
            }
        });
        Drawn {
            root,
            body: bus,
            lamps,
            team,
            origin,
        }
    }
}

#[cfg(test)]
#[path = "tests/buses.rs"]
mod tests;
