//! The trains at the stations by the fly. They run by the clock alone
//! ([`timefly_core::transport::subway::trains`]), so nothing is kept of a station's trains while
//! the fly is away; their models ([`timefly_railways::subway::trains`]) are built once for each
//! kind of car.
//!
//! A train is solid, car by car: the fly watches through the doors but doesn't ride.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use timefly_core::discoveries::Find;
use timefly_core::transport::stock::Car as Engine;
use timefly_core::transport::subway::Station;
use timefly_core::transport::subway::trains::{Service, Sound, Stage, Stock, services};
use timefly_railways::subway::trains::{Car, Fleet, Pose, Way, fleet, signs, slide_m};
use timefly_railways::subway::{Era, Plan};

use super::{finished, part};
use crate::audio::{Cue, SoundAt, SoundLoop, SoundTake, Voice, play_at, takes};
use crate::scene::obstacles::mobile::{Body, Bounds};
use crate::spotting::Spottable;

/// How near (m) the fly must be to a station's stairs or tracks, in plan, for its trains to run,
/// and how far over the street.
const RUN_M: f64 = 70.0;
const OVER_M: f64 = 40.0;
/// Past those, they run on this much farther (m).
const KEEP_M: f64 = 15.0;
/// How far (m) from the fly the people in a car are drawn.
const RIDERS_M: f32 = 55.0;
/// How much quieter (dB) a train is on the street than in the station.
const STREET_DB: f32 = -17.0;
/// How many steps a car brightens in as it comes out of the tunnel, and how bright it is there.
const STEPS: usize = 8;
const TUNNEL: f32 = 0.2;

/// What the cars' outsides are drawn in: from the tunnel's dark to the station's light, and in the
/// open.
pub(super) struct CarPaints {
    steps: [Handle<StandardMaterial>; STEPS],
    open: Handle<StandardMaterial>,
}

impl CarPaints {
    pub fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let open = materials.add(StandardMaterial {
            perceptual_roughness: 0.4,
            reflectance: 0.4,
            // What the street throws back on the side in shade.
            emissive: LinearRgba::rgb(0.05, 0.05, 0.048),
            ..default()
        });
        let steps = std::array::from_fn(|i| {
            let light = TUNNEL + (1.0 - TUNNEL) * i as f32 / (STEPS - 1) as f32;
            materials.add(StandardMaterial {
                base_color: LinearRgba::rgb(light, light, light).into(),
                unlit: true,
                ..default()
            })
        });
        Self { steps, open }
    }

    fn at(&self, step: usize) -> &Handle<StandardMaterial> {
        &self.steps[step]
    }
}

fn step_of(lit: f32) -> usize {
    (lit * (STEPS - 1) as f32).round() as usize
}

struct CarMeshes {
    body: Handle<Mesh>,
    inside: Handle<Mesh>,
    riders: Handle<Mesh>,
    shut: Handle<Mesh>,
    leaves: [Handle<Mesh>; 2],
}

impl CarMeshes {
    fn new(car: Car, meshes: &mut Assets<Mesh>) -> Self {
        Self {
            body: meshes.add(car.body),
            inside: meshes.add(car.inside),
            riders: meshes.add(car.riders),
            shut: meshes.add(car.shut),
            leaves: [car.fore, car.aft].map(|m| meshes.add(m)),
        }
    }
}

struct FleetMeshes {
    cab: CarMeshes,
    middles: Vec<CarMeshes>,
    head: Handle<Mesh>,
    tail: Handle<Mesh>,
}

impl FleetMeshes {
    fn new(fleet: Fleet, meshes: &mut Assets<Mesh>) -> Self {
        let middles = fleet.middles.into_iter();
        Self {
            cab: CarMeshes::new(fleet.cab, meshes),
            middles: middles.map(|c| CarMeshes::new(c, meshes)).collect(),
            head: meshes.add(fleet.head),
            tail: meshes.add(fleet.tail),
        }
    }
}

enum Building {
    Begun(Option<Task<Fleet>>),
    Done(Arc<FleetMeshes>),
}

/// The models of the trains seen so far in this year.
#[derive(Default)]
pub(super) struct Yard {
    year: Option<Era>,
    fleets: BTreeMap<Stock, Building>,
    /// The front's and the sides' signs, for the trains that have any.
    signs: BTreeMap<(Stock, &'static str), Option<[Handle<Mesh>; 2]>>,
}

impl Yard {
    pub fn open(&mut self, era: Era) {
        if self.year != Some(era) {
            *self = Self {
                year: Some(era),
                ..default()
            };
        }
    }

    /// The cars of a kind, once they are built.
    fn fleet(
        &mut self,
        stock: Stock,
        era: Era,
        meshes: &mut Assets<Mesh>,
    ) -> Option<Arc<FleetMeshes>> {
        let building = self.fleets.entry(stock).or_insert_with(|| {
            let task = async move { fleet(stock, era) };
            Building::Begun(Some(AsyncComputeTaskPool::get().spawn(task)))
        });
        if let Building::Begun(task) = building {
            let done = finished(task)?;
            *building = Building::Done(Arc::new(FleetMeshes::new(done, meshes)));
        }
        match building {
            Building::Done(fleet) => Some(Arc::clone(fleet)),
            Building::Begun(_) => None,
        }
    }

    fn signs(
        &mut self,
        stock: Stock,
        route: &'static str,
        era: Era,
        meshes: &mut Assets<Mesh>,
    ) -> Option<[Handle<Mesh>; 2]> {
        let made = self.signs.entry((stock, route)).or_insert_with(|| {
            let signs = signs(stock, route, era)?;
            Some([meshes.add(signs.front), meshes.add(signs.side)])
        });
        made.clone()
    }
}

/// A car as it was last drawn.
struct CarDrawn {
    entity: Entity,
    riders: Entity,
    shut: Entity,
    leaves: [Entity; 2],
    pose: Option<Pose>,
    step: usize,
    /// Whether its people are drawn.
    peopled: bool,
}

/// A train that is drawn.
pub(super) struct Running {
    pub number: u64,
    root: Entity,
    cars: Vec<CarDrawn>,
    /// How far (m) its doors stand open, and which side's they are: 1 the right's, -1 the left's.
    open: f32,
    side: f32,
}

/// What a train is made up of.
pub(super) struct Consist<'a> {
    pub stock: Stock,
    pub cars: usize,
    pub routes: &'a [&'static str],
    pub number: u64,
    /// In the open, where the sun lights it.
    pub outdoors: bool,
}

/// A track with its trains.
struct Line {
    service: Service,
    way: Way,
    running: Option<Running>,
}

/// The trains of a station near the fly.
pub(super) struct Trains {
    lines: Vec<Line>,
    /// When they were last looked at (s).
    clock_s: Option<f64>,
}

/// What a frame's trains are drawn with, and for whom.
pub(super) struct Frame<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub cars: &'a CarPaints,
    pub plain: &'a Handle<StandardMaterial>,
    pub yard: &'a mut Yard,
    pub era: Era,
    pub clock_s: f64,
    pub eye: DVec3,
}

impl Trains {
    pub fn new(station: &Station, plan: &Plan, era: Era) -> Self {
        let lines = services(station, era.year).into_iter().map(|service| {
            let axis_m = station.halls[service.hall].length_m();
            Line {
                way: Way::new(plan, &service, axis_m),
                service,
                running: None,
            }
        });
        Self {
            lines: lines.collect(),
            clock_s: None,
        }
    }

    /// Runs the station's trains, or takes them away where the fly is too far off.
    pub fn run(&mut self, frame: &mut Frame, plan: &Plan, station_root: Entity) {
        let keep = if self.clock_s.is_some() { KEEP_M } else { 0.0 };
        let away = plan
            .distance_to_street_m(frame.eye.xz())
            .min(plan.distance_to_tracks_m(frame.eye.xz()));
        let over = frame.eye.y - plan.origin.y;
        if away > RUN_M + keep || over > OVER_M + keep {
            if self.clock_s.take().is_some() {
                for line in &mut self.lines {
                    line.clear(frame.commands);
                }
            }
            return;
        }
        frame.yard.open(frame.era);
        let last_s = self.clock_s.replace(frame.clock_s);
        for line in &mut self.lines {
            line.run(frame, plan, station_root, last_s.unwrap_or(frame.clock_s));
        }
    }
}

impl Line {
    fn clear(&mut self, commands: &mut Commands) {
        if let Some(running) = self.running.take() {
            running.take_away(commands);
        }
    }

    fn run(&mut self, frame: &mut Frame, plan: &Plan, station_root: Entity, last_s: f64) {
        let moment = self.service.at(frame.clock_s);
        let number = moment.map(|m| m.number);
        if self
            .running
            .as_ref()
            .is_some_and(|r| Some(r.number) != number)
        {
            self.clear(frame.commands);
        }
        let Some(moment) = moment else {
            return;
        };
        let service = &self.service;
        let poses: Vec<Pose> = self.way.cars(&moment, service.cars).collect();
        let side = self.way.side;
        if self.running.is_none() {
            let consist = Consist {
                stock: service.stock,
                cars: service.cars,
                routes: &service.routes,
                number: moment.number,
                outdoors: false,
            };
            let root = (Transform::default(), ChildOf(station_root));
            let Some(running) = Running::spawn(frame, &consist, &poses, side, root) else {
                return;
            };
            self.running = Some(running);
        }
        let Some(running) = &mut self.running else {
            return;
        };
        let eye = (frame.eye - plan.origin).as_vec3();
        let open = slide_m(service.stock) * moment.doors as f32;
        running.place(frame, eye, &poses, open, side);
        let level = if frame.eye.y > plan.origin.y {
            STREET_DB
        } else {
            0.0
        };
        let from = Heard {
            origin: plan.origin,
            train: self.way.heard_at(&moment, service.cars),
            doors: nearest(&poses, eye),
            level,
        };
        running.sound(frame, service.stock, moment.stage, &from);
        let sounds = service.sounds(last_s, frame.clock_s);
        from.doors(frame, sounds);
    }
}

/// Where a train is heard from.
pub(super) struct Heard {
    /// What the places are round, in the region.
    pub origin: DVec3,
    pub train: Vec3,
    pub doors: Vec3,
    /// How much louder (dB) than in the station.
    pub level: f32,
}

/// The middle of the car nearest to `eye`: the doors all go at once.
pub(super) fn nearest(poses: &[Pose], eye: Vec3) -> Vec3 {
    let near = poses
        .iter()
        .map(|p| p.at + Vec3::Y)
        .min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
    near.unwrap_or_default()
}

impl Heard {
    fn world(&self, p: Vec3) -> DVec3 {
        self.origin + p.as_dvec3()
    }

    /// Works the doors aloud.
    pub fn doors(&self, frame: &mut Frame, sounds: impl Iterator<Item = Sound>) {
        for sound in sounds {
            let (cue, own) = match sound {
                Sound::DoorsOpen => (Cue::SubwayDoorsOpen, -3.0),
                Sound::Chime => (Cue::SubwayChime, -9.0),
                Sound::DoorsClose => (Cue::SubwayDoorsClose, -3.0),
            };
            let voice = Voice::of(cue).at(self.level + own);
            let at_m = self.world(self.doors);
            play_at(frame.commands, SoundAt { voice, at_m });
        }
    }
}

impl Running {
    pub fn take_away(self, commands: &mut Commands) {
        commands.entity(self.root).despawn();
    }

    /// Draws a train at `poses`, with `root` over its cars; `None` until its models are built.
    pub fn spawn(
        frame: &mut Frame,
        consist: &Consist,
        poses: &[Pose],
        side: f32,
        root: impl Bundle,
    ) -> Option<Self> {
        let Consist {
            stock,
            cars,
            routes,
            number,
            outdoors,
        } = *consist;
        let fleet = frame.yard.fleet(stock, frame.era, frame.meshes)?;
        let route = routes.get(number as usize % routes.len().max(1)).copied();
        let signs = route.and_then(|r| frame.yard.signs(stock, r, frame.era, frame.meshes));
        let commands = &mut *frame.commands;
        let root = commands.spawn((root, Visibility::Inherited)).id();
        let last = cars - 1;
        let half = Vec3::new(
            stock.length_m() as f32 / 2.0,
            1.5,
            stock.half_width_m() as f32,
        );
        let solid: Arc<[Bounds]> = Arc::from([Bounds {
            centre: Vec3::Y * 1.0,
            half,
        }]);
        let cars = poses.iter().enumerate().map(|(i, pose)| {
            let cab = i == 0 || i == last;
            let meshes = if cab {
                &fleet.cab
            } else {
                &fleet.middles[(i + number as usize) % fleet.middles.len()]
            };
            let step = step_of(pose.lit);
            let outside = if outdoors {
                &frame.cars.open
            } else {
                frame.cars.at(step)
            };
            let entity = commands
                .spawn((
                    part(meshes.body.clone(), outside),
                    ChildOf(root),
                    Body {
                        parts: Arc::clone(&solid),
                        occupant: None,
                        previous: None,
                    },
                ))
                .id();
            if !outdoors {
                commands.entity(entity).insert(NotShadowCaster);
            }
            let mut hang = |mesh: &Handle<Mesh>, material, turn: Transform| {
                commands
                    .spawn((
                        part(mesh.clone(), material),
                        turn,
                        NotShadowCaster,
                        ChildOf(entity),
                    ))
                    .id()
            };
            let straight = Transform::default();
            hang(&meshes.inside, frame.plain, straight);
            let riders = hang(&meshes.riders, frame.plain, straight);
            let side = own_side(side, pose.turned);
            let shut = hang(&meshes.shut, outside, facing(-side));
            let leaves = [0, 1].map(|k| hang(&meshes.leaves[k], outside, facing(side)));
            if let Some([front, sides]) = &signs {
                hang(sides, frame.plain, straight);
                if cab {
                    hang(front, frame.plain, straight);
                }
            }
            if cab {
                let lamps = if i == 0 { &fleet.head } else { &fleet.tail };
                hang(lamps, frame.plain, straight);
            }
            CarDrawn {
                entity,
                riders,
                shut,
                leaves,
                pose: None,
                step,
                peopled: true,
            }
        });
        let cars: Vec<_> = cars.collect();
        if let Some(find) = Find::train(Engine::NewYorkCab) {
            let mark = Spottable::new(find, stock.length_m() as f32);
            commands.entity(cars[0].entity).insert(mark);
        }
        Some(Self {
            number,
            root,
            cars,
            open: 0.0,
            side,
        })
    }

    /// Moves the cars to `poses`, and the doors of the `side` by the platform `open` metres wide.
    /// `eye` is where the fly is among the poses.
    pub fn place(&mut self, frame: &mut Frame, eye: Vec3, poses: &[Pose], open: f32, side: f32) {
        let turned_over = std::mem::replace(&mut self.side, side) != side;
        let slid = std::mem::replace(&mut self.open, open) != open || turned_over;
        for (car, &pose) in self.cars.iter_mut().zip(poses) {
            if car.pose.replace(pose) != Some(pose) {
                let turn = Quat::from_rotation_y(pose.yaw) * Quat::from_rotation_z(pose.pitch);
                let at = Transform::from_translation(pose.at).with_rotation(turn);
                let mut entity = frame.commands.entity(car.entity);
                entity.insert((at, shown(pose.shown)));
            }
            let step = step_of(pose.lit);
            if std::mem::replace(&mut car.step, step) != step {
                for entity in [car.entity, car.shut].into_iter().chain(car.leaves) {
                    let paint = MeshMaterial3d(frame.cars.at(step).clone());
                    frame.commands.entity(entity).insert(paint);
                }
            }
            let near = pose.at.distance(eye) < RIDERS_M;
            if std::mem::replace(&mut car.peopled, near) != near {
                frame.commands.entity(car.riders).insert(shown(near));
            }
            let own = own_side(side, pose.turned);
            if turned_over {
                frame.commands.entity(car.shut).insert(facing(-own));
            }
            if slid {
                let turned = facing(own);
                for (leaf, way) in car.leaves.into_iter().zip([1.0, -1.0]) {
                    let aside = turned.rotation * (Vec3::X * (way * open));
                    let at = turned.with_translation(aside);
                    frame.commands.entity(leaf).insert(at);
                }
            }
        }
    }

    /// Keeps the train's sound in step with it.
    pub fn sound(&self, frame: &mut Frame, stock: Stock, stage: Stage, from: &Heard) {
        let at_m = from.world(from.train);
        let mut root = frame.commands.entity(self.root);
        match heard(stock, stage) {
            Some((voice, since_s)) => {
                root.remove::<SoundLoop>().insert(SoundTake {
                    voice: voice.at(from.level),
                    at_m,
                    since_s,
                });
            }
            None => {
                root.remove::<SoundTake>().insert(SoundLoop {
                    voice: Voice::of(Cue::ElectricTrain).at(from.level),
                    at_m,
                });
            }
        }
    }

    /// It is too far off to be heard.
    pub fn hush(&self, commands: &mut Commands) {
        commands
            .entity(self.root)
            .remove::<(SoundTake, SoundLoop)>();
    }
}

/// The recording of a train at this stage, and how far (s) it is into it; none between two
/// stations, where it goes on as long as it takes.
fn heard(stock: Stock, stage: Stage) -> Option<(Voice, f64)> {
    let new = stock.sings();
    let (cue, since_s) = match stage {
        Stage::Coming(left) if new => (Cue::SubwayArrive, takes::ARRIVE_S - left),
        Stage::Coming(left) => (Cue::SubwayArriveOld, takes::ARRIVE_OLD_S - left),
        Stage::Standing(s) if new => (Cue::SubwayArrive, takes::ARRIVE_S + s),
        Stage::Standing(s) => (Cue::SubwayArriveOld, takes::ARRIVE_OLD_S + s),
        Stage::Leaving(s) if new => (Cue::SubwayLeave, s),
        Stage::Leaving(s) => (Cue::SubwayLeaveOld, s),
        Stage::Through(left) => (Cue::SubwayPass, takes::PASS_AT_S - left),
        Stage::Between => return None,
    };
    Some((Voice::of(cue), since_s))
}

fn shown(yes: bool) -> Visibility {
    if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Which side of a car the platform is on that is on that side of the train: a last car is turned
/// round.
fn own_side(side: f32, turned: bool) -> f32 {
    if turned { -side } else { side }
}

/// The doors are built on the right side: turned round they are the left's.
fn facing(side: f32) -> Transform {
    Transform::from_rotation(if side > 0.0 {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_y(std::f32::consts::PI)
    })
}

#[cfg(test)]
mod tests;
