//! The settlement tiles being placed a step at a time on the main thread ([`super::tiles`]), and
//! which of them comes first.
//!
//! Trees wait for the settlement tiles that can reach them. A tile of villages costs a few
//! milliseconds and a city's half a second (Manaus, 2026-12-25), so the tiles near the camera are
//! first looked through for towns, about 3 ms each. With the nearest town far off, the tiles
//! without one are placed first and the forest between here and there stands at once; in a town
//! its buildings come first (Tony, 2026-12-25).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::time::Duration;

use bevy::math::DVec2;
use bevy::platform::time::Instant;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_settlement::tiles::{
    STEP_ESTIMATE_DECAY, STEP_HEADROOM, SettlementSource, SettlementTileKey, TileJob,
};

use super::tiles::TileDetail;
use crate::scene::{PlantTier, SITE_REACH_M};
use crate::work::FrameWindow;

/// A tile's distance (m) from the camera and the detail it wants, with its key.
pub(super) type Wanted = (SettlementTileKey, f64, TileDetail);

/// The started tiles.
#[derive(Default)]
pub(super) struct Stepped(HashMap<SettlementTileKey, Started>);

struct Started {
    job: TileJob,
    detail: TileDetail,
    /// Its towns' centres, once it has been looked through.
    towns: Option<Vec<DVec2>>,
    /// Past the look through: it is finished at the detail it was started with.
    begun: bool,
}

impl Started {
    fn new(job: TileJob, detail: TileDetail) -> Started {
        Started {
            job,
            detail,
            towns: None,
            begun: false,
        }
    }
}

impl Stepped {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    /// Drops the jobs of other tiles than `waiting`.
    pub(super) fn keep_only(&mut self, waiting: &[Wanted]) {
        self.0.retain(|k, _| waiting.iter().any(|w| w.0 == *k));
    }

    /// The job placing `key` at `detail`, started by `start` where there is none; `None` while
    /// its surveys are still loading.
    fn started(
        &mut self,
        (key, _, detail): Wanted,
        start: impl FnOnce() -> Option<TileJob>,
    ) -> Option<&mut Started> {
        let started = match self.0.entry(key) {
            Entry::Occupied(mut e) => {
                if !e.get().begun && e.get().detail != detail {
                    e.insert(Started::new(start()?, detail));
                }
                e.into_mut()
            }
            Entry::Vacant(e) => e.insert(Started::new(start()?, detail)),
        };
        Some(started)
    }

    /// Looks through the tiles near the camera, `near`, for towns while the frame lasts. False
    /// once the frame is spent.
    pub(super) fn look_through(
        &mut self,
        near: &[Wanted],
        source: &SettlementSource,
        clock: &mut StepClock,
        mut start: impl FnMut(Wanted) -> Option<TileJob>,
    ) -> bool {
        for &tile in near {
            let Some(started) = self.started(tile, || start(tile)) else {
                continue;
            };
            while started.towns.is_none() {
                if !clock.permits() {
                    return false;
                }
                if clock.time(|| started.job.scan(source)) {
                    started.towns = Some(started.job.towns(source));
                }
            }
        }
        true
    }

    /// Steps `tile`'s job while the frame lasts; the job once it is done.
    pub(super) fn place(
        &mut self,
        tile: Wanted,
        source: &SettlementSource,
        clock: &mut StepClock,
        start: impl FnOnce() -> Option<TileJob>,
    ) -> Placed {
        let Some(started) = self.started(tile, start) else {
            return Placed::Waits;
        };
        loop {
            if !clock.permits() {
                return Placed::Spent;
            }
            started.begun = true;
            if clock.time(|| started.job.step(source)) {
                break;
            }
        }
        let done = self.0.remove(&tile.0).expect("the tile just stepped");
        Placed::Done(Box::new(done.job))
    }

    /// The order to place `tiles` (nearest first) in: see the module docs.
    pub(super) fn order(&self, tiles: &mut [Wanted], camera: DVec2) {
        let towns = |k: &SettlementTileKey| self.0.get(k).and_then(|s| s.towns.as_deref());
        let town_m = tiles
            .iter()
            .filter_map(|(k, ..)| towns(k))
            .flatten()
            .map(|at| at.distance(camera))
            .fold(f64::INFINITY, f64::min);
        if town_m > trees_reach_m() {
            // Stable, so nearest first within each.
            tiles.sort_by_key(|(k, ..)| !towns(k).is_some_and(<[DVec2]>::is_empty));
        }
    }
}

/// What a frame's steps did for a tile.
pub(super) enum Placed {
    Done(Box<TileJob>),
    /// Its surveys are still loading.
    Waits,
    /// The frame's time is up.
    Spent,
}

/// How far (m) trees stand from the camera.
fn trees_reach_m() -> f64 {
    f64::from(PlantTier::current().range_m(SizeClass::Tree))
}

/// Whether trees in sight can wait for a settlement tile this far (m) off
/// ([`super::tiles::SettlementTiles::field_for`]).
pub(super) fn reaches_trees(distance_m: f64) -> bool {
    distance_m < trees_reach_m() + SITE_REACH_M
}

/// A frame's time for steps: it stops before a step as long as the longest of late would overrun
/// it.
pub(super) struct StepClock {
    start: Instant,
    window: FrameWindow,
    stepped: bool,
    pub(super) longest: Duration,
}

impl StepClock {
    /// `longest` is what the last frame's clock ended with.
    pub(super) fn new(budget: Duration, longest: Duration) -> StepClock {
        let start = Instant::now();
        StepClock {
            start,
            window: FrameWindow::new(start, budget),
            stepped: false,
            longest: longest.mul_f64(STEP_ESTIMATE_DECAY),
        }
    }

    pub(super) fn spent(&self) -> Duration {
        self.start.elapsed()
    }

    /// Whether there is time for another step. The frame's first always runs (unless the budget
    /// is nothing).
    fn permits(&self) -> bool {
        let reserve = if self.stepped {
            self.longest.mul_f64(STEP_HEADROOM)
        } else {
            Duration::ZERO
        };
        self.window.permits(self.spent(), reserve)
    }

    fn time<T>(&mut self, step: impl FnOnce() -> T) -> T {
        let before = self.spent();
        let out = step();
        self.stepped = true;
        self.longest = self.longest.max(self.spent() - before);
        out
    }
}
