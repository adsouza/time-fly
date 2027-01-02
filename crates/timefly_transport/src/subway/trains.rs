//! The trains at the stations by the fly. They run by the clock alone
//! ([`timefly_core::transport::subway::trains`]), so nothing is kept of a station's trains while
//! the fly is away; their models ([`timefly_railways::subway::trains`]) are built once for each
//! kind of car.
//!
//! A train is solid, car by car. While its doors are open its cars are hollow, and the fly may go
//! in and [ride](super::ride).

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use timefly_core::discoveries::Find;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::transport::arrivals;
use timefly_core::transport::stock::Car as Engine;
use timefly_core::transport::subway::trains::{Service, Sound, Stage, Stock, services};
use timefly_core::transport::subway::{Station, stations};
use timefly_landmarks::beckon::Sign;
use timefly_people::Head;
use timefly_railways::subway::trains::{
    Block, Cabin, Car, Fleet, Pose, TrackEnd, Way, covers, fleet, press, signs, slide_m,
};
use timefly_railways::subway::{Era, Plan};
use timefly_wording::books::Print;

use super::clocks::Clocks;
use super::gates::PlatformDoors;
use super::{TUNNEL_LAYER, finished, seen, tunnel_part};
use crate::audio::{Cue, SoundAt, SoundLoop, SoundTake, Voice, play_at, takes};
use crate::landmarks::eyes::{Beckon, BeckoningEye};
use crate::people::{head_on, lamplit};
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::{Body, Bounds};
use crate::scene::{PrintedPage, TERRAIN_LAYER};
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
/// The arrow in an open door comes up as the fly comes from the farther to the nearer of these
/// distances (m), and goes between these, as it flies in.
const ARROW_M: [f32; 2] = [26.0, 18.0];
const ARROW_GOES_M: [f32; 2] = [1.5, 0.6];
/// It comes and goes with the doors, between these shares of the way they slide: from where the
/// fly can go in ([`Running::open_side`]).
const ARROW_OPENS: [f32; 2] = [OPEN_WIDE, 0.75];
/// How far (m) before the door it stands, and before the platform's own where there are any.
const ARROW_OUT_M: f32 = 0.1;
/// Doors that have slid this share of their way are open to the fly.
pub(super) const OPEN_WIDE: f32 = 0.35;

/// 0 at `from`, 1 at `to` and beyond.
fn ease([from, to]: [f32; 2], x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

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
    ads: Handle<Mesh>,
    papers: Handle<Mesh>,
    words: Handle<Mesh>,
    covers: Handle<Mesh>,
    riders: Handle<Mesh>,
    heads: Vec<Head>,
    shut: Handle<Mesh>,
    leaves: [Handle<Mesh>; 2],
}

impl CarMeshes {
    fn new(car: Car, meshes: &mut Assets<Mesh>) -> Self {
        Self {
            body: meshes.add(car.body),
            inside: meshes.add(car.inside),
            ads: meshes.add(car.ads),
            papers: meshes.add(car.papers),
            words: meshes.add(car.words),
            covers: meshes.add(car.covers),
            riders: meshes.add(car.riders),
            heads: car.heads,
            shut: meshes.add(car.shut),
            leaves: [car.fore, car.aft].map(|m| meshes.add(m)),
        }
    }
}

pub(super) struct FleetMeshes {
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
    pub fn fleet(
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

/// Where a car is in the region: the middle of its floor, and its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CarPlace {
    pub at: DVec3,
    pub yaw: f32,
    pub pitch: f32,
}

impl CarPlace {
    pub fn turn(&self) -> DQuat {
        let turn = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_z(self.pitch);
        turn.as_dquat()
    }

    /// The region's point `p` in the car's own metres.
    pub fn inside(&self, p: DVec3) -> Vec3 {
        (self.turn().inverse() * (p - self.at)).as_vec3()
    }

    pub fn outside(&self, p: Vec3) -> DVec3 {
        self.at + self.turn() * p.as_dvec3()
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

/// One car of a stopped train whose doors are open and visible at a platform.
pub(super) struct OpenCar {
    pub riders_entity: Entity,
    pub place: CarPlace,
    pub own_side: f32,
    pub cabin: Cabin,
}

/// A stopped train with open doors at a platform.
pub(super) struct OpenTrain {
    pub id: u64,
    pub stood_s: f64,
    pub cars: Vec<OpenCar>,
}

/// A train that is drawn.
pub(super) struct Running {
    pub number: u64,
    pub stock: Stock,
    pub outdoors: bool,
    root: Entity,
    /// What the cars' poses are round, in the region.
    origin: DVec3,
    cars: Vec<CarDrawn>,
    /// The lamps of the first car and of the last, and the models of a front's and a back's.
    lamps: Vec<Entity>,
    lamp_meshes: [Handle<Mesh>; 2],
    /// It goes the other way than it was built for: its last car is in front.
    about: bool,
    /// It has not moved since it was last placed.
    pub still: bool,
    /// How far (m) its doors stand open, and which side's they are: 1 the right's, -1 the left's.
    open: f32,
    side: f32,
    /// How far (m) before its doors the arrows stand.
    arrow_out_m: f32,
}

/// What a train is made up of.
pub(super) struct Consist<'a> {
    pub stock: Stock,
    pub cars: usize,
    pub routes: &'a [&'static str],
    pub number: u64,
    /// In the open, where the sun lights it.
    pub outdoors: bool,
    /// What its poses are round, in the region.
    pub origin: DVec3,
}

/// A track with its trains.
struct Line {
    service: Service,
    way: Way,
    /// The doors along its platform.
    doors: Option<PlatformDoors>,
    running: Option<Running>,
    /// The train that the fly rides on from here, or comes on: it is not here now.
    lent: Option<u64>,
}

/// The trains of a station near the fly.
pub(super) struct Trains {
    lines: Vec<Line>,
    /// The station's number in the table.
    index: usize,
    clocks: Clocks,
    /// When they were last looked at (s).
    clock_s: Option<f64>,
}

/// What a frame's trains are drawn with, and for whom.
pub(super) struct Frame<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub cars: &'a CarPaints,
    pub plain: &'a Handle<StandardMaterial>,
    pub glass: &'a Handle<StandardMaterial>,
    pub ads: &'a Handle<StandardMaterial>,
    pub news: &'a Handle<StandardMaterial>,
    pub covers: &'a Handle<StandardMaterial>,
    pub yard: &'a mut Yard,
    pub era: Era,
    pub clock_s: f64,
    pub eye: DVec3,
}

impl Trains {
    pub fn new(station: &Station, plan: &Plan, era: Era) -> Self {
        let lines = services(station, era.year).into_iter().map(|service| {
            let axis_m = station.halls[service.hall].length_m();
            let way = Way::new(plan, &service, axis_m);
            Line {
                doors: PlatformDoors::new(station, plan, &way, &service, era),
                way,
                service,
                running: None,
                lent: None,
            }
        });
        let all = stations().iter();
        Self {
            lines: lines.collect(),
            index: all.take_while(|s| s.stop != station.stop).count(),
            clocks: Clocks::new(plan.clocks()),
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
                    if let Some(doors) = &mut line.doors {
                        doors.clear(frame.commands);
                    }
                }
            }
            return;
        }
        frame.yard.open(frame.era);
        let last_s = self.clock_s.replace(frame.clock_s);
        for line in &mut self.lines {
            line.run(frame, plan, station_root, last_s.unwrap_or(frame.clock_s));
            line.slide_doors(frame, station_root);
        }
        let (index, lines) = (self.index, &self.lines);
        let next = |platform| {
            let services: Vec<Service> = lines.iter().map(|l| l.service.clone()).collect();
            arrivals::under(index, &services, platform, frame.era.year, frame.clock_s)
        };
        let (commands, meshes) = (&mut *frame.commands, &mut *frame.meshes);
        self.clocks.show(
            commands,
            meshes,
            frame.plain,
            station_root,
            frame.clock_s,
            next,
        );
    }
}

/// What a ride takes from a station, and brings to one. `line` is the track's place among them.
impl Trains {
    pub fn trains(&self) -> impl Iterator<Item = (usize, &Running)> {
        let lines = self.lines.iter().enumerate();
        lines.filter_map(|(i, line)| Some((i, line.running.as_ref()?)))
    }

    /// Stopped trains whose doors are open wide enough for commuters to board or alight.
    pub fn open_trains(&self, clock_s: f64) -> Vec<OpenTrain> {
        let mut open = Vec::new();
        for (line_idx, line) in self.lines.iter().enumerate() {
            let Some(running) = &line.running else {
                continue;
            };
            let Some(moment) = line.service.at(clock_s) else {
                continue;
            };
            let Stage::Standing(stood_s) = moment.stage else {
                continue;
            };
            let cars = running.open_cars();
            if !cars.is_empty() {
                open.push(OpenTrain {
                    id: ((line_idx as u64) << 48) ^ running.number,
                    stood_s,
                    cars,
                });
            }
        }
        open
    }

    /// What a fly at `fly` meets of the doors along the platforms.
    pub fn platform_doors(&self, fly: DVec3) -> impl Iterator<Item = Obstacle> {
        let doors = self.lines.iter().filter_map(|l| l.doors.as_ref());
        doors.flat_map(move |d| d.walls(fly))
    }

    pub fn running(&self, line: usize) -> Option<&Running> {
        self.lines[line].running.as_ref()
    }

    pub fn service(&self, line: usize) -> &Service {
        &self.lines[line].service
    }

    pub fn services(&self) -> Vec<Service> {
        self.lines.iter().map(|l| l.service.clone()).collect()
    }

    pub fn rails(&self, line: usize, plan: &Plan) -> TrackEnd {
        self.lines[line].way.rails(plan.origin)
    }

    pub fn side(&self, line: usize) -> f32 {
        self.lines[line].way.side
    }

    /// How long (s) the train on the track has stood, once its doors are shut again.
    pub fn departing(&self, line: usize, clock_s: f64) -> Option<f64> {
        /// Its doors have been open by then.
        const OPENED_S: f64 = 5.0;
        let moment = self.lines[line].service.at(clock_s)?;
        match moment.stage {
            Stage::Standing(s) if s > OPENED_S && moment.doors <= 0.0 => Some(s),
            _ => None,
        }
    }

    /// Keeps the track's trains where they are for `by_s` more.
    pub fn hold(&mut self, line: usize, by_s: f64) {
        self.lines[line].service.wait(by_s);
    }

    pub fn lend(&mut self, line: usize) -> Option<Running> {
        let line = &mut self.lines[line];
        let running = line.running.take()?;
        line.lent = Some(running.number);
        Some(running)
    }

    /// Has a train of `route` stand on the track at `clock_s`, which is on its way with the fly.
    pub fn expect(&mut self, line: usize, route: &'static str, clock_s: f64) {
        let line = &mut self.lines[line];
        line.lent = Some(line.service.meet(route, clock_s));
    }

    /// The train that was expected is here.
    pub fn give(
        &mut self,
        commands: &mut Commands,
        line: usize,
        mut running: Running,
        plan: &Plan,
        station_root: Entity,
    ) {
        let line = &mut self.lines[line];
        line.clear(commands);
        running.number = line.lent.take().unwrap_or(running.number);
        running.origin = plan.origin;
        commands
            .entity(running.root)
            .remove::<ScatterAnchor>()
            .insert((Transform::default(), ChildOf(station_root)));
        line.running = Some(running);
    }

    /// It will not come after all.
    pub fn forget(&mut self, line: usize) {
        self.lines[line].lent = None;
    }
}

impl Line {
    fn clear(&mut self, commands: &mut Commands) {
        if let Some(running) = self.running.take() {
            running.take_away(commands);
        }
    }

    /// The platform's doors go with those of the train that stands there.
    fn slide_doors(&mut self, frame: &mut Frame, station_root: Entity) {
        let Some(doors) = &mut self.doors else {
            return;
        };
        let open = self.running.as_mut().map_or(0.0, |running| {
            running.arrow_out_m = ARROW_OUT_M + doors.deep_m();
            running.open / slide_m(running.stock)
        });
        doors.slide(frame, station_root, open);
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
        let Some(moment) = moment.filter(|m| Some(m.number) != self.lent) else {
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
                origin: plan.origin,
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
            origin,
        } = *consist;
        let fleet = frame.yard.fleet(stock, frame.era, frame.meshes)?;
        let route = routes.get(number as usize % routes.len().max(1)).copied();
        let signs = route.and_then(|r| frame.yard.signs(stock, r, frame.era, frame.meshes));
        let commands = &mut *frame.commands;
        let root = commands.spawn((root, Visibility::Inherited)).id();
        let last = cars - 1;
        let solid = solid(stock);
        let mut own_lamps = Vec::new();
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
                    tunnel_part(meshes.body.clone(), outside),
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
                        tunnel_part(mesh.clone(), material),
                        turn,
                        NotShadowCaster,
                        ChildOf(entity),
                    ))
                    .id()
            };
            let straight = Transform::default();
            hang(&meshes.inside, frame.plain, straight);
            hang(&meshes.ads, frame.ads, straight);
            let riders = hang(&meshes.papers, frame.plain, straight);
            let words = hang(&meshes.words, frame.news, straight);
            let books = hang(&meshes.covers, frame.covers, straight);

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
                own_lamps.push(hang(lamps, frame.plain, straight));
            }
            for (entity, print) in [
                (words, Print::News(press(stock))),
                (books, covers(stock, frame.era.year)),
            ] {
                commands
                    .entity(entity)
                    .insert((PrintedPage(print), ChildOf(riders)));
            }
            let layers = RenderLayers::from_layers(&[TERRAIN_LAYER, TUNNEL_LAYER]);
            let look = (lamplit(), layers, NotShadowCaster);
            let bodies = (Mesh3d(meshes.riders.clone()), look.clone(), ChildOf(riders));
            commands.spawn(bodies);
            for head in &meshes.heads {
                commands.spawn((head_on(riders, *head), look.clone()));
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
            stock,
            outdoors,
            root,
            origin,
            cars,
            lamps: own_lamps,
            lamp_meshes: [fleet.head.clone(), fleet.tail.clone()],
            about: false,
            still: false,
            open: 0.0,
            side,
            arrow_out_m: ARROW_OUT_M,
        })
    }

    pub fn len(&self) -> usize {
        self.cars.len()
    }

    /// Whether any of its doors are open wide enough to go through, and on which side of it.
    pub fn open_side(&self) -> Option<f32> {
        (self.open > OPEN_WIDE * slide_m(self.stock)).then_some(self.side)
    }

    /// The entity that owns a car's riders (`ChildOf(entity)`).
    pub fn riders_entity(&self, car: usize) -> Option<Entity> {
        self.cars.get(car).map(|c| c.riders)
    }

    /// Descriptors for each visible car when the train is stopped with open doors.
    pub fn open_cars(&self) -> Vec<OpenCar> {
        if !self.still {
            return Vec::new();
        }
        let Some(side) = self.open_side() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, car) in self.cars.iter().enumerate() {
            let Some(pose) = car.pose.filter(|p| p.shown) else {
                continue;
            };
            let Some(place) = self.place_of(i) else {
                continue;
            };
            out.push(OpenCar {
                riders_entity: car.riders,
                place,
                own_side: own_side(side, pose.turned),
                cabin: self.cabin(i),
            });
        }
        out
    }

    /// Which car, as built, is the `place`th from its front, or the other way round.
    pub fn turned(&self, place: usize) -> usize {
        if self.about {
            self.cars.len() - 1 - place
        } else {
            place
        }
    }

    pub fn place_of(&self, car: usize) -> Option<CarPlace> {
        let pose = self.cars.get(car)?.pose?;
        Some(CarPlace {
            at: self.origin + pose.at.as_dvec3(),
            yaw: pose.yaw,
            pitch: pose.pitch,
        })
    }

    pub fn cabin(&self, car: usize) -> Cabin {
        Cabin::of(self.stock, car == 0 || car + 1 == self.cars.len())
    }

    /// What there is to meet of a car, with its open doors open.
    pub fn blocks(&self, car: usize) -> Vec<Block> {
        let turned = self.cars[car].pose.is_some_and(|p| p.turned);
        let open = self.open_side().map(|side| own_side(side, turned));
        self.cabin(car).blocks(open)
    }

    /// The arrows in its open doors, for a fly at `fly`.
    pub fn beckons(&self, fly: DVec3) -> Vec<(BeckoningEye, Beckon)> {
        let Some(side) = self.open_side() else {
            return Vec::new();
        };
        let wide = ease(ARROW_OPENS, self.open / slide_m(self.stock));
        let mut found = Vec::new();
        for (i, car) in self.cars.iter().enumerate() {
            let Some((place, pose)) = self.place_of(i).zip(car.pose) else {
                continue;
            };
            if !pose.shown || place.at.distance(fly) > f64::from(ARROW_M[0]) + self.stock.length_m()
            {
                continue;
            }
            let own = own_side(side, pose.turned);
            for (k, door) in self.cabin(i).doorways(own, self.arrow_out_m).enumerate() {
                let at = place.outside(door);
                let away = at.distance(fly) as f32;
                let shows = wide * ease(ARROW_M, away) * (1.0 - ease(ARROW_GOES_M, away));
                if shows > 0.0 {
                    let sign = Sign::Door;
                    let arrow = 1.0;
                    let beckon = Beckon {
                        at,
                        shows,
                        arrow,
                        sign,
                    };
                    found.push((BeckoningEye::Door(self.root, i, k), beckon));
                }
            }
        }
        found
    }

    /// Takes it from its station: it goes on by itself.
    pub fn set_out(&mut self, commands: &mut Commands) {
        commands
            .entity(self.root)
            .remove::<ChildOf>()
            .insert((self.anchor(), Transform::default()));
    }

    fn anchor(&self) -> ScatterAnchor {
        ScatterAnchor {
            local_m: self.origin,
        }
    }

    /// Measures its poses from somewhere else from now on.
    pub fn measure_from(&mut self, commands: &mut Commands, origin: DVec3) {
        self.origin = origin;
        commands.entity(self.root).insert(self.anchor());
    }

    /// It goes back the way it came, its last car first.
    pub fn go_back(&mut self, commands: &mut Commands) {
        self.about = !self.about;
        let [front, back] = &self.lamp_meshes;
        let lit = if self.about {
            [back, front]
        } else {
            [front, back]
        };
        for (lamp, mesh) in self.lamps.iter().zip(lit) {
            commands.entity(*lamp).insert(Mesh3d(mesh.clone()));
        }
    }

    /// Moves the cars to `poses`, and the doors of the `side` by the platform `open` metres wide.
    /// `eye` is where the fly is among the poses.
    pub fn place(&mut self, frame: &mut Frame, eye: Vec3, poses: &[Pose], open: f32, side: f32) {
        let turned_over = std::mem::replace(&mut self.side, side) != side;
        let was = self.open;
        let slid = std::mem::replace(&mut self.open, open) != open || turned_over;
        let count = self.cars.len();
        let built = |i: usize| match poses.get(if self.about { count - 1 - i } else { i }) {
            // The cars between look the way they did.
            Some(pose) if self.about && i > 0 && i + 1 < count => Some(pose.about()),
            pose => pose.copied(),
        };
        self.still = true;
        for (i, car) in self.cars.iter_mut().enumerate() {
            let Some(pose) = built(i) else {
                continue;
            };
            self.still &= car.pose == Some(pose);
            if car.pose.replace(pose) != Some(pose) {
                let turn = Quat::from_rotation_y(pose.yaw) * Quat::from_rotation_z(pose.pitch);
                let at = Transform::from_translation(pose.at).with_rotation(turn);
                let mut entity = frame.commands.entity(car.entity);
                entity.insert((at, seen(pose.shown)));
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
                frame.commands.entity(car.riders).insert(seen(near));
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
        let open_wide = OPEN_WIDE * slide_m(self.stock);
        if (was > open_wide) != (open > open_wide) || turned_over {
            self.hollow(frame.commands);
        }
    }

    /// The fly may go in through the open doors.
    fn hollow(&self, commands: &mut Commands) {
        let solid = solid(self.stock);
        for (i, car) in self.cars.iter().enumerate() {
            let parts = if self.open_side().is_some() {
                let bounds = |b: Block| Bounds {
                    centre: b.centre,
                    half: b.half,
                };
                self.blocks(i).into_iter().map(bounds).collect()
            } else {
                Arc::clone(&solid)
            };
            commands.entity(car.entity).insert(Body {
                parts,
                occupant: None,
                previous: None,
            });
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

/// A car with its doors shut.
fn solid(stock: Stock) -> Arc<[Bounds]> {
    let half = Vec3::new(
        stock.length_m() as f32 / 2.0,
        1.5,
        stock.half_width_m() as f32,
    );
    Arc::from([Bounds {
        centre: Vec3::Y * 1.0,
        half,
    }])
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
