//! Flight writes distinguish continuous movement from discontinuous placement.
use crate::fly_camera::FlyState;
use crate::globe_flight::GlobeFlightState;
use bevy::prelude::*;
use timefly_core::flight::globe::GlobeFlight;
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
