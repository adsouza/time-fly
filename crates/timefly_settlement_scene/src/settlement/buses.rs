//! London's and Karachi's buses, New York's cabs and ambulances, the cars that drive themselves
//! and the tuk-tuks, carts and carriages of other towns, of the kinds that drove in the year shown,
//! driving the streets about the fly ([`timefly_core::transport::buses`]): puts them where the
//! core's motion says, on the roads the settlement tiles draw ([`streets`]). The traffic lights
//! they change are drawn with the rest of the street detail ([`super::street_detail`]).

use std::collections::HashMap;
use std::sync::Weak;

use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::buses::cars::Car;
use timefly_core::transport::buses::carts::Beast;
use timefly_core::transport::buses::drive::{Bus, Fleet, Pose, World};
use timefly_core::transport::buses::kinds::Kind;
use timefly_core::transport::buses::lights::Lights;

use timefly_settlement::buses::cars::TURNS_A_SECOND;

use super::cyclists::Cyclists;
use super::skateboards::Skateboards;
use super::tiles::SettlementTiles;
use crate::application::flight::FlyEye;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::terrain::TerrainScene;
use looks::{Drawn, Looks, Paintshop, placed};
pub(super) use looks::{Spins, finish, material};
use streets::{Asked, Streets, Traffic};

mod looks;
mod streets;

/// No buses drive while the fly is higher than this over the ground (m).
const CEILING_M: f64 = 1_000.0;
/// How many buses are heard at once, the nearest, but those with a siren or a song before any
/// other: the other sounds need room too.
const HEARD: usize = 2;
/// How long (s) one half of an ambulance's lamps shine before the other half do.
const BEAT_S: f64 = 0.33;

/// The buses and carts on the road.
#[derive(Resource, Default)]
pub struct Buses {
    local: Option<OnTheRoad>,
    looks: Looks,
}

/// The buses of the region shown, about the fly.
struct OnTheRoad {
    traffic: Traffic,
    grid: Weak<RegionGrid>,
    basis: FrameBasis,
    streets: Streets,
    fleet: Fleet,
    drawn: HashMap<u32, Drawn>,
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

    /// Active motor vehicles (excluding horse-drawn carts/omnibuses) for sidewalk skateboarders.
    pub(super) fn motor_vehicles(
        &self,
    ) -> impl Iterator<Item = timefly_core::transport::bikes::Vehicle> + '_ {
        self.local
            .iter()
            .flat_map(|t| &t.fleet.buses)
            .filter(|b| !b.kind.is_drawn())
            .map(Bus::vehicle)
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.local.take().into_iter().flat_map(|t| t.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// The hum of an electric car at `speed` m/s, which rises as it goes.
pub(super) fn electric(speed: f64) -> Voice {
    Voice::pitched(Cue::ElectricTrain, 0.8 + 0.03 * speed as f32).at(-15.0)
}

/// A cab's engine, quieter than a bus's.
fn petrol(idle: f32, speed: f32) -> Voice {
    Voice::pitched(Cue::DieselTrain, idle + 0.03 * speed).at(-14.0)
}

/// The one cylinder of a three-wheeler.
fn putter(speed: f32) -> Voice {
    Voice::pitched(Cue::TukTuk, 0.75 + 0.07 * speed).at(-8.0)
}

/// Turns the lidars on the cars that drive themselves.
pub(super) fn spin(time: Res<Time<Virtual>>, mut lidars: Query<&mut Transform, With<Spins>>) {
    let turns = (time.elapsed_secs_f64() * f64::from(TURNS_A_SECOND)).fract() as f32;
    for mut lidar in &mut lidars {
        lidar.rotation = Quat::from_rotation_y(-std::f32::consts::TAU * turns);
    }
}

/// How a bus of `kind` sounds at `speed` m/s: an engine, deeper as it stands and rising as it
/// goes, or the hooves of its horses or the creak of a cart behind oxen, silent as they stand.
fn voice(kind: Kind, speed: f64) -> Option<Voice> {
    let speed = speed as f32;
    if let Some(team) = kind.team() {
        let trot = Voice::pitched(Cue::HorseTeam, 0.7 + 0.1 * speed);
        let voice = match (team.beast, team.abreast) {
            (Beast::Ox | Beast::Zebu, _) => Voice::pitched(Cue::OxCart, 0.7 + 0.3 * speed).at(-3.0),
            (_, 1) => trot.at(-7.0),
            _ => trot.at(-4.0),
        };
        return (speed > 0.3).then_some(voice);
    }
    let idle = match kind {
        Kind::Car(car) if car.is_robotaxi() => return Some(electric(f64::from(speed))),
        // Four or six small cylinders, or a hybrid's.
        Kind::Car(Car::ModelK | Car::Suv) => return Some(petrol(1.45, speed)),
        Kind::Car(_) => return Some(petrol(1.25, speed)),
        Kind::Trike(..) => return Some(putter(speed)),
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
    mut asked: Local<Option<Asked>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut buses: ResMut<Buses>,
    mut cyclists: ResMut<Cyclists>,
    skateboards: Option<Res<Skateboards>>,
) {
    let over = scene.as_deref().zip(fly.spot()).and_then(|(scene, fly)| {
        let DVec3 { x, y, z } = fly.pos_m;
        let ground_m = drawn_ground_m(&scene.grid, &scene.settings, x, z, 0);
        let low = y < f64::from(ground_m) + CEILING_M;
        let traffic = low.then(|| Asked::about(&mut asked, fly.pos_m.xz(), scene))??;
        Some((scene, fly, traffic))
    });
    let Some((scene, fly, traffic)) = over else {
        // Not touched needlessly: the street detail redraws its lights when this changes.
        if buses.local.is_some() {
            buses.clear(&mut commands);
        }
        cyclists.meet(std::iter::empty());
        return;
    };
    let grid = std::sync::Arc::downgrade(&scene.grid);
    let stays = |l: &OnTheRoad| l.traffic == traffic && l.grid.ptr_eq(&grid);
    if buses.local.as_ref().is_some_and(|l| !stays(l)) {
        buses.clear(&mut commands);
    }
    let Buses { local, looks } = &mut *buses;
    let mapped_lights = scene.grid.spec.snapshot.year() == CalendarYear::PRESENT;
    let local = local.get_or_insert_with(|| OnTheRoad {
        streets: Streets::new(&traffic, mapped_lights),
        grid,
        basis: scene.grid.spec.frame().basis(),
        fleet: Fleet::new(time.elapsed().as_millis() as u64, traffic.mix, traffic.most),
        drawn: HashMap::new(),
        traffic,
    });
    // They mind the people on bicycles, who mind them.
    local.fleet.riders = cyclists.meet(local.fleet.buses.iter().map(Bus::vehicle));
    if let Some(skateboards) = skateboards.as_deref() {
        local.fleet.riders.extend(skateboards.crossing_vehicles());
    }
    local.step(time.delta_secs_f64(), fly.pos_m, &tiles, scene);
    let mut paintshop = Paintshop {
        looks,
        meshes: &mut meshes,
        materials: &mut materials,
    };
    let beat = ((time.elapsed_secs_f64() / BEAT_S) as u64).is_multiple_of(2);
    local.draw(&mut commands, &mut paintshop, fly.pos_m, beat);
}

impl OnTheRoad {
    fn step(&mut self, dt: f64, eye: DVec3, tiles: &SettlementTiles, scene: &TerrainScene) {
        let anew = self.streets.gather(eye.xz(), tiles, &self.basis);
        let (net, roads) = self.streets.driven(tiles, scene);
        if anew {
            self.fleet.follow(net, &self.basis);
        }
        let world = World {
            net,
            basis: &self.basis,
            roads: &roads,
        };
        self.fleet.step(dt, eye.xz(), &world);
    }

    /// Puts each bus's entity where the bus is, and takes away those of the buses gone.
    /// `beat` is the turn of the lamps that shine.
    fn draw(&mut self, commands: &mut Commands, shop: &mut Paintshop, eye: DVec3, beat: bool) {
        let buses = &self.fleet.buses;
        let locals = self.traffic.locals;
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
            let loud = |b: &Bus| b.on_call() || b.kind == Kind::Minibus;
            let loud_first = loud(b).cmp(&loud(a));
            loud_first.then(far(a).total_cmp(&far(b)))
        });
        for (rank, bus) in heard.into_iter().enumerate() {
            let pose = bus.pose();
            let drawn = self
                .drawn
                .entry(bus.id)
                .or_insert_with(|| shop.spawn(commands, bus, pose.at, &locals));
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
            drawn.step(commands, shop.looks, bus);
        }
    }
}

#[cfg(test)]
#[path = "tests/buses.rs"]
mod tests;
