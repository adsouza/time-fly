//! What the nymph hears (nymph mode). Under the water the sounds of the air reach it muffled: a
//! low-pass on each of the other channels closes as the froth does and closes further with the
//! depth ([`muffled_hz`]). A deep hush with a few bubbles, made in code
//! ([`synth::underwater_bed`]), plays in their place, and the plunge, the kicks of its legs and
//! its coming up are heard ([`moment`]).
use std::time::Duration;

use bevy::prelude::*;
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, AudioTween, FilterBuilder,
    FilterHandle, FilterMode, Mix,
};
use timefly_core::flight::dive::Dive;
use timefly_core::water::MAX_DEPTH_M;

use super::gestures::{self, GestureBank};
use super::synth::{self, Gesture};
use super::{Effects, SoundSettings};
use crate::application::dive::DiveState;

/// The sounds made in the water itself, which it doesn't muffle.
#[derive(Resource)]
pub struct InWater;

/// The hush under the water, one of the ambient beds.
#[derive(Resource)]
pub struct Hushed;

/// The highest pitch (Hz) that comes through from the air just below the surface...
const MUFFLED_SHALLOW_HZ: f64 = 750.0;
/// ...and from [`MAX_DEPTH_M`].
const MUFFLED_DEEP_HZ: f64 = 180.0;
/// How long the sounds of the air take to close and to open again (s).
const MUFFLE_S: f32 = 0.35;
/// The filters follow the depth in steps of this share of the pitch.
const MUFFLE_STEP: f64 = 0.04;
/// The hush's level (dB) and how long it takes to come and go (s).
const HUSH_DB: f32 = -11.0;
const HUSH_FADE_S: f32 = 0.6;

/// The highest pitch (Hz) of the air's sounds that reaches `depth_m`: lower the deeper.
pub fn muffled_hz(depth_m: f64) -> f64 {
    let share = (depth_m / MAX_DEPTH_M).clamp(0.0, 1.0);
    MUFFLED_SHALLOW_HZ * (MUFFLED_DEEP_HZ / MUFFLED_SHALLOW_HZ).powf(share.sqrt())
}

/// A channel's muffling, off.
pub(super) fn open_air() -> FilterBuilder {
    FilterBuilder::new()
        .mode(FilterMode::LowPass)
        .cutoff(MUFFLED_SHALLOW_HZ)
        .mix(Mix::DRY)
}

/// The muffling of the channels heard through the surface.
#[derive(Resource)]
pub(super) struct Muffles {
    filters: [FilterHandle; 4],
    /// The pitch they let through now; `None` in the air.
    at_hz: Option<f64>,
}

impl Muffles {
    pub(super) fn new(filters: [FilterHandle; 4]) -> Muffles {
        Muffles {
            filters,
            at_hz: None,
        }
    }
}

/// The pitch the air's sounds are held to: from the moment the froth starts to close, and until
/// it starts to clear.
pub fn muffling(state: &DiveState) -> Option<f64> {
    let depth_m = state.water.map_or(0.0, |w| w.depth_m);
    let under = state.submerged() || state.dive.closing();
    under.then(|| muffled_hz(depth_m))
}

pub(super) fn muffle(dive: Option<Res<DiveState>>, mut muffles: ResMut<Muffles>) {
    let want = dive.as_deref().and_then(muffling);
    let near = |a: f64, b: f64| (a - b).abs() < MUFFLE_STEP * b;
    if match (muffles.at_hz, want) {
        (None, None) => true,
        (Some(at), Some(want)) => near(at, want),
        _ => false,
    } {
        return;
    }
    let tween = AudioTween::linear(Duration::from_secs_f32(MUFFLE_S));
    let was_open = muffles.at_hz.is_none();
    muffles.at_hz = want;
    for filter in &mut muffles.filters {
        match want {
            Some(hz) => {
                filter.set_cutoff(hz, tween);
                if was_open {
                    filter.set_mix(Mix::WET, tween);
                }
            }
            None => filter.set_mix(Mix::DRY, tween),
        }
    }
}

/// The hush: its sound, made on the first dive, and the instance that plays.
#[derive(Default)]
pub(super) struct Hush {
    sound: Option<Handle<AudioSource>>,
    playing: Option<Handle<AudioInstance>>,
}

/// Plays the hush while the nymph is under, unless the player has the ambient beds off.
pub(super) fn hush(
    dive: Option<Res<DiveState>>,
    settings: Res<SoundSettings>,
    channel: Res<AudioChannel<Hushed>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut instances: ResMut<Assets<AudioInstance>>,
    mut hush: Local<Hush>,
) {
    let want = settings.ambient && dive.is_some_and(|d| d.submerged());
    if want == hush.playing.is_some() {
        return;
    }
    let fade = AudioTween::linear(Duration::from_secs_f32(HUSH_FADE_S));
    if let Some(playing) = hush.playing.take() {
        if let Some(mut instance) = instances.get_mut(playing.id()) {
            instance.stop(fade);
        }
        return;
    }
    let sound = hush
        .sound
        .get_or_insert_with(|| sources.add(super::source_from(&synth::underwater_bed())))
        .clone();
    let playing = channel
        .play(sound)
        .looped()
        .with_volume(HUSH_DB)
        .fade_in(fade)
        .handle();
    hush.playing = Some(playing);
}

/// The sound of the step from `was` to `now`, if it has one: going in, a kick, or coming out.
/// Being put back in the air by a jump elsewhere has none.
pub fn moment(was: &DiveState, now: &DiveState) -> Option<Gesture> {
    let begins = |dive: fn(Dive) -> bool| !dive(was.dive) && dive(now.dive);
    if begins(|d| matches!(d, Dive::GoingUnder { .. })) {
        return Some(Gesture::Plunge);
    }
    if begins(|d| matches!(d, Dive::ComingUp { .. })) {
        return Some(Gesture::Emerge);
    }
    // A stroke starts from rest, or as the last one ends.
    let (from, to) = (was.swim.stroke, now.swim.stroke);
    let kicks = now.submerged() && to > 0.0 && (from == 0.0 || to < from);
    kicks.then_some(Gesture::Stroke)
}

pub(super) fn moments(
    dive: Option<Res<DiveState>>,
    bank: Option<Res<GestureBank>>,
    effects: Res<AudioChannel<Effects>>,
    in_water: Res<AudioChannel<InWater>>,
    mut was: Local<DiveState>,
) {
    let (Some(now), Some(bank)) = (dive, bank) else {
        return;
    };
    match moment(&was, &now) {
        Some(Gesture::Stroke) => gestures::play(&in_water, &bank, Gesture::Stroke),
        Some(gesture) => gestures::play(&effects, &bank, gesture),
        None => {}
    }
    *was = *now;
}

#[cfg(test)]
mod tests {
    use timefly_core::flight::dive::Swim;

    use super::*;

    fn state(dive: Dive, stroke: f64) -> DiveState {
        DiveState {
            dive,
            swim: Swim {
                stroke,
                ..default()
            },
            ..default()
        }
    }

    const UNDER: Dive = Dive::Under { held_s: 0.0 };

    #[test]
    fn the_deeper_the_duller() {
        assert_eq!(muffled_hz(0.0), MUFFLED_SHALLOW_HZ);
        assert!((muffled_hz(MAX_DEPTH_M) - MUFFLED_DEEP_HZ).abs() < 1e-6);
        assert!(muffled_hz(3.0) < muffled_hz(1.0));
        assert_eq!(muffled_hz(-1.0), MUFFLED_SHALLOW_HZ);
    }

    #[test]
    fn the_air_is_muffled_from_the_plunge_to_the_way_up() {
        assert_eq!(muffling(&DiveState::default()), None);
        let closing = Dive::GoingUnder { elapsed_s: 0.0 };
        assert!(muffling(&state(closing, 0.0)).is_some());
        assert!(muffling(&state(UNDER, 0.0)).is_some());
    }

    /// The filters follow the depth in steps, not every frame, and let go in the air.
    #[test]
    fn the_filters_follow_the_depth_and_let_go_in_the_air() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy_kira_audio::prelude::AudioEffect;
        use timefly_core::water::{Column, Water};

        let mut world = World::new();
        let filters = std::array::from_fn(|_| open_air().build_effect().1);
        world.insert_resource(Muffles::new(filters));
        let mut heard = |dive: Option<DiveState>| {
            match dive {
                Some(dive) => world.insert_resource(dive),
                None => _ = world.remove_resource::<DiveState>(),
            }
            world.run_system_once(muffle).unwrap();
            world.resource::<Muffles>().at_hz
        };
        let down = |depth_m: f64| {
            let lake = Column {
                bed_m: 0.0,
                level_m: 40.0,
            };
            let water = crate::application::dive::WaterHere::new(lake, Water::Lake, 40.0 - depth_m);
            Some(DiveState {
                water: Some(water),
                ..state(UNDER, 0.0)
            })
        };
        assert_eq!(heard(None), None);
        assert_eq!(heard(Some(DiveState::default())), None);
        let shallow = heard(down(1.0));
        assert_eq!(shallow, Some(muffled_hz(1.0)));
        assert_eq!(heard(down(1.01)), shallow, "too small a step to hear");
        assert_eq!(heard(down(6.0)), Some(muffled_hz(6.0)));
        assert_eq!(heard(Some(DiveState::default())), None);
    }

    #[test]
    fn going_in_kicking_and_coming_out_are_heard_once_each() {
        let dry = state(Dive::default(), 0.0);
        let going = |t| state(Dive::GoingUnder { elapsed_s: t }, 0.0);
        let coming = |t| state(Dive::ComingUp { elapsed_s: t }, 0.0);
        let under = |stroke| state(UNDER, stroke);
        assert_eq!(moment(&dry, &going(0.0)), Some(Gesture::Plunge));
        assert_eq!(moment(&going(0.0), &going(0.1)), None);
        assert_eq!(moment(&going(1.0), &under(0.0)), None);
        assert_eq!(moment(&under(0.0), &under(0.1)), Some(Gesture::Stroke));
        assert_eq!(moment(&under(0.1), &under(0.2)), None);
        assert_eq!(moment(&under(0.95), &under(0.05)), Some(Gesture::Stroke));
        assert_eq!(moment(&under(0.5), &under(0.0)), None);
        assert_eq!(moment(&under(0.5), &coming(0.0)), Some(Gesture::Emerge));
        assert_eq!(moment(&under(0.5), &dry), None);
    }
}
