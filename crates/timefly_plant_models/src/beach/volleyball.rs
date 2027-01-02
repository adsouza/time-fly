//! A 2v2 beach volleyball game on warm, sandy shores: the ball arcs over the net between four
//! barefoot bathers in a closed loop that never drops ([`rally`]), and each player runs, crouches,
//! sets, bumps and jumps to spike on time ([`moves`]). [`court`] builds the poles, boundary tape,
//! net sheet and ball.
//!
//! **Frames**: a court's has its middle at the origin on the sand, the net across it along `z`
//! (`x = 0`) and the endlines at `x = ±HALF_LONG_M`. Team `0` plays on `-x` facing `+x`, team `1`
//! on `+x` facing `-x` ([`facing`]). Players are indexed `0..4`: `end = player / 2`,
//! `slot = player % 2` (`0` = left/`-z`, `1` = right/`+z` in their team's own frame).
//! Gentle beach slope is passed as `slope` (m/m in court-local `x, z`), so gravity and the poles
//! stay vertical while the boundary tape, feet and contact heights follow the sand.

use bevy_math::{Quat, Vec2, Vec3};
use timefly_people::bathers::{Crowd, Design, Kind};
use timefly_people::motion;
use timefly_people::roll;

pub mod court;
pub mod moves;
pub mod rally;
#[cfg(test)]
mod tests;

pub use court::{court_net_mesh, court_solid_mesh, volleyball_mesh};
pub use moves::Moves;
pub use rally::{Shot, TouchKind};

/// Half the length and width of a standard beach volleyball court (m).
pub const HALF_LONG_M: f32 = 8.0;
pub const HALF_WIDE_M: f32 = 4.0;
/// Heights of the net's top and bottom tapes above the sand at the centre (m).
pub const NET_TOP_M: f32 = 2.35;
pub const NET_BOTTOM_M: f32 = 1.35;
/// Half the width of the net tape/mesh and the poles' `z` offset (m).
pub const NET_HALF_WIDE_M: f32 = 4.35;
pub const POLE_Z_M: f32 = 4.65;
/// Radius of a volleyball (m).
pub const BALL_M: f32 = 0.105;
/// How many people play in a game.
pub const PLAYERS: usize = 4;

/// A 2v2 beach volleyball game playing an endless loop of rallies.
#[derive(Clone, Debug)]
pub struct Game {
    players: [Design; PLAYERS],
    moves: [Moves; PLAYERS],
    shots: Vec<Shot>,
    slope: Vec2,
    period: f32,
    start: f32,
}

impl Game {
    /// A new game of `seed` populated with four distinct adults from `crowd`, on sand sloping by
    /// `slope` (m/m in court-local `x, z`).
    pub fn new(seed: u64, crowd: Crowd, slope: Vec2) -> Self {
        let count = Kind::Adult.count() as usize;
        let first = (roll(seed, 1) * count as f32) as usize % count;
        let step = 1 + (roll(seed, 2) * (count - 1) as f32) as usize % (count - 1);
        let mut indices = [0usize; PLAYERS];
        for (i, slot) in indices.iter_mut().enumerate() {
            *slot = (first + i * step) % count;
        }
        // If `step` shares a factor with `count`, advance colliding indices deterministically.
        for i in 1..PLAYERS {
            while indices[..i].contains(&indices[i]) {
                indices[i] = (indices[i] + 1) % count;
            }
        }
        let players = indices.map(|k| Design {
            kind: Kind::Adult,
            crowd,
            k: k as u8,
        });
        let (shots, period) = rally::shots(seed, slope);
        let moves = std::array::from_fn(|p| {
            let own_seed = seed.wrapping_add(0x517cc * (p as u64 + 1));
            Moves::new(p, players[p].build(), own_seed, slope, &shots, period)
        });
        Self {
            players,
            moves,
            shots,
            slope,
            period,
            start: roll(seed, 3) * period,
        }
    }

    /// The four players' [`Design`]s (`0..2` on `-x`, `2..4` on `+x`).
    pub fn players(&self) -> [Design; PLAYERS] {
        self.players
    }

    /// How long (s) one full loop takes.
    pub fn period(&self) -> f32 {
        self.period
    }

    /// Sand height (m) relative to the court centre at court-local `(x, z)`.
    pub fn sand_y(&self, x: f32, z: f32) -> f32 {
        sand_y(self.slope, x, z)
    }

    /// The time within the loop at `t` (s).
    fn within(&self, t: f32) -> f32 {
        (t + self.start).rem_euclid(self.period)
    }

    /// Where the ball is at `t` (s), in the court's frame.
    pub fn ball(&self, t: f32) -> Vec3 {
        rally::ball(&self.shots, self.period, self.within(t))
    }

    /// How `player` (`0..4`) holds themselves at `t` (s), in their team's own frame
    /// ([`facing`]`(player / 2)`).
    pub fn pose(&self, player: usize, t: f32) -> motion::Posed {
        let within = self.within(t);
        let ball = facing(player / 2) * self.ball(t);
        self.moves[player].at(within, ball)
    }

    /// What hit is heard after `from` up to `to` (s), and where in the court's frame.
    pub fn noise(&self, from: f32, to: f32) -> Option<(TouchKind, Vec3)> {
        // A frame longer than half a second is a hitch: skipped touches are over.
        let step = (to - from).min(0.5);
        if step <= 0.0 {
            return None;
        }
        let to = self.within(to);
        let ago = |at: f32| (to - at).rem_euclid(self.period);
        self.shots
            .iter()
            .find(|s| ago(s.at) < step)
            .map(|s| (s.kind, s.spot))
    }

    /// All shots in the loop (for tests).
    #[cfg(test)]
    pub(crate) fn shots(&self) -> &[Shot] {
        &self.shots
    }

    /// The loop start offset (s) (for tests).
    #[cfg(test)]
    pub(crate) fn start(&self) -> f32 {
        self.start
    }
}

/// The turn between the court's frame and the own frame of a team at `end` (0 or 1): its own
/// inverse.
pub fn facing(end: usize) -> Quat {
    if end == 0 {
        Quat::IDENTITY
    } else {
        // Exactly half round, without a sine that is not quite 0.
        Quat::from_xyzw(0.0, 1.0, 0.0, 0.0)
    }
}

/// Height (m) of the sloping sand at court-local `(x, z)` relative to the court centre.
pub fn sand_y(slope: Vec2, x: f32, z: f32) -> f32 {
    slope.x * x + slope.y * z
}
