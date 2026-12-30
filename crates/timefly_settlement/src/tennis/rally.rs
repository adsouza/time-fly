//! The ball of a rally: a round of strokes between two baselines, each a throw under gravity that
//! clears the net, bounces once inside the lines and comes up to where the other player strikes it.

use bevy_math::Vec3;
use timefly_geom::people::roll;

use super::{BASELINE_M, facing};

/// How many strokes a rally has before it goes round again: even, so that it ends where it began.
pub const SHOTS: usize = 20;
pub const BALL_M: f32 = 0.033;
const GRAVITY: f32 = 9.81;
/// How much of its pace along the court a ball keeps as it bounces.
const KEEPS: f32 = 0.72;
/// How long (s) a ball flies from the racket to its bounce.
const FLIGHT_S: [f32; 2] = [1.04, 1.26];

/// One stroke, in the court's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// When (s) and where the ball is struck: its middle.
    pub at: f32,
    pub spot: Vec3,
    pub bounces_at: f32,
    pub bounce: Vec3,
    /// When the other player strikes it.
    pub ends_at: f32,
    /// Whether it is struck on the side of the racket hand.
    pub forehand: bool,
}

/// What is heard of a rally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    /// The ball on the strings.
    Hit,
    /// The ball on the court.
    Bounce,
}

/// The strokes of a rally of `seed`, those of the player at the `-x` end first, and how long (s)
/// they take. A `hand` is 1 for a player who holds the racket in the right, -1 in the left.
pub(super) fn shots(seed: u64, hand: [f32; 2]) -> (Vec<Shot>, f32) {
    let between = |k: usize, salt: u64, [a, b]: [f32; 2]| {
        a + (b - a) * roll(seed.wrapping_add(977 * k as u64), salt)
    };
    let strokes: Vec<(Vec3, bool)> = (0..SHOTS)
        .map(|k| {
            let forehand = between(k, 11, [0.0, 1.0]) < 0.6;
            let side = if forehand {
                between(k, 12, [0.5, 3.0])
            } else {
                -between(k, 12, [0.5, 2.7])
            };
            let own = Vec3::new(
                -BASELINE_M - between(k, 13, [0.1, 0.7]),
                between(k, 14, [0.74, 1.06]),
                side * hand[k % 2],
            );
            (facing(k % 2) * own, forehand)
        })
        .collect();
    let pace = roll(seed, 10);
    let mut at = 0.0;
    let shots = (0..SHOTS)
        .map(|k| {
            let (spot, forehand) = strokes[k];
            let next = strokes[(k + 1) % SHOTS].0;
            let line = next - spot;
            // Along the court from the bounce to the stroke.
            let rise = between(k, 15, [3.3, 4.3]);
            let share = 1.0 - rise / line.x.abs();
            let bounce = (spot + line * share).with_y(BALL_M);
            let slack = 0.6 * pace + 0.4 * between(k, 16, [0.0, 1.0]);
            let flight = FLIGHT_S[0] + (FLIGHT_S[1] - FLIGHT_S[0]) * slack;
            let speed = line.x.abs() * share / flight;
            let shot = Shot {
                at,
                spot,
                bounces_at: at + flight,
                bounce,
                ends_at: at + flight + rise / (KEEPS * speed),
                forehand,
            };
            at = shot.ends_at;
            shot
        })
        .collect();
    (shots, at)
}

/// A throw from `from` that is at `to` after `long` seconds, `t` seconds in.
fn throw(from: Vec3, to: Vec3, long: f32, t: f32) -> Vec3 {
    from.lerp(to, t / long) + Vec3::Y * 0.5 * GRAVITY * t * (long - t)
}

/// Where the ball is at `t`, within the round.
pub(super) fn ball(shots: &[Shot], period: f32, t: f32) -> Vec3 {
    let k = shots.partition_point(|s| s.at <= t).max(1) - 1;
    let s = &shots[k];
    if t < s.bounces_at {
        return throw(s.spot, s.bounce, s.bounces_at - s.at, t - s.at);
    }
    let next = &shots[(k + 1) % shots.len()];
    let long = s.ends_at - s.bounces_at;
    let t = t.min(period) - s.bounces_at;
    throw(s.bounce, next.spot, long, t)
}
