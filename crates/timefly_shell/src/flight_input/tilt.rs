//! Steering by tipping the phone (owner, 2026-12-24: "use the accelerometer to allow direct
//! manipulation of direction"), switched on with `crate::ui::tilt_button`.
//!
//! - **Level** is however the phone is held as it is switched on, or as the screen turns round.
//!   Which edge of the phone is up then says which way the page is turned: a browser may not
//!   ([`Reading::screen_deg`]). Lying flat, the phone steers once it is lifted, unless the browser
//!   says that the page is turned.
//! - **Tipped to a side**, or turned like a wheel, it turns the fly that way, faster the further
//!   it is tipped. The hand's small sways turn nothing.
//! - **Tipped forward or back**, it tilts the view down or up exactly as far, as if the world
//!   were seen through the phone.
use bevy::prelude::*;

use crate::device_tilt::Reading;

/// Tipped to a side by less than this (degrees), the phone is level...
const SWAY_DEG: f32 = 4.0;
/// ...and by this it turns the fly as fast as the keys do.
const FULL_DEG: f32 = 30.0;
/// Smooths out the hand's trembling (time constant, s).
const SMOOTH_S: f32 = 0.08;
/// The tap that switches it on moves the phone, and so does turning it round: what it is held at
/// this long (s) after is level.
const SETTLE_S: f32 = 0.4;
/// Up lies this near the screen's own left or right (of 1): forward and back mean nothing then.
const ON_EDGE: f32 = 0.3;
/// The page's top points down by more than this (of 1): it was turned round, though the browser may
/// not say so.
const UPSIDE_DOWN: f32 = 0.5;

#[derive(Copy, Clone, Debug)]
struct Held {
    /// [`Reading::up`], smoothed.
    up: Vec3,
    /// What the browser says of how the page is turned.
    screen_deg: u16,
    /// How it is turned.
    page_deg: u16,
    /// How far to the right it was tipped (radians) when level.
    level: f32,
    settling_s: f32,
}

/// How the phone is held, between frames, while it steers.
#[derive(Debug, Default)]
pub(super) struct Tipped(Option<Held>);

/// What a frame's tipping asks for.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(super) struct Steer {
    /// As the keys' (`FlightAxes::turn`): 1 to the right.
    pub turn: f32,
    /// How far up the view tilts (radians).
    pub look_up: f32,
}

impl Tipped {
    pub fn step(&mut self, reading: Option<Reading>, dt_s: f32) -> Steer {
        let Some(reading) = reading else {
            self.0 = None;
            return Steer::default();
        };
        let screen_deg = reading.screen_deg;
        let held = match &mut self.0 {
            Some(held)
                if held.screen_deg == screen_deg && reading.up(held.page_deg).y > -UPSIDE_DOWN =>
            {
                held
            }
            started => {
                // Sideways, 0 may mean anything.
                let said = (screen_deg != 0).then_some(screen_deg);
                *started = reading.page_deg().or(said).map(|page_deg| {
                    let up = reading.up(page_deg);
                    Held {
                        up,
                        screen_deg,
                        page_deg,
                        level: to_right(up),
                        settling_s: SETTLE_S,
                    }
                });
                return Steer::default();
            }
        };
        let up = reading.up(held.page_deg);
        let before = held.up;
        held.up = before
            .lerp(up, 1.0 - (-dt_s / SMOOTH_S).exp())
            .normalize_or(up);
        if held.settling_s > 0.0 {
            held.settling_s -= dt_s;
            held.level = to_right(held.up);
            return Steer::default();
        }
        let on_edge = before.yz().length().min(held.up.yz().length()) < ON_EDGE;
        Steer {
            turn: turn(to_right(held.up) - held.level),
            look_up: if on_edge {
                0.0
            } else {
                held.up.yz().angle_to(before.yz())
            },
        }
    }
}

/// How far the phone is tipped to its right (radians).
fn to_right(up: Vec3) -> f32 {
    -up.x.clamp(-1.0, 1.0).asin()
}

/// Gentle near level, for small corrections.
fn turn(by: f32) -> f32 {
    let past = (by.abs().to_degrees() - SWAY_DEG) / (FULL_DEG - SWAY_DEG);
    past.clamp(0.0, 1.0).powf(1.5) * by.signum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT_S: f32 = 0.02;

    /// Held `beta` and `gamma` for `s`: the last frame's turn, and how far the view tilted (degrees).
    fn hold(tipped: &mut Tipped, beta: f64, gamma: f64, screen: u16, s: f32) -> (f32, f32) {
        let reading = Reading::new(beta, gamma, screen);
        let (mut turn, mut up) = (0.0, 0.0_f32);
        for _ in 0..(s / DT_S) as u32 {
            let steer = tipped.step(reading, DT_S);
            turn = steer.turn;
            up += steer.look_up.to_degrees();
        }
        (turn, up)
    }

    fn level(beta: f64, gamma: f64) -> Tipped {
        let mut tipped = Tipped::default();
        assert_eq!(hold(&mut tipped, beta, gamma, 0, 1.0), (0.0, 0.0));
        tipped
    }

    #[test]
    fn tipping_to_a_side_turns_that_way_and_faster_the_further() {
        for beta in [20.0, 40.0, 70.0] {
            let turns = [-60.0, -25.0, -12.0, 0.0, 12.0, 25.0, 60.0]
                .map(|gamma| hold(&mut level(beta, 0.0), beta, gamma, 0, 1.0).0);
            assert!(turns.is_sorted(), "{beta}: {turns:?}");
            assert_eq!(turns[3], 0.0);
            assert!(turns[4] >= 0.0 && turns[5] > turns[4]);
            assert_eq!(turns[0], -turns[6]);
        }
        let mut tipped = level(40.0, 0.0);
        assert_eq!(hold(&mut tipped, 40.0, 4.0, 0, 1.0).0, 0.0, "a sway");
        assert_eq!(hold(&mut level(20.0, 0.0), 20.0, 45.0, 0, 1.0).0, 1.0);
        // Held askew from the start, askew is level.
        let mut askew = level(40.0, 15.0);
        assert!(hold(&mut askew, 40.0, 0.0, 0, 1.0).0 < 0.0);
    }

    #[test]
    fn tipping_forward_or_back_tilts_the_view_as_far() {
        // Past upright too, as in bed.
        for (from, to) in [(45.0, 20.0), (45.0, 80.0), (80.0, 120.0), (20.0, -5.0)] {
            let mut tipped = level(from, 0.0);
            let (turn, up) = hold(&mut tipped, to, 0.0, 0, 1.0);
            assert!(
                (f64::from(up) - (to - from)).abs() < 0.1,
                "{from} {to}: {up}"
            );
            assert_eq!(turn, 0.0);
            let back = hold(&mut tipped, from, 0.0, 0, 1.0).1;
            assert!((up + back).abs() < 0.1, "{up} {back}");
        }
    }

    #[test]
    fn turning_the_screen_round_starts_level_again() {
        let mut tipped = level(45.0, 0.0);
        // Turned onto its left side: a turn, until the page turns with it.
        assert!(hold(&mut tipped, 0.0, -45.0, 0, 0.2).0 < 0.0);
        assert_eq!(hold(&mut tipped, 0.0, -45.0, 90, 1.0), (0.0, 0.0));
        // Upside down for the phone, right side up for the page: tipped back the view looks up.
        assert!(hold(&mut tipped, 0.0, -65.0, 90, 1.0).1 > 19.0);
        // Its right edge, for the player, is the bottom of the phone.
        assert!(hold(&mut tipped, 25.0, -45.0, 90, 1.0).0 > 0.0);
    }

    /// Owner, 2026-12-25: "when I tilt downward (or upward) the fly just turns to the right!" The
    /// phone was held sideways, and the browser may have said that the page was not turned.
    #[test]
    fn held_sideways_it_steers_the_same_whatever_the_browser_says() {
        for (side, page) in [(-1.0, 90), (1.0, 270)] {
            for said in [0, 90, 270] {
                // From leaning back and from nearly upright: down, and up.
                for (from, to) in [(50.0, 25.0), (50.0, 80.0), (85.0, 60.0)] {
                    let mut tipped = Tipped::default();
                    assert_eq!(hold(&mut tipped, 0.0, side * from, said, 1.0), (0.0, 0.0));
                    let (turn, up) = hold(&mut tipped, 0.0, side * to, said, 1.0);
                    assert!(
                        turn.abs() < 1e-3,
                        "{page}, said {said}, {from} {to}: {turn}"
                    );
                    assert!(
                        (f64::from(up) - (to - from)).abs() < 0.1,
                        "{page}, said {said}, {from} {to}: {up}"
                    );
                }
                // Turned like a wheel to the right: the phone's bottom edge, or its top, goes down.
                let mut tipped = Tipped::default();
                hold(&mut tipped, 0.0, side * 50.0, said, 1.0);
                let right = hold(&mut tipped, -side * 25.0, side * 50.0, said, 1.0).0;
                assert!(right > 0.3, "{page}, said {said}: {right}");
            }
        }
    }

    #[test]
    fn turned_upside_down_it_starts_level_again_unasked() {
        let mut tipped = Tipped::default();
        hold(&mut tipped, 0.0, -50.0, 90, 1.0);
        // The browser says 90 either way.
        hold(&mut tipped, 0.0, 50.0, 90, 1.0);
        let (turn, up) = hold(&mut tipped, 0.0, 30.0, 90, 1.0);
        assert!(turn.abs() < 1e-3 && (up + 20.0).abs() < 0.3, "{turn} {up}");
    }

    #[test]
    fn lying_flat_it_waits_to_be_lifted_unless_the_browser_says_how_it_is_turned() {
        let mut tipped = Tipped::default();
        assert_eq!(hold(&mut tipped, 0.0, -5.0, 0, 1.0), (0.0, 0.0));
        assert!(tipped.0.is_none());
        hold(&mut tipped, 0.0, -40.0, 0, 1.0);
        let (turn, up) = hold(&mut tipped, 0.0, -60.0, 0, 1.0);
        assert!(turn.abs() < 1e-3 && (up - 20.0).abs() < 0.3, "{turn} {up}");
        let mut told = Tipped::default();
        hold(&mut told, 0.0, -5.0, 90, 1.0);
        assert!(hold(&mut told, 0.0, -25.0, 90, 1.0).1 > 19.0);
    }

    #[test]
    fn switched_off_it_forgets_level() {
        let mut tipped = level(45.0, 0.0);
        assert!(hold(&mut tipped, 45.0, 30.0, 0, 1.0).0 > 0.0);
        assert_eq!(tipped.step(None, DT_S), Steer::default());
        assert_eq!(hold(&mut tipped, 45.0, 30.0, 0, 1.0), (0.0, 0.0));
    }
}
