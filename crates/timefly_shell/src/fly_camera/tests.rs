use proptest::prelude::*;

use super::*;
use crate::application::flight::CAMERA_START_ALTITUDE_M;
use timefly_core::flight::chase::CHASE_FLY_BELOW_CENTRE_DEG;
use timefly_core::flight::obstacles::clear_height_m;
use timefly_core::region::grid::RegionGrid;

/// [`super::fly_step`] with no obstacles (every M3 test).
fn fly_step(state: FlyState, input: FlyInput, surface_m: impl Fn(f64, f64) -> f64) -> FlyState {
    super::fly_step(state, input, surface_m, &[])
}

fn flat(h: f64) -> impl Fn(f64, f64) -> f64 {
    move |_, _| h
}

fn input(move_local: Vec3, dt_s: f32) -> FlyInput {
    FlyInput {
        move_local,
        scroll_climb: 0.0,
        scroll_forward: 0.0,
        look_delta: Vec2::ZERO,
        turn: 0.0,
        min_descent_mps: 0.0,
        dt_s,
        confined: false,
        indoors: false,
        keep_tilt: false,
    }
}

/// The axes the keys give with the throttles at `cruise` and `climb` and `codes` held.
fn held(cruise: f32, climb: f32, codes: &[KeyCode]) -> KeyInput {
    let mut throttles = crate::flight_input::Throttles::default();
    throttles.set(cruise, climb);
    let mut keys = ButtonInput::<KeyCode>::default();
    for &code in codes {
        keys.press(code);
    }
    crate::flight_input::throttle_step(throttles, &keys, 0.01, true).1
}

/// The clearance and the ceiling in f64, as the fly's height is.
const CLEARANCE: f64 = FLY_CLEARANCE_M as f64;
const CEILING: f64 = CAMERA_CEILING_M as f64;
const EDGE: f64 = EDGE_M as f64;

fn floor(surface: &impl Fn(f64, f64) -> f64, p: DVec3) -> f64 {
    surface(p.x, p.z) + f64::from(FLY_CLEARANCE_M)
}

/// Steep, rough terrain spanning −5,000 to +8,000 m: two crossed ridgelines, a short-wave
/// ripple and a cliff, with the parameters from the strategy.
fn terrain(a: f32, b: f32, k: f32, cliff: f32) -> impl Fn(f64, f64) -> f64 {
    move |x: f64, z: f64| {
        let (x, z) = (x as f32, z as f32);
        let ridges = (x * k).sin() * (z * k * 1.3 + a).cos();
        let ripple = (x * 0.01 + z * 0.013 + b).sin();
        let step = if x > cliff { 4_000.0 } else { 0.0 };
        f64::from((1_500.0 + 4_500.0 * ridges + 1_500.0 * ripple + step).clamp(-5_000.0, 8_000.0))
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(400)))]

    /// After every step, the camera is at least the clearance above the surface and at
    /// most at the ceiling, at boost speed and frame times up to 0.5 s, over steep terrain.
    #[test]
    fn clearance_holds_for_large_steps(
        a in -3.0f32..3.0,
        b in -3.0f32..3.0,
        k in 1e-5f32..2e-3,
        cliff in -200_000.0f32..200_000.0,
        x in -200_000.0f64..200_000.0,
        z in -200_000.0f64..200_000.0,
        above in 0.0f64..60_000.0,
        yaw in -4.0f32..4.0,
        pitch in -1.5f32..1.5,
        steps in prop::collection::vec(
            (
                (-1.0f32..1.0, -1.0f32..1.0, -1.0f32..1.0),
                (-300.0f32..300.0, -300.0f32..300.0),
                0.0f32..=0.5,
                any::<bool>(),
                // The wheel's burst: about -7.5 per line at 60 fps (mostly a few lines), a
                // flick far more.
                prop_oneof![
                    2 => Just(0.0f32),
                    3 => -20.0f32..20.0,
                    1 => -200.0f32..200.0,
                ],
            ),
            1..24,
        ),
    ) {
        let ground = terrain(a, b, k, cliff);
        let start = DVec3::new(x, 0.0, z);
        let y = (floor(&ground, start) + above).min(CEILING);
        let mut state = FlyState { pos_m: DVec3::new(x, y, z), yaw, pitch, ..Default::default()  };
        for ((mx, my, mz), (lx, ly), dt_s, boost, scroll) in steps {
            // Most steps cruise at 4x: the brief's worst case. Half the descents are fast
            // (−4x, F1).
            let cruise = if boost || dt_s > 0.1 { 4.0 } else { 1.0 };
            let climb = if lx > 0.0 && my < 0.0 { 4.0 * my } else { my };
            let step = FlyInput {
                move_local: Vec3::new(mx, climb, mz * cruise),
                scroll_climb: scroll,
                scroll_forward: 0.0,
                look_delta: Vec2::new(lx, ly),
                turn: 0.0,
                min_descent_mps: 0.0,
                dt_s,
                confined: false,
                indoors: false,
                keep_tilt: false,
            };
            state = fly_step(state, step, &ground);
            let p = state.pos_m;
            prop_assert!(p.is_finite(), "{state:?}");
            prop_assert!(p.y >= floor(&ground, p), "{p} under {}", floor(&ground, p));
            prop_assert!(p.y <= CEILING, "{p} over the ceiling");
            let deg = state.pitch.to_degrees();
            prop_assert!((MIN_PITCH_DEG - 1e-3..=INDOOR_MAX_PITCH_DEG + 1e-3).contains(&deg));
        }
    }
}

// --- Low flight: obstacles, bounce and slide (M4 Task 11) ---------------------------------

const DT: f32 = 1.0 / 60.0;
const R: f64 = FLY_RADIUS_M as f64;

/// A fly 2 m over flat ground at sea level (cruising at the 2 m/s floor), facing north.
fn low(x: f64, z: f64, yaw: f32) -> FlyState {
    FlyState {
        pos_m: DVec3::new(x, 2.0, z),
        yaw,
        pitch: 0.0,
        ..default()
    }
}

/// A 10 m trunk of radius 0.2 m standing at `(x, z)` on the ground.
fn trunk(x: f64, z: f64, radius_m: f32) -> Obstacle {
    Obstacle::Capsule {
        base_m: DVec3::new(x, 0.0, z),
        height_m: 10.0,
        radius_m,
    }
}

fn forward(throttle: f32) -> FlyInput {
    input(Vec3::new(0.0, 0.0, -throttle), DT)
}

/// The horizontal distance from `p` to a trunk's axis.
fn axis_m(o: &Obstacle, p: DVec3) -> f64 {
    (p.xz() - o.xz()).length()
}

#[test]
fn grass_height_is_slow() {
    assert_eq!(MIN_SPEED_MPS, 2.0);
    assert_eq!(fly_speed(0.5), 2.0);
    assert_eq!(fly_speed(FLY_CLEARANCE_M), 2.0);
    assert_eq!(FLY_CLEARANCE_M, 0.5);
}

#[test]
fn flying_into_a_trunk_bounces_back() {
    let t = trunk(0.0, -1.0, 0.2);
    let mut s = low(0.0, 0.0, 0.0);
    assert_eq!(fly_speed(2.0), 2.0, "the fixture flies at 2 m/s");
    let mut bumped = None;
    for frame in 0..120 {
        let (next, bump) = fly_step_reporting(s, forward(1.0), flat(0.0), &[t]);
        s = next;
        assert!(!t.holds(s.pos_m, R), "frame {frame}: inside at {}", s.pos_m);
        if bump.is_some() {
            bumped = bump;
            break;
        }
    }
    let bump = bumped.expect("the fly hit the trunk");
    assert!((bump.speed_mps - 2.0).abs() < 0.05, "{bump:?}");
    // The bounce: 0.8 m/s back along the normal (+z, away from the trunk).
    assert!((s.bounce.length() - 0.8).abs() < 0.05, "{s:?}");
    assert!(s.bounce.normalize().dot(Vec3::Z) > 0.999, "{s:?}");
    // Released, the fly reverses at about 0.8 m/s, fading under 0.05 m/s within 0.3 s.
    let mut prev = s.pos_m;
    for frame in 0..60 {
        s = fly_step(s, input(Vec3::ZERO, DT), flat(0.0));
        let v = (s.pos_m - prev) / f64::from(DT);
        prev = s.pos_m;
        assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
        assert_eq!(s.yaw, 0.0, "a contact never turns the fly");
        if frame == 0 {
            assert!(
                v.z > 0.0 && (v.length() - 0.8).abs() < 0.05,
                "reversing at {v}"
            );
        }
        if frame as f32 * DT >= BOUNCE_DECAY_S {
            assert!(v.length() < 0.05, "frame {frame}: still moving at {v}");
        }
    }
}

#[test]
fn holding_forward_does_not_bounce_twice() {
    let t = trunk(0.0, -1.0, 0.2);
    let mut s = low(0.0, 0.0, 0.0);
    let mut bumps = Vec::new();
    let mut touching = None;
    for frame in 0..120 {
        let (next, bump) = fly_step_reporting(s, forward(1.0), flat(0.0), &[t]);
        s = next;
        if bump.is_some() {
            bumps.push(frame);
            touching.get_or_insert(frame);
        }
        assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
        // After the first contact it rests against the trunk (held forward, it never
        // leaves it by more than a few millimetres).
        if touching.is_some() {
            let d = axis_m(&t, s.pos_m);
            assert!(
                (0.3 - 1e-4..0.3 + 0.03).contains(&d),
                "frame {frame}: {d} from the axis"
            );
        }
    }
    // Ruling R11-2: one bounce per push. Held forward against the trunk for 2 s (five
    // cooldowns), it bounces once and then rests.
    assert_eq!(bumps.len(), 1, "{bumps:?}");
    assert!(
        touching.is_some_and(|f| f < 40),
        "the fixture reaches the trunk"
    );
}

/// Ruling R11-2: letting go (or turning away) re-arms the bounce, so pushing in again bounces
/// again.
#[test]
fn releasing_and_pressing_again_bounces_again() {
    let t = trunk(0.0, -1.0, 0.2);
    let mut s = low(0.0, 0.0, 0.0);
    let mut bumps = Vec::new();
    // In until the first bump; let go for half a second (the bounce carries it off); in
    // again for a second.
    let mut released_at = None;
    for frame in 0..240 {
        let throttle = match released_at {
            None => 1.0,
            Some(at) if frame < at + 30 => 0.0,
            Some(_) => 1.0,
        };
        let (next, bump) = fly_step_reporting(s, forward(throttle), flat(0.0), &[t]);
        s = next;
        if bump.is_some() {
            bumps.push(frame);
            released_at.get_or_insert(frame + 1);
        }
        assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
    }
    assert_eq!(bumps.len(), 2, "{bumps:?}");
    assert!(bumps[1] > bumps[0] + 30, "{bumps:?}");
}

/// Review Focus 5: under a cruise throttle held forward throughout, a bounce re-arms once the
/// fly has slid clear of the trunk (not only once the keys stop pushing), so turning back
/// into it bounces again.
#[test]
fn a_cruise_into_a_trunk_bounces_again_after_sliding_clear() {
    let t = trunk(0.0, -1.0, 0.2);
    // Off the axis, so the contact normal is 60° from the path: it bounces (1 m/s in) and
    // slides off the trunk's east side.
    let mut s = low(0.3 * 60f64.to_radians().sin(), 0.0, 0.0);
    let step = |s: FlyState| fly_step_reporting(s, forward(1.0), flat(0.0), &[t]);
    let mut first = None;
    for _ in 0..120 {
        let (next, bump) = step(s);
        s = next;
        if bump.is_some() {
            first = s.pushing;
            break;
        }
    }
    let (held, n) = first.expect("the fixture bounces off the trunk");
    assert_eq!(held, t);
    // Held on, it slides off without bouncing again, past the trunk's axis and a cooldown on.
    for frame in 0..120 {
        let (next, bump) = step(s);
        s = next;
        assert!(bump.is_none(), "frame {frame}: bounced while sliding");
        assert!(!t.holds(s.pos_m, R));
        if s.pos_m.z < -1.1 && s.since_bounce_s >= BOUNCE_COOLDOWN_S {
            break;
        }
    }
    assert!(s.pos_m.z < -1.1 && s.since_bounce_s >= BOUNCE_COOLDOWN_S);
    assert!(axis_m(&t, s.pos_m) > 0.3 + 0.05, "slid clear: {}", s.pos_m);
    // Turned back into it: a heading inside the cone that meets the trunk, near the cone's
    // western edge, so the keys still push into the first bounce's normal.
    let to_axis = (t.xz() - s.pos_m.xz()).normalize();
    let half = (0.3 / axis_m(&t, s.pos_m)).asin();
    // (x, z) as a plane's (x, y): a positive angle turns from south (+z) toward west (−x).
    let dir = bevy::math::DVec2::from_angle(0.8 * half).rotate(to_axis);
    assert!(
        dir.x < 0.0 && dir.y > 0.0,
        "{dir}: toward the trunk, from its north-east"
    );
    s.yaw = (-dir.x).atan2(-dir.y) as f32;
    let mut second = None;
    for frame in 0..120 {
        let wish = fly_wish(&s, &forward(1.0), &flat(0.0)).velocity;
        // The hazard: the old rule (pushing into the first normal) still holds the bounce.
        assert!(
            -wish.dot(n.as_dvec3()) > f64::from(BOUNCE_MIN_MPS),
            "frame {frame}: no longer pushing into {n}: at {}, {wish}",
            s.pos_m
        );
        let (next, bump) = step(s);
        s = next;
        assert!(!t.holds(s.pos_m, R));
        if bump.is_some() {
            second = bump;
            break;
        }
    }
    let bump = second.expect("a second bounce off the trunk");
    assert!(bump.speed_mps > BOUNCE_MIN_MPS, "{bump:?}");
}

#[test]
fn a_bounce_reports_its_surface_and_speed() {
    let rock = Obstacle::Sphere {
        centre_m: DVec3::new(0.0, 2.0, -2.0),
        radius_m: 0.8,
    };
    for (o, surface) in [
        (trunk(0.0, -1.0, 0.2), BumpSurface::Wood),
        (rock, BumpSurface::Rock),
    ] {
        let mut s = low(0.0, 0.0, 0.0);
        // Forward until the first bump, then let go.
        let mut bumps = Vec::new();
        for _ in 0..90 {
            let held = if bumps.is_empty() { 1.0 } else { 0.0 };
            let (next, bump) = fly_step_reporting(s, forward(held), flat(0.0), &[o]);
            s = next;
            bumps.extend(bump);
        }
        assert_eq!(bumps.len(), 1, "{surface:?}: {bumps:?}");
        assert_eq!(bumps[0].surface, surface);
        assert!((bumps[0].speed_mps - 2.0).abs() < 0.05, "{bumps:?}");
    }
}

#[test]
fn slow_contacts_only_slide() {
    let t = trunk(0.0, -1.0, 0.2);
    let mut s = low(0.0, 0.0, 0.0);
    let throttle = 0.3 / fly_speed(2.0);
    let mut touched = false;
    for frame in 0..300 {
        let (next, bump) = fly_step_reporting(s, forward(throttle), flat(0.0), &[t]);
        s = next;
        assert!(bump.is_none(), "frame {frame}: a 0.3 m/s touch bounced");
        assert!(!t.holds(s.pos_m, R));
        touched |= axis_m(&t, s.pos_m) < 0.3 + 1e-3;
    }
    assert!(touched, "the fixture reaches the trunk");
    assert_eq!(s.bounce, Vec3::ZERO);
}

#[test]
fn a_glancing_contact_slides_along() {
    // A wide trunk (5 m) met at 30° to its surface: the normal at the contact is +x and the
    // fly comes in along (−sin 30°, 0, −cos 30°), yaw 30°.
    let t = trunk(0.0, 0.0, 5.0);
    let contact = DVec3::new(5.1, 2.0, 0.0);
    let dir = DVec3::new(-0.5, 0.0, -(3f64.sqrt() / 2.0));
    let yaw = 30f32.to_radians();
    let start = contact - dir * 1.0;
    let mut s = FlyState {
        pos_m: start,
        ..low(0.0, 0.0, yaw)
    };
    let mut sliding = Vec::new();
    for frame in 0..90 {
        let prev = s.pos_m;
        s = super::fly_step(s, forward(1.0), flat(0.0), &[t]);
        assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
        assert_eq!(s.yaw, yaw);
        if axis_m(&t, s.pos_m) < 5.1 + 1e-3 {
            // Along the surface: the motion less its component along the normal.
            let n = (prev - DVec3::ZERO).with_y(0.0).normalize();
            let v = (s.pos_m - prev) / f64::from(DT);
            sliding.push((v - n * v.dot(n)).length());
        }
    }
    assert!(
        sliding.len() > 20,
        "the fixture slides along the trunk: {sliding:?}"
    );
    for along in &sliding {
        assert!(*along >= 0.8 * 2.0, "slid at {along} m/s of 2: {sliding:?}");
    }
}

/// Straight down at `dt_s` at `multiple` times the descend speed (4 is the fast descent).
fn descend(multiple: f32, dt_s: f32) -> FlyInput {
    input(Vec3::new(0.0, -multiple, 0.0), dt_s)
}

/// F1: a −4 climb descends 4x as fast as −1 (high up and in the low band), only vertically:
/// a strafe beside it keeps its speed.
#[test]
fn a_minus_four_climb_is_the_old_fast_descent() {
    for agl in [500.0, 12.0, 1.5] {
        let s = FlyState {
            pos_m: DVec3::new(0.0, agl, 0.0),
            ..default()
        };
        // One short step, so neither ends on the floor.
        let drop =
            |multiple: f32| s.pos_m.y - fly_step(s, descend(multiple, 0.01), flat(0.0)).pos_m.y;
        let (plain, fast) = (drop(1.0), drop(4.0));
        assert!(plain > 0.0, "{agl} m: descends at all");
        assert!(
            (fast / plain - 4.0).abs() < 1e-3,
            "{agl} m: {fast} m against {plain} m"
        );
    }
    // Descending at 4x at 500 m: exactly 4x F1's speed.
    let s = FlyState {
        pos_m: DVec3::new(0.0, 500.0, 0.0),
        ..default()
    };
    let wish = |m: Vec3| fly_wish(&s, &input(m, 0.01), &flat(0.0)).velocity;
    let alone = wish(Vec3::new(0.0, -4.0, 0.0));
    assert!(
        (alone.y + f64::from(4.0 * fly_speed(500.0))).abs() < 1e-3,
        "{alone}"
    );
    // Strafing and cruising while descending fast: vertical speed is independent of horizontal
    // cruise (no flat cruise cap).
    let strafe = |down: f32| wish(Vec3::new(1.0, -down, 0.0));
    assert!((strafe(4.0).x - strafe(1.0).x).abs() < 1e-9);
    assert!((strafe(4.0).y - alone.y).abs() < 1e-9);
    for horizontal in [
        Vec3::new(0.0, -4.0, -4.0),
        Vec3::new(0.0, -4.0, -1.0),
        Vec3::new(1.0, -4.0, -4.0),
        Vec3::new(0.0, -4.0, 1.0),
    ] {
        let v = wish(horizontal);
        assert!(
            (v.y - alone.y).abs() < 1e-9,
            "{horizontal}: {} against {}",
            v.y,
            alone.y
        );
    }
    // Climbing at 1x is the plain speed up.
    assert!((wish(Vec3::Y).y - f64::from(fly_speed(500.0))).abs() < 1e-3);
}

/// The cruise and the climb are independent: a 4x cruise with a 1x climb moves horizontally
/// at four times the speed and up at one time it, never normalised together.
#[test]
fn cruise_and_climb_are_independent() {
    let s = FlyState {
        pos_m: DVec3::new(0.0, 100.0, 0.0),
        ..default()
    };
    let v = fly_wish(&s, &input(Vec3::new(0.0, 1.0, -4.0), 0.01), &flat(0.0)).velocity;
    let base = f64::from(fly_speed(100.0));
    // Facing north (yaw 0): forward is -z.
    assert!((-v.z - 4.0 * base).abs() < 4.0 * base * 1e-3, "{v}");
    assert!((v.y - base).abs() < base * 1e-3, "{v}");
    assert!(v.x.abs() < 1e-9);
}

/// A strafe with the cruise running is no faster than the larger of the two, along the
/// normalised sum.
#[test]
fn strafe_with_cruise_is_no_faster_than_the_larger() {
    let s = FlyState {
        pos_m: DVec3::new(0.0, 100.0, 0.0),
        ..default()
    };
    let base = f64::from(fly_speed(100.0));
    let h = |m: Vec3| {
        let v = fly_wish(&s, &input(m, 0.01), &flat(0.0)).velocity;
        (v.x, v.z)
    };
    let (x, z) = h(Vec3::new(1.0, 0.0, -4.0));
    assert!((x.hypot(z) - 4.0 * base).abs() < 4.0 * base * 1e-3);
    // The direction is the normalised sum: x : -z = 1 : 4.
    assert!((x / -z - 0.25).abs() < 1e-6, "{x} {z}");
    let (x, z) = h(Vec3::new(1.0, 0.0, -0.5));
    assert!((x.hypot(z) - base).abs() < base * 1e-3);
    assert!((-z / x - 0.5).abs() < 1e-6, "{x} {z}");
    // Strafe alone, and a diagonal of equal parts, are 1x.
    let (x, z) = h(Vec3::new(1.0, 0.0, -1.0));
    assert!((x.hypot(z) - base).abs() < base * 1e-3);
    assert!((x - -z).abs() < 1e-9);
}

/// Review fix round 1 (ruling F1-R1): horizontal input (strafe or cruise) never slows vertical
/// descent; the unified altitude curve sets vertical speed identically for stationary and
/// cruising flight.
#[test]
fn horizontal_input_never_slows_the_full_descent() {
    let s = FlyState {
        pos_m: DVec3::new(0.0, 500.0, 0.0),
        ..default()
    };
    let wish = |cruise: f32, codes: &[KeyCode]| {
        let k = held(cruise, CLIMB_RANGE.0, codes);
        let i = FlyInput {
            move_local: k.move_local,
            ..input(Vec3::ZERO, 0.01)
        };
        fly_wish(&s, &i, &flat(0.0)).velocity
    };
    let alone = wish(0.0, &[]).y;
    assert!(
        (alone + f64::from(4.0 * fly_speed(500.0))).abs() < 1e-3,
        "{alone}"
    );
    // Strafe and cruise keep the full vertical descent speed.
    for (cruise, codes) in [
        (0.0, &[KeyCode::ShiftLeft, KeyCode::ArrowLeft][..]),
        (4.0, &[][..]),
        (1.0, &[]),
        (-1.0, &[]),
        (4.0, &[KeyCode::ShiftLeft, KeyCode::ArrowRight]),
    ] {
        let v = wish(cruise, codes);
        assert!(
            (v.y - alone).abs() < 1e-9,
            "cruise {cruise}, {codes:?}: {} m/s against {alone} m/s",
            v.y
        );
    }
    // Full cruise still flies at 4x, with the descent beside it.
    let k = held(CRUISE_RANGE.1, CLIMB_RANGE.0, &[]);
    assert_eq!((k.move_local.y, k.move_local.z), (-4.0, -4.0));
}

/// Review fix round 1: a hop's return pace (`min_descent_mps`) floors only a descent the
/// keys ask for; it never moves a fly that is climbing or left alone, and a faster descent of
/// the player's own is kept.
#[test]
fn a_return_pace_floors_only_a_descent() {
    let s = FlyState {
        pos_m: DVec3::new(0.0, 500.0, 0.0),
        ..default()
    };
    let vertical = |m: Vec3, min: f32| {
        let i = FlyInput {
            min_descent_mps: min,
            ..input(m, 0.01)
        };
        fly_wish(&s, &i, &flat(0.0)).velocity.y
    };
    let down = Vec3::new(0.0, -1.0, 0.0);
    let fast_down = Vec3::new(0.0, -4.0, 0.0);
    let plain = f64::from(fly_speed(500.0));
    assert!((vertical(down, 1_000.0) + 1_000.0).abs() < 1e-6);
    assert!((vertical(down, 1.0) + plain).abs() < 1e-6);
    assert!((vertical(fast_down, 1_000.0) + 4.0 * plain).abs() < 1e-3);
    assert_eq!(
        vertical(Vec3::new(0.0, 1.0, 0.0), 1_000.0),
        vertical(Vec3::new(0.0, 1.0, 0.0), 0.0)
    );
    assert_eq!(vertical(Vec3::ZERO, 1_000.0), 0.0);
    assert_eq!(vertical(Vec3::new(0.0, 0.0, -1.0), 1_000.0), 0.0);
}

/// F1: a fast descent never ends a step below the floor, over steep ground and at frame
/// times up to [`MAX_STEP_S`], and lands on it.
#[test]
fn a_fast_descent_never_goes_below_the_floor() {
    let ground = terrain(0.7, -1.1, 1e-3, 50_000.0);
    for dt in [DT, 0.1, MAX_STEP_S] {
        for (x, z) in [(0.0, 0.0), (1_234.5, -987.0), (-20_000.0, 7_500.0)] {
            let mut s = FlyState {
                pos_m: DVec3::new(x, ground(x, z) + 3_000.0, z),
                ..default()
            };
            let mut overshoots = false;
            for _ in 0..400 {
                let wish = fly_wish(&s, &descend(4.0, dt), &ground).velocity;
                // The hazard: unfloored, this step would end below the floor.
                overshoots |= s.pos_m.y + wish.y * f64::from(dt) < floor(&ground, s.pos_m) - 1e-9;
                s = fly_step(s, descend(4.0, dt), &ground);
                assert!(
                    s.pos_m.y >= floor(&ground, s.pos_m) - 1e-9,
                    "{dt} s at ({x}, {z}): {} under {}",
                    s.pos_m.y,
                    floor(&ground, s.pos_m)
                );
            }
            assert!(overshoots, "{dt} s at ({x}, {z}): the floor never engaged");
            assert!((s.pos_m.y - floor(&ground, s.pos_m)).abs() < 1e-9, "landed");
        }
    }
}

/// F1: a fast descent onto a boulder or a trunk's top never tunnels through it, at long
/// frame times up to [`MAX_STEP_S`] (a step that, unsplit, would carry the fly from over its
/// top to below its middle), and bounces at most once while it is held (ruling R11-2).
#[test]
fn a_fast_descent_onto_a_boulder_or_trunk_never_tunnels() {
    let boulder = Obstacle::Sphere {
        centre_m: DVec3::new(0.0, 1.0, 0.0),
        radius_m: 1.0,
    };
    let stump = Obstacle::Capsule {
        base_m: DVec3::ZERO,
        height_m: 3.0,
        radius_m: 0.25,
    };
    for (o, x) in [(boulder, 0.0), (stump, 0.05)] {
        for dt in [0.3, MAX_STEP_S] {
            // Half a metre over its top.
            let mut s = FlyState {
                pos_m: DVec3::new(x, o.top_m() + 0.5, 0.0),
                ..default()
            };
            // The hazard: one unsplit step from there ends below its middle.
            let wish = fly_wish(&s, &descend(4.0, dt), &flat(0.0)).velocity;
            assert!(
                s.pos_m.y + wish.y * f64::from(dt) < o.top_m() / 2.0,
                "{o:?} at {dt} s: {} m/s",
                wish.y
            );
            let mut bumps = 0;
            for _ in 0..60 {
                let (next, bump) = super::fly_step_reporting(s, descend(4.0, dt), flat(0.0), &[o]);
                s = next;
                bumps += usize::from(bump.is_some());
                assert!(
                    !o.holds(s.pos_m, R),
                    "{o:?} at {dt} s: inside at {}",
                    s.pos_m
                );
            }
            match o {
                // Straight down onto its crown: it bounces once and rests on top.
                Obstacle::Sphere { .. } => {
                    assert_eq!(bumps, 1, "{o:?} at {dt} s");
                    assert!(s.pos_m.y >= o.top_m(), "{o:?} at {dt} s: {}", s.pos_m);
                }
                // A trunk pushes out sideways only (no vertical motion into it, so no
                // bounce): the fly slides off its top and down its side to the floor.
                Obstacle::Capsule { .. } => {
                    assert!(bumps <= 1, "{o:?} at {dt} s: {bumps} bounces");
                    assert!(axis_m(&o, s.pos_m) >= 0.35 - 1e-6, "{}", s.pos_m);
                }
                Obstacle::MovingBox { .. }
                | Obstacle::Shell { .. }
                | Obstacle::Slab { .. }
                | Obstacle::Plate { .. }
                | Obstacle::OrientedBox { .. }
                | Obstacle::Rock(_) => {
                    unreachable!("no boxes or rock here")
                }
            }
        }
    }
}

/// Task 13 (F1 review): a fast descent in one [`MAX_STEP_S`] hitch frame from about 300 m and
/// 1,000 m above the ground onto a boulder is caught where its path first meets the boulder,
/// across the boulder's whole catch width: from the crown out to its flank, where the chord
/// the path cuts through it is shorter than an even share of the step under the 1,024-substep
/// cap. Boulders seated on flat ground, from the smallest field boulder's collider
/// (0.3 m × 1.15) to the largest (2.5 m × 1.15).
#[test]
fn a_hitch_frames_fast_descent_never_tunnels_through_a_boulder() {
    for agl in [300.0, 1_000.0] {
        for radius in [0.345, 1.0, 1.84, 2.875] {
            let boulder = Obstacle::Sphere {
                centre_m: DVec3::new(0.0, radius, 0.0),
                radius_m: radius as f32,
            };
            let catch = radius + R;
            for share in [0.0, 0.5, 0.9, 0.97, 0.995] {
                let d = share * catch;
                let s = FlyState {
                    pos_m: DVec3::new(d, agl, 0.0),
                    ..default()
                };
                // The hazard: the step reaches the floor (one unsplit step goes far below).
                let wish = fly_wish(&s, &descend(4.0, MAX_STEP_S), &flat(0.0)).velocity;
                assert!(
                    agl + wish.y * f64::from(MAX_STEP_S) < 0.0,
                    "{agl} m: {wish}"
                );
                let next = super::fly_step(s, descend(4.0, MAX_STEP_S), flat(0.0), &[boulder]);
                assert!(
                    !boulder.holds(next.pos_m, R),
                    "{agl} m, r {radius}, d {d}: inside at {}",
                    next.pos_m
                );
                // Where the path first meets the boulder (its upper surface at this offset).
                let first = radius + (catch * catch - d * d).sqrt();
                let dx = next.pos_m.x - d;
                assert!(
                    next.pos_m.y >= first - 1e-3 || dx.abs() > 1e-6,
                    "{agl} m, r {radius}, d {d}: through it to {}",
                    next.pos_m
                );
            }
        }
    }
}

#[test]
fn descending_across_a_trunk_top_bounces_before_passing_it() {
    let state = FlyState {
        pos_m: DVec3::new(0.0, 20.6, 2.0),
        ..low(0.0, 2.0, 0.0)
    };
    let trunk = Obstacle::Capsule {
        base_m: DVec3::ZERO,
        height_m: 20.0,
        radius_m: 0.25,
    };
    let (next, hit) = super::fly_step_reporting(
        state,
        input(Vec3::new(0.0, -4.0, -4.0), 0.1),
        flat(0.0),
        &[trunk],
    );
    assert!(hit.is_some());
    assert!(next.pos_m.z > 0.0);
}

#[test]
fn low_substeps_never_tunnel_through_a_thin_trunk() {
    // Boosted at 19 m AGL (61 m/s) through a 5 cm trunk in one 0.1 s step.
    let t = Obstacle::Capsule {
        base_m: DVec3::new(0.0, 0.0, -3.0),
        height_m: 40.0,
        radius_m: 0.05,
    };
    let s = FlyState {
        pos_m: DVec3::new(0.0, 19.0, 0.0),
        ..low(0.0, 0.0, 0.0)
    };
    let next = super::fly_step(s, input(Vec3::new(0.0, 0.0, -4.0), 0.1), flat(0.0), &[t]);
    assert!(next.pos_m.z > -3.0, "tunnelled to {}", next.pos_m);
    assert!(axis_m(&t, next.pos_m) >= 0.15 - 1e-4, "{}", next.pos_m);
}

/// M5 Task 11: a wall (a building's side) 10 m wide and 10 m tall whose face stands at
/// `z = face_z`, facing +z, turned `yaw` about the face's middle.
fn wall(face_z: f64, half_thick: f32) -> Obstacle {
    Obstacle::OrientedBox {
        centre_m: DVec3::new(0.0, 5.0, face_z - f64::from(half_thick)),
        half_m: Vec3::new(5.0, 5.0, half_thick),
        yaw: 0.0,
    }
}

/// M5 Task 11 (A6): flying straight into a building's wall stops the fly on its face, with
/// one bounce off it reported as a wall, and holding forward keeps it there.
#[test]
fn flying_into_a_wall_stops_on_its_face_and_bounces() {
    let w = wall(-1.0, 2.0);
    let mut s = low(0.0, 0.0, 0.0);
    let mut bumps = Vec::new();
    for frame in 0..240 {
        let (next, bump) = fly_step_reporting(s, forward(1.0), flat(0.0), &[w]);
        s = next;
        assert!(!w.holds(s.pos_m, R), "frame {frame}: inside at {}", s.pos_m);
        assert!(
            s.pos_m.z >= -1.0 + R - 1e-6,
            "frame {frame}: past the face at {}",
            s.pos_m
        );
        bumps.extend(bump);
    }
    assert_eq!(bumps.len(), 1, "{bumps:?}");
    assert_eq!(bumps[0].surface, BumpSurface::Wall);
    assert!((bumps[0].speed_mps - 2.0).abs() < 0.05, "{bumps:?}");
    assert!(bumps[0].normal.dot(Vec3::Z) > 0.999, "{bumps:?}");
    // Held against the face.
    assert!((s.pos_m.z - (-1.0 + R)).abs() < 0.02, "{}", s.pos_m);
    assert_eq!(s.yaw, 0.0, "a contact never turns the fly");
}

/// M5 Task 11: a wall met at 30 degrees to its face slides the fly along it at the share of
/// its speed along the face.
#[test]
fn a_wall_met_at_an_angle_slides_along() {
    let w = wall(-0.5, 2.0);
    let yaw = 30f32.to_radians();
    let mut s = low(0.0, 0.0, yaw);
    let mut along = Vec::new();
    for frame in 0..240 {
        let prev = s.pos_m;
        s = super::fly_step(s, forward(0.3 / fly_speed(2.0)), flat(0.0), &[w]);
        assert!(!w.holds(s.pos_m, R), "frame {frame}: inside");
        if s.pos_m.z < -0.5 + R + 1e-3 {
            along.push((prev.x - s.pos_m.x) / f64::from(DT));
        }
    }
    assert!(
        along.len() > 30,
        "the fixture slides along the wall: {along:?}"
    );
    // 0.3 m/s at 30 degrees: 0.15 m/s along the face (slow enough not to bounce).
    for v in &along[1..] {
        assert!((v - 0.15).abs() < 0.01, "slid at {v} m/s: {along:?}");
    }
}

/// M5 Task 11: boosted at 19 m above the ground (61 m/s) at a 30 cm wall, in one 0.1 s step
/// and over many: the low substeps ([`LOW_SUBSTEP_M`]) never carry the fly through it.
#[test]
fn low_substeps_never_tunnel_through_a_wall_at_60_mps() {
    let mut w = wall(-3.0, 0.15);
    if let Obstacle::OrientedBox {
        half_m, centre_m, ..
    } = &mut w
    {
        half_m.y = 25.0;
        centre_m.y = 25.0;
    }
    let mut s = FlyState {
        pos_m: DVec3::new(0.0, 19.0, 0.0),
        ..low(0.0, 0.0, 0.0)
    };
    let step = input(Vec3::new(0.0, 0.0, -4.0), 0.1);
    assert!(fly_wish(&s, &step, &flat(0.0)).velocity.length() > 60.0);
    for frame in 0..30 {
        s = super::fly_step(s, step, flat(0.0), &[w]);
        assert!(
            s.pos_m.z >= -3.0 + R - 1e-6,
            "frame {frame}: through to {}",
            s.pos_m
        );
        assert!(!w.holds(s.pos_m, R));
    }
}

/// M5 Task 11: [`the_fly_never_ends_inside_an_obstacle`] among buildings (boxes of every size
/// and turn) and a few trunks.
#[test]
fn the_fly_never_ends_inside_a_building() {
    use proptest::test_runner::{Config, TestRunner};
    let strategy = (
        (-3.0f64..3.0, -3.0f64..3.0, 0.0f64..3.0, -4.0f32..4.0),
        prop::collection::vec(
            (-5.0f64..5.0, -5.0f64..5.0, 2.0f32..30.0, 0.05f32..1.5),
            0..4,
        ),
        prop::collection::vec(
            (
                -8.0f64..8.0,
                -8.0f64..8.0,
                (0.15f32..6.0, 1.0f32..6.0, 0.15f32..6.0),
                -3.2f32..3.2,
            ),
            1..8,
        ),
        prop::collection::vec(
            (
                (-1.0f32..1.0, -0.6f32..0.3, -1.0f32..0.2),
                -1.0f32..1.0,
                0.0f32..=0.12,
                any::<bool>(),
                prop_oneof![49 => Just(0.0f32), 1 => -200.0f32..200.0],
            ),
            1..120,
        ),
    );
    let touching = std::sync::atomic::AtomicUsize::new(0);
    let bounced = std::sync::atomic::AtomicUsize::new(0);
    let mut runner = TestRunner::new(Config {
        source_file: Some(file!()),
        ..Config::with_cases(timefly_core::testkit::proptest_cases(300))
    });
    runner
        .run(&strategy, |(terrain, trunks, boxes, steps)| {
            let (n, b) = obstacle_case(terrain, trunks, vec![], boxes, steps)?;
            touching.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
            bounced.fetch_add(b, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        })
        .unwrap();
    let (touching, bounced) = (touching.into_inner(), bounced.into_inner());
    println!("{touching} steps ended touching an obstacle; {bounced} bounced");
    assert!(
        bounced > 50,
        "only {bounced} bounces: the bounce rules are vacuous"
    );
    assert!(
        touching > 500,
        "only {touching} contacts: the property is vacuous"
    );
}

#[test]
fn a_fly_left_alone_after_a_bounce_settles() {
    let t = trunk(0.0, -1.0, 0.2);
    let mut s = low(0.0, 0.0, 0.0);
    for _ in 0..40 {
        s = super::fly_step(s, forward(1.0), flat(0.0), &[t]);
    }
    for _ in 0..60 {
        s = super::fly_step(s, input(Vec3::ZERO, DT), flat(0.0), &[t]);
    }
    let next = super::fly_step(s, input(Vec3::ZERO, DT), flat(0.0), &[t]);
    assert_eq!(next, s, "a fly left alone holds still");
    assert_eq!(s.bounce, Vec3::ZERO);
    assert_eq!(s.since_bounce_s, BOUNCE_COOLDOWN_S);
}

/// Task 1 minor M1: the f32 edge rule left an axis it did not stop alone, so the f64 step
/// could end up to half an f32 ulp (8 mm at 150 km) past the edge.
#[test]
fn a_confined_step_never_passes_the_edge() {
    // 1 cm short of the east edge, flying 1.2 cm east: f32 rounds the start down and the
    // end onto the edge, so the old rule kept the f64 step, 2 mm past.
    let s = FlyState {
        pos_m: DVec3::new(EDGE - 0.01, 2.0, 0.0),
        ..low(0.0, 0.0, -std::f32::consts::FRAC_PI_2)
    };
    let step = FlyInput {
        confined: true,
        ..input(Vec3::new(0.0, 0.0, -1.0), 0.006)
    };
    let next = fly_step(s, step, flat(0.0));
    assert!(
        next.pos_m.x <= EDGE,
        "{} past the edge",
        next.pos_m.x - EDGE
    );
    assert_eq!(next.pos_m.x, EDGE);
    // At the edge already, pushing out holds it there.
    let held = fly_step(next, step, flat(0.0));
    assert_eq!(held.pos_m.x, EDGE);
}

#[test]
fn a_trunk_cannot_push_a_confined_fly_over_the_edge() {
    let tree = trunk(EDGE - 0.12, 0.0, 0.2);
    let start = low(EDGE - 0.001, 0.31, 0.0);
    let advance = |confined| sweep_fly(start, -DVec3::Z, 0.08, confined, flat(0.0), &[tree]).0;
    assert!(!tree.holds(start.pos_m, R));
    assert!(advance(false).pos_m.x > EDGE);
    let end = advance(true).pos_m;
    assert!(end.x <= EDGE);
    assert!(!tree.holds(end, R));
}

/// Gentle hills (±30 m) for the obstacle property.
fn hills(a: f64, b: f64) -> impl Fn(f64, f64) -> f64 {
    move |x: f64, z: f64| 30.0 * (x * 0.05 + a).sin() * (z * 0.07 + b).cos()
}

/// One case of [`the_fly_never_ends_inside_an_obstacle`]: returns how many steps ended
/// touching an obstacle and how many bounced. Every step it checks the step's state machine
/// (the bounce, its cooldown and its fade) as well as the geometry.
#[expect(clippy::type_complexity, reason = "a proptest case's raw draws")]
fn obstacle_case(
    (a, b, above, yaw): (f64, f64, f64, f32),
    trunks: Vec<(f64, f64, f32, f32)>,
    rocks: Vec<(f64, f64, f32, f64)>,
    boxes: Vec<(f64, f64, (f32, f32, f32), f32)>,
    steps: Vec<((f32, f32, f32), f32, f32, bool, f32)>,
) -> Result<(usize, usize), TestCaseError> {
    let ground = hills(a, b);
    let mut obstacles = Vec::new();
    for (dx, dz, height, radius) in trunks {
        obstacles.push(Obstacle::Capsule {
            base_m: DVec3::new(dx, ground(dx, dz) - 1.0, dz),
            height_m: height,
            radius_m: radius,
        });
    }
    for (dx, dz, radius, sink) in rocks {
        obstacles.push(Obstacle::Sphere {
            centre_m: DVec3::new(dx, ground(dx, dz) + f64::from(radius) * sink, dz),
            radius_m: radius,
        });
    }
    // Buildings: boxes sunk half a metre into the ground at their centre.
    for (dx, dz, (hx, hy, hz), yaw) in boxes {
        obstacles.push(Obstacle::OrientedBox {
            centre_m: DVec3::new(dx, ground(dx, dz) + f64::from(hy) - 0.5, dz),
            half_m: Vec3::new(hx, hy, hz),
            yaw,
        });
    }
    let start = DVec3::new(0.0, ground(0.0, 0.0) + CLEARANCE + above, 0.0);
    let y = clear_height_m(start, R, &obstacles);
    let mut state = FlyState {
        pos_m: DVec3::new(0.0, y, 0.0),
        yaw,
        pitch: 0.0,
        ..default()
    };
    let mut touching = 0;
    let mut bounced = 0;
    // Seconds since the last bounce, counted from the end of its step (`None` before one).
    let mut since_bump: Option<f32> = None;
    for ((mx, my, mz), turn, dt_s, boost, scroll) in steps {
        // Some steps cruise at 4x, and half of the unboosted ones descend fast (F1).
        let cruise = if boost { 4.0 } else { 1.0 };
        let climb = if !boost && turn > 0.0 && my < 0.0 {
            4.0 * my
        } else {
            my
        };
        let step = FlyInput {
            move_local: Vec3::new(mx, climb, mz * cruise),
            scroll_climb: scroll,
            scroll_forward: 0.0,
            look_delta: Vec2::ZERO,
            turn,
            min_descent_mps: 0.0,
            dt_s,
            confined: false,
            indoors: false,
            keep_tilt: false,
        };
        let before = state;
        let (next, bump) = fly_step_reporting(before, step, &ground, &obstacles);
        state = next;
        // A contact never turns the fly: the heading and view are the obstacle-free step's.
        let free = super::fly_step(before, step, &ground, &[]);
        prop_assert_eq!((state.yaw, state.pitch), (free.yaw, free.pitch));
        // The bounce's clock stops at the cooldown, and a faded bounce is gone.
        prop_assert!(state.since_bounce_s <= BOUNCE_COOLDOWN_S, "{state:?}");
        if state.since_bounce_s >= BOUNCE_DECAY_S {
            prop_assert_eq!(state.bounce, Vec3::ZERO, "{:?}", state);
        }
        let dt = step.dt_s.clamp(0.0, MAX_STEP_S);
        if let Some(bump) = bump {
            bounced += 1;
            // One bounce per push (ruling R11-2): never off the obstacle the last bounce
            // came off while the keys still push into it and the fly heads into it.
            let wish = fly_wish(&before, &step, &ground).velocity;
            if let (Some((held, n)), Some((now, _))) = (before.pushing, state.pushing) {
                prop_assert!(
                    held != now
                        || -wish.dot(n.as_dvec3()) < f64::from(BOUNCE_MIN_MPS)
                        || !heads_into(&held, before.pos_m, wish),
                    "bounced again off {now:?} while pushing into it"
                );
            }
            // Bounces are a cooldown apart: the rest of the last bounce's step, the steps
            // since and this one's time cover it.
            if let Some(since) = since_bump {
                prop_assert!(
                    since + dt >= BOUNCE_COOLDOWN_S - 1e-5,
                    "bounces {} s apart",
                    since + dt
                );
            }
            since_bump = Some(state.since_bounce_s);
            // At most the restitution of the fastest it could have come in: the keys'
            // speed: the larger horizontal multiple and the vertical one, at right angles
            // (4 each at most: √2 × 4, ruling F1-R1; a faded bounce adds nothing once the
            // cooldown is over).
            let fastest = wish.length() as f32;
            prop_assert!(
                bump.speed_mps <= fastest * (1.0 + 1e-5),
                "{bump:?} vs {fastest}"
            );
            prop_assert!(
                state.bounce.length() <= BOUNCE_RESTITUTION * fastest * (1.0 + 1e-4),
                "{:?} from {fastest} m/s",
                state.bounce
            );
        } else {
            // Between bounces it only fades (or loses what pushes into an obstacle). Measured in
            // f64 and within a few f32 ulps: the bounce is stored in f32, so a flick's 60 m/s
            // bounce projected off a trunk can round a hair longer (f32 spacing there is
            // 7.6e-6 m/s) though the projection itself never lengthens it.
            let (now, was) = (
                state.bounce.as_dvec3().length(),
                before.bounce.as_dvec3().length(),
            );
            prop_assert!(
                now <= was * (1.0 + 1e-6) + 1e-9,
                "{:?} grew from {:?}",
                state.bounce,
                before.bounce
            );
            since_bump = since_bump.map(|s| s + dt);
        }
        let p = state.pos_m;
        prop_assert!(p.is_finite(), "{state:?}");
        prop_assert!(
            p.y >= floor(&ground, p) - 1e-9,
            "{p} under {}",
            floor(&ground, p)
        );
        for o in &obstacles {
            prop_assert!(!o.holds(p, R), "{p} inside {o:?}");
        }
        touching += usize::from(obstacles.iter().any(|o| o.contact(p, R + 1e-2).is_some()));
    }
    Ok((touching, bounced))
}

/// The mutation check's shrunk case (review fix round 1): wedged between two overlapping
/// boulders, where the push-outs disagree, the substep is undone and the fly never ends
/// inside either (without the undo it ended 0.17 m inside the first).
#[test]
fn wedged_between_two_boulders_the_step_is_undone() {
    let case = obstacle_case(
        (-1.8317337051345801, 1.802816105327648, 0.0, -2.9510663),
        vec![],
        vec![
            (0.0, 0.798836339664461, 1.9194275, -0.45021643758923735),
            (0.0, 2.1533625677820343, 1.8928336, 0.0),
        ],
        vec![],
        vec![
            ((0.0, 0.0, -0.6797439), 0.0, 0.08276266, true, 0.0),
            ((0.13866763, 0.0, -0.3362775), 0.0, 0.1050667, true, 0.0),
            ((0.0, 0.0, -0.8640012), 0.0, 0.046199564, false, 0.0),
            ((0.0, -0.5388592, -0.4286418), 0.0, 0.08990151, false, 0.0),
        ],
    );
    let (touching, _) = case.expect("never inside, never under the floor");
    assert!(touching > 0, "the fly reaches the boulders");
}

/// Promoted from the retired `fly_camera.txt` regression seed `e6656fb6…`.
#[test]
fn retired_fly_camera_seed_1_never_ends_inside_an_obstacle() {
    let case = obstacle_case(
        (1.9154987390285476, -1.7567803656337442, 0.0, 3.8229072),
        vec![(2.734276956815105, 3.2277584317667762, 2.0, 1.2331742)],
        vec![(0.3212179925361253, 3.509402473614505, 1.0674587, 0.0)],
        vec![],
        vec![
            (
                (0.69962764, -0.36238325, -0.6711726),
                0.96843094,
                0.029337358,
                true,
                0.0,
            ),
            (
                (-0.26734325, 0.0, -0.48179376),
                -0.95202976,
                0.02291219,
                true,
                0.0,
            ),
            (
                (0.78912634, 0.0, -0.49723998),
                -0.17707504,
                0.10290892,
                true,
                0.0,
            ),
            (
                (0.026855182, 0.0, -0.9085932),
                -0.8059119,
                0.07024394,
                true,
                0.0,
            ),
            (
                (-0.05586386, 0.0, -0.8161794),
                0.71829987,
                0.09730383,
                true,
                0.0,
            ),
            (
                (0.8836747, 0.0, -0.61117035),
                0.021136839,
                0.030044787,
                false,
                0.0,
            ),
            (
                (0.5540143, 0.0, -0.2387832),
                -0.25713173,
                0.04567608,
                false,
                0.0,
            ),
            (
                (-0.89105225, 0.0, -0.11806076),
                0.20473267,
                0.11142689,
                false,
                0.0,
            ),
            (
                (-0.08526931, 0.0, -0.4120412),
                -0.13810523,
                0.047351554,
                false,
                0.0,
            ),
            (
                (0.4149133, 0.0, -0.4124851),
                -0.97770524,
                0.06117596,
                false,
                0.0,
            ),
            (
                (-0.4106275, 0.0, -0.914366),
                -0.7296021,
                0.08933591,
                false,
                0.0,
            ),
            (
                (0.61895657, 0.0, -0.14245698),
                -0.17666985,
                0.067346886,
                false,
                0.0,
            ),
            (
                (-0.3927296, 0.0, -0.41219223),
                0.74426824,
                0.06215474,
                false,
                0.0,
            ),
            (
                (-0.48909697, 0.0, -0.09377789),
                -0.5444659,
                0.071651965,
                true,
                0.0,
            ),
            ((0.79758996, 0.0, -0.074970834), 0.0, 0.07433376, true, 0.0),
            ((-0.2229864, 0.0, 0.0), -0.46174946, 0.03749465, false, 0.0),
            ((-0.48869038, 0.0, -0.33737814), 0.0, 0.10858113, true, 0.0),
            (
                (0.9405572, 0.24458586, -0.8290429),
                -0.57172465,
                0.039461132,
                true,
                0.0,
            ),
            (
                (-0.5961045, -0.33303583, -0.54968166),
                0.44938797,
                0.098682225,
                true,
                0.0,
            ),
            ((0.6169195, -0.3190141, 0.0), 0.0, 0.117979035, true, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.022723334, false, 0.0),
            ((0.3840335, 0.0, -0.9337829), 0.0, 0.102152586, true, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.080060974, false, 0.0),
            ((0.82837975, 0.0, 0.0), 0.0, 0.08115202, true, 0.0),
            ((0.0, 0.0, -0.6048022), 0.0, 0.07839972, false, 0.0),
            ((0.0, 0.0, -0.5724223), 0.0, 0.041820563, false, 0.0),
            ((0.0, 0.0, -0.8713877), 0.0, 0.07020333, false, 0.0),
            ((0.0, 0.0, -0.73517054), 0.0, 0.059138704, false, 0.0),
            ((0.0, 0.0, -0.517215), 0.0, 0.0, false, 0.0),
            ((-0.4688405, 0.0, 0.0), 0.0, 0.07384829, false, 0.0),
            ((0.0, 0.0, -0.89627504), 0.0, 0.05470113, false, 0.0),
        ],
    );
    case.expect("never inside, never under the floor");
}

/// Promoted from the retired `fly_camera.txt` regression seed `763b77cc…`.
#[test]
fn retired_fly_camera_seed_2_never_ends_inside_an_obstacle() {
    let case = obstacle_case(
        (
            1.9443962579853793,
            -1.6188239980413441,
            2.7793409392598036,
            0.94628567,
        ),
        vec![],
        vec![
            (-1.7681131675982957, 0.7470034266256903, 1.4074296, 0.0),
            (-2.1238457844402547, 0.0, 1.9702919, -0.4310740735718789),
        ],
        vec![],
        vec![
            ((0.0, 0.0, 0.0), -0.55155516, 0.06954573, false, 0.0),
            (
                (0.37015125, -0.322809, -0.3802472),
                0.0,
                0.0644579,
                true,
                0.0,
            ),
            ((0.0, 0.0, -0.47639346), 0.0, 0.039434187, true, 0.0),
            ((0.0, -0.32900438, 0.0), 0.8510175, 0.050404064, false, 0.0),
            (
                (0.41633633, -0.46841833, -0.58077246),
                0.0,
                0.09239657,
                true,
                0.0,
            ),
            (
                (-0.34910446, -0.045395877, -0.062040143),
                0.0,
                0.099636406,
                true,
                0.0,
            ),
            ((0.0, -0.53526443, 0.0), 0.21652275, 0.11431766, false, 0.0),
            ((-0.46071973, 0.0, -0.43242908), 0.0, 0.05630198, true, 0.0),
            ((0.0, -0.48812783, 0.0), 0.0, 0.054096013, true, 0.0),
            ((0.0, -0.59837997, 0.0), 0.004713979, 0.07876524, false, 0.0),
        ],
    );
    case.expect("never inside, never under the floor");
}

/// Promoted from the retired `fly_camera.txt` regression seed `f3679d58…`.
#[test]
fn retired_fly_camera_seed_3_never_ends_inside_an_obstacle() {
    let case = obstacle_case(
        (
            0.7950420213589356,
            0.28100740409067654,
            2.7029615169495873,
            -1.1845473,
        ),
        vec![
            (1.3464295912968751, -0.5527065087495979, 2.5030773, 1.060817),
            (1.524994937418373, -0.07867448305335255, 2.0, 0.79791),
        ],
        vec![
            (
                2.3297045337435804,
                2.326518530280078,
                1.9967947,
                -0.26381556292618796,
            ),
            (0.0, -1.4817298241194103, 1.4682384, 0.4369698572059571),
        ],
        vec![],
        vec![
            (
                (-0.40794733, -0.08003189, -0.13237557),
                -0.98444396,
                0.11631016,
                true,
                0.0,
            ),
            (
                (0.7690743, -0.075861864, 0.0),
                0.0657709,
                0.07443789,
                false,
                0.0,
            ),
            ((0.0, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            (
                (0.9858953, -0.12444412, -0.37975773),
                0.20929104,
                0.038326774,
                true,
                0.0,
            ),
            ((0.15679948, 0.0, 0.0), 0.0, 0.049249705, false, 0.0),
            (
                (0.91192174, 0.26143962, -0.5973721),
                0.0,
                0.116369404,
                true,
                0.0,
            ),
            ((0.0, 0.1365412, -0.77843374), 0.0, 0.0, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            ((-0.6362956, 0.0, 0.0), 0.7842768, 0.1090652, true, 0.0),
            ((0.0, 0.0, 0.0), 0.5038518, 0.116983056, false, 0.0),
            ((-0.9638533, 0.0, 0.0), 0.0, 0.06837272, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            ((0.0, 0.0, 0.0), -0.56911063, 0.09339905, false, 0.0),
            (
                (0.17767213, -0.36961937, 0.0),
                0.61474776,
                0.08430949,
                false,
                0.0,
            ),
            ((0.0, 0.0, -0.91212183), 0.0, 0.035146397, false, 0.0),
            ((-0.5086354, 0.0, -0.9765732), 0.0, 0.04826069, false, 0.0),
            (
                (0.82798874, 0.0, -0.2022471),
                0.8135065,
                0.09865342,
                true,
                0.0,
            ),
            ((-0.20537515, 0.0, -0.31401977), 0.0, 0.0, false, 0.0),
            ((0.42363355, 0.0, 0.0), 0.0, 0.0, false, 0.0),
            ((0.7375324, 0.0, 0.0), 0.0, 0.0123848915, false, 0.0),
            ((0.0, -0.5593183, 0.0), 0.7226595, 0.09708225, false, 0.0),
            ((0.0, 0.0, 0.0), -0.5279225, 0.050994024, false, 0.0),
            (
                (0.3739279, 0.0, -0.35050768),
                -0.9787066,
                0.10751065,
                true,
                0.0,
            ),
            (
                (-0.8264172, 0.0, -0.78778124),
                0.593421,
                0.06200183,
                false,
                0.0,
            ),
            ((0.0, 0.0, -0.35919452), 0.0, 0.067333445, false, 0.0),
            ((0.6317756, 0.0, -0.70923114), 0.0, 0.023657193, true, 0.0),
            ((0.0, 0.0, 0.0), 0.9827761, 0.0, false, 0.0),
            (
                (0.07403153, -0.43203127, -0.09830235),
                0.0,
                0.11121616,
                true,
                0.0,
            ),
            (
                (-0.7253879, -0.22437382, 0.13325119),
                0.0,
                0.10624137,
                true,
                0.0,
            ),
            ((-0.80292404, 0.0, -0.30951545), 0.0, 0.08348582, false, 0.0),
            (
                (-0.8466517, -0.5799279, -0.35610646),
                0.8463348,
                0.0736243,
                false,
                0.0,
            ),
            ((0.4995422, 0.0, -0.19908051), 0.0, 0.047941383, true, 0.0),
            ((-0.8447273, -0.3498992, 0.0), 0.0, 0.020070247, false, 0.0),
            ((-0.70536226, 0.0, 0.0), 0.0, 0.06345074, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.07693886, false, 0.0),
            ((0.0, 0.0, 0.0), 0.0, 0.055650726, false, 0.0),
            ((0.9351797, 0.0, 0.0), 0.0, 0.025172321, true, 0.0),
            (
                (0.9621161, -0.49945733, -0.5158836),
                0.64238465,
                0.06290149,
                true,
                0.0,
            ),
        ],
    );
    case.expect("never inside, never under the floor");
}

/// The fly is never inside a trunk or a boulder and never below the floor, over random
/// hills, obstacles, inputs and frame times (extending [`clearance_holds_for_large_steps`]).
/// Run by hand so the cases' contacts can be counted: the property must not hold only
/// because the fly never met anything.
#[test]
fn the_fly_never_ends_inside_an_obstacle() {
    use proptest::test_runner::{Config, TestRunner};
    let strategy = (
        (-3.0f64..3.0, -3.0f64..3.0, 0.0f64..3.0, -4.0f32..4.0),
        prop::collection::vec(
            (-5.0f64..5.0, -5.0f64..5.0, 2.0f32..30.0, 0.05f32..1.5),
            0..24,
        ),
        prop::collection::vec(
            (-5.0f64..5.0, -5.0f64..5.0, 0.3f32..2.5, -0.5f64..0.6),
            0..12,
        ),
        prop::collection::vec(
            (
                // Mostly forward and down, so the fly meets what stands round it.
                (-1.0f32..1.0, -0.6f32..0.3, -1.0f32..0.2),
                -1.0f32..1.0,
                0.0f32..=0.12,
                any::<bool>(),
                // Rare, as a flick sends the fly away from what it should meet.
                prop_oneof![49 => Just(0.0f32), 1 => -200.0f32..200.0],
            ),
            1..120,
        ),
    );
    let touching = std::sync::atomic::AtomicUsize::new(0);
    let bounced = std::sync::atomic::AtomicUsize::new(0);
    // `source_file` so a failing case's seed is saved to `proptest-regressions` and replayed.
    let mut runner = TestRunner::new(Config {
        source_file: Some(file!()),
        ..Config::with_cases(timefly_core::testkit::proptest_cases(400))
    });
    runner
        .run(&strategy, |(terrain, trunks, rocks, steps)| {
            let (n, b) = obstacle_case(terrain, trunks, rocks, vec![], steps)?;
            touching.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
            bounced.fetch_add(b, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        })
        .unwrap();
    let touching = touching.into_inner();
    let bounced = bounced.into_inner();
    println!("{touching} steps ended touching an obstacle; {bounced} bounced");
    assert!(
        bounced > 100,
        "only {bounced} bounces: the bounce rules are vacuous"
    );
    assert!(
        touching > 1_000,
        "only {touching} contacts: the property is vacuous"
    );
}

/// [`the_fly_never_ends_inside_an_obstacle`] with the wheel on about half the steps, mostly
/// a few lines' bursts (a line is about 7.5 at 60 fps) and now and then a flick, with the
/// fly starting up to 12 m over the obstacles, so bursts land on trunk and boulder tops.
/// The bounce-speed bounds in [`obstacle_case`] include the scroll's climb (it is part of
/// the wish speed), so they stay true on scroll steps.
#[test]
fn a_scroll_burst_never_puts_the_fly_inside_an_obstacle() {
    use proptest::test_runner::{Config, TestRunner};
    let strategy = (
        (-3.0f64..3.0, -3.0f64..3.0, 0.0f64..12.0, -4.0f32..4.0),
        prop::collection::vec(
            (-5.0f64..5.0, -5.0f64..5.0, 2.0f32..30.0, 0.05f32..1.5),
            0..24,
        ),
        prop::collection::vec(
            (-5.0f64..5.0, -5.0f64..5.0, 0.3f32..2.5, -0.5f64..0.6),
            0..12,
        ),
        prop::collection::vec(
            (
                (-1.0f32..1.0, -0.6f32..0.3, -1.0f32..0.2),
                -1.0f32..1.0,
                0.0f32..=0.12,
                any::<bool>(),
                prop_oneof![
                    1 => Just(0.0f32),
                    1 => prop_oneof![3 => -20.0f32..20.0, 1 => -200.0f32..200.0],
                ],
            ),
            1..120,
        ),
    );
    let touching = std::sync::atomic::AtomicUsize::new(0);
    let mut runner = TestRunner::new(Config {
        source_file: Some(file!()),
        ..Config::with_cases(timefly_core::testkit::proptest_cases(400))
    });
    runner
        .run(&strategy, |(terrain, trunks, rocks, steps)| {
            let (n, _) = obstacle_case(terrain, trunks, rocks, vec![], steps)?;
            touching.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        })
        .unwrap();
    let touching = touching.into_inner();
    println!("{touching} steps ended touching an obstacle");
    assert!(
        touching >= 100,
        "only {touching} contacts: the property is vacuous"
    );
}

/// Review Focus 1: grass height at the field's edge. A 2 m/s step of one 60 Hz frame
/// (3.3 cm) at 149 km out moves the fly exactly, though f32 positions there are 1.6 cm
/// apart, and the camera's render translation moves with it.
#[test]
fn a_slow_step_at_the_field_edge_moves_exactly() {
    // The ground 150 m under the fly, so the clearance holds it at 2.5 m.
    let ground = flat(2.5 - f64::from(FLY_CLEARANCE_M));
    let start = FlyState {
        pos_m: DVec3::new(149_000.0, 2.5, -149_000.0),
        // Facing south, already aligned for level flight so only translation moves the eye.
        yaw: std::f32::consts::PI,
        pitch: 0.0,
        ..Default::default()
    };
    let dt = 1.0 / 60.0;
    let throttle = 2.0 / fly_speed(FLY_CLEARANCE_M);
    let next = fly_step(start, input(Vec3::new(0.0, 0.0, -throttle), dt), &ground);
    let moved = next.pos_m - start.pos_m;
    assert!(
        (moved.length() - 2.0 / 60.0).abs() < 1e-6,
        "moved {moved} ({} m)",
        moved.length()
    );
    assert_eq!(next.pos_m.y, 2.5);

    let eye = |s: &FlyState| region_chase_pose(s, &ground).eye;
    let mut origin = crate::render_origin::RenderOrigin::default();
    assert!(origin.recentre(eye(&start).xz()));
    assert_eq!(
        origin.origin_m,
        bevy::math::DVec2::new(150_000.0, -150_000.0)
    );
    let shift = origin.to_render(eye(&next)) - origin.to_render(eye(&start));
    assert!(
        (shift.as_dvec3() - moved).length() < 1e-4,
        "the camera moved {shift}, the fly {moved}"
    );
}

#[test]
fn speed_scales_with_height_above_ground() {
    // Level flight north over flat land: the distance covered per second grows with the
    // height, within the cruise limits; the cruise multiple multiplies it.
    let level = |y: f64, multiple: f32| {
        let forward = Vec3::new(0.0, 0.0, -multiple);
        let s = FlyState {
            pos_m: DVec3::new(0.0, y, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Default::default()
        };
        let next = fly_step(s, input(forward, 0.1), flat(500.0));
        assert!((next.pos_m.y - y).abs() < 1e-3, "level flight stays level");
        (-(next.pos_m.z - s.pos_m.z) / 0.1) as f32
    };
    let low = level(500.0 + 400.0, 1.0);
    let high = level(500.0 + 8_000.0, 1.0);
    assert!((low - fly_speed(400.0)).abs() < 0.5, "{low}");
    assert!((high - 8_000.0 * SPEED_PER_M_AGL).abs() < 1.0, "{high}");
    assert!(high > 10.0 * low, "{low} vs {high}");
    assert!((level(500.0 + 8_000.0, 4.0) - 4.0 * high).abs() < 2.0);
    // Height counts from the surface, wherever it is: over a dry basin below sea level, from
    // its floor.
    let basin = fly_step(
        FlyState {
            pos_m: DVec3::new(0.0, 1_000.0, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Default::default()
        },
        input(Vec3::new(0.0, 0.0, -1.0), 0.1),
        flat(-300.0),
    );
    assert!((-basin.pos_m.z as f32 / 0.1 - fly_speed(1_300.0)).abs() < 0.5);
    // The limits.
    assert_eq!(fly_speed(0.0), MIN_SPEED_MPS);
    assert_eq!(fly_speed(1.0e6), MAX_SPEED_MPS);
}

#[test]
fn a_confined_step_stops_at_the_edge_and_climbs_nothing_beyond_it() {
    // Flat inside; a 20 km wall just past the east edge, which a confined fly never reaches.
    let ground = |x: f64, _z: f64| if x > EDGE + 100.0 { 20_000.0 } else { 100.0 };
    let s = FlyState {
        pos_m: DVec3::new(EDGE - 100.0, 5_000.0, 0.0),
        yaw: -std::f32::consts::FRAC_PI_2, // facing east
        pitch: 0.0,
        ..Default::default()
    };
    let step = FlyInput {
        confined: true,
        ..input(Vec3::new(0.0, 0.0, -4.0), 0.1)
    };
    let next = fly_step(s, step, ground);
    assert_eq!(next.pos_m.x, EDGE, "{next:?}");
    assert_eq!(
        next.pos_m.y, 5_000.0,
        "lifted over ground it never reached: {next:?}"
    );
    // Unconfined, the same step flies out over the wall.
    let free = fly_step(s, input(Vec3::new(0.0, 0.0, -4.0), 0.1), ground);
    assert!(
        free.pos_m.x > EDGE + 1_000.0 && free.pos_m.y > 20_000.0,
        "{free:?}"
    );
}

#[test]
fn fly_step_has_no_edge() {
    // The step itself neither pushes back nor stops at the field's edge (M3 Task 9): the
    // shell keeps the fly inside it (`FlyControls::confined`) except under a hop's cloud.
    let ground = flat(100.0);
    let out = FlyState {
        pos_m: DVec3::new(EDGE + 10_000.0, 5_000.0, -EDGE - 4_000.0),
        yaw: 0.0,
        pitch: 0.0,
        ..Default::default()
    };
    assert_eq!(fly_step(out, input(Vec3::ZERO, 0.1), &ground), out);
    let mut s = FlyState {
        pos_m: DVec3::new(EDGE - 1_000.0, 8_000.0, 0.0),
        yaw: -std::f32::consts::FRAC_PI_2, // facing east
        pitch: 0.0,
        ..Default::default()
    };
    for _ in 0..20 {
        let next = fly_step(s, input(Vec3::new(0.0, 0.0, -1.0), 0.1), &ground);
        assert!(
            (next.pos_m.x - s.pos_m.x - f64::from(fly_speed(8_000.0 - 100.0)) * 0.1).abs() < 1.0,
            "{next:?}"
        );
        s = next;
    }
    assert!(s.pos_m.x > EDGE + 10_000.0, "{s:?}");
}

#[test]
fn look_turns_and_stays_within_the_chase_range() {
    let s = FlyState::default();
    let look = |dx: f32, dy: f32| {
        fly_step(
            s,
            FlyInput {
                look_delta: Vec2::new(dx, dy),
                dt_s: 0.016,
                ..default()
            },
            flat(0.0),
        )
    };
    // Dragging right turns right (east): yaw decreases.
    assert!(look(10.0, 0.0).yaw < s.yaw);
    // Dragging down looks down further.
    assert!(look(0.0, 10.0).pitch < s.pitch);
    assert_eq!(look(0.0, 1.0e6).pitch, MIN_PITCH_DEG.to_radians());
    assert_eq!(look(0.0, -1.0e6).pitch, MAX_PITCH_DEG.to_radians());
    assert_eq!(look(0.0, 0.0).pos_m, s.pos_m);
}

#[test]
fn moves_follow_the_heading_and_the_keys() {
    // M3: the drag tilts the view, not the flight path (design §5.2, brief Task 3), so `W`
    // flies level along the heading even while the view looks down. (M2 flew along the
    // pitched view.)
    let s = FlyState {
        pos_m: DVec3::new(0.0, 5_000.0, 0.0),
        yaw: 0.0,
        pitch: -START_PITCH_DEG.to_radians(),
        ..Default::default()
    };
    let step = |m: Vec3| fly_step(s, input(m, 0.1), flat(0.0)).pos_m - s.pos_m;
    // W flies north, level.
    let w = step(Vec3::new(0.0, 0.0, -1.0));
    assert!(w.z < 0.0 && w.y.abs() < 1e-3 && w.x.abs() < 1e-3, "{w}");
    // D strafes east, level.
    let d = step(Vec3::X);
    assert!(d.x > 0.0 && d.y.abs() < 1e-3 && d.z.abs() < 1e-3, "{d}");
    // Space climbs straight up.
    let up = step(Vec3::Y);
    assert!(up.y > 0.0 && up.x.abs() < 1e-3 && up.z.abs() < 1e-3, "{up}");
    // Diagonal input is no faster than straight input.
    let diag = step(Vec3::new(1.0, 0.0, -1.0));
    assert!(diag.length() <= w.length() + 1e-2, "{diag} vs {w}");
    // A long hitch moves no farther than MAX_STEP_S.
    let hitch = fly_step(s, input(Vec3::X, 5.0), flat(0.0)).pos_m - s.pos_m;
    let capped = fly_step(s, input(Vec3::X, MAX_STEP_S), flat(0.0)).pos_m - s.pos_m;
    assert!((hitch - capped).length() < 1e-2);
}

#[test]
fn forward_flight_is_level_whatever_the_view_pitch() {
    let level = FlyState {
        pos_m: DVec3::new(0.0, 5_000.0, 0.0),
        yaw: 0.7,
        pitch: 0.0,
        ..Default::default()
    };
    let reference = fly_step(level, input(Vec3::new(0.0, 0.0, -1.0), 0.1), flat(0.0));
    for deg in [MIN_PITCH_DEG, -35.0, -START_PITCH_DEG, -5.0, MAX_PITCH_DEG] {
        let s = FlyState {
            pitch: deg.to_radians(),
            ..level
        };
        for m in [
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, -1.0),
        ] {
            let moved = fly_step(s, input(m, 0.1), flat(0.0)).pos_m - s.pos_m;
            assert!(moved.y.abs() < 1e-3, "pitch {deg}: {m} moved {moved}");
            assert!(moved.xz().length() > 1.0, "{deg}: {moved}");
        }
        // The same ground covered as with a level view.
        let w = fly_step(s, input(Vec3::new(0.0, 0.0, -1.0), 0.1), flat(0.0));
        assert!((w.pos_m - reference.pos_m).length() < 1e-2, "{deg}: {w:?}");
    }
}

#[test]
fn dragging_down_looks_further_down() {
    let s = FlyState::default();
    let dragged = |dy: f32| {
        fly_step(
            s,
            FlyInput {
                look_delta: Vec2::new(0.0, dy),
                dt_s: 0.016,
                ..default()
            },
            flat(0.0),
        )
    };
    let start = chase_look_pitch_deg(s.pitch);
    assert!(chase_look_pitch_deg(dragged(20.0).pitch) > start);
    assert!(chase_look_pitch_deg(dragged(-20.0).pitch) < start);
    // Monotonic over the whole range, and the range ends exactly at the look limits: no
    // dead zone where the pitch moves but the view does not.
    let mut last = f64::MIN;
    for k in 0..=100 {
        let deg = MAX_PITCH_DEG + (MIN_PITCH_DEG - MAX_PITCH_DEG) * k as f32 / 100.0;
        let look = chase_look_pitch_deg(deg.to_radians());
        assert!(look > last, "{deg}: {look} after {last}");
        last = look;
    }
    assert!((chase_look_pitch_deg(MIN_PITCH_DEG.to_radians()) - CHASE_LOOK_MAX_DEG).abs() < 1e-4);
    assert!((chase_look_pitch_deg(MAX_PITCH_DEG.to_radians()) - CHASE_LOOK_MIN_DEG).abs() < 1e-4);
    assert_eq!((MIN_PITCH_DEG, MAX_PITCH_DEG), (-90.0, 5.0));
}

#[test]
fn at_the_start_pitch_the_fly_sits_at_the_view_centre() {
    let s = FlyState::start(&RegionGrid {
        spec: timefly_core::region::grid::RegionSpec::new(
            timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(46.5, 10.0)),
            timefly_core::deep_time::YearsBp(0.0),
            1,
        ),
        inner: flat_field(timefly_core::region::REGION_SIZE_M),
        apron: flat_field(timefly_core::region::APRON_SIZE_M),
        boulders: Vec::new(),
    });
    let look = chase_look_pitch_deg(s.pitch);
    assert!((look - CHASE_START_LOOK_DEG).abs() < 1e-4, "{look}");
    let pose = region_chase_pose(&s, |_, _| 0.0);
    let to_fly = (s.pos_m - pose.eye).normalize();
    let to_target = (pose.target - pose.eye).normalize();
    let below = to_fly.angle_between(to_target).to_degrees();
    assert!(below.abs() < 1e-3, "{below}");
}

fn flat_field(size_m: f64) -> timefly_core::region::grid::Field {
    timefly_core::region::grid::Field::dry(3, size_m, vec![0.0; 9], vec![[0, 0, 0, 0]; 9])
}

/// A ceiling 15 m over the fly `s` and a floor `under_m` below it.
fn hall(s: &FlyState, under_m: f64) -> [Obstacle; 2] {
    [15.5, -under_m - 0.5].map(|over| Obstacle::OrientedBox {
        centre_m: s.pos_m + DVec3::Y * over,
        half_m: Vec3::new(40.0, 0.5, 40.0),
        yaw: 0.0,
    })
}

#[test]
fn indoors_the_view_tilts_far_up_and_comes_back_outside() {
    let s = FlyState {
        pos_m: DVec3::Y * 20.0,
        ..default()
    };
    let (hall, outside) = (true, false);
    let drag = |s: FlyState, y: f32, forward: f32, indoors: bool| {
        let step = FlyInput {
            look_delta: Vec2::new(0.0, y),
            indoors,
            ..input(Vec3::new(0.0, 0.0, -forward), 0.1)
        };
        fly_step(s, step, flat(0.0))
    };
    let highest = MAX_PITCH_DEG.to_radians();
    let up = drag(s, -1.0e6, 0.0, hall);
    assert_eq!(up.pitch, INDOOR_MAX_PITCH_DEG.to_radians());
    assert!((chase_look_pitch_deg(up.pitch) - INDOOR_LOOK_MIN_DEG).abs() < 1e-4);
    // Outside, a hovering fly keeps the tilt (a restored view, its building still loading), and
    // can only lower it.
    assert_eq!(drag(up, 0.0, 0.0, outside).pitch, up.pitch);
    assert_eq!(drag(up, -50.0, 0.0, outside).pitch, up.pitch);
    assert!(drag(up, 50.0, 0.0, outside).pitch < up.pitch);
    // Flying (strafing so no forward auto-alignment overrides the decay rate check), the view
    // comes down steadily to the usual limit and stays there.
    let mut out = up;
    for _ in 0..30 {
        let next = fly_step(
            out,
            FlyInput {
                indoors: outside,
                ..input(Vec3::X, 0.1)
            },
            flat(0.0),
        );
        let fall = (out.pitch - next.pitch).to_degrees();
        assert!((0.0..=0.1 * OUTDOOR_PITCH_DEG_PER_S + 1e-3).contains(&fall));
        out = next;
    }
    assert_eq!(out.pitch, highest);
    // A view within the usual range is left alone while strafing.
    let level = fly_step(
        s,
        FlyInput {
            indoors: outside,
            ..input(Vec3::X, 0.1)
        },
        flat(0.0),
    );
    assert_eq!(level.pitch, s.pitch);
    // Forward flight smoothly re-aligns pitch toward the height's angle.
    let mut fwd = s;
    for _ in 0..60 {
        fwd = drag(fwd, 0.0, 1.0, outside);
    }
    let want =
        pitch_for_look_deg(timefly_core::flight::chase::height_look_pitch_deg(20.0)).to_radians();
    assert!(
        (fwd.pitch - want).abs() < 0.05,
        "{} vs {}",
        fwd.pitch.to_degrees(),
        want.to_degrees()
    );
}

#[test]
fn looking_up_indoors_keeps_the_fly_in_view_and_the_eye_off_the_floor() {
    for under_m in [0.12, 0.5, 1.0, 3.0, 10.0] {
        let mut last = f64::INFINITY;
        for deg in 0..=INDOOR_MAX_PITCH_DEG as i32 {
            let s = FlyState {
                pos_m: DVec3::Y * 20.0,
                pitch: (deg as f32).to_radians(),
                ..default()
            };
            let hall = hall(&s, under_m);
            let pose = region_chase_pose_among(&s, |_, _| 0.0, &hall);
            let what = format!("{deg}° over a floor {under_m} m down: {pose:?}");
            // The view looks where its pitch says.
            let look = pose.target - pose.eye;
            let up = look.y.atan2(look.xz().length()).to_degrees();
            assert!((up - f64::from(deg)).abs() < 1e-3, "{what}");
            // The eye stays behind the fly, clear of the floor, and only comes nearer.
            let eye = pose.eye - s.pos_m;
            assert!(eye.z > 0.0 && eye.y > -under_m, "{what}");
            assert!(eye.length() >= INDOOR_NEAREST_M - 1e-9, "{what}");
            assert!(eye.length() <= last + 1e-9, "{what}, {last} m before");
            last = eye.length();
            // By the time it is tilted past 20° up it is close behind.
            assert!(deg < 25 || eye.length() <= INDOOR_FAR_M + 1e-3, "{what}");
            // With room beneath it the eye sinks far enough to keep the fly near the centre.
            let below = up - (-eye.y).atan2(eye.z).to_degrees();
            if under_m >= 1.0 {
                let kept = CHASE_FLY_BELOW_CENTRE_DEG + 1e-3;
                assert!((-1e-3..=kept).contains(&below), "{below}° below in {what}");
            }
        }
    }
}

/// The fly's angle below the centre of the view (degrees) in `pose`.
fn below_centre_deg(pose: &ChasePose, fly: DVec3) -> f64 {
    let down = |to: DVec3| (-to.y).atan2(to.xz().length()).to_degrees();
    down(fly - pose.eye) - down(pose.target - pose.eye)
}

#[test]
fn tilting_outdoors_moves_the_eye_and_keeps_the_fly_near_the_centre() {
    for agl in [0.5, 20.0, 4_000.0] {
        let mut last = f64::INFINITY;
        for deg in MIN_PITCH_DEG as i32..=MAX_PITCH_DEG as i32 {
            let s = FlyState {
                pos_m: DVec3::Y * agl,
                pitch: (deg as f32).to_radians(),
                ..default()
            };
            let pose = region_chase_pose(&s, |_, _| 0.0);
            let what = format!("{deg}° at {agl} m: {pose:?}");
            let below = below_centre_deg(&pose, s.pos_m);
            let up = timefly_core::flight::chase::height_fly_above_centre_deg(agl);
            let kept = -up - 1e-3..=CHASE_FLY_BELOW_CENTRE_DEG + 1e-3;
            assert!(kept.contains(&below), "{below}° below in {what}");
            // The eye comes down as the view tilts up, and never drops below the fly outdoors.
            let above = (pose.eye - s.pos_m).normalize().y;
            assert!(above >= -1e-9 && above <= last + 1e-9, "{what}");
            last = above;
        }
    }
}

#[test]
fn ground_rising_behind_the_fly_lifts_the_eye_and_leaves_the_look_alone() {
    // A slope of 15° up behind the fly, looking up out over the valley.
    let slope = |_: f64, z: f64| z * 15f64.to_radians().tan();
    for agl in [0.5, 50.0, 2_000.0] {
        let s = FlyState {
            pos_m: DVec3::Y * agl,
            pitch: MAX_PITCH_DEG.to_radians(),
            ..default()
        };
        let pose = region_chase_pose(&s, slope);
        let over = pose.eye.y - slope(pose.eye.x, pose.eye.z);
        assert!(over >= CHASE_CLEARANCE_M - 1e-6, "{agl} m: {over}");
        let look = pose.target - pose.eye;
        let up = look.y.atan2(look.xz().length()).to_degrees();
        assert!((up - 5.0).abs() < 1e-3, "{agl} m: looks {up}° up");
        let below = below_centre_deg(&pose, s.pos_m);
        assert!(below <= CHASE_ELEVATION_DEG + 5.0, "{agl} m: {below}");
    }
}

#[test]
fn climbing_slows_near_the_ceiling() {
    let near = |y: f64| FlyState {
        pos_m: DVec3::new(0.0, y, 0.0),
        yaw: 0.0,
        pitch: 0.0,
        ..Default::default()
    };
    let climb = |y: f64| fly_step(near(y), input(Vec3::Y, 0.1), flat(0.0)).pos_m.y - y;
    let ease = f64::from(CEILING_EASE_M);
    let mid = climb(CEILING - 2.0 * ease);
    let top = climb(CEILING - 0.2 * ease);
    assert!(top < 0.5 * mid, "{top} vs {mid}");
    assert_eq!(
        fly_step(near(CEILING), input(Vec3::Y, 0.5), flat(0.0))
            .pos_m
            .y,
        CEILING
    );
}

/// Ruling P3: the climb out triggers at `REGION_CLOUD_BASE_M − 1 km`, so the eased ceiling
/// must reach that height (and hold at the base), not creep toward it forever.
#[test]
fn the_eased_ceiling_reaches_the_climb_trigger() {
    use timefly_core::flight::altitudes::{REGION_CLOUD_BAND_M, REGION_CLOUD_BASE_M};
    assert_eq!(CAMERA_CEILING_M, REGION_CLOUD_BASE_M as f32);
    assert_eq!(CEILING_EASE_M, REGION_CLOUD_BAND_M as f32);
    let trigger = REGION_CLOUD_BASE_M - 1_000.0;
    let mut s = FlyState {
        pos_m: DVec3::new(0.0, CEILING - f64::from(CEILING_EASE_M), 0.0),
        yaw: 0.0,
        pitch: 0.0,
        ..Default::default()
    };
    // Holding climb, unboosted, at 60 fps: the trigger within 30 s.
    let mut reached = None;
    for frame in 0..60 * 30 {
        s = fly_step(s, input(Vec3::Y, 1.0 / 60.0), flat(0.0));
        assert!(s.pos_m.y <= CEILING, "{}", s.pos_m);
        if s.pos_m.y >= trigger && reached.is_none() {
            reached = Some(frame);
        }
    }
    assert!(reached.is_some(), "stuck at {} m", s.pos_m.y);
    assert_eq!(s.pos_m.y, CEILING, "held at the base");
}

#[test]
fn a_long_boosted_step_ends_above_a_wall() {
    // A 4 km wall within one boosted half-second step (2.4 km): the camera ends past the
    // wall and above it.
    let wall = |x: f64, _z: f64| if x > 2_000.0 { 4_000.0 } else { 0.0 };
    let s = FlyState {
        pos_m: DVec3::new(0.0, 1_500.0, 0.0),
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: 0.0,
        ..Default::default()
    };
    let next = fly_step(s, input(Vec3::new(0.0, 0.0, -4.0), 0.5), wall);
    assert!(next.pos_m.x > 2_000.0, "{next:?}");
    assert!(next.pos_m.y >= 4_000.0 + CLEARANCE, "{next:?}");
}

#[test]
fn turning_turns_like_a_drag() {
    let s = FlyState::default();
    let turned = |turn: f32| {
        fly_step(
            s,
            FlyInput {
                turn,
                dt_s: 0.5,
                ..input(Vec3::ZERO, 0.5)
            },
            flat(0.0),
        )
    };
    let right = turned(1.0);
    let expected = TURN_DEG_PER_S.to_radians() * 0.5;
    assert!((s.yaw - right.yaw - expected).abs() < 1e-6, "{right:?}");
    assert!((turned(-1.0).yaw - s.yaw - expected).abs() < 1e-6);
    // A drag to the right turns the same way as the right arrow.
    let dragged = fly_step(
        s,
        FlyInput {
            look_delta: Vec2::new(100.0, 0.0),
            ..input(Vec3::ZERO, 0.5)
        },
        flat(0.0),
    );
    assert!(dragged.yaw < s.yaw && right.yaw < s.yaw);
    assert_eq!(right.pos_m, s.pos_m, "turning alone does not move");
}

#[test]
fn start_is_above_the_centre_looking_north_and_down() {
    let s = FlyState::default();
    let t = s.transform();
    let forward = t.forward().as_vec3();
    assert!(forward.z < 0.0 && forward.x.abs() < 1e-6, "{forward}");
    let down = (-forward.y).asin().to_degrees();
    assert!((down - START_PITCH_DEG).abs() < 1e-3, "{down}");
    // The same pose as Task 7's debug camera.
    let debug = Transform::from_xyz(0.0, CAMERA_START_ALTITUDE_M, 0.0)
        .with_rotation(Quat::from_rotation_x(-START_PITCH_DEG.to_radians()));
    assert!(t.rotation.abs_diff_eq(debug.rotation, 1e-6));
    assert_eq!(t.translation, debug.translation);
}

#[test]
fn critically_damped_smoothing_settles_without_overshoot() {
    let target = DVec3::new(100.0, -40.0, 7.0);
    let (mut x, mut v) = (DVec3::ZERO, DVec3::ZERO);
    let dt = 1.0 / 120.0;
    let mut t = 0.0;
    while t < CHASE_SMOOTHING_S - 1e-9 {
        (x, v) = critically_damped(x, v, target, dt, CHASE_SMOOTHING_S);
        t += dt;
        // Never past the target on any axis.
        for i in 0..3 {
            assert!(
                x[i].abs() <= target[i].abs() + 1e-9,
                "{x} overshot {target}"
            );
        }
    }
    // After one time constant, (1 + 1) e^(−1) of the gap remains.
    let left = (target - x).length() / target.length();
    assert!((left - 2.0 / std::f64::consts::E).abs() < 1e-6, "{left}");
    // Exact for a fixed target: one long step equals many short ones.
    let (one, _) = critically_damped(DVec3::ZERO, DVec3::ZERO, target, t, CHASE_SMOOTHING_S);
    assert!((one - x).length() < 1e-9, "{one} vs {x}");
    for _ in 0..600 {
        (x, v) = critically_damped(x, v, target, dt, CHASE_SMOOTHING_S);
    }
    assert!((x - target).length() < 1e-6 && v.length() < 1e-6);
    // A zero step changes nothing.
    assert_eq!(critically_damped(x, v, DVec3::ONE, 0.0, 0.2), (x, v));
}

/// The chase camera in a headless app: the real terrain scene (its `RegionCamera`) over a
/// fake grid, the fly camera's systems and a fixed 60 Hz step.
mod chase {
    use std::sync::Arc;

    use crate::flight_input::Throttles;

    use bevy::asset::AssetPlugin;
    use bevy::render::storage::ShaderBuffer;
    use bevy::time::TimeUpdateStrategy;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::flight::altitudes::{
        CHASE_DISTANCE_PER_AGL, CHASE_ELEVATION_DEG, CHASE_MIN_DISTANCE_M,
    };
    use timefly_core::flight::chase::{fly_scale, region_chase_elevation_deg};
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
    use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};

    use super::super::*;
    use crate::application::flight::CAMERA_START_ALTITUDE_M;
    use crate::application::position::{Altitude, FlyAltitude};
    use crate::creature::FlyPose;
    use crate::scene::RegionCamera;
    use crate::terrain::add_terrain_systems;
    use crate::terrain::material::TerrainMaterial;
    use crate::terrain::view::{REGION_FOV_DEG, REGION_NEAR_M};
    use timefly_core::terrain::{blended_height_m, blended_surface_m, blended_water};

    const STEP: std::time::Duration = std::time::Duration::from_micros(16_667);

    fn field(res: u32, size_m: f64, height: impl Fn(f64, f64) -> f32) -> Field {
        let spacing = size_m / f64::from(res - 1);
        let mut elevation_m = Vec::new();
        for row in 0..res {
            for col in 0..res {
                let x = -size_m / 2.0 + f64::from(col) * spacing;
                let z = -size_m / 2.0 + f64::from(row) * spacing;
                elevation_m.push(height(x, z));
            }
        }
        Field::dry(
            res,
            size_m,
            elevation_m,
            vec![[0, 0, 0, 0]; (res * res) as usize],
        )
    }

    /// A grid with heights `height(x, z)`. The apron is fine enough (9.4 km) that the blend
    /// toward it starts 112 km out, beyond anywhere these tests fly.
    fn grid(height: impl Fn(f64, f64) -> f32 + Copy) -> Arc<RegionGrid> {
        let center = geo_to_render(latlon_to_geo(46.5, 10.0));
        Arc::new(RegionGrid {
            spec: RegionSpec {
                inner_res: 257,
                apron_res: 257,
                ..RegionSpec::new(center, YearsBp(0.0), 1)
            },
            inner: field(257, REGION_SIZE_M, height),
            apron: field(257, APRON_SIZE_M, height),
            boulders: Vec::new(),
        })
    }

    #[test]
    fn dry_flight_floor_follows_negative_detail_relief() {
        let mut grid = grid(|_, _| 100.0);
        Arc::get_mut(&mut grid)
            .unwrap()
            .inner
            .ecology_mut()
            .fill([0, 0, 255, 255]);
        let settings = LodSettings::region();
        let (x, ground) = (0..256)
            .map(|i| {
                let x = f64::from(i);
                (
                    x,
                    timefly_core::terrain::drawn_ground_m(&grid, &settings, x, 0.0, 0),
                )
            })
            .find(|(_, h)| *h < 99.95)
            .unwrap();
        assert_eq!(
            flight_surface_m(&grid, &settings, x, 0.0),
            f64::from(ground)
        );
    }

    fn app(grid: &Arc<RegionGrid>, fly: FlyState) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ShaderBuffer>()
            .init_asset::<TerrainMaterial>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(STEP));
        add_terrain_systems(&mut app);
        app.add_plugins(FlyCameraPlugin)
            .insert_resource(ActiveRegion {
                grid: grid.clone(),
                frame: RegionFrame {
                    center: grid.spec.center,
                },
            })
            .insert_resource(fly);
        app
    }

    /// The region camera's transform as drawn: in render space.
    fn render_camera(app: &mut App) -> Transform {
        let world = app.world_mut();
        *world
            .query_filtered::<&Transform, With<RegionCamera>>()
            .single(world)
            .expect("one region camera")
    }

    /// The region camera's transform with its translation in region-local metres.
    fn camera(app: &mut App) -> Transform {
        let render = render_camera(app);
        let origin = *app.world().resource::<crate::render_origin::RenderOrigin>();
        render.with_translation(origin.to_local(render.translation).as_vec3())
    }

    fn ground(grid: &RegionGrid, p: Vec3) -> f32 {
        blended_surface_m(grid, f64::from(p.x), f64::from(p.z))
    }

    /// The angle (degrees) by which `p` sits below the camera's view centre, and its
    /// sideways offset (as a sine) from the view's vertical plane.
    fn seen(cam: &Transform, p: Vec3) -> (f32, f32) {
        let to = (p - cam.translation).normalize();
        let forward = cam.forward().as_vec3();
        let below = -(to.dot(cam.up().as_vec3()))
            .atan2(to.dot(forward))
            .to_degrees();
        (below, to.dot(cam.right().as_vec3()))
    }

    /// The region app flying (navigation hands the fly the controls), with the HUD column
    /// and the speed meter.
    use crate::flight_input::FlightAxes;

    /// How far below the view's centre (degrees) the chase shows a fly at rest.
    fn at_rest_deg(pitch: f32) -> f32 {
        let look = chase_look_pitch_deg(pitch);
        (region_chase_elevation_deg(look) - look) as f32
    }

    #[test]
    fn flight_input_touch_moves_the_region_fly() {
        use bevy::input::touch::TouchPhase::{Ended, Moved, Started};

        use crate::flight_input::tests::{send, spawn_touch_window};
        use crate::navigation::NavPhase;

        let grid = grid(|_, _| 0.0);
        let start = FlyState::start(&grid);
        let mut app = app(&grid, start);
        app.init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
        let window = spawn_touch_window(&mut app);
        app.update();
        let a = Vec2::new(120.0, 300.0);
        let b = Vec2::new(280.0, 300.0);

        send(&mut app, window, &[(0, Started, a), (1, Started, b)]);
        // To the right they fly left, and up they look further down.
        let pan = Vec2::new(60.0, -60.0);
        send(
            &mut app,
            window,
            &[(0, Moved, a + pan), (1, Moved, b + pan)],
        );
        let fly = *app.world().resource::<FlyState>();
        assert!(fly.pos_m.x < start.pos_m.x);
        assert!(fly.pitch < start.pitch);
        assert_eq!((fly.pos_m.y, fly.yaw), (start.pos_m.y, start.yaw));
        assert_eq!(fly.pos_m.z, start.pos_m.z);

        send(
            &mut app,
            window,
            &[(0, Ended, a + pan), (1, Ended, b + pan)],
        );
        // The swipe glides on until a tap.
        let glided = app.world().resource::<FlyState>().pos_m;
        assert!(glided.x < fly.pos_m.x);
        let aside = Vec2::new(200.0, 120.0);
        send(&mut app, window, &[(3, Started, aside), (3, Ended, aside)]);
        let fly = *app.world().resource::<FlyState>();
        let drag = Vec2::new(60.0, 10.0);
        send(&mut app, window, &[(2, Started, a), (2, Moved, a + drag)]);
        let turned = *app.world().resource::<FlyState>();
        assert!(turned.yaw > fly.yaw);
        assert_eq!((turned.pitch, turned.pos_m), (fly.pitch, fly.pos_m));
        let down = drag + Vec2::Y * 100.0;
        send(&mut app, window, &[(2, Moved, a + down)]);
        let forward = *app.world().resource::<FlyState>();
        assert_eq!(forward.yaw, turned.yaw);
        assert_eq!(forward.pitch, turned.pitch, "the player's own tilt stays");
        let ahead = Quat::from_rotation_y(turned.yaw) * Vec3::NEG_Z;
        let went = (forward.pos_m - turned.pos_m).as_vec3();
        assert!(went.normalize().dot(ahead) > 0.999, "{went}");

        // Gliding too, until the fly has stopped: the next flight re-aligns the pitch toward
        // -90° (straight down, this high).
        send(&mut app, window, &[(2, Ended, a + down)]);
        for _ in 0..20 {
            app.update();
        }
        let gliding = *app.world().resource::<FlyState>();
        assert!(gliding.pos_m != forward.pos_m && gliding.pitch == forward.pitch);
        send(&mut app, window, &[(3, Started, aside), (3, Ended, aside)]);
        for _ in 0..200 {
            app.update();
        }
        let rested = *app.world().resource::<FlyState>();
        assert_eq!(rested.pitch, forward.pitch);
        let on = Vec2::Y * 100.0;
        send(&mut app, window, &[(2, Started, a), (2, Moved, a + on)]);
        let again = *app.world().resource::<FlyState>();
        assert!(
            again.pitch < rested.pitch && again.pitch >= MIN_PITCH_DEG.to_radians(),
            "{} -> {}",
            rested.pitch,
            again.pitch
        );
    }

    #[test]
    fn flight_input_double_tap_flies_to_region_terrain_and_comes_down_there() {
        let (mut app, _, start) = double_tapped();
        let turning = *app.world().resource::<FlyState>();
        assert!(turning.yaw < 0.0);
        assert_eq!(turning.pos_m, start.pos_m);
        assert!(descends(&app));
        let aside = |app: &App| {
            let p = app.world().resource::<FlyState>().pos_m;
            (p.xz() - TAPPED.xz().as_dvec2()).length()
        };
        let mut frames = 0;
        while aside(&app) > 2.0 {
            assert_eq!(
                app.world().resource::<FlyState>().pos_m.y,
                start.pos_m.y,
                "first to the place"
            );
            app.update();
            frames += 1;
            assert!(frames < 50);
        }
        // Owner, 2026-12-24: then down to 50 m there.
        for _ in 0..1_000 {
            app.update();
        }
        let there = *app.world().resource::<FlyState>();
        assert!(aside(&app) <= 2.0 && !descends(&app));
        assert!((549.9..=551.1).contains(&there.pos_m.y), "{there:?}");
        app.update();
        assert_eq!(*app.world().resource::<FlyState>(), there);
    }

    /// A finger that takes over on the way leaves the fly where it is. The buttons, faded, do not.
    #[test]
    fn the_flight_down_to_a_double_tapped_place_can_be_called_off() {
        use bevy::input::touch::TouchPhase::{Moved, Started};

        use crate::flight_input::tests::send;
        use crate::flight_input::{AutoClimb, Way};

        let (mut app, window, start) = double_tapped();
        for way in [Way::Up, Way::Down] {
            app.world_mut().resource_mut::<AutoClimb>().toggle(way);
            app.update();
            assert!(app.world().resource::<AutoClimb>().to_place(), "{way:?}");
        }
        let a = Vec2::new(150.0, 300.0);
        let turn = a + Vec2::new(40.0, 0.0);
        send(&mut app, window, &[(7, Started, a), (7, Moved, turn)]);
        assert!(!descends(&app));
        let stopped = app.world().resource::<FlyState>().pos_m;
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(app.world().resource::<FlyState>().pos_m, stopped);
        assert_eq!(stopped.y, start.pos_m.y);
    }

    /// Where [`double_tapped`] taps.
    const TAPPED: Vec3 = Vec3::new(4_000.0, 500.0, -6_000.0);

    /// An app flying over flat ground at 500 m, a place just double-tapped, and the fly before.
    fn double_tapped() -> (App, Entity, FlyState) {
        use bevy::input::touch::TouchPhase::{Ended, Started};

        use crate::flight_input::tests::{SIZE, prepare_camera, send, spawn_touch_window};
        use crate::navigation::NavPhase;

        let grid = grid(|_, _| 500.0);
        let start = FlyState::start(&grid);
        let mut app = app(&grid, start);
        app.init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
        let window = spawn_touch_window(&mut app);
        app.update();

        let target = TAPPED;
        let pose = Transform::from_xyz(0.0, 10_000.0, 1_000.0).looking_at(target, Vec3::Y);
        let world = app.world_mut();
        let (mut camera, projection, mut transform) = world
            .query_filtered::<(&mut Camera, &Projection, &mut GlobalTransform), With<RegionCamera>>(
            )
            .single_mut(world)
            .unwrap();
        prepare_camera(&mut camera, projection);
        *transform = GlobalTransform::from(pose);

        let center = SIZE.as_vec2() * 0.5;
        for id in [0, 1] {
            send(
                &mut app,
                window,
                &[(id, Started, center), (id, Ended, center)],
            );
        }
        (app, window, start)
    }

    /// An app flying over flat ground at 500 m with a touch window, the descent under way.
    fn descending() -> (App, Entity) {
        use crate::flight_input::tests::spawn_touch_window;
        use crate::flight_input::{AutoClimb, Way};

        let grid = grid(|_, _| 500.0);
        let mut app = app(&grid, FlyState::start(&grid));
        app.init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = crate::navigation::NavPhase::Flying;
        let window = spawn_touch_window(&mut app);
        // The offer needs the height, which the first step reads.
        app.update();
        app.world_mut()
            .resource_mut::<AutoClimb>()
            .toggle(Way::Down);
        app.update();
        assert!(descends(&app));
        (app, window)
    }

    fn descends(app: &App) -> bool {
        app.world()
            .resource::<crate::flight_input::AutoClimb>()
            .going()
            .is_some()
    }

    #[test]
    fn the_descent_leaves_the_view_and_the_flight_forward_to_the_player() {
        use bevy::input::touch::TouchPhase::{Ended, Moved, Started};

        use crate::flight_input::tests::send;

        let (mut app, window) = descending();
        let start = *app.world().resource::<FlyState>();
        let (a, b) = (Vec2::new(150.0, 300.0), Vec2::new(250.0, 300.0));
        let drag = Vec2::new(60.0, 0.0);
        send(&mut app, window, &[(0, Started, a), (0, Moved, a + drag)]);
        let turned = *app.world().resource::<FlyState>();
        assert!(turned.yaw > start.yaw && turned.pos_m.y < start.pos_m.y);
        let on = drag + Vec2::Y * 60.0;
        send(&mut app, window, &[(0, Moved, a + on)]);
        let forward = *app.world().resource::<FlyState>();
        let ahead = (Quat::from_rotation_y(forward.yaw) * Vec3::NEG_Z).as_dvec3();
        assert!((forward.pos_m - turned.pos_m).dot(ahead) > 1.0);
        assert!(forward.pos_m.y < turned.pos_m.y);
        send(&mut app, window, &[(0, Ended, a + on)]);
        // Two fingers drag the view: up looks further down, and down looks up.
        let pitch = |app: &App| app.world().resource::<FlyState>().pitch;
        send(&mut app, window, &[(1, Started, a), (2, Started, b)]);
        let level = pitch(&app);
        let up = Vec2::Y * -40.0;
        send(&mut app, window, &[(1, Moved, a + up), (2, Moved, b + up)]);
        let lower = pitch(&app);
        assert!(lower < level);
        send(&mut app, window, &[(1, Moved, a), (2, Moved, b)]);
        assert!(pitch(&app) > lower);
        assert!(descends(&app));
    }

    /// Owner, 2026-12-24: spreading brings the ground closer, as on a map, but takes the fly up "if
    /// the camera is below the fly".
    #[test]
    fn spreading_brings_what_the_camera_sees_closer() {
        use bevy::input::touch::TouchPhase::{Ended, Moved, Started};

        use crate::flight_input::AutoClimb;
        use crate::flight_input::tests::send;

        for (eye_m, spread_px, up) in [
            (20.0, 40.0, false),
            (20.0, -40.0, true),
            (-20.0, 40.0, true),
            (-20.0, -40.0, false),
        ] {
            let (mut app, window) = descending();
            app.world_mut().resource_mut::<AutoClimb>().stop();
            app.update();
            let start = app.world().resource::<FlyState>().pos_m;
            let world = app.world_mut();
            let mut eye = world
                .query_filtered::<&mut GlobalTransform, With<RegionCamera>>()
                .single_mut(world)
                .unwrap();
            *eye = GlobalTransform::from_translation(start.as_vec3() + Vec3::Y * eye_m);
            let (a, b) = (Vec2::new(150.0, 300.0), Vec2::new(250.0, 300.0));
            let apart = Vec2::X * spread_px * 0.5;
            send(&mut app, window, &[(1, Started, a), (2, Started, b)]);
            let to = [(1, Moved, a - apart), (2, Moved, b + apart)];
            send(&mut app, window, &to);
            let end = app.world().resource::<FlyState>().pos_m;
            assert_eq!(end.y > start.y, up, "{eye_m} {spread_px}: {start} to {end}");
            assert!((end.y - start.y).abs() > 1.0);
            assert_eq!(end.xz(), start.xz());
            send(
                &mut app,
                window,
                &[(1, Ended, a - apart), (2, Ended, b + apart)],
            );
            app.update();
            assert_eq!(app.world().resource::<FlyState>().pos_m, end);
        }
    }

    /// The camera looks straight ahead below 10 m, also as the buttons take the fly up or down
    /// (owner, 2026-12-31), and below 10 m pinching and spreading do nothing (2026-12-27).
    #[test]
    fn near_the_ground_the_camera_looks_ahead_and_pinches_do_nothing() {
        use bevy::input::touch::TouchPhase::{Ended, Moved, Started};

        use crate::flight_input::tests::send;
        use crate::flight_input::{AutoClimb, Way};

        let fly = |app: &App| *app.world().resource::<FlyState>();
        let look = |app: &App| chase_look_pitch_deg(fly(app).pitch);
        let put = |app: &mut App, agl_m: f64, look_deg: f64| {
            let mut fly = app.world_mut().resource_mut::<FlyState>();
            fly.pos_m.y = 500.0 + agl_m;
            fly.pitch = pitch_for_look_deg(look_deg).to_radians();
            app.update();
        };
        let (mut app, window) = descending();
        app.world_mut().resource_mut::<AutoClimb>().stop();
        let (a, b) = (Vec2::new(150.0, 300.0), Vec2::new(250.0, 300.0));
        for (agl_m, spread_px, moves) in [
            (12.0, 40.0, true),
            (12.0, -40.0, true),
            (9.0, 40.0, false),
            (9.0, -40.0, false),
        ] {
            put(&mut app, agl_m, 0.0);
            let start = fly(&app);
            let apart = Vec2::X * spread_px * 0.5;
            send(&mut app, window, &[(1, Started, a), (2, Started, b)]);
            let to = [(1, Moved, a - apart), (2, Moved, b + apart)];
            send(&mut app, window, &to);
            let end = fly(&app);
            assert_eq!(end.pos_m != start.pos_m, moves, "{agl_m} m, {spread_px} px");
            if !moves {
                assert_eq!(end, start);
            }
            let up = [(1, Ended, a - apart), (2, Ended, b + apart)];
            send(&mut app, window, &up);
        }

        let toggle = |app: &mut App, way: Way| {
            app.world_mut().resource_mut::<AutoClimb>().toggle(way);
        };
        put(&mut app, 0.5, 0.0);
        toggle(&mut app, Way::Up);
        let mut low = 0;
        while fly(&app).pos_m.y < 1_100.0 {
            app.update();
            if fly(&app).pos_m.y <= 510.0 {
                assert!(
                    look(&app).abs() < 1e-3,
                    "{} at {}",
                    look(&app),
                    fly(&app).pos_m
                );
                low += 1;
            }
        }
        assert!(low > 5 && look(&app) > 45.0, "{low} {}", look(&app));
        // Down again, a view the player had tilted comes back behind the fly there too.
        toggle(&mut app, Way::Down);
        let dragged = Vec2::Y * -60.0;
        let to = [(1, Moved, a + dragged), (2, Moved, b + dragged)];
        send(&mut app, window, &[(1, Started, a), (2, Started, b)]);
        send(&mut app, window, &to);
        let up = [(1, Ended, a + dragged), (2, Ended, b + dragged)];
        send(&mut app, window, &up);
        let tilted = look(&app);
        while fly(&app).pos_m.y > 511.0 {
            // The first descent stops at 50 m.
            if !descends(&app) {
                assert!(fly(&app).pos_m.y < 551.5, "{}", fly(&app).pos_m);
                toggle(&mut app, Way::Down);
            }
            app.update();
            assert_eq!(look(&app), tilted, "{}", fly(&app).pos_m);
        }
        while descends(&app) {
            app.update();
        }
        assert!(look(&app).abs() < 0.5, "{}", look(&app));
    }

    #[test]
    fn a_double_tap_during_the_descent_goes_to_the_place_and_then_on_down() {
        use bevy::input::touch::TouchPhase::{Ended, Started};

        use crate::flight_input::tests::{SIZE, prepare_camera, send};

        let (mut app, window) = descending();
        let center = SIZE.as_vec2() * 0.5;
        let target = Vec3::new(4_000.0, 500.0, -6_000.0);
        for id in [0, 1] {
            let pose = Transform::from_xyz(0.0, 10_000.0, 1_000.0).looking_at(target, Vec3::Y);
            let world = app.world_mut();
            let (mut camera, projection, mut transform) = world
                .query_filtered::<(&mut Camera, &Projection, &mut GlobalTransform), With<RegionCamera>>()
                .single_mut(world)
                .unwrap();
            prepare_camera(&mut camera, projection);
            *transform = GlobalTransform::from(pose);
            send(
                &mut app,
                window,
                &[(id, Started, center), (id, Ended, center)],
            );
        }
        let off = *app.world().resource::<FlyState>();
        app.update();
        let height = |app: &App| app.world().resource::<FlyState>().pos_m.y;
        assert_eq!(height(&app), off.pos_m.y, "first to the place");
        for _ in 0..1_000 {
            app.update();
        }
        let there = *app.world().resource::<FlyState>();
        let aside = (there.pos_m.xz() - target.xz().as_dvec2()).length();
        assert!(aside <= 2.0, "{aside} m off");
        assert!((549.9..=551.1).contains(&there.pos_m.y), "{there:?}");
        assert!(!descends(&app));
    }

    /// From 50 m the next tap goes on to the ground, and there there is nowhere lower to offer.
    /// `Ascend` then goes up until it is told to stop.
    #[test]
    fn the_buttons_go_on_to_the_ground_and_up_from_it() {
        use crate::flight_input::{AutoClimb, Way};

        let (mut app, _) = descending();
        let fly_on = |app: &mut App| {
            let mut frames = 0;
            while descends(app) {
                app.update();
                frames += 1;
                assert!(frames < 1_000);
            }
        };
        let climb = |app: &mut App, way| {
            app.world_mut().resource_mut::<AutoClimb>().toggle(way);
            app.update();
            assert!(descends(app), "{way:?}");
        };
        let agl = |app: &App| app.world().resource::<FlyState>().pos_m.y - 500.0;
        fly_on(&mut app);
        assert!((49.9..=51.1).contains(&agl(&app)), "{} m", agl(&app));
        climb(&mut app, Way::Down);
        fly_on(&mut app);
        let low = f64::from(FLY_CLEARANCE_M);
        assert!((agl(&app) - low).abs() < 0.01, "{} m", agl(&app));
        app.update();
        let offers = *app.world().resource::<AutoClimb>();
        assert!(offers.offers(Way::Up) && !offers.offers(Way::Down));
        climb(&mut app, Way::Up);
        for _ in 0..450 {
            app.update();
        }
        assert!(descends(&app) && agl(&app) > 5.0);
        app.world_mut().resource_mut::<AutoClimb>().toggle(Way::Up);
        app.update();
        let there = agl(&app);
        app.update();
        assert_eq!(agl(&app), there);
    }

    /// Over a tower the descent stops that far above its roof, not on it.
    #[test]
    fn the_descent_ends_above_a_roof() {
        let (mut app, _) = descending();
        let p = app.world().resource::<FlyState>().pos_m;
        assert!(p.y > 850.0, "{p}");
        app.insert_resource(NearObstacles(vec![Obstacle::OrientedBox {
            centre_m: DVec3::new(p.x, 650.0, p.z),
            half_m: Vec3::new(15.0, 150.0, 15.0),
            yaw: 0.0,
        }]));
        for _ in 0..1_000 {
            app.update();
        }
        let y = app.world().resource::<FlyState>().pos_m.y;
        assert!(!descends(&app));
        assert!((810.0..=852.0).contains(&y), "{y} m, the roof at 800 m");
    }

    #[test]
    fn the_region_camera_chases_the_fly() {
        let grid = grid(|_, _| 500.0);
        let agl = 4_000.0;
        let fly = FlyState {
            pos_m: DVec3::new(1_000.0, 500.0 + agl, -2_000.0),
            yaw: 0.3,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let mut app = app(&grid, fly);
        for _ in 0..10 {
            app.update();
        }
        let cam = camera(&mut app);
        let heading = Quat::from_rotation_y(fly.yaw) * Vec3::NEG_Z;
        let to_fly = fly.pos_m.as_vec3() - cam.translation;
        // Behind (along the heading), above, and at the chase distance.
        assert!(to_fly.dot(heading) > 0.0, "{cam:?} is not behind {fly:?}");
        assert!(
            cam.translation.y > fly.pos_m.y as f32,
            "{cam:?} is not above"
        );
        let d = to_fly.length();
        let want = (CHASE_DISTANCE_PER_AGL * agl) as f32;
        assert!((d - want).abs() < 1e-3 * want, "distance {d} vs {want}");
        let rise = (-to_fly.y).atan2(to_fly.dot(heading)).to_degrees();
        assert!((rise - CHASE_ELEVATION_DEG as f32).abs() < 0.05, "{rise}");
        // No roll, and the fly is in view: on the view's vertical centre line, below the
        // centre by the elevation less the look-down pitch.
        assert!(cam.right().y.abs() < 1e-5, "the camera rolled: {cam:?}");
        let (below, side) = seen(&cam, fly.pos_m.as_vec3());
        let look = chase_look_pitch_deg(fly.pitch) as f32;
        assert!(side.abs() < 1e-4, "{side}");
        assert!(
            (below - (CHASE_ELEVATION_DEG as f32 - look)).abs() < 0.05,
            "{below}"
        );
        assert!(below.abs() < REGION_FOV_DEG / 2.0, "out of view: {below}");
        // Tilted down as far as it goes (−90° overhead), the eye climbs straight above the fly
        // with zero roll and the fly dead-centre all the way there.
        for deg in 20..=90 {
            app.world_mut().resource_mut::<FlyState>().pitch = (-deg as f32).to_radians();
            for _ in 0..3 {
                app.update();
                let (below, _) = seen(&camera(&mut app), fly.pos_m.as_vec3());
                assert!(
                    (below - at_rest_deg(fly.pitch)).abs() < 1.0,
                    "{deg}: {below}"
                );
            }
        }
        for _ in 0..180 {
            app.update();
        }
        let cam = camera(&mut app);
        let (below, side) = seen(&cam, fly.pos_m.as_vec3());
        assert!(below.abs() < 0.05 && side.abs() < 1e-4, "{below} {side}");
        assert!(cam.right().y.abs() < 1e-4, "rolled at overhead: {cam:?}");
        let rise = (cam.translation.y - fly.pos_m.y as f32) / want;
        assert!((rise - 1.0).abs() < 1e-3, "{rise}");
        // The fly is drawn where it is, at the scale that holds its size on screen.
        let cam = camera(&mut app);
        let pose = *app.world().resource::<FlyPose>();
        let scale = fly_scale(
            (fly.pos_m - cam.translation.as_dvec3()).length(),
            f64::from(REGION_FOV_DEG.to_radians()),
        ) as f32;
        assert!(
            (pose.scale - scale).abs() < 1e-3 * scale,
            "{pose:?} vs {scale}"
        );
        let bob = crate::creature::HOVER_AMPLITUDE * scale;
        assert!(
            (pose.translation - fly.pos_m.as_vec3()).length() <= bob + 1e-2,
            "{pose:?}"
        );
        let heading_of = |q: Quat| q * Vec3::NEG_Z;
        assert!(
            heading_of(pose.rotation).abs_diff_eq(heading, 1e-4),
            "{pose:?}"
        );
        // The overlay reads the fly's altitude (ASL and AGL).
        assert_eq!(
            app.world().resource::<FlyAltitude>().0,
            Some(Altitude::Metres {
                asl_m: fly.pos_m.y as f32,
                agl_m: agl as f32,
            })
        );
    }

    /// A scripted 150 km flight from one corner of the field toward the other: every frame
    /// the camera's render translation stays within the recentre distance of the origin on
    /// both axes, while its region-local position follows the fly.
    #[test]
    fn render_space_keeps_the_camera_near_zero() {
        use crate::render_origin::{RENDER_ORIGIN_RECENTRE_M, RenderOrigin};
        let grid = grid(|_, _| 0.0);
        let heading = DVec3::new(1.0, 0.0, -1.0).normalize();
        let mut state = FlyState {
            pos_m: DVec3::new(-74_000.0, 2_000.0, 74_000.0),
            // North-east, along `heading`.
            yaw: -std::f32::consts::FRAC_PI_4,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let mut app = app(&grid, state);
        app.update();
        let frames = 1_500;
        let mut recentres = 0;
        let mut last = *app.world().resource::<RenderOrigin>();
        for frame in 0..frames {
            state.pos_m += heading * (150_000.0 / f64::from(frames));
            app.world_mut().insert_resource(state);
            app.update();
            let render = render_camera(&mut app).translation;
            let reach = render.x.abs().max(render.z.abs());
            assert!(
                f64::from(reach) <= RENDER_ORIGIN_RECENTRE_M + 1.0,
                "frame {frame}: the camera is {render} from the origin"
            );
            let origin = *app.world().resource::<RenderOrigin>();
            recentres += usize::from(origin != last);
            last = origin;
            let behind = (origin.to_local(render) - state.pos_m).xz().length();
            assert!(
                behind < 2_000.0,
                "frame {frame}: the camera is {behind} m away"
            );
        }
        assert!(recentres >= 10, "only {recentres} recentres over 150 km");
    }

    /// The bearing (radians, as `yaw`) of the camera from the fly: `rot_y(yaw) · +z` is behind.
    fn bearing(cam: &Transform, fly: Vec3) -> f32 {
        let o = cam.translation - fly;
        o.x.atan2(o.z)
    }

    #[test]
    fn the_chase_camera_follows_moves_rigidly_and_turns_smoothly() {
        let grid = grid(|_, _| 0.0);
        let fly = FlyState {
            pos_m: DVec3::new(0.0, 2_000.0, 0.0),
            yaw: 0.0,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let mut app = app(&grid, fly);
        for _ in 0..10 {
            app.update();
        }
        let offset = camera(&mut app).translation - fly.pos_m.as_vec3();
        // A move is followed in the same frame: the camera keeps its place behind the fly.
        app.world_mut().resource_mut::<FlyState>().pos_m.z -= 100.0;
        app.update();
        let moved = *app.world().resource::<FlyState>();
        let now = camera(&mut app).translation - moved.pos_m.as_vec3();
        assert!((now - offset).length() < 1e-2, "{now} vs {offset}");
        // A turn glides: the camera swings round behind the fly over a few frames, never
        // past the new heading.
        app.world_mut().resource_mut::<FlyState>().yaw = 0.5;
        app.update();
        let first = bearing(&camera(&mut app), moved.pos_m.as_vec3());
        assert!(first > 0.0 && first < 0.25, "{first}");
        let mut last = first;
        for _ in 0..150 {
            app.update();
            let b = bearing(&camera(&mut app), moved.pos_m.as_vec3());
            assert!(b >= last - 1e-5 && b <= 0.5 + 1e-4, "{b} after {last}");
            last = b;
        }
        assert!((last - 0.5).abs() < 1e-3, "{last}");
        // A jump of many chase distances (entering a region, a script) is followed at once.
        app.world_mut().resource_mut::<FlyState>().pos_m.x += 50_000.0;
        app.update();
        let fly = *app.world().resource::<FlyState>();
        let cam = camera(&mut app);
        let (below, side) = seen(&cam, fly.pos_m.as_vec3());
        assert!(below.abs() < 0.05 && side.abs() < 1e-3, "{below} {side}");
    }

    #[test]
    fn the_fly_stays_in_frame_in_sustained_flight() {
        // Steady level flight north for 2 s, plain and boosted, at the steepest, start and
        // shallowest view pitches: the fly never leaves the frame, and at the start pitch it
        // holds its place a little below the centre.
        let grid = grid(|_, _| 0.0);
        let agl = 2_000.0;
        let dt = STEP.as_secs_f32();
        for pitch_deg in [MIN_PITCH_DEG, -START_PITCH_DEG, MAX_PITCH_DEG] {
            for multiple in [1.0, 4.0] {
                let mut state = FlyState {
                    pos_m: DVec3::new(0.0, agl, 60_000.0),
                    yaw: 0.0,
                    pitch: pitch_deg.to_radians(),
                    ..Default::default()
                };
                let mut app = app(&grid, state);
                for _ in 0..5 {
                    app.update();
                }
                let speed = fly_speed(agl as f32) * multiple;
                let at_rest = at_rest_deg(state.pitch);
                for frame in 0..120 {
                    state.pos_m.z -= f64::from(speed * dt);
                    app.world_mut().insert_resource(state);
                    app.update();
                    let (below, side) = seen(&camera(&mut app), state.pos_m.as_vec3());
                    let what = format!("pitch {pitch_deg}, cruise {multiple}, frame {frame}");
                    assert!(
                        below.abs() <= REGION_FOV_DEG / 2.0 - 4.0,
                        "{what}: {below}° from the centre"
                    );
                    assert!(side.abs() < 1e-3, "{what}: {side}");
                    // The view holds the fly where it sits at rest.
                    assert!(
                        (below - at_rest).abs() < 0.1,
                        "{what}: {below} vs {at_rest}"
                    );
                    if pitch_deg == -START_PITCH_DEG {
                        assert!(below.abs() < 0.5, "{what}: {below}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_fly_never_hides_behind_a_ridge() {
        // Flat ground north of z = 2 km, then a 76° slope climbing to 40 km behind the fly.
        let slope = |_: f64, z: f64| ((z - 2_000.0) * 4.0).clamp(0.0, 40_000.0) as f32;
        let grid = grid(slope);
        let fly = FlyState {
            pos_m: DVec3::new(0.0, 20_000.0, 0.0),
            yaw: 0.0,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let mut app = app(&grid, fly);
        // Unlifted, the eye would be inside the slope.
        let unlifted = CHASE_DISTANCE_PER_AGL as f32 * 20_000.0;
        let elev = (CHASE_ELEVATION_DEG as f32).to_radians();
        let behind = Vec3::new(0.0, 20_000.0 + unlifted * elev.sin(), unlifted * elev.cos());
        assert!(
            behind.y < ground(&grid, behind),
            "the test needs a buried eye"
        );
        // Hover, then fly south toward the slope and turn about, checking every frame.
        let mut state = fly;
        for frame in 0..240 {
            if frame >= 30 {
                state.pos_m.z += 15.0;
                state.yaw += 0.01;
            }
            app.world_mut().insert_resource(state);
            app.update();
            let cam = camera(&mut app).translation;
            let floor = ground(&grid, cam) + CHASE_CLEARANCE_M as f32;
            assert!(cam.y >= floor - 1e-2, "frame {frame}: {cam} under {floor}");
            // Still a chase camera: back from the fly and above it.
            let back = cam - state.pos_m.as_vec3();
            assert!(
                back.length() >= CHASE_MIN_DISTANCE_M as f32 && back.y > 0.0,
                "frame {frame}: {cam} is not chasing {:?}",
                state.pos_m
            );
            // Nothing between the camera and the fly.
            for k in 1..64 {
                let p = cam.lerp(state.pos_m.as_vec3(), k as f32 / 64.0);
                assert!(
                    p.y > ground(&grid, p),
                    "frame {frame}: the slope hides the fly"
                );
            }
        }
    }

    /// [`grid`] with water standing at `level(x, z)` where it is `Some` (a lake or a river
    /// surface), dry elsewhere.
    fn wet_grid(
        height: impl Fn(f64, f64) -> f32 + Copy,
        level: impl Fn(f64, f64) -> Option<f32> + Copy,
    ) -> Arc<RegionGrid> {
        let mut grid = (*grid(height)).clone();
        for f in [&mut grid.inner, &mut grid.apron] {
            for row in 0..f.res() {
                for col in 0..f.res() {
                    let (x, z) = f.local_of(row, col);
                    if let Some(w) = level(x, z) {
                        let i = (row * f.res() + col) as usize;
                        f.water_level_m_mut()[i] = w;
                    }
                }
            }
        }
        Arc::new(grid)
    }

    /// The fly in flight (the navigation's `Flying`), with the throttles at `cruise` and
    /// `climb`.
    fn flying(app: &mut App, cruise: f32, climb: f32) {
        let mut throttles = crate::flight_input::Throttles::default();
        throttles.set(cruise, climb);
        app.insert_resource(throttles).insert_resource(Navigation {
            phase: crate::navigation::NavPhase::Flying,
            ..default()
        });
    }

    /// Descends at full cruise and full descent (so it also crosses the water) until the
    /// height stops changing; returns every frame's fly and camera positions.
    fn descend(app: &mut App) -> Vec<(Vec3, Vec3)> {
        flying(app, CRUISE_RANGE.1, CLIMB_RANGE.0);
        let mut frames = Vec::new();
        for _ in 0..3_000 {
            app.update();
            let p = app.world().resource::<FlyState>().pos_m;
            frames.push((p.as_vec3(), camera(app).translation));
            let n = frames.len();
            if n > 60 && frames[n - 60].0.y == p.y as f32 {
                break;
            }
        }
        frames
    }

    /// Review Focus 4: over Titicaca (a 3,812 m lake on a 3,700 m bed) the fly keeps its
    /// clearance over the water, not over the lake bed.
    #[test]
    fn the_fly_stays_above_a_lake_surface() {
        const LAKE_M: f32 = 3_812.0;
        let grid = wet_grid(|_, _| 3_700.0, |_, _| Some(LAKE_M));
        // Over its swells at their highest.
        let crest = LAKE_M + timefly_core::terrain::swell::SWELL_TALLEST_M;
        let floor = crest + FLY_CLEARANCE_M;
        // The hazard: the water really stands over the ground, higher than the clearance
        // over the ground alone would keep the fly.
        for (x, z) in [(0.0, 0.0), (5_000.0, -60_000.0), (-149_000.0, 149_000.0)] {
            let h = blended_height_m(&grid, x, z);
            assert_eq!(h, 3_700.0);
            assert_eq!(blended_surface_m(&grid, x, z), LAKE_M);
            assert!(h + FLY_CLEARANCE_M < floor - 100.0);
        }
        let start = FlyState {
            pos_m: DVec3::new(0.0, f64::from(LAKE_M + 2_000.0), 0.0),
            yaw: 0.0,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let mut app = app(&grid, start);
        let frames = descend(&mut app);
        for (i, (fly, eye)) in frames.iter().enumerate() {
            assert!(
                fly.y >= floor,
                "frame {i}: the fly at {fly} is under {floor}"
            );
            let eye_floor = crest + CHASE_CLEARANCE_M as f32;
            assert!(
                eye.y >= eye_floor - 1e-2,
                "frame {i}: the camera at {eye} is under {eye_floor}"
            );
        }
        let (last, _) = *frames.last().unwrap();
        assert_eq!(last.y, floor, "the fly settles at the lake's clearance");
        assert!(last.z < -1_000.0, "the fly crossed the lake: {last}");
    }

    /// Review Focus 4: a dry basin below sea level (no sea in it) is ground the fly may
    /// descend into, down to its clearance over the basin's floor.
    #[test]
    fn the_fly_descends_into_a_dry_basin_below_sea_level() {
        const BASIN_M: f32 = -300.0;
        let grid = grid(|_, _| BASIN_M);
        // The hazard: the basin is below the sea, and no water stands in it.
        assert_eq!(blended_height_m(&grid, 0.0, 0.0), BASIN_M);
        assert_eq!(blended_surface_m(&grid, 0.0, 0.0), BASIN_M);
        assert!(blended_water(&grid, 0.0, 0.0).thickness_m < 0.0);
        let start = FlyState::start(&grid);
        assert_eq!(start.pos_m.y, f64::from(BASIN_M + CAMERA_START_ALTITUDE_M));
        let mut app = app(&grid, start);
        let frames = descend(&mut app);
        let floor = BASIN_M + FLY_CLEARANCE_M;
        for (i, (fly, eye)) in frames.iter().enumerate() {
            assert!(
                fly.y >= floor,
                "frame {i}: the fly at {fly} is under {floor}"
            );
            let eye_floor = BASIN_M + CHASE_CLEARANCE_M as f32;
            assert!(eye.y >= eye_floor - 1e-2, "frame {i}: the camera at {eye}");
        }
        let (last, _) = *frames.last().unwrap();
        assert_eq!(
            last.y, floor,
            "the fly settles at the basin's clearance, below the sea"
        );
        assert!(last.y < 0.0);
    }

    /// The fly 2 m over flat ground at sea level, facing north.
    fn skimming() -> FlyState {
        FlyState {
            pos_m: DVec3::new(0.0, 2.0, 0.0),
            yaw: 0.0,
            pitch: -START_PITCH_DEG.to_radians(),
            ..default()
        }
    }

    #[test]
    fn a_head_on_trunk_bounce_stops_cruise_and_a_glancing_one_slides() {
        let grid = grid(|_, _| 0.0);
        for (cruise, offset, should_stop) in
            [(1.0f32, 0.0, true), (-1.0, 0.0, true), (1.0, 0.25, false)]
        {
            let mut app = app(&grid, skimming());
            let trunk = super::trunk(offset, -f64::from(cruise), 0.2);
            app.insert_resource(crate::scene::obstacles::NearObstacles(vec![trunk]));
            flying(&mut app, cruise, 0.5);
            let mut hit = false;
            for _ in 0..120 {
                app.update();
                if app.world().resource::<FlyState>().bounce.length() > 0.0 {
                    hit = true;
                    break;
                }
            }
            assert!(hit, "expected a bounce at offset {offset}");
            let throttles = app.world().resource::<Throttles>();
            assert_eq!(throttles.cruise(), if should_stop { 0.0 } else { cruise });
            assert_eq!(throttles.climb(), 0.5);
            if should_stop {
                let impact = app.world().resource::<FlyState>().pos_m;
                for _ in 0..90 {
                    app.update();
                }
                let after = app.world().resource::<FlyState>();
                assert!((after.pos_m.z - impact.z) * f64::from(cruise) > 0.0);
                assert_eq!(after.bounce, Vec3::ZERO);
                assert_eq!(app.world().resource::<Throttles>().cruise(), 0.0);
            }
        }
    }

    /// Design "Limits": the descent throttle stops at the floor, so the HUD never shows a
    /// descent that is not happening.
    #[test]
    fn the_descent_throttle_zeroes_at_the_floor() {
        let grid = grid(|_, _| 0.0);
        let start = FlyState {
            pos_m: DVec3::new(0.0, 3.0, 0.0),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, -1.0);
        let floor =
            flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + f64::from(FLY_CLEARANCE_M);
        let climb = |app: &App| {
            app.world()
                .resource::<crate::flight_input::Throttles>()
                .climb()
        };
        let height = |app: &App| app.world().resource::<FlyState>().pos_m.y;
        app.update();
        // The hazard: the throttle descends from above the floor.
        assert_eq!(climb(&app), -1.0);
        assert!(height(&app) > floor + 1.0, "{} over {floor}", height(&app));
        let seconds = 2.0 / STEP.as_secs_f64();
        let mut zeroed = None;
        for frame in 0..seconds.ceil() as usize {
            app.update();
            if climb(&app) == 0.0 {
                zeroed = Some(frame);
                break;
            }
            assert_eq!(climb(&app), -1.0, "frame {frame}");
        }
        assert!(
            zeroed.is_some(),
            "still {} at {}",
            climb(&app),
            height(&app)
        );
        assert!(
            (height(&app) - floor).abs() < 1e-3,
            "{} vs {floor}",
            height(&app)
        );
    }

    /// Final review: a descent that ends resting on a boulder's crown, or that has slid off a
    /// trunk's top, is on a floor too, so the HUD does not keep showing a climb rate of -1
    /// that is not happening.
    #[test]
    fn the_descent_throttle_zeroes_on_a_boulder_or_trunk() {
        let boulder = Obstacle::Sphere {
            centre_m: DVec3::new(0.0, 1.0, 0.0),
            radius_m: 1.0,
        };
        let trunk = Obstacle::Capsule {
            base_m: DVec3::ZERO,
            height_m: 4.0,
            radius_m: 0.25,
        };
        let grid = grid(|_, _| 0.0);
        let floor = f64::from(FLY_CLEARANCE_M);
        for (o, x, rests) in [(boulder, 0.0, true), (trunk, 0.05, false)] {
            let start = FlyState {
                pos_m: DVec3::new(x, 8.0, 0.0),
                ..skimming()
            };
            let mut app = app(&grid, start);
            app.insert_resource(crate::scene::obstacles::NearObstacles(vec![o]));
            flying(&mut app, 0.0, -1.0);
            for _ in 0..600 {
                app.update();
            }
            let climb = app
                .world()
                .resource::<crate::flight_input::Throttles>()
                .climb();
            let y = app.world().resource::<FlyState>().pos_m.y;
            if rests {
                // The hazard: it rests on the crown, well above the ground's floor.
                assert!(y > floor + 1.0, "{o:?}: {y} over {floor}");
            }
            assert_eq!(climb, 0.0, "{o:?}: still {climb} at {y}");
        }
    }

    /// One frame with `lines` of wheel motion (positive scrolls up), then none.
    fn scroll_lines_once(app: &mut App, lines: f32) {
        use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
        let mut scroll = app
            .world_mut()
            .get_resource_or_insert_with(AccumulatedMouseScroll::default);
        scroll.unit = MouseScrollUnit::Line;
        scroll.delta = Vec2::new(0.0, lines);
        app.update();
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta = Vec2::ZERO;
    }

    fn fly_height(app: &App) -> f64 {
        app.world().resource::<FlyState>().pos_m.y
    }

    /// The wheel goes where the view looks, so the view keeps its angle while it alone moves the
    /// fly: turned by height it would look ahead by 10 m, and zooming in would stop there.
    #[test]
    fn zooming_in_from_overhead_reaches_the_ground() {
        let grid = grid(|_, _| 0.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + 1_000.0, 0.0),
            pitch: MIN_PITCH_DEG.to_radians(),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, 0.0);
        app.update();
        for _ in 0..600 {
            scroll_lines_once(&mut app, 1.0);
        }
        let fly = *app.world().resource::<FlyState>();
        assert!(fly.pos_m.y - ground < 10.0, "{}", fly.pos_m);
        assert_eq!(fly.pitch, start.pitch);
        // Flying on, the camera turns to the height's angle.
        flying(&mut app, 1.0, 0.0);
        for _ in 0..200 {
            app.update();
        }
        let look = chase_look_pitch_deg(app.world().resource::<FlyState>().pitch);
        assert!(look.abs() < 1.0, "{look}");
    }

    /// Review-round owner decision 2026-11-30: the wheel climbs in a region too, a line
    /// being `SCROLL_CLIMB_S_PER_LINE` seconds of a 1x climb at the fly's speed.
    #[test]
    fn scrolling_down_climbs_in_a_region() {
        let grid = grid(|_, _| 0.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, 0.0);
        app.update();
        let before = app.world().resource::<FlyState>().pos_m;
        let agl = (before.y - ground) as f32;
        scroll_lines_once(&mut app, -1.0);
        for _ in 0..240 {
            app.update();
        }
        let after = app.world().resource::<FlyState>().pos_m;
        let rise = after.y - before.y;
        let back = after.z - before.z;
        let line = crate::flight_input::SCROLL_CLIMB_S_PER_LINE * f64::from(fly_speed(agl));
        let look = chase_look_pitch_deg(start.pitch).to_radians();
        let want_rise = line * look.sin();
        let want_back = line * look.cos();
        assert!(
            (rise - want_rise).abs() < 0.05 * want_rise,
            "rose {rise} m, expected {want_rise} m"
        );
        assert!(
            (back - want_back).abs() < 0.05 * want_back,
            "backed {back} m, expected {want_back} m"
        );
        let climb = app
            .world()
            .resource::<crate::flight_input::Throttles>()
            .climb();
        assert_eq!(climb, 0.0);
    }

    /// The region fly under the Minecraft keys, `agl_m` over flat ground at sea level, with
    /// `held` pressed.
    fn minecraft_region(agl_m: f64, held: KeyCode) -> (App, f64) {
        use crate::flight_input::ControlScheme;

        let grid = grid(|_, _| 0.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + agl_m, 0.0),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, 0.0);
        app.insert_resource(ControlScheme::Minecraft)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(held);
        (app, ground)
    }

    /// The height (m) one frame of `held` moves the fly at `agl_m`, as a multiple of a 1x
    /// climb there (after a first frame, which tells the keys the height).
    fn minecraft_climb_multiple(agl_m: f64, held: KeyCode) -> f64 {
        let (mut app, ground) = minecraft_region(agl_m, held);
        app.update();
        let before = fly_height(&app);
        app.update();
        let speed = f64::from(fly_speed((before - ground) as f32)) * STEP.as_secs_f64();
        (fly_height(&app) - before) / speed
    }

    /// With the unified vertical speed curve, `Space` and `Shift` climb and descend gently near
    /// the ground (0.3×), cross ~1× at 10 km, and speed up toward 4× high up.
    #[test]
    fn minecraft_keys_climb_and_descend_faster_high_up() {
        use timefly_core::flight::speed::vertical_speed_multiple;

        for agl in [30.0, 10_000.0, 200_000.0] {
            let expected = vertical_speed_multiple(agl);
            let up = minecraft_climb_multiple(agl, KeyCode::Space);
            let down = minecraft_climb_multiple(agl, KeyCode::ShiftLeft);
            assert!(
                (up - expected).abs() < 0.02 * expected,
                "{agl} m: up {up} vs {expected}"
            );
            assert!(
                (down + expected).abs() < 0.02 * expected,
                "{agl} m: down {down} vs -{expected}"
            );
        }
    }

    /// The descent eases off gently as the ground nears and still stops at the floor: a held
    /// `Shift` from 20 km comes down cleanly, never below the clearance, and rests there.
    #[test]
    fn a_held_minecraft_descent_from_high_up_lands_on_the_floor() {
        let (mut app, ground) = minecraft_region(20_000.0, KeyCode::ShiftLeft);
        let floor = ground + f64::from(FLY_CLEARANCE_M);
        let mut landed = None;
        for frame in 0..(45.0 / STEP.as_secs_f64()) as usize {
            app.update();
            let h = fly_height(&app);
            assert!(h >= floor - 1e-3, "frame {frame}: {h} under {floor}");
            if (h - floor).abs() < 1e-3 {
                landed = Some(frame);
                break;
            }
        }
        let seconds = landed.expect("landed") as f64 * STEP.as_secs_f64();
        assert!(seconds < 40.0, "{seconds} s");
        for _ in 0..30 {
            app.update();
        }
        assert!(
            (fly_height(&app) - floor).abs() < 1e-3,
            "rests on the floor"
        );
    }

    /// Holding `Q` in Unity controls descends smoothly all the way to `FLY_CLEARANCE_M` (0.5 m),
    /// even when surrounded by nearby tree trunks.
    #[test]
    fn a_held_unity_q_descent_reaches_ground_clearance_near_trees() {
        use crate::flight_input::ControlScheme;

        let grid = grid(|_, _| 120.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let floor = ground + f64::from(FLY_CLEARANCE_M);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + 20.0, 0.0),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, 0.0);
        // Surrounding tree trunks (3 m away in each direction) do not stop vertical descent.
        let trees = [
            DVec3::new(3.0, ground, 0.0),
            DVec3::new(-3.0, ground, 0.0),
            DVec3::new(0.0, ground, 3.0),
            DVec3::new(0.0, ground, -3.0),
        ]
        .into_iter()
        .map(|base_m| Obstacle::Capsule {
            base_m,
            height_m: 15.0,
            radius_m: 0.35,
        })
        .collect();
        app.insert_resource(NearObstacles(trees))
            .insert_resource(ControlScheme::Unity)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyQ);

        let mut landed = None;
        for frame in 0..(20.0 / STEP.as_secs_f64()) as usize {
            app.update();
            let h = fly_height(&app);
            assert!(h >= floor - 1e-3, "frame {frame}: {h} under {floor}");
            if (h - floor).abs() < 1e-3 {
                landed = Some(frame);
                break;
            }
        }
        let seconds = landed.expect("Q descended to 0.5 m AGL") as f64 * STEP.as_secs_f64();
        assert!(seconds < 15.0, "{seconds} s");
        assert_eq!(
            app.world().resource::<FlyAltitude>().0,
            Some(Altitude::Metres {
                asl_m: floor as f32,
                agl_m: FLY_CLEARANCE_M,
            })
        );
    }

    #[test]
    fn minecraft_alt_with_arrows_turns_and_tilts_in_a_region() {
        for (alt, arrow, yaw_sign, pitch_sign) in [
            (KeyCode::AltLeft, KeyCode::ArrowRight, -1.0, 0.0),
            (KeyCode::AltRight, KeyCode::ArrowLeft, 1.0, 0.0),
            (KeyCode::AltLeft, KeyCode::ArrowUp, 0.0, 1.0),
            (KeyCode::AltRight, KeyCode::ArrowDown, 0.0, -1.0),
        ] {
            let (mut app, _) = minecraft_region(100.0, alt);
            // Warm up the first frame so Bevy's manual clock advances on the measured step.
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(arrow);
            let before = *app.world().resource::<FlyState>();
            app.update();
            let after = *app.world().resource::<FlyState>();
            let label = format!("{alt:?} + {arrow:?}");
            assert_eq!(after.pos_m, before.pos_m, "{label}: did not move");
            if yaw_sign != 0.0 {
                let delta = after.yaw - before.yaw;
                assert!(
                    delta != 0.0 && delta.signum() == yaw_sign,
                    "{label}: {delta}"
                );
                assert_eq!(after.pitch, before.pitch, "{label}");
            } else {
                let delta = after.pitch - before.pitch;
                assert_eq!(after.yaw, before.yaw, "{label}");
                assert!(
                    delta != 0.0 && delta.signum() == pitch_sign,
                    "{label}: {delta}"
                );
            }
        }
    }

    #[test]
    fn scrolling_up_descends_in_a_region_and_stops_at_the_floor() {
        let grid = grid(|_, _| 0.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let floor = ground + f64::from(FLY_CLEARANCE_M);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + 500.0, 0.0),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, 0.0);
        app.update();
        let before = app.world().resource::<FlyState>().pos_m;
        scroll_lines_once(&mut app, 1.0);
        for _ in 0..240 {
            app.update();
        }
        let after = app.world().resource::<FlyState>().pos_m;
        let fell = before.y - after.y;
        let forward = before.z - after.z;
        assert!(
            fell > 2.0 && forward > 8.0,
            "fell {fell} m, forward {forward} m"
        );
        // Switch to vertical scrolling (Minecraft mode) for descending straight onto the floor
        // (Unity dolly moves along the view ray rather than straight down).
        app.insert_resource(crate::flight_input::ControlScheme::Minecraft);
        // Plenty more lines than the height holds: it rests on the floor, no lower.
        for _ in 0..160 {
            scroll_lines_once(&mut app, 3.0);
            for _ in 0..30 {
                app.update();
                assert!(fly_height(&app) >= floor - 1e-6, "{}", fly_height(&app));
            }
        }
        assert!(
            (fly_height(&app) - floor).abs() < 1e-3,
            "{}",
            fly_height(&app)
        );
        let climb = app
            .world()
            .resource::<crate::flight_input::Throttles>()
            .climb();
        assert_eq!(climb, 0.0, "a scroll never sets a throttle");
    }

    #[test]
    fn scrolling_adds_to_the_climb_throttle_without_changing_it() {
        let grid = grid(|_, _| 0.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
            ..skimming()
        };
        let rise_after = |lines: f32| {
            let mut app = app(&grid, start);
            flying(&mut app, 0.0, 1.0);
            app.update();
            let before = fly_height(&app);
            scroll_lines_once(&mut app, lines);
            let climb = app
                .world()
                .resource::<crate::flight_input::Throttles>()
                .climb();
            assert_eq!(climb, 1.0, "the throttle is untouched");
            fly_height(&app) - before
        };
        let plain = rise_after(0.0);
        let scrolled = rise_after(-1.0);
        assert!(scrolled > plain * 1.5, "{scrolled} m vs {plain} m");
    }

    #[test]
    fn scrolling_over_the_slider_does_not_climb() {
        let grid = grid(|_, _| 0.0);
        let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
        let start = FlyState {
            pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
            ..skimming()
        };
        let mut app = app(&grid, start);
        flying(&mut app, 0.0, 0.0);
        app.insert_resource(crate::ui_bridge::PointerOverUi(true));
        app.update();
        let before = fly_height(&app);
        scroll_lines_once(&mut app, -3.0);
        for _ in 0..120 {
            app.update();
        }
        assert_eq!(fly_height(&app), before);
    }

    fn near_plane(app: &mut App) -> (f32, f32) {
        let world = app.world_mut();
        let projection = world
            .query_filtered::<&Projection, With<RegionCamera>>()
            .single(world)
            .expect("one region camera");
        match projection {
            Projection::Perspective(p) => (p.near, p.near_clip_plane.w),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_chase_closes_in_and_the_dragonfly_is_true_size_low() {
        use timefly_core::flight::altitudes::FLY_TRUE_LENGTH_M;
        use timefly_core::flight::chase::chase_distance_m;
        let grid = grid(|_, _| 0.0);
        let mut app = app(&grid, skimming());
        for _ in 0..10 {
            app.update();
        }
        let cam = camera(&mut app);
        let d = (cam.translation.as_dvec3() - DVec3::new(0.0, 2.0, 0.0)).length();
        assert!((d - chase_distance_m(2.0)).abs() < 1e-3, "{d}");
        let pose = *app.world().resource::<FlyPose>();
        assert!(
            (f64::from(pose.scale) - FLY_TRUE_LENGTH_M).abs() < 1e-6,
            "{pose:?}"
        );
    }

    #[test]
    fn the_near_plane_follows_the_chase() {
        let grid = grid(|_, _| 0.0);
        let mut app = app(&grid, skimming());
        for _ in 0..10 {
            app.update();
        }
        let fly = app.world().resource::<FlyState>().pos_m;
        let d = (camera(&mut app).translation.as_dvec3() - fly).length() as f32;
        let (near, w) = near_plane(&mut app);
        assert!((near - 0.05 * d).abs() < 1e-6, "{near} at {d} m");
        assert!(near < 0.2, "{near}");
        assert_eq!(w, -near, "the clip plane moves with it");
        // High up, 1% of the eye's height over the ground.
        app.world_mut().resource_mut::<FlyState>().pos_m.y = 4_000.0;
        for _ in 0..120 {
            app.update();
        }
        let eye_m = camera(&mut app).translation.y;
        let (near, w) = near_plane(&mut app);
        assert!((near - 0.01 * eye_m).abs() < 0.01, "{near} at {eye_m} m");
        assert_eq!(w, -near);
        // Never under 2 cm, however close the arm pulls in.
        assert_eq!(region_near_m(0.1, 0.0), 0.02);
        // Far behind a high fly, but low itself: something may stand beside the eye.
        assert_eq!(region_near_m(1e6, 10.0), REGION_NEAR_M);
    }

    #[test]
    fn small_spaces_pull_the_camera_closer_and_large_halls_do_not() {
        use crate::application::view::LandmarkRooms;
        use timefly_core::flight::chase::chase_distance_m;
        use timefly_core::flight::underground::{Cavity, Room};

        let grid = grid(|_, _| 0.0);
        let room = |a: [f64; 3], b: [f64; 3], half_width_m, height_m| Room {
            ends: [DVec3::from(a), DVec3::from(b)],
            half_width_m,
            height_m,
        };
        let mut app = app(&grid, skimming());
        for _ in 0..10 {
            app.update();
        }
        let outdoor_d = chase_distance_m(2.0);
        let eye_dist = |app: &mut App| {
            let fly = app.world().resource::<FlyState>().pos_m;
            (camera(app).translation.as_dvec3() - fly).length()
        };
        assert!((eye_dist(&mut app) - outdoor_d).abs() < 1e-2);

        // Inside a home: settles at SMALL_SPACE_CHASE_M.
        app.insert_resource(Underground {
            homes: Cavity(vec![room([-4.0, 0.0, 0.0], [4.0, 0.0, 0.0], 3.0, 3.0)]),
            ..default()
        });
        for _ in 0..120 {
            app.update();
        }
        let home_d = eye_dist(&mut app);
        assert!(
            (home_d - SMALL_SPACE_CHASE_M).abs() < 0.02,
            "expected ~{SMALL_SPACE_CHASE_M} m inside a home, got {home_d}"
        );

        // Leaving the home glides out smoothly rather than snapping on frame 1.
        app.world_mut().remove_resource::<Underground>();
        app.update();
        let after_one_frame = eye_dist(&mut app);
        assert!(
            after_one_frame < outdoor_d - 0.5,
            "expected smooth glide out of home, got {after_one_frame} (outdoor {outdoor_d})"
        );

        // Inside a subway car: also settles at SMALL_SPACE_CHASE_M.
        app.insert_resource(Underground {
            car: Cavity(vec![room([-10.0, 0.0, 0.0], [10.0, 0.0, 0.0], 1.5, 2.3)]),
            ..default()
        });
        for _ in 0..120 {
            app.update();
        }
        assert!((eye_dist(&mut app) - SMALL_SPACE_CHASE_M).abs() < 0.02);

        // Large cathedral or wide mine hall: stays at outdoor chase distance.
        app.insert_resource(Underground {
            mines: Cavity(vec![room([-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], 8.0, 14.0)]),
            ..default()
        });
        app.insert_resource(LandmarkRooms(vec![Obstacle::OrientedBox {
            centre_m: DVec3::new(0.0, 12.0, 0.0),
            half_m: Vec3::new(10.0, 12.5, 15.0),
            yaw: 0.0,
        }]));
        for _ in 0..120 {
            app.update();
        }
        assert!(
            (eye_dist(&mut app) - outdoor_d).abs() < 0.05,
            "expected outdoor chase distance {outdoor_d} m in large hall, got {}",
            eye_dist(&mut app)
        );
    }

    /// The depth OpenGL keeps for `distance_m`, back as a distance. naga writes the clip depth out
    /// as `2 z - w` for its clip space, and the viewport halves it again.
    fn depth_read_back_m(near_m: f32, distance_m: f32) -> f32 {
        let clip = near_m * 2.0 - distance_m;
        near_m / (0.5 * (clip / distance_m) + 0.5)
    }

    /// The ground showed through the Amazon in patches on WebGL (13.8 km up, 2026-12-25): its
    /// depth was rounded by about as much as the water is pulled out in front of the ground.
    #[test]
    fn webgls_depth_tells_far_water_from_the_ground_high_up() {
        use crate::water::water_pull_m;
        let worst_share = |near_m: f32, distance_m: f32| {
            (0..1_000)
                .map(|i| distance_m + 0.37 * i as f32)
                .map(|d| (depth_read_back_m(near_m, d) - d).abs() / water_pull_m(d, 1.0))
                .fold(0.0, f32::max)
        };
        for agl_m in [1_000.0, 3_000.0, 13_816.0, 40_000.0] {
            let near_m = region_near_m(chase_distance_m(agl_m), agl_m);
            for distance_m in [agl_m as f32, 2.0 * agl_m as f32, 4.0 * agl_m as f32] {
                let share = worst_share(near_m, distance_m);
                assert!(
                    share < 0.05,
                    "{share} of the pull, {distance_m} m off from {agl_m} m up"
                );
            }
        }
        assert!(worst_share(REGION_NEAR_M, 14_000.0) > 0.25);
    }

    /// An eye that comes to rest beside a wall sees it whole: the near plane, 40 cm out from an
    /// eye 8 m behind the fly, would cut a window in it.
    #[test]
    fn the_near_plane_keeps_out_of_a_wall_beside_the_eye() {
        use crate::fly_camera::chase::clear_near_m;
        let wall = |x: f64| Obstacle::OrientedBox {
            centre_m: DVec3::new(x + 0.5, 5.0, 0.0),
            half_m: Vec3::new(0.5, 5.0, 20.0),
            yaw: 0.0,
        };
        let eye = DVec3::new(0.0, 4.0, 8.0);
        let near_m = |x: f64| clear_near_m(eye, 8.0, 4.0, &[wall(x)]);
        let usual = region_near_m(8.0, 4.0);
        assert_eq!(clear_near_m(eye, 8.0, 4.0, &[]), usual);
        assert_eq!(near_m(1.0), usual);
        // High beside a tower: no farther out than it ever was low down.
        assert!(region_near_m(500.0, 900.0) > 5.0);
        assert_eq!(clear_near_m(eye, 500.0, 900.0, &[wall(5.0)]), REGION_NEAR_M);
        let near = near_m(CHASE_ARM_RADIUS_M);
        // The corners of a 21:9 view.
        let up = (REGION_FOV_DEG / 2.0).to_radians().tan();
        let corner = near * Vec3::new(up * 21.0 / 9.0, up, 1.0).length();
        assert!(f64::from(corner) < CHASE_ARM_RADIUS_M, "{corner}");
    }

    #[test]
    fn a_low_steady_flight_keeps_the_fly_in_frame() {
        // Level flight north at the 2 m/s floor, 2 m up, for 3 s: the camera keeps its
        // distance behind and the fly its place in the view (the glide is in the fly's
        // frame, so steady motion never lags it).
        let grid = grid(|_, _| 0.0);
        let mut state = skimming();
        let mut app = app(&grid, state);
        for _ in 0..5 {
            app.update();
        }
        let at_rest = at_rest_deg(state.pitch);
        let want = timefly_core::flight::chase::chase_distance_m(2.0);
        for frame in 0..180 {
            state.pos_m.z -= 2.0 * f64::from(STEP.as_secs_f32());
            app.world_mut().insert_resource(state);
            app.update();
            let cam = camera(&mut app);
            let (below, side) = seen(&cam, state.pos_m.as_vec3());
            assert!((below - at_rest).abs() < 0.1, "frame {frame}: {below}");
            assert!(side.abs() < 1e-3, "frame {frame}: {side}");
            let d = (cam.translation.as_dvec3() - state.pos_m).length();
            assert!((d - want).abs() < 1e-3, "frame {frame}: {d} m behind");
        }
    }

    /// Ruling R11-1: the arm. The fly strafes east at 2 m/s past two trunks: one standing
    /// just behind the camera (beside it, never between), one between the camera and the
    /// fly. The fly→camera line never crosses a trunk, the arm is whole while only the first
    /// is near, and it eases back out no faster than its limit.
    #[test]
    fn the_chase_arm_shortens_only_for_a_trunk_between() {
        use timefly_core::flight::chase::chase_distance_m;
        use timefly_core::flight::obstacles::sweep_share;
        let grid = grid(|_, _| 0.0);
        let mut state = skimming();
        let mut app = app(&grid, state);
        for _ in 0..5 {
            app.update();
        }
        let eye_z = camera(&mut app).translation.z as f64;
        let behind = trunk_at(1.5, eye_z + 0.3, 0.15);
        let between = trunk_at(4.0, eye_z * 0.5, 0.15);
        app.insert_resource(crate::scene::obstacles::NearObstacles(vec![
            behind, between,
        ]));
        let want = chase_distance_m(2.0);
        let mut shares = Vec::new();
        let mut beside = 0;
        let dt = f64::from(STEP.as_secs_f32());
        for frame in 0..360 {
            state.pos_m.x += 2.0 * dt;
            app.world_mut().insert_resource(state);
            app.update();
            let eye = camera(&mut app).translation.as_dvec3();
            let fly = state.pos_m;
            // Nothing between: the line from the fly to the eye (as thick as the arm's
            // sphere, less a hair) touches no trunk.
            let clear = sweep_share(fly, eye, CHASE_ARM_RADIUS_M - 1e-4, &[behind, between]);
            assert_eq!(clear, 1.0, "frame {frame}: a trunk hides the fly");
            let share = (eye - fly).length() / want;
            // The first trunk beside the camera (within 1 m of the eye): the arm is whole.
            let near_behind = (eye.xz() - behind.xz()).length() < 1.0;
            let wanted_clear = {
                let wanted = fly + DVec3::new(0.0, want * 0.342, want * 0.940);
                sweep_share(fly, wanted, CHASE_ARM_RADIUS_M, &[between]) == 1.0
            };
            if near_behind && wanted_clear && shares.iter().all(|&s: &f64| s > 0.999) {
                beside += 1;
                assert!(
                    (share - 1.0).abs() < 1e-6,
                    "frame {frame}: the arm is {share}"
                );
            }
            shares.push(share);
        }
        assert!(
            beside > 10,
            "the camera passed the first trunk: {beside} frames"
        );
        let shortest = shares.iter().copied().fold(f64::MAX, f64::min);
        assert!(
            shortest < 0.7,
            "the second trunk shortened the arm: {shortest}"
        );
        assert!(
            shares.last().unwrap() > &0.99,
            "the arm grew back: {shares:?}"
        );
        let fastest = shares
            .windows(2)
            .map(|w| (w[1] - w[0]) / dt)
            .fold(f64::MIN, f64::max);
        assert!(
            fastest <= 1.0 / CHASE_ARM_EASE_S + 1e-6,
            "the arm grew at {fastest} per s"
        );
        assert!(fastest > 0.1, "the arm eased out: {fastest}");
    }

    fn trunk_at(x: f64, z: f64, radius_m: f32) -> Obstacle {
        Obstacle::Capsule {
            base_m: DVec3::new(x, 0.0, z),
            height_m: 15.0,
            radius_m,
        }
    }

    /// The fly bumped into `obstacle` cruising at 1x (stopped at the first bump): the
    /// shell sends one [`FlyBumped`], its surface the obstacle's.
    fn bumps_into(obstacle: Obstacle) -> Vec<FlyBumped> {
        #[derive(Resource, Default)]
        struct Seen(Vec<FlyBumped>);
        fn record(mut seen: ResMut<Seen>, mut bumps: MessageReader<FlyBumped>) {
            seen.0.extend(bumps.read().copied());
        }
        let grid = grid(|_, _| 0.0);
        let mut app = app(&grid, skimming());
        app.init_resource::<Seen>().add_systems(Last, record);
        app.insert_resource(crate::scene::obstacles::NearObstacles(vec![obstacle]));
        flying(&mut app, 1.0, 0.0);
        for _ in 0..150 {
            app.update();
            if !app.world().resource::<Seen>().0.is_empty() {
                app.world_mut()
                    .resource_mut::<crate::flight_input::Throttles>()
                    .stop();
            }
        }
        app.world().resource::<Seen>().0.clone()
    }

    #[test]
    fn a_bounce_sends_one_bump_event() {
        let wood = bumps_into(trunk_at(0.0, -1.0, 0.2));
        assert_eq!(wood.len(), 1, "{wood:?}");
        assert_eq!(wood[0].surface, BumpSurface::Wood);
        assert!((wood[0].speed_mps - 2.0).abs() < 0.05, "{wood:?}");
        let rock = bumps_into(Obstacle::Sphere {
            centre_m: DVec3::new(0.0, 2.0, -2.0),
            radius_m: 0.8,
        });
        assert_eq!(rock.len(), 1, "{rock:?}");
        assert_eq!(rock[0].surface, BumpSurface::Rock);
        assert!((rock[0].speed_mps - 2.0).abs() < 0.05, "{rock:?}");
        let wall = bumps_into(Obstacle::OrientedBox {
            centre_m: DVec3::new(0.0, 4.0, -3.0),
            half_m: Vec3::new(4.0, 4.0, 1.0),
            yaw: 0.3,
        });
        assert_eq!(wall.len(), 1, "{wall:?}");
        assert_eq!(wall[0].surface, BumpSurface::Wall);
    }

    /// M5 Task 11: a building's wall between the fly and where the camera wants to be: the
    /// arm stops short of it, so the eye stays on the fly's side.
    #[test]
    fn the_chase_arm_stops_short_of_a_wall() {
        use timefly_core::flight::obstacles::sweep_share;
        let grid = grid(|_, _| 0.0);
        let state = skimming();
        let mut app = app(&grid, state);
        for _ in 0..5 {
            app.update();
        }
        let free = camera(&mut app).translation.as_dvec3();
        let fly = state.pos_m;
        assert!(
            free.z > fly.z + 1.0,
            "the camera sits behind (south of) the fly"
        );
        // A wall across the arm, halfway back, taller than the eye.
        let face_z = (fly.z + free.z) / 2.0;
        let wall = Obstacle::OrientedBox {
            centre_m: DVec3::new(fly.x, 10.0, face_z + 1.0),
            half_m: Vec3::new(20.0, 10.0, 1.0),
            yaw: 0.0,
        };
        assert!(sweep_share(fly, free, CHASE_ARM_RADIUS_M, &[wall]) < 1.0);
        app.insert_resource(crate::scene::obstacles::NearObstacles(vec![wall]));
        for _ in 0..30 {
            app.world_mut().insert_resource(state);
            app.update();
            let eye = camera(&mut app).translation.as_dvec3();
            assert!(
                eye.z <= face_z - CHASE_ARM_RADIUS_M + 1e-3,
                "the eye at {eye} passed the wall"
            );
            assert!(!wall.holds(eye, CHASE_ARM_RADIUS_M - 1e-4), "{eye}");
            assert_eq!(
                sweep_share(fly, eye, CHASE_ARM_RADIUS_M - 1e-4, &[wall]),
                1.0
            );
        }
    }

    /// Spec §5.1: the body "banks into turns and pitches with climbs" (the final review).
    #[test]
    fn the_fly_pitches_with_climbs() {
        let grid = grid(|_, _| 0.0);
        let fly = FlyState::start(&grid);
        let mut app = app(&grid, fly);
        app.update();
        let dt = STEP.as_secs_f32();
        let pitch_after = |app: &mut App, sign: f32| {
            for _ in 0..90 {
                let mut f = app.world_mut().resource_mut::<FlyState>();
                // Straight up or down at the climb keys' full speed.
                f.pos_m.y += f64::from(sign * fly_speed(f.pos_m.y as f32) * dt);
                app.update();
            }
            app.world().resource::<FlyPose>().pitch_rad
        };
        let full = crate::creature::MAX_PITCH_DEG.to_radians();
        let up = pitch_after(&mut app, 1.0);
        assert!((up - full).abs() < 0.02, "{up} vs {full}");
        // The nose rises: the drawn forward points up.
        let pose = *app.world().resource::<FlyPose>();
        assert!(
            (pose.transform().rotation * Vec3::NEG_Z).y > 0.3,
            "{pose:?}"
        );
        let down = pitch_after(&mut app, -1.0);
        assert!((down + full).abs() < 0.02, "{down} vs {full}");
        // Level flight settles level.
        let level = pitch_after(&mut app, 0.0);
        assert!(level.abs() < 0.01, "{level}");
    }

    #[test]
    fn the_fly_shows_only_with_the_region() {
        // The region claims the altitude while it is on screen and gives it up after.
        let grid = grid(|_, _| 0.0);
        let fly = FlyState::start(&grid);
        let mut app = app(&grid, fly);
        for _ in 0..3 {
            app.update();
        }
        let shown = Some(Altitude::Metres {
            asl_m: fly.pos_m.y as f32,
            agl_m: CAMERA_START_ALTITUDE_M,
        });
        assert_eq!(app.world().resource::<FlyAltitude>().0, shown);
        // A region held off screen (the globe drawing, a preload, a swap) writes neither
        // the fly's pose nor its altitude: the active world owns them.
        app.world_mut()
            .resource_mut::<crate::terrain::TerrainSettings>()
            .visible = false;
        app.update();
        let other = FlyPose {
            translation: Vec3::new(1.0, 2.0, 3.0),
            ..default()
        };
        app.insert_resource(other);
        app.world_mut().resource_mut::<FlyState>().pos_m.z -= 500.0;
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(*app.world().resource::<FlyPose>(), other);
        assert_eq!(app.world().resource::<FlyAltitude>().0, None);
        // Back on screen, the region writes them again.
        app.world_mut()
            .resource_mut::<crate::terrain::TerrainSettings>()
            .visible = true;
        for _ in 0..3 {
            app.update();
        }
        assert_ne!(*app.world().resource::<FlyPose>(), other);
        assert!(app.world().resource::<FlyAltitude>().0.is_some());
        app.world_mut().remove_resource::<ActiveRegion>();
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<FlyAltitude>().0, None);
        // A value another world wrote (the globe's, Task 4) is left alone.
        let globe = Some(Altitude::Kilometres(2_000.0));
        app.world_mut().resource_mut::<FlyAltitude>().0 = globe;
        app.update();
        assert_eq!(app.world().resource::<FlyAltitude>().0, globe);
    }

    // Diving under the water and swimming there ([`super::super::swim`]).

    use crate::application::dive::{Barred, DiveState, RiverFlow};
    use crate::application::view::{CloudDensity, IceFloes, add_cloud_density};
    use crate::navigation::NavPhase;
    use timefly_core::flight::dive::Dive;
    use timefly_core::terrain::swell::SWELL_TALLEST_M;
    use timefly_core::water::MAX_DEPTH_M;

    /// A sea `depth_m` deep over the whole region, its surface at zero.
    fn sea(depth_m: f32) -> Arc<RegionGrid> {
        let mut grid = grid(|_, _| 0.0);
        let g = Arc::get_mut(&mut grid).unwrap();
        g.inner = field(257, REGION_SIZE_M, |_, _| -depth_m);
        g.apron = field(257, APRON_SIZE_M, |_, _| -depth_m);
        g.inner.water_level_m_mut().fill(0.0);
        g.apron.water_level_m_mut().fill(0.0);
        grid
    }

    /// What the player holds this frame: along, and up or down.
    #[derive(Resource, Copy, Clone, Default)]
    struct Hold {
        cruise: f32,
        climb: f32,
    }

    /// Each frame's end: whether it drew the world under the water, how opaque the froth was,
    /// and where the fly was.
    #[derive(Resource, Default)]
    struct Frames(Vec<(bool, f32, DVec3)>);

    /// The fly right on `grid`'s water, with the player's hold and a record of every frame.
    fn dive_app(grid: &Arc<RegionGrid>) -> App {
        use crate::flight_input::FlightInputSystems;

        let mut start = FlyState::start(grid);
        let water = flight_surface_m(grid, &LodSettings::region(), 0.0, 0.0);
        start.pos_m = DVec3::new(0.0, water + f64::from(FLY_CLEARANCE_M), 0.0);
        let mut app = app(grid, start);
        add_cloud_density(&mut app);
        app.init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
        app.init_resource::<Hold>()
            .init_resource::<Frames>()
            .add_systems(
                Update,
                (|mut intent: ResMut<FlightIntent>, hold: Res<Hold>| {
                    intent.movement = FlightAxes {
                        move_local: Vec3::new(0.0, hold.climb, -hold.cruise),
                        ..default()
                    };
                    intent.climb_held = hold.climb;
                    intent.dt_s = STEP.as_secs_f64();
                })
                .after(FlightInputSystems::Gather)
                .before(FlySystems::Step),
            )
            .add_systems(
                Last,
                |dive: Res<DiveState>,
                 cloud: Res<CloudDensity>,
                 fly: Res<FlyState>,
                 mut frames: ResMut<Frames>| {
                    frames.0.push((dive.submerged(), cloud.0, fly.pos_m));
                },
            );
        app.update();
        app
    }

    /// Holds `hold` for `seconds`; returns the frames.
    fn hold(app: &mut App, hold: Hold, seconds: f64) -> Vec<(bool, f32, DVec3)> {
        *app.world_mut().resource_mut::<Hold>() = hold;
        app.world_mut().resource_mut::<Frames>().0.clear();
        for _ in 0..(seconds / STEP.as_secs_f64()).ceil() as u32 {
            app.update();
        }
        std::mem::take(&mut app.world_mut().resource_mut::<Frames>().0)
    }

    const DOWN: Hold = Hold {
        cruise: 0.0,
        climb: -1.0,
    };
    const UP: Hold = Hold {
        cruise: 0.0,
        climb: 1.0,
    };

    fn dive_of(app: &App) -> Dive {
        app.world().resource::<DiveState>().dive
    }

    /// Every frame that changes the world drawn is under opaque froth.
    fn assert_swaps_hidden(frames: &[(bool, f32, DVec3)]) {
        for pair in frames.windows(2) {
            if pair[0].0 != pair[1].0 {
                assert_eq!(pair[1].1, 1.0, "a swap in sight");
            }
        }
    }

    /// The touchscreens' buttons over 6 m of sea: down from 50 m to the water, `Plunge`, to the bed;
    /// up to the surface, and out.
    #[test]
    fn the_buttons_take_the_fly_under_the_water_and_out_again() {
        use crate::flight_input::{AutoClimb, Way};

        let grid = sea(6.0);
        let mut start = FlyState::start(&grid);
        start.pos_m = DVec3::new(0.0, 50.0, 0.0);
        let mut app = app(&grid, start);
        app.init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
        app.update();
        let tap = |app: &mut App, way| {
            let mut climb = app.world_mut().resource_mut::<AutoClimb>();
            assert!(climb.offers(way) && climb.going().is_none(), "{way:?}");
            climb.toggle(way);
            app.update();
            let mut frames = 0;
            while app.world().resource::<AutoClimb>().going().is_some() {
                app.update();
                frames += 1;
                assert!(frames < 2_000, "{way:?} never ends");
            }
            // The water carries it on a little.
            for _ in 0..50 {
                app.update();
            }
            (
                app.world().resource::<FlyState>().pos_m.y,
                *app.world().resource::<DiveState>(),
            )
        };
        let (y, water) = tap(&mut app, Way::Down);
        assert!(water.on_water && y > 0.0, "{y}");
        let (y, water) = tap(&mut app, Way::Down);
        assert!(water.near_surface() && !water.at_bed(), "{y}");
        let (y, water) = tap(&mut app, Way::Down);
        assert!(water.at_bed(), "{y}");
        assert!(!app.world().resource::<AutoClimb>().offers(Way::Down));
        let (y, water) = tap(&mut app, Way::Up);
        assert!(water.near_surface() && (-0.5..0.0).contains(&y), "{y}");
        let (y, water) = tap(&mut app, Way::Up);
        assert!(!water.submerged() && y > 0.0, "{y}");
    }

    #[test]
    fn holding_down_on_the_sea_dives_and_rising_flies_out_again() {
        let mut app = dive_app(&sea(30.0));
        assert!(app.world().resource::<DiveState>().on_water);
        let down = hold(&mut app, DOWN, 0.4);
        assert!(down.iter().all(|f| !f.0 && f.1 == 0.0), "too soon");
        let down = hold(&mut app, DOWN, 2.0);
        assert_swaps_hidden(&down);
        let last_dry = down.iter().rfind(|f| !f.0).unwrap().2.y;
        assert!(
            last_dry > f64::from(SWELL_TALLEST_M),
            "dived from {last_dry} m"
        );
        assert!(matches!(dive_of(&app), Dive::Under { .. }));
        assert_eq!(down.last().unwrap().1, 0.0, "the froth has cleared");
        // On down to the bed and no further, slowly.
        let sinking = hold(&mut app, DOWN, 40.0);
        let bottom = sinking.last().unwrap().2.y;
        assert!((-30.0..-29.0).contains(&bottom), "{bottom}");
        for pair in sinking.windows(2) {
            assert!((pair[1].2 - pair[0].2).length() < 6.0 * STEP.as_secs_f64());
        }
        assert!(
            app.world().resource::<ThrottleLimits>().at_floor,
            "a held descent stops at the bed"
        );
        match app.world().resource::<FlyAltitude>().0 {
            Some(Altitude::Depth(d)) => assert!((f64::from(d) + bottom).abs() < 0.01),
            other => panic!("{other:?}"),
        }
        // Up through the surface.
        let rising = hold(&mut app, UP, 40.0);
        assert_swaps_hidden(&rising);
        assert_eq!(dive_of(&app), Dive::Dry { held_s: 0.0 });
        let first_dry = rising.iter().find(|f| !f.0).unwrap().2.y;
        assert!(
            first_dry > f64::from(SWELL_TALLEST_M),
            "out at {first_dry} m"
        );
        let up = rising.last().unwrap().2;
        assert!(up.y > 1.0, "{up}");
        assert!(!app.world().resource::<DiveState>().submerged());
    }

    #[test]
    fn deep_water_is_dark_and_ends_at_the_limit() {
        let mut app = dive_app(&sea(400.0));
        hold(&mut app, DOWN, 80.0);
        let y = app.world().resource::<FlyState>().pos_m.y;
        assert!((y + MAX_DEPTH_M).abs() < 0.5, "{y}");
        let water = app.world().resource::<DiveState>().view().unwrap();
        assert!(water.daylight() < 0.4);
    }

    #[test]
    fn skimming_shallows_and_ice_never_dive() {
        let skim = Hold {
            cruise: 1.0,
            climb: -1.0,
        };
        let mut app = dive_app(&sea(30.0));
        assert!(hold(&mut app, skim, 3.0).iter().all(|f| !f.0 && f.1 == 0.0));
        let mut app = dive_app(&sea(0.4));
        assert!(!app.world().resource::<DiveState>().on_water);
        assert_eq!(app.world().resource::<DiveState>().barred, None);
        assert!(hold(&mut app, DOWN, 3.0).iter().all(|f| !f.0));
        // It says why, until the player lets go.
        let barred = |app: &App| app.world().resource::<DiveState>().barred;
        assert_eq!(barred(&app), Some(Barred::Shallow));
        hold(&mut app, Hold::default(), 0.1);
        assert_eq!(barred(&app), None);
        let mut app = dive_app(&sea(30.0));
        app.insert_resource(IceFloes(vec![(bevy::math::DVec2::new(3.0, 0.0), 20.0)]));
        assert!(hold(&mut app, DOWN, 3.0).iter().all(|f| !f.0));
    }

    /// The owner's shot of 2026-12-24: a held descent did nothing over 0.58 m of water.
    #[test]
    fn shallow_water_can_be_dived_into_and_keeps_the_view_inside_it() {
        for depth_m in [0.5, 0.58, 0.8, 1.2] {
            let mut app = dive_app(&sea(depth_m));
            assert!(app.world().resource::<DiveState>().on_water, "{depth_m} m");
            assert_swaps_hidden(&hold(&mut app, DOWN, 3.0));
            assert!(app.world().resource::<DiveState>().submerged());
            let along = |climb| Hold { cruise: 1.0, climb };
            for look in [40.0, 10.0, -20.0, -60.0] {
                app.world_mut().resource_mut::<FlyState>().pitch =
                    pitch_for_look_deg(look).to_radians();
                hold(&mut app, along(-1.0), 2.0);
                let fly = app.world().resource::<FlyState>().pos_m;
                let eye = camera(&mut app).translation;
                let inside = -f64::from(depth_m) + 0.04..-0.06;
                assert!(inside.contains(&fly.y), "{depth_m} m: fly {fly}");
                assert!(inside.contains(&f64::from(eye.y)), "{depth_m} m: eye {eye}");
                let off_m = (eye.as_dvec3() - fly).length();
                assert!((0.2..0.8).contains(&off_m), "{depth_m} m: {off_m} m off");
            }
            // Up and out.
            hold(&mut app, UP, 5.0);
            assert_eq!(dive_of(&app), Dive::Dry { held_s: 0.0 });
        }
    }

    /// Garzweiler I regression: descending into a dry open-pit mine cut deeper than
    /// `NO_WATER_DROP_M` (and below sea level) must never hit phantom water or dive underwater.
    #[test]
    fn descending_into_a_deep_dry_mine_never_dives_underwater() {
        use crate::application::placement::FlyPlacements;
        use timefly_core::hydrology::params::NO_WATER_DROP_M;
        use timefly_core::region::ground_feature::{GroundFeature, GroundShape};

        let mut grid = grid(|_, _| 0.0);
        let g = Arc::get_mut(&mut grid).unwrap();
        g.inner = field(257, REGION_SIZE_M, |_, _| 76.0);
        g.apron = field(257, APRON_SIZE_M, |_, _| 76.0);
        g.inner
            .water_level_m_mut()
            .fill(76.0 - NO_WATER_DROP_M as f32);
        g.apron
            .water_level_m_mut()
            .fill(76.0 - NO_WATER_DROP_M as f32);
        g.inner.ground_features_mut().push(GroundFeature {
            centre: [0.0, 0.0],
            half_span_m: 1_731.0,
            elevation_m: 106.0,
            shape: GroundShape::Pit {
                yaw_rad: 0.0,
                depth_m: 160.0,
                half_width_m: 1_200.0,
            },
        });

        let mut start = FlyState::start(&grid);
        start.pos_m = DVec3::new(0.0, 20.0, 0.0);
        let mut app = app(&grid, start);
        add_cloud_density(&mut app);
        app.init_resource::<Navigation>();
        app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
        app.init_resource::<Hold>()
            .init_resource::<Frames>()
            .add_systems(
                Update,
                (|mut intent: ResMut<FlightIntent>, hold: Res<Hold>| {
                    intent.movement = FlightAxes {
                        move_local: Vec3::new(0.0, hold.climb, -hold.cruise),
                        ..default()
                    };
                    intent.climb_held = hold.climb;
                    intent.dt_s = STEP.as_secs_f64();
                })
                .after(crate::flight_input::FlightInputSystems::Gather)
                .before(FlySystems::Step),
            )
            .add_systems(
                Last,
                |dive: Res<DiveState>,
                 cloud: Res<CloudDensity>,
                 fly: Res<FlyState>,
                 mut frames: ResMut<Frames>| {
                    assert!(!dive.submerged(), "dived underwater inside a dry mine");
                    assert!(!dive.on_water, "reported on_water inside a dry mine");
                    assert_eq!(dive.barred, None, "reported barred inside a dry mine");
                    frames.0.push((dive.submerged(), cloud.0, fly.pos_m));
                },
            );

        // Descend through both the dry sentinel (12 m) and sea level (0 m) to the pit floor (-54 m).
        let frames = hold(&mut app, DOWN, 30.0);
        let bottom = frames.last().unwrap().2.y;
        let expected_floor =
            flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + f64::from(FLY_CLEARANCE_M);
        assert!(
            expected_floor < -50.0,
            "expected pit floor < -50 m, got {expected_floor}"
        );
        assert!(
            (bottom - expected_floor).abs() < 0.25,
            "stopped at {bottom} m instead of pit floor {expected_floor} m"
        );
        assert!(
            matches!(
                app.world().resource::<FlyAltitude>().0,
                Some(Altitude::Metres { .. })
            ),
            "expected Altitude::Metres, got {:?}",
            app.world().resource::<FlyAltitude>().0
        );

        // Directly placing the fly below ground/sea level inside the dry pit stays dry too.
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0.0, -30.0, 0.0);
        app.insert_resource(FlyPlacements::fixture(1));
        hold(&mut app, Hold::default(), 0.5);
        assert!(!app.world().resource::<DiveState>().submerged());
    }

    /// The owner's shot of 2026-12-25 (17.847° N, 77.384° W): on a beach as steep as this the
    /// waves draw half a metre of water off the bed, and the nymph stayed under where none was.
    #[test]
    fn a_beach_is_dived_into_only_where_the_waves_leave_water() {
        const SLOPE: f64 = 0.065;
        // The shore runs along z, half a texel east of the middle, the land east of it.
        let shore = REGION_SIZE_M / 256.0 / 2.0;
        let ground = move |x: f64, _: f64| (SLOPE * (x - shore)) as f32;
        let mut beach = grid(ground);
        let g = Arc::get_mut(&mut beach).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            let level_m: Vec<f32> = f
                .elevation_m()
                .iter()
                .map(|&h| if h < 0.0 { 0.0 } else { h - 64.0 })
                .collect();
            f.water_level_m_mut().copy_from_slice(&level_m);
        }
        let over = |depth_m: f64| {
            let mut app = dive_app(&beach);
            let mut fly = app.world_mut().resource_mut::<FlyState>();
            fly.pos_m = DVec3::new(shore - depth_m / SLOPE, f64::from(FLY_CLEARANCE_M), 0.0);
            app
        };
        let state = |app: &App| *app.world().resource::<DiveState>();
        for (depth_m, why) in [
            (0.3, Barred::Shallow),
            (0.52, Barred::Ebb),
            (0.9, Barred::Ebb),
        ] {
            let mut app = over(depth_m);
            assert!(hold(&mut app, DOWN, 3.0).iter().all(|f| !f.0), "{depth_m}");
            assert!(!state(&app).on_water, "{depth_m} m");
            assert_eq!(state(&app).barred, Some(why), "{depth_m} m");
        }
        let mut app = over(1.2);
        hold(&mut app, DOWN, 3.0);
        assert!(state(&app).submerged());
        // Swimming in, it comes up before the bed that the waves bare.
        app.world_mut().resource_mut::<FlyState>().yaw = -std::f32::consts::FRAC_PI_2;
        let along = Hold {
            cruise: 1.0,
            climb: 0.0,
        };
        let swum = hold(&mut app, along, 12.0);
        let last = swum.iter().rfind(|f| f.0).unwrap().2;
        let depth_m = SLOPE * (shore - last.x);
        assert!((0.84..0.9).contains(&depth_m), "came up over {depth_m} m");
        assert!(!swum.last().unwrap().0, "it is still under");
    }

    /// The nymph's angle below the centre of the view (degrees), swimming at `depth_m` in a sea
    /// 10 m deep and looking `look_deg` below the horizontal, once the camera has settled.
    fn nymph_below_centre(app: &mut App, depth_m: f64, look_deg: f64) -> f32 {
        let still = Hold {
            cruise: 0.0,
            climb: 0.0,
        };
        {
            let mut fly = app.world_mut().resource_mut::<FlyState>();
            fly.pos_m.y = -depth_m;
            fly.pitch = pitch_for_look_deg(look_deg).to_radians();
        }
        hold(app, still, 2.0);
        assert!(app.world().resource::<DiveState>().submerged());
        let cam = camera(app);
        let looks = -cam.forward().y.asin().to_degrees();
        assert!(
            (f64::from(looks) - look_deg).abs() < 0.2,
            "{looks} for {look_deg}"
        );
        seen(&cam, app.world().resource::<FlyState>().pos_m.as_vec3()).0
    }

    #[test]
    fn tilting_under_water_moves_the_eye_round_the_nymph() {
        let mut app = dive_app(&sea(10.0));
        hold(&mut app, DOWN, 3.0);
        assert!(app.world().resource::<DiveState>().submerged());
        for look in [45.0, 30.0, 15.0, 0.0, -20.0, -50.0, -75.0] {
            // With water all round it, it keeps its place.
            let below = nymph_below_centre(&mut app, 5.0, look);
            assert!((below - 5.0).abs() < 0.3, "looking {look}: {below}");
            // Right under the surface the eye can't rise over it, but comes near enough to keep
            // it in the view.
            let below = nymph_below_centre(&mut app, 0.25, look);
            assert!((-25.0..=5.3).contains(&below), "looking {look}: {below}");
        }
    }

    #[test]
    fn the_nymph_and_its_camera_stay_between_the_bed_and_the_surface() {
        // A bed that rises to a beach at x = 3,000, over several of the grid's texels.
        let mut shore = sea(10.0);
        {
            let g = Arc::get_mut(&mut shore).unwrap();
            let slope = |x: f64, _: f64| ((x - 3_000.0) / 600.0).clamp(-10.0, 6.0) as f32;
            g.inner = field(257, REGION_SIZE_M, slope);
            g.inner.water_level_m_mut().fill(0.0);
        }
        let mut app = dive_app(&shore);
        app.world_mut().resource_mut::<FlyState>().pos_m.x = 1_800.0;
        hold(&mut app, DOWN, 3.0);
        assert!(app.world().resource::<DiveState>().submerged());
        // Toward the beach.
        app.world_mut().resource_mut::<FlyState>().yaw = -std::f32::consts::FRAC_PI_2;
        let settings = LodSettings::region();
        let along = Hold {
            cruise: 4.0,
            climb: 0.0,
        };
        for _ in 0..360 {
            let frames = hold(&mut app, along, 1.0);
            assert_swaps_hidden(&frames);
            if frames.iter().any(|f| !f.0) {
                break;
            }
            let eye = camera(&mut app).translation.as_dvec3();
            let bed = |p: DVec3| {
                f64::from(timefly_core::terrain::drawn_ground_m(
                    &shore, &settings, p.x, p.z, 0,
                ))
            };
            let fly = app.world().resource::<FlyState>().pos_m;
            assert!(app.world().resource::<DiveState>().submerged());
            assert!(
                eye.y < -0.06 && eye.y > bed(eye),
                "eye {eye}, bed {}",
                bed(eye)
            );
            assert!(
                fly.y < -0.09 && fly.y > bed(fly),
                "fly {fly}, bed {}",
                bed(fly)
            );
        }
        // It swam in until the water was too shallow, and came up there.
        assert!(!app.world().resource::<DiveState>().submerged());
        let x = app.world().resource::<FlyState>().pos_m.x;
        assert!((2_700.0..2_800.0).contains(&x), "{x}");
        // The same key flies it on over the beach.
        hold(&mut app, along, 90.0);
        let fly = app.world().resource::<FlyState>().pos_m;
        assert!(fly.x > 3_010.0, "{fly}");
        assert_eq!(dive_of(&app), Dive::Dry { held_s: 0.0 });
    }

    /// The owner's shot of 2026-12-24: hovering at 0 m, a swell rose over the camera and the bed
    /// showed as if there were no sea, whose surface isn't drawn from below.
    #[test]
    fn no_swell_covers_the_fly_or_its_camera() {
        for depth_m in [1.0, 2.5, 4.0, 6.0, 30.0] {
            let grid = sea(depth_m);
            let mut app = dive_app(&grid);
            let mut highest = 0.0f32;
            for look in [CHASE_LOOK_MIN_DEG, 15.0, CHASE_LOOK_MAX_DEG] {
                app.world_mut().resource_mut::<FlyState>().pitch =
                    pitch_for_look_deg(look).to_radians();
                for cruise in [0.0, 6.0] {
                    for _ in 0..20 {
                        // Down on the water, but never long enough at rest to dive.
                        let climb = if cruise > 0.0 { -1.0 } else { 0.0 };
                        hold(&mut app, Hold { cruise, climb }, 1.0);
                        let clock_s = app.world().resource::<Time>().elapsed_secs_wrapped();
                        let origin = *app.world().resource::<crate::render_origin::RenderOrigin>();
                        let fly = app.world().resource::<FlyState>().pos_m;
                        let eye = origin.to_local(render_camera(&mut app).translation);
                        for (what, at) in [("fly", fly), ("eye", eye)] {
                            let swell = crate::water::Swell::new(&grid, clock_s, eye.y as f32)
                                .height_m(at.xz(), depth_m);
                            highest = highest.max(swell);
                            let clear_m = at.y - f64::from(swell);
                            assert!(clear_m > 0.29, "{depth_m} m, look {look}: {what} {clear_m}");
                        }
                    }
                }
            }
            // The swell was there to be cleared, and the shallows have none to keep above.
            let fly = app.world().resource::<FlyState>().pos_m;
            if depth_m >= 10.0 {
                assert!(highest > 1.0, "{highest}");
                assert!((fly.y - 2.0).abs() < 1e-3, "{fly}");
            } else if depth_m <= 2.0 {
                assert!((fly.y - 0.5).abs() < 1e-3, "{fly}");
            }
        }
    }

    /// A view saved among the swells opens over them; one from under the water stays there.
    #[test]
    fn a_view_saved_among_the_swells_is_raised_over_them() {
        use crate::application::flight::lift_over_swell_m;
        let at = |y: f64| DVec3::new(40.0, y, 7.0);
        let deep = sea(30.0);
        let crest = f64::from(SWELL_TALLEST_M);
        assert_eq!(lift_over_swell_m(&deep, at(0.5)), crest);
        assert_eq!(lift_over_swell_m(&deep, at(1.5)), crest - 1.0);
        assert_eq!(lift_over_swell_m(&deep, at(5.0)), 0.0);
        assert_eq!(lift_over_swell_m(&deep, at(-0.4)), 0.0);
        assert_eq!(lift_over_swell_m(&sea(1.0), at(0.5)), 0.0);
    }

    #[test]
    fn a_river_carries_a_nymph_that_only_looks_on() {
        let mut app = dive_app(&sea(30.0));
        hold(&mut app, DOWN, 3.0);
        assert!(app.world().resource::<DiveState>().submerged());
        let rested = |app: &mut App| {
            let from = app.world().resource::<FlyState>().pos_m;
            hold(app, Hold::default(), 4.0);
            app.world().resource::<FlyState>().pos_m - from
        };
        assert!(rested(&mut app).length() < 0.5);
        app.insert_resource(RiverFlow(Vec2::new(3.0, -1.0)));
        let moved = rested(&mut app);
        assert!((moved.x - 12.0).abs() < 0.2, "{moved}");
        assert!((moved.z + 4.0).abs() < 0.2, "{moved}");
    }

    /// The current sweeps it to the brink of a waterfall and holds it there, and says so.
    #[test]
    fn a_river_holds_the_nymph_at_its_fall() {
        use crate::application::dive::Waters;
        use crate::application::placement::FlyPlacements;
        use timefly_core::region::falls_ground::test_falls;

        let mut grid = grid(|_, _| 100.0);
        Arc::get_mut(&mut grid)
            .unwrap()
            .inner
            .set_falls(test_falls(0.0, 0.0));
        let waters = Waters::new(&grid, None, bevy::math::DVec2::ZERO);
        let level = |p| waters.swum(p).map(|w| w.level_m);
        // On the river's middle line, above the brink that lies across the middle of the falls.
        let falls = &grid.inner.falls().patches()[0];
        let [x, _, z] = falls.local([-60.0, 0.0, 0.0]);
        let from = bevy::math::DVec2::new(x.into(), z.into());
        let flow = 5.0 * Vec2::from_array(falls.turned([1.0, 0.0]));
        let top = level(from).unwrap();
        let mut app = dive_app(&grid);
        let y = waters.column(from).unwrap().ceiling_m() - 0.2;
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(from.x, y, from.y);
        app.insert_resource(FlyPlacements::fixture(1))
            .insert_resource(RiverFlow(flow));
        hold(&mut app, Hold::default(), 90.0);
        let state = *app.world().resource::<DiveState>();
        let at = app.world().resource::<FlyState>().pos_m.xz();
        assert!(at.distance(from) > 3.0, "{from} {at}");
        assert_eq!(state.barred, Some(Barred::Fall));
        assert!(state.submerged() && (level(at).unwrap() - top).abs() < 2.0);
    }

    /// A link shared from under the water opens there, not in the air on the sea floor.
    #[test]
    fn a_fly_put_under_the_water_is_a_nymph_there() {
        use crate::application::placement::FlyPlacements;
        let mut app = dive_app(&sea(30.0));
        let mut put = |y: f64, count: u32| {
            app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(40.0, y, 0.0);
            app.insert_resource(FlyPlacements::fixture(count));
            let frames = hold(&mut app, Hold::default(), 1.0);
            assert!(frames.iter().all(|f| f.0 == frames[0].0));
            let still = frames.iter().map(|f| (f.2.y - y).abs());
            (dive_of(&app), still.fold(0.0, f64::max))
        };
        let (dive, moved_m) = put(-28.0, 1);
        assert!(matches!(dive, Dive::Under { .. }) && moved_m < 0.01);
        assert_eq!(put(50.0, 2).0, Dive::default(), "over the sea");
        // Saved among the swells, before the fly kept above them: it rises clear.
        let (dive, moved_m) = put(0.5, 4);
        assert_eq!(dive, Dive::default());
        assert!((moved_m - f64::from(SWELL_TALLEST_M)).abs() < 1e-6);
        assert_eq!(put(-45.0, 3).0, Dive::default(), "under the bed");
    }

    #[test]
    fn sea_ice_is_told_and_keeps_the_nymph_under() {
        let mut app = dive_app(&sea(30.0));
        app.insert_resource(IceFloes(vec![(bevy::math::DVec2::new(0.0, -30.0), 20.0)]));
        hold(&mut app, DOWN, 3.0);
        assert!(app.world().resource::<DiveState>().submerged());
        assert_eq!(app.world().resource::<DiveState>().barred, None);
        let along = Hold {
            cruise: 2.0,
            climb: 0.0,
        };
        hold(&mut app, along, 10.0);
        assert_eq!(
            app.world().resource::<DiveState>().barred,
            Some(Barred::Ice)
        );
        assert!(app.world().resource::<DiveState>().submerged());
    }

    #[test]
    fn the_regions_edge_does_not_stop_the_nymph() {
        let mut app = dive_app(&sea(30.0));
        hold(&mut app, DOWN, 3.0);
        let edge = f64::from(EDGE_M);
        app.world_mut().resource_mut::<FlyState>().pos_m.z = 5.0 - edge;
        let along = Hold {
            cruise: 2.0,
            climb: 0.0,
        };
        hold(&mut app, along, 10.0);
        let z = app.world().resource::<FlyState>().pos_m.z;
        assert!(z < -edge - 5.0, "{z}");
        assert_eq!(app.world().resource::<DiveState>().barred, None);
    }
}

#[test]
fn a_fast_car_crossing_between_frames_hits_a_hovering_fly() {
    let car = Obstacle::MovingBox {
        centre_m: DVec3::new(6., 2., 0.),
        half_m: Vec3::new(2., 1.5, 1.),
        yaw: 0.,
        travel_m: Vec3::X * 12.,
        sample_s: 0.2,
    };
    // A short frame follows the pose sample. Impact speed still uses 200 ms.
    let hover = |z| sweep_fly(low(0., z, 0.), DVec3::ZERO, 0.01, false, flat(0.), &[car]);
    let (fly, bump) = hover(0.);
    assert!(fly.pos_m.x > 8.);
    assert!(fly.bounce.x > 60.0, "{:?}", fly.bounce);
    let bump = bump.unwrap();
    assert_eq!(bump.normal, Vec3::X);
    assert!((bump.speed_mps - 60.).abs() < 0.01);
    let (clear, bump) = hover(3.);
    assert!(bump.is_none());
    assert_eq!(clear.pos_m.x, 0.);
}

#[test]
fn region_motion_realigns_chase_pitch_across_all_flight_modes() {
    let run_at = |agl_m: f64, start_pitch_deg: f32, move_local: Vec3| {
        let mut s = FlyState {
            pos_m: DVec3::new(0.0, agl_m, 0.0),
            yaw: 0.0,
            pitch: start_pitch_deg.to_radians(),
            ..default()
        };
        for _ in 0..120 {
            s = fly_step(s, input(move_local, 1.0 / 60.0), flat(0.0));
        }
        chase_look_pitch_deg(s.pitch)
    };
    // Every way of flying forward, back, up or down turns the camera to the height's own angle:
    // behind (0°) low down, overhead (90°) high up.
    for forward in [-1.0, 0.0, 1.0] {
        for up in [-1.0, -0.3, 0.0, 0.3, 1.0] {
            if forward == 0.0 && up == 0.0 {
                continue;
            }
            let way = Vec3::new(0.0, up, -forward);
            let low_start = if up < 0.0 { 8.0 } else { 0.6 };
            let low = run_at(low_start, -60.0, way);
            assert!(low.abs() < 0.1, "low, {way}: {low}");
            for agl_m in [10_000.0, 30_000.0] {
                let high = run_at(agl_m, 0.0, way);
                assert!((high - 90.0).abs() < 0.1, "{agl_m} m, {way}: {high}");
            }
        }
    }
    // Level, it swings on a log scale between 10 m and 100 m.
    let mid_agl = (10.0_f64 * 100.0).sqrt();
    for (agl_m, want) in [(5.0, 0.0), (10.0, 0.0), (mid_agl, 45.0), (100.0, 90.0)] {
        for forward in [-1.0, 1.0] {
            let level = run_at(agl_m, -30.0, Vec3::new(0.0, 0.0, -forward));
            assert!((level - want).abs() < 0.1, "{agl_m} m: {level} vs {want}");
        }
    }
    // Hovering and pure strafing hold the last angle at every altitude.
    for agl_m in [5.0, mid_agl, 200.0, 30_000.0] {
        assert!((run_at(agl_m, -37.0, Vec3::ZERO) - 37.0).abs() < 1e-3);
        assert!((run_at(agl_m, -37.0, Vec3::X) - 37.0).abs() < 1e-3);
    }

    // Cruising forward while ascending from 8 m past 100 m smoothly swings the camera from 0°
    // behind to 90° overhead across 10..100 m without any abrupt jump at 100 m.
    let mut climb = FlyState {
        pos_m: DVec3::new(0.0, 8.0, 0.0),
        yaw: 0.0,
        pitch: 0.0,
        ..default()
    };
    let mut prev_look = chase_look_pitch_deg(climb.pitch);
    let mut saw_mid = false;
    for _ in 0..1_200 {
        let up = timefly_core::flight::speed::vertical_speed_multiple(climb.pos_m.y) as f32;
        climb = fly_step(
            climb,
            input(Vec3::new(0.0, up, -1.0), 1.0 / 60.0),
            flat(0.0),
        );
        let look = chase_look_pitch_deg(climb.pitch);
        assert!(
            look >= prev_look - 1e-6 && look - prev_look < 5.0,
            "at {} m: {prev_look}° -> {look}°",
            climb.pos_m.y
        );
        if (20.0..=60.0).contains(&climb.pos_m.y) && (10.0..=80.0).contains(&look) {
            saw_mid = true;
        }
        prev_look = look;
        if climb.pos_m.y > 120.0 && (look - 90.0).abs() < 0.2 {
            break;
        }
    }
    assert!(saw_mid, "never saw smooth mid-transition angle");
    assert!(
        (prev_look - 90.0).abs() < 0.5,
        "settled at {prev_look}° above 100 m"
    );

    // Manual tilt during movement is never fought on that frame, however high.
    for agl_m in [2_000.0, 30_000.0] {
        let moving = FlyState {
            pos_m: DVec3::new(0.0, agl_m, 0.0),
            pitch: -20f32.to_radians(),
            ..default()
        };
        let tilted = fly_step(
            moving,
            FlyInput {
                move_local: Vec3::new(0.0, 0.0, -1.0),
                look_delta: Vec2::new(0.0, 50.0),
                dt_s: 1.0 / 60.0,
                ..default()
            },
            flat(0.0),
        );
        let expected = moving.pitch - 50.0 * LOOK_RADIANS_PER_PX;
        assert!((tilted.pitch - expected).abs() < 1e-6, "{agl_m} m");
    }

    // Straight up and down smoothly swing between 90° overhead at 100 m and 0° directly behind at
    // 10 m AGL (staying 0° at and below it).
    let mut low_down = FlyState {
        pos_m: DVec3::new(0.0, 200.0, 0.0),
        yaw: 0.0,
        pitch: -90f32.to_radians(),
        ..default()
    };
    let mut prev_down = chase_look_pitch_deg(low_down.pitch);
    let mut saw_down_mid = false;
    for _ in 0..2_400 {
        let down = -timefly_core::flight::speed::vertical_speed_multiple(low_down.pos_m.y) as f32;
        low_down = fly_step(
            low_down,
            input(Vec3::new(0.0, down, 0.0), 1.0 / 60.0),
            flat(0.0),
        );
        let look = chase_look_pitch_deg(low_down.pitch);
        assert!(
            look <= prev_down + 1e-6 && prev_down - look < 5.0,
            "descending at {} m: {prev_down}° -> {look}°",
            low_down.pos_m.y
        );
        if (20.0..=60.0).contains(&low_down.pos_m.y) && (15.0..=75.0).contains(&look) {
            saw_down_mid = true;
        }
        prev_down = look;
        if low_down.pos_m.y <= 5.0 && look < 0.2 {
            break;
        }
    }
    assert!(saw_down_mid, "never saw mid-transition angle descending");
    assert!(
        prev_down < 0.5,
        "settled at {prev_down}° near the ground descending"
    );

    let mut low_up = FlyState {
        pos_m: DVec3::new(0.0, f64::from(FLY_CLEARANCE_M), 0.0),
        yaw: 0.0,
        pitch: 0.0,
        ..default()
    };
    let mut prev_up = chase_look_pitch_deg(low_up.pitch);
    let mut saw_up_mid = false;
    for _ in 0..2_400 {
        let up = timefly_core::flight::speed::vertical_speed_multiple(low_up.pos_m.y) as f32;
        low_up = fly_step(
            low_up,
            input(Vec3::new(0.0, up, 0.0), 1.0 / 60.0),
            flat(0.0),
        );
        let look = chase_look_pitch_deg(low_up.pitch);
        assert!(
            look >= prev_up - 1e-6 && look - prev_up < 5.0,
            "ascending at {} m: {prev_up}° -> {look}°",
            low_up.pos_m.y
        );
        if low_up.pos_m.y <= 10.0 {
            assert!(
                look < 1e-3,
                "stayed behind below 10 m ascending: {look}° at {} m",
                low_up.pos_m.y
            );
        }
        if (20.0..=60.0).contains(&low_up.pos_m.y) && (15.0..=75.0).contains(&look) {
            saw_up_mid = true;
        }
        prev_up = look;
        if low_up.pos_m.y > 120.0 && (look - 90.0).abs() < 0.2 {
            break;
        }
    }
    assert!(saw_up_mid, "never saw mid-transition angle ascending");
    assert!(
        (prev_up - 90.0).abs() < 0.5,
        "settled at {prev_up}° above 100 m ascending"
    );

    // At the ground clearance floor (even over elevated terrain), holding descend (`Q` or `W+Q`)
    // cannot descend any further, so the camera does not swing overhead or tilt into the ground.
    for surface_y in [0.0, 140.0] {
        for move_local in [Vec3::new(0.0, -0.3, 0.0), Vec3::new(0.0, -0.3, -1.0)] {
            let mut s = FlyState {
                pos_m: DVec3::new(0.0, surface_y + f64::from(FLY_CLEARANCE_M), 0.0),
                yaw: 0.0,
                pitch: 0.0,
                ..default()
            };
            for _ in 0..60 {
                s = fly_step(s, input(move_local, 1.0 / 60.0), flat(surface_y));
            }
            assert!(
                chase_look_pitch_deg(s.pitch).abs() < 1e-3,
                "at floor ({surface_y} m ASL) with {move_local}: {}",
                chase_look_pitch_deg(s.pitch)
            );
        }
    }
}
