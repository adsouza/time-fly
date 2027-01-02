//! The subway's trains: where their cars stand on a station's tracks ([`Way`]), and their models
//! ([`fleet`], [`signs`]). When they come and go is
//! [`timefly_core::transport::subway::trains`]'s.
//!
//! A car is built about its middle, its floor at height 0, `x` ahead and `z` to the right. No sun
//! reaches it, so like the station it is painted as bright as the lamps leave it.

mod cabin;
mod cars;
mod gates;
mod open;
pub(super) mod riders;
mod shape;
#[cfg(test)]
mod tests;
mod tunnel;

use bevy_math::{DVec3, Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::transport::subway::trains::{FLOOR_M, Moment, Service, Stock};
use timefly_people::Head;

pub use cabin::{Block, Cabin, PoleSpot};
pub use cars::{covers, fleet, press, signs};
pub use gates::{Pane, Row, Screens, beside};
pub use open::{Joined, OpenWay, TrackEnd};
pub use tunnel::{TUBE_M, Tunnel, tunnel};

use super::{Era, Plan, TUNNEL_M};

/// How far (m) past a hall's ends its own tunnels are drawn.
pub const STUB_M: f64 = TUNNEL_M;

/// How far (m) a door leaf slides.
pub fn slide_m(stock: Stock) -> f32 {
    shape::Shape::of(stock).door_half_m * 0.97
}

/// A car's parts.
pub struct Car {
    /// What the station's lamps light, and what its own do.
    pub body: Mesh,
    pub inside: Mesh,
    /// The advertisements over the windows, which are on the year's sheet of them.
    pub ads: Mesh,
    /// What the people in it read, which is lit the same.
    pub papers: Mesh,
    /// The names and headlines of their newspapers, on the sheet of who prints them ([`press`]).
    pub words: Mesh,
    /// The covers of their books, on that of whoever writes there ([`covers`]).
    pub covers: Mesh,
    /// Those people's bodies ([`timefly_people`]), and their heads.
    pub riders: Mesh,
    pub heads: Vec<Head>,
    /// The doors of one side, all shut: the right side's.
    pub shut: Mesh,
    /// The right side's leaves that open ahead, and those that open back.
    pub fore: Mesh,
    pub aft: Mesh,
}

/// The cars of a train.
pub struct Fleet {
    /// The first car, its driver's cab ahead. Turned round it is the last.
    pub cab: Car,
    /// Those between, with other people in each.
    pub middles: Vec<Car>,
    /// The lamps on the front of a train and at its back, on a cab.
    pub head: Mesh,
    pub tail: Mesh,
}

/// The signs with a train's route.
pub struct Signs {
    /// On the front of a cab.
    pub front: Mesh,
    /// On both sides of a car.
    pub side: Mesh,
}

/// Where a car is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Its middle at the height of its floor, in the plan's metres.
    pub at: Vec3,
    /// Its turn about the vertical from facing along `x`.
    pub yaw: f32,
    /// How far its front is up from level.
    pub pitch: f32,
    /// It is a last car, with its cab behind.
    pub turned: bool,
    /// How far (0 to 1) it has come out of the tunnel into the station's light.
    pub lit: f32,
    /// Some of it is in the station or the stretch of tunnel that is drawn.
    pub shown: bool,
}

impl Pose {
    /// The same car, with what was its front behind.
    #[must_use]
    pub fn about(self) -> Self {
        Self {
            yaw: self.yaw + std::f32::consts::PI,
            pitch: -self.pitch,
            turned: !self.turned,
            ..self
        }
    }
}

/// The way a service's trains take through a hall, from the end they come in at.
#[derive(Clone, Debug)]
pub struct Way {
    /// The track's points in the hall, how far along it each is, and the height of a car's floor.
    points: Vec<Vec2>,
    along: Vec<f32>,
    floor: f32,
    /// Which side the platform is on, looking ahead: 1 right, -1 left.
    pub side: f32,
    /// How far (m) that platform's edge is from the track's middle.
    edge_m: f32,
    /// The hall's length by its axis: a train's distances are measured on that.
    axis_m: f32,
    stock: Stock,
}

impl Way {
    pub fn new(plan: &Plan, service: &Service, axis_m: f64) -> Self {
        let hall = &plan.halls[service.hall];
        let mut points = hall.tracks[service.track].clone();
        if service.backward {
            points.reverse();
        }
        let mut along = vec![0.0];
        for w in points.windows(2) {
            along.push(along[along.len() - 1] + w[0].distance(w[1]));
        }
        // The platform's edge that is nearest on either side.
        let ahead = points[1] - points[0];
        let offs = hall.platforms.iter().flatten().map(|edge| {
            let end = if service.backward {
                edge[edge.len() - 1]
            } else {
                edge[0]
            };
            ahead.normalize_or_zero().perp_dot(end - points[0])
        });
        let near = offs.min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let wanted = service.platform.map(|_| near.unwrap_or(1.0).signum());
        Self {
            points,
            along,
            floor: hall.floor,
            // In the plan `z` runs to the right of `x`, and so does a positive cross product.
            side: wanted.unwrap_or(1.0),
            edge_m: near.unwrap_or(0.0).abs(),
            axis_m: axis_m as f32,
            stock: service.stock,
        }
    }

    fn length_m(&self) -> f32 {
        self.along[self.along.len() - 1]
    }

    /// The track in the region, `origin` being the plan's, with the middle of a train that stands
    /// in the hall.
    pub fn rails(&self, origin: DVec3) -> TrackEnd {
        let rail = self.floor - FLOOR_M as f32;
        let at = |p: &Vec2| origin + Vec3::new(p.x, rail, p.y).as_dvec3();
        TrackEnd {
            points: self.points.iter().map(at).collect(),
            middle_m: f64::from(self.length_m()) / 2.0,
            spare_m: 0.0,
            covered_m: 0.0,
        }
    }

    /// The point `s` metres along the track, straight on past its ends.
    fn point(&self, s: f32) -> Vec2 {
        let last = self.points.len() - 2;
        let i = self.along[1..=last].partition_point(|&a| a < s);
        let (a, b) = (self.points[i], self.points[i + 1]);
        a + (b - a).normalize_or_zero() * (s - self.along[i])
    }

    /// The point whose middle of the train is at `s` by the hall's axis.
    fn past_axis(&self, s: f32) -> f32 {
        // Round a bend the track is longer or shorter than the axis: they agree in the middle,
        // where the trains stop.
        s + (self.length_m() - self.axis_m) / 2.0
    }

    /// Where each car of a train of `cars` is, from the first.
    pub fn cars(&self, moment: &Moment, cars: usize) -> impl Iterator<Item = Pose> + '_ {
        let nose = self.past_axis(moment.nose_m as f32);
        let long = self.stock.length_m() as f32;
        let (base, half) = (long * 0.33, long / 2.0);
        let hall = self.length_m();
        (0..cars).map(move |i| {
            let s = nose - (i as f32 + 0.5) * long;
            let (front, back) = (self.point(s + base), self.point(s - base));
            let dir = front - back;
            let turned = i + 1 == cars;
            let mid = (front + back) / 2.0;
            // How much of it is in the hall, with a little of the light that falls out of it.
            let (from, to) = ((s - half).max(-2.0), (s + half).min(hall + 2.0));
            Pose {
                at: Vec3::new(mid.x, self.floor, mid.y),
                yaw: (-dir.y).atan2(dir.x) + if turned { std::f32::consts::PI } else { 0.0 },
                pitch: 0.0,
                turned,
                lit: ((to - from) / long).clamp(0.0, 1.0),
                shown: s - half < hall + TUNNEL_M as f32 && s + half > -(TUNNEL_M as f32),
            }
        })
    }

    /// The middle of what there is of the train in and by the hall, at the height of a rider's
    /// ears: where it is heard from.
    pub fn heard_at(&self, moment: &Moment, cars: usize) -> Vec3 {
        let nose = self.past_axis(moment.nose_m as f32);
        let tail = nose - cars as f32 * self.stock.length_m() as f32;
        let edge = TUNNEL_M as f32;
        let hall = self.length_m();
        let (a, b) = (
            tail.clamp(-edge, hall + edge),
            nose.clamp(-edge, hall + edge),
        );
        let p = self.point((a + b) / 2.0);
        Vec3::new(p.x, self.floor + 1.2, p.y)
    }
}
