//! The phones' `Enable tilt to steer` button.

use super::*;
use crate::application::flight::GlobeFlightState;
use crate::device_tilt::{Reading, Tilt, TiltSensor};
use crate::ui::tilt_button::{MISSING_TEXT, TiltButton, TiltWord};

fn over_the_globe(width: u32, height: u32) -> Fixture {
    let mut f = Fixture::new_sized(width, height);
    f.app
        .add_plugins(crate::globe_flight::GlobeFlightPlugin)
        .init_resource::<PointerOverUi>()
        .add_systems(PreUpdate, track_pointer_over_ui);
    f.show(InputKind::Touch, World::Globe, false);
    f
}

fn tap(f: &mut Fixture) {
    let at = f.rect_of::<TiltButton>().center();
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        let touch = TouchInput {
            phase,
            position: at,
            window: f.window,
            force: None,
            id: 7,
        };
        f.app.world_mut().write_message(WindowEvent::from(touch));
        f.touch(7, phase, at);
    }
    f.settle();
}

fn hold(f: &mut Fixture, beta: f64, gamma: f64) {
    let reading = Reading::new(beta, gamma, 0);
    f.app
        .world()
        .resource::<TiltSensor>()
        .say(Tilt::Listening(reading));
    f.run(50);
}

fn word(f: &mut Fixture) -> String {
    let word = f.single::<TiltWord>();
    f.app.world().get::<Text>(word).unwrap().0.clone()
}

fn shown(f: &mut Fixture) -> bool {
    let button = f.single::<TiltButton>();
    f.app.world().get::<Node>(button).unwrap().display != Display::None
}

fn heading(f: &Fixture) -> bevy::math::DVec3 {
    f.app.world().resource::<GlobeFlightState>().0.heading
}

#[test]
fn a_tap_lets_tipping_the_phone_steer_until_the_next() {
    let mut f = over_the_globe(915, 380);
    assert!(shown(&mut f));
    assert_eq!(word(&mut f), "Enable tilt to steer");
    let ahead = heading(&f);
    tap(&mut f);
    assert_eq!(word(&mut f), "Disable tilt to steer");
    // However it is held first is level.
    hold(&mut f, 50.0, 10.0);
    assert_eq!(heading(&f), ahead);
    hold(&mut f, 50.0, 40.0);
    let flight = f.app.world().resource::<GlobeFlightState>().0;
    let right = ahead.cross(flight.dir);
    assert!(flight.heading.dot(right) > 0.01, "{:?}", flight.heading);
    tap(&mut f);
    assert_eq!(word(&mut f), "Enable tilt to steer");
    let turned = heading(&f);
    f.run(20);
    assert_eq!(heading(&f), turned);
}

#[test]
fn a_device_that_never_says_how_it_is_held_gets_a_toast() {
    let mut f = over_the_globe(915, 380);
    tap(&mut f);
    // The browser may take its time to ask the player.
    f.run(300);
    assert_eq!(word(&mut f), "Disable tilt to steer");
    let sensor = f.app.world().resource::<TiltSensor>();
    sensor.say(Tilt::Listening(None));
    f.run(300);
    assert_eq!(word(&mut f), "Enable tilt to steer");
    assert_eq!(f.app.world().resource::<ShotToast>().text(), MISSING_TEXT);
}

#[test]
fn it_is_at_the_top_centre_and_goes_with_the_touch_controls() {
    for (w, h) in [(640, 320), (667, 375), (740, 330), (840, 360), (915, 380)] {
        let mut f = over_the_globe(w, h);
        assert!(shown(&mut f));
        let button = f.rect_of::<TiltButton>();
        assert!(button.width() >= 44.0 && button.height() >= 44.0);
        let off_centre = button.center().x - w as f32 * 0.5;
        // The position beside the compass takes some of the middle of a narrow screen.
        let most = match w {
            ..700 => 60.0,
            700..800 => 10.0,
            _ => 1.0,
        };
        assert!(off_centre.abs() < most, "{w}x{h}: {button:?}");
        let pill = button.inflate(-8.0);
        assert!(pill.min.y > 0.0 && pill.max.y < 50.0, "{pill:?}");
        let column = f.single::<crate::ui::altitude::HudColumn>();
        let lines = f.app.world().get::<Children>(column).unwrap().to_vec();
        for line in lines.into_iter().map(|line| f.rect(line)) {
            assert!(
                pill.intersect(line).is_empty(),
                "{w}x{h}: {pill:?} {line:?}"
            );
        }
        let word = f.rect_of::<TiltWord>();
        assert!(word.width() > 0.0 && pill.contains(word.min) && pill.contains(word.max));
        tap(&mut f);
        let word = f.rect_of::<TiltWord>();
        assert!(pill.contains(word.min) && pill.contains(word.max));
        tap(&mut f);
        f.show(InputKind::Keyboard, World::Globe, false);
        f.settle();
        assert!(!shown(&mut f));
    }
}

/// Owner, 2026-12-24: "only display it in landscape mode".
#[test]
fn held_upright_there_is_no_button_and_the_phone_steers_nothing() {
    assert!(!shown(&mut over_the_globe(412, 840)));
    let mut f = over_the_globe(915, 380);
    tap(&mut f);
    hold(&mut f, 50.0, 0.0);
    let window = f.window;
    let turn_round = |f: &mut Fixture, w: f32, h: f32| {
        let mut window = f.app.world_mut().get_mut::<Window>(window).unwrap();
        window.resolution.set(w, h);
        f.settle();
    };
    turn_round(&mut f, 380.0, 915.0);
    assert!(!shown(&mut f));
    let ahead = heading(&f);
    hold(&mut f, 50.0, 40.0);
    assert_eq!(heading(&f), ahead);
    // Turned back it steers on, from a new level.
    turn_round(&mut f, 915.0, 380.0);
    assert!(shown(&mut f));
    assert_eq!(word(&mut f), "Disable tilt to steer");
    hold(&mut f, 50.0, 40.0);
    assert_eq!(heading(&f), ahead);
    hold(&mut f, 50.0, 0.0);
    assert_ne!(heading(&f), ahead);
}
