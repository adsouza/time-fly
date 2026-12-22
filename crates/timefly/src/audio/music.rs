//! The music over the globe: "Deep Time", an original score (owner, 2026-12-22) that the game
//! keeps as notes, a MIDI file, and performs as it is heard (`timefly_score`).
//!
//! - **When it plays.** While the fly is over the globe and the player has the ambient sound on
//!   (`N`, `--ambient`): one switch for both. It fades out as a descent meets the cloud and
//!   comes back, from the start of the section it had reached, once a climb is clear of it.
//! - **Its instruments** are short recordings of single notes in `assets/sounds/score/`. They are
//!   asked for a few at a time once the globe is up and the music is wanted, so they compete with
//!   neither the globe's own files nor a dive's; the piece starts when the last has come. A launch
//!   with the ambient sound off, or with no audio device, never fetches them.
//! - **Who plays.** A [`Performer`] sits on the music's track as an effect and writes the sound on
//!   Kira's audio thread. The game hands it a [`Player`] and turns it on and off through the
//!   [`Stand`]; the player's volume is the track's, as the other channels' is.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy_kira_audio::prelude::{AudioEffect, AudioSource, Effect, Frame, Info};
use timefly_flow::navigate::NavPhase;
use timefly_score::bank::{self, Bank, Recording};
use timefly_score::player::Player;
use timefly_score::score::{DEEP_TIME, Score};
use timefly_score::synth::BLOCK;

use super::mix::SoundSettings;
use super::retry::SoundRetries;
use crate::application::view::GlobeRenderStatus;
use crate::region::RegionState;
use crate::region::navigate::Navigation;

/// The music's channel.
#[derive(Resource)]
pub struct Music;

/// How many instrument files load at a time.
const LOADING_AT_ONCE: usize = 4;

/// What the game and the audio thread share.
#[derive(Default)]
pub(super) struct Stand {
    /// Whether the music should be heard.
    on: AtomicBool,
    /// The audio device's sample rate, or 0 without a device.
    rate: AtomicU32,
    /// A player on its way to the performer.
    coming: Mutex<Option<Box<Player>>>,
}

/// Plays the music into its track.
pub(super) struct Performer {
    stand: Arc<Stand>,
    player: Option<Box<Player>>,
}

impl AudioEffect for Performer {
    type Handle = Arc<Stand>;

    fn build_effect(self) -> (Box<dyn Effect>, Arc<Stand>) {
        let stand = self.stand.clone();
        (Box::new(self), stand)
    }
}

impl Performer {
    pub(super) fn new() -> Performer {
        Performer {
            stand: Arc::default(),
            player: None,
        }
    }

    /// Takes the player that has come, if any. This never waits for the game's thread.
    fn take_seat(&mut self) {
        let Ok(mut coming) = self.stand.coming.try_lock() else {
            return;
        };
        if let Some(mut next) = coming.take() {
            // A second player comes only when the audio device changed its rate: it goes on from
            // the section the first had reached.
            if let Some(last) = &self.player {
                next.seek(last.section_s());
            }
            self.player = Some(next);
        }
    }

    /// Adds the next stretch of music to `out`.
    fn play(&mut self, out: &mut [Frame]) {
        let Some(player) = &mut self.player else {
            return;
        };
        let on = self.stand.on.load(Ordering::Relaxed);
        if !on && player.stopped() {
            return;
        }
        let mut music = [[0.0; 2]; BLOCK];
        for frames in out.chunks_mut(BLOCK) {
            let music = &mut music[..frames.len()];
            player.fill(music, on);
            for (frame, &mut [left, right]) in frames.iter_mut().zip(music) {
                frame.left += left;
                frame.right += right;
            }
        }
    }
}

impl Effect for Performer {
    fn init(&mut self, sample_rate: u32, _internal_buffer_size: usize) {
        self.stand.rate.store(sample_rate, Ordering::Relaxed);
    }

    fn on_change_sample_rate(&mut self, sample_rate: u32) {
        self.stand.rate.store(sample_rate, Ordering::Relaxed);
    }

    fn on_start_processing(&mut self) {
        self.take_seat();
    }

    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) {
        self.play(input);
    }
}

/// The orchestra as its files come in.
#[derive(Resource)]
pub(super) struct Orchestra {
    stand: Arc<Stand>,
    /// Files not asked for yet, the next one last.
    waiting: Vec<String>,
    loading: Vec<(String, Handle<AudioSource>)>,
    sounds: HashMap<String, Recording>,
    /// The piece and its instruments, once every file has come.
    ready: Option<(Arc<Score>, Arc<Bank>)>,
    /// The sample rate the performer's player was made for.
    seated_at: u32,
}

impl Orchestra {
    pub(super) fn new(stand: Arc<Stand>) -> Orchestra {
        let mut waiting: Vec<String> = bank::files().collect();
        waiting.reverse();
        Orchestra {
            stand,
            waiting,
            loading: Vec::new(),
            sounds: HashMap::new(),
            ready: None,
            seated_at: 0,
        }
    }

    /// The files now loading.
    pub(super) fn handles(&self) -> impl Iterator<Item = &Handle<AudioSource>> {
        self.loading.iter().map(|(_, handle)| handle)
    }

    fn rate(&self) -> u32 {
        self.stand.rate.load(Ordering::Relaxed)
    }

    fn complete(&self) -> bool {
        self.waiting.is_empty() && self.loading.is_empty()
    }
}

/// Whether the fly is over the globe in clear air: neither in a region nor in the cloud between
/// (owner, 2026-12-22: the music fades away once the descent meets the cloud).
fn over_the_globe(state: RegionState, nav: &Navigation) -> bool {
    state == RegionState::Globe && nav.phase == NavPhase::Globe && nav.density <= 0.0
}

/// Turns the music on over the globe, by the ambient sound's switch, and off elsewhere.
pub(super) fn conduct(
    settings: Res<SoundSettings>,
    state: Option<Res<State<RegionState>>>,
    nav: Option<Res<Navigation>>,
    orchestra: Res<Orchestra>,
) {
    let here = state
        .zip(nav)
        .is_some_and(|(state, nav)| over_the_globe(*state.get(), &nav));
    let on = here && settings.ambient;
    orchestra.stand.on.store(on, Ordering::Relaxed);
}

/// Asks for the instruments' files, a few at a time, while the music is wanted and could be heard.
pub(super) fn load(
    settings: Res<SoundSettings>,
    globe: Option<Res<GlobeRenderStatus>>,
    server: Res<AssetServer>,
    mut orchestra: ResMut<Orchestra>,
) {
    let up = globe.is_some_and(|g| matches!(*g, GlobeRenderStatus::Interactive { .. }));
    let wanted = orchestra.stand.on.load(Ordering::Relaxed) && settings.audible();
    if orchestra.waiting.is_empty() || !up || !wanted || orchestra.rate() == 0 {
        return;
    }
    while orchestra.loading.len() < LOADING_AT_ONCE
        && let Some(file) = orchestra.waiting.pop()
    {
        let handle = server.load(format!("sounds/score/{file}"));
        orchestra.loading.push((file, handle));
    }
}

/// Takes in the files that have come, one a frame, and lets go of each asset: the orchestra keeps
/// its own, smaller copy. A file that can't be had is done without.
pub(super) fn take_in(
    mut sources: ResMut<Assets<AudioSource>>,
    retries: Res<SoundRetries>,
    mut orchestra: ResMut<Orchestra>,
) {
    if orchestra.loading.is_empty() {
        return;
    }
    let orchestra = &mut *orchestra;
    orchestra
        .loading
        .retain(|(_, handle)| !retries.given_up(handle));
    let come = orchestra
        .loading
        .iter()
        .position(|(_, handle)| sources.contains(handle));
    if let Some(i) = come {
        let (file, handle) = orchestra.loading.swap_remove(i);
        if let Some(source) = sources.remove(&handle) {
            orchestra.sounds.insert(file, recording(&source));
        }
    }
}

/// A sound file as the orchestra keeps it.
fn recording(source: &AudioSource) -> Recording {
    let mono = source.sound.frames.iter().map(|f| 0.5 * (f.left + f.right));
    Recording::new(mono, source.sound.sample_rate)
}

/// Sends the performer a player once the orchestra is complete, and another if the audio device
/// changes its rate.
pub(super) fn take_places(mut orchestra: ResMut<Orchestra>) {
    let rate = orchestra.rate();
    if rate == orchestra.seated_at || !orchestra.complete() {
        return;
    }
    let orchestra = &mut *orchestra;
    orchestra.seated_at = rate;
    let (score, bank) = orchestra.ready.get_or_insert_with(|| {
        let score = Score::parse(DEEP_TIME).expect("the score is checked by timefly_score's tests");
        let sounds = &mut orchestra.sounds;
        (Arc::new(score), Bank::load(|file| sounds.remove(file)))
    });
    let player = Box::new(Player::new(score.clone(), bank.clone(), rate));
    if let Ok(mut coming) = orchestra.stand.coming.lock() {
        *coming = Some(player);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use bevy::asset::io::memory::{Dir, MemoryAssetReader};
    use bevy::asset::io::{AssetSourceBuilder, AssetSourceId};
    use timefly_core::flight::altitudes::CLOUD_TOP_KM;
    use timefly_core::flight::cloud::globe_density;

    use super::*;

    const RATE: u32 = 8000;

    #[test]
    fn it_plays_in_clear_air_over_the_globe() {
        let at = |altitude_km| Navigation {
            density: globe_density(altitude_km),
            ..default()
        };
        let globe = RegionState::Globe;
        assert!(over_the_globe(globe, &at(CLOUD_TOP_KM)));
        assert!(!over_the_globe(globe, &at(CLOUD_TOP_KM - 5.0)));
        assert!(!over_the_globe(RegionState::Generating, &at(CLOUD_TOP_KM)));
        let flying = Navigation {
            phase: NavPhase::Flying,
            ..default()
        };
        assert!(!over_the_globe(globe, &flying));
    }

    /// The game over the globe, with an audio device at [`RATE`] and one short note for every
    /// instrument file, which is quick to decode.
    fn over_the_globe_app(sound: SoundSettings, gone: Option<&str>) -> (App, Performer) {
        let note =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sounds/score/short_strings_79.ogg");
        let note = std::fs::read(note).unwrap();
        let files = Dir::default();
        for file in bank::files().filter(|f| Some(f.as_str()) != gone) {
            files.insert_asset(&Path::new("sounds/score").join(file), note.clone());
        }
        let performer = Performer::new();
        performer.stand.rate.store(RATE, Ordering::Relaxed);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .register_asset_source(
                AssetSourceId::Default,
                AssetSourceBuilder::new(move || {
                    Box::new(MemoryAssetReader {
                        root: files.clone(),
                    })
                }),
            )
            .add_plugins((
                AssetPlugin::default(),
                bevy::state::app::StatesPlugin,
                bevy_kira_audio::AudioPlugin,
            ))
            .init_state::<RegionState>()
            .insert_resource(sound)
            .insert_resource(Navigation::default())
            .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(Orchestra::new(performer.stand.clone()))
            .init_resource::<SoundRetries>()
            .init_resource::<super::super::place::CueBank>()
            .init_resource::<super::super::beds::BedBank>()
            .add_systems(
                Update,
                (
                    super::super::retry::retry_failed,
                    conduct,
                    load,
                    take_in,
                    take_places,
                )
                    .chain(),
            );
        (app, performer)
    }

    /// Runs the game until the player has been sent.
    fn until_seated(app: &mut App) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while app.world().resource::<Orchestra>().seated_at == 0 {
            assert!(std::time::Instant::now() < deadline, "the files never came");
            app.update();
            let loading = app.world().resource::<Orchestra>().loading.len();
            assert!(loading <= LOADING_AT_ONCE);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// The loudest sample of the performer's next `seconds`.
    fn loudest(performer: &mut Performer, seconds: u32) -> f32 {
        performer.take_seat();
        let mut out = vec![Frame::ZERO; (seconds * RATE) as usize];
        performer.play(&mut out);
        out.iter()
            .fold(0.0, |m, f| m.max(f.left.abs()).max(f.right.abs()))
    }

    #[test]
    fn it_fetches_its_instruments_then_plays_until_the_ambient_sound_is_off_or_a_dive() {
        let (mut app, mut performer) = over_the_globe_app(SoundSettings::default(), None);
        assert_eq!(loudest(&mut performer, 1), 0.0, "nobody is seated yet");
        until_seated(&mut app);
        assert!(
            app.world().resource::<Assets<AudioSource>>().is_empty(),
            "the orchestra keeps the sounds, not the assets"
        );
        assert!(loudest(&mut performer, 10) > 0.0);
        // N: it dies away and stays silent.
        app.world_mut().resource_mut::<SoundSettings>().ambient = false;
        app.update();
        loudest(&mut performer, 4);
        assert_eq!(loudest(&mut performer, 4), 0.0);
        app.world_mut().resource_mut::<SoundSettings>().ambient = true;
        app.update();
        assert!(loudest(&mut performer, 10) > 0.0, "and comes back");
        // A descent into the cloud.
        app.world_mut().resource_mut::<Navigation>().density = 0.1;
        app.update();
        loudest(&mut performer, 4);
        assert_eq!(loudest(&mut performer, 4), 0.0);
    }

    #[test]
    fn it_fetches_nothing_that_would_not_be_heard() {
        let asked = |app: &mut App| {
            for _ in 0..3 {
                app.update();
            }
            let orchestra = app.world().resource::<Orchestra>();
            orchestra.waiting.len() < bank::files().count()
        };
        let on = SoundSettings::default();
        let quiet = SoundSettings {
            ambient: false,
            ..on
        };
        let muted = SoundSettings { muted: true, ..on };
        for sound in [quiet, muted] {
            assert!(!asked(&mut over_the_globe_app(sound, None).0), "{sound:?}");
        }
        let (mut app, performer) = over_the_globe_app(on, None);
        performer.stand.rate.store(0, Ordering::Relaxed);
        assert!(!asked(&mut app), "no audio device");
        performer.stand.rate.store(RATE, Ordering::Relaxed);
        app.insert_resource(GlobeRenderStatus::LoadingData);
        assert!(!asked(&mut app), "the globe comes first");
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        assert!(asked(&mut app));
    }

    #[test]
    fn it_plays_without_a_file_that_cannot_be_had() {
        let (mut app, mut performer) =
            over_the_globe_app(SoundSettings::default(), Some("harp_38.ogg"));
        until_seated(&mut app);
        assert!(loudest(&mut performer, 10) > 0.0);
    }

    /// A new audio device at another rate gets a new player, which goes on from the same section.
    #[test]
    fn it_goes_on_when_the_audio_device_changes() {
        let (mut app, mut performer) = over_the_globe_app(SoundSettings::default(), None);
        until_seated(&mut app);
        loudest(&mut performer, 10);
        let section = performer.player.as_ref().unwrap().section_s();
        assert!(section > 0.0);
        performer.stand.rate.store(2 * RATE, Ordering::Relaxed);
        app.update();
        performer.take_seat();
        assert_eq!(performer.player.as_ref().unwrap().at_s(), section);
    }
}
