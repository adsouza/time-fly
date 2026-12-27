//! The decide step of `gather_intent`: a frame's reading in, what it asks for out.

use super::*;

pub(in crate::flight_input) fn frame<'k>(
    keys: &'k ButtonInput<KeyCode>,
    view: FlightView,
) -> Frame<'k> {
    Frame {
        view,
        phase: NavPhase::Globe,
        handed_over: false,
        switched: false,
        minecraft: false,
        grabbed: false,
        modal: false,
        over_ui: false,
        mouse_pressed: false,
        mouse_look: Vec2::ZERO,
        mouse_pan: Vec2::ZERO,
        mouse_orbit: Vec2::ZERO,
        orbiting: false,
        orbit_started: false,
        raw_scroll_lines: 0.0,
        lost_focus: false,
        window_focused: true,
        short_side: 400.0,
        touch: TouchIntent::default(),
        tilt: None,
        double_click: None,
        dt_s: 0.02,
        now_s: 1.0,
        keys,
        focus_left_text: false,
        mac: false,
    }
}

#[test]
fn a_quiet_double_click_asks_to_fly_there() {
    let keys = ButtonInput::default();
    let mut f = frame(&keys, FlightView::Globe);
    f.double_click = Some(Vec2::new(120.0, 80.0));
    let asked = decide_intent(
        &mut InputState::default(),
        &f,
        Throttles::default(),
        ThrottleLimits::default(),
    );
    assert_eq!(asked.pick_at, Some(Vec2::new(120.0, 80.0)));
}

#[test]
fn any_input_beside_the_double_click_interrupts_it() {
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ArrowUp);
    let mut f = frame(&keys, FlightView::Globe);
    f.double_click = Some(Vec2::new(120.0, 80.0));
    let asked = decide_intent(
        &mut InputState::default(),
        &f,
        Throttles::default(),
        ThrottleLimits::default(),
    );
    assert_eq!(asked.pick_at, None);
    let quiet = ButtonInput::default();
    let mut f = frame(&quiet, FlightView::Globe);
    f.double_click = Some(Vec2::new(120.0, 80.0));
    f.raw_scroll_lines = 1.0;
    let asked = decide_intent(
        &mut InputState::default(),
        &f,
        Throttles::default(),
        ThrottleLimits::default(),
    );
    assert_eq!(asked.pick_at, None);
}

#[test]
fn the_game_holding_the_controls_stops_the_throttles() {
    // A `Shift+↑` tap sets a quarter cruise.
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ShiftLeft);
    keys.press(KeyCode::ArrowUp);
    keys.release(KeyCode::ArrowUp);
    let (set, ..) = throttle_step(Throttles::default(), &keys, 0.8, false);
    assert_eq!(set.cruise(), 0.25);
    let quiet = ButtonInput::default();
    let limits = ThrottleLimits::default();
    let flying = frame(&quiet, FlightView::Region);
    let asked = decide_intent(&mut InputState::default(), &flying, set, limits);
    assert_eq!(asked.throttles, set);
    let (_, intent) = finish_intent(asked, &flying, false, limits);
    assert_eq!(intent.movement.move_local.z, -set.cruise());
    let held = frame(&quiet, FlightView::Uncontrolled);
    let asked = decide_intent(&mut InputState::default(), &held, set, limits);
    let (next, intent) = finish_intent(asked, &held, false, limits);
    assert_eq!((next.cruise(), next.climb()), (0.0, 0.0));
    assert_eq!(intent.movement.move_local, Vec3::ZERO);
}

/// Both the Unity (`E` / `Q`) and Minecraft (`Space` / `Shift`) held climbs follow
/// `vertical_speed_multiple` with height above the surface, and stop when the game holds the
/// controls.
#[test]
fn held_climbs_follow_the_height_in_both_schemes() {
    use timefly_core::flight::speed::vertical_speed_multiple;

    let held = |key: KeyCode, view: FlightView, agl_m: f32, minecraft: bool| {
        let mut keys = ButtonInput::default();
        keys.press(key);
        let mut f = frame(&keys, view);
        f.minecraft = minecraft;
        let limits = ThrottleLimits { agl_m, ..default() };
        let asked = decide_intent(&mut InputState::default(), &f, Throttles::default(), limits);
        finish_intent(asked, &f, false, limits)
            .1
            .movement
            .move_local
            .y
    };
    let region = FlightView::Region;
    let low = vertical_speed_multiple(50.0) as f32;
    let mid = vertical_speed_multiple(10_000.0) as f32;
    let high = vertical_speed_multiple(300_000.0) as f32;
    assert_eq!(held(KeyCode::Space, region, 50.0, true), low);
    assert_eq!(held(KeyCode::ShiftLeft, region, 50.0, true), -low);
    assert_eq!(held(KeyCode::Space, region, 10_000.0, true), mid);
    assert_eq!(held(KeyCode::Space, region, 300_000.0, true), high);
    assert_eq!(held(KeyCode::ShiftLeft, region, 300_000.0, true), -high);
    assert!(low < mid && mid < high && high < 4.0, "{low} {mid} {high}");
    assert_eq!(
        held(KeyCode::Space, FlightView::Uncontrolled, 300_000.0, true),
        0.0
    );
    // Unity controls: `E` climbs and `Q` descends, scaling the same way.
    assert_eq!(held(KeyCode::KeyE, region, 50.0, false), low);
    assert_eq!(held(KeyCode::KeyQ, region, 50.0, false), -low);
    assert_eq!(held(KeyCode::KeyE, region, 10_000.0, false), mid);
    assert_eq!(held(KeyCode::KeyE, region, 300_000.0, false), high);
    assert_eq!(held(KeyCode::KeyQ, region, 300_000.0, false), -high);
    assert_eq!(
        held(KeyCode::KeyE, FlightView::Uncontrolled, 300_000.0, false),
        0.0
    );
}

#[test]
fn a_tipped_phone_steers_but_not_the_flight_to_a_place() {
    let tip_right = |f: &mut Frame, to_place: bool| {
        let mut state = InputState::default();
        f.dt_s = 0.02;
        let mut steer = |f: &mut Frame, beta: f64, gamma: f64| {
            f.tilt = Reading::new(beta, gamma, 0);
            let mut asked = decide_intent(
                &mut state,
                f,
                Throttles::default(),
                ThrottleLimits::default(),
            );
            for _ in 0..49 {
                tip(&mut state.tipped, f, to_place, &mut asked);
            }
            (asked.held.turn, asked.look_delta.y)
        };
        assert_eq!(steer(f, 40.0, 0.0), (0.0, 0.0), "level");
        // To the right and forward: a turn right, and the view down.
        steer(f, 20.0, 40.0)
    };
    let keys = ButtonInput::default();
    let (turn, down) = tip_right(&mut frame(&keys, FlightView::Globe), false);
    assert!(turn > 0.0 && down > 0.0, "{turn} {down}");
    let (turn, down) = tip_right(&mut frame(&keys, FlightView::Globe), true);
    assert!(turn == 0.0 && down > 0.0, "{turn} {down}");
    let mut covered = frame(&keys, FlightView::Globe);
    covered.modal = true;
    assert_eq!(tip_right(&mut covered, false), (0.0, 0.0));
}

#[test]
fn a_view_tilted_by_touch_or_by_the_phone_keeps_its_tilt_in_a_region() {
    let keys = ButtonInput::default();
    let mut own = OwnTilt::default();
    let hover = FlightIntent::default();
    let at = |agl_m| ThrottleLimits { agl_m, ..default() };
    let high = at(50.0);
    let mut region = frame(&keys, FlightView::Region);
    assert!(!own.step(&region, &hover, high));
    region.tilt = Reading::new(40.0, 0.0, 0);
    assert!(own.step(&region, &hover, high), "the phone steers");
    region.tilt = None;
    assert!(!own.step(&region, &hover, high));
    region.mouse_look = Vec2::Y;
    assert!(!own.step(&region, &hover, high), "the mouse leaves it be");
    region.touch.look = Vec2::Y;
    assert!(own.step(&region, &hover, high));
    region.touch.look = Vec2::ZERO;
    assert!(own.step(&region, &hover, high));
    // Near the ground a flight ends it.
    let mut climb = FlightIntent::default();
    climb.movement.move_local.y = 1.0;
    assert!(own.step(&region, &climb, high));
    assert!(own.step(&region, &hover, at(5.0)));
    assert!(!own.step(&region, &climb, at(5.0)));
    region.touch.look = Vec2::Y;
    assert!(own.step(&region, &hover, high));
    region.touch.look = Vec2::ZERO;
    assert!(!own.step(&frame(&keys, FlightView::Globe), &hover, high));
    assert!(!own.step(&region, &hover, high), "back from the globe");
}
