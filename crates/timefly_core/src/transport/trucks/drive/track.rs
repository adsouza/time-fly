//! The line a truck drives: its lane of the highways it takes, laid some way ahead of it.
use bevy_math::{DVec2, DVec3};

use super::{Dice, IN_LANE_M, Pose, SEEN_M, Seen, World};
use crate::transport::trucks::highways::{Key, Point, Run};

/// How far ahead (m) a truck lays its line: far enough to slow for a tight ramp.
const LAID_M: f64 = 430.0;
/// The line is laid in points this far apart (m), each rounded with this many on both sides, by
/// a bell curve this wide (points).
const POINT_M: f64 = 2.0;
const ROUND_REACH: usize = 9;
const ROUND: f64 = 3.0;
/// The heights keep closer to the road.
const ROUND_HEIGHT: f64 = 1.0;
/// A truck changes over (m) from its lane on one road to that on the next.
const OVER_M: f64 = 80.0;
/// How often a truck leaves by an exit it passes.
const LEAVES: f64 = 0.12;
/// The hardest (m/s²) a truck is thrown sideways in a bend, how it slows for one, and the
/// slowest it takes any (m/s).
const SIDEWAYS: f64 = 1.7;
const SLOW_FOR_BENDS: f64 = 0.9;
const SLOWEST: f64 = 7.0;

#[derive(Copy, Clone, Debug)]
struct Sample {
    at: DVec3,
    /// How much (m) higher the road is for each metre to the right.
    tilt: f64,
    /// How far along the track it is (m).
    m: f64,
    /// The fastest (m/s) a truck may pass it, for the bends there and after.
    limit: f64,
}

/// The way a truck comes to a run that others lead to as well.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Join {
    run: Key,
    from: Key,
    lane: u8,
}

impl Join {
    /// Whether two trucks can't both be there at once.
    pub(super) fn meets(&self, other: &Join) -> bool {
        self.run == other.run && (self.lane == other.lane || self.from != other.from)
    }
}

/// A truck's line, laid ahead of it and forgotten behind it.
#[derive(Clone, Debug)]
pub(super) struct Track {
    /// The lane as the road is drawn, a point for each sample and [`ROUND_REACH`] more.
    lane_points: Vec<Point>,
    samples: Vec<Sample>,
    /// The run the line has come to, how far along it (m) and to the right of its middle the
    /// line starts, and whether it is laid already: then no way on was found.
    run: Key,
    from_m: f64,
    start_m: f64,
    laid: bool,
    lane: u8,
    /// Where it comes to runs that others join (the sample there).
    joins: Vec<(Join, usize)>,
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// `keys` (places and values, in order) at `m`.
fn between(keys: &[(f64, f64)], m: f64) -> f64 {
    let k = keys.partition_point(|key| key.0 <= m);
    match (k.checked_sub(1).map(|k| keys[k]), keys.get(k)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (m - a.0) / (b.0 - a.0).max(1e-9),
        (Some(a), None) => a.1,
        (None, Some(b)) => b.1,
        (None, None) => 0.0,
    }
}

fn bell(d: f64, wide: f64) -> f64 {
    (-0.5 * (d / wide).powi(2)).exp()
}

impl Track {
    /// A line that starts `from_m` metres along `run`, in lane `lane`.
    pub(super) fn new((run, from_m, lane): (Run, f64, u8), world: &World) -> Track {
        let lane = lane.min(world.net.lanes(run) - 1);
        Track {
            lane_points: Vec::new(),
            samples: Vec::new(),
            run: world.net.key(run),
            from_m,
            start_m: world.net.lane_m(run, lane, world.manners.left),
            laid: false,
            lane,
            joins: Vec::new(),
        }
    }

    /// How far it is laid (m).
    pub(super) fn end_m(&self) -> f64 {
        self.samples.last().map_or(0.0, |s| s.m)
    }

    /// Lays it on until it reaches far enough beyond `front`, or no way on is drawn.
    pub(super) fn lay(&mut self, front: f64, world: &World, good: &[bool], dice: &mut Dice) {
        while self.end_m() < front + LAID_M {
            let Some(run) = world.net.find(self.run) else {
                return;
            };
            let next = self.way_on(run, world, good, dice);
            if self.laid {
                let Some(next) = next else {
                    return;
                };
                self.turn_to(next, world);
            } else {
                self.lay_run(run, next, world);
                match next {
                    Some(next) => self.turn_to(next, world),
                    None => self.laid = true,
                }
                self.round();
            }
        }
    }

    /// Picks a way on after `run`: one that leads out of sight if there is one, along the
    /// highway more often than off it. It leaves only from the slow lane, and moves over to it
    /// if it has to.
    fn way_on(&mut self, run: Run, world: &World, good: &[bool], dice: &mut Dice) -> Option<Run> {
        let net = world.net;
        let ways = net.onward(run);
        let is_good = |w: &&Run| good.get(**w).copied().unwrap_or(false);
        let mut found: Vec<Run> = ways.iter().filter(is_good).copied().collect();
        if found.is_empty() {
            found = ways.to_vec();
        }
        let on_main = found.iter().any(|&w| !net.is_ramp(w));
        let stays = self.lane > 0 && on_main;
        let often = |w: &Run| match net.is_ramp(*w) {
            true if stays => 0.0,
            true if on_main => LEAVES,
            _ => 1.0,
        };
        let next = found[dice.pick(found.iter().map(often))?];
        if net.is_ramp(next) {
            self.lane = 0;
        }
        Some(next)
    }

    fn turn_to(&mut self, next: Run, world: &World) {
        let net = world.net;
        self.lane = self.lane.min(net.lanes(next) - 1);
        let from = std::mem::replace(&mut self.run, net.key(next));
        self.from_m = 0.0;
        self.laid = false;
        if net.merges(next) {
            let join = Join {
                run: self.run,
                from,
                lane: self.lane,
            };
            let there = self.lane_points.len().saturating_sub(1);
            self.joins.push((join, there));
        }
    }

    /// Lays the lane along `run`, up to where it changes over to `next`.
    fn lay_run(&mut self, run: Run, next: Option<Run>, world: &World) {
        let net = world.net;
        let own = |r: Run| net.lane_m(r, self.lane, world.manners.left);
        let here = own(run);
        // A slip road's line meets the lane it joins or leaves; two highways' lanes meet halfway.
        let end = match next {
            None => here,
            Some(next) => match (net.is_ramp(run), net.is_ramp(next)) {
                (true, false) => own(next),
                (false, true) => here,
                _ => (here + own(next)) / 2.0,
            },
        };
        let (from, to) = (self.from_m, net.length_m(run));
        let mut keys = vec![(from, self.start_m)];
        if to - from > 2.0 * OVER_M {
            keys.extend([(from + OVER_M, here), (to - OVER_M, here)]);
        }
        keys.push((to, end));
        self.start_m = end;
        let points: Vec<Point> = net.points(run).collect();
        let mut before = 0.0;
        for pair in points.windows(2) {
            let length = pair[0].at.distance(pair[1].at);
            let way = flat(pair[1].at - pair[0].at).normalize_or_zero();
            let steps = (length / POINT_M).ceil().max(1.0);
            for k in 0..steps as usize {
                let t = (k as f64 + 0.5) / steps;
                let m = before + length * t;
                if m < from {
                    continue;
                }
                let off = between(&keys, m);
                let tilt = pair[0].tilt + (pair[1].tilt - pair[0].tilt) * t;
                let side = way.perp() * off;
                let at = pair[0].at.lerp(pair[1].at, t);
                self.lane_points.push(Point {
                    at: at + DVec3::new(side.x, tilt * off, side.y),
                    tilt,
                });
            }
            before += length;
        }
    }

    /// Rounds the lane into samples as far as it is laid.
    fn round(&mut self) {
        let from = self.samples.len();
        for i in from..self.lane_points.len().saturating_sub(ROUND_REACH) {
            let mut sums = (DVec2::ZERO, 0.0, 0.0, 0.0, 0.0);
            // As many on each side: the line's start would bend otherwise.
            let reach = ROUND_REACH.min(i);
            for (k, p) in self.lane_points[i - reach..=i + reach].iter().enumerate() {
                let d = k as f64 - reach as f64;
                let (w, h) = (bell(d, ROUND), bell(d, ROUND_HEIGHT));
                sums.0 += flat(p.at) * w;
                sums.1 += w;
                sums.2 += p.at.y * h;
                sums.3 += p.tilt * w;
                sums.4 += h;
            }
            let at = sums.0 / sums.1;
            let at = DVec3::new(at.x, sums.2 / sums.4, at.y);
            let m = self.samples.last().map_or(0.0, |s| s.m + s.at.distance(at));
            self.samples.push(Sample {
                at,
                tilt: sums.3 / sums.1,
                m,
                limit: f64::MAX,
            });
        }
        self.limit_speeds(from);
    }

    /// Works out how fast the samples from `from` on, and those before them, may be passed.
    fn limit_speeds(&mut self, from: usize) {
        const D: usize = 5;
        let n = self.samples.len();
        let from = from.saturating_sub(D);
        for i in from.max(D)..n.saturating_sub(D) {
            let [a, b, c] = [i - D, i, i + D].map(|k| flat(self.samples[k].at));
            let turn = (b - a).angle_to(c - b).abs();
            let bend = turn / (a.distance(c) / 2.0).max(0.1);
            let limit = (SIDEWAYS / bend.max(1e-6)).sqrt().max(SLOWEST);
            self.samples[i].limit = limit;
        }
        for i in (1..n).rev() {
            let (a, b) = (self.samples[i - 1], self.samples[i]);
            let most = (b.limit * b.limit + 2.0 * SLOW_FOR_BENDS * (b.m - a.m)).sqrt();
            if most < a.limit {
                self.samples[i - 1].limit = most;
            } else if i < from {
                break;
            }
        }
    }

    /// The samples before and after `m` metres, and how far between them it is.
    fn about(&self, m: f64) -> (&Sample, &Sample, f64) {
        let k = self.samples.partition_point(|s| s.m <= m);
        let last = self.samples.len() - 1;
        let (a, b) = (
            &self.samples[k.saturating_sub(1).min(last)],
            &self.samples[k.min(last)],
        );
        let t = ((m - a.m) / (b.m - a.m).max(1e-6)).clamp(0.0, 1.0);
        (a, b, t)
    }

    /// The point `m` metres along and the way the track runs there.
    pub(super) fn point_and_way(&self, m: f64) -> (DVec3, DVec2) {
        let (a, b, t) = self.about(m);
        (a.at.lerp(b.at, t), flat(b.at - a.at).normalize_or_zero())
    }

    /// Something that stands on the line with one axle `m` metres along and another `behind`.
    pub(super) fn pose(&self, m: f64, behind: f64) -> Pose {
        let (front, _) = self.point_and_way(m);
        let (back, _) = self.point_and_way(m - behind);
        let ahead = (front - back).normalize_or(DVec3::X);
        let (a, b, t) = self.about(m - behind / 2.0);
        let across = flat(ahead).perp().normalize_or(DVec2::Y);
        let right = DVec3::new(across.x, a.tilt + (b.tilt - a.tilt) * t, across.y);
        // Level with the road across, and square to its own length.
        let right = (right - ahead * right.dot(ahead)).normalize_or(DVec3::Z);
        Pose {
            at: front,
            ahead,
            right,
        }
    }

    /// The fastest (m/s) a truck may go `m` metres along.
    pub(super) fn limit(&self, m: f64) -> f64 {
        let (a, b, _) = self.about(m);
        a.limit.min(b.limit)
    }

    /// The runs it comes to that others join, with how far (m) each still is from `front`, until
    /// `length` metres after.
    pub(super) fn joins(&self, front: f64, length: f64) -> impl Iterator<Item = (Join, f64)> + '_ {
        let there = self.joins.iter().filter_map(|(join, k)| {
            let left = self.samples.get(*k)?.m;
            Some((*join, left))
        });
        there
            .map(move |(join, m)| (join, m - front))
            .filter(move |(_, left)| *left > -length)
    }

    /// How far (m) from `front` the back of `other` is, if that is in its lane ahead.
    pub(super) fn gap_m(&self, front: f64, other: &Seen) -> Option<f64> {
        let first = self.samples.partition_point(|s| s.m < front);
        let last = self.samples.partition_point(|s| s.m < front + SEEN_M);
        let back = flat(other.back);
        let near = self.samples[first..last].iter().step_by(2).min_by(|a, b| {
            let far = |s: &Sample| flat(s.at).distance_squared(back);
            far(a).total_cmp(&far(b))
        })?;
        let (_, way) = self.point_and_way(near.m);
        let to = back - flat(near.at);
        let in_lane = to.perp_dot(way).abs() < IN_LANE_M
            && to.dot(way).abs() < 2.0 * POINT_M + 1.0
            && (near.at.y - other.back.y).abs() < 3.0
            && flat(other.ahead).dot(way) > 0.3;
        in_lane.then(|| near.m + to.dot(way) - front)
    }

    /// Forgets what lies before `m` metres, now and then. Gives how much shorter (m) it is.
    pub(super) fn forget(&mut self, m: f64) -> f64 {
        let k = self.samples.partition_point(|s| s.m < m);
        if k < 200 {
            return 0.0;
        }
        self.samples.drain(..k);
        self.lane_points.drain(..k);
        let gone = self.samples[0].m;
        for sample in &mut self.samples {
            sample.m -= gone;
        }
        self.joins.retain_mut(|(_, at)| {
            let left = at.checked_sub(k);
            *at = left.unwrap_or(0);
            left.is_some()
        });
        gone
    }
}
