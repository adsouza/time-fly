//! The elevated stations round the fly and the trains of their lines. The table and the timetable
//! are [`timefly_core::transport::elevated`]'s, the models [`timefly_railways::subway::raised`]'s.
//!
//! The tracks are drawn with the region's others, by [`crate::railways`], which says where it has
//! laid them ([`ElevatedLines`]). A station stands on its deck, so it waits for that.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::terrain::{curvature_drop_m, drawn_ground_m};
use timefly_core::transport::arrivals;
use timefly_core::transport::elevated::decks::Decks;
use timefly_core::transport::elevated::near_by;
use timefly_core::transport::elevated::trips::{Moment, Run, runs};
use timefly_core::transport::subway::trains::{Stage, Stock};
use timefly_railways::elevated::Rails;
use timefly_railways::subway::raised::{Raised, RaisedModel};
use timefly_railways::subway::trains::{OpenWay, Pose, TrackEnd, slide_m};
use timefly_railways::subway::{Era, PlatformPeople};

use super::boarding::{CommuterPart, StationCommuters};
use super::clocks::Clocks;
use super::trains::{Consist, Frame, Heard, OpenTrain, Running, nearest};
use super::{Paints, finished, part};
use crate::people::{daylit, head_on};
use crate::railways::ElevatedLines;
use crate::scatter::ScatterAnchor;
use crate::scene::{PrintedPage, REGION_SUN_DIRECTION, TERRAIN_LAYER};
use crate::terrain::TerrainScene;

/// How far (m) from the fly a station is drawn at all, and with its small parts; past those it
/// stays as it is for a while longer.
const FAR_M: f64 = 3_000.0;
const NEAR_M: f64 = 500.0;
const KEEP_M: f64 = 80.0;
/// How far (m) from the station's root the people on its platforms are drawn.
const WAITERS_M: f32 = 260.0;
/// How far (m) from the fly the trains are drawn, and heard.
const TRAINS_M: f64 = 1_100.0;
const HEARD_M: f64 = 450.0;
/// The stations are looked up again once the fly has moved this far (m).
const LOOK_AGAIN_M: f64 = 25.0;

/// A station as it is drawn.
struct Drawn {
    raised: Arc<Raised>,
    /// With its small parts, and solid.
    near: bool,
    solid: Vec<Obstacle>,
    root: Entity,
    anchor_m: DVec3,
    clocks: Clocks,
    commuters: Option<StationCommuters>,
}

struct Built {
    raised: Arc<Raised>,
    near: bool,
    model: RaisedModel,
    solid: Vec<Obstacle>,
}

#[derive(Default)]
struct Station {
    drawn: Option<Drawn>,
    building: Option<Task<Built>>,
}

/// The lines' trains, and the ways they take over the tracks as laid.
struct Timetable {
    runs: Arc<Vec<Run>>,
    /// By run and leg.
    ways: Vec<Vec<Option<OpenWay>>>,
    /// The tracks are drawn as low as the Earth curves away from here.
    center: DVec2,
}

impl Timetable {
    fn new(runs: Option<Arc<Vec<Run>>>, decks: &Decks, rails: &Rails) -> Self {
        let runs = runs.unwrap_or_else(|| Arc::new(runs_of(decks)));
        let ways = runs.iter().map(|run| {
            let legs = run.trip.legs.iter();
            legs.map(|leg| OpenWay::new(rails.way(&decks.way(leg))))
                .collect()
        });
        Self {
            ways: ways.collect(),
            center: rails.center,
            runs,
        }
    }
}

fn runs_of(decks: &Decks) -> Vec<Run> {
    runs(decks.year)
}

/// A train of the timetable: its run's place there, and its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct LineTrain {
    pub run: usize,
    pub number: u64,
}

/// How a train leaves its line.
pub enum Departs {
    /// It has stood for so long (s) at the last station, and its doors are shut.
    Standing(f64),
    /// It is far from the last station.
    Running,
}

/// So much (m) of the track past a train that stands at a station is taken for its way.
const SPARE_M: f64 = 40.0;
/// The most of a line's track (m) between a tunnel and its first station that a ride goes along.
/// Only the Brighton and the Sea Beach line are longer there, for the stations in their open cuts
/// are not in the table: the rest of them is gone through in the dark.
const LONGEST_M: f64 = 3_000.0;

/// Where a line begins, for a train that comes to it from under the ground.
pub(super) struct Joins {
    pub run: usize,
    pub stock: Stock,
    pub cars: usize,
    pub end: TrackEnd,
    pub side: f32,
}

struct Train {
    running: Running,
    leg: usize,
    origin: DVec3,
    side: f32,
}

#[derive(Default)]
pub(super) struct Elevated {
    lines: Option<(Arc<Decks>, Arc<Rails>)>,
    looked_from: Option<DVec2>,
    stations: BTreeMap<usize, Station>,
    timetable: Option<Timetable>,
    planning: Option<Task<Timetable>>,
    trains: BTreeMap<LineTrain, Train>,
    clock_s: Option<f64>,
    /// How far (s) the lines' clock is ahead of the game's, so that a train the fly comes on from
    /// under the ground is in the timetable.
    ahead_s: f64,
    /// The train that the fly rides on from here, or comes on: it is not here now.
    lent: Option<LineTrain>,
}

/// What a ride takes from the lines, and brings to them.
impl Elevated {
    pub fn running(&self, train: LineTrain) -> Option<&Running> {
        self.trains.get(&train).map(|t| &t.running)
    }

    pub fn running_trains(&self) -> impl Iterator<Item = (LineTrain, &Running)> {
        self.trains.iter().map(|(key, t)| (*key, &t.running))
    }

    fn moment(&self, train: LineTrain, clock_s: f64) -> Option<(&Timetable, &Run, Moment)> {
        let timetable = self.timetable.as_ref()?;
        let run = &timetable.runs[train.run];
        let moment = run.one(train.number, clock_s + self.ahead_s)?;
        Some((timetable, run, moment))
    }

    pub fn route(&self, train: LineTrain) -> Option<&'static str> {
        let run = self.timetable.as_ref()?.runs.get(train.run)?;
        let nth = train.number as usize % run.routes.len().max(1);
        run.routes.get(nth).copied()
    }

    /// The station that it stands at.
    pub fn calls_at(&self, train: LineTrain, clock_s: f64) -> Option<usize> {
        let (_, _, moment) = self.moment(train, clock_s)?;
        let stands = matches!(moment.stage, Stage::Standing(_));
        moment.call.filter(|_| stands)?.station
    }

    /// Whether it comes to no other station but `here` before it goes under.
    pub fn is_last(&self, train: LineTrain, here: usize, clock_s: f64) -> bool {
        self.moment(train, clock_s).is_some_and(|(_, run, moment)| {
            run.ends_at() == Some(here) && moment.leg + 1 == run.trip.legs.len()
        })
    }

    /// The way it is on, and how far (m) along that its front is.
    pub fn way_of(&self, train: LineTrain, clock_s: f64) -> Option<(&OpenWay, f64)> {
        let (timetable, _, moment) = self.moment(train, clock_s)?;
        let way = timetable.ways[train.run][moment.leg].as_ref()?;
        Some((way, moment.nose_m))
    }

    /// Whether it leaves its line now for the dark.
    pub fn departing(&self, train: LineTrain, clock_s: f64) -> Option<Departs> {
        /// Its doors have been open by then.
        const OPENED_S: f64 = 5.0;
        let (timetable, run, moment) = self.moment(train, clock_s)?;
        if moment.leg + 1 < run.trip.legs.len() {
            return None;
        }
        let Some(call) = moment.call else {
            // It turned back at the last station, and is on its way already.
            let way = timetable.ways[train.run][moment.leg].as_ref()?;
            let last = run.trip.legs[moment.leg].calls().last()?;
            let far = last.at_m + run.length_m() / 2.0 + LONGEST_M;
            let end = way.length_m() - 2.0 * SPARE_M;
            return (moment.nose_m > far.min(end)).then_some(Departs::Running);
        };
        match moment.stage {
            Stage::Standing(s)
                if call.station == run.ends_at() && s > OPENED_S && moment.doors <= 0.0 =>
            {
                Some(Departs::Standing(s))
            }
            _ => None,
        }
    }

    /// The end of its line, from where it is, and which side its platform is on.
    pub fn leaving(&self, train: LineTrain, clock_s: f64) -> Option<(TrackEnd, f32)> {
        let (timetable, run, moment) = self.moment(train, clock_s)?;
        let way = timetable.ways[train.run][moment.leg].as_ref()?;
        let half = run.length_m() / 2.0;
        let middle = moment.nose_m - half;
        let most = match moment.call {
            Some(_) => LONGEST_M,
            None => half + 2.0 * SPARE_M,
        };
        let to = way.length_m().min(middle + most);
        let end = timetable.track(way, [middle - half - SPARE_M, middle, to], half);
        Some((end, self.trains.get(&train)?.side))
    }

    /// Where a train of `route` that goes in the direction `goes` (east and north) comes up to
    /// the station `index`, the first of its line.
    pub fn joins(&self, index: usize, route: &str, goes: DVec2) -> Option<Joins> {
        let timetable = self.timetable.as_ref()?;
        let runs = timetable.runs.iter().enumerate();
        let (at, run, way, first) = runs
            .filter(|(_, run)| run.comes_to() == Some(index))
            .filter_map(|(at, run)| {
                let way = timetable.ways[at][0].as_ref()?;
                let mut calls = run.trip.legs[0].calls();
                Some((at, run, way, calls.find(|c| c.station == Some(index))?))
            })
            // A station alone between two tunnels is the first both ways.
            .max_by_key(|(_, run, way, first)| {
                let along = way.point(first.at_m).0 - way.point(0.0).0;
                let agrees = DVec2::new(along.x, -along.z).dot(goes) > 0.0;
                (agrees, run.routes.contains(&route))
            })?;
        let half = run.length_m() / 2.0;
        Some(Joins {
            run: at,
            stock: run.stock,
            cars: run.cars,
            end: timetable.track(
                way,
                [
                    (first.at_m - LONGEST_M).max(0.0),
                    first.at_m,
                    first.at_m + half + SPARE_M,
                ],
                half,
            ),
            side: -first.side as f32,
        })
    }

    /// Sets the lines' clock so that a train of the run comes to its first station at `clock_s`,
    /// which is on its way with the fly.
    pub fn expect(&mut self, run: usize, clock_s: f64) -> LineTrain {
        let mut train = LineTrain { run, number: 0 };
        if let Some(timetable) = &self.timetable {
            (train.number, self.ahead_s) = timetable.runs[run].joining(clock_s);
        }
        self.lent = Some(train);
        train
    }

    /// Keeps all the trains where they are for `by_s` more.
    pub fn hold(&mut self, by_s: f64) {
        self.ahead_s -= by_s;
    }

    pub fn lend(&mut self, train: LineTrain) -> Option<Running> {
        let lent = self.trains.remove(&train)?;
        self.lent = Some(train);
        Some(lent.running)
    }

    /// The train that was expected is here, its poses measured from `origin`.
    pub fn give(
        &mut self,
        commands: &mut Commands,
        train: LineTrain,
        mut running: Running,
        origin: DVec3,
        side: f32,
    ) {
        running.number = train.number;
        self.lent = None;
        let given = Train {
            running,
            leg: 0,
            origin,
            side,
        };
        if let Some(old) = self.trains.insert(train, given) {
            old.running.take_away(commands);
        }
    }

    /// It will not come after all.
    pub fn forget(&mut self) {
        self.lent = None;
    }
}

impl Timetable {
    /// The track as it is drawn along `way`: from where to where (m), with the middle of a train
    /// between those, which is `half` as long. The tunnel is at the end farther from that.
    fn track(&self, way: &OpenWay, [from, middle, to]: [f64; 3], half: f64) -> TrackEnd {
        let lowered = |p: DVec3| p - DVec3::Y * curvature_drop_m(p.xz().distance(self.center));
        let mut points: Vec<DVec3> = way.stretch(from, middle).into_iter().map(lowered).collect();
        let middle_m = points.windows(2).map(|w| w[0].distance(w[1])).sum();
        points.extend(way.stretch(middle, to).into_iter().skip(1).map(lowered));
        let ahead = to - middle > middle - from;
        let (long, tunnel, on) = if ahead {
            (to - middle, to, -1.0)
        } else {
            (middle - from, from, 1.0)
        };
        let steps = (0..(long - half).max(0.0) as usize).map(|i| i as f64);
        let covered = steps.take_while(|m| way.point(tunnel + on * m).1);
        TrackEnd {
            points,
            middle_m,
            spare_m: (long - half).max(0.0),
            covered_m: covered.last().unwrap_or(0.0),
        }
    }
}

impl Elevated {
    /// Whether any station is near.
    pub fn any(&self) -> bool {
        !self.stations.is_empty()
    }

    /// Takes everything down; whether there was anything.
    pub fn clear(&mut self, commands: &mut Commands) -> bool {
        let old = std::mem::take(self);
        let any = !old.stations.is_empty();
        for station in old.stations.into_values() {
            station.take_down(commands);
        }
        for train in old.trains.into_values() {
            train.running.take_away(commands);
        }
        any
    }

    /// What the fly meets at the stations by it.
    pub fn solid(&self) -> impl Iterator<Item = Obstacle> + '_ {
        let drawn = self.stations.values().filter_map(|s| s.drawn.as_ref());
        drawn.flat_map(|d| d.solid.iter().copied())
    }

    /// Takes note of where the tracks are laid now.
    pub fn follow(&mut self, commands: &mut Commands, lines: Option<&ElevatedLines>) {
        let Some(lines) = lines else {
            return;
        };
        let same = self
            .lines
            .as_ref()
            .is_some_and(|(_, rails)| Arc::ptr_eq(rails, &lines.rails));
        if same {
            return;
        }
        let (decks, rails) = (Arc::clone(&lines.decks), Arc::clone(&lines.rails));
        for drawn in self.stations.values_mut().filter_map(|s| s.drawn.as_mut()) {
            let anchor = anchor(&drawn.raised, &rails);
            drawn.anchor_m = anchor.local_m;
            commands.entity(drawn.root).insert(anchor);
        }
        let runs = self.timetable.as_ref().map(|t| Arc::clone(&t.runs));
        self.lines = Some((Arc::clone(&decks), Arc::clone(&rails)));
        self.looked_from = None;
        self.planning = Some(
            AsyncComputeTaskPool::get().spawn(async move { Timetable::new(runs, &decks, &rails) }),
        );
    }

    /// Starts building the stations the fly has come near and takes down those it has left, and
    /// draws what is built. Whether what the fly may meet has changed.
    pub fn build(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        paints: &Paints,
        scene: &TerrainScene,
        eye: DVec2,
    ) -> bool {
        let Some((decks, rails)) = &self.lines else {
            return false;
        };
        let moved = self
            .looked_from
            .is_none_or(|p| p.distance(eye) > LOOK_AGAIN_M);
        let mut changed = false;
        if moved {
            self.looked_from = Some(eye);
            let basis = scene.grid.spec.frame().basis();
            let mut old = std::mem::take(&mut self.stations);
            for (index, station, site) in near_by(&basis, decks.year, eye, FAR_M + KEEP_M) {
                let away = site.anchor.distance(eye);
                let mut own = match old.remove(&index) {
                    Some(own) => own,
                    None if away < FAR_M => Station::default(),
                    None => continue,
                };
                let is_near = own.drawn.as_ref().map(|d| d.near);
                let near = away < NEAR_M + if is_near == Some(true) { KEEP_M } else { 0.0 };
                if is_near != Some(near) && own.building.is_none() {
                    let laid = own.drawn.as_ref().map(|d| Arc::clone(&d.raised));
                    let (grid, settings) = (Arc::clone(&scene.grid), scene.settings);
                    let decks = Arc::clone(decks);
                    let sun = REGION_SUN_DIRECTION;
                    let task = async move {
                        let raised = laid.unwrap_or_else(|| {
                            let ground =
                                |p: DVec2| f64::from(drawn_ground_m(&grid, &settings, p.x, p.y, 0));
                            Arc::new(Raised::new(station, index, &site, &decks, ground))
                        });
                        let (model, solid) =
                            raised.build(station, Era { year: decks.year }, near, sun);
                        Built {
                            raised,
                            near,
                            model,
                            solid,
                        }
                    };
                    own.building = Some(AsyncComputeTaskPool::get().spawn(task));
                }
                self.stations.insert(index, own);
            }
            for station in old.into_values() {
                changed = true;
                station.take_down(commands);
            }
        }
        for station in self.stations.values_mut() {
            let Some(built) = finished(&mut station.building) else {
                continue;
            };
            let anchor = anchor(&built.raised, rails);
            let anchor_m = anchor.local_m;
            let root = commands
                .spawn((anchor, part(meshes.add(built.model.body), &paints.iron)))
                .id();
            if let Some(glow) = built.model.glow {
                commands.spawn((
                    part(meshes.add(glow), &paints.globes),
                    bevy::light::NotShadowCaster,
                    ChildOf(root),
                ));
            }
            if let Some(ads) = built.model.ads {
                commands.spawn((
                    part(meshes.add(ads), &paints.ads),
                    NotShadowCaster,
                    ChildOf(root),
                ));
            }
            let commuters = built
                .model
                .people
                .map(|people| Self::spawn_waiters(commands, meshes, paints, root, people));
            let clocks = if built.near {
                let year = decks.year;
                built.raised.clocks(Era { year })
            } else {
                Vec::new()
            };
            let drawn = Drawn {
                clocks: Clocks::new(clocks),
                raised: built.raised,
                near: built.near,
                // From farther off nothing of it can be met.
                solid: if built.near { built.solid } else { Vec::new() },
                root,
                anchor_m,
                commuters,
            };
            if let Some(old) = station.drawn.replace(drawn) {
                commands.entity(old.root).despawn();
            }
            // The fly may have come or gone meanwhile.
            self.looked_from = None;
            changed = true;
        }
        changed
    }

    fn spawn_waiters(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        paints: &Paints,
        root: Entity,
        mut people: PlatformPeople,
    ) -> StationCommuters {
        let shared = (
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
            VisibilityRange::abrupt(0.0, WAITERS_M),
        );
        let commuters =
            StationCommuters::spawn(commands, meshes, root, &mut people, true, WAITERS_M);
        if people.bodies.count_vertices() > 0 || !people.heads.is_empty() {
            let bodies = commands
                .spawn((
                    Mesh3d(meshes.add(people.bodies)),
                    daylit(),
                    Transform::default(),
                    Visibility::Inherited,
                    shared.clone(),
                    ChildOf(root),
                ))
                .id();
            for head in people.heads {
                commands.spawn((head_on(bodies, head), daylit(), shared.clone()));
            }
        }
        if let Some((print, mesh)) = people.news {
            commands.spawn((
                part(meshes.add(mesh), &paints.open_news),
                PrintedPage(print),
                NotShadowCaster,
                VisibilityRange::abrupt(0.0, WAITERS_M),
                ChildOf(root),
            ));
        }
        if let Some((print, mesh)) = people.covers {
            commands.spawn((
                part(meshes.add(mesh), &paints.open_covers),
                PrintedPage(print),
                NotShadowCaster,
                VisibilityRange::abrupt(0.0, WAITERS_M),
                ChildOf(root),
            ));
        }
        commuters
    }

    /// Steps articulated commuters on all drawn elevated stations against currently open trains.
    pub fn step_commuters(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        places: &mut Query<&mut Transform, With<CommuterPart>>,
        clock_s: f64,
        fly_car: Option<Entity>,
        dt: f32,
    ) {
        if self.timetable.is_none() {
            return;
        }
        let mut by_station: BTreeMap<usize, Vec<OpenTrain>> = BTreeMap::new();
        for (&key, train) in &self.trains {
            let Some((_, _, moment)) = self.moment(key, clock_s) else {
                continue;
            };
            let Stage::Standing(stood_s) = moment.stage else {
                continue;
            };
            let Some(station_idx) = moment.call.and_then(|c| c.station) else {
                continue;
            };
            let cars = train.running.open_cars();
            if cars.is_empty() {
                continue;
            }
            let id = ((key.run as u64) << 48)
                ^ ((moment.leg as u64) << 40)
                ^ ((station_idx as u64) << 24)
                ^ key.number;
            by_station
                .entry(station_idx)
                .or_default()
                .push(OpenTrain { id, stood_s, cars });
        }
        for (&station_idx, station) in &mut self.stations {
            let Some(drawn) = &mut station.drawn else {
                continue;
            };
            let Some(commuters) = &mut drawn.commuters else {
                continue;
            };
            let open = by_station
                .get(&station_idx)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            commuters.step(
                commands,
                meshes,
                places,
                drawn.root,
                drawn.anchor_m,
                open,
                fly_car,
                dt,
                |a, b, y, _| drawn.raised.clear_walk(a, b, y),
            );
        }
    }

    /// Moves the trains round the fly, which may be on one.
    pub fn run_trains(&mut self, frame: &mut Frame, aboard: Option<LineTrain>) {
        if let Some(timetable) = finished(&mut self.planning) {
            self.timetable = Some(timetable);
        }
        let Some(timetable) = &self.timetable else {
            return;
        };
        frame.yard.open(frame.era);
        let clock_s = frame.clock_s + self.ahead_s;
        let last_s = self.clock_s.replace(clock_s).unwrap_or(clock_s);
        let mut old = std::mem::take(&mut self.trains);
        for (index, run) in timetable.runs.iter().enumerate() {
            for moment in run.at(clock_s) {
                let Some(way) = &timetable.ways[index][moment.leg] else {
                    continue;
                };
                let key = LineTrain {
                    run: index,
                    number: moment.number,
                };
                if self.lent == Some(key) {
                    continue;
                }
                let middle = way.point(moment.nose_m - run.length_m() / 2.0).0;
                let known = old.contains_key(&key);
                let keep = if known { KEEP_M } else { 0.0 };
                if middle.distance(frame.eye) > TRAINS_M + keep {
                    continue;
                }
                let mut train = old.remove(&key);
                // Going back, its last car is the first.
                if let Some(turned) = train.as_mut().filter(|t| t.leg != moment.leg) {
                    turned.leg = moment.leg;
                    turned.running.go_back(frame.commands);
                }
                let going = Going {
                    run,
                    moment: &moment,
                    way,
                    center: timetable.center,
                    clock_s,
                    aboard: aboard == Some(key),
                };
                let Some(mut train) = train.or_else(|| going.spawn(frame, middle)) else {
                    continue;
                };
                going.place(frame, &mut train, last_s);
                self.trains.insert(key, train);
            }
        }
        for train in old.into_values() {
            train.running.take_away(frame.commands);
        }
        for (&index, station) in &mut self.stations {
            let Some(drawn) = &mut station.drawn else {
                continue;
            };
            let next = |platform| {
                arrivals::raised(index, &timetable.runs, platform, frame.era.year, clock_s)
            };
            let (commands, meshes) = (&mut *frame.commands, &mut *frame.meshes);
            let root = drawn.root;
            drawn
                .clocks
                .show(commands, meshes, frame.plain, root, clock_s, next);
        }
    }
}

/// Where a station is hung: as low as the tracks beside it are drawn.
fn anchor(raised: &Raised, rails: &Rails) -> ScatterAnchor {
    let away = raised.origin.xz().distance(rails.center);
    ScatterAnchor {
        local_m: raised.origin - DVec3::Y * curvature_drop_m(away),
    }
}

impl Station {
    fn take_down(self, commands: &mut Commands) {
        if let Some(drawn) = self.drawn {
            commands.entity(drawn.root).despawn();
        }
    }
}

/// A train on its way.
struct Going<'a> {
    run: &'a Run,
    moment: &'a Moment,
    way: &'a OpenWay,
    center: DVec2,
    /// The lines' clock.
    clock_s: f64,
    /// The fly is on it.
    aboard: bool,
}

impl Going<'_> {
    fn poses(&self, origin: DVec3) -> Vec<Pose> {
        let run = self.run;
        let cars = self
            .way
            .cars(run.stock, run.cars, self.moment.nose_m, origin);
        let lowered = cars.map(|mut pose| {
            let place = origin.xz() + pose.at.xz().as_dvec2();
            pose.at.y -= curvature_drop_m(place.distance(self.center)) as f32;
            // Whoever is on it sees it under a street too.
            pose.shown |= self.aboard;
            pose
        });
        lowered.collect()
    }

    /// Which side its platform is on, if it comes to one: 1 its right, -1 its left.
    fn side(&self) -> Option<f32> {
        let call = self.moment.call.filter(|c| c.station.is_some())?;
        Some(-call.side as f32)
    }

    fn spawn(&self, frame: &mut Frame, origin: DVec3) -> Option<Train> {
        let run = self.run;
        let consist = Consist {
            stock: run.stock,
            cars: run.cars,
            routes: &run.routes,
            number: self.moment.number,
            outdoors: true,
            origin,
        };
        let side = self.side().unwrap_or(1.0);
        let root = (
            ScatterAnchor { local_m: origin },
            // The anchor only moves what has a place.
            Transform::default(),
            bevy::camera::visibility::RenderLayers::layer(TERRAIN_LAYER),
        );
        let running = Running::spawn(frame, &consist, &self.poses(origin), side, root)?;
        Some(Train {
            running,
            leg: self.moment.leg,
            origin,
            side,
        })
    }

    fn place(&self, frame: &mut Frame, train: &mut Train, last_s: f64) {
        let (run, moment) = (self.run, self.moment);
        let poses = self.poses(train.origin);
        let eye = (frame.eye - train.origin).as_vec3();
        train.side = self.side().unwrap_or(train.side);
        let open = slide_m(run.stock) * moment.doors as f32;
        train.running.place(frame, eye, &poses, open, train.side);
        let near = nearest(&poses, eye);
        if f64::from(near.distance(eye)) > HEARD_M {
            train.running.hush(frame.commands);
            return;
        }
        let from = Heard {
            origin: train.origin,
            train: near,
            doors: near,
            level: 0.0,
        };
        train.running.sound(frame, run.stock, moment.stage, &from);
        from.doors(frame, run.sounds(moment.number, last_s, self.clock_s));
    }
}

#[cfg(test)]
mod tests;
