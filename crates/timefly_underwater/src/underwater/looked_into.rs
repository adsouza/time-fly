//! The water the player looks into ([`LookedInto`]): what the nymph swims in, or, from low over a
//! shore, the shallows under the fly, whose bed shows through them. What grows there and the
//! small animals are brought in round it.

use bevy::math::{DVec2, IVec2};
use bevy::prelude::*;
use timefly_core::region::grid::RegionSpec;
use timefly_core::vegetation::bed_life::{Plot, plots_round, plots_within};

use crate::application::dive::{DiveState, WaterHere, Waters};
use crate::application::flight::FlyEye;
use crate::application::view::{Canals, DrawnRegion};
use crate::water::SHOAL_DEPTH_M;

/// The shallows are looked into from no higher than this over the water (m).
const LOW_M: f64 = 32.0;
/// How far round the fly (m) what grows in them shows: less on the web.
const REACH_M: f64 = if cfg!(target_arch = "wasm32") {
    20.0
} else {
    32.0
};
/// They are sought afresh once the fly has gone this far (m).
const SEEK_EVERY_M: f64 = 2.0;
/// Water this deep (m) hides its bed from the air, but for a little to spare.
const SHOWS_M: f64 = SHOAL_DEPTH_M as f64 + 0.1;
/// What swims in the shallows keeps to water no deeper than this (m).
const HOLDS_M: f64 = 1.2;

/// A place in the water, and how it is looked at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub water: WaterHere,
    /// What is brought in is brought in round here (region-local m).
    pub at: DVec2,
    /// Water of the kind that is looked into: here, or the nearest from the air.
    pub wet: DVec2,
    /// The eye's height (m).
    pub y_m: f64,
    /// Through the surface, from above.
    pub from_air: bool,
}

impl Look {
    /// The tiles of `plot` that can be made out.
    pub fn plots(&self, plot: Plot) -> Vec<IVec2> {
        if self.from_air {
            plots_within(self.at, plot, REACH_M)
        } else {
            plots_round(self.at, plot, self.water.murk.sight_m)
        }
    }

    /// Whether a bed `depth_m` down shows.
    pub fn shows(&self, depth_m: f64) -> bool {
        !self.from_air || depth_m <= SHOWS_M
    }

    /// Whether what swims in water `depth_m` deep could come into sight.
    pub fn holds(&self, depth_m: f64) -> bool {
        !self.from_air || depth_m <= HOLDS_M
    }
}

/// The water looked into; `None` over dry land and high in the air.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct LookedInto(pub Option<Look>);

/// Where the shallows were last sought from, and found.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sought {
    eye: DVec2,
    spec: RegionSpec,
    near: Option<DVec2>,
}

/// The shallow water nearest `eye`, within [`REACH_M`] of it.
fn shallows(waters: &Waters, eye: DVec2) -> Option<DVec2> {
    let shallow = |p: &DVec2| {
        let depth = waters.column(*p).map(|c| c.depth_m());
        depth.is_some_and(|d| d > 0.0 && d <= SHOWS_M)
    };
    let ring = |r: u32| {
        let n = if r == 0 { 1 } else { 12 };
        (0..n).map(move |k| {
            let way = DVec2::from_angle(f64::from(k) / f64::from(n) * std::f64::consts::TAU);
            eye + way * REACH_M * f64::from(r) / 5.0
        })
    };
    (0..=5).flat_map(ring).find(shallow)
}

/// Finds the water the player looks into. From the air the shallows are sought again as the fly
/// moves on, and everything is brought in round the fly.
pub(super) fn look(
    dive: Res<DiveState>,
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    canals: Option<Res<Canals>>,
    mut sought: Local<Option<Sought>>,
    mut looked: ResMut<LookedInto>,
) {
    let next = fly.spot().zip(region).and_then(|(spot, region)| {
        let eye = DVec2::new(spot.pos_m.x, spot.pos_m.z);
        if let Some(water) = dive.view() {
            return Some(Look {
                water,
                at: eye,
                wet: eye,
                y_m: spot.pos_m.y,
                from_air: false,
            });
        }
        let waters = Waters::new(&region.grid, None, eye).with_canals(canals.as_deref());
        // High over the land there is nothing to look for.
        if spot.pos_m.y - waters.ground_m(eye) > 2.0 * LOW_M {
            return None;
        }
        let spec = region.grid.spec;
        let still = |s: &Sought| s.spec == spec && s.eye.distance(eye) < SEEK_EVERY_M;
        let near = match sought.filter(still) {
            Some(s) => s.near,
            None => {
                let near = shallows(&waters, eye);
                *sought = Some(Sought { eye, spec, near });
                near
            }
        }?;
        let column = waters.column(near)?;
        (spot.pos_m.y - column.level_m <= LOW_M).then(|| Look {
            water: WaterHere::new(column, waters.kind(near), column.level_m),
            at: eye,
            wet: near,
            y_m: spot.pos_m.y,
            from_air: true,
        })
    });
    looked.set_if_neq(LookedInto(next));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::flight::FlyState;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::math::DVec3;
    use timefly_core::terrain::LodSettings;
    use timefly_wildlife::test_support::bank;

    /// What the fly looks into from `pos` over a shore whose edge is along x = 0 and that falls
    /// `slope` toward +x.
    fn seen(pos: DVec3, slope: f32) -> Option<Look> {
        let mut world = World::new();
        let camera = world.spawn_empty().id();
        world.init_resource::<DiveState>();
        world.init_resource::<LookedInto>();
        world.insert_resource(FlyState {
            pos_m: pos,
            ..default()
        });
        world.insert_resource(DrawnRegion {
            grid: bank(0.0, slope, false).grid,
            camera,
            settings: LodSettings::region(),
            holds_cloud: false,
        });
        world.run_system_once(look).unwrap();
        world.resource::<LookedInto>().0
    }

    #[test]
    fn shallows_are_looked_into_from_low_over_them() {
        let here = seen(DVec3::new(5.0, 6.0, 0.0), 0.05).unwrap();
        assert!(here.from_air);
        assert_eq!(here.at, DVec2::new(5.0, 0.0));
        // From over the sand beside them too.
        let beside = seen(DVec3::new(-10.0, 6.0, 0.0), 0.05).unwrap();
        assert!(beside.wet.x > 0.0 && beside.at.x == -10.0);
        assert!(!here.plots(Plot::ALL[0]).is_empty());
        assert!(here.shows(0.3) && !here.shows(2.0));
        assert!(here.holds(1.0) && !here.holds(5.0));
        for none in [
            seen(DVec3::new(5.0, 40.0, 0.0), 0.05),
            seen(DVec3::new(-200.0, 14.0, 0.0), 0.05),
            // Deep water all round hides its bed.
            seen(DVec3::new(500.0, 6.0, 0.0), 0.05),
        ] {
            assert_eq!(none, None);
        }
    }
}
