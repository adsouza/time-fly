//! Sounds placed in the region: one-shots ([`SoundAt`]) and loops ([`SoundLoop`]), heard from
//! the region camera, quieter with distance ([`mix::distance_db`]) and panned to their side.
//! Nothing plays on the globe.
//!
//! Recorded cues load once the first region is shown (on the web, fetched then), so the first
//! dive doesn't compete with the globe's downloads; a cue whose file hasn't arrived yet is
//! skipped rather than played late.
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, AudioTween, PlaybackState,
};
use std::collections::HashMap;
use std::time::Duration;

use super::cues::{Cue, Voice};
use super::mix;
use super::underwater::InWater;
use super::{Effects, PlacedLoops};
use crate::application::dive::DiveState;
use crate::application::view::Underground;
use crate::render_origin::RenderOrigin;
use crate::scene::PlantView;
use crate::scene::RegionCamera;

/// Play `voice` once from `at_m` (region-local metres). Anyone may send it; it is heard only
/// in a region, within the voice's reach, and only in a launch that makes sound.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct SoundAt {
    pub voice: Voice,
    pub at_m: DVec3,
}

/// Sends `sound` from code that has only [`Commands`] (or runs in a bare test world): it is
/// dropped where the sound messages aren't registered.
pub fn play_at(commands: &mut Commands, sound: SoundAt) {
    commands.queue(move |world: &mut World| {
        if let Some(mut sounds) = world.get_resource_mut::<Messages<SoundAt>>() {
            sounds.write(sound);
        }
    });
}

/// A source that sounds continuously while the camera is within its reach (a penguin colony,
/// a geyser's roar, a passing train). Its place is the entity's `at_m`, kept current by its
/// owner.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SoundLoop {
    pub voice: Voice,
    pub at_m: DVec3,
}

/// A [`SoundLoop`] that rides on its entity (a boat, a cable car): its place follows the
/// entity's transform, and it is silent while the entity is hidden.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Carried;

/// At most this many loops sound at once, the loudest first.
const MAX_LOOPS: usize = 6;

/// Most cues kept decoded in memory at once.
const MAX_BANKED_CUES: usize = 16;

/// The recorded cues' files, loaded lazily on demand and evicted LRU when idle.
#[derive(Resource, Default)]
pub(super) struct CueBank {
    handles: HashMap<Cue, Vec<Handle<AudioSource>>>,
    played: HashMap<Cue, (u32, f64)>,
    last_wanted: HashMap<Cue, u64>,
    tick: u64,
}

#[cfg(test)]
impl CueBank {
    pub(super) fn insert(&mut self, cue: Cue, handle: Handle<AudioSource>) {
        self.tick = self.tick.wrapping_add(1);
        self.last_wanted.insert(cue, self.tick);
        self.handles.entry(cue).or_default().push(handle);
    }
}

/// Where the sounds are heard from: the region camera, in region-local metres, and its right.
#[derive(Clone, Copy, Debug)]
pub(super) struct Listener {
    at_m: DVec3,
    right: Vec3,
}

impl Listener {
    /// One at `at_m` that faces north.
    #[cfg(test)]
    pub(super) fn at(at_m: DVec3) -> Self {
        Self {
            at_m,
            right: Vec3::X,
        }
    }

    /// The level (dB) and pan of a voice at `at_m`, or `None` when it is out of hearing.
    pub(super) fn hears(&self, voice: Voice, at_m: DVec3) -> Option<(f32, f32)> {
        let (db, pan) = self.hears_to(voice.reach_m(), at_m)?;
        Some((db + voice.level_db, pan))
    }

    /// The same for a one-shot, which carries `through_water` metres where it is given.
    fn hears_one_shot(&self, sound: &SoundAt, through_water: Option<f32>) -> Option<(f32, f32)> {
        let Some(reach_m) = through_water else {
            return self.hears(sound.voice, sound.at_m);
        };
        let (db, pan) = self.hears_to(reach_m, sound.at_m)?;
        Some((db + sound.voice.level_db, pan))
    }

    /// The same for anything at `at_m` that carries `reach_m`, at its level close by.
    pub(super) fn hears_to(&self, reach_m: f32, at_m: DVec3) -> Option<(f32, f32)> {
        let toward = (at_m - self.at_m).as_vec3();
        let db = mix::distance_db(toward.length(), reach_m)?;
        Some((db, mix::pan(toward, self.right)))
    }
}

pub(super) fn listener(
    view: Option<Res<PlantView>>,
    camera: Query<(&Camera, &GlobalTransform), With<RegionCamera>>,
) -> Option<Listener> {
    let view = view?;
    let (_, transform) = camera.iter().find(|(c, _)| c.is_active)?;
    Some(Listener {
        at_m: view.camera_local_m,
        right: transform.right().as_vec3(),
    })
}

impl CueBank {
    /// Asks for `cue`'s files if missing, and marks it most recently wanted.
    pub(super) fn request(&mut self, cue: Cue, server: &AssetServer) {
        self.tick = self.tick.wrapping_add(1);
        self.last_wanted.insert(cue, self.tick);
        self.handles.entry(cue).or_insert_with(|| {
            cue.files()
                .iter()
                .map(|f| server.load(format!("sounds/{f}")))
                .collect()
        });
    }

    /// Asks for the files of the cues that are `wanted`, but for those it has.
    pub(super) fn load(&mut self, server: &AssetServer, wanted: impl Fn(Cue) -> bool) {
        for cue in Cue::ALL {
            if wanted(cue) {
                self.request(cue, server);
            }
        }
    }

    /// Evicts least-recently-wanted cues not in `keep` until at most `max` remain.
    pub(super) fn trim(&mut self, keep: &[Cue], max: usize) {
        while self.handles.len() > max {
            let victim = self
                .handles
                .keys()
                .copied()
                .filter(|cue| !keep.contains(cue))
                .min_by_key(|cue| (self.last_wanted.get(cue).copied().unwrap_or(0), *cue as u16));
            let Some(cue) = victim else {
                break;
            };
            self.handles.remove(&cue);
            self.last_wanted.remove(&cue);
        }
    }

    /// Evicts every cue not in `keep`.
    pub(super) fn clear_except(&mut self, keep: &[Cue]) {
        self.handles.retain(|cue, _| {
            let kept = keep.contains(cue);
            if !kept {
                self.last_wanted.remove(cue);
            }
            kept
        });
    }

    /// The file of a cue that has one, once it has been asked for.
    pub(super) fn first(&self, cue: Cue) -> Option<&Handle<AudioSource>> {
        self.handles.get(&cue)?.first()
    }

    /// Every cue's file handles.
    pub(super) fn handles(&self) -> impl Iterator<Item = &Handle<AudioSource>> {
        self.handles.values().flatten()
    }

    /// The next variant of `cue` to play, if it has loaded and the cue hasn't just played.
    fn next(
        &mut self,
        cue: Cue,
        now_s: f64,
        sources: &Assets<AudioSource>,
    ) -> Option<Handle<AudioSource>> {
        let handles = self.handles.get(&cue)?;
        let (count, last) = self.played.get(&cue).copied().unwrap_or((0, f64::MIN));
        if now_s - last < cue.gap_s() {
            return None;
        }
        let handle = handles.get(count as usize % handles.len())?;
        sources.get(handle)?;
        let handle = handle.clone();
        self.played.insert(cue, (count.wrapping_add(1), now_s));
        Some(handle)
    }
}

/// Whether the listener is underground inside a station, car, mine, or dark tunnel.
fn listener_underground(underground: Option<&Underground>, at_m: DVec3) -> bool {
    underground.is_some_and(|u| u.dark) || Underground::holds(underground, at_m)
}

/// Whether `cue` at `at_m` is audible when the listener is underground.
fn audible_underground(underground: Option<&Underground>, cue: Cue, at_m: DVec3) -> bool {
    cue.is_subway() || Underground::holds(underground, at_m)
}

/// How far (m) `voice` carries to a listener in the water with it: `None` unless the nymph is
/// `submerged` and the call is made there.
fn in_water_reach_m(voice: Voice, submerged: bool) -> Option<f32> {
    voice.cue.reach_in_water_m().filter(|_| submerged)
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn play_one_shots(
    mut requests: MessageReader<SoundAt>,
    view: Option<Res<PlantView>>,
    camera: Query<(&Camera, &GlobalTransform), With<RegionCamera>>,
    time: Res<Time<Real>>,
    server: Res<AssetServer>,
    sources: Res<Assets<AudioSource>>,
    mut bank: ResMut<CueBank>,
    dive: Option<Res<DiveState>>,
    underground: Option<Res<Underground>>,
    effects: Res<AudioChannel<Effects>>,
    in_water: Res<AudioChannel<InWater>>,
) {
    let Some(ear) = listener(view, camera) else {
        requests.clear();
        return;
    };
    let under = listener_underground(underground.as_deref(), ear.at_m);
    let submerged = dive.is_some_and(|d| d.submerged());
    let now = time.elapsed_secs_f64();
    for request in requests.read() {
        if under && !audible_underground(underground.as_deref(), request.voice.cue, request.at_m) {
            continue;
        }
        let through_water = in_water_reach_m(request.voice, submerged);
        let Some((db, pan)) = ear.hears_one_shot(request, through_water) else {
            continue;
        };
        bank.request(request.voice.cue, &server);
        let Some(sound) = bank.next(request.voice.cue, now, &sources) else {
            continue;
        };
        // The sounds of the air are muffled under the water; a whale's call is made in it.
        let mut playing = match through_water {
            Some(_) => in_water.play(sound),
            None => effects.play(sound),
        };
        playing
            .with_volume(db)
            .with_panning(pan)
            .with_playback_rate(f64::from(request.voice.rate));
    }
}

/// Keeps each [`Carried`] loop at its entity (last frame's transform, a frame behind at most).
pub(super) fn follow_carriers(
    origin: Option<Res<RenderOrigin>>,
    mut carried: Query<(&mut SoundLoop, &GlobalTransform, &InheritedVisibility), With<Carried>>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (mut source, transform, visible) in &mut carried {
        source.at_m = if visible.get() {
            origin.to_local(transform.translation())
        } else {
            DVec3::INFINITY
        };
    }
}

/// The loops playing now, by their source.
#[derive(Resource, Default)]
pub(super) struct Loops(HashMap<Entity, Handle<AudioInstance>>);

/// Which sources sound: those in hearing, the loudest [`MAX_LOOPS`] (ties by entity, so the
/// choice is steady).
pub(super) fn choose_loops(heard: Vec<(Entity, f32, f32)>) -> Vec<(Entity, f32, f32)> {
    loudest(heard, MAX_LOOPS)
}

pub(super) fn loudest(mut heard: Vec<(Entity, f32, f32)>, most: usize) -> Vec<(Entity, f32, f32)> {
    heard.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    heard.truncate(most);
    heard
}

fn push_unique(keep: &mut Vec<Cue>, cue: Cue) {
    if !keep.contains(&cue) {
        keep.push(cue);
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn run_loops(
    sources_near: Query<(Entity, &SoundLoop)>,
    trains: Query<(), With<super::takes::SoundTake>>,
    takes: Option<Res<super::takes::Takes>>,
    view: Option<Res<PlantView>>,
    camera: Query<(&Camera, &GlobalTransform), With<RegionCamera>>,
    server: Res<AssetServer>,
    sources: Res<Assets<AudioSource>>,
    mut bank: ResMut<CueBank>,
    underground: Option<Res<Underground>>,
    mut instances: ResMut<Assets<AudioInstance>>,
    mut loops: ResMut<Loops>,
    channel: Res<AudioChannel<PlacedLoops>>,
) {
    let in_region = view.is_some();
    let heard = listener(view, camera).map_or_else(Vec::new, |ear| {
        let under = listener_underground(underground.as_deref(), ear.at_m);
        choose_loops(
            sources_near
                .iter()
                .filter(|(_, s)| {
                    !under || audible_underground(underground.as_deref(), s.voice.cue, s.at_m)
                })
                .filter_map(|(e, s)| ear.hears(s.voice, s.at_m).map(|(db, pan)| (e, db, pan)))
                .collect(),
        )
    });
    let fade = AudioTween::linear(Duration::from_millis(400));
    // Stop what is no longer heard (or gone).
    loops.0.retain(|entity, handle| {
        if heard.iter().any(|(e, ..)| e == entity) {
            return true;
        }
        if let Some(mut instance) = instances.get_mut(handle.id()) {
            instance.stop(fade);
        }
        false
    });
    let mut keep = Vec::new();
    if let Some(takes) = takes.as_deref() {
        for cue in takes.active_cues() {
            push_unique(&mut keep, cue);
        }
    }
    if in_region && !trains.is_empty() {
        for cue in Cue::ALL.into_iter().filter(|c| c.is_subway()) {
            push_unique(&mut keep, cue);
        }
    }
    let steady = AudioTween::linear(Duration::from_millis(120));
    for (entity, db, pan) in heard {
        let Ok((_, source)) = sources_near.get(entity) else {
            continue;
        };
        let cue = source.voice.cue;
        bank.request(cue, &server);
        push_unique(&mut keep, cue);
        if let Some(handle) = loops.0.get(&entity) {
            if let Some(mut instance) = instances.get_mut(handle.id()) {
                if instance.state() == PlaybackState::Stopped {
                    loops.0.remove(&entity);
                    continue;
                }
                instance.set_decibels(db, steady);
                instance.set_panning(pan, steady);
                instance.set_playback_rate(f64::from(source.voice.rate), steady);
            }
            continue;
        }
        let Some(files) = bank.handles.get(&cue) else {
            continue;
        };
        // Neighbouring copies of one loop start at different places and variants.
        let pick = entity.index_u32() as usize;
        let Some(file) = files.get(pick % files.len()) else {
            continue;
        };
        let Some(data) = sources.get(file) else {
            continue;
        };
        let length_s = data.sound.duration().as_secs_f64();
        let start = (f64::from(entity.index_u32() % 97) / 97.0) * length_s;
        let handle = channel
            .play(file.clone())
            .looped()
            .start_from(start)
            .with_volume(db)
            .with_panning(pan)
            .with_playback_rate(f64::from(source.voice.rate))
            .fade_in(fade)
            .handle();
        loops.0.insert(entity, handle);
    }
    if in_region {
        bank.trim(&keep, MAX_BANKED_CUES);
    } else {
        bank.clear_except(&keep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sources_in_hearing_are_heard_and_nearer_is_louder() {
        let ear = Listener {
            at_m: DVec3::ZERO,
            right: Vec3::X,
        };
        let owl = Voice::of(Cue::Owl);
        let near = ear.hears(owl, DVec3::new(10.0, 0.0, 0.0)).unwrap();
        let far = ear.hears(owl, DVec3::new(-60.0, 0.0, 0.0)).unwrap();
        assert!(near.0 > far.0);
        assert!(near.1 > 0.0 && far.1 < 0.0, "right then left");
        assert!(ear.hears(owl, DVec3::new(0.0, 0.0, 500.0)).is_none());
        let quiet = ear.hears(owl.at(-6.0), DVec3::new(10.0, 0.0, 0.0)).unwrap();
        assert!((near.0 - quiet.0 - 6.0).abs() < 1e-4);
    }

    /// A whale half a kilometre off is heard by the nymph, not by the fly over the sea; an owl's
    /// hoot carries no farther for the nymph being under.
    #[test]
    fn a_whale_is_heard_farther_off_under_the_water() {
        let ear = Listener::at(DVec3::ZERO);
        let heard = |cue, away_m, submerged| {
            let voice = Voice::of(cue);
            let at_m = DVec3::X * away_m;
            let reach = in_water_reach_m(voice, submerged);
            ear.hears_one_shot(&SoundAt { voice, at_m }, reach)
        };
        assert!(heard(Cue::Whale, 500.0, false).is_none());
        assert!(heard(Cue::Whale, 500.0, true).is_some());
        assert!(heard(Cue::Whale, 1500.0, true).is_none());
        let (over, under) = (
            heard(Cue::Whale, 100.0, false).unwrap(),
            heard(Cue::Whale, 100.0, true).unwrap(),
        );
        assert!(under.0 > over.0);
        for away_m in [20.0, 100.0] {
            assert_eq!(
                heard(Cue::Owl, away_m, true),
                heard(Cue::Owl, away_m, false)
            );
        }
    }

    #[test]
    fn the_loudest_loops_are_chosen() {
        let e = |i| Entity::from_raw_u32(i).unwrap();
        let heard: Vec<_> = (1..=10).map(|i| (e(i), -(i as f32), 0.0)).collect();
        let chosen = choose_loops(heard);
        assert_eq!(chosen.len(), MAX_LOOPS);
        assert_eq!(chosen[0].0, e(1));
        assert!(chosen.iter().all(|(_, db, _)| *db >= -(MAX_LOOPS as f32)));
    }

    #[test]
    fn underground_silences_street_sirens_while_keeping_metro_sounds() {
        use timefly_core::flight::underground::{Cavity, Room};
        let room = Room {
            ends: [DVec3::new(-10.0, -12.0, 0.0), DVec3::new(10.0, -12.0, 0.0)],
            half_width_m: 5.0,
            height_m: 4.0,
        };
        let in_station = Underground {
            stations: Cavity(vec![room]),
            ..default()
        };
        let in_car = Underground {
            car: Cavity(vec![room]),
            ..default()
        };
        let in_dark = Underground {
            dark: true,
            ..default()
        };
        let street = DVec3::new(0.0, 1.0, 0.0);
        let below = DVec3::new(0.0, -10.0, 0.0);

        // Outdoors, street siren is audible.
        assert!(!listener_underground(Some(&in_station), street));

        for (name, u) in [
            ("station", &in_station),
            ("car", &in_car),
            ("dark", &in_dark),
        ] {
            let at = if name == "dark" { street } else { below };
            assert!(listener_underground(Some(u), at), "{name}");
            assert!(!audible_underground(Some(u), Cue::Siren, street), "{name}");
            assert!(
                audible_underground(Some(u), Cue::SubwayChime, street),
                "{name}"
            );
            if name != "dark" {
                assert!(
                    audible_underground(Some(u), Cue::ElectricTrain, below),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn cue_bank_loads_lazily_and_trims_lru_protecting_active_cues() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_resource::<CueBank>();
        let server = app.world().resource::<AssetServer>().clone();
        let mut bank = app.world_mut().resource_mut::<CueBank>();
        assert!(bank.handles.is_empty());

        let cues: Vec<Cue> = Cue::ALL
            .into_iter()
            .filter(|c| !c.is_subway())
            .take(4)
            .collect();
        for &cue in &cues {
            bank.request(cue, &server);
        }
        assert_eq!(bank.handles.len(), 4);
        // Protect the oldest cue and touch the second so cues[2] is evicted first.
        bank.request(cues[1], &server);
        bank.trim(&[cues[0]], 3);
        assert!(bank.handles.contains_key(&cues[0]));
        assert!(bank.handles.contains_key(&cues[1]));
        assert!(!bank.handles.contains_key(&cues[2]));
        assert!(bank.handles.contains_key(&cues[3]));

        bank.clear_except(&[cues[0]]);
        assert_eq!(bank.handles.len(), 1);
        assert!(bank.handles.contains_key(&cues[0]));
    }

    #[test]
    fn leaving_region_releases_idle_cues() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_asset::<AudioInstance>()
            .init_resource::<CueBank>()
            .init_resource::<Loops>()
            .init_resource::<AudioChannel<PlacedLoops>>()
            .add_systems(Update, run_loops);

        let handle = app
            .world_mut()
            .resource_mut::<Assets<AudioSource>>()
            .add(super::super::source_from(&vec![0.0_f32; 1024]));
        app.world_mut()
            .resource_mut::<CueBank>()
            .insert(Cue::Owl, handle);
        // No PlantView in world -> run_loops clears idle cues.
        app.update();
        assert!(app.world().resource::<CueBank>().handles.is_empty());
    }
}
