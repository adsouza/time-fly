//! Flying to where the player is in the real world, from anywhere over the globe (owner,
//! 2026-12-22). The view turns to the place and descends to it as a resumed flight does
//! ([`ShotRestore::to_own_place`]), in the era the slider shows.
//!
//! - **When** ([`OwnPlaceGate`]): over the globe with nothing else under way, and only as far
//!   back as the continents were still in roughly the same place ([`own_place_stop`]).
//! - **Where:** the ground the player stands on. Past the last ice age it is carried back with
//!   its plate ([`carry_crust_position`]), so at 5 Ma it is still their own ground.
//! - **How high** ([`Fix::arrival_agl_m`]): low over a place known to a few metres, higher the
//!   rougher the device's own estimate is.
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::CLOUD_TOP_KM;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::locate::Fix;
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;
use timefly_flow::navigate::own_place_stop;

use super::snapshot::{HeldCamera, ShotRestore};
use crate::application::flight::GlobeFlightState;
use crate::application::view::GlobeRenderStatus;
use crate::data::GlobeData;
use crate::flight_input::ThrottleControl;
use crate::navigation::{NavPhase, Navigation, carry_crust_position};
use crate::region::{REGION_SEED, RegionState};
use crate::time::GlobeTime;

/// Whether the player can be flown to their own place now.
#[derive(SystemParam)]
pub struct OwnPlaceGate<'w> {
    nav: Option<Res<'w, Navigation>>,
    state: Option<Res<'w, State<RegionState>>>,
    status: Option<Res<'w, GlobeRenderStatus>>,
    restore: Option<Res<'w, ShotRestore>>,
    time: Res<'w, GlobeTime>,
}

impl OwnPlaceGate<'_> {
    /// The stop the flight would arrive at, or `None` while there is no such flight to offer.
    pub fn stop(&self) -> Option<YearsBp> {
        let over_the_globe = self.nav.as_ref().is_none_or(|n| n.phase == NavPhase::Globe)
            && self
                .state
                .as_ref()
                .is_none_or(|s| *s.get() == RegionState::Globe)
            && matches!(
                self.status.as_deref(),
                Some(GlobeRenderStatus::Interactive { .. })
            );
        let free = self.restore.as_ref().is_none_or(|r| !r.restoring());
        (over_the_globe && free)
            .then(|| own_place_stop(self.time.years()))
            .flatten()
    }
}

/// Where the ground at `dir` today lay at `stop`. Ground too young to have a place then (a new
/// volcanic island) keeps its direction: the plates have moved little since.
fn place_at(globe: Option<&GlobeData>, dir: RenderDir, stop: YearsBp) -> RenderDir {
    globe
        .and_then(|g| {
            carry_crust_position(&g.timeline, &g.crust, dir, YearsBp(0.0), stop, |_| None)
        })
        .unwrap_or(dir)
}

/// Starts the flight to the player's own place.
#[derive(SystemParam)]
pub struct OwnPlaceFlight<'w, 's> {
    gate: OwnPlaceGate<'w>,
    globe: Option<Res<'w, GlobeData>>,
    flight: Res<'w, GlobeFlightState>,
    throttles: ThrottleControl<'w>,
    commands: Commands<'w, 's>,
}

impl OwnPlaceFlight<'_, '_> {
    /// Sets off for `fix`; `false` if there is no such flight to offer any more (the player dived
    /// or went further back while the device looked).
    pub fn begin(&mut self, fix: Fix) -> bool {
        let Some(stop) = self.gate.stop() else {
            return false;
        };
        let centre = place_at(self.globe.as_deref(), fix.dir(), stop);
        let region = RegionSpec::new(centre, stop, REGION_SEED);
        // Left over the place, clear of the cloud, if its region never comes.
        let (dir, heading) = timefly_flow::navigate::fly_on_globe(&region.frame(), 0.0, 0.0, 0.0);
        let globe = GlobeFlight {
            dir: dir.0,
            heading,
            altitude_km: self.flight.0.altitude_km.max(CLOUD_TOP_KM),
        };
        // The fly arrives at rest, not at the speed it crossed the globe.
        self.throttles.stop();
        self.commands.remove_resource::<HeldCamera>();
        self.commands.insert_resource(ShotRestore::to_own_place(
            region,
            fix.arrival_agl_m(),
            globe,
        ));
        true
    }
}
