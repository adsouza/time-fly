//! Adapt terrain paint detail to sustained changes in the frame rate.

use bevy::prelude::*;

use super::view::RegionCamera;

const REDUCE_BELOW_FPS: f32 = 42.0;
const RESTORE_ABOVE_FPS: f32 = 56.0;
const SAMPLE_SECS: f32 = 0.25;
const SLOW_SECS: f32 = 1.0;
const FAST_SECS: f32 = 5.0;
const FADE_SECS: f32 = 0.8;
const RESTORE_RETRY_SECS: f32 = 15.0;
const MAX_FADE_STEP_SECS: f32 = 0.05;

#[derive(Resource, Default)]
pub(crate) struct NoiseQuality {
    /// Zero keeps full detail. One lets the shader skip the optional paint octaves.
    pub(crate) reduction: f32,
    reduce: bool,
    sample_frames: u32,
    sample_secs: f32,
    sustained_secs: f32,
    restore_probe_secs: f32,
    retry_secs: f32,
}

impl NoiseQuality {
    fn advance(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        // A single hitch contributes at most one sample. It can't trigger a change on its own.
        let dt = dt.min(SAMPLE_SECS);
        self.retry_secs = (self.retry_secs - dt).max(0.0);
        let goal = if self.reduce { 1.0 } else { 0.0 };
        if self.reduction != goal {
            // Limit the change after a hitch so the next rendered frame can't jump to the end.
            let step = dt.min(MAX_FADE_STEP_SECS) / FADE_SECS;
            self.reduction += (goal - self.reduction).clamp(-step, step);
            return;
        }

        self.restore_probe_secs = (self.restore_probe_secs - dt).max(0.0);
        self.sample_frames += 1;
        self.sample_secs += dt;
        if self.sample_secs < SAMPLE_SECS {
            return;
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
        if self.sustained_secs >= needed {
            self.reduce = !self.reduce;
            self.sustained_secs = 0.0;
            if !self.reduce {
                self.restore_probe_secs = FAST_SECS;
            } else if self.restore_probe_secs > 0.0 {
                self.restore_probe_secs = 0.0;
                self.retry_secs = RESTORE_RETRY_SECS;
            }
        }
    }
}

pub(super) fn update_noise_quality(
    mut quality: ResMut<NoiseQuality>,
    time: Option<Res<Time<Real>>>,
    cameras: Query<&Camera, With<RegionCamera>>,
) {
    if cameras.iter().any(|camera| camera.is_active) {
        if let Some(time) = time {
            quality.advance(time.delta_secs());
        }
    } else {
        *quality = NoiseQuality::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(quality: &mut NoiseQuality, frames: usize, fps: f32) {
        for _ in 0..frames {
            quality.advance(1.0 / fps);
        }
    }

    #[test]
    fn one_hitch_and_the_deadband_keep_full_detail() {
        let mut quality = NoiseQuality::default();
        quality.advance(2.0);
        play(&mut quality, 430, 43.0);
        assert_eq!(quality.reduction, 0.0);
    }

    #[test]
    fn sustained_low_fps_fades_out_detail_and_recovery_fades_it_back() {
        let mut quality = NoiseQuality::default();
        play(&mut quality, 38, 41.0);
        assert_eq!(quality.reduction, 0.0);
        play(&mut quality, 22, 41.0);
        assert!(quality.reduction > 0.0 && quality.reduction < 1.0);
        play(&mut quality, 40, 41.0);
        assert_eq!(quality.reduction, 1.0);

        play(&mut quality, 550, 55.0);
        play(&mut quality, 270, 57.0);
        assert_eq!(quality.reduction, 1.0);
        play(&mut quality, 40, 57.0);
        assert!(quality.reduction > 0.0 && quality.reduction < 1.0);
        play(&mut quality, 60, 57.0);
        assert_eq!(quality.reduction, 0.0);
    }

    #[test]
    fn an_unsustainable_restore_backs_off_before_trying_again() {
        let mut quality = NoiseQuality {
            reduction: 1.0,
            reduce: true,
            ..default()
        };
        play(&mut quality, 370, 60.0);
        assert_eq!(quality.reduction, 0.0);
        play(&mut quality, 76, 35.0);
        assert_eq!(quality.reduction, 1.0);
        play(&mut quality, 600, 60.0);
        assert_eq!(quality.reduction, 1.0);
        play(&mut quality, 900, 60.0);
        assert_eq!(quality.reduction, 0.0);
    }
}
