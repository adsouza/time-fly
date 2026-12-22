//! Flight writes distinguish continuous movement from discontinuous placement.
use crate::application::flight::{FlyState, GlobeFlightState};
use bevy::prelude::*;
use timefly_core::flight::altitudes::REGION_CLOUD_BASE_M;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::LodSettings;

/// How many times the fly has been **placed**: put somewhere without flying there (see the
/// module docs for who places it). Each placement is recorded through [`FlyPlacer`] in the
/// frame it moves the fly, so the step across it is skipped.
#[derive(Resource, Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct FlyPlacements(u32);

impl FlyPlacements {
    pub fn count(self) -> u32 {
        self.0
    }

    #[cfg(test)]
    pub(crate) fn fixture(count: u32) -> Self {
        Self(count)
    }

    fn record(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

/// The fly's two poses (the region's [`FlyState`], the globe's [`GlobeFlightState`]) for a
/// system that may **place** the fly, as [`GlobeTimeWriter`](crate::time::GlobeTimeWriter) is
/// for the age: [`FlyPlacer::place_in_region`] and [`FlyPlacer::place_on_globe`] record the
/// placement in the same call that hands out the pose to place, so the speed meter always skips
/// the jump. [`FlyPlacer::fly_mut`] and [`FlyPlacer::globe_mut`] are for flight (an ease, a
/// lift, a bench's scripted path), which the meter reads as speed.
///
/// Without [`FlyPlacements`] (an app with no speed meter) placements are not recorded.
#[derive(bevy::ecs::system::SystemParam)]
pub struct FlyPlacer<'w> {
    fly: ResMut<'w, FlyState>,
    flight: ResMut<'w, GlobeFlightState>,
    placements: Option<ResMut<'w, FlyPlacements>>,
}

/// Where the fly comes out in a region it descends to over the globe.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Arrival {
    /// Exactly here: a saved flight or a shared view.
    At(FlyState),
    /// Over the region's centre, this high above ground not known until the region is in,
    /// facing north.
    OverCentre { agl_m: f64 },
}

impl Arrival {
    /// The fly's place along the ground (region-local `x`, `z`, m) and its yaw.
    pub fn ground_pose(&self) -> (f64, f64, f32) {
        match self {
            Arrival::At(fly) => (fly.pos_m.x, fly.pos_m.z, fly.yaw),
            Arrival::OverCentre { .. } => (0.0, 0.0, 0.0),
        }
    }

    /// The fly in the region `grid`.
    pub fn fly(&self, grid: &RegionGrid) -> FlyState {
        match *self {
            Arrival::At(fly) => fly,
            Arrival::OverCentre { agl_m } => {
                let ground =
                    crate::fly_camera::flight_surface_m(grid, &LodSettings::region(), 0.0, 0.0);
                let mut fly = FlyState::start(grid);
                fly.pos_m.y = (ground + agl_m).min(REGION_CLOUD_BASE_M);
                fly
            }
        }
    }
}

impl FlyPlacer<'_> {
    /// The region's fly.
    pub fn fly(&self) -> &FlyState {
        &self.fly
    }

    /// The globe's fly.
    pub fn globe(&self) -> &GlobeFlight {
        &self.flight.0
    }

    /// The region's fly, to fly it (not a placement).
    pub fn fly_mut(&mut self) -> &mut FlyState {
        &mut self.fly
    }

    /// The globe's fly, to fly it (not a placement).
    pub fn globe_mut(&mut self) -> &mut GlobeFlight {
        &mut self.flight.0
    }

    /// Records a placement of the region's fly and returns it to place.
    pub fn place_in_region(&mut self) -> &mut FlyState {
        self.record();
        &mut self.fly
    }

    /// Records a placement of the globe's fly and returns it to place.
    pub fn place_on_globe(&mut self) -> &mut GlobeFlight {
        self.record();
        &mut self.flight.0
    }

    fn record(&mut self) {
        if let Some(placements) = self.placements.as_mut() {
            placements.record();
        }
    }
}

#[test]
fn placement_counter_wraps() {
    let mut placements = FlyPlacements(u32::MAX);
    placements.record();
    assert_eq!(placements.count(), 0);
}
