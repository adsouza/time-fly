//! What moves of someone who walks, runs, throws or swings: two halves of each arm and leg, the
//! shoes, the trunk and the head on it ([`Posed`]).
//!
//! A game says where their hips and hands are at each time, going smoothly from one hold to the
//! next ([`eased`]). Their feet are planted: each stays where it was put until its next step
//! ([`Steps`]), and a heel comes up when the leg would be too short.
use std::f32::consts::PI;

use bevy_math::Isometry3d;
use bevy_math::prelude::*;

use super::figure::{ARM_M, BONES, Elbow, LEG_M};
use super::gaze::{Gaze, MOST_RIGHT, MOST_UP};

/// How high (m) the hips of someone upright are, and their ankles, of the usual size.
pub const TALL_M: f32 = 0.88;
pub const ANKLE_M: f32 = 0.07;
/// From the hips up to the foot of the neck (m).
pub const TRUNK_M: f32 = 0.51;
/// Half the way between the hips' joints.
pub const HIP_M: f32 = 0.088;
/// From the ankle ahead to the ball of the foot (m).
const TOE_M: f32 = 0.11;
/// How many steps a second someone takes at a run and at a stroll, and how far (m) at most they
/// get with one.
const RUN: Pace = Pace {
    hz: 4.6,
    stride_m: 0.42,
};
const STROLL: Pace = Pace {
    hz: 1.9,
    stride_m: 0.44,
};
/// The share of a walk in which they turn the way they go, and again to how they stand after it.
const TURNS: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
struct Pace {
    hz: f32,
    stride_m: f32,
}

/// Where all that moves of someone is.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    /// The trunk, about the hips.
    pub trunk: Isometry3d,
    /// The head's turn on the trunk.
    pub neck: Quat,
    /// Both halves of each arm and leg, left then right, and how much each is stretched.
    pub arms: [[(Isometry3d, f32); 2]; 2],
    pub legs: [[(Isometry3d, f32); 2]; 2],
    /// Each shoe, about its ankle.
    pub shoes: [Isometry3d; 2],
}

/// Someone's own measures: how large they are of the usual, and from the hips where their
/// shoulders and the foot of their neck are.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub size: f32,
    pub shoulders: [Vec3; 2],
    pub neck: Vec3,
}

impl Build {
    /// Where the hand on side 0 or 1 is that wants to be `to`: no further from its shoulder than
    /// `most` arms.
    pub fn within(&self, trunk: Isometry3d, side: usize, to: Vec3, most: f32) -> Vec3 {
        let from = trunk * self.shoulders[side];
        from + (to - from).clamp_length_max(most * ARM_M * self.size)
    }

    /// Someone put together from their `trunk`, their hands, their feet and the ways their knees
    /// point, who looks at `sees`.
    pub fn posed(
        &self,
        trunk: Isometry3d,
        hands: [Vec3; 2],
        feet: [Foot; 2],
        knees: [Vec3; 2],
        sees: Vec3,
    ) -> Posed {
        let size = self.size;
        let mut legs = [[(Isometry3d::IDENTITY, 1.0); 2]; 2];
        let mut shoes = [Isometry3d::IDENTITY; 2];
        let mut arms = legs;
        for (side, out) in [-1.0, 1.0].into_iter().enumerate() {
            let arm = Elbow::on(trunk, self.shoulders[side], out, hands[side], size);
            arms[side] = BONES.map(|bone| arm.place(bone));
            let hip = trunk * (Vec3::Z * out * HIP_M * size);
            let shoe = feet[side].shoe(hip, size);
            let leg = Elbow::knee(hip, shoe.translation.into(), knees[side], size);
            legs[side] = BONES.map(|bone| leg.place(bone));
            shoes[side] = shoe;
        }
        Posed {
            trunk,
            neck: self.watch(trunk, sees),
            arms,
            legs,
            shoes,
        }
    }

    /// The head's turn on the `trunk` toward what is `at`: straight ahead for what is right behind.
    fn watch(&self, trunk: Isometry3d, at: Vec3) -> Quat {
        let eyes = trunk * self.neck + Vec3::Y * 0.2 * self.size;
        let to = trunk.rotation.inverse() * (at - eyes);
        let right = to.z.atan2(to.x);
        let behind = smooth((right.abs() - 1.9) / (PI - 2.0));
        let gaze = Gaze {
            right: right.clamp(-MOST_RIGHT, MOST_RIGHT) * (1.0 - behind),
            up: to
                .y
                .atan2(Vec2::new(to.x, to.z).length())
                .clamp(MOST_UP[0], MOST_UP[1]),
        };
        gaze.turn()
    }
}

/// How the feet stand: the spot between them, how they are turned to the right, and half the way
/// (m) from one to the other.
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    pub at: Vec2,
    pub turn: f32,
    pub wide: f32,
}

/// To the right by `turn`.
pub fn turned(turn: f32) -> Quat {
    Quat::from_rotation_y(-turn)
}

impl Stance {
    /// Where the foot on `side` stands, -1 for the left.
    pub fn foot(&self, side: f32) -> Vec3 {
        Vec3::new(self.at.x, 0.0, self.at.y) + turned(self.turn) * Vec3::Z * side * self.wide
    }

    pub fn toward(&self, to: &Stance, share: f32) -> Stance {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Stance {
            at: self.at.lerp(to.at, share),
            turn: mix(self.turn, to.turn),
            wide: mix(self.wide, to.wide),
        }
    }
}

/// A run from one stance to another: `count` steps, each foot in turn.
#[derive(Clone, Copy, Debug)]
pub struct Steps {
    pub from: Stance,
    pub to: Stance,
    pub start: f32,
    pub end: f32,
    count: usize,
    /// The side of the foot that goes first.
    first: f32,
    /// How they are turned on the way, if not from the one stance's turn to the other's.
    way: Option<f32>,
}

/// Where a foot is: over its spot by `up`, turned to the right, and its toe down (radians).
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub at: Vec3,
    pub turn: f32,
    pub toe: f32,
}

/// From 0 to 1, slow at both ends.
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How much of a run is behind them, a `share` of its time in: they pick up speed over the first
/// quarter, and lose it over the last.
fn gets_going(share: f32) -> f32 {
    const EASE: f32 = 0.25;
    let from_rest = |s: f32| {
        let on = if s < EASE {
            0.5 * s * s / EASE
        } else {
            s - 0.5 * EASE
        };
        on / (1.0 - EASE)
    };
    if share < 0.5 {
        from_rest(share.max(0.0))
    } else {
        1.0 - from_rest((1.0 - share).max(0.0))
    }
}

impl Steps {
    /// A run, facing from how they stand to how they will.
    pub fn new(from: Stance, to: Stance, start: f32, end: f32) -> Steps {
        Steps::at(RUN, from, to, [start, end])
    }

    /// A stroll. They turn the `way` they go, if there is one: else they go sideways or backward.
    pub fn stroll(from: Stance, to: Stance, way: Option<f32>, times: [f32; 2]) -> Steps {
        // The short way round to it, and from it.
        let near = |a: f32, b: f32| a + (b - a + PI).rem_euclid(2.0 * PI) - PI;
        let way = way.map(|way| near(from.turn, way));
        let to = Stance {
            turn: near(way.unwrap_or(from.turn), to.turn),
            ..to
        };
        Steps {
            way,
            ..Steps::at(STROLL, from, to, times)
        }
    }

    fn at(pace: Pace, from: Stance, to: Stance, [start, end]: [f32; 2]) -> Steps {
        // The last step brings the feet together, and gets them no further.
        let far = from.at.distance(to.at) / pace.stride_m + 1.0;
        let count = ((end - start) * pace.hz).max(far).round().max(2.0) as usize;
        let across = to.at.y - from.at.y;
        Steps {
            from,
            to,
            start,
            end,
            count,
            first: if across < 0.0 { -1.0 } else { 1.0 },
            way: None,
        }
    }

    /// How much of its time is over at `t`.
    pub fn share(&self, t: f32) -> f32 {
        ((t - self.start) / (self.end - self.start)).clamp(0.0, 1.0)
    }

    /// Where the spot between their feet has got to: at an even run between a start and a stop.
    pub fn stance(&self, t: f32) -> Stance {
        self.reached(gets_going(self.share(t)))
    }

    /// How they stand with this share of the way behind them.
    fn reached(&self, share: f32) -> Stance {
        let on = self.from.toward(&self.to, share);
        let Some(way) = self.way else {
            return on;
        };
        let (into, out) = (smooth(share / TURNS), smooth((share + TURNS - 1.0) / TURNS));
        Stance {
            turn: self.from.turn + (way - self.from.turn) * into + (self.to.turn - way) * out,
            ..on
        }
    }

    /// How far through a pair of steps they are (radians), and 0 to 1 how much they are under way.
    pub fn swing(&self, t: f32) -> (f32, f32) {
        let share = self.share(t);
        let on = (PI * share).sin().min(0.5) * 2.0;
        (PI * share * self.count as f32 * self.first, on)
    }

    /// The stance that the foot of a step comes down for: where they are half a step later, but the
    /// last two at the end.
    fn lands(&self, step: isize) -> Stance {
        if step < 0 {
            return self.from;
        }
        if step + 2 >= self.count as isize {
            return self.to;
        }
        let share = gets_going((step as f32 + 1.6) / self.count as f32);
        self.reached(share)
    }

    /// Where the foot on a `side` is, -1 for the left.
    pub fn foot(&self, side: f32, t: f32) -> Foot {
        let phase = self.share(t) * self.count as f32;
        let step = (phase.floor() as isize).min(self.count as isize - 1);
        let odd = step % 2 != 0;
        let mine = (side == self.first) != odd;
        if !mine || self.share(t) >= 1.0 {
            let on = self.lands(if mine { step } else { step - 1 });
            return Foot {
                at: on.foot(side),
                turn: on.turn,
                toe: 0.0,
            };
        }
        let (off, on) = (self.lands(step - 2), self.lands(step));
        let (a, b) = (off.foot(side), on.foot(side));
        let along = phase - step as f32;
        let stride = (a.distance(b) / 0.9).min(1.0);
        let lift = (PI * along).sin();
        Foot {
            at: a.lerp(b, smooth(along)) + Vec3::Y * lift * (0.03 + 0.1 * stride),
            turn: off.turn + (on.turn - off.turn) * smooth(along),
            // Most a third of the way along.
            toe: 0.9 * stride * 6.75 * along * (1.0 - along).powi(2),
        }
    }

    /// How far (m) they bob up between steps, less how low they get to run.
    pub fn bob(&self, t: f32) -> f32 {
        let far = self.from.at.distance(self.to.at) / (self.end - self.start);
        let s = (PI * self.share(t) * self.count as f32).sin();
        let low = (PI * self.share(t)).sin();
        (far / 3.0).min(1.0) * (0.045 * s * s - 0.07 * low)
    }
}

impl Foot {
    /// Where its shoe is, for a leg from the `hip`: its heel up as far as the leg needs.
    pub fn shoe(&self, hip: Vec3, size: f32) -> Isometry3d {
        let turn = turned(self.turn);
        let toe = self.at + turn * Vec3::X * TOE_M * size;
        let tipped = |down: f32| {
            let tip = Quat::from_rotation_z(-down);
            let ankle = toe + turn * (tip * Vec3::new(-TOE_M, ANKLE_M, 0.0) * size);
            Isometry3d::new(ankle, turn * tip)
        };
        let most = 0.985 * LEG_M * size;
        let far = |shoe: &Isometry3d| hip.distance(shoe.translation.into());
        // No further than where the ankle is between the toe and the hip: past that it gets away.
        let to = turn.inverse() * (hip - toe);
        let best = ANKLE_M.atan2(-TOE_M) - to.y.atan2(to.x);
        let (mut low, mut high) = (self.toe, best.min(1.25).max(self.toe));
        let shoe = tipped(low);
        if far(&shoe) <= most {
            return shoe;
        }
        for _ in 0..8 {
            let mid = 0.5 * (low + high);
            if far(&tipped(mid)) > most {
                low = mid;
            } else {
                high = mid;
            }
        }
        tipped(high)
    }
}

/// A smooth way through four `values` at their `times`, between the middle two: it never goes past
/// them (Fritsch and Carlson's cubic).
pub fn eased(times: [f32; 4], values: [f32; 4], t: f32) -> f32 {
    let step: [f32; 3] = std::array::from_fn(|i| (times[i + 1] - times[i]).max(1e-4));
    let slope: [f32; 3] = std::array::from_fn(|i| (values[i + 1] - values[i]) / step[i]);
    let through = |i: usize| {
        let (a, b) = (slope[i], slope[i + 1]);
        if a * b <= 0.0 {
            return 0.0;
        }
        let (u, v) = (2.0 * step[i + 1] + step[i], step[i + 1] + 2.0 * step[i]);
        (u + v) / (u / a + v / b)
    };
    let (m0, m1) = (through(0) * step[1], through(1) * step[1]);
    let s = ((t - times[1]) / step[1]).clamp(0.0, 1.0);
    let (s2, s3) = (s * s, s * s * s);
    (2.0 * s3 - 3.0 * s2 + 1.0) * values[1]
        + (s3 - 2.0 * s2 + s) * m0
        + (3.0 * s2 - 2.0 * s3) * values[2]
        + (s3 - s2) * m1
}

/// The same of many values at once.
pub fn eased_all<const N: usize>(times: [f32; 4], values: [[f32; N]; 4], t: f32) -> [f32; N] {
    std::array::from_fn(|j| eased(times, values.map(|v| v[j]), t))
}

const GRAVITY: f32 = 9.81;

/// Where a ball is, `t` seconds in, that is thrown `from` one place to be at another after `long`.
pub fn throw(from: Vec3, to: Vec3, long: f32, t: f32) -> Vec3 {
    from.lerp(to, t / long) + Vec3::Y * 0.5 * GRAVITY * t * (long - t)
}
