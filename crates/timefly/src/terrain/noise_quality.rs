//! Adapt terrain paint detail to sustained changes in the load: the first rung of the quality
//! ladder (`super::render_scale`; M4 Task 13d).
//!
//! The simplification turns on after [`SLOW_SECS`] of load windows over the frame budget (the
//! render scale's own test, [`over_budget`]) and off again after [`FAST_SECS`] of windows under
//! [`RESTORE_BELOW`] × the budget, once the ladder allows it (the render scale is back at 1.0).
//! A frame time paced by a display whose interval is at least `RESTORE_BELOW` × the budget (60 Hz
//! vsync at a 60 fps budget) cannot read under it, so there a window at the display's own pace
//! (within `DROP_ABOVE_PACED` of its interval) counts as fast, as 56 fps did at 60 Hz before,
//! unless the window is over (the simplify test). A display slower than the budget (50 Hz at
//! 60 fps) at its own pace is not over (`over_budget` judges a paced window against the slower of
//! the budget and the display), so it keeps full detail. A faster display (the web's 30 fps
//! budget on 60 Hz, 120 Hz vsync) keeps the dead band: a frame at the budget is not room to
//! restore (Task 13d fix round 1).
//!
//! The web turns it on later than the budget: the shell gives it
//! [`WEB_NOISE_SIMPLIFY_BELOW_FPS`] (28 fps, the owner's decision of 2026-11-30), so a window
//! whose mean is above 1000 / 28 = 35.7 ms simplifies, whatever the load source (a GPU time or a
//! paced frame time: 34 ms is 29.4 fps and stays at full detail, where the 33.3 ms budget would
//! drop it). The restore rule (under 25 ms) is unchanged. The render scale drops only after the
//! noise is simplified, so on the web it waits for 28 fps too.
//!
//! Until Task 13d it keyed on the frame rate itself: on below 42 fps, off above 56 fps. On the
//! Sonoran dunes (43–47 fps at 2560 × 1440) that dead band kept it off while every frame missed
//! the 60 fps budget, so the ladder keys both rungs on the budget; the 4:3 ratio between the
//! thresholds (56 / 42) is kept as budget / [`RESTORE_BELOW`].

use bevy::prelude::*;
use timefly_core::render_scale::{DROP_ABOVE_PACED, FrameLoad, LoadWindow, over_budget};

use crate::args::NoiseMode;

/// The simplification turns off only under this share of the frame budget (with headroom to
/// read: a GPU time or an uncapped frame time).
pub(crate) const RESTORE_BELOW: f32 = 0.75;
const SAMPLE_SECS: f32 = timefly_core::render_scale::LOAD_WINDOW_SECS;
const SLOW_SECS: f32 = 1.0;
const FAST_SECS: f32 = 5.0;
const FADE_SECS: f32 = 0.8;
const RESTORE_RETRY_SECS: f32 = 15.0;
const MAX_FADE_STEP_SECS: f32 = 0.05;

/// The web simplifies the noise below this frame rate, whatever the load source (the owner's
/// decision, 2026-11-30: "start simplifying below 28 fps on web"). The web's budget is 30 fps,
/// so this is a little more patient than the budget itself; the restore rule is unchanged.
pub const WEB_NOISE_SIMPLIFY_BELOW_FPS: f32 = 28.0;

/// One adaptive switch, as [`NoiseQuality::advance`] reports it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Switch {
    /// Whether the simplification is turning on (`false`: off again).
    pub(crate) reduced: bool,
    /// The mean load over the window that decided it (ms).
    pub(crate) load_ms: f32,
}

/// The terrain's noise simplification: adaptive, or pinned by `--noise` or a bug-shot repro.
/// Fields are private; only the terrain module changes it.
#[derive(Resource, Clone, Debug, Default)]
pub struct NoiseQuality {
    mode: NoiseMode,
    /// A pinned reduction: the controller does not adapt.
    pin: Option<f32>,
    /// Zero keeps full detail. One lets the shader skip the optional paint octaves.
    reduction: f32,
    reduce: bool,
    window: LoadWindow,
    sustained_secs: f32,
    restore_probe_secs: f32,
    retry_secs: f32,
    /// Simplify when a window's mean load is above this (ms), whatever its source; `None`: over
    /// the frame budget, the render scale's own test.
    simplify_above_ms: Option<f32>,
}

impl NoiseQuality {
    /// Simplifies when the window mean is below `fps` instead of over the frame budget (the
    /// shell passes [`WEB_NOISE_SIMPLIFY_BELOW_FPS`] on the web). A non-positive or non-finite
    /// `fps` keeps the budget test.
    pub fn with_simplify_below_fps(mut self, fps: f32) -> NoiseQuality {
        self.simplify_above_ms = (fps.is_finite() && fps > 0.0).then(|| 1000.0 / fps);
        self
    }

    /// The state `--noise` asks for: `Adaptive` adapts, `Full` and `Simple` pin 0 and 1.
    pub fn new(mode: NoiseMode) -> NoiseQuality {
        match mode {
            NoiseMode::Adaptive => NoiseQuality::default(),
            NoiseMode::Full => NoiseQuality {
                mode,
                ..NoiseQuality::pinned_at(0.0)
            },
            NoiseMode::Simple => NoiseQuality {
                mode,
                ..NoiseQuality::pinned_at(1.0)
            },
        }
    }

    /// Pinned at an exact reduction (clamped to 0..=1; not a number reads 0), as a bug-shot
    /// repro restores it. Its [`mode`](Self::mode) stays `Adaptive`: no `--noise` asked for it.
    pub fn pinned_at(reduction: f32) -> NoiseQuality {
        let reduction = if reduction.is_nan() {
            0.0
        } else {
            reduction.clamp(0.0, 1.0)
        };
        NoiseQuality {
            pin: Some(reduction),
            reduction,
            ..NoiseQuality::default()
        }
    }

    /// How much of the paint noise is skipped now, 0 (full) to 1 (simplified).
    pub fn reduction(&self) -> f32 {
        self.reduction
    }

    /// The mode the launch asked for.
    pub fn mode(&self) -> NoiseMode {
        self.mode
    }

    /// Whether the reduction is pinned (`--noise=` or a bug-shot repro) rather than adaptive.
    pub fn is_pinned(&self) -> bool {
        self.pin.is_some()
    }

    /// The state in words, for reports: `adaptive`, `full (pinned)`, `simple (pinned)` or
    /// `pinned at 0.37`.
    pub fn label(&self) -> String {
        match self.pin {
            None => "adaptive".to_string(),
            Some(0.0) => "full (pinned)".to_string(),
            Some(1.0) => "simple (pinned)".to_string(),
            Some(r) => format!("pinned at {r:.2}"),
        }
    }

    /// Back to the start state: a pin survives, the adaptive state starts over.
    pub(crate) fn reset(&mut self) {
        *self = NoiseQuality {
            mode: self.mode,
            pin: self.pin,
            reduction: self.pin.unwrap_or(0.0),
            simplify_above_ms: self.simplify_above_ms,
            ..NoiseQuality::default()
        };
    }

    #[cfg(test)]
    pub(crate) fn set_reduction_for_test(&mut self, reduction: f32) {
        self.reduction = reduction;
    }

    /// One frame of `dt` seconds with its `load`, against the frame budget. `may_restore`: the
    /// ladder lets the detail come back (the render scale is at 1.0).
    pub(crate) fn advance(
        &mut self,
        dt: f32,
        load: Option<FrameLoad>,
        budget_ms: f32,
        may_restore: bool,
    ) -> Option<Switch> {
        if self.pin.is_some() || dt <= 0.0 || !(budget_ms.is_finite() && budget_ms > 0.0) {
            return None;
        }
        // A single hitch contributes at most one sample. It can't trigger a change on its own.
        let dt = dt.min(SAMPLE_SECS);
        self.retry_secs = (self.retry_secs - dt).max(0.0);
        let goal = if self.reduce { 1.0 } else { 0.0 };
        if self.reduction != goal {
            // Limit the change after a hitch so the next rendered frame can't jump to the end.
            let step = dt.min(MAX_FADE_STEP_SECS) / FADE_SECS;
            self.reduction += (goal - self.reduction).clamp(-step, step);
            return None;
        }

        self.restore_probe_secs = (self.restore_probe_secs - dt).max(0.0);
        let window = self.window.push(dt, load, budget_ms)?;
        let over = match self.simplify_above_ms {
            Some(above_ms) => window.mean_ms > above_ms,
            None => over_budget(&window, budget_ms),
        };
        let sustained = if self.reduce {
            let fast = match window.display_ms {
                // A display at (or near) the budget paces every frame at its interval, so the
                // frame time cannot read under `RESTORE_BELOW` of the budget: a window at the
                // display's own pace is the most room it can show.
                // Never a window that is over, whatever the simplify threshold: a display slower
                // than the budget (or a shell threshold under its pace) would otherwise count
                // the same window as slow and fast, and flip every retry.
                Some(display) if display >= RESTORE_BELOW * budget_ms => {
                    window.mean_ms <= DROP_ABOVE_PACED * display && !over
                }
                // GPU time, an uncapped frame, or a display faster than that (the web's 30 fps
                // budget on 60 Hz, 120 Hz natively): the same hysteresis as everywhere.
                _ => window.mean_ms < RESTORE_BELOW * budget_ms,
            };
            fast && may_restore && self.retry_secs == 0.0
        } else {
            over
        };
        self.sustained_secs = if sustained {
            self.sustained_secs + window.secs
        } else {
            0.0
        };

        let needed = if self.reduce { FAST_SECS } else { SLOW_SECS };
        if self.sustained_secs < needed {
            return None;
        }
        self.reduce = !self.reduce;
        self.sustained_secs = 0.0;
        if !self.reduce {
            self.restore_probe_secs = FAST_SECS;
        } else if self.restore_probe_secs > 0.0 {
            self.restore_probe_secs = 0.0;
            self.retry_secs = RESTORE_RETRY_SECS;
        }
        Some(Switch {
            reduced: self.reduce,
            load_ms: window.mean_ms,
        })
    }
}

/// What a run's frames saw of the simplification: how many frames it was on (reduction above
/// zero), the mean reduction, and how many times it switched. The first frame sets the
/// baseline, so a pinned run counts no switch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoiseTally {
    frames: u64,
    simplified: u64,
    sum: f64,
    switches: u32,
    last_on: Option<bool>,
}

impl NoiseTally {
    pub fn record(&mut self, reduction: f32) {
        let on = reduction > 0.0;
        self.frames += 1;
        self.simplified += u64::from(on);
        self.sum += f64::from(reduction);
        if self.last_on.is_some_and(|last| last != on) {
            self.switches += 1;
        }
        self.last_on = Some(on);
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The share of frames with the simplification on, in percent; 0 with no frames.
    pub fn simplified_percent(&self) -> f64 {
        if self.frames == 0 {
            0.0
        } else {
            100.0 * self.simplified as f64 / self.frames as f64
        }
    }

    pub fn mean_reduction(&self) -> f64 {
        if self.frames == 0 {
            0.0
        } else {
            self.sum / self.frames as f64
        }
    }

    pub fn switches(&self) -> u32 {
        self.switches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUDGET: f32 = 1000.0 / 60.0;

    /// A frame time with headroom to read (a GPU time, or an uncapped frame).
    fn uncapped(fps: f32) -> Option<FrameLoad> {
        Some(FrameLoad::gpu(1000.0 / fps))
    }

    /// A display-paced frame time: never under the 60 Hz display's interval.
    fn paced(fps: f32) -> Option<FrameLoad> {
        Some(FrameLoad::paced((1000.0 / fps).max(BUDGET), BUDGET))
    }

    /// Feeds frames and returns every switch the controller reports.
    fn play_with(
        quality: &mut NoiseQuality,
        frames: usize,
        fps: f32,
        load: fn(f32) -> Option<FrameLoad>,
        budget_ms: f32,
        may_restore: bool,
    ) -> Vec<Switch> {
        (0..frames)
            .filter_map(|_| quality.advance(1.0 / fps, load(fps), budget_ms, may_restore))
            .collect()
    }

    fn play_switches(quality: &mut NoiseQuality, frames: usize, fps: f32) -> Vec<Switch> {
        play_with(quality, frames, fps, uncapped, BUDGET, true)
    }

    fn play(quality: &mut NoiseQuality, frames: usize, fps: f32) {
        play_switches(quality, frames, fps);
    }

    /// Final review Minor 1 (ledger L389): a 50 Hz display at the 60 fps budget paces every
    /// frame at 20 ms. At its own pace it is not over budget, so the noise stays at full detail
    /// (it simplified, then restored "at pace" every retry: on and off all flight). And a window
    /// over the simplify threshold never counts as room to restore, wherever the threshold sits
    /// (here a shell threshold of 55 fps, under the display's pace).
    #[test]
    fn a_slower_display_at_its_own_pace_keeps_full_detail_and_never_flips() {
        let at_pace = |_: f32| Some(FrameLoad::paced(20.0, 20.0));
        let mut quality = NoiseQuality::default();
        let switches = play_with(&mut quality, 50 * 120, 50.0, at_pace, BUDGET, true);
        assert!(switches.is_empty(), "{switches:?}");
        assert_eq!(quality.reduction(), 0.0);

        let mut quality = NoiseQuality::default().with_simplify_below_fps(55.0);
        let switches = play_with(&mut quality, 50 * 120, 50.0, at_pace, BUDGET, true);
        assert_eq!(
            switches.iter().filter(|s| s.reduced).count(),
            1,
            "simplifies once and stays: {switches:?}"
        );
        assert!(switches.iter().all(|s| s.reduced), "{switches:?}");
        assert_eq!(quality.reduction(), 1.0);
    }

    #[test]
    fn a_pinned_mode_holds_under_any_frame_rate() {
        for (mode, want) in [(NoiseMode::Full, 0.0), (NoiseMode::Simple, 1.0)] {
            let mut quality = NoiseQuality::new(mode);
            assert_eq!(quality.reduction(), want, "{mode:?} at the start");
            assert_eq!(quality.mode(), mode);
            for fps in [30.0, 100.0, 30.0] {
                let switches = play_switches(&mut quality, 600, fps);
                assert!(switches.is_empty(), "{mode:?} at {fps}");
                assert_eq!(quality.reduction(), want, "{mode:?} at {fps}");
            }
            quality.advance(2.0, uncapped(0.5), BUDGET, true);
            assert_eq!(quality.reduction(), want, "{mode:?} after a hitch");
        }
    }

    #[test]
    fn a_reset_starts_the_adaptive_state_over_but_keeps_a_pin() {
        for (mode, want) in [
            (NoiseMode::Full, 0.0),
            (NoiseMode::Simple, 1.0),
            (NoiseMode::Adaptive, 0.0),
        ] {
            let mut quality = NoiseQuality::new(mode);
            if mode == NoiseMode::Adaptive {
                play(&mut quality, 100, 41.0);
                assert_eq!(quality.reduction(), 1.0);
            }
            quality.reset();
            assert_eq!(quality.reduction(), want, "{mode:?}");
            assert_eq!(quality.mode(), mode, "{mode:?}");
        }
    }

    #[test]
    fn each_adaptive_switch_is_reported_once_with_the_measured_load() {
        let mut quality = NoiseQuality::default();
        assert_eq!(quality.mode(), NoiseMode::Adaptive);
        // Just under the budget: neither over nor fast.
        assert!(play_switches(&mut quality, 300, 61.0).is_empty());
        let on = play_switches(&mut quality, 200, 41.0);
        assert_eq!(on.len(), 1);
        assert!(on[0].reduced);
        assert!(
            (on[0].load_ms - 1000.0 / 41.0).abs() < 0.5,
            "{}",
            on[0].load_ms
        );
        let off = play_switches(&mut quality, 1000, 100.0);
        assert_eq!(off.len(), 1);
        assert!(!off[0].reduced);
        assert!((off[0].load_ms - 10.0).abs() < 0.5, "{}", off[0].load_ms);
    }

    #[test]
    fn a_pin_holds_its_exact_value_and_describes_itself() {
        let mut quality = NoiseQuality::pinned_at(0.37);
        for fps in [30.0, 100.0] {
            assert!(play_switches(&mut quality, 600, fps).is_empty());
            assert_eq!(quality.reduction(), 0.37);
        }
        quality.reset();
        assert_eq!(quality.reduction(), 0.37);
        assert_eq!(quality.label(), "pinned at 0.37");
        assert_eq!(NoiseQuality::pinned_at(7.0).reduction(), 1.0);
        assert_eq!(NoiseQuality::pinned_at(f32::NAN).reduction(), 0.0);
        assert_eq!(NoiseQuality::default().label(), "adaptive");
        assert_eq!(NoiseQuality::new(NoiseMode::Full).label(), "full (pinned)");
        assert_eq!(
            NoiseQuality::new(NoiseMode::Simple).label(),
            "simple (pinned)"
        );
    }

    #[test]
    fn a_tally_counts_simplified_frames_mean_and_switches() {
        let mut tally = NoiseTally::default();
        assert_eq!((tally.frames(), tally.simplified_percent()), (0, 0.0));
        for reduction in [0.0, 0.0, 0.5, 1.0, 1.0, 0.25, 0.0, 0.0] {
            tally.record(reduction);
        }
        assert_eq!(tally.frames(), 8);
        assert_eq!(tally.simplified_percent(), 50.0);
        assert!((tally.mean_reduction() - 0.34375).abs() < 1e-9);
        assert_eq!(tally.switches(), 2);
    }

    #[test]
    fn a_tally_that_starts_simplified_has_no_switch_until_it_changes() {
        let mut tally = NoiseTally::default();
        for _ in 0..10 {
            tally.record(1.0);
        }
        assert_eq!(tally.switches(), 0);
        assert_eq!(tally.simplified_percent(), 100.0);
        tally.record(0.0);
        assert_eq!(tally.switches(), 1);
    }

    #[test]
    fn one_hitch_and_the_budget_itself_keep_full_detail() {
        let mut quality = NoiseQuality::default();
        quality.advance(2.0, uncapped(0.5), BUDGET, true);
        play(&mut quality, 430, 61.0);
        assert_eq!(quality.reduction(), 0.0);
    }

    #[test]
    fn sustained_over_budget_fades_out_detail_and_recovery_fades_it_back() {
        let mut quality = NoiseQuality::default();
        play(&mut quality, 38, 41.0);
        assert_eq!(quality.reduction(), 0.0);
        play(&mut quality, 22, 41.0);
        assert!(quality.reduction() > 0.0 && quality.reduction() < 1.0);
        play(&mut quality, 40, 41.0);
        assert_eq!(quality.reduction(), 1.0);

        // Under the budget but not under `RESTORE_BELOW` of it: the dead band.
        play(&mut quality, 550, 70.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 470, 100.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 40, 100.0);
        assert!(quality.reduction() > 0.0 && quality.reduction() < 1.0);
        play(&mut quality, 100, 100.0);
        assert_eq!(quality.reduction(), 0.0);
    }

    #[test]
    fn an_unsustainable_restore_backs_off_before_trying_again() {
        let mut quality = NoiseQuality {
            reduction: 1.0,
            reduce: true,
            ..default()
        };
        play(&mut quality, 600, 100.0);
        assert_eq!(quality.reduction(), 0.0);
        play(&mut quality, 76, 35.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 1000, 100.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 1500, 100.0);
        assert_eq!(quality.reduction(), 0.0);
    }

    /// The Sonoran dunes at 2560 × 1440 ran at 43–47 fps, inside the old 42–56 fps dead band:
    /// the budget, not 42 fps, decides now (and the web's 30 fps budget leaves them alone).
    #[test]
    fn the_frame_budget_decides_not_42_fps() {
        let mut native = NoiseQuality::default();
        play_with(&mut native, 120, 45.0, uncapped, BUDGET, true);
        assert_eq!(native.reduction(), 1.0);
        let mut web = NoiseQuality::default();
        play_with(&mut web, 600, 45.0, uncapped, 1000.0 / 30.0, true);
        assert_eq!(web.reduction(), 0.0);
    }

    #[test]
    fn the_detail_waits_for_the_ladder_before_coming_back() {
        let mut quality = NoiseQuality::default();
        play(&mut quality, 120, 41.0);
        assert_eq!(quality.reduction(), 1.0);
        play_with(&mut quality, 2000, 100.0, uncapped, BUDGET, false);
        assert_eq!(quality.reduction(), 1.0, "the render scale is not back yet");
        play_with(&mut quality, 600, 100.0, uncapped, BUDGET, true);
        assert_eq!(quality.reduction(), 0.0);
    }

    /// Display-paced frame times faster than the budget leave room to read: a frame at the budget
    /// is not room to restore. The web (30 fps budget, 60 Hz `requestAnimationFrame`) and a
    /// 120 Hz vsync display at 60 fps, both with the frame times quantised to the display: full
    /// detail is over the budget, simplified sits exactly at it, so the detail must never come
    /// back (before Task 13d's fix round 1 it came back every ~22 s, the 15 s retry the only brake).
    #[test]
    fn a_paced_frame_at_the_budget_is_no_room_to_restore() {
        for (budget, display, full, simplified) in [
            (1000.0 / 30.0, 1000.0 / 60.0, 40.0, 30.0),
            (1000.0 / 60.0, 1000.0 / 120.0, 20.0, 16.0),
        ] {
            let vsync = |real: f32| (real / display).ceil() * display;
            let mut quality = NoiseQuality::default();
            let mut switches = Vec::new();
            let mut t = 0.0;
            while t < 120.0 {
                let ms = vsync(full + (simplified - full) * quality.reduction());
                t += ms / 1000.0;
                if let Some(s) = quality.advance(
                    ms / 1000.0,
                    Some(FrameLoad::paced(ms, display)),
                    budget,
                    true,
                ) {
                    switches.push(s);
                }
            }
            assert_eq!(switches.len(), 1, "budget {budget}: {switches:?}");
            assert!(switches[0].reduced);
            assert_eq!(quality.reduction(), 1.0);
        }
    }

    /// A display much faster than the budget (the web's 30 fps budget on a 120 Hz display): a
    /// simplified frame of two 8.3 ms intervals (16.7 ms) is room under three quarters of the
    /// budget, though not at the display's own pace, so the detail comes back.
    #[test]
    fn a_fast_display_restores_with_room_off_its_own_pace() {
        let (budget, display) = (1000.0 / 30.0, 1000.0 / 120.0);
        let vsync = |real: f32| (real / display).ceil() * display;
        let mut quality = NoiseQuality::default();
        let mut switches = Vec::new();
        let mut t = 0.0;
        while t < 30.0 {
            let ms = vsync(40.0 + (15.0 - 40.0) * quality.reduction());
            t += ms / 1000.0;
            if let Some(s) = quality.advance(
                ms / 1000.0,
                Some(FrameLoad::paced(ms, display)),
                budget,
                true,
            ) {
                switches.push(s);
            }
        }
        assert!(switches.len() >= 2 && !switches[1].reduced, "{switches:?}");
    }

    /// Display-paced: a frame at the display's pace is as fast as the frame time can say.
    #[test]
    fn a_paced_frame_time_restores_at_the_display_pace() {
        let mut quality = NoiseQuality::default();
        play_with(&mut quality, 120, 50.0, paced, BUDGET, true);
        assert_eq!(quality.reduction(), 1.0);
        play_with(&mut quality, 400, 60.0, paced, BUDGET, true);
        assert_eq!(quality.reduction(), 0.0);
    }

    /// The web (30 fps budget, 60 Hz `requestAnimationFrame`): `n` slow frames of 50 ms among
    /// every `period` frames, the rest at one display interval. Returns the controller.
    fn web_quality() -> NoiseQuality {
        NoiseQuality::default().with_simplify_below_fps(WEB_NOISE_SIMPLIFY_BELOW_FPS)
    }

    /// 60 Hz quantised frame times: `slow` of every `period` frames miss one vsync.
    fn play_web_paced(quality: &mut NoiseQuality, secs: f32, slow: usize, period: usize) -> f32 {
        let display = 1000.0 / 60.0;
        let budget = 1000.0 / 30.0;
        let (mut t, mut i, mut sum, mut n) = (0.0_f32, 0, 0.0_f32, 0);
        while t < secs {
            let ms = if i % period < slow {
                3.0 * display
            } else {
                2.0 * display
            };
            i += 1;
            t += ms / 1000.0;
            sum += ms;
            n += 1;
            quality.advance(
                ms / 1000.0,
                Some(FrameLoad::paced(ms, display)),
                budget,
                true,
            );
        }
        sum / n as f32
    }

    /// Owner, 2026-11-30: simplify below 28 fps on the web. A paced window equivalent to 29 and
    /// 28.2 fps stays at full detail; 27 fps simplifies after its sustain time.
    #[test]
    fn the_web_simplifies_below_28_fps_paced() {
        for (slow, period) in [(1, 12), (1, 8)] {
            let mut quality = web_quality();
            let mean = play_web_paced(&mut quality, 20.0, slow, period);
            assert!(mean < 1000.0 / 28.0, "{mean}");
            assert_eq!(quality.reduction(), 0.0, "{slow}/{period} mean {mean}");
        }
        let mut quality = web_quality();
        let mean = play_web_paced(&mut quality, 3.0, 2, 9);
        assert!(mean > 1000.0 / 28.0 && mean < 38.0, "{mean}");
        assert_eq!(quality.reduction(), 1.0, "27 fps mean {mean}");
    }

    /// GPU readings at 34 ms (29.4 fps) are over the 33.3 ms budget but not under 28 fps.
    #[test]
    fn the_web_keeps_full_detail_at_29_fps_of_gpu_time() {
        let mut quality = web_quality();
        let switches = play_with(
            &mut quality,
            1200,
            1000.0 / 34.0,
            uncapped,
            1000.0 / 30.0,
            true,
        );
        assert!(switches.is_empty(), "{switches:?}");
        assert_eq!(quality.reduction(), 0.0);
        let on = play_with(&mut quality, 300, 27.0, uncapped, 1000.0 / 30.0, true);
        assert_eq!(on.len(), 1);
        assert_eq!(quality.reduction(), 1.0);
    }

    /// The same 34 ms load simplifies on the native-style budget test (the web rule is a
    /// parameter, not a change to the default).
    #[test]
    fn without_the_web_parameter_the_budget_decides() {
        let mut quality = NoiseQuality::default();
        play_with(
            &mut quality,
            300,
            1000.0 / 34.0,
            uncapped,
            1000.0 / 30.0,
            true,
        );
        assert_eq!(quality.reduction(), 1.0);
    }

    /// The web restore rule is unchanged: loads of 28 and 26 ms (above 25 ms, the dead band) leave
    /// it simplified; 24 ms restores it.
    #[test]
    fn the_web_still_restores_only_under_25_ms() {
        let budget = 1000.0 / 30.0;
        let mut quality = web_quality();
        play_with(&mut quality, 300, 27.0, uncapped, budget, true);
        assert_eq!(quality.reduction(), 1.0);
        for ms in [28.0_f32, 26.0] {
            play_with(&mut quality, 1000, 1000.0 / ms, uncapped, budget, true);
            assert_eq!(quality.reduction(), 1.0, "{ms} ms is in the dead band");
        }
        play_with(&mut quality, 1000, 1000.0 / 24.0, uncapped, budget, true);
        assert_eq!(quality.reduction(), 0.0, "24 ms restores");
    }
}
