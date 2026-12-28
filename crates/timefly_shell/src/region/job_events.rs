//! The region job's domain events (spec §20, review 3 F9): what the job reports about its
//! inputs and its progress. Each is registered with its own logger, so the job logs nothing by
//! hand; the texts and levels are the ones the job logged before.

use bevy::prelude::*;
use timefly_flow::{Input, RequestId, RequestPurpose};

use super::generate::PrepTimes;
use super::tiles::{OVERVIEW_PATH, TILE_MANIFEST_PATH};
use crate::grid_load::LOAD_TIMEOUT_S;

/// Domain event: part of a region's input falls back to coarser data (globe-resolution
/// terrain, or the globe frames for the apron). Logged at `warn`, once.
#[derive(Message, Clone, Debug, PartialEq)]
pub enum RegionDataFallback {
    /// The tile manifest failed to load; `error` is its cleaned load error.
    ManifestUnavailable { error: String },
    /// The tile manifest did not load in time.
    ManifestTimedOut,
    /// The tile manifest lists no overview.
    NoOverview,
    /// The overview loaded but is unusable.
    InvalidOverview { error: String },
    /// A tile a region needs is not in the manifest (`tile` is its asset path).
    TileUnlisted { tile: String },
    /// A listed tile failed to load or decode.
    TileUnavailable { tile: String, error: String },
    /// The tiles under the lakes near a region could not be listed.
    LakeTilesUnlisted { error: String },
}

impl RegionDataFallback {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match self {
            Self::ManifestUnavailable { error } => warn!(
                event,
                path = TILE_MANIFEST_PATH,
                error = error.trim_end(),
                "tile manifest unavailable; regions use globe-resolution data"
            ),
            Self::ManifestTimedOut => warn!(
                event,
                path = TILE_MANIFEST_PATH,
                timeout_s = LOAD_TIMEOUT_S,
                "tile manifest load timed out; regions use globe-resolution data"
            ),
            Self::NoOverview => warn!(
                event,
                "the tile manifest lists no overview; region aprons use the globe frames"
            ),
            Self::InvalidOverview { error } => warn!(
                event,
                path = OVERVIEW_PATH,
                error,
                "invalid terrain overview; region aprons use the globe frames"
            ),
            Self::TileUnlisted { tile } => warn!(
                event,
                tile,
                "terrain tile is not in the tile manifest; this region falls back to \
                 globe-resolution data"
            ),
            Self::TileUnavailable { tile, error } => warn!(
                event,
                tile,
                error,
                "terrain tile unavailable; this region falls back to globe-resolution data"
            ),
            Self::LakeTilesUnlisted { error } => {
                warn!(event, error, "the lakes' tiles could not be listed")
            }
        }
    }
}

/// Domain event: a step of a region job worth a line in the session log.
#[derive(Message, Clone, Debug, PartialEq)]
pub enum RegionJobProgress {
    /// A swap was requested with no neighbour ready, so it was ignored (`warn`).
    SwapIgnored,
    /// The dive took over its approach: the job still generating it (`stage`, from
    /// `RegionJob::describe`) or the region it finished (`None`).
    ApproachAdopted { stage: Option<&'static str> },
    /// A hop heads for a neighbour being made early (`stage`), or kept on disk (`None`).
    EarlyAdopted { stage: Option<&'static str> },
    /// The lake check needs `tiles` more tiles, under lakes near the region.
    LakeTilesQueued { tiles: usize },
    /// Every tile the region needs is in, or known to be missing.
    TilesReady(TilesReady),
}

/// The tiles of [`RegionJobProgress::TilesReady`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TilesReady {
    pub needed: usize,
    pub fetched: u32,
    pub bytes: u64,
    pub missing: usize,
    pub overview: bool,
    /// Tiles in the cache after this region's loads.
    pub cached: usize,
    /// How long working out the needed tiles took.
    pub probe_ms: f64,
}

impl RegionJobProgress {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match self {
            Self::SwapIgnored => {
                warn!(
                    event,
                    "a region swap was requested with no neighbour ready; ignored"
                )
            }
            Self::ApproachAdopted { stage: Some(stage) } => {
                info!(
                    event,
                    stage, "the dive adopts its approach, still generating"
                )
            }
            Self::ApproachAdopted { stage: None } => {
                info!(event, "the dive adopts its approach, ready")
            }
            Self::EarlyAdopted { stage } => {
                info!(
                    event,
                    stage = stage.unwrap_or("on disk"),
                    "the hop's neighbour was started early"
                )
            }
            Self::LakeTilesQueued { tiles } => info!(event, tiles, "tiles under nearby lakes"),
            Self::TilesReady(t) => info!(
                event,
                needed = t.needed,
                fetched = t.fetched,
                bytes = t.bytes,
                missing = t.missing,
                overview = t.overview,
                cached = t.cached,
                probe_ms = format!("{:.1}", t.probe_ms),
                "region tiles ready"
            ),
        }
    }
}

/// Domain event: the measures of one finished region generation, sent with its
/// [`RegionOutcome`](super::RegionOutcome). [`RegionGenerated`](super::RegionGenerated) carries
/// what the game uses; this adds what only the log reads. Logged at `info`.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct RegionGenerationMetrics {
    pub id: RequestId,
    pub purpose: RequestPurpose,
    /// The region's own time, less the wait for the era's continental pass.
    pub millis: u32,
    pub cache_hits: usize,
    pub fetched: u32,
    pub missing: usize,
    pub fallback: bool,
    pub prep: PrepTimes,
    pub climate: Input<[f64; 2]>,
    pub land_use: Input<Vec<f64>>,
    pub hydro: Input<f64>,
}

impl RegionGenerationMetrics {
    pub(crate) fn log(&self) {
        let m = self;
        info!(
            event = std::any::type_name::<Self>(),
            request_id = m.id.0,
            purpose = ?m.purpose,
            millis = m.millis,
            grid_bytes = m.prep.grid_bytes,
            cache_hits = m.cache_hits,
            fetched = m.fetched,
            missing = m.missing,
            fallback = m.fallback,
            slice_overruns = m.prep.slice_overruns,
            ecology_ms = m.prep.ecology_ms,
            land_use_ms = m.prep.land_use_ms,
            prep_ms = m.prep.total_ms(),
            climate = ?m.climate,
            land_use = ?m.land_use,
            hydro = ?m.hydro,
            "region generation metrics"
        );
    }
}
