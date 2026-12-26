use super::*;
use proptest::prelude::*;

const BUDGET: f32 = 1000.0 / 60.0;

/// A GPU-bound scene: `fixed + pixels × s²` ms at scale `s`.
#[derive(Copy, Clone, Debug)]
struct Scene {
    fixed: f32,
    pixels: f32,
}

impl Scene {
    fn ms(self, scale: f32) -> f32 {
        self.fixed + self.pixels * scale * scale
    }
}

/// The Amazon canopy at 2560 × 1440 on an Apple M4: about 23.5 ms at full scale.
const CANOPY: Scene = Scene {
    fixed: 5.3,
    pixels: 18.2,
};

/// A tiny deterministic generator for noise and frame steps.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in `[-1, 1]`.
    fn signed(&mut self) -> f32 {
        2.0 * self.next() - 1.0
    }
}

/// A change and the time it happened at (s from the run's start).
type Changes = Vec<(f32, ScaleChange)>;

/// Runs `secs` of frames of `dt` (from `step(rng)`), each loaded by `load(scale, rng)`.
fn run(
    c: &mut RenderScaleController,
    start: f32,
    secs: f32,
    may_drop: bool,
    rng: &mut Rng,
    mut dt: impl FnMut(&mut Rng) -> f32,
    mut load: impl FnMut(f32, &mut Rng) -> Option<FrameLoad>,
) -> Changes {
    let mut t = 0.0;
    let mut changes = Vec::new();
    while t < secs {
        let step = dt(rng);
        let frame = load(c.scale(), rng);
        t += step;
        if let Some(change) = c.advance(ScaleInput {
            dt_s: step,
            load: frame,
            budget_ms: BUDGET,
            may_drop,
        }) {
            changes.push((start + t, change));
        }
    }
    changes
}

fn gpu(ms: f32) -> Option<FrameLoad> {
    Some(FrameLoad::gpu(ms))
}

fn fixed_dt(dt: f32) -> impl FnMut(&mut Rng) -> f32 {
    move |_| dt
}

/// A frame of `real` ms as a display of `display` ms paces it: the next whole interval.
fn vsync(real: f32, display: f32) -> f32 {
    (real / display).ceil().max(1.0) * display
}

#[test]
fn sustained_over_budget_drops_the_scale_until_the_scene_fits() {
    let mut c = RenderScaleController::dynamic();
    let mut rng = Rng(7);
    let changes = run(
        &mut c,
        0.0,
        30.0,
        true,
        &mut rng,
        fixed_dt(1.0 / 45.0),
        |s, _| gpu(CANOPY.ms(s)),
    );
    let s = c.scale();
    assert!((0.7..=0.8).contains(&s), "settled at {s}: {changes:?}");
    assert!(CANOPY.ms(s) <= BUDGET, "{s}");
    assert!(changes.iter().all(|(_, c)| c.to < c.from), "{changes:?}");
    // Settled within the first 10 s, and nothing since.
    assert!(changes.iter().all(|(t, _)| *t < 10.0), "{changes:?}");
}

/// A drop lands at the step at or above its aim, never past it: 1.26 × the budget aims at
/// `√(0.85 / 1.26)` = 0.821, so 0.85, not 0.80.
#[test]
fn a_drop_never_goes_past_its_aim() {
    let mut c = RenderScaleController::dynamic();
    let changes = run(
        &mut c,
        0.0,
        2.0,
        true,
        &mut Rng(2),
        fixed_dt(1.0 / 60.0),
        |_, _| gpu(1.26 * BUDGET),
    );
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0].1.to, 0.85, "{changes:?}");
}

/// A load over the budget in three windows of four (never 1.5 s in a row) still drops.
#[test]
fn a_load_over_budget_in_most_windows_drops() {
    let mut c = RenderScaleController::dynamic();
    let frame = std::cell::Cell::new(0u32);
    let changes = run(
        &mut c,
        0.0,
        10.0,
        true,
        &mut Rng(4),
        |_| {
            frame.set(frame.get() + 1);
            0.25 / 15.0
        },
        |_, _| {
            // Fifteen frames a window; every fourth window is under the budget.
            let window = (frame.get() / 15) % 4;
            gpu(if window == 3 { 0.95 } else { 1.05 } * BUDGET)
        },
    );
    assert!(!changes.is_empty() && changes[0].1.to < 1.0, "{changes:?}");
}

/// A load just under the budget, with window-to-window noise that puts a few windows over it,
/// never drops.
#[test]
fn a_load_mostly_under_budget_never_drops() {
    let mut c = RenderScaleController::dynamic();
    let changes = run(
        &mut c,
        0.0,
        300.0,
        true,
        &mut Rng(8),
        fixed_dt(1.0 / 60.0),
        // ±20 % a frame: about one window in seven is over the budget.
        |_, r| gpu(0.97 * BUDGET * (1.0 + 0.2 * r.signed())),
    );
    assert!(changes.is_empty(), "{changes:?}");
}

#[test]
fn the_scale_waits_while_the_ladder_forbids_a_drop() {
    let mut c = RenderScaleController::dynamic();
    let changes = run(
        &mut c,
        0.0,
        20.0,
        false,
        &mut Rng(3),
        fixed_dt(1.0 / 45.0),
        |s, _| gpu(CANOPY.ms(s)),
    );
    assert!(changes.is_empty(), "{changes:?}");
    assert_eq!(c.scale(), 1.0);
    assert!(c.at_top());
}

/// A 2 s hitch, wherever it falls in a load window, never drops the scale.
#[test]
fn one_hitch_never_drops_the_scale() {
    for hitch in 300..320 {
        let mut c = RenderScaleController::dynamic();
        let frame = std::cell::Cell::new(0);
        let changes = run(
            &mut c,
            0.0,
            20.0,
            true,
            &mut Rng(5),
            |_| {
                frame.set(frame.get() + 1);
                if frame.get() == hitch {
                    2.0
                } else {
                    1.0 / 60.0
                }
            },
            |_, _| {
                gpu(if frame.get() == hitch {
                    2000.0
                } else {
                    0.8 * BUDGET
                })
            },
        );
        assert!(changes.is_empty(), "hitch at frame {hitch}: {changes:?}");
    }
}

#[test]
fn a_pin_holds_under_any_load_and_survives_a_reset() {
    let mut c = RenderScaleController::pinned(0.75);
    for ms in [40.0, 2.0, 40.0] {
        let changes = run(
            &mut c,
            0.0,
            20.0,
            true,
            &mut Rng(1),
            fixed_dt(1.0 / 60.0),
            |_, _| gpu(ms),
        );
        assert!(changes.is_empty(), "{ms}");
        assert_eq!(c.scale(), 0.75);
    }
    c.reset();
    assert_eq!((c.scale(), c.pin()), (0.75, Some(0.75)));
    assert!(c.at_top(), "a pinned scale is not part of the ladder");
    assert_eq!(
        RenderScaleController::pinned(0.1).scale(),
        RENDER_SCALE_PIN_MIN
    );
    assert_eq!(RenderScaleController::pinned(2.0).scale(), 1.0);
    assert_eq!(RenderScaleController::pinned(f32::NAN).scale(), 1.0);
}

#[test]
fn a_reset_returns_a_dynamic_scale_to_full() {
    let mut c = RenderScaleController::dynamic();
    run(
        &mut c,
        0.0,
        20.0,
        true,
        &mut Rng(9),
        fixed_dt(1.0 / 45.0),
        |s, _| gpu(CANOPY.ms(s)),
    );
    assert!(c.scale() < 1.0);
    c.reset();
    assert_eq!(c.scale(), 1.0);
    assert!(c.at_top());
}

/// Display-paced frame time (no GPU timer): at or under the budget every frame reads the
/// display's interval, so headroom is invisible and the controller probes.
#[test]
fn a_paced_frame_time_recovers_by_probing_and_backs_off_when_probes_fail() {
    let paced = |ms: f32| Some(FrameLoad::paced(ms.max(BUDGET), 1000.0 / 60.0));
    let mut c = RenderScaleController::dynamic();
    let mut rng = Rng(11);
    let dt = |_: &mut Rng| BUDGET / 1000.0;
    // Heavy: drops.
    let down = run(&mut c, 0.0, 15.0, true, &mut rng, dt, |s, _| {
        paced(CANOPY.ms(s))
    });
    assert!(c.scale() < 1.0 && !down.is_empty());
    // Fits under 1.0 (paced at the budget) but not at 1.0: each probe to 1.0 fails, and the
    // probes come further apart.
    let mut changes = run(&mut c, 15.0, 300.0, true, &mut rng, dt, |s, _| {
        paced(if s < 1.0 { BUDGET } else { 1.3 * BUDGET })
    });
    let probes: Vec<f32> = changes
        .iter()
        .filter(|(_, c)| c.probe && c.to == 1.0)
        .map(|(t, _)| *t)
        .collect();
    assert!(probes.len() >= 3, "{changes:?}");
    let gaps: Vec<f32> = probes.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        gaps.windows(2).all(|g| g[1] >= g[0] - 0.5),
        "probes must not come closer together: {gaps:?}"
    );
    assert!(
        gaps.last().unwrap() >= &(2.0 * gaps[0]),
        "failed probes back off: {gaps:?}"
    );
    assert!(gaps.last().unwrap() <= &(PROBE_MAX_SECS + 5.0), "{gaps:?}");
    // The load goes: probes climb back to 1.0 and it stays there.
    changes.clear();
    let up = run(&mut c, 315.0, 200.0, true, &mut rng, dt, |_, _| {
        paced(BUDGET)
    });
    assert_eq!(c.scale(), 1.0, "{up:?}");
    assert!(up.iter().all(|(_, c)| c.to > c.from), "{up:?}");
}

/// Final review Minor 1 (ledger L389): a paced window is judged against the slower of the budget
/// and the display. A 50 Hz display at the 60 fps budget reads 20 ms at its own pace however
/// light the scene: that is not over budget (it ratcheted the scale to 0.5), while a frame that
/// waits two intervals is. A display at or faster than the budget keeps the budget's threshold.
#[test]
fn a_paced_window_is_judged_against_the_slower_of_budget_and_display() {
    let window = |mean_ms: f32, display_ms: Option<f32>| WindowLoad {
        mean_ms,
        secs: LOAD_WINDOW_SECS,
        display_ms,
        gpu_only: display_ms.is_none(),
        capped_share: 0.0,
    };
    for (mean, display, want) in [
        (20.0, Some(20.0), false),
        (DROP_ABOVE_PACED * 20.0 + 0.01, Some(20.0), true),
        (40.0, Some(20.0), true),
        (BUDGET, Some(BUDGET), false),
        (DROP_ABOVE_PACED * BUDGET + 0.01, Some(BUDGET), true),
        // A faster display: the budget decides.
        (DROP_ABOVE_PACED * BUDGET + 0.01, Some(1000.0 / 120.0), true),
        // Unpaced: the display does not enter.
        (BUDGET + 0.01, None, true),
    ] {
        assert_eq!(
            over_budget(&window(mean, display), BUDGET),
            want,
            "{mean} ms on {display:?}"
        );
    }

    // At its own pace the 50 Hz display keeps 1.0 for a minute.
    let display = 20.0;
    let mut c = RenderScaleController::dynamic();
    let mut rng = Rng(5);
    let dt = fixed_dt(display / 1000.0);
    let held = run(&mut c, 0.0, 60.0, true, &mut rng, dt, |_, _| {
        Some(FrameLoad::paced(display, display))
    });
    assert!(held.is_empty(), "{held:?}");
    assert_eq!(c.scale(), 1.0);
    // Two intervals a frame: it drops.
    let dt = fixed_dt(2.0 * display / 1000.0);
    let down = run(&mut c, 60.0, 5.0, true, &mut rng, dt, |_, _| {
        Some(FrameLoad::paced(2.0 * display, display))
    });
    assert!(c.scale() < 1.0, "{down:?}");
}

/// The web's 30 fps budget on a 60 Hz display: paced frames read 16.7 ms, well under the
/// budget, so the ordinary raise works without probing.
#[test]
fn a_paced_frame_time_under_a_slower_budget_raises_without_probing() {
    let budget = 1000.0 / 30.0;
    let mut c = RenderScaleController::dynamic();
    let mut changes = Vec::new();
    let mut heavy = true;
    for frame in 0..(60 * 60) {
        if frame == 60 * 20 {
            heavy = false;
            assert!(
                changes.iter().any(|c: &ScaleChange| c.to < c.from),
                "{changes:?}"
            );
            assert!(c.scale() < 1.0);
            changes.clear();
        }
        let s = c.scale();
        let ms = if heavy {
            2.0 * CANOPY.ms(s)
        } else {
            1000.0 / 60.0
        };
        if let Some(change) = c.advance(ScaleInput {
            dt_s: ms.max(1000.0 / 60.0) / 1000.0,
            load: Some(FrameLoad::paced(ms.max(1000.0 / 60.0), 1000.0 / 60.0)),
            budget_ms: budget,
            may_drop: true,
        }) {
            changes.push(change);
        }
    }
    // Back to 1.0 by measured raises, one step each.
    assert_eq!(c.scale(), 1.0, "{changes:?}");
    assert!(
        changes.iter().all(|c| !c.probe && c.to > c.from),
        "{changes:?}"
    );
}

/// A frame time paced by a display at the budget: a load just over the budget reads two
/// intervals, so the reading says nothing of how far over it is. A drop on it takes one step.
#[test]
fn a_paced_drop_takes_one_step() {
    let mut c = RenderScaleController::dynamic();
    let changes = run(
        &mut c,
        0.0,
        2.5,
        true,
        &mut Rng(3),
        |_| 2.0 * BUDGET / 1000.0,
        |_, _| Some(FrameLoad::paced(vsync(17.5, BUDGET), BUDGET)),
    );
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0].1.to, 0.95, "{changes:?}");
}

/// An uncapped frame time (GPU and CPU together) and GPU readings at the sample cap (a stall,
/// not pixels) are not evidence for an aimed drop either: one step each.
#[test]
fn a_frame_time_or_capped_drop_takes_one_step() {
    for (name, load) in [
        ("frame time", FrameLoad::frame(1.5 * BUDGET)),
        ("capped GPU", FrameLoad::gpu(3.0 * BUDGET)),
    ] {
        let mut c = RenderScaleController::dynamic();
        let changes = run(
            &mut c,
            0.0,
            2.0,
            true,
            &mut Rng(3),
            fixed_dt(1.0 / 60.0),
            |_, _| Some(load),
        );
        assert_eq!(changes.len(), 1, "{name}: {changes:?}");
        assert_eq!(changes[0].1.to, 0.95, "{name}: {changes:?}");
    }
    // The control: the same load read by the GPU timer is aim-sized.
    let mut c = RenderScaleController::dynamic();
    let changes = run(
        &mut c,
        0.0,
        2.0,
        true,
        &mut Rng(3),
        fixed_dt(1.0 / 60.0),
        |_, _| gpu(1.5 * BUDGET),
    );
    assert_eq!(changes[0].1.to, 0.8, "{changes:?}");
}

/// The display at the budget, a scene that fits at 0.95 but at 1.0 is over budget about half
/// the time (16 and 18 ms, alternating every 0.75 s, so the leaky score passes 1.5 s only after
/// about 3.75 s, later than the old 3 s grace): a probe to 1.0 is not held until a full wait of
/// quiet passes, so the leaky score's later drop is a failed probe (one step back, a longer
/// wait), never an aimed drop: no sawtooth.
#[test]
fn a_probe_is_pending_until_a_full_wait_of_quiet() {
    let mut c = RenderScaleController::dynamic();
    let t = std::cell::Cell::new(0.0f32);
    let changes = run(
        &mut c,
        0.0,
        400.0,
        true,
        &mut Rng(6),
        |_| BUDGET / 1000.0,
        |s, _| {
            let real = if s < 1.0 {
                14.0
            } else if ((t.get() / 0.75) as u32).is_multiple_of(2) {
                16.0
            } else {
                18.0
            };
            let ms = vsync(real, BUDGET);
            t.set(t.get() + ms / 1000.0);
            Some(FrameLoad::paced(ms, BUDGET))
        },
    );
    let late: Vec<_> = changes.iter().filter(|(at, _)| *at > 60.0).collect();
    assert!(!late.is_empty(), "it keeps probing: {changes:?}");
    for (_, change) in &late {
        assert!(
            (change.to - change.from).abs() < RENDER_SCALE_STEP + 1e-4,
            "one step at a time after the settle: {changes:?}"
        );
        assert!(
            change.to >= 0.95 - 1e-4,
            "no sawtooth below 0.95: {changes:?}"
        );
    }
    let probes: Vec<f32> = changes
        .iter()
        .filter(|(_, c)| c.probe)
        .map(|(at, _)| *at)
        .collect();
    let gaps: Vec<f32> = probes.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        gaps.last().is_some_and(|g| *g >= 2.0 * gaps[0]),
        "failed probes back off: {gaps:?}"
    );
}

proptest! {
    /// Every change is whole steps within `[RENDER_SCALE_MIN, 1]`, a drop at most
    /// `MAX_DROP_STEPS`, a raise one step, and no two changes closer than `MIN_CHANGE_SECS`,
    /// whatever the input. Driven by shrinkable run-length segments rather than an opaque seed so
    /// a failing trace reduces to a minimal sequence of frames.
    #[test]
    fn changes_are_whole_steps_in_range_and_spaced(
        segments in prop::collection::vec(
            (1usize..120, 0.002f32..0.06, 0.0f32..60.0, any::<bool>(), 0u8..10, any::<bool>()),
            1..80,
        ),
    ) {
        let mut c = RenderScaleController::dynamic();
        let mut t = 0.0f32;
        let mut last: Option<f32> = None;
        let mut frames = 0usize;
        for (count, dt, ms, paced, present_roll, may_drop) in segments {
            let load = (present_roll > 0).then_some(if paced {
                FrameLoad::paced(ms, BUDGET)
            } else {
                FrameLoad::gpu(ms)
            });
            for _ in 0..count {
                frames += 1;
                t += dt.min(LOAD_WINDOW_SECS);
                let input = ScaleInput { dt_s: dt, load, budget_ms: BUDGET, may_drop };
                if let Some(change) = c.advance(input) {
                    let steps = |s: f32| (1.0 - s) * f32::from(STEPS_PER_UNIT);
                    prop_assert!((RENDER_SCALE_MIN..=1.0).contains(&change.to), "{change:?}");
                    prop_assert!((steps(change.to) - steps(change.to).round()).abs() < 1e-4);
                    let moved = steps(change.to) - steps(change.from);
                    if moved > 0.0 {
                        prop_assert!(moved.round() >= 1.0 && moved.round() <= f32::from(MAX_DROP_STEPS), "{change:?}");
                    } else {
                        prop_assert!((moved + 1.0).abs() < 1e-4, "{change:?}");
                    }
                    if let Some(last) = last {
                        prop_assert!(t - last >= MIN_CHANGE_SECS - 1e-3, "{} after {}", t, last);
                    }
                    last = Some(t);
                }
                prop_assert!((RENDER_SCALE_MIN..=1.0).contains(&c.scale()));
            }
        }
        prop_assert!(frames > 0);
    }

    /// Noisy GPU load around the budget: the scale settles from above and never oscillates.
    /// Every drop comes before every raise (an overshooting drop may be followed by raises, but
    /// a raise never leads to a drop).
    #[test]
    fn noisy_load_around_the_budget_never_oscillates(
        seed in 1u64..u64::MAX,
        fixed in 0.0f32..8.0,
        full in 0.8f32..2.0,
        noise in 0.0f32..0.2,
    ) {
        let scene = Scene { fixed: fixed.min(full * BUDGET), pixels: (full * BUDGET - fixed).max(0.0) };
        let mut c = RenderScaleController::dynamic();
        let mut rng = Rng(seed);
        let changes = run(
            &mut c,
            0.0,
            120.0,
            true,
            &mut rng,
            |r| 0.008 + 0.022 * r.next(),
            |s, r| gpu(scene.ms(s) * (1.0 + noise * r.signed())),
        );
        let first_raise = changes.iter().position(|(_, c)| c.to > c.from);
        if let Some(i) = first_raise {
            prop_assert!(
                changes[i..].iter().all(|(_, c)| c.to > c.from),
                "a drop after a raise: {:?}", changes
            );
        }
        prop_assert!(changes.len() <= usize::from(SCALE_STEPS) + 2, "{:?}", changes);
    }

    /// Whatever drove the scale down, a light load brings it back to 1.0.
    #[test]
    fn a_light_load_always_recovers_full_scale(
        seed in 1u64..u64::MAX,
        heavy in 1.2f32..4.0,
        light in 0.05f32..0.6,
        noise in 0.0f32..0.1,
    ) {
        let mut c = RenderScaleController::dynamic();
        let mut rng = Rng(seed);
        let dt = |r: &mut Rng| 0.008 + 0.022 * r.next();
        run(&mut c, 0.0, 30.0, true, &mut rng, dt, |s, r| {
            gpu(heavy * BUDGET * s * s * (1.0 + noise * r.signed()))
        });
        prop_assert!(c.scale() < 1.0);
        let up = run(&mut c, 30.0, 40.0, true, &mut rng, dt, |s, r| {
            gpu(light * BUDGET * s * s * (1.0 + noise * r.signed()))
        });
        prop_assert_eq!(c.scale(), 1.0, "{:?}", up);
        prop_assert!(c.at_top());
    }

    /// Slowly varying (correlated) load read four ways: GPU readings, a frame time paced by a
    /// display at the budget (vsync-quantised), the web's 30 fps budget on a 60 Hz display, and
    /// a 50 Hz display slower than the 60 fps budget (final review Minor 1), where a scene that
    /// fits the display's interval at full scale never leaves 1.0.
    /// After the settle every change is one step (paced and frame-time drops are not aimed;
    /// GPU raises cannot land over the budget) and the scale stays within two adjacent steps of
    /// where it settled: no sawtooth.
    #[test]
    fn paced_and_correlated_load_never_saws(
        seed in 1u64..u64::MAX,
        fixed in 0.0f32..8.0,
        full in 0.8f32..2.0,
        swing in 0.0f32..0.05,
        period in 5.0f32..30.0,
        how in 0u8..4,
    ) {
        let (budget, display) = match how {
            0 => (BUDGET, None),
            1 => (BUDGET, Some(BUDGET)),
            2 => (1000.0 / 30.0, Some(1000.0 / 60.0)),
            _ => (BUDGET, Some(20.0)),
        };
        let scene = Scene {
            fixed: fixed.min(full * budget),
            pixels: (full * budget - fixed).max(0.0),
        };
        let mut c = RenderScaleController::dynamic();
        let mut rng = Rng(seed);
        let phase = 6.3 * rng.next();
        let mut t = 0.0f32;
        let mut changes: Vec<(f32, ScaleChange)> = Vec::new();
        while t < 300.0 {
            let m = 1.0 + swing * (std::f32::consts::TAU * t / period + phase).sin();
            let real = scene.ms(c.scale()) * m * (1.0 + 0.02 * rng.signed());
            let (ms, load) = match display {
                None => (real, FrameLoad::gpu(real)),
                Some(d) => {
                    let ms = vsync(real, d);
                    (ms, FrameLoad::paced(ms, d))
                }
            };
            let dt = ms.max(4.0) / 1000.0;
            t += dt;
            if let Some(change) = c.advance(ScaleInput { dt_s: dt, load: Some(load), budget_ms: budget, may_drop: true }) {
                changes.push((t, change));
            }
        }
        let late: Vec<f32> = changes
            .iter()
            .filter(|(at, _)| *at > 60.0)
            .flat_map(|(_, c)| [c.from, c.to])
            .collect();
        for (at, change) in changes.iter().filter(|(at, _)| *at > 60.0) {
            prop_assert!((change.to - change.from).abs() < RENDER_SCALE_STEP + 1e-4, "{} {:?}", at, changes);
        }
        if let (Some(lo), Some(hi)) = (
            late.iter().copied().reduce(f32::min),
            late.iter().copied().reduce(f32::max),
        ) {
            prop_assert!(hi - lo < 2.0 * RENDER_SCALE_STEP + 1e-4, "a sawtooth: {:?}", changes);
        }
        // The 50 Hz display: a scene whose every frame fits its interval at full scale (the
        // swing and the 2 % noise at their worst) is at its own pace, never over budget.
        if how == 3 && scene.ms(1.0) * (1.0 + swing) * 1.02 <= 20.0 {
            prop_assert!(changes.is_empty(), "{:?}", changes);
            prop_assert_eq!(c.scale(), 1.0);
        }
    }
}

#[test]
fn a_window_averages_capped_samples_and_skips_empty_windows() {
    let mut w = LoadWindow::default();
    assert_eq!(w.push(0.1, gpu(10.0), BUDGET), None);
    assert_eq!(w.push(0.1, gpu(1000.0), BUDGET), None);
    let done = w.push(0.1, None, BUDGET).unwrap();
    assert!(
        (done.mean_ms - (10.0 + 2.0 * BUDGET) / 2.0).abs() < 1e-4,
        "{done:?}"
    );
    assert!(!done.paced() && done.gpu_only);
    assert_eq!(w.push(0.3, None, BUDGET), None, "a window without samples");
    let paced = w
        .push(0.3, Some(FrameLoad::paced(BUDGET, 1000.0 / 60.0)), BUDGET)
        .unwrap();
    assert!(paced.paced());
    assert!(!over_budget(&paced, BUDGET));
    assert!(over_budget(
        &WindowLoad {
            mean_ms: 1.01 * BUDGET,
            secs: 0.25,
            display_ms: None,
            gpu_only: true,
            capped_share: 0.0
        },
        BUDGET
    ));
    assert!(!over_budget(
        &WindowLoad {
            mean_ms: 1.01 * BUDGET,
            secs: 0.25,
            display_ms: Some(BUDGET),
            gpu_only: false,
            capped_share: 0.0
        },
        BUDGET
    ));
}

#[test]
fn a_dynamic_start_takes_the_step_at_or_above() {
    for (asked, want) in [
        (0.75, 0.75),
        (0.77, 0.8),
        (0.1, RENDER_SCALE_MIN),
        (2.0, 1.0),
        (f32::NAN, 1.0),
    ] {
        let c = RenderScaleController::dynamic_at(asked);
        assert_eq!(c.scale(), want, "{asked}");
        assert_eq!(c.pin(), None);
    }
    assert!(!RenderScaleController::dynamic_at(0.75).at_top());
}

#[test]
fn scales_are_exact_steps() {
    assert_eq!(scale_at_step(0), 1.0);
    assert_eq!(scale_at_step(SCALE_STEPS), RENDER_SCALE_MIN);
    assert_eq!(scale_at_step(5), 0.75);
    assert!((f32::from(SCALE_STEPS) * RENDER_SCALE_STEP - (1.0 - RENDER_SCALE_MIN)).abs() < 1e-6);
}

/// Paced frames of a scene that costs `scene` on a 60 Hz display, at the web's budget: the scale
/// after each frame.
fn hasty_run(c: &mut RenderScaleController, scene: Scene, frames: usize) -> Vec<f32> {
    let display = 1000.0 / 60.0;
    (0..frames)
        .map(|_| {
            let ms = vsync(scene.ms(c.scale()), display);
            c.advance(ScaleInput {
                dt_s: ms / 1000.0,
                load: Some(FrameLoad::paced(ms, display)),
                budget_ms: 1000.0 / WEB_TARGET_FPS as f32,
                may_drop: true,
            });
            c.scale()
        })
        .collect()
}

/// The owner's iPad, 2026-12-25: a frame a second on the globe.
#[test]
fn a_hasty_scale_reaches_its_floor_within_a_few_slow_frames() {
    let tablet = Scene {
        fixed: 40.0,
        pixels: 960.0,
    };
    let mut c = RenderScaleController::hasty();
    let scales = hasty_run(&mut c, tablet, 200);
    let floor = scale_at_step(SCALE_STEPS);
    assert!(scales[1] < 1.0, "{scales:?}");
    assert!(scales[..12].contains(&floor), "{scales:?}");
    // It stays: the floor is still over the budget.
    assert_eq!(scales.last(), Some(&floor));
}

#[test]
fn a_hasty_scale_settles_where_the_scene_fits_and_ignores_one_long_frame() {
    let mut c = RenderScaleController::hasty();
    let phone = Scene {
        fixed: 8.0,
        pixels: 90.0,
    };
    let scales = hasty_run(&mut c, phone, 3_000);
    let settled = &scales[1_000..];
    let (lo, hi) = settled
        .iter()
        .fold((1.0f32, 0.0f32), |(lo, hi), s| (lo.min(*s), hi.max(*s)));
    assert!(hi - lo <= 2.0 * RENDER_SCALE_STEP, "{lo} to {hi}");
    assert!(phone.ms(hi) <= 2.0 * 1000.0 / WEB_TARGET_FPS as f32, "{hi}");

    let mut c = RenderScaleController::hasty();
    let light = Scene {
        fixed: 5.0,
        pixels: 5.0,
    };
    hasty_run(&mut c, light, 100);
    let stall = Scene {
        fixed: 3_000.0,
        pixels: 0.0,
    };
    hasty_run(&mut c, stall, 1);
    assert_eq!(hasty_run(&mut c, light, 100).last(), Some(&1.0));
}

#[test]
fn mobile_webgl_floor_and_start_scale_follow_dpr() {
    assert_eq!(webgl_mobile_start_scale(3.0), 0.5);
    assert_eq!(webgl_mobile_start_scale(2.0), 0.75);
    assert_eq!(webgl_mobile_start_scale(1.0), 0.75);
    assert_eq!(webgl_mobile_start_scale(f32::NAN), 0.75);
    assert!((webgl_mobile_start_scale(4.0) - 0.375).abs() < 1e-6);

    let mut c = RenderScaleController::hasty()
        .with_min_scale(WEBGL_MOBILE_RENDER_SCALE_MIN)
        .starting_at(webgl_mobile_start_scale(3.0));
    assert_eq!(c.scale(), 0.5);
    assert_eq!(c.min_scale(), WEBGL_MOBILE_RENDER_SCALE_MIN);
    assert!(c.is_hasty());
    let heavy = Scene {
        fixed: 40.0,
        pixels: 960.0,
    };
    let scales = hasty_run(&mut c, heavy, 30);
    assert_eq!(scales.last(), Some(&WEBGL_MOBILE_RENDER_SCALE_MIN));
    c.reset();
    assert_eq!(c.scale(), 1.0);
    assert_eq!(c.min_scale(), WEBGL_MOBILE_RENDER_SCALE_MIN);
    assert!(c.is_hasty());
}
