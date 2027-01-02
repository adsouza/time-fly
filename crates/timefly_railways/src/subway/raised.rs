//! An elevated station: its platforms beside the tracks, the station house hung under them, and
//! the covered stairs up from the sidewalks.
//!
//! What stands where is worked out here ([`Raised`]); [`model`] builds it. Heights are over the
//! rails, and places are metres east (`x`) and south (`z`) of the station's anchor. Along its
//! hall, `s` runs down the axis and `t` to the left of it, as in the table.

mod house;
mod model;
#[cfg(test)]
mod tests;
mod top;
mod works;

use bevy_math::{DVec2, DVec3, Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::transport::arrivals::has_clocks;
use timefly_core::transport::elevated::decks::Decks;
use timefly_core::transport::elevated::{FLIGHT_RUN_M, Flight as Stair, STAIR_RUN_M, Station};
use timefly_core::transport::subway::Site;
use timefly_core::transport::subway::trains::FLOOR_M;

use super::Era;
use super::clocks::PlatformClocks;
use super::street::SIDEWALK_M;
use super::waiters::PlatformPeople;

/// How far (m) under the rails the station house's floor lies: its ceiling clears the girders, and
/// the street's traffic its floor.
const HOUSE_M: f32 = 4.5;
/// How steep the stairs between two decks are, and the most (m) one from the street climbs
/// before it turns back on itself.
const SLOPE: f32 = 0.62;
const CLIMB_M: f32 = 5.0;
/// Half the width (m) of a street stair, and of a flight up to a platform.
const STAIR_HALF_M: f32 = 0.95;
const FLIGHT_HALF_M: f32 = 0.72;
/// A platform's height over the rails (m): a hair under the cars' floors.
const TOP_M: f32 = FLOOR_M as f32 - 0.02;
/// How near (m) to a track a platform's edge is one that trains stop at.
const EDGE_M: f32 = 1.75;
/// How long (m) the landing at the head of a street stair is, and the one at the foot of a stair to
/// a platform.
const LANDING_M: f32 = 2.0;
const FOOT_M: f32 = 1.5;
/// How far (m) under the lower tracks' rails a house's ceiling lies.
const CEILING_M: f32 = 1.25;
/// The room (m) over a stair's steps where it goes up through a floor.
const HEADROOM_M: f32 = 2.35;

/// The axis of a hall, laid out in the plan.
#[derive(Clone, Debug)]
struct Axis {
    points: Vec<Vec2>,
    along: Vec<f32>,
}

/// To the left of a direction, seen from above.
fn left(d: Vec2) -> Vec2 {
    Vec2::new(d.y, -d.x)
}

fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

impl Axis {
    fn new(points: Vec<Vec2>) -> Self {
        let mut along = vec![0.0];
        for &[a, b] in points.array_windows() {
            along.push(along[along.len() - 1] + a.distance(b));
        }
        Self { points, along }
    }

    fn length(&self) -> f32 {
        self.along[self.along.len() - 1]
    }

    fn leg(&self, s: f32) -> usize {
        self.along[1..self.along.len() - 1].partition_point(|&a| a <= s)
    }

    fn dir(&self, s: f32) -> Vec2 {
        let i = self.leg(s);
        (self.points[i + 1] - self.points[i]).normalize_or_zero()
    }

    /// The point `s` along it and `t` to its left. At a bend both legs' edges meet.
    fn at(&self, s: f32, t: f32) -> Vec2 {
        let i = self.leg(s);
        let d = self.dir(s);
        let aside = if i > 0 && (s - self.along[i]).abs() < 0.01 {
            let before = left(self.dir(self.along[i] - 0.1));
            let mean = (before + left(d)).normalize_or_zero();
            mean / mean.dot(before).max(0.5)
        } else {
            left(d)
        };
        self.points[i] + d * (s - self.along[i]) + aside * t
    }

    /// The places from `from` to `to` that a straight piece may run between, none over `most`.
    fn stops(&self, from: f32, to: f32, most: f32) -> Vec<f32> {
        let bends = self.along.iter().copied();
        let mut marks = vec![from];
        marks.extend(bends.filter(|a| (from + 0.05..to - 0.05).contains(a)));
        marks.push(to);
        let mut stops = vec![from];
        for &[a, b] in marks.array_windows() {
            let n = ((b - a) / most).ceil().max(1.0) as usize;
            stops.extend((1..=n).map(|i| a + (b - a) * i as f32 / n as f32));
        }
        stops
    }

    /// Maps a station-local XZ point onto `(s, t)` along the nearest leg of this axis.
    fn place(&self, p: Vec2) -> (f32, f32) {
        let legs = self.points.array_windows().enumerate();
        let near = legs.filter_map(|(i, &[a, b])| {
            let long = a.distance(b);
            if long < 1e-4 {
                return None;
            }
            let d = (b - a) / long;
            let s = (p - a).dot(d);
            let on = a + d * s.clamp(0.0, long);
            Some((on.distance(p), self.along[i] + s, (p - a).dot(left(d))))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or((0.0, 0.0), |(_, s, t)| (s, t))
    }
}

/// A platform: its two edges' places, and whether trains stop at each.
#[derive(Clone, Debug)]
struct Platform {
    low: f32,
    high: f32,
    trains: [bool; 2],
    /// The wells of the stairs that come up through it or that go on up from it.
    wells: Vec<Well>,
}

impl Platform {
    fn middle(&self) -> f32 {
        (self.low + self.high) / 2.0
    }

    /// The edge that no trains stop at: its place, and which way is out.
    fn back(&self) -> Option<(f32, f32)> {
        match self.trains {
            [false, _] => Some((self.low, -1.0)),
            [_, false] => Some((self.high, 1.0)),
            _ => None,
        }
    }
}

/// An opening in a platform's floor, and which end of it people come up at.
#[derive(Clone, Copy, Debug)]
struct Well {
    from: f32,
    to: f32,
    low: f32,
    high: f32,
    /// The top step is at `to`, else at `from`.
    forward: bool,
}

/// One level of the station.
#[derive(Clone, Debug)]
struct Level {
    axis: Axis,
    /// The height of its rails over the plan's.
    rails: f32,
    platforms: Vec<Platform>,
    /// Where its tracks lie.
    #[cfg(test)]
    tracks: Vec<f32>,
}

/// A straight stair.
#[derive(Clone, Copy, Debug)]
struct Flight {
    /// The middle of its foot.
    foot: Vec3,
    /// The way up, in plan, and how far it goes that way.
    way: Vec2,
    run: f32,
    rise: f32,
    half: f32,
}

impl Flight {
    /// The point `u` metres on from its foot, `v` to the left and `y` over the steps.
    fn at(&self, u: f32, v: f32, y: f32) -> Vec3 {
        let p = Vec2::new(self.foot.x, self.foot.z) + self.way * u + left(self.way) * v;
        let climbed = (u / self.run).clamp(0.0, 1.0) * self.rise;
        up(p, self.foot.y + climbed + y)
    }

    fn head(&self) -> Vec3 {
        self.at(self.run, 0.0, 0.0)
    }
}

/// A stair from the street with the bridge to its station house.
#[derive(Clone, Debug)]
struct Climb {
    flights: Vec<Flight>,
    /// The middle of its top landing, and where the bridge from there comes to the house.
    landing: Vec2,
    door: Vec2,
    /// The height of the house's floor.
    floor: f32,
    /// The ground under the landing.
    ground: f32,
}

/// A doorway in one of a house's walls: how far along that wall, and half its width.
#[derive(Clone, Copy, Debug)]
struct Door {
    /// 0 and 1: the walls to the right and the left of the axis; 2 and 3: those at its ends.
    wall: usize,
    at: f32,
    half: f32,
}

#[derive(Clone, Debug)]
struct House {
    from: f32,
    to: f32,
    low: f32,
    high: f32,
    floor: f32,
    doors: Vec<Door>,
    /// The openings in its ceiling over the stairs that go up inside it.
    shafts: Vec<Well>,
    /// The landings beside it, at the feet of those that go up outside.
    porches: Vec<Porch>,
    /// The tracks run too low for a house under them: people walk in from the street.
    sunk: bool,
}

/// A landing outside a house: from where to where along the axis, how far to its left its wall and
/// its outer side are, and whether the stair goes up at `to`.
#[derive(Clone, Copy, Debug)]
struct Porch {
    from: f32,
    to: f32,
    wall: f32,
    outer: f32,
    forward: bool,
}

/// An elevated station laid out over the region's ground.
#[derive(Clone, Debug)]
pub struct Raised {
    /// Its anchor in the region, at the height of the lower tracks' rails.
    pub origin: DVec3,
    levels: Vec<Level>,
    houses: Vec<House>,
    climbs: Vec<Climb>,
    /// Up to the platforms.
    flights: Vec<Flight>,
}

/// What a station is drawn with.
pub struct RaisedModel {
    pub body: Mesh,
    /// The lamps, and the faces in shade: as bright as they are painted.
    pub glow: Option<Mesh>,
    /// The advertisements on its screens, which are on the year's sheet of them.
    pub ads: Option<Mesh>,
    /// Commuters waiting on the platforms' benches (when `near`).
    pub people: Option<PlatformPeople>,
}

impl Raised {
    /// Lays out `station`, number `number` of the table, over the drawn `ground`.
    pub fn new(
        station: &Station,
        number: usize,
        site: &Site,
        decks: &Decks,
        ground: impl Fn(DVec2) -> f64,
    ) -> Self {
        let rails = |hall: usize| decks.rails(number, hall) + super::super::BALLAST_LIFT;
        let origin = DVec3::new(site.anchor.x, rails(0), site.anchor.y);
        let local = |p: [f64; 2]| site.along(p).as_vec2();
        let halls = station.halls.iter().enumerate();
        let mut levels: Vec<Level> = halls
            .map(|(i, hall)| {
                let tracks: Vec<f32> = hall.tracks.iter().map(|&t| t as f32).collect();
                let stops = |edge: f32| tracks.iter().any(|t| (t - edge).abs() < EDGE_M);
                let platforms = hall.platforms.iter().map(|&[low, high]| {
                    let (low, high) = (low as f32, high as f32);
                    Platform {
                        low,
                        high,
                        trains: [stops(low), stops(high)],
                        wells: Vec::new(),
                    }
                });
                Level {
                    axis: Axis::new(hall.axis.iter().map(|&p| local(p)).collect()),
                    rails: (rails(i) - origin.y) as f32,
                    platforms: platforms.collect(),
                    #[cfg(test)]
                    tracks: tracks.clone(),
                }
            })
            .collect();
        let under = |p: Vec2| {
            let over = ground(site.anchor + p.as_dvec2()) - origin.y;
            over as f32 + SIDEWALK_M
        };
        let rooms = station.rooms.iter();
        let mut houses: Vec<House> = rooms
            .map(|room| House::new(&levels[0].axis, room.map(|v| v as f32), under))
            .collect();
        let stairs = station.flights.iter();
        let mut flights: Vec<Flight> = stairs
            .filter_map(|f| platform_flight(&mut levels[0], &mut houses, f))
            .collect();
        if let [lower, upper, ..] = &mut levels[..] {
            flights.extend(upper_flights(lower, upper));
        }
        let climbs = station
            .stairs
            .iter()
            .filter_map(|s| {
                climb(
                    local(s.at),
                    local(s.dir),
                    &levels[0].axis,
                    &mut houses,
                    under,
                )
            })
            .collect();
        houses.retain(|h| !h.sunk);
        Self {
            origin,
            levels,
            houses,
            climbs,
            flights,
        }
    }

    /// Its models, `near` with all their detail and lit from `sun`, and what the fly meets there.
    pub fn build(
        &self,
        station: &Station,
        era: Era,
        near: bool,
        sun: Vec3,
    ) -> (RaisedModel, Vec<Obstacle>) {
        model::build(self, station, era, near, sun)
    }

    /// The countdown clocks over its platforms.
    pub fn clocks(&self, era: Era) -> Vec<PlatformClocks> {
        if has_clocks(era.year) {
            top::clocks(self)
        } else {
            Vec::new()
        }
    }

    /// How far (m) `p` is from its platforms, in plan.
    pub fn distance_m(&self, p: DVec2) -> f64 {
        let p = (p - DVec2::new(self.origin.x, self.origin.z)).as_vec2();
        let legs = self
            .levels
            .iter()
            .flat_map(|l| l.axis.points.array_windows());
        let nearest = legs.map(|&[a, b]| {
            let d = b - a;
            let share = (p - a).dot(d) / d.length_squared();
            a.lerp(b, share.clamp(0.0, 1.0)).distance(p)
        });
        f64::from(nearest.fold(f32::INFINITY, f32::min))
    }

    /// Whether a straight walk from `a` to `b` on the platform level at `floor_y` stays on one
    /// platform (allowing a step off its edge into a doorway) and clear of stair openings.
    pub fn clear_walk(&self, a: Vec2, b: Vec2, floor_y: f32) -> bool {
        const MARGIN_M: f32 = 0.45;
        const EDGE_ALLOW_M: f32 = 0.55;
        let Some(level) = self
            .levels
            .iter()
            .find(|l| (l.rails + TOP_M - floor_y).abs() < 0.35)
        else {
            return false;
        };
        let samples: [(f32, f32); 5] =
            std::array::from_fn(|i| level.axis.place(a.lerp(b, i as f32 / 4.0)));
        let on_one = level.platforms.iter().any(|plat| {
            samples
                .iter()
                .all(|&(_, t)| (plat.low - EDGE_ALLOW_M..=plat.high + EDGE_ALLOW_M).contains(&t))
        });
        on_one
            && samples.iter().all(|&(s, t)| {
                level.platforms.iter().all(|plat| {
                    plat.wells.iter().all(|w| {
                        !((w.from - MARGIN_M..=w.to + MARGIN_M).contains(&s)
                            && (w.low - MARGIN_M..=w.high + MARGIN_M).contains(&t))
                    })
                })
            })
    }
}

impl House {
    fn new(axis: &Axis, [from, to, low, high]: [f32; 4], ground: impl Fn(Vec2) -> f32) -> Self {
        let corners = [(from, low), (from, high), (to, low), (to, high)];
        let ground = corners.map(|(s, t)| ground(axis.at(s, t)));
        let highest = ground.into_iter().fold(f32::NEG_INFINITY, f32::max);
        let highest_floor = -CEILING_M - 2.4;
        Self {
            sunk: highest > highest_floor,
            from,
            to,
            low,
            high,
            // Where the tracks run low it stands on the ground.
            floor: (-HOUSE_M).max(highest + 0.1).min(highest_floor),
            doors: Vec::new(),
            shafts: Vec::new(),
            porches: Vec::new(),
        }
    }

    /// The nearest place in its walls to `(s, t)` for a doorway `half` wide to either side.
    fn door(&self, s: f32, t: f32, half: f32) -> Door {
        let keep = half + 0.5;
        let along = s.clamp(self.from + keep, self.to - keep);
        let across = t.clamp(self.low + keep, self.high - keep);
        // Past a corner, in the wall it lies farther out from.
        let aside = (self.low - t).max(t - self.high);
        let beyond = (self.from - s).max(s - self.to);
        let (wall, at) = if aside > 0.0 && aside >= beyond {
            (usize::from(t > self.high), along)
        } else {
            (2 + usize::from(s > (self.from + self.to) / 2.0), across)
        };
        Door { wall, at, half }
    }

    /// Where a point of a wall is on the axis.
    fn on_wall(&self, wall: usize, at: f32) -> (f32, f32) {
        match wall {
            0 => (at, self.low),
            1 => (at, self.high),
            2 => (self.from, at),
            _ => (self.to, at),
        }
    }
}

/// The stair from a station house up to a platform, with the opening it comes up through.
fn platform_flight(level: &mut Level, houses: &mut [House], stair: &Stair) -> Option<Flight> {
    let ([s, t], way) = (stair.at.map(|v| v as f32), stair.way as f32);
    let away = |h: &House| (h.from - s).max(s - h.to);
    let house = houses
        .iter_mut()
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .filter(|h| !h.sunk)?;
    let forward = way > 0.0;
    let rise = level.rails + TOP_M - house.floor;
    let head = s + way * FLIGHT_RUN_M as f32;
    let steep = rise / FLIGHT_RUN_M as f32;
    let half = FLIGHT_HALF_M + 0.06;
    let well = |open: f32| {
        let begins = head - way * open.min(FLIGHT_RUN_M as f32);
        Well {
            from: begins.min(head),
            to: begins.max(head),
            low: t - half,
            high: t + half,
            forward,
        }
    };
    level.platforms[stair.platform]
        .wells
        .push(well(HEADROOM_M / steep));
    if (house.low..house.high).contains(&t) {
        // From the ceiling up it is in a shaft.
        house
            .shafts
            .push(well((HEADROOM_M + TOP_M + CEILING_M) / steep));
    } else {
        let side = usize::from(t > house.high);
        let foot = s - way * FOOT_M;
        house.doors.push(Door {
            wall: side,
            at: (s + foot) / 2.0,
            half: FOOT_M / 2.0 - 0.05,
        });
        let out = if side == 0 { -1.0 } else { 1.0 };
        house.porches.push(Porch {
            from: s.min(foot),
            to: s.max(foot),
            wall: [house.low, house.high][side],
            outer: t + out * half,
            forward,
        });
    }
    let axis = &level.axis;
    let (from, to) = (axis.at(s, t), axis.at(head, t));
    Some(Flight {
        foot: up(from, house.floor),
        way: (to - from).normalize(),
        run: from.distance(to),
        rise,
        half: FLIGHT_HALF_M,
    })
}

/// The flights from the lower platforms to the upper ones over them.
fn upper_flights(lower: &mut Level, upper: &mut Level) -> Vec<Flight> {
    let rise = upper.rails - lower.rails;
    let run = rise / SLOPE;
    let length = upper.axis.length();
    let mut flights = Vec::new();
    for platform in &mut upper.platforms {
        let t = platform.middle();
        for (share, forward) in [(0.42, true), (0.58, false)] {
            let head = length * share;
            let foot = if forward { head - run } else { head + run };
            let (from, to) = (upper.axis.at(foot, t), upper.axis.at(head, t));
            // Only from where there is a platform below.
            let below = lower.platforms.iter().any(|p| {
                let near = |q: Vec2| {
                    let s = (q - lower.axis.points[0]).dot(lower.axis.dir(0.0));
                    let t = (q - lower.axis.at(s, 0.0)).dot(left(lower.axis.dir(s)));
                    (p.low - 0.5..p.high + 0.5).contains(&t)
                };
                near(from) && near(to)
            });
            if !below {
                continue;
            }
            let open = (HEADROOM_M / SLOPE).min(run);
            let begins = if forward { head - open } else { head + open };
            platform.wells.push(Well {
                from: begins.min(head),
                to: begins.max(head),
                low: t - FLIGHT_HALF_M - 0.06,
                high: t + FLIGHT_HALF_M + 0.06,
                forward,
            });
            flights.push(Flight {
                foot: up(from, lower.rails + TOP_M),
                way: (to - from).normalize(),
                run: from.distance(to),
                rise,
                half: FLIGHT_HALF_M,
            });
        }
    }
    flights
}

/// The stair from the sidewalk at `foot` up the way `way`, and its bridge to the nearest house.
fn climb(
    foot: Vec2,
    way: Vec2,
    axis: &Axis,
    houses: &mut [House],
    ground: impl Fn(Vec2) -> f32,
) -> Option<Climb> {
    let way = way.normalize();
    // Where it is along the axis, and to its left.
    let place = |p: Vec2| {
        let legs = axis.points.array_windows().enumerate();
        let near = legs.map(|(i, &[a, b])| {
            let d = (b - a).normalize();
            let (s, long) = ((p - a).dot(d), a.distance(b));
            let on = a + d * s.clamp(0.0, long);
            (on.distance(p), axis.along[i] + s, (p - a).dot(left(d)))
        });
        let (_, s, t) = near
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("an axis has a leg");
        (s, t)
    };
    let middle = place(foot + way * 6.0).0;
    let away = |h: &House| (middle - (h.from + h.to) / 2.0).abs();
    let house = houses
        .iter_mut()
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .filter(|h| !h.sunk)?;
    let low = ground(foot);
    let rise = house.floor - low;
    // An odd number of flights ends at the far end of the first.
    let count = ((rise / CLIMB_M).ceil().max(1.0) as usize - 1).div_ceil(2) * 2 + 1;
    let each = rise / count as f32;
    let run = STAIR_RUN_M as f32;
    // They turn back on the side the house is on.
    let far = foot + way * run;
    let (s, t) = place(far);
    let to_house = axis.at(s, t.clamp(house.low, house.high)) - far;
    let side = if to_house.dot(left(way)) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let flights = (0..count).map(|i| {
        let y = low + each * i as f32;
        let (from, way) = if i % 2 == 0 {
            (foot, way)
        } else {
            (far + left(way) * side * (2.0 * STAIR_HALF_M + 0.3), -way)
        };
        Flight {
            foot: up(from, y),
            way,
            run,
            rise: each,
            half: STAIR_HALF_M,
        }
    });
    let landing = far + way * (LANDING_M / 2.0);
    let (s, t) = place(landing);
    let door = house.door(s, t, STAIR_HALF_M + 0.15);
    house.doors.push(door);
    let (s, t) = house.on_wall(door.wall, door.at);
    Some(Climb {
        flights: flights.collect(),
        landing,
        door: axis.at(s, t),
        floor: house.floor,
        ground: ground(landing),
    })
}
