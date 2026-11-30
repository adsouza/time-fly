//! Adapt terrain paint detail to sustained changes in the frame rate.

use bevy::prelude::*;

use super::view::RegionCamera;
use crate::args::NoiseMode;

const REDUCE_BELOW_FPS: f32 = 42.0;
const RESTORE_ABOVE_FPS: f32 = 56.0;
const SAMPLE_SECS: f32 = 0.25;
const SLOW_SECS: f32 = 1.0;
const FAST_SECS: f32 = 5.0;
const FADE_SECS: f32 = 0.8;
const RESTORE_RETRY_SECS: f32 = 15.0;
const MAX_FADE_STEP_SECS: f32 = 0.05;

/// One adaptive switch, as [`NoiseQuality::advance`] reports it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Switch {
    /// Whether the simplification is turning on (`false`: off again).
    pub(crate) reduced: bool,
    /// The frame rate over the sample that decided it.
    pub(crate) fps: f32,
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
    sample_frames: u32,
    sample_secs: f32,
    sustained_secs: f32,
    restore_probe_secs: f32,
    retry_secs: f32,
}

impl NoiseQuality {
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
    fn reset(&mut self) {
        *self = NoiseQuality {
            mode: self.mode,
            pin: self.pin,
            reduction: self.pin.unwrap_or(0.0),
            ..NoiseQuality::default()
        };
    }

    #[cfg(test)]
    pub(crate) fn set_reduction_for_test(&mut self, reduction: f32) {
        self.reduction = reduction;
    }

    fn advance(&mut self, dt: f32) -> Option<Switch> {
        if self.pin.is_some() || dt <= 0.0 {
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
        self.sample_frames += 1;
        self.sample_secs += dt;
        if self.sample_secs < SAMPLE_SECS {
            return None;
        }
        let fps = self.sample_frames as f32 / self.sample_secs;
        let sustained = if self.reduce {
            fps > RESTORE_ABOVE_FPS && self.retry_secs == 0.0
        } else {
            fps < REDUCE_BELOW_FPS
        };
        self.sustained_secs = if sustained {
            self.sustained_secs + self.sample_secs
        } else {
            0.0
        };
        self.sample_frames = 0;
        self.sample_secs = 0.0;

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
            fps,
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

pub(super) fn update_noise_quality(
    mut quality: ResMut<NoiseQuality>,
    time: Option<Res<Time<Real>>>,
    cameras: Query<&Camera, With<RegionCamera>>,
) {
    if cameras.iter().any(|camera| camera.is_active) {
        if let Some(time) = time
            && let Some(switch) = quality.advance(time.delta_secs())
        {
            info!(
                on = switch.reduced,
                fps = switch.fps,
                "terrain noise simplification {} at {:.1} fps",
                if switch.reduced { "on" } else { "off" },
                switch.fps
            );
        }
    } else {
        quality.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feeds frames and returns every switch the controller reports.
    fn play_switches(quality: &mut NoiseQuality, frames: usize, fps: f32) -> Vec<Switch> {
        (0..frames)
            .filter_map(|_| quality.advance(1.0 / fps))
            .collect()
    }

    fn play(quality: &mut NoiseQuality, frames: usize, fps: f32) {
        for _ in 0..frames {
            quality.advance(1.0 / fps);
        }
    }

    #[test]
    fn a_pinned_mode_holds_under_any_frame_rate() {
        for (mode, want) in [(NoiseMode::Full, 0.0), (NoiseMode::Simple, 1.0)] {
            let mut quality = NoiseQuality::new(mode);
            assert_eq!(quality.reduction(), want, "{mode:?} at the start");
            assert_eq!(quality.mode(), mode);
            for fps in [30.0, 60.0, 30.0] {
                let switches = play_switches(&mut quality, 600, fps);
                assert!(switches.is_empty(), "{mode:?} at {fps}");
                assert_eq!(quality.reduction(), want, "{mode:?} at {fps}");
            }
            quality.advance(2.0);
            assert_eq!(quality.reduction(), want, "{mode:?} after a hitch");
        }
    }

    #[test]
    fn leaving_the_region_resets_the_adaptive_state_but_not_a_pinned_one() {
        let mut app = App::new();
        app.add_systems(Update, update_noise_quality);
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
            app.insert_resource(quality);
            // No active region camera: the system resets the state.
            app.update();
            let quality = app.world().resource::<NoiseQuality>();
            assert_eq!(quality.reduction(), want, "{mode:?}");
            assert_eq!(quality.mode(), mode, "{mode:?}");
        }
    }

    #[test]
    fn each_adaptive_switch_is_reported_once_with_the_measured_rate() {
        let mut quality = NoiseQuality::default();
        assert_eq!(quality.mode(), NoiseMode::Adaptive);
        assert!(play_switches(&mut quality, 300, 60.0).is_empty());
        let on = play_switches(&mut quality, 200, 41.0);
        assert_eq!(on.len(), 1);
        assert!(on[0].reduced);
        assert!((on[0].fps - 41.0).abs() < 1.0, "{}", on[0].fps);
        let off = play_switches(&mut quality, 1000, 60.0);
        assert_eq!(off.len(), 1);
        assert!(!off[0].reduced);
        assert!((off[0].fps - 60.0).abs() < 1.0, "{}", off[0].fps);
    }

    #[test]
    fn a_pin_holds_its_exact_value_and_describes_itself() {
        let mut quality = NoiseQuality::pinned_at(0.37);
        for fps in [30.0, 60.0] {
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
    fn one_hitch_and_the_deadband_keep_full_detail() {
        let mut quality = NoiseQuality::default();
        quality.advance(2.0);
        play(&mut quality, 430, 43.0);
        assert_eq!(quality.reduction(), 0.0);
    }

    #[test]
    fn sustained_low_fps_fades_out_detail_and_recovery_fades_it_back() {
        let mut quality = NoiseQuality::default();
        play(&mut quality, 38, 41.0);
        assert_eq!(quality.reduction(), 0.0);
        play(&mut quality, 22, 41.0);
        assert!(quality.reduction() > 0.0 && quality.reduction() < 1.0);
        play(&mut quality, 40, 41.0);
        assert_eq!(quality.reduction(), 1.0);

        play(&mut quality, 550, 55.0);
        play(&mut quality, 270, 57.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 40, 57.0);
        assert!(quality.reduction() > 0.0 && quality.reduction() < 1.0);
        play(&mut quality, 60, 57.0);
        assert_eq!(quality.reduction(), 0.0);
    }

    #[test]
    fn an_unsustainable_restore_backs_off_before_trying_again() {
        let mut quality = NoiseQuality {
            reduction: 1.0,
            reduce: true,
            ..default()
        };
        play(&mut quality, 370, 60.0);
        assert_eq!(quality.reduction(), 0.0);
        play(&mut quality, 76, 35.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 600, 60.0);
        assert_eq!(quality.reduction(), 1.0);
        play(&mut quality, 900, 60.0);
        assert_eq!(quality.reduction(), 0.0);
    }
}
