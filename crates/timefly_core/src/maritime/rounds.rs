//! The boats of a city's canals (Venice's gondolas and water buses): the rounds they go on
//! through its channels, and where each boat is on its round at a clock.
//!
//! A canal is a few metres wide and its boats are seen from as near, so they may neither scrape
//! its walls nor pass through each other. Nothing is steered while the game runs: as for every
//! other vessel ([`super::motion`]), a boat's place is a function of the clock alone, so leaving
//! and coming back finds it where the clock says.
//!
//! - **The network** (`Network`): the channels ([`Channel`]) cut at their junctions.
//! - **Rounds** ([`Round`]): closed courses. Most go about the network without ever turning back
//!   (`circuits`): a gondola can't turn round in a rio narrower than itself. A water bus goes up
//!   its one wide channel and down again, waiting at its landing stages (`shuttle`). All keep to
//!   the right of the channel, and every metre of a round is tried with the hull at its true size
//!   against the walls (`Round::fits`).
//! - **No collisions.** Every round of a fleet takes a whole number of the fleet's headways, with
//!   a boat at each, so the whole pattern of boats comes again after one headway: when no two
//!   boats touch within one (`Timetable`), none ever do. A round's start is moved until it
//!   keeps clear of those before it, and a round that never does is left out.
//! - **Berths** (`berths`): where boats lie along the walls out of everyone's way.
//! - **Lakes** ([`on_pond`]): loops about open water, in no lane.
//! - **Pools** ([`pool_traffic`]): a landmark's pool has no network, but one course and its berths,
//!   both given.

mod ponds;

pub use ponds::{Lake, on_pond};

use std::collections::{BinaryHeap, HashMap, HashSet};

use bevy_math::{DVec2, IVec2};

use super::Hull;
use super::motion::slot_seed;
use crate::work::Checkpoint;

/// A stretch of open water between two walls, in region-local metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub points: Vec<DVec2>,
    /// Half its width (m) at each point.
    pub half_m: Vec<f64>,
    /// A course over open water that the canals open into, with no walls to lie along.
    pub open: bool,
}

/// How far (m) along a channel a bridge's opening reaches on each side of its middle.
const OPENING_M: f64 = 9.0;
/// How far (m) a channel's end may lie from another's water and still open into it.
const JOIN_M: f64 = 4.0;
/// Junctions within this (m) of each other along a channel are one.
const MERGE_M: f64 = 3.0;
/// The side (m) of the squares that stretches and boats are filed under.
const CELL_M: f64 = 32.0;

/// Where `p` is nearest to a polyline: how far off (m), how far along it (m), the point there and
/// the stretch it is on with the share of it gone.
fn nearest(points: &[DVec2], p: DVec2) -> (f64, f64, DVec2, usize, f64) {
    let mut best = (f64::INFINITY, 0.0, DVec2::ZERO, 0, 0.0);
    let mut along = 0.0;
    for (k, w) in points.windows(2).enumerate() {
        let ab = w[1] - w[0];
        let length = ab.length();
        let t = ((p - w[0]).dot(ab) / (length * length).max(1e-9)).clamp(0.0, 1.0);
        let q = w[0] + ab * t;
        let d = q.distance(p);
        if d < best.0 {
            best = (d, along + length * t, q, k, t);
        }
        along += length;
    }
    best
}

impl Channel {
    fn length_m(&self) -> f64 {
        self.points.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// The point `along` it (m) and half its width there.
    fn at(&self, along: f64) -> (DVec2, f64) {
        let mut left = along.max(0.0);
        for (k, w) in self.points.windows(2).enumerate() {
            let length = w[0].distance(w[1]);
            if left <= length || k + 2 == self.points.len() {
                let t = (left / length.max(1e-9)).min(1.0);
                let half = self.half_m[k] + (self.half_m[k + 1] - self.half_m[k]) * t;
                return (w[0].lerp(w[1], t), half);
            }
            left -= length;
        }
        (self.points[0], self.half_m[0])
    }

    /// It with an opening `half_m` wide on each side of the middle for [`OPENING_M`] either side of
    /// `at`, if that is on it; in two, with a gap between, where `half_m` is 0.
    pub fn narrowed(self, at: DVec2, half_m: f64) -> Vec<Channel> {
        /// How far (m) either side of the opening it takes to widen again.
        const WIDENS_M: f64 = 4.0;
        let (off, along, ..) = nearest(&self.points, at);
        if off > self.at(along).1 {
            return vec![self];
        }
        let length = self.length_m();
        let (from, to) = (along - OPENING_M, along + OPENING_M);
        let mut parts = Vec::new();
        if half_m <= 0.0 {
            if from > OPENING_M {
                parts.push(self.part(0.0, from));
            }
            if to < length - OPENING_M {
                parts.push(self.part(to, length));
            }
            return parts;
        }
        let mut one = self.part(0.0, 0.0);
        one.points.clear();
        one.half_m.clear();
        for (a, b, within) in [
            (0.0, from - WIDENS_M, false),
            (from, to, true),
            (to + WIDENS_M, length, false),
        ] {
            let (a, b) = (a.max(0.0), b.min(length));
            if a >= b {
                continue;
            }
            let part = self.part(a, b);
            one.points.extend(part.points);
            let half = part.half_m.into_iter();
            one.half_m
                .extend(half.map(|h| if within { h.min(half_m) } else { h }));
        }
        vec![one]
    }

    /// The part of it from `a` to `b` (m along it).
    fn part(&self, a: f64, b: f64) -> Channel {
        let (mut points, mut half_m) = (Vec::new(), Vec::new());
        let mut push = |(p, h): (DVec2, f64)| {
            points.push(p);
            half_m.push(h);
        };
        push(self.at(a));
        let mut along = 0.0;
        for k in 1..self.points.len() {
            along += self.points[k - 1].distance(self.points[k]);
            if along > a + 0.05 && along < b - 0.05 {
                push((self.points[k], self.half_m[k]));
            }
        }
        push(self.at(b));
        Channel {
            points,
            half_m,
            open: self.open,
        }
    }
}

/// The water of the channels, to try hulls against.
#[derive(Clone, Debug, Default)]
struct Basin {
    stretches: Vec<([DVec2; 2], [f64; 2])>,
    cells: HashMap<IVec2, Vec<u32>>,
}

fn cell(p: DVec2) -> IVec2 {
    (p / CELL_M).floor().as_ivec2()
}

impl Basin {
    fn new<'a>(channels: impl Iterator<Item = &'a Channel>) -> Basin {
        let mut basin = Basin::default();
        for c in channels {
            for k in 1..c.points.len() {
                let ends = [c.points[k - 1], c.points[k]];
                let half = [c.half_m[k - 1], c.half_m[k]];
                let reach = DVec2::splat(half[0].max(half[1]));
                let lo = cell(ends[0].min(ends[1]) - reach);
                let hi = cell(ends[0].max(ends[1]) + reach);
                let id = basin.stretches.len() as u32;
                basin.stretches.push((ends, half));
                for x in lo.x..=hi.x {
                    for y in lo.y..=hi.y {
                        basin.cells.entry(IVec2::new(x, y)).or_default().push(id);
                    }
                }
            }
        }
        basin
    }

    /// How far (m) `p` is inside the water; negative on land.
    fn inside_m(&self, p: DVec2) -> f64 {
        let near = self.cells.get(&cell(p)).into_iter().flatten();
        near.map(|&k| {
            let ([a, b], half) = self.stretches[k as usize];
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            half[0] + (half[1] - half[0]) * t - p.distance(a + ab * t)
        })
        .fold(f64::NEG_INFINITY, f64::max)
    }

    /// Whether a hull at `pose` keeps `clear_m` of the walls.
    fn holds(&self, pose: &Pose, hull: &Hull, clear_m: f64) -> bool {
        pose.outline(hull)
            .into_iter()
            .all(|p| self.inside_m(p) >= clear_m)
    }
}

/// A stretch of a channel between two junctions.
#[derive(Clone, Debug)]
struct Edge {
    nodes: [usize; 2],
    way: Channel,
    length_m: f64,
    least_half_m: f64,
}

/// Channels cut at their junctions.
#[derive(Clone, Debug, Default)]
struct Network {
    nodes: Vec<DVec2>,
    edges: Vec<Edge>,
    /// The ways out of each node: an edge taken forwards (`2 × edge`) or backwards (`+ 1`).
    out: Vec<Vec<usize>>,
    basin: Basin,
}

impl Network {
    /// Cuts `channels` where one runs into, or across, another.
    fn new(channels: &[Channel]) -> Network {
        let mut cuts: Vec<Vec<f64>> = channels.iter().map(|c| vec![0.0, c.length_m()]).collect();
        let boxes: Vec<[DVec2; 2]> = channels
            .iter()
            .map(|c| {
                let widest = c.half_m.iter().copied().fold(0.0, f64::max) + JOIN_M;
                let lo = c.points.iter().copied().fold(DVec2::INFINITY, DVec2::min);
                let hi = c.points.iter().copied().fold(-DVec2::INFINITY, DVec2::max);
                [lo - widest, hi + widest]
            })
            .collect();
        let mut spurs: Vec<Channel> = Vec::new();
        for (i, c) in channels.iter().enumerate() {
            for (j, other) in channels.iter().enumerate() {
                let apart = boxes[i][0].cmpgt(boxes[j][1]) | boxes[j][0].cmpgt(boxes[i][1]);
                if i == j || apart.any() {
                    continue;
                }
                for end in [0, c.points.len() - 1] {
                    let p = c.points[end];
                    let (d, along, q, k, t) = nearest(&other.points, p);
                    let half = other.half_m[k] + (other.half_m[k + 1] - other.half_m[k]) * t;
                    if d <= half + JOIN_M {
                        cuts[j].push(along);
                        if d > 0.05 {
                            spurs.push(Channel {
                                points: vec![p, q],
                                half_m: vec![c.half_m[end]; 2],
                                open: true,
                            });
                        }
                    }
                }
                if i < j {
                    let (mut a, mut at) = (0.0, Vec::new());
                    for v in c.points.windows(2) {
                        let mut b = 0.0;
                        for w in other.points.windows(2) {
                            if let Some((s, t)) = crossing([v[0], v[1]], [w[0], w[1]]) {
                                at.push([a + s * v[0].distance(v[1]), b + t * w[0].distance(w[1])]);
                            }
                            b += w[0].distance(w[1]);
                        }
                        a += v[0].distance(v[1]);
                    }
                    for [a, b] in at {
                        cuts[i].push(a);
                        cuts[j].push(b);
                    }
                }
            }
        }
        let mut net = Network {
            basin: Basin::new(channels.iter()),
            ..Network::default()
        };
        for (c, mut at) in channels.iter().zip(cuts) {
            at.sort_by(f64::total_cmp);
            let end = *at.last().expect("its ends");
            at.dedup_by(|b, a| *b - *a < MERGE_M);
            if let Some(last) = at.last_mut()
                && at_least_two(end, *last)
            {
                *last = end;
            }
            for w in at.windows(2) {
                net.join(c.part(w[0], w[1]));
            }
        }
        for s in spurs {
            net.join(s);
        }
        net
    }

    fn node(&mut self, p: DVec2) -> usize {
        let near = self.nodes.iter().position(|n| n.distance(p) < MERGE_M);
        near.unwrap_or_else(|| {
            self.nodes.push(p);
            self.out.push(Vec::new());
            self.nodes.len() - 1
        })
    }

    fn join(&mut self, way: Channel) {
        let nodes = [way.points[0], *way.points.last().expect("two points")].map(|p| self.node(p));
        let length_m = way.length_m();
        if nodes[0] == nodes[1] && length_m < 4.0 * MERGE_M {
            return;
        }
        let id = self.edges.len();
        self.out[nodes[0]].push(2 * id);
        self.out[nodes[1]].push(2 * id + 1);
        self.edges.push(Edge {
            nodes,
            least_half_m: way.half_m.iter().copied().fold(f64::INFINITY, f64::min),
            way,
            length_m,
        });
    }

    /// The node a way (an edge and its direction) leads to.
    fn head(&self, way: usize) -> usize {
        self.edges[way / 2].nodes[1 - way % 2]
    }

    /// The course of a way with half the channel's width at each point.
    fn course(&self, way: usize) -> Vec<(DVec2, f64)> {
        let c = &self.edges[way / 2].way;
        let mut course: Vec<_> = c
            .points
            .iter()
            .copied()
            .zip(c.half_m.iter().copied())
            .collect();
        if way % 2 == 1 {
            course.reverse();
        }
        course
    }

    /// The way it heads as it sets out (`end` false) or arrives, over its first or last few metres.
    fn heading(&self, way: usize, end: bool) -> DVec2 {
        const OVER_M: f64 = 6.0;
        let e = &self.edges[way / 2];
        let from_start = way.is_multiple_of(2) != end;
        let (a, b) = if from_start {
            (0.0, OVER_M.min(e.length_m))
        } else {
            ((e.length_m - OVER_M).max(0.0), e.length_m)
        };
        let d = (e.way.at(b).0 - e.way.at(a).0).normalize_or_zero();
        if way.is_multiple_of(2) { d } else { -d }
    }
}

/// Whether the last cut, merged into the one before it, must move back to the channel's end.
fn at_least_two(end: f64, last: f64) -> bool {
    end - last > 0.0 && last > 0.0
}

/// How far along each of two stretches they cross.
fn crossing(v: [DVec2; 2], w: [DVec2; 2]) -> Option<(f64, f64)> {
    let (r, s) = (v[1] - v[0], w[1] - w[0]);
    let area = r.perp_dot(s);
    if area.abs() < 1e-9 {
        return None;
    }
    let t = (w[0] - v[0]).perp_dot(s) / area;
    let u = (w[0] - v[0]).perp_dot(r) / area;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some((t, u))
}

/// A hull on the water: its middle and the way it heads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub at_m: DVec2,
    pub heading: DVec2,
}

impl Pose {
    /// Points round a hull's waterline: its bow and stern, drawn in, and its full beam between.
    fn outline(&self, hull: &Hull) -> [DVec2; 12] {
        let starboard = DVec2::new(-self.heading.y, self.heading.x);
        let (l, b) = (hull.length_m / 2.0, hull.beam_m / 2.0);
        [
            (1.0, 0.0),
            (0.7, 0.75),
            (0.7, -0.75),
            (0.3, 1.0),
            (0.3, -1.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (-0.3, 1.0),
            (-0.3, -1.0),
            (-0.7, 0.75),
            (-0.7, -0.75),
            (-1.0, 0.0),
        ]
        .map(|(u, v)| self.at_m + self.heading * (u * l) + starboard * (v * b))
    }

    /// Whether hulls `a` at `self` and `b` at `other` come within `clear_m` of each other, as
    /// boxes a little shorter than the pointed hulls in them.
    pub(super) fn meets(&self, a: &Hull, other: &Pose, b: &Hull, clear_m: f64) -> bool {
        let between = other.at_m - self.at_m;
        let far = (a.length_m + b.length_m) / 2.0 + clear_m;
        if between.length_squared() > far * far {
            return false;
        }
        let half = |h: &Hull| DVec2::new(h.length_m * 0.46, h.beam_m * 0.5);
        let (ha, hb) = (half(a), half(b));
        let axes = [
            self.heading,
            self.heading.perp(),
            other.heading,
            other.heading.perp(),
        ];
        axes.into_iter().all(|axis| {
            let reach = |p: &Pose, h: DVec2| {
                h.x * p.heading.dot(axis).abs() + h.y * p.heading.perp().dot(axis).abs()
            };
            between.dot(axis).abs() < reach(self, ha) + reach(other, hb) + clear_m
        })
    }
}

/// How the boats of one vessel go about the canals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fleet {
    pub hull: Hull,
    pub speed_mps: f64,
    /// The time (s) from one boat of a round to the next.
    pub headway_s: f64,
}

/// A closed course that a fleet's boats follow, one every headway.
#[derive(Clone, Debug, PartialEq)]
pub struct Round {
    /// Its points, [`STEP_M`] or so apart; the last joins the first.
    points: Vec<DVec2>,
    along_m: Vec<f64>,
    length_m: f64,
    /// Once round (s): a whole number of headways.
    pub lap_s: f64,
    /// How far on its boats are at the clock's zero (s).
    pub offset_s: f64,
    /// How far round (m) a boat is each second of its lap; none at a steady speed.
    diary: Vec<f64>,
    /// A boat's place and its heading each second of its lap, on a round that isn't one line
    /// (a ferry's, which backs off its berths). It has no points then.
    log: Vec<[f32; 4]>,
}

/// The spacing (m) of a round's points.
const STEP_M: f64 = 1.0;
/// A hull rides its course at two points this share of its length ahead of and behind its middle,
/// so that it swings through a bend as a boat does.
const RIDES_AT: f64 = 0.3;
/// The clearance (m) that a hull keeps from the walls.
const WALL_M: f64 = 0.1;
/// The clearance (m) that two hulls keep from each other: an oar and a hand's breadth.
const PASS_M: f64 = 0.45;

impl Round {
    fn new(points: Vec<DVec2>) -> Round {
        let mut along_m = vec![0.0];
        for w in points.windows(2) {
            along_m.push(along_m.last().unwrap() + w[0].distance(w[1]));
        }
        let length_m = along_m.last().unwrap() + points.last().unwrap().distance(points[0]);
        Round {
            points,
            along_m,
            length_m,
            lap_s: 1.0,
            offset_s: 0.0,
            diary: Vec::new(),
            log: Vec::new(),
        }
    }

    /// A round of the poses in `log`, one a second.
    pub(super) fn logged(log: &[Pose], offset_s: f64) -> Round {
        let row = |p: &Pose| [p.at_m.x, p.at_m.y, p.heading.x, p.heading.y].map(|x| x as f32);
        Round {
            points: Vec::new(),
            along_m: Vec::new(),
            length_m: log.len() as f64,
            lap_s: log.len() as f64,
            offset_s,
            diary: Vec::new(),
            log: log.iter().map(row).collect(),
        }
    }

    /// The logged pose `t` seconds into a lap, and the speed (m/s) it goes ahead at.
    fn log_at(&self, t: f64) -> (Pose, f64) {
        let n = self.log.len();
        let k = (t as usize).min(n - 1);
        let row = |k: usize| {
            let [x, z, u, v] = self.log[k % n].map(f64::from);
            (DVec2::new(x, z), DVec2::new(u, v))
        };
        let ((a, from), (b, to)) = (row(k), row(k + 1));
        let share = t - k as f64;
        let heading = from.lerp(to, share).normalize_or(from);
        let pose = Pose {
            at_m: a.lerp(b, share),
            heading,
        };
        (pose, (b - a).dot(heading))
    }

    pub fn points(&self) -> &[DVec2] {
        &self.points
    }

    /// Whether it is a log of poses, as a ferry's is.
    pub fn is_logged(&self) -> bool {
        !self.log.is_empty()
    }

    /// Whether a boat's middle ever comes within `near_m` of `at`.
    pub fn passes(&self, at: DVec2, near_m: f64) -> bool {
        let logged = self
            .log
            .iter()
            .map(|[x, z, ..]| DVec2::new(f64::from(*x), f64::from(*z)));
        let mut all = self.points.iter().copied().chain(logged);
        all.any(|p| p.distance_squared(at) < near_m * near_m)
    }

    /// How many boats are on it, a headway apart.
    pub fn boats(&self, headway_s: f64) -> u32 {
        (self.lap_s / headway_s).round() as u32
    }

    /// The point `s` metres round.
    fn at(&self, s: f64) -> DVec2 {
        let s = s.rem_euclid(self.length_m);
        let k = self.along_m.partition_point(|&a| a <= s).max(1) - 1;
        let next = self.along_m.get(k + 1).copied().unwrap_or(self.length_m);
        let t = (s - self.along_m[k]) / (next - self.along_m[k]).max(1e-9);
        self.points[k].lerp(self.points[(k + 1) % self.points.len()], t)
    }

    /// A hull `length_m` long at the place `s` that [`Round::travel`] gives: with its middle that
    /// many metres round, or that many seconds into a logged lap.
    pub fn pose(&self, s: f64, length_m: f64) -> Pose {
        if !self.log.is_empty() {
            return self.log_at(s).0;
        }
        let arm = length_m * RIDES_AT;
        let (bow, stern) = (self.at(s + arm), self.at(s - arm));
        Pose {
            at_m: (bow + stern) / 2.0,
            heading: (bow - stern).normalize_or(DVec2::X),
        }
    }

    /// How far round (m, or s on a logged round) boat `k` is at `elapsed_s`, and how fast it goes
    /// (m/s; less than 0 astern).
    pub fn travel(&self, k: u32, headway_s: f64, elapsed_s: f64) -> (f64, f64) {
        let t = (elapsed_s + self.offset_s + f64::from(k) * headway_s).rem_euclid(self.lap_s);
        if !self.log.is_empty() {
            return (t, self.log_at(t).1);
        }
        if self.diary.is_empty() {
            let speed = self.length_m / self.lap_s;
            return (t * speed, speed);
        }
        let n = self.diary.len();
        let each_s = self.lap_s / n as f64;
        let i = ((t / each_s) as usize).min(n - 1);
        let from = self.diary[i];
        let to = self.diary.get(i + 1).copied().unwrap_or(self.length_m);
        let share = (t / each_s - i as f64).clamp(0.0, 1.0);
        (from + (to - from) * share, (to - from) / each_s)
    }

    /// The first place (m round) at which `hull` comes too near a wall of `net`.
    fn scrape(&self, net: &Network, hull: &Hull) -> Option<f64> {
        let steps = (self.length_m / STEP_M).ceil() as usize;
        (0..steps)
            .map(|k| k as f64 * STEP_M)
            .find(|&s| !net.basin.holds(&self.pose(s, hull.length_m), hull, WALL_M))
    }

    /// Whether `hull` goes all the way round clear of the walls.
    fn fits(&self, net: &Network, hull: &Hull) -> bool {
        self.scrape(net, hull).is_none()
    }
}

/// The most (m) that a lane lies to the right of the middle of a broad channel, the water buses'
/// and the others': landing stages stand out from the walls outside both.
const LANES_M: [f64; 2] = [7.4, 2.8];

/// How far right (m) of the middle of a channel `half_m` wide on each side a hull `beam_m` broad
/// keeps, with a wider fleet (the water buses) outside it on a broad channel or not.
fn lane_m(half_m: f64, beam_m: f64, outer: bool) -> f64 {
    /// A channel this wide on each side has lanes for both.
    const BROAD_M: f64 = 13.0;
    let room = (half_m - beam_m / 2.0 - 0.5).max(0.0);
    let lane = match (half_m >= BROAD_M, outer) {
        (true, true) => (0.46 * half_m).min(LANES_M[0]),
        (true, false) => (0.17 * half_m).min(LANES_M[1]),
        (false, _) => 0.42 * half_m,
    };
    // Two boats that can't pass each other keep to the middle.
    if room < beam_m / 2.0 + PASS_M / 2.0 {
        0.0
    } else {
        lane.min(room)
    }
}

/// `course` (closed, each point with its half-width) moved into the right-hand lane, resampled
/// every [`STEP_M`] and rounded off at its corners.
fn in_lane(course: &[(DVec2, f64)], beam_m: f64, outer: bool, round_m: f64) -> Vec<DVec2> {
    let n = course.len();
    let mut moved = Vec::new();
    for k in 0..n {
        let ((a, ha), (b, hb)) = (course[k], course[(k + 1) % n]);
        let length = a.distance(b);
        if length < 1e-6 {
            continue;
        }
        let d = (b - a) / length;
        let right = DVec2::new(-d.y, d.x);
        let steps = (length / STEP_M).ceil().max(1.0) as usize;
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            moved.push(a.lerp(b, t) + right * lane_m(ha + (hb - ha) * t, beam_m, outer));
        }
    }
    let even = resampled(&moved);
    smoothed(even, round_m)
}

/// A closed course's points put [`STEP_M`] apart.
fn resampled(points: &[DVec2]) -> Vec<DVec2> {
    let line = Round::new(points.to_vec());
    let count = (line.length_m / STEP_M).round().max(8.0) as usize;
    let step = line.length_m / count as f64;
    (0..count).map(|k| line.at(k as f64 * step)).collect()
}

/// A closed course averaged three times over `round_m` on each side.
fn smoothed(mut points: Vec<DVec2>, round_m: f64) -> Vec<DVec2> {
    let r = (round_m / STEP_M).round().max(1.0) as usize;
    let n = points.len();
    if n <= 2 * r + 1 {
        return points;
    }
    for _ in 0..3 {
        let mut sum: DVec2 = (0..=2 * r).map(|k| points[(k + n - r) % n]).sum();
        let mut next = Vec::with_capacity(n);
        for k in 0..n {
            next.push(sum / (2 * r + 1) as f64);
            sum += points[(k + r + 1) % n] - points[(k + n - r) % n];
        }
        points = next;
    }
    resampled(&points)
}

/// Where every boat put on the water so far is through one headway of the slowest fleet.
struct Timetable {
    period_s: f64,
    /// By second and square.
    at: HashMap<(u32, IVec2), Vec<(Pose, Hull)>>,
    /// By square, at any time.
    ever: HashMap<IVec2, Vec<(Pose, Hull)>>,
}

impl Timetable {
    /// Of fleets whose headways all go into `period_s`.
    fn new(period_s: f64) -> Timetable {
        Timetable {
            period_s,
            at: HashMap::new(),
            ever: HashMap::new(),
        }
    }

    fn seconds(&self) -> u32 {
        self.period_s.round() as u32
    }

    /// Whether `hull` at `pose` keeps clear of the boats in `found` by the squares about it.
    fn clear<'a>(
        pose: &Pose,
        hull: &Hull,
        found: impl Fn(IVec2) -> Option<&'a Vec<(Pose, Hull)>>,
    ) -> bool {
        let c = cell(pose.at_m);
        (-1..=1).all(|x| {
            (-1..=1).all(|y| {
                found(c + IVec2::new(x, y))
                    .into_iter()
                    .flatten()
                    .all(|(p, h)| !pose.meets(hull, p, h, PASS_M))
            })
        })
    }

    /// The boats of `round`, second by second through the period.
    fn boats<'a>(&self, round: &'a Round, fleet: &'a Fleet) -> impl Iterator<Item = (u32, Pose)> {
        let boats = round.boats(fleet.headway_s);
        (0..self.seconds()).flat_map(move |t| {
            (0..boats).map(move |k| {
                let (s, _) = round.travel(k, fleet.headway_s, f64::from(t));
                (t, round.pose(s, fleet.hull.length_m))
            })
        })
    }

    /// Starts `round` at the first of [`STARTS`] times that keeps its boats clear of all the others,
    /// and puts them on the water; `false` when there is none.
    async fn admit(
        &mut self,
        round: &mut Round,
        fleet: &Fleet,
        first: f64,
        checkpoint: &mut impl Checkpoint,
    ) -> bool {
        /// How many times are tried in a headway.
        const STARTS: u32 = 24;
        for k in 0..STARTS {
            checkpoint.checkpoint().await;
            round.offset_s = fleet.headway_s * (first + f64::from(k) / f64::from(STARTS));
            let clear = self
                .boats(round, fleet)
                .all(|(t, p)| Self::clear(&p, &fleet.hull, |c| self.at.get(&(t, c))));
            if clear {
                self.enter(round, fleet);
                return true;
            }
        }
        false
    }

    /// Puts boats lying at `poses` on the water for good.
    fn lay(&mut self, poses: &[Pose], hull: &Hull) {
        for p in poses {
            let c = cell(p.at_m);
            for t in 0..self.seconds() {
                self.at.entry((t, c)).or_default().push((*p, *hull));
            }
            self.ever.entry(c).or_default().push((*p, *hull));
        }
    }

    fn enter(&mut self, round: &Round, fleet: &Fleet) {
        let boats: Vec<_> = self.boats(round, fleet).collect();
        for (t, p) in boats {
            let c = cell(p.at_m);
            self.at.entry((t, c)).or_default().push((p, fleet.hull));
            self.ever.entry(c).or_default().push((p, fleet.hull));
        }
    }

    /// Whether the boats of `round` keep clear of each other: a course may cross itself.
    fn keeps_apart(&self, round: &Round, fleet: &Fleet) -> bool {
        let boats = round.boats(fleet.headway_s);
        (0..fleet.headway_s.round() as u32).all(|t| {
            let at: Vec<Pose> = (0..boats)
                .map(|k| {
                    let (s, _) = round.travel(k, fleet.headway_s, f64::from(t));
                    round.pose(s, fleet.hull.length_m)
                })
                .collect();
            at.iter().enumerate().all(|(k, a)| {
                at[..k]
                    .iter()
                    .all(|b| !a.meets(&fleet.hull, b, &fleet.hull, PASS_M))
            })
        })
    }
}

/// A circuit's bounds (m).
const CIRCUIT_M: [f64; 2] = [350.0, 4_500.0];
/// The sharpest turn from one channel into another, as the cosine between their headings.
const TURN_COS: f64 = -0.75;
/// How much longer a channel seems to a new circuit for each that already takes it.
const SHARED: f64 = 4.0;
/// How often a circuit is sought again round a corner that its hull couldn't take.
const DETOURS: usize = 8;
/// How far (m) either side of its corners a course is rounded off, the first tried first.
const ROUNDING_M: [f64; 3] = [3.0, 2.0, 5.0];

#[derive(PartialEq)]
struct Reached(f64, usize);

impl Eq for Reached {}
impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Reached {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // The nearest first out of the heap.
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

impl Network {
    /// The shortest way round from `first` back into it that turns back nowhere, takes no corner in
    /// `barred` and no channel narrower than `least_half_m`: the ways, `first` first.
    fn circuit(
        &self,
        first: usize,
        least_half_m: f64,
        used: &[u32],
        barred: &HashSet<(usize, usize)>,
    ) -> Option<Vec<usize>> {
        let ways = 2 * self.edges.len();
        let mut cost = vec![f64::INFINITY; ways];
        let mut from = vec![usize::MAX; ways];
        let mut heap = BinaryHeap::from([Reached(0.0, first)]);
        while let Some(Reached(d, way)) = heap.pop() {
            if way == first && d > 0.0 {
                let mut round = vec![first];
                let mut at = from[first];
                while at != first {
                    round.push(at);
                    at = from[at];
                }
                round[1..].reverse();
                return Some(round);
            }
            if d > cost[way] && way != first || d > CIRCUIT_M[1] * (1.0 + SHARED) {
                continue;
            }
            let heading = self.heading(way, true);
            for &next in &self.out[self.head(way)] {
                let e = &self.edges[next / 2];
                if next / 2 == way / 2
                    || e.least_half_m < least_half_m
                    || barred.contains(&(way, next))
                    || heading.dot(self.heading(next, false)) < TURN_COS
                {
                    continue;
                }
                let to = d + e.length_m * (1.0 + SHARED * f64::from(used[next / 2]));
                if to < cost[next] {
                    cost[next] = to;
                    from[next] = way;
                    heap.push(Reached(to, next));
                }
            }
        }
        None
    }

    /// The course round `ways`, and how far round each begins (m).
    fn along(&self, ways: &[usize]) -> (Vec<(DVec2, f64)>, Vec<f64>) {
        let (mut course, mut starts, mut length) = (Vec::new(), Vec::new(), 0.0);
        for &way in ways {
            starts.push(length);
            length += self.edges[way / 2].length_m;
            let mut part = self.course(way);
            part.pop();
            course.extend(part);
        }
        (course, starts)
    }

    /// A circuit through `first` that `fleet`'s hull can go round.
    fn round_from(&self, first: usize, fleet: &Fleet, used: &[u32]) -> Option<(Round, Vec<usize>)> {
        let hull = &fleet.hull;
        let least_half = hull.beam_m / 2.0 + 1.0;
        let mut barred = HashSet::new();
        for _ in 0..DETOURS {
            let ways = self.circuit(first, least_half, used, &barred)?;
            let (course, starts) = self.along(&ways);
            let mut scraped = 0.0;
            for round_m in ROUNDING_M {
                let mut round = Round::new(in_lane(&course, hull.beam_m, false, round_m));
                if !(CIRCUIT_M[0]..=CIRCUIT_M[1]).contains(&round.length_m) {
                    return None;
                }
                match round.scrape(self, hull) {
                    None => {
                        let headways = round.length_m / fleet.speed_mps / fleet.headway_s;
                        round.lap_s = headways.round().max(1.0) * fleet.headway_s;
                        return Some((round, ways));
                    }
                    Some(s) => scraped = s / round.length_m,
                }
            }
            // The corner nearest to where it scraped.
            let total = starts.last()? + self.edges[ways.last()? / 2].length_m;
            let at = scraped * total;
            let gap = |s: f64| (s - at).abs().min(total - (s - at).abs());
            let corner =
                (0..ways.len()).min_by(|&a, &b| gap(starts[a]).total_cmp(&gap(starts[b])))?;
            barred.insert((ways[(corner + ways.len() - 1) % ways.len()], ways[corner]));
        }
        None
    }
}

/// Rounds for `fleet` through the whole of `net` until about `count` boats are out, every channel
/// a hull can go through taken once before any is taken again. Each is on `table`. `name` seeds
/// their order.
async fn circuits(
    net: &Network,
    table: &mut Timetable,
    fleet: &Fleet,
    count: u32,
    name: &str,
    checkpoint: &mut impl Checkpoint,
) -> Vec<Round> {
    let mut used = vec![0u32; net.edges.len()];
    let mut tried: HashSet<usize> = HashSet::new();
    let mut order: Vec<usize> = (0..2 * net.edges.len()).collect();
    order.sort_by_key(|&way| slot_seed(name, way as u32));
    let (mut rounds, mut boats) = (Vec::new(), 0);
    for least_used in 0..3 {
        for &way in &order {
            if boats >= count {
                return rounds;
            }
            if used[way / 2] > least_used || !tried.insert(way + least_used as usize * order.len())
            {
                continue;
            }
            checkpoint.checkpoint().await;
            let Some((mut round, ways)) = net.round_from(way, fleet, &used) else {
                continue;
            };
            checkpoint.checkpoint().await;
            let first = f64::from((slot_seed(name, way as u32) >> 20) as u16) / 65_536.0;
            if !table.keeps_apart(&round, fleet)
                || !table.admit(&mut round, fleet, first, checkpoint).await
            {
                continue;
            }
            for w in ways {
                used[w / 2] += 1;
            }
            boats += round.boats(fleet.headway_s);
            rounds.push(round);
        }
    }
    rounds
}

/// The time (s) between the boats of a round, and what every other headway is a multiple of.
const HEADWAY_S: f64 = 160.0;
/// Boats lying at berths for each that is out.
const BERTHED: f64 = 0.5;

/// A vessel of the place, and how it goes about.
#[derive(Clone, Copy, Debug)]
pub struct Service<'a> {
    /// Seeds its rounds and berths.
    pub name: &'a str,
    pub hull: Hull,
    pub speed_mps: f64,
    /// Boats per 100 km of canal, or of a lake's shore.
    pub traffic_per_100km: f64,
    /// The channel (its index) it goes up and down as a water bus, and its stages.
    pub line: Option<(usize, &'a [DVec2])>,
}

/// A vessel's rounds and where its other boats lie.
#[derive(Clone, Debug)]
pub struct Traffic {
    pub fleet: Fleet,
    pub rounds: Vec<Round>,
    pub berths: Vec<Pose>,
}

/// The traffic of every one of `services` on `channels`, in their order, none in another's way.
pub async fn traffic(
    channels: &[Channel],
    services: &[Service<'_>],
    checkpoint: &mut impl Checkpoint,
) -> Vec<Traffic> {
    let net = Network::new(channels);
    let boats = |s: &Service, length_m: f64| s.traffic_per_100km * length_m / 100_000.0;
    let mut out: Vec<Traffic> = services
        .iter()
        .map(|s| {
            let headways = s.line.map_or(1.0, |(k, _)| {
                let length_m = channels[k].length_m();
                let lap_s = 2.0 * length_m / s.speed_mps;
                (lap_s / boats(s, length_m).max(1.0) / HEADWAY_S)
                    .round()
                    .max(1.0)
            });
            Traffic {
                fleet: Fleet {
                    hull: s.hull,
                    speed_mps: s.speed_mps,
                    headway_s: headways * HEADWAY_S,
                },
                rounds: Vec::new(),
                berths: Vec::new(),
            }
        })
        .collect();
    let period_s = out.iter().map(|t| t.fleet.headway_s).product::<f64>()
        / HEADWAY_S.powi(out.len() as i32 - 1);
    let mut table = Timetable::new(period_s);
    // The water buses first: the others find their times round them.
    for (s, t) in services.iter().zip(&mut out) {
        if let Some((k, stages)) = s.line {
            let line = shuttle(
                &net,
                &mut table,
                &t.fleet,
                &channels[k],
                true,
                stages,
                checkpoint,
            );
            t.rounds.extend(line.await);
        }
    }
    let canals_m: f64 = channels
        .iter()
        .filter(|c| !c.open)
        .map(Channel::length_m)
        .sum();
    for (s, t) in services.iter().zip(&mut out) {
        if s.line.is_none() {
            let count = boats(s, canals_m).ceil() as u32;
            t.rounds = rounds(
                &net, channels, &mut table, &t.fleet, count, s.name, checkpoint,
            )
            .await;
        }
    }
    for (s, t) in services.iter().zip(&mut out) {
        if s.line.is_none() {
            checkpoint.checkpoint().await;
            let count = (boats(s, canals_m) * BERTHED).ceil() as usize;
            t.berths = berths(&net, &table, &s.hull, count, s.name);
        }
    }
    out
}

/// The traffic of `service` on a pool: boats spread evenly round its one closed `course`, by their
/// number to the length of it and at least one, and others lying at `berths`.
pub fn pool_traffic(course: &[DVec2], berths: Vec<Pose>, service: &Service) -> Traffic {
    /// How far (m) on each side its corners are rounded over.
    const ROUNDING_M: f64 = 3.0;
    let mut round = Round::new(smoothed(resampled(course), ROUNDING_M));
    let boats = (service.traffic_per_100km * round.length_m / 100_000.0).round();
    round.lap_s = round.length_m / service.speed_mps;
    Traffic {
        fleet: Fleet {
            hull: service.hull,
            speed_mps: service.speed_mps,
            headway_s: round.lap_s / boats.max(1.0),
        },
        rounds: vec![round],
        berths,
    }
}

/// A channel shorter than this (m) has no shuttle of its own.
const SHUTTLE_LEAST_M: f64 = 150.0;
/// A round this near (m) the middle of a channel goes down it.
const DOWN_IT_M: f64 = 8.0;

/// [`circuits`], and shuttles up and down whatever `channels` of `net` most of whose length no
/// circuit takes, where they are wide enough for `fleet`'s hull to turn about in.
async fn rounds(
    net: &Network,
    channels: &[Channel],
    table: &mut Timetable,
    fleet: &Fleet,
    count: u32,
    name: &str,
    checkpoint: &mut impl Checkpoint,
) -> Vec<Round> {
    let mut rounds = circuits(net, table, fleet, count, name, checkpoint).await;
    let taken: HashSet<IVec2> = rounds
        .iter()
        .flat_map(|r| &r.points)
        .map(|p| (*p / DOWN_IT_M).round().as_ivec2())
        .collect();
    let near = |p: DVec2| {
        let c = (p / DOWN_IT_M).round().as_ivec2();
        (-1..=1).any(|x| (-1..=1).any(|y| taken.contains(&(c + IVec2::new(x, y)))))
    };
    for c in channels.iter().filter(|c| !c.open) {
        let length_m = c.length_m();
        let narrowest = c.half_m.iter().copied().fold(f64::INFINITY, f64::min);
        if length_m < SHUTTLE_LEAST_M || narrowest < fleet.hull.length_m * TURNS_IN {
            continue;
        }
        let samples = (length_m / DOWN_IT_M) as u32;
        let along = (0..samples).map(|k| (f64::from(k) + 0.5) * DOWN_IT_M);
        if along.filter(|&s| near(c.at(s).0)).count() as u32 * 2 > samples {
            continue;
        }
        checkpoint.checkpoint().await;
        rounds.extend(shuttle(net, table, fleet, c, false, &[], checkpoint).await);
    }
    rounds
}

/// Half the width of the water a hull turns about in, as a share of its length.
const TURNS_IN: f64 = 0.6;

/// How a water bus gathers way and slows down (m/s²), and how long it waits at a stage (s).
const BUS_ACCEL: f64 = 0.35;
const BUS_WAIT_S: f64 = 22.0;
/// A stage further (m) from the bus's course than this is another line's.
const STAGE_REACH_M: f64 = 30.0;
/// The course swings in to a stage over this far (m) each way.
const PULL_IN_M: f64 = 45.0;

/// The round of a fleet that goes up `channel` and down again, turning about in the water at its
/// ends, in the lane of the water buses (`outer`) or of the others inside it, and waits at each of `stages` (where the middle of its hull lies alongside) on the side it
/// passes. `None` when the hull can't go round, or meets a boat already on `table`.
async fn shuttle(
    net: &Network,
    table: &mut Timetable,
    fleet: &Fleet,
    channel: &Channel,
    outer: bool,
    stages: &[DVec2],
    checkpoint: &mut impl Checkpoint,
) -> Option<Round> {
    let hull = &fleet.hull;
    // Room to turn about at the ends.
    let end = channel.half_m[0].max(hull.length_m * TURNS_IN) + 2.0;
    let up = channel.part(end, channel.length_m() - end);
    let mut course: Vec<_> = up
        .points
        .iter()
        .copied()
        .zip(up.half_m.iter().copied())
        .collect();
    course.extend(course.clone().into_iter().rev());
    let points = in_lane(&course, hull.beam_m, outer, 8.0);
    let (points, halts) = calls(points, stages);
    let mut round = Round::new(points);
    if !round.fits(net, hull) {
        return None;
    }
    keep_diary(&mut round, fleet, &halts);
    let goes =
        table.keeps_apart(&round, fleet) && table.admit(&mut round, fleet, 0.0, checkpoint).await;
    goes.then_some(round)
}

/// `points` swung in to each stage nearer to it than to the way back, and how far round (m) each lies.
fn calls(mut points: Vec<DVec2>, stages: &[DVec2]) -> (Vec<DVec2>, Vec<f64>) {
    let n = points.len();
    let mut at = Vec::new();
    for &stage in stages {
        let k = (0..n)
            .min_by(|&a, &b| {
                let d = |k: usize| points[k].distance_squared(stage);
                d(a).total_cmp(&d(b))
            })
            .expect("a course");
        if points[k].distance(stage) <= STAGE_REACH_M {
            at.push((k, stage - points[k]));
        }
    }
    let course = points.clone();
    for &(k, off) in &at {
        let reach = (PULL_IN_M / STEP_M) as isize;
        for j in -reach..=reach {
            let i = (k as isize + j).rem_euclid(n as isize) as usize;
            let t = 1.0 - (j.abs() as f64 / reach as f64);
            let ease = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
            let moved = course[i] + off * ease;
            // Two stages close together: the farther out of the two.
            if moved.distance(course[i]) > points[i].distance(course[i]) {
                points[i] = moved;
            }
        }
    }
    let round = Round::new(points.clone());
    let mut halts: Vec<f64> = at.iter().map(|(k, _)| round.along_m[*k]).collect();
    halts.sort_by(f64::total_cmp);
    (points, halts)
}

/// Writes `round`'s diary: at `fleet`'s speed between `halts` (m round), slowing to a wait at each,
/// the waits drawn out until the lap is a whole number of headways.
fn keep_diary(round: &mut Round, fleet: &Fleet, halts: &[f64]) {
    let v = fleet.speed_mps;
    // The time and the place at `t` into a leg of `length` from rest to rest.
    let leg = |length: f64, t: f64| {
        let top = v.min((length * BUS_ACCEL).sqrt());
        let (ramp_s, ramp_m) = (top / BUS_ACCEL, top * top / BUS_ACCEL / 2.0);
        let whole = 2.0 * ramp_s + (length - 2.0 * ramp_m) / top;
        let from_end = whole - t;
        let s = if t < ramp_s {
            BUS_ACCEL * t * t / 2.0
        } else if from_end < ramp_s {
            length - BUS_ACCEL * from_end.max(0.0).powi(2) / 2.0
        } else {
            ramp_m + top * (t - ramp_s)
        };
        (whole, s)
    };
    if halts.is_empty() {
        let headways = (round.length_m / v / fleet.headway_s).round().max(1.0);
        round.lap_s = headways * fleet.headway_s;
        return;
    }
    let next = |k: usize| {
        let to = halts
            .get(k + 1)
            .copied()
            .unwrap_or(halts[0] + round.length_m);
        to - halts[k]
    };
    let sailing: f64 = (0..halts.len()).map(|k| leg(next(k), 0.0).0).sum();
    let least = sailing + BUS_WAIT_S * halts.len() as f64;
    round.lap_s = (least / fleet.headway_s).ceil() * fleet.headway_s;
    let wait_s = (round.lap_s - sailing) / halts.len() as f64;
    // From the first stage on, then turned to begin where the course does.
    let mut diary = Vec::new();
    let (mut k, mut begun) = (0, 0.0);
    for t in 0..round.lap_s.round() as usize {
        let t = t as f64;
        while k + 1 < halts.len() && t >= begun + wait_s + leg(next(k), 0.0).0 {
            begun += wait_s + leg(next(k), 0.0).0;
            k += 1;
        }
        diary.push(halts[k] + leg(next(k), (t - begun - wait_s).max(0.0)).1);
    }
    let wrap = diary.iter().position(|&s| s >= round.length_m).unwrap_or(0);
    diary.rotate_left(wrap);
    for s in &mut diary {
        *s = s.rem_euclid(round.length_m);
    }
    round.diary = diary;
}

/// The least half-width (m) of a channel with room for boats to lie along its walls.
const BERTH_HALF_M: f64 = 4.6;

/// Up to `count` berths for `hull` along the walls of `net`, a few side by side down the channel
/// where there are any, clear of every boat on `table` at any time.
fn berths(net: &Network, table: &Timetable, hull: &Hull, count: usize, name: &str) -> Vec<Pose> {
    /// The most boats in a row, and the room (m) between them.
    const ROW: u64 = 5;
    const GAP_M: f64 = 1.4;
    /// How far (m) from a corner the first lies.
    const CORNER_M: f64 = 9.0;
    let step = hull.length_m + GAP_M;
    let mut rows: Vec<(u64, usize, f64, bool)> = Vec::new();
    for (k, e) in net.edges.iter().enumerate() {
        if e.way.open {
            continue;
        }
        let places = ((e.length_m - 2.0 * CORNER_M) / (step * 3.0))
            .floor()
            .max(0.0) as u32;
        for place in 0..places {
            for right in [false, true] {
                let seed = slot_seed(name, (k as u32) << 12 | place << 1 | u32::from(right));
                let start = CORNER_M + (f64::from(place) + 0.5) * step * 3.0;
                rows.push((seed, k, start, right));
            }
        }
    }
    rows.sort_by_key(|r| r.0);
    let mut found: Vec<Pose> = Vec::new();
    for (seed, k, start, right) in rows {
        let e = &net.edges[k];
        for boat in 0..1 + seed % ROW {
            if found.len() >= count {
                return found;
            }
            let along = start + boat as f64 * step;
            if along + hull.length_m / 2.0 + CORNER_M > e.length_m {
                break;
            }
            let (a, half) = e.way.at(along - 1.0);
            let (b, _) = e.way.at(along + 1.0);
            if half < BERTH_HALF_M {
                continue;
            }
            let heading = (b - a).normalize_or(DVec2::X);
            let side = DVec2::new(-heading.y, heading.x) * if right { 1.0 } else { -1.0 };
            let pose = Pose {
                at_m: (a + b) / 2.0 + side * (half - hull.beam_m / 2.0 - 0.35),
                heading: if right { heading } else { -heading },
            };
            let others = found.iter().all(|p| !pose.meets(hull, p, hull, 0.6));
            if others
                && net.basin.holds(&pose, hull, 0.05)
                && Timetable::clear(&pose, hull, |c| table.ever.get(&c))
            {
                found.push(pose);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_lite::future::block_on;

    const GONDOLA: Hull = Hull {
        length_m: 10.8,
        beam_m: 1.4,
        draft_m: 0.25,
    };
    const BUS: Hull = Hull {
        length_m: 23.9,
        beam_m: 4.2,
        draft_m: 1.3,
    };

    fn channel(points: &[[f64; 2]], half_m: f64) -> Channel {
        Channel {
            points: points.iter().map(|p| DVec2::from_array(*p)).collect(),
            half_m: vec![half_m; points.len()],
            open: false,
        }
    }

    /// A broad canal along the top of a grid of narrow ones.
    fn town() -> Vec<Channel> {
        let mut town = vec![channel(
            &[[-60.0, 0.0], [500.0, -20.0], [1_060.0, 0.0]],
            28.0,
        )];
        for x in [0.0, 200.0, 400.0, 600.0, 800.0, 1_000.0] {
            // Each opens into the broad one a few metres short of its middle.
            town.push(channel(&[[x, 20.0], [x + 5.0, 450.0]], 4.0));
        }
        for y in [150.0, 300.0, 445.0] {
            town.push(channel(&[[0.0, y], [1_005.0, y]], 5.0));
        }
        town
    }

    fn services(stages: &[DVec2]) -> [Service<'_>; 2] {
        [
            Service {
                name: "gondolas",
                hull: GONDOLA,
                speed_mps: 1.2,
                traffic_per_100km: 800.0,
                line: None,
            },
            Service {
                name: "buses",
                hull: BUS,
                speed_mps: 3.0,
                traffic_per_100km: 200.0,
                line: Some((0, stages)),
            },
        ]
    }

    fn at(t: &Traffic, elapsed_s: f64) -> Vec<Pose> {
        t.rounds
            .iter()
            .flat_map(|r| {
                (0..r.boats(t.fleet.headway_s)).map(move |k| {
                    let (s, _) = r.travel(k, t.fleet.headway_s, elapsed_s);
                    r.pose(s, t.fleet.hull.length_m)
                })
            })
            .collect()
    }

    #[test]
    fn boats_keep_clear_of_walls_and_each_other_at_any_time() {
        let town = town();
        let stages = [DVec2::new(250.0, 6.0), DVec2::new(700.0, -32.0)];
        let traffic = block_on(traffic(&town, &services(&stages), &mut ()));
        let basin = Basin::new(town.iter());
        assert!(
            at(&traffic[0], 0.0).len() >= 20,
            "{:?}",
            at(&traffic[0], 0.0).len()
        );
        assert_eq!(traffic[1].rounds.len(), 1);
        assert!(traffic[0].berths.len() > 5 && traffic[1].berths.is_empty());
        // Odd times over a day and a half, on and between the seconds they were tried at.
        for k in 0..400 {
            let t = f64::from(k) * 331.7;
            let boats: Vec<(Pose, Hull)> = traffic
                .iter()
                .flat_map(|t_| {
                    let hull = t_.fleet.hull;
                    let all = at(t_, t).into_iter().chain(t_.berths.iter().copied());
                    all.map(move |p| (p, hull))
                })
                .collect();
            for (i, (a, ha)) in boats.iter().enumerate() {
                assert!(basin.holds(a, ha, 0.0), "aground at {t} s: {a:?}");
                for (b, hb) in &boats[..i] {
                    assert!(!a.meets(ha, b, hb, 0.1), "{a:?} meets {b:?} at {t} s");
                }
            }
        }
    }

    #[test]
    fn every_canal_that_can_be_gone_round_is_taken() {
        let town = town();
        let traffic = block_on(traffic(&town, &services(&[]), &mut ()));
        for (k, c) in town.iter().enumerate() {
            let middle = c.at(c.length_m() * 0.45).0;
            let taken = traffic[0]
                .rounds
                .iter()
                .any(|r| r.points.iter().any(|p| p.distance(middle) < 6.0));
            assert!(taken, "no boat on channel {k}");
        }
    }

    /// A town with one canal has boats up and down it.
    #[test]
    fn a_bridge_leaves_an_opening_or_none() {
        let whole = channel(&[[0.0, 0.0], [100.0, 0.0], [200.0, 0.0]], 20.0);
        let opened = whole.clone().narrowed(DVec2::new(100.0, 3.0), 3.5);
        let [one] = &opened[..] else {
            panic!("{opened:?}")
        };
        assert!((one.length_m() - 200.0).abs() < 1e-6);
        for (along, half) in [
            (50.0, 20.0),
            (92.0, 3.5),
            (100.0, 3.5),
            (108.0, 3.5),
            (150.0, 20.0),
        ] {
            assert_eq!(one.at(along).1, half, "{along}");
        }
        let closed = whole.clone().narrowed(DVec2::new(100.0, 3.0), 0.0);
        let lengths: Vec<f64> = closed.iter().map(Channel::length_m).collect();
        assert_eq!(lengths, [91.0, 91.0]);
        assert_eq!(
            whole.clone().narrowed(DVec2::new(100.0, 30.0), 0.0),
            [whole]
        );
    }

    #[test]
    fn a_lone_canal_has_boats_up_and_down_it() {
        let lone = [channel(&[[0.0, 0.0], [600.0, 40.0]], 12.0)];
        let traffic = block_on(traffic(&lone, &services(&[])[..1], &mut ()));
        assert_eq!(traffic[0].rounds.len(), 1);
        let (out, back): (Vec<_>, Vec<_>) = at(&traffic[0], 5.0)
            .into_iter()
            .partition(|p| p.heading.x > 0.0);
        assert!(!out.is_empty() && !back.is_empty());
        // Each keeps to its own right.
        let middle = |p: &Pose| p.at_m.y - p.at_m.x * 40.0 / 600.0;
        assert!(
            out.iter()
                .filter(|p| p.at_m.x < 550.0)
                .all(|p| middle(p) > 0.5)
        );
        assert!(
            back.iter()
                .filter(|p| p.at_m.x > 50.0)
                .all(|p| middle(p) < -0.5)
        );
    }

    #[test]
    fn a_water_bus_waits_alongside_its_stages() {
        let town = town();
        let stages = [DVec2::new(250.0, 6.0), DVec2::new(700.0, -32.0)];
        let traffic = block_on(traffic(&town, &services(&stages), &mut ()));
        let (round, headway_s) = (&traffic[1].rounds[0], traffic[1].fleet.headway_s);
        let mut waited = [0; 2];
        let mut fastest: f64 = 0.0;
        for t in 0..round.lap_s as u32 {
            let (s, speed) = round.travel(0, headway_s, f64::from(t) + 0.5);
            fastest = fastest.max(speed);
            let at_m = round.pose(s, BUS.length_m).at_m;
            for (stage, waited) in stages.iter().zip(&mut waited) {
                if speed < 0.01 && at_m.distance(*stage) < 2.0 {
                    *waited += 1;
                }
            }
        }
        assert!(waited.iter().all(|&s| s >= 20), "{waited:?}");
        assert!((2.5..3.1).contains(&fastest), "{fastest} m/s");
    }

    #[test]
    fn boats_keep_near_their_speed() {
        let traffic = block_on(traffic(&town(), &services(&[]), &mut ()));
        for r in &traffic[0].rounds {
            let (_, speed) = r.travel(0, traffic[0].fleet.headway_s, 0.0);
            assert!((0.8..1.6).contains(&speed), "{speed} m/s");
        }
    }
}
