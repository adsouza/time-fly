use std::time::Duration;

use bevy::camera::RenderTargetInfo;
use bevy::time::TimeUpdateStrategy;
use bevy::window::WindowResolution;

use crate::diagnostics::DiagnosticsContext;
use crate::globe_flight::{GlobeFlightPlugin, GlobeFlightState, GlobeLook};
use crate::scene::GlobeCamera;

use super::*;
use TouchPhase::{Canceled, Ended, Moved, Started};

pub(crate) const SIZE: UVec2 = UVec2::new(400, 600);
const STEP: Duration = Duration::from_millis(20);

pub(crate) fn spawn_touch_window(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(SIZE.x, SIZE.y),
                ..default()
            },
            PrimaryWindow,
        ))
        .id()
}

pub(crate) fn send(app: &mut App, window: Entity, events: &[(u64, TouchPhase, Vec2)]) {
    for &(id, phase, position) in events {
        app.world_mut().write_message(TouchInput {
            id,
            phase,
            position,
            window,
            force: None,
        });
    }
    app.update();
}

pub(crate) fn prepare_camera(camera: &mut Camera, projection: &Projection) {
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: SIZE,
        scale_factor: 1.0,
    });
    camera.computed.clip_from_view = projection.get_clip_from_view();
}

fn globe_app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GlobeFlightPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .init_resource::<DiagnosticsContext>();
    let window = spawn_touch_window(&mut app);
    app.update();
    (app, window)
}

fn flight(app: &App) -> timefly_core::flight::globe::GlobeFlight {
    app.world().resource::<GlobeFlightState>().0
}

#[test]
fn flight_input_touch_controls_the_globe_without_keyboard() {
    let (mut app, window) = globe_app();
    // Leave room to tilt down before starting the gesture.
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 5_000.0;
    let start = flight(&app);
    let look = |app: &App| app.world().resource::<GlobeLook>().offset_deg;
    let a = Vec2::new(120.0, 320.0);
    let b = Vec2::new(280.0, 320.0);
    // One finger to the right turns left, never quite level...
    let aside = Vec2::new(40.0, -8.0);
    send(&mut app, window, &[(0, Started, a), (0, Moved, a + aside)]);
    let turned = flight(&app);
    let right_of = |f: &timefly_core::flight::globe::GlobeFlight| f.heading.cross(f.dir);
    assert!(turned.heading.dot(right_of(&start)) < 0.0);
    assert_eq!((turned.dir, look(&app)), (start.dir, 0.0));
    // ...down it flies forward, and up back.
    let ahead = aside + Vec2::new(8.0, 80.0);
    send(&mut app, window, &[(0, Moved, a + ahead)]);
    let forward = flight(&app);
    assert!((forward.dir - turned.dir).dot(turned.heading) > 0.0);
    send(&mut app, window, &[(0, Moved, a + aside)]);
    let back = flight(&app);
    assert!((back.dir - forward.dir).dot(forward.heading) < 0.0);
    assert_eq!(back.altitude_km, start.altitude_km);

    let a = a + aside;
    send(&mut app, window, &[(1, Started, b)]);
    let before = flight(&app);
    let down = Vec2::new(0.0, 100.0);
    send(
        &mut app,
        window,
        &[(0, Moved, a + down), (1, Moved, b + down)],
    );
    // Two fingers down look further down, and move nothing.
    let tilted = look(&app);
    assert!(tilted > 0.0);
    assert_eq!(flight(&app), before);

    // Drifting apart meanwhile does nothing.
    let a = a + down;
    let b = b + down;
    let apart = Vec2::new(30.0, 0.0);
    send(
        &mut app,
        window,
        &[(0, Moved, a - apart), (1, Moved, b + apart)],
    );
    assert_eq!((flight(&app), look(&app)), (before, tilted));
    // To the right they fly left.
    let right = Vec2::new(80.0, 0.0);
    send(
        &mut app,
        window,
        &[(0, Moved, a - apart + right), (1, Moved, b + apart + right)],
    );
    let aside = flight(&app);
    assert!((aside.dir - before.dir).dot(right_of(&before)) < 0.0);
    assert!((aside.dir - before.dir).dot(before.heading).abs() < 1e-3);
    assert_eq!(aside.altitude_km, before.altitude_km);

    send(&mut app, window, &[(1, Ended, b + apart + right)]);
    assert_eq!((flight(&app), look(&app)), (aside, tilted));
}

/// Owner, 2026-12-24: pinching and spreading "to let the user ascend/descend very precisely".
#[test]
fn spreading_comes_down_and_pinching_goes_up_by_as_much() {
    let (mut app, window) = globe_app();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 5_000.0;
    let start = flight(&app);
    let fingers = |gap: f32| {
        let half = Vec2::new(gap * 0.5, 0.0);
        let mid = Vec2::new(200.0, 300.0);
        [(0, Moved, mid - half), (1, Moved, mid + half)]
    };
    let down = fingers(100.0).map(|(id, _, at)| (id, Started, at));
    send(&mut app, window, &down);
    let mut heights = vec![start.altitude_km];
    for gap in [110.0, 120.0, 130.0, 140.0, 150.0, 140.0, 130.0, 120.0] {
        send(&mut app, window, &fingers(gap));
        let now = flight(&app);
        assert_eq!((now.dir, now.heading), (start.dir, start.heading));
        heights.push(now.altitude_km);
    }
    // Held still, it stays.
    (0..10).for_each(|_| app.update());
    assert_eq!(flight(&app).altitude_km, heights[8]);
    assert_eq!(heights[1], heights[0], "too little to tell yet");
    let (low, back) = (heights[5], heights[8]);
    assert!(
        low < 0.9 * heights[0] && low > 0.6 * heights[0],
        "{heights:?}"
    );
    // (Each frame climbs by a share of the height it starts from, so not to the metre.)
    assert!((back - heights[2]).abs() < 0.02 * back, "{heights:?}");
    // Nor does it glide on once the fingers lift.
    let [a, b] = fingers(120.0).map(|(id, _, at)| (id, Ended, at));
    send(&mut app, window, &[a, b]);
    (0..10).for_each(|_| app.update());
    assert_eq!(flight(&app).altitude_km, back);
}

/// Owner, 2026-12-24: "the speed & extent of the swipes should influence how fast the fly moves".
#[test]
fn a_swipe_sends_the_fly_gliding_until_a_tap() {
    /// How far the fly goes in the second after a swipe down of `px` in `frames`.
    fn glides(app: &mut App, window: Entity, px: f32, frames: u8) -> f64 {
        let at = |i: u8| Vec2::new(200.0, 100.0 + px * f32::from(i) / f32::from(frames));
        send(app, window, &[(0, Started, at(0))]);
        for i in 1..=frames {
            send(app, window, &[(0, Moved, at(i))]);
        }
        send(app, window, &[(0, Ended, at(frames))]);
        let lifted = flight(app);
        (0..50).for_each(|_| app.update());
        let on = flight(app).dir - lifted.dir;
        assert!(on.dot(lifted.heading) > 0.0);
        on.length()
    }
    let run = |px, frames| {
        let (mut app, window) = globe_app();
        app.world_mut()
            .resource_mut::<GlobeFlightState>()
            .0
            .altitude_km = 2_500.0;
        app.update();
        glides(&mut app, window, px, frames)
    };
    let slow = run(100.0, 20);
    assert!(run(100.0, 10) > 1.5 * slow);
    assert!(run(200.0, 40) > 1.2 * slow);

    let (mut app, window) = globe_app();
    glides(&mut app, window, 200.0, 10);
    let at = Vec2::new(200.0, 300.0);
    send(&mut app, window, &[(1, Started, at), (1, Ended, at)]);
    let stopped = flight(&app);
    (0..10).for_each(|_| app.update());
    assert_eq!(flight(&app), stopped);
}

#[test]
fn flight_input_keeps_ui_contacts_out_of_scene_gestures() {
    let (mut app, window) = globe_app();
    let center = Vec2::new(200.0, 300.0);
    let root = app.world_mut().spawn((BlocksCamera, Pickable::IGNORE)).id();
    app.world_mut().spawn((
        ComputedNode {
            size: Vec2::splat(40.0),
            ..default()
        },
        UiGlobalTransform::from_translation(center),
        InheritedVisibility::VISIBLE,
        ChildOf(root),
    ));
    let start = flight(&app);
    let shifted = center + Vec2::splat(100.0);
    send(
        &mut app,
        window,
        &[
            (0, Started, center),
            (0, Moved, shifted),
            (1, Started, shifted + Vec2::X * 50.0),
            (0, Ended, shifted),
            (1, Moved, center),
            (1, Canceled, center),
        ],
    );
    assert_eq!(flight(&app), start);
    assert_eq!(app.world().resource::<GlobeLook>().offset_deg, 0.0);
    send(
        &mut app,
        window,
        &[(2, Started, shifted), (2, Moved, center)],
    );
    assert_ne!(flight(&app).heading, start.heading);
}

/// A globe camera 2,000 km over the spot 0.2 rad ahead of the fly, looking straight down at it:
/// a tap in the middle of the window picks that spot, which it returns.
fn camera_over_a_spot_ahead(app: &mut App) -> bevy::math::DVec3 {
    let start = flight(app);
    let radius = timefly_core::globe::EARTH_RADIUS_KM;
    let turn = 0.2_f64;
    let target = start.dir * turn.cos() + start.heading * turn.sin();
    let camera_pose = Transform::from_translation((target * (radius + 2_000.0)).as_vec3())
        .looking_at((target * radius).as_vec3(), Vec3::Y);
    let projection = Projection::Perspective(default());
    let mut camera = Camera::default();
    prepare_camera(&mut camera, &projection);
    app.world_mut().spawn((
        GlobeCamera,
        camera,
        projection,
        camera_pose,
        GlobalTransform::from(camera_pose),
    ));
    target
}

#[test]
fn flight_input_double_tap_boosts_to_a_globe_spot_and_comes_down_there() {
    let (mut app, window) = globe_app();
    let start = flight(&app);
    let target = camera_over_a_spot_ahead(&mut app);

    let center = SIZE.as_vec2() * 0.5;
    send(
        &mut app,
        window,
        &[(0, Started, center), (0, Ended, center)],
    );
    assert_eq!(flight(&app), start);
    send(
        &mut app,
        window,
        &[(1, Started, center), (1, Ended, center)],
    );
    assert!(app.world().resource::<FlightIntent>().movement.move_local.z < -1.0);
    assert!(flight(&app).dir.distance(start.dir) > 0.0);

    // A fresh press cancels the route even before the first drag delta.
    let before_cancel = flight(&app);
    send(&mut app, window, &[(2, Started, center)]);
    app.update();
    assert_eq!(flight(&app), before_cancel);
    send(&mut app, window, &[(2, Canceled, center)]);

    send(
        &mut app,
        window,
        &[(3, Started, center), (3, Ended, center)],
    );
    assert_eq!(
        flight(&app),
        before_cancel,
        "canceled touches cannot form a double tap"
    );
    send(
        &mut app,
        window,
        &[(4, Started, center), (4, Ended, center)],
    );
    let mut frames = 0;
    while flight(&app).dir.distance(target) >= 1e-5 {
        assert_eq!(start.altitude_km, flight(&app).altitude_km, "first there");
        app.update();
        frames += 1;
        assert!(frames < 60);
    }
    for _ in 0..10 {
        app.update();
    }
    let down = flight(&app);
    assert!(down.dir.distance(target) < 1e-5, "{down:?}");
    assert!(down.altitude_km < start.altitude_km, "{down:?}");
}

/// M4 Task 13d: at a render scale of 0.75 the region camera draws a 300 × 450 image for a
/// 400 × 600 window; a tap still finds the same ray as at full scale.
#[test]
fn a_tap_maps_to_the_same_ray_at_a_reduced_render_scale() {
    let projection = Projection::Perspective(default());
    let pose =
        Transform::from_xyz(10.0, 200.0, -30.0).looking_at(Vec3::new(50.0, 0.0, -400.0), Vec3::Y);
    let at = GlobalTransform::from(pose);
    let camera = |size: UVec2| {
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: size,
            scale_factor: 1.0,
        });
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera
    };
    let full = camera(SIZE);
    let scaled = camera((SIZE.as_vec2() * 0.75).round().as_uvec2());
    let window = Some(SIZE.as_vec2());
    for p in [
        Vec2::new(200.0, 300.0),
        Vec2::new(10.0, 20.0),
        Vec2::new(390.0, 580.0),
        Vec2::new(123.0, 456.0),
    ] {
        let want = target::viewport_ray((&full, &at), p, window).unwrap();
        let got = target::viewport_ray((&scaled, &at), p, window).unwrap();
        assert!(
            want.direction.dot(*got.direction) > 1.0 - 1e-6,
            "{p}: {want:?} {got:?}"
        );
        assert!(want.origin.distance(got.origin) < 1e-3, "{p}");
    }
    // A position in the window but outside the unmapped image is still on screen.
    assert!(target::viewport_ray((&scaled, &at), Vec2::new(390.0, 580.0), window).is_some());
}

// ---------------------------------------------------------------------------------------------
// The throttles and the key table (throttle-flight-keys plan, Task 3)

use KeyCode::{
    AltLeft, AltRight, ArrowDown, ArrowLeft, ArrowRight, ArrowUp, ControlLeft, ControlRight,
    ShiftLeft, ShiftRight, Space,
};

const BOTH_TABLES: [bool; 2] = [true, false];

/// The altitude modifier on the Mac table (`true`) or the Windows/Linux one.
fn alt(mac: bool) -> KeyCode {
    altitude_modifiers(mac)[0]
}

/// Plays `frames` (the keys held on each frame and its time) through [`throttle_step`] from
/// `start`, one fresh [`ButtonInput`] per frame built from the previous frame's held keys, so
/// `just_pressed` names exactly the keys that went down on that frame. Returns each frame's
/// throttles and axes.
fn play_from(
    start: Throttles,
    frames: &[(&[KeyCode], f64)],
    mac: bool,
) -> Vec<(Throttles, FlightAxes)> {
    let mut throttles = start;
    let mut previous: &[KeyCode] = &[];
    let mut out = Vec::new();
    for &(held, dt_s) in frames {
        let mut keys = ButtonInput::<KeyCode>::default();
        for &k in previous {
            keys.press(k);
        }
        keys.clear();
        for &k in previous {
            if !held.contains(&k) {
                keys.release(k);
            }
        }
        for &k in held {
            keys.press(k);
        }
        let (next, axes, _) = throttle_step(throttles, &keys, dt_s, mac);
        throttles = next;
        out.push((throttles, axes));
        previous = held;
    }
    out
}

fn play(frames: &[(&[KeyCode], f64)], mac: bool) -> Vec<(Throttles, FlightAxes)> {
    play_from(Throttles::default(), frames, mac)
}

/// `n` frames of `keys` held, `dt_s` each.
fn hold(keys: &'static [KeyCode], n: usize, dt_s: f64) -> Vec<(&'static [KeyCode], f64)> {
    vec![(keys, dt_s); n]
}

const DT: f64 = 1.0 / 60.0;

#[test]
fn shift_up_steps_cruise_by_a_quarter() {
    for mac in BOTH_TABLES {
        for shift in [ShiftLeft, ShiftRight] {
            let keys = [shift, ArrowUp];
            let mut frames = hold_with(&keys, 1);
            frames.extend(hold_with(&[], 10));
            let out = play(&frames, mac);
            let (t, axes) = out[0];
            assert_eq!(t.cruise(), 0.25, "mac {mac}, {shift:?}");
            assert_eq!(axes.move_local, Vec3::new(0.0, 0.0, -0.25));
            assert_eq!(
                (axes.turn, axes.pitch),
                (0.0, 0.0),
                "Shift+↑ does not pitch"
            );
            for (t, axes) in &out[1..] {
                assert_eq!(t.cruise(), 0.25, "released, the cruise stays");
                assert_eq!(axes.move_local.z, -0.25);
            }
            // And `Shift+↓` steps it back down.
            let back = play_from(out[10].0, &[(&[shift, ArrowDown], DT)], mac);
            assert_eq!(back[0].0.cruise(), 0.0);
        }
    }
}

#[test]
fn a_cruise_key_held_through_a_collision_requires_a_fresh_press() {
    let combo = [KeyCode::ShiftLeft, KeyCode::ArrowUp];
    let mut throttles = play_from(Throttles::default(), &[(&combo, 0.05)], false)[0].0;
    assert!(throttles.cruise() > 0.0);
    throttles.stop_cruise();
    let mut frames = vec![(&combo[..], 0.05); 30];
    frames.extend([(&[][..], 0.05), (&combo[..], 0.05)]);
    let steps = play_from(throttles, &frames, false);
    assert!(steps[..31].iter().all(|(t, _)| t.cruise() == 0.0));
    assert_eq!(steps[31].0.cruise(), THROTTLE_STEP);
}

#[test]
fn holding_repeats_by_time_held() {
    const SHIFT_UP: &[KeyCode] = &[ShiftLeft, ArrowUp];
    for mac in BOTH_TABLES {
        let cruise_after =
            |n: usize, dt_s: f64| play(&hold(SHIFT_UP, n, dt_s), mac)[n - 1].0.cruise();
        // dt = 1/16 s: the press, then repeats at 0.4, 0.6, 0.8 s held (the first frame's time
        // included).
        assert_eq!(cruise_after(6, 1.0 / 16.0), 0.25, "0.375 s held");
        assert_eq!(cruise_after(7, 1.0 / 16.0), 0.5, "0.4375 s held");
        assert_eq!(cruise_after(10, 1.0 / 16.0), 0.75, "0.625 s held");
        assert_eq!(cruise_after(13, 1.0 / 16.0), 1.0, "0.8125 s held");
        // A frame time that is no binary fraction: 21 × 0.03 s = 0.63 s.
        assert_eq!(cruise_after(21, 0.03), 0.75, "0.63 s held");
        // Held time landing on the delay itself repeats: 8 × 0.05 s = 0.4 s.
        assert_eq!(cruise_after(7, 0.05), 0.25, "0.35 s held");
        assert_eq!(cruise_after(8, 0.05), 0.5, "0.4 s held");
        // The climb combo repeats the same way.
        let climb_after = |n: usize| {
            let keys = [alt(mac), ArrowUp];
            let frames: Vec<_> = (0..n).map(|_| (&keys[..], 1.0 / 16.0)).collect();
            play_from(Throttles::default(), &frames, mac)[n - 1]
                .0
                .climb()
        };
        assert_eq!(climb_after(6), 0.25);
        assert_eq!(climb_after(7), 0.5);
    }
}

#[test]
fn cruise_clamps_at_four_and_minus_one() {
    for mac in BOTH_TABLES {
        let up = play(&hold(&[ShiftLeft, ArrowUp], 600, DT), mac);
        assert_eq!(up.last().unwrap().0.cruise(), CRUISE_RANGE.1);
        assert_eq!(CRUISE_RANGE.1, 4.0);
        let top = up.last().unwrap().0;
        let down = play_from(top, &hold(&[ShiftLeft, ArrowDown], 600, DT), mac);
        assert_eq!(down.last().unwrap().0.cruise(), CRUISE_RANGE.0);
        assert_eq!(CRUISE_RANGE.0, -1.0);
        assert_eq!(down.last().unwrap().1.move_local.z, 1.0, "backward at 1x");
        // Every value on the way is on the quarter grid.
        for (t, _) in up.iter().chain(&down) {
            assert_eq!((t.cruise() * 4.0).fract(), 0.0, "{}", t.cruise());
        }
    }
}

#[test]
fn climb_clamps_at_one_and_minus_four() {
    for mac in BOTH_TABLES {
        let a = alt(mac);
        let up = play(&hold_with(&[a, ArrowUp], 600), mac);
        assert_eq!(up.last().unwrap().0.climb(), CLIMB_RANGE.1);
        assert_eq!(CLIMB_RANGE.1, 1.0);
        let down = play_from(up.last().unwrap().0, &hold_with(&[a, ArrowDown], 600), mac);
        assert_eq!(down.last().unwrap().0.climb(), CLIMB_RANGE.0);
        assert_eq!(CLIMB_RANGE.0, -4.0);
        assert_eq!(down.last().unwrap().1.move_local.y, -4.0);
        for (t, _) in up.iter().chain(&down) {
            assert_eq!((t.climb() * 4.0).fract(), 0.0, "{}", t.climb());
            assert_eq!(t.cruise(), 0.0, "the climb combo leaves the cruise alone");
        }
    }
}

#[test]
fn the_altitude_modifier_steps_climb() {
    let option = [AltLeft, AltRight];
    let ctrl = [ControlLeft, ControlRight];
    for (mac, climbs, pitches) in [(true, option, ctrl), (false, ctrl, option)] {
        for m in climbs {
            let (t, axes) = play(&[(&[m, ArrowUp], DT)], mac)[0];
            assert_eq!(t.climb(), 0.25, "mac {mac}, {m:?}");
            assert_eq!(axes.move_local, Vec3::new(0.0, 0.25, 0.0));
            assert_eq!(axes.pitch, 0.0, "a throttle step does not pitch");
            let (t, _) = play(&[(&[m, ArrowDown], DT)], mac)[0];
            assert_eq!(t.climb(), -0.25, "mac {mac}, {m:?}");
        }
        for m in pitches {
            let (t, axes) = play(&[(&[m, ArrowUp], DT)], mac)[0];
            assert_eq!(
                axes.pitch, 1.0,
                "mac {mac}, {m:?}: the other table's key is inert"
            );
            assert_eq!(t, Throttles::default(), "mac {mac}, {m:?}");
        }
    }
}

/// Review Focus 3: `Shift` and the altitude modifier with `↑` are one action, the climb.
#[test]
fn the_altitude_modifier_wins_over_shift() {
    for mac in BOTH_TABLES {
        let (t, axes) = play(&[(&[ShiftLeft, alt(mac), ArrowUp], DT)], mac)[0];
        assert_eq!((t.cruise(), t.climb()), (0.0, 0.25), "mac {mac}");
        assert_eq!(axes.move_local, Vec3::new(0.0, 0.25, 0.0));
        // Held on, it repeats only the climb.
        let out = play(&hold_with(&[ShiftLeft, alt(mac), ArrowUp], 60), mac);
        let t = out.last().unwrap().0;
        assert_eq!(t.cruise(), 0.0, "mac {mac}");
        assert!(t.climb() > 0.25, "mac {mac}");
    }
    let (t, _) = play(&[(&[ShiftLeft, ControlLeft, ArrowUp], DT)], false)[0];
    assert_eq!((t.cruise(), t.climb()), (0.0, 0.25));
}

/// `n` frames of `keys` (not `'static`) held at 60 fps.
fn hold_with(keys: &[KeyCode], n: usize) -> Vec<(&[KeyCode], f64)> {
    vec![(keys, DT); n]
}

#[test]
fn space_stops_both() {
    for mac in BOTH_TABLES {
        let mut start = Throttles::default();
        start.set(2.0, -1.0);
        let mut frames = hold(&[ShiftLeft, ArrowUp], 3, DT);
        frames.extend(hold(&[ShiftLeft, ArrowUp, Space], 1, DT));
        // Still held after `Space`, past when a repeat would have come.
        frames.extend(hold(&[ShiftLeft, ArrowUp], 60, DT));
        let out = play_from(start, &frames, mac);
        assert_eq!(out[0].0.cruise(), 2.25);
        let (stopped, axes) = out[3];
        assert_eq!((stopped.cruise(), stopped.climb()), (0.0, 0.0), "mac {mac}");
        assert_eq!(axes.move_local, Vec3::ZERO);
        for (t, _) in &out[4..] {
            assert_eq!(
                (t.cruise(), t.climb()),
                (0.0, 0.0),
                "no repeat until re-pressed"
            );
        }
        // Re-pressed, it steps again.
        let again = play_from(
            out.last().unwrap().0,
            &[(&[ShiftLeft], DT), (&[ShiftLeft, ArrowUp], DT)],
            mac,
        );
        assert_eq!(again[1].0.cruise(), 0.25);
        let repressed = play(
            &[
                (&[ShiftLeft, ArrowUp], DT),
                (&[ShiftLeft, Space], DT),
                (&[ShiftLeft, ArrowUp], DT),
            ],
            mac,
        );
        assert_eq!(repressed[2].0.cruise(), 0.25, "released on the stop frame");
        // `Space` alone, from a standstill, is harmless.
        let (t, axes) = play(&[(&[Space], DT)], mac)[0];
        assert_eq!((t, axes), (Throttles::default(), FlightAxes::default()));
    }
}

#[test]
fn shift_arrows_strafe_while_held_and_plain_arrows_turn() {
    for mac in BOTH_TABLES {
        for shift in [ShiftLeft, ShiftRight] {
            let out = play(
                &[
                    (&[shift, ArrowRight], DT),
                    (&[], DT),
                    (&[ArrowRight], DT),
                    (&[shift, ArrowLeft], DT),
                    (&[ArrowLeft], DT),
                ],
                mac,
            );
            assert_eq!(out[0].1.move_local, Vec3::new(1.0, 0.0, 0.0), "{shift:?}");
            assert_eq!(out[0].1.turn, 0.0);
            assert_eq!(out[1].1, FlightAxes::default(), "the strafe is momentary");
            assert_eq!((out[2].1.move_local, out[2].1.turn), (Vec3::ZERO, 1.0));
            assert_eq!(out[3].1.move_local, Vec3::new(-1.0, 0.0, 0.0));
            assert_eq!(out[3].1.turn, 0.0);
            assert_eq!(out[4].1.turn, -1.0);
            for (t, _) in &out {
                assert_eq!(*t, Throttles::default(), "arrows sideways step nothing");
            }
            // On top of a running cruise.
            let mut start = Throttles::default();
            start.set(4.0, 0.0);
            let (_, axes) = play_from(start, &[(&[shift, ArrowRight], DT)], mac)[0];
            assert_eq!(axes.move_local, Vec3::new(1.0, 0.0, -4.0));
        }
        // The altitude modifier leaves turning alone.
        let (_, axes) = play(&[(&[alt(mac), ArrowRight], DT)], mac)[0];
        assert_eq!((axes.move_local, axes.turn), (Vec3::ZERO, 1.0));
    }
}

#[test]
fn plain_up_pitches_only() {
    for mac in BOTH_TABLES {
        let out = play(&hold(&[ArrowUp], 120, DT), mac);
        for (t, axes) in &out {
            assert_eq!(*t, Throttles::default(), "mac {mac}");
            assert_eq!(
                *axes,
                FlightAxes {
                    pitch: 1.0,
                    ..default()
                }
            );
        }
        let (_, axes) = play(&[(&[ArrowDown], DT)], mac)[0];
        assert_eq!(axes.pitch, -1.0);
        let (_, axes) = play(&[(&[], DT)], mac)[0];
        assert_eq!(axes.pitch, 0.0);
    }
}

#[test]
fn removed_keys_do_nothing() {
    use KeyCode::{KeyA, KeyD, KeyE, KeyQ, KeyS, KeyW};
    for mac in BOTH_TABLES {
        for key in [KeyW, KeyA, KeyS, KeyD, KeyE, KeyQ] {
            let keys = [key];
            let frames: Vec<_> = (0..60).map(|_| (&keys[..], DT)).collect();
            for (t, axes) in play(&frames, mac) {
                assert_eq!(t, Throttles::default(), "mac {mac}, {key:?}");
                assert_eq!(axes, FlightAxes::default(), "mac {mac}, {key:?}");
            }
            let mut input = ButtonInput::<KeyCode>::default();
            input.press(key);
            let (_, _, activity) = throttle_step(Throttles::default(), &input, DT, mac);
            assert!(!activity.any_held, "{key:?} is no flight key");
        }
    }
}

#[test]
fn key_activity_names_bound_keys_and_the_climb_combo() {
    for mac in BOTH_TABLES {
        let activity = |held: &[KeyCode]| {
            let mut input = ButtonInput::<KeyCode>::default();
            for &k in held {
                input.press(k);
            }
            throttle_step(Throttles::default(), &input, DT, mac).2
        };
        for key in [
            ArrowUp, ArrowDown, ArrowLeft, ArrowRight, ShiftLeft, ShiftRight, Space,
        ]
        .into_iter()
        .chain(altitude_modifiers(mac).iter().copied())
        {
            assert_eq!(
                activity(&[key]),
                KeyActivity {
                    any_held: true,
                    climb_combo_held: false,
                    climb: 0.0,
                },
                "mac {mac}, {key:?}"
            );
        }
        assert_eq!(activity(&[]), KeyActivity::default());
        for (arrow, climb) in [(ArrowUp, 1.0), (ArrowDown, -1.0)] {
            assert!(activity(&[alt(mac), arrow]).climb_combo_held);
            assert_eq!(activity(&[alt(mac), arrow]).climb, climb);
            assert_eq!(activity(&[ShiftLeft, arrow]).climb, 0.0);
            assert!(!activity(&[ShiftLeft, arrow]).climb_combo_held);
        }
        // A running climb throttle is no key held.
        let mut climbing = Throttles::default();
        climbing.set(0.0, 1.0);
        let input = ButtonInput::<KeyCode>::default();
        assert_eq!(
            throttle_step(climbing, &input, DT, mac).2,
            KeyActivity::default()
        );
    }
}

/// Review Focus 2: a focus loss releases every key; the throttles keep their values and no
/// repeat goes on.
#[test]
fn a_focus_loss_keeps_the_throttles_and_stops_the_repeat() {
    for mac in BOTH_TABLES {
        let mut throttles = Throttles::default();
        throttles.set(1.5, 0.0);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(ShiftLeft);
        keys.press(ArrowUp);
        throttles = throttle_step(throttles, &keys, DT, mac).0;
        assert_eq!(throttles.cruise(), 1.75);
        keys.clear();
        keys.release_all();
        for frame in 0..20 {
            let (next, axes, _) = throttle_step(throttles, &keys, 0.1, mac);
            throttles = next;
            keys.clear();
            assert_eq!(throttles.cruise(), 1.75, "mac {mac}, frame {frame}");
            assert_eq!(axes.move_local.z, -1.75);
        }
    }
}

/// Review Focus 4: a long frame repeats only the steps its (clamped) time reaches.
#[test]
fn a_hitch_frame_repeats_no_more_than_its_clamped_time_allows() {
    assert_eq!(f64::from(MAX_STEP_S), 0.5);
    for mac in BOTH_TABLES {
        let keys: &[KeyCode] = &[ShiftLeft, ArrowUp];
        let out = play(&[(keys, DT), (keys, 0.5), (keys, 0.5)], mac);
        assert_eq!(out[1].0.cruise(), 0.5, "the press and the 0.4 s repeat");
        assert_eq!(out[2].0.cruise(), 1.25, "the 0.6, 0.8 and 1.0 s repeats");
    }
}

#[test]
fn the_altitude_modifier_is_option_on_a_mac_and_ctrl_elsewhere() {
    // On a Mac `Ctrl+↑` opens Mission Control (and `Ctrl+←/→` switch Spaces), so the modifier
    // is `Option` there, in the browser too; `Ctrl` elsewhere, natively and in the browser.
    assert_eq!(altitude_modifiers(true), [AltLeft, AltRight]);
    assert_eq!(altitude_modifiers(false), [ControlLeft, ControlRight]);
    // The web asks `navigator.platform`.
    for (platform, mac) in [
        ("MacIntel", true),
        ("MacPPC", true),
        ("Win32", false),
        ("Linux x86_64", false),
        ("iPhone", false),
        ("", false),
    ] {
        assert_eq!(is_mac_platform(platform), mac, "{platform:?}");
    }
    // Natively, the target decides.
    assert_eq!(platform_is_mac(), cfg!(target_os = "macos"));
    assert_eq!(
        altitude_modifiers_here(),
        altitude_modifiers(platform_is_mac())
    );
}

#[test]
fn scroll_still_climbs_on_the_globe_while_the_climb_throttle_runs() {
    // One frame's altitude change from 3,000 km with the climb throttle at `climb` and the
    // wheel turned `lines` (positive away from the player: down).
    let change = |climb: f32, lines: f32| {
        let (mut app, _) = globe_app();
        app.world_mut()
            .resource_mut::<GlobeFlightState>()
            .0
            .altitude_km = 3_000.0;
        // A frame at 3,000 km first: the throttles' limits are last frame's, and the start's
        // are the ceiling's.
        app.update();
        app.insert_resource(AccumulatedMouseScroll {
            unit: MouseScrollUnit::Line,
            delta: Vec2::new(0.0, lines),
        });
        app.world_mut().resource_mut::<Throttles>().set(0.0, climb);
        app.update();
        assert_eq!(
            app.world().resource::<Throttles>().climb(),
            climb,
            "the wheel leaves the throttle as set"
        );
        flight(&app).altitude_km - 3_000.0
    };
    let throttle = change(1.0, 0.0);
    let wheel = change(0.0, 1.0);
    let both = change(1.0, 1.0);
    assert!(throttle > 0.0, "the climb throttle climbs: {throttle}");
    assert!(wheel < 0.0, "a line away descends: {wheel}");
    assert!(
        (both - (throttle + wheel)).abs() < 1e-6 * wheel.abs(),
        "{both} km against {throttle} + {wheel} km"
    );
}

/// A double-tap destination takes the controls: the throttles stop as it starts, and a key press
/// cancels it (the throttles stay stopped).
#[test]
fn a_destination_stops_the_throttles() {
    let (mut app, window) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>();
    camera_over_a_spot_ahead(&mut app);
    // Low enough that the globe's cap lets a 2x cruise through.
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 2_100.0;
    app.update();
    app.world_mut().resource_mut::<Throttles>().set(2.0, 0.0);
    let movement = |app: &App| app.world().resource::<FlightIntent>().movement;
    app.update();
    assert_eq!(
        movement(&app).move_local.z,
        -2.0,
        "the hazard: the cruise flies"
    );

    let center = SIZE.as_vec2() * 0.5;
    send(
        &mut app,
        window,
        &[(0, Started, center), (0, Ended, center)],
    );
    assert_eq!(app.world().resource::<Throttles>().cruise(), 2.0);
    send(
        &mut app,
        window,
        &[(1, Started, center), (1, Ended, center)],
    );
    let throttles = |app: &App| {
        let t = app.world().resource::<Throttles>();
        (t.cruise(), t.climb())
    };
    assert_eq!(
        throttles(&app),
        (0.0, 0.0),
        "stopped as the destination starts"
    );
    for frame in 0..5 {
        assert_eq!(
            movement(&app).move_local.z,
            -CRUISE_RANGE.1,
            "frame {frame}: the destination flies at its own speed"
        );
        app.update();
    }

    // A key press cancels it; the throttles stay stopped.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(ArrowRight);
    app.update();
    assert_eq!(movement(&app).move_local.z, 0.0);
    assert_eq!(movement(&app).turn, 1.0);
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(ArrowRight);
    keys.clear();
    app.update();
    assert_eq!(
        movement(&app).move_local.z,
        0.0,
        "the destination stays cancelled"
    );
    assert_eq!(movement(&app).turn, 0.0);
    assert_eq!(throttles(&app), (0.0, 0.0));
}

/// `↑` looks up and `↓` down, at [`KEY_PITCH_DEG_PER_S`], as a vertical drag would (dragging
/// down looks further down), so the world's own tilt limits apply.
#[test]
fn the_up_arrow_tilts_the_view_up_as_a_drag_would() {
    let (mut app, _) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 5_000.0;
    let per_frame_px = KEY_PITCH_DEG_PER_S.to_radians() * STEP.as_secs_f32()
        / crate::fly_camera::LOOK_RADIANS_PER_PX;
    for (key, sign) in [(ArrowUp, -1.0), (ArrowDown, 1.0)] {
        app.world_mut().resource_mut::<GlobeLook>().offset_deg = 0.0;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let look = app.world().resource::<FlightIntent>().look_delta;
        assert_eq!(look, Vec2::new(0.0, sign * per_frame_px), "{key:?}");
        let offset = app.world().resource::<GlobeLook>().offset_deg;
        assert_eq!(offset.signum(), f64::from(sign), "{key:?}: {offset}°");
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }
    assert_eq!(*app.world().resource::<Throttles>(), Throttles::default());
}

/// [`Throttles::stop`] (the game taking the controls) zeroes both throttles, and a combo held
/// through it steps again only once pressed anew, as with `Space`.
#[test]
fn a_stop_holds_a_held_combo_until_it_is_pressed_anew() {
    for mac in BOTH_TABLES {
        let shift_up: &[KeyCode] = &[ShiftLeft, ArrowUp];
        let mut stopped = play(&hold_with(shift_up, 2), mac).last().unwrap().0;
        assert_eq!(stopped.cruise(), 0.25);
        stopped.set(stopped.cruise(), -2.0);
        stopped.stop();
        assert_eq!((stopped.cruise(), stopped.climb()), (0.0, 0.0));
        let mut frames = hold_with(shift_up, 60);
        frames.push((&[ShiftLeft], DT));
        frames.push((shift_up, DT));
        let out = play_from(stopped, &frames, mac);
        assert!(
            out[..60].iter().all(|(t, _)| t.cruise() == 0.0),
            "mac {mac}"
        );
        assert_eq!(out[61].0.cruise(), 0.25, "mac {mac}: pressed anew");
    }
}

/// A frame time that is no number, infinite or negative takes no repeat steps (and never
/// hangs the repeat loop).
#[test]
fn a_frame_time_that_is_no_number_repeats_nothing() {
    for mac in BOTH_TABLES {
        let keys: &[KeyCode] = &[ShiftLeft, ArrowUp];
        for bad in [f64::INFINITY, f64::NAN, -1.0] {
            let out = play(&[(keys, DT), (keys, bad), (keys, bad), (keys, DT)], mac);
            for (t, _) in &out {
                assert_eq!(t.cruise(), 0.25, "mac {mac}, dt {bad}");
            }
        }
    }
}

mod throttle_rules;

mod clicks;

mod copyable;

mod minecraft;

pub(super) mod decide;

#[test]
fn a_completed_arrow_tap_steps_once_without_repeating() {
    for (modifier, arrow, expected) in [
        (KeyCode::ShiftLeft, KeyCode::ArrowUp, (0.25, 0.0)),
        (KeyCode::ControlLeft, KeyCode::ArrowDown, (0.0, -0.25)),
    ] {
        let mut keys = ButtonInput::default();
        keys.press(modifier);
        keys.press(arrow);
        keys.release(arrow);
        let (once, _, _) = throttle_step(Throttles::default(), &keys, 0.8, false);
        assert_eq!((once.cruise(), once.climb()), expected);
        keys.clear();
        let (later, _, _) = throttle_step(once, &keys, 1.0, false);
        assert_eq!((later.cruise(), later.climb()), expected);
    }
}
