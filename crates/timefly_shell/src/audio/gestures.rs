//! The game's own moments (sound plan, PR 6), with sounds made in code ([`synth::Gesture`]):
//! a gust and a dragonfly darting off as the game starts, a falling rush of air on a dive, a
//! rising one on a climb, a soft tick as the time slider passes a stop, and a shutter for a bug
//! shot. Light and short, as D4 asked. The nymph's ([`super::underwater`]) are played there.
use std::collections::HashMap;

use bevy::prelude::*;
use bevy_kira_audio::prelude::{AudioChannel, AudioControl, AudioSource};
use timefly_core::deep_time::{StopCatalog, YearsBp};
use timefly_flow::navigate::NavPhase;

use super::{Effects, synth, synth::Gesture};
use crate::application::view::GlobeRenderStatus;
use crate::navigation::NavPhaseChanged;
use crate::session::snapshot::LastShot;
use crate::terrain::ground_tiles::GroundWarmUp;
use crate::time::{TimeChangeCause, TimeChanged};

/// The gestures' sounds, made once at startup.
#[derive(Resource)]
pub(super) struct GestureBank(HashMap<Gesture, Handle<AudioSource>>);

impl GestureBank {
    fn get(&self, g: Gesture) -> Option<Handle<AudioSource>> {
        self.0.get(&g).cloned()
    }
}

pub(super) fn make_bank(mut sources: ResMut<Assets<AudioSource>>, mut commands: Commands) {
    let bank = Gesture::ALL
        .iter()
        .map(|&g| (g, sources.add(super::source_from(&synth::gesture(g)))))
        .collect();
    commands.insert_resource(GestureBank(bank));
}

/// Each gesture's level (dB): the launch stands out once, the rest stay in the background.
pub fn level_db(g: Gesture) -> f32 {
    match g {
        Gesture::Launch => -4.0,
        Gesture::Dive | Gesture::Climb => -9.0,
        Gesture::Shutter => -10.0,
        Gesture::Tick => -16.0,
        Gesture::Plunge => -7.0,
        Gesture::Emerge => -9.0,
        Gesture::Stroke => -17.0,
    }
}

pub(super) fn play<C: Resource>(channel: &AudioChannel<C>, bank: &GestureBank, g: Gesture) {
    if let Some(sound) = bank.get(g) {
        channel.play(sound).with_volume(level_db(g));
    }
}

/// Consecutive frames the globe must stay interactive without [`GroundWarmUp`] before playing the
/// opening sound, covering the frame where `Interactive` flips on before `GroundWarmUp` is flushed.
const LAUNCH_SETTLE_FRAMES: u32 = 2;

/// Whether the globe is ready for [`Gesture::Launch`]: interactive and not held by
/// [`GroundWarmUp`].
pub fn launch_ready(globe: Option<&GlobeRenderStatus>, ground: Option<&GroundWarmUp>) -> bool {
    globe.is_some_and(|status| matches!(*status, GlobeRenderStatus::Interactive { .. }))
        && ground.is_none()
}

/// The launch's gust and dragonfly, once the globe is ready to use. On the web the browser holds
/// the audio until the first click or key press, so that is when it is heard.
pub(super) fn launch(
    bank: Option<Res<GestureBank>>,
    globe: Option<Res<GlobeRenderStatus>>,
    ground: Option<Res<GroundWarmUp>>,
    effects: Res<AudioChannel<Effects>>,
    mut settle: Local<u32>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    if !launch_ready(globe.as_deref(), ground.as_deref()) {
        *settle = 0;
        return;
    }
    *settle += 1;
    if *settle < LAUNCH_SETTLE_FRAMES {
        return;
    }
    if let Some(bank) = bank {
        play(&effects, &bank, Gesture::Launch);
        *done = true;
    }
}

/// The sound of a navigation phase change, if it has one: a dive's falling rush as it commits,
/// a climb's rising rush as it starts.
pub fn nav_gesture(change: &NavPhaseChanged) -> Option<Gesture> {
    match (change.from, change.to) {
        (NavPhase::Diving { .. }, NavPhase::Diving { .. })
        | (NavPhase::Climbing { .. }, NavPhase::Climbing { .. }) => None,
        (_, NavPhase::Diving { .. }) => Some(Gesture::Dive),
        (_, NavPhase::Climbing { .. }) => Some(Gesture::Climb),
        _ => None,
    }
}

pub(super) fn navigation(
    mut changes: MessageReader<NavPhaseChanged>,
    bank: Option<Res<GestureBank>>,
    effects: Res<AudioChannel<Effects>>,
) {
    let Some(bank) = bank else {
        changes.clear();
        return;
    };
    for change in changes.read() {
        if let Some(g) = nav_gesture(change) {
            play(&effects, &bank, g);
        }
    }
}

/// How many stops lie in `(from, to]` (either way round): the stops a time change passed.
pub fn stops_passed(stops: &[YearsBp], from: YearsBp, to: YearsBp) -> usize {
    let (lo, hi, from_is_lo) = if from.0 <= to.0 {
        (from.0, to.0, true)
    } else {
        (to.0, from.0, false)
    };
    stops
        .iter()
        .filter(|s| {
            if from_is_lo {
                s.0 > lo && s.0 <= hi
            } else {
                s.0 >= lo && s.0 < hi
            }
        })
        .count()
}

/// A fast drag passes many stops a frame: at most one tick this often (s).
const TICK_GAP_S: f64 = 0.06;

pub(super) fn slider_ticks(
    mut changes: MessageReader<TimeChanged>,
    bank: Option<Res<GestureBank>>,
    effects: Res<AudioChannel<Effects>>,
    time: Res<Time<Real>>,
    mut stops: Local<Vec<YearsBp>>,
    mut last: Local<f64>,
) {
    let Some(bank) = bank else {
        changes.clear();
        return;
    };
    if stops.is_empty() {
        *stops = StopCatalog::shipped()
            .stops()
            .iter()
            .map(|s| s.age)
            .collect();
    }
    let passed: usize = changes
        .read()
        .filter(|c| {
            matches!(
                c.cause,
                TimeChangeCause::Slider
                    | TimeChangeCause::SliderClick
                    | TimeChangeCause::SliderSnap
                    | TimeChangeCause::Key
            )
        })
        .map(|c| stops_passed(&stops, c.from, c.to))
        .sum();
    let now = time.elapsed_secs_f64();
    if passed > 0 && now - *last >= TICK_GAP_S {
        *last = now;
        play(&effects, &bank, Gesture::Tick);
    }
}

/// A shutter when a bug shot is taken (its sidecar named), not when its picture lands.
pub(super) fn shutter(
    shot: Option<Res<LastShot>>,
    bank: Option<Res<GestureBank>>,
    effects: Res<AudioChannel<Effects>>,
    mut heard: Local<Option<String>>,
) {
    let (Some(shot), Some(bank)) = (shot, bank) else {
        return;
    };
    let file = shot.pose.as_ref().map(|p| p.file.clone());
    if file.is_some() && file != *heard {
        play(&effects, &bank, Gesture::Shutter);
    }
    *heard = file;
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::RenderDir;

    #[test]
    fn a_dive_and_a_climb_have_their_rush_once() {
        let diving = NavPhase::Diving {
            target: RenderDir(bevy::math::DVec3::Z),
            snapshot: YearsBp(0.0),
            since_s: 0.0,
            started: false,
        };
        let climbing = NavPhase::Climbing {
            elapsed_s: 0.0,
            centre: None,
        };
        let change = |from, to| NavPhaseChanged { from, to };
        assert_eq!(
            nav_gesture(&change(NavPhase::Globe, diving)),
            Some(Gesture::Dive)
        );
        assert_eq!(nav_gesture(&change(diving, diving)), None);
        assert_eq!(
            nav_gesture(&change(NavPhase::Flying, climbing)),
            Some(Gesture::Climb)
        );
        assert_eq!(nav_gesture(&change(climbing, NavPhase::Globe)), None);
    }

    #[test]
    fn ticks_count_the_stops_passed_either_way() {
        let stops = [YearsBp(0.0), YearsBp(35.0), YearsBp(97.0), YearsBp(250.0)];
        assert_eq!(stops_passed(&stops, YearsBp(0.0), YearsBp(97.0)), 2);
        assert_eq!(stops_passed(&stops, YearsBp(97.0), YearsBp(0.0)), 2);
        assert_eq!(stops_passed(&stops, YearsBp(40.0), YearsBp(90.0)), 0);
        assert_eq!(stops_passed(&stops, YearsBp(35.0), YearsBp(35.0)), 0);
    }

    #[test]
    fn the_launch_is_the_loudest_and_the_nymphs_strokes_the_quietest() {
        let loudest = Gesture::ALL
            .into_iter()
            .max_by(|a, b| level_db(*a).total_cmp(&level_db(*b)));
        let quietest = Gesture::ALL
            .into_iter()
            .min_by(|a, b| level_db(*a).total_cmp(&level_db(*b)));
        assert_eq!(loudest, Some(Gesture::Launch));
        assert_eq!(quietest, Some(Gesture::Stroke));
    }

    #[test]
    fn the_launch_sound_waits_for_an_interactive_globe_without_ground_warmup() {
        let ready = GlobeRenderStatus::Interactive { first_frame: 1 };
        let ground = GroundWarmUp::new(crate::terrain::material::default_ground_paint());
        assert!(!launch_ready(None, None));
        assert!(!launch_ready(Some(&GlobeRenderStatus::LoadingData), None));
        assert!(!launch_ready(Some(&GlobeRenderStatus::PreparingGpu), None));
        assert!(!launch_ready(Some(&ready), Some(&ground)));
        assert!(launch_ready(Some(&ready), None));
    }
}
