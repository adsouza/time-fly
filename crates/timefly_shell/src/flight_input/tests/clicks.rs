//! Double-clicks set a destination (throttle-flight-keys plan, Task 5).

use super::super::clicks::Clicks;
use super::*;

const AT: Vec2 = Vec2::new(200.0, 300.0);

/// One frame of the left button at `now_s`: `down` and `up` land in that frame.
fn frame(
    clicks: &mut Clicks,
    button: &mut ButtonInput<MouseButton>,
    cursor: Vec2,
    now_s: f64,
    (down, up): (bool, bool),
    over_ui: bool,
) -> Option<Vec2> {
    button.clear();
    if down {
        button.press(MouseButton::Left);
    }
    if up {
        button.release(MouseButton::Left);
    }
    clicks.read(button, Some(cursor), now_s, over_ui)
}

/// Two clicks: press and release `held_s` apart, the second press `gap_s` after the first
/// release, at `second` for the second click.
fn two_clicks(held_s: f64, gap_s: f64, second: Vec2, travel: Vec2, over_ui: bool) -> Option<Vec2> {
    let mut clicks = Clicks::default();
    let mut button = ButtonInput::<MouseButton>::default();
    let first_up = held_s;
    let second_down = first_up + gap_s;
    let seen = [
        frame(&mut clicks, &mut button, AT, 0.0, (true, false), false),
        frame(&mut clicks, &mut button, AT, first_up, (false, true), false),
        frame(
            &mut clicks,
            &mut button,
            second,
            second_down,
            (true, false),
            over_ui,
        ),
        frame(
            &mut clicks,
            &mut button,
            second + travel,
            second_down + held_s,
            (false, true),
            over_ui,
        ),
    ];
    assert!(seen[..3].iter().all(Option::is_none), "{seen:?}");
    seen[3]
}

#[test]
fn a_double_click_picks_a_spot() {
    let spot = AT + Vec2::new(3.0, -2.0);
    assert_eq!(two_clicks(0.1, 0.1, AT, spot - AT, false), Some(spot));
}

#[test]
fn slow_clicks_do_not() {
    assert_eq!(two_clicks(0.1, 0.4, AT, Vec2::ZERO, false), None);
}

#[test]
fn far_clicks_do_not() {
    assert_eq!(
        two_clicks(0.1, 0.1, AT + Vec2::new(40.0, 0.0), Vec2::ZERO, false),
        None
    );
}

#[test]
fn a_dragged_click_does_not() {
    assert_eq!(two_clicks(0.1, 0.1, AT, Vec2::new(12.0, 0.0), false), None);
}

#[test]
fn a_long_press_does_not() {
    assert_eq!(two_clicks(0.3, 0.05, AT, Vec2::ZERO, false), None);
}

#[test]
fn clicks_over_the_ui_do_not() {
    assert_eq!(two_clicks(0.1, 0.1, AT, Vec2::ZERO, true), None);
}

#[test]
fn a_third_click_starts_over() {
    let mut clicks = Clicks::default();
    let mut button = ButtonInput::<MouseButton>::default();
    let mut click = |t: f64| {
        frame(&mut clicks, &mut button, AT, t, (true, false), false);
        frame(&mut clicks, &mut button, AT, t + 0.05, (false, true), false)
    };
    assert_eq!(click(0.0), None);
    assert_eq!(click(0.1), Some(AT));
    assert_eq!(click(0.2), None);
}

#[test]
fn a_double_click_flies_to_a_globe_spot_and_stops() {
    let (mut app, window) = globe_app();
    app.init_resource::<ButtonInput<MouseButton>>();
    let start = flight(&app);
    let target = camera_over_a_spot_ahead(&mut app);
    let center = SIZE.as_vec2() * 0.5;
    app.world_mut()
        .entity_mut(window)
        .get_mut::<Window>()
        .unwrap()
        .set_cursor_position(Some(center));

    let mut step = |app: &mut App, down: bool, up: bool| {
        let mut button = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        button.clear();
        if down {
            button.press(MouseButton::Left);
        }
        if up {
            button.release(MouseButton::Left);
        }
        app.update();
    };
    let click = |app: &mut App, step: &mut dyn FnMut(&mut App, bool, bool)| {
        step(app, true, false);
        step(app, false, true);
    };
    click(&mut app, &mut step);
    assert_eq!(flight(&app), start, "one click sets nothing");
    click(&mut app, &mut step);
    assert!(app.world().resource::<FlightIntent>().movement.move_local.z < -1.0);
    assert!(flight(&app).dir.distance(start.dir) > 0.0);

    // A lone press cancels the route, as a touch press does.
    let before_cancel = flight(&app);
    step(&mut app, true, false);
    step(&mut app, false, false);
    assert_eq!(flight(&app), before_cancel);
    step(&mut app, false, true);

    // That press and a fresh click are not a double-click: the release was too late.
    for _ in 0..30 {
        step(&mut app, false, false);
    }
    click(&mut app, &mut step);
    click(&mut app, &mut step);
    for _ in 0..60 {
        app.update();
    }
    let arrived = flight(&app);
    assert!(arrived.dir.distance(target) < 1e-5, "{arrived:?}");
    assert_eq!(start.altitude_km, arrived.altitude_km);
    app.update();
    assert_eq!(flight(&app), arrived);
}

/// A globe app with a cursor at the window centre, a mouse and mouse motion, and a spot ahead.
fn clicking_app() -> (App, Vec3Flight) {
    let (mut app, window) = globe_app();
    app.init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<bevy::input::mouse::AccumulatedMouseMotion>();
    let start = flight(&app);
    camera_over_a_spot_ahead(&mut app);
    app.world_mut()
        .entity_mut(window)
        .get_mut::<Window>()
        .unwrap()
        .set_cursor_position(Some(SIZE.as_vec2() * 0.5));
    (app, start)
}

type Vec3Flight = timefly_core::flight::globe::GlobeFlight;

/// One frame with the given mouse button edges and motion.
fn button_frame(app: &mut App, btn: MouseButton, down: bool, up: bool, motion: Vec2) {
    let mut button = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    button.clear();
    if down {
        button.press(btn);
    }
    if up {
        button.release(btn);
    }
    app.world_mut()
        .resource_mut::<bevy::input::mouse::AccumulatedMouseMotion>()
        .delta = motion;
    app.update();
}

/// One frame with the given left-button edges and mouse motion.
fn mouse_frame(app: &mut App, down: bool, up: bool, motion: Vec2) {
    button_frame(app, MouseButton::Left, down, up, motion);
}

#[test]
fn a_same_frame_second_click_with_jitter_still_sets_the_destination() {
    let (mut app, start) = clicking_app();
    mouse_frame(&mut app, true, false, Vec2::ZERO);
    mouse_frame(&mut app, false, true, Vec2::ZERO);
    mouse_frame(&mut app, true, true, Vec2::new(3.0, 1.0));
    assert!(app.world().resource::<FlightIntent>().movement.move_local.z < -1.0);
    assert!(flight(&app).dir.distance(start.dir) > 0.0);
}

#[test]
fn a_second_click_with_jitter_between_press_and_release_sets_the_destination() {
    let (mut app, start) = clicking_app();
    mouse_frame(&mut app, true, false, Vec2::ZERO);
    mouse_frame(&mut app, false, true, Vec2::ZERO);
    mouse_frame(&mut app, true, false, Vec2::ZERO);
    mouse_frame(&mut app, false, false, Vec2::new(3.0, 0.0));
    mouse_frame(&mut app, false, true, Vec2::new(0.0, 2.0));
    assert!(app.world().resource::<FlightIntent>().movement.move_local.z < -1.0);
    assert!(flight(&app).dir.distance(start.dir) > 0.0);
}

#[test]
fn a_drag_stops_looking_when_the_window_loses_the_focus() {
    let (mut app, _) = clicking_app();
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(app.world())
        .unwrap();
    let look = |app: &App| app.world().resource::<FlightIntent>().look_delta;
    let motion = Vec2::new(8.0, 3.0);

    button_frame(&mut app, MouseButton::Right, true, false, motion);
    assert_eq!(look(&app), motion, "a held right-drag looks");

    // Another window's news, and this one gaining the focus, change nothing.
    let other = app.world_mut().spawn_empty().id();
    for (window, focused) in [(other, false), (window, true)] {
        app.world_mut()
            .write_message(WindowFocused { window, focused });
    }
    button_frame(&mut app, MouseButton::Right, false, false, motion);
    assert_eq!(look(&app), motion);

    app.world_mut().write_message(WindowFocused {
        window,
        focused: false,
    });
    button_frame(&mut app, MouseButton::Right, false, false, motion);

    // The release went to the other window: the button still reads as held, and must be
    // pressed afresh to look again.
    button_frame(&mut app, MouseButton::Right, false, false, motion);
    assert_eq!(look(&app), Vec2::ZERO);
    button_frame(&mut app, MouseButton::Right, false, true, motion);
    button_frame(&mut app, MouseButton::Right, true, false, motion);
    assert_eq!(look(&app), motion);
}
