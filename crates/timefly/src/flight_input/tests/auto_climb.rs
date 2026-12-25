//! What starts, holds and ends the climb that flies itself.

use timefly_core::flight::descent::DESCENT_END_M;
use timefly_core::flight::dive::{COVER_S, Column, Dive, Water};

use super::super::tests::decide::frame;
use super::super::{InputState, Throttles, decide_intent, finish_intent};
use super::*;
use crate::application::dive::WaterHere;

fn above(drop_m: f32) -> Around {
    Around {
        drop_m: Some(drop_m),
        ..default()
    }
}

fn high() -> Around {
    above(5_000.0)
}

/// While the game holds the controls.
fn held() -> Around {
    Around::default()
}

fn on_water() -> Around {
    let mut around = above(2.0);
    around.water.on_water = true;
    around
}

/// Swimming `depth_m` deep in 20 m of sea.
fn under(depth_m: f64) -> Around {
    let sea = Column {
        bed_m: -20.0,
        level_m: 0.0,
    };
    Around {
        water: DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(WaterHere::new(sea, Water::Sea, -depth_m)),
            ..default()
        },
        ..held()
    }
}

/// The climb, its memory and the keys, stepped a frame at a time.
struct Flight {
    climb: AutoClimb,
    climbing: Climbing,
    throttles: Throttles,
}

impl Flight {
    /// Going `way` in `view` at `phase`, with `around` about it.
    fn going(way: Way, view: FlightView, phase: NavPhase, around: Around) -> Flight {
        let mut flight = Flight {
            climb: AutoClimb::default(),
            climbing: Climbing::default(),
            throttles: Throttles::default(),
        };
        let keys = ButtonInput::default();
        let mut f = frame(&keys, view);
        f.phase = phase;
        flight.step(&f, &around);
        assert!(flight.climb.offers(way));
        flight.climb.toggle(way);
        let climb = flight.step(&f, &around);
        assert!(if way == Way::Up {
            climb > 0.0
        } else {
            climb < 0.0
        });
        assert_eq!(flight.climb.going(), Some(way));
        flight
    }

    fn on(&self) -> bool {
        self.climb.going().is_some()
    }

    /// The climb the frame asks for.
    fn step(&mut self, f: &Frame, around: &Around) -> f32 {
        let limits = ThrottleLimits::default();
        let mut asked = decide_intent(&mut InputState::default(), f, self.throttles, limits);
        self.climb = self.climbing.step(self.climb, f, &mut asked, around, false);
        let (next, intent) = finish_intent(asked, f, false, limits);
        self.throttles = next;
        let climb = intent.movement.move_local.y;
        if self.on() && climb != 0.0 {
            assert_eq!(intent.climb_held, climb.signum(), "as a held key asks");
        }
        climb
    }
}

fn in_region(way: Way, around: Around) -> Flight {
    Flight::going(way, FlightView::Region, NavPhase::Flying, around)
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
    for way in [Way::Up, Way::Down] {
        for keys in [
            &[KeyCode::ControlLeft, KeyCode::ArrowUp][..],
            &[KeyCode::ControlLeft, KeyCode::ArrowDown],
            &[KeyCode::Space],
            &[KeyCode::Backspace],
        ] {
            let mut flight = in_region(way, high());
            let input = pressed(keys);
            flight.step(&region_frame(&input), &high());
            assert!(!flight.on(), "{way:?} {keys:?}");
        }
        let changes: [fn(&mut Frame); 4] = [
            |f| f.raw_scroll_lines = 1.0,
            |f| f.touch.spread = 0.1,
            |f| f.modal = true,
            |f| f.lost_focus = true,
        ];
        for (k, change) in changes.into_iter().enumerate() {
            let mut flight = in_region(way, high());
            let mut f = region_frame(&quiet);
            change(&mut f);
            flight.step(&f, &high());
            assert!(!flight.on(), "{way:?} {k}");
        }
        // Turning does not.
        let mut flight = in_region(way, high());
        let turn = pressed(&[KeyCode::ArrowLeft]);
        assert!(flight.step(&region_frame(&turn), &high()) != 0.0);
        assert!(flight.on());
    }
}

#[test]
fn it_starts_from_a_hover_whatever_the_throttles_held() {
    let keys = ButtonInput::default();
    let mut flight = in_region(Way::Down, high());
    flight.climb.stop();
    flight.step(&region_frame(&keys), &high());
    flight.throttles.set(2.0, 1.0);
    flight.climb.toggle(Way::Down);
    assert!(flight.step(&region_frame(&keys), &high()) < 0.0);
    assert!(flight.on());
    let held = (flight.throttles.cruise(), flight.throttles.climb());
    assert_eq!(held, (0.0, 0.0));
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
    let game = FlightView::Uncontrolled;
    let over_the_globe = |way| Flight::going(way, FlightView::Globe, NavPhase::Globe, high());
    let mut flight = over_the_globe(Way::Down);
    let climb = flight.step(&at(game, emerging(World::Region)), &held());
    assert_eq!(climb, 0.0);
    assert!(flight.on() && !flight.climb.offers(Way::Down));
    flight.step(&region_frame(&keys), &high());
    assert!(flight.on());
    for over in [climbing, emerging(World::Globe)] {
        for way in [Way::Up, Way::Down] {
            let mut flight = in_region(way, high());
            flight.step(&at(game, over), &held());
            assert!(!flight.on(), "{way:?} {over:?}");
        }
    }
    // A dive called off (its region would not load) does not start over by itself.
    let mut flight = over_the_globe(Way::Down);
    let diving = NavPhase::Diving {
        target: timefly_core::geo::RenderDir(bevy::math::DVec3::X),
        snapshot: timefly_core::deep_time::YearsBp(0.0),
        since_s: 0.0,
        started: false,
    };
    flight.step(&at(FlightView::Globe, diving), &high());
    assert!(flight.on());
    flight.step(&at(FlightView::Globe, NavPhase::Globe), &high());
    assert!(!flight.on());
    // Up, it ends at the globe's ceiling.
    let mut flight = over_the_globe(Way::Up);
    let mut top = high();
    top.limits.at_ceiling = true;
    flight.step(&at(FlightView::Globe, NavPhase::Globe), &top);
    assert!(!flight.on() && !flight.climb.offers(Way::Up));
}

/// Where each tap ends: 50 m, the ground or the water, under it, the bed; and up again right under
/// the surface, then out of the water.
#[test]
fn it_goes_from_stop_to_stop() {
    let keys = ButtonInput::default();
    let f = region_frame(&keys);
    let landed = |mut around: Around| {
        around.limits.at_floor = true;
        around
    };
    let mut flight = in_region(Way::Down, high());
    assert!(flight.step(&f, &above(60.0)) < 0.0);
    assert_eq!(flight.step(&f, &above(DESCENT_END_M)), 0.0);
    assert!(!flight.on() && flight.climb.offers(Way::Down));
    flight.climb.toggle(Way::Down);
    for drop_m in [50.0, 20.0, 2.0] {
        assert_eq!(flight.step(&f, &above(drop_m)), -1.0);
    }
    flight.step(&f, &landed(on_water()));
    assert!(!flight.on() && flight.climb.offers(Way::Down));
    // It rests on the water until the dive begins, and ends under it.
    flight.climb.toggle(Way::Down);
    for around in [on_water(), landed(on_water())] {
        assert_eq!(flight.step(&f, &around), -1.0);
    }
    let mut crossing = held();
    crossing.water.dive = Dive::GoingUnder { elapsed_s: 0.1 };
    flight.step(&f, &crossing);
    assert!(flight.on() && flight.climb.offers(Way::Up));
    crossing.water.dive = Dive::GoingUnder { elapsed_s: COVER_S };
    flight.step(&f, &crossing);
    assert!(!flight.on(), "right under the surface");
    flight.step(&f, &under(0.65));
    assert!(flight.climb.offers(Way::Down));
    flight.climb.toggle(Way::Down);
    assert_eq!(flight.step(&f, &under(0.65)), -SWIM_CLIMB_MULTIPLE);
    flight.step(&f, &landed(under(19.7)));
    assert!(!flight.on() && !flight.climb.offers(Way::Down));
    flight.climb.toggle(Way::Up);
    for depth_m in [19.7, 5.0, 0.5] {
        assert_eq!(flight.step(&f, &under(depth_m)), SWIM_CLIMB_MULTIPLE);
    }
    flight.step(&f, &under(0.38));
    assert!(!flight.on() && flight.climb.offers(Way::Up));
    flight.climb.toggle(Way::Up);
    assert_eq!(flight.step(&f, &under(0.38)), SWIM_CLIMB_MULTIPLE);
    assert_eq!(flight.step(&f, &under(0.25)), SWIM_CLIMB_MULTIPLE);
    flight.step(&f, &on_water());
    assert!(!flight.on() && flight.climb.offers(Way::Up));
}

/// Owner, 2026-12-24: "hold down the ascend/descend buttons to keep ascending/descending & then
/// stop the ascent/descent when they release the button", and after "a quick tap" go on.
#[test]
fn a_held_button_goes_on_past_the_stops_until_it_is_let_go() {
    let keys = ButtonInput::default();
    let f = region_frame(&keys);
    let landed = |mut around: Around| {
        around.limits.at_floor = true;
        around
    };
    let held_at = |way: Way, around: Around| {
        let mut flight = in_region(way, around);
        flight.climb.stop();
        flight.step(&f, &around);
        flight.climb.press(way);
        assert!(flight.step(&f, &around) != 0.0);
        assert!(flight.climb.goes(way) && !flight.climb.runs(way));
        flight
    };
    let mut flight = held_at(Way::Down, high());
    // Past 50 m to the water, where it stays: to go under is a press of its own.
    for drop_m in [60.0, DESCENT_END_M, 20.0, 2.0] {
        assert!(flight.step(&f, &above(drop_m)) < 0.0, "{drop_m}");
    }
    assert_eq!(flight.step(&f, &landed(on_water())), 0.0);
    assert!(!flight.on());
    flight.climb.release(Way::Down, false);
    assert!(!flight.on());

    // Let go, it stops; the other button's release is not its own.
    let mut flight = held_at(Way::Down, high());
    flight.climb.release(Way::Up, false);
    assert!(flight.step(&f, &high()) < 0.0);
    flight.climb.release(Way::Down, false);
    assert_eq!(flight.step(&f, &high()), 0.0);
    assert!(!flight.on());

    // A tap goes on, to 50 m, and a press stops it.
    let mut flight = held_at(Way::Down, high());
    flight.climb.release(Way::Down, true);
    assert!(flight.step(&f, &high()) < 0.0 && flight.climb.runs(Way::Down));
    flight.climb.press(Way::Down);
    flight.climb.release(Way::Down, false);
    assert_eq!(flight.step(&f, &high()), 0.0);
    let mut flight = held_at(Way::Down, high());
    flight.climb.release(Way::Down, true);
    flight.step(&f, &above(DESCENT_END_M));
    assert!(!flight.on());

    // Up, out of the water and on into the air, and on over the globe.
    let mut flight = held_at(Way::Up, under(0.38));
    assert!(flight.step(&f, &on_water()) > 0.0);
    let mut out = frame(&keys, FlightView::Uncontrolled);
    out.phase = NavPhase::Climbing {
        elapsed_s: 0.1,
        centre: None,
    };
    flight.step(&out, &held());
    let mut globe = frame(&keys, FlightView::Globe);
    globe.phase = NavPhase::Globe;
    assert_eq!(flight.step(&globe, &high()), GLOBE_CLIMB_MULTIPLE);
    assert!(flight.on());
}

/// A swipe carried the fly off the water, or over the shallows, before it dived.
#[test]
fn a_plunge_ends_off_the_water() {
    let keys = ButtonInput::default();
    let mut flight = in_region(Way::Down, on_water());
    flight.step(&region_frame(&keys), &above(2.0));
    assert!(!flight.on());
}

/// On the ground there is no descent to offer.
#[test]
fn a_descent_is_offered_down_to_the_ground() {
    let keys = ButtonInput::default();
    let f = region_frame(&keys);
    let mut flight = in_region(Way::Up, high());
    flight.climb.stop();
    let mut offered = |around: Around| {
        flight.step(&f, &around);
        assert!(flight.climb.offers(Way::Up));
        flight.climb.offers(Way::Down)
    };
    assert!(offered(above(0.8)));
    assert!(!offered(above(0.5)));
    assert!(!offered(above(0.8)));
    assert!(offered(above(1.5)));
    assert!(offered(on_water()));
}

/// Owner, 2026-12-24: the buttons fade while the fly is on its way to a double-tapped place.
#[test]
fn it_has_nothing_to_offer_on_the_way_to_a_place() {
    let keys = ButtonInput::default();
    let f = region_frame(&keys);
    let mut flight = in_region(Way::Down, high());
    let mut asked = decide_intent(
        &mut InputState::default(),
        &f,
        Throttles::default(),
        ThrottleLimits::default(),
    );
    let climb = flight
        .climbing
        .step(flight.climb, &f, &mut asked, &high(), true);
    assert_eq!((climb.going(), asked.climb), (Some(Way::Down), None));
    for way in [Way::Up, Way::Down] {
        assert!(climb.to_place() && !climb.useful(way) && !climb.goes(way));
        let mut tapped = climb;
        tapped.toggle(way);
        assert_eq!(tapped, climb);
    }
    flight.climb = climb;
    assert!(flight.step(&f, &high()) < 0.0);
    assert!(flight.climb.goes(Way::Down) && flight.climb.useful(Way::Up));
}

#[test]
fn a_button_that_offers_nothing_does_nothing() {
    let mut climb = AutoClimb::default();
    climb.toggle(Way::Up);
    climb.toggle(Way::Down);
    assert_eq!(climb.going(), None);
}
