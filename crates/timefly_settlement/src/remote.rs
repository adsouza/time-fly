//! Placing tiles away from the page: what the web's worker is sent for a region's settlements
//! ([`SourceParts`]) and for each of their tiles ([`TileRequest`]), and what it keeps
//! ([`City`]). A tile comes back as its [`TileLayout`].
//!
//! The worker made the region, so it still has the grid the tiles stand on, and it has the
//! game's tables. Only what it can't know crosses: the terrain's settings, the surveyed railways
//! and the survey frames, each frame once while it is wanted.
//!
//! Everything is written by `postcard`: both sides are always of one build.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy_math::DVec2;
use serde::{Deserialize, Serialize};
use timefly_core::landuse::LandUseSteps;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::LodSettings;
use timefly_core::works::RailClearance;

use crate::reach::TileDetail;
use crate::survey::{Frame, FrameFailure, FrameParts, Inputs, Layer, neighbourhood};
use crate::tiles::{SettlementSource, SettlementTileKey, TileJob, TileLayout};

/// A survey frame's key: the page gives each frame it sends one.
pub type FrameKey = u32;

/// Why a message could not be used.
#[derive(Debug)]
pub enum RemoteError {
    Unreadable(postcard::Error),
    /// A tile asks for a frame that was never sent, or was dropped.
    MissingFrame(FrameKey),
}

impl std::fmt::Display for RemoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemoteError::Unreadable(e) => write!(f, "unreadable settlement message: {e}"),
            RemoteError::MissingFrame(k) => write!(f, "survey frame {k} was never sent"),
        }
    }
}

impl std::error::Error for RemoteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RemoteError::Unreadable(e) => Some(e),
            RemoteError::MissingFrame(_) => None,
        }
    }
}

impl From<postcard::Error> for RemoteError {
    fn from(e: postcard::Error) -> Self {
        RemoteError::Unreadable(e)
    }
}

/// What a region's [`SettlementSource`] is made from besides its grid and land use.
#[derive(Serialize, Deserialize)]
pub struct SourceParts {
    settings: LodSettings,
}

impl SourceParts {
    pub fn of(source: &SettlementSource) -> SourceParts {
        SourceParts {
            settings: source.settings,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        postcard::to_stdvec(self).expect("plain data encodes")
    }
}

/// One tile to place, with the survey frames it reads.
#[derive(Serialize, Deserialize)]
pub struct TileRequest {
    key: SettlementTileKey,
    detail: TileDetail,
    /// The surveyed tracks near it, which its buildings keep off, once the railways are in. The
    /// page collects them round the fly as it moves, so they go with each tile.
    rails: Option<Vec<[DVec2; 2]>>,
    frames: Vec<(Layer, FrameKey)>,
    modern: Vec<FrameKey>,
    /// Frames the worker has not got yet.
    put: Vec<(FrameKey, FrameParts)>,
    /// Frames no tile wants any more.
    drop: Vec<FrameKey>,
}

impl TileRequest {
    pub fn to_bytes(&self) -> Vec<u8> {
        postcard::to_stdvec(self).expect("plain data encodes")
    }
}

/// How far (m) past a tile the tracks go with it: past any building it places or tests.
const RAILS_REACH_M: f64 = 2. * crate::reach::SITE_REACH_M;

/// Requests a frame may go unused before the worker drops it: neighbouring tiles share frames,
/// and a frame keeps its decoded rows. More than the page has in flight ([`MAX_AWAITED`]).
const KEEP_REQUESTS: u64 = 4;
/// The most tiles the page awaits at once: one being placed and the next, so that the worker
/// never waits for the page and the nearest tile is never far behind.
pub const MAX_AWAITED: usize = 2;

/// The page's side of the frame keys. A key keeps a [`Weak`] to its frame, so the frame's
/// address is not reused while the key lives.
#[derive(Default)]
pub struct FrameKeys {
    next: FrameKey,
    live: Vec<(Weak<Frame>, FrameKey, u64)>,
    now: u64,
}

impl FrameKeys {
    /// The request to place `key` at `detail` from `inputs`.
    pub fn request(
        &mut self,
        key: SettlementTileKey,
        detail: TileDetail,
        inputs: &Inputs,
        rails: Option<&RailClearance>,
    ) -> TileRequest {
        self.now += 1;
        let mut request = TileRequest {
            key,
            detail,
            rails: rails.map(|r| {
                let rect = key.rect();
                let lo = DVec2::from(rect.min_m) - RAILS_REACH_M;
                r.surveyed_in(lo, lo + rect.size_m + 2. * RAILS_REACH_M)
            }),
            frames: Vec::new(),
            modern: Vec::new(),
            put: Vec::new(),
            drop: Vec::new(),
        };
        for (layer, frame) in &inputs.frames {
            let k = self.key(frame, &mut request.put);
            request.frames.push((*layer, k));
        }
        for frame in &inputs.modern {
            let k = self.key(frame, &mut request.put);
            request.modern.push(k);
        }
        let keep_from = self.now.saturating_sub(KEEP_REQUESTS);
        self.live.retain(|(_, k, last)| {
            let keep = *last > keep_from;
            if !keep {
                request.drop.push(*k);
            }
            keep
        });
        request
    }

    fn key(&mut self, frame: &Arc<Frame>, put: &mut Vec<(FrameKey, FrameParts)>) -> FrameKey {
        let now = self.now;
        if let Some((_, k, last)) = self
            .live
            .iter_mut()
            .find(|(w, ..)| std::ptr::eq(w.as_ptr(), Arc::as_ptr(frame)))
        {
            *last = now;
            return *k;
        }
        let k = self.next;
        self.next = self.next.wrapping_add(1);
        self.live.push((Arc::downgrade(frame), k, now));
        put.push((k, frame.parts()));
        k
    }
}

/// Finishes a placed tile and writes it with the frames it had to skip.
pub fn finish(job: TileJob) -> Vec<u8> {
    let failures = job.inputs.failures.clone();
    postcard::to_stdvec(&(job.finish(), failures)).expect("plain data encodes")
}

/// The tile a worker placed ([`finish`]).
pub fn read_tile(bytes: &[u8]) -> Result<(TileLayout, Vec<FrameFailure>), RemoteError> {
    Ok(postcard::from_bytes(bytes)?)
}

/// The worker's side: a region's settlements and the frames sent for them.
pub struct City {
    /// What to make the source from, until the first tile needs it: reading the shipped tables
    /// takes a while, and regions go first.
    unread: Option<(Arc<RegionGrid>, LandUseSteps, SourceParts)>,
    source: Option<SettlementSource>,
    frames: HashMap<FrameKey, Arc<Frame>>,
}

impl City {
    /// The settlements of the region with this `grid`, from [`SourceParts::to_bytes`].
    pub fn new(
        grid: Arc<RegionGrid>,
        landuse: LandUseSteps,
        parts: &[u8],
    ) -> Result<City, RemoteError> {
        Ok(City {
            unread: Some((grid, landuse, postcard::from_bytes(parts)?)),
            source: None,
            frames: HashMap::new(),
        })
    }

    /// What its tiles are placed from.
    pub fn source(&mut self) -> &SettlementSource {
        if let Some((grid, landuse, parts)) = self.unread.take() {
            let source = SettlementSource::of(grid, parts.settings, landuse, None);
            self.source = Some(source);
        }
        self.source.as_ref().expect("made from the parts")
    }

    /// Takes a tile's request ([`TileRequest::to_bytes`]) and its frames in as it arrives, so
    /// that later requests find the frames even if this tile is cancelled.
    pub fn take(&mut self, request: &[u8]) -> Result<TileRequest, RemoteError> {
        let mut request: TileRequest = postcard::from_bytes(request)?;
        // The page drops a frame only once it is older than every request it may still await.
        for k in request.drop.drain(..) {
            self.frames.remove(&k);
        }
        for (k, parts) in request.put.drain(..) {
            self.frames.insert(k, Arc::new(Frame::from_parts(parts)));
        }
        Ok(request)
    }

    /// Starts placing a taken request.
    pub fn start(&mut self, request: TileRequest) -> Result<TileJob, RemoteError> {
        let frame = |k: FrameKey| {
            self.frames
                .get(&k)
                .cloned()
                .ok_or(RemoteError::MissingFrame(k))
        };
        let mut inputs = Inputs::default();
        for (layer, k) in request.frames {
            inputs.frames.push((layer, frame(k)?));
        }
        for k in request.modern {
            inputs.modern.push(frame(k)?);
        }
        self.source();
        let source = self.source.as_mut().expect("just made");
        // One tile is placed at a time.
        source.rails = request
            .rails
            .map(|tracks| Arc::new(RailClearance::of_surveyed(&tracks)));
        let source = &*source;
        inputs.complete(source, request.key);
        let mut job = TileJob::with_detail(source, request.key, request.detail);
        job.inputs = inputs;
        Ok(job)
    }
}

impl Inputs {
    /// Adds what a tile reads besides its frames: the landings and the reconstructed roads.
    pub fn complete(&mut self, source: &SettlementSource, key: SettlementTileKey) {
        self.roads.collect_landings(source, key);
        let (.., year) = neighbourhood(source, key);
        self.approaches = crate::roads::historical::routes(source, key, year);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survey::Pack;

    /// A pack of two frames that are never decoded.
    fn frames() -> Vec<Arc<Frame>> {
        let mut bytes = Vec::new();
        for n in [2_u32, 3, 1] {
            bytes.extend(n.to_le_bytes());
        }
        bytes.extend([1, 2, 3, 4]);
        Pack::parse(&bytes).unwrap().0
    }

    fn city() -> City {
        let source = crate::test_support::flat_source_at(40.755, -73.985, 12.);
        let parts = SourceParts::of(&source).to_bytes();
        City::new(source.grid.clone(), source.landuse.clone(), &parts).unwrap()
    }

    #[test]
    fn a_frame_is_sent_once_and_dropped_when_no_recent_tile_read_it() {
        let frames = frames();
        let mut keys = FrameKeys::default();
        let mut city = city();
        let mut ask = |read: &[usize]| {
            let mut inputs = Inputs::default();
            let read = read.iter().map(|&i| (Layer::Buildings, frames[i].clone()));
            inputs.frames.extend(read);
            let key = SettlementTileKey { ix: 0, iz: 0 };
            let request = keys.request(key, TileDetail::Far, &inputs, None);
            let sent = (request.put.len(), request.drop.len());
            city.take(&request.to_bytes()).unwrap();
            (sent, city.frames.len())
        };
        assert_eq!(ask(&[0, 1]), ((2, 0), 2));
        assert_eq!(ask(&[1]), ((0, 0), 2));
        for _ in 0..KEEP_REQUESTS - 2 {
            assert_eq!(ask(&[1]), ((0, 0), 2));
        }
        assert_eq!(ask(&[1]), ((0, 1), 1));
        assert_eq!(ask(&[0]), ((1, 0), 2));
        const { assert!(KEEP_REQUESTS as usize > MAX_AWAITED) };
    }

    #[test]
    fn a_tile_that_reads_a_frame_never_sent_is_refused() {
        let mut keys = FrameKeys::default();
        let mut inputs = Inputs::default();
        inputs.modern = frames();
        let key = SettlementTileKey { ix: 0, iz: 0 };
        keys.request(key, TileDetail::Far, &inputs, None);
        // The first request never arrived.
        let second = keys.request(key, TileDetail::Far, &inputs, None).to_bytes();
        let mut city = city();
        let taken = city.take(&second).unwrap();
        assert!(matches!(
            city.start(taken),
            Err(RemoteError::MissingFrame(0))
        ));
        assert!(city.take(b"nonsense").is_err());
    }

    #[test]
    fn the_surveyed_railways_near_a_tile_go_with_it() {
        let mut rails = RailClearance::default();
        rails.add(DVec2::new(-9_000., 40.), DVec2::new(9_000., 900.), true);
        rails.add(DVec2::new(0., 900.), DVec2::new(100., 900.), false);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let inputs = Inputs::default();
        let request = FrameKeys::default().request(key, TileDetail::Far, &inputs, Some(&rails));
        let segments = request.rails.as_ref().unwrap().len();
        let mut city = city();
        let taken = city.take(&request.to_bytes()).unwrap();
        city.start(taken).unwrap();
        let there = city.source().rails.clone().unwrap();
        let rect = key.rect();
        for i in 0..400 {
            let x = rect.min_m[0] - 500. + (rect.size_m + 1_000.) * f64::from(i) / 400.;
            for z in [300., 500., 900.] {
                let on = |r: &RailClearance| r.overlaps_footprint([x, z], [6., 90.], 0.4);
                assert_eq!(on(&there), on(&rails), "{x} {z}");
            }
        }
        // The rest of the line stays behind, and each piece goes once.
        assert!((90..100).contains(&segments), "{segments}");
        assert!(!there.overlaps_footprint([-8_000., 88.], [60., 60.], 0.));
    }
}
