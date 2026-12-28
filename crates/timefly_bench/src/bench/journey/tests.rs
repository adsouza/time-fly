use crate::time::TimeChanged;
use bevy::math::{DVec3, Vec2};
use timefly_core::flight::altitudes::{
    CLOUD_TOP_KM, DIVE_ALTITUDE_KM, HOP_ALTITUDE_M, REGION_EMERGE_TO_M,
};
use timefly_core::flight::globe::{GlobeFlight, globe_fly_step};
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};

use super::*;
use crate::fly_camera::{FlyInput, FlyState, MAX_SPEED_MPS, SPEED_PER_M_AGL, fly_speed, fly_step};
use crate::globe_flight::globe_input;
use crate::navigation::{HopEdge, World};

fn dir(lat: f64, lon: f64) -> DVec3 {
    geo_to_render(latlon_to_geo(lat, lon)).0.normalize()
}

/// A held key's axes, at the 1x a plain key held gives.
fn axes(move_local: Vec3, turn: f32) -> FlightAxes {
    FlightAxes {
        move_local,
        turn,
        pitch: 0.0,
    }
}

const FORWARD: Vec3 = Vec3::new(0.0, 0.0, -1.0);
const DOWN: Vec3 = Vec3::new(0.0, -1.0, 0.0);
/// The descent throttle's fastest setting, as the region's descent holds it.
const FASTEST_DOWN: Vec3 = Vec3::new(0.0, CLIMB_RANGE.0, 0.0);

fn hopping(swapped: bool, turned_back: bool, lift: f32) -> NavPhase {
    NavPhase::Hopping {
        centre: RenderDir(DVec3::X),
        edge: HopEdge { axis: 0, side: 1.0 },
        lift_from_agl_m: 8_000.0,
        swapped,
        elapsed_s: 0.0,
        lift,
        failed: turned_back,
        turned_back,
    }
}

#[test]
fn holds_run_from_the_first_opaque_frame_to_the_first_frame_below_it() {
    // The hold's definition: from the first frame drawn at density exactly 1.0 to the first
    // frame after it drawn below 1.0, in real seconds between those frames.
    let mut clock = HoldClock::default();
    let frames = [
        (0.0, 0.0),
        (0.5, 0.4),
        (0.9, 0.999_999_9),
        (1.0, 1.0),
        (1.2, 1.0),
        (1.5, 1.0),
        (1.6, 0.98),
        (1.7, 1.0),
        (2.0, 0.5),
    ];
    let ended: Vec<Option<f64>> = frames.iter().map(|&(t, d)| clock.observe(t, d)).collect();
    // Only the frame that leaves full cover ends it; a later opaque spell does not count.
    let at = ended.iter().position(Option::is_some).unwrap();
    assert_eq!(at, 6);
    assert!((ended[6].unwrap() - 600.0).abs() < 1e-9, "{ended:?}");
    assert_eq!(ended.iter().filter(|e| e.is_some()).count(), 1);
    assert!((clock.hold_ms().unwrap() - 600.0).abs() < 1e-9);

    // Never opaque, or still opaque: no hold yet. Just under 1 is not opaque.
    let mut clear = HoldClock::default();
    for (t, d) in [(0.0, 0.0), (1.0, 0.999_999_9), (2.0, 0.3)] {
        assert_eq!(clear.observe(t, d), None);
    }
    assert_eq!(clear.hold_ms(), None);
    let mut held_clock = HoldClock::default();
    held_clock.observe(0.0, 1.0);
    held_clock.observe(5.0, 1.0);
    assert_eq!(held_clock.hold_ms(), None);
    // One frame opaque, then clear: the hold is that frame's span.
    let mut blink = HoldClock::default();
    blink.observe(3.0, 1.0);
    assert!((blink.observe(3.016, 0.9).unwrap() - 16.0).abs() < 1e-6);
}

#[test]
fn a_journey_names_its_four_transitions() {
    let transitions = cycle_transitions(HOPS_PER_CYCLE, 0);
    assert_eq!(
        transitions,
        [
            Transition::Dive,
            Transition::Hop(1),
            Transition::Hop(2),
            Transition::Climb
        ]
    );
    let labels: Vec<String> = transitions.iter().map(|t| t.label()).collect();
    assert_eq!(labels, ["dive", "hop 1", "hop 2", "climb"]);

    // Native gates each hold at 3 s; the web reports against 8 s.
    assert_eq!(
        hold_line(
            Transition::Dive,
            1_234.4,
            "cycle 1",
            false,
            HOLD_LIMIT_NATIVE_MS
        ),
        (
            "hold: dive 1234 ms (cycle 1) -> PASS".to_string(),
            Some(true)
        )
    );
    assert_eq!(
        hold_line(
            Transition::Hop(1),
            3_000.0,
            "cycle 2, Japan",
            false,
            HOLD_LIMIT_NATIVE_MS
        ),
        (
            "hold: hop 1 3000 ms (cycle 2, Japan) -> PASS".to_string(),
            Some(true)
        )
    );
    assert_eq!(
        hold_line(
            Transition::Hop(2),
            3_000.4,
            "cycle 1",
            false,
            HOLD_LIMIT_NATIVE_MS
        ),
        (
            "hold: hop 2 3000 ms (cycle 1) -> FAIL".to_string(),
            Some(false)
        )
    );
    assert_eq!(
        hold_line(
            Transition::Climb,
            9_000.0,
            "cycle 3",
            true,
            HOLD_LIMIT_NATIVE_MS
        ),
        (
            "hold: climb 9000 ms (cycle 3) -> reported only (web target <= 8000 ms)".to_string(),
            None
        )
    );
}

#[test]
fn swaps_are_read_from_the_phase_change() {
    let diving = NavPhase::Diving {
        target: RenderDir(DVec3::X),
        snapshot: timefly_core::deep_time::YearsBp(0.0),
        since_s: 0.0,
        started: true,
    };
    let into = |world| NavPhase::Emerging {
        world,
        elapsed_s: 0.0,
    };
    let climbing = NavPhase::Climbing {
        elapsed_s: 0.6,
        centre: None,
    };
    // The dive's swap, both hops' and the climb's.
    assert!(is_swap(&diving, &into(World::Region)));
    assert!(is_swap(
        &hopping(false, false, 1.0),
        &hopping(true, false, 1.0)
    ));
    assert!(is_swap(&climbing, &into(World::Globe)));
    // A failed dive comes out over the globe; a hop that turns back never swaps.
    assert!(!is_swap(&diving, &into(World::Globe)));
    assert!(!is_swap(
        &hopping(false, false, 1.0),
        &hopping(false, true, 1.0)
    ));
    for phase in [
        NavPhase::Globe,
        NavPhase::Flying,
        diving,
        hopping(false, false, 0.3),
        hopping(true, false, 1.0),
        climbing,
    ] {
        assert!(!is_swap(&phase, &phase), "{phase:?}");
    }
    assert!(!is_swap(&NavPhase::Flying, &hopping(false, false, 0.0)));
}

/// Steps the globe's fly as the shell does for the `flight` axes over `dt_s`.
fn globe_frame(f: GlobeFlight, flight: FlightAxes, dt_s: f64) -> GlobeFlight {
    let (input, _) = globe_input(flight, Vec2::ZERO, 0.0, dt_s);
    globe_fly_step(f, input)
}

#[test]
fn the_globe_axes_fly_to_the_region_and_descend_to_the_dive() {
    let target = dir(46.5, 10.0);
    // M1's start (heading north), facing away from the region, and a climb's end east of it
    // heading east at the cloud top.
    let start = GlobeFlight::start(0.0, 0.0);
    let away = GlobeFlight {
        heading: -start.heading,
        ..start
    };
    let after_climb = {
        let f = GlobeFlight::start(46.5, 16.0);
        let east = DVec3::Y.cross(f.dir).normalize();
        GlobeFlight {
            heading: (east - f.dir * f.dir.dot(east)).normalize(),
            altitude_km: CLOUD_TOP_KM,
            ..f
        }
    };
    for fps in [60.0, 30.0] {
        for (name, start) in [("start", start), ("away", away), ("climb", after_climb)] {
            let mut f = start;
            let mut dived = None;
            for frame in 0..(fps as usize * 30) {
                let flight = globe_axes(&f, target);
                f = globe_frame(f, flight, 1.0 / fps);
                if f.altitude_km <= DIVE_ALTITUDE_KM {
                    dived = Some(frame);
                    break;
                }
            }
            let frame = dived.unwrap_or_else(|| panic!("{name} at {fps} fps never dived: {f:?}"));
            let arc = f.dir.dot(target).clamp(-1.0, 1.0).acos().to_degrees();
            // It steers in while it descends, so the dive lands near the route's start.
            assert!(
                arc <= DIVE_ACCURACY_DEG,
                "{name} at {fps} fps dived {arc:.2}° off"
            );
            assert!(
                (frame as f64) < 12.0 * fps,
                "{name} at {fps} fps took {frame} frames"
            );
        }
    }
    // Over the region, it only descends.
    let over = GlobeFlight::start(46.5, 10.0);
    assert_eq!(globe_axes(&over, target), axes(DOWN, 0.0));
}

#[test]
fn the_region_axes_descend_in_place_then_turn_east_and_fly_out_steadily() {
    let flat = |_: f64, _: f64| 0.0;
    for fps in [60.0_f32, 30.0] {
        for yaw in [0.0, 1.0, std::f32::consts::PI, -2.5, EAST_YAW] {
            // Where the fly emerges: the region's centre at `REGION_EMERGE_TO_M`.
            let mut fly = FlyState {
                pos_m: DVec3::new(0.0, REGION_EMERGE_TO_M, 0.0),
                yaw,
                ..default()
            };
            // As the shell keeps it: down at the cruise once, cruising from then on.
            let mut cruising = false;
            let mut cruise_at = None;
            for frame in 0..(fps as usize * 45) {
                cruising |= fly.pos_m.y as f32 <= CRUISE_AGL_M;
                if cruising && cruise_at.is_none() {
                    cruise_at = Some(frame as f32 / fps);
                }
                if !cruising {
                    // The descent is straight down: no travel toward the edge yet.
                    assert_eq!((fly.pos_m.x, fly.pos_m.z), (0.0, 0.0), "{yaw} at {fps} fps");
                }
                let k = region_axes(
                    &NavPhase::Flying,
                    fly.yaw,
                    fly.pos_m.y as f32,
                    cruising,
                    EAST_YAW,
                );
                let input = FlyInput {
                    move_local: k.move_local,
                    turn: k.turn,
                    dt_s: 1.0 / fps,
                    confined: true,
                    ..default()
                };
                fly = fly_step(fly, input, flat, &[]);
            }
            // Down from 230 km in about 5 s, at the fastest descent throttle (4 x the 10 km/s cap).
            let cruise_at = cruise_at.unwrap_or_else(|| panic!("{yaw} at {fps} fps never cruised"));
            assert!(cruise_at < 7.0, "{yaw} at {fps} fps: {cruise_at} s");
            // At the east edge, near the middle of it, facing east, at the cruise height: under
            // the hop's lift, and still at the speed cap.
            let p = fly.pos_m.as_vec3();
            assert!(p.x >= 149_000.0, "{yaw} at {fps} fps: {p}");
            // (The descent can pass `CRUISE_AGL_M` by up to one frame's step before it flies out.)
            let overshoot = 4.0 * MAX_SPEED_MPS / fps;
            assert!(
                (CRUISE_AGL_M - overshoot - 1.0..=CRUISE_AGL_M).contains(&p.y),
                "{yaw} at {fps} fps: {p}"
            );
            assert!(p.y < HOP_ALTITUDE_M as f32);
            assert_eq!(fly_speed(p.y), MAX_SPEED_MPS);
            assert!(p.z.abs() < 15_000.0, "{yaw} at {fps} fps: {p}");
            let off = (fly.yaw - EAST_YAW + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            assert!(off.abs().to_degrees() <= YAW_TOLERANCE_DEG, "{off}");
        }
    }
    // Through a hop, only forward: never a turn, which could point the wish back in.
    for phase in [
        hopping(false, false, 0.0),
        hopping(false, false, 0.5),
        hopping(false, false, 1.0),
        hopping(true, false, 1.0),
    ] {
        for yaw in [EAST_YAW, EAST_YAW + 0.04, 0.0] {
            assert_eq!(
                region_axes(&phase, yaw, CRUISE_AGL_M, true, EAST_YAW),
                axes(FORWARD, 0.0),
                "{phase:?}"
            );
        }
    }
    // Facing east: above the cruise it descends, without flying; once cruising, a valley that
    // puts it higher above the ground does not stop it.
    assert_eq!(
        region_axes(&NavPhase::Flying, EAST_YAW, 100_000.0, false, EAST_YAW),
        axes(FASTEST_DOWN, 0.0)
    );
    assert_eq!(
        region_axes(&NavPhase::Flying, EAST_YAW, 25_000.0, true, EAST_YAW),
        axes(FORWARD, 0.0)
    );
    assert_eq!(
        region_axes(&NavPhase::Flying, EAST_YAW, CRUISE_AGL_M, false, EAST_YAW),
        axes(FORWARD, 0.0)
    );
    // Nothing while navigation moves the fly.
    for phase in [
        NavPhase::Emerging {
            world: World::Region,
            elapsed_s: 0.5,
        },
        NavPhase::Climbing {
            elapsed_s: 0.1,
            centre: None,
        },
        NavPhase::Globe,
    ] {
        assert_eq!(
            region_axes(&phase, 0.0, REGION_EMERGE_TO_M as f32, false, EAST_YAW),
            FlightAxes::default(),
            "{phase:?}"
        );
    }
}

#[test]
fn the_descent_tapers_to_the_slowest_multiple_at_the_cruise_height() {
    let at = |agl: f32| {
        region_axes(&NavPhase::Flying, EAST_YAW, agl, false, EAST_YAW)
            .move_local
            .y
    };
    assert_eq!(at(CRUISE_AGL_M + 1.0), -1.0);
    assert_eq!(at(CRUISE_AGL_M + 5_000.0), -2.0);
    assert_eq!(at(CRUISE_AGL_M + 10_000.0), CLIMB_RANGE.0);
}

#[test]
fn the_descent_into_the_region_is_the_fastest_throttle() {
    for yaw in [0.0, 1.0, EAST_YAW, -2.5] {
        let k = region_axes(&NavPhase::Flying, yaw, 100_000.0, false, EAST_YAW);
        assert_eq!(k.move_local.y, CLIMB_RANGE.0, "{yaw}");
        assert_eq!((k.move_local.x, k.move_local.z), (0.0, 0.0), "{yaw}");
        // The turn toward the heading still happens meanwhile.
        let off = (EAST_YAW - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        if off.abs().to_degrees() > TURN_DEADBAND_DEG as f32 {
            assert_eq!(k.turn, if off > 0.0 { -1.0 } else { 1.0 }, "{yaw}");
        } else {
            assert_eq!(k.turn, 0.0, "{yaw}");
        }
    }
}

/// Steps the real `fly_step` down from the emerge height at `fps`; returns the seconds taken.
fn descent_seconds(fps: f32) -> f32 {
    // The cap on the 1x speed is before the throttle's multiple: 4 x 10 km/s down.
    let flat = |_: f64, _: f64| 0.0;
    let mut fly = FlyState {
        pos_m: DVec3::new(0.0, REGION_EMERGE_TO_M, 0.0),
        yaw: EAST_YAW,
        ..default()
    };
    let mut frames = 0;
    let mut cruising = false;
    while !cruising {
        let k = region_axes(
            &NavPhase::Flying,
            fly.yaw,
            fly.pos_m.y as f32,
            false,
            EAST_YAW,
        );
        let before = fly.pos_m.y;
        let input = FlyInput {
            move_local: k.move_local,
            turn: k.turn,
            dt_s: 1.0 / fps,
            confined: true,
            ..default()
        };
        fly = fly_step(fly, input, flat, &[]);
        frames += 1;
        assert!(frames < 600, "never reached the cruise height");
        // No frame drops further than the fastest throttle's step, and never below the floor.
        assert!(before - fly.pos_m.y <= f64::from(4.0 * MAX_SPEED_MPS / fps) + 0.5);
        assert!(fly.pos_m.y > 0.0);
        cruising = fly.pos_m.y as f32 <= CRUISE_AGL_M;
    }
    let seconds = frames as f32 / fps;
    println!("descent from {REGION_EMERGE_TO_M} m to the cruise height at {fps} fps: {seconds} s");
    assert!(seconds <= 7.0, "{seconds} s");
    let overshoot = CRUISE_AGL_M - fly.pos_m.y as f32;
    assert!(
        overshoot <= 4.0 * MAX_SPEED_MPS / fps,
        "{overshoot} m under"
    );
    seconds
}

#[test]
fn the_descent_never_ends_a_frame_below_the_speed_cap_height() {
    // `fly_speed` is capped at `MAX_SPEED_MPS` above this height; below it the fly-out would be
    // slower than the worst case the module promises (the preload's lead).
    let cap_height = MAX_SPEED_MPS / SPEED_PER_M_AGL;
    let flat = |_: f64, _: f64| 0.0;
    // 0.25 s is Bevy's cap on one frame's `Time` delta; 30 fps is the web's pacing.
    for dt in [0.25_f32, 0.19, 1.0 / 30.0, 1.0 / 60.0] {
        let starts = (0..=100)
            .map(|i| CRUISE_AGL_M + 1.0 + 100.0 * i as f32)
            .chain([40_000.0, 100_000.0, REGION_EMERGE_TO_M as f32]);
        for start in starts {
            let mut fly = FlyState {
                pos_m: DVec3::new(0.0, f64::from(start), 0.0),
                yaw: EAST_YAW,
                ..default()
            };
            let mut cruising = false;
            for _ in 0..2_000 {
                if cruising {
                    break;
                }
                let k = region_axes(
                    &NavPhase::Flying,
                    fly.yaw,
                    fly.pos_m.y as f32,
                    false,
                    EAST_YAW,
                );
                let input = FlyInput {
                    move_local: k.move_local,
                    turn: k.turn,
                    dt_s: dt,
                    confined: true,
                    ..default()
                };
                fly = fly_step(fly, input, flat, &[]);
                assert!(
                    fly.pos_m.y as f32 >= cap_height,
                    "dt {dt} from {start} m ended a frame at {} m (cap height {cap_height})",
                    fly.pos_m.y
                );
                cruising = fly.pos_m.y as f32 <= CRUISE_AGL_M;
            }
            assert!(
                cruising,
                "dt {dt} from {start} m never reached the cruise height"
            );
        }
    }
}

#[test]
fn the_fly_descends_from_the_emerge_height_to_the_cruise_in_a_few_seconds() {
    for fps in [60.0, 30.0] {
        descent_seconds(fps);
    }
}

#[test]
fn a_held_turn_key_is_a_unit_turn_with_the_keyboards_sign() {
    // Facing past the route heading, it turns right (+1, lowering the yaw); short of it, left.
    let flat = |yaw: f32| region_axes(&NavPhase::Flying, yaw, CRUISE_AGL_M, true, EAST_YAW);
    assert_eq!(flat(EAST_YAW + 1.0).turn, 1.0);
    assert_eq!(flat(EAST_YAW - 1.0).turn, -1.0);
    // Still forward only inside the tolerance, as the keys' W was.
    assert_eq!(flat(EAST_YAW).move_local, FORWARD);
    assert_eq!(flat(EAST_YAW + 1.0).move_local, Vec3::ZERO);
}

#[test]
fn the_journey_drives_no_keys() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<FlightIntent>()
        .insert_resource(GlobeFlightState(GlobeFlight::start(0.0, 0.0)))
        .insert_resource(JourneyBench::new(JourneyBenchConfig::new(60, false)))
        .add_systems(Update, drive_journey_intent);
    app.world_mut().resource_mut::<JourneyBench>().stage = Stage::Approach {
        cycle: 0,
        since: 0.0,
    };
    app.update();
    let world = app.world();
    let intent = world.resource::<FlightIntent>();
    assert_ne!(intent.movement, FlightAxes::default(), "the script flies");
    assert!(!intent.leave);
    let keys = world.resource::<ButtonInput<KeyCode>>();
    assert_eq!(keys.get_pressed().count(), 0);
    assert_eq!(keys.get_just_pressed().count(), 0);
}

#[test]
fn the_leave_is_tapped_every_other_frame_until_the_climb_takes() {
    let mut app = App::new();
    app.init_resource::<FlightIntent>()
        .insert_resource(JourneyBench::new(JourneyBenchConfig::new(60, false)))
        .add_systems(Update, drive_journey_intent);
    app.world_mut().resource_mut::<JourneyBench>().stage = Stage::Region {
        cycle: 0,
        hops: HOPS_PER_CYCLE,
        since: 0.0,
        cruising: true,
        steps: 0,
        step_to: None,
    };
    // `Navigation` absent reads as the globe: not flying, so no leave yet.
    app.update();
    assert!(!app.world().resource::<FlightIntent>().leave);
    app.insert_resource(Navigation {
        phase: NavPhase::Flying,
        ..default()
    });
    let leaves: Vec<bool> = (0..4)
        .map(|_| {
            // The gather resets the intent each frame.
            app.insert_resource(FlightIntent::default());
            app.update();
            app.world().resource::<FlightIntent>().leave
        })
        .collect();
    assert_eq!(leaves, [true, false, true, false]);
}

/// One hop's memory samples, on its route's first visit (`repeat` false) or a later one.
fn hm(baseline: Option<u64>, peak: Option<u64>, end: Option<u64>, repeat: bool) -> HopMemory {
    HopMemory {
        baseline,
        peak,
        end,
        repeat,
    }
}

#[test]
fn hop_memory_is_gated_on_the_peak_natively_and_on_growth_on_the_web() {
    let mib = |m: u64| Some(m << 20);
    // Natively: the worst peak over its own in-region baseline, at most +64 MiB (the owner's
    // ruling of 2026-11-25; the measured breakdown is in `docs/testing/m3/performance.md`),
    // on every hop, a route's first visit's included.
    let hops = [
        hm(mib(800), mib(830), mib(810), false),
        hm(mib(810), mib(855), mib(812), true),
    ];
    assert_eq!(hop_memory_gate(&hops, false), Some((true, 45 << 20)));
    assert_eq!(
        hop_memory_gate(&[hm(mib(800), mib(864), None, false)], false),
        Some((true, 64 << 20)),
        "exactly +64 MiB"
    );
    assert_eq!(
        hop_memory_gate(&[hm(mib(800), mib(865), mib(800), false)], false),
        Some((false, 65 << 20))
    );
    // A peak below the baseline (memory freed) is fine.
    assert_eq!(
        hop_memory_gate(&[hm(mib(800), mib(790), mib(790), true)], false),
        Some((true, -(10 << 20)))
    );
    // The web: a route's first visit may grow the linear memory (each hop reaches a region
    // not flown before); no hop of a repeat visit may.
    let web = [
        hm(mib(64), None, mib(96), false),
        hm(mib(96), None, mib(100), false),
        hm(mib(100), None, mib(100), true),
        hm(mib(100), None, mib(100), true),
    ];
    assert_eq!(hop_memory_gate(&web, true), Some((true, 0)));
    let grows = [
        hm(mib(64), None, mib(96), false),
        hm(mib(96), None, mib(100), true),
    ];
    assert_eq!(hop_memory_gate(&grows, true), Some((false, 4 << 20)));
    // Not judged: no hops, a missing sample, or on the web no repeat visit.
    assert_eq!(hop_memory_gate(&[], false), None);
    assert_eq!(
        hop_memory_gate(&[hm(None, mib(1), mib(1), false)], false),
        None
    );
    assert_eq!(
        hop_memory_gate(&[hm(mib(64), None, mib(96), false)], true),
        None
    );
    assert_eq!(
        hop_memory_gate(
            &[
                hm(mib(64), None, mib(96), false),
                hm(mib(96), None, None, true)
            ],
            true
        ),
        None
    );
}

/// Journey bench run 2 of Task 12 (2026-11-26), cycle 1 (the Andes), flying before hop 1: the
/// process footprint in MiB, one sample every 120 frames (about a second). macOS returned about
/// 270 MiB in two steps while the fly cruised, eight seconds before the hop, and the hop then
/// peaked at 1,106.3 MiB, below the flight's 1,299.2.
const TRACE_BEFORE_HOP_1_MIB: [f64; 29] = [
    1296.9, 1297.1, 1297.8, 1298.4, 1298.4, 1298.4, 1298.4, 1298.8, 1298.8, 1299.2, 1299.1, 1299.1,
    1230.6, 1231.4, 1231.5, 1232.7, 1233.0, 1233.3, 1233.3, 1232.8, 1233.2, 1232.0, 1027.8, 1028.4,
    1029.2, 1029.2, 1029.5, 1028.0, 1028.0,
];
const TRACE_HOP_1_PEAK_MIB: f64 = 1106.3;

fn trace_bytes(mib: f64) -> u64 {
    (mib * (1u64 << 20) as f64).round() as u64
}

/// The owner's ruling (2026-11-27, "Fix the hop-memory baseline"): natively a hop is judged
/// against the leg's flight, the highest footprint flown since the region was entered or the
/// last hop ended, not the single last flying sample, which can sit in a reclaim trough.
#[test]
fn a_reclaim_trough_before_a_hop_is_not_counted_as_the_hops_growth() {
    let mut leg = FlightLeg::default();
    assert_eq!((leg.peak(), leg.last()), (None, None), "nothing flown yet");
    leg.observe(None);
    assert_eq!(
        leg.peak(),
        None,
        "a frame with no memory reading adds nothing"
    );
    for m in TRACE_BEFORE_HOP_1_MIB {
        leg.observe(Some(trace_bytes(m)));
    }
    assert_eq!(leg.peak(), Some(trace_bytes(1299.2)));
    assert_eq!(leg.last(), Some(trace_bytes(1028.0)));
    let peak = Some(trace_bytes(TRACE_HOP_1_PEAK_MIB));
    // The old baseline, the last flying sample: +78.3 MiB, a FAIL the swap didn't cause.
    let old = hop_memory_gate(&[hm(leg.last(), peak, None, false)], false).unwrap();
    assert!(
        !old.0,
        "the old rule flags the trough: {}",
        signed_mib(old.1)
    );
    // The new one: the hop stayed 192.9 MiB under the flight's level.
    let new = hop_memory_gate(&[hm(leg.peak(), peak, None, false)], false).unwrap();
    assert!(new.0, "{}", signed_mib(new.1));
    assert_eq!(
        new.1,
        trace_bytes(TRACE_HOP_1_PEAK_MIB) as i64 - trace_bytes(1299.2) as i64
    );
}

#[test]
fn a_hop_that_grows_past_the_flights_level_still_fails() {
    let mut leg = FlightLeg::default();
    for m in TRACE_BEFORE_HOP_1_MIB {
        leg.observe(Some(trace_bytes(m)));
    }
    let top = leg.peak().unwrap();
    let judge =
        |over: u64| hop_memory_gate(&[hm(leg.peak(), Some(top + over), None, false)], false);
    assert_eq!(
        judge(64 << 20),
        Some((true, 64 << 20)),
        "exactly +64 MiB over the flight"
    );
    assert_eq!(
        judge(65 << 20),
        Some((false, 65 << 20)),
        "+65 MiB over the flight's highest"
    );
}

/// The bench feeds the leg: the baseline is the leg's highest flying sample, the last flying
/// sample is kept (and reported) as `last_flying`, and the next leg starts after the hop.
#[test]
fn the_bench_judges_each_hop_against_its_own_legs_flight() {
    let mut bench = JourneyBench::new(JourneyBenchConfig::new(60, false));
    bench.stage = Stage::Region {
        cycle: 0,
        hops: 0,
        since: 0.0,
        cruising: true,
        steps: 0,
        step_to: None,
    };
    let hop = |swapped: bool| NavPhase::Hopping {
        centre: RenderDir(DVec3::X),
        edge: HopEdge { axis: 0, side: 1.0 },
        lift_from_agl_m: 19_800.0,
        swapped,
        elapsed_s: 0.0,
        lift: 1.0,
        failed: false,
        turned_back: false,
    };
    let mut frames: Vec<(NavPhase, f64)> = TRACE_BEFORE_HOP_1_MIB
        .iter()
        .map(|&m| (NavPhase::Flying, m))
        .collect();
    frames.extend([
        (hop(false), 1050.0),
        (hop(true), TRACE_HOP_1_PEAK_MIB),
        (NavPhase::Flying, 1061.0),
        (NavPhase::Flying, 1060.8),
        (hop(false), 1061.0),
        (hop(true), 1106.3),
        (NavPhase::Flying, 1062.0),
    ]);
    let mut before = NavPhase::Flying;
    for (i, (phase, m)) in frames.into_iter().enumerate() {
        // The script counts a hop once it is back flying (its stage, which this test plays).
        if before != NavPhase::Flying
            && phase == NavPhase::Flying
            && let Stage::Region { hops, .. } = &mut bench.stage
        {
            *hops += 1;
        }
        let frame = Frame {
            before,
            phase,
            density: 0.0,
            frame_ms: 16.0,
            now: i as f64,
            swapped: is_swap(&before, &phase),
            height_m: 19_800.0,
            memory: Some(trace_bytes(m)),
            noise: 0.0,
            scale: 1.0,
        };
        record_frame(&mut bench, 0, frame, None);
        before = phase;
    }
    let hops = bench.hops();
    assert_eq!(hops.len(), 2, "{hops:?}");
    assert_eq!(
        hops[0].baseline,
        Some(trace_bytes(1299.2)),
        "hop 1: the leg's highest"
    );
    assert_eq!(
        hops[0].last_flying,
        Some(trace_bytes(1028.0)),
        "kept for the log"
    );
    assert_eq!(
        hops[1].baseline,
        Some(trace_bytes(1061.0)),
        "hop 2: its own leg only"
    );
    assert_eq!(hops[1].last_flying, Some(trace_bytes(1060.8)));
    assert_eq!(
        failed_journey_gate(&bench, false),
        None,
        "no hop raised memory over flight"
    );
    // The web keeps M3's growth rule on the last flying sample (its linear memory never shrinks).
    assert_eq!(
        hops[0].memory(true, false).baseline,
        Some(trace_bytes(1028.0))
    );
    assert_eq!(
        hops[0].memory(false, false).baseline,
        Some(trace_bytes(1299.2))
    );
}

#[test]
fn web_hop_memory_on_the_route_set_lets_each_new_route_grow() {
    // The route set flies the Andes, Pangaea, the Grand Canyon, Mt Fuji (its second hop at the
    // cube corner, where the lattice is 35 MiB against the Andes' 14-16), the Indus, then the
    // Andes again. wasm linear memory never shrinks, so a larger region raises it for good:
    // growth is a leak only on a repeat visit, the second Andes journey.
    let config = JourneyBenchConfig::new(60, true);
    assert_eq!(config.journeys, [0, 1, 2, 3, 4, 0]);
    let repeats: Vec<bool> = (0..6).map(|c| config.is_repeat(c)).collect();
    assert_eq!(repeats, [false, false, false, false, false, true]);
    let mib = |m: u64| Some(m << 20);
    // (journey, linear memory before and after each of its two hops), MiB.
    let run = |andes_again: u64| {
        let growth: [(u32, [(u64, u64); 2]); 6] = [
            (0, [(300, 340), (340, 344)]),
            (1, [(344, 344), (344, 344)]),
            (2, [(344, 352), (352, 356)]),
            // Fuji over the coast, then the corner's larger lattice.
            (3, [(380, 400), (400, 410)]),
            (4, [(410, 410), (410, 410)]),
            (5, [(410, 410), (410, andes_again)]),
        ];
        growth
            .iter()
            .flat_map(|&(c, hops)| hops.map(|(b, e)| hm(mib(b), None, mib(e), config.is_repeat(c))))
            .collect::<Vec<_>>()
    };
    assert_eq!(hop_memory_gate(&run(410), true), Some((true, 0)));
    assert_eq!(hop_memory_gate(&run(412), true), Some((false, 2 << 20)));
    // A single route repeats from its second journey.
    let single = JourneyBenchConfig::single(60, true, ALPS_ROUTE);
    let repeats: Vec<bool> = (0..3).map(|c| single.is_repeat(c)).collect();
    assert_eq!(repeats, [false, true, true]);
}

#[test]
fn web_memory_cycles_compare_a_repeat_with_the_memory_before_it() {
    let config = JourneyBenchConfig::new(60, true);
    let mib = |m: u64| Some(m << 20);
    // On the globe after each journey. Natively each route against its own first visit: the
    // Andes 500 then 520 (+4%).
    let native = [mib(500), mib(480), mib(510), mib(560), mib(540), mib(520)];
    let judged = config.memory_cycle_verdicts(&native, false);
    assert_eq!(judged.len(), 1, "{judged:?}");
    let (route, visits, (ok, increase)) = judged[0];
    assert_eq!((route, visits, ok), (0, 2, true));
    assert!((increase - 0.04).abs() < 1e-9, "{increase}");
    // On the web memory only grows: after Fuji's corner the second Andes visit reads 560 MiB,
    // +12% of the first visit's 500, over the 10% tolerance though the Andes added nothing.
    // Like with like is the memory just before the repeat (after Fuji): flat.
    let web = [mib(500), mib(500), mib(510), mib(560), mib(560), mib(560)];
    let natively_read = config.memory_cycle_verdicts(&web, false);
    assert!(!natively_read[0].2.0, "{natively_read:?}");
    let judged = config.memory_cycle_verdicts(&web, true);
    assert_eq!(judged.len(), 1, "{judged:?}");
    assert_eq!(judged[0], (0, 2, (true, 0.0)));
    // The repeat itself growing past the tolerance fails.
    let leaks = [mib(500), mib(500), mib(510), mib(560), mib(560), mib(620)];
    let judged = config.memory_cycle_verdicts(&leaks, true);
    assert!(!judged[0].2.0, "{judged:?}");
    assert!((judged[0].2.1 - 60.0 / 560.0).abs() < 1e-9, "{judged:?}");
    // One route: each repeat's own growth adds up, against the memory before the first repeat.
    let single = JourneyBenchConfig::single(60, true, ALPS_ROUTE);
    let judged = single.memory_cycle_verdicts(&[mib(400), mib(420), mib(430)], true);
    assert_eq!(judged.len(), 1);
    assert!((judged[0].2.1 - 30.0 / 400.0).abs() < 1e-9, "{judged:?}");
    // A sample missing: not judged.
    assert!(
        single
            .memory_cycle_verdicts(&[mib(400), None, mib(430)], true)
            .is_empty()
    );
}

#[test]
fn a_retried_hop_scores_only_the_promoted_destination() {
    let mut bench = JourneyBench::new(JourneyBenchConfig::new(60, false));
    bench.stage = Stage::Region {
        cycle: 0,
        hops: 0,
        since: 0.0,
        cruising: true,
        steps: 0,
        step_to: None,
    };
    let hop = |lift: f32, swapped: bool| NavPhase::Hopping {
        centre: RenderDir(DVec3::X),
        edge: HopEdge { axis: 0, side: 1.0 },
        lift_from_agl_m: 19_800.0,
        swapped,
        elapsed_s: 0.0,
        lift,
        failed: false,
        turned_back: false,
    };
    // Preloads, turns back before the lift, preloads again, lifts, swaps, returns.
    let frames = [
        (NavPhase::Flying, 0.0, 19_800.0),
        (hop(0.0, false), 0.0, 19_800.0),
        (NavPhase::Flying, 0.0, 19_800.0),
        (hop(0.0, false), 0.0, 19_800.0),
        (hop(0.5, false), 0.8, 40_000.0),
        (hop(1.0, false), 1.0, 60_000.0),
        (hop(1.0, true), 1.0, 60_000.0),
        (hop(1.0, true), 0.6, 30_000.0),
        (NavPhase::Flying, 0.0, 19_900.0),
    ];
    let (grid, frame) = shaped_grid(|_, _| 100.0);
    let destination = ActiveRegion {
        grid: grid.into(),
        frame,
    };
    assert_ne!(destination.frame.center, RenderDir(DVec3::X));
    let mut before = NavPhase::Flying;
    for (i, (phase, density, height_m)) in frames.into_iter().enumerate() {
        let frame = Frame {
            before,
            phase,
            density,
            frame_ms: 16.0,
            now: i as f64 / 60.0,
            swapped: is_swap(&before, &phase),
            height_m,
            memory: None,
            noise: 0.0,
            scale: 1.0,
        };
        record_frame(&mut bench, 0, frame, Some(&destination));
        if i == 2 {
            assert_eq!(bench.hops()[0].land_share, None);
            assert_eq!(bench.hops()[0].centre, None);
        }
        before = phase;
    }
    // One hop, numbered as its hold is, with the lift it made.
    let hops = bench.hops();
    assert_eq!(hops.len(), 1, "{hops:?}");
    assert_eq!(hops[0].centre, Some(destination.frame.center));
    assert_eq!(hops[0].land_share, Some(1.0));
    assert_eq!((hops[0].cycle, hops[0].hop), (0, 1));
    assert_eq!(hops[0].from_agl_m, Some(19_800.0));
    assert_eq!(hops[0].peak_height_m, Some(60_000.0));
    let holds: Vec<Transition> = bench.holds.iter().map(|h| h.transition).collect();
    assert_eq!(holds, [Transition::Hop(1)]);
}

/// How far from a route's start the scripted globe flight dives (degrees): a corner or site 250
/// km away needs the dive within a fraction of the inner field's 150 km half-width.
const DIVE_ACCURACY_DEG: f64 = 0.5;

/// The neighbours of a route flown straight out from its start: hop `n`'s frame and centre.
fn hops_of(route: &JourneyRoute, n: u32) -> Vec<(RegionFrame, RenderDir)> {
    use timefly_core::flight::hop::{Crossing, MadeRegions, neighbour_centre};

    let mut frame = RegionFrame {
        center: RenderDir(dir(route.region.arg.lat_deg, route.region.arg.lon_deg)),
    };
    let heading = Vec2::new(-route.yaw.sin(), -route.yaw.cos());
    (0..n)
        .map(|_| {
            let crossing = Crossing::ahead(Vec2::ZERO, heading);
            let centre = neighbour_centre(&frame, crossing, &MadeRegions::default());
            frame = RegionFrame { center: centre };
            (frame, centre)
        })
        .collect()
}

#[test]
fn the_cube_corners_sit_at_35_degrees_and_odd_multiples_of_45() {
    for lat in [35.264_389_682_754_654, -35.264_389_682_754_654] {
        for lon in [45.0, 135.0, -45.0, -135.0] {
            assert!(corner_km(RenderDir(dir(lat, lon))) < 0.01, "{lat}, {lon}");
        }
    }
    // A face centre is as far from a corner as anything gets: acos(1 / √3) of arc.
    let far = (1.0 / 3f64.sqrt()).acos() * EARTH_RADIUS_M / 1000.0;
    for d in [DVec3::X, DVec3::NEG_Y, DVec3::Z] {
        assert!((corner_km(RenderDir(d)) - far).abs() < 1e-6);
    }
}

#[test]
fn the_routes_reach_what_they_are_chosen_for() {
    let config = JourneyBenchConfig::new(60, true);
    // Every route is flown; the Andes first and again last, so its memory compares with itself.
    let mut flown: Vec<usize> = config.journeys.clone();
    flown.sort_unstable();
    flown.dedup();
    assert_eq!(flown, (0..JOURNEY_ROUTES.len()).collect::<Vec<_>>());
    let last = config.journeys.len() as u32 - 1;
    assert_eq!(config.route(0).region.name, "Andes");
    assert_eq!(config.route(last).region, config.route(0).region);
    // The Andes route flies along the range, north: both hops stay near 70° W.
    for (_, centre) in hops_of(config.route(0), HOPS_PER_CYCLE) {
        let (_, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(centre));
        assert!((lon + 70.01).abs() < 0.05, "{lon}");
    }
    // A deep-time route; a coast and a cube corner, each on one hop.
    assert!(JOURNEY_ROUTES.iter().any(|r| r.region.arg.years >= 100.0e6));
    let all: Vec<(u32, Crossing)> = JOURNEY_ROUTES
        .iter()
        .flat_map(|r| r.crosses.iter().copied())
        .collect();
    assert!(all.iter().any(|&(_, c)| c == Crossing::Coast));
    assert!(all.iter().any(|&(_, c)| c == Crossing::Corner));
    // A corner hop centres its neighbour near a cube corner; every other hop's is far from one.
    for route in &JOURNEY_ROUTES {
        for (i, (_, centre)) in hops_of(route, HOPS_PER_CYCLE).into_iter().enumerate() {
            let hop = i as u32 + 1;
            let km = corner_km(centre);
            if route.crosses.contains(&(hop, Crossing::Corner)) {
                assert!(
                    km <= CORNER_REACH_KM - 30.0,
                    "{} hop {hop}: {km:.0} km",
                    route.region.name
                );
            } else {
                assert!(km > 300.0, "{} hop {hop}: {km:.0} km", route.region.name);
            }
        }
    }
    // A route with a site lands that hop on it: within 30 km of the neighbour's centre.
    let mut sites = Vec::new();
    for route in &JOURNEY_ROUTES {
        let Some(site) = route.site else { continue };
        let (frame, _) = hops_of(route, site.hop)[site.hop as usize - 1];
        let (x, z) = frame
            .dir_to_local(RenderDir(dir(site.lat_deg, site.lon_deg)))
            .unwrap();
        assert!(x.hypot(z) < 30_000.0, "{}: {x:.0}, {z:.0}", site.name);
        sites.push(site.name);
    }
    assert_eq!(sites, ["Grand Canyon", "Mt Fuji"]);
}

#[test]
fn journeys_are_named_and_their_memory_compared_by_route() {
    let config = JourneyBenchConfig::new(60, true);
    assert_eq!(config.tag(0), "cycle 1, Andes");
    assert_eq!(config.tag(5), "cycle 6, Andes");
    assert_eq!(config.tag(3), "cycle 4, Mt Fuji");
    assert_eq!(config.tag(4), "cycle 5, Indus");
    let samples = [10, 20, 30, 40, 50, 11];
    let grouped = config.by_route(&samples);
    assert_eq!(grouped[0], (0, vec![10, 11]));
    assert_eq!(grouped[3], (3, vec![40]));
    assert_eq!(grouped[4], (4, vec![50]));
    // One route: the old names and every cycle against the first.
    let single = JourneyBenchConfig::single(60, true, ALPS_ROUTE);
    assert_eq!(single.journeys, [0, 0, 0]);
    assert_eq!(single.tag(1), "cycle 2");
    assert_eq!(single.by_route(&[1, 2, 3]), vec![(0, vec![1, 2, 3])]);
    let chosen = JourneyBenchConfig::chosen(
        60,
        true,
        RegionArg {
            lat_deg: 1.0,
            lon_deg: 2.0,
            years: 0.0,
        },
    );
    assert_eq!(chosen.routes.len(), 1);
    assert_eq!(chosen.routes[0].yaw, EAST_YAW);
    assert_eq!(chosen.journeys.len(), JOURNEY_CYCLES as usize);
}

#[test]
fn route_checks_judge_the_hop_they_name() {
    let corner = RenderDir(dir(35.26, 135.0));
    let near = HopRecord {
        centre: Some(corner),
        land_share: Some(0.4),
        ..default()
    };
    assert!(crossing_check(Crossing::Corner, &near).0);
    assert!(crossing_check(Crossing::Coast, &near).0);
    let inland = HopRecord {
        centre: Some(RenderDir(dir(46.5, 10.0))),
        land_share: Some(1.0),
        ..default()
    };
    let (ok, text) = crossing_check(Crossing::Corner, &inland);
    assert!(!ok, "{text}");
    let (ok, text) = crossing_check(Crossing::Coast, &inland);
    assert!(!ok, "{text}");
    assert_eq!(
        text,
        "coast: land 100% of the neighbour's inner field (5-95%)"
    );
    assert!(!crossing_check(Crossing::Coast, &HopRecord::default()).0);
    assert!(!crossing_check(Crossing::Corner, &HopRecord::default()).0);
}

/// A grid whose inner field's heights follow `f(x, z)` in local metres.
fn shaped_grid(f: impl Fn(f64, f64) -> f32) -> (RegionGrid, RegionFrame) {
    use timefly_core::region::grid::{Field, RegionSpec};
    use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
    let field = |res: u32, size_m: f64| {
        let step = size_m / f64::from(res - 1);
        let elevation_m = (0..res)
            .flat_map(|r| (0..res).map(move |c| (c, r)))
            .map(|(c, r)| {
                f(
                    -size_m / 2.0 + f64::from(c) * step,
                    -size_m / 2.0 + f64::from(r) * step,
                )
            })
            .collect();
        Field::dry(res, size_m, elevation_m, vec![[0; 4]; (res * res) as usize])
    };
    let centre = RenderDir(dir(36.1, -112.1));
    let grid = RegionGrid {
        spec: RegionSpec {
            inner_res: 601,
            apron_res: 65,
            ..RegionSpec::new(centre, timefly_core::deep_time::YearsBp(0.0), 1)
        },
        inner: field(601, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: Vec::new(),
    };
    (grid, RegionFrame { center: centre })
}

#[test]
fn sites_read_a_canyon_and_a_peak_from_the_grid() {
    let canyon = Site {
        hop: 1,
        name: "Grand Canyon",
        lat_deg: 36.1,
        lon_deg: -112.1,
        kind: SiteKind::Canyon,
    };
    // A 1,000 m trench 8 km wide running east-west through the centre, on a 2,000 m plateau.
    let (grid, frame) = shaped_grid(|_, z| if z.abs() < 4_000.0 { 1_000.0 } else { 2_000.0 });
    let text = read_site(&canyon, &grid, &frame).unwrap();
    assert!(text.contains("floor 1000 m"), "{text}");
    let deep: f32 = text
        .rsplit(": ")
        .next()
        .and_then(|t| t.strip_suffix(" m deep"))
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("{text}"));
    assert!((deep - 1000.0).abs() <= 5.0, "{text}");
    assert!((land_share(&grid) - 1.0).abs() < 1e-6);
    // A cone 4,000 m high, 30 km across, in the sea.
    let peak = Site {
        kind: SiteKind::Peak,
        name: "Peak",
        ..canyon
    };
    let (grid, frame) = shaped_grid(|x, z| (4_000.0 - x.hypot(z) / 7.5) as f32);
    let text = read_site(&peak, &grid, &frame).unwrap();
    assert!(
        text.starts_with("4000 m at the site; the highest within 10 km 4000 m"),
        "{text}"
    );
    let share = land_share(&grid);
    assert!(share > 0.0 && share < 0.05, "{share}");
    // Outside the inner field: not read.
    let far = Site {
        lat_deg: 40.0,
        ..canyon
    };
    assert_eq!(read_site(&far, &grid, &frame), None);
}

/// A run's flight frames by journey: `(journey, frame ms)` runs of `n` frames.
fn flight_of(parts: &[(u32, f32, usize)]) -> (Vec<f32>, Vec<u32>) {
    let mut ms = Vec::new();
    let mut cycles = Vec::new();
    for &(cycle, frame, n) in parts {
        ms.extend(std::iter::repeat_n(frame, n));
        cycles.extend(std::iter::repeat_n(cycle, n));
    }
    (ms, cycles)
}

/// How the shell classifies frames requested `AutoNoVsync` on a 60 Hz display.
fn native_60hz(frames: &[f32]) -> Pacing {
    crate::bench::pacing(false, true, Some(60.0), frame_time_stats(frames).median_ms)
}

#[test]
fn flight_pacing_is_decided_once_per_run() {
    // An uncapped run (pooled median about 10 ms): the Andes and Fuji light, Pangaea heavy with
    // its median near the 16.67 ms interval. Pangaea must be judged by the run's uncapped rule
    // (p95 <= 16.67 ms, which it fails), not flip itself into the lenient display-paced rule.
    let config = JourneyBenchConfig::new(60, true);
    let (ms, cycles) = flight_of(&[
        (0, 9.0, 4_000),
        (1, 16.5, 1_500),
        (1, 18.0, 500),
        (2, 10.0, 3_000),
        (3, 8.0, 3_000),
        (4, 9.0, 4_000),
    ]);
    assert_eq!(native_60hz(&ms), Pacing::Uncapped);
    let verdicts = judge_flight_by_route(&config, &ms, &cycles, 60, native_60hz);
    let pangaea = &verdicts[1];
    assert_eq!(config.routes[pangaea.route].region.name, "Pangaea interior");
    assert_eq!(pangaea.pacing, Pacing::Uncapped, "pass {}", pangaea.pass);
    assert!(!pangaea.pass);
    for v in &verdicts {
        assert_eq!(v.pacing, Pacing::Uncapped);
    }
    assert!(verdicts.iter().enumerate().all(|(i, v)| i == 1 || v.pass));
    // A display-paced run judges every route by the paced rule.
    let (paced, cycles) = flight_of(&[(0, 16.67, 3_000), (1, 16.7, 2_000), (2, 16.6, 2_000)]);
    let config3 = JourneyBenchConfig {
        journeys: vec![0, 1, 2],
        ..JourneyBenchConfig::new(60, true)
    };
    let verdicts = judge_flight_by_route(&config3, &paced, &cycles, 60, native_60hz);
    assert!(
        verdicts[..3]
            .iter()
            .all(|v| v.pacing == Pacing::DisplayPaced && v.pass)
    );
}

#[test]
fn an_ungated_routes_flight_never_fails_the_run() {
    // Pangaea's flight is reported only (owner, 2026-11-25); every other route's gates.
    let gated: Vec<bool> = JOURNEY_ROUTES.iter().map(|r| r.flight_gated).collect();
    assert_eq!(gated, [true, false, true, true, true]);
    const { assert!(ALPS_ROUTE.flight_gated) };
    let verdict = |route, pass, gated| RouteFlight {
        route,
        frames: vec![10.0],
        pacing: Pacing::Uncapped,
        pass,
        gated,
    };
    // An ungated route's failure: the run passes.
    assert!(flight_by_route_passes(&[
        verdict(0, true, true),
        verdict(1, false, false),
        verdict(2, true, true),
    ]));
    // A gated route's failure: the run fails.
    assert!(!flight_by_route_passes(&[
        verdict(0, false, true),
        verdict(1, true, false),
    ]));
    // From the frames: a failing Pangaea is reported, the run still passes.
    let config = JourneyBenchConfig::new(60, true);
    let (ms, cycles) = flight_of(&[
        (0, 9.0, 4_000),
        (1, 18.0, 2_000),
        (2, 10.0, 3_000),
        (3, 8.0, 3_000),
        (4, 9.0, 4_000),
    ]);
    let verdicts = judge_flight_by_route(&config, &ms, &cycles, 60, native_60hz);
    assert!(!verdicts[1].pass && !verdicts[1].gated);
    assert!(flight_by_route_passes(&verdicts));
}

#[test]
fn the_gates_a_journey_decides_stop_the_run_once_failed() {
    let mib = |m: u64| Some(m << 20);
    let config = JourneyBenchConfig::single(60, true, ALPS_ROUTE);
    let fresh = || JourneyBench::new(config.clone());
    let none = |b: &JourneyBench, web| failed_journey_gate(b, web).is_none();

    // A hold over 3 s natively, once it has ended; the web only reports holds.
    let mut b = fresh();
    b.start_hold(Transition::Hop(1), 0);
    b.holds[0].clock.observe(10.0, 1.0);
    assert!(none(&b, false), "still in the hold");
    b.holds[0].clock.observe(13.5, 0.5);
    assert_eq!(
        failed_journey_gate(&b, false).as_deref(),
        Some("hold: hop 1 3500 ms (cycle 1) -> FAIL")
    );
    assert!(none(&b, true));
    let mut b = fresh();
    b.start_hold(Transition::Dive, 0);
    b.holds[0].clock.observe(10.0, 1.0);
    b.holds[0].clock.observe(12.0, 0.5);
    assert!(none(&b, false), "a hold within its gate");

    // A swap over 100 ms natively, once its window has closed.
    let swap = |worst_ms, frames_left| SwapRecord {
        transition: Transition::Climb,
        cycle: 0,
        worst_ms,
        frames_left,
    };
    let mut b = fresh();
    b.swaps.push(swap(150.0, 1));
    assert!(none(&b, false), "the window is still open");
    b.swaps[0].frames_left = 0;
    assert_eq!(
        failed_journey_gate(&b, false).as_deref(),
        Some("swap worst frame: climb 150.00 ms (cycle 1) -> FAIL")
    );
    assert!(none(&b, true), "reported only on the web");
    b.swaps[0].worst_ms = 99.0;
    assert!(none(&b, false));

    // A hop's memory, once the hop is over: natively its peak over the baseline.
    let hop = |baseline, peak, end, open| HopRecord {
        cycle: 0,
        hop: 1,
        baseline,
        last_flying: baseline,
        peak,
        end,
        open,
        ..default()
    };
    let mut b = fresh();
    b.hops.push(hop(mib(100), mib(170), mib(110), true));
    assert!(none(&b, false), "the hop is still open");
    b.hops[0].open = false;
    assert_eq!(
        failed_journey_gate(&b, false).as_deref(),
        Some("hop memory peak: hop 1 +70.0 MiB (cycle 1) -> FAIL")
    );
    b.hops[0].peak = mib(160);
    assert!(none(&b, false), "+60 MiB is within +64");
    b.hops[0].peak = None;
    assert!(none(&b, false), "no sample, no verdict");
    // On the web only a repeat visit's hop is judged, by its growth.
    let repeat = JourneyBenchConfig {
        journeys: vec![0, 0],
        ..config.clone()
    };
    let mut b = JourneyBench::new(repeat);
    b.hops.push(HopRecord {
        cycle: 1,
        ..hop(mib(100), mib(170), mib(101), false)
    });
    assert_eq!(
        failed_journey_gate(&b, true).as_deref(),
        Some("hop memory peak: hop 1 +1.0 MiB (cycle 2) -> FAIL")
    );
    b.hops[0].cycle = 0;
    assert!(none(&b, true), "a first visit may grow the memory");

    // A route check, once its hop is over and the region it left read.
    let corner = JourneyRoute {
        crosses: &[(1, Crossing::Corner)],
        ..ALPS_ROUTE
    };
    let mut b = JourneyBench::new(JourneyBenchConfig::single(60, true, corner));
    b.hops.push(HopRecord {
        centre: Some(RenderDir(dir(46.5, 12.0))),
        ..hop(None, None, None, false)
    });
    assert!(none(&b, false), "the region is not read yet");
    b.hops[0].land_share = Some(1.0);
    let gate = failed_journey_gate(&b, false).unwrap();
    assert!(
        gate.starts_with("route check: hop 1 (cycle 1): cube corner ") && gate.ends_with(" FAIL"),
        "{gate}"
    );
    assert_eq!(
        failed_journey_gate(&b, true),
        Some(gate),
        "gated on the web too"
    );
}

#[test]
fn headless_runs_judge_holds_by_their_own_limit_and_the_bench_keeps_3_s() {
    // Every bench configuration the game builds judges holds at the native 3 s.
    assert_eq!(HOLD_LIMIT_NATIVE_MS, 3_000.0);
    assert_eq!(
        JourneyBenchConfig::new(60, true).hold_limit_ms,
        HOLD_LIMIT_NATIVE_MS
    );
    let bench_config = JourneyBenchConfig::single(60, true, ALPS_ROUTE);
    assert_eq!(bench_config.hold_limit_ms, HOLD_LIMIT_NATIVE_MS);
    // The headless tests' limit is far above it, and still below a stage's timeout, so a hold
    // that never ends fails as a hold.
    let headless = bench_config.clone().headless();
    assert_eq!(headless.hold_limit_ms, HOLD_LIMIT_HEADLESS_MS);
    assert!(headless.wall_holds && !bench_config.wall_holds);
    const {
        assert!(HOLD_LIMIT_HEADLESS_MS >= 10.0 * HOLD_LIMIT_NATIVE_MS);
        assert!(HOLD_LIMIT_HEADLESS_MS < STAGE_TIMEOUT_SECS * 1_000.0);
    }
    assert_eq!(
        JourneyBenchConfig {
            hold_limit_ms: HOLD_LIMIT_NATIVE_MS,
            wall_holds: false,
            memory_cycle_floor_bytes: 0,
            ..headless.clone()
        },
        bench_config,
        "headless() changes the hold limit and clock and the memory cycles' floor only"
    );

    // A dive held 9 s while a slow region job ran.
    let held = |config: JourneyBenchConfig, secs: f64| {
        let mut b = JourneyBench::new(config);
        b.start_hold(Transition::Dive, 0);
        b.holds[0].clock.observe(10.0, 1.0);
        b.holds[0].clock.observe(10.0 + secs, 0.5);
        b
    };
    assert_eq!(
        failed_journey_gate(&held(bench_config.clone(), 9.0), false).as_deref(),
        Some("hold: dive 9000 ms (cycle 1) -> FAIL"),
        "the real bench stops at 3 s"
    );
    assert_eq!(
        failed_journey_gate(&held(bench_config, 3.5), false).as_deref(),
        Some("hold: dive 3500 ms (cycle 1) -> FAIL")
    );
    assert!(
        failed_journey_gate(&held(headless.clone(), 9.0), false).is_none(),
        "a slow job does not trip the headless gate"
    );
    let over = HOLD_LIMIT_HEADLESS_MS / 1_000.0 + 1.0;
    assert!(
        failed_journey_gate(&held(headless, over), false).is_some(),
        "the headless gate still holds"
    );

    // The summary line judges by the limit it is given.
    assert_eq!(
        hold_line(
            Transition::Dive,
            9_000.0,
            "cycle 1",
            false,
            HOLD_LIMIT_HEADLESS_MS
        ),
        (
            "hold: dive 9000 ms (cycle 1) -> PASS".to_string(),
            Some(true)
        )
    );
    assert_eq!(
        hold_line(
            Transition::Dive,
            9_000.0,
            "cycle 1",
            false,
            HOLD_LIMIT_NATIVE_MS
        ),
        (
            "hold: dive 9000 ms (cycle 1) -> FAIL".to_string(),
            Some(false)
        )
    );
}

#[test]
fn headless_memory_cycles_allow_an_absolute_floor_and_the_bench_keeps_10_percent() {
    let mib = |m: f64| Some((m * 1_048_576.0) as u64);
    let bench_config = JourneyBenchConfig::single(60, true, ALPS_ROUTE);
    assert_eq!(
        bench_config.memory_cycle_floor_bytes, 0,
        "the game's bench: 10% alone"
    );
    assert_eq!(
        JourneyBenchConfig::new(60, true).memory_cycle_floor_bytes,
        0
    );
    let headless = bench_config.clone().headless();
    assert_eq!(HEADLESS_MEMORY_CYCLE_FLOOR_MIB, 8);
    assert_eq!(
        headless.memory_cycle_floor_bytes,
        HEADLESS_MEMORY_CYCLE_FLOOR_MIB << 20
    );
    let verdict = |config: &JourneyBenchConfig, samples: &[Option<u64>], web| {
        let judged = config.memory_cycle_verdicts(samples, web);
        assert_eq!(judged.len(), 1, "{judged:?}");
        judged[0].2
    };

    // The flaky headless run: 29.4 -> 32.8 MiB, +3.4 MiB (+11.6%).
    let flaky = [mib(29.4), mib(32.8), mib(31.0)];
    let (ok, increase) = verdict(&bench_config, &flaky, false);
    assert!(
        !ok && increase > CYCLE_MEMORY_TOLERANCE,
        "the bench still fails it"
    );
    let (ok, same) = verdict(&headless, &flaky, false);
    assert!(ok, "within the headless floor");
    assert_eq!(same, increase, "the reported increase is unchanged");
    // Over both the floor and 10%: 29.4 -> 38.0 MiB (+8.6 MiB, +29%) fails headless too.
    assert!(!verdict(&headless, &[mib(29.4), mib(38.0)], false).0);
    // At a native footprint the floor changes nothing: 10% is the larger allowance.
    assert!(verdict(&headless, &[mib(1_000.0), mib(1_099.0)], false).0);
    assert!(!verdict(&headless, &[mib(1_000.0), mib(1_101.0)], false).0);
    // The web's rule, each repeat's own growth, gets the same allowance (one repeat, +3.4 MiB).
    assert!(!verdict(&bench_config, &flaky[..2], true).0);
    assert!(verdict(&headless, &flaky[..2], true).0);
    assert!(!verdict(&headless, &[mib(29.4), mib(38.0)], true).0);
}

#[test]
fn the_journey_report_carries_the_noise_header_and_flight_line() {
    use crate::args::NoiseMode;
    let mut bench = JourneyBench::new(JourneyBenchConfig::new(60, false));
    // Frames 1 and 2 are flight frames (the previous frame was clear): reductions 0.0, 1.0.
    for (cycle, noise) in [(0, 0.0), (0, 0.0), (0, 1.0)] {
        record_frame(
            &mut bench,
            cycle,
            Frame {
                before: NavPhase::Flying,
                phase: NavPhase::Flying,
                density: 0.0,
                frame_ms: 16.0,
                now: 0.0,
                swapped: false,
                height_m: 1000.0,
                memory: None,
                noise,
                scale: if noise > 0.0 { 0.75 } else { 1.0 },
            },
            None,
        );
    }
    assert_eq!(bench.flight_ms.len(), 2);
    assert_eq!(
        noise_flight_line(&bench.noise),
        "  noise simplification: on for 50% of flight frames, mean 0.50, 1 switches"
    );
    let mut header = vec!["system spans: off".to_string(), "x".to_string()];
    assert_eq!(
        scale_flight_line(&bench.scale),
        "  render scale over flight frames: min 0.75, median 0.75, max 1.00, 1 switches"
    );
    insert_settings_lines(
        &mut header,
        true,
        &NoiseQuality::new(NoiseMode::Simple),
        &RenderScale::new(Some(0.8)),
    );
    assert_eq!(
        header[1..4],
        [
            "dunes: on",
            "noise: simple (pinned)",
            "render scale: pinned at 0.80"
        ]
    );
}

#[test]
fn flight_intervals_belong_to_the_previous_clear_frame_and_route() {
    let mut bench = JourneyBench::new(JourneyBenchConfig::new(60, false));
    for (cycle, density, frame_ms) in [
        (0, 0.0, 1.0),
        (1, 1.0, 31.0),
        (1, 0.0, 90.0),
        (1, 0.0, 12.0),
    ] {
        record_frame(
            &mut bench,
            cycle,
            Frame {
                before: NavPhase::Flying,
                phase: NavPhase::Flying,
                density,
                frame_ms,
                now: 0.0,
                swapped: false,
                height_m: 1000.0,
                memory: None,
                noise: 0.0,
                scale: 1.0,
            },
            None,
        );
    }
    assert_eq!(bench.flight_ms, [31.0, 12.0]);
    assert_eq!(bench.flight_cycle, [0, 1]);
}

#[test]
fn delayed_clear_gpu_frames_keep_their_origin_cycle() {
    let mut app = App::new();
    let mut bench = JourneyBench::new(JourneyBenchConfig::new(60, false));
    bench.stage = Stage::Resting {
        cycle: 1,
        since: 0.0,
    };
    app.insert_resource(bench)
        .init_resource::<Time<Real>>()
        .init_resource::<GpuBenchmarkScope>()
        .add_message::<HydroPassFinished>()
        .add_message::<GpuFrameMeasured>()
        .add_message::<TimeChanged>()
        .init_resource::<crate::time::GlobeTime>()
        .add_systems(Update, measure_journey);
    for (frame, scope) in [GpuBenchmarkScope::Journey(0), GpuBenchmarkScope::Unmeasured]
        .into_iter()
        .enumerate()
    {
        app.world_mut().write_message(GpuFrameMeasured {
            frame: frame as u64,
            scope,
            ms: 6.0,
        });
    }
    app.update();
    let bench = app.world().resource::<JourneyBench>();
    assert_eq!(bench.gpu_ms, [6.0]);
    assert_eq!(bench.gpu_cycle, [0]);
    assert_eq!(
        *app.world().resource::<GpuBenchmarkScope>(),
        GpuBenchmarkScope::Journey(1)
    );
}

#[test]
fn the_driver_runs_before_the_region_job_and_navigation() {
    use crate::region::{ActiveRegion, RegionSystems};
    // A stand-in region system that writes the region, as the real job's insertion does. If the
    // driver (which reads `ActiveRegion`) were unordered against it, the two would conflict.
    fn insert_region(_region: Option<ResMut<ActiveRegion>>) {}
    let mut app = App::new();
    app.insert_resource(JourneyBench::new(JourneyBenchConfig::new(60, false)))
        .add_systems(Update, insert_region.in_set(RegionSystems));
    add_journey_driver(&mut app);
    let conflicts = app.world_mut().schedule_scope(Update, |world, schedule| {
        schedule.initialize(world).expect("builds");
        schedule.graph().conflicting_systems().0.len()
    });
    assert_eq!(conflicts, 0, "the driver is ordered against the region job");
}

#[test]
fn a_stage_with_no_script_overrides_stray_device_movement() {
    let mut app = App::new();
    app.init_resource::<FlightIntent>()
        .insert_resource(JourneyBench::new(JourneyBenchConfig::new(60, false)))
        .add_systems(Update, drive_journey_intent);
    // The leave frame: the script wants nothing, the devices pressed something.
    app.world_mut().resource_mut::<JourneyBench>().stage = Stage::Region {
        cycle: 0,
        hops: HOPS_PER_CYCLE,
        since: 0.0,
        cruising: true,
        steps: 0,
        step_to: None,
    };
    app.insert_resource(Navigation {
        phase: NavPhase::Flying,
        ..default()
    });
    app.world_mut().resource_mut::<FlightIntent>().movement = axes(FORWARD, 1.0);
    app.update();
    assert_eq!(
        app.world().resource::<FlightIntent>().movement,
        FlightAxes::default()
    );
}

fn banner_of(stage: Stage, passed: Option<bool>) -> (String, Option<String>) {
    let config = JourneyBenchConfig::new(60, false);
    journey_banner_lines(stage, &config.routes, &config.journeys, passed)
}

#[test]
fn the_banner_names_each_stage() {
    let region = |hops| Stage::Region {
        cycle: 0,
        hops,
        since: 0.0,
        cruising: true,
        steps: 0,
        step_to: None,
    };
    let headline = "Andes · journey 1 of 6".to_string();
    let with = |phase: &str| (headline.clone(), Some(phase.to_string()));
    let waiting = ("Waiting for the globe".to_string(), None);
    assert_eq!(banner_of(Stage::WaitingForGlobe, None), waiting);
    assert_eq!(banner_of(Stage::Settling { since: 0.0 }, None), waiting);
    assert_eq!(
        banner_of(
            Stage::Approach {
                cycle: 0,
                since: 0.0
            },
            None
        ),
        with("Globe flight")
    );
    assert_eq!(
        banner_of(
            Stage::Dive {
                cycle: 0,
                since: 0.0
            },
            None
        ),
        with("Dive")
    );
    assert_eq!(banner_of(region(0), None), with("Flying out"));
    assert_eq!(banner_of(region(1), None), with("Hop 1"));
    assert_eq!(banner_of(region(2), None), with("Hop 2"));
    // A route's time steps: the one in flight, then the last one done until the next.
    let stepping = |steps, step_to| Stage::Region {
        cycle: 0,
        hops: 2,
        since: 0.0,
        cruising: true,
        steps,
        step_to,
    };
    assert_eq!(
        banner_of(stepping(0, Some(YearsBp(3955.0))), None),
        with("Time step 1")
    );
    assert_eq!(banner_of(stepping(1, None), None), with("Time step 1"));
    assert_eq!(
        banner_of(stepping(1, Some(YearsBp(3645.0))), None),
        with("Time step 2")
    );
    assert_eq!(
        banner_of(
            Stage::Climb {
                cycle: 0,
                since: 0.0
            },
            None
        ),
        with("Climbing out")
    );
    assert_eq!(
        banner_of(
            Stage::Resting {
                cycle: 0,
                since: 0.0
            },
            None
        ),
        with("Back on the globe")
    );
    // The later journeys name their own route and number: Andes again is the sixth.
    let sixth = banner_of(
        Stage::Dive {
            cycle: 5,
            since: 0.0,
        },
        None,
    );
    assert_eq!(sixth.0, "Andes · journey 6 of 6");
    let second = banner_of(
        Stage::Dive {
            cycle: 1,
            since: 0.0,
        },
        None,
    );
    assert_eq!(second.0, "Pangaea interior · journey 2 of 6");
}

#[test]
fn the_finished_banner_says_the_result() {
    assert_eq!(
        banner_of(Stage::Done, Some(true)),
        ("Journey bench finished: PASS".to_string(), None)
    );
    assert_eq!(
        banner_of(Stage::Done, Some(false)),
        ("Journey bench finished: FAIL".to_string(), None)
    );
}

#[test]
fn an_early_stop_ends_on_fail() {
    // A failed hold stops the run at its first journey; the bench then finishes with the
    // verdict false, and the banner must say so rather than keep naming the journey.
    let config = JourneyBenchConfig::new(60, false);
    let mut bench = JourneyBench::new(config.clone());
    bench.start_hold(Transition::Hop(1), 0);
    bench.holds[0].clock.observe(10.0, 1.0);
    bench.holds[0].clock.observe(13.5, 0.5);
    let gate = failed_journey_gate(&bench, false).expect("the hold fails");
    bench.stopped = Some(EarlyStop { stops_run: 1, gate });
    bench.stage = Stage::Done;
    bench.passed = Some(false);
    assert_eq!(
        journey_banner_lines(bench.stage, &config.routes, &config.journeys, bench.passed),
        ("Journey bench finished: FAIL".to_string(), None)
    );
    // A finished run whose verdict was never written still does not read as a pass.
    assert_eq!(
        banner_of(Stage::Done, None).0,
        "Journey bench finished: FAIL"
    );
}

#[test]
fn the_journey_banner_shows_in_the_app() {
    use crate::bench::banner::{BenchBannerDetail, BenchBannerText};
    let mut app = App::new();
    // The plugin's own systems need the whole game; its banner systems need only the bench (the
    // integration test `journey_bench.rs` checks the banner on the plugin's real run).
    app.insert_resource(JourneyBench::new(JourneyBenchConfig::new(60, false)))
        .add_systems(Startup, spawn_journey_banner)
        .add_systems(Update, update_journey_banner);
    app.update();
    let headline = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<BenchBannerText>>()
            .single(world)
            .unwrap()
            .0
            .clone()
    };
    assert_eq!(headline(&mut app), "Waiting for the globe");
    {
        let mut bench = app.world_mut().resource_mut::<JourneyBench>();
        bench.stage = Stage::Done;
        bench.passed = Some(true);
    }
    app.update();
    assert_eq!(headline(&mut app), "Journey bench finished: PASS");
    let world = app.world_mut();
    let (text, node) = world
        .query_filtered::<(&Text, &Node), With<BenchBannerDetail>>()
        .single(world)
        .unwrap();
    assert_eq!((text.0.as_str(), node.display), ("", Display::None));
}
