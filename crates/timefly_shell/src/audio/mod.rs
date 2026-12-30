//! Sound (design spec §13, sound plan 2026-12-13): the game's sounds play through Kira
//! (`bevy_kira_audio`) at the player's two volumes: one for the ambient beds and the music, one
//! for every other sound (the placed loops too).
//!
//! - **Settings.** `M` mutes and unmutes, `=` and `-` step both volumes (ten steps, 70% to start),
//!   and `N` (for noise) turns the ambient beds and the music off and on while every
//!   other sound plays on. They are remembered between launches as `"sound"` in the player's
//!   settings file (`crate::settings`); `--ambient=on|off` overrides `N`'s setting for one
//!   launch. The HUD (`ui::sound_level`) shows the change for a moment. Touchscreens have a
//!   slider for each volume (`ui::sound_panel`).
//! - **Sounds made in code** ([`synth`]) need no files: the fly's bumps (`FlyBumped`, the soft
//!   tock of wood, the click of rock, the knock of a wall), louder the harder it hits, panned
//!   toward the side it struck.
//! - **Footsteps** ([`footfalls`], made in code too): the tread of every big animal as each foot
//!   lands, deeper, louder and heard from farther off the heavier it is.
//! - **Recorded sounds** are Ogg Vorbis files in `assets/sounds/`, each listed with its source,
//!   author and licence in `data/sounds/manifest.json` and credited in the Esc panel. On the web
//!   they are fetched when first played, never compiled into the wasm. A file that failed to
//!   load for a passing reason (a 503 from the host) is asked for again ([`retry`]).
//! - **Ambient beds** ([`beds`]): wind, water, the land's life and towns, mixed from what is
//!   around the fly; silent while the player has them off. They fade in over a few seconds
//!   when the first one starts (`open_ambience`).
//! - **Music** ([`music`]): an original score over the globe, pieces for the years the time slider
//!   turns to there, and a short piece for each part of the world in the clouds, kept as notes (MIDI files) and performed as they play; on and off
//!   with the ambient beds.
//! - **The game's own moments** ([`gestures`], made in code): a gust and a dragonfly darting
//!   off at launch, a rush of air on a dive or a climb, a tick as the time slider passes a
//!   stop, a shutter for a bug shot.
//! - **Under the water** ([`underwater`]): everything above is muffled, a deep hush with a few
//!   bubbles takes over, and the nymph is heard going in, kicking and coming out.
//! - **Quiet runs.** The benches, the headless tools and the capture tours make no sound
//!   ([`plays_sound`]); they don't even open the audio device.
//! - **Web.** Browsers start audio only after a click or a key press; `web_startup.js` resumes
//!   the audio context at the first one.
mod age_music;
pub mod beds;
mod cloud_music;
pub mod cues;
pub mod footfalls;
pub mod gestures;
pub mod manifest;
pub mod mix;
pub mod music;
pub mod place;
pub mod retry;
pub mod streets;
pub mod synth;
pub mod takes;
pub mod underwater;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_kira_audio::prelude::{
    AudioApp, AudioChannel, AudioControl, AudioSource, AudioTrack, AudioTween, Decibels, Frame,
    StaticSoundData, StaticSoundSettings, VolumeControlBuilder, VolumeControlHandle,
};
use std::{sync::Arc, time::Duration};

pub use cues::{Cue, Voice};
pub use footfalls::{Footfall, Tread};
pub use mix::{SoundKey, SoundKind, SoundSettings};
pub use place::{Carried, SoundAt, SoundLoop, play_at};
pub use takes::SoundTake;

use crate::fly_camera::{BumpSurface, FlyBumped};
use crate::scene::RegionCamera;

/// One-shot effects: bumps, calls, passing machines.
#[derive(Resource)]
pub struct Effects;

/// Long, looping beds: wind, water, places.
#[derive(Resource)]
pub struct Ambience;

/// What goes on sounding at one place: a train, a ship's engine, a volcano ([`SoundLoop`]).
#[derive(Resource)]
pub struct PlacedLoops;

/// Whether a launch makes sound: plain play does; the benches, headless tools and capture
/// tours don't.
pub fn plays_sound(args: &crate::args::LaunchArgs, bench: bool) -> bool {
    !bench && !args.background && !args.silent && crate::resume::saves_flight(args)
}

/// Sound in the game. Add it only when the launch [`plays_sound`].
#[derive(Default)]
pub struct SoundPlugin {
    /// `--ambient=on|off`: the ambient beds and the music this launch, over the settings file's
    /// choice.
    pub ambient: Option<bool>,
}

/// `--ambient=on|off`, for [`load_settings`].
#[derive(Resource)]
struct AmbientFlag(Option<bool>);

impl Plugin for SoundPlugin {
    #[tracing::instrument(name = "SoundPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // Each channel plays through its own track, whose volume control is the player's
        // volume: a bus, so each sound keeps its own level under it.
        let bus = || {
            let mut track = AudioTrack::new();
            let muffle = track.add_effect(underwater::open_air());
            let volume = track.add_effect(VolumeControlBuilder::new(Decibels(mix::SILENCE_DB)));
            (track, muffle, volume)
        };
        let (effects, effects_muffle, effects_volume) = bus();
        let (ambience, ambience_muffle, ambience_volume) = bus();
        let (loops, loops_muffle, loops_volume) = bus();
        // Heard in the water, so never muffled by it.
        let mut water = AudioTrack::new();
        let water_volume = water.add_effect(VolumeControlBuilder::new(Decibels(mix::SILENCE_DB)));
        let mut hush = AudioTrack::new();
        let hush_volume = hush.add_effect(VolumeControlBuilder::new(Decibels(mix::SILENCE_DB)));
        // The performer makes the music on its track; no sound is played there.
        let mut music = AudioTrack::new();
        let stand = music.add_effect(music::Performer::new());
        let music_muffle = music.add_effect(underwater::open_air());
        let music_volume = music.add_effect(VolumeControlBuilder::new(Decibels(mix::SILENCE_DB)));
        app.add_plugins(bevy_kira_audio::AudioPlugin)
            .add_audio_channel_with_track::<Effects>(effects)
            .add_audio_channel_with_track::<Ambience>(ambience)
            .add_audio_channel_with_track::<music::Music>(music)
            .add_audio_channel_with_track::<PlacedLoops>(loops)
            .add_audio_channel_with_track::<underwater::InWater>(water)
            .add_audio_channel_with_track::<underwater::Hushed>(hush)
            .insert_resource(underwater::Muffles::new([
                effects_muffle,
                ambience_muffle,
                loops_muffle,
                music_muffle,
            ]))
            .insert_resource(Buses {
                effects: effects_volume,
                ambience: ambience_volume,
                loops: loops_volume,
                music: music_volume,
                water: water_volume,
                hush: hush_volume,
                ambience_open: false,
            })
            .insert_resource(AmbientFlag(self.ambient))
            .add_message::<SoundAt>()
            .add_message::<Footfall>()
            .init_resource::<footfalls::StepBank>()
            .add_message::<crate::navigation::NavPhaseChanged>()
            .add_message::<crate::time::TimeChanged>()
            .init_resource::<place::CueBank>()
            .init_resource::<place::Loops>()
            .init_resource::<takes::Takes>()
            .init_resource::<beds::BedBank>()
            .init_resource::<beds::BedMix>()
            .init_resource::<beds::Playing>()
            .init_resource::<retry::SoundRetries>()
            .insert_resource(music::Orchestra::new(stand))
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
                    (
                        place::preload,
                        place::play_one_shots,
                        footfalls::play,
                        place::follow_carriers,
                        place::run_loops,
                        takes::load,
                        takes::run,
                    )
                        .chain(),
                    beds::preload,
                    retry::retry_failed,
                    beds::sense,
                    beds::load_wanted,
                    beds::run_beds,
                    open_ambience,
                    (
                        music::conduct,
                        music::load,
                        music::take_in,
                        music::take_places,
                        music::relieve_the_page,
                    )
                        .chain(),
                    gestures::launch,
                    gestures::navigation,
                    gestures::slider_ticks,
                    gestures::shutter,
                    (underwater::muffle, underwater::hush, underwater::moments).chain(),
                )
                    .chain(),
            );
    }
}

/// The sound settings start from the player's settings file (`crate::settings`), or the
/// defaults without one; `--ambient` decides the beds and the music for this launch.
fn load_settings(
    settings: Option<Res<crate::settings::Settings>>,
    flag: Res<AmbientFlag>,
    mut commands: Commands,
) {
    let level = settings.map(|s| s.sound.clone()).unwrap_or_default();
    let mut sound = SoundSettings::from(level);
    if let Some(ambient) = flag.0 {
        sound.ambient = ambient;
    }
    commands.insert_resource(sound);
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

/// The sound keys: `M`, `=` and `-` (or the keypad's `+` and `-`) for the level, `N` for the
/// ambient beds and the music.
const KEYS: [(KeyCode, SoundKey); 6] = [
    (KeyCode::KeyM, SoundKey::ToggleMute),
    (KeyCode::Equal, SoundKey::Louder),
    (KeyCode::NumpadAdd, SoundKey::Louder),
    (KeyCode::Minus, SoundKey::Quieter),
    (KeyCode::NumpadSubtract, SoundKey::Quieter),
    (KeyCode::KeyN, SoundKey::ToggleAmbient),
];

/// Held, these make a key a shortcut of the browser's or the system's (Ctrl and `-` zooms a page).
const SHORTCUT_KEYS: [KeyCode; 6] = [
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
];

fn sound_keys(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    focus: crate::scene::MessageFocus,
    settings: Option<ResMut<SoundSettings>>,
    file: Option<ResMut<crate::settings::Settings>>,
    store: Option<Res<crate::settings::SettingsStore>>,
) {
    let (Some(keys), Some(mut settings)) = (keys, settings) else {
        return;
    };
    if keys.any_pressed(SHORTCUT_KEYS) || focus.shown_message_has_focus() {
        return;
    }
    let pressed: Vec<SoundKey> = KEYS
        .into_iter()
        .filter(|(code, _)| keys.just_pressed(*code))
        .map(|(_, key)| key)
        .collect();
    if pressed.is_empty() {
        return;
    }
    // A key press always counts as a change, so the HUD shows the level even at a limit.
    let now = pressed.iter().fold(*settings, |s, &key| s.after(key));
    *settings = now;
    // Remembered in the settings file: only what the keys changed, so a launch's
    // `--ambient` is not saved by `M`. A lost setting is worth a warning, no more.
    let Some(mut file) = file else {
        return;
    };
    for key in pressed {
        if key == SoundKey::ToggleAmbient {
            file.sound.ambient = now.ambient;
        } else {
            file.sound.volume = now.volume;
            file.sound.muted = now.muted;
        }
        file.sound.ambient_volume = Some(now.ambient_volume);
    }
    save(&file, store.as_deref());
}

fn save(file: &crate::settings::Settings, store: Option<&crate::settings::SettingsStore>) {
    if let Some(store) = store
        && let Err(e) = store.save(file)
    {
        warn!(settings = %store.describe(), error = %e, "sound: the level was not saved");
    }
}

/// The two volumes, for the sliders (`crate::ui::sound_panel`): what they set is remembered in
/// the settings file.
#[derive(SystemParam)]
pub struct SoundLevels<'w> {
    settings: Option<ResMut<'w, SoundSettings>>,
    file: Option<ResMut<'w, crate::settings::Settings>>,
    store: Option<Res<'w, crate::settings::SettingsStore>>,
}

impl SoundLevels<'_> {
    /// How loud `kind` is, 0 to [`mix::VOLUME_STEPS`], or `None` when the launch makes no sound.
    pub fn level(&self, kind: SoundKind) -> Option<u8> {
        self.settings.as_ref().map(|s| s.level(kind))
    }

    pub fn set(&mut self, kind: SoundKind, level: u8) {
        let Some(settings) = &mut self.settings else {
            return;
        };
        let next = settings.with_level(kind, level);
        if !settings.set_if_neq(next) {
            return;
        }
        if let Some(file) = &mut self.file {
            // Kept by name, so that what this build does not know stays.
            file.sound.volume = next.volume;
            file.sound.ambient_volume = Some(next.ambient_volume);
            file.sound.muted = next.muted;
            file.sound.ambient = next.ambient;
            save(file, self.store.as_deref());
        }
    }
}

/// How long the ambience takes to fade in when the first bed starts (s).
pub const AMBIENCE_FADE_IN_S: f32 = 6.0;

/// The volume controls on the channels' tracks. The ambience's and the loops' stay silent until
/// the first bed plays, then fade in (`open_ambience`).
#[derive(Resource)]
struct Buses {
    effects: VolumeControlHandle,
    ambience: VolumeControlHandle,
    loops: VolumeControlHandle,
    music: VolumeControlHandle,
    water: VolumeControlHandle,
    hush: VolumeControlHandle,
    ambience_open: bool,
}

fn apply_volume(settings: Res<SoundSettings>, mut buses: ResMut<Buses>) {
    let effects = Decibels(settings.gain_db(SoundKind::Effects));
    let ambient = Decibels(settings.gain_db(SoundKind::Ambient));
    let tween = AudioTween::linear(Duration::from_millis(60));
    buses.effects.set_volume(effects, tween);
    buses.water.set_volume(effects, tween);
    buses.music.set_volume(ambient, tween);
    buses.hush.set_volume(ambient, tween);
    if buses.ambience_open {
        buses.loops.set_volume(effects, tween);
        buses.ambience.set_volume(ambient, tween);
    }
}

/// The ambience fades in over [`AMBIENCE_FADE_IN_S`] when the session's first bed starts
/// (owner, 2026-12-15), rather than at the beds' own 1.5 s. Kira's fades run on the audio
/// clock, so on the web, where the browser holds the sound until the first click or key, the
/// fade plays once the sound starts.
fn open_ambience(
    playing: Res<beds::Playing>,
    settings: Res<SoundSettings>,
    mut buses: ResMut<Buses>,
) {
    if buses.ambience_open || !playing.any() {
        return;
    }
    buses.ambience_open = true;
    let tween = AudioTween::linear(Duration::from_secs_f32(AMBIENCE_FADE_IN_S));
    let gain = |kind| Decibels(settings.gain_db(kind));
    buses.ambience.set_volume(gain(SoundKind::Ambient), tween);
    buses.loops.set_volume(gain(SoundKind::Effects), tween);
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
            .add_plugins(SoundPlugin::default())
            .insert_resource(crate::settings::Settings::default())
            .insert_resource(store.clone());
        app.update();
        assert!(app.world().get_resource::<SynthBank>().is_some());
        assert!(
            !app.world().resource::<Buses>().ambience_open,
            "the ambience waits, silent, for the first bed"
        );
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
        assert!(saved.sound.ambient);
        // With Ctrl or Cmd it is somebody else's shortcut.
        for key in [KeyCode::ControlLeft, KeyCode::SuperRight] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            hold(&mut app, KeyCode::Minus);
            assert_eq!(app.world().resource::<SoundSettings>().volume, 7);
        }
        // N turns the beds off and is remembered too.
        tap(&mut app, KeyCode::KeyN);
        assert!(!app.world().resource::<SoundSettings>().ambient);
        let saved = store.load().unwrap().unwrap();
        assert!(!saved.sound.ambient && saved.sound.muted);
        assert_eq!(saved.sound.ambient_volume, Some(7));
    }

    /// Presses `key` beside whatever is held.
    fn hold(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
        keys.press(key);
        app.update();
    }

    fn tap(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        keys.clear();
        keys.press(key);
        app.update();
    }

    /// `--ambient=off` silences the beds for the launch without saving it; the file's other
    /// settings still load, and `M` saves the level but not the flag's choice.
    #[test]
    fn the_flag_beats_the_file_for_one_launch() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::settings::SettingsStore::File(dir.path().join("settings.json"));
        let mut file = crate::settings::Settings::default();
        file.sound.volume = 4;
        store.save(&file).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<FlyBumped>()
            .add_plugins(SoundPlugin {
                ambient: Some(false),
            })
            .insert_resource(file)
            .insert_resource(store.clone());
        app.update();
        let sound = *app.world().resource::<SoundSettings>();
        assert!(!sound.ambient && sound.volume == 4);
        tap(&mut app, KeyCode::KeyM);
        let saved = store.load().unwrap().unwrap();
        assert!(
            saved.sound.muted && saved.sound.ambient,
            "the flag is not saved"
        );
    }
}
