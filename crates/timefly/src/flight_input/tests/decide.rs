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

/// Owner's ask (2026-12-16): the Minecraft keys' climb and descent speed up with the height the
/// last step reported; the climb throttle's 1x does not, and the game holding the controls
/// still stops them.
#[test]
fn the_minecraft_climb_follows_the_height_and_the_throttle_does_not() {
    let held = |key: KeyCode, view: FlightView, agl_m: f32, minecraft: bool| {
        let mut keys = ButtonInput::default();
        keys.press(key);
        let mut f = frame(&keys, view);
        f.minecraft = minecraft;
        let limits = ThrottleLimits { agl_m, ..default() };
        let mut throttles = Throttles::default();
        if !minecraft {
            throttles.set(0.0, 1.0);
        }
        let asked = decide_intent(&mut InputState::default(), &f, throttles, limits);
        finish_intent(asked, &f, false, limits)
            .1
            .movement
            .move_local
            .y
    };
    let region = FlightView::Region;
    assert_eq!(held(KeyCode::Space, region, 50.0, true), 1.0);
    assert_eq!(held(KeyCode::ShiftLeft, region, 50.0, true), -1.0);
    assert_eq!(held(KeyCode::Space, region, 300_000.0, true), 4.0);
    assert_eq!(held(KeyCode::ShiftLeft, region, 300_000.0, true), -4.0);
    let mid = held(KeyCode::Space, region, 1_000.0, true);
    assert!(mid > 1.0 && mid < 4.0, "{mid}");
    assert_eq!(
        held(KeyCode::Space, FlightView::Uncontrolled, 300_000.0, true),
        0.0
    );
    // The throttles: a full climb throttle is 1x whatever the height.
    assert_eq!(held(KeyCode::KeyQ, region, 300_000.0, false), 1.0);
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
