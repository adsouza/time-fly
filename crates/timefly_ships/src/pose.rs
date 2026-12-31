//! Where a boat floats and how high it stands, for what must keep clear of it.

use bevy_math::{DVec2, DVec3};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::maritime::Vessel;

use crate::prelude::*;

/// The mast's (or funnel's) collider radius (m).
pub const MAST_COLLIDER_RADIUS_M: f32 = 0.2;

/// A kitted vessel's heights, for its colliders.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct KitHeights {
    /// The sheer's height amidships above the waterline (m).
    pub deck_m: f32,
    /// The tallest mast, funnel or cabin top above the waterline (m), and its foot's `x`
    /// (local).
    pub top_m: f32,
    pub top_x_m: f32,
}

/// A boat's pose (region-local): where it floats, which way it heads, and its sway.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BoatPose {
    /// Its waterline's centre (region-local m), heave included.
    pub at_m: DVec3,
    /// The water's level there (m).
    pub level_m: f32,
    /// Its heading (unit, region-local `(x, z)`).
    pub heading: DVec2,
    pub roll: f32,
    pub pitch: f32,
    pub sail: f32,
}

impl BoatPose {
    /// Its yaw about the vertical, as `Quat::from_rotation_y` (local `+x` along the heading).
    pub fn yaw(&self) -> f32 {
        (-self.heading.y).atan2(self.heading.x) as f32
    }

    /// Its hull's box and its tallest mast's or funnel's capsule (region-local), for a vessel
    /// of `heights`.
    pub fn obstacles(&self, v: &Vessel, heights: &KitHeights) -> [Obstacle; 2] {
        let h = &v.hull;
        let top = heights.deck_m;
        let bottom = -h.draft_m as f32;
        let hull = Obstacle::OrientedBox {
            centre_m: DVec3::new(
                self.at_m.x,
                self.at_m.y + f64::from((top + bottom) / 2.0),
                self.at_m.z,
            ),
            half_m: Vec3::new(
                h.length_m as f32 / 2.0,
                (top - bottom) / 2.0,
                h.beam_m as f32 / 2.0,
            ),
            yaw: self.yaw(),
        };
        let foot = Vec3::new(heights.top_x_m, heights.deck_m, 0.0);
        let (s, c) = self.yaw().sin_cos();
        let mast = Obstacle::Capsule {
            base_m: DVec3::new(
                self.at_m.x + f64::from(c * foot.x),
                self.at_m.y + f64::from(foot.y),
                self.at_m.z - f64::from(s * foot.x),
            ),
            height_m: (heights.top_m - heights.deck_m).max(0.5),
            radius_m: MAST_COLLIDER_RADIUS_M,
        };
        [hull, mast]
    }
}
