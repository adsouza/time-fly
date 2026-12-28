//! The neighbours of the region shown, made before the fly heads for one (the owner's request,
//! 2026-12-28: a phone takes 20 s and more to make a region, and a hop had 5 to 10).
//!
//! A region's twelve neighbours are known as soon as it is shown ([`hop::early_neighbour`]). While
//! nothing else is being made, the likeliest of them is, in the web's region worker, which keeps
//! it on disk ([`super::worker`]). A hop to a kept region reads it back; one to a region still being
//! made takes that job over. The regions shown are kept too, so turning back is as quick. They all
//! go when the player leaves for the globe, picks another region or moves in time.
//!
//! Only a worker with room on disk does this. Native builds make a neighbour within the preload's
//! lead, and a browser without the worker would take the time from the frames in flight.

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::hop::{self, MadeRegions};
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;
use timefly_flow::navigate::same_region;
use timefly_flow::{Fallback, Input};

use super::frames::{FrameCache, FrameLoads};
use super::{
    ActiveRegion, PendingRegion, RegionJob, RegionProvenance, RegionRequested, RegionSettings,
    RegionState, RequestPurpose, job, worker,
};
use crate::clock::LoadClock;
use crate::data::GlobeData;

/// How many neighbours are kept made besides the region shown, 43 MB of disk each: the one ahead
/// and those beside it, on a phone or a tablet, whose disk and battery are smaller.
const MOST_ON_MOBILE: usize = 5;
const MOST: usize = 8;

/// Where the fly is in the region and where it heads (local metres), while it flies there freely;
/// `None` through a hop, a dive or a climb. Written by region navigation each frame.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct FlightOutlook(pub Option<(Vec2, Vec2)>);

/// A region on the worker's disk, with what the game keeps of it.
#[derive(Clone, Debug)]
pub(super) struct KeptRegion {
    /// The worker's id for it.
    pub id: u32,
    pub provenance: RegionProvenance,
    pub historical_biomes: bool,
}

impl KeptRegion {
    pub fn spec(&self) -> RegionSpec {
        self.provenance.spec
    }

    fn is_at(&self, centre: RenderDir, snapshot: YearsBp) -> bool {
        let spec = self.spec();
        same_region(spec.center, spec.snapshot, centre, snapshot)
    }
}

/// The regions kept on the worker's disk, the one shown among them.
#[derive(Resource, Default)]
pub struct KeptRegions {
    regions: Vec<KeptRegion>,
    /// The neighbour last started early, until it is kept or a request takes the worker over.
    started: Option<RenderDir>,
    /// The neighbours of the region centred on `around` that could not be made and kept.
    failed: Vec<RenderDir>,
    around: Option<RenderDir>,
}

/// Whether a region made with these inputs is worth keeping: with every tile, and with its era's
/// rivers, or without only because they are off.
fn is_whole(provenance: &RegionProvenance) -> bool {
    let rivers = match &provenance.hydrology {
        Input::Used(_) => true,
        Input::Fallback(why) => *why == Fallback::Disabled,
    };
    rivers && provenance.missing_tiles.is_empty()
}

impl KeptRegions {
    /// Their centres, for navigation's choice of a neighbour.
    pub fn centres(&self) -> MadeRegions {
        self.regions.iter().map(|k| k.spec().center).collect()
    }

    pub fn specs(&self) -> Vec<RegionSpec> {
        self.regions.iter().map(|k| k.spec()).collect()
    }

    pub fn len(&self) -> usize {
        self.regions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// The region kept for that place and time.
    pub(super) fn find(&self, centre: RenderDir, snapshot: YearsBp) -> Option<&KeptRegion> {
        self.regions.iter().find(|k| k.is_at(centre, snapshot))
    }

    /// Notes a region the worker made, if it kept it.
    pub(super) fn note(&mut self, region: KeptRegion) {
        if !worker::is_kept(region.id) {
            return;
        }
        let spec = region.spec();
        self.regions
            .retain(|k| !k.is_at(spec.center, spec.snapshot));
        if is_whole(&region.provenance) {
            self.regions.push(region);
        }
    }

    /// A request takes over whatever was started early: that did not fail.
    pub(super) fn interrupted(&mut self) {
        self.started = None;
    }

    /// The neighbour at `centre` is being made with no request waiting for it.
    pub(super) fn started(&mut self, centre: RenderDir) {
        self.started = Some(centre);
    }

    /// Another region, another time or the globe: none of them is of use.
    pub(super) fn clear(&mut self) {
        *self = KeptRegions::default();
    }

    /// Forgets what the worker no longer has, and has it forget what is no longer kept here.
    fn agree_with_worker(&mut self, in_flight: Option<u32>) {
        self.regions.retain(|k| worker::is_kept(k.id));
        let ids: Vec<u32> = self.regions.iter().map(|k| k.id).chain(in_flight).collect();
        worker::keep_only(&ids);
    }

    /// The next neighbour of `active` to make, for a fly at `pos_m` heading along `heading`, with
    /// room for `most`; the regions it takes the place of are dropped.
    fn next(
        &mut self,
        active: &ActiveRegion,
        (pos_m, heading): (Vec2, Vec2),
        most: usize,
    ) -> Option<RenderDir> {
        let shown = active.grid.spec.center;
        if self.around != Some(shown) {
            self.around = Some(shown);
            self.failed.clear();
        }
        let snapshot = active.grid.spec.snapshot;
        if let Some(centre) = self.started.take()
            && self.find(centre, snapshot).is_none()
        {
            self.failed.push(centre);
        }
        let mut others: Vec<RenderDir> = (self.regions.iter())
            .filter(|k| !k.is_at(shown, snapshot))
            .map(|k| k.spec().center)
            .collect();
        while others.len() > most {
            let i = hop::least_likely(&active.frame, pos_m, heading, &others)?;
            self.drop_at(others.remove(i));
        }
        let early =
            hop::early_neighbour(&active.frame, pos_m, heading, &others, &self.failed, most)?;
        if let Some(i) = early.instead_of {
            self.drop_at(others[i]);
        }
        Some(early.centre)
    }

    fn drop_at(&mut self, centre: RenderDir) {
        self.regions.retain(|k| k.spec().center != centre);
    }
}

/// How many neighbours to keep made, on a worker with room for `slots` regions.
fn most_neighbours(slots: usize, mobile: bool) -> usize {
    let most = if mobile { MOST_ON_MOBILE } else { MOST };
    most.min(slots.saturating_sub(1))
}

/// Makes the next neighbour of the region shown while the fly is in free flight there and nothing
/// else is being made.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn make_neighbours_early(
    mut commands: Commands,
    mut kept: ResMut<KeptRegions>,
    outlook: Res<FlightOutlook>,
    state: Res<State<RegionState>>,
    active: Option<Res<ActiveRegion>>,
    provenance: Option<Res<RegionProvenance>>,
    pending: Res<PendingRegion>,
    job: Option<Res<RegionJob>>,
    globe: Option<Res<GlobeData>>,
    settings: Res<RegionSettings>,
    server: Res<AssetServer>,
    mut frame_cache: ResMut<FrameCache>,
    clock: Res<LoadClock>,
) {
    let kept = kept.bypass_change_detection();
    kept.agree_with_worker(job.as_deref().and_then(RegionJob::worker_id));
    let most = most_neighbours(worker::shelf_slots(), worker::on_mobile());
    let free = most > 0
        && job.is_none()
        && pending.region.is_none()
        && *state.get() == RegionState::InRegion
        // One that lacks something is made again when that arrives.
        && provenance.is_some_and(|p| is_whole(&p));
    let (true, Some(flight), Some(active), Some(globe)) = (free, outlook.0, active, globe) else {
        return;
    };
    let Some(centre) = kept.next(&active, flight, most) else {
        return;
    };
    let request = RegionRequested {
        era_dir: centre,
        snapshot: active.grid.spec.snapshot,
        purpose: RequestPurpose::Neighbour,
    };
    let Some(spec) = job::spec_for(&request, &settings, &globe.timeline) else {
        return;
    };
    let loads = FrameLoads::start(
        &globe,
        spec.snapshot.myr(),
        &server,
        &mut frame_cache,
        clock.elapsed_s,
    );
    commands.insert_resource(RegionJob::early(spec, loads));
    kept.started(centre);
}
