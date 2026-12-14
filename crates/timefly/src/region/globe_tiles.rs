//! Present-day tiles for the globe's tile clipmap (Plan B step 1): the globe names the tiles
//! near the fly it can show ([`GlobeTileWants`], nearest first), and this loads them into the
//! shared [`TileCache`], a few at a time, through the same checked loads as a region's tiles.
//!
//! The stream waits while a foreground region job runs (a dive, a snapshot change), whose loads
//! come first; beside a background one (the dive's approach, on the globe) it keeps one load
//! going. A tile both load is taken by whichever finishes first: the other finds it in the
//! cache (the job counts a tile the stream took as loaded).

use std::collections::HashSet;

use bevy::prelude::*;

use super::tiles::{TileCache, tile_path};
use super::{RegionJob, TileIndex};
use crate::clock::LoadClock;
use crate::grid_load::{CpuGrid, load_checked, load_timed_out, take_grid};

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

/// The globe's tile loads in flight, and the tiles that failed this session (left to the
/// overview; a region that needs one retries it itself).
#[derive(Resource, Default)]
pub struct GlobeTileLoads {
    pending: Vec<PendingTile>,
    failed: HashSet<(u8, u8)>,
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
    mut cache: ResMut<TileCache>,
    index: Res<TileIndex>,
    server: Res<AssetServer>,
    mut grids: ResMut<Assets<CpuGrid>>,
    job: Option<Res<RegionJob>>,
    clock: Res<LoadClock>,
) {
    let now_s = clock.elapsed_s;
    let GlobeTileLoads { pending, failed } = &mut *loads;
    pending.retain(|tile| {
        let state = server.load_state(&tile.handle);
        if state.is_loaded() {
            // A region job loading the same file may have taken it first.
            if let Some(grid) = take_grid(&mut grids, &tile.handle)
                && let Err(error) = cache.insert(tile.key, grid, &wants.0)
            {
                warn!(tile = tile.path, %error, "globe tile is invalid; the globe keeps the overview there");
                failed.insert(tile.key);
            }
            return false;
        }
        if let bevy::asset::LoadState::Failed(error) = &state {
            warn!(tile = tile.path, %error, "globe tile unavailable; the globe keeps the overview there");
            failed.insert(tile.key);
            return false;
        }
        if load_timed_out(tile.started_s, now_s, Some(tile.bytes)) {
            warn!(tile = tile.path, "globe tile load timed out; the globe keeps the overview there");
            failed.insert(tile.key);
            return false;
        }
        true
    });
    // A foreground job (a dive, a snapshot change) has the reads to itself.
    let most = match job.as_deref() {
        None => GLOBE_TILE_LOADS,
        Some(job) if job.is_background() => GLOBE_TILE_LOADS_BESIDE_JOB,
        Some(_) => return,
    };
    let Some(manifest) = index.manifest() else {
        return;
    };
    for &key in &wants.0 {
        if pending.len() >= most {
            break;
        }
        if cache.contains(key) || failed.contains(&key) || pending.iter().any(|p| p.key == key) {
            continue;
        }
        let Some(entry) = manifest.tiles.get(&key) else {
            failed.insert(key);
            continue;
        };
        let path = manifest.payload_path(&tile_path(key.0, key.1));
        pending.push(PendingTile {
            key,
            handle: load_checked(&server, &path, entry.settings()),
            path,
            bytes: entry.bytes,
            started_s: now_s,
        });
    }
}
