//! The HUD's column beside the buttons at the top centre, and the line that names the place, where
//! that has a long name or the phone's text is set large (which gives the page a smaller window).

use super::*;
use crate::audio::SoundSettings;
use crate::globe::political::FlightCaption;
use crate::ui::altitude::{Altitude, FlyAltitude, HudColumn};
use crate::ui::caption::{CaptionLine, CaptionLineText};
use crate::ui::climb_buttons::ClimbButton;
use crate::ui::fps::CornerReadout;
use crate::ui::hints_tab::HintsTab;
use crate::ui::hud_rows::HudRow;
use crate::ui::position::{HeadingText, PositionText};
use crate::ui::slider::AgeLabel;
use crate::ui::sound_panel::{SoundButton, SoundPanel, SoundPanelOpen};
use crate::ui::tilt_button::TiltButton;
use crate::ui::wider_names::{TapTarget, WiderNames, WiderNamesRoom};

/// A place as the HUD shows it: its latitude and longitude, town and states.
#[derive(Clone, Copy)]
struct Named {
    at: &'static str,
    town: Option<&'static str>,
    states: &'static str,
    history: &'static [&'static str],
}

const SEA: Named = Named {
    at: "46.50° N  10.00° E",
    town: None,
    states: "",
    history: &[],
};
const COUNTRY: Named = Named {
    // As wide as they get.
    at: "88.88° N  168.88° W",
    town: Some("Santa Cruz de la Sierra"),
    states: "Bolivia",
    history: &[],
};
const PAST: Named = Named {
    at: "41.01° N  128.98° W (then)",
    town: Some("Constantinople"),
    states: "Occupied by the Latin Empire, a crusader state, 1204–1261",
    history: &["Byzantine Empire", "Roman Empire since 330", "Byzantium"],
};

fn over(place: Named, width: u32, height: u32) -> Fixture {
    let mut f = Fixture::new_sized(width, height);
    f.app.init_resource::<SoundSettings>();
    f.app.insert_resource(FlightCaption {
        place: place.town.map(str::to_owned),
        jurisdictions: place.states.to_owned(),
        history: place.history.iter().map(|s| s.to_string()).collect(),
    });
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
    let polygons_px = if crate::ui::fps::counts_in_full(width as f32) {
        142.0
    } else {
        100.0
    };
    let under = crate::ui::fps::goes_under_the_buttons(width as f32, width > height);
    for (row, wide) in [(0, 75.0), (1, size_px), (2, polygons_px)] {
        let at = crate::ui::fps::readout_place(row, under);
        world.spawn((
            CornerReadout,
            Node {
                position_type: PositionType::Absolute,
                top: px(at.y),
                right: px(at.x),
                width: px(wide),
                height: px(button.y),
                ..default()
            },
        ));
    }
    let mut texts = world.query_filtered::<&mut Text, With<PositionText>>();
    texts.single_mut(world).unwrap().0 = place.at.to_string();
    for mut visibility in world
        .query_filtered::<&mut Visibility, With<HudRow>>()
        .iter_mut(world)
    {
        *visibility = Visibility::Visible;
    }
    let mut texts = world.query_filtered::<&mut Text, With<HeadingText>>();
    texts.single_mut(world).unwrap().0 = "NNW 340°".to_string();
    let mut texts = world.query_filtered::<&mut Text, (With<HudRow>, Without<PositionText>)>();
    texts.single_mut(world).unwrap().0 = "Altitude 9500 km".to_string();
    world.insert_resource(FlyAltitude(Some(Altitude::Kilometres(9500.0))));
    // The altitude refreshes, and shows, twice a second.
    f.run(40);
    f
}

/// What shows of the tab that puts the hints away, without the room round it.
fn tab_rect(f: &mut Fixture) -> Rect {
    let mut tab = f.rect_of::<HintsTab>();
    if !tab.is_empty() {
        assert!(tab.max.y <= f.rect_of::<TimeSlider>().min.y, "{tab:?}");
        tab.min += Vec2::new(18.0, 14.0);
        tab.max.y -= 2.0;
    }
    tab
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
fn misplaced(place: Named, w: u32, h: u32) -> Vec<String> {
    let mut f = over(place, w, h);
    let mut wrong = Vec::new();
    let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
    let strip = f.row_rect();
    let root = f.single::<KeyStrip>();
    let hints = *f.app.world().get::<Visibility>(root).unwrap() != Visibility::Hidden;

    let mut column = Vec::new();
    for kind in [
        HudRow::Compass,
        HudRow::Place,
        HudRow::Cruise,
        HudRow::Altitude,
        HudRow::Climb,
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
        // On low screens the compass goes.
        if name == "Compass" && w > h && rect.is_empty() {
            continue;
        }
        if rect.is_empty() || screen.intersect(*rect) != *rect {
            wrong.push(format!("{name} {rect:?} is not on the screen"));
        }
        if hints && !rect.intersect(strip).is_empty() {
            wrong.push(format!("{name} {rect:?} is on the strip {strip:?}"));
        }
    }

    let sound = f.rect_of::<SoundButton>().inflate(-8.0);
    let mut all_of_it = column;
    all_of_it.push(("loudspeaker".to_string(), sound));
    if w > h {
        let tilt = f.rect_of::<TiltButton>().inflate(-8.0);
        // Beside it (owner, 2026-12-25), but where the readouts are in the way.
        let beside = sound.min.x > tilt.max.x && sound.min.y == tilt.min.y;
        assert_eq!(beside, w >= 610, "{w}x{h}: {sound:?} {tilt:?}");
        all_of_it.push(("tilt button".to_string(), tilt));
    }
    let caption = f.rect_of::<CaptionLine>();
    if place.states.is_empty() != (caption.is_empty() && !wider_names_show(&mut f)) {
        wrong.push(format!("no caption: {caption:?}"));
    }
    let line = f.single::<CaptionLine>();
    let no_room = f.app.world().get::<Visibility>(line) == Some(&Visibility::Hidden);
    if no_room && h > 300 {
        wrong.push("the caption found no room".to_string());
    }
    if !caption.is_empty() && !no_room {
        if screen.intersect(caption) != caption || caption.height() < 19.0 {
            wrong.push(format!("the caption {caption:?} is not on the screen"));
        }
        all_of_it.push(("caption".to_string(), caption));
        if hints {
            all_of_it.push(("strip".to_string(), strip));
        }
    }
    // The era is in the track.
    let track = f.rect_of::<TimeSlider>();
    let era = f.rect_of::<AgeLabel>();
    if era.is_empty() || track.intersect(era) != era {
        wrong.push(format!("the era {era:?} is not in the track {track:?}"));
    }
    all_of_it.push(("track".to_string(), track));
    all_of_it.push(("hints tab".to_string(), tab_rect(&mut f)));
    let corner = all::<CornerReadout>(&mut f);
    all_of_it.extend(corner.iter().map(|r| ("corner".to_string(), *r)));
    // The link and camera buttons.
    let links = Vec2::new(w as f32 - crate::ui::left_of_corner_buttons(2) + 6.0, 16.0);
    let links = Rect::from_corners(links, Vec2::new(w as f32 - 16.0, 36.0));
    all_of_it.push(("corner buttons".to_string(), links));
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
    if w > h && corner.iter().any(|r| !r.intersect(sliders).is_empty()) {
        wrong.push(format!("the sliders {sliders:?} are on the readouts"));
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
        (568, 320),
        (610, 220),
        (640, 320),
        (704, 255),
        (740, 330),
        (800, 280),
        (840, 360),
        (915, 310),
        (915, 332),
        (915, 412),
    ];
    let mut wrong = Vec::new();
    for (w, h) in sizes {
        for place in [SEA, COUNTRY, PAST] {
            let here = misplaced(place, w, h);
            let at = place.at;
            wrong.extend(here.iter().map(|m| format!("{w}x{h}, {at}: {m}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_buttons_are_at_the_top_centre_where_there_is_room() {
    for (w, h) in [(360, 640), (412, 780), (740, 330), (915, 332), (915, 412)] {
        for place in [SEA, COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let sound = if w > h {
                f.rect_of::<TiltButton>().center()
            } else {
                f.rect_of::<SoundButton>().center()
            };
            assert!(
                (sound.x - w as f32 * 0.5).abs() < 10.0,
                "{w}x{h}: {sound:?}"
            );
            assert!(sound.y < 70.0, "{w}x{h}: {sound:?}");
        }
    }
}

/// Owner, 2026-12-25: where the hints take three rows, "left align the 3 hints on the left" and
/// "align the left sides of all the hints in the right column", or its right sides where the screen
/// is too narrow for that.
#[test]
fn three_rows_of_hints_are_two_columns() {
    for (w, h, columns) in [
        (275, 520, None),
        (317, 600, Some(JustifySelf::End)),
        (360, 780, Some(JustifySelf::Start)),
        (412, 780, Some(JustifySelf::Start)),
        (740, 330, None),
        (915, 412, None),
    ] {
        let mut f = over(SEA, w, h);
        let strip = f.rect_of::<KeyStrip>();
        let hints = f.hint_rects();
        assert_eq!(f.display() == Display::Grid, columns.is_some(), "{w}x{h}");
        let Some(columns) = columns else {
            continue;
        };
        assert_eq!((hints.len(), f.rows()), (6, 3), "{w}x{h}");
        let same = |a: f32, b: f32| (a - b).abs() <= 1.0;
        let edge = hints[1..].iter().step_by(2);
        let edge = edge.map(|hint| hint.max.x).fold(0.0, f32::max);
        assert!(same(edge, strip.max.x), "{w}x{h}: {edge}");
        for pair in hints.chunks(2) {
            let (left, right) = (pair[0], pair[1]);
            assert!(same(left.min.x, strip.min.x), "{w}x{h}: {left:?}");
            assert!(
                left.max.x + 5.0 < right.min.x,
                "{w}x{h}: {left:?} {right:?}"
            );
            assert!(
                if columns == JustifySelf::Start {
                    same(right.min.x, hints[1].min.x)
                } else {
                    same(right.max.x, strip.max.x)
                },
                "{w}x{h}: {right:?}"
            );
        }
    }
    // Turning the phone goes back to rows in the middle.
    let mut f = over(SEA, 412, 780);
    f.resize(915);
    f.settle();
    assert_eq!((f.display(), f.rows()), (Display::Flex, 1));
}

/// Owner, 2026-12-25: "When the lat/long text needs to wrap then we shouldn't leave unused extra
/// padding on the right."
#[test]
fn a_position_on_two_lines_has_no_empty_room_beside_it() {
    let mut on_two = 0;
    for (w, h) in [(275, 520), (317, 600), (412, 780), (704, 255), (915, 332)] {
        for place in [SEA, COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let position = row(&mut f, HudRow::Place)[0];
            let text = f.single::<PositionText>();
            let text = f.app.world().get::<Text>(text).unwrap().0.clone();
            assert_eq!(text.contains('\n'), position.height() > 22.0, "{w}x{h}");
            if text.contains('\n') {
                on_two += 1;
                // As wide as `128.98° W (then)`.
                assert!(position.width() < 130.0, "{w}x{h}: {position:?}");
            }
        }
    }
    assert!(on_two > 3, "{on_two}");
}

/// Owner, 2026-12-25: the compass "at the top", clear of the loudspeaker however long the position
/// is, and "all the altitude UI is grouped together below the 2D position UI".
#[test]
fn held_upright_the_compass_is_first_and_the_altitude_is_with_the_buttons() {
    let mut without_hints = Vec::new();
    for (w, h) in [(275, 520), (294, 557), (317, 600), (360, 640), (412, 780)] {
        for place in [SEA, COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let compass = row(&mut f, HudRow::Compass)[0];
            assert!(compass.min.x < 20.0, "{w}x{h}: {compass:?}");
            let position = row(&mut f, HudRow::Place)[0];
            let cruise = row(&mut f, HudRow::Cruise)[0];
            assert!(position.min.y >= compass.max.y && cruise.min.y >= position.max.y);
            let altitude = row(&mut f, HudRow::Altitude)[0].min.y;
            assert!(altitude >= cruise.max.y);
            for button in all::<ClimbButton>(&mut f) {
                assert!(altitude < button.inflate(-8.0).min.y);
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
    assert!(without_hints.iter().all(|w| *w < 360), "{without_hints:?}");
}

/// Owner, 2026-12-25: "In landscape mode the compass rose should be in the very top left corner & if
/// there's insufficient vertical space then the lat/long & cruise speed boxes should go to its
/// right." And: "we should keep the hints visible & get rid of the compass if we need space", with
/// the altitude in its corner.
#[test]
fn held_sideways_the_position_goes_beside_the_compass_and_then_the_compass_goes() {
    for (w, h, has_compass) in [
        (610, 220, false),
        (640, 320, true),
        (704, 255, false),
        (740, 330, true),
        (800, 280, true),
        (840, 360, true),
        (915, 310, true),
        (915, 332, true),
        (915, 412, true),
    ] {
        for place in [SEA, COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let compass = row(&mut f, HudRow::Compass)[0];
            let position = row(&mut f, HudRow::Place)[0];
            let cruise = row(&mut f, HudRow::Cruise)[0];
            let altitude = row(&mut f, HudRow::Altitude)[0];
            let climb = row(&mut f, HudRow::Climb)[0];
            assert_eq!(!compass.is_empty(), has_compass, "{w}x{h}");
            let first = if has_compass { compass } else { altitude };
            assert!((first.min - Vec2::splat(16.0)).length() < 1.0, "{w}x{h}");
            assert_eq!(altitude.min.x, climb.min.x, "{w}x{h}: {altitude:?}");
            assert!(cruise.min.y >= position.max.y, "{w}x{h}: {cruise:?}");
            // However high the screen is.
            assert!((position.min.y - first.min.y).abs() < 0.5, "{w}x{h}");
            assert!(position.min.x > first.max.x, "{w}x{h}: {position:?}");
            assert!(cruise.min.x == position.min.x, "{w}x{h}: {cruise:?}");
            // `(then)` goes on a second line only where there is no room for it.
            let one_line = position.height() < 22.0;
            let then = place.at.contains("then") && w <= 840;
            assert_eq!(one_line, !then, "{w}x{h}: {position:?}");
            assert!(!strip_hidden(&mut f), "{w}x{h}");
        }
    }
}

/// Owner, 2026-12-25: "we always need to have some uncluttered space in the center of the screen".
#[test]
fn held_sideways_the_middle_of_the_screen_is_clear() {
    for (w, h) in [(640, 320), (704, 255), (740, 330), (915, 310), (915, 332)] {
        for place in [SEA, COUNTRY, PAST] {
            let mut f = over(place, w, h);
            let line = f.single::<CaptionLine>();
            let seen = f.app.world().get::<Visibility>(line) != Some(&Visibility::Hidden);
            let line = f.rect(line);
            let mut below = f.row_rect().min.y;
            if seen && !line.is_empty() {
                below = below.min(line.min.y);
            }
            let above = f.rect_of::<SoundButton>().inflate(-8.0).max.y;
            assert!(below - above > 75.0, "{w}x{h}: {above} to {below}");
        }
    }
}

/// Owner, 2026-12-25: "When the hints do not fit into 1 row on landscape then we should split them
/// evenly across the 2 rows".
#[test]
fn two_rows_of_hints_have_as_many_each() {
    for (w, h, rows) in [
        (640, 320, 2),
        (704, 255, 2),
        (740, 330, 2),
        (800, 280, 1),
        (915, 332, 1),
    ] {
        let mut f = over(SEA, w, h);
        let hints = f.hint_rects();
        assert_eq!(f.rows(), rows, "{w}x{h}");
        if rows == 1 {
            continue;
        }
        let strip = f.rect_of::<KeyStrip>();
        for row in hints.chunks(3) {
            let level = |r: &Rect| (r.center().y - row[0].center().y).abs() < 1.0;
            assert!(row.iter().all(level), "{w}x{h}: {row:?}");
            let middle = (row[0].min.x + row[2].max.x) * 0.5;
            assert!((middle - strip.center().x).abs() < 1.0, "{w}x{h}: {row:?}");
        }
    }
    // The keys too.
    let mut f = Fixture::new(900);
    let hints = f.hint_rects();
    assert_eq!((f.rows(), hints.len()), (2, 12));
    assert!((hints[5].center().y - hints[0].center().y).abs() < 1.0);
    assert!(hints[6].min.y > hints[5].max.y);
}

/// The compass comes back, and the hints go back to the middle, as the window grows again.
#[test]
fn turning_back_to_a_higher_screen_brings_the_compass_back() {
    let mut f = over(SEA, 610, 220);
    for (w, h, has_compass) in [(915, 412, true), (610, 220, false), (840, 360, true)] {
        f.height = h;
        f.resize(w);
        f.run(12);
        let compass = row(&mut f, HudRow::Compass)[0];
        assert_eq!(!compass.is_empty(), has_compass, "{w}x{h}");
        let strip = f.rect_of::<KeyStrip>();
        assert_eq!(strip.min.x < 17.0, has_compass, "{w}x{h}: {strip:?}");
    }
}

#[test]
fn with_the_keyboard_the_position_is_back_under_the_compass() {
    let mut f = over(COUNTRY, 915, 332);
    let left = |f: &mut Fixture| row(f, HudRow::Place)[0].min.x;
    assert!(left(&mut f) > 100.0);
    f.show(InputKind::Keyboard, World::Globe, false);
    f.run(8);
    assert!(left(&mut f) < 20.0);
    let compass = row(&mut f, HudRow::Compass)[0];
    let position = row(&mut f, HudRow::Place)[0];
    assert!(position.min.y >= compass.max.y, "{position:?}");
}

fn wider_names_show(f: &mut Fixture) -> bool {
    let name = f.single::<WiderNames>();
    let hidden = f.app.world().get::<Visibility>(name) == Some(&Visibility::Hidden);
    !hidden && !f.rect(name).is_empty()
}

/// What the line above the slider says, if it shows.
fn above(f: &mut Fixture) -> Option<String> {
    let shown = !f.rect_of::<CaptionLine>().is_empty();
    let text = f.single::<CaptionLineText>();
    let text = f.app.world().get::<Text>(text).unwrap().0.clone();
    shown.then_some(text)
}

/// Owner, 2026-12-25: the most relevant name "in the usual caption spot above the control hints",
/// and the less specific ones "at the very bottom of the screen, below the slider".
#[test]
fn the_most_local_name_goes_above_the_time_slider_and_the_others_below() {
    let suzhou = Named {
        town: Some("Suzhou"),
        states: "Jiangsu · China",
        ..SEA
    };
    for (w, h) in [(275, 520), (412, 780), (740, 330), (1280, 720)] {
        let mut f = over(suzhou, w, h);
        assert!(wider_names_show(&mut f), "{w}x{h}");
        let name = f.single::<WiderNames>();
        assert_eq!(
            f.app.world().get::<Text>(name).unwrap().0,
            "Jiangsu · China"
        );
        assert_eq!(above(&mut f).as_deref(), Some("Suzhou"));
        // Between the labels and below the track.
        let name = f.rect(name);
        assert!((name.center().x - w as f32 * 0.5).abs() < 12.0, "{name:?}");
        assert!(name.min.y >= f.rect_of::<TimeSlider>().max.y, "{name:?}");
    }
    // One name alone goes above.
    let bolivia = Named {
        states: "Bolivia",
        ..SEA
    };
    let mut f = over(bolivia, 412, 780);
    assert!(!wider_names_show(&mut f));
    assert_eq!(above(&mut f).as_deref(), Some("Bolivia"));
    // The lowest screens have no room above, so every name goes below.
    for (w, h) in [(610, 220), (704, 255)] {
        let mut f = over(suzhou, w, h);
        let name = f.single::<WiderNames>();
        assert_eq!(
            f.app.world().get::<Text>(name).unwrap().0,
            "Suzhou · Jiangsu · China"
        );
    }
    // Short names stay in the middle beside the column.
    let mut f = over(COUNTRY, 740, 330);
    let line = f.single::<CaptionLineText>();
    let line = f.rect(line);
    assert!((line.center().x - 370.0).abs() < 1.0, "{line:?}");
    // Nothing at sea.
    let mut f = over(SEA, 412, 780);
    assert!(!wider_names_show(&mut f));
    assert_eq!(above(&mut f), None);
}

/// Owner, 2026-12-25: "Can we also stop splitting the current year indicator across 2 lines?"
#[test]
fn the_year_takes_one_line() {
    for (w, h) in [(275, 520), (317, 600), (360, 640), (412, 780)] {
        let mut f = over(SEA, w, h);
        for age in [0.0, 35.0, 97.0, 426.0, 576.0, 21_000.0, 300_000.0] {
            f.app.insert_resource(crate::time::GlobeTime::at(
                timefly_core::deep_time::YearsBp(age),
            ));
            f.settle();
            let label = f.rect_of::<AgeLabel>();
            assert!(label.height() < 30.0, "{w}x{h}, {age}: {label:?}");
        }
    }
}

/// Owner, 2026-12-25: a name too long for the room shrinks to half, wraps onto two lines, then ends
/// in an ellipsis, and a tap on that shows it in full above the slider for three seconds.
#[test]
fn a_name_too_long_for_its_room_shrinks_wraps_and_is_cut() {
    let shown = |f: &mut Fixture| {
        let name = f.single::<WiderNames>();
        let (rect, room) = (f.rect(name), f.rect_of::<WiderNamesRoom>());
        assert!(wider_names_show(f));
        assert!(rect.width() <= room.width() + 0.5, "{rect:?} {room:?}");
        assert!(rect.height() < 18.0, "{rect:?}");
        assert!(rect.min.y >= f.rect_of::<TimeSlider>().max.y);
        let world = f.app.world();
        let FontSize::Px(size) = world.get::<TextFont>(name).unwrap().font_size else {
            panic!("a size in pixels");
        };
        let text = world.get::<Text>(name).unwrap().0.replace('\n', " ");
        (text, size)
    };
    let named = |states| Named {
        town: Some("Ur"),
        states,
        ..SEA
    };

    let mut f = over(named("Santa Cruz de la Sierra Oeste"), 275, 520);
    let (text, size) = shown(&mut f);
    assert_eq!(text, "Santa Cruz de la Sierra Oeste");
    assert!((6.5..13.0).contains(&size), "{size}");

    let long = "Occupied by the Latin Empire, 1204–1261 CE";
    let mut f = over(named(long), 275, 520);
    assert_eq!(shown(&mut f), (long.to_string(), 6.5));
    assert_eq!(above(&mut f).as_deref(), Some("Ur"));

    let longer = "Occupied by the Latin Empire, a crusader state of the Fourth Crusade, 1204–1261, \
                  and by others after that";
    let mut f = over(named(longer), 275, 520);
    let (text, size) = shown(&mut f);
    assert!(text.ends_with('…') && size == 6.5, "{text} {size}");
    assert!(text.chars().count() > 30, "{text}");
    assert!(longer.starts_with(text.trim_end_matches('…')), "{text}");
    assert_eq!(above(&mut f).as_deref(), Some("Ur"));
    let at = f.rect_of::<TapTarget>().center();
    super::sound_panel::tap(&mut f, at);
    assert_eq!(above(&mut f).as_deref(), Some(longer));
    f.run(100);
    assert_eq!(above(&mut f).as_deref(), Some(longer));
    f.run(60);
    assert_eq!(above(&mut f).as_deref(), Some("Ur"));
}

fn strip_hidden(f: &mut Fixture) -> bool {
    let strip = f.single::<KeyStrip>();
    *f.app.world().get::<Visibility>(strip).unwrap() == Visibility::Hidden
}

/// Owner, 2026-12-25: a small thing "on the far right of the screen that can be tapped to slide them
/// to the right so they look like they're flying into it", and out again to "their usual spots".
#[test]
fn the_hints_fly_into_their_tab_and_out_again() {
    for (w, h) in [(317, 600), (412, 780), (704, 255), (740, 330), (915, 332)] {
        let mut f = over(SEA, w, h);
        f.app.insert_resource(crate::settings::Settings::default());
        let places = f.hint_rects();
        let tab = tab_rect(&mut f);
        assert_eq!(tab.max.x, w as f32, "{w}x{h}: {tab:?}");
        let strip = f.rect_of::<KeyStrip>();
        assert!(tab.min.x >= strip.max.x, "{w}x{h}: {tab:?} {strip:?}");
        // As tall as the hints (owner, 2026-12-25).
        let hints = f.row_rect();
        assert!((tab.min.y - hints.min.y).abs() < 1.0, "{w}x{h}: {tab:?}");
        assert!((tab.max.y - hints.max.y).abs() < 1.0, "{w}x{h}: {tab:?}");

        sound_panel::tap(&mut f, tab.center());
        f.run(10);
        let on_the_way = f.hint_rects();
        assert!(!strip_hidden(&mut f), "{w}x{h}");
        for (from, now) in places.iter().zip(&on_the_way) {
            assert!(now.center().x >= from.center().x - 0.5, "{w}x{h}");
            assert!(now.center().x <= tab.max.x, "{w}x{h}");
        }
        assert!(on_the_way != places, "{w}x{h}");
        f.run(40);
        assert!(strip_hidden(&mut f), "{w}x{h}");
        assert!(!f.app.world().resource::<crate::settings::Settings>().hints);
        let compass = row(&mut f, HudRow::Compass)[0];
        // Their room is the column's.
        assert!(!compass.is_empty() || h == 255, "{w}x{h}");
        let still = tab_rect(&mut f);
        assert_eq!(still, tab, "{w}x{h}");

        sound_panel::tap(&mut f, tab.center());
        f.run(60);
        assert!(!strip_hidden(&mut f), "{w}x{h}");
        assert!(f.app.world().resource::<crate::settings::Settings>().hints);
        for (from, now) in places.iter().zip(&f.hint_rects()) {
            assert!((from.center() - now.center()).length() < 1.0, "{w}x{h}");
        }
    }
}
