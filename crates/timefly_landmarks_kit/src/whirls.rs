//! Things that turn by the clock, whether or not the fly is near: a truck's wheels, and the
//! lamp that goes round inside a beacon.
//!
//! A model hangs a [`Whirl`] in its `whirls`. It is drawn apart from the model's parts
//! ([`crate::whirl_meshes`]), as a moving part (`timefly_landmarks::moving`), so what holds it is
//! the model's own to draw.
use std::f32::consts::TAU;

use crate::prelude::*;

/// What turns.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Make {
    /// A road wheel of this radius (m), its face toward its own `+z` and its axle along it.
    Wheel { radius: f32 },
    /// The light of a beacon of this radius (m), about its own `+y`. It shines to one side, so
    /// that whoever stands still sees it flash.
    Beacon { radius: f32 },
}

/// One thing that turns.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Whirl {
    pub make: Make,
    /// Its middle, and how it is held.
    pub at: Vec3,
    pub held: Quat,
    /// The time (s) of one turn, below nought for one that goes the other way round, and how far
    /// through its first one it starts (0 to 1).
    pub turn_s: f32,
    pub starts: f32,
}

impl Whirl {
    /// Where it stands `clock_s` seconds into the game, in the model's space.
    pub fn pose(&self, clock_s: f64) -> (Vec3, Quat) {
        let turns = clock_s / f64::from(self.turn_s) + f64::from(self.starts);
        let angle = turns.rem_euclid(1.) as f32 * TAU;
        let turn = match self.make {
            Make::Wheel { .. } => Quat::from_rotation_z(angle),
            Make::Beacon { .. } => Quat::from_rotation_y(angle),
        };
        (self.at, self.held * turn)
    }

    /// It carried by a move of the model it stands in: `place` moves a point, `yaw` (radians,
    /// from `+x` toward `+z`) turns it.
    pub fn placed(self, place: impl Fn(Vec3) -> Vec3, yaw: f32) -> Self {
        Self {
            at: place(self.at),
            held: Quat::from_rotation_y(-yaw) * self.held,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: Whirl = Whirl {
        make: Make::Wheel { radius: 0.4 },
        at: Vec3::new(3., 2., 1.),
        held: Quat::IDENTITY,
        turn_s: -2.,
        starts: 0.,
    };

    #[test]
    fn a_whirl_turns_steadily_about_its_middle() {
        let (at, turn) = FRONT.pose(0.5);
        assert_eq!(at, FRONT.at);
        // A quarter of a turn the other way round: its top goes forward.
        assert!((turn * Vec3::Y - Vec3::X).length() < 1e-5);
        assert!((FRONT.pose(1e6 + 2.).1.angle_between(FRONT.pose(1e6).1)) < 1e-3);
    }

    #[test]
    fn a_whirl_goes_with_the_model_it_stands_in() {
        // A quarter turn from +x toward +z.
        let placed = FRONT.placed(|p| Vec3::new(-p.z, p.y, p.x), TAU / 4.);
        assert_eq!(placed.at, Vec3::new(-1., 2., 3.));
        assert!((placed.held * Vec3::X - Vec3::Z).length() < 1e-5);
    }
}
