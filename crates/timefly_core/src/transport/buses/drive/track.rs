//! The line a bus drives: the kerb-side lane of the streets it takes, rounded at the corners.
use std::collections::VecDeque;

use bevy_math::{DVec2, DVec3};

use super::{AT_STOP_S, Build, Dice, Gate, HAILED_S, Halt, OnGround, Roads, STOPS, World};
use crate::region::frame::FrameBasis;
use crate::transport::buses::{Network, Run};

/// The middle of a bus keeps this far (m) from the kerb, and at least [`OFF_MIDDLE_M`] from the
/// middle of the street.
const OFF_KERB_M: f64 = 1.8;
const OFF_MIDDLE_M: f64 = 1.3;
/// Before a turn to its own side it swings out this far (m), and leaves it this far out: its back wheels
/// would cut across the pavement.
const SWING_M: [f64; 2] = [2.8, 1.9];
/// It swings from this far (m) before the corner to as far after it.
const SWING_OVER_M: f64 = 16.0;
/// The line is laid in points a metre apart and rounded by a bell curve this wide (m).
const ROUND_M: f64 = 5.0;
const ROUND_REACH: usize = 15;
/// The hardest (m/s²) a bus is thrown sideways in a bend, or a car, and how they slow for one.
const SIDEWAYS: [f64; 2] = [1.0, 2.2];
const SLOW_FOR_BENDS: f64 = 1.0;
const SLOWEST: f64 = 1.0;
/// The quickest (radians a second) a bus turns, or a car.
const QUICKEST_TURN: [f64; 2] = [0.4, 0.75];
/// How far (m) from the middle of a junction a bus halts, beyond half the width of the street
/// across: behind the marked crossing.
const BEHIND_CROSSING_M: f64 = 5.0;
/// Lights this near (m) a street's end belong to the junction there.
const AT_END_M: f64 = 14.0;
/// How far a drawn road's height may change (m) for a metre along it.
const STEEPEST: f64 = 0.3;
/// The road is looked for this often (m) along a street before a bus takes it, and may be
/// missing at this many places running (where it meets another).
const LOOK_EVERY_M: f64 = 5.0;
const MISSING: usize = 1;

/// A street was not always where it runs today, nor split in two: a bus moves this far (m) aside
/// at most for the road as it was, in steps this long.
const ASIDE_M: f64 = 7.0;
const ASIDE_STEP_M: f64 = 0.5;
/// It does so anew this often (m) along a street, for a road that ran at an angle to today's.
const ASIDE_EVERY_M: f64 = 40.0;
/// The road reaches at least this far (m) from a bus's middle to its kerb side.
const KERB_SIDE_M: f64 = 1.2;

/// One metre or so of the line.
#[derive(Copy, Clone, Debug)]
struct Sample {
    at: DVec3,
    /// How far along the track it is (m).
    m: f64,
    /// The fastest (m/s) a bus may pass it, for the bends there and after.
    limit: f64,
}

/// A bus's way, laid some distance ahead and forgotten behind it. Marks count its samples from
/// the start, forgotten ones included.
#[derive(Clone, Debug)]
pub(super) struct Track {
    /// The bus's size.
    build: Build,
    /// Which side of the street it keeps to ([`crate::transport::buses::Network::side`]).
    side: f64,
    /// The lane's own line, a point for each sample and [`ROUND_REACH`] more.
    lane: Vec<DVec2>,
    samples: Vec<Sample>,
    forgotten: usize,
    /// The street the lane's end is on: laid up to its start.
    run: Run,
    path: Vec<DVec2>,
    /// How far (m) from the street's own start that path starts ([`Track::follow`]).
    from_m: f64,
    /// Whether the last corner was a turn to its own side that it swung out for.
    swung: bool,
    /// How much nearer (m) the kerb than its lane it keeps, for the road as it is drawn.
    aside: f64,
}

/// The way to the kerb from a lane along `way`, on the side `side`.
pub(super) fn kerb(way: DVec2, side: f64) -> DVec2 {
    way.perp() * -side
}

/// How far (m) from the middle of a street a bus drives.
fn lane_m(half_m: f64) -> f64 {
    (half_m - OFF_KERB_M).max(OFF_MIDDLE_M)
}

/// Where lanes `off[0]` and `off[1]` m to the `side` of the ways `into` and `out` through `at`
/// meet.
fn corner(at: DVec2, [into, out]: [DVec2; 2], side: f64, off: [f64; 2]) -> DVec2 {
    let across = into.perp_dot(out);
    if across.abs() < 0.17 {
        let way = (into + out).normalize_or(into);
        return at + kerb(way, side) * ((off[0] + off[1]) / 2.0);
    }
    let on = (off[1] - off[0] * into.dot(out)) / into.dot(kerb(out, side));
    at + kerb(into, side) * off[0] + into * on.clamp(-12.0, 12.0)
}

/// How far (m) from `at` toward its kerb, on the side `side`, a bus on its way along `way` keeps
/// to the road that is drawn: 0 where one is under it, and less than 0 toward the middle. `None`
/// where none is near.
pub fn aside_m(at: DVec2, way: DVec2, side: f64, roads: &impl Roads) -> Option<f64> {
    let on = |m: f64| roads.runs(at + kerb(way, side) * m, way);
    let fits = |m: &f64| on(*m) && on(m + KERB_SIDE_M);
    if fits(&0.0) {
        return Some(0.0);
    }
    let steps = (ASIDE_M / ASIDE_STEP_M) as usize;
    let near = |k: usize| k as f64 * ASIDE_STEP_M;
    (1..=steps).map(near).find_map(|m| {
        if fits(&-m) {
            return Some(-m);
        }
        // Over to the road's own kerb.
        fits(&m).then(|| {
            let further = (0..=steps).map(|k| m + near(k));
            further.take_while(fits).last().unwrap_or(m)
        })
    })
}

/// [`aside_m`] about halfway in order of what it is along the lane `off` m to the `side` of a
/// street from `ends[0]` to `ends[1]`. `None` where no road is near it anywhere.
fn aside_along(ends: [DVec2; 2], side: f64, off: f64, roads: &impl Roads) -> Option<f64> {
    let (way, length) = (ends[1] - ends[0]).normalize_and_length();
    let n = (length / LOOK_EVERY_M).ceil().max(1.0) as usize;
    let mut found: Vec<f64> = (0..n)
        .map(|k| ends[0].lerp(ends[1], (k as f64 + 0.5) / n as f64) + kerb(way, side) * off)
        .filter_map(|at| aside_m(at, way, side, roads))
        .collect();
    found.sort_by(f64::total_cmp);
    found.get(found.len() / 2).copied()
}

/// `path` with its long straights in pieces of [`ASIDE_EVERY_M`] or somewhat more.
fn in_pieces(path: &[DVec2]) -> Vec<DVec2> {
    let straights = path.windows(2).flat_map(|p| {
        let n = (p[0].distance(p[1]) / ASIDE_EVERY_M).floor().max(1.0) as usize;
        (0..n).map(move |k| p[0].lerp(p[1], k as f64 / n as f64))
    });
    straights.chain(path.last().copied()).collect()
}

/// Whether the road along `path` is drawn all the way.
fn drawn(path: &[DVec2], side: f64, roads: &impl Roads) -> bool {
    let mut height = None;
    let mut missing = 0;
    for p in path.windows(2) {
        let (way, length) = (p[1] - p[0]).normalize_and_length();
        let n = (length / LOOK_EVERY_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let at = p[0].lerp(p[1], (k as f64 + 0.5) / n as f64);
            let here = roads.height_m(at, way, height).or_else(|| {
                let aside = aside_m(at, way, side, roads)?;
                roads.height_m(at + kerb(way, side) * aside, way, height)
            });
            missing = if here.is_some() { 0 } else { missing + 1 };
            if missing > MISSING {
                return false;
            }
            height = here.or(height);
        }
    }
    height.is_some()
}

impl Track {
    /// A track for a bus of size `build` from the start of `run`, if that is drawn.
    pub(super) fn new<R: Roads>(run: Run, build: Build, world: &World<R>) -> Option<Track> {
        let side = world.net.side();
        let path = world.net.path(run, world.basis)?;
        if !drawn(&path, side, world.roads) {
            return None;
        }
        let way = (path[1] - path[0]).normalize_or_zero();
        let off = lane_m(world.net.half_m(run));
        let first = in_pieces(&path[..2]);
        let aside = aside_along([first[0], first[1]], side, off, world.roads).unwrap_or(0.0);
        let start = path[0] + kerb(way, side) * (off + aside);
        Some(Track {
            build,
            side,
            lane: vec![start],
            samples: Vec::new(),
            forgotten: 0,
            run,
            path,
            from_m: 0.0,
            swung: false,
            aside,
        })
    }

    /// Goes on along the streets of `net`, another network of the same place. `false` where that
    /// has no street here.
    pub(super) fn follow(&mut self, net: &Network, basis: &FrameBasis) -> bool {
        let Some((run, path)) = net.same_way([self.path[0], self.path[1]], basis) else {
            return false;
        };
        let left: f64 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
        self.from_m = net.length_m(run) - left;
        (self.run, self.path) = (run, path);
        true
    }

    pub(super) fn side(&self) -> f64 {
        self.side
    }

    /// How far it is laid (m).
    pub(super) fn end_m(&self) -> f64 {
        self.samples.last().map_or(0.0, |s| s.m)
    }

    /// How far along (m) a mark is, once the track is laid that far.
    pub(super) fn at_mark(&self, mark: usize) -> Option<f64> {
        let k = mark.saturating_sub(self.forgotten);
        self.samples.get(k).map(|s| s.m)
    }

    /// The samples before and after `m` metres, and how far between them it is.
    fn between(&self, m: f64) -> (&Sample, &Sample, f64) {
        let k = self.samples.partition_point(|s| s.m <= m);
        let last = self.samples.len() - 1;
        let (a, b) = (
            &self.samples[k.saturating_sub(1).min(last)],
            &self.samples[k.min(last)],
        );
        let t = ((m - a.m) / (b.m - a.m).max(1e-6)).clamp(0.0, 1.0);
        (a, b, t)
    }

    pub(super) fn point(&self, m: f64) -> DVec3 {
        let (a, b, t) = self.between(m);
        a.at.lerp(b.at, t)
    }

    /// The point `m` metres along and the way the track runs there.
    pub(super) fn point_and_way(&self, m: f64) -> (DVec3, DVec2) {
        let (a, b, t) = self.between(m);
        let way = (b.at - a.at).truncate_height().normalize_or_zero();
        (a.at.lerp(b.at, t), way)
    }

    /// The fastest (m/s) a bus may go `m` metres along.
    pub(super) fn limit(&self, m: f64) -> f64 {
        let (a, b, t) = self.between(m);
        a.limit + (b.limit - a.limit) * t
    }

    /// Forgets what lies before `m` metres, now and then.
    pub(super) fn forget(&mut self, m: f64) {
        let k = self.samples.partition_point(|s| s.m < m);
        if k > 200 {
            // The corner rounding looks back at the lane.
            self.samples.drain(..k);
            self.lane.drain(..k);
            self.forgotten += k;
        }
    }

    /// Picks the street after the last and lays the last one up to it, adding the halts on it.
    /// `false` where no way on is drawn.
    pub(super) fn extend<R: Roads>(
        &mut self,
        world: &World<R>,
        dice: &mut Dice,
        halts: &mut VecDeque<Halt>,
    ) -> bool {
        let Some((next, path)) = self.way_on(world, dice) else {
            return false;
        };
        let first_mark = self.forgotten + self.lane.len();
        let along = self.lay_lane(world, next, &path);
        self.add_halts(world, next, first_mark, &along, dice, halts);
        self.run = next;
        self.path = path;
        self.round(world.roads);
        true
    }

    /// The next street, most often straight on, and its path.
    fn way_on<R: Roads>(&self, world: &World<R>, dice: &mut Dice) -> Option<(Run, Vec<DVec2>)> {
        let mut ways: Vec<(Run, f64)> = world
            .net
            .onward(self.run)
            .map(|(next, turn)| {
                let often = match turn.y {
                    s if s < -0.5 => 0.2,
                    s if s > 0.5 => 0.15,
                    _ => 0.65,
                };
                (next, often)
            })
            .collect();
        while let Some(k) = dice.pick(ways.iter().map(|w| w.1)) {
            let (next, _) = ways.swap_remove(k);
            let path = world.net.path(next, world.basis)?;
            if drawn(&path, self.side, world.roads) {
                return Some((next, path));
            }
        }
        None
    }

    /// Lays the lane from where it ends to the corner with `next`, in points at most a metre
    /// apart. Says how far along its street (m) each of them is.
    fn lay_lane<R: Roads>(&mut self, world: &World<R>, next: Run, after: &[DVec2]) -> Vec<f64> {
        let path = in_pieces(&std::mem::take(&mut self.path));
        let after = &in_pieces(&after[..2])[..];
        let ways: Vec<DVec2> = path
            .windows(2)
            .chain([&after[..2]])
            .map(|p| (p[1] - p[0]).normalize_or_zero())
            .collect();
        let off = lane_m(world.net.half_m(self.run));
        let last = path.len() - 2;
        let mut along = Vec::new();
        let mut start_m = std::mem::take(&mut self.from_m);
        for (k, p) in path.windows(2).enumerate() {
            let (way, length) = (ways[k], p[0].distance(p[1]));
            let turn = kerb(way, self.side).dot(ways[k + 1]);
            let swings = k == last && turn > 0.5 && !self.build.nimble;
            let beyond = if k == last {
                lane_m(world.net.half_m(next))
            } else {
                off
            };
            let aside = self.aside;
            let ahead = path
                .get(k + 2)
                .map_or([after[0], after[1]], |&to| [p[1], to]);
            self.aside = aside_along(ahead, self.side, beyond, world.roads).unwrap_or(aside);
            let mut points = Vec::new();
            if self.swung && length > SWING_OVER_M + 6.0 {
                points.push(p[0] + kerb(way, self.side) * (off + aside) + way * SWING_OVER_M);
            }
            if swings && length > 2.0 * SWING_OVER_M + 6.0 {
                points.push(p[1] + kerb(way, self.side) * (off + aside) - way * SWING_OVER_M);
            }
            self.swung = swings;
            let out = if swings { SWING_M } else { [0.0; 2] };
            points.push(corner(
                p[1],
                [way, ways[k + 1]],
                self.side,
                [
                    (off - out[0]).max(0.0) + aside,
                    (beyond - out[1]).max(0.0) + self.aside,
                ],
            ));
            for to in points {
                self.lay_to(to, way, |at| along.push(start_m + (at - p[0]).dot(way)));
            }
            start_m += length;
        }
        along
    }

    /// Lays the lane straight on to `to`, unless that would turn it back.
    fn lay_to(&mut self, to: DVec2, way: DVec2, mut laid: impl FnMut(DVec2)) {
        let from = self.lane[self.lane.len() - 1];
        if (to - from).dot(way) < 0.5 {
            return;
        }
        let n = from.distance(to).ceil() as usize;
        for k in 1..=n {
            let at = from.lerp(to, k as f64 / n as f64);
            self.lane.push(at);
            laid(at);
        }
    }

    /// The stops, lights and junction on the street just laid, whose points are `along` it.
    fn add_halts<R: Roads>(
        &self,
        world: &World<R>,
        next: Run,
        first: usize,
        along: &[f64],
        dice: &mut Dice,
        halts: &mut VecDeque<Halt>,
    ) {
        let (net, run) = (world.net, self.run);
        let length = net.length_m(run);
        let mark = |m: f64| first + along.iter().position(|&a| a >= m).unwrap_or(along.len());
        // What the ways in and out of the marks look like: the street's own points are gone.
        let spot = |mark: usize| {
            let k = (mark - self.forgotten).clamp(1, self.lane.len() - 1);
            let way = (self.lane[k] - self.lane[k - 1]).normalize_or_zero();
            (
                self.lane[k] - kerb(way, self.side) * lane_m(net.half_m(run)),
                way,
            )
        };
        let mut found: Vec<Halt> = Vec::new();
        for m in net.lights(run) {
            if (AT_END_M..length - AT_END_M).contains(&m) {
                let (at, way) = spot(mark(m));
                if world.roads.lit(at) == Some(false) {
                    continue;
                }
                found.push(Halt::Gate(Gate {
                    stop: mark(m - 4.0),
                    clear: mark(m + 3.0),
                    places: vec![at],
                    lights: vec![(at, way)],
                    mind: None,
                }));
            }
        }
        for m in net.stops(run) {
            if self.build.serves_stops && dice.roll() < STOPS {
                found.push(Halt::Stop {
                    mark: mark(m + 2.0),
                    wait: dice.between(AT_STOP_S),
                });
            }
        }
        if let Some(every_m) = self.build.hailed_m {
            // Anywhere along the street but at its ends.
            let room = length - 2.0 * AT_END_M;
            let count = (room / every_m + dice.roll()).max(0.0) as usize;
            found.extend((0..count).map(|_| Halt::Stop {
                mark: mark(AT_END_M + room * dice.roll()),
                wait: dice.between(HAILED_S),
            }));
        }
        if net.at_junction(run) {
            found.push(Halt::Gate(self.junction(world, next, (&mark, &spot))));
        }
        found.sort_by_key(Halt::mark);
        for halt in found {
            add_halt(halts, halt, self.build.length_m);
        }
    }

    /// The junction at the end of the street just laid, on the way to `next`.
    fn junction<R: Roads>(
        &self,
        world: &World<R>,
        next: Run,
        (mark, spot): (&impl Fn(f64) -> usize, &impl Fn(usize) -> (DVec2, DVec2)),
    ) -> Gate {
        let (net, run) = (world.net, self.run);
        let length = net.length_m(run);
        let across = net.across_m(run);
        let end = self.forgotten + self.lane.len() - 1;
        let stop = mark(length - across - BEHIND_CROSSING_M);
        let (_, way) = spot(stop);
        // The junction's middle is where the next street starts.
        let at = net
            .path(next, world.basis)
            .map_or_else(|| spot(end).0, |p| p[0]);
        let lit = world.roads.lit(at).unwrap_or_else(|| {
            net.lights(run).any(|m| m >= length - AT_END_M)
                || net.lights(next).any(|m| m <= AT_END_M)
        });
        Gate {
            stop,
            clear: end + across.ceil() as usize + 2,
            places: vec![at],
            lights: if lit { vec![(at, way)] } else { Vec::new() },
            mind: None,
        }
    }

    /// Rounds the lane into samples as far as it is laid.
    fn round(&mut self, roads: &impl Roads) {
        let bell: [f64; 2 * ROUND_REACH + 1] = std::array::from_fn(|k| {
            let d = (k as f64 - ROUND_REACH as f64) / ROUND_M;
            (-0.5 * d * d).exp()
        });
        let whole: f64 = bell.iter().sum();
        let from = self.samples.len();
        for i in from..self.lane.len().saturating_sub(ROUND_REACH) {
            let sum: DVec2 = bell
                .iter()
                .enumerate()
                .map(|(k, w)| self.lane[(i + k).saturating_sub(ROUND_REACH)] * *w)
                .sum();
            let at = sum / whole;
            let way = (self.lane[i + 1] - self.lane[i.saturating_sub(1)]).normalize_or_zero();
            let sample = match self.samples.last() {
                None => Sample {
                    at: DVec3::new(at.x, roads.height_m(at, way, None).unwrap_or(0.0), at.y),
                    m: 0.0,
                    limit: f64::MAX,
                },
                Some(last) => {
                    let y = last.at.y;
                    let on = at.distance(last.at.truncate_height());
                    let rise = roads.height_m(at, way, Some(y)).map_or(0.0, |h| h - y);
                    let at = DVec3::new(at.x, y + rise.clamp(-STEEPEST, STEEPEST), at.y);
                    Sample {
                        at,
                        m: last.m + on,
                        limit: f64::MAX,
                    }
                }
            };
            self.samples.push(sample);
        }
        self.limit_speeds(from);
    }

    /// Works out how fast the samples from `from` on, and those before them, may be passed.
    fn limit_speeds(&mut self, from: usize) {
        const D: f64 = 1.5;
        let n = self.samples.len();
        let nimble = usize::from(self.build.nimble);
        let (sideways, quickest) = (SIDEWAYS[nimble], QUICKEST_TURN[nimble]);
        // A bus as far as `m` faces the way from its back axle to its front one.
        let facing = |m: f64| {
            let axle = m - self.build.front_m;
            let [front, back] = [axle, axle - self.build.wheelbase_m].map(|m| self.point(m));
            (front - back).truncate_height()
        };
        let fastest: Vec<f64> = self.samples[from..]
            .iter()
            .map(|s| {
                let bend = facing(s.m - D).angle_to(facing(s.m)).abs() / D;
                let bend = if bend.is_finite() {
                    bend.max(1e-4)
                } else {
                    1e-4
                };
                (sideways / bend).sqrt().min(quickest / bend)
            })
            .collect();
        for (sample, fastest) in self.samples[from..].iter_mut().zip(fastest) {
            sample.limit = fastest.max(SLOWEST);
        }
        for i in (1..n).rev() {
            let (before, after) = (self.samples[i - 1], self.samples[i]);
            let slowing = 2.0 * SLOW_FOR_BENDS * (after.m - before.m);
            let most = (after.limit.min(1e3).powi(2) + slowing).sqrt();
            self.samples[i - 1].limit = before.limit.min(most);
        }
    }
}

/// Adds a halt after the others: junctions too close together for a bus `length_m` long to stand
/// between are taken as one, and a stop is moved clear of the junction before it.
pub(super) fn add_halt(halts: &mut VecDeque<Halt>, halt: Halt, length_m: f64) {
    let room = length_m.ceil() as usize + 1;
    match (halts.back_mut(), halt) {
        (Some(Halt::Gate(last)), Halt::Gate(gate)) if gate.stop < last.clear + room => {
            last.clear = last.clear.max(gate.clear);
            last.places.extend(gate.places);
            last.lights.extend(gate.lights);
        }
        (Some(Halt::Gate(last)), Halt::Stop { mark, wait }) => {
            let mark = mark.max(last.clear + room);
            halts.push_back(Halt::Stop { mark, wait });
        }
        // Moved so far that the junction after it comes first: the bus doesn't stop there.
        (Some(&mut Halt::Stop { mark, .. }), Halt::Gate(gate)) if mark >= gate.stop => {
            halts.pop_back();
            add_halt(halts, Halt::Gate(gate), length_m);
        }
        (_, halt) => halts.push_back(halt),
    }
}
