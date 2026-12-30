//! The ball fields inside the region's stadiums, for those who play on them
//! (`timefly_settlement_scene`).

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::landmarks::Placed;
use timefly_landmarks::stadium::Infield;

/// A ball field that a landmark draws.
#[derive(Clone, Copy, Debug)]
pub struct BallGround {
    /// It in the space of the landmark's entity.
    pub infield: Infield,
    /// Its home plate in the region, and the turn there from the region's `x` to the way from home
    /// to centre field.
    pub home: DVec2,
    pub yaw: f32,
}

/// The ball fields that this entity draws.
#[derive(Component, Debug)]
pub struct BallGrounds(pub Vec<BallGround>);

/// The turn (rad) about the vertical from `x` to `way`.
fn turn(way: DVec2) -> f32 {
    (-way.y).atan2(way.x) as f32
}

impl BallGround {
    pub(super) fn new(infield: Infield, placed: &Placed) -> BallGround {
        let [plate, out] = [infield.field.plate, infield.field.out].map(|p| p.as_dvec2());
        BallGround {
            infield,
            home: placed.point(plate.x, plate.y),
            yaw: turn(placed.axis * out.x + placed.axis.perp() * out.y),
        }
    }

    /// Where home plate is in the space of the landmark's entity, turned to centre field.
    pub fn place(&self) -> Transform {
        Transform::from_translation(self.infield.home()).with_rotation(Quat::from_rotation_y(turn(
            self.infield.field.out.as_dvec2(),
        )))
    }
}
