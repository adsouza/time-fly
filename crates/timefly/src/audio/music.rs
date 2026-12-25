//! The game's music, original scores that it keeps as notes, MIDI files, and performs as they are
//! heard (`timefly_score`): "Deep Time" over the globe, a piece for each stretch of the last hundred
//! thousand years there once the time slider moves ([`super::age_music`] picks it), and a short
//! piece for each part of the world in the clouds ([`super::cloud_music`] picks it and times it;
//! owner, 2026-12-22).
//!
//! - **When it plays.** Only while the player has the ambient sound on (`N`, `--ambient`): one
//!   switch for both. The globe's piece plays while the fly is over the globe; it fades out as a
//!   descent meets the cloud and comes back, from the start of the section it had reached, once a
//!   climb is clear of it. When the slider turns to another stretch of years, the piece before
//!   plays on until the next one's recordings are there, then makes way for it. A flight taken up
//!   again, or one to a shared view or the player's own place ([`ResumeDescent`]), has the piece
//!   of the place it goes to all the way down (owner, 2026-12-22: it was silent).
//! - **The instruments** are short recordings of single notes in `assets/sounds/score/`, fetched
//!   a few at a time, and only if the music would be heard. The globe's are asked for once the
//!   globe is up, so that they compete with neither its own files nor a dive's, and only for the
//!   piece that is to play. A cloud's piece needs a few hundred kilobytes, which are asked for as
//!   soon as it is known where the fly is going. The recordings of "Deep Time" are kept; of the
//!   others, only those of one cloud's piece and one age's. A launch with the ambient sound
//!   off, or with no audio device, never fetches any.
//! - **On the web** the loading screen has music of its own, a recording that the page plays
//!   (`packaging/web/loading-music.js`); [`relieve_the_page`] ends it as this music starts.
//! - **Who plays.** A [`Performer`] sits on the music's track as an effect and writes the sound on
//!   Kira's audio thread. It has a chair for "Deep Time", one for the cloud's piece and two that
//!   the ages' take in turn, so that one can fade while another starts. The game hands it [`Player`]s and names the piece
//!   to be heard through the [`Stand`]; the volume is the track's, as the other channels' is.
use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_kira_audio::prelude::{AudioEffect, AudioSource, Effect, Frame, Info};
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{RenderDir, render_to_geo};
use timefly_core::settlement::world_parts::{WorldPart, world_part};
use timefly_flow::navigate::NavPhase;
use timefly_score::bank::{self, Bank, Recording};
use timefly_score::player::{FADE_OUT_S, MAKE_WAY_S, Player};
use timefly_score::score::{DEEP_TIME, Score};
use timefly_score::synth::BLOCK;
use timefly_score::{ages, clouds};

use super::age_music::Watch;
use super::cloud_music::{self, Interlude};
use super::mix::{SoundKind, SoundSettings};
use super::retry::SoundRetries;
use crate::application::view::GlobeRenderStatus;
use crate::navigation::{Navigation, ResumeDescent};
use crate::region::{ActiveRegion, RegionState};
use crate::time::GlobeTime;

/// The music's channel.
#[derive(Resource)]
pub struct Music;

/// How many instrument files load at a time.
const LOADING_AT_ONCE: usize = 4;

/// Which piece a player plays: 0 is none, 1 "Deep Time", and the clouds' and the ages' follow.
type PieceId = u32;
const SILENCE: PieceId = 0;
const GLOBE: PieceId = 1;
const FIRST_AGE: PieceId = 1000;

fn cloud_piece(part: WorldPart) -> PieceId {
    GLOBE + 1 + part as PieceId
}

/// The age's piece called `name` in [`timefly_score::ages`].
fn age_piece(name: &str) -> PieceId {
    let place = ages::names().position(|n| n == name);
    FIRST_AGE + place.expect("every age has a piece (tested)") as PieceId
}

/// Whether `piece` is one that plays over the globe.
fn for_the_globe(piece: PieceId) -> bool {
    piece == GLOBE || piece >= FIRST_AGE
}

/// The performer's chairs: "Deep Time"'s, the cloud's piece's, and two for the ages'.
const CHAIRS: usize = 4;
const GLOBE_CHAIR: usize = 0;
const CLOUD_CHAIR: usize = 1;
const AGE_CHAIRS: [usize; 2] = [2, 3];

/// A player, the piece it plays and the sample rate it was made for.
struct Seated {
    piece: PieceId,
    rate: u32,
    player: Box<Player>,
}

/// One of the performer's chairs, as the game reaches it.
#[derive(Default)]
struct Chair {
    /// A player on its way to the performer.
    coming: Mutex<Option<Seated>>,
    /// The one that left for it, for the game to free: the audio thread must not.
    gone: Mutex<Option<Seated>>,
}

/// What the game and the audio thread share.
#[derive(Default)]
pub(super) struct Stand {
    /// The piece that should be heard ([`SILENCE`] for none).
    wanted: AtomicU32,
    /// The audio device's sample rate, or 0 without a device.
    rate: AtomicU32,
    chairs: [Chair; CHAIRS],
}

impl Stand {
    /// Sends `next` to `chair`, in place of one still waiting for it.
    fn seat(&self, chair: usize, next: Seated) {
        let chair = &self.chairs[chair];
        let passed_over = chair.coming.lock().ok().map(|mut c| c.replace(next));
        // Freed out of the lock, which the audio thread also takes.
        drop(passed_over);
    }

    /// Frees the players that have left their chairs.
    fn clear_up(&self) {
        for chair in &self.chairs {
            let gone = chair.gone.lock().ok().map(|mut gone| gone.take());
            drop(gone);
        }
    }
}

/// Plays the music into its track.
pub(super) struct Performer {
    stand: Arc<Stand>,
    seats: [Option<Seated>; CHAIRS],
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
            seats: std::array::from_fn(|_| None),
        }
    }

    /// Seats the players that have come, each once the one before it on its chair has died away.
    /// This never waits for the game's thread, and frees nothing.
    fn take_seats(&mut self) {
        for (chair, seat) in self.stand.chairs.iter().zip(&mut self.seats) {
            let (Ok(mut coming), Ok(mut gone)) = (chair.coming.try_lock(), chair.gone.try_lock())
            else {
                continue;
            };
            let Some(next) = &mut *coming else {
                continue;
            };
            if let Some(last) = seat {
                if (last.piece, last.rate) == (next.piece, next.rate) {
                    // Turned back to: the one who sits there takes it up again.
                    if gone.is_none() {
                        *gone = coming.take();
                    }
                    continue;
                }
                if last.piece == next.piece {
                    // The audio device changed its rate: the piece goes on from the section it
                    // had reached.
                    next.player.seek(last.player.section_s());
                } else if !last.player.stopped() {
                    continue;
                }
                if gone.is_some() {
                    continue;
                }
            }
            *gone = std::mem::replace(seat, coming.take());
        }
    }

    /// Adds the next stretch of music to `out`.
    fn play(&mut self, out: &mut [Frame]) {
        let wanted = self.stand.wanted.load(Ordering::Relaxed);
        for Seated { piece, player, .. } in self.seats.iter_mut().flatten() {
            let on = *piece == wanted;
            let makes_way = for_the_globe(*piece) && wanted != SILENCE;
            player.die_away_over(if makes_way { MAKE_WAY_S } else { FADE_OUT_S });
            if !on && player.stopped() {
                continue;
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
}

impl Effect for Performer {
    fn init(&mut self, sample_rate: u32, _internal_buffer_size: usize) {
        self.stand.rate.store(sample_rate, Ordering::Relaxed);
    }

    fn on_change_sample_rate(&mut self, sample_rate: u32) {
        self.stand.rate.store(sample_rate, Ordering::Relaxed);
    }

    fn on_start_processing(&mut self) {
        self.take_seats();
    }

    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) {
        self.play(input);
    }
}

/// A piece the game means to play, and the recordings it takes.
struct Piece {
    id: PieceId,
    chair: usize,
    score: Arc<Score>,
    files: BTreeSet<String>,
    /// The sample rate the player on its chair was made for; 0 before there is one.
    seated_at: u32,
}

impl Piece {
    fn new(id: PieceId, chair: usize, midi: &[u8]) -> Piece {
        let score = Score::parse(midi).expect("the scores are checked by timefly_score's tests");
        Piece {
            id,
            chair,
            files: bank::files(&score),
            score: Arc::new(score),
            seated_at: 0,
        }
    }

    /// Whether its player has been sent to its chair.
    fn seated(&self) -> bool {
        self.seated_at != 0
    }
}

/// The pieces and their instruments as the files come in.
#[derive(Resource)]
pub(super) struct Orchestra {
    stand: Arc<Stand>,
    globe: Piece,
    cloud: Option<Piece>,
    /// The place and age `cloud` was picked for.
    ahead: Option<(RenderDir, YearsBp)>,
    interlude: Interlude,
    watch: Watch,
    /// The last age's piece that was ready, and one whose recordings are still coming.
    age: Option<Piece>,
    next_age: Option<Piece>,
    /// Whether the fly is in clear air over the globe with the ambient sound on.
    open_air: bool,
    /// Whether the fly descends to a saved place whose piece is not playing yet.
    piece_due: bool,
    /// The piece meant for the globe now, and the one heard until it is ready.
    meant: PieceId,
    heard: PieceId,
    loading: Vec<(String, Handle<AudioSource>)>,
    /// The recordings that have come; `None` for a file that can't be had.
    sounds: HashMap<String, Option<Arc<Recording>>>,
}

impl Orchestra {
    pub(super) fn new(stand: Arc<Stand>) -> Orchestra {
        Orchestra {
            stand,
            globe: Piece::new(GLOBE, GLOBE_CHAIR, DEEP_TIME),
            cloud: None,
            ahead: None,
            interlude: Interlude::default(),
            watch: Watch::default(),
            age: None,
            next_age: None,
            open_air: false,
            piece_due: false,
            meant: GLOBE,
            heard: SILENCE,
            loading: Vec::new(),
            sounds: HashMap::new(),
        }
    }

    /// The files now loading.
    pub(super) fn handles(&self) -> impl Iterator<Item = &Handle<AudioSource>> {
        self.loading.iter().map(|(_, handle)| handle)
    }

    fn rate(&self) -> u32 {
        self.stand.rate.load(Ordering::Relaxed)
    }

    /// Makes the piece of the part of the world at `ahead` the cloud's, and lets go of the
    /// recordings that only the one before it played.
    fn turn_to(&mut self, ahead: (RenderDir, YearsBp)) {
        if self.ahead == Some(ahead) {
            return;
        }
        self.ahead = Some(ahead);
        let part = world_part(render_to_geo(ahead.0), ahead.1);
        let id = cloud_piece(part);
        if self.cloud.as_ref().is_some_and(|piece| piece.id == id) {
            return;
        }
        let midi = clouds::midi(cloud_music::piece(part)).expect("every part has a piece (tested)");
        self.cloud = Some(Piece::new(id, CLOUD_CHAIR, midi));
        self.let_go();
    }

    /// Lets go of the recordings that no piece here plays.
    fn let_go(&mut self) {
        let pieces = [&self.cloud, &self.age, &self.next_age];
        let kept = |file: &String| {
            let mut playing = pieces.into_iter().flatten().chain([&self.globe]);
            playing.any(|piece| piece.files.contains(file))
        };
        self.sounds.retain(|file, _| kept(file));
        self.loading.retain(|(file, _)| kept(file));
    }

    /// Means the age's piece called `name` for the globe, or "Deep Time" for `None`, and says
    /// which to play there: the one before until this one is ready.
    fn turn_to_age(&mut self, name: Option<&'static str>) -> PieceId {
        let meant = name.map_or(GLOBE, age_piece);
        self.meant = meant;
        let is_meant = |piece: &Option<Piece>| piece.as_ref().is_some_and(|p| p.id == meant);
        if is_meant(&self.next_age) {
            if self.next_age.as_ref().is_some_and(Piece::seated) {
                self.age = self.next_age.take();
                self.let_go();
            }
        } else if self.next_age.take().is_some() {
            self.let_go();
        }
        if !is_meant(&self.age) && self.next_age.is_none() {
            self.next_age = name.and_then(ages::midi).map(|midi| {
                let taken = self.age.as_ref().map(|piece| piece.chair);
                let chair = AGE_CHAIRS.into_iter().find(|&chair| taken != Some(chair));
                Piece::new(meant, chair.unwrap_or(AGE_CHAIRS[0]), midi)
            });
        }
        if is_meant(&self.age) || (meant == GLOBE && self.globe.seated()) {
            self.heard = meant;
        } else if !self.open_air {
            // Back over the globe it does not start with the years before.
            self.heard = SILENCE;
        }
        self.heard
    }

    /// The next file to ask for: the cloud's before the globe's (if `globe`), which is played for
    /// longer.
    fn next_file(&self, globe: bool) -> Option<String> {
        let deep_time = (self.meant == GLOBE).then_some(&self.globe);
        let globe = self.next_age.iter().chain(deep_time).filter(|_| globe);
        self.cloud
            .iter()
            .chain(globe)
            .filter(|piece| !piece.seated())
            .flat_map(|piece| &piece.files)
            .find(|file| {
                !self.sounds.contains_key(*file) && !self.loading.iter().any(|(f, _)| f == *file)
            })
            .cloned()
    }
}

/// Whether the fly is over the globe in clear air: neither in a region nor in the cloud between
/// (owner, 2026-12-22: the music fades away once the descent meets the cloud).
fn over_the_globe(state: RegionState, nav: &Navigation) -> bool {
    state == RegionState::Globe && nav.phase == NavPhase::Globe && nav.density <= 0.0
}

/// Where the fly is and is going.
#[derive(SystemParam)]
pub(super) struct Journey<'w> {
    state: Option<Res<'w, State<RegionState>>>,
    nav: Option<Res<'w, Navigation>>,
    region: Option<Res<'w, ActiveRegion>>,
    descent: Option<Res<'w, ResumeDescent>>,
    shown: Option<Res<'w, GlobeTime>>,
}

/// Picks the piece for where the fly is and is going, and turns it on and off, by the ambient
/// sound's switch.
pub(super) fn conduct(
    settings: Res<SoundSettings>,
    journey: Journey,
    time: Res<Time<Real>>,
    mut orchestra: ResMut<Orchestra>,
) {
    let Journey {
        state: Some(state),
        nav: Some(nav),
        region,
        descent,
        shown,
    } = journey
    else {
        return;
    };
    let orchestra = &mut *orchestra;
    let now_s = time.elapsed_secs_f64();
    let shown = shown.map_or(YearsBp(0.0), |time| time.years());
    // The descent to a saved place is one wait for its region, begun over the globe, which
    // already shows that region's age.
    let saved = descent
        .as_ref()
        .map(|d| (RenderDir(d.to.dir), shown, now_s - d.elapsed_s));
    let ahead = saved
        .map(|(place, age, _)| (place, age))
        .or_else(|| cloud_music::ahead(&nav, region.as_ref().map(|r| &r.grid.spec)));
    // What plays, plays on to its end.
    if orchestra.interlude.idle()
        && let Some(ahead) = ahead
    {
        orchestra.turn_to(ahead);
    }
    orchestra.open_air = settings.ambient && saved.is_none() && over_the_globe(*state.get(), &nav);
    let age = orchestra.watch.piece(shown, now_s);
    let over_globe = orchestra.turn_to_age(age);
    let ready = orchestra.cloud.as_ref().filter(|p| p.seated());
    let in_cloud = orchestra.interlude.plays(
        saved.map_or(nav.reconstruct_since, |(_, _, since_s)| Some(since_s)),
        now_s,
        settings.ambient && ready.is_some(),
    );
    orchestra.piece_due = saved.is_some() && !in_cloud;
    let wanted = match ready {
        _ if !settings.ambient => SILENCE,
        _ if orchestra.open_air => over_globe,
        Some(piece) if in_cloud => piece.id,
        _ => SILENCE,
    };
    orchestra.stand.wanted.store(wanted, Ordering::Relaxed);
}

/// Asks for the instruments' files, a few at a time, while the music is wanted and could be heard.
pub(super) fn load(
    settings: Res<SoundSettings>,
    globe: Option<Res<GlobeRenderStatus>>,
    server: Res<AssetServer>,
    mut orchestra: ResMut<Orchestra>,
) {
    if settings.level(SoundKind::Ambient) == 0 || orchestra.rate() == 0 {
        return;
    }
    let up = globe.is_some_and(|g| matches!(*g, GlobeRenderStatus::Interactive { .. }));
    let globe = up && orchestra.open_air;
    while orchestra.loading.len() < LOADING_AT_ONCE
        && let Some(file) = orchestra.next_file(globe)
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
    let done = orchestra
        .loading
        .iter()
        .position(|(_, handle)| sources.contains(handle) || retries.given_up(handle));
    if let Some(i) = done {
        let (file, handle) = orchestra.loading.swap_remove(i);
        let sound = sources.remove(&handle).map(|s| Arc::new(recording(&s)));
        orchestra.sounds.insert(file, sound);
    }
}

/// A sound file as the orchestra keeps it.
fn recording(source: &AudioSource) -> Recording {
    let mono = source.sound.frames.iter().map(|f| 0.5 * (f.left + f.right));
    Recording::new(mono, source.sound.sample_rate)
}

/// Sends the performer a player for each piece whose recordings are all in, and another if the
/// audio device changes its rate.
pub(super) fn take_places(mut orchestra: ResMut<Orchestra>) {
    orchestra.stand.clear_up();
    let rate = orchestra.rate();
    let Orchestra {
        stand,
        globe,
        cloud,
        age,
        next_age,
        sounds,
        ..
    } = &mut *orchestra;
    for piece in std::iter::once(globe)
        .chain(cloud)
        .chain(age)
        .chain(next_age)
    {
        if rate == piece.seated_at || !piece.files.iter().all(|f| sounds.contains_key(f)) {
            continue;
        }
        piece.seated_at = rate;
        let bank = Bank::load(|file| sounds.get(file).cloned().flatten());
        let seated = Seated {
            piece: piece.id,
            rate,
            player: Box::new(Player::new(piece.score.clone(), bank, rate)),
        };
        stand.seat(piece.chair, seated);
    }
}

/// Whether the loading screen's music should stop: the game's own is about to be heard, or the
/// player wants none, or the fly has left the open air over the globe. On the way down to a saved
/// place it plays on until that place's piece starts.
fn done_waiting(orchestra: &Orchestra, settings: &SoundSettings, globe_up: bool) -> bool {
    let to_play = settings.level(SoundKind::Ambient) > 0;
    let waiting =
        orchestra.piece_due || (orchestra.open_air && orchestra.heard == SILENCE) || !globe_up;
    !to_play || !waiting
}

/// Ends the web page's loading music, once, when the game has no more need of it.
pub(super) fn relieve_the_page(
    orchestra: Res<Orchestra>,
    settings: Res<SoundSettings>,
    globe: Option<Res<GlobeRenderStatus>>,
    mut done: Local<bool>,
) {
    let up = globe.is_some_and(|g| matches!(*g, GlobeRenderStatus::Interactive { .. }));
    if *done || !done_waiting(&orchestra, &settings, up) {
        return;
    }
    *done = true;
    #[cfg(target_arch = "wasm32")]
    {
        #[wasm_bindgen::prelude::wasm_bindgen(module = "/src/web_startup.js")]
        extern "C" {
            #[wasm_bindgen::prelude::wasm_bindgen(js_name = endLoadingMusic)]
            fn end_loading_music();
        }
        end_loading_music();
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

    /// Every piece's instrument files.
    fn every_file() -> BTreeSet<String> {
        clouds::names()
            .filter_map(clouds::midi)
            .chain(ages::names().filter_map(ages::midi))
            .chain([DEEP_TIME])
            .flat_map(|midi| bank::files(&Score::parse(midi).unwrap()))
            .collect()
    }

    /// The game over the globe, with an audio device at [`RATE`] and one short note for every
    /// instrument file, which is quick to decode.
    fn over_the_globe_app(sound: SoundSettings, gone: Option<&str>) -> (App, Performer) {
        let note =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sounds/score/short_strings_79.ogg");
        let note = std::fs::read(note).unwrap();
        let files = Dir::default();
        for file in every_file().iter().filter(|f| Some(f.as_str()) != gone) {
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

    /// Runs the game until the globe's player has been sent and told to play.
    fn until_seated(app: &mut App) {
        until(app, |orchestra| orchestra.heard == GLOBE);
    }

    fn until(app: &mut App, seated: impl Fn(&Orchestra) -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while !seated(app.world().resource::<Orchestra>()) {
            assert!(std::time::Instant::now() < deadline, "the files never came");
            app.update();
            let loading = app.world().resource::<Orchestra>().loading.len();
            assert!(loading <= LOADING_AT_ONCE);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// The loudest sample of the performer's next `seconds`.
    fn loudest(performer: &mut Performer, seconds: u32) -> f32 {
        performer.take_seats();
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
    fn the_pages_music_plays_until_the_globes_is_ready_or_unwanted() {
        let on = SoundSettings::default();
        let (mut app, _performer) = over_the_globe_app(on, None);
        let done = |app: &App, settings: SoundSettings, up| {
            done_waiting(app.world().resource::<Orchestra>(), &settings, up)
        };
        app.update();
        assert!(!done(&app, on, false), "the globe is still loading");
        assert!(!done(&app, on, true), "the instruments are still coming");
        let quiet = SoundSettings {
            ambient: false,
            ..on
        };
        assert!(done(&app, quiet, false));
        assert!(done(&app, SoundSettings { muted: true, ..on }, false));
        until_seated(&mut app);
        assert!(done(&app, on, true));
        // A dive before the globe's music is ready.
        let (mut app, _performer) = over_the_globe_app(on, None);
        app.world_mut().resource_mut::<Navigation>().density = 0.1;
        app.update();
        assert!(!done(&app, on, false));
        assert!(done(&app, on, true));
    }

    #[test]
    fn it_fetches_nothing_that_would_not_be_heard() {
        let asked = |app: &mut App| {
            for _ in 0..3 {
                app.update();
            }
            let orchestra = app.world().resource::<Orchestra>();
            !orchestra.loading.is_empty() || !orchestra.sounds.is_empty()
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
        let section = performer.seats[0].as_ref().unwrap().player.section_s();
        assert!(section > 0.0);
        performer.stand.rate.store(2 * RATE, Ordering::Relaxed);
        app.update();
        performer.take_seats();
        assert_eq!(performer.seats[0].as_ref().unwrap().player.at_s(), section);
    }

    fn at(lat: f64, lon: f64) -> RenderDir {
        timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(lat, lon))
    }

    /// A dive that waits in the cloud, for ever, for the region at `target`.
    fn wait_in_the_cloud(app: &mut App, target: RenderDir, snapshot: YearsBp) {
        app.insert_resource(Navigation {
            phase: NavPhase::Diving {
                target,
                snapshot,
                since_s: 0.0,
                started: true,
            },
            density: 1.0,
            reconstruct_since: Some(-10.0),
            ..default()
        });
        app.update();
    }

    fn cloud_is(part: WorldPart) -> impl Fn(&Orchestra) -> bool {
        move |orchestra| {
            let piece = orchestra.cloud.as_ref();
            piece.is_some_and(|p| p.id == cloud_piece(part) && p.seated_at != 0)
        }
    }

    #[test]
    fn a_cloud_plays_the_piece_of_the_place_ahead_and_keeps_only_its_recordings() {
        let (mut app, mut performer) = over_the_globe_app(SoundSettings::default(), None);
        wait_in_the_cloud(&mut app, at(35.0, 135.8), YearsBp(0.0));
        until(&mut app, cloud_is(WorldPart::JapanKorea));
        app.update();
        assert!(loudest(&mut performer, 3) > 0.0);
        let orchestra = app.world().resource::<Orchestra>();
        let files = &orchestra.cloud.as_ref().unwrap().files;
        // The globe's own instruments wait for the globe.
        assert_eq!(orchestra.sounds.len(), files.len());

        // The same cloud, stuck in deep time: the first piece dies away, then the beasts' plays.
        app.world_mut().resource_mut::<Orchestra>().interlude = Interlude::default();
        wait_in_the_cloud(&mut app, at(35.0, 135.8), YearsBp(66.0e6));
        until(&mut app, cloud_is(WorldPart::Beasts));
        app.update();
        performer.take_seats();
        let seated = |p: &Performer| p.seats[1].as_ref().unwrap().piece;
        assert_eq!(seated(&performer), cloud_piece(WorldPart::JapanKorea));
        loudest(&mut performer, 4);
        performer.take_seats();
        assert_eq!(seated(&performer), cloud_piece(WorldPart::Beasts));
        assert!(performer.stand.chairs[1].gone.lock().unwrap().is_some());
        app.update();
        assert!(performer.stand.chairs[1].gone.lock().unwrap().is_none());
        assert!(loudest(&mut performer, 3) > 0.0);
        let orchestra = app.world().resource::<Orchestra>();
        let files = &orchestra.cloud.as_ref().unwrap().files;
        assert_eq!(orchestra.sounds.len(), files.len());
        assert!(files.iter().all(|f| orchestra.sounds.contains_key(f)));

        // N stops it.
        app.world_mut().resource_mut::<SoundSettings>().ambient = false;
        app.update();
        loudest(&mut performer, 4);
        assert_eq!(loudest(&mut performer, 4), 0.0);
    }

    /// A flight taken up again: its region is asked for while the fly is still over the globe, and
    /// it goes down to the saved place with that place's music.
    #[test]
    fn a_descent_to_a_saved_place_has_that_places_music_all_the_way() {
        use crate::application::placement::Arrival;
        use crate::navigation::DescentTo;
        use timefly_core::flight::resume::descent_target;

        let on = SoundSettings::default();
        let (mut app, mut performer) = over_the_globe_app(on, None);
        let kyoto = at(35.0, 135.8);
        let to = descent_target(kyoto.0, kyoto.0.any_orthonormal_vector());
        let descent = |elapsed_s| ResumeDescent {
            from: to,
            to,
            progress: 0.0,
            hold: 0.5,
            loaded_at: None,
            elapsed_s,
            arrival: Arrival::At(default()),
            to_what: DescentTo::LastFlight,
        };
        app.insert_resource(State::new(RegionState::Generating))
            .insert_resource(GlobeTime::at(YearsBp(0.0)))
            .insert_resource(descent(0.0));
        app.update();
        let page_done = |app: &App| done_waiting(app.world().resource::<Orchestra>(), &on, true);
        assert!(!page_done(&app), "the page's music plays on until then");
        until(&mut app, cloud_is(WorldPart::JapanKorea));
        app.insert_resource(descent(2.0));
        app.update();
        assert!(page_done(&app));
        assert!(loudest(&mut performer, 3) > 0.0);
        assert_eq!(sounding(&performer), [cloud_piece(WorldPart::JapanKorea)]);
        let orchestra = app.world().resource::<Orchestra>();
        let files = &orchestra.cloud.as_ref().unwrap().files;
        assert_eq!(orchestra.sounds.len(), files.len(), "only that piece's");

        // The region is in, and the fly in it: the piece ends as any cloud's does.
        app.world_mut().remove_resource::<ResumeDescent>();
        app.insert_resource(State::new(RegionState::InRegion))
            .insert_resource(Navigation {
                phase: NavPhase::Flying,
                ..default()
            });
        let ended = |app: &App| app.world().resource::<Orchestra>().interlude.idle();
        app.update();
        assert!(!ended(&app), "not a blip");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !ended(&app) {
            assert!(std::time::Instant::now() < deadline);
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        loudest(&mut performer, 4);
        assert!(sounding(&performer).is_empty());
    }

    /// The globe's piece dies away under the cloud's, and the cloud's under the globe's.
    #[test]
    fn the_two_pieces_pass_into_each_other() {
        let (mut app, mut performer) = over_the_globe_app(SoundSettings::default(), None);
        until_seated(&mut app);
        loudest(&mut performer, 5);
        let sounding = |p: &Performer| {
            let stopped = |s: &Option<Seated>| s.as_ref().is_some_and(|s| !s.player.stopped());
            [stopped(&p.seats[0]), stopped(&p.seats[1])]
        };
        assert_eq!(sounding(&performer), [true, false]);
        wait_in_the_cloud(&mut app, at(-33.9, 151.2), YearsBp(0.0));
        until(&mut app, cloud_is(WorldPart::Australia));
        app.update();
        loudest(&mut performer, 1);
        assert_eq!(sounding(&performer), [true, true]);
        loudest(&mut performer, 1);
        assert_eq!(sounding(&performer), [false, true], "it has made way");
        // Called off: the globe again, though the cloud's piece has only just begun.
        app.insert_resource(Navigation::default());
        app.update();
        loudest(&mut performer, 4);
        assert_eq!(sounding(&performer), [true, false]);
    }

    /// Moves the time slider to `year`.
    fn slide_to(app: &mut App, year: i32) {
        app.insert_resource(GlobeTime::at(YearsBp::of_year(year)));
    }

    fn heard_is(name: &'static str) -> impl Fn(&Orchestra) -> bool {
        move |orchestra| orchestra.heard == age_piece(name)
    }

    /// The pieces now making a sound.
    fn sounding(performer: &Performer) -> Vec<PieceId> {
        let seats = performer.seats.iter().flatten();
        let playing = seats.filter(|seat| !seat.player.stopped());
        playing.map(|seat| seat.piece).collect()
    }

    #[test]
    fn the_slider_turns_to_the_music_of_its_years() {
        let (mut app, mut performer) = over_the_globe_app(SoundSettings::default(), None);
        until_seated(&mut app);
        app.update();
        loudest(&mut performer, 4);
        assert_eq!(sounding(&performer), [GLOBE]);
        slide_to(&mut app, 1925);
        app.update();
        let wanted = performer.stand.wanted.load(Ordering::Relaxed);
        assert_eq!(
            wanted, GLOBE,
            "it plays on while the next one's recordings come"
        );
        until(&mut app, heard_is("hot_jazz"));
        assert!(loudest(&mut performer, 2) > 0.0);
        let jazz = age_piece("hot_jazz");
        assert_eq!(sounding(&performer), [jazz], "it has made way");

        // The next age's sits on the other chair and starts while the one before dies away.
        slide_to(&mut app, 1957);
        until(&mut app, heard_is("rock_and_roll"));
        loudest(&mut performer, 1);
        let rock = age_piece("rock_and_roll");
        assert_eq!(sounding(&performer), [jazz, rock]);
        let orchestra = app.world().resource::<Orchestra>();
        let files = &orchestra.age.as_ref().unwrap().files;
        let kept = files.union(&orchestra.globe.files).count();
        assert_eq!(orchestra.sounds.len(), kept, "1925's recordings are let go");

        // Turned back to, the band that still sits there takes it up again.
        slide_to(&mut app, 1925);
        until(&mut app, heard_is("hot_jazz"));
        let at_s = performer.seats[AGE_CHAIRS[0]]
            .as_ref()
            .unwrap()
            .player
            .at_s();
        assert!(at_s > 1.0);
        assert!(loudest(&mut performer, 2) > 0.0);
        assert_eq!(sounding(&performer), [jazz]);
        // And "Deep Time" is there at once for the ages before people.
        app.insert_resource(GlobeTime::at(YearsBp(66.0e6)));
        until(&mut app, |orchestra| orchestra.heard == GLOBE);
        loudest(&mut performer, 2);
        assert_eq!(sounding(&performer), [GLOBE]);
    }

    /// A flight resumed in the past fetches that age's music and not "Deep Time"; after a dive to
    /// another age, the globe starts with the new one.
    #[test]
    fn only_the_piece_for_the_year_shown_is_fetched_and_heard() {
        let (mut app, mut performer) = over_the_globe_app(SoundSettings::default(), None);
        slide_to(&mut app, 1857);
        until(&mut app, heard_is("drawing_room"));
        assert!(loudest(&mut performer, 4) > 0.0);
        let orchestra = app.world().resource::<Orchestra>();
        assert!(!orchestra.globe.seated());
        assert_eq!(
            orchestra.sounds.len(),
            orchestra.age.as_ref().unwrap().files.len()
        );
        assert!(done_waiting(orchestra, &SoundSettings::default(), true));

        app.world_mut().resource_mut::<Navigation>().density = 1.0;
        slide_to(&mut app, 1991);
        let since = std::time::Instant::now();
        while since.elapsed().as_secs_f64() < 0.8 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        app.world_mut().resource_mut::<Navigation>().density = 0.0;
        app.update();
        let wanted = performer.stand.wanted.load(Ordering::Relaxed);
        assert_eq!(wanted, SILENCE, "not 1857's again");
        until(&mut app, heard_is("house"));
    }
}
