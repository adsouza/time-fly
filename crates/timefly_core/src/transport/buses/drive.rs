//! How the buses drive: they keep left, slow for bends, pull up at stops and lights, wait behind
//! one another and pick a way on at each junction. Pure motion over the region's frame; the scene
//! says where the drawn road is ([`Roads`]) and draws the buses where [`Bus::pose`] puts them.
use std::collections::VecDeque;

use bevy_math::{DVec2, DVec3};

use super::lights::{Light, Lights};
use super::{Network, Run};
use crate::region::frame::FrameBasis;

mod fleet;
mod track;

pub use fleet::{Fleet, REACH_M};
use track::Track;

/// A bus's length, and how far apart its axles are, about its middle (m).
pub const LENGTH_M: f64 = 10.9;
pub const WHEELBASE_M: f64 = 5.4;
/// From its front to its front axle (m).
const OVERHANG_M: f64 = (LENGTH_M - WHEELBASE_M) / 2.0;

/// The speeds (m/s) buses drive at on a clear road: up to 20 mph, most of London's limit.
const CRUISE: [f64; 2] = [7.4, 8.9];
const SPEED_UP: f64 = 1.0;
/// How a bus slows for what it sees coming, and the hardest it brakes (m/s²).
const SLOW_DOWN: f64 = 1.2;
const BRAKE: f64 = 2.6;
/// A bus this near (m) where it should halt has halted.
const HALTED_M: f64 = 0.3;
/// How far ahead (m) a bus lays its way, and how far before a junction it makes up its mind: far
/// enough for the lights to change before it has to slow.
const LAID_M: f64 = 160.0;
const DECIDE_M: f64 = 95.0;
/// How often a bus stops at a stop it comes to, and at lights.
const STOPS: f64 = 0.75;
const WAITS: f64 = 0.55;
/// How long (s) it stands at a stop, and at a red light before it asks for green.
const AT_STOP_S: [f64; 2] = [6.0, 14.0];
const AT_RED_S: [f64; 2] = [2.0, 9.0];
/// The gap (m) a bus leaves to the one it halts behind.
const GAP_M: f64 = 3.0;
/// How far ahead it looks for one: this many steps of so many metres.
const SEEN_STEPS: u32 = 50;
const SEEN_STEP_M: f64 = 2.0;
/// After standing this long (s) behind another bus, one drives on regardless.
const PATIENCE_S: f64 = 45.0;

/// After standing this long (s) at a junction where other buses stand, one drives past them if
/// it can: they may be waiting for each other.
const SQUEEZE_S: f64 = 18.0;

/// The roads as they are drawn.
pub trait Roads {
    /// The height (m) of the road at `at` that runs along `way` (either way), the nearest to
    /// height `from` where one lies over another. `None` where none is drawn.
    fn height_m(&self, at: DVec2, way: DVec2, from: Option<f64>) -> Option<f64>;
}

/// What the buses drive in: their streets, the region's frame and the drawn roads.
pub struct World<'a, R> {
    pub net: &'a Network,
    pub basis: &'a FrameBasis,
    pub roads: &'a R,
}

/// A run of numbers that look drawn at random, the same every time from one seed.
#[derive(Clone, Debug)]
pub(crate) struct Dice(pub(crate) u64);

impl Dice {
    /// The next number, from 0 up to 1.
    pub(crate) fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z >> 40) as f64 / (1u64 << 24) as f64
    }

    pub(crate) fn between(&mut self, [low, high]: [f64; 2]) -> f64 {
        low + (high - low) * self.roll()
    }

    /// Which of `weights` comes up.
    pub(crate) fn pick(&mut self, weights: impl Iterator<Item = f64> + Clone) -> Option<usize> {
        let mut left = self.roll() * weights.clone().sum::<f64>();
        let mut last = None;
        for (k, w) in weights.enumerate() {
            last = Some(k);
            left -= w;
            if left < 0.0 {
                break;
            }
        }
        last
    }
}

/// A junction or crossing on a bus's way.
#[derive(Clone, Debug, PartialEq)]
struct Gate {
    /// Where the bus's front halts, and where its back is clear again (marks on its track).
    stop: usize,
    clear: usize,
    /// The places it takes up.
    places: Vec<DVec2>,
    /// Its lights: where they are, and the way the bus comes to them.
    lights: Vec<(DVec2, DVec2)>,
    mind: Option<Mind>,
}

/// What a bus has made up its mind to do at some lights.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Mind {
    /// How long (s) it still means to stand at them: not at all if it means to drive through.
    wait: f64,
    /// Of two buses that come to the same lights, the one with the lower number has its way.
    ticket: u64,
}

/// Where a bus may have to halt, as a mark on its track.
#[derive(Clone, Debug, PartialEq)]
enum Halt {
    Stop { mark: usize, wait: f64 },
    Gate(Gate),
}

impl Halt {
    fn mark(&self) -> usize {
        match self {
            Halt::Stop { mark, .. } => *mark,
            Halt::Gate(gate) => gate.stop,
        }
    }
}

/// Where a bus stands: the ground under its middle and the way it faces, a unit vector.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Pose {
    pub at: DVec3,
    pub ahead: DVec3,
}

/// One bus on the road.
#[derive(Clone, Debug)]
pub struct Bus {
    pub id: u32,
    track: Track,
    halts: VecDeque<Halt>,
    /// The junctions it is in the middle of.
    inside: Vec<Gate>,
    /// Where its front is (m along its track).
    front_m: f64,
    speed: f64,
    cruise: f64,
    /// How long (s) it has stood behind another bus, and stood at all.
    held_up: f64,
    idle: f64,
    dice: Dice,
}

/// The rest of the traffic as one bus sees it.
struct Traffic<'a> {
    lights: &'a mut Lights,
    /// The places buses on the move are in the middle of, and those where one stands.
    taken: Vec<DVec2>,
    stood_in: Vec<DVec2>,
    /// The places whose lights other buses have in hand, with their tickets.
    in_hand: Vec<(DVec2, u64)>,
    tickets: &'a mut u64,
    others: Vec<Pose>,
    /// Those of them that stand.
    standing: Vec<Pose>,
}

/// Places nearer than this (m) are one junction.
const ONE_PLACE_M: f64 = 12.0;

/// Two buses whose lights are nearer than this (m) may be at one set of them.
const ONE_SET_M: f64 = super::lights::REACH_M;

fn meet(a: &[DVec2], b: &[DVec2], within_m: f64) -> bool {
    a.iter()
        .any(|p| b.iter().any(|q| p.distance(*q) < within_m))
}

/// The fastest (m/s) a bus may go to halt within `left` metres.
fn halting(left: f64) -> f64 {
    if left < HALTED_M {
        0.0
    } else {
        (2.0 * SLOW_DOWN * left).sqrt()
    }
}

impl Bus {
    /// A bus `at` metres along `run`, if the road there is drawn.
    fn new<R: Roads>(id: u32, run: Run, at: f64, world: &World<R>, dice: Dice) -> Option<Bus> {
        let mut bus = Bus {
            id,
            track: Track::new(run, world)?,
            halts: VecDeque::new(),
            inside: Vec::new(),
            front_m: 0.0,
            speed: 0.0,
            cruise: 0.0,
            held_up: 0.0,
            idle: 0.0,
            dice,
        };
        bus.cruise = bus.dice.between(CRUISE);
        bus.lay(world);
        bus.front_m = at + OVERHANG_M;
        let front = bus.front_m;
        if bus.track.end_m() < front + 40.0 {
            return None;
        }
        // What it has passed already.
        while bus.next_halt_m().is_some_and(|m| m < front) {
            if let Some(Halt::Gate(gate)) = bus.halts.pop_front() {
                bus.inside.push(gate);
            }
        }
        let left = bus.next_halt_m().map_or(f64::MAX, |m| m - front);
        bus.speed = bus.cruise.min(bus.track.limit(front)).min(halting(left));
        Some(bus)
    }

    /// Lays its way on until it reaches far enough ahead, or no way on is drawn.
    fn lay<R: Roads>(&mut self, world: &World<R>) {
        while self.track.end_m() < self.front_m + LAID_M {
            if !self.track.extend(world, &mut self.dice, &mut self.halts) {
                break;
            }
        }
    }

    fn next_halt_m(&self) -> Option<f64> {
        self.track.at_mark(self.halts.front()?.mark())
    }

    /// Where it stands: its axles are on its track.
    pub fn pose(&self) -> Pose {
        let axle = self.front_m - OVERHANG_M;
        let [front, back] = [axle, axle - WHEELBASE_M].map(|m| self.track.point(m));
        Pose {
            at: (front + back) * 0.5,
            ahead: (front - back).normalize_or(DVec3::X),
        }
    }

    /// Its speed (m/s).
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Whether its way ends just ahead: the road beyond isn't drawn.
    fn stranded(&self) -> bool {
        self.track.end_m() < self.front_m + 5.0
    }

    fn step<R: Roads>(&mut self, dt: f64, world: &World<R>, traffic: &mut Traffic) {
        self.lay(world);
        let ahead = self.gap_m(&traffic.others);
        self.held_up = if ahead < 1.0 { self.held_up + dt } else { 0.0 };
        let gap = if self.held_up > PATIENCE_S {
            f64::MAX
        } else {
            ahead
        };
        let most = self
            .cruise
            .min(self.track.limit(self.front_m))
            .min(halting(gap))
            .min(self.for_halts(dt, ahead, traffic));
        self.speed = most.clamp(
            (self.speed - BRAKE * dt).max(0.0),
            self.speed + SPEED_UP * dt,
        );
        self.idle = if self.speed < 0.05 {
            self.idle + dt
        } else {
            0.0
        };
        self.front_m += self.speed * dt;
        let back = self.front_m - LENGTH_M;
        let track = &self.track;
        self.inside
            .retain(|g| track.at_mark(g.clear).is_none_or(|m| m > back));
        self.forget_passed();
    }

    /// Drops the track well behind it.
    fn forget_passed(&mut self) {
        self.track.forget(self.front_m - LENGTH_M - 30.0);
    }

    /// The fastest it may go for the stop or junction ahead, which it stands at as long as it
    /// means to. `gap` is how far ahead another bus is.
    fn for_halts(&mut self, dt: f64, gap: f64, traffic: &mut Traffic) -> f64 {
        let Some(left) = self.next_halt_m().map(|m| m - self.front_m) else {
            return f64::MAX;
        };
        let standing = left < HALTED_M * 2.0 && self.speed < 0.1;
        let slowest_m = self.speed * self.speed / (2.0 * BRAKE);
        let stood = if standing { dt } else { 0.0 };
        let squeeze = self.idle > SQUEEZE_S && self.fits_past(&traffic.standing);
        match self.halts.front_mut() {
            Some(Halt::Stop { wait, .. }) => {
                *wait -= stood;
                if *wait > 0.0 {
                    return halting(left);
                }
                self.halts.pop_front();
            }
            Some(Halt::Gate(gate)) if left < DECIDE_M => {
                // The first bus of a queue asks.
                if gap > left {
                    gate.ask(traffic, &mut self.dice, stood);
                }
                if !gate.open(traffic, squeeze) {
                    return halting(left);
                }
                // Too near to stop any more: the junction is its own.
                if left < HALTED_M + slowest_m + self.speed * dt {
                    self.inside.push(gate.clone());
                    self.halts.pop_front();
                }
            }
            _ => {}
        }
        f64::MAX
    }

    /// Whether it can get through the junction ahead without touching the buses that stand
    /// about it.
    fn fits_past(&self, standing: &[Pose]) -> bool {
        let Some(Halt::Gate(gate)) = self.halts.front() else {
            return false;
        };
        let through = self.track.at_mark(gate.clear).unwrap_or(f64::MAX) - self.front_m;
        let steps = (through.min(100.0) / SEEN_STEP_M).ceil() as u32;
        (0..=steps).all(|k| {
            let p = self.track.point(self.front_m + f64::from(k) * SEEN_STEP_M);
            standing.iter().all(|bus| {
                let along = (p - bus.at).dot(bus.ahead);
                let body = LENGTH_M / 2.0 - 1.3;
                let nearest = bus.at + bus.ahead * along.clamp(-body, body);
                (p - nearest).truncate_height().length() > 2.8
            })
        })
    }

    /// How far (m) it can drive before it is right behind another bus.
    fn gap_m(&self, others: &[Pose]) -> f64 {
        let front = self.track.point(self.front_m);
        let in_way = |other: &&Pose| {
            (0..SEEN_STEPS).any(|k| {
                let (p, way) = self
                    .track
                    .point_and_way(self.front_m + f64::from(k) * SEEN_STEP_M);
                way.dot(other.ahead.truncate_height()) > 0.3
                    && (other.at - p).truncate_height().length() < 3.0
            })
        };
        others
            .iter()
            .filter(|o| o.at.distance(front) < SEEN_STEP_M * f64::from(SEEN_STEPS))
            .filter(in_way)
            .map(|o| (o.at - o.ahead * (LENGTH_M / 2.0)).distance(front) - GAP_M)
            .fold(f64::MAX, f64::min)
            .max(0.0)
    }
}

/// A point's place on the ground.
trait OnGround {
    fn truncate_height(self) -> DVec2;
}

impl OnGround for DVec3 {
    fn truncate_height(self) -> DVec2 {
        DVec2::new(self.x, self.z)
    }
}

impl Gate {
    /// Makes up the bus's mind about these lights the first time, and has them change to suit
    /// it, unless another bus has them in hand. `stood` is how long (s) the bus stood at them
    /// since the last time.
    fn ask(&mut self, traffic: &mut Traffic, dice: &mut Dice, stood: f64) {
        if self.lights.is_empty() {
            return;
        }
        let mine = self.mind.map_or(u64::MAX, |m| m.ticket);
        let before = traffic.in_hand.iter().filter(|(_, ticket)| *ticket < mine);
        let before: Vec<DVec2> = before.map(|(at, _)| *at).collect();
        if meet(&self.places, &before, ONE_SET_M) {
            return;
        }
        let mind = self.mind.get_or_insert_with(|| {
            *traffic.tickets += 1;
            Mind {
                wait: if dice.roll() < WAITS {
                    dice.between(AT_RED_S)
                } else {
                    0.0
                },
                ticket: *traffic.tickets,
            }
        });
        mind.wait -= stood;
        let go = mind.wait <= 0.0;
        traffic.lights.ask(&self.lights, go);
    }

    /// Whether the bus may drive in: its lights are green and no other bus is in the middle, or
    /// only ones it can `squeeze` past.
    fn open(&self, traffic: &Traffic, squeeze: bool) -> bool {
        let taken = |places| meet(&self.places, places, ONE_PLACE_M);
        let mut seen = traffic.lights.seen(&self.lights);
        seen.all(|light| light == Light::Green)
            && !taken(&traffic.taken)
            && (squeeze || !taken(&traffic.stood_in))
    }
}

#[cfg(test)]
mod tests;
