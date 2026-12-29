//! Downloads the survey packs that a slim install leaves out before the fly needs them, so a place
//! it has never visited opens at once, and offline too.
//!
//! Four files at a time, always the closest to where the fly is now. They go into the cache that
//! [`super::TileReader`] reads, under the same pins, so the next launch carries on from there.
//! They stand aside while the game itself waits for a download.

use super::{InUse, asset_url, cached_or_fetch, fetch, https_agent, map_data::MapData};
use crate::{
    application::position::FlyPlace,
    asset_retry::{PATIENT_DELAYS_S, reader_failure},
    region::tiles::FileEntry,
};
use bevy::{
    asset::io::{AssetReaderError, file::FileAssetReader},
    prelude::*,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};
use timefly_core::{geo::LatLonBox, settlement::city::survey::historical_road_boxes};

const WORKERS: usize = 4;
/// Between tries once [`PATIENT_DELAYS_S`] has run out: the player may be offline for a while, or
/// GitHub may want fewer requests.
const LONG_WAIT_S: f64 = 600.0;
/// How often a worker looks whether the game still waits for a download of its own.
const STAND_ASIDE: Duration = Duration::from_millis(200);

#[derive(Clone, Debug)]
struct Pack {
    name: String,
    pin: FileEntry,
    covers: LatLonBox,
}

/// Every pack that a slim install leaves to the download, and what it covers.
fn packs(data: &MapData) -> Vec<Pack> {
    let pack = |name: String, covers| {
        let pin = data.pack(Path::new(&name))?.clone();
        Some(Pack { name, pin, covers })
    };
    let roads = historical_road_boxes()
        .enumerate()
        .filter_map(|(id, covers)| pack(format!("historical-roads/{id}.rds"), covers));
    let borders = data.pack_names().filter_map(|path| {
        let name = path.to_str()?;
        let cell = name.strip_prefix("ohm-political/")?.strip_suffix(".opm")?;
        let (x, y) = cell.split_once('-')?;
        let (west, south) = (
            f64::from(x.parse::<u8>().ok()?) * 10. - 180.,
            f64::from(y.parse::<u8>().ok()?) * 10. - 90.,
        );
        let covers = LatLonBox::new([south, south + 10.], [west, west + 10.]);
        pack(name.to_owned(), covers)
    });
    roads.chain(borders).collect()
}

#[derive(Default)]
struct State {
    /// The fly's latitude and longitude; none until a world shows it, which is also when the
    /// game's own first downloads are done.
    fly: Option<(f64, f64)>,
    left: Vec<Pack>,
    /// Failures since the last download that worked.
    failures: usize,
    resume_at: Option<Instant>,
}

/// The packs still to download, shared by the workers and the game.
#[derive(Resource, Clone, Default)]
struct Queue(Arc<(Mutex<State>, Condvar)>);

impl Queue {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn fly_to(&self, lat: f64, lon: f64) {
        let first = self.state().fly.replace((lat, lon)).is_none();
        if first {
            self.0.1.notify_all();
        }
    }

    /// Takes the pack closest to the fly, once there is a fly and no failure to wait out. None when
    /// no pack is left.
    fn next(&self) -> Option<Pack> {
        let mut state = self.state();
        loop {
            if state.left.is_empty() {
                return None;
            }
            let wait = state
                .resume_at
                .map(|at| at.saturating_duration_since(Instant::now()));
            let changed = &self.0.1;
            state = match (state.fly, wait) {
                (Some(_), Some(wait)) if !wait.is_zero() => {
                    let woken = changed.wait_timeout(state, wait);
                    woken.unwrap_or_else(PoisonError::into_inner).0
                }
                (Some((lat, lon)), _) => {
                    let far = |pack: &Pack| pack.covers.distance_km(lat, lon);
                    let left = state.left.iter().map(far).enumerate();
                    let (closest, _) = left.min_by(|a, b| a.1.total_cmp(&b.1))?;
                    return Some(state.left.swap_remove(closest));
                }
                (None, _) => changed.wait(state).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    fn worked(&self) {
        self.state().failures = 0;
    }

    /// Puts `pack` back if its failure may pass, and holds every worker for a while.
    fn failed(&self, pack: Pack, error: &AssetReaderError) {
        if !reader_failure(error).retryable {
            return;
        }
        let mut state = self.state();
        state.left.push(pack);
        let now = Instant::now();
        // The workers fail together when the connection goes: that is one failure.
        if state.resume_at.is_none_or(|at| at <= now) {
            let delay = PATIENT_DELAYS_S.get(state.failures);
            let delay = delay.copied().unwrap_or(LONG_WAIT_S);
            state.resume_at = Some(now + Duration::from_secs_f64(delay));
            state.failures += 1;
        }
    }

    /// Leaves the rest for another launch.
    fn stop(&self) {
        self.state().left.clear();
        self.0.1.notify_all();
    }

    /// Downloads packs into `cache` until none is left.
    fn work(
        &self,
        cache: &Path,
        wanted_now: &InUse,
        download: &impl Fn(&Pack) -> Result<Vec<u8>, AssetReaderError>,
    ) {
        loop {
            while wanted_now.any() {
                std::thread::sleep(STAND_ASIDE);
            }
            let Some(pack) = self.next() else { return };
            let file = cache.join(&pack.pin.sha256);
            match cached_or_fetch(Some(&file), &pack.pin, || download(&pack)) {
                // The disk is full or read-only: the rest would be lost as well.
                Ok(_) if !file.exists() => self.stop(),
                Ok(_) => self.worked(),
                Err(error) => self.failed(pack, &error),
            }
        }
    }
}

/// Those of `packs` that are neither installed in `assets` nor whole in `cache`.
fn missing(data: &MapData, packs: Vec<Pack>, assets: &Path, cache: &Path) -> Vec<Pack> {
    let here = |pack: &Pack| {
        let cached = std::fs::metadata(cache.join(&pack.pin.sha256));
        let installed =
            || !data.replaces_pack(Path::new(&pack.name)) && assets.join(&pack.name).exists();
        cached.is_ok_and(|m| m.len() == pack.pin.bytes) || installed()
    };
    packs.into_iter().filter(|pack| !here(pack)).collect()
}

pub(super) fn start(app: &mut App, cache: PathBuf, wanted_now: InUse) {
    let queue = Queue::default();
    app.insert_resource(queue.clone())
        .add_systems(Last, follow_fly);
    std::thread::spawn(move || download_missing(&queue, &cache, &wanted_now));
}

fn follow_fly(place: Option<Res<FlyPlace>>, queue: Res<Queue>) {
    if let Some(p) = place.filter(|p| p.is_changed()).and_then(|p| p.0) {
        queue.fly_to(p.lat_deg, p.lon_deg);
    }
}

#[tracing::instrument(level = "debug", skip_all)]
fn download_missing(queue: &Queue, cache: &Path, wanted_now: &InUse) {
    let assets = FileAssetReader::get_base_path().join("assets");
    let data = MapData::in_use();
    let left = missing(data, packs(data), &assets, cache);
    if left.is_empty() {
        return;
    }
    let bytes: u64 = left.iter().map(|pack| pack.pin.bytes).sum();
    info!(
        packs = left.len(),
        mb = bytes / 1_000_000,
        "downloading old roads and borders in the background"
    );
    queue.state().left = left;
    let agent = https_agent();
    let download = |pack: &Pack| {
        let url = asset_url(data, &pack.name);
        fetch(&agent, &url, pack.pin.bytes, |_| Ok(()))
    };
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| queue.work(cache, wanted_now, &download));
        }
    });
    info!("no old roads or borders left to download in the background");
}

#[cfg(test)]
mod tests;
