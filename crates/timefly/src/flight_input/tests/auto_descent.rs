//! What starts, holds and ends the descent that flies itself.

use timefly_core::flight::altitudes::DIVE_ALTITUDE_KM;
use timefly_core::flight::descent::DESCENT_END_M;

use super::super::tests::decide::frame;
use super::super::{InputState, ThrottleLimits, Throttles, decide_intent, finish_intent};
use super::*;

const HIGH_M: f32 = 5_000.0;

/// The descent, its memory and the keys, stepped a frame at a time.
struct Flight {
    descent: AutoDescent,
    descending: Descending,
    throttles: Throttles,
}

impl Flight {
    /// Under way in `view` at `phase`.
    fn descending(view: FlightView, phase: NavPhase) -> Flight {
        let mut flight = Flight {
            descent: AutoDescent::default(),
            descending: Descending::default(),
            throttles: Throttles::default(),
        };
        let keys = ButtonInput::default();
        let mut f = frame(&keys, view);
        f.phase = phase;
        flight.step(&f, Some(HIGH_M));
        assert!(flight.descent.offered());
        flight.descent.toggle();
        assert!(flight.step(&f, Some(HIGH_M)) < 0.0 && flight.descent.on());
        flight
    }

    /// The climb the frame asks for.
    fn step(&mut self, f: &Frame, drop_m: Option<f32>) -> f32 {
        let limits = ThrottleLimits::default();
        let mut asked = decide_intent(&mut InputState::default(), f, self.throttles, limits);
        self.descent = self
            .descending
            .step(self.descent, f, &mut asked, drop_m, false);
        let (next, intent) = finish_intent(asked, f, false, limits);
        self.throttles = next;
        intent.movement.move_local.y
    }
}

fn in_region() -> Flight {
    Flight::descending(FlightView::Region, NavPhase::Flying)
}

fn region_frame(keys: &ButtonInput<KeyCode>) -> Frame<'_> {
    Frame {
        phase: NavPhase::Flying,
        ..frame(keys, FlightView::Region)
    }
}

#[test]
fn a_climb_or_descent_of_the_players_own_ends_it() {
    let quiet = ButtonInput::default();
    let pressed = |keys: &[KeyCode]| {
        let mut input = ButtonInput::default();
        for &key in keys {
            input.press(key);
        }
        input
    };
    for keys in [
        &[KeyCode::ControlLeft, KeyCode::ArrowUp][..],
        &[KeyCode::ControlLeft, KeyCode::ArrowDown],
        &[KeyCode::Space],
        &[KeyCode::Backspace],
    ] {
        let mut flight = in_region();
        let input = pressed(keys);
        flight.step(&region_frame(&input), Some(HIGH_M));
        assert!(!flight.descent.on(), "{keys:?}");
    }
    let changes: [fn(&mut Frame); 3] = [
        |f| f.raw_scroll_lines = 1.0,
        |f| f.modal = true,
        |f| f.lost_focus = true,
    ];
    for (k, change) in changes.into_iter().enumerate() {
        let mut flight = in_region();
        let mut f = region_frame(&quiet);
        change(&mut f);
        flight.step(&f, Some(HIGH_M));
        assert!(!flight.descent.on(), "{k}");
    }
    // Turning does not.
    let mut flight = in_region();
    assert!(flight.step(&region_frame(&pressed(&[KeyCode::ArrowLeft])), Some(HIGH_M)) < 0.0);
    assert!(flight.descent.on());
}

#[test]
fn it_starts_from_a_hover_whatever_the_throttles_held() {
    let keys = ButtonInput::default();
    let mut flight = in_region();
    flight.descent.stop();
    flight.step(&region_frame(&keys), Some(HIGH_M));
    flight.throttles.set(2.0, 1.0);
    flight.descent.toggle();
    assert!(flight.step(&region_frame(&keys), Some(HIGH_M)) < 0.0);
    assert!(flight.descent.on());
    assert_eq!(
        (flight.throttles.cruise(), flight.throttles.climb()),
        (0.0, 0.0)
    );
}

#[test]
fn it_waits_while_the_game_holds_the_controls_and_ends_over_the_globe() {
    let keys = ButtonInput::default();
    let at = |view, phase| Frame {
        phase,
        ..frame(&keys, view)
    };
    let emerging = |world| NavPhase::Emerging {
        world,
        elapsed_s: 0.5,
    };
    let climbing = NavPhase::Climbing {
        elapsed_s: 0.1,
        centre: None,
    };
    let held = FlightView::Uncontrolled;
    let globe_m = Some((DIVE_ALTITUDE_KM * 1e3) as f32);
    let mut flight = Flight::descending(FlightView::Globe, NavPhase::Globe);
    assert_eq!(flight.step(&at(held, emerging(World::Region)), None), 0.0);
    assert!(flight.descent.on() && !flight.descent.offered());
    flight.step(&region_frame(&keys), Some(HIGH_M));
    assert!(flight.descent.on());
    for over in [climbing, emerging(World::Globe)] {
        let mut flight = in_region();
        flight.step(&at(held, over), None);
        assert!(!flight.descent.on(), "{over:?}");
    }
    // A dive called off (its region would not load) does not start over by itself.
    let mut flight = Flight::descending(FlightView::Globe, NavPhase::Globe);
    let diving = NavPhase::Diving {
        target: timefly_core::geo::RenderDir(bevy::math::DVec3::X),
        snapshot: timefly_core::deep_time::YearsBp(0.0),
        since_s: 0.0,
        started: false,
    };
    flight.step(&at(FlightView::Globe, diving), globe_m);
    assert!(flight.descent.on());
    flight.step(&at(FlightView::Globe, NavPhase::Globe), globe_m);
    assert!(!flight.descent.on());
}

/// Offered from well above its end, and no longer once there: no blinking in between.
#[test]
fn the_offer_does_not_blink_near_its_end() {
    let keys = ButtonInput::default();
    let f = region_frame(&keys);
    let mut flight = in_region();
    flight.descent.stop();
    let mut offered = |drop_m| {
        flight.step(&f, drop_m);
        flight.descent.offered()
    };
    assert!(offered(Some(60.0)));
    assert!(!offered(Some(DESCENT_END_M)));
    assert!(!offered(Some(60.0)));
    assert!(offered(Some(80.0)));
    // In the water.
    assert!(!offered(None));
}

#[test]
fn it_ends_in_the_water() {
    let keys = ButtonInput::default();
    let mut flight = in_region();
    flight.step(&region_frame(&keys), None);
    assert!(!flight.descent.on());
}
