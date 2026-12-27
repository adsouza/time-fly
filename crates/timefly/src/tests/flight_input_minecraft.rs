//! The Minecraft controls (`--controls=minecraft`) in the game's input: held keys fly the globe
//! and leave the throttles alone, a grabbed mouse looks as it moves, a click grabs it and `Esc`
//! frees it (spent, so the credits stay shut), and a right-click flies to the crosshair.

use bevy::input::keyboard::Key;
use bevy::input::mouse::AccumulatedMouseMotion;
use timefly_core::flight::globe::globe_speed_km_s;
use timefly_core::flight::speed::vertical_speed_multiple;

use super::*;
use crate::settings::{Settings, SettingsStore};
use crate::ui::controls_key::ControlsKeyPlugin;
use crate::ui::credits::CreditsOpen;

/// The globe app with the Minecraft controls, the keys and the mouse, 2,100 km up (low enough
/// that the globe's cap lets a sprint through).
fn minecraft_app() -> (App, Entity) {
    let (mut app, window) = globe_app();
    app.insert_resource(ControlScheme::Minecraft)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 2_100.0;
    app.update();
    (app, window)
}

fn movement(app: &App) -> FlightAxes {
    app.world().resource::<FlightIntent>().movement
}

fn keys(app: &mut App) -> Mut<'_, ButtonInput<KeyCode>> {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>()
}

fn mouse(app: &mut App) -> Mut<'_, ButtonInput<MouseButton>> {
    app.world_mut().resource_mut::<ButtonInput<MouseButton>>()
}

fn grabbed(app: &App) -> bool {
    app.world().resource::<MouseGrab>().grabbed
}

fn cursor(app: &mut App, window: Entity) -> CursorOptions {
    app.world().get::<CursorOptions>(window).unwrap().clone()
}

/// Ends a frame's presses (the input plugin's clear, which this app does not run).
fn clear(app: &mut App) {
    keys(app).clear();
    mouse(app).clear();
}

#[test]
fn held_keys_fly_the_globe_and_leave_the_throttles() {
    let (mut app, _) = minecraft_app();
    let start = flight(&app);
    keys(&mut app).press(KeyCode::KeyW);
    app.update();
    assert_eq!(movement(&app).move_local, Vec3::new(0.0, 0.0, -1.0));
    let ahead = flight(&app);
    assert!(
        (ahead.dir - start.dir).dot(start.heading) > 0.0,
        "W flies forward"
    );
    let throttles = app.world().resource::<Throttles>();
    assert_eq!((throttles.cruise(), throttles.climb()), (0.0, 0.0));

    clear(&mut app);
    keys(&mut app).press(KeyCode::ControlLeft);
    app.update();
    assert_eq!(movement(&app).move_local.z, -2.0, "Ctrl sprints");

    clear(&mut app);
    keys(&mut app).release_all();
    keys(&mut app).press(KeyCode::Space);
    let expected_up = vertical_speed_multiple(flight(&app).altitude_km * 1000.0) as f32;
    app.update();
    // 2,100 km up, the held climb follows vertical_speed_multiple.
    assert_eq!(movement(&app).move_local, Vec3::new(0.0, expected_up, 0.0));
    let before = flight(&app).altitude_km;
    let expected_step = vertical_speed_multiple(before * 1000.0);
    app.update();
    let rose = flight(&app).altitude_km - before;
    let plain = globe_speed_km_s(before, 1.0) * app.world().resource::<FlightIntent>().dt_s;
    assert!(
        (rose / plain - expected_step).abs() < 1e-5,
        "Space climbs at R(h): {rose} km vs {expected_step}x"
    );

    clear(&mut app);
    keys(&mut app).release_all();
    keys(&mut app).press(KeyCode::ShiftLeft);
    let expected_down = -(vertical_speed_multiple(flight(&app).altitude_km * 1000.0) as f32);
    app.update();
    assert_eq!(
        movement(&app).move_local.y,
        expected_down,
        "Shift descends at -R(h)"
    );

    clear(&mut app);
    keys(&mut app).release_all();
    app.update();
    assert_eq!(movement(&app).move_local, Vec3::ZERO, "let go, stopped");
}

#[test]
fn the_throttle_keys_do_nothing() {
    let (mut app, _) = minecraft_app();
    let expected_down = -(vertical_speed_multiple(flight(&app).altitude_km * 1000.0) as f32);
    keys(&mut app).press(KeyCode::ShiftLeft);
    keys(&mut app).press(KeyCode::ArrowUp);
    app.update();
    let throttles = app.world().resource::<Throttles>();
    assert_eq!((throttles.cruise(), throttles.climb()), (0.0, 0.0));
    let m = movement(&app);
    assert_eq!(m.pitch, 0.0, "no key tilts the view");
    assert_eq!(
        m.move_local,
        Vec3::new(0.0, expected_down, -1.0),
        "descends (-R(h), high up) and flies forward"
    );
}

#[test]
fn the_side_arrows_strafe_on_the_globe() {
    let (mut app, _) = minecraft_app();
    let start = flight(&app);
    keys(&mut app).press(KeyCode::ArrowRight);
    app.update();
    let m = movement(&app);
    assert_eq!((m.move_local, m.turn), (Vec3::new(1.0, 0.0, 0.0), 0.0));
    let moved = flight(&app);
    assert!(moved.dir.distance(start.dir) > 0.0, "flew sideways");
    assert!(
        (moved.dir - start.dir).dot(start.heading).abs() < 1e-3 * moved.dir.distance(start.dir),
        "sideways, not forward"
    );
}

#[test]
fn a_grabbed_mouse_looks_without_a_button() {
    let (mut app, _) = minecraft_app();
    app.insert_resource(AccumulatedMouseMotion {
        delta: Vec2::new(12.0, -5.0),
    });
    app.update();
    assert_eq!(
        app.world().resource::<FlightIntent>().look_delta,
        Vec2::ZERO,
        "free, the mouse moves the cursor"
    );
    app.world_mut().resource_mut::<MouseGrab>().grabbed = true;
    app.update();
    assert_eq!(
        app.world().resource::<FlightIntent>().look_delta,
        Vec2::new(12.0, -5.0)
    );
}

#[test]
fn a_click_grabs_the_mouse_and_esc_frees_it_without_the_credits() {
    let (mut app, window) = minecraft_app();
    assert!(!grabbed(&app));
    mouse(&mut app).press(MouseButton::Left);
    app.update();
    assert!(grabbed(&app));
    let c = cursor(&mut app, window);
    assert_eq!((c.grab_mode, c.visible), (CursorGrabMode::Locked, false));

    clear(&mut app);
    mouse(&mut app).release(MouseButton::Left);
    app.update();
    assert!(grabbed(&app), "it stays grabbed after the click");

    clear(&mut app);
    keys(&mut app).press(KeyCode::Escape);
    app.update();
    assert!(!grabbed(&app));
    let c = cursor(&mut app, window);
    assert_eq!((c.grab_mode, c.visible), (CursorGrabMode::None, true));
    assert!(
        !keys(&mut app).just_pressed(KeyCode::Escape),
        "the Esc that freed the mouse does not open the credits"
    );

    // Free, Esc is the credits' again.
    clear(&mut app);
    keys(&mut app).release(KeyCode::Escape);
    app.update();
    clear(&mut app);
    keys(&mut app).press(KeyCode::Escape);
    app.update();
    assert!(keys(&mut app).just_pressed(KeyCode::Escape));
}

#[test]
fn no_grab_from_the_hud_and_none_kept_without_the_focus() {
    let (mut app, window) = minecraft_app();
    app.insert_resource(PointerOverUi(true));
    mouse(&mut app).press(MouseButton::Left);
    app.update();
    assert!(!grabbed(&app), "a click on the HUD is the HUD's");

    clear(&mut app);
    mouse(&mut app).release_all();
    app.insert_resource(PointerOverUi(false));
    mouse(&mut app).press(MouseButton::Left);
    app.update();
    assert!(grabbed(&app));
    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    clear(&mut app);
    app.update();
    assert!(!grabbed(&app), "the window lost the focus");
}

#[test]
fn the_unity_controls_never_grab() {
    let (mut app, _) = globe_app();
    app.init_resource::<ButtonInput<MouseButton>>();
    mouse(&mut app).press(MouseButton::Left);
    app.update();
    assert!(!grabbed(&app));
}

/// Types `C` for one frame, with `held` down.
fn type_c(app: &mut App, held: &[KeyCode]) {
    let typed = Key::Character("c".into());
    for key in held {
        keys(app).press(*key);
    }
    app.world_mut()
        .resource_mut::<ButtonInput<Key>>()
        .press(typed.clone());
    app.update();
    let mut input = app.world_mut().resource_mut::<ButtonInput<Key>>();
    input.release(typed);
    input.clear();
    keys(app).release_all();
    clear(app);
}

fn scheme(app: &App) -> ControlScheme {
    *app.world().resource::<ControlScheme>()
}

/// `C` switches the controls both ways, stops the flight, frees the mouse and is remembered.
#[test]
fn c_switches_the_controls_and_remembers_them() {
    let dir = tempfile::tempdir().unwrap();
    let store = SettingsStore::File(dir.path().join("settings.json"));
    let saved = |store: &SettingsStore| store.load().unwrap().unwrap().control_scheme();
    let (mut app, window) = globe_app();
    app.add_plugins(ControlsKeyPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<Key>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Settings>()
        .insert_resource(store.clone());
    app.update();
    app.world_mut().resource_mut::<Throttles>().set(1.0, 0.0);
    app.update();
    assert!(app.world().resource::<Throttles>().cruise() > 0.0);

    type_c(&mut app, &[]);
    assert_eq!(scheme(&app), ControlScheme::Minecraft);
    assert_eq!(app.world().resource::<Throttles>().cruise(), 0.0, "stopped");
    assert_eq!(movement(&app).move_local, Vec3::ZERO);
    assert_eq!(saved(&store), Some(ControlScheme::Minecraft));

    mouse(&mut app).press(MouseButton::Left);
    app.update();
    mouse(&mut app).release(MouseButton::Left);
    clear(&mut app);
    assert!(grabbed(&app));
    type_c(&mut app, &[]);
    assert_eq!(scheme(&app), ControlScheme::Unity);
    assert!(!grabbed(&app), "the Unity controls leave the mouse free");
    let cursor = cursor(&mut app, window);
    assert_eq!(
        (cursor.grab_mode, cursor.visible),
        (CursorGrabMode::None, true)
    );
    assert_eq!(saved(&store), Some(ControlScheme::Unity));
}

/// Copying (`Ctrl+C`, `Cmd+C`) is not a switch, nor is a `C` typed over the credits.
#[test]
fn c_with_a_modifier_or_under_a_screen_switches_nothing() {
    let (mut app, _) = minecraft_app();
    app.add_plugins(ControlsKeyPlugin)
        .init_resource::<ButtonInput<Key>>();
    for held in [
        KeyCode::ControlLeft,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::AltLeft,
    ] {
        type_c(&mut app, &[held]);
        assert_eq!(scheme(&app), ControlScheme::Minecraft, "{held:?}");
    }
    app.insert_resource(CreditsOpen(true));
    type_c(&mut app, &[]);
    assert_eq!(
        scheme(&app),
        ControlScheme::Minecraft,
        "the credits are open"
    );
    app.insert_resource(CreditsOpen(false));
    type_c(&mut app, &[KeyCode::ShiftLeft]);
    assert_eq!(scheme(&app), ControlScheme::Unity, "Shift only descends");
}

/// A right-click flies to the spot under the crosshair; looking about with the grabbed mouse
/// keeps the flight, a key takes over.
#[test]
fn a_right_click_flies_to_the_crosshair() {
    let (mut app, _) = minecraft_app();
    let start = flight(&app);
    let target = camera_over_a_spot_ahead(&mut app);
    app.world_mut().resource_mut::<MouseGrab>().grabbed = true;
    mouse(&mut app).press(MouseButton::Right);
    app.update();
    assert!(movement(&app).move_local.z < -1.0, "{:?}", movement(&app));
    clear(&mut app);
    mouse(&mut app).release_all();
    app.insert_resource(AccumulatedMouseMotion {
        delta: Vec2::new(0.0, 3.0),
    });
    app.update();
    assert!(
        movement(&app).move_local.z < -1.0,
        "a look keeps the flight"
    );
    app.insert_resource(AccumulatedMouseMotion::default());
    for _ in 0..60 {
        app.update();
    }
    let arrived = flight(&app);
    assert!(arrived.dir.distance(target) < 1e-5, "{arrived:?}");
    assert!(arrived.dir.distance(start.dir) > 0.0);

    // Another flight, then a key takes over.
    mouse(&mut app).press(MouseButton::Right);
    app.update();
    clear(&mut app);
    mouse(&mut app).release_all();
    keys(&mut app).press(KeyCode::KeyD);
    app.update();
    assert_eq!(movement(&app).move_local, Vec3::new(1.0, 0.0, 0.0));
}

#[test]
fn alt_with_arrows_turns_and_tilts_on_the_globe() {
    let (mut app, _) = minecraft_app();
    let per_frame_px = KEY_PITCH_DEG_PER_S.to_radians() * STEP.as_secs_f32()
        / crate::fly_camera::LOOK_RADIANS_PER_PX;

    // `Alt` + `←` / `→` rotate the heading without moving.
    for (alt, arrow, expected_turn) in [
        (KeyCode::AltLeft, KeyCode::ArrowRight, 1.0),
        (KeyCode::AltRight, KeyCode::ArrowLeft, -1.0),
    ] {
        let start = flight(&app);
        clear(&mut app);
        keys(&mut app).release_all();
        keys(&mut app).press(alt);
        keys(&mut app).press(arrow);
        app.update();
        let m = movement(&app);
        assert_eq!(
            (m.move_local, m.turn, m.pitch),
            (Vec3::ZERO, expected_turn, 0.0)
        );
        let turned = flight(&app);
        assert!(turned.dir.distance(start.dir) < 1e-6, "did not move");
        let side = start.heading.cross(start.up());
        assert_eq!(
            (turned.heading - start.heading).dot(side).signum(),
            f64::from(expected_turn),
            "{alt:?} + {arrow:?}"
        );
    }

    // `Alt` + `↑` / `↓` tilt the view as a vertical drag would, without moving.
    for (alt, arrow, sign) in [
        (KeyCode::AltLeft, KeyCode::ArrowUp, -1.0),
        (KeyCode::AltRight, KeyCode::ArrowDown, 1.0),
    ] {
        let start = flight(&app);
        app.world_mut().resource_mut::<GlobeLook>().offset_deg = 0.0;
        clear(&mut app);
        keys(&mut app).release_all();
        keys(&mut app).press(alt);
        keys(&mut app).press(arrow);
        app.update();
        let m = movement(&app);
        assert_eq!((m.move_local, m.turn, m.pitch), (Vec3::ZERO, 0.0, -sign));
        assert_eq!(
            app.world().resource::<FlightIntent>().look_delta,
            Vec2::new(0.0, sign * per_frame_px),
            "{alt:?} + {arrow:?}"
        );
        let offset = app.world().resource::<GlobeLook>().offset_deg;
        assert_eq!(offset, 0.0, "{alt:?} + {arrow:?}: locked overhead");
        assert!(flight(&app).dir.distance(start.dir) < 1e-6, "did not move");
    }

    // `Alt` + arrow interrupts an active right-click flight to the crosshair.
    clear(&mut app);
    keys(&mut app).release_all();
    camera_over_a_spot_ahead(&mut app);
    app.world_mut().resource_mut::<MouseGrab>().grabbed = true;
    mouse(&mut app).press(MouseButton::Right);
    app.update();
    assert!(movement(&app).move_local.z < -1.0, "{:?}", movement(&app));
    clear(&mut app);
    mouse(&mut app).release_all();
    keys(&mut app).press(KeyCode::AltLeft);
    keys(&mut app).press(KeyCode::ArrowLeft);
    app.update();
    let m = movement(&app);
    assert_eq!((m.move_local, m.turn), (Vec3::ZERO, -1.0));
}
