//! Animals on the move. A dinosaur, a tiger or an ape that walks about on its own ([`Wander`]);
//! the dinosaurs that go round prey that keeps turning to face them ([`Hunt`]); hunters that feed
//! at a kill ([`Feast`]); a herd that grazes its way along and walks on together ([`Herd`]); and a
//! python or a boa that winds its way over the ground ([`Slither`]); and a spinosaur that fishes
//! along its banks ([`Wade`]). A [`Party`] is whichever of
//! them sets out from an animal the survey placed. Each kind has its own pace and kind of step
//! (`paces`), and the big ones' steps are told as they fall ([`Footfall`]).
//!
//! Unlike the walks along a shore ([`timefly_core::shore_walk`]), which repeat, these are played
//! forward a step at a time from a seed, so no two rounds are alike. An animal ([`Mover`]) gets
//! up to speed and turns no faster than its bulk allows, keeps clear of the trunks and rocks in
//! its tile ([`Range`]), and sets each foot down in one place until the next step ([`Gait`]).
//! Everything is in region-local metres; the shell runs it and draws the [`Figure`]s.

mod caravan;
mod feast;
mod gait;
mod herd;
#[cfg(test)]
mod herds_tests;
mod hunt;
mod mover;
mod muster;
mod paces;
mod party;
mod range;
mod slither;
mod tread;
mod wade;
mod wander;

pub use caravan::MARCH_M;
pub use feast::{Carcass, Feast};
pub use gait::{Figure, Ground, Neck};
pub use herd::{Herd, Placed};
pub use hunt::{Cast, Hunt, room_for};
pub use mover::{Build, Mover};
pub use muster::home_m;
pub use party::{Beast, Party, Stage, Start, Stood, goes_in_herds};
pub use range::Range;
pub use slither::Slither;
pub use tread::{Footfall, LEAST_KG, Tread};
pub use wade::{DEEPEST_M, Soundings, Wade};
pub use wander::Wander;

use crate::herds::mix;
use bevy_math::DVec2;
use std::f64::consts::{PI, TAU};

/// The longest step it is played forward by (s): a longer frame takes several.
pub const STEP_S: f64 = 0.05;

/// The way an animal heading `angle` faces on the ground (x, z).
pub fn way(angle: f64) -> DVec2 {
    DVec2::from_angle(angle)
}

/// `angle` brought within half a turn either way.
fn wrapped(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// A stream of chances from a seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(mix(seed ^ 0x3c6e_f372))
    }

    /// From 0 to 1.
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        f64::from(mix(self.0)) / f64::from(u32::MAX)
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    pub fn chance(&mut self, share: f64) -> bool {
        self.unit() < share
    }

    /// 1 or -1.
    pub fn sign(&mut self) -> f64 {
        if self.chance(0.5) { 1. } else { -1. }
    }
}

/// `now` taken toward `to`, by at most `most`.
fn toward(now: f64, to: f64, most: f64) -> f64 {
    now + (to - now).clamp(-most, most)
}
