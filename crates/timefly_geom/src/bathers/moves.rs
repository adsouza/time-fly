//! How people at a pool move. Holds are in units of the person's own size, about the place they are
//! at: `x` ahead, `y` up from the water, or from what they lie or sit on.
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy_math::prelude::*;

use super::design::{Crowd, Design, TRUNK_M};
use super::{Act, Bather};
use crate::people::figure::{ARM_M, BONES, Elbow, LEG_M};
use crate::people::roll;
use crate::people::swimwear::{HIPS_M, SOLE_M};

/// How fast (m/s) people swim laps, and breaststroke.
const CRAWL_MPS: f32 = 1.0;
const BREAST_MPS: f32 = 0.55;
/// Half the way (m) between going up a lane and coming down it.
pub(super) const TURN_M: f32 = 0.5;
/// How long (s) both arms' strokes take, and a throw of water.
const CRAWL_S: f32 = 1.7;
const BREAST_S: f32 = 2.1;
const THROW_S: f32 = 1.3;
/// The furthest that a hand gets from its shoulder and an ankle from its hip: short of straight.
const ARM_MOST: f32 = 0.975 * ARM_M;
const LEG_MOST: f32 = 0.992 * LEG_M;

/// Where each part of someone is about their own place ([`Bather::place`]).
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    pub trunk: Isometry3d,
    /// How the head is turned on the trunk, before it turns to look at a fly.
    pub neck: Quat,
    /// By side, then as [`BONES`] has them: each with how many times its length it is drawn.
    pub arms: [[(Isometry3d, f32); 2]; 2],
    pub legs: [[(Isometry3d, f32); 2]; 2],
    pub feet: [Isometry3d; 2],
    /// Where the water they throw up is, and how large.
    pub drops: (Vec3, f32),
}

/// A hold: what the arms and legs do about a trunk.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hold {
    pub(super) hips: Vec3,
    pub(super) turn: Quat,
    pub(super) neck: Quat,
    pub(super) hands: [Vec3; 2],
    pub(super) elbows: [Vec3; 2],
    pub(super) ankles: [Vec3; 2],
    pub(super) knees: [Vec3; 2],
    pub(super) feet: [Quat; 2],
    pub(super) drops: (Vec3, f32),
}

pub(super) const SIDES: [f32; 2] = [-1.0, 1.0];

/// The same for both sides, mirrored.
pub(super) fn both(at: Vec3) -> [Vec3; 2] {
    SIDES.map(|side| at * Vec3::new(1.0, 1.0, side))
}

/// From 0 to 1 as `x` goes from `a` to `b`.
pub(super) fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Default for Hold {
    fn default() -> Self {
        Hold {
            hips: Vec3::ZERO,
            turn: Quat::IDENTITY,
            neck: Quat::IDENTITY,
            hands: both(Vec3::Z),
            elbows: both(Vec3::new(-0.35, -1.0, 0.55)),
            ankles: both(Vec3::NEG_Y),
            knees: [Vec3::X; 2],
            feet: [Quat::IDENTITY; 2],
            drops: (Vec3::ZERO, 0.0),
        }
    }
}

impl Bather {
    /// Who they are of `crowd`, in the swimsuits of the time.
    pub fn design(&self, crowd: Crowd) -> Design {
        Design::new(self.kind, crowd, self.seed)
    }

    /// 0 to 1, their own.
    fn own(&self, salt: u64) -> f32 {
        roll(self.seed, salt)
    }

    /// Where they are at `t` (s), facing `x`.
    pub fn place(&self, t: f32) -> Isometry3d {
        let (at, yaw) = self.path(t);
        let turn = Quat::from_rotation_y(self.yaw);
        Isometry3d::new(self.at + turn * at, turn * Quat::from_rotation_y(yaw))
    }

    /// The same from where they are at rest: how far they have gone and turned.
    fn path(&self, t: f32) -> (Vec3, f32) {
        let own = self.own(1);
        match self.act {
            Act::Laps { long, start } => {
                let half = (long / 2.0 - TURN_M).max(0.0);
                let bend = PI * TURN_M;
                let round = 4.0 * half + 2.0 * bend;
                let gone = (CRAWL_MPS * t + start * round) % round;
                // Back the way they came, from half way round.
                let (gone, back) = if gone < round / 2.0 {
                    (gone, 1.0)
                } else {
                    (gone - round / 2.0, -1.0)
                };
                let (at, yaw) = if gone < 2.0 * half {
                    (Vec3::new(gone - half, 0.0, TURN_M), 0.0)
                } else {
                    // To the left at the wall.
                    let a = (gone - 2.0 * half) / TURN_M;
                    let (s, c) = a.sin_cos();
                    (Vec3::new(half + TURN_M * s, 0.0, TURN_M * c), a)
                };
                let turned = if back < 0.0 { PI } else { 0.0 };
                (at * Vec3::new(back, 1.0, back), yaw + turned)
            }
            Act::Round { radius } => {
                let way = if self.own(3) < 0.5 { -1.0 } else { 1.0 };
                let a = way * BREAST_MPS / radius * t + TAU * own;
                let (s, c) = a.sin_cos();
                // Anticlockwise from above is to the left.
                let at = Vec3::new(radius * c, 0.0, -radius * s);
                (at, a + way * FRAC_PI_2)
            }
            Act::Tread | Act::Stand { .. } | Act::Float => {
                let lazy = |salt, period: f32| (TAU * (t / period + self.own(salt))).sin();
                let drift = Vec3::new(lazy(4, 31.0), 0.0, lazy(5, 23.0));
                let far = if matches!(self.act, Act::Stand { .. }) {
                    0.0
                } else {
                    0.25
                };
                (drift * far, 0.45 * lazy(6, 19.0))
            }
            Act::Dive { board, start } => board.path(t + start * board.round_s()),
            Act::Splash { .. } | Act::Sit { .. } | Act::Bask | Act::Watch => (Vec3::ZERO, 0.0),
        }
    }

    /// Where someone breaks the water who dives in after `from` and by `to` (s), about where they
    /// are at rest turned as they are.
    pub fn plunges(&self, from: f32, to: f32) -> Option<Vec3> {
        let Act::Dive { board, start } = self.act else {
            return None;
        };
        let round = |t: f32| ((t - board.splash_s()) / board.round_s() + start).floor();
        let turn = Quat::from_rotation_y(self.yaw);
        (round(to) > round(from)).then(|| self.at + turn * Vec3::X * board.splash_x())
    }

    /// How they hold themselves at `t` (s), as `who` of the [`Design`]s they are.
    pub fn pose(&self, who: Design, t: f32) -> Posed {
        self.hold(who.size(), t).posed(who)
    }

    fn hold(&self, size: f32, t: f32) -> Hold {
        // Everyone at their own moment.
        let own = t + 20.0 * self.own(7);
        match self.act {
            Act::Laps { .. } => crawl(own),
            Act::Round { .. } => breaststroke(own),
            Act::Tread => tread(own),
            Act::Stand { deep } => self.stand(deep / size, own),
            Act::Splash { deep } => throw(deep / size, own),
            Act::Float => float(own),
            Act::Sit { high } => self.sit(high / size, own),
            Act::Bask => self.bask(),
            Act::Watch => watch(own),
            // Where they are says what they do there.
            Act::Dive { board, start } => {
                board.hold(self.own(13), size, t + start * board.round_s())
            }
        }
    }

    /// Waist-deep, their hands on the water; some talk with theirs. In the shallows, or on the sand,
    /// their hands hang.
    fn stand(&self, deep: f32, t: f32) -> Hold {
        let slow = (TAU * t / 5.3).sin();
        let hips = Vec3::new(0.0, HIPS_M - deep - 0.004, 0.02 * slow);
        let wet = Vec3::new(0.27 + 0.03 * slow, 0.03, 0.36 - 0.05 * slow);
        let hang = hips + Vec3::new(0.09 + 0.02 * slow, -0.05, 0.29);
        let mut hands = both(wet.lerp(hang, ease(0.1, 0.45, hips.y)));
        let way = Vec3::new(-0.6, -0.5, 1.0);
        if self.own(8) < 0.4 {
            let talk = (TAU * t / 1.9).sin() * (0.6 + 0.4 * slow);
            hands[1] = hips + Vec3::new(0.32, 0.34 + 0.07 * talk, 0.2 + 0.05 * talk);
        }
        Hold {
            hips,
            turn: Quat::from_rotation_x(-0.03 * slow),
            hands,
            elbows: both(way),
            ankles: both(Vec3::new(0.0, SOLE_M - deep, 0.11)),
            ..Hold::default()
        }
    }

    /// On the edge, kicking their feet in the water.
    fn sit(&self, high: f32, t: f32) -> Hold {
        let hips = Vec3::new(-0.1, high + 0.1, 0.0);
        let a = TAU * t / (2.2 + 1.6 * self.own(9));
        let hands = if self.own(10) < 0.6 {
            Vec3::new(-0.16, high + 0.03, 0.28)
        } else {
            Vec3::new(0.14, high + 0.22, 0.09)
        };
        let kick = SIDES.map(|side| (a + side * FRAC_PI_2).sin());
        let ankle = |k: usize| {
            let out = 0.1 * kick[k];
            Vec3::new(0.31 + out, high - 0.33 + 0.3 * out, SIDES[k] * 0.1)
        };
        Hold {
            hips,
            turn: Quat::from_rotation_z(-0.06),
            hands: both(hands),
            elbows: both(Vec3::new(-0.8, -0.2, 0.6)),
            ankles: [ankle(0), ankle(1)],
            knees: [Vec3::new(1.0, 0.6, 0.0); 2],
            feet: kick.map(|k| Quat::from_rotation_z(-0.35 + 0.35 * k)),
            ..Hold::default()
        }
    }

    /// On their back, on their front or sitting up.
    fn bask(&self) -> Hold {
        let lying = Vec3::new(0.0, 0.125, 0.0);
        let up = Quat::from_rotation_z(FRAC_PI_2);
        let one = if self.own(11) < 0.5 { 0 } else { 1 };
        let mut hold = match (4.0 * self.own(12)) as u8 {
            0 => Hold {
                hands: both(Vec3::new(0.08, 0.06, 0.29)),
                elbows: both(Vec3::Z),
                ..Hold::default()
            },
            1 => Hold {
                // Behind their head.
                hands: both(Vec3::new(-0.66, 0.09, 0.09)),
                elbows: both(Vec3::new(0.0, 0.0, 1.0)),
                ..Hold::default()
            },
            2 => {
                let aside = if one == 0 { -1.25 } else { 1.25 };
                return Hold {
                    hips: lying,
                    turn: Quat::from_rotation_z(-FRAC_PI_2 + 0.03),
                    neck: Quat::from_rotation_y(aside),
                    hands: both(Vec3::new(0.76, 0.06, 0.14)),
                    elbows: both(Vec3::new(0.0, 0.0, 1.0)),
                    ankles: both(Vec3::new(-0.79, 0.075, 0.12)),
                    knees: [Vec3::NEG_Y; 2],
                    feet: [Quat::from_rotation_z(PI); 2],
                    ..Hold::default()
                };
            }
            _ => Hold {
                turn: Quat::from_rotation_z(0.42),
                neck: Quat::from_rotation_z(-0.3),
                hands: both(Vec3::new(-0.46, 0.05, 0.27)),
                elbows: both(Vec3::new(-1.0, 0.0, 0.4)),
                ..Hold::default()
            },
        };
        if hold.turn == Quat::IDENTITY {
            hold.turn = up;
        }
        hold.hips = lying;
        hold.ankles = both(Vec3::new(0.79, 0.07, 0.11));
        hold.feet = [up; 2];
        // One knee up.
        hold.ankles[one].x = 0.46;
        hold.feet[one] = Quat::IDENTITY;
        hold.knees = [Vec3::Y; 2];
        hold
    }
}

/// Front crawl: an arm over the water while the other pulls under it, and every other stroke a
/// breath to the right.
pub(super) fn crawl(t: f32) -> Hold {
    let c = TAU * t / CRAWL_S;
    let hips = Vec3::new(-0.25, -0.1, 0.0);
    let turn = Quat::from_rotation_x(0.36 * c.sin()) * Quat::from_rotation_z(-FRAC_PI_2 + 0.1);
    let breath = ((c - 1.5 * PI) / 2.0).cos().max(0.0).powi(3);
    let shoulders = both(Vec3::new(0.0, 0.84 * TRUNK_M, 0.16));
    let arm = |k: usize| {
        let (side, phase) = (SIDES[k], c + if k == 0 { PI } else { 0.0 });
        let (s, ahead) = phase.sin_cos();
        let (under, over) = (s.max(0.0), (-s).max(0.0));
        let y = 0.17 * over * over - 0.5 * under;
        let out = 0.24 * over * over - 0.06 * under;
        let from = hips + turn * shoulders[k];
        let hand = from + Vec3::new(0.55 * ahead, y, side * out);
        let high = ease(-0.3, 0.3, -s);
        let way = Vec3::new(0.0, 0.2, side).lerp(Vec3::new(0.0, 1.0, 0.3 * side), high);
        (hand, way)
    };
    let (left, right) = (arm(0), arm(1));
    let leg = |k: usize| {
        let kick = (3.0 * c + PI * k as f32).sin();
        hips + Vec3::new(-0.79, 0.02 + 0.09 * kick, 0.08 * SIDES[k])
    };
    let beat = (3.0 * c / TAU).fract();
    Hold {
        hips,
        turn,
        neck: Quat::from_rotation_y(-1.25 * breath) * Quat::from_rotation_z(0.4),
        hands: [left.0, right.0],
        elbows: [left.1, right.1],
        ankles: [leg(0), leg(1)],
        knees: [Vec3::NEG_Y; 2],
        feet: [Quat::from_rotation_z(PI + 0.15); 2],
        drops: (
            hips + Vec3::new(-0.9, 0.02 + 0.5 * beat * (1.0 - beat), 0.0),
            0.8 * (PI * beat).sin(),
        ),
    }
}

/// Breaststroke with the head up: the hands draw circles under the water, the legs a frog's kick.
fn breaststroke(t: f32) -> Hold {
    let a = TAU * t / BREAST_S;
    let (s, c) = a.sin_cos();
    let pitch = -FRAC_PI_2 + 0.45 + 0.06 * s;
    let hips = Vec3::new(-0.22, -0.31 + 0.015 * s, 0.0);
    let from = hips + Quat::from_rotation_z(pitch) * Vec3::Y * 0.84 * TRUNK_M;
    let hand = Vec3::new(
        0.33 + 0.17 * c,
        -0.05 - 0.06 * s,
        0.24 - 0.17 * (a - 0.6).cos(),
    );
    let ankle = Vec3::new(-0.61 - 0.17 * c, -0.06, 0.17 + 0.11 * (a + 2.4).sin());
    Hold {
        hips,
        turn: Quat::from_rotation_z(pitch),
        neck: Quat::from_rotation_z(-pitch - 0.1),
        hands: both(hand).map(|at| from + at),
        elbows: both(Vec3::new(-0.3, -0.8, 1.0)),
        ankles: both(ankle).map(|at| hips + at),
        knees: both(Vec3::new(0.2, -0.7, 1.0)),
        feet: [Quat::from_rotation_z(PI + 0.2); 2],
        ..Hold::default()
    }
}

/// Upright in deep water, the hands sweeping to and fro and the legs walking.
fn tread(t: f32) -> Hold {
    let a = TAU * t / 1.8;
    let s = a.sin();
    let hips = Vec3::new(0.0, -TRUNK_M - 0.03 + 0.015 * (2.0 * a).sin(), 0.0);
    let step = |k: usize| {
        let (sin, cos) = (a + PI * k as f32).sin_cos();
        hips + Vec3::new(0.05 + 0.2 * cos, -0.66 + 0.06 * sin, 0.12 * SIDES[k])
    };
    Hold {
        hips,
        turn: Quat::from_rotation_z(-0.08),
        hands: both(Vec3::new(0.3 + 0.06 * a.cos(), -0.14, 0.34 + 0.12 * s)),
        elbows: both(Vec3::new(-0.3, -1.0, 0.8)),
        ankles: [step(0), step(1)],
        feet: [Quat::from_rotation_z(-0.7); 2],
        ..Hold::default()
    }
}

/// Bent over the water, both hands sweep it up at someone ahead.
fn throw(deep: f32, t: f32) -> Hold {
    let beat = (t / THROW_S).fract();
    let push = 0.5 - 0.5 * (TAU * beat).cos();
    let hips = Vec3::new(-0.06, (HIPS_M - deep - 0.02).min(0.12), 0.0);
    let hand = Vec3::new(
        0.2 + 0.3 * push,
        -0.05 + 0.24 * push * push,
        0.27 - 0.1 * push,
    );
    // The water leaves the hands as they come up, and falls a second on.
    let gone = ((beat - 0.28) * THROW_S).max(0.0);
    let at = Vec3::new(0.5 + 1.7 * gone, 0.1 + 2.0 * gone - 4.9 * gone * gone, 0.0);
    let wet = ease(0.0, 0.12, gone) * ease(-0.12, 0.05, at.y);
    Hold {
        hips,
        turn: Quat::from_rotation_z(-0.3 - 0.1 * push),
        neck: Quat::from_rotation_z(0.25),
        hands: both(hand),
        elbows: both(Vec3::new(-0.6, -0.2, 1.0)),
        ankles: both(Vec3::new(-0.04, SOLE_M - deep, 0.15)),
        drops: (at, wet * (0.7 + 1.1 * gone)),
        ..Hold::default()
    }
}

/// On their back with their arms out, paddling a little.
fn float(t: f32) -> Hold {
    let slow = (TAU * t / 3.4).sin();
    let hips = Vec3::new(0.0, -0.085 + 0.012 * slow, 0.0);
    let kick = |k: usize| 0.035 * (TAU * t / 1.6 + PI * k as f32).sin();
    let ankle = |k: usize| hips + Vec3::new(0.785, -0.02 + kick(k), 0.13 * SIDES[k]);
    Hold {
        hips,
        turn: Quat::from_rotation_z(FRAC_PI_2 - 0.08),
        hands: both(Vec3::new(-0.3 + 0.1 * slow, -0.06, 0.66)),
        elbows: both(Vec3::new(0.6, -1.0, 0.0)),
        ankles: [ankle(0), ankle(1)],
        knees: [Vec3::Y; 2],
        feet: [Quat::from_rotation_z(1.2); 2],
        ..Hold::default()
    }
}

/// On a chair with their hands on their knees, looking from one end of the pool to the other.
fn watch(t: f32) -> Hold {
    let hips = Vec3::new(0.16, 0.1, 0.0);
    Hold {
        hips,
        turn: Quat::from_rotation_z(-0.08),
        neck: Quat::from_rotation_y(0.75 * (TAU * t / 11.0).sin()) * Quat::from_rotation_z(-0.12),
        hands: both(hips + Vec3::new(0.36, 0.1, 0.14)),
        elbows: both(Vec3::new(-0.4, -0.4, 1.0)),
        ankles: both(hips + Vec3::new(0.46, -0.38, 0.13)),
        knees: [Vec3::new(1.0, 1.0, 0.0); 2],
        ..Hold::default()
    }
}

impl Hold {
    fn posed(self, who: Design) -> Posed {
        let size = who.size();
        let trunk = Isometry3d::new(self.hips * size, self.turn);
        let torso = who.torso();
        let limb = |from: Vec3, to: Vec3, way: Vec3, long: f32, most: f32| {
            let to = from + (to * size - from).clamp_length_max(most * size);
            let limb = Elbow {
                shoulder: from,
                hand: to,
                way,
                long: long * size,
            };
            (BONES.map(|which| limb.place(which)), to)
        };
        let arm = |k: usize| {
            let from = trunk * torso.shoulder(SIDES[k]);
            limb(from, self.hands[k], self.elbows[k], ARM_M, ARM_MOST).0
        };
        let leg = |k: usize| {
            let from = trunk * (Vec3::Z * SIDES[k] * 0.088 * size);
            limb(from, self.ankles[k], self.knees[k], LEG_M, LEG_MOST)
        };
        let legs = [leg(0), leg(1)];
        Posed {
            trunk,
            neck: self.neck,
            arms: [arm(0), arm(1)],
            legs: legs.map(|l| l.0),
            feet: [0, 1].map(|k| Isometry3d::new(legs[k].1, self.feet[k])),
            drops: (self.drops.0 * size, self.drops.1),
        }
    }
}
