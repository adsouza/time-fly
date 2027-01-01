//! Present-day tiles for the globe's tile clipmap (Plan B step 1): the globe names the tiles
//! near the fly it can show ([`GlobeTileWants`], nearest first), and this loads them into the
//! shared [`TileCache`], a few at a time, through the same checked loads as a region's tiles.
//!
//! The stream waits while a foreground region job runs (a dive, a snapshot change), whose loads
//! come first; beside a background one (the dive's approach, on the globe) it keeps one load
//! going. A tile both load is taken by whichever finishes first: the other finds it in the
//! cache (the job counts a tile the stream took as loaded).

use std::collections::HashMap;

use bevy::prelude::*;

use super::tiles::{TileCache, TileCacheWriter, tile_path};
use super::{RegionJob, TileIndex};
use crate::asset_retry::{AssetRetry, LoadStep, load_step};
use crate::clock::LoadClock;
use crate::grid_load::{CpuGrid, classify_grid_load_error, load_checked, take_grid};

/// Tiles the globe's stream loads at once.
pub const GLOBE_TILE_LOADS: usize = 4;
/// ...while a background region job (the dive's approach) loads its own: the globe keeps
/// sharpening as the fly descends, leaving most of the reads to the region.
pub const GLOBE_TILE_LOADS_BESIDE_JOB: usize = 1;

/// The tiles the globe's clipmap can show near the fly, nearest first; empty while it shows
/// none (written by the globe each frame).
#[derive(Resource, Default, Debug, Clone, PartialEq, Eq)]
pub struct GlobeTileWants(pub Vec<(u8, u8)>);

/// A tile loading for the globe.
struct PendingTile {
    key: (u8, u8),
    path: String,
    bytes: u64,
    handle: Handle<CpuGrid>,
    started_s: f64,
}

/// The globe's tile loads in flight, and the tiles that failed (left to the overview until they
/// are asked for again; a region that needs one retries it itself).
#[derive(Resource, Default)]
pub struct GlobeTileLoads {
    pending: Vec<PendingTile>,
    failed: HashMap<(u8, u8), AssetRetry>,
}

impl GlobeTileLoads {
    /// Tiles loading now.
    pub fn in_flight(&self) -> usize {
        self.pending.len()
    }
}

/// Takes in finished loads and starts the nearest wanted tiles the cache lacks.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn stream_globe_tiles(
    wants: Res<GlobeTileWants>,
    mut loads: ResMut<GlobeTileLoads>,
    mut cache: TileCacheWriter,
    index: Res<TileIndex>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    job: Option<Res<RegionJob>>,
    clock: Res<LoadClock>,
) {
    let now_s = clock.elapsed_s;
    let GlobeTileLoads { pending, failed } = &mut *loads;
    pending.retain(|tile| {
        let done = settle(tile, &server, &mut grids, &mut cache, &wants.0, now_s);
        if let Settled::Failed { passing } = done {
            let retry = failed.entry(tile.key).or_insert_with(AssetRetry::patient);
            retry.record(passing, now_s);
        }
        done == Settled::Loading
    });
    // A foreground job (a dive, a snapshot change) has the reads to itself.
    let Some(most) = load_budget(job.as_deref().map(RegionJob::is_background)) else {
        return;
    };
    let Some(manifest) = index.manifest() else {
        return;
    };
    start_wanted(
        &wants.0, pending, failed, &cache, manifest, &server, most, now_s,
    );
}

/// Starts the nearest wanted tiles the cache lacks, up to `most` loads in flight.
#[expect(
    clippy::too_many_arguments,
    reason = "the stream's state, split out of its system"
)]
fn start_wanted(
    wants: &[(u8, u8)],
    pending: &mut Vec<PendingTile>,
    failed: &mut HashMap<(u8, u8), AssetRetry>,
    cache: &TileCache,
    manifest: &super::tiles::TileManifest,
    server: &AssetServer,
    most: usize,
    now_s: f64,
) {
    for &key in wants {
        if pending.len() >= most {
            break;
        }
        if !is_new(key, cache, failed, pending, now_s) {
            continue;
        }
        let Some(tile) = start_tile(manifest, server, key, now_s) else {
            let retry = failed.entry(key).or_insert_with(AssetRetry::patient);
            retry.record(false, now_s);
            continue;
        };
        pending.push(tile);
    }
}

/// A tile neither cached nor loading, nor failed and not yet due again.
fn is_new(
    key: (u8, u8),
    cache: &TileCache,
    failed: &HashMap<(u8, u8), AssetRetry>,
    pending: &[PendingTile],
    now_s: f64,
) -> bool {
    !cache.contains(key)
        && failed.get(&key).is_none_or(|retry| retry.due(now_s))
        && !pending.iter().any(|p| p.key == key)
}

/// Where a globe tile load stands this frame.
#[derive(Debug, PartialEq, Eq)]
enum Settled {
    Loading,
    Taken,
    /// `passing`: it may load if asked for again.
    Failed {
        passing: bool,
    },
}

/// Takes a finished load into the cache, or reports it failed or still loading.
fn settle(
    tile: &PendingTile,
    server: &AssetServer,
    grids: &mut Assets<CpuGrid>,
    cache: &mut TileCacheWriter,
    wants: &[(u8, u8)],
    now_s: f64,
) -> Settled {
    match load_step(
        server,
        &tile.handle,
        tile.started_s,
        now_s,
        Some(tile.bytes),
    ) {
        LoadStep::Waiting => Settled::Loading,
        LoadStep::Loaded => take_loaded(tile, grids, cache, wants),
        LoadStep::Failed(error) => {
            warn!(tile = tile.path, %error, "globe tile unavailable; the globe keeps the overview there");
            Settled::Failed {
                passing: classify_grid_load_error(&error).retryable,
            }
        }
        LoadStep::TimedOut(_) => {
            warn!(
                tile = tile.path,
                "globe tile load timed out; the globe keeps the overview there"
            );
            Settled::Failed { passing: true }
        }
    }
}

/// Takes a loaded tile into the cache. A region job loading the same file may have taken it
/// first.
fn take_loaded(
    tile: &PendingTile,
    grids: &mut Assets<CpuGrid>,
    cache: &mut TileCacheWriter,
    wants: &[(u8, u8)],
) -> Settled {
    if let Some(grid) = take_grid(grids, &tile.handle)
        && let Err(error) = cache.insert(tile.key, grid, wants)
    {
        warn!(tile = tile.path, %error, "globe tile is invalid; the globe keeps the overview there");
        return Settled::Failed { passing: false };
    }
    Settled::Taken
}

/// How many globe tiles may load at once: none beside a foreground region job (`Some(false)`),
/// one beside a background one, otherwise [`GLOBE_TILE_LOADS`].
fn load_budget(job_is_background: Option<bool>) -> Option<usize> {
    match job_is_background {
        None => Some(GLOBE_TILE_LOADS),
        Some(true) => Some(GLOBE_TILE_LOADS_BESIDE_JOB),
        Some(false) => None,
    }
}

/// Starts loading `key`, or `None` when the manifest doesn't list it.
fn start_tile(
    manifest: &super::tiles::TileManifest,
    server: &AssetServer,
    key: (u8, u8),
    now_s: f64,
) -> Option<PendingTile> {
    let entry = manifest.tiles.get(&key)?;
    let path = manifest.payload_path(&tile_path(key.0, key.1));
    Some(PendingTile {
        key,
        handle: load_checked(server, &path, entry.settings()),
        path,
        bytes: entry.bytes,
        started_s: now_s,
    })
}

#[cfg(test)]
mod budget_tests {
    use super::*;

    #[test]
    fn a_foreground_job_stops_the_globe_tile_stream() {
        assert_eq!(load_budget(None), Some(GLOBE_TILE_LOADS));
        assert_eq!(load_budget(Some(true)), Some(GLOBE_TILE_LOADS_BESIDE_JOB));
        assert_eq!(load_budget(Some(false)), None);
    }
}
