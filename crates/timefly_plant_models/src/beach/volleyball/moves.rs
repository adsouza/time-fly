//! How each of the four players runs, waits, crouches, bumps, sets, and jumps to spike.
//!
//! All math lives in the team's own frame (`facing(player / 2)`): players stand on `-x` facing
//! `+x`, with left at `-z` and right at `+z`. Feet and contact targets follow the local sand slope.

use std::f32::consts::PI;

use bevy_math::{Isometry3d, Quat, Vec2, Vec3};
use timefly_people::motion::{self, Build, Stance, Steps, TALL_M, eased_all, turned};
use timefly_people::roll;

use super::rally::{Shot, TouchKind};
use super::{BALL_M, facing};

/// A player's hold at a moment, with hand positions relative to `(stance.at.x, ground_y, stance.at.y)`
/// for a body of the usual size.
#[derive(Clone, Copy, Debug)]
struct Hold {
    at: f32,
    hands: [Vec3; 2],
    turn: f32,
    lean: f32,
    drop: f32,
    through: f32,
}

const NUMBERS: usize = 10;

impl Hold {
    fn numbers(&self) -> [f32; NUMBERS] {
        let [l, r] = self.hands;
        [
            l.x,
            l.y,
            l.z,
            r.x,
            r.y,
            r.z,
            self.turn,
            self.lean,
            self.drop,
            self.through,
        ]
    }

    fn of(at: f32, n: [f32; NUMBERS]) -> Self {
        Self {
            at,
            hands: [Vec3::new(n[0], n[1], n[2]), Vec3::new(n[3], n[4], n[5])],
            turn: n[6],
            lean: n[7],
            drop: n[8],
            through: n[9],
        }
    }
}

/// A smooth vertical jump centered at `at` with half-duration `half_s` and apex `height` (m).
#[derive(Clone, Copy, Debug)]
struct Jump {
    at: f32,
    half_s: f32,
    height: f32,
}

impl Jump {
    /// Returns `(lift_m, airborne_0_to_1)` for loop time `t` within `period`.
    fn eval(&self, t: f32, period: f32) -> (f32, f32) {
        let since = (t - self.at + 0.5 * period).rem_euclid(period) - 0.5 * period;
        let s = (since + self.half_s) / (2.0 * self.half_s);
        if (0.0..1.0).contains(&s) {
            let curve = (PI * s).sin();
            let lift = curve * curve;
            (self.height * lift, lift)
        } else {
            (0.0, 0.0)
        }
    }
}

/// Athletic ready stance between touches.
fn ready(at: f32) -> Hold {
    Hold {
        at,
        hands: [Vec3::new(0.28, 0.94, -0.22), Vec3::new(0.28, 0.94, 0.22)],
        turn: 0.0,
        lean: 0.18,
        drop: 0.14,
        through: 0.0,
    }
}

/// One player's entire periodic choreography.
#[derive(Clone, Debug)]
pub struct Moves {
    build: Build,
    own_slope: Vec2,
    holds: Vec<Hold>,
    runs: Vec<Steps>,
    jumps: Vec<Jump>,
    period: f32,
}

impl Moves {
    pub(super) fn new(
        player: usize,
        build: Build,
        seed: u64,
        slope: Vec2,
        shots: &[Shot],
        period: f32,
    ) -> Self {
        let end = player / 2;
        let slot = player % 2;
        let size = build.size;
        let hand = if roll(seed, 41) < 0.15 { -1.0 } else { 1.0 };
        let slope3 = facing(end) * Vec3::new(slope.x, 0.0, slope.y);
        let own_slope = Vec2::new(slope3.x, slope3.z);
        let mine: Vec<&Shot> = shots.iter().filter(|s| s.player == player).collect();
        let home_z = if slot == 0 { -1.9 } else { 1.9 };
        let home = Vec2::new(-4.7, home_z);

        let mut holds = Vec::new();
        let mut stances = Vec::with_capacity(mine.len());
        let mut jumps = Vec::new();

        for shot in &mine {
            let ball_own = facing(end) * shot.spot;
            let ground_y = own_slope.dot(Vec2::new(ball_own.x, ball_own.z));
            let ball_above = Vec3::new(ball_own.x, ball_own.y - ground_y, ball_own.z);
            let (these, stance_at, turn, jump) = strike(shot.kind, ball_above, hand, size);
            holds.extend(these.into_iter().map(|h| Hold {
                at: h.at + shot.at,
                ..h
            }));
            if let Some(j) = jump {
                jumps.push(Jump {
                    at: j.at + shot.at,
                    ..j
                });
            }
            stances.push(Stance {
                at: stance_at,
                turn,
                wide: 0.27 * size,
            });
        }

        let mut runs = Vec::new();
        if mine.len() == 1 {
            runs.push(Steps::new(stances[0], stances[0], 0.0, 0.5));
        } else {
            for (k, shot) in mine.iter().enumerate() {
                let next = (k + 1) % mine.len();
                let wrap = if next == 0 { period } else { 0.0 };
                let after = shot.at + 0.42;
                let before = mine[next].at + wrap - 0.42;
                let gap = mine[next].at + wrap - shot.at;
                if gap < 2.8 {
                    let start = after.min(before - 0.35);
                    let end_t = before.max(start + 0.35);
                    runs.push(Steps::new(stances[k], stances[next], start, end_t));
                } else {
                    let waits = Stance {
                        at: home.lerp(0.5 * (stances[k].at + stances[next].at), 0.16),
                        turn: 0.0,
                        wide: 0.25 * size,
                    };
                    let d1 = stances[k].at.distance(waits.at);
                    let d2 = waits.at.distance(stances[next].at);
                    let mid_start = (after + (d1 / 2.6).max(0.55)).min(before - 0.8);
                    runs.push(Steps::new(stances[k], waits, after, mid_start));
                    let go_start = (before - (d2 / 2.8).max(0.6)).max(mid_start + 0.18);
                    runs.push(Steps::new(waits, stances[next], go_start, before));
                    holds.push(ready(mid_start + 0.05));
                    if go_start > mid_start + 0.25 {
                        holds.push(ready(go_start - 0.05));
                    }
                }
            }
        }

        holds.sort_by(|a, b| a.at.total_cmp(&b.at));
        runs.sort_by(|a, b| a.start.total_cmp(&b.start));

        Self {
            build,
            own_slope,
            holds,
            runs,
            jumps,
            period,
        }
    }

    fn hold(&self, t: f32) -> Hold {
        let n = self.holds.len();
        let k = self.holds.partition_point(|h| h.at <= t);
        let of = |i: isize| {
            let round = i.div_euclid(n as isize) as f32;
            let h = self.holds[i.rem_euclid(n as isize) as usize];
            Hold {
                at: h.at + round * self.period,
                ..h
            }
        };
        let mut i = k as isize - 1;
        while of(i).at > t {
            i -= 1;
        }
        while of(i + 1).at <= t {
            i += 1;
        }
        let four = [i - 1, i, i + 1, i + 2].map(of);
        let times = four.map(|h| h.at);
        let values = four.map(|h| h.numbers());
        Hold::of(t, eased_all(times, values, t))
    }

    fn run(&self, t: f32) -> (&Steps, f32) {
        let t = if t < self.runs[0].start {
            t + self.period
        } else {
            t
        };
        let k = self.runs.partition_point(|r| r.start <= t).max(1) - 1;
        (&self.runs[k], t)
    }

    fn jump(&self, t: f32) -> (f32, f32) {
        let mut best = (0.0_f32, 0.0_f32);
        for j in &self.jumps {
            let cur = j.eval(t, self.period);
            if cur.0 > best.0 {
                best = cur;
            }
        }
        best
    }

    /// How the player is posed at `t` within `[0, period)`, looking toward `ball` (team frame).
    pub(super) fn at(&self, t: f32, ball: Vec3) -> motion::Posed {
        let size = self.build.size;
        let h = self.hold(t);
        let (run, since) = self.run(t);
        let stance = run.stance(since);
        let (jump_y, air) = self.jump(t);
        let ground_y = self.own_slope.dot(stance.at);
        let spot = Vec3::new(stance.at.x, ground_y + jump_y, stance.at.y);

        let front = stance.foot(1.0) - Vec3::new(stance.at.x, 0.0, stance.at.y);
        let bob = run.bob(since) * (1.0 - air);
        let hips = spot + front * (0.2 * h.through) + Vec3::Y * ((TALL_M - h.drop) * size + bob);
        let trunk = Isometry3d::new(hips, turned(h.turn) * Quat::from_rotation_z(-h.lean));

        let hands = [0, 1].map(|side| {
            let target = spot + h.hands[side] * size;
            self.build.within(trunk, side, target, 1.02)
        });

        let feet = [0, 1].map(|side| {
            let mut foot = run.foot([-1.0, 1.0][side], since);
            let foot_ground = self.own_slope.dot(Vec2::new(foot.at.x, foot.at.z));
            // Keep ankles slightly tucked during a jump and grounded on the sand otherwise.
            let lift = if air > 0.0 {
                jump_y - 0.05 * air * size
            } else {
                0.0
            };
            foot.at.y += foot_ground + lift;
            foot.toe = foot.toe.max(0.55 * air);
            foot
        });
        let knees = [0, 1].map(|side| {
            let out = 0.16 * [-1.0, 1.0][side];
            turned(0.5 * h.turn + 0.5 * feet[side].turn + out) * Vec3::X
        });

        self.build.posed(trunk, hands, feet, knees, ball)
    }
}

/// Computes hold keyframes, ground stance position, stance yaw and optional jump for one contact.
fn strike(
    kind: TouchKind,
    ball_above: Vec3,
    hand: f32,
    size: f32,
) -> (Vec<Hold>, Vec2, f32, Option<Jump>) {
    let v = Vec3::new;
    match kind {
        TouchKind::Bump => {
            let drop = (0.22 + (1.02 - ball_above.y / size) * 0.25).clamp(0.16, 0.30);
            let contact_y = ((ball_above.y - BALL_M) / size).clamp(0.65, 1.15);
            let behind = 0.40 * size;
            let holds = vec![
                Hold {
                    at: -0.35,
                    hands: [v(0.24, 0.80, -0.18), v(0.24, 0.80, 0.18)],
                    turn: 0.0,
                    lean: 0.28,
                    drop: drop + 0.04,
                    through: 0.0,
                },
                Hold {
                    at: -0.10,
                    hands: [
                        v(0.32, contact_y - 0.12, -0.05),
                        v(0.32, contact_y - 0.12, 0.05),
                    ],
                    turn: 0.0,
                    lean: 0.34,
                    drop: drop + 0.02,
                    through: 0.0,
                },
                Hold {
                    at: 0.0,
                    hands: [v(0.38, contact_y, -0.035), v(0.38, contact_y, 0.035)],
                    turn: 0.0,
                    lean: 0.34,
                    drop,
                    through: 0.35,
                },
                Hold {
                    at: 0.16,
                    hands: [
                        v(0.42, contact_y + 0.18, -0.04),
                        v(0.42, contact_y + 0.18, 0.04),
                    ],
                    turn: 0.0,
                    lean: 0.24,
                    drop: (drop - 0.06).max(0.08),
                    through: 0.7,
                },
                Hold {
                    at: 0.40,
                    hands: [v(0.28, 0.96, -0.20), v(0.28, 0.96, 0.20)],
                    turn: 0.0,
                    lean: 0.18,
                    drop: 0.14,
                    through: 0.0,
                },
            ];
            let stance_at = Vec2::new(ball_above.x - behind, ball_above.z);
            (holds, stance_at, 0.0, None)
        }
        TouchKind::Set => {
            let jump_h = (ball_above.y - 1.56 * size).clamp(0.0, 0.32);
            let local_y = ((ball_above.y - jump_h - 0.05) / size).clamp(1.36, 1.66);
            let behind = 0.14 * size;
            let holds = vec![
                Hold {
                    at: -0.32,
                    hands: [v(0.18, 1.32, -0.18), v(0.18, 1.32, 0.18)],
                    turn: 0.0,
                    lean: 0.08,
                    drop: 0.18,
                    through: 0.0,
                },
                Hold {
                    at: -0.10,
                    hands: [
                        v(0.16, local_y - 0.10, -0.14),
                        v(0.16, local_y - 0.10, 0.14),
                    ],
                    turn: 0.0,
                    lean: 0.02,
                    drop: 0.10,
                    through: 0.0,
                },
                Hold {
                    at: 0.0,
                    hands: [v(0.18, local_y, -0.11), v(0.18, local_y, 0.11)],
                    turn: 0.0,
                    lean: -0.02,
                    drop: 0.06,
                    through: 0.2,
                },
                Hold {
                    at: 0.16,
                    hands: [
                        v(0.22, local_y + 0.14, -0.14),
                        v(0.22, local_y + 0.14, 0.14),
                    ],
                    turn: 0.0,
                    lean: 0.04,
                    drop: 0.06,
                    through: 0.4,
                },
                Hold {
                    at: 0.38,
                    hands: [v(0.26, 1.02, -0.22), v(0.26, 1.02, 0.22)],
                    turn: 0.0,
                    lean: 0.16,
                    drop: 0.14,
                    through: 0.0,
                },
            ];
            let jump = (jump_h > 0.01).then_some(Jump {
                at: 0.0,
                half_s: 0.24,
                height: jump_h,
            });
            let stance_at = Vec2::new(ball_above.x - behind, ball_above.z);
            (holds, stance_at, 0.0, jump)
        }
        TouchKind::Spike => {
            let jump_h = (ball_above.y - 1.68 * size).clamp(0.30, 0.62);
            let hit_y = ((ball_above.y - jump_h) / size).clamp(1.52, 1.82);
            let s = hand;
            let pair = |dom: Vec3, off: Vec3| {
                if s > 0.0 { [off, dom] } else { [dom, off] }
            };
            let behind = 0.16 * size;
            let holds = vec![
                Hold {
                    at: -0.46,
                    hands: pair(v(0.14, 0.76, 0.26 * s), v(0.18, 0.80, -0.26 * s)),
                    turn: 0.25 * s,
                    lean: 0.30,
                    drop: 0.26,
                    through: 0.0,
                },
                Hold {
                    at: -0.26,
                    hands: pair(v(0.06, 1.48, 0.28 * s), v(0.28, 1.40, -0.20 * s)),
                    turn: 0.32 * s,
                    lean: -0.04,
                    drop: 0.06,
                    through: 0.0,
                },
                Hold {
                    at: 0.0,
                    hands: pair(
                        v(0.16 - BALL_M / size, hit_y, 0.17 * s),
                        v(0.20, 1.08, -0.24 * s),
                    ),
                    turn: 0.08 * s,
                    lean: 0.10,
                    drop: 0.04,
                    through: 0.4,
                },
                Hold {
                    at: 0.24,
                    hands: pair(v(0.30, 1.24, 0.14 * s), v(0.18, 0.96, -0.26 * s)),
                    turn: -0.10 * s,
                    lean: 0.24,
                    drop: 0.08,
                    through: 0.5,
                },
                Hold {
                    at: 0.40,
                    hands: pair(v(0.26, 0.92, 0.22 * s), v(0.26, 0.92, -0.22 * s)),
                    turn: 0.0,
                    lean: 0.28,
                    drop: 0.24,
                    through: 0.0,
                },
                Hold {
                    at: 0.60,
                    hands: [v(0.28, 0.94, -0.22), v(0.28, 0.94, 0.22)],
                    turn: 0.0,
                    lean: 0.18,
                    drop: 0.14,
                    through: 0.0,
                },
            ];
            let jump = Jump {
                at: 0.0,
                half_s: 0.30,
                height: jump_h,
            };
            let stance_at = Vec2::new(ball_above.x - behind, ball_above.z - 0.17 * hand * size);
            (holds, stance_at, 0.18 * s, Some(jump))
        }
    }
}
