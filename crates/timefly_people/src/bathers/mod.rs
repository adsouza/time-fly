//! People at a swimming pool: they swim laps, wade, splash each other, float, sit on the edge with
//! their feet in the water, dive off a springboard, lie in the sun and keep watch from a high chair.
//!
//! What each of them does is a function of time ([`Bather::place`] and [`Bather::pose`]). Who they
//! are is one of a few dozen [`Design`]s in the swimsuits of the year, so that a crowd shares its
//! meshes.
mod design;
pub mod dive;
mod moves;
#[cfg(test)]
mod tests;

pub use design::{Crowd, Design, Fashion, Kind, Shape, drops, spray};
pub use dive::Springboard;
pub use moves::Posed;

use bevy_math::prelude::*;

/// Someone at a pool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bather {
    /// Where they are: on the water's surface for those in it or with their feet in it, on the
    /// deck or the chair for the others.
    pub at: Vec3,
    /// How they are turned from facing `x`, about the vertical (radians).
    pub yaw: f32,
    pub act: Act,
    pub kind: Kind,
    pub seed: u64,
    /// The first age that people came there: before it, nobody is.
    pub since: Fashion,
}

/// What someone at a pool does. Lengths are in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Up one side of a lane and down the other, along `x`, from this share of the way round. The
    /// lane's middle is at their place, and two who start apart stay as far apart.
    Laps { long: f32, start: f32 },
    /// Breaststroke round a circle.
    Round { radius: f32 },
    /// Keeping their head up where they can't stand.
    Tread,
    /// On the floor, this far under the surface.
    Stand { deep: f32 },
    /// Throwing water at someone ahead.
    Splash { deep: f32 },
    /// On their back.
    Float,
    /// On the edge, this high over the water, their feet in it.
    Sit { high: f32 },
    /// Off the board whose tip is over them, and round to it again, from this share of the way
    /// round.
    Dive { board: Springboard, start: f32 },
    /// Lying on a towel.
    Bask,
    /// Up on a lifeguard's chair.
    Watch,
}

impl Act {
    /// Whether it is done in the water.
    pub fn swims(self) -> bool {
        !matches!(self, Act::Sit { .. } | Act::Bask | Act::Watch)
    }

    /// Whether what they do throws up drops.
    pub fn splashes(self) -> bool {
        matches!(
            self,
            Act::Laps { .. } | Act::Splash { .. } | Act::Dive { .. }
        )
    }
}
