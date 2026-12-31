//! Where the region fly would land if it descended from here ([`LandingSpot`]): the rules are
//! the core's [`timefly_core::flight::landing`]; this gathers the fly once a frame after its step,
//! for the chase camera's room for the spot ([`super::chase`]) and the ring the terrain draws
//! there (`crate::terrain::landing_mark`).
//!
//! The fly's own wished velocity ([`fly_wish`], from the same flight intent and navigation
//! controls as its step) gives the descent's direction ([`descent_direction`]: its own while it
//! descends, straight down while hovering stationary, none while cruising horizontally at
//! constant altitude or climbing), and [`landing_spot`] follows that ray to the drawn surface
//! ([`flight_surface_m`]).
//! Nothing while the player is not flying the region (`NavPhase::is_flying`), when the ray
//! leaves the inner field (a hop would take the fly to the neighbour first), low down
//! ([`mark_alpha`]: fading below the treetops, gone once under [`SHOWN_SHARE`] of full), or
//! under the water, or indoors ([`Indoors`]): the ground may lie far below a hall's floor, and making room for a
//! spot there would push the eye out through the walls or into the floor.

use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::hop::EDGE_M;
use timefly_core::flight::landing::{MARK_MAX_ALPHA, descent_direction, landing_spot, mark_alpha};
use timefly_core::terrain::LodSettings;

use super::indoors::Indoors;
use super::{FlyInput, FlyState, flight_surface_m, fly_wish};
use crate::application::dive::DiveState;
use crate::application::navigation::Navigation;
use crate::application::view::Underground;
use crate::flight_input::FlightIntent;
use crate::region::ActiveRegion;

/// Below this share of its full strength the fading ring no longer shows to the eye, so there
/// is no spot, and the chase eye is back in its own place (about 10 m up, [`LandingSpot::room`]).
pub const SHOWN_SHARE: f32 = 0.1;

/// This frame's landing spot (region-local metres, on the drawn surface) and how strongly it
/// shows ([`mark_alpha`]). `spot` is `None` while there is none to show.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct LandingSpot {
    pub spot: Option<DVec3>,
    pub alpha: f32,
    /// Whether the player holds a tilt of the view of their own, which making room for the ring
    /// then leaves alone.
    pub own_tilt: bool,
}

impl LandingSpot {
    /// How much of the room for the ring the camera makes (0 to 1): all of it from half the ring's
    /// full strength up, and less as it fades out below that, near the ground.
    pub(super) fn room(&self) -> f64 {
        let strength = f64::from(self.alpha / MARK_MAX_ALPHA);
        let gone = f64::from(SHOWN_SHARE);
        ((strength - gone) / (0.5 - gone)).clamp(0.0, 1.0)
    }
}

/// Writes [`LandingSpot`] from the fly as its step left it.
pub(super) fn find_landing_spot(
    nav: Option<Res<Navigation>>,
    region: Option<Res<ActiveRegion>>,
    fly: Res<FlyState>,
    intent: Option<Res<FlightIntent>>,
    (indoors, dive): (Indoors, Option<Res<DiveState>>),
    underground: Option<Res<Underground>>,
    mut landing: ResMut<LandingSpot>,
) {
    let next = (|| {
        let phase = nav.as_ref().map(|n| n.phase);
        if phase.is_some_and(|p| !p.is_flying()) {
            return None;
        }
        if indoors.at(fly.pos_m) || dive.is_some_and(|d| d.holds_navigation()) {
            return None;
        }
        let grid = &region.as_ref()?.grid;
        let settings = LodSettings::region();
        let ground = Underground::floor_from(underground.as_deref(), fly.pos_m, |x, z| {
            flight_surface_m(grid, &settings, x, z)
        });
        let controls = phase.map_or(Some(1.0), |p| p.fly_controls().map(|c| c.horizontal))?;
        let m = intent
            .as_ref()
            .map_or(Vec3::ZERO, |i| i.movement.move_local);
        let input = FlyInput {
            move_local: Vec3::new(m.x * controls, m.y, m.z * controls),
            ..default()
        };
        let wish = fly_wish(&fly, &input, &ground);
        let alpha = mark_alpha(f64::from(wish.agl));
        if alpha < SHOWN_SHARE * MARK_MAX_ALPHA {
            return None;
        }
        let dir = descent_direction(wish.velocity)?;
        let spot = landing_spot(fly.pos_m, dir, &ground, f64::from(EDGE_M))?;
        Some(LandingSpot {
            spot: Some(spot),
            alpha,
            own_tilt: intent.as_ref().is_some_and(|i| i.keep_tilt),
        })
    })()
    .unwrap_or_default();
    landing.set_if_neq(next);
}
