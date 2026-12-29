//! The shape under a face: between a toy figure's rounded cylinder and an egg.
use bevy_math::prelude::*;

/// The middle of the head over the foot of the neck, and half its depth, height and breadth (m).
const MIDDLE: Vec3 = Vec3::new(0.012, 0.176, 0.0);
const HALF: Vec3 = Vec3::new(0.122, 0.15, 0.113);

/// The height (m) on a head at `up`, from -1 under the chin to 1 at the crown, and the other way
/// about.
pub fn high(up: f32) -> f32 {
    MIDDLE.y + HALF.y * up
}

pub fn up(high: f32) -> f32 {
    (high - MIDDLE.y) / HALF.y
}

/// A head's shape.
#[derive(Clone, Copy, Debug)]
pub struct Skull {
    half: Vec3,
}

impl Skull {
    /// One whose face is `long`, in percent of the usual: it is as much narrower.
    pub fn new(long: u8) -> Self {
        let broad = HALF.z * 100.0 / f32::from(long);
        Skull {
            half: HALF.with_z(broad),
        }
    }

    /// The place on it toward `round` (0 ahead, a quarter turn to the right) at the height `up`,
    /// `off` it (m).
    pub fn at(&self, round: f32, up: f32, off: f32) -> Vec3 {
        let up = up.clamp(-1.0, 1.0);
        let (s, c) = round.sin_cos();
        // Squarer than an oval, round it and up it.
        let across = (s.abs().powf(2.3) + c.abs().powf(2.3)).powf(-1.0 / 2.3);
        let mut wide = (1.0 - up.abs().powf(2.7)).powf(1.0 / 2.4);
        if up < 0.0 {
            // The jaw.
            wide *= 1.0 - 0.14 * up * up;
        }
        let r = wide * across;
        let from = self.half * Vec3::new(r * c, up, r * s);
        let out = (from / (self.half * self.half)).normalize_or(Vec3::Y);
        MIDDLE + from + out * off
    }

    /// The place on its face at the height `y`, `z` to the right, `off` it (m).
    pub fn face(&self, y: f32, z: f32, off: f32) -> Vec3 {
        let up = up(y);
        let mut round = 0.0;
        for _ in 0..6 {
            round += (z - self.at(round, up, off).z) / self.half.x;
        }
        self.at(round, up, off)
    }
}
