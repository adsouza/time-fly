//! The throttles stopping on their own and their limits (throttle-flight-keys plan, Task 4).

use bevy::math::DVec3;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::GLOBE_MAX_ALTITUDE_KM;
use timefly_core::flight::globe::GLOBE_MIN_ALTITUDE_KM;
use timefly_core::geo::RenderDir;

use super::super::throttle_rules::{ThrottleLimits, apply_limits, controls_handed_over};
use super::*;
use crate::region::navigate::{Fade, HopEdge, World};

fn diving() -> NavPhase {
    NavPhase::Diving {
        target: RenderDir(DVec3::Y),
        snapshot: YearsBp(0.0),
        since_s: 0.0,
        started: false,
    }
}

fn hop(lift: f32, swapped: bool) -> NavPhase {
    NavPhase::Hopping {
        centre: RenderDir(DVec3::X),
        edge: HopEdge { axis: 0, side: 1.0 },
        lift_from_agl_m: 100.0,
        swapped,
        elapsed_s: 0.0,
        lift,
        failed: false,
        turned_back: false,
    }
}

fn changing_snapshot() -> NavPhase {
    NavPhase::ChangingSnapshot {
        fade: Fade::new(1.0),
        to: YearsBp(1_000.0),
        requested: RenderDir(DVec3::Y),
        agl_m: 100.0,
        generated: false,
        placed: false,
    }
}

fn throttles(app: &App) -> (f32, f32) {
    let t = app.world().resource::<Throttles>();
    (t.cruise(), t.climb())
}

#[test]
fn controls_hand_over_at_each_listed_event() {
    use FlightView::{Globe, Region, Uncontrolled};
    let climbing = NavPhase::Climbing {
        elapsed_s: 0.0,
        centre: None,
    };
    let emerging = NavPhase::Emerging {
        world: World::Region,
        elapsed_s: 0.0,
    };
    let rows = [
        (
            "globe → dive",
            (Globe, NavPhase::Globe),
            (Globe, diving()),
            true,
        ),
        (
            "dive → region",
            (Globe, diving()),
            (Uncontrolled, emerging),
            true,
        ),
        (
            "a hop begins (preloading)",
            (Region, NavPhase::Flying),
            (Region, hop(0.3, false)),
            false,
        ),
        (
            "a hop reaches full cover",
            (Region, hop(0.9, false)),
            (Region, hop(1.0, false)),
            true,
        ),
        (
            "a hop's swap under full cover",
            (Region, hop(1.0, false)),
            (Region, hop(1.0, true)),
            false,
        ),
        (
            "a snapshot change",
            (Region, NavPhase::Flying),
            (Uncontrolled, changing_snapshot()),
            true,
        ),
        (
            "a snapshot change (the phase alone)",
            (Region, NavPhase::Flying),
            (Region, changing_snapshot()),
            true,
        ),
        (
            "region → globe climb-out",
            (Region, NavPhase::Flying),
            (Uncontrolled, climbing),
            true,
        ),
        (
            "a globe time change",
            (Globe, NavPhase::Globe),
            (Globe, NavPhase::Globe),
            false,
        ),
        (
            "flying on",
            (Region, NavPhase::Flying),
            (Region, NavPhase::Flying),
            false,
        ),
    ];
    for (name, before, after, want) in rows {
        assert_eq!(controls_handed_over(before, after), want, "{name}");
    }
}

#[test]
fn apply_limits_stops_and_clamps() {
    let limited = |cruise: f32, climb: f32, limits: ThrottleLimits| {
        let mut t = Throttles::default();
        t.set(cruise, climb);
        apply_limits(&mut t, limits);
        (t.cruise(), t.climb())
    };
    let floor = ThrottleLimits {
        at_floor: true,
        ..default()
    };
    assert_eq!(
        limited(0.0, -1.0, floor),
        (0.0, 0.0),
        "the floor stops a descent"
    );
    assert_eq!(limited(0.0, 1.0, floor), (0.0, 1.0), "and leaves a climb");
    let ceiling = ThrottleLimits {
        at_ceiling: true,
        ..default()
    };
    assert_eq!(
        limited(0.0, 1.0, ceiling),
        (0.0, 0.0),
        "the ceiling stops a climb"
    );
    assert_eq!(
        limited(0.0, -1.0, ceiling),
        (0.0, -1.0),
        "and leaves a descent"
    );
    let capped = ThrottleLimits {
        max_cruise: 2.5,
        ..default()
    };
    assert_eq!(limited(4.0, 0.0, capped), (2.5, 0.0));
    assert_eq!(
        limited(-1.0, 0.0, capped),
        (-1.0, 0.0),
        "backward is under the cap"
    );
    let low_cap = ThrottleLimits {
        max_cruise: 0.75,
        ..default()
    };
    assert_eq!(limited(-1.0, 0.0, low_cap), (-0.75, 0.0));
    // The lowered value persists: a later, higher cap leaves it lowered.
    let mut t = Throttles::default();
    t.set(4.0, 0.0);
    apply_limits(&mut t, capped);
    apply_limits(&mut t, ThrottleLimits::default());
    assert_eq!(t.cruise(), 2.5);
    assert_eq!(ThrottleLimits::default().max_cruise, CRUISE_RANGE.1);
}

#[test]
fn the_globe_limits_follow_the_altitude() {
    let bottom = ThrottleLimits::globe(GLOBE_MIN_ALTITUDE_KM);
    assert_eq!(GLOBE_MIN_ALTITUDE_KM, 400.0);
    // At the dive altitude the turn-rate cap is above the throttle's own limit.
    assert_eq!(
        bottom,
        ThrottleLimits {
            at_floor: true,
            at_ceiling: false,
            max_cruise: CRUISE_RANGE.1,
            agl_m: 400_000.0,
        }
    );
    assert_eq!(ThrottleLimits::globe(2_000.0).max_cruise, 2.5);
    let top = ThrottleLimits::globe(GLOBE_MAX_ALTITUDE_KM);
    assert_eq!(
        top,
        ThrottleLimits {
            at_floor: false,
            at_ceiling: true,
            max_cruise: 1.0,
            agl_m: (GLOBE_MAX_ALTITUDE_KM * 1000.0) as f32,
        }
    );
    let between = ThrottleLimits::globe(4_000.0);
    assert!(!between.at_floor && !between.at_ceiling);
    assert_eq!((between.max_cruise * 4.0).fract(), 0.0, "a whole step");
}

/// Review Focus 1: while the game holds the controls the throttle keys step nothing, and a combo
/// held through it steps again only once pressed anew.
#[test]
fn throttle_keys_do_nothing_while_uncontrolled() {
    let (mut app, _) = globe_app();
    app.init_resource::<ButtonInput<KeyCode>>();
    // The hazard: the throttles run as the hold begins, and the key goes down during it.
    app.world_mut().resource_mut::<Throttles>().set(1.0, 0.5);
    app.insert_resource(Navigation {
        phase: changing_snapshot(),
        ..default()
    });
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(ShiftLeft);
        keys.press(ArrowUp);
    }
    for frame in 0..50 {
        app.update();
        assert_eq!(throttles(&app), (0.0, 0.0), "frame {frame}");
    }
    // Back to flying with the combo still held: it was held through the stop.
    app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
    for frame in 0..30 {
        app.update();
        assert_eq!(throttles(&app), (0.0, 0.0), "flying, frame {frame}");
    }
    // Pressed anew, the keys step the throttle (the fixture's keys reach it).
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(ArrowUp);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(ArrowUp);
    app.update();
    assert_eq!(throttles(&app), (0.25, 0.0));
}

#[test]
fn a_dive_stops_the_throttles() {
    let (mut app, _) = globe_app();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 2_100.0;
    app.insert_resource(Navigation::default());
    app.update();
    app.world_mut().resource_mut::<Throttles>().set(2.0, -1.0);
    app.update();
    assert_eq!(throttles(&app), (2.0, -1.0), "the hazard: running before");
    app.world_mut().resource_mut::<Navigation>().phase = diving();
    app.update();
    assert_eq!(throttles(&app), (0.0, 0.0));
}

#[test]
fn the_globe_cruise_clamps_to_the_cap_step() {
    let (mut app, _) = globe_app();
    app.world_mut()
        .resource_mut::<GlobeFlightState>()
        .0
        .altitude_km = 2_000.0;
    app.update();
    app.world_mut().resource_mut::<Throttles>().set(4.0, 0.0);
    app.update();
    assert_eq!(throttles(&app), (2.5, 0.0), "2,000 km");
    // Climbing while cruising lowers it, step by step, to 1x at the top.
    app.world_mut().resource_mut::<Throttles>().set(2.5, 1.0);
    let mut last = 2.5;
    for _ in 0..1_000 {
        app.update();
        let (cruise, _) = throttles(&app);
        assert!(cruise <= last, "{cruise} after {last}");
        assert_eq!((cruise * 4.0).fract(), 0.0, "{cruise}");
        last = cruise;
        if flight(&app).altitude_km >= GLOBE_MAX_ALTITUDE_KM {
            break;
        }
    }
    assert_eq!(flight(&app).altitude_km, GLOBE_MAX_ALTITUDE_KM);
    app.update();
    assert_eq!(
        throttles(&app),
        (1.0, 0.0),
        "the top: 1x, and the climb stops"
    );
    // Back down at the floor, the cruise stays lowered and the descent stops.
    app.world_mut().resource_mut::<Throttles>().set(1.0, -4.0);
    for _ in 0..1_000 {
        app.update();
        if flight(&app).altitude_km <= GLOBE_MIN_ALTITUDE_KM {
            break;
        }
    }
    assert_eq!(flight(&app).altitude_km, GLOBE_MIN_ALTITUDE_KM);
    app.update();
    assert_eq!(
        throttles(&app),
        (1.0, 0.0),
        "lowered still; the descent stops"
    );
}

#[test]
fn cloud_crossing_keeps_cruise_and_caps_only_fast_flight() {
    for (speed, expected) in [(-1.0, -1.0), (0.0, 0.0), (1.5, 1.5), (3.0, 3.0), (4.0, 3.0)] {
        let mut throttle = super::super::Throttles::default();
        throttle.set(speed, 2.0);
        for _ in 0..2 {
            throttle.cross_clouds();
            assert_eq!((throttle.cruise(), throttle.climb()), (expected, 0.0));
        }
    }
}
