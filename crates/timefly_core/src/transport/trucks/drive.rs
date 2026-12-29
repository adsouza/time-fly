//! How the trucks drive, and the cars that drive themselves among them: they keep to their lanes,
//! slow for bends, keep their distance, and let each other in where a slip road joins. Pure motion over the region's frame; the scene draws
//! the trucks where [`Truck::rig`] puts them.
use bevy_math::DVec3;

use super::highways::{Network, Run};
use super::{Manners, Tractor};
use crate::transport::buses::cars::Car;
use crate::transport::buses::drive::Dice;
use crate::transport::buses::kinds::{Kind, Mix};

mod fleet;
mod track;

pub use fleet::{Fleet, REACH_M};
use track::Track;

/// How a truck speeds up, slows for what it sees coming, and brakes at the hardest (m/s²).
const SPEED_UP: f64 = 0.5;
/// A car speeds up like this, and cruises at these speeds (m/s) about the 65 mph that most cities'
/// freeways allow.
const CAR_SPEEDS_UP: f64 = 1.4;
const CAR_CRUISE: [f64; 2] = [27.0, 29.5];
const SLOW_DOWN: f64 = 1.3;
const BRAKE: f64 = 3.0;
/// The gap (m) a truck leaves to one it halts behind, and how far behind it stays (s) on the
/// move.
const GAP_M: f64 = 5.0;
const BEHIND_S: f64 = 1.4;
/// How far ahead (m) it looks for others on its own way, and for a place where others join it.
const SEEN_M: f64 = 240.0;
const JOINS_M: f64 = 400.0;
/// A truck whose back is this near (m) a truck's line is in its lane.
const IN_LANE_M: f64 = 2.8;

/// A truck's measurements (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shape {
    /// From its bumper to its front axle.
    pub overhang: f64,
    /// From there to the middle of the driven axles, and to the pin the trailer turns on.
    pub wheelbase: f64,
    pub pin: f64,
    /// From the pin back to the middle of the trailer's axles.
    pub trailer: f64,
    /// The whole truck.
    pub length: f64,
}

impl Tractor {
    pub fn shape(self) -> Shape {
        match self {
            Tractor::Conventional => Shape {
                overhang: 1.2,
                wheelbase: 6.0,
                pin: 5.7,
                trailer: 9.4,
                length: 18.3,
            },
            Tractor::CabOver => Shape {
                overhang: 1.4,
                wheelbase: 3.7,
                pin: 3.1,
                trailer: 8.2,
                length: 15.9,
            },
        }
    }
}

/// What drives a highway.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Vehicle {
    Truck(Tractor),
    /// It is all tractor: its trailer is where that is.
    Car(Car),
}

impl Vehicle {
    pub fn shape(self) -> Shape {
        match self {
            Vehicle::Truck(tractor) => tractor.shape(),
            Vehicle::Car(car) => {
                let build = Kind::Car(car).build();
                Shape {
                    overhang: build.front_m,
                    wheelbase: build.wheelbase_m,
                    pin: 0.0,
                    trailer: build.wheelbase_m,
                    length: build.length_m,
                }
            }
        }
    }

    pub fn is_car(self) -> bool {
        matches!(self, Vehicle::Car(_))
    }
}

/// Where a part of a truck stands: a point on the road, and the unit vectors ahead and to the
/// right along it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Pose {
    pub at: DVec3,
    pub ahead: DVec3,
    pub right: DVec3,
}

/// Where a truck is: its tractor by the ground under its front axle, its trailer by that under
/// the pin it turns on.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rig {
    pub tractor: Pose,
    pub trailer: Pose,
}

/// What the trucks drive in.
pub struct World<'a> {
    pub net: &'a Network,
    pub manners: Manners,
    /// The most trucks at once.
    pub most: usize,
    /// The cars among them, and the most of those at once.
    pub cars: Mix,
    pub most_cars: usize,
    /// Whether the player could see something at a place appear or vanish.
    pub seen: &'a dyn Fn(DVec3) -> bool,
}

/// One truck on the road, or one car.
#[derive(Clone, Debug)]
pub struct Truck {
    pub id: u32,
    pub vehicle: Vehicle,
    track: Track,
    /// Where its front is (m along its track).
    front_m: f64,
    speed: f64,
    cruise: f64,
    dice: Dice,
}

/// What the others see of a truck.
#[derive(Clone, Debug)]
struct Seen {
    id: u32,
    back: DVec3,
    ahead: DVec3,
    speed: f64,
    length: f64,
    /// The runs it is about to join others on, with its lane there and how far (m) it still has
    /// to go. It holds its place until its back is there.
    joins: Vec<(track::Join, f64)>,
}

/// The fastest (m/s) a truck may go with one at `speed` in front, `gap` metres off.
fn following(gap: f64, speed: f64) -> f64 {
    let t = SLOW_DOWN * BEHIND_S;
    let room = t * t + speed * speed + 2.0 * SLOW_DOWN * (gap - GAP_M);
    (room.max(0.0).sqrt() - t).max(0.0)
}

impl Truck {
    /// A truck or car whose front is `at` metres along `run` in lane `lane`.
    fn new(
        (id, vehicle): (u32, Vehicle),
        (run, at, lane): (Run, f64, u8),
        world: &World,
        good: &[bool],
        mut dice: Dice,
    ) -> Option<Truck> {
        let length = vehicle.shape().length;
        let cruise = match vehicle {
            Vehicle::Truck(_) => world.manners.cruise,
            Vehicle::Car(_) => CAR_CRUISE,
        };
        let start = (at - length - 25.0).max(0.0);
        let mut truck = Truck {
            id,
            vehicle,
            track: Track::new((run, start, lane), world),
            front_m: at - start,
            speed: 0.0,
            cruise: dice.between(cruise),
            dice,
        };
        truck.track.lay(truck.front_m, world, good, &mut truck.dice);
        if truck.front_m < length + 1.0 || truck.track.end_m() < truck.front_m + 100.0 {
            return None;
        }
        truck.speed = truck.cruise.min(truck.track.limit(truck.front_m));
        Some(truck)
    }

    /// Its speed (m/s).
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Where it is: every axle is on its line.
    pub fn rig(&self) -> Rig {
        let shape = self.vehicle.shape();
        let front = self.front_m - shape.overhang;
        let pin = front - shape.pin;
        Rig {
            tractor: self.track.pose(front, shape.wheelbase),
            trailer: self.track.pose(pin, shape.trailer),
        }
    }

    /// Whether it stands where its road ends.
    fn stranded(&self) -> bool {
        self.speed < 0.5 && self.track.end_m() < self.front_m + 12.0
    }

    fn seen(&self) -> Seen {
        let length = self.vehicle.shape().length;
        let back = self.front_m - length;
        let (back, _) = self.track.point_and_way(back);
        Seen {
            id: self.id,
            back,
            ahead: self.rig().trailer.ahead,
            speed: self.speed,
            length,
            joins: self.track.joins(self.front_m, length).collect(),
        }
    }

    fn step(&mut self, dt: f64, world: &World, good: &[bool], others: &[Seen]) {
        self.track.lay(self.front_m, world, good, &mut self.dice);
        let end = following(self.track.end_m() - self.front_m, 0.0);
        let most = self
            .cruise
            .min(self.track.limit(self.front_m))
            .min(end)
            .min(self.behind(others));
        let speed_up = if self.vehicle.is_car() {
            CAR_SPEEDS_UP
        } else {
            SPEED_UP
        };
        self.speed = most.clamp(
            (self.speed - BRAKE * dt).max(0.0),
            self.speed + speed_up * dt,
        );
        self.front_m += self.speed * dt;
        self.front_m -= self.track.forget(self.front_m - 40.0);
    }

    /// The fastest it may go for the trucks before it: those in its lane, and those that will be
    /// where another road joins its own.
    fn behind(&self, others: &[Seen]) -> f64 {
        let length = self.vehicle.shape().length;
        let mine: Vec<_> = self.track.joins(self.front_m, length).collect();
        let front = self.track.point_and_way(self.front_m).0;
        let mut most = f64::MAX;
        for other in others.iter().filter(|o| o.id != self.id) {
            if other.back.distance_squared(front) < SEEN_M * SEEN_M
                && let Some(gap) = self.track.gap_m(self.front_m, other)
            {
                most = most.min(following(gap, other.speed));
            }
            for (join, left) in &mine {
                let theirs = other.joins.iter().find(|(j, _)| j.meets(join));
                if let Some((_, first)) = theirs
                    && *left < JOINS_M
                    && (*first, other.id) < (*left, self.id)
                {
                    let gap = left - first - other.length;
                    most = most.min(following(gap, other.speed));
                }
            }
        }
        most
    }
}

#[cfg(test)]
mod tests;
