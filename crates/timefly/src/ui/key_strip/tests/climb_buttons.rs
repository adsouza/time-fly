//! The touchscreens' `Ascend` and `Descend` buttons beside the strip whose gestures they add to.

use super::*;
use crate::flight_input::{AutoClimb, Way};
use crate::ui::altitude::HudColumn;
use crate::ui::climb_buttons::{ClimbButton, ClimbRow, ClimbWord, FADED, Part, Pill};

/// The fixture flying the globe below its greatest height, where both ways are on offer.
fn over_the_globe(width: u32, height: u32) -> Fixture {
    let mut f = Fixture::new_sized(width, height);
    f.app
        .add_plugins(FlightInputPlugin)
        .init_resource::<PointerOverUi>()
        .add_systems(PreUpdate, track_pointer_over_ui);
    f.show(InputKind::Touch, World::Globe, false);
    f
}

fn button(f: &mut Fixture, way: Way) -> Entity {
    let world = f.app.world_mut();
    let mut all = world.query::<(Entity, &ClimbButton)>();
    all.iter(world).find(|(_, b)| b.way == way).unwrap().0
}

fn word_of(f: &mut Fixture, way: Way) -> Entity {
    let world = f.app.world_mut();
    let mut all = world.query::<(Entity, &ClimbWord)>();
    all.iter(world).find(|(_, w)| w.0 == way).unwrap().0
}

fn pill_of(f: &mut Fixture, way: Way) -> Entity {
    let world = f.app.world_mut();
    let mut all = world.query_filtered::<(Entity, &Part), With<Pill>>();
    all.iter(world).find(|(_, p)| p.way == way).unwrap().0
}

fn shown(f: &mut Fixture) -> bool {
    let row = f.single::<ClimbRow>();
    f.app.world().get::<Node>(row).unwrap().display != Display::None
}

/// The HUD column's row called `name`.
fn line(f: &mut Fixture, name: &str) -> Entity {
    let column = f.single::<HudColumn>();
    let world = f.app.world();
    let rows = world.get::<Children>(column).unwrap();
    rows.iter()
        .find(|e| world.get::<Name>(*e).is_some_and(|n| n.as_str() == name))
        .unwrap()
}

fn word(f: &mut Fixture, way: Way) -> String {
    let word = word_of(f, way);
    f.app.world().get::<Text>(word).unwrap().0.clone()
}

fn tap(f: &mut Fixture, way: Way) {
    let button = button(f, way);
    let at = f.rect(button).center();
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
fn a_tap_starts_it_and_another_stops_it() {
    let going = |f: &Fixture| f.app.world().resource::<AutoClimb>().going();
    for (way, reads, other) in [
        (Way::Up, "Ascend", Way::Down),
        (Way::Down, "Descend", Way::Up),
    ] {
        let mut f = over_the_globe(412, 840);
        assert!(shown(&mut f));
        assert_eq!(word(&mut f, way), reads);
        tap(&mut f, way);
        assert_eq!(going(&f), Some(way));
        assert_eq!(word(&mut f, way), "Stop");
        // The other turns it round.
        assert_ne!(word(&mut f, other), "Stop");
        tap(&mut f, other);
        assert_eq!(going(&f), Some(other));
        assert_eq!(word(&mut f, way), reads);
        tap(&mut f, other);
        assert_eq!(going(&f), None);
        // The world under the buttons took none of the taps.
        let intent = f.app.world().resource::<FlightIntent>();
        assert_eq!(intent.look_delta, Vec2::ZERO);
    }
}

/// Owner, 2026-12-24: "at the most zoomed out globe level the ascend button should fade out".
#[test]
fn a_button_with_nowhere_to_go_fades_and_does_nothing() {
    use timefly_core::flight::altitudes::GLOBE_MAX_ALTITUDE_KM;

    use crate::flight_input::ThrottleLimits;

    let mut f = over_the_globe(412, 840);
    let look = |f: &mut Fixture, way| {
        let (button, word, pill) = (button(f, way), word_of(f, way), pill_of(f, way));
        let world = f.app.world();
        let opacity = world.get::<ClimbButton>(button).unwrap().opacity;
        let panel = world.get::<BackgroundColor>(pill).unwrap().0.alpha();
        let text = world.get::<TextColor>(word).unwrap().0.alpha();
        let behind = world.get::<BackgroundColor>(word).unwrap().0.alpha();
        assert_eq!(behind, 0.0, "the word stays readable");
        (opacity, panel, text)
    };
    f.run(60);
    let clear = look(&mut f, Way::Up);
    assert_eq!(clear.0, 1.0);
    f.app
        .insert_resource(ThrottleLimits::globe(GLOBE_MAX_ALTITUDE_KM));
    f.run(60);
    let faded = look(&mut f, Way::Up);
    assert!((faded.0 - FADED).abs() < 1e-3);
    assert!(faded.1 < 0.5 * clear.1 && faded.2 < 0.5 * clear.2);
    assert!(shown(&mut f));
    assert_eq!(look(&mut f, Way::Down), clear);
    tap(&mut f, Way::Up);
    assert_eq!(f.app.world().resource::<AutoClimb>().going(), None);
    assert_eq!(word(&mut f, Way::Up), "Ascend");
    f.app.insert_resource(ThrottleLimits::default());
    f.run(60);
    assert_eq!(look(&mut f, Way::Up), clear);
}

#[test]
fn at_the_surface_of_the_water_they_say_so() {
    use timefly_core::flight::dive::{Column, Dive, Water};

    use crate::application::dive::{DiveState, WaterHere};

    let mut f = over_the_globe(412, 840);
    let mut read = |state: DiveState| {
        f.app.insert_resource(state);
        f.settle();
        (word(&mut f, Way::Up), word(&mut f, Way::Down))
    };
    let (up, down) = read(DiveState {
        on_water: true,
        ..default()
    });
    assert_eq!((up.as_str(), down.as_str()), ("Ascend", "Plunge"));
    let sea = Column {
        bed_m: -20.0,
        level_m: 0.0,
    };
    for (y_m, reads) in [(-0.4, "Surface"), (-0.65, "Surface"), (-5.0, "Ascend")] {
        let (up, down) = read(DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(WaterHere::new(sea, Water::Sea, y_m)),
            ..default()
        });
        assert_eq!((up.as_str(), down.as_str()), (reads, "Descend"), "{y_m}");
    }
}

#[test]
fn they_show_with_the_gestures_only() {
    let compass_top = |f: &mut Fixture| {
        let compass = line(f, "Compass rose");
        f.rect(compass).min.y
    };
    let mut f = over_the_globe(412, 840);
    assert!(shown(&mut f));
    let below_them = compass_top(&mut f);
    f.show(InputKind::Keyboard, World::Globe, false);
    assert!(!shown(&mut f));
    // Hidden, they leave the column no gap.
    assert!(compass_top(&mut f) < below_them - 28.0);
    f.show(InputKind::Touch, World::Globe, false);
    assert!(shown(&mut f));
    // Under a screen the strip hides, and so do the buttons.
    f.app.insert_resource(CreditsOpen(true));
    f.settle();
    assert!(!shown(&mut f));
}

/// On a phone held either way, the buttons take a thumb's tap, cover little (owner, 2026-12-24:
/// "small enough so they don't obscure too much"), and sit "in the top left area, right below the
/// Climb status", clear of each other, of the compass and of the strip.
#[test]
fn they_sit_right_below_the_climb_line_on_a_phone() {
    for (w, h) in [(360, 640), (412, 840), (840, 360), (915, 380)] {
        let mut f = over_the_globe(w, h);
        let strip = f.row_rect();
        let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
        let climb = line(&mut f, "Climb throttle");
        let climb = f.rect(climb);
        let compass = line(&mut f, "Compass rose");
        let compass = f.rect(compass);
        assert!(!compass.is_empty() && !climb.is_empty());
        let [up, down] = [Way::Up, Way::Down].map(|way| {
            let of = (
                button(&mut f, way),
                pill_of(&mut f, way),
                word_of(&mut f, way),
            );
            let (button, pill, word) = (f.rect(of.0), f.rect(of.1), f.rect(of.2));
            assert!(button.width() >= 44.0 && button.height() >= 44.0);
            assert!(pill.width() <= 80.0 && pill.height() <= 28.0, "{pill:?}");
            assert!(button.contains(pill.min) && button.contains(pill.max));
            assert_eq!(screen.intersect(button), button, "{w}x{h}");
            assert!(climb.max.y < pill.min.y && pill.min.y < climb.max.y + 8.0);
            assert!(pill.max.y < compass.min.y && compass.max.y < strip.min.y);
            // The word fits.
            assert!(word.width() > 0.0 && pill.contains(word.min) && pill.contains(word.max));
            (button, pill)
        });
        assert!(up.0.max.x <= down.0.min.x + 0.01, "{up:?} {down:?}");
        assert!((up.1.min.x - climb.min.x).abs() < 0.01, "{up:?} {climb:?}");
    }
}
