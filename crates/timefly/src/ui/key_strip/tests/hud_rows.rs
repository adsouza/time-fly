//! The HUD's column beside the buttons at the top centre, where a place has a long name or the
//! phone's text is set large (which gives the page a smaller window).

use super::*;
use crate::audio::SoundSettings;
use crate::ui::altitude::{Altitude, FlyAltitude, HudColumn};
use crate::ui::climb_buttons::ClimbButton;
use crate::ui::fps::CornerReadout;
use crate::ui::hud_rows::HudRow;
use crate::ui::position::{HeadingText, PositionText};
use crate::ui::sound_panel::{SoundButton, SoundPanel, SoundPanelOpen};
use crate::ui::tilt_button::TiltButton;

const COUNTRY: &str = "46.50° N  10.00° E · Santa Cruz de la Sierra\nBolivia";
const PAST: &str = "46.50° N  10.00° E (then) · Constantinople\nByzantine Empire\nOccupied by \
                    the Latin Empire, a crusader state, 1204–1261\nRoman Empire\nByzantium";

fn over(place: &str, width: u32, height: u32) -> Fixture {
    let mut f = Fixture::new_sized(width, height);
    f.app.init_resource::<SoundSettings>();
    f.show(InputKind::Touch, World::Globe, false);
    let column = f.single::<HudColumn>();
    // As on the web, where there is a location button.
    let world = f.app.world_mut();
    world.spawn((
        HudRow::Location,
        Node {
            width: px(32),
            height: px(32),
            ..default()
        },
        ChildOf(column),
    ));
    // The top-right corner's readouts, as wide as they get.
    let button = crate::ui::CORNER_BUTTON_PX;
    let named = crate::ui::fps::names_the_api(width as f32, height as f32);
    let size_px = if named { 168.0 } else { 109.0 };
    let readouts = [(75.0, button.x + 6.0), (size_px, 0.0), (142.0, 0.0)];
    for (i, (wide, right)) in readouts.into_iter().enumerate() {
        world.spawn((
            CornerReadout,
            Node {
                position_type: PositionType::Absolute,
                top: px(16.0 + 24.0 * i as f32),
                right: px(16.0 + right),
                width: px(wide),
                height: px(button.y),
                ..default()
            },
        ));
    }
    let mut texts = world.query_filtered::<&mut Text, With<PositionText>>();
    texts.single_mut(world).unwrap().0 = place.to_string();
    let mut texts = world.query_filtered::<&mut Text, With<HeadingText>>();
    texts.single_mut(world).unwrap().0 = "NNW 340°".to_string();
    let mut texts = world.query_filtered::<&mut Text, With<HudRow>>();
    texts.single_mut(world).unwrap().0 = "Altitude 9500 km".to_string();
    world.insert_resource(FlyAltitude(Some(Altitude::Kilometres(9500.0))));
    // The altitude refreshes, and shows, twice a second.
    f.run(40);
    f
}

fn row(f: &mut Fixture, row: HudRow) -> Vec<Rect> {
    let world = f.app.world_mut();
    let mut rows = world.query::<(Entity, &HudRow)>();
    let found: Vec<_> = rows.iter(world).filter(|r| *r.1 == row).collect();
    let found: Vec<_> = found.into_iter().map(|r| r.0).collect();
    found.into_iter().map(|e| f.rect(e)).collect()
}

fn all<C: Component>(f: &mut Fixture) -> Vec<Rect> {
    let world = f.app.world_mut();
    let mut found = world.query_filtered::<Entity, With<C>>();
    let found: Vec<_> = found.iter(world).collect();
    found.into_iter().map(|e| f.rect(e)).collect()
}

/// What lies where it shouldn't with `place` on a screen of this size.
fn misplaced(place: &str, w: u32, h: u32) -> Vec<String> {
    let mut f = over(place, w, h);
    let mut wrong = Vec::new();
    let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
    let strip = f.row_rect();
    let root = f.single::<KeyStrip>();
    let hints = *f.app.world().get::<Visibility>(root).unwrap() != Visibility::Hidden;

    let mut column = Vec::new();
    for kind in [
        HudRow::Line,
        HudRow::Place,
        HudRow::Cruise,
        HudRow::Compass,
        HudRow::Location,
    ] {
        column.extend(
            row(&mut f, kind)
                .into_iter()
                .map(|r| (format!("{kind:?}"), r)),
        );
    }
    let buttons = all::<ClimbButton>(&mut f);
    column.extend(
        buttons
            .iter()
            .map(|b| ("button".to_string(), b.inflate(-8.0))),
    );
    assert_eq!(column.len(), 8);
    for (name, rect) in &column {
        if rect.is_empty() || screen.intersect(*rect) != *rect {
            wrong.push(format!("{name} {rect:?} is not on the screen"));
        }
        if hints && rect.max.y >= strip.min.y {
            wrong.push(format!("{name} {rect:?} is on the strip {strip:?}"));
        }
    }

    let sound = f.rect_of::<SoundButton>().inflate(-8.0);
    let mut all_of_it = column;
    all_of_it.push(("loudspeaker".to_string(), sound));
    if w > h {
        let tilt = f.rect_of::<TiltButton>().inflate(-8.0);
        assert!((sound.center().x - tilt.center().x).abs() < 1.0);
        all_of_it.push(("tilt button".to_string(), tilt));
    }
    // A long place's lines may reach the polygon count where there is no room at all.
    let mut corner = all::<CornerReadout>(&mut f);
    corner.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
    corner.truncate(if w < 317 { 1 } else { 3 });
    all_of_it.extend(corner.iter().map(|r| ("corner".to_string(), *r)));
    for (i, (name, rect)) in all_of_it.iter().enumerate() {
        for (other, another) in &all_of_it[..i] {
            if !rect.intersect(*another).is_empty() {
                wrong.push(format!("{name} {rect:?} is on {other} {another:?}"));
            }
        }
    }

    f.app.insert_resource(SoundPanelOpen(true));
    f.settle();
    let sliders = f.rect_of::<SoundPanel>();
    if sliders.is_empty() || screen.intersect(sliders) != sliders {
        wrong.push(format!("the sliders {sliders:?} are not on the screen"));
    }
    if !sliders.intersect(sound).is_empty() {
        wrong.push(format!(
            "the sliders {sliders:?} are on the button {sound:?}"
        ));
    }
    wrong
}

/// Owner, 2026-12-25: "the compass appears to the right of the other stuff in the top left corner
/// & so overlaps the sound icon", on a phone held upright with its text set larger.
#[test]
fn nothing_lies_over_the_sound_button_or_anything_else() {
    let sizes = [
        (275, 520),
        (294, 557),
        (317, 600),
        (360, 640),
        (412, 780),
        (610, 220),
        (640, 320),
        (704, 255),
        (740, 330),
        (840, 360),
        (915, 310),
        (915, 332),
        (915, 412),
    ];
    let mut wrong = Vec::new();
    for (w, h) in sizes {
        for place in ["46.50° N  10.00° E", COUNTRY, PAST] {
            let lines = place.lines().count();
            let here = misplaced(place, w, h);
            wrong.extend(here.iter().map(|m| format!("{w}x{h}, {lines} lines: {m}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_buttons_are_at_the_top_centre_where_there_is_room() {
    for (w, h) in [(360, 640), (412, 780), (740, 330), (915, 332), (915, 412)] {
        for place in ["46.50° N  10.00° E", COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let sound = f.rect_of::<SoundButton>().center();
            assert!((sound.x - w as f32 * 0.5).abs() < 5.0, "{w}x{h}: {sound:?}");
            assert!(sound.y < 70.0, "{w}x{h}: {sound:?}");
        }
    }
}

/// Owner, 2026-12-25: "I'm also not sure why we can't just have it be below the other stuff on the
/// left".
#[test]
fn held_upright_the_compass_stays_below_the_other_lines() {
    let mut without_hints = Vec::new();
    for (w, h) in [(275, 520), (294, 557), (317, 600), (360, 640), (412, 780)] {
        for place in ["46.50° N  10.00° E", COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let compass = row(&mut f, HudRow::Compass)[0];
            assert!(compass.min.x < 20.0, "{w}x{h}: {compass:?}");
            for button in all::<ClimbButton>(&mut f) {
                assert!(compass.min.y >= button.inflate(-8.0).max.y);
            }
            let time = f.rect_of::<SliderRoot>();
            let location = row(&mut f, HudRow::Location)[0];
            assert!(
                location.max.y < time.min.y,
                "{w}x{h}: {location:?} {time:?}"
            );
            let strip = f.single::<KeyStrip>();
            if *f.app.world().get::<Visibility>(strip).unwrap() == Visibility::Hidden {
                without_hints.push(w);
            }
        }
    }
    // The hints go only where they are in the way.
    assert!(without_hints.contains(&275), "{without_hints:?}");
    assert!(without_hints.iter().all(|w| *w < 360), "{without_hints:?}");
}

#[test]
fn with_the_keyboard_the_column_is_as_it_was() {
    let mut f = over(COUNTRY, 915, 332);
    let compass = row(&mut f, HudRow::Compass)[0];
    assert!(compass.min.x > 100.0);
    f.show(InputKind::Keyboard, World::Globe, false);
    f.run(8);
    let compass = row(&mut f, HudRow::Compass)[0];
    assert!(compass.min.x < 20.0, "{compass:?}");
    assert!(compass.min.y > row(&mut f, HudRow::Cruise)[0].max.y);
}
