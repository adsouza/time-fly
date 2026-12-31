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
    takes.0.retain(|entity, playing| {
        let level = heard.iter().find(|(e, ..)| e == entity);
        let take = near.get(*entity).ok().map(|(_, take)| take);
        let Some(mut instance) = instances.get_mut(playing.handle.id()) else {
            // Not begun yet.
            return take.is_some_and(|t| t.voice.cue == playing.cue);
        };
        let (Some((_, db, pan)), Some(take)) = (level, take) else {
            instance.stop(fade);
            return false;
        };
        if take.voice.cue != playing.cue {
            instance.stop(fade);
            return false;
        }
        let last_s = std::mem::replace(&mut playing.since_s, take.since_s);
        // One that has played to its end stays here, so that it doesn't begin again.
        let (position_s, held) = match instance.state() {
            PlaybackState::Playing { position } => (position, false),
            PlaybackState::Paused { position } | PlaybackState::Pausing { position } => {
                (position, true)
            }
            _ => return true,
        };
        match next(position_s, last_s, take.since_s) {
            Next::Stop => {
                instance.stop(fade);
                return false;
            }
            Next::Hold if !held => {
                instance.pause(steady);
            }
            Next::Go if held => {
                instance.resume(steady);
            }
            Next::Hold | Next::Go => {}
        }
        instance.set_decibels(*db, steady);
        instance.set_panning(*pan, steady);
        true
    });
    for (entity, db, pan) in heard {
        let Ok((_, take)) = near.get(entity) else {
            continue;
        };
        let cue = take.voice.cue;
        if takes.0.contains_key(&entity) {
            continue;
        }
        let Some(file) = bank.first(cue) else {
            continue;
        };
        let Some(length_s) = sources.get(file).map(|s| s.sound.duration().as_secs_f64()) else {
            continue;
        };
        if !(0.0..length_s - 0.3).contains(&take.since_s) {
            continue;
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
}
