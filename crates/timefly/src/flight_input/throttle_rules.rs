//! When the throttles stop on their own, and the limits they meet (throttle-flight-keys design,
//! "Stopping on their own" and "Limits"): pure rules `gather_intent` applies each frame.

use bevy::prelude::*;
use timefly_core::flight::altitudes::GLOBE_MAX_ALTITUDE_KM;
use timefly_core::flight::globe::{GLOBE_MIN_ALTITUDE_KM, globe_max_cruise_multiple};

use super::{CRUISE_RANGE, FlightView, THROTTLE_STEP, Throttles};
use crate::region::navigate::NavPhase;

/// What the active world's step found at the end of the last frame, for the throttles' limits
/// ([`apply_limits`]). The region's fly step and the globe's flight step write it after they
/// move the fly; `gather_intent` reads last frame's value before stepping the throttles.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct ThrottleLimits {
    /// The fly sits on its floor: a region's drawn surface plus its clearance while descending,
    /// or the globe's lowest altitude (the dive).
    pub at_floor: bool,
    /// The fly sits at the globe's highest altitude (a region's ceiling is the climb-out swap).
    pub at_ceiling: bool,
    /// The largest cruise multiple that flies any faster here: [`CRUISE_RANGE`]'s top in a
    /// region; on the globe the largest whole throttle step under its speed cap.
    pub max_cruise: f32,
}

/// The speeds the throttles command now (m/s, non-negative magnitudes), for the HUD's readout.
/// Each world's step writes it after it runs, with the throttle values it stepped with: a
/// region's `|throttle| × fly_speed(agl)`, the globe's altitude-scaled speed after its angular
/// cap.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct ThrottleSpeeds {
    pub cruise_mps: f64,
    pub climb_mps: f64,
}

impl Default for ThrottleLimits {
    fn default() -> Self {
        ThrottleLimits {
            at_floor: false,
            at_ceiling: false,
            max_cruise: CRUISE_RANGE.1,
        }
    }
}

impl ThrottleLimits {
    /// The globe's limits at `altitude_km`: the floor at [`GLOBE_MIN_ALTITUDE_KM`], the ceiling
    /// at [`GLOBE_MAX_ALTITUDE_KM`], and the cruise capped at the largest whole
    /// [`THROTTLE_STEP`] under [`globe_max_cruise_multiple`] (2.5 at the dive, 1.0 at the top).
    pub(crate) fn globe(altitude_km: f64) -> ThrottleLimits {
        let step = f64::from(THROTTLE_STEP);
        let cap = (globe_max_cruise_multiple(altitude_km) / step).floor() * step;
        ThrottleLimits {
            at_floor: altitude_km <= GLOBE_MIN_ALTITUDE_KM,
            at_ceiling: altitude_km >= GLOBE_MAX_ALTITUDE_KM,
            max_cruise: (cap as f32).clamp(0.0, CRUISE_RANGE.1),
        }
    }
}

/// Whether the game took the controls or the world changed between two frames' flight view and
/// navigation phase, so both throttles stop: the view changed (a swap either way, a climb-out,
/// an emergence handing the controls back), a dive began, a hop reached full cloud cover (not
/// its start, at the preload distance, which would stop the fly short of the edge), or a
/// region's snapshot change began. A globe time change is none of these: the globe just
/// redraws.
pub(super) fn controls_handed_over(
    before: (FlightView, NavPhase),
    after: (FlightView, NavPhase),
) -> bool {
    let diving = |p: NavPhase| matches!(p, NavPhase::Diving { .. });
    let full_cover = |p: NavPhase| matches!(p, NavPhase::Hopping { lift, .. } if lift >= 1.0);
    let changing = |p: NavPhase| matches!(p, NavPhase::ChangingSnapshot { .. });
    let began = |is: &dyn Fn(NavPhase) -> bool| is(after.1) && !is(before.1);
    before.0 != after.0 || began(&diving) || began(&full_cover) || began(&changing)
}

/// The throttles within `limits`: a negative climb stops at the floor, a positive one at the
/// ceiling, and the cruise is clamped to `[-min(max_cruise, 1), max_cruise]` (backward never
/// reaches the cap). The clamp writes the throttle, so a cruise lowered by the cap stays lowered
/// when the cap rises again.
pub(super) fn apply_limits(throttles: &mut Throttles, limits: ThrottleLimits) {
    let climb = throttles.climb();
    let stopped = (limits.at_floor && climb < 0.0) || (limits.at_ceiling && climb > 0.0);
    let cap = limits.max_cruise;
    // `max` / `min` rather than `clamp`, which panics on a NaN cap.
    let cruise = throttles.cruise().max(-cap.min(1.0)).min(cap);
    let next_climb = if stopped { 0.0 } else { climb };
    if (cruise, next_climb) != (throttles.cruise(), climb) {
        throttles.set(cruise, next_climb);
    }
}
