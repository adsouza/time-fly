//! How a player moves: from stroke to stroke they run to the ball, set their feet, swing through
//! it, and shuffle back behind the middle of the baseline, where they hop as the other strikes.
//!
//! The arms, the trunk and the racket go through a few set holds ([`Hold`]), timed so that the
//! strings are on the ball as it is struck. The feet are planted: each stays where it was put
//! until its next step ([`Steps`]), and a heel comes up when the leg would be too short.
//!
//! All in the player's own frame ([`super`]).

use std::f32::consts::PI;

use bevy_math::{Isometry3d, Mat3, Quat, Vec2, Vec3, Vec4};
use timefly_geom::people::Gaze;
use timefly_geom::people::figure::{ARM_M, BONES, Elbow, LEG_M};
use timefly_geom::people::gaze::{MOST_RIGHT, MOST_UP};

use super::kit::{Player, SWEET_M};
use super::rally::Shot;
use super::{BASELINE_M, facing};

/// How high (m) the hips of someone upright are, and their ankles, of the usual size.
const TALL_M: f32 = 0.88;
pub(super) const ANKLE_M: f32 = 0.07;
/// Half the way between the hips' joints.
const HIP_M: f32 = 0.088;
/// From the ankle ahead to the ball of the foot (m).
const TOE_M: f32 = 0.11;
/// How far (m) from the strings the middle of a ball on them is.
const ON_STRINGS_M: f32 = 0.04;
/// How far along the handle from one hand the other holds it (m), at the ready and with both.
const THROAT_M: f32 = 0.2;
const BOTH_M: f32 = 0.09;
/// Behind the baseline (m), where they wait.
const WAITS_M: f32 = 0.95;
/// How many steps a second they take, and how far (m) at most they get with one.
const PACE_HZ: f32 = 4.6;
const STRIDE_M: f32 = 0.42;

/// Where all that moves of a player is.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    /// The trunk, about the hips.
    pub trunk: Isometry3d,
    /// The head's turn on the trunk: it follows the ball.
    pub neck: Quat,
    /// Both halves of each arm and leg, left then right, and how much each is stretched.
    pub arms: [[(Isometry3d, f32); 2]; 2],
    pub legs: [[(Isometry3d, f32); 2]; 2],
    /// Each shoe, about its ankle.
    pub shoes: [Isometry3d; 2],
    /// The racket, about the hand that holds it: its handle along `x`, its strings across `z`.
    pub racket: Isometry3d,
}

/// A stroke, as it is swung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Swing {
    Forehand,
    /// With both hands.
    Backhand,
    /// With the racket hand alone.
    Slice,
}

/// How they hold themselves at a moment. Places are from the spot between their feet, for a right-
/// hander of the usual size.
#[derive(Clone, Copy, Debug)]
struct Hold {
    at: f32,
    /// The racket hand, and the other where it is free.
    hand: Vec3,
    free: Vec3,
    /// How much of the other hand is on the racket, and how far along it (m).
    grip: f32,
    along: f32,
    /// How the trunk is turned to the right and leans ahead (radians).
    turn: f32,
    lean: f32,
    /// How far (m) the knees let the hips down.
    drop: f32,
    /// How much of their weight has gone through onto the front foot.
    through: f32,
    racket: Quat,
}

const NUMBERS: usize = 12;

impl Hold {
    fn numbers(&self) -> [f32; NUMBERS] {
        let (h, f) = (self.hand, self.free);
        [
            h.x,
            h.y,
            h.z,
            f.x,
            f.y,
            f.z,
            self.grip,
            self.along,
            self.turn,
            self.lean,
            self.drop,
            self.through,
        ]
    }

    fn of(at: f32, n: [f32; NUMBERS], racket: Quat) -> Hold {
        Hold {
            at,
            hand: Vec3::new(n[0], n[1], n[2]),
            free: Vec3::new(n[3], n[4], n[5]),
            grip: n[6],
            along: n[7],
            turn: n[8],
            lean: n[9],
            drop: n[10],
            through: n[11],
            racket,
        }
    }

    /// The same for a left-hander.
    fn mirrored(self) -> Hold {
        let flip = Vec3::new(1.0, 1.0, -1.0);
        let q = self.racket;
        Hold {
            hand: self.hand * flip,
            free: self.free * flip,
            turn: -self.turn,
            racket: Quat::from_xyzw(-q.x, -q.y, q.z, q.w),
            ..self
        }
    }
}

/// A racket whose handle points along `long` and whose strings face `face` as nearly as they can.
fn racket(long: Vec3, face: Vec3) -> Quat {
    let x = long.normalize();
    let z = face.reject_from_normalized(x).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}

fn ready(at: f32) -> Hold {
    Hold {
        at,
        hand: Vec3::new(0.34, 0.98, 0.07),
        free: Vec3::new(0.42, 1.1, -0.06),
        grip: 1.0,
        along: THROAT_M,
        turn: 0.0,
        lean: 0.17,
        drop: 0.1,
        through: 0.0,
        racket: racket(Vec3::new(0.5, 0.72, -0.48), Vec3::new(0.5, 0.0, 0.85)),
    }
}

/// How far (m) the hips come down to swing at a ball `high` over the ground, for a player of
/// `size`: the lower it is, the lower they get.
fn gets_down(high: f32, size: f32) -> f32 {
    let shoulder = high / size + 0.33;
    (1.29 - shoulder).clamp(0.05, 0.3)
}

impl Swing {
    /// The holds of a stroke at a ball `high` (m, of the usual size) that is struck at time 0, by
    /// a right-hander; the hand's height is the ball's when the racket is level.
    fn holds(self, high: f32, drop: f32) -> [Hold; 5] {
        let v = Vec3::new;
        #[rustfmt::skip]
        let hold = |at, hand: Vec3, (long, face), (free, grip, along), turn, lean, drop, through| Hold {
            at, hand, free, grip, along, turn, lean, drop, through, racket: racket(long, face),
        };
        let low = high - 0.1;
        #[rustfmt::skip]
        let holds = match self {
            Swing::Forehand => [
                hold(-0.52, v(-0.12, 1.2, 0.42), (v(-0.35, 0.9, 0.25), v(0.35, 0.0, 0.94)),
                    (v(0.36, 1.12, 0.38), 0.0, THROAT_M), 1.25, 0.1, 0.11, 0.0),
                hold(-0.15, v(-0.28, low, 0.4), (v(-0.88, -0.25, 0.4), v(0.35, -0.35, 0.87)),
                    (v(0.42, 1.08, 0.12), 0.0, THROAT_M), 1.1, 0.13, drop + 0.02, 0.0),
                hold(0.0, v(0.3, high, 0.4), (v(0.2, -0.05, 0.97), Vec3::X),
                    (v(0.22, 1.12, -0.27), 0.0, THROAT_M), 0.3, 0.15, drop, 0.45),
                hold(0.1, v(0.5, high + 0.2, 0.1), (v(0.72, 0.42, 0.55), v(0.6, 0.0, -0.8)),
                    (v(0.2, 1.14, -0.32), 0.0, THROAT_M), -0.15, 0.13, 0.7 * drop, 0.8),
                hold(0.32, v(0.2, 1.42, -0.28), (v(-0.6, 0.1, -0.79), v(-0.75, -0.2, 0.6)),
                    (v(0.28, 1.28, -0.34), 0.0, THROAT_M), -0.6, 0.08, 0.05, 1.0),
            ],
            Swing::Backhand => [
                hold(-0.52, v(0.05, 1.05, -0.36), (v(-0.45, 0.65, -0.6), v(0.6, 0.0, -0.8)),
                    (v(0.05, 1.12, -0.42), 1.0, BOTH_M), -1.3, 0.1, 0.11, 0.0),
                hold(-0.15, v(0.08, low, -0.3), (v(-0.9, -0.2, -0.35), v(0.35, -0.2, -0.9)),
                    (v(0.05, 1.0, -0.4), 1.0, BOTH_M), -1.2, 0.14, drop + 0.02, 0.0),
                hold(0.0, v(0.29, high, -0.2), (v(0.12, -0.05, -0.99), Vec3::X),
                    (v(0.3, 1.0, -0.3), 1.0, BOTH_M), -0.8, 0.15, drop, 0.45),
                hold(0.1, v(0.4, high + 0.2, -0.04), (v(0.8, 0.4, -0.45), v(0.5, 0.0, 0.85)),
                    (v(0.45, 1.2, -0.1), 1.0, BOTH_M), -0.35, 0.13, 0.7 * drop, 0.8),
                hold(0.32, v(0.15, 1.38, 0.22), (v(-0.6, 0.15, 0.78), v(-0.78, -0.1, -0.6)),
                    (v(0.1, 1.4, 0.2), 1.0, BOTH_M), 0.45, 0.08, 0.05, 1.0),
            ],
            Swing::Slice => [
                hold(-0.52, v(0.05, 1.12, -0.36), (v(-0.4, 0.75, -0.5), v(0.6, 0.0, -0.8)),
                    (v(0.0, 1.2, -0.42), 1.0, THROAT_M), -1.35, 0.08, 0.11, 0.0),
                hold(-0.15, v(0.12, low, -0.32), (v(-0.85, 0.1, -0.5), v(0.4, 0.1, -0.9)),
                    (v(-0.1, 1.05, -0.4), 0.4, THROAT_M), -1.3, 0.13, drop + 0.02, 0.0),
                hold(0.0, v(0.4, high, -0.28), (v(0.1, 0.0, -0.99), Vec3::X),
                    (v(-0.25, 1.02, -0.36), 0.0, THROAT_M), -1.15, 0.15, drop, 0.45),
                hold(0.1, v(0.55, high + 0.24, -0.08), (v(0.7, 0.5, -0.5), v(0.5, 0.0, 0.85)),
                    (v(-0.36, 1.05, -0.4), 0.0, THROAT_M), -1.05, 0.12, 0.7 * drop, 0.8),
                hold(0.36, v(0.42, 1.5, 0.22), (v(0.1, 0.9, 0.42), v(-0.3, -0.4, 0.86)),
                    (v(-0.42, 1.08, -0.3), 0.0, THROAT_M), -0.8, 0.06, 0.05, 1.0),
            ],
        };
        holds
    }

    /// How the feet are turned to the right for it.
    fn stance(self) -> f32 {
        match self {
            Swing::Forehand => 0.8,
            Swing::Backhand => -0.95,
            Swing::Slice => -1.15,
        }
    }
}

/// How the feet stand: the spot between them, how they are turned to the right, and half the way
/// (m) from one to the other.
#[derive(Clone, Copy, Debug)]
struct Stance {
    at: Vec2,
    turn: f32,
    wide: f32,
}

/// To the right by `turn`.
fn turned(turn: f32) -> Quat {
    Quat::from_rotation_y(-turn)
}

impl Stance {
    /// Where the foot on `side` stands, -1 for the left.
    fn foot(&self, side: f32) -> Vec3 {
        Vec3::new(self.at.x, 0.0, self.at.y) + turned(self.turn) * Vec3::Z * side * self.wide
    }

    fn toward(&self, to: &Stance, share: f32) -> Stance {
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
struct Steps {
    from: Stance,
    to: Stance,
    start: f32,
    end: f32,
    count: usize,
    /// The side of the foot that goes first.
    first: f32,
}

/// Where a foot is: over its spot by `up`, turned to the right, and its toe down (radians).
#[derive(Clone, Copy, Debug)]
struct Foot {
    at: Vec3,
    turn: f32,
    toe: f32,
}

fn smooth(x: f32) -> f32 {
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
    fn new(from: Stance, to: Stance, start: f32, end: f32) -> Steps {
        // The last step brings the feet together, and gets them no further.
        let far = from.at.distance(to.at) / STRIDE_M + 1.0;
        let count = ((end - start) * PACE_HZ).max(far).round().max(2.0) as usize;
        let across = to.at.y - from.at.y;
        Steps {
            from,
            to,
            start,
            end,
            count,
            first: if across < 0.0 { -1.0 } else { 1.0 },
        }
    }

    fn share(&self, t: f32) -> f32 {
        ((t - self.start) / (self.end - self.start)).clamp(0.0, 1.0)
    }

    /// Where the spot between their feet has got to: at an even run between a start and a stop.
    fn stance(&self, t: f32) -> Stance {
        self.from.toward(&self.to, gets_going(self.share(t)))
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
        self.from.toward(&self.to, share)
    }

    fn foot(&self, side: f32, t: f32) -> Foot {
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
    fn bob(&self, t: f32) -> f32 {
        let far = self.from.at.distance(self.to.at) / (self.end - self.start);
        let s = (PI * self.share(t) * self.count as f32).sin();
        let low = (PI * self.share(t)).sin();
        (far / 3.0).min(1.0) * (0.045 * s * s - 0.07 * low)
    }
}

/// A player's whole round.
#[derive(Clone, Debug)]
pub struct Moves {
    /// 1 for a right-hander, -1 for a left-hander.
    hand: f32,
    size: f32,
    shoulders: [Vec3; 2],
    neck: Vec3,
    holds: Vec<Hold>,
    runs: Vec<Steps>,
    /// When the other strikes the ball: they hop.
    hops: Vec<f32>,
    period: f32,
}

impl Moves {
    /// How `who`, at an `end`, plays the strokes that are theirs of `shots`.
    pub(super) fn new(end: usize, who: &Player, shots: &[Shot], period: f32) -> Moves {
        let (hand, size) = (who.hand, who.size());
        let torso = who.torso();
        let mine: Vec<&Shot> = shots.iter().skip(end).step_by(2).collect();
        let mut holds = Vec::new();
        let mut stances = Vec::new();
        for shot in &mine {
            let ball = facing(end) * shot.spot;
            let swing = who.swing(shot.forehand);
            let (these, at) = strike(swing, ball, hand, size);
            holds.extend(these.map(|h| Hold {
                at: h.at + shot.at,
                ..h
            }));
            stances.push(Stance {
                at,
                turn: swing.stance() * hand,
                wide: 0.27 * size,
            });
        }
        let mut runs = Vec::new();
        let mut hops = Vec::new();
        for (k, shot) in mine.iter().enumerate() {
            let next = (k + 1) % mine.len();
            let round = if next == 0 { period } else { 0.0 };
            // The other's stroke, which this one's ends in, and their own next.
            let (other, again) = (shot.ends_at, mine[next].at + round);
            let to = stances[next];
            let waits = Stance {
                at: Vec2::new(
                    -BASELINE_M - WAITS_M,
                    0.22 * stances[k].at.y + 0.12 * to.at.y,
                ),
                turn: 0.0,
                wide: 0.23 * size,
            };
            let far = |a: &Stance, b: &Stance| a.at.distance(b.at);
            let start = shot.at + 0.33;
            let need = (far(&stances[k], &waits) / 2.4).max(0.5);
            runs.push(Steps::new(
                stances[k],
                waits,
                start,
                (start + need).min(other - 0.1),
            ));
            let (start, last) = (other + 0.13, again - 0.17);
            let need = (far(&waits, &to) / 2.6).max(0.6);
            runs.push(Steps::new(waits, to, start, (start + need).min(last)));
            hops.push(other);
            let ease = |h: Hold| if hand < 0.0 { h.mirrored() } else { h };
            holds.push(ease(ready(shot.at + 0.8)));
            holds.push(ease(ready(other + 0.12)));
        }
        // The strings have no front: each hold turns the side that is nearer.
        holds.sort_by(|a, b| a.at.total_cmp(&b.at));
        for k in 1..holds.len() {
            holds[k].racket = nearer(holds[k - 1].racket, holds[k].racket);
        }
        Moves {
            hand,
            size,
            shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side)),
            neck: torso.neck,
            holds,
            runs,
            hops,
            period,
        }
    }

    pub(super) fn neck(&self) -> Vec3 {
        self.neck
    }

    /// How they hold themselves at `t`.
    fn hold(&self, t: f32) -> Hold {
        let n = self.holds.len();
        // The first hold may be later than `t`: then it is in the last round's tail.
        let k = self.holds.partition_point(|h| h.at <= t);
        let of = |i: isize| {
            let round = i.div_euclid(n as isize) as f32;
            let h = self.holds[i.rem_euclid(n as isize) as usize];
            Hold {
                at: h.at + round * self.period,
                ..h
            }
        };
        // `t` may be before the first of this round or after the last.
        let mut i = k as isize - 1;
        while of(i).at > t {
            i -= 1;
        }
        while of(i + 1).at <= t {
            i += 1;
        }
        let four = [i - 1, i, i + 1, i + 2].map(of);
        let times = four.map(|h| h.at);
        let numbers = four.map(|h| h.numbers());
        let mixed = std::array::from_fn(|j| eased(times, numbers.map(|n| n[j]), t));
        let turns = four.map(|h| Vec4::from(h.racket));
        // The wrap may turn it to its other side; any two in a row lie on the same half.
        let mut turns = turns;
        for j in [0, 2, 3] {
            if turns[j].dot(turns[1]) < 0.0 {
                turns[j] = -turns[j];
            }
        }
        let turn = Vec4::from_array(std::array::from_fn(|j| {
            eased(times, turns.map(|q| q[j]), t)
        }));
        Hold::of(t, mixed, Quat::from_vec4(turn.normalize()))
    }

    /// The run they are in or have last made, and the time in its round.
    fn run(&self, t: f32) -> (&Steps, f32) {
        let t = if t < self.runs[0].start {
            t + self.period
        } else {
            t
        };
        let k = self.runs.partition_point(|r| r.start <= t).max(1) - 1;
        (&self.runs[k], t)
    }

    /// How high (m) they are in the hop they make as the other strikes, 0 on the ground.
    fn hop(&self, t: f32) -> f32 {
        let hop = |at: &f32| {
            let since = (t - at + 0.5 * self.period).rem_euclid(self.period) - 0.5 * self.period;
            let along = (since + 0.09) / 0.2;
            if (0.0..1.0).contains(&along) {
                4.0 * along * (1.0 - along)
            } else {
                0.0
            }
        };
        self.hops.iter().map(hop).fold(0.0, f32::max)
    }

    /// How they are at `t` within the round, with the ball at `ball`.
    pub(super) fn at(&self, t: f32, ball: Vec3) -> Posed {
        let size = self.size;
        let h = self.hold(t);
        let (run, since) = self.run(t);
        let stance = run.stance(since);
        let hop = self.hop(t);
        let spot = Vec3::new(stance.at.x, 0.0, stance.at.y);
        // Onto the front foot as they swing through.
        let front = stance.foot(-stance.turn.signum()) - spot;
        let front = front * (stance.turn.abs() / 0.6).min(1.0);
        let hips = spot
            + front * (0.35 * h.through - 0.1)
            + Vec3::Y * ((TALL_M - h.drop) * size + run.bob(since) + 0.07 * hop);
        let trunk = Isometry3d::new(hips, turned(h.turn) * Quat::from_rotation_z(-h.lean));
        let racket = h.racket;
        let long = racket * Vec3::X;
        let grown = |p: Vec3| spot + p * size + Vec3::Y * 0.05 * hop;
        // The shoulders' own places, from hips at the origin.
        let shoulder = |side: usize| trunk * self.shoulders[side];
        let within = |side: usize, to: Vec3, most: f32| {
            let from = shoulder(side);
            from + (to - from).clamp_length_max(most * ARM_M * size)
        };
        let main = usize::from(self.hand > 0.0);
        let held = within(main, grown(h.hand), 1.02);
        let other = grown(h.free).lerp(held + long * h.along, h.grip);
        // On its way from one side to the other that hand goes round in front of its shoulder.
        let near = shoulder(1 - main).distance(other) / (0.24 * size);
        let other = other + trunk.rotation * Vec3::X * 0.3 * size * (-near * near).exp();
        let mut hands = [Vec3::ZERO; 2];
        hands[main] = held;
        hands[1 - main] = within(1 - main, other, 1.03);
        let arms = [0, 1].map(|side| {
            let out = [-1.0, 1.0][side];
            let arm = Elbow::on(trunk, self.shoulders[side], out, hands[side], size);
            BONES.map(|bone| arm.place(bone))
        });
        let back = usize::from(stance.turn > 0.0);
        let mut legs = [[(Isometry3d::IDENTITY, 1.0); 2]; 2];
        let mut shoes = [Isometry3d::IDENTITY; 2];
        for side in [0, 1] {
            let out = [-1.0, 1.0][side];
            let foot = run.foot(out, since);
            let hip = trunk * (Vec3::Z * out * HIP_M * size);
            let mut foot = Foot {
                at: foot.at + Vec3::Y * 0.05 * hop,
                ..foot
            };
            foot.toe += 0.3 * hop;
            if side == back {
                // They come up on the toes of the foot behind.
                foot.toe = foot.toe.max(0.95 * h.through);
            }
            let shoe = foot.shoe(hip, size);
            let ankle = Vec3::from(shoe.translation);
            let knees = turned(0.5 * h.turn + 0.5 * foot.turn + 0.18 * out) * Vec3::X;
            let leg = Elbow::knee(hip, ankle, knees, size);
            legs[side] = BONES.map(|bone| leg.place(bone));
            shoes[side] = shoe;
        }
        Posed {
            trunk,
            neck: self.watch(trunk, ball),
            arms,
            legs,
            shoes,
            racket: Isometry3d::new(held, racket),
        }
    }

    /// The head's turn on the `trunk` toward the `ball`.
    fn watch(&self, trunk: Isometry3d, ball: Vec3) -> Quat {
        let eyes = trunk * self.neck + Vec3::Y * 0.2;
        let to = trunk.rotation.inverse() * (ball - eyes);
        let gaze = Gaze {
            right: to.z.atan2(to.x).clamp(-MOST_RIGHT, MOST_RIGHT),
            up: to
                .y
                .atan2(Vec2::new(to.x, to.z).length())
                .clamp(MOST_UP[0], MOST_UP[1]),
        };
        gaze.turn()
    }

    /// Where the middle of the strings is, `racket` as it is held.
    #[cfg(test)]
    pub(super) fn strings(racket: Isometry3d) -> (Vec3, Vec3) {
        (racket * (Vec3::X * SWEET_M), racket.rotation * Vec3::Z)
    }
}

impl Foot {
    /// Where its shoe is, for a leg from the `hip`: its heel up as far as the leg needs.
    fn shoe(&self, hip: Vec3, size: f32) -> Isometry3d {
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

/// The holds of a stroke at a `ball` struck at time 0, and the spot between the feet for it.
fn strike(swing: Swing, ball: Vec3, hand: f32, size: f32) -> ([Hold; 5], Vec2) {
    let mirror = |h: Hold| if hand < 0.0 { h.mirrored() } else { h };
    let drop = gets_down(ball.y, size);
    // The hand is where the ball is, but for the racket between them.
    let level = mirror(swing.holds(1.0, drop)[2]);
    let face = level.racket * Vec3::Z;
    let off = level.racket * (Vec3::X * SWEET_M) + face * ON_STRINGS_M * face.x.signum();
    let high = (ball.y - off.y) / size;
    let holds = swing.holds(high, drop).map(mirror);
    let spot = ball - off - holds[2].hand * size;
    (holds, Vec2::new(spot.x, spot.z))
}

/// The turn `to`, or the same with the racket's other side up: whichever is less far from `from`.
fn nearer(from: Quat, to: Quat) -> Quat {
    let over = to * Quat::from_xyzw(1.0, 0.0, 0.0, 0.0);
    if from.dot(to).abs() >= from.dot(over).abs() {
        to
    } else {
        over
    }
}

/// A smooth way through four `values` at their `times`, between the middle two: it never goes past
/// them (Fritsch and Carlson's cubic).
fn eased(times: [f32; 4], values: [f32; 4], t: f32) -> f32 {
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

impl Player {
    fn swing(&self, forehand: bool) -> Swing {
        match (forehand, self.both_hands) {
            (true, _) => Swing::Forehand,
            (false, true) => Swing::Backhand,
            (false, false) => Swing::Slice,
        }
    }
}
