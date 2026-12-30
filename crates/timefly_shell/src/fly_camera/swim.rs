//! Diving under the water and swimming there as a nymph: the shell of
//! [`timefly_core::flight::dive`]. [`step_dive`] runs before the fly's own step. It reads the
//! water under the fly, decides whether it goes under or comes up, puts the fly on the other side
//! of the surface in the frame the froth hides everything, and swims it while it is below.
//! [`water_chase_pose`] places the camera down there, between the bed and the surface.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec2;
use timefly_core::flight::chase::orbit_elevation_deg;
use timefly_core::flight::dive::{
    Column, DRIFT_MPS, Dive, DiveInputs, SURFACE_CLEARANCE_M, Swap, Swim, TIGHTEST, Water,
    downstream, nearest_water, swim, swim_wish, wet_share,
};

use super::chase::look_up_rig;
use super::*;
use crate::application::dive::{Barred, ClearPools, DiveState, WaterHere, Waters};
use crate::application::flight::look_step;
use crate::application::placement::FlyPlacements;
use crate::application::view::{BedObstacles, Canals, CloudDensity, IceFloes};

/// The camera behind the nymph keeps this far (m) from it: nearer than to the fly in the air, whose
/// wings make it broad from behind.
pub const SWIM_CHASE_M: f64 = 0.75;
/// ...this far off the bed...
const EYE_BED_CLEARANCE_M: f64 = 0.15;
/// ...and this far under the surface, both less in shallow water ([`Column::tightness`])...
const EYE_SURFACE_CLEARANCE_M: f64 = 0.12;
/// ...but never so near the surface that the view cuts through it.
const EYE_SURFACE_NEAREST_M: f64 = 0.07;
/// The eye keeps over water this deep (m), or over this share of the nymph's own depth of water
/// where that is less.
const EYE_DEPTH_M: f64 = 0.5;
const EYE_DEPTH_SHARE: f64 = 0.7;
/// Looking down from right under the surface, where the eye can't rise over the nymph, it comes in
/// no nearer than this (m)...
const SURFACE_NEAREST_M: f64 = 0.35;
/// ...and only as far as keeps the nymph within this (degrees) of the view's centre.
const NYMPH_HIGHEST_DEG: f64 = 10.0;
/// How far under the surface the nymph starts (m), and how far over it the fly comes out, past
/// the clearance each keeps.
const SWAP_PAST_M: f64 = 0.4;
/// The fly counts as hovering on the water within this (m) of its lowest over it.
const ON_WATER_SLACK_M: f64 = 0.06;
/// A level control past this share flies the fly along: it is skimming, not hovering.
const HOVER_MAX: f32 = 0.05;
/// The nymph this close (m) under its ceiling is at the surface.
const AT_SURFACE_M: f64 = 0.04;
/// The river's way is read again after this much swimming (m).
const DRIFT_EVERY_M: f64 = 6.0;

/// After a journey through time the nymph's water is looked for this far (m) from the middle of
/// its new region...
const ARRIVE_WITHIN_M: f64 = 140_000.0;
/// ...and this far from where it was put if sea ice turns out to cover that.
const CLEAR_OF_ICE_WITHIN_M: f64 = 3_000.0;

/// The current that carries the nymph, read again now and then.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Drift {
    read_at: Option<DVec2>,
    way: DVec2,
}

impl Drift {
    fn mps(&mut self, waters: &Waters, p: DVec2) -> DVec2 {
        if self.read_at.is_none_or(|at| at.distance(p) > DRIFT_EVERY_M) {
            self.read_at = Some(p);
            self.way = downstream(p, |q| waters.river_level_m(q)).unwrap_or_default();
        }
        self.way * DRIFT_MPS
    }
}

/// What the dive reads of the world and what it may change besides the fly.
#[derive(SystemParam)]
pub(super) struct DiveWorld<'w> {
    nav: Option<Res<'w, Navigation>>,
    region: Option<Res<'w, ActiveRegion>>,
    intent: Res<'w, FlightIntent>,
    near: Option<Res<'w, NearObstacles>>,
    on_bed: Option<Res<'w, BedObstacles>>,
    floes: Option<Res<'w, IceFloes>>,
    canals: Option<Res<'w, Canals>>,
    clear: Option<Res<'w, ClearPools>>,
    placements: Option<Res<'w, FlyPlacements>>,
    limits: ResMut<'w, ThrottleLimits>,
    cloud: Option<ResMut<'w, CloudDensity>>,
}

/// How far (m) under the surface of `w` the eye stays.
fn eye_depth_m(w: &Column) -> f64 {
    (EYE_SURFACE_CLEARANCE_M * w.tightness()).max(EYE_SURFACE_NEAREST_M)
}

/// Whether the fly at `p` is as low as it flies over water of `level_m`. `surface_m` is what it
/// flies over there: the water's level, or the ground a city's canal is painted on.
fn hovers_on(p: DVec3, level_m: f64, surface_m: f64) -> bool {
    p.y - level_m.max(surface_m) <= f64::from(FLY_CLEARANCE_M) + ON_WATER_SLACK_M
}

/// Whether the player asks down while hovering: a fly on its way only skims.
fn pressing_down(intent: &FlightIntent) -> bool {
    let m = intent.movement.move_local;
    intent.climb_held < 0.0 && m.x.abs() <= HOVER_MAX && m.z.abs() <= HOVER_MAX
}

/// Whether the nymph that was in `from` is in the same kind of water in `to`: a river may have
/// been dammed since, and a lake may not have been yet.
fn same_kind(from: Water, to: Water) -> bool {
    match from {
        Water::Sea => to == Water::Sea,
        Water::Canal => to != Water::Sea,
        Water::Lake | Water::River { .. } => matches!(to, Water::Lake | Water::River { .. }),
    }
}

/// The nymph put into the `water` nearest where it is, at the depth it was at, if any lies within
/// `limit_m`.
fn put_in_water(
    state: &DiveState,
    fly: &mut FlyState,
    waters: &Waters,
    limit_m: f64,
) -> Option<DiveState> {
    let was = state.water?;
    let nearest = |holds: fn(&Column) -> bool| {
        nearest_water(fly.pos_m.xz(), limit_m, |q| {
            waters.ebbed(q).is_some_and(|c| holds(&c)) && same_kind(was.kind, waters.kind(q))
        })
    };
    // Shallows only where there is nothing better.
    let at = nearest(Column::roomy).or_else(|| nearest(Column::divable))?;
    let column = waters.column(at)?;
    let y = (column.level_m - was.depth_m)
        .min(column.ceiling_m() - SWAP_PAST_M)
        .max(column.floor_m());
    fly.pos_m = DVec3::new(at.x, y, at.y);
    still(fly);
    Some(DiveState {
        swim: Swim::default(),
        water: Some(WaterHere::new(column, waters.kind(at), y)),
        ..*state
    })
}

/// The dive of a fly put at `p`: a view shared from under the water, or a flight left there, opens
/// in it. None in the air.
fn put_under(waters: &Waters, p: DVec3) -> Option<DiveState> {
    waters.ebbed(p.xz()).filter(Column::divable)?;
    let column = waters.column(p.xz())?;
    // A mine or a cave may run on under the bed.
    (column.bed_m..=column.ceiling_m())
        .contains(&p.y)
        .then(|| DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(WaterHere::new(column, waters.kind(p.xz()), p.y)),
            ..DiveState::default()
        })
}

/// A frame of the nymph's journey to another year: it waits behind the froth, and is put into its
/// water once the region there is drawn (`arrived`). Without any it is left in the air, where
/// navigation put it.
fn travel(world: &mut DiveWorld, state: &mut ResMut<DiveState>, fly: &mut FlyState, arrived: bool) {
    let travel_s = state.travel_s.unwrap_or(0.0) + world.intent.dt_s.max(0.0);
    let mut next = DiveState {
        swim: Swim::default(),
        barred: None,
        travel_s: Some(travel_s),
        ..**state
    };
    if let Some(region) = world.region.as_ref().filter(|_| arrived) {
        let waters =
            Waters::new(&region.grid, None, fly.pos_m.xz()).with_canals(world.canals.as_deref());
        next = put_in_water(&next, fly, &waters, ARRIVE_WITHIN_M).unwrap_or_default();
    }
    world.limits.set_if_neq(ThrottleLimits::default());
    state.set_if_neq(next);
}

/// Steps the dive and, below the surface, the nymph.
pub(super) fn step_dive(
    mut world: DiveWorld,
    mut state: ResMut<DiveState>,
    mut fly: ResMut<FlyState>,
    mut drift: Local<Drift>,
    mut placed: Local<u32>,
) {
    let placements = world.placements.as_deref().map_or(0, |p| p.count());
    let moved = std::mem::replace(&mut *placed, placements) != placements;
    let phase = world.nav.as_ref().map(|n| n.phase);
    if state.submerged() && matches!(phase, Some(NavPhase::ChangingSnapshot { .. })) {
        *drift = Drift::default();
        travel(&mut world, &mut state, &mut fly, moved);
        return;
    }
    let flying = phase.is_none_or(|p| p.is_flying());
    let Some(region) = world.region.as_ref().filter(|_| flying) else {
        // No region to be in the water of: back in the air.
        state.set_if_neq(DiveState::default());
        return;
    };
    let p = fly.pos_m;
    let waters = Waters::new(&region.grid, world.floes.as_deref(), p.xz())
        .with_canals(world.canals.as_deref());
    if moved {
        *drift = Drift::default();
        state.set_if_neq(put_under(&waters, p).unwrap_or_default());
        return;
    }
    let mut here = waters.column(p.xz());
    // The new region's ice is only known now that it is drawn.
    let mut frozen = false;
    if state.travel_s.is_some() {
        state.travel_s = None;
        if here.is_none() {
            match put_in_water(&state, &mut fly, &waters, CLEAR_OF_ICE_WITHIN_M) {
                Some(next) => *state = next,
                None => frozen = true,
            }
            here = waters.column(fly.pos_m.xz());
        }
    }
    let p = fly.pos_m;
    let intent = &*world.intent;
    let dt_s = intent.dt_s.min(f64::from(MAX_STEP_S));
    let (scroll_forward, scroll_climb) = intent.scroll_move_at(chase_look_pitch_deg(fly.pitch));
    let up = f64::from(intent.movement.move_local.y + scroll_climb);
    let hovered = here.filter(Column::wades).filter(|w| {
        let surface_m = flight_surface_m(&region.grid, &LodSettings::region(), p.x, p.z);
        hovers_on(p, w.level_m, surface_m)
    });
    let on_water = hovered.is_some() && waters.ebbed(p.xz()).is_some_and(|w| w.divable());
    let inputs = DiveInputs {
        dt_s,
        pressing_down: on_water && pressing_down(intent),
        pressing_up: state.barred == Some(Barred::Shore)
            || (up > 0.0 || intent.climb_held > 0.0)
                && here.is_none_or(|w| p.y >= w.ceiling_m() - AT_SURFACE_M),
        called_up: intent.leave || world.nav.as_ref().is_some_and(|n| n.leaves_water) || frozen,
    };
    let (dive, swap) = state.dive.step(&inputs);
    let mut next = DiveState {
        dive,
        on_water: on_water && !dive.submerged(),
        ..*state
    };
    match swap {
        Some(Swap::ToWater) => {
            *drift = Drift::default();
            next.swim = Swim::default();
            if let Some(w) = here {
                fly.pos_m.y = (w.ceiling_m() - SWAP_PAST_M).max(w.floor_m());
            }
            still(&mut fly);
        }
        Some(Swap::ToAir) => {
            let surface = flight_surface_m(&region.grid, &LodSettings::region(), p.x, p.z);
            fly.pos_m.y = surface + f64::from(FLY_CLEARANCE_M) + SWAP_PAST_M;
            still(&mut fly);
        }
        None => {}
    }
    if dive.submerged() {
        let orbit_delta = intent
            .orbit
            .and_then(|o| matches!(o.pivot, OrbitPivot::Region(_)).then_some(o.delta));
        let input = FlyInput {
            look_delta: orbit_delta.unwrap_or(intent.look_delta),
            turn: intent.movement.turn,
            dt_s: dt_s as f32,
            // The view may tilt far up, to the surface, as under a roof.
            indoors: true,
            ..default()
        };
        let (yaw, pitch) = look_step(&fly, &input, true);
        let m = intent.movement.move_local.as_dvec3();
        // The nymph waits while the froth closes over it.
        let wish = if dive.closing() {
            DVec3::ZERO
        } else {
            swim_wish(
                DVec3::new(m.x, up, m.z - f64::from(scroll_forward)),
                f64::from(yaw),
            )
        };
        let from = fly.pos_m;
        let near = world.near.as_deref().map_or(&[][..], |n| &n.0);
        let on_bed = world.on_bed.as_deref().map_or(&[][..], |n| &n.0);
        let obstacles = [near, on_bed].concat();
        let (at, motion) = swim(
            from,
            next.swim,
            wish,
            drift.mps(&waters, from.xz()),
            dt_s,
            |q| waters.swum(q),
            &obstacles,
        );
        next.swim = motion;
        next.barred = waters.barred(at.xz(), wish);
        let swum = FlyState {
            pos_m: at,
            yaw,
            pitch,
            ..*fly
        };
        fly.set_if_neq(swum);
        // Outside the water only if it froze or drained round it: the last look holds.
        if let Some(w) = waters.column(at.xz()) {
            let water = WaterHere::new(w, waters.kind(at.xz()), at.y);
            let pools = world.clear.as_deref();
            next.water = Some(pools.map_or(water, |pools| pools.clear(water, at.xz())));
        }
        // A throttle that dives on stops at the bed; one that climbs goes on, out of the water.
        world.limits.set_if_neq(ThrottleLimits {
            at_floor: up < 0.0 && dt_s > 0.0 && at.y >= from.y - FLOOR_TOLERANCE_M,
            ..default()
        });
    } else {
        next.water = None;
        // The water is drawn solid, so nothing else tells why a held descent does nothing.
        next.barred = hovered
            .filter(|_| !on_water && pressing_down(intent))
            .map(|w| {
                if w.divable() {
                    Barred::Ebb
                } else {
                    Barred::Shallow
                }
            });
    }
    state.set_if_neq(next);
    if let Some(cloud) = world.cloud.as_mut()
        && dive.crossing()
    {
        cloud.raise(dive.froth());
    }
}

/// Leaves the bounce and the push of the world left behind.
fn still(fly: &mut FlyState) {
    fly.bounce = Vec3::ZERO;
    fly.pushing = None;
}

/// The chase pose for the nymph `fly` in `waters`, [`SWIM_CHASE_M`] behind and a little above it.
/// A tilt of the view swings the eye round the nymph, which keeps its place near the view's
/// centre, between the bed and the surface: with too little water over or under the nymph the eye
/// comes nearer, then stays where it is.
pub(super) fn water_chase_pose(fly: &FlyState, waters: &Waters) -> ChasePose {
    let p = fly.pos_m;
    let forward = (Quat::from_rotation_y(fly.yaw) * Vec3::NEG_Z).as_dvec3();
    let look = chase_look_pitch_deg(fly.pitch);
    let (lowest, highest) = waters.column(p.xz()).map_or((p.y, p.y), |w| {
        let off_bed_m = EYE_BED_CLEARANCE_M * w.tightness();
        (w.bed_m + off_bed_m, w.level_m - eye_depth_m(&w))
    });
    let room = |_: f64| p.y - lowest;
    let orbit = orbit_elevation_deg(look);
    let (distance, elevation) = look_up_rig(look, SWIM_CHASE_M, orbit, room);
    let over = (highest - p.y).max(0.0);
    let (distance, elevation) = under_surface(distance, elevation, look, over);
    chase_pose_at(p, forward, DVec3::Y, distance, elevation, look)
}

/// The eye's distance from the nymph (m) and elevation (degrees), wanted `distance` and
/// `elevation_deg` for a look of `look_deg`, with room for it to rise `over_m` above the nymph.
fn under_surface(distance: f64, elevation_deg: f64, look_deg: f64, over_m: f64) -> (f64, f64) {
    let rise = elevation_deg.to_radians().sin();
    if rise * distance <= over_m {
        return (distance, elevation_deg);
    }
    let least = (look_deg - NYMPH_HIGHEST_DEG).to_radians().sin();
    let near = if least * distance > over_m {
        (over_m / least).max(SURFACE_NEAREST_M)
    } else {
        distance
    };
    (near, rise.min(over_m / near).asin().to_degrees())
}

/// `pose` for the nymph at `fly`, its eye drawn in until it is over water again and kept between
/// the bed and the surface there. The view keeps its direction.
pub(super) fn keep_eye_in_water(fly: DVec3, pose: ChasePose, waters: &Waters) -> ChasePose {
    let own_m = waters.column(fly.xz()).map_or(0.0, |w| w.depth_m());
    let deep = EYE_DEPTH_M.min(EYE_DEPTH_SHARE * own_m);
    let share = wet_share(fly.xz(), pose.eye.xz(), deep, |q| waters.column(q));
    let mut eye = fly + (pose.eye - fly) * share;
    if let Some(w) = waters.column(eye.xz()) {
        let top = w.level_m - eye_depth_m(&w);
        let bottom = w.bed_m + EYE_BED_CLEARANCE_M * w.tightness();
        eye.y = eye.y.min(top).max(bottom.min(top));
    }
    ChasePose {
        eye,
        target: eye + (pose.target - pose.eye),
        up: pose.up,
    }
}

const _: () = assert!(EYE_SURFACE_CLEARANCE_M < SURFACE_CLEARANCE_M);
const _: () = assert!(EYE_SURFACE_NEAREST_M < SURFACE_CLEARANCE_M * TIGHTEST);

/// Whether the fly waits for the swap or swims: its own step then does not run.
pub(super) fn holds_fly(dive: Dive) -> bool {
    dive.submerged() || dive.closing()
}
