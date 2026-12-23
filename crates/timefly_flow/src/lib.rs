//! Pure application decisions shared by the game and headless replay: the region-request
//! policy and restoration, and navigation's per-frame decision ([`navigate::step_nav`]).
use serde::{Deserialize, Serialize};

pub mod navigate;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestId(pub usize);

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RequestPurpose {
    #[default]
    Enter,
    Snapshot,
    Neighbour,
    /// The region under a descending globe fly, started before the dive commits (between
    /// `APPROACH_ALTITUDE_KM` and the dive): generated in the background like a neighbour, and
    /// adopted by the dive's [`Enter`](RequestPurpose::Enter) request for the same spec.
    Approach,
}

impl RequestPurpose {
    /// Generated in the background without leaving the world on screen: the region state stays
    /// as it is, the finished region waits in `PendingRegion`, and the job runs on the flight's
    /// slice budget.
    pub fn is_background(self) -> bool {
        matches!(self, RequestPurpose::Neighbour | RequestPurpose::Approach)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Input<T> {
    Used(T),
    Fallback(Fallback),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fallback {
    #[default]
    Disabled,
    OutsideCoverage,
    Manifest,
    Grid,
    Deadline,
    KeepShownBiomes,
    PassFailed,
}

/// The last foreground command wins. A background request (a neighbour, an approach) wins only
/// in an all-background batch.
pub fn winner(requests: impl IntoIterator<Item = RequestPurpose>) -> Option<usize> {
    requests
        .into_iter()
        .enumerate()
        .max_by_key(|(_, purpose)| !purpose.is_background())
        .map(|(i, _)| i)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Admission {
    Start,
    Busy,
    NoActiveRegion,
    GlobeUnavailable,
    InvalidDirection,
}

pub fn admit(
    purpose: RequestPurpose,
    busy: bool,
    active: bool,
    globe: bool,
    valid: bool,
) -> Admission {
    if purpose.is_background() && busy {
        Admission::Busy
    } else if purpose == RequestPurpose::Neighbour && !active {
        Admission::NoActiveRegion
    } else if !globe {
        Admission::GlobeUnavailable
    } else if !valid {
        Admission::InvalidDirection
    } else {
        Admission::Start
    }
}

/// What the climate stage does this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClimateStep {
    Wait,
    /// Start the run with the climate in hand (the era's grids, or none needed).
    Start,
    /// Start the run with today's biomes: the grids took longer than the hold allows.
    GiveUp,
}

/// What the climate stage, begun at `since_s` and allowed `max_s` (the hold budget),
/// does at `now_s` when its climate is `ready` (in, or not needed) or not.
pub fn climate_step(ready: bool, since_s: f64, max_s: f64, now_s: f64) -> ClimateStep {
    if ready {
        ClimateStep::Start
    } else if now_s - since_s >= max_s {
        ClimateStep::GiveUp
    } else {
        ClimateStep::Wait
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoreStage {
    WaitGlobe,
    Requested,
    Placed,
    GaveUp,
    /// The player called the flight off.
    Cancelled,
}
pub const RESTORE_GIVE_UP_S: f64 = 120.0;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoreAction {
    Wait,
    RequestRegion,
    PlaceGlobe,
    PlaceRegion,
    GiveUp,
    /// Stop where the flight has got to, over the globe.
    Cancel,
}

#[derive(Default, Copy, Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Observation {
    pub interactive: bool,
    pub wants_region: bool,
    pub entered: bool,
    pub flying: bool,
    pub failed: bool,
    /// The player asked to stop, before the region was in.
    pub cancelled: bool,
    pub waited_s: f64,
}

pub fn restore_step(stage: RestoreStage, input: Observation) -> RestoreAction {
    use RestoreAction::*;
    match stage {
        RestoreStage::WaitGlobe if input.interactive => {
            if input.wants_region {
                RequestRegion
            } else {
                PlaceGlobe
            }
        }
        RestoreStage::Requested if input.cancelled => Cancel,
        RestoreStage::Requested if input.failed => GiveUp,
        RestoreStage::Requested if input.entered && input.flying => PlaceRegion,
        RestoreStage::Requested if input.waited_s > RESTORE_GIVE_UP_S => GiveUp,
        _ => Wait,
    }
}

pub mod replay;
/// A pending tile's load, as the tiles stage sees it this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileLoad {
    Loading,
    Loaded,
    Failed,
}

/// What the tiles stage does with a pending tile this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileStep {
    /// Leave it loading.
    Wait,
    /// Take it in: into the cache when it loaded; when it failed or timed out, as a gap the
    /// region fills with globe-resolution data.
    Take { timed_out: bool },
    /// Fail the job: a neighbour that fell back would pop in at the swap with coarse
    /// terrain, so a slow preload is a failed one, not a degraded one.
    FailJob,
}

pub fn decide_tile(purpose: RequestPurpose, load: TileLoad, timed_out: bool) -> TileStep {
    if load != TileLoad::Loading {
        return TileStep::Take { timed_out: false };
    }
    if !timed_out {
        TileStep::Wait
    } else if purpose.is_background() {
        TileStep::FailJob
    } else {
        TileStep::Take { timed_out: true }
    }
}

/// A request is terminal exactly once. Ignore messages for another operation.
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingRestore {
    pub id: Option<RequestId>,
    pub shown: bool,
}

impl PendingRestore {
    pub fn observe(&mut self, id: RequestId, shown: bool) -> bool {
        if self.id != Some(id) {
            return false;
        }
        self.id = None;
        self.shown = shown;
        !shown
    }
}

impl RestoreAction {
    pub fn next(self, current: RestoreStage) -> RestoreStage {
        match self {
            Self::Wait => current,
            Self::RequestRegion => RestoreStage::Requested,
            Self::PlaceGlobe | Self::PlaceRegion => RestoreStage::Placed,
            Self::GiveUp => RestoreStage::GaveUp,
            Self::Cancel => RestoreStage::Cancelled,
        }
    }
}

/// What a finished run does with its region.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Finish<T> {
    /// Keep it in `PendingRegion` for a `RegionSwapRequested`: the region and the state
    /// stay.
    Stash,
    /// Show it as the `ActiveRegion`, announce it, and be in the region.
    Show(Announce<T>),
}

/// How a shown region is announced.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Announce<T> {
    /// `RegionEntered`.
    Entered,
    /// `RegionSnapshotChanged` from the snapshot the job replaces.
    Changed { from: T },
}

/// What a finished run for `purpose` does, replacing the shown snapshot `replaces` (if any).
pub fn finish_step<T>(purpose: RequestPurpose, replaces: Option<T>) -> Finish<T> {
    match (purpose, replaces) {
        (RequestPurpose::Neighbour | RequestPurpose::Approach, _) => Finish::Stash,
        (_, Some(from)) => Finish::Show(Announce::Changed { from }),
        (_, None) => Finish::Show(Announce::Entered),
    }
}
