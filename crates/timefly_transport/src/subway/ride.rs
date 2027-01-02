//! Riding the trains. The fly is aboard as soon as it is in a car whose doors are open, and while
//! they are shut it stays there: it is taken along with the car ([`FlyCarry`]), whose walls are
//! all it meets.
//!
//! The trains of an underground station come out of the dark and go into it again, and those of an
//! elevated line end where its tracks go under. A ride joins them. As the doors shut at the last
//! station before the dark, the train is taken from there; the next one on its route is laid out though the fly is far off yet;
//! and a tunnel is made up from the one's tracks to the other's ([`Joined`]). There the train is
//! handed over, just as the clock would have had one come in ([`Trains::expect`],
//! [`Elevated::expect`]), so that whoever gets off leaves an ordinary train behind.
//!
//! Where two stations are far apart the middle of the tunnel is left out: nobody can tell in the
//! dark, and a long ride has nothing to see.
//!
//! [`FlyCarry`]: crate::application::flight::FlyCarry

use std::collections::BTreeMap;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Room;
use timefly_core::transport::elevated::trips::Hop;
use timefly_core::transport::routes::{Onward, Stop, arrives_on, onward};
use timefly_core::transport::subway::stations;
use timefly_core::transport::subway::trains::{STAND_S, Stage, Stock};
use timefly_railways::subway::trains::{Joined, STUB_M, TUBE_M, TrackEnd, Tunnel, tunnel};

use super::raised::{Departs, Elevated, LineTrain};
use super::trains::{CarPlace, Consist, Frame, Heard, Running, Trains};
use super::{Laid, Near, tunnel_part};
use crate::application::flight::Carry;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;

/// The most of a tunnel (m) that is gone through between its ends, and how much of it at either
/// end is as long as it is.
const LONGEST_M: f64 = 480.0;
const TRUE_M: f64 = 180.0;
/// A tunnel that turns back dives under the station it left by this much (m).
const UNDER_M: f64 = 11.0;
/// How far (m) from the fly the cars that stand by are solid to it.
const SOLID_M: f64 = 30.0;
/// How far (m) off the car's walls a fly that it takes along is kept.
const CLEAR_M: f32 = 0.12;
/// Farther than this (m) out of its car, the fly has been put somewhere else.
const LOST_M: f32 = 2.0;
/// The people in the cars come round again after a divisor of this many.
const ROUND: usize = 60;
/// How many pieces of the tunnel are drawn round the fly.
const PIECES: usize = 11;

type Stations = BTreeMap<&'static str, Near>;

/// The train the fly is on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    /// On a track of an underground station.
    Station { stop: &'static str, line: usize },
    /// On an elevated line.
    Line(LineTrain),
    /// Between two of those, on its own.
    Tunnel,
}

/// Where the fly is aboard, and where that takes it.
struct Seat {
    on: On,
    car: usize,
    /// Where the car was when the fly was last put in it.
    was: CarPlace,
    route: &'static str,
    /// Which train of the route it was at first, which tells its branches apart.
    branch: u64,
    /// The station it is at or came from last, and the one before.
    here: Option<Stop>,
    from: Option<Stop>,
    /// The one that has to be there before it leaves.
    next: Option<Stop>,
}

/// Where a train is handed over.
#[derive(Clone, Copy, Debug)]
enum To {
    Station { stop: &'static str, line: usize },
    Line(LineTrain),
}

/// A run through the dark from one line to the next.
struct Journey {
    running: Running,
    joined: Joined,
    cut: Cut,
    origin: DVec3,
    hop: Hop,
    /// When it sets off, and when it is there (s).
    began_s: f64,
    ends_s: f64,
    /// Which side its platform was on, and will be on.
    sides: [f32; 2],
    from: Option<&'static str>,
    to: To,
    /// What it is made up of where it goes to, if it is not yet that.
    becomes: Option<(Stock, usize, bool)>,
}

/// The pieces of the tunnel that are drawn.
struct Tube {
    root: Entity,
    pieces: Vec<Entity>,
    mouths: [Entity; 2],
}

#[derive(Default)]
pub(super) struct Ride {
    seat: Option<Seat>,
    journey: Option<Journey>,
    tube: Option<Tube>,
    clock_s: Option<f64>,
    dark: bool,
}

/// What the rides go between.
pub(super) struct Lines<'a> {
    pub near: &'a mut Stations,
    pub elevated: &'a mut Elevated,
}

impl Lines<'_> {
    /// An underground station that is laid out, with its trains and what they are drawn under.
    fn station(&mut self, stop: &str) -> Option<(&mut Trains, &Laid, Entity)> {
        let near = self.near.get_mut(stop)?;
        Some((near.trains.as_mut()?, near.laid.as_deref()?, near.inside?))
    }

    fn running(&self, on: On) -> Option<&Running> {
        match on {
            On::Station { stop, line } => self.near.get(stop)?.trains.as_ref()?.running(line),
            On::Line(train) => self.elevated.running(train),
            On::Tunnel => None,
        }
    }

    /// The trains at the stations and on the lines that the fly may board.
    pub fn open(&self) -> impl Iterator<Item = &Running> {
        self.trains()
            .map(|(_, running)| running)
            .filter(|running| running.open_side().is_some())
    }

    /// Every train that is drawn at a station or on a line.
    fn trains(&self) -> impl Iterator<Item = (On, &Running)> {
        let under = self.near.iter().flat_map(|(stop, near)| {
            let trains = near.trains.iter().flat_map(Trains::trains);
            trains.map(move |(line, r)| (On::Station { stop, line }, r))
        });
        let raised = self.elevated.running_trains();
        under.chain(raised.map(|(train, r)| (On::Line(train), r)))
    }
}

/// How much of the way between two stations is gone through.
#[derive(Clone, Copy, Debug)]
struct Cut {
    whole_m: f64,
    gone_m: f64,
    /// From here to there (m, of what is gone through) the rest is made up for.
    within_m: [f64; 2],
}

impl Cut {
    fn of(joined: &Joined) -> Self {
        let [from_m, to_m] = joined.middles;
        let whole_m = to_m - from_m;
        let [out, into] = joined.tunnel.map(|t| t - from_m);
        // The open air and the ends of the tunnel are as long as they are.
        let before = out + TRUE_M;
        let after = whole_m - into + TRUE_M;
        Self {
            whole_m,
            gone_m: whole_m.min(before + LONGEST_M + after),
            within_m: [before, before + LONGEST_M],
        }
    }

    /// How far along (m) one is that has gone `m`.
    fn at(&self, m: f64) -> f64 {
        let left_out = self.whole_m - self.gone_m;
        if left_out <= 0.0 {
            return m;
        }
        let [from, to] = self.within_m;
        let t = ((m - from) / (to - from)).clamp(0.0, 1.0);
        m + left_out * t * t * (3.0 - 2.0 * t)
    }
}

/// The direction from one stop to another, east and north.
fn toward(from: Stop, to: Stop) -> DVec2 {
    (to.place() - from.place()).normalize_or_zero()
}

impl Seat {
    /// Where its train goes on to, that leaves in the direction `ahead` (east and north).
    fn onward(&self, frame: &Frame, ahead: DVec2) -> Option<(Stop, Onward)> {
        let here = self.here?;
        let year = frame.era.year;
        Some((
            here,
            onward(self.route, self.branch, year, here, ahead, self.from)?,
        ))
    }
}

impl Journey {
    /// How far (m) along the tunnel's way the train's middle is at `clock_s`, how far it seems to
    /// have come, and what it is doing.
    fn at(&self, clock_s: f64) -> (f64, f64, Stage) {
        let s = clock_s - self.began_s;
        let from_m = self.joined.middles[0];
        if s < 0.0 {
            return (from_m, 0.0, Stage::Standing(STAND_S + s));
        }
        let (m, _, stage) = self.hop.at(s.min(self.hop.takes_s()));
        (from_m + self.cut.at(m), m, stage)
    }

    fn cars_m(&self) -> f64 {
        self.running.stock.length_m()
    }

    /// Once it is far in, the train becomes what runs where it goes to. The fly's `car` keeps its
    /// place; which one it is now.
    fn change(&mut self, frame: &mut Frame, seat: &mut Seat, middle_m: f64) {
        let Some((stock, cars, outdoors)) = self.becomes else {
            return;
        };
        let count = self.running.len();
        let place = self.running.turned(seat.car);
        let place = match place {
            p if p + 1 == count => cars - 1,
            p => p.min(cars - 2),
        };
        let poses = self.poses(stock, cars, middle_m);
        let consist = Consist {
            stock,
            cars,
            routes: &[seat.route],
            // The same people are in the fly's car, if it is of the same kind.
            number: self.running.number + (ROUND + seat.car - place) as u64,
            outdoors,
            origin: self.origin,
        };
        let root = (
            ScatterAnchor {
                local_m: self.origin,
            },
            Transform::default(),
            RenderLayers::layer(TERRAIN_LAYER),
        );
        let Some(mut next) = Running::spawn(frame, &consist, &poses, self.sides[1], root) else {
            return;
        };
        let eye = (frame.eye - self.origin).as_vec3();
        next.place(frame, eye, &poses, 0.0, self.sides[1]);
        if let Some(now) = next.place_of(place) {
            seat.was.yaw = now.yaw;
            seat.was.pitch = now.pitch;
        }
        seat.car = place;
        std::mem::replace(&mut self.running, next).take_away(frame.commands);
        self.becomes = None;
    }

    fn poses(
        &self,
        stock: Stock,
        cars: usize,
        middle_m: f64,
    ) -> Vec<timefly_railways::subway::trains::Pose> {
        let nose = middle_m + cars as f64 * stock.length_m() / 2.0;
        let way = &self.joined.way;
        way.cars(stock, cars, nose, self.origin).collect()
    }
}

impl Ride {
    /// Ends it, wherever the fly is.
    pub fn clear(&mut self, commands: &mut Commands) {
        if let Some(journey) = self.journey.take() {
            journey.running.take_away(commands);
        }
        if let Some(tube) = self.tube.take() {
            commands.entity(tube.root).despawn();
        }
        self.seat = None;
        self.clock_s = None;
        self.dark = false;
    }

    /// Whether the fly is in the tunnel between two stations, a car's length or more from its
    /// ends.
    pub fn is_dark(&self) -> bool {
        self.dark
    }

    /// Whether the fly is in a train.
    pub fn is_aboard(&self) -> bool {
        self.seat.is_some()
    }

    /// The underground station that the train goes to next: it has to be there in time.
    pub fn wanted(&self) -> Option<usize> {
        if let Some(journey) = &self.journey {
            let To::Station { stop, .. } = journey.to else {
                return None;
            };
            return stations().iter().position(|s| s.stop == stop);
        }
        match self.seat.as_ref()?.next? {
            Stop::Under(index) => Some(index),
            Stop::Raised(_) => None,
        }
    }

    /// The elevated train that the fly is on.
    pub fn line_train(&self) -> Option<LineTrain> {
        match self.seat.as_ref()?.on {
            On::Line(train) => Some(train),
            _ => None,
        }
    }

    /// The rider-parent entity of the car the fly is currently aboard, if any.
    pub fn fly_car(&self, lines: &Lines) -> Option<Entity> {
        let seat = self.seat.as_ref()?;
        let running = match (seat.on, &self.journey) {
            (On::Tunnel, Some(journey)) => &journey.running,
            (on, _) => lines.running(on)?,
        };
        running.riders_entity(seat.car)
    }

    /// Whether the train goes through the end of the tunnels of the station `stop` now.
    pub fn goes_through(&self, stop: &str) -> bool {
        self.journey.as_ref().is_some_and(|j| {
            j.from == Some(stop) || matches!(j.to, To::Station { stop: to, .. } if to == stop)
        })
    }

    /// Hands the train over where it has come to its end, and takes it from where it leaves.
    pub fn hand_on(&mut self, frame: &mut Frame, lines: &mut Lines) {
        let last_s = self.clock_s.replace(frame.clock_s);
        let passed_s = frame.clock_s - last_s.unwrap_or(frame.clock_s);
        // The fly was put somewhere else: there is no more train for it.
        if self.seat.is_none()
            && let Some(journey) = self.journey.take()
        {
            journey.running.take_away(frame.commands);
            match journey.to {
                To::Station { stop, line } => {
                    if let Some((trains, ..)) = lines.station(stop) {
                        trains.forget(line);
                    }
                }
                To::Line(_) => lines.elevated.forget(),
            }
        }
        if self
            .journey
            .as_ref()
            .is_some_and(|j| frame.clock_s >= j.ends_s)
        {
            self.arrive(frame, lines);
        }
        let Some(seat) = &mut self.seat else {
            return;
        };
        match seat.on {
            On::Tunnel => {}
            On::Station { stop, line } => {
                let clock_s = frame.clock_s;
                let Some((trains, laid, _)) = lines.station(stop) else {
                    return;
                };
                let Some(Stop::Under(index)) = seat.here else {
                    return;
                };
                let service = trains.service(line);
                let ahead = service.ahead(&stations()[index].halls[service.hall]);
                if seat.next.is_none() {
                    seat.next = seat.onward(frame, ahead).map(|(_, on)| on.next);
                }
                let Some(stood_s) = trains.departing(line, clock_s) else {
                    return;
                };
                let end = Leaving {
                    end: trains.rails(line, &laid.plan),
                    origin: laid.plan.origin,
                    began_s: clock_s + STAND_S - stood_s,
                    from_stand: true,
                    side: trains.side(line),
                    ahead,
                };
                if trains.running(line).is_none() {
                    return;
                }
                match end.plan(frame, seat, lines) {
                    Some(plan) => {
                        let lent = lines.station(stop).and_then(|(t, ..)| t.lend(line));
                        self.journey =
                            lent.map(|running| plan.with(frame, seat, lines, running, Some(stop)));
                    }
                    // The next station is not there yet.
                    None => {
                        if let Some((trains, ..)) = lines.station(stop) {
                            trains.hold(line, passed_s);
                        }
                    }
                }
            }
            On::Line(train) => {
                if let Some(at) = lines.elevated.calls_at(train, frame.clock_s) {
                    let at = Stop::Raised(at);
                    if seat.here != Some(at) {
                        seat.from = seat.here.replace(at);
                        seat.next = None;
                    }
                }
                if let (Some(Stop::Raised(here)), None) = (seat.here, seat.next)
                    && lines.elevated.is_last(train, here, frame.clock_s)
                {
                    let ahead = seat.from.map(|f| toward(f, Stop::Raised(here)));
                    let on = seat.onward(frame, ahead.unwrap_or(DVec2::X));
                    seat.next = on.map(|(_, on)| on.next);
                }
                let Some(departs) = lines.elevated.departing(train, frame.clock_s) else {
                    return;
                };
                let Some((end, side)) = lines.elevated.leaving(train, frame.clock_s) else {
                    return;
                };
                let n = end.points.len();
                let out = end.points[n - 1] - end.points[n - 2];
                let end = Leaving {
                    origin: end.points[0],
                    end,
                    began_s: match departs {
                        Departs::Standing(s) => frame.clock_s + STAND_S - s,
                        Departs::Running => frame.clock_s,
                    },
                    from_stand: matches!(departs, Departs::Standing(_)),
                    side,
                    ahead: DVec2::new(out.x, -out.z).normalize_or_zero(),
                };
                match end.plan(frame, seat, lines) {
                    Some(plan) => {
                        let lent = lines.elevated.lend(train);
                        self.journey =
                            lent.map(|running| plan.with(frame, seat, lines, running, None));
                    }
                    None => lines.elevated.hold(passed_s),
                }
            }
        }
        if let Some(journey) = &mut self.journey
            && seat.on != On::Tunnel
        {
            seat.on = On::Tunnel;
            let origin = journey.origin;
            journey.running.measure_from(frame.commands, origin);
            journey.running.set_out(frame.commands);
        }
    }

    fn arrive(&mut self, frame: &mut Frame, lines: &mut Lines) {
        let (Some(journey), Some(seat)) = (self.journey.take(), &mut self.seat) else {
            return;
        };
        match journey.to {
            To::Station { stop, line } => {
                if let Some((trains, laid, inside)) = lines.station(stop) {
                    trains.give(frame.commands, line, journey.running, &laid.plan, inside);
                    seat.on = On::Station { stop, line };
                } else {
                    journey.running.take_away(frame.commands);
                    self.seat = None;
                }
            }
            To::Line(train) => {
                let running = journey.running;
                lines.elevated.give(
                    frame.commands,
                    train,
                    running,
                    journey.origin,
                    journey.sides[1],
                );
                seat.on = On::Line(train);
            }
        }
    }

    /// Draws the train that goes through the dark, and the tunnel round the one the fly is on.
    pub fn draw(&mut self, frame: &mut Frame, lines: &Lines) {
        let mut around = None;
        self.dark = false;
        if let (Some(journey), Some(seat)) = (&mut self.journey, &mut self.seat) {
            let (middle_m, seems_m, stage) = journey.at(frame.clock_s);
            let [out, into] = journey.joined.tunnel;
            let past_half = middle_m > (out + into) / 2.0;
            if past_half {
                journey.change(frame, seat, middle_m);
            }
            let (stock, cars) = (journey.running.stock, journey.running.len());
            let mut poses = journey.poses(stock, cars, middle_m);
            if !journey.running.outdoors {
                // It darkens as it leaves the station's lamps.
                let long = journey.cars_m();
                for (i, pose) in poses.iter_mut().enumerate() {
                    let at = middle_m + ((cars as f64 - 1.0) / 2.0 - i as f64) * long;
                    let past = (at - out).min(into - at) / long + 0.5;
                    pose.lit = (1.0 - past).clamp(0.0, 1.0) as f32;
                }
            }
            let eye = (frame.eye - journey.origin).as_vec3();
            let side = journey.sides[usize::from(past_half)];
            journey.running.place(frame, eye, &poses, 0.0, side);
            let ear = super::trains::nearest(&poses, eye);
            let from = Heard {
                origin: journey.origin,
                train: ear,
                doors: ear,
                level: 0.0,
            };
            journey.running.sound(frame, stock, stage, &from);
            let place = journey.running.turned(seat.car);
            let rider = middle_m + ((cars as f64 - 1.0) / 2.0 - place as f64) * journey.cars_m();
            let stub = |station: bool| if station { STUB_M } else { 0.0 };
            let ends = [
                out + stub(journey.from.is_some()),
                into - stub(matches!(journey.to, To::Station { .. })),
            ];
            let long = journey.cars_m();
            self.dark = (ends[0] + long..ends[1] - long).contains(&rider);
            around = Some((rider, seems_m, ends));
        }
        match (around, &self.journey) {
            (Some((rider, seems_m, ends)), Some(journey)) => {
                let way = &journey.joined.way;
                let point = |s: f64| way.point(s).0;
                let shown = |s: f64| (ends[0]..ends[1]).contains(&s);
                let tube = self.tube.get_or_insert_with(|| Tube::spawn(frame));
                tube.place(frame, journey.origin, rider, seems_m, point, shown);
                tube.open_at(frame, journey.origin, ends, point);
            }
            _ => {
                let covered = self.seat.as_ref().and_then(|seat| {
                    let On::Line(train) = seat.on else {
                        return None;
                    };
                    let running = lines.running(seat.on)?;
                    let place = running.turned(seat.car) as f64 + 0.5;
                    let (way, nose_m) = lines.elevated.way_of(train, frame.clock_s)?;
                    Some((way, nose_m - place * running.stock.length_m()))
                });
                if let Some((way, rider)) =
                    covered.filter(|(way, at)| way.is_covered(at - 70.0, at + 70.0))
                {
                    let point = |s: f64| way.point(s).0;
                    let shown = |s: f64| way.point(s).1;
                    let tube = self.tube.get_or_insert_with(|| Tube::spawn(frame));
                    tube.place(frame, point(rider), rider, rider, point, shown);
                    tube.shut(frame);
                } else if let Some(tube) = self.tube.take() {
                    frame.commands.entity(tube.root).despawn();
                }
            }
        }
    }

    /// The fly is where its own wings took it: takes it along with its car, sees it aboard, or
    /// lets it go.
    pub fn follow(&mut self, frame: &Frame, lines: &Lines) -> Option<Carry> {
        let fly = frame.eye;
        let running = |ride: &Self| -> Option<CarPlace> {
            let seat = ride.seat.as_ref()?;
            let running = match (seat.on, &ride.journey) {
                (On::Tunnel, Some(journey)) => &journey.running,
                (on, _) => lines.running(on)?,
            };
            running.place_of(seat.car)
        };
        let now = running(self);
        let Some(seat) = &mut self.seat else {
            self.board(frame, lines);
            return None;
        };
        let train = match (seat.on, &self.journey) {
            (On::Tunnel, Some(journey)) => Some(&journey.running),
            (on, _) => lines.running(on),
        };
        let (Some(now), Some(train)) = (now, train) else {
            self.seat = None;
            return None;
        };
        let cabin = train.cabin(seat.car);
        let own = seat.was.inside(fly);
        let shut = train.open_side().is_none();
        let kept = cabin.keep(own, CLEAR_M);
        let stays = cabin.holds(own) || shut && kept.distance(own) < LOST_M;
        if !stays {
            self.seat = None;
            return None;
        }
        let own = if shut { kept } else { own };
        let yaw = (now.yaw - seat.was.yaw).rem_euclid(std::f32::consts::TAU);
        let yaw = if yaw > std::f32::consts::PI {
            yaw - std::f32::consts::TAU
        } else {
            yaw
        };
        seat.was = now;
        let pos_m = now.outside(own);
        (pos_m.distance(fly) > 1e-6 || yaw != 0.0).then_some(Carry { pos_m, yaw })
    }

    /// The fly is aboard once it is in a car with open doors.
    fn board(&mut self, frame: &Frame, lines: &Lines) {
        let seat = lines.trains().find_map(|(on, running)| {
            running.open_side()?;
            let (car, was) = (0..running.len())
                .filter_map(|i| Some((i, running.place_of(i)?)))
                .find(|(i, place)| running.cabin(*i).holds(place.inside(frame.eye)))?;
            let (route, here) = match on {
                On::Station { stop, line } => {
                    let service = lines.near.get(stop)?.trains.as_ref()?.service(line);
                    let route = service.routes[running.number as usize % service.routes.len()];
                    let index = stations().iter().position(|s| s.stop == stop)?;
                    (route, Some(Stop::Under(index)))
                }
                On::Line(train) => {
                    let here = lines.elevated.calls_at(train, frame.clock_s);
                    (lines.elevated.route(train)?, here.map(Stop::Raised))
                }
                On::Tunnel => return None,
            };
            Some(Seat {
                on,
                car,
                was,
                route,
                branch: running.number,
                here,
                from: None,
                next: None,
            })
        });
        self.seat = seat;
    }

    /// The room of the car that the fly is in.
    pub fn room(&self, lines: &Lines) -> Option<Room> {
        let seat = self.seat.as_ref()?;
        let running = match (seat.on, &self.journey) {
            (On::Tunnel, Some(journey)) => &journey.running,
            (on, _) => lines.running(on)?,
        };
        let cabin = running.cabin(seat.car);
        let end = |x: f32| seat.was.outside(Vec3::new(x, 0.0, 0.0));
        Some(Room {
            ends: [end(cabin.low.x), end(cabin.high.x)],
            half_width_m: cabin.high.z.into(),
            height_m: cabin.high.y.into(),
        })
    }

    /// Whether the doors of its car are shut.
    pub fn is_shut_in(&self, lines: &Lines) -> bool {
        self.seat.as_ref().is_some_and(|seat| {
            let running = lines.running(seat.on);
            running.is_none_or(|r| r.open_side().is_none())
        })
    }

    /// Whether the train goes through the dark, where the station `stop` is not to be seen.
    pub fn passes(&self, stop: &str) -> bool {
        self.journey.is_some() && !self.goes_through(stop)
    }

    /// The walls of the fly's car, and of those that stand by.
    pub fn walls(&self, lines: &Lines, fly: DVec3) -> Vec<Obstacle> {
        let mut found = Vec::new();
        let mut add = |running: &Running, car: usize| {
            let Some(place) = running.place_of(car) else {
                return;
            };
            for block in running.blocks(car) {
                found.push(Obstacle::OrientedBox {
                    centre_m: place.outside(block.centre),
                    half_m: block.half,
                    yaw: place.yaw,
                });
            }
        };
        let own = self.seat.as_ref().map(|s| (s.on, s.car));
        let shut_in = self.is_shut_in(lines);
        if let (Some((On::Tunnel, car)), Some(journey)) = (own, &self.journey) {
            add(&journey.running, car);
        }
        for (on, running) in lines.trains() {
            for car in 0..running.len() {
                let near = running
                    .place_of(car)
                    .is_some_and(|p| p.at.distance(fly) < SOLID_M);
                let stands_by = near && running.still && !shut_in;
                if own == Some((on, car)) || stands_by {
                    add(running, car);
                }
            }
        }
        // On a line over the street, what there is beside its open doors.
        if let Some(On::Line(train)) = own.map(|(on, _)| on)
            && lines
                .running(On::Line(train))
                .is_some_and(|r| r.open_side().is_some())
        {
            let near = |o: &Obstacle| o.ground_distance_m(fly.xz()) < SOLID_M;
            found.extend(lines.elevated.solid().filter(near));
        }
        found
    }
}

/// The end of the tracks that a train leaves by.
struct Leaving {
    end: TrackEnd,
    origin: DVec3,
    began_s: f64,
    from_stand: bool,
    side: f32,
    /// East and north.
    ahead: DVec2,
}

/// A journey but for its train.
struct Plan {
    joined: Joined,
    cut: Cut,
    origin: DVec3,
    hop: Hop,
    began_s: f64,
    sides: [f32; 2],
    to: To,
    next: Stop,
    stock: Stock,
    cars: usize,
    outdoors: bool,
}

impl Leaving {
    /// The way on to the next station, once that is there and so are its trains.
    fn plan(self, frame: &mut Frame, seat: &Seat, lines: &mut Lines) -> Option<Plan> {
        let (here, on) = seat.onward(frame, self.ahead)?;
        let came = toward(here, on.next);
        let (to, end, side, stock, cars) = match on.next {
            Stop::Under(index) => {
                let stop = stations()[index].stop.as_str();
                let (trains, laid, _) = lines.station(stop)?;
                let goes = on.after.map_or(came, |after| toward(on.next, after));
                let services = trains.services();
                let line = arrives_on(index, &services, seat.route, came, goes)?;
                let service = trains.service(line);
                (
                    To::Station { stop, line },
                    trains.rails(line, &laid.plan),
                    trains.side(line),
                    service.stock,
                    service.cars,
                )
            }
            Stop::Raised(next) => {
                let mut ways = vec![(next, came)];
                if let Stop::Raised(here) = here {
                    ways.push((here, -self.ahead));
                }
                return self.up_to(frame, seat, lines, &ways);
            }
        };
        frame.yard.fleet(stock, frame.era, frame.meshes)?;
        Some(self.join(on.next, to, end, side, (stock, cars, false)))
    }

    /// Up onto the line that comes to the first of these stations, in that direction (east and
    /// north), that any does.
    fn up_to(
        self,
        frame: &mut Frame,
        seat: &Seat,
        lines: &mut Lines,
        ways: &[(usize, DVec2)],
    ) -> Option<Plan> {
        let (index, joins) = ways
            .iter()
            .find_map(|(i, goes)| Some((*i, lines.elevated.joins(*i, seat.route, *goes)?)))?;
        frame.yard.fleet(joins.stock, frame.era, frame.meshes)?;
        // Which train of the line it is depends on when it is there: `with` sees to that.
        let train = LineTrain {
            run: joins.run,
            number: 0,
        };
        Some(self.join(
            Stop::Raised(index),
            To::Line(train),
            joins.end,
            joins.side,
            (joins.stock, joins.cars, true),
        ))
    }

    fn join(
        self,
        next: Stop,
        to: To,
        end: TrackEnd,
        side: f32,
        (stock, cars, outdoors): (Stock, usize, bool),
    ) -> Plan {
        let into = end.points[1] - end.points[0];
        let into = DVec2::new(into.x, -into.z).normalize_or_zero();
        let sag = if self.ahead.dot(into) < -0.2 {
            UNDER_M
        } else {
            0.0
        };
        let joined = Joined::new(self.end, end, sag);
        let cut = Cut::of(&joined);
        Plan {
            hop: Hop {
                way_m: cut.gone_m,
                from_stand: self.from_stand,
                to_stand: true,
            },
            joined,
            cut,
            origin: self.origin,
            began_s: self.began_s,
            sides: [self.side, side],
            to,
            next,
            stock,
            cars,
            outdoors,
        }
    }
}

impl Plan {
    fn with(
        self,
        frame: &Frame,
        seat: &mut Seat,
        lines: &mut Lines,
        running: Running,
        from: Option<&'static str>,
    ) -> Journey {
        let began_s = self.began_s.max(frame.clock_s);
        let ends_s = began_s + self.hop.takes_s();
        let to = match self.to {
            To::Station { stop, line } => {
                if let Some((trains, ..)) = lines.station(stop) {
                    trains.expect(line, seat.route, ends_s);
                }
                self.to
            }
            To::Line(train) => To::Line(lines.elevated.expect(train.run, ends_s)),
        };
        if seat.here != Some(self.next) {
            seat.from = seat.here.replace(self.next);
        }
        seat.next = None;
        let becomes = (self.stock, self.cars, self.outdoors);
        let is = (running.stock, running.len(), running.outdoors);
        Journey {
            running,
            joined: self.joined,
            cut: self.cut,
            origin: self.origin,
            hop: self.hop,
            began_s,
            ends_s,
            sides: self.sides,
            from,
            to,
            becomes: (becomes != is).then_some(becomes),
        }
    }
}

impl Tube {
    fn spawn(frame: &mut Frame) -> Self {
        let Tunnel {
            piece,
            lamps,
            mouth,
        } = tunnel();
        let [piece, lamps, mouth] = [piece, lamps, mouth].map(|m| frame.meshes.add(m));
        let root = frame
            .commands
            .spawn((
                ScatterAnchor::default(),
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        let commands = &mut *frame.commands;
        let mut hang = |mesh: &Handle<Mesh>, under, shown| {
            let drawn = tunnel_part(mesh.clone(), frame.plain);
            let under = ChildOf(under);
            commands.spawn((drawn, NotShadowCaster, shown, under)).id()
        };
        let pieces: Vec<Entity> = (0..PIECES)
            .map(|_| hang(&piece, root, Visibility::Hidden))
            .collect();
        for &piece in &pieces {
            hang(&lamps, piece, Visibility::Inherited);
        }
        let mouths = [0, 1].map(|_| hang(&mouth, root, Visibility::Hidden));
        Self {
            root,
            pieces,
            mouths,
        }
    }

    /// Sets the pieces along the way round `rider`, so that they have gone by `seems_m`.
    fn place(
        &self,
        frame: &mut Frame,
        origin: DVec3,
        rider: f64,
        seems_m: f64,
        point: impl Fn(f64) -> DVec3,
        shown: impl Fn(f64) -> bool,
    ) {
        frame
            .commands
            .entity(self.root)
            .insert(ScatterAnchor { local_m: origin });
        let half = TUBE_M / 2.0;
        for (i, &piece) in self.pieces.iter().enumerate() {
            let k = i as f64 - (PIECES as f64 - 1.0) / 2.0;
            let s = rider + k * TUBE_M - seems_m.rem_euclid(TUBE_M);
            let mut entity = frame.commands.entity(piece);
            if shown(s - half) && shown(s + half) {
                let at = lying(point(s - half) - origin, point(s + half) - origin);
                entity.insert((at, Visibility::Inherited));
            } else {
                entity.insert(Visibility::Hidden);
            }
        }
    }

    /// The walls round its two mouths.
    fn open_at(
        &self,
        frame: &mut Frame,
        origin: DVec3,
        ends: [f64; 2],
        point: impl Fn(f64) -> DVec3,
    ) {
        for (mouth, s) in self.mouths.into_iter().zip(ends) {
            let at = lying(point(s - 0.5) - origin, point(s + 0.5) - origin);
            let mut entity = frame.commands.entity(mouth);
            entity.insert((at, Visibility::Inherited));
        }
    }

    fn shut(&self, frame: &mut Frame) {
        for mouth in self.mouths {
            frame.commands.entity(mouth).insert(Visibility::Hidden);
        }
    }
}

/// Along the line from `a` to `b`, in its middle.
fn lying(a: DVec3, b: DVec3) -> Transform {
    let dir = (b - a).as_vec3();
    let turn = Quat::from_rotation_y((-dir.z).atan2(dir.x))
        * Quat::from_rotation_z(dir.y.atan2(dir.x.hypot(dir.z)));
    Transform::from_translation(((a + b) / 2.0).as_vec3()).with_rotation(turn)
}

#[cfg(test)]
mod tests;
