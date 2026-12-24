//! The touchscreens' `Descend` button beside the strip whose gestures it adds to.

use super::*;
use crate::flight_input::AutoDescent;
use crate::ui::descend::{DESCEND_TEXT, DescendButton, DescendWord, STOP_TEXT};

/// The fixture flying the globe, where a descent is always on offer.
fn over_the_globe(width: u32, height: u32) -> Fixture {
    let mut f = Fixture::new_sized(width, height);
    f.app
        .add_plugins(FlightInputPlugin)
        .init_resource::<PointerOverUi>()
        .add_systems(PreUpdate, track_pointer_over_ui);
    f.show(InputKind::Touch, World::Globe, false);
    f
}

fn shown(f: &mut Fixture) -> bool {
    let button = f.single::<DescendButton>();
    f.app.world().get::<Node>(button).unwrap().display != Display::None
}

fn word(f: &mut Fixture) -> String {
    let word = f.single::<DescendWord>();
    f.app.world().get::<Text>(word).unwrap().0.clone()
}

fn tap(f: &mut Fixture, at: Vec2) {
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

#[test]
fn a_tap_starts_the_descent_and_another_stops_it() {
    let mut f = over_the_globe(412, 840);
    assert!(shown(&mut f));
    assert_eq!(word(&mut f), DESCEND_TEXT);
    let on = |f: &Fixture| f.app.world().resource::<AutoDescent>().on();
    let at = f.rect_of::<DescendButton>().center();
    tap(&mut f, at);
    assert!(on(&f));
    assert_eq!(word(&mut f), STOP_TEXT);
    tap(&mut f, at);
    assert!(!on(&f));
    assert_eq!(word(&mut f), DESCEND_TEXT);
    // The world under the button took neither tap.
    assert_eq!(
        f.app.world().resource::<FlightIntent>().look_delta,
        Vec2::ZERO
    );
}

#[test]
fn it_shows_with_the_gestures_only() {
    let mut f = over_the_globe(412, 840);
    assert!(shown(&mut f));
    f.show(InputKind::Keyboard, World::Globe, false);
    assert!(!shown(&mut f));
    f.show(InputKind::Touch, World::Globe, false);
    assert!(shown(&mut f));
    // Under a screen the strip hides, and so does the button.
    f.app.insert_resource(CreditsOpen(true));
    f.settle();
    assert!(!shown(&mut f));
}

/// On a phone held either way, the button is a thumb's size, on screen and clear of the strip.
#[test]
fn it_is_clear_of_the_strip_on_a_phone() {
    for (w, h) in [(360, 640), (412, 840), (840, 360), (915, 380)] {
        let mut f = over_the_globe(w, h);
        let button = f.rect_of::<DescendButton>();
        let strip = f.row_rect();
        let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
        assert!(button.width() >= 48.0 && button.height() >= 48.0);
        assert_eq!(screen.intersect(button), button, "{w}x{h}");
        assert!(
            button.max.y < strip.min.y,
            "{w}x{h}: {button:?} over {strip:?}"
        );
        // The word fits.
        let word = f.rect_of::<DescendWord>();
        assert!(word.width() > 0.0 && button.contains(word.min) && button.contains(word.max));
    }
}
