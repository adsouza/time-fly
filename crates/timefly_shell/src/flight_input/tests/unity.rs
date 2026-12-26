//! Integration tests for the Unity-inspired default controls: held `WASD`/`EQ` + `Shift` boost,
//! Left/Middle-drag pan, Right-drag look, `Alt`/`Option` + Left-drag true orbit (globe & region),
//! and scroll dolly along the camera's look direction.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::math::DVec3;
use timefly_core::flight::chase::globe_chase_pose;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::globe::EARTH_RADIUS_KM;

use super::*;
use crate::application::flight::{
    FLY_CLEARANCE_M, FlyInput, FlyState, LOOK_RADIANS_PER_PX, fly_step, orbit_fly_step,
    pitch_for_look_deg,
};
use crate::globe_flight::orbit_globe_step;

fn unity_app() -> (App, Entity) {
    let (mut app, window) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<AccumulatedMouseScroll>();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 2_100.0;
    app.update();
    (app, window)
}

fn keys(app: &mut App) -> Mut<'_, ButtonInput<KeyCode>> {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>()
}

fn mouse(app: &mut App) -> Mut<'_, ButtonInput<MouseButton>> {
    app.world_mut().resource_mut::<ButtonInput<MouseButton>>()
}

fn clear(app: &mut App) {
    keys(app).clear();
    mouse(app).clear();
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::ZERO;
    app.world_mut()
        .resource_mut::<AccumulatedMouseScroll>()
        .delta = Vec2::ZERO;
}

#[test]
fn held_wasd_eq_and_shift_fly_the_globe_and_stop_on_release() {
    let (mut app, _) = unity_app();
    assert_eq!(
        *app.world().resource::<ControlScheme>(),
        ControlScheme::Unity
    );

    let start = flight(&app);
    keys(&mut app).press(KeyCode::KeyW);
    app.update();
    let ahead = flight(&app);
    assert!(
        (ahead.dir - start.dir).dot(start.heading) > 0.0,
        "W flies forward"
    );

    clear(&mut app);
    keys(&mut app).press(KeyCode::ShiftLeft);
    app.update();
    let boosted = app.world().resource::<FlightIntent>().movement.move_local.z;
    assert!(boosted < -1.0, "Shift boosts forward speed: {boosted}");

    clear(&mut app);
    keys(&mut app).release_all();
    keys(&mut app).press(KeyCode::KeyE);
    app.update();
    assert!(flight(&app).altitude_km > ahead.altitude_km, "E climbs");

    clear(&mut app);
    keys(&mut app).release_all();
    keys(&mut app).press(KeyCode::KeyQ);
    let high = flight(&app).altitude_km;
    app.update();
    assert!(flight(&app).altitude_km < high, "Q descends");

    clear(&mut app);
    keys(&mut app).release_all();
    app.update();
    assert_eq!(
        app.world().resource::<FlightIntent>().movement.move_local,
        Vec3::ZERO,
        "releasing keys stops immediately"
    );
}

#[test]
fn left_and_middle_drag_pan_without_looking_or_gliding() {
    for button in [MouseButton::Left, MouseButton::Middle] {
        let (mut app, _) = unity_app();
        let start = flight(&app);
        let right_of = start.heading.cross(start.up());

        // Drag right and down: drags the ground right and down, so the fly moves left and forward.
        mouse(&mut app).press(button);
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = Vec2::new(60.0, 40.0);
        app.update();
        let intent = app.world().resource::<FlightIntent>();
        assert_eq!(
            intent.look_delta,
            Vec2::ZERO,
            "{button:?} pan does not look"
        );
        assert!(intent.orbit.is_none(), "{button:?} pan does not orbit");
        let moved = flight(&app);
        assert!(
            (moved.dir - start.dir).dot(right_of) < 0.0,
            "{button:?}: drag right moves fly left"
        );
        assert!(
            (moved.dir - start.dir).dot(start.heading) > 0.0,
            "{button:?}: drag down moves fly forward"
        );
        assert_eq!(moved.altitude_km, start.altitude_km);

        // Releasing stops panning immediately (no touch-style glide).
        clear(&mut app);
        mouse(&mut app).release(button);
        app.update();
        let stopped = flight(&app);
        app.update();
        assert_eq!(flight(&app), stopped, "{button:?} release stops at once");
    }
}

#[test]
fn right_drag_looks_and_combines_with_wasd() {
    let (mut app, _) = unity_app();
    let start = flight(&app);
    let right_of = start.heading.cross(start.up());

    mouse(&mut app).press(MouseButton::Right);
    keys(&mut app).press(KeyCode::KeyW);
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::new(40.0, 20.0);
    app.update();

    let intent = app.world().resource::<FlightIntent>();
    assert_eq!(intent.look_delta, Vec2::new(40.0, 20.0));
    assert!(intent.movement.move_local.z < 0.0);
    let next = flight(&app);
    assert!(
        (next.heading - start.heading).dot(right_of) > 0.0,
        "right-drag right turns right"
    );
    assert!(
        app.world().resource::<GlobeLook>().offset_deg == 0.0,
        "vertical tilt is disabled on the globe"
    );
    assert!(
        (next.dir - start.dir).dot(start.heading) > 0.0,
        "W still flies while right-dragging"
    );
}

#[test]
fn scroll_dollies_along_the_look_direction_on_globe_and_region() {
    // On the globe (locked straight down at 90°): scrolling up descends straight toward Earth's
    // centre without drifting horizontally.
    let (mut app, _) = unity_app();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 1_000.0;
    app.update();
    let start = flight(&app);
    app.world_mut()
        .resource_mut::<AccumulatedMouseScroll>()
        .unit = MouseScrollUnit::Line;
    app.world_mut()
        .resource_mut::<AccumulatedMouseScroll>()
        .delta = Vec2::new(0.0, 1.0);
    app.update();
    let after = flight(&app);
    assert!(
        after.altitude_km < start.altitude_km,
        "scroll up descends toward the globe"
    );
    assert!(
        (after.dir - start.dir).dot(start.heading).abs() < 1e-9,
        "overhead scroll descends straight down"
    );

    // In Minecraft mode, scroll stays purely vertical.
    let (mut mc_app, _) = unity_app();
    mc_app.insert_resource(ControlScheme::Minecraft);
    mc_app
        .world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 1_000.0;
    mc_app.update();
    let mc_start = flight(&mc_app);
    mc_app
        .world_mut()
        .resource_mut::<AccumulatedMouseScroll>()
        .unit = MouseScrollUnit::Line;
    mc_app
        .world_mut()
        .resource_mut::<AccumulatedMouseScroll>()
        .delta = Vec2::new(0.0, 1.0);
    mc_app.update();
    let mc_after = flight(&mc_app);
    assert!(mc_after.altitude_km < mc_start.altitude_km);
    assert!(
        mc_after.dir.distance(mc_start.dir) < 1e-9,
        "Minecraft scroll moves vertically only"
    );

    // In a region: looking down 45° dollies forward and down; looking up 45° indoors dollies
    // forward and up.
    let down_state = FlyState {
        pos_m: DVec3::new(0.0, 500.0, 0.0),
        yaw: 0.0,
        pitch: pitch_for_look_deg(45.0).to_radians(),
        ..default()
    };
    let dolly_intent = FlightIntent {
        dt_s: 0.02,
        scroll_lines: 1.0,
        scroll_dolly: true,
        ..default()
    };
    let (sf, sc) = dolly_intent.scroll_move_at(45.0);
    assert!(sf > 0.0 && sc < 0.0 && (sf + sc).abs() < 1e-5);
    let stepped = fly_step(
        down_state,
        FlyInput {
            scroll_forward: sf,
            scroll_climb: sc,
            dt_s: 0.02,
            ..default()
        },
        |_, _| 0.0,
        &[],
    );
    assert!(stepped.pos_m.z < down_state.pos_m.z && stepped.pos_m.y < down_state.pos_m.y);

    let (sf_up, sc_up) = dolly_intent.scroll_move_at(-45.0);
    assert!(sf_up > 0.0 && sc_up > 0.0 && (sf_up - sc_up).abs() < 1e-5);
}

#[test]
fn alt_left_drag_orbits_the_globe_around_the_center_pivot() {
    let (mut app, _) = unity_app();
    let pivot = camera_over_a_spot_ahead(&mut app);
    let start = flight(&app);
    let start_dist = start.dir.angle_between(pivot);

    // Alt + Left-drag horizontally: orbits around `pivot` at constant angular distance.
    keys(&mut app).press(KeyCode::AltLeft);
    mouse(&mut app).press(MouseButton::Left);
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::new(100.0, 0.0);
    app.update();
    assert!(app.world().resource::<FlightIntent>().orbit.is_some());
    let orbited = flight(&app);
    assert!(
        orbited.dir.distance(start.dir) > 1e-3,
        "orbit moves around the pivot"
    );
    assert!(
        (orbited.dir.angle_between(pivot) - start_dist).abs() < 1e-6,
        "distance to pivot stays constant"
    );
    assert_eq!(orbited.altitude_km, start.altitude_km);
    // Heading still aims toward the pivot.
    let to_pivot = (pivot - orbited.dir * orbited.dir.dot(pivot)).normalize();
    assert!(
        orbited.heading.dot(to_pivot) > 0.999,
        "heading still faces pivot: {}",
        orbited.heading.dot(to_pivot)
    );

    // Pure vertical globe orbit keeps the centre ray on the pivot.
    let pose_hit = |f: &GlobeFlight, offset_deg: f64| -> DVec3 {
        let p = globe_chase_pose(f, offset_deg);
        let dir = (p.target - p.eye).normalize();
        let along = -p.eye.dot(dir);
        let cross = p.eye + along * dir;
        let chord = (EARTH_RADIUS_KM.powi(2) - cross.length_squared()).sqrt();
        (p.eye + (along - chord) * dir).normalize()
    };
    let f0 = GlobeFlight {
        altitude_km: 1_500.0,
        ..GlobeFlight::start(20.0, 10.0)
    };
    let l0 = GlobeLook { offset_deg: 0.0 };
    let center0 = pose_hit(&f0, l0.offset_deg);
    let (f1, l1) = orbit_globe_step(f0, l0, center0, Vec2::new(60.0, 40.0));
    assert_eq!(
        l1.offset_deg, 0.0,
        "vertical globe orbit offset stays locked overhead"
    );
    let center1 = pose_hit(&f1, l1.offset_deg);
    assert!(
        center1.angle_between(center0) < 1e-3,
        "centre ray stayed on pivot: {} rad off",
        center1.angle_between(center0)
    );
}

#[test]
fn region_orbit_circles_the_pivot_and_respects_floor() {
    let pivot = DVec3::new(0.0, 0.0, 0.0);
    let start = FlyState {
        pos_m: DVec3::new(0.0, 50.0, 100.0),
        yaw: 0.0,
        pitch: -20f32.to_radians(),
        ..default()
    };
    let r0 = start.pos_m.distance(pivot);

    // Horizontal drag right: orbits clockwise from above and turns right so heading keeps facing
    // `pivot`.
    let (h, _) = orbit_fly_step(
        start,
        pivot,
        Vec2::new(100.0, 0.0),
        0.02,
        false,
        false,
        |_, _| 0.0,
        &[],
    );
    assert!((h.pos_m.distance(pivot) - r0).abs() < 1e-4);
    assert!((h.pos_m.y - 50.0).abs() < 1e-4);
    assert!(h.yaw < 0.0);
    let fwd = (Quat::from_rotation_y(h.yaw) * Vec3::NEG_Z).as_dvec3();
    let to_pivot_xz = DVec3::new(pivot.x - h.pos_m.x, 0.0, pivot.z - h.pos_m.z).normalize();
    assert!(
        fwd.dot(to_pivot_xz) > 0.999,
        "heading keeps facing pivot: {}",
        fwd.dot(to_pivot_xz)
    );

    // Vertical drag down: climbs higher around the pivot and steepens pitch downward.
    let (v, _) = orbit_fly_step(
        start,
        pivot,
        Vec2::new(0.0, 80.0),
        0.02,
        false,
        false,
        |_, _| 0.0,
        &[],
    );
    assert!(v.pos_m.y > start.pos_m.y, "drag down orbits higher");
    assert!(v.pitch < start.pitch, "drag down looks further down");
    assert!((v.pos_m.distance(pivot) - r0).abs() < 1e-3);

    // Dragging up near ground never sinks below ground + FLY_CLEARANCE_M.
    let low = FlyState {
        pos_m: DVec3::new(0.0, 2.0, 20.0),
        yaw: 0.0,
        pitch: -20f32.to_radians(),
        ..default()
    };
    let (clamped, _) = orbit_fly_step(
        low,
        pivot,
        Vec2::new(0.0, -500.0),
        0.02,
        false,
        false,
        |_, _| 0.0,
        &[],
    );
    assert!(
        clamped.pos_m.y >= f64::from(FLY_CLEARANCE_M) - 1e-6,
        "clamped above ground: {}",
        clamped.pos_m.y
    );
    let _ = LOOK_RADIANS_PER_PX;
}

#[test]
fn alt_with_arrows_turns_and_tilts_the_globe_view() {
    let (mut app, _) = unity_app();
    let per_frame_px = KEY_PITCH_DEG_PER_S.to_radians() * STEP.as_secs_f32() / LOOK_RADIANS_PER_PX;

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
        let m = app.world().resource::<FlightIntent>().movement;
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
        let intent = app.world().resource::<FlightIntent>();
        assert_eq!(
            (
                intent.movement.move_local,
                intent.movement.turn,
                intent.movement.pitch
            ),
            (Vec3::ZERO, 0.0, -sign)
        );
        assert_eq!(
            intent.look_delta,
            Vec2::new(0.0, sign * per_frame_px),
            "{alt:?} + {arrow:?}"
        );
        let offset = app.world().resource::<GlobeLook>().offset_deg;
        assert_eq!(offset, 0.0, "{alt:?} + {arrow:?}: locked overhead");
        assert!(flight(&app).dir.distance(start.dir) < 1e-6, "did not move");
    }
}
