//! People at tennis on the mapped courts (Tony, 2026-12-30: "have people actually playing tennis on
//! the courts … They could just keep volleying back and forth without ever missing"): singles on
//! some of the courts that have room round them ([`rallies`]), the others left empty.
//!
//! A [`Rally`] is worked out once, stroke by stroke, and then goes round for ever: where and when
//! each ball is struck and where it bounces ([`rally`]), and from those how both players run,
//! turn and swing to be there in time ([`moves`]). Everything is a pure function of the time, so
//! nobody can miss. [`kit`] draws the players, their rackets and the ball.
//!
//! **Frames**: a court's has its middle at the origin on the ground, the net across it along `z`
//! and the baselines at `x` = ±[`BASELINE_M`]. A player's own is the same for the one at the
//! `-x` end, and turned half round for the other: both face `+x` with their right to `+z`.

use bevy_math::{DVec2, Quat, Vec2, Vec3};
use timefly_core::settlement::city::courts::Layout;
use timefly_geom::people::roll;

use crate::courts::PlacedCourts;

pub mod kit;
pub mod moves;
pub mod rally;

pub use kit::{PLAYERS, Player, Shape};
pub use moves::Moves;
pub use rally::{Noise, Shot};

/// From the net to a baseline, and from the middle to a singles sideline (m).
pub const BASELINE_M: f32 = 11.885;
pub const SIDELINE_M: f32 = 4.115;
/// The share of the courts with room to play that are played on.
const PLAYED: f32 = 0.6;
/// The least room (m) behind a baseline that players need, and beside the court's middle.
const ROOM_M: f32 = 2.6;
const SIDE_ROOM_M: f32 = 5.4;
/// The smallest share of its full size that a court is played on at.
const LEAST_SCALE: f64 = 0.97;

/// Two people at tennis on one court.
#[derive(Clone, Debug)]
pub struct Rally {
    /// The court's middle in its block's frame.
    pub middle: Vec3,
    /// Which of the [`PLAYERS`] they are: at the `-x` end, then at the other.
    pub players: [usize; 2],
    /// Who runs where.
    moves: [Moves; 2],
    shots: Vec<Shot>,
    /// How long (s) it takes to go round, and where in it they are at time 0.
    period: f32,
    start: f32,
}

impl Rally {
    /// The rally of `seed` on the court whose middle is `middle`.
    pub fn new(seed: u64, middle: Vec3) -> Rally {
        let first = (roll(seed, 1) * PLAYERS as f32) as usize % PLAYERS;
        let other = 1 + (roll(seed, 2) * (PLAYERS - 1) as f32) as usize % (PLAYERS - 1);
        let players = [first, (first + other) % PLAYERS];
        let who = players.map(Player::new);
        let (shots, period) = rally::shots(seed, [who[0].hand, who[1].hand]);
        let moves = [0, 1].map(|end| Moves::new(end, &who[end], &shots, period));
        Rally {
            middle,
            players,
            moves,
            shots,
            period,
            start: roll(seed, 3) * period,
        }
    }

    /// The time within its round at `t` (s).
    fn within(&self, t: f32) -> f32 {
        (t + self.start).rem_euclid(self.period)
    }

    /// Where the ball is at `t` (s), in the court's frame.
    pub fn ball(&self, t: f32) -> Vec3 {
        rally::ball(&self.shots, self.period, self.within(t))
    }

    /// How the player at an `end` holds themselves at `t` (s), in their own frame.
    pub fn pose(&self, end: usize, t: f32) -> moves::Posed {
        self.moves[end].at(self.within(t), facing(end) * self.ball(t))
    }

    /// The foot of the neck of the player at an `end`, on their trunk.
    pub fn neck(&self, end: usize) -> Vec3 {
        self.moves[end].neck()
    }

    /// What is heard after `from` up to `to` (s), and where in the court's frame.
    pub fn noise(&self, from: f32, to: f32) -> Option<(Noise, Vec3)> {
        // A frame that long is a hitch: what it skipped is over.
        let step = (to - from).min(0.5);
        let to = self.within(to);
        let ago = |at: f32| (to - at).rem_euclid(self.period);
        let heard = |at: f32| step > 0.0 && ago(at) < step;
        self.shots.iter().find_map(|s| {
            if heard(s.at) {
                Some((Noise::Hit, s.spot))
            } else if heard(s.bounces_at) {
                Some((Noise::Bounce, s.bounce))
            } else {
                None
            }
        })
    }
}

/// The turn between the court's frame and the own frame of the player at an `end`: its own inverse.
pub fn facing(end: usize) -> Quat {
    if end == 0 {
        Quat::IDENTITY
    } else {
        // Exactly half round, without a sine that is not quite 0.
        Quat::from_xyzw(0.0, 1.0, 0.0, 0.0)
    }
}

/// The rallies on a block of courts: some of its tennis courts, if there is room to play.
pub fn rallies(p: &PlacedCourts) -> Vec<Rally> {
    let [long, wide] = p.courts.cell_m(p.rect.half).map(|m| 0.5 * m as f32);
    let fits = p.courts.layout == Layout::Tennis
        && p.courts.scale(p.rect.half) >= LEAST_SCALE
        && long >= BASELINE_M + ROOM_M
        && wide >= SIDE_ROOM_M;
    if !fits {
        return Vec::new();
    }
    let block = p.rect.centre[0].to_bits() ^ p.rect.centre[1].to_bits().rotate_left(29);
    p.cells()
        .enumerate()
        .filter_map(|(k, middle)| {
            let seed = block.wrapping_add(k as u64);
            (roll(seed, 0) < PLAYED).then(|| Rally::new(seed, p.point(middle, 0.0)))
        })
        .collect()
}

/// Where a point of a block's frame is in the region (m).
pub fn in_region(p: &PlacedCourts, at: Vec3) -> DVec2 {
    let [x, z] = crate::playgrounds::at(&p.rect, Vec2::new(at.x, at.z).as_dvec2().into());
    DVec2::new(x, z)
}

#[cfg(test)]
mod tests;
