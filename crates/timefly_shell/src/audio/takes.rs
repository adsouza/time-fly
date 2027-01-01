//! Long recordings heard in step with what makes them ([`SoundTake`]): a subway train that comes
//! in until it stands. Heard from the middle when the fly arrives in the middle, they follow
//! their source's place and stop with it.
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, AudioTween, PlaybackState,
};
use std::collections::HashMap;
use std::time::Duration;

use super::PlacedLoops;
use super::cues::{Cue, Voice};
use super::place::{CueBank, listener, loudest};
use crate::scene::{PlantView, RegionCamera};

/// A recording that is now `since_s` seconds in, at `at_m` (region-local metres). Its owner keeps
/// both, and `voice` changes when the next recording begins.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SoundTake {
    pub voice: Voice,
    pub at_m: DVec3,
    pub since_s: f64,
}

/// At most this many sound at once, the loudest first.
const MAX_TAKES: usize = 4;
/// One that is this far (s) from where its source is starts again in step.
const ADRIFT_S: f64 = 0.7;

struct Playing {
    cue: Cue,
    handle: Handle<AudioInstance>,
    /// Where its source was in it when last looked at.
    since_s: f64,
}

/// The takes playing now, by their source.
#[derive(Resource, Default)]
pub(super) struct Takes(HashMap<Entity, Playing>);

impl Takes {
    /// The cues currently playing as takes.
    pub(super) fn active_cues(&self) -> impl Iterator<Item = Cue> + '_ {
        self.0.values().map(|p| p.cue)
    }
}

/// What to do with a take that is playing.
#[derive(Debug, PartialEq)]
enum Next {
    /// Its source stands still in time (the game is paused).
    Hold,
    Go,
    /// Stop it; another begins in its place if there is any left to hear.
    Stop,
}

/// What a take that is `position_s` in should do, when its source was `last_s` in it a frame ago
/// and is `now_s` in it now.
fn next(position_s: f64, last_s: f64, now_s: f64) -> Next {
    if (now_s - last_s).abs() < 1e-9 {
        Next::Hold
    } else if (position_s - now_s).abs() > ADRIFT_S {
        Next::Stop
    } else {
        Next::Go
    }
}

/// Fetches the subway's sounds once the fly is by a train.
pub(super) fn load(
    trains: Query<(), With<SoundTake>>,
    server: Res<AssetServer>,
    mut bank: ResMut<CueBank>,
) {
    if !trains.is_empty() && bank.first(Cue::SubwayArrive).is_none() {
        bank.load(&server, Cue::is_subway);
    }
}

#[derive(Debug, PartialEq)]
enum Toggle {
    None,
    Pause,
    Resume,
}

#[derive(Debug, PartialEq)]
enum TakeStep {
    Keep,
    Stop,
    Play { toggle: Toggle, db: f32, pan: f32 },
}

fn step_playing(
    playing: &mut Playing,
    level: Option<(f32, f32)>,
    take: Option<&SoundTake>,
    state: PlaybackState,
) -> TakeStep {
    let (Some((db, pan)), Some(take)) = (level, take) else {
        return TakeStep::Stop;
    };
    if take.voice.cue != playing.cue {
        return TakeStep::Stop;
    }
    let last_s = std::mem::replace(&mut playing.since_s, take.since_s);
    // One that has played to its end stays here, so that it doesn't begin again.
    let (position_s, held) = match state {
        PlaybackState::Playing { position } => (position, false),
        PlaybackState::Paused { position } | PlaybackState::Pausing { position } => {
            (position, true)
        }
        _ => return TakeStep::Keep,
    };
    let toggle = match (next(position_s, last_s, take.since_s), held) {
        (Next::Stop, _) => return TakeStep::Stop,
        (Next::Hold, false) => Toggle::Pause,
        (Next::Go, true) => Toggle::Resume,
        _ => Toggle::None,
    };
    TakeStep::Play { toggle, db, pan }
}

fn apply_toggle(instance: &mut AudioInstance, toggle: Toggle, steady: AudioTween) {
    match toggle {
        Toggle::Pause => {
            instance.pause(steady);
        }
        Toggle::Resume => {
            instance.resume(steady);
        }
        Toggle::None => {}
    }
}

fn apply_step(
    instance: &mut AudioInstance,
    step: TakeStep,
    fade: AudioTween,
    steady: AudioTween,
) -> bool {
    match step {
        TakeStep::Keep => true,
        TakeStep::Stop => {
            instance.stop(fade);
            false
        }
        TakeStep::Play { toggle, db, pan } => {
            apply_toggle(instance, toggle, steady);
            instance.set_decibels(db, steady);
            instance.set_panning(pan, steady);
            true
        }
    }
}

fn update_playing(
    takes: &mut Takes,
    heard: &[(Entity, f32, f32)],
    near: &Query<(Entity, &SoundTake)>,
    instances: &mut Assets<AudioInstance>,
    fade: AudioTween,
    steady: AudioTween,
) {
    takes.0.retain(|entity, playing| {
        let level = heard
            .iter()
            .find(|(e, ..)| e == entity)
            .map(|&(_, d, p)| (d, p));
        let take = near.get(*entity).ok().map(|(_, take)| take);
        let Some(mut instance) = instances.get_mut(playing.handle.id()) else {
            // Not begun yet.
            return take.is_some_and(|t| t.voice.cue == playing.cue);
        };
        let step = step_playing(playing, level, take, instance.state());
        apply_step(&mut instance, step, fade, steady)
    });
}

#[expect(clippy::too_many_arguments, reason = "helper for a Bevy system")]
fn start_take(
    (entity, db, pan): (Entity, f32, f32),
    near: &Query<(Entity, &SoundTake)>,
    sources: &Assets<AudioSource>,
    bank: &CueBank,
    takes: &mut Takes,
    channel: &AudioChannel<PlacedLoops>,
    fade: AudioTween,
    steady: AudioTween,
) {
    let Ok((_, take)) = near.get(entity) else {
        return;
    };
    let cue = take.voice.cue;
    if takes.0.contains_key(&entity) {
        return;
    }
    let Some(file) = bank.first(cue) else {
        return;
    };
    let Some(length_s) = sources.get(file).map(|s| s.sound.duration().as_secs_f64()) else {
        return;
    };
    if !(0.0..length_s - 0.3).contains(&take.since_s) {
        return;
    }
    // From its very start it has its own beginning.
    let start = if take.since_s < 0.1 { steady } else { fade };
    let handle = channel
        .play(file.clone())
        .start_from(take.since_s)
        .with_volume(db)
        .with_panning(pan)
        .fade_in(start)
        .handle();
    takes.0.insert(
        entity,
        Playing {
            cue,
            handle,
            since_s: take.since_s,
        },
    );
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn run(
    near: Query<(Entity, &SoundTake)>,
    view: Option<Res<PlantView>>,
    camera: Query<(&Camera, &GlobalTransform), With<RegionCamera>>,
    sources: Res<Assets<AudioSource>>,
    bank: Res<CueBank>,
    mut instances: ResMut<Assets<AudioInstance>>,
    mut takes: ResMut<Takes>,
    channel: Res<AudioChannel<PlacedLoops>>,
) {
    if near.is_empty() && takes.0.is_empty() {
        return;
    }
    let heard = listener(view, camera).map_or_else(Vec::new, |ear| {
        let all = near.iter();
        let heard =
            all.filter_map(|(e, s)| ear.hears(s.voice, s.at_m).map(|(db, pan)| (e, db, pan)));
        loudest(heard.collect(), MAX_TAKES)
    });
    let fade = AudioTween::linear(Duration::from_millis(250));
    let steady = AudioTween::linear(Duration::from_millis(120));
    update_playing(&mut takes, &heard, &near, &mut instances, fade, steady);
    for hit in heard {
        start_take(
            hit, &near, &sources, &bank, &mut takes, &channel, fade, steady,
        );
    }
}

/// How long (s) a train's recordings run: when it stands in the arrivals, and when an express is
/// beside the hearer. What times a train by them is `timefly_transport::subway::trains`.
pub const ARRIVE_S: f64 = 21.0;
pub const ARRIVE_OLD_S: f64 = 20.8;
pub const PASS_AT_S: f64 = 7.6;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_take_keeps_in_step_and_holds_while_the_game_does() {
        assert_eq!(next(4.0, 3.98, 4.1), Next::Go);
        assert_eq!(next(4.0, 3.9, 3.9), Next::Hold);
        // Sound goes on for a moment after the game stops: no reason to begin again.
        assert_eq!(next(5.0, 3.9, 3.9), Next::Hold);
        assert_eq!(next(4.0, 6.0, 6.1), Next::Stop);
        assert_eq!(next(4.0, 1.0, 1.1), Next::Stop);
    }

    #[test]
    fn step_playing_covers_every_state_and_transition() {
        let take = |cue, since_s| SoundTake {
            voice: Voice {
                cue,
                level_db: 0.0,
                rate: 1.0,
            },
            at_m: DVec3::ZERO,
            since_s,
        };
        let mut p = Playing {
            cue: Cue::SubwayArrive,
            handle: Handle::default(),
            since_s: 3.98,
        };
        // Missing level or take, or cue changed -> Stop.
        assert_eq!(
            step_playing(
                &mut p,
                None,
                Some(&take(Cue::SubwayArrive, 4.0)),
                PlaybackState::Playing { position: 4.0 }
            ),
            TakeStep::Stop
        );
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                None,
                PlaybackState::Playing { position: 4.0 }
            ),
            TakeStep::Stop
        );
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::Duck, 4.0)),
                PlaybackState::Playing { position: 4.0 }
            ),
            TakeStep::Stop
        );
        // Stopped / Queued -> Keep.
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::SubwayArrive, 4.0)),
                PlaybackState::Stopped
            ),
            TakeStep::Keep
        );
        // Playing + Go -> None; Playing + Hold -> Pause; Paused + Go -> Resume; Paused + Hold -> None.
        p.since_s = 3.98;
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::SubwayArrive, 4.1)),
                PlaybackState::Playing { position: 4.0 }
            ),
            TakeStep::Play {
                toggle: Toggle::None,
                db: -3.0,
                pan: 0.2
            }
        );
        p.since_s = 3.9;
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::SubwayArrive, 3.9)),
                PlaybackState::Playing { position: 4.0 }
            ),
            TakeStep::Play {
                toggle: Toggle::Pause,
                db: -3.0,
                pan: 0.2
            }
        );
        p.since_s = 3.98;
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::SubwayArrive, 4.1)),
                PlaybackState::Paused { position: 4.0 }
            ),
            TakeStep::Play {
                toggle: Toggle::Resume,
                db: -3.0,
                pan: 0.2
            }
        );
        p.since_s = 3.9;
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::SubwayArrive, 3.9)),
                PlaybackState::Pausing { position: 4.0 }
            ),
            TakeStep::Play {
                toggle: Toggle::None,
                db: -3.0,
                pan: 0.2
            }
        );
        // Jump too far -> Stop.
        p.since_s = 1.0;
        assert_eq!(
            step_playing(
                &mut p,
                Some((-3.0, 0.2)),
                Some(&take(Cue::SubwayArrive, 1.1)),
                PlaybackState::Playing { position: 4.0 }
            ),
            TakeStep::Stop
        );
    }

    #[test]
    fn run_starts_and_retains_takes_without_an_audio_device() {
        use bevy::asset::AssetPlugin;
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::biome::BiomeClass;
        use timefly_core::terrain::LodSettings;
        use timefly_core::vegetation::continent::Continent;
        use timefly_core::vegetation::place::fixtures::grid_with;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_asset::<AudioInstance>()
            .init_resource::<Takes>()
            .init_resource::<CueBank>()
            .init_resource::<AudioChannel<PlacedLoops>>()
            .add_systems(Update, run);

        // Empty near and takes -> early return.
        app.update();

        let source = super::super::source_from(&vec![0.0_f32; 44_100 * 5]);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<AudioSource>>()
            .add(source);
        app.world_mut()
            .resource_mut::<CueBank>()
            .insert(Cue::SubwayArrive, handle);
        let grid = std::sync::Arc::new(grid_with(
            geo_to_render(latlon_to_geo(40.75, -73.99)),
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Americas,
            0,
            |_, _| 0.0,
        ));
        app.insert_resource(PlantView {
            grid,
            camera_local_m: DVec3::ZERO,
            heading: bevy::math::DVec2::NEG_Y,
            settings: LodSettings::region(),
        });
        app.world_mut()
            .spawn((RegionCamera, Camera::default(), GlobalTransform::IDENTITY));
        let voice = |cue| Voice {
            cue,
            level_db: 0.0,
            rate: 1.0,
        };
        let e_early = app
            .world_mut()
            .spawn(SoundTake {
                voice: voice(Cue::SubwayArrive),
                at_m: DVec3::ZERO,
                since_s: 0.05,
            })
            .id();
        let e_mid = app
            .world_mut()
            .spawn(SoundTake {
                voice: voice(Cue::SubwayArrive),
                at_m: DVec3::new(1.0, 0.0, 0.0),
                since_s: 1.5,
            })
            .id();
        // Out-of-range since_s and unloaded cue are skipped.
        app.world_mut().spawn(SoundTake {
            voice: voice(Cue::SubwayArrive),
            at_m: DVec3::ZERO,
            since_s: 99.0,
        });
        app.world_mut().spawn(SoundTake {
            voice: voice(Cue::Duck),
            at_m: DVec3::ZERO,
            since_s: 0.2,
        });

        app.update();
        assert!(app.world().resource::<Takes>().0.contains_key(&e_early));
        assert!(app.world().resource::<Takes>().0.contains_key(&e_mid));

        // Second tick keeps same cue while unbegun, drops changed cue.
        app.world_mut().entity_mut(e_mid).insert(SoundTake {
            voice: voice(Cue::Duck),
            at_m: DVec3::ZERO,
            since_s: 1.6,
        });
        app.update();
        assert!(app.world().resource::<Takes>().0.contains_key(&e_early));
        assert!(!app.world().resource::<Takes>().0.contains_key(&e_mid));
    }
}
