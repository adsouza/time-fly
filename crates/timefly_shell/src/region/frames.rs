//! CPU copies of `.tfgrid` files: the globe frames a region's coarse field reads, the tiles and
//! the overview. The globe's own frames are GPU-only images ([`crate::data::TfgridLoader`]), so
//! region generation loads the few it needs again through [`CpuGridLoader`].
//!
//! Bevy picks the loader by the requested asset type: `server.load::<CpuGrid>(path)` uses this
//! loader and `server.load::<Image>(path)` the image loader, for the same `.tfgrid` file, with
//! no label (see the Task 5 report, "Deviations").

use std::sync::Arc;

use bevy::prelude::*;

use timefly_core::formats::Grid;
use timefly_core::region::coarse::frames_needed;
#[cfg(test)]
use timefly_core::sha256::sha256_hex;
use timefly_core::surface::Timeline;

use crate::asset_retry::{LoadStep, WaitedLoad};
use crate::data::{GlobeData, describe_load_error};
pub(crate) use crate::grid_load::take_grid;
pub use crate::grid_load::{
    CpuGrid, CpuGridError, CpuGridLoader, CpuGridSettings, decode_cpu_grid,
};
use crate::grid_load::{LOAD_TIMEOUT_S, classify_grid_load_error};

/// Why loading a required timeline frame stopped the job.
#[derive(Debug, Clone, thiserror::Error)]
pub enum FrameLoadError {
    #[error("frame {frame} vanished after loading")]
    Vanished { frame: usize },
    #[error("{}", describe_load_error(path, source).trim_end())]
    Asset {
        frame: usize,
        path: String,
        source: Arc<bevy::asset::AssetLoadError>,
    },
    #[error("{path}: the load timed out after {LOAD_TIMEOUT_S:.0} s")]
    TimedOut { frame: usize, path: String },
}

/// Decoded globe frames kept between requests (ruling R11), so a snapshot change or a new
/// region at a nearby snapshot does not load and decode the same files again. At most
/// [`FRAME_CACHE_SLOTS`] files (about 0.8 MB each at the bake's cube size of 128), least
/// recently used first out; frames the current request reads are never evicted. It lives for the
/// session and is not cleared when a region is left: it is bounded, and re-entering is common.
#[derive(Resource, Default, Debug)]
pub struct FrameCache {
    revision: Option<String>,
    frames: Vec<CachedFrame>,
    clock: u64,
}

/// Frame files the [`FrameCache`] holds: a bridge snapshot reads up to four.
pub const FRAME_CACHE_SLOTS: usize = 8;

#[derive(Debug)]
struct CachedFrame {
    /// The file's image slot in `GlobeData`.
    slot: u32,
    grid: Arc<Grid>,
    last_used: u64,
}

impl FrameCache {
    /// Slot numbers have meaning only within the bake that assigned them.
    fn select_revision(&mut self, digest: &str) {
        if self.revision.as_deref() != Some(digest) {
            self.frames.clear();
            self.revision = Some(digest.to_owned());
        }
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// The cached grid of image slot `slot`, marked as just used.
    pub fn get(&mut self, slot: u32) -> Option<Arc<Grid>> {
        self.clock += 1;
        let clock = self.clock;
        self.frames.iter_mut().find(|f| f.slot == slot).map(|f| {
            f.last_used = clock;
            f.grid.clone()
        })
    }

    /// The cached grid of image slot `slot`, without marking it used (a read that must not
    /// change what the region job keeps).
    pub fn peek(&self, slot: u32) -> Option<Arc<Grid>> {
        self.frames
            .iter()
            .find(|f| f.slot == slot)
            .map(|f| f.grid.clone())
    }

    /// Adds a slot's grid, then evicts the least recently used slots outside `keep` (the current
    /// request's slots) down to [`FRAME_CACHE_SLOTS`].
    pub fn insert(&mut self, slot: u32, grid: Arc<Grid>, keep: &[u32]) {
        self.clock += 1;
        self.frames.retain(|f| f.slot != slot);
        self.frames.push(CachedFrame {
            slot,
            grid,
            last_used: self.clock,
        });
        while self.frames.len() > FRAME_CACHE_SLOTS {
            let victim = self
                .frames
                .iter()
                .enumerate()
                .filter(|(_, f)| !keep.contains(&f.slot))
                .min_by_key(|(_, f)| f.last_used)
                .map(|(i, _)| i);
            match victim {
                Some(i) => {
                    self.frames.remove(i);
                }
                None => break,
            }
        }
    }
}

/// The frame files a snapshot reads: each image slot once, with the timeline frames it serves.
fn frame_files(timeline: &Timeline, age_myr: f64) -> Vec<(u32, Vec<usize>)> {
    let mut files: Vec<(u32, Vec<usize>)> = Vec::new();
    for frame in frames_needed(timeline, age_myr) {
        let slot = timeline.frames()[frame].image_slot;
        match files.iter_mut().find(|(s, _)| *s == slot) {
            Some((_, frames)) => frames.push(frame),
            None => files.push((slot, vec![frame])),
        }
    }
    files
}

/// A frame file loading for some timeline frames (repeated files share one load).
struct PendingFrame {
    slot: u32,
    frames: Vec<usize>,
    handle: Handle<CpuGrid>,
    load: WaitedLoad,
}

/// The globe frames one snapshot's coarse field reads, from the [`FrameCache`] or loaded as
/// [`CpuGrid`]s. The region job and the continental pass each hold one; both may load the
/// same file at once (the asset server shares the load), so a load whose grid another holder
/// already took is answered from the cache.
#[cfg_attr(test, derive(Default))]
pub struct FrameLoads {
    /// The image slots this snapshot reads, kept in the [`FrameCache`].
    slots: Vec<u32>,
    pending: Vec<PendingFrame>,
    frames: Vec<Option<Arc<Grid>>>,
    fetched: u32,
}

impl FrameLoads {
    /// Starts the loads for `age_myr`'s frames that the cache does not hold (`now_s` on the
    /// [`LoadClock`](crate::clock::LoadClock)).
    pub fn start(
        globe: &GlobeData,
        age_myr: f64,
        server: &AssetServer,
        cache: &mut FrameCache,
        now_s: f64,
    ) -> FrameLoads {
        cache.select_revision(&globe.revision.manifest_sha256);
        let timeline = &globe.timeline;
        let mut frames = vec![None; timeline.frames().len()];
        let mut slots = Vec::new();
        let mut pending = Vec::new();
        for (slot, served) in frame_files(timeline, age_myr) {
            slots.push(slot);
            match cache.get(slot) {
                Some(grid) => {
                    for &f in &served {
                        frames[f] = Some(grid.clone());
                    }
                }
                None => pending.push(PendingFrame {
                    slot,
                    handle: server.load::<CpuGrid>(globe.frame_path(served[0]).clone()),
                    frames: served,
                    load: WaitedLoad::new(now_s, None),
                }),
            }
        }
        FrameLoads {
            fetched: u32::try_from(pending.len()).unwrap_or(u32::MAX),
            slots,
            pending,
            frames,
        }
    }

    /// Frame files loaded for it (not in the cache when it started).
    pub fn fetched(&self) -> u32 {
        self.fetched
    }

    /// Takes in finished loads. `Some(Ok(frames))` once every frame is in (timeline frame `i`
    /// at index `i`, `None` for frames the snapshot does not read), after which the loads are
    /// spent; `Some(Err(why))` when a frame failed, was lost or timed out
    /// ([`LOAD_TIMEOUT_S`]); `None` while loading.
    pub fn poll(
        &mut self,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        cache: &mut FrameCache,
        now_s: f64,
    ) -> Option<Result<Vec<Option<Arc<Grid>>>, FrameLoadError>> {
        let mut failure = None;
        let (slots, frames) = (&self.slots, &mut self.frames);
        self.pending.retain_mut(|p| {
            let served = &p.frames;
            let mut keep = |grid: Arc<Grid>| {
                for &f in served {
                    frames[f] = Some(grid.clone());
                }
                false
            };
            // Another holder took the shared load's grid into the cache.
            if let Some(grid) = cache.peek(p.slot) {
                return keep(grid);
            }
            let path = server.get_path(&p.handle).map(|p| p.into_owned());
            let name = || path.as_ref().map_or_else(|| "?".into(), |p| p.to_string());
            let step = p.load.step(
                server,
                &mut p.handle,
                now_s,
                |e| classify_grid_load_error(e).retryable,
                || {
                    path.clone()
                        .map_or_else(Handle::default, |p| server.load(p))
                },
            );
            match step {
                LoadStep::Loaded => match take_grid(grids, &p.handle) {
                    Some(grid) => {
                        cache.insert(p.slot, grid.clone(), slots);
                        keep(grid)
                    }
                    None => {
                        failure = Some(FrameLoadError::Vanished { frame: p.frames[0] });
                        false
                    }
                },
                LoadStep::Failed(e) => {
                    failure = Some(FrameLoadError::Asset {
                        frame: p.frames[0],
                        path: name(),
                        source: e,
                    });
                    false
                }
                LoadStep::TimedOut(_) => {
                    failure = Some(FrameLoadError::TimedOut {
                        frame: p.frames[0],
                        path: name(),
                    });
                    false
                }
                LoadStep::Waiting => true,
            }
        });
        if let Some(why) = failure {
            self.pending.clear();
            return Some(Err(why));
        }
        self.pending
            .is_empty()
            .then(|| Ok(std::mem::take(&mut self.frames)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_cache_is_bounded_lru_and_keeps_the_current_slots() {
        let grid = |v: u8| {
            Arc::new(Grid {
                kind: timefly_core::formats::GridKind::Cube,
                dtype: timefly_core::formats::DType::F16,
                channels: 1,
                width: 1,
                height: 1,
                data: vec![v; 12],
            })
        };
        let mut cache = FrameCache::default();
        for slot in 0..FRAME_CACHE_SLOTS as u32 {
            cache.insert(slot, grid(slot as u8), &[slot]);
        }
        assert_eq!(cache.len(), FRAME_CACHE_SLOTS);
        // Slot 0 is touched, so slot 1 is the least recently used.
        assert_eq!(cache.get(0).unwrap().data[0], 0);
        cache.insert(
            FRAME_CACHE_SLOTS as u32,
            grid(FRAME_CACHE_SLOTS as u8),
            &[FRAME_CACHE_SLOTS as u32],
        );
        assert_eq!(cache.len(), FRAME_CACHE_SLOTS);
        assert!(cache.get(1).is_none());
        assert!(cache.get(0).is_some());
        // The current request's slots survive even when they are the oldest.
        let mut cache = FrameCache::default();
        let keep: Vec<u32> = (0..FRAME_CACHE_SLOTS as u32 - 1).chain([99]).collect();
        for slot in 0..FRAME_CACHE_SLOTS as u32 {
            cache.insert(slot, grid(0), &[]);
        }
        cache.insert(99, grid(99), &keep);
        assert!(cache.get(FRAME_CACHE_SLOTS as u32 - 1).is_none());
        assert!(keep.iter().all(|&s| cache.get(s).is_some()));
        assert!(!cache.is_empty());
    }

    /// A valid 1 × 1 single-channel f16 lat-lon `.tfgrid`, compressed with ruzstd.
    fn tiny_tfgrid() -> Vec<u8> {
        let raw = half::f16::from_f32(12.5).to_le_bytes().to_vec();
        let z = ruzstd::encoding::compress_to_vec(
            &raw[..],
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        let mut out = b"TFGRID01".to_vec();
        out.extend_from_slice(&[1, 0, 1, 0]);
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&(z.len() as u32).to_le_bytes());
        out.extend_from_slice(&z);
        out
    }

    #[test]
    fn slot_cache_is_scoped_to_its_bake() {
        let mut cache = FrameCache::default();
        cache.select_revision("one");
        let grid = decode_cpu_grid(&tiny_tfgrid(), &CpuGridSettings::default(), "fixture").unwrap();
        cache.insert(5, Arc::new(grid.0), &[]);
        cache.select_revision("one");
        assert!(cache.peek(5).is_some());
        cache.select_revision("two");
        assert!(cache.peek(5).is_none());
    }

    #[test]
    fn checks_size_and_hash_before_decoding() {
        let bytes = tiny_tfgrid();
        let good = CpuGridSettings {
            bytes: Some(bytes.len() as u64),
            sha256: Some(sha256_hex(&bytes).to_uppercase()),
        };
        let grid = decode_cpu_grid(&bytes, &good, "t.tfgrid").unwrap().0;
        assert_eq!((grid.width, grid.height, grid.channels), (1, 1, 1));
        assert_eq!(grid.texel_f32(0, 0, 0, 0), 12.5);
        // No settings: decode only.
        assert!(decode_cpu_grid(&bytes, &CpuGridSettings::default(), "t").is_ok());

        let truncated = &bytes[..bytes.len() - 3];
        assert_eq!(
            decode_cpu_grid(truncated, &good, "t").unwrap_err(),
            CpuGridError::Size {
                expected: bytes.len() as u64,
                got: bytes.len() as u64 - 3
            }
        );
        let mut flipped = bytes.clone();
        *flipped.last_mut().unwrap() ^= 1;
        let err = decode_cpu_grid(&flipped, &good, "t").unwrap_err();
        assert!(matches!(err, CpuGridError::Sha256 { .. }), "{err:?}");
        assert!(err.to_string().starts_with("sha256 "), "{err}");
        // Without a manifest entry, a truncated file is a format error, not a panic.
        let err = decode_cpu_grid(truncated, &CpuGridSettings::default(), "t").unwrap_err();
        assert!(matches!(err, CpuGridError::Format(_)), "{err:?}");
    }
}
