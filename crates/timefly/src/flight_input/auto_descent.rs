//! The descent that flies itself (owner, 2026-12-24): one tap takes the fly down to about 50 m
//! above the ground, from the globe through the clouds or from anywhere in a region, where the
//! gestures need a two-finger drag over and over. The touchscreens' button (`ui::descend`) starts
//! and stops it. How fast it goes and where it ends are the core's (`flight::descent`).
//!
//! - **What the player can do meanwhile:** look round, fly forward or sideways, and double-tap a
//!   place. The fly goes to the place first and then on down, so that it comes down there.
//! - **What ends it:** the height it was going to, the button, any climb or descent the player asks
//!   for with the keys or the wheel, an upward two-finger drag, a screen opened over the game, or
//!   the globe coming back (a climb out, a region that would not load).
//! - **Through the clouds** and other moments the game holds the controls it waits, and then
//!   goes on.

use bevy::prelude::*;
use timefly_core::flight::descent::{GLOBE_DESCENT_MULTIPLE, can_descend, descent_multiple};
use timefly_flow::navigate::World;

use super::{Asked, FlightView, Frame};
use crate::application::navigation::NavPhase;

/// The descent is offered from this height (m) up, and until it could go no lower: not in and out
/// as the ground rises and falls under a level flight near its end.
const OFFER_ABOVE_M: f32 = 75.0;
/// An upward two-finger drag this long (s of climb at 1x: a tenth of the screen's width) ends the
/// descent. Less is the unsteadiness of two fingers that spread to fly forward.
const CLIMB_ENDS_S: f32 = 0.15;

/// The descent that flies itself: whether it is under way, and whether there is one to offer.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AutoDescent {
    on: bool,
    offered: bool,
}

impl AutoDescent {
    /// Whether it is under way.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Whether the fly is high enough for one, with the controls in the player's hands.
    pub fn offered(&self) -> bool {
        self.offered
    }

    /// Starts it, or stops it if it is under way.
    pub fn toggle(&mut self) {
        self.on = !self.on && self.offered;
    }

    /// Stops it.
    pub fn stop(&mut self) {
        self.on = false;
    }
}

/// What the descent remembers between frames.
#[derive(Default)]
pub(super) struct Descending {
    was_on: bool,
    phase: Option<NavPhase>,
    /// How long an upward two-finger drag has climbed (s at 1x), less what it came back down.
    climbed_s: f32,
}

/// Whether the fly came out over the globe, or is on its way there.
fn leaves_for_the_globe(before: Option<NavPhase>, now: NavPhase) -> bool {
    match now {
        NavPhase::Globe => before.is_some_and(|p| p != NavPhase::Globe),
        NavPhase::Climbing { .. }
        | NavPhase::Emerging {
            world: World::Globe,
            ..
        } => true,
        _ => false,
    }
}

impl Descending {
    /// The descent after this frame, whose climb goes into `asked`. `drop_m` is how far the fly is
    /// above what is under it (`None` while the game holds the controls or the fly is in the
    /// water), `to_place` whether it is on its way to a place.
    pub(super) fn step(
        &mut self,
        descent: AutoDescent,
        f: &Frame,
        asked: &mut Asked,
        drop_m: Option<f32>,
        to_place: bool,
    ) -> AutoDescent {
        let before = self.phase.replace(f.phase);
        let begins = descent.on && !self.was_on;
        if begins {
            // From a hover, as a flight to a place starts.
            asked.throttles.stop();
        }
        if begins || f.touch.started {
            self.climbed_s = 0.0;
        }
        self.climbed_s = (self.climbed_s + asked.travel_s.y).max(0.0);
        let steered = asked.throttles.climb() != 0.0
            || (f.minecraft && asked.held.move_local.y != 0.0)
            || f.keys.just_pressed(KeyCode::Space)
            || asked.scroll_lines != 0.0
            || asked.leave
            || self.climbed_s > CLIMB_ENDS_S;
        let ended = steered || f.modal || f.lost_focus || leaves_for_the_globe(before, f.phase);
        let mut on = descent.on && !ended;
        if on && !to_place {
            match (f.view, drop_m) {
                (FlightView::Globe, Some(_)) => asked.descent = Some(-GLOBE_DESCENT_MULTIPLE),
                (FlightView::Region, Some(drop_m)) => {
                    asked.descent = descent_multiple(drop_m, f.dt_s as f32);
                    // A hop through the clouds has the height for now.
                    on = asked.descent.is_some() || !f.phase.is_flying();
                }
                // In the water.
                (FlightView::Region, None) => on = false,
                _ => {}
            }
        }
        self.was_on = on;
        let offered = if f.phase == NavPhase::Globe {
            f.view == FlightView::Globe
        } else {
            f.phase.is_flying()
                && drop_m.is_some_and(|m| can_descend(m) && (descent.offered || m >= OFFER_ABOVE_M))
        };
        AutoDescent { on, offered }
    }
}

#[cfg(test)]
#[path = "tests/auto_descent.rs"]
mod tests;
