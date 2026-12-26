//! Opening/closing trigger shared by `doors` and `timefly_landmarks::moving`.

use crate::prelude::*;

/// When a mover opens.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Trigger {
    /// The point (m, model space, `x` and `z`) the fly's distance is measured from.
    pub at: Vec2,
    /// The height (m) the distance is measured from too, or `None` where a fly at any height
    /// counts.
    pub height: Option<f32>,
    /// It opens for a fly nearer (m) than this, and closes behind one farther than `closes_m`:
    /// apart, so that a fly at the edge doesn't set it to and fro.
    pub opens_m: f32,
    pub closes_m: f32,
    /// How long (s) it takes to open or close.
    pub seconds: f32,
}

impl Trigger {
    /// How far (m) a fly at `fly` (model space) is from it.
    pub fn distance_m(&self, fly: Vec3) -> f32 {
        let up = self.height.map_or(0.0, |y| fly.y - y);
        (fly.xz() - self.at).length().hypot(up)
    }

    /// The opening `dt` seconds on from `open`, for a fly `distance_m` away
    /// ([`Self::distance_m`]).
    pub fn step(&self, open: f32, distance_m: f32, dt: f32) -> f32 {
        let step = dt / self.seconds;
        if distance_m < self.opens_m {
            (open + step).min(1.0)
        } else if distance_m > self.closes_m {
            (open - step).max(0.0)
        } else {
            open
        }
    }
}
