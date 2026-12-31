//! How the water round the nymph runs ([`Current`]). A river carries all that shows in it past the
//! nymph: the specks, the ripples overhead and the nets of light they cast, and it whips the
//! leaves. A fast one draws its specks out into streaks, tears its surface to foam and drags
//! clouds of bubbles down with it.

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::flight::dive::{DRIFT_MPS, downstream};
use timefly_core::water::Water;

use super::EYE_WRAP_M;
use crate::application::dive::{DiveState, RiverFlow, Waters};
use crate::application::flight::FlyEye;
use crate::application::view::DrawnRegion;
use crate::terrain::TerrainScene;
use crate::terrain::brisk::BRISK_FLOW_MPS;

/// The river is read afresh once the nymph has swum this far (m)...
const READ_EVERY_M: f64 = 2.0;
/// ...and the water turns to what it says in about this long (s).
const TURN_S: f32 = 0.8;
/// Rivers this fast (m/s) start to foam, and are as rough as they get.
const ROUGH_MPS: [f32; 2] = [1.2, 4.5];

/// The water's flow round the nymph; still in the air.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Current {
    /// Toward region +x and +z (m/s).
    pub flow_mps: Vec2,
    /// How far (m) it has run since the nymph came down, modulo [`EYE_WRAP_M`].
    pub carried_m: DVec2,
}

impl Current {
    /// Lets `dt_s` seconds pass in a river of flow `river`.
    fn run(&mut self, river: Vec2, dt_s: f32) {
        let turned = 1.0 - (-3.0 * dt_s / TURN_S).exp();
        self.flow_mps = self.flow_mps.lerp(river, turned);
        let carried = self.carried_m + (self.flow_mps * dt_s).as_dvec2();
        self.carried_m = carried.map(|m| m.rem_euclid(EYE_WRAP_M));
    }

    /// How rough the water is: 0 smooth, 1 white with air.
    pub fn rough(&self) -> f32 {
        let t = (self.flow_mps.length() - ROUGH_MPS[0]) / (ROUGH_MPS[1] - ROUGH_MPS[0]);
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// How the river at `p` flows, toward region +x and +z (m/s); zero in still water.
pub(super) fn river_flow(waters: &Waters, terrain: Option<&TerrainScene>, p: DVec2) -> Vec2 {
    if !matches!(waters.kind(p), Water::River { .. }) {
        return Vec2::ZERO;
    }
    let own = waters.flow_mps(p);
    if own != Vec2::ZERO {
        return own;
    }
    let kept = terrain.and_then(|t| t.brisk.flow_mps(&t.grid.inner, p.x, p.y));
    kept.map(Vec2::from_array).unwrap_or_else(|| {
        let way = downstream(p, |q| waters.river_level_m(q)).unwrap_or_default();
        (way * DRIFT_MPS).as_vec2()
    })
}

/// Whether the river at `p` runs briskly: the scene remembers that of its own rivers, and the
/// surveyed ones at the great waterfalls tell their flow.
pub(super) fn is_brisk(waters: &Waters, terrain: Option<&TerrainScene>, p: DVec2) -> bool {
    terrain.is_some_and(|t| t.brisk.at(&t.grid.inner, p.x, p.y))
        || waters.flow_mps(p).length() > BRISK_FLOW_MPS
}

/// What [`run_current`] last read of the river.
#[derive(Clone, Copy, Debug)]
pub(super) struct ReadFlow {
    at: DVec2,
    flow: Vec2,
}

/// Reads the river round the nymph and lets it run.
pub(super) fn run_current(
    dive: Res<DiveState>,
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    terrain: Option<Res<TerrainScene>>,
    time: Res<Time>,
    mut read: Local<Option<ReadFlow>>,
    mut current: ResMut<Current>,
) {
    let place = dive.view().and(fly.spot()).zip(region);
    let Some((spot, region)) = place else {
        *read = None;
        current.set_if_neq(Current::default());
        return;
    };
    let p = DVec2::new(spot.pos_m.x, spot.pos_m.z);
    let stale = |r: &ReadFlow| r.at.distance(p) > READ_EVERY_M;
    let first = read.is_none();
    if read.as_ref().is_none_or(stale) || region.is_changed() {
        let waters = Waters::new(&region.grid, None, p);
        let flow = river_flow(&waters, terrain.as_deref(), p);
        *read = Some(ReadFlow { at: p, flow });
    }
    let flow = read.map_or(Vec2::ZERO, |r| r.flow);
    if first {
        current.flow_mps = flow;
    }
    let mut next = *current;
    next.run(flow, time.delta_secs());
    current.set_if_neq(next);
}

/// Tells the swimming what carries the nymph: the river that is drawn.
pub(super) fn tell_river(current: Res<Current>, mut river: ResMut<RiverFlow>) {
    river.set_if_neq(RiverFlow(current.flow_mps));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_river_carries_the_water_downstream_and_never_out_of_the_wrap() {
        let mut current = Current::default();
        let river = Vec2::new(5.0, -2.0);
        for _ in 0..600 {
            current.run(river, 1.0 / 60.0);
        }
        assert!(current.flow_mps.abs_diff_eq(river, 1e-3));
        // Ten seconds of it, but for the start.
        assert!((45.0..50.0).contains(&current.carried_m.x), "{current:?}");
        let upstream = EYE_WRAP_M - current.carried_m.y;
        assert!((18.0..20.0).contains(&upstream), "{current:?}");
        // Still water stops it.
        for _ in 0..600 {
            current.run(Vec2::ZERO, 1.0 / 60.0);
        }
        assert!(current.flow_mps.length() < 1e-6);
    }

    #[test]
    fn only_fast_water_foams() {
        let rough = |mps| {
            Current {
                flow_mps: Vec2::X * mps,
                ..Current::default()
            }
            .rough()
        };
        assert_eq!([rough(0.0), rough(0.8), rough(1.2)], [0.0; 3]);
        assert!(rough(2.0) > 0.05 && rough(2.0) < rough(3.0));
        assert_eq!([rough(4.5), rough(7.0)], [1.0; 2]);
    }
}
