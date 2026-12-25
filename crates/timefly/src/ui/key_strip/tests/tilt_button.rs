//! The phones' `Tilt to steer` button.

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
    let mut f = over_the_globe(412, 840);
    assert!(shown(&mut f));
    assert_eq!(word(&mut f), "Tilt to steer");
    let ahead = heading(&f);
    tap(&mut f);
    assert_eq!(word(&mut f), "Stop tilting");
    // However it is held first is level.
    hold(&mut f, 50.0, 10.0);
    assert_eq!(heading(&f), ahead);
    hold(&mut f, 50.0, 40.0);
    let flight = f.app.world().resource::<GlobeFlightState>().0;
    let right = ahead.cross(flight.dir);
    assert!(flight.heading.dot(right) > 0.01, "{:?}", flight.heading);
    tap(&mut f);
    assert_eq!(word(&mut f), "Tilt to steer");
    let turned = heading(&f);
    f.run(20);
    assert_eq!(heading(&f), turned);
}

#[test]
fn a_device_that_never_says_how_it_is_held_gets_a_toast() {
    let mut f = over_the_globe(412, 840);
    tap(&mut f);
    // The browser may take its time to ask the player.
    f.run(300);
    assert_eq!(word(&mut f), "Stop tilting");
    let sensor = f.app.world().resource::<TiltSensor>();
    sensor.say(Tilt::Listening(None));
    f.run(300);
    assert_eq!(word(&mut f), "Tilt to steer");
    assert_eq!(f.app.world().resource::<ShotToast>().text(), MISSING_TEXT);
}

#[test]
fn it_keeps_clear_of_the_strip_and_the_column_and_goes_with_the_touch_controls() {
    for (w, h) in [(360, 640), (412, 840), (840, 360), (915, 380), (640, 320)] {
        let mut f = over_the_globe(w, h);
        let button = f.rect_of::<TiltButton>();
        assert!(button.width() >= 44.0 && button.height() >= 44.0);
        let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
        assert_eq!(screen.intersect(button), button, "{w}x{h}");
        let pill = button.inflate(-8.0);
        assert!(pill.intersect(f.row_rect()).is_empty(), "{w}x{h}");
        let column = f.rect_of::<crate::ui::altitude::HudColumn>();
        assert!(pill.intersect(column).is_empty(), "{w}x{h}: {column:?}");
        let word = f.rect_of::<TiltWord>();
        assert!(word.width() > 0.0 && pill.contains(word.min) && pill.contains(word.max));
        f.show(InputKind::Keyboard, World::Globe, false);
        f.settle();
        assert!(!shown(&mut f));
    }
}
