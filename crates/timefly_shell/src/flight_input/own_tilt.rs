//! How long the player's own tilt of the view lasts (owner, 2026-12-27). A moving fly turns its
//! camera to the way it goes, which on a phone undid within a second what two fingers had just
//! done. A view tilted by touch stays as it is until the fly has stopped, and while the phone
//! steers ([`super::tilt`]) the view is the phone's. Mouse and keys leave it to the camera.
//!
//! Near the ground ([`super::low`]) a moving fly's camera always takes its own angle, straight
//! ahead.

use bevy::prelude::*;

use super::{FlightIntent, FlightView, Frame, ThrottleLimits, low};

/// The fly has stopped once it stands this long (s) with no finger down: short swipes one after
/// another are one flight.
const STOPPED_S: f32 = 1.0;

/// Whether the player's own tilt lasts, between frames.
#[derive(Debug, Default)]
pub(super) struct OwnTilt {
    kept: bool,
    /// The fly has moved since.
    moved: bool,
    still_s: f32,
}

impl OwnTilt {
    /// Whether the view keeps its tilt this frame, in which the fly does as `intent` says.
    pub fn step(&mut self, f: &Frame, intent: &FlightIntent, limits: ThrottleLimits) -> bool {
        match f.view {
            // The globe's camera has a tilt of its own.
            FlightView::Globe => *self = Self::default(),
            FlightView::Uncontrolled => {}
            FlightView::Region => {
                let moving = intent.movement.move_local != Vec3::ZERO || intent.scroll_lines != 0.0;
                let tilted = f.touch.look.y != 0.0;
                self.after(tilted, moving, f.touch.down, f.dt_s as f32);
                if moving && low(f, limits) {
                    *self = Self::default();
                }
            }
        }
        self.kept || f.tilt.is_some()
    }

    fn after(&mut self, tilted: bool, moving: bool, finger_down: bool, dt_s: f32) {
        if tilted {
            *self = Self {
                kept: true,
                ..default()
            };
        }
        if !self.kept {
            return;
        }
        if moving {
            self.moved = true;
        }
        if moving || finger_down {
            self.still_s = 0.0;
        } else if self.moved {
            self.still_s += dt_s;
            if self.still_s >= STOPPED_S {
                *self = Self::default();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT_S: f32 = 0.1;

    /// `(tilted, moving, finger down)` for `s`.
    fn go(own: &mut OwnTilt, (tilted, moving, down): (bool, bool, bool), s: f32) -> bool {
        for _ in 0..(s / DT_S).round() as u32 {
            own.after(tilted, moving, down, DT_S);
        }
        own.kept
    }

    const TILT: (bool, bool, bool) = (true, false, true);
    const FLY: (bool, bool, bool) = (false, true, false);
    const REST: (bool, bool, bool) = (false, false, false);
    const HOLD: (bool, bool, bool) = (false, false, true);

    #[test]
    fn a_tilt_lasts_until_the_fly_stops() {
        let mut own = OwnTilt::default();
        assert!(!go(&mut own, FLY, 1.0), "nothing tilted");
        assert!(go(&mut own, TILT, 0.3));
        // Tilted in place, it waits for the next flight, however long that takes.
        assert!(go(&mut own, REST, 60.0));
        assert!(go(&mut own, FLY, 30.0));
        // Between two swipes, or under a finger held still.
        assert!(go(&mut own, REST, 0.5));
        assert!(go(&mut own, FLY, 0.5));
        assert!(go(&mut own, REST, 0.8));
        assert!(go(&mut own, HOLD, 5.0));
        assert!(!go(&mut own, REST, 1.2), "it stopped");
        assert!(!go(&mut own, FLY, 1.0));
    }

    #[test]
    fn a_new_tilt_starts_over() {
        let mut own = OwnTilt::default();
        go(&mut own, TILT, 0.2);
        go(&mut own, FLY, 1.0);
        go(&mut own, REST, 0.5);
        assert!(go(&mut own, TILT, 0.2));
        assert!(go(&mut own, REST, 5.0), "not flown since");
    }
}
