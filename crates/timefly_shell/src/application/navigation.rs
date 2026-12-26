//! Which world the player is in and what is under way between the two ([`Navigation`]). The
//! `navigation` systems write it; the flights and their input read it.

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
pub use timefly_flow::navigate::NavPhase;
use timefly_flow::navigate::{Approach, SliderHold};

/// The navigation state: the phase, when the current generation started (for the caption),
/// when the fallback notice started, the slider's hold, and the cloud density navigation raised
/// last.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Navigation {
    pub phase: NavPhase,
    pub generating_since: Option<f64>,
    pub fallback_since: Option<f64>,
    /// When the current hold inside the opaque cloud began (`navigation::reconstruct_since`).
    pub reconstruct_since: Option<f64>,
    /// The time a transition holds and a slider change waiting for its end (design §9).
    pub slider: SliderHold,
    /// The cloud's density from navigation in the last frame it ran.
    pub density: f32,
    /// The region's fly's `(x, z)` when navigation last ran, after its placements: its motion
    /// since gives its velocity.
    pub last_fly_m: Option<Vec2>,
    /// The region generating in the background for the globe fly's descent, from the request
    /// that started it until the dive's request or its cancel.
    pub approach: Option<Approach>,
    /// A region entered during a resumed descent before the cloud closed, held until it has
    /// (its fallback flag; `navigation::resume_entry`).
    pub held_entry: Option<bool>,
    /// The player asked for the globe under the water: the climb there begins once the nymph is
    /// back in the air.
    pub leaves_water: bool,
}

impl Navigation {
    /// A slider change waiting for the transition to end.
    pub fn queued_time(&self) -> Option<YearsBp> {
        self.slider.queued
    }
}

impl Default for Navigation {
    fn default() -> Self {
        Navigation {
            phase: NavPhase::Globe,
            generating_since: None,
            fallback_since: None,
            reconstruct_since: None,
            slider: SliderHold::default(),
            density: 0.0,
            last_fly_m: None,
            approach: None,
            held_entry: None,
            leaves_water: false,
        }
    }
}
