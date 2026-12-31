//! How a troop of monkeys swings from branch to branch and from tree to tree: out along its
//! [`Way`], a rest at the end, and back.
//!
//! A monkey hangs from one hand at a time, a hand to a branch. Where the next branch is within
//! reach it takes hold of that before it lets go; where it is not, it lets go at the top of its
//! swing, flies, and catches it, as gibbons do. The angles are drawn after gibbons (Wright et al.
//! 2008, doi 10.1002/ajp.20556). It all goes a little slower than it would, to be seen, and how
//! long they rest and how far apart they go are estimates.

use std::f32::consts::{PI, TAU};
use timefly_core::ease::smooth_f32;

use bevy_math::prelude::*;

use super::boughs::{Grip, Way};

/// How large the part of a monkey is that hangs from a hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// From the shoulder to the grip (m).
    pub arm_m: f32,
    /// Between the shoulders (m).
    pub broad_m: f32,
    /// From the shoulders to the hips (m).
    pub back_m: f32,
    /// How long its tail is (m).
    pub tail_m: f32,
    /// Whether the tail holds on as a hand does.
    pub grasps: bool,
}

/// How many pieces a tail has.
pub const TAIL: usize = 6;

/// How a monkey hangs at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Midway between its shoulders, in the troop's frame.
    pub at: Vec3,
    /// Turns a model that faces +X, its head to +Y and its right to +Z.
    pub turn: Quat,
    /// Where the left and the right hand are.
    pub hands: [Vec3; 2],
    /// How far (radians) the left and the right thigh swing forward, and each knee bends back.
    pub legs: [[f32; 2]; 2],
    /// The tail's joints, from the rump to the tip.
    pub tail: [Vec3; TAIL + 1],
    /// How far (radians) the head turns to its left and looks up.
    pub head: [f32; 2],
    /// Whether it rests at an end.
    pub rests: bool,
}

/// The share of its reach at which it hangs.
const HANGS: f32 = 0.95;
/// How far (radians) from straight down it swings at most.
const WIDE: f32 = 0.8;
/// How long (s) they rest at least, once the last has come.
const REST_S: f32 = 4.5;
/// How many swings one waits before it follows the one ahead.
const AFTER: f32 = 1.2;
/// What it falls with (m/s2): less than it should, so that it is slow enough to watch.
const G: f32 = 6.5;
/// The least swings that make a way worth looking at.
const LEAST: usize = 6;
/// How far (radians) from straight down it stretches to hold the next branch before it lets go of
/// this one.
const STRETCH: f32 = 1.0;
/// The shortest flight (s).
const FLIES_S: f32 = 0.26;
/// How long (s) both hands hold as it goes from one branch to another within reach.
const BOTH_S: f32 = 0.03;
/// How long (s) it takes at least to set out, or to come to rest.
const HALF_S: f32 = 0.6;

/// From `a` to `b` in `long_s`, `u` (0 to 1) of it gone, at the rates (each s) it has at both ends.
fn glide([a, rate_a]: [f32; 2], [b, rate_b]: [f32; 2], long_s: f32, u: f32) -> f32 {
    let (u2, u3) = (u * u, u * u * u);
    a * (2.0 * u3 - 3.0 * u2 + 1.0)
        + b * (3.0 * u2 - 2.0 * u3)
        + long_s * (rate_a * (u3 - 2.0 * u2 + u) + rate_b * (u3 - u2))
}

/// How it hangs under its hand at one end of a swing.
#[derive(Clone, Copy, Debug, Default)]
struct End {
    /// How far (radians) ahead of the hand it is, and how fast (each s) that grows.
    ahead: [f32; 2],
    /// How far (m) from the hand it is, and how fast (each s) that grows.
    off: [f32; 2],
}

impl End {
    /// `from` the hand, going at `by`, on the level way `on`.
    fn new(from: Vec3, by: Vec3, on: Vec3) -> Self {
        let off = from.length().max(1e-3);
        let ahead = from.dot(on).atan2(-from.y);
        let (sin, cos) = ahead.sin_cos();
        let (out, round) = (on * sin - Vec3::Y * cos, on * cos + Vec3::Y * sin);
        Self {
            ahead: [ahead, by.dot(round) / off],
            off: [off, by.dot(out)],
        }
    }
}

/// A swing under one grip, and the flight after it if there is one.
#[derive(Clone, Copy, Debug)]
struct Swing {
    hold: Grip,
    /// The level ways it comes and goes.
    comes: Vec3,
    goes: Vec3,
    from: End,
    to: End,
    /// When (s) it takes hold and lets go, from the first grip's beginning.
    begins_s: f32,
    ends_s: f32,
    /// How fast (m/s) it leaves, and how long (s) it flies.
    leaves: Vec3,
    flies_s: f32,
}

/// All the swings from one end of a way to the other.
#[derive(Clone, Debug)]
struct Course {
    swings: Vec<Swing>,
    build: Build,
    /// Whether it goes back.
    back: bool,
}

/// The part of a course that one monkey goes: it hangs still under the first of these grips, and
/// at last under the other.
#[derive(Clone, Copy, Debug)]
struct Part {
    first: usize,
    last: usize,
}

/// Where in a swing or a flight a monkey is.
#[derive(Clone, Copy, Debug)]
struct Moment {
    /// The swing's number on the course.
    swing: usize,
    /// How far (0 to 1) through the swing it is; 1 in the flight after it.
    phase: f32,
    /// How far (0 to 1) through that flight.
    flown: f32,
    /// How far (radians) it hangs ahead of the hand.
    ahead: f32,
    /// The level way it goes.
    on: Vec3,
    /// Midway between its shoulders.
    at: Vec3,
}

/// How it gets from one grip to the next: how fast it leaves and arrives, where from its hands,
/// and how long it flies.
struct Hop {
    leaves: [Vec3; 2],
    arrives: [Vec3; 2],
    flies_s: f32,
}

fn hop(from: Vec3, to: Vec3, on: Vec3, reach_m: f32) -> Hop {
    let way = to - from;
    let stroll = 1.6 * reach_m.sqrt();
    let level = way.dot(on);
    if way.length() <= 2.0 * reach_m * STRETCH.sin() {
        // Under the middle of both.
        let far = way.length().max(1e-3);
        let along = way / far;
        let down = (along * along.y - Vec3::Y).normalize_or(Vec3::NEG_Y);
        let deep = (reach_m * reach_m - 0.25 * far * far).max(0.0).sqrt();
        let middle = from + 0.5 * way + down * deep;
        let speed = along * stroll;
        return Hop {
            leaves: [middle - from, speed],
            arrives: [middle - to, speed],
            flies_s: 0.0,
        };
    }
    let gap = level - 2.0 * reach_m * WIDE.sin();
    // At the rise that it swings out with, but no slower than it strolls.
    let need = G * gap / (stroll * stroll);
    let level_mps = if need < (2.0 * WIDE).sin() {
        stroll * (0.5 * need.asin()).cos()
    } else {
        (G * gap / (2.0 * WIDE).sin()).sqrt() * WIDE.cos()
    };
    let flies_s = (gap / level_mps).max(FLIES_S);
    let level_mps = gap / flies_s;
    let up_mps = way.y / flies_s + 0.5 * G * flies_s;
    let hangs = |side: f32| reach_m * (on * (side * WIDE.sin()) - Vec3::Y * WIDE.cos());
    let speed = |up: f32| on * level_mps + Vec3::Y * up;
    Hop {
        leaves: [hangs(1.0), speed(up_mps)],
        arrives: [hangs(-1.0), speed(up_mps - G * flies_s)],
        flies_s,
    }
}

/// The right of one who goes `on`.
fn right(on: Vec3) -> Vec3 {
    on.cross(Vec3::Y)
}

fn turned(from: Vec3, to: Vec3, u: f32) -> Vec3 {
    let round = from.cross(to).y.atan2(from.dot(to));
    Quat::from_rotation_y(round * smooth_f32(u)) * from
}

impl Course {
    fn new(grips: &[Grip], build: Build, back: bool) -> Self {
        let reach_m = HANGS * build.arm_m;
        let on = |k: usize| {
            let way = grips[k + 1].at - grips[k].at;
            way.with_y(0.0).normalize_or(Vec3::X)
        };
        let last = grips.len() - 1;
        let mut swings: Vec<Swing> = Vec::new();
        let mut came = End::default();
        let mut begins_s = 0.0;
        for (k, hold) in grips.iter().enumerate() {
            let goes = on(k.min(last - 1));
            let hop = (k < last).then(|| hop(hold.at, grips[k + 1].at, goes, reach_m));
            let still = End {
                ahead: [0.0; 2],
                off: [reach_m, 0.0],
            };
            let from = if k == 0 { still } else { came };
            let to = hop.as_ref().map_or(still, |hop| {
                let [from, by] = hop.leaves;
                End::new(from, by, goes)
            });
            // The speed at the bottom from that at the ends, as for a pendulum.
            let ends = [from, to].map(|end| (end.ahead[1] * reach_m).abs());
            let falls = [from, to].map(|end| 1.0 - end.ahead[0].cos());
            let low =
                0.5 * (ends[0].powi(2) + ends[1].powi(2)) + G * reach_m * (falls[0] + falls[1]);
            let mean = 0.25 * (ends[0] + ends[1]) + 0.5 * low.sqrt();
            let long_s = (to.ahead[0] - from.ahead[0]) * reach_m / mean.max(0.1);
            let ends_s = begins_s + long_s.max(0.2);
            let flies_s = hop.as_ref().map_or(0.0, |hop| hop.flies_s);
            swings.push(Swing {
                hold: *hold,
                comes: on(k.saturating_sub(1)),
                goes,
                from,
                to,
                begins_s,
                ends_s,
                leaves: hop.as_ref().map_or(Vec3::ZERO, |hop| hop.leaves[1]),
                flies_s,
            });
            begins_s = ends_s + flies_s;
            if let Some(hop) = hop {
                let [from, by] = hop.arrives;
                came = End::new(from, by, goes);
            }
        }
        Self {
            swings,
            build,
            back,
        }
    }

    /// The hand that holds the grip of the swing `k`: always the same one there, both ways.
    fn held(&self, k: usize) -> usize {
        let there = if self.back {
            self.swings.len() - 1 - k
        } else {
            k
        };
        there % 2
    }

    /// 1 where the right hand holds, -1 where the left does.
    fn side(&self, k: usize) -> f32 {
        if self.held(k) == 1 { 1.0 } else { -1.0 }
    }

    /// How long (s) one takes to set out from hanging still under the swing `k`'s grip, and to
    /// come to rest there.
    fn sets_out_s(&self, k: usize) -> f32 {
        let [far, rate] = self.swings[k].to.ahead;
        (2.0 * far / rate.max(0.1)).max(HALF_S)
    }

    fn settles_s(&self, k: usize) -> f32 {
        let [far, rate] = self.swings[k].from.ahead;
        (-2.0 * far / rate.max(0.1)).max(HALF_S)
    }

    /// When (s, by the course's clock) one that goes `part` sets out and comes to rest.
    fn span_s(&self, part: Part) -> [f32; 2] {
        [
            self.swings[part.first].ends_s - self.sets_out_s(part.first),
            self.swings[part.last].begins_s + self.settles_s(part.last),
        ]
    }

    fn moment(&self, part: Part, s: f32) -> Moment {
        let still = End {
            ahead: [0.0; 2],
            off: [HANGS * self.build.arm_m, 0.0],
        };
        let k = self.swings.partition_point(|swing| swing.begins_s <= s);
        let k = k.saturating_sub(1).clamp(part.first, part.last);
        let swing = &self.swings[k];
        // How it hangs at both ends of the swing, when that begins, how long it lasts, and which
        // phases it takes up.
        let (ends, from_s, long_s, phases, ways) = if k == part.first {
            let long_s = self.sets_out_s(k);
            let ways = [swing.goes; 2];
            (
                [still, swing.to],
                swing.ends_s - long_s,
                long_s,
                [0.5, 1.0],
                ways,
            )
        } else if k == part.last {
            let ways = [swing.comes; 2];
            (
                [swing.from, still],
                swing.begins_s,
                self.settles_s(k),
                [0.0, 0.5],
                ways,
            )
        } else {
            let long_s = swing.ends_s - swing.begins_s;
            let ways = [swing.comes, swing.goes];
            (
                [swing.from, swing.to],
                swing.begins_s,
                long_s,
                [0.0, 1.0],
                ways,
            )
        };
        let u = ((s - from_s) / long_s).clamp(0.0, 1.0);
        let phase = phases[0] + (phases[1] - phases[0]) * u;
        let [from, to] = ends;
        let ahead = glide(from.ahead, to.ahead, long_s, u);
        let off = glide(from.off, to.off, long_s, u);
        let on = turned(ways[0], ways[1], u);
        let shift = 0.5 * self.build.broad_m * self.side(k) * (PI * phase).sin().powi(2);
        let hangs = off * (on * ahead.sin() - Vec3::Y * ahead.cos());
        let mut now = Moment {
            swing: k,
            phase,
            flown: 0.0,
            ahead,
            on,
            // Its shoulder comes under the hand as it passes there.
            at: swing.hold.at + hangs - right(on) * shift,
        };
        let gone_s = s - swing.ends_s;
        if gone_s > 0.0 && swing.flies_s > 0.0 && k < part.last {
            let gone_s = gone_s.min(swing.flies_s);
            now.flown = gone_s / swing.flies_s;
            now.at += swing.leaves * gone_s - Vec3::Y * (0.5 * G * gone_s * gone_s);
            let lands = self.swings[k + 1].from.ahead[0];
            now.ahead += (lands - now.ahead) * smooth_f32(now.flown);
        }
        now
    }

    /// Where the free hand of one at rest is, from between its shoulders.
    fn idle(&self, k: usize, on: Vec3) -> Vec3 {
        let arm_m = self.build.arm_m;
        Vec3::NEG_Y * (0.75 * arm_m) - right(on) * (self.side(k) * 0.42 * arm_m)
    }

    /// Where the hand is at `s` that lets go of the grip before the swing `to`'s last, and takes
    /// hold of that swing's: down by its side and up again.
    fn hand(&self, part: Part, to: usize, now: &Moment, s: f32) -> Vec3 {
        let arm_m = self.build.arm_m;
        let both_s = |k: usize| {
            let flies = self.swings[k].flies_s > 0.0;
            if flies { 0.0 } else { BOTH_S }
        };
        let [sets_out_s, rests_s] = self.span_s(part);
        let (from, begins_s) = if to >= part.first + 2 {
            let hold = self.swings[to - 2].hold.at;
            let lets_go_s = self.swings[to - 2].ends_s + both_s(to - 2);
            if s <= lets_go_s {
                return hold;
            }
            (hold - self.moment(part, lets_go_s).at, lets_go_s)
        } else {
            let on = self.swings[part.first].goes;
            (self.idle(part.first, on), sets_out_s)
        };
        let (at_last, ends_s) = if to <= part.last {
            let hold = self.swings[to].hold.at;
            let takes_s = self.swings[to].begins_s - both_s(to - 1);
            if s >= takes_s {
                return hold;
            }
            (hold - self.moment(part, takes_s).at, takes_s)
        } else {
            let on = self.swings[part.last].comes;
            (self.idle(part.last, on), rests_s)
        };
        let u = ((s - begins_s) / (ends_s - begins_s).max(1e-3)).clamp(0.0, 1.0);
        let on = u - 0.06 * (TAU * u).sin();
        // Lower where it comes from a branch and goes to one.
        let whole = to >= part.first + 2 && to <= part.last;
        let down = (PI * u).sin().powi(2) * if whole { 1.0 } else { 0.25 };
        // The hand's own side: the one across from the hand that holds between.
        let out = right(now.on) * -self.side(to - 1);
        now.at + from.lerp(at_last, on) + arm_m * down * (out * 0.35 - Vec3::Y * 1.2)
    }

    /// Swinging and flying at `s`, by the course's clock.
    fn swung(&self, part: Part, s: f32) -> Pose {
        let now = self.moment(part, s);
        let k = now.swing;
        let phase = now.phase;
        let side = self.side(k);
        let turn_to = 0.6 * side * (PI * phase).cos();
        // It lies along its arm as it leaves for a flight or lands from one.
        let flies = |k: usize| (self.swings[k].flies_s / 0.45).min(1.0);
        let [came, goes] = [flies(k.saturating_sub(1)), flies(k)];
        let along = came + (goes - came) * smooth_f32(phase);
        let lean = 0.55 * now.ahead * along;
        let heading = (-now.on.z).atan2(now.on.x);
        let turn = Quat::from_rotation_y(heading)
            * Quat::from_rotation_z(lean)
            * Quat::from_rotation_y(turn_to);
        let held = self.held(k);
        let mut hands = [self.swings[k].hold.at; 2];
        hands[1 - held] = self.hand(part, k + 1, &now, s);
        if k < part.last {
            hands[held] = self.hand(part, k + 2, &now, s);
        }
        // Its legs are drawn up, and swing through a little after the body. In a flight they come
        // up in front.
        let kick = (TAU * (phase - 0.85)).cos();
        let tuck = (PI * now.flown).sin().powi(2) * (self.swings[k].flies_s / 0.5).min(1.0);
        let leg = |own: f32| {
            [
                1.15 + 0.3 * kick + own + 0.5 * tuck,
                1.75 - 0.35 * kick - 0.3 * tuck,
            ]
        };
        let apart = 0.35 * turn_to;
        let legs = [leg(apart), leg(-apart)];
        let tail = trails(&self.build, now.at, turn, now.on, TAU * phase);
        Pose {
            at: now.at,
            turn,
            hands,
            legs,
            tail,
            head: [-0.75 * turn_to, 0.12 - 0.8 * lean],
            rests: false,
        }
    }
}

fn rump(build: &Build, at: Vec3, turn: Quat) -> Vec3 {
    at + turn * Vec3::new(-0.09 * build.back_m, -1.02 * build.back_m, 0.0)
}

/// The tail as it streams behind a body that swings.
fn trails(build: &Build, at: Vec3, turn: Quat, ahead: Vec3, clock: f32) -> [Vec3; TAIL + 1] {
    let rump = rump(build, at, turn);
    let piece = build.tail_m / TAIL as f32;
    let mut joints = [rump; TAIL + 1];
    for k in 0..TAIL {
        let far = k as f32 / (TAIL - 1) as f32;
        // Out behind and curling up, each piece a little later than the one before.
        let rise = -0.75 + 1.7 * far + 0.3 * (clock - 1.4 * far - 0.6).sin();
        joints[k + 1] = joints[k] + piece * (Vec3::Y * rise.sin() - ahead * rise.cos());
    }
    joints
}

/// The tail as it hangs down behind a body at rest, curled up at the tip.
fn droops(build: &Build, at: Vec3, turn: Quat, ahead: Vec3, t: f32) -> [Vec3; TAIL + 1] {
    let piece = build.tail_m / TAIL as f32;
    let mut joints = [rump(build, at, turn); TAIL + 1];
    for k in 0..TAIL {
        let far = k as f32 / (TAIL - 1) as f32;
        let falls = 0.9 + 0.5 * smooth_f32(2.0 * far) + 0.05 * (0.9 * t - far).sin();
        let down = 1.9 * smooth_f32((far - 0.3) / 0.7) - falls;
        joints[k + 1] = joints[k] + piece * (Vec3::Y * down.sin() - ahead * down.cos());
    }
    joints
}

/// The tail with its tip round the branch, where it reaches.
fn grasps(
    build: &Build,
    at: Vec3,
    turn: Quat,
    ahead: Vec3,
    hold: &Grip,
    hangs: [Vec3; TAIL + 1],
) -> [Vec3; TAIL + 1] {
    let rump = rump(build, at, turn);
    let hook = hold.at + hold.inward * (0.35 * build.arm_m);
    let straight = hook.distance(rump);
    // It takes hold as the body comes up to where it reaches.
    let holds = smooth_f32((0.98 - straight / build.tail_m) / 0.12);
    // An arc that bulges behind by what the tail has to spare.
    let spare = (build.tail_m / straight - 1.0).max(0.0);
    let bulge = straight * (0.6 * spare).sqrt();
    std::array::from_fn(|k| {
        let u = k as f32 / TAIL as f32;
        let held = rump.lerp(hook, u) - ahead * (bulge * (PI * u).sin());
        hangs[k].lerp(held, holds)
    })
}

/// How a troop goes along its way.
#[derive(Clone, Debug)]
pub struct Troop {
    pub way: Way,
    build: Build,
    pub count: usize,
    /// How many swings each makes on its way.
    swings: usize,
    /// The way out and the way back.
    courses: [Course; 2],
    /// How long (s) one waits before it follows the one ahead.
    after_s: f32,
}

/// What a monkey does at a moment.
#[derive(Clone, Copy, Debug)]
enum Does {
    /// It is on its way, so long (s) after it set out.
    Goes(f32),
    /// It has rested so long (s), and has so long left to.
    Rests([f32; 2]),
}

impl Troop {
    /// At most `count` monkeys of `build` along `way`: fewer where it is short.
    pub fn new(way: Way, build: Build, count: usize) -> Option<Self> {
        let grips = way.grips.len().checked_sub(1)?;
        let count = count.min((grips + 1).checked_sub(LEAST)?);
        let swings = grips - count.checked_sub(1)?;
        let out = Course::new(&way.grips, build, false);
        let turned: Vec<Grip> = way.grips.iter().rev().copied().collect();
        let back = Course::new(&turned, build, true);
        let mean_s = out.swings[grips].begins_s / grips as f32;
        Some(Self {
            way,
            build,
            count,
            swings,
            courses: [out, back],
            after_s: AFTER * mean_s,
        })
    }

    /// The part of the way out or back that the monkey `i` goes, and how many set out before it.
    /// The first to go out is the last to go back.
    fn part(&self, i: usize, back: bool) -> (Part, usize) {
        let (first, before) = if back {
            (i, self.count - 1 - i)
        } else {
            (self.count - 1 - i, i)
        };
        let last = first + self.swings;
        (Part { first, last }, before)
    }

    /// When (s), from the first's setting out, the monkey `i` sets out and comes to rest.
    fn trip_s(&self, i: usize, back: bool) -> [f32; 2] {
        let (part, before) = self.part(i, back);
        let [from, to] = self.courses[usize::from(back)].span_s(part);
        let sets_out = before as f32 * self.after_s;
        [sets_out, sets_out + to - from]
    }

    /// How long (s) they take to go one way, and rest.
    fn half_s(&self, back: bool) -> f32 {
        let come = (0..self.count).map(|i| self.trip_s(i, back)[1]);
        come.fold(0.0, f32::max) + REST_S
    }

    /// How long (s) they take to go there and back.
    pub fn round_s(&self) -> f32 {
        self.half_s(false) + self.half_s(true)
    }

    /// When (s) in the round the first is right under a branch from which it leaps to the next
    /// tree, and when it is in the middle of that leap: the longest on its way out.
    pub fn leaps_s(&self) -> [f32; 2] {
        let (part, _) = self.part(0, false);
        let course = &self.courses[0];
        let own = &course.swings[part.first + 1..part.last];
        let longest = own.iter().max_by(|a, b| a.flies_s.total_cmp(&b.flies_s));
        let from = course.span_s(part)[0];
        longest.map_or([0.0; 2], |swing| {
            [
                0.5 * (swing.begins_s + swing.ends_s) - from,
                swing.ends_s + 0.5 * swing.flies_s - from,
            ]
        })
    }

    /// What the monkey `i` does at `t` (s), and whether it goes back or will next.
    fn does(&self, i: usize, t: f32) -> (Does, bool) {
        let (out_s, round_s) = (self.half_s(false), self.round_s());
        let t = t.rem_euclid(round_s);
        let [goes, comes] = self.trip_s(i, false);
        let [returns, is_back] = self.trip_s(i, true).map(|s| s + out_s);
        if t < goes {
            (Does::Rests([t + round_s - is_back, goes - t]), false)
        } else if t < comes {
            (Does::Goes(t - goes), false)
        } else if t < returns {
            (Does::Rests([t - comes, returns - t]), true)
        } else if t < is_back {
            (Does::Goes(t - returns), true)
        } else {
            (Does::Rests([t - is_back, goes + round_s - t]), false)
        }
    }

    /// How the monkey `i` hangs at `t` (s).
    pub fn pose(&self, i: usize, t: f32) -> Pose {
        let (does, back) = self.does(i, t);
        let (part, _) = self.part(i, back);
        let course = &self.courses[usize::from(back)];
        let sets_out = course.span_s(part)[0];
        match does {
            Does::Goes(gone_s) => course.swung(part, sets_out + gone_s),
            Does::Rests([since_s, left_s]) => {
                // It comes to hang still, and gathers itself before it goes.
                const SETTLE_S: f32 = 0.7;
                let still = smooth_f32(since_s / SETTLE_S) * smooth_f32(left_s / SETTLE_S);
                let round = smooth_f32((since_s - 0.3) / 1.1);
                let swung = course.swung(part, sets_out);
                self.hung(
                    course,
                    part.first,
                    swung,
                    t + 7.3 * i as f32,
                    [still, round],
                )
            }
        }
    }

    /// Hanging by one hand at an end, `still` (0 to 1) at rest and `turned` round to the way back.
    fn hung(
        &self,
        course: &Course,
        k: usize,
        swung: Pose,
        t: f32,
        [still, turned]: [f32; 2],
    ) -> Pose {
        let grip = course.swings[k].hold;
        let onward = course.swings[k].goes;
        let build = &self.build;
        let heading = |to: Vec3| (-to.z).atan2(to.x);
        let sway = 0.05 * (1.3 * t).sin();
        // It comes in facing the other way.
        let round = PI * (1.0 - turned);
        let spun = Quat::from_rotation_y(round);
        let turn_at = |lean: f32| {
            Quat::from_rotation_y(heading(onward) + round)
                * Quat::from_rotation_z(lean)
                * Quat::from_rotation_y(0.25 * (0.4 * t).sin() * still)
        };
        let hold = grip.at;
        let reach_m = HANGS * build.arm_m;
        // One that holds on with its tail too pulls itself up to it.
        let pulls = if build.grasps { 0.26 * still } else { 0.0 };
        let mut at = hold - Vec3::Y * (reach_m * (1.0 - pulls)) + onward * (sway * reach_m * still);
        let (_, _, was) = (swung.turn).to_euler(EulerRot::YXZ);
        let turn = turn_at(was * (1.0 - still) + sway * still);
        // The hand it holds by is the same after it has turned.
        let held = course.held(k);
        let free = if held == 1 { -1.0 } else { 1.0 };
        at += (spun * onward).cross(Vec3::Y) * (0.5 * build.broad_m * free);
        let idle = Vec3::new(
            0.28 + 0.1 * (0.9 * t).sin(),
            -0.72 + 0.12 * (0.7 * t).sin(),
            0.3 * free,
        );
        let idle = at + turn * (idle * build.arm_m);
        // Until it has turned, the free hand goes round with it.
        let swinging = hold + spun * (swung.hands[1 - held] - hold);
        let mut hands = [hold; 2];
        hands[1 - held] = swinging.lerp(idle, still);
        let dangles = |own: f32| {
            let slow = 0.12 * (0.8 * t + own).sin();
            [0.55 + slow + 0.25 * own, 0.95 + slow]
        };
        let mut legs = swung.legs;
        for (leg, own) in legs.iter_mut().zip([0.0, 1.0]) {
            let down = dangles(own);
            for (joint, to) in leg.iter_mut().zip(down) {
                *joint += (to - *joint) * still;
            }
        }
        let facing = spun * onward;
        let trailing = trails(build, at, turn, facing, PI);
        let mut tail = droops(build, at, turn, facing, t);
        if build.grasps {
            tail = grasps(build, at, turn, facing, &grip, tail);
        }
        for (to, from) in tail.iter_mut().zip(trailing) {
            *to = from.lerp(*to, still);
        }
        Pose {
            at,
            turn,
            hands,
            legs,
            tail,
            head: [
                0.7 * (0.55 * t).sin().powi(3) * still,
                0.1 + 0.15 * (0.31 * t).sin() * still,
            ],
            rests: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::boughs::tests::trees;
    use super::*;

    const SPIDER: Build = Build {
        arm_m: 0.6,
        broad_m: 0.2,
        back_m: 0.34,
        tail_m: 0.75,
        grasps: true,
    };

    fn troop(count: usize, seed: u32) -> Troop {
        let way = Way::new(trees(), SPIDER.arm_m, seed).unwrap();
        Troop::new(way, SPIDER, count).unwrap()
    }

    #[test]
    fn they_go_from_the_first_tree_past_the_others_and_back() {
        let troop = troop(3, 1);
        let round_s = troop.round_s();
        assert!((20.0..90.0).contains(&round_s), "{round_s}");
        for i in 0..troop.count {
            let xs = (0..2_000).map(|k| troop.pose(i, round_s * k as f32 / 2_000.0).at.x);
            let [least, most] = xs.fold([f32::MAX, f32::MIN], |[a, b], x| [a.min(x), b.max(x)]);
            assert!(least < 4.0 && most > 18.0, "{i}: {least}..{most}");
        }
    }

    #[test]
    fn each_hand_that_holds_is_on_a_branch_and_each_takes_the_next() {
        let troop = troop(1, 2);
        let grips: Vec<Vec3> = troop.way.grips.iter().map(|g| g.at).collect();
        let mut held = Vec::new();
        const DT: f32 = 0.01;
        let mut was = troop.pose(0, 0.0);
        for k in 1..(0.5 * troop.round_s() / DT) as usize {
            let now = troop.pose(0, k as f32 * DT);
            for h in 0..2 {
                if was.hands[h].distance(now.hands[h]) < 1e-4 {
                    let on = grips.iter().position(|g| g.distance(now.hands[h]) < 1e-3);
                    let on = on.unwrap_or_else(|| panic!("it holds the air at {k}"));
                    if !held.contains(&on) {
                        held.push(on);
                    }
                }
            }
            was = now;
        }
        assert_eq!(held, (0..grips.len()).collect::<Vec<_>>());
    }

    #[test]
    fn it_leaps_from_tree_to_tree_with_both_hands_free() {
        for seed in 0..12 {
            let troop = troop(2, seed);
            let [under, leaps] = troop.leaps_s();
            assert!(under < leaps);
            let grips = &troop.way.grips;
            let off = |t: f32| {
                let pose = troop.pose(0, t);
                pose.hands.map(|hand| {
                    let off = grips.iter().map(|g| g.at.distance(hand));
                    off.fold(f32::MAX, f32::min)
                })
            };
            assert!(off(leaps).iter().all(|m| *m > 0.05), "{:?}", off(leaps));
            assert!(off(under).iter().any(|m| *m < 1e-3), "{:?}", off(under));
        }
    }

    #[test]
    fn nothing_of_them_jumps() {
        const DT: f32 = 0.01;
        for seed in 0..6 {
            let troop = troop(3, seed);
            let steps = (troop.round_s() / DT) as usize + 5;
            for i in 0..troop.count {
                let mut was = troop.pose(i, 0.0);
                let mut went_mps = None::<Vec3>;
                for k in 1..steps {
                    let t = k as f32 * DT;
                    let now = troop.pose(i, t);
                    let went = |a: Vec3, b: Vec3| a.distance(b) / DT;
                    let by = (now.at - was.at) / DT;
                    assert!(by.length() < 6.0, "{i} at {t}: {by}");
                    // Nor does it start or stop at once.
                    let kick = went_mps.map_or(0.0, |was| was.distance(by));
                    assert!(kick < 0.7, "{i} at {t}: {kick} m/s in one step");
                    went_mps = Some(by);
                    let turned = was.turn.angle_between(now.turn) / DT;
                    assert!(turned < 9.0, "{i} turns {turned} at {t}");
                    let hands = [0, 1].map(|h| went(was.hands[h], now.hands[h]));
                    assert!(hands.iter().all(|v| *v < 13.0), "{i} at {t}: {hands:?}");
                    let tail = was.tail.iter().zip(now.tail).map(|(a, b)| went(*a, b));
                    let tail = tail.fold(0.0, f32::max);
                    assert!(tail < 14.0, "{i}'s tail at {t}: {tail}");
                    for h in 0..2 {
                        for j in 0..2 {
                            let turns = (was.legs[h][j] - now.legs[h][j]).abs() / DT;
                            assert!(turns < 12.0, "{i}'s leg at {t}: {turns}");
                        }
                    }
                    was = now;
                }
            }
        }
    }

    #[test]
    fn the_arm_reaches_the_grip() {
        for seed in 0..6 {
            let troop = troop(3, seed);
            for k in 0..4_000 {
                let pose = troop.pose(0, 0.02 * k as f32);
                for (hand, side) in pose.hands.into_iter().zip([-0.5, 0.5]) {
                    let shoulder = pose.at + pose.turn * Vec3::Z * (side * SPIDER.broad_m);
                    let off = shoulder.distance(hand);
                    assert!(off < 1.08 * SPIDER.arm_m, "{k}: {off}");
                }
            }
        }
    }

    #[test]
    fn they_keep_apart() {
        for seed in 0..6 {
            let troop = troop(4, seed);
            assert_eq!(troop.count, 4);
            for k in 0..6_000 {
                let at = [0, 1, 2, 3].map(|i| troop.pose(i, 0.02 * k as f32).at);
                for pair in at.windows(2) {
                    let apart = pair[0].distance(pair[1]);
                    assert!(apart > 0.5, "{seed}, {k}: {apart}");
                }
            }
        }
    }

    #[test]
    fn a_short_way_has_no_troop() {
        let near = trees()[..2].to_vec();
        let mut way = Way::new(near, SPIDER.arm_m, 1).unwrap();
        way.grips.truncate(5);
        assert!(Troop::new(way, SPIDER, 3).is_none());
    }
}
