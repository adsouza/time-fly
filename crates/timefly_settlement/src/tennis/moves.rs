//! How a player moves: from stroke to stroke they run to the ball, set their feet, swing through
//! it, and shuffle back behind the middle of the baseline, where they hop as the other strikes.
//!
//! The arms, the trunk and the racket go through a few set holds ([`Hold`]), timed so that the
//! strings are on the ball as it is struck. The feet are planted: each stays where it was put
//! until its next step ([`Steps`]), and a heel comes up when the leg would be too short.
//!
//! All in the player's own frame ([`super`]).

use bevy_math::{Isometry3d, Mat3, Quat, Vec2, Vec3, Vec4};
use timefly_geom::people::motion::{
    self, Build, Foot, Stance, Steps, TALL_M, eased, eased_all, turned,
};

use super::kit::{Player, SWEET_M};
use super::rally::Shot;
use super::{BASELINE_M, facing};

/// How far (m) from the strings the middle of a ball on them is.
const ON_STRINGS_M: f32 = 0.04;
/// How far along the handle from one hand the other holds it (m), at the ready and with both.
const THROAT_M: f32 = 0.2;
const BOTH_M: f32 = 0.09;
/// Behind the baseline (m), where they wait.
const WAITS_M: f32 = 0.95;
/// Where all that moves of a player is.
#[derive(Clone, Copy, Debug)]
pub struct Posed {
    pub body: motion::Posed,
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

/// A player's whole round.
#[derive(Clone, Debug)]
pub struct Moves {
    /// 1 for a right-hander, -1 for a left-hander.
    hand: f32,
    build: Build,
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
            build: Build {
                size,
                shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side)),
                neck: torso.neck,
            },
            holds,
            runs,
            hops,
            period,
        }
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
        let mixed = eased_all(times, numbers, t);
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
        let size = self.build.size;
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
        let within = |side, to, most| self.build.within(trunk, side, to, most);
        let main = usize::from(self.hand > 0.0);
        let held = within(main, grown(h.hand), 1.02);
        let other = grown(h.free).lerp(held + long * h.along, h.grip);
        // On its way from one side to the other that hand goes round in front of its shoulder.
        let shoulder = trunk * self.build.shoulders[1 - main];
        let near = shoulder.distance(other) / (0.24 * size);
        let other = other + trunk.rotation * Vec3::X * 0.3 * size * (-near * near).exp();
        let mut hands = [Vec3::ZERO; 2];
        hands[main] = held;
        hands[1 - main] = within(1 - main, other, 1.03);
        let back = usize::from(stance.turn > 0.0);
        let feet = [0, 1].map(|side| {
            let foot = run.foot([-1.0, 1.0][side], since);
            let mut foot = Foot {
                at: foot.at + Vec3::Y * 0.05 * hop,
                ..foot
            };
            foot.toe += 0.3 * hop;
            if side == back {
                // They come up on the toes of the foot behind.
                foot.toe = foot.toe.max(0.95 * h.through);
            }
            foot
        });
        let knees = [0, 1].map(|side| {
            let out = 0.18 * [-1.0, 1.0][side];
            turned(0.5 * h.turn + 0.5 * feet[side].turn + out) * Vec3::X
        });
        Posed {
            body: self.build.posed(trunk, hands, feet, knees, ball),
            racket: Isometry3d::new(held, racket),
        }
    }

    /// Where the middle of the strings is, `racket` as it is held.
    #[cfg(test)]
    pub(super) fn strings(racket: Isometry3d) -> (Vec3, Vec3) {
        (racket * (Vec3::X * SWEET_M), racket.rotation * Vec3::Z)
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

impl Player {
    fn swing(&self, forehand: bool) -> Swing {
        match (forehand, self.both_hands) {
            (true, _) => Swing::Forehand,
            (false, true) => Swing::Backhand,
            (false, false) => Swing::Slice,
        }
    }
}
