//! The climb and descent that fly themselves (owner, 2026-12-24): one tap on the touchscreens'
//! `Ascend` or `Descend` button (`ui::climb_buttons`), and the fly goes on until the next place to
//! stop, or until it is told to. How fast it goes is the core's (`flight::descent`).
//!
//! - **Down**, it stops about 50 m above the ground, from the globe through the clouds or from
//!   anywhere in a region. From there the next tap takes it on to the ground or the water, the next
//!   plunges, and the next goes down to the bed. A double-tap on a place starts a descent too, so
//!   that the fly comes down there.
//! - **Up**, it stops right under the water's surface, out of the water, over the globe, and as high
//!   as the globe is flown.
//! - **Held down**, a button takes the fly past those stops, all but the water's surface, for as
//!   long as it is held.
//! - **What the player can do meanwhile:** look round, fly forward or sideways, and double-tap a
//!   place. The fly goes to the place first and then on down, so that it comes down there.
//! - **What ends it early:** its button, any climb or descent the player asks for with the keys,
//!   the wheel or a pinch, or a screen opened over the game. One that a double-tap started also
//!   ends with the flight to that place, if the player takes over on the way.
//! - **Through the clouds** and other moments the game holds the controls it waits, and then
//!   goes on.

use bevy::prelude::*;
use timefly_core::flight::descent::{GLOBE_CLIMB_MULTIPLE, SWIM_CLIMB_MULTIPLE, descent_multiple};
use timefly_core::flight::speed::vertical_speed_multiple;
use timefly_flow::navigate::World;

use super::{Asked, FlightView, Frame, ThrottleLimits};
use crate::application::dive::DiveState;
use crate::application::navigation::NavPhase;

/// From this height (m) up a descent ends at 50 m; from lower it goes on to the ground.
const FIFTY_FROM_M: f32 = 75.0;
/// A descent is offered from this height (m) up...
const OFFER_ABOVE_M: f32 = 1.0;
/// ...and until this one, just over the lowest it flies.
const OFFER_UNTIL_M: f32 = 0.6;
/// A climb under the water stops this deep (m).
const SURFACE_STOP_M: f64 = 0.4;

/// Up or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
}

/// The climb or descent that flies itself: which is under way, and which there are to offer.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AutoClimb {
    going: Option<Way>,
    up: bool,
    down: bool,
    to_place: bool,
    /// The button that started it is still down.
    held: bool,
}

impl AutoClimb {
    /// Which way it is going by itself, or will once the fly is at the place it is flying to.
    pub fn going(&self) -> Option<Way> {
        self.going
    }

    /// Whether there is anywhere to go that way, with the controls in the player's hands.
    pub fn offers(&self, way: Way) -> bool {
        match way {
            Way::Up => self.up,
            Way::Down => self.down,
        }
    }

    /// Whether the fly is on its way to a place, which the buttons leave alone: a touch anywhere
    /// ends the flight.
    pub fn to_place(&self) -> bool {
        self.to_place
    }

    /// Whether the fly climbs, or sinks, by itself right now.
    pub fn goes(&self, way: Way) -> bool {
        self.going == Some(way) && !self.to_place
    }

    /// Whether the button for that way does anything.
    pub fn useful(&self, way: Way) -> bool {
        self.goes(way) || self.offers(way)
    }

    /// Whether it goes that way until told to stop, not for as long as a button is held.
    pub fn runs(&self, way: Way) -> bool {
        self.goes(way) && !self.held
    }

    /// The button for that way goes down: starts going there, or stops if it already does.
    pub fn press(&mut self, way: Way) {
        if self.goes(way) {
            self.stop();
        } else if self.offers(way) {
            self.going = Some(way);
            self.held = true;
        }
    }

    /// The button for that way comes up: after a `tap` the fly goes on, after a longer hold it
    /// stops.
    pub fn release(&mut self, way: Way, tap: bool) {
        if !self.held || self.going != Some(way) {
            return;
        }
        self.held = false;
        if !tap {
            self.stop();
        }
    }

    /// A quick tap on the button for that way.
    #[cfg(test)]
    pub fn toggle(&mut self, way: Way) {
        self.press(way);
        self.release(way, true);
    }

    /// Stops it.
    pub fn stop(&mut self) {
        self.going = None;
        self.held = false;
    }
}

/// Where a climb or a descent ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Leg {
    /// Down to about 50 m above the ground.
    #[default]
    ToFifty,
    /// Down to the ground, the water or a roof.
    ToGround,
    /// Under the water the fly hovers on.
    Dive,
    ToBed,
    /// Up, right under the surface.
    ToSurface,
    OutOfWater,
    /// Up through the clouds to the globe, or over it as high as it goes.
    Up,
}

/// What is round the fly, for the climb.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Around {
    /// How far (m) the fly is above what is under it; `None` while the game holds the controls.
    pub drop_m: Option<f32>,
    pub water: DiveState,
    pub limits: ThrottleLimits,
}

impl Around {
    fn dry(&self) -> bool {
        !self.water.holds_navigation()
    }

    fn leg(&self, way: Way) -> Leg {
        match way {
            Way::Up if self.dry() => Leg::Up,
            Way::Up if self.water.near_surface() => Leg::OutOfWater,
            Way::Up => Leg::ToSurface,
            Way::Down if !self.dry() => Leg::ToBed,
            Way::Down if self.water.on_water => Leg::Dive,
            Way::Down if self.drop_m.is_some_and(|m| m < FIFTY_FROM_M) => Leg::ToGround,
            Way::Down => Leg::ToFifty,
        }
    }

    /// The climb multiple `leg` asks for in a region over a frame of `dt_s`, or `None` at its end.
    fn climb(&self, leg: Leg, dt_s: f32) -> Option<f32> {
        let landed = self.limits.at_floor;
        let drop_m = self.drop_m.unwrap_or(0.0);
        match leg {
            Leg::ToFifty if self.dry() && !landed => descent_multiple(drop_m, dt_s),
            Leg::ToGround if self.dry() && !landed => Some(-1.0),
            // On the water the fly is as low as it goes until the dive begins.
            Leg::Dive if self.water.on_water || self.water.dive.closing() => Some(-1.0),
            Leg::ToBed if !self.dry() && !landed => Some(-SWIM_CLIMB_MULTIPLE),
            Leg::ToSurface
                if self
                    .water
                    .view()
                    .is_some_and(|w| w.depth_m > SURFACE_STOP_M) =>
            {
                Some(SWIM_CLIMB_MULTIPLE)
            }
            Leg::OutOfWater if !self.dry() => Some(SWIM_CLIMB_MULTIPLE),
            Leg::Up if self.dry() => Some(vertical_speed_multiple(f64::from(drop_m)) as f32),
            _ => None,
        }
    }
}

/// The next leg after `leg` under a held button.
fn after(leg: Leg) -> Option<Leg> {
    match leg {
        Leg::ToFifty => Some(Leg::ToGround),
        Leg::Dive => Some(Leg::ToBed),
        Leg::OutOfWater => Some(Leg::Up),
        _ => None,
    }
}

/// What the climb remembers between frames.
#[derive(Default)]
pub(super) struct Climbing {
    was: Option<Way>,
    leg: Leg,
    phase: Option<NavPhase>,
    /// A double-tap started it, and the fly is still on its way to that place.
    for_place: bool,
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

impl Climbing {
    /// Whether a button stopped the climb or turned it round since the last frame.
    pub(super) fn redirected(&self, climb: AutoClimb) -> bool {
        self.was.is_some() && climb.going != self.was
    }

    /// A double-tap sent the fly to a place, where it is to come down.
    pub(super) fn begin_for_place(&mut self, climb: AutoClimb) -> AutoClimb {
        self.for_place |= climb.going != Some(Way::Down);
        self.was = None;
        AutoClimb {
            going: Some(Way::Down),
            ..climb
        }
    }

    /// The fly reached the place it was on its way to.
    pub(super) fn arrived(&mut self) {
        self.for_place = false;
    }

    /// The climb after this frame, whose multiple goes into `asked`. `to_place` is whether the fly
    /// is on its way to a place.
    pub(super) fn step(
        &mut self,
        climb: AutoClimb,
        f: &Frame,
        asked: &mut Asked,
        around: &Around,
        to_place: bool,
    ) -> AutoClimb {
        let before = self.phase.replace(f.phase);
        if let Some(way) = climb.going.filter(|_| climb.going != self.was) {
            // From a hover, as a flight to a place starts.
            asked.throttles.stop();
            self.leg = if to_place {
                Leg::ToFifty
            } else {
                around.leg(way)
            };
        }
        let steered = asked.throttles.climb() != 0.0
            || asked.held.move_local.y != 0.0
            || f.keys.just_pressed(KeyCode::Space)
            || asked.scroll_lines != 0.0
            || asked.travel_s.y != 0.0
            || asked.leave;
        // The player took over on the way to the place. Clouds in between are not the player's doing.
        let given_up =
            self.for_place && !to_place && (f.phase == NavPhase::Globe || f.phase.is_flying());
        self.for_place &= to_place;
        let left = leaves_for_the_globe(before, f.phase) && !climb.held;
        let ended = steered || given_up || f.modal || f.lost_focus || left;
        let mut going = climb.going.filter(|_| !ended);
        if let Some(way) = going
            && !to_place
        {
            let done;
            (asked.climb, done) = self.climb(way, f, around, climb.held);
            if done {
                going = None;
            }
        }
        self.was = going;
        let (up, down) = offers(climb, f, around);
        AutoClimb {
            going,
            held: climb.held && going.is_some(),
            up: up && !to_place,
            down: down && !to_place,
            to_place,
        }
    }

    /// The climb multiple to ask for, if any, and whether the climb is over.
    fn climb(&mut self, way: Way, f: &Frame, around: &Around, held: bool) -> (Option<f32>, bool) {
        match f.view {
            FlightView::Globe if way == Way::Down => (Some(-GLOBE_CLIMB_MULTIPLE), false),
            FlightView::Globe => {
                let there = around.limits.at_ceiling;
                ((!there).then_some(GLOBE_CLIMB_MULTIPLE), there)
            }
            FlightView::Region => {
                let dt_s = f.dt_s as f32;
                let mut climb = around.climb(self.leg, dt_s);
                // A hop through the clouds has the height for now.
                let there = climb.is_none() && f.phase.is_flying();
                if there
                    && held
                    && let Some(next) = after(self.leg)
                {
                    self.leg = next;
                    climb = around.climb(next, dt_s);
                }
                (climb, climb.is_none() && f.phase.is_flying())
            }
            FlightView::Uncontrolled => (None, false),
        }
    }
}

/// Whether there is anywhere to go up, and down.
fn offers(before: AutoClimb, f: &Frame, around: &Around) -> (bool, bool) {
    if f.phase == NavPhase::Globe {
        let globe = f.view == FlightView::Globe;
        return (globe && !around.limits.at_ceiling, globe);
    }
    if !f.phase.is_flying() {
        return (false, false);
    }
    if !around.dry() {
        return if around.water.dive.crossing() {
            (before.up, before.down)
        } else {
            (true, !around.water.at_bed())
        };
    }
    let least_m = if before.down {
        OFFER_UNTIL_M
    } else {
        OFFER_ABOVE_M
    };
    let down = around.water.on_water || around.drop_m.is_some_and(|m| m > least_m);
    (true, down)
}

#[cfg(test)]
#[path = "tests/auto_climb.rs"]
mod tests;
