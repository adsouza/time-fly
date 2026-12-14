//! Sound (design spec §13, sound plan 2026-12-13): the game's sounds play through Kira
//! (`bevy_kira_audio`) on two channels, effects and ambience, at the player's volume.
//!
//! - **Settings.** `M` mutes and unmutes, `=` and `-` step the volume (ten steps, 70% to start).
//!   The level is remembered between launches as `"sound"` in the player's settings file
//!   (`crate::settings`), and `ui::sound_level` shows the new level for a moment.
//! - **Sounds made in code** ([`synth`]) need no files: the fly's bumps (`FlyBumped`, the soft
//!   tock of wood, the click of rock, the knock of a wall), louder the harder it hits, panned
//!   toward the side it struck.
//! - **Recorded sounds** are Ogg Vorbis files in `assets/sounds/`, each listed with its source,
//!   author and licence in `data/sounds/manifest.json` and credited in the Esc panel. On the web
//!   they are fetched when first played, never compiled into the wasm.
//! - **Ambient beds** ([`beds`]): wind, water, the land's life and towns, mixed from what is
//!   around the fly.
//! - **The game's own moments** ([`gestures`], made in code): a gust and a dragonfly darting
//!   off at launch, a rush of air on a dive or a climb, a tick as the time slider passes a
//!   stop, a shutter for a bug shot.
//! - **Quiet runs.** The benches, the headless tools and the capture tours make no sound
//!   ([`plays_sound`]); they don't even open the audio device.
//! - **Web.** Browsers start audio only after a click or a key press; `web_startup.js` resumes
//!   the audio context at the first one.
pub mod beds;
pub mod cues;
pub mod gestures;
pub mod manifest;
pub mod mix;
pub mod place;
pub mod synth;

use bevy::prelude::*;
use bevy_kira_audio::prelude::{
    AudioApp, AudioChannel, AudioControl, AudioSource, AudioTrack, AudioTween, Decibels, Frame,
    StaticSoundData, StaticSoundSettings, VolumeControlBuilder, VolumeControlHandle,
};
use std::{sync::Arc, time::Duration};

pub use cues::{Cue, Voice};
pub use mix::{SoundKey, SoundSettings};
pub use place::{Carried, SoundAt, SoundLoop, play_at};

use crate::fly_camera::{BumpSurface, FlyBumped};
use crate::terrain::view::RegionCamera;

/// One-shot effects: bumps, calls, passing machines.
#[derive(Resource)]
pub struct Effects;

/// Long, looping beds: wind, water, places.
#[derive(Resource)]
pub struct Ambience;

/// Whether a launch makes sound: plain play does; the benches, headless tools and capture
/// tours don't.
pub fn plays_sound(args: &crate::args::LaunchArgs, bench: bool) -> bool {
    !bench && !args.background && !args.silent && crate::resume::saves_flight(args)
}

/// Sound in the game. Add it only when the launch [`plays_sound`].
pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        // Each channel plays through its own track, whose volume control is the player's
        // volume: a bus, so each sound keeps its own level under it.
        let bus = || {
            let mut track = AudioTrack::new();
            let volume = track.add_effect(VolumeControlBuilder::new(Decibels(mix::SILENCE_DB)));
            (track, volume)
        };
        let (effects, effects_volume) = bus();
        let (ambience, ambience_volume) = bus();
        app.add_plugins(bevy_kira_audio::AudioPlugin)
            .add_audio_channel_with_track::<Effects>(effects)
            .add_audio_channel_with_track::<Ambience>(ambience)
            .insert_resource(Buses(vec![effects_volume, ambience_volume]))
            .add_message::<SoundAt>()
            .add_message::<crate::region::navigate::NavPhaseChanged>()
            .add_message::<crate::time::TimeChanged>()
            .init_resource::<place::CueBank>()
            .init_resource::<place::Loops>()
            .init_resource::<beds::BedBank>()
            .init_resource::<beds::BedMix>()
            .init_resource::<beds::Playing>()
            .add_systems(
                Startup,
                (load_settings, make_bank, gestures::make_bank).chain(),
            )
            .add_systems(
                Update,
                (
                    sound_keys,
                    apply_volume.run_if(resource_exists_and_changed::<SoundSettings>),
                    play_bumps,
                    place::preload,
                    place::play_one_shots,
                    place::follow_carriers,
                    place::run_loops,
                    beds::preload,
                    beds::sense,
                    beds::run_beds,
                    gestures::launch,
                    gestures::navigation,
                    gestures::slider_ticks,
                    gestures::shutter,
                )
                    .chain(),
            );
    }
}

/// The sound settings start from the player's settings file (`crate::settings`), or the
/// defaults without one.
fn load_settings(settings: Option<Res<crate::settings::Settings>>, mut commands: Commands) {
    let level = settings.map(|s| s.sound).unwrap_or_default();
    commands.insert_resource(SoundSettings::from(level));
}

/// The sounds made in code, by strike and variant.
#[derive(Resource)]
pub struct SynthBank {
    strikes: Vec<(synth::Strike, Vec<Handle<AudioSource>>)>,
}

impl SynthBank {
    fn strike(&self, kind: synth::Strike, variant: u32) -> Option<Handle<AudioSource>> {
        let (_, handles) = self.strikes.iter().find(|(k, _)| *k == kind)?;
        handles
            .get(variant as usize % handles.len().max(1))
            .cloned()
    }
}

/// A Kira sound from mono samples at [`synth::SAMPLE_RATE`].
pub fn source_from(samples: &[f32]) -> AudioSource {
    let frames: Arc<[Frame]> = samples.iter().map(|&s| Frame::from_mono(s)).collect();
    AudioSource {
        sound: StaticSoundData {
            sample_rate: synth::SAMPLE_RATE,
            frames,
            settings: StaticSoundSettings::default(),
            slice: None,
        },
    }
}

fn make_bank(mut sources: ResMut<Assets<AudioSource>>, mut commands: Commands) {
    let strikes = synth::Strike::ALL
        .iter()
        .map(|&kind| {
            let handles = (0..synth::VARIANTS)
                .map(|v| sources.add(source_from(&synth::strike(kind, v))))
                .collect();
            (kind, handles)
        })
        .collect();
    commands.insert_resource(SynthBank { strikes });
}

fn sound_keys(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    settings: Option<ResMut<SoundSettings>>,
    file: Option<ResMut<crate::settings::Settings>>,
    store: Option<Res<crate::settings::SettingsStore>>,
) {
    let (Some(keys), Some(mut settings)) = (keys, settings) else {
        return;
    };
    let pressed = [
        (KeyCode::KeyM, SoundKey::ToggleMute),
        (KeyCode::Equal, SoundKey::Louder),
        (KeyCode::NumpadAdd, SoundKey::Louder),
        (KeyCode::Minus, SoundKey::Quieter),
        (KeyCode::NumpadSubtract, SoundKey::Quieter),
    ]
    .into_iter()
    .filter(|(code, _)| keys.just_pressed(*code))
    .fold(*settings, |s, (_, key)| s.after(key));
    // A key press always counts as a change, so the HUD shows the level even at a limit.
    if keys.any_just_pressed([
        KeyCode::KeyM,
        KeyCode::Equal,
        KeyCode::NumpadAdd,
        KeyCode::Minus,
        KeyCode::NumpadSubtract,
    ]) {
        *settings = pressed;
        // Remembered in the settings file. A lost setting is worth a warning, no more.
        if let Some(mut file) = file {
            file.sound = pressed.into();
            if let Some(store) = store
                && let Err(e) = store.save(&file)
            {
                warn!(settings = %store.describe(), error = %e, "sound: the level was not saved");
            }
        }
    }
}

/// The volume controls on the channels' tracks.
#[derive(Resource)]
struct Buses(Vec<VolumeControlHandle>);

fn apply_volume(settings: Res<SoundSettings>, mut buses: ResMut<Buses>) {
    let db = settings.gain_db();
    for bus in &mut buses.0 {
        bus.set_volume(Decibels(db), AudioTween::linear(Duration::from_millis(60)));
    }
}

/// A bump's sound: its surface's strike, a variant that changes from bump to bump, as loud as
/// the speed it hit with, panned toward the obstacle.
fn play_bumps(
    mut bumps: MessageReader<FlyBumped>,
    bank: Option<Res<SynthBank>>,
    camera: Query<&GlobalTransform, With<RegionCamera>>,
    effects: Res<AudioChannel<Effects>>,
    mut count: Local<u32>,
) {
    let Some(bank) = bank else {
        bumps.clear();
        return;
    };
    let right = camera
        .iter()
        .next()
        .map_or(Vec3::X, |t| t.right().as_vec3());
    for bump in bumps.read() {
        let kind = match bump.surface {
            BumpSurface::Wood => synth::Strike::Wood,
            BumpSurface::Rock => synth::Strike::Rock,
            BumpSurface::Wall => synth::Strike::Wall,
        };
        *count = count.wrapping_add(1);
        let Some(sound) = bank.strike(kind, *count) else {
            continue;
        };
        // The normal points away from the obstacle, so the obstacle lies the other way.
        effects
            .play(sound)
            .with_volume(mix::bump_gain_db(bump.speed_mps))
            .with_panning(mix::pan(-bump.normal, right));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::LaunchArgs;

    #[test]
    fn only_plain_play_makes_sound() {
        let play = LaunchArgs::default();
        assert!(plays_sound(&play, false));
        assert!(!plays_sound(&play, true));
        let tour = LaunchArgs {
            background: true,
            ..default()
        };
        assert!(!plays_sound(&tour, false));
        let timed_tour = LaunchArgs {
            silent: true,
            ..default()
        };
        assert!(!plays_sound(&timed_tour, false));
        let bench = LaunchArgs {
            scrub_bench: true,
            ..default()
        };
        assert!(!plays_sound(&bench, false));
    }

    /// Without an audio device (as in CI) the plugin still builds, makes its bank and takes
    /// bumps and keys without panicking; a key's level is saved in the settings file.
    #[test]
    fn the_plugin_runs_without_an_audio_device() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::settings::SettingsStore::File(dir.path().join("settings.json"));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<FlyBumped>()
            .add_plugins(SoundPlugin)
            .insert_resource(crate::settings::Settings::default())
            .insert_resource(store.clone());
        app.update();
        assert!(app.world().get_resource::<SynthBank>().is_some());
        app.world_mut().write_message(FlyBumped {
            surface: BumpSurface::Rock,
            normal: Vec3::Z,
            speed_mps: 2.0,
        });
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(app.world().resource::<SoundSettings>().muted);
        let saved = store.load().unwrap().unwrap();
        assert!(saved.sound.muted && saved.sound.volume == 7);
    }
}
