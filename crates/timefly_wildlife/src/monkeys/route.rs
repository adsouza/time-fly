//! The liana that a troop of monkeys swings along, strung between trees of a forest, and how each
//! goes hand over hand on it from tree to tree: out along it, a rest at the end, and back.
//!
//! A swing is drawn after brachiating gibbons: about three quarters of an arm's length to each
//! side of the hand it hangs from, the body turned toward the arm that reaches on (Wright et al.
//! 2008, doi 10.1002/ajp.20556, for the angles). How long they rest and how far apart they go are
//! estimates.

use std::f32::consts::{PI, TAU};

use bevy_math::prelude::*;

/// A tree of the forest as it stands, in the troop's frame.
#[derive(Clone, Copy, Debug)]
pub struct Trunk {
    /// The middle of the trunk where a liana would pass it, and its radius there (m).
    pub at: Vec3,
    pub radius: f32,
    /// How high (m) over that its lowest limb leaves the trunk.
    pub clear_m: f32,
}

/// How high (m) over a tree's foot the liana passes: over the undergrowth, and where the fly can
/// see them against the trees.
pub const HIGH_M: [f32; 2] = [4.5, 13.0];
/// How far apart (m) two trees of a string stand.
pub const SPAN_M: [f32; 2] = [4.0, 12.0];
/// How sharply (radians) it turns at a tree at most.
pub const TURN: f32 = 1.05;
/// The shortest string (m) a troop goes along, and the longest.
pub const LONG_M: [f32; 2] = [13.0, 30.0];
/// How far (m) from the bark the liana passes a trunk, for a monkey to swing by.
const OFF_M: f32 = 0.42;
/// How far (of a span) it hangs down between two trees.
const SAG: f32 = 0.04;
/// How far (m) apart its points are.
const STEP_M: f32 = 0.12;
/// The liana's own radius (m).
pub const THICK_M: f32 = 0.024;

/// A liana from tree to tree.
#[derive(Clone, Debug)]
pub struct Liana {
    /// Its points, [`STEP_M`] apart or so, each with how far along it is (m).
    points: Vec<(Vec3, f32)>,
    /// The trees that hold it.
    pub trees: Vec<Trunk>,
    /// The way from each tree's middle to where it passes.
    pub sides: Vec<Vec3>,
}

impl Liana {
    /// Strung along `trees`, all at one height: like a rope round pegs, on the outside of each
    /// turn.
    pub fn new(trees: Vec<Trunk>) -> Option<Self> {
        let last = trees.len().checked_sub(1).filter(|n| *n >= 1)?;
        let flat = |i: usize| trees[i].at.with_y(0.0);
        let way = |i: usize| (flat(i + 1) - flat(i)).normalize_or(Vec3::X);
        let right = |ahead: Vec3| ahead.cross(Vec3::Y);
        let mut sides = Vec::new();
        for i in 0..=last {
            sides.push(match i {
                0 => way(0),
                i if i == last => -way(last - 1),
                _ => {
                    let (before, after) = (way(i - 1), way(i));
                    let out = right((before + after).normalize_or(after));
                    // A turn to the left has its outside on the right.
                    let left = before.cross(after).y >= 0.0;
                    if left { out } else { -out }
                }
            });
        }
        let peg = |i: usize| {
            let off = if i == 0 || i == last { 0.02 } else { OFF_M };
            trees[i].at + sides[i] * (trees[i].radius + off)
        };
        let mut line = Vec::new();
        for i in 0..last {
            let (a, b) = (peg(i), peg(i + 1));
            let span = a.distance(b);
            let steps = (span / STEP_M).ceil().max(1.0) as usize;
            for k in 0..steps {
                let u = k as f32 / steps as f32;
                line.push(a.lerp(b, u) - Vec3::Y * (SAG * span * 4.0 * u * (1.0 - u)));
            }
        }
        line.push(peg(last));
        // It bends round the trees, not at a corner.
        const BEND: usize = 4;
        let bent = (0..line.len()).map(|i| {
            let reach = BEND.min(i).min(line.len() - 1 - i);
            let near = &line[i - reach..=i + reach];
            near.iter().sum::<Vec3>() / near.len() as f32
        });
        let mut points: Vec<(Vec3, f32)> = Vec::new();
        for p in bent {
            let far = points.last().map_or(0.0, |(q, far)| far + q.distance(p));
            points.push((p, far));
        }
        Some(Self {
            points,
            trees,
            sides,
        })
    }

    pub fn long_m(&self) -> f32 {
        self.points.last().map_or(0.0, |p| p.1)
    }

    /// The place `far` m along it.
    pub fn at(&self, far: f32) -> Vec3 {
        let far = far.clamp(0.0, self.long_m());
        let after = self.points.partition_point(|p| p.1 < far);
        let after = after.clamp(1, self.points.len() - 1);
        let ((a, from), (b, to)) = (self.points[after - 1], self.points[after]);
        a.lerp(b, (far - from) / (to - from).max(1e-6))
    }

    /// The level way along it `far` m along.
    fn ahead(&self, far: f32) -> Vec3 {
        const LOOK_M: f32 = 0.35;
        let far = far.clamp(LOOK_M, self.long_m() - LOOK_M);
        let along = self.at(far + LOOK_M) - self.at(far - LOOK_M);
        along.with_y(0.0).normalize_or(Vec3::X)
    }

    pub fn points(&self) -> impl Iterator<Item = Vec3> {
        self.points.iter().map(|p| p.0)
    }
}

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

/// How a troop goes along its liana.
#[derive(Clone, Debug)]
pub struct Troop {
    pub liana: Liana,
    build: Build,
    pub count: usize,
    /// How far (m) one swing takes it.
    stride_m: f32,
    /// How far along (m) the first grip is.
    first_m: f32,
    /// How many swings each makes on its way.
    swings: usize,
    /// How long (s) a swing takes.
    swing_s: f32,
}

/// The share of its reach at which it hangs, and how far it goes on that (of its reach).
const HANGS: f32 = 0.985;
const STRIDE: f32 = 1.46;
/// How far (m) the ends of the liana are left free.
const END_M: f32 = 0.75;
/// How long (s) they rest at least, once the last has come.
const REST_S: f32 = 4.5;
/// How many swings one waits before it follows the one ahead.
const AFTER: f32 = 1.3;
const G: f32 = 9.81;
/// The least swings that make a way worth looking at.
const LEAST: usize = 6;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where in its way a monkey is.
#[derive(Clone, Copy, Debug)]
struct Stage {
    /// The grip it hangs from, and how far (0 to 1) through the swing under it.
    grip: usize,
    phase: f32,
    /// Whether it goes back.
    back: bool,
    /// How long (s) it has rested, and has left to.
    rest: Option<[f32; 2]>,
}

impl Troop {
    /// At most `count` monkeys of `build` along `liana`: fewer where it is short.
    pub fn new(liana: Liana, build: Build, count: usize) -> Option<Self> {
        let reach_m = HANGS * build.arm_m;
        let ideal = STRIDE * reach_m;
        let free = liana.long_m() - 2.0 * END_M;
        let grips = (free / ideal).floor() as usize;
        let count = count.min((grips + 1).checked_sub(LEAST)?);
        let swings = grips - count.checked_sub(1)?;
        // Slower than a pendulum so short would swing by itself.
        let swing_s = 2.75 * (reach_m / G).sqrt();
        Some(Self {
            first_m: 0.5 * (liana.long_m() - grips as f32 * ideal),
            liana,
            build,
            count,
            stride_m: ideal,
            swings,
            swing_s,
        })
    }

    /// How long (s) one is on its way from its rest to its next.
    fn way_s(&self) -> f32 {
        (self.swings + 1) as f32 * self.swing_s
    }

    /// How long (s) after the first the last one sets out.
    fn spread_s(&self) -> f32 {
        (self.count - 1) as f32 * AFTER * self.swing_s
    }

    /// How long (s) they take to go there and back.
    pub fn round_s(&self) -> f32 {
        2.0 * (self.way_s() + self.spread_s() + REST_S)
    }

    /// How long (s) a swing takes.
    pub fn swing_s(&self) -> f32 {
        self.swing_s
    }

    /// When (s) in the round the first hangs right under its `k`th grip on its way out.
    pub fn under_s(&self, k: usize) -> f32 {
        (k as f32 + 0.5) * self.swing_s
    }

    /// The same for the grip halfway.
    pub fn midway_s(&self) -> f32 {
        self.under_s(self.swings / 2)
    }

    fn stage(&self, i: usize, t: f32) -> Stage {
        let round_s = self.round_s();
        let t = t.rem_euclid(round_s);
        let after = |k: usize| k as f32 * AFTER * self.swing_s;
        // The first to go out is the last to go back.
        let base = self.count - 1 - i;
        let goes_s = after(i);
        let returns_s = 0.5 * round_s + after(base);
        let rest = |back: bool, came_s: f32, leaves_s: f32| Stage {
            grip: base + if back { self.swings } else { 0 },
            phase: 0.5,
            back,
            rest: Some([came_s, leaves_s].map(|s| s.rem_euclid(round_s))),
        };
        let way_s = self.way_s();
        if (goes_s..goes_s + way_s).contains(&t) {
            self.on_way(base, t - goes_s, false)
        } else if (returns_s..returns_s + way_s).contains(&t) {
            self.on_way(base, t - returns_s, true)
        } else if (goes_s..returns_s).contains(&t) {
            rest(true, t - goes_s - way_s, returns_s - t)
        } else {
            rest(false, t - returns_s - way_s, goes_s - t)
        }
    }

    /// `gone_s` after it set out, `base` being its first grip.
    fn on_way(&self, base: usize, gone_s: f32, back: bool) -> Stage {
        // From hanging still, it gathers way over the first half swing and loses it over the last.
        let u = gone_s / self.swing_s;
        let whole = (self.swings + 1) as f32;
        let through = if u < 1.0 {
            0.5 + 0.5 * u * u
        } else if u > whole - 1.0 {
            let left = whole - u;
            self.swings as f32 + 0.5 - 0.5 * left * left
        } else {
            u
        };
        let done = (through.floor() as usize).min(self.swings);
        Stage {
            grip: base + if back { self.swings - done } else { done },
            phase: through - done as f32,
            back,
            rest: None,
        }
    }

    /// Where on the liana the grip `k` is.
    fn grip(&self, k: i64) -> Vec3 {
        let far = self.first_m + self.stride_m * k as f32;
        self.liana.at(far) - Vec3::Y * (0.5 * THICK_M)
    }

    /// How the monkey `i` hangs at `t` (s).
    pub fn pose(&self, i: usize, t: f32) -> Pose {
        let stage = self.stage(i, t);
        let swung = self.swung(stage);
        let Some([since_s, left_s]) = stage.rest else {
            return swung;
        };
        // It comes to hang still, and gathers itself before it goes.
        const SETTLE_S: f32 = 0.7;
        let still = ease(since_s / SETTLE_S) * ease(left_s / SETTLE_S);
        let turned = ease((since_s - 0.3) / 1.1);
        self.hung(stage, swung, t + 7.3 * i as f32, still, turned)
    }

    /// Swinging under a grip.
    fn swung(&self, stage: Stage) -> Pose {
        let Stage {
            grip, phase, back, ..
        } = stage;
        let step = if back { -1 } else { 1 };
        let hold = self.grip(grip as i64);
        let (before, after) = (self.grip(grip as i64 - step), self.grip(grip as i64 + step));
        // It is fastest at the bottom of its swing, and rises toward each end.
        let from = phase - 0.5;
        let along = self.stride_m * (from + 0.04 * (TAU * from).sin());
        let far = self.first_m + self.stride_m * grip as f32 + step as f32 * along;
        let mut at = self.liana.at(far.clamp(0.0, self.liana.long_m()));
        let ahead = self.liana.ahead(far) * step as f32;
        let reach_m = HANGS * self.build.arm_m;
        let half = 0.5 * self.stride_m;
        let rise = reach_m - (reach_m * reach_m - half * half).max(0.0).sqrt();
        // Under the straight line between its hands where the liana sags or bends.
        let line = if from < 0.0 {
            before.lerp(hold, phase + 0.5)
        } else {
            hold.lerp(after, from)
        };
        at = at.lerp(line, 0.5);
        at.y += rise * (0.5 + 0.5 * (TAU * phase).cos()) - reach_m;
        // The hand it hangs from: always the same one at each grip.
        let held = grip % 2;
        let side = if held == 1 { 1.0 } else { -1.0 };
        let turn_to = 0.6 * side * (PI * phase).cos();
        let lean = 0.3 * (TAU * (phase - 0.92)).cos() - 0.06;
        let heading = (-ahead.z).atan2(ahead.x);
        let turn = Quat::from_rotation_y(heading)
            * Quat::from_rotation_z(lean)
            * Quat::from_rotation_y(turn_to);
        // Its shoulder comes under the hand as it passes there.
        at -= ahead.cross(Vec3::Y) * (0.5 * self.build.broad_m * side * (PI * phase).sin());
        let mut hands = [hold; 2];
        hands[1 - held] = self.reaching(phase, [before, after], ahead, side);
        // Its legs are drawn up, and swing through a little after the body.
        let kick = (TAU * (phase - 0.85)).cos();
        let leg = |own: f32| [1.15 + 0.3 * kick + own, 1.75 - 0.35 * kick];
        let apart = 0.35 * turn_to;
        let legs = [leg(apart), leg(-apart)];
        let tail = self.trails(at, turn, ahead, TAU * phase);
        Pose {
            at,
            turn,
            hands,
            legs,
            tail,
            head: [-0.75 * turn_to, 0.12 - 0.8 * lean],
            rests: false,
        }
    }

    /// Where the free hand is on its way from the grip behind to the one ahead: down by its side
    /// and up again.
    fn reaching(&self, phase: f32, [from, to]: [Vec3; 2], ahead: Vec3, side: f32) -> Vec3 {
        const LETS_GO: f32 = 0.055;
        let u = ((phase - LETS_GO) / (1.0 - 2.0 * LETS_GO)).clamp(0.0, 1.0);
        let on = u - 0.06 * (TAU * u).sin();
        let out = ahead.cross(Vec3::Y) * -side;
        let down = (PI * u).sin().max(0.0).powf(0.8);
        from.lerp(to, on) - Vec3::Y * (1.4 * self.build.arm_m * down)
            + out * (0.42 * self.build.arm_m * down)
    }

    /// The tail as it streams behind a body that swings.
    fn trails(&self, at: Vec3, turn: Quat, ahead: Vec3, clock: f32) -> [Vec3; TAIL + 1] {
        let rump = self.rump(at, turn);
        let piece = self.build.tail_m / TAIL as f32;
        let mut joints = [rump; TAIL + 1];
        for k in 0..TAIL {
            let far = k as f32 / (TAIL - 1) as f32;
            // Out behind and curling up, each piece a little later than the one before.
            let rise = -0.75 + 1.7 * far + 0.3 * (clock - 1.4 * far - 0.6).sin();
            joints[k + 1] = joints[k] + piece * (Vec3::Y * rise.sin() - ahead * rise.cos());
        }
        joints
    }

    fn rump(&self, at: Vec3, turn: Quat) -> Vec3 {
        at + turn * Vec3::new(-0.09 * self.build.back_m, -1.02 * self.build.back_m, 0.0)
    }

    /// Hanging by one hand at an end, `still` (0 to 1) at rest and `turned` round to the way back.
    fn hung(&self, stage: Stage, swung: Pose, t: f32, still: f32, turned: f32) -> Pose {
        let far = self.first_m + self.stride_m * stage.grip as f32;
        let onward = self.liana.ahead(far) * if stage.back { -1.0 } else { 1.0 };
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
        let hold = self.grip(stage.grip as i64);
        let reach_m = HANGS * self.build.arm_m;
        // One that holds on with its tail too pulls itself up to it.
        let pulls = if self.build.grasps { 0.26 * still } else { 0.0 };
        let mut at = hold - Vec3::Y * (reach_m * (1.0 - pulls)) + onward * (sway * reach_m * still);
        let (_, _, was) = (swung.turn).to_euler(EulerRot::YXZ);
        let turn = turn_at(was * (1.0 - still) + sway * still);
        // The hand it holds by is the same after it has turned.
        let held = stage.grip % 2;
        let free = if held == 1 { -1.0 } else { 1.0 };
        at += (spun * onward).cross(Vec3::Y) * (0.5 * self.build.broad_m * free);
        let idle = Vec3::new(
            0.28 + 0.1 * (0.9 * t).sin(),
            -0.72 + 0.12 * (0.7 * t).sin(),
            0.3 * free,
        );
        let idle = at + turn * (idle * self.build.arm_m);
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
        let trailing = self.trails(at, turn, facing, PI);
        let mut tail = self.hangs(at, turn, facing, t);
        if self.build.grasps {
            tail = self.grasps(at, turn, [facing, hold], tail);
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

    /// The tail as it hangs down behind a body at rest, curled up at the tip.
    fn hangs(&self, at: Vec3, turn: Quat, ahead: Vec3, t: f32) -> [Vec3; TAIL + 1] {
        let piece = self.build.tail_m / TAIL as f32;
        let mut joints = [self.rump(at, turn); TAIL + 1];
        for k in 0..TAIL {
            let far = k as f32 / (TAIL - 1) as f32;
            let falls = 0.9 + 0.5 * ease(2.0 * far) + 0.05 * (0.9 * t - far).sin();
            let down = 1.9 * ease((far - 0.3) / 0.7) - falls;
            joints[k + 1] = joints[k] + piece * (Vec3::Y * down.sin() - ahead * down.cos());
        }
        joints
    }

    /// The tail with its tip round the liana behind the body, where it reaches.
    fn grasps(
        &self,
        at: Vec3,
        turn: Quat,
        [ahead, hold]: [Vec3; 2],
        hangs: [Vec3; TAIL + 1],
    ) -> [Vec3; TAIL + 1] {
        let rump = self.rump(at, turn);
        let hook = hold - ahead * (0.35 * self.build.arm_m);
        let straight = hook.distance(rump);
        if straight > 0.92 * self.build.tail_m {
            return hangs;
        }
        // An arc that bulges behind by what the tail has to spare.
        let spare = self.build.tail_m / straight - 1.0;
        let bulge = straight * (0.6 * spare).sqrt();
        std::array::from_fn(|k| {
            let u = k as f32 / TAIL as f32;
            rump.lerp(hook, u) - ahead * (bulge * (PI * u).sin())
        })
    }
}

/// Whether a liana could be strung from `a` to `b`, tree to tree.
fn spans(a: &Trunk, b: &Trunk) -> bool {
    let span = a.at.with_y(0.0).distance(b.at.with_y(0.0));
    (SPAN_M[0]..=SPAN_M[1]).contains(&span)
}

/// The longest string of trees from `from` that keeps within [`LONG_M`] and turns no sharper than
/// [`TURN`], `clear` telling whether nothing stands between two of them.
pub fn string(from: usize, trees: &[Trunk], clear: impl Fn(&Trunk, &Trunk) -> bool) -> Vec<usize> {
    let mut best = (0.0, vec![from]);
    let mut open = vec![(0.0_f32, vec![from])];
    // Enough for a tree among many: each has a few within reach.
    let mut looks = 400;
    while let Some((long_m, way)) = open.pop() {
        if long_m > best.0 {
            best = (long_m, way.clone());
        }
        let here = way[way.len() - 1];
        let ahead = way.len().checked_sub(2).map(|k| {
            let along = trees[here].at - trees[way[k]].at;
            along.with_y(0.0).normalize_or_zero()
        });
        for (k, next) in trees.iter().enumerate() {
            looks -= 1;
            if looks < 0 {
                return best.1;
            }
            let on = (next.at - trees[here].at).with_y(0.0);
            let turns = ahead.is_some_and(|a| a.dot(on.normalize_or_zero()) < TURN.cos());
            let long_m = long_m + on.length();
            if way.contains(&k)
                || turns
                || long_m > LONG_M[1]
                || !spans(&trees[here], next)
                || !clear(&trees[here], next)
            {
                continue;
            }
            let mut way = way.clone();
            way.push(k);
            open.push((long_m, way));
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPIDER: Build = Build {
        arm_m: 0.6,
        broad_m: 0.2,
        back_m: 0.34,
        tail_m: 0.75,
        grasps: true,
    };

    fn tree(x: f32, z: f32) -> Trunk {
        Trunk {
            at: Vec3::new(x, 8.0, z),
            radius: 0.3,
            clear_m: 2.0,
        }
    }

    fn troop(count: usize) -> Troop {
        let trees = vec![
            tree(0.0, 0.0),
            tree(8.0, 1.0),
            tree(14.0, 6.0),
            tree(22.0, 6.5),
        ];
        Troop::new(Liana::new(trees).unwrap(), SPIDER, count).unwrap()
    }

    #[test]
    fn the_liana_goes_by_every_tree_and_leaves_room_to_swing() {
        let troop = troop(3);
        let liana = &troop.liana;
        assert!((23.0..27.0).contains(&liana.long_m()), "{}", liana.long_m());
        for (i, tree) in liana.trees.iter().enumerate() {
            let near = liana.points().map(|p| {
                let off = (p - tree.at).with_y(0.0).length();
                off - tree.radius
            });
            let near = near.fold(f32::MAX, f32::min);
            let ends = i == 0 || i + 1 == liana.trees.len();
            let want = if ends { 0.0..0.05 } else { 0.25..0.5 };
            assert!(want.contains(&near), "{i}: {near}");
        }
    }

    #[test]
    fn they_go_from_the_first_tree_past_the_others_and_back() {
        let troop = troop(3);
        let round_s = troop.round_s();
        assert!((20.0..90.0).contains(&round_s), "{round_s}");
        for i in 0..troop.count {
            let xs = (0..2_000).map(|k| troop.pose(i, round_s * k as f32 / 2_000.0).at.x);
            let [least, most] = xs.fold([f32::MAX, f32::MIN], |[a, b], x| [a.min(x), b.max(x)]);
            assert!(least < 4.0 && most > 18.0, "{i}: {least}..{most}");
        }
    }

    #[test]
    fn nothing_of_them_jumps_and_each_hand_that_holds_stays_where_it_is() {
        let troop = troop(3);
        const DT: f32 = 0.01;
        let steps = (troop.round_s() / DT) as usize + 5;
        for i in 0..troop.count {
            let mut was = troop.pose(i, 0.0);
            let mut held = 0;
            for k in 1..steps {
                let t = k as f32 * DT;
                let now = troop.pose(i, t);
                let went = |a: Vec3, b: Vec3| a.distance(b) / DT;
                assert!(
                    went(was.at, now.at) < 3.5,
                    "{i} at {t}: {}",
                    went(was.at, now.at)
                );
                assert!(
                    was.turn.angle_between(now.turn) / DT < 7.0,
                    "{i} turns at {t}"
                );
                let hands = [0, 1].map(|h| went(was.hands[h], now.hands[h]));
                assert!(hands.iter().all(|v| *v < 9.0), "{i} at {t}: {hands:?}");
                // One hand at least has hold.
                assert!(hands.iter().any(|v| *v < 1e-3), "{i} at {t}: {hands:?}");
                held += 1;
                let tail = was.tail.iter().zip(now.tail).map(|(a, b)| went(*a, b));
                assert!(tail.fold(0.0, f32::max) < 12.0, "{i}'s tail at {t}");
                for h in 0..2 {
                    for j in 0..2 {
                        let turns = (was.legs[h][j] - now.legs[h][j]).abs() / DT;
                        assert!(turns < 8.0, "{i}'s leg at {t}");
                    }
                }
                was = now;
            }
            assert!(held > 100);
        }
    }

    #[test]
    fn the_arm_reaches_the_grip() {
        let troop = troop(3);
        for k in 0..4_000 {
            let pose = troop.pose(0, 0.02 * k as f32);
            for (hand, side) in pose.hands.into_iter().zip([-0.5, 0.5]) {
                let shoulder = pose.at + pose.turn * Vec3::Z * (side * SPIDER.broad_m);
                let off = shoulder.distance(hand);
                assert!(off < 1.06 * SPIDER.arm_m, "{k}: {off}");
            }
        }
    }

    #[test]
    fn they_keep_apart() {
        let troop = troop(4);
        assert_eq!(troop.count, 4);
        for k in 0..6_000 {
            let at = [0, 1, 2, 3].map(|i| troop.pose(i, 0.02 * k as f32).at);
            for pair in at.windows(2) {
                let apart = pair[0].distance(pair[1]);
                assert!(apart > 0.7, "{k}: {apart}");
            }
        }
    }

    #[test]
    fn a_string_takes_in_the_trees_in_line_and_no_sharp_turn() {
        let trees = [
            tree(0.0, 0.0),
            tree(7.0, 0.0),
            tree(14.0, 2.0),
            tree(7.0, 6.0),
            tree(40.0, 0.0),
        ];
        assert_eq!(string(0, &trees, |_, _| true), [0, 1, 2]);
        // With something in the way it goes round.
        let blocked = |a: &Trunk, b: &Trunk| a.at.x + b.at.x != 21.0 || a.at.z + b.at.z > 5.0;
        assert_ne!(string(0, &trees, blocked), [0, 1, 2]);
        assert_eq!(string(4, &trees, |_, _| true), [4]);
    }

    #[test]
    fn a_short_liana_has_no_troop() {
        let short = Liana::new(vec![tree(0.0, 0.0), tree(5.0, 0.0)]).unwrap();
        assert!(Troop::new(short, SPIDER, 3).is_none());
        assert!(Liana::new(vec![tree(0.0, 0.0)]).is_none());
    }
}
