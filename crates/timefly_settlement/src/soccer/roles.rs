//! What the goalkeeper, the kicker and each defender in the wall do through a penalty-kick round.

use std::f32::consts::PI;

use bevy_math::{Vec2, Vec3};
use timefly_people::roll;

use super::kit::BALL_M;
use super::script::{Hold, Script, Writer};
use super::{Kick, Who};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const EASY: Hold = Hold {
    at: 0.0,
    main: v(0.10, 0.78, 0.27),
    other: v(0.12, 0.78, -0.27),
    turn: 0.0,
    lean: 0.04,
    tilt: 0.0,
    drop: 0.02,
    ahead: 0.0,
    lift: 0.0,
    knees: 0.04,
    heels: 0.0,
};

const KNEES: Hold = Hold {
    main: v(0.27, 0.52, 0.17),
    other: v(0.27, 0.52, -0.17),
    lean: 0.72,
    drop: 0.17,
    ahead: -0.12,
    knees: 0.10,
    ..EASY
};

const WALL_READY: Hold = Hold {
    main: v(0.22, 0.78, 0.055),
    other: v(0.22, 0.78, -0.055),
    lean: 0.08,
    drop: 0.05,
    knees: 0.06,
    ..EASY
};

const WALL_CROUCH: Hold = Hold {
    main: v(0.24, 0.72, 0.055),
    other: v(0.24, 0.72, -0.055),
    lean: 0.22,
    drop: 0.16,
    knees: 0.14,
    ..EASY
};

const GK_READY: Hold = Hold {
    main: v(0.34, 0.88, 0.26),
    other: v(0.34, 0.88, -0.26),
    lean: 0.20,
    drop: 0.14,
    knees: 0.18,
    ..EASY
};

fn between(seed: u64, salt: u64, [a, b]: [f32; 2]) -> f32 {
    a + (b - a) * roll(seed, salt)
}

/// The kicker: runs in from `runup_m` behind the penalty spot, plants beside the ball, strikes it,
/// walks to catch the keeper's return toss, sets the ball back on the spot, and backpedals.
pub(super) fn kicker(who: &Who, spot_x: f32, runup_m: f32, kicks: &[Kick], period: f32) -> Script {
    let size = who.size();
    let hand = who.hand;
    let runup = Vec2::new(spot_x + runup_m, 0.45 * hand * size);
    let plant_spot = Vec2::new(spot_x + 0.28 * size, 0.0);
    let recv_spot = Vec2::new(spot_x + 0.42 * size, 0.0);
    let ball_w = BALL_M / size;
    let mut w = Writer::new(who.build(), hand, runup, PI, 0.18);
    let set_ball = Hold {
        main: v(0.42, (BALL_M + 0.02) / size, ball_w),
        other: v(0.42, (BALL_M + 0.02) / size, -ball_w),
        lean: 1.12,
        drop: 0.49,
        ahead: -0.04,
        knees: 0.38,
        heels: 0.40,
        ..EASY
    };
    for (i, k) in kicks.iter().enumerate() {
        let t = k.kick;
        let next = k.next(kicks, i, period);
        w.run([t - 1.30, t - 0.34], (plant_spot, PI), 0.18);
        w.step(
            [t - 0.24, t + 0.44],
            0.45,
            0.20,
            &[
                (0, [t - 0.34, t - 0.16], v(0.28, 0.0, -0.26), -0.08, None),
                (0, [t + 0.32, t + 0.54], v(0.35, 0.0, -0.20), 0.0, None),
                (
                    1,
                    [t - 0.32, t - 0.16],
                    v(-0.34, 0.28, 0.14),
                    0.0,
                    Some(v(-0.14, 0.14, 0.14)),
                ),
                (
                    1,
                    [t - 0.16, t + 0.16],
                    v(0.54, 0.34, -0.08),
                    0.0,
                    Some(v(0.14, 0.09, 0.0)),
                ),
                (1, [t + 0.16, t + 0.44], v(0.45, 0.0, 0.20), 0.0, None),
            ],
        );
        w.walk([t + 0.70, k.back - 0.55], (recv_spot, PI), 0.20);
        w.walk([k.set + 0.45, next - 2.0], (runup, PI), 0.18);
        let holds = [
            EASY.later(t - 1.50),
            Hold {
                lean: 0.24,
                drop: 0.06,
                ..EASY.later(t - 1.00)
            },
            Hold {
                main: v(0.08, 0.96, 0.42),
                other: v(0.28, 0.98, -0.34),
                turn: 0.24,
                lean: 0.14,
                tilt: -0.18,
                drop: 0.10,
                ..EASY.later(t - 0.24)
            },
            Hold {
                main: v(0.26, 1.00, 0.36),
                other: v(0.22, 1.06, -0.44),
                turn: -0.30,
                lean: 0.10,
                tilt: -0.22,
                drop: 0.12,
                ..EASY.later(t)
            },
            Hold {
                main: v(0.34, 1.04, 0.24),
                other: v(0.14, 1.02, -0.38),
                turn: -0.48,
                lean: -0.05,
                tilt: -0.14,
                drop: 0.08,
                ..EASY.later(t + 0.18)
            },
            EASY.later(t + 0.60),
            EASY.later(k.back - 0.60),
            Hold {
                main: v(0.36, 1.18, ball_w),
                other: v(0.36, 1.18, -ball_w),
                lean: 0.06,
                drop: 0.05,
                ..EASY.later(k.back - 0.25)
            },
            Hold {
                main: v(0.36, 1.18, ball_w),
                other: v(0.36, 1.18, -ball_w),
                lean: 0.08,
                drop: 0.06,
                ..EASY.later(k.back)
            },
            Hold {
                main: v(0.26, 1.10, ball_w),
                other: v(0.26, 1.10, -ball_w),
                lean: 0.10,
                drop: 0.06,
                ..EASY.later(k.back + 0.15)
            },
            Hold {
                main: v(0.34, 0.68, ball_w),
                other: v(0.34, 0.68, -ball_w),
                lean: 0.65,
                drop: 0.26,
                knees: 0.22,
                ..EASY.later(k.back + 0.50)
            },
            set_ball.later(k.set - 0.12),
            set_ball.later(k.set + 0.08),
            Hold {
                main: v(0.26, 0.64, 0.22),
                other: v(0.26, 0.64, -0.22),
                lean: 0.45,
                drop: 0.22,
                ..EASY.later(k.set + 0.35)
            },
            EASY.later(k.set + 0.60),
        ];
        for hold in holds {
            w.hold(hold);
        }
    }
    w.done(period)
}

/// The goalkeeper: guards the open half on the goal line, dashes across to catch every shot cleanly
/// in both hands, steps forward, and tosses it high over the wall back to the kicker.
pub(super) fn keeper(who: &Who, x_gk: f32, ready_z: f32, kicks: &[Kick], period: f32) -> Script {
    let size = who.size();
    let ball_w = BALL_M / size;
    let ready_at = Vec2::new(x_gk, ready_z);
    let mut w = Writer::new(who.build(), 1.0, ready_at, 0.0, 0.24);
    for (i, k) in kicks.iter().enumerate() {
        let (t, c, th) = (k.kick, k.caught, k.thrown);
        let next = k.next(kicks, i, period);
        let catch_at = Vec2::new(x_gk, k.goal.z);
        let toss_at = Vec2::new(x_gk + 0.85 * size, k.goal.z * 0.35);
        w.run([t - 0.08, c - 0.06], (catch_at, 0.0), 0.24);
        w.walk([c + 0.30, th - 0.20], (toss_at, 0.0), 0.22);
        w.walk([th + 0.50, next - 1.60], (ready_at, 0.0), 0.24);
        let h_norm = k.goal.y / size;
        let (drop, lean, lift) = if h_norm < 1.05 {
            let d = (1.15 - h_norm).clamp(0.10, 0.44);
            (d, 0.25 + 0.8 * d, 0.0)
        } else if h_norm > 1.55 {
            (0.04, 0.04, (h_norm - 1.55).clamp(0.0, 0.34))
        } else {
            (0.10, 0.10, 0.0)
        };
        let catch_hold = Hold {
            main: v(0.38, h_norm - lift, ball_w),
            other: v(0.38, h_norm - lift, -ball_w),
            lean,
            drop,
            lift,
            knees: 0.16,
            ..EASY.later(c)
        };
        let holds = [
            GK_READY.later(t - 1.40),
            Hold {
                drop: 0.18,
                ..GK_READY.later(t - 0.80)
            },
            GK_READY.later(t - 0.25),
            Hold {
                main: v(0.36, (h_norm - lift).clamp(0.70, 1.45), 0.20),
                other: v(0.36, (h_norm - lift).clamp(0.70, 1.45), -0.20),
                lean: 0.14,
                drop: 0.12,
                lift: 0.0,
                ..GK_READY.later(c - 0.22)
            },
            catch_hold,
            Hold {
                main: v(0.24, 1.05, ball_w),
                other: v(0.24, 1.05, -ball_w),
                lean: 0.08,
                drop: 0.08,
                lift: 0.0,
                ..EASY.later(c + 0.26)
            },
            Hold {
                main: v(0.26, 1.02, ball_w),
                other: v(0.26, 1.02, -ball_w),
                lean: 0.06,
                drop: 0.06,
                ..EASY.later(th - 0.55)
            },
            Hold {
                main: v(0.14, 0.78, ball_w),
                other: v(0.14, 0.78, -ball_w),
                lean: 0.28,
                drop: 0.16,
                ..EASY.later(th - 0.24)
            },
            Hold {
                main: v(0.44, 1.26, ball_w),
                other: v(0.44, 1.26, -ball_w),
                lean: 0.08,
                drop: 0.05,
                ..EASY.later(th)
            },
            Hold {
                main: v(0.40, 1.44, 0.20),
                other: v(0.40, 1.44, -0.20),
                lean: -0.04,
                drop: 0.03,
                ..EASY.later(th + 0.22)
            },
            EASY.later(th + 0.65),
        ];
        for hold in holds {
            w.hold(hold);
        }
    }
    w.done(period)
}

/// One defender in the wall at `at`: crouches as the kicker runs in, jumps vertically together as
/// the ball leaves the foot, lands, and relaxes briefly before the next kick.
pub(super) fn wall(who: &Who, at: Vec2, kicks: &[Kick], period: f32) -> Script {
    let mut w = Writer::new(who.build(), 1.0, at, 0.0, 0.16);
    let lag = between(who.seed, 50, [-0.03, 0.04]);
    let jump = between(who.seed, 51, [0.24, 0.32]);
    let shift = kicks[0].caught + 2.2;
    w.walk([shift, shift + 0.8], (at, 0.0), 0.16);
    for (i, k) in kicks.iter().enumerate() {
        let t = k.kick + lag;
        let next = k.next(kicks, i, period) + lag;
        let relax = k.caught + 0.90;
        let back = (next - 1.50).max(relax + 1.0);
        let style = between(who.seed, 100 + 10 * i as u64, [0.0, 3.0]) as u32;
        let idle = match style {
            0 => KNEES,
            1 => Hold {
                main: v(0.06, 0.96, 0.20),
                other: v(0.06, 0.96, -0.20),
                turn: between(who.seed, 120 + i as u64, [-0.25, 0.25]),
                ..EASY
            },
            _ => Hold {
                turn: between(who.seed, 140 + i as u64, [-0.30, 0.30]),
                ..EASY
            },
        };
        let holds = [
            WALL_READY.later(t - 1.45),
            WALL_CROUCH.later(t - 0.22),
            Hold {
                lift: 0.0,
                drop: 0.14,
                lean: 0.16,
                ..WALL_READY.later(t - 0.02)
            },
            Hold {
                lift: jump,
                drop: 0.02,
                lean: 0.04,
                ..WALL_READY.later(t + 0.24)
            },
            Hold {
                lift: 0.0,
                drop: 0.16,
                lean: 0.18,
                ..WALL_READY.later(t + 0.50)
            },
            WALL_READY.later(relax),
            idle.later(relax + 0.90),
            idle.later((back - 0.65).max(relax + 0.95)),
        ];
        for hold in holds {
            w.hold(hold);
        }
    }
    w.done(period)
}
