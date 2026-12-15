//! The decide step of `gather_intent`: a frame's reading in, what it asks for out.

use super::*;

fn frame<'k>(keys: &'k ButtonInput<KeyCode>, view: FlightView) -> Frame<'k> {
    Frame {
        view,
        phase: NavPhase::Globe,
        handed_over: false,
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
