//! The work of one crane, as a pure function of time: where its spreader hangs, where its two
//! trucks and its yard crane are, and what holds each container.
//!
//! The crane unloads [`JOBS`] containers from one bay of the ship, one every [`BEAT_S`], and its
//! trucks take them to the yard crane, which stacks them. Then everything goes back aboard the
//! other way about, and the round begins again. A truck meets the crane on one beat and the yard
//! crane on the next, so two trucks keep both going. Both cranes swing alike all the time; only
//! which half of the swing carries a container changes. What is stacked last is fetched first.
//!
//! In the berth's axes ([`super`]); a container's place is the middle of its underside.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy_math::{Vec2, Vec3};

use super::{BAY_M, Berth, DECK_M, QUAY_LANE_M, STACK, STRIP_M, TALL_M};
use crate::transport::trucks::Tractor;

/// How many containers go ashore and back in a round.
pub const JOBS: u32 = 24;
/// How long a crane takes for each (s).
pub const BEAT_S: f64 = 70.0;
/// Beats in a round: those spent on the ship's containers, and the trucks' way there and back.
const ROUND: u32 = 2 * JOBS + 4;
/// How long a round takes (s).
pub const ROUND_S: f64 = ROUND as f64 * BEAT_S;

/// The moments of a beat (s): the crane has gone down over the ship or the stack, holds on or
/// lets go, is up again, is over the truck, is down on it, holds on or lets go, is up, and is
/// back where it began at the end of the beat.
const DOWN: f32 = 10.0;
const GRIP: f32 = 11.25;
const LIFT: f32 = 12.5;
const UP: f32 = 22.5;
const OVER: f32 = 35.5;
const LANDED: f32 = 45.5;
const RELEASE: f32 = 46.75;
const FREE: f32 = 48.0;
const CLEAR: f32 = 56.0;
/// While a truck stands under a crane, and how long it takes to get up to speed (s).
const STOPS: f32 = 41.5;
const GOES: f32 = 49.5;
const RAMP: f32 = 7.0;

/// A trailer's bed over the road (m), and how far behind its pin the container's middle is.
pub const BED_M: f32 = 1.2;
pub const BEHIND_PIN_M: f32 = 5.195;
/// How far the trucks' lanes are to either side of their crane (m), and how tight they turn.
const HALF_LOOP_M: f32 = STRIP_M / 2.0 - 8.0;
const TURN_M: f32 = 12.0;
/// How far a crane lifts a container over what it passes (m).
const OVER_M: f32 = 2.5;

/// The work at one of a berth's cranes.
#[derive(Copy, Clone, Debug)]
pub struct Work<'a> {
    pub berth: &'a Berth,
    /// Where along the berth the crane stands (m).
    pub x: f32,
    beat: u32,
    /// How far into the beat (s).
    into: f32,
}

/// Where a container is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// In its place aboard, which stays the same.
    Ship,
    Crane,
    Truck(usize),
    YardCrane,
    Yard,
}

/// Where something is, and which way it points (rad, about `y`; 0 is along the quay).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    pub yaw: f32,
}

/// Where a truck's two halves are, as the trucks on the highways: the tractor by the ground
/// under its front axle, the trailer by that under its pin.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rig {
    pub tractor: Spot,
    pub trailer: Spot,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far (0 to 1) something has gone `t` seconds after it set off, when it takes `whole`
/// seconds and `RAMP` of them to get up to speed, and to slow down.
fn driven(t: f32, whole: f32) -> f32 {
    let t = t.clamp(0.0, whole);
    let fast = 1.0 / (whole - RAMP);
    let from_rest = |t: f32| {
        if t < RAMP {
            fast * t * t / (2.0 * RAMP)
        } else {
            fast * (t - RAMP / 2.0)
        }
    };
    if t < whole / 2.0 {
        from_rest(t)
    } else {
        1.0 - from_rest(whole - t)
    }
}

/// The container that a crane handles over the ship or the stack on a beat which is `beat` beats
/// after its first: each in turn, and later the last one first, `apart` beats after.
fn turn(beat: u32, first: u32, apart: u32) -> Option<u32> {
    let out = (beat + ROUND - first) % ROUND;
    if out < JOBS {
        return Some(out);
    }
    let back = (beat + ROUND - first - apart) % ROUND;
    (back < JOBS).then(|| JOBS - 1 - back)
}

/// A crane's swing: the height it travels at, and the two places it goes down to.
struct Swing {
    travel: f32,
    from: (Vec3, bool),
    truck: (Vec3, bool),
    next: Vec3,
}

impl Swing {
    /// Where the container under its spreader is, or would be, `t` seconds into the beat.
    fn at(&self, t: f32) -> Vec3 {
        let ((from, down), (truck, load)) = (self.from, self.truck);
        let level = |p: Vec3, used: bool| if used { p.y } else { self.travel };
        let dip = |p: Vec3, used: bool, share: f32| {
            p.with_y(self.travel + (level(p, used) - self.travel) * share)
        };
        let across = |a: Vec3, b: Vec3, share: f32| a.lerp(b, share).with_y(self.travel);
        match t {
            t if t < LIFT => dip(from, down, ease(t / DOWN)),
            t if t < UP => dip(from, down, 1.0 - ease((t - LIFT) / (UP - LIFT))),
            t if t < OVER => across(from, truck, ease((t - UP) / (OVER - UP))),
            t if t < FREE => dip(truck, load, ease((t - OVER) / (LANDED - OVER))),
            t if t < CLEAR => dip(truck, load, 1.0 - ease((t - FREE) / (CLEAR - FREE))),
            t => across(
                truck,
                self.next,
                ease((t - CLEAR) / (BEAT_S as f32 - CLEAR)),
            ),
        }
    }
}

impl<'a> Work<'a> {
    /// The work at the berth's crane number `crane`, `t` seconds after some moment that is the
    /// same for all. Every crane is somewhere else in its round.
    pub fn at(berth: &'a Berth, crane: usize, t: f64) -> Work<'a> {
        let x = berth.cranes().nth(crane).unwrap_or(0.0);
        // Neighbours are a good third of a beat apart, and early in the first half of a round,
        // so a new arrival sees ships unloaded.
        let ahead = f64::from(berth.seed % 97) * 1.7
            + crane as f64 * (3.0 + 0.37) * BEAT_S
            + f64::from(berth.seed >> 8 & 7) * BEAT_S;
        let t = (t + ahead).rem_euclid(ROUND_S);
        let beat = (t / BEAT_S) as u32 % ROUND;
        Work {
            berth,
            x,
            beat,
            into: (t - f64::from(beat) * BEAT_S) as f32,
        }
    }

    /// Container `i`'s places abreast and up: aboard, and in the yard.
    pub fn places(&self, i: u32) -> [[u32; 2]; 2] {
        let [rows, tiers] = self.berth.class.work;
        // The highest first aboard, the lowest first in the yard.
        let deck = self.berth.class.tiers;
        debug_assert!(rows * tiers == JOBS && STACK[0] * STACK[1] == JOBS);
        [
            [i % rows, deck - 1 - i / rows],
            [i % STACK[0], i / STACK[0]],
        ]
    }

    fn aboard(&self, i: u32) -> Vec3 {
        self.berth.on_deck(self.x, self.places(i)[0])
    }

    fn stacked(&self, i: u32) -> Vec3 {
        self.berth.in_yard(self.x, self.places(i)[1])
    }

    /// What holds container `i`.
    pub fn held(&self, i: u32) -> Held {
        let now = self.beat as f32 * BEAT_S as f32 + self.into;
        let then = |beat: u32, moment: f32| beat as f32 * BEAT_S as f32 + moment;
        // Out: aboard until the crane takes it, and so on; and back.
        let back = JOBS + 2 + (JOBS - 1 - i);
        let changes = [
            (then(i, GRIP), Held::Ship),
            (then(i, RELEASE), Held::Crane),
            (then(i + 1, RELEASE), Held::Truck(i as usize % 2)),
            (then(i + 2, GRIP), Held::YardCrane),
            (then(back, GRIP), Held::Yard),
            (then(back, RELEASE), Held::YardCrane),
            (
                then(back + 1, RELEASE),
                Held::Truck((back + 1) as usize % 2),
            ),
            (then(back + 2, GRIP), Held::Crane),
        ];
        changes
            .into_iter()
            .find(|(until, _)| now < *until)
            .map_or(Held::Ship, |(_, held)| held)
    }

    /// Where container `i` is.
    pub fn container(&self, i: u32) -> Spot {
        let still = |at: Vec3, yaw: f32| Spot { at, yaw };
        match self.held(i) {
            Held::Ship => still(self.aboard(i), 0.0),
            Held::Crane => still(self.crane(), 0.0),
            Held::Truck(k) => {
                let trailer = self.truck(k, Tractor::CabOver).trailer;
                let back = Vec3::new(trailer.yaw.cos(), 0.0, -trailer.yaw.sin()) * -BEHIND_PIN_M;
                still(trailer.at + back + Vec3::Y * BED_M, trailer.yaw)
            }
            // The trucks come past the stack the other way.
            Held::YardCrane => still(self.yard_crane(), PI),
            Held::Yard => still(self.stacked(i), PI),
        }
    }

    /// The underside of what hangs, or would hang, from the crane's spreader.
    pub fn crane(&self) -> Vec3 {
        let ship = |beat| turn(beat % ROUND, 0, JOBS + 4);
        let truck = Vec3::new(self.x, DECK_M + BED_M, QUAY_LANE_M);
        let loads = turn(self.beat, 0, JOBS + 3).is_some();
        let class = self.berth.class;
        self.swing(
            class.hatch + class.tiers as f32 * TALL_M + OVER_M,
            [ship(self.beat), ship(self.beat + 1)],
            |i| self.aboard(i),
            (truck, loads),
        )
    }

    /// The same of the yard crane's.
    pub fn yard_crane(&self) -> Vec3 {
        let stack = |beat| turn(beat % ROUND, 2, JOBS);
        let truck = Vec3::new(self.x, DECK_M + BED_M, self.berth.yard_lane());
        let loads = turn(self.beat, 1, JOBS + 1).is_some();
        self.swing(
            DECK_M + STACK[1] as f32 * TALL_M + OVER_M,
            [stack(self.beat), stack(self.beat + 1)],
            |i| self.stacked(i),
            (truck, loads),
        )
    }

    /// A crane in between stands over the first of the containers it will handle next.
    fn swing(
        &self,
        travel: f32,
        [now, next]: [Option<u32>; 2],
        place: impl Fn(u32) -> Vec3,
        truck: (Vec3, bool),
    ) -> Vec3 {
        let idle = if self.beat >= JOBS && self.beat < JOBS + 8 {
            JOBS - 1
        } else {
            0
        };
        Swing {
            travel,
            from: (place(now.unwrap_or(idle)), now.is_some()),
            truck,
            next: place(next.unwrap_or(idle)),
        }
        .at(self.into)
    }

    /// Where truck `k` of the two is.
    pub fn truck(&self, k: usize, tractor: Tractor) -> Rig {
        let lane = Loop {
            x: self.x,
            near: QUAY_LANE_M,
            far: self.berth.yard_lane(),
        };
        // It meets the crane on the beats that are `k` over an even number.
        let odd = (self.beat as usize + k) % 2 == 1;
        let whole = BEAT_S as f32 - (GOES - STOPS);
        let half = |t: f32| driven(t, whole);
        let (from, share) = if self.into < STOPS {
            (!odd, half(self.into + BEAT_S as f32 - GOES))
        } else {
            (odd, half(self.into - GOES))
        };
        let turns = share + if from { 1.0 } else { 0.0 };
        let shape = tractor.shape();
        let s = turns * lane.length() / 2.0 + BEHIND_PIN_M;
        let [front, pin, axle] =
            [shape.pin as f32, 0.0, -shape.trailer as f32].map(|ahead| lane.point(s + ahead));
        let part = |at: Vec2, back: Vec2, front: Vec2| {
            let ahead = front - back;
            Spot {
                at: Vec3::new(at.x, DECK_M, at.y),
                yaw: (-ahead.y).atan2(ahead.x),
            }
        };
        Rig {
            tractor: part(front, pin, front),
            trailer: part(pin, axle, pin),
        }
    }
}

/// The trucks' way round: along the quay under the crane, back to the yard crane and past it the
/// other way, its corners rounded.
struct Loop {
    x: f32,
    near: f32,
    far: f32,
}

impl Loop {
    /// The straights along the quay and away from it (m).
    fn sides(&self) -> [f32; 2] {
        [
            2.0 * (HALF_LOOP_M - TURN_M),
            self.near - self.far - 2.0 * TURN_M,
        ]
    }

    fn length(&self) -> f32 {
        let [along, away] = self.sides();
        2.0 * (along + away) + 2.0 * PI * TURN_M
    }

    /// The place (`x`, `z`) `s` metres on from the crane.
    fn point(&self, s: f32) -> Vec2 {
        let half = self.length() / 2.0;
        let s = s.rem_euclid(2.0 * half);
        let middle = Vec2::new(self.x, (self.near + self.far) / 2.0);
        if s >= half {
            return 2.0 * middle - self.point(s - half);
        }
        let [along, away] = self.sides();
        let bend = FRAC_PI_2 * TURN_M;
        let edge = Vec2::new(self.x + HALF_LOOP_M, self.near);
        let round = |s: f32, centre: Vec2, from: f32| {
            let (sin, cos) = (from - s / TURN_M).sin_cos();
            centre + Vec2::new(cos, sin) * TURN_M
        };
        let s = s - along / 2.0;
        if s < 0.0 {
            return Vec2::new(edge.x - TURN_M + s, self.near);
        }
        if s < bend {
            return round(s, edge - TURN_M, FRAC_PI_2);
        }
        let s = s - bend;
        if s < away {
            return Vec2::new(edge.x, self.near - TURN_M - s);
        }
        let s = s - away;
        if s < bend {
            return round(s, Vec2::new(edge.x - TURN_M, self.far + TURN_M), 0.0);
        }
        Vec2::new(edge.x - TURN_M - (s - bend), self.far)
    }
}

/// How many bays of a yard crane's block stand to either side of the one it works.
pub const SIDE_BAYS: i32 = ((HALF_LOOP_M - TURN_M / 2.0) / BAY_M) as i32;

#[cfg(test)]
mod tests {
    use super::super::{BIG, Class, SMALL};
    use super::*;
    use bevy_math::DVec2;

    fn berth(class: Class, depth_m: f32) -> Berth {
        Berth {
            id: 1,
            seed: 0,
            origin: DVec2::ZERO,
            along: DVec2::X,
            out: DVec2::Y,
            length_m: 340.0,
            depth_m,
            class,
            empty: false,
        }
    }

    fn moments() -> impl Iterator<Item = f64> {
        (0..(ROUND_S * 2.0) as usize).map(|k| k as f64 * 0.5)
    }

    #[test]
    fn a_container_never_jumps() {
        for b in [berth(SMALL, 300.0), berth(BIG, 300.0), berth(BIG, 120.0)] {
            for i in [0, 1, 11, 12, JOBS - 1] {
                let mut last = Work::at(&b, 1, -0.5).container(i);
                for t in moments() {
                    let work = Work::at(&b, 1, t);
                    let now = work.container(i);
                    let gone = now.at.distance(last.at);
                    assert!(gone < 4.0, "{i} at {t} went {gone}: {:?}", work.held(i));
                    last = now;
                }
            }
        }
    }

    #[test]
    fn nothing_holds_two_containers_and_no_two_share_a_place() {
        let b = berth(BIG, 300.0);
        for t in moments().step_by(9) {
            let work = Work::at(&b, 0, t);
            let all: Vec<_> = (0..JOBS)
                .map(|i| (work.held(i), work.container(i).at))
                .collect();
            for (k, (held, at)) in all.iter().enumerate() {
                for (other, place) in &all[..k] {
                    let still = matches!(held, Held::Ship | Held::Yard);
                    assert!(still || held != other, "{t}: two on {held:?}");
                    assert!(at.distance(*place) > 2.0, "{t}: {held:?} in {other:?}");
                }
            }
        }
    }

    #[test]
    fn what_stands_on_deck_or_in_the_yard_has_something_under_it() {
        let b = berth(SMALL, 300.0);
        for t in moments().step_by(20) {
            let work = Work::at(&b, 0, t);
            for i in 0..JOBS {
                let (held, side) = (work.held(i), usize::from(work.held(i) == Held::Yard));
                let [row, tier] = work.places(i)[side];
                let lowest = if side == 1 {
                    0
                } else {
                    SMALL.tiers - SMALL.work[1]
                };
                if !matches!(held, Held::Ship | Held::Yard) || tier == lowest {
                    continue;
                }
                let under = (0..JOBS).find(|&j| work.places(j)[side] == [row, tier - 1]);
                assert_eq!(work.held(under.unwrap()), held, "{t}: {i} floats");
            }
        }
    }

    #[test]
    fn both_trucks_are_always_busy_and_never_meet() {
        let b = berth(BIG, 300.0);
        let mut loaded = 0;
        for t in moments() {
            let work = Work::at(&b, 0, t);
            let [p, q] = [0, 1].map(|k| work.truck(k, Tractor::Conventional));
            assert!(p.trailer.at.distance(q.trailer.at) > 60.0, "{t}");
            for rig in [p, q] {
                let pin = rig.tractor.at.distance(rig.trailer.at);
                assert!((5.3..5.8).contains(&pin), "{pin}");
            }
            loaded += (0..JOBS)
                .filter(|&i| matches!(work.held(i), Held::Truck(_)))
                .count();
        }
        // Nearly half of the time each: out with a load, back empty.
        let share = loaded as f64 / (2.0 * moments().count() as f64);
        assert!((0.42..0.5).contains(&share), "{share}");
    }

    #[test]
    fn a_truck_stands_still_while_a_crane_is_down_on_it() {
        let b = berth(BIG, 300.0);
        for t in moments() {
            let (now, next) = (Work::at(&b, 0, t), Work::at(&b, 0, t + 0.5));
            let low = |w: &Work| w.crane().y < DECK_M + BED_M + 3.5;
            if !low(&now) || !low(&next) || now.beat != next.beat {
                continue;
            }
            let k = now.beat as usize % 2;
            let at = |w: &Work| w.truck(k, Tractor::CabOver).trailer.at;
            assert!(at(&now).distance(at(&next)) < 1e-3, "{t}");
            assert!((at(&now).x - BEHIND_PIN_M - now.x).abs() < 1e-3);
        }
    }
}
