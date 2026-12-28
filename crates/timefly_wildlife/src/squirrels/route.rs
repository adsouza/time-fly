//! A squirrel's round through two trees that stand near enough to leap between: up the one, out
//! along a limb, across to the other and down it, a rest near the ground, and back again.
//!
//! How far one leaps is from wildlifeonline.me.uk (grey squirrels clear 2.5 m and red ones 2 m
//! from standing); its speed and its rests are estimates.

use std::ops::Range;

use bevy_math::prelude::*;

/// The widest gap (m) between two trees' outermost twigs that a squirrel leaps.
pub const LEAP_M: f32 = 2.8;
/// How much higher (m) at most one twig may be than the other.
pub const RISE_M: f32 = 1.3;

/// How fast one runs in a tree and crosses a gap (m/s).
const RUN_M_S: f32 = 2.3;
const LEAP_M_S: f32 = 4.2;
const G: f32 = 9.81;
/// How far (m) a bound takes it.
const BOUND_M: f32 = 0.42;
/// How long (s) it rests near the ground, and at the end of a twig before the leap.
const REST_S: f32 = 2.8;
const POISE_S: f32 = 0.85;
/// The end of a rest that it turns round in (s).
const TURN_S: f32 = 0.35;
/// How far (m) before and behind it a runner's path is looked at for the way it faces.
const LOOK_M: f32 = 0.11;

/// How far (s) behind the first a second squirrel runs in a chase.
pub const CHASE_S: f32 = 1.15;

/// A place on the wood of a tree.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    /// In the middle of the wood (m).
    pub at: Vec3,
    pub radius: f32,
    /// How far (m) the wind moves it.
    pub sway: f32,
    /// Whether it is the trunk, which is climbed on its side, not on top.
    pub trunk: bool,
}

/// A way through a tree, from near the ground to the end of a twig, on the wood's surface.
#[derive(Clone, Debug)]
struct Way {
    /// Each point, the way out of the wood there, how far along it is, and its sway (m).
    points: Vec<(Vec3, Vec3, f32, f32)>,
}

impl Way {
    /// `side`: the side of the trunk it climbs on.
    fn new(knots: &[Knot], side: Vec3) -> Option<Self> {
        if knots.len() < 2 {
            return None;
        }
        let mut points: Vec<(Vec3, Vec3, f32, f32)> = Vec::new();
        for (i, knot) in knots.iter().enumerate() {
            let next = knots[(i + 1).min(knots.len() - 1)].at;
            let along = (next - knots[i.saturating_sub(1)].at).try_normalize()?;
            let out = if knot.trunk { side } else { Vec3::Y };
            let out = (out - along * out.dot(along)).try_normalize()?;
            let at = knot.at + out * knot.radius;
            let far = points
                .last()
                .map_or(0., |(p, _, far, _)| far + p.distance(at));
            points.push((at, out, far, knot.sway));
        }
        Some(Self { points })
    }

    fn long_m(&self) -> f32 {
        self.points.last().map_or(0., |p| p.2)
    }

    /// The place, the way out of the wood and the sway `far` m along.
    fn at(&self, far: f32) -> (Vec3, Vec3, f32) {
        let far = far.clamp(0., self.long_m());
        let after = self.points.partition_point(|p| p.2 < far);
        let after = after.clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[after - 1], self.points[after]);
        let t = ((far - a.2) / (b.2 - a.2).max(1e-6)).clamp(0., 1.);
        let out = a.1.lerp(b.1, t).normalize_or(Vec3::Y);
        (a.0.lerp(b.0, t), out, a.3 + (b.3 - a.3) * t)
    }

    /// The way toward the twig's end `far` m along, corners rounded.
    fn ahead(&self, far: f32) -> Vec3 {
        let far = far.clamp(LOOK_M, self.long_m() - LOOK_M);
        let (a, b) = (self.at(far - LOOK_M).0, self.at(far + LOOK_M).0);
        (b - a).normalize_or(Vec3::X)
    }
}

#[derive(Clone, Copy, Debug)]
enum Leg {
    /// Near the ground in a tree.
    Rest(usize),
    /// Toward the twig's end, or back from it.
    Run(usize, bool),
    /// At the end of the twig.
    Poise(usize),
    /// From this tree to the other.
    Leap(usize),
}

/// What a squirrel is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gait {
    Rest,
    /// How far through its bound it is (0 to 1).
    Run(f32),
    /// How far across it is (0 to 1).
    Leap(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Where its feet are, in the frame of the knots.
    pub at: Vec3,
    pub ahead: Vec3,
    /// Out of the wood it is on.
    pub up: Vec3,
    pub gait: Gait,
    /// How far (m) the wind moves the place, by tree.
    pub sway: [f32; 2],
}

impl Pose {
    /// Turns a model that faces +X, its back to +Y.
    pub fn rotation(&self) -> Quat {
        let side = self.ahead.cross(self.up).normalize_or(Vec3::Z);
        let up = side.cross(self.ahead);
        Quat::from_mat3(&Mat3::from_cols(self.ahead, up, side))
    }
}

/// One squirrel's round.
#[derive(Clone, Debug)]
pub struct Route {
    ways: [Way; 2],
    legs: Vec<(Leg, Range<f32>)>,
}

impl Route {
    /// A round through two trees' knots, each from near the ground to the end of a twig. `chaser`:
    /// the squirrel that follows another, [`CHASE_S`] behind and round the trunk from it.
    pub fn new(trees: [&[Knot]; 2], chaser: bool) -> Option<Self> {
        let ends = [trees[0].last()?.at, trees[1].last()?.at];
        let over = (ends[1] - ends[0]).with_y(0.).try_normalize()?;
        // A quarter round the trunk from the gap, and the chaser a third of the way on.
        let side = over.cross(Vec3::Y);
        let side = if chaser {
            Quat::from_rotation_y(2.1) * side
        } else {
            side
        };
        let ways = [Way::new(trees[0], side)?, Way::new(trees[1], side)?];
        let secs = |leg: Leg| match leg {
            Leg::Rest(_) => REST_S,
            Leg::Run(tree, _) => {
                // The same for both squirrels of a chase, whose ways differ by a hair.
                let long: f32 = (trees[tree].windows(2))
                    .map(|pair| pair[0].at.distance(pair[1].at))
                    .sum();
                long / RUN_M_S
            }
            Leg::Poise(_) => POISE_S,
            Leg::Leap(_) => ends[0].distance(ends[1]) / LEAP_M_S + 0.12,
        };
        let there = |tree| {
            [
                Leg::Rest(tree),
                Leg::Run(tree, true),
                Leg::Poise(tree),
                Leg::Leap(tree),
                Leg::Run(1 - tree, false),
            ]
        };
        let mut legs = Vec::new();
        let mut from = 0.;
        for leg in [there(0), there(1)].concat() {
            let to = from + secs(leg);
            legs.push((leg, from..to));
            from = to;
        }
        Some(Self { ways, legs })
    }

    /// How long (s) the round takes.
    pub fn round_s(&self) -> f32 {
        self.legs.last().map_or(1., |(_, during)| during.end)
    }

    /// The middle of the first leap (s): when to look for a picture of it.
    pub fn leap_s(&self) -> f32 {
        let leap = self.legs.iter().find(|(l, _)| matches!(l, Leg::Leap(_)));
        leap.map_or(0., |(_, during)| (during.start + during.end) * 0.5)
    }

    /// The squirrel at `clock` (s), of a round that repeats.
    pub fn pose(&self, clock: f32) -> Pose {
        let clock = clock.rem_euclid(self.round_s());
        let last = self.legs.len() - 1;
        let k = self.legs.partition_point(|(_, during)| during.end <= clock);
        let (leg, during) = &self.legs[k.min(last)];
        let (gone, whole) = (clock - during.start, during.end - during.start);
        let share = (gone / whole).clamp(0., 1.);
        match *leg {
            Leg::Rest(tree) => {
                let (at, up, sway) = self.ways[tree].at(0.);
                // It came down head first; it turns round on its feet just before it goes.
                let turned = ((gone - whole + TURN_S) / TURN_S).clamp(0., 1.);
                let turned = turned * turned * (3. - 2. * turned);
                let round = Quat::from_axis_angle(up, std::f32::consts::PI * (1. - turned));
                let ahead = round * square_to(self.ways[tree].ahead(0.), up);
                on(tree, at, ahead, up, Gait::Rest, sway)
            }
            Leg::Run(tree, out) => {
                let way = &self.ways[tree];
                // It gets going, and slows down, over a bound or so.
                let far = way.long_m() * (share - 0.03 * (std::f32::consts::TAU * share).sin());
                let far = if out { far } else { way.long_m() - far };
                let (at, up, sway) = way.at(far);
                let ahead = way.ahead(far) * if out { 1. } else { -1. };
                let gait = Gait::Run((far / BOUND_M).fract());
                on(tree, at, ahead, upright(ahead, up), gait, sway)
            }
            Leg::Poise(tree) => {
                let way = &self.ways[tree];
                let (at, up, sway) = way.at(way.long_m());
                let ahead = way.ahead(way.long_m());
                on(tree, at, ahead, upright(ahead, up), Gait::Rest, sway)
            }
            Leg::Leap(tree) => self.leap(tree, share, whole),
        }
    }

    fn leap(&self, tree: usize, share: f32, whole: f32) -> Pose {
        let end = |tree: usize| self.ways[tree].at(self.ways[tree].long_m());
        let ((a, _, sway_a), (b, _, sway_b)) = (end(tree), end(1 - tree));
        let t = share * whole;
        let flat = (b - a) / whole;
        let rise = flat.y + 0.5 * G * whole;
        let at = a + flat.with_y(0.) * t + Vec3::Y * (rise * t - 0.5 * G * t * t);
        let heading = flat.with_y((rise - G * t) * 0.8).normalize_or(Vec3::X);
        let mut sway = [0.; 2];
        sway[tree] = sway_a * (1. - share);
        sway[1 - tree] = sway_b * share;
        Pose {
            at,
            ahead: heading,
            up: upright(heading, Vec3::Y),
            gait: Gait::Leap(share),
            sway,
        }
    }
}

/// `v` without its part along `up`.
fn square_to(v: Vec3, up: Vec3) -> Vec3 {
    (v - up * v.dot(up)).normalize_or(up.any_orthonormal_vector())
}

/// `up` without its part along `ahead`.
fn upright(ahead: Vec3, up: Vec3) -> Vec3 {
    square_to(up, ahead)
}

fn on(tree: usize, at: Vec3, ahead: Vec3, up: Vec3, gait: Gait, sway: f32) -> Pose {
    let mut by_tree = [0.; 2];
    by_tree[tree] = sway;
    Pose {
        at,
        ahead,
        up,
        gait,
        sway: by_tree,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A trunk at `x` with a limb that reaches `reach` m along x.
    fn tree(x: f32, reach: f32) -> Vec<Knot> {
        let knot = |dx: f32, y: f32, radius: f32, trunk: bool| Knot {
            at: Vec3::new(x + dx, y, 0.),
            radius,
            sway: 0.01 * y,
            trunk,
        };
        vec![
            knot(0., 1.8, 0.25, true),
            knot(0., 3.4, 0.2, true),
            knot(reach * 0.5, 4.6, 0.08, false),
            knot(reach, 5.2, 0.02, false),
        ]
    }

    fn route(chaser: bool) -> Route {
        Route::new([&tree(0., 3.), &tree(8.5, -3.)], chaser).unwrap()
    }

    #[test]
    fn its_round_has_no_jumps_but_the_leaps_and_ends_where_it_began() {
        let route = route(false);
        let step = 1. / 120.;
        let n = (route.round_s() / step) as usize;
        let mut leaps = 0;
        let mut last = route.pose(0.);
        for i in 1..=n + 1 {
            let pose = route.pose(i as f32 * step);
            let moved = pose.at.distance(last.at);
            assert!(moved < 9. * step, "{moved} m at {} s", i as f32 * step);
            assert!(pose.up.dot(pose.ahead).abs() < 1e-3);
            assert!(pose.rotation().is_normalized());
            let turned = pose.rotation().angle_between(last.rotation());
            assert!(turned < 0.6, "{turned} rad at {} s", i as f32 * step);
            let leaping = |p: &Pose| matches!(p.gait, Gait::Leap(_));
            leaps += u32::from(leaping(&pose) && !leaping(&last));
            last = pose;
        }
        assert_eq!(leaps, 2, "there and back");
        assert!(last.at.distance(route.pose(0.).at) < 0.05);
        assert!((10. ..30.).contains(&route.round_s()));
    }

    #[test]
    fn it_climbs_the_trunk_on_its_side_and_crosses_the_gap_in_an_arc() {
        let route = route(false);
        let start = route.pose(0.);
        assert!(start.ahead.y < -0.9, "it rests head down");
        assert!((start.at.with_y(0.).length() - 0.25).abs() < 1e-3);
        let leap = route.pose(route.leap_s());
        assert!(matches!(leap.gait, Gait::Leap(share) if (share - 0.5).abs() < 0.05));
        assert!(
            (leap.at.x - 4.25).abs() < 0.2 && leap.at.y > 5.3,
            "{leap:?}"
        );
        assert!(leap.sway.iter().all(|s| *s > 0.));
    }

    #[test]
    fn a_chaser_never_runs_through_the_one_it_follows() {
        let (first, second) = (route(false), route(true));
        assert!((first.round_s() - second.round_s()).abs() < 1e-4);
        for i in 0..2000 {
            let clock = i as f32 * 0.02;
            let gap = first
                .pose(clock)
                .at
                .distance(second.pose(clock - CHASE_S).at);
            assert!(gap > 0.28, "{gap} m at {clock} s");
        }
    }
}
