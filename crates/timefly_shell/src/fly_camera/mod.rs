//! The fly's flight in a region and its chase camera (M2 design §6.6, M3 design §5).
//! [`FlyState`] is the **fly's** pose (M3): the keys steer it as they steered M2's free camera,
//! and the region camera follows it from behind and above.
//!
//! The controls ([`crate::flight_input::throttle_step`]): `Shift+↑` / `↓` step the cruise
//! throttle and the altitude modifier (`Option` on a Mac, `Ctrl` elsewhere,
//! [`crate::flight_input::altitude_modifiers`]) with `↑` / `↓` the climb throttle; `Space`
//! stops both. `←` / `→` turn, or with `Shift` held fly sideways; `↑` / `↓` alone tilt the
//! view. A drag turns the fly and tilts the view (dragging down looks further down, as in M2;
//! the pitch never tilts the flight path). The model takes the speeds as multiples of
//! [`fly_speed`] ([`FlyInput::move_local`]).
//!
//! Under the water ([`swim`]) the fly is a nymph: its own step waits, the nymph swims, and the
//! camera keeps between the bed and the surface.
//!
//! The step itself and its rules are pure: [`fly_step`] (`application::flight::step`).
//!
//! (The clearance and ceiling hold the fly; the chase camera keeps its own clearance,
//! [`CHASE_CLEARANCE_M`].)
//!
//! **The chase camera** is the terrain scene's own `RegionCamera` entity (a root entity, so its
//! `Transform` is its world transform, which the patch planner reads). [`FlyState`] is a
//! resource: the step system ([`FlySystems::Step`]) writes it from flight intent while
//! the player is flying, and [`FlySystems::Apply`] places the camera every frame:
//! [`region_chase_pose`] puts the eye opposite the view ray at `chase_distance_m` (close behind
//! low down, about 1 m at grass height, M3's distance from 118 m up), looking
//! [`chase_look_pitch_deg`] below the horizontal from `0°` (directly behind pointing straight
//! ahead) to `90°` (directly overhead looking straight down), set smoothly by its height
//! above the ground while the fly moves forward, back, up or down. It is lifted clear of the
//! ground. The smoothing works in the fly's frame: the eye's and the
//! target's offsets from the fly (and the camera's up vector) glide with [`critically_damped`]
//! smoothing ([`CHASE_SMOOTHING_S`]) and are added to the fly's current position, so the camera
//! follows the fly's motion rigidly and only turns and view changes glide. Then a spring arm
//! ([`chase::ChaseArm`], ruling R11-1) pulls the eye in toward the fly when a trunk or boulder stands
//! on the line between them (and eases it back out), and the result is lifted again to
//! [`CHASE_CLEARANCE_M`], so the camera never enters a hill or looks at the fly through bark.
//! The near plane follows the eye's distance to the fly and its height ([`region_near_m`]).
//! While the fly's landing ring ([`LandingSpot`], found after the step) would be off the screen, the
//! camera makes room for it ([`timefly_core::flight::landing::landing_rig`], eased over
//! [`LANDING_ROOM_EASE_S`]): the fly moves up or down the screen, then the eye pulls back, then the
//! view tilts forward (owner, 2026-12-31). [`FlyState`]'s own pitch stays as it is.
//! Under a roof the view tilts on up to [`INDOOR_MAX_PITCH_DEG`], the eye swinging
//! on down below the fly. The same set writes the dragonfly's `FlyPose` (scaled by `region_fly_scale`: its true 8 cm low down, holding its
//! screen share from 30 m up; banked and bobbing) and the overlay's `FlyAltitude`. A scripted
//! driver (Task 10's bench) writes [`FlyState`] between the two sets.
//!
//! **Two spaces (M4 Task 1).** [`FlyState`] and the chase pose are region-local f64 metres, so
//! a 3 cm step 149 km out is exact. The camera's and the fly's transforms are drawn in render
//! space ([`crate::render_origin`]): [`apply_fly`] recentres the [`RenderOrigin`] on the chase
//! eye, then writes both transforms against it.

mod chase;
mod indoors;
mod landing;
mod path;
mod swim;

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
pub use chase::{
    CHASE_ARM_EASE_S, CHASE_ARM_RADIUS_M, CHASE_SMOOTHING_S, CHASE_SNAP_DISTANCES, INDOOR_FAR_M,
    INDOOR_NEAREST_M, LANDING_ROOM_EASE_S, critically_damped, region_chase_pose,
    region_chase_pose_among, region_near_m,
};
pub use chase::{ChaseGlide, FlyChase, FlyFlourish, FlyTurn, apply_fly};
pub use landing::LandingSpot;
use timefly_core::flight::altitudes::{CHASE_CLEARANCE_M, CHASE_ELEVATION_DEG};
pub use timefly_core::flight::chase::CHASE_START_LOOK_DEG;
use timefly_core::flight::chase::{
    ChasePose, chase_distance_m, chase_pose_at, lift_above_ground, region_fly_scale,
};
pub use timefly_core::flight::obstacles::Obstacle;
use timefly_core::terrain::LodSettings;

use crate::application::dive::DiveState;
use crate::application::flight::FlyCarry;
pub use crate::application::flight::{
    BOUNCE_COOLDOWN_S, BOUNCE_DECAY_S, BOUNCE_MIN_MPS, BOUNCE_RESTITUTION, BumpSurface,
    CAMERA_CEILING_M, CEILING_EASE_M, CEILING_MIN_EASE, CHASE_LOOK_MARGIN_DEG, CHASE_LOOK_MAX_DEG,
    CHASE_LOOK_MIN_DEG, CLIMB_RANGE, CRUISE_RANGE, EDGE_M, FLY_CLEARANCE_M, FLY_RADIUS_M,
    FlightAxes as KeyInput, FlyBumped, FlyInput, FlyState, FlyWish, INDOOR_LOOK_MIN_DEG,
    INDOOR_MAX_PITCH_DEG, LOOK_RADIANS_PER_PX, LOW_SUBSTEP_AGL_M, LOW_SUBSTEP_M, MAX_PITCH_DEG,
    MAX_SPEED_MPS, MAX_STEP_S, MAX_SUBSTEP_M, MIN_PITCH_DEG, MIN_SPEED_MPS,
    OUTDOOR_PITCH_DEG_PER_S, SPEED_PER_M_AGL, START_PITCH_DEG, TURN_DEG_PER_S, bounce_share,
    chase_look_pitch_deg, clamp_axes, flight_surface_m, fly_speed, fly_step, fly_step_reporting,
    fly_wish, heads_into, orbit_fly_step, pitch_for_look_deg, sweep_fly,
};
use crate::application::navigation::{NavPhase, Navigation};
use crate::application::position::{Altitude, FlyAltitude};
pub use crate::application::schedule::FlySystems;
use crate::application::schedule::{CarrySystems, NavigationSystems};
use crate::application::view::{
    DrawnRegion, NearObstacles, REGION_FOV_DEG, RegionViewSystems, TerrainSceneSystems, Underground,
};
use crate::creature::{FlyPose, HOVER_EASE_S, bank_step, hover_offset, pitch_step};
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::flight_input::{
    FlightIntent, OrbitPivot, OrbitStep, ThrottleControl, ThrottleLimits, add_flight_input,
};
use crate::region::ActiveRegion;
use crate::render_origin::{RenderOrigin, add_render_origin};

pub struct FlyCameraPlugin;

impl Plugin for FlyCameraPlugin {
    #[tracing::instrument(name = "FlyCameraPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_render_origin(app);
        add_flight_input(app);
        app.init_resource::<FlyState>()
            .init_resource::<FlyChase>()
            .init_resource::<FlyPose>()
            .init_resource::<FlyAltitude>()
            .init_resource::<LandingSpot>()
            .init_resource::<DiveState>()
            .init_resource::<FlyCarry>()
            .add_domain_event::<FlyBumped>()
            .configure_sets(
                Update,
                (FlySystems::Step, FlySystems::Apply)
                    .chain()
                    .after(NavigationSystems),
            )
            .configure_sets(Update, FlySystems::Apply.after(TerrainSceneSystems))
            // The cameras switch first, so a swap frame's pose is the active world's.
            .configure_sets(Update, FlySystems::Apply.after(RegionViewSystems))
            .add_systems(
                Update,
                (swim::step_dive, step_fly, landing::find_landing_spot)
                    .chain()
                    .in_set(FlySystems::Step),
            )
            .configure_sets(
                Update,
                CarrySystems
                    .after(FlySystems::Step)
                    .before(FlySystems::Apply),
            )
            .add_systems(
                Update,
                (
                    carry_fly.after(CarrySystems).before(FlySystems::Apply),
                    apply_fly.in_set(FlySystems::Apply),
                ),
            );
    }
}

/// Takes the fly along with the vehicle it is in, and the camera behind it.
fn carry_fly(
    mut carry: ResMut<FlyCarry>,
    mut fly: ResMut<FlyState>,
    mut chase: ResMut<FlyChase>,
    path: path::FlightPath,
) {
    let Some(moved) = carry.bypass_change_detection().0.take() else {
        return;
    };
    let before = *fly;
    fly.pos_m = moved.pos_m;
    fly.yaw += moved.yaw;
    let turn = Quat::from_rotation_y(moved.yaw);
    fly.bounce = turn * fly.bounce;
    // What it pushes against has moved as well.
    fly.pushing = fly.pushing.and_then(|(wall, normal)| {
        let Obstacle::OrientedBox {
            centre_m, half_m, ..
        } = wall
        else {
            return None;
        };
        let there = moved.pos_m + turn.as_dquat() * (centre_m - before.pos_m);
        Some((path.car_wall(there, half_m)?, turn * normal))
    });
    chase.carry(before.pos_m, &fly, moved.yaw);
}

/// Applies flight intent while navigation gives the region fly control.
#[expect(clippy::too_many_arguments, reason = "a Bevy system’s parameters")]
fn step_fly(
    trace: Option<ResMut<crate::application::simulation::SimulationTrace>>,
    nav: Option<Res<Navigation>>,
    region: Option<Res<ActiveRegion>>,
    intent: Res<FlightIntent>,
    mut fly: ResMut<FlyState>,
    near: Option<Res<NearObstacles>>,
    (path, indoors, dive): (path::FlightPath, indoors::Indoors, Res<DiveState>),
    mut bumps: MessageWriter<FlyBumped>,
    mut throttles: ThrottleControl,
    mut limits: ResMut<ThrottleLimits>,
) {
    // Around a hop's lift, navigation owns height and slows the fly in the cloud.
    let controls = nav.as_ref().and_then(|n| n.phase.fly_controls());
    let (Some(controls), Some(region)) = (controls, region) else {
        return;
    };
    if swim::holds_fly(dive.dive) {
        return;
    }
    let m = intent.movement.move_local;
    let grid = &region.grid;
    let settings = LodSettings::region();
    let p = fly.pos_m;
    let ground = Underground::floor_from(path.underground.as_deref(), p, |x, z| {
        flight_surface_m(grid, &settings, x, z)
    });
    let phase = nav.as_ref().map_or(NavPhase::Flying, |n| n.phase);
    // A hop's return the player descends through keeps its pace (review fix round 1).
    let dt_s = intent.dt_s.min(f64::from(MAX_STEP_S));
    let min_descent_mps = phase.return_descent_mps(p.y - ground(p.x, p.z), dt_s) as f32;
    let (scroll_forward, scroll_climb) = intent.scroll_move_at(chase_look_pitch_deg(fly.pitch));
    let input = FlyInput {
        move_local: Vec3::new(
            m.x * controls.horizontal,
            if controls.vertical { m.y } else { 0.0 },
            m.z * controls.horizontal,
        ),
        scroll_climb: if controls.vertical { scroll_climb } else { 0.0 },
        scroll_forward: if controls.horizontal > 0.0 {
            scroll_forward * controls.horizontal
        } else {
            0.0
        },
        look_delta: intent.look_delta,
        turn: intent.movement.turn,
        min_descent_mps,
        dt_s: intent.dt_s as f32,
        confined: controls.confined,
        indoors: indoors.at(p),
        keep_tilt: intent.keep_tilt,
    };
    let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
    let candidates = path.obstacles(obstacles, &fly, &input, &ground);
    let obstacles = candidates.as_ref();
    // Inside the inner field (`input.confined`): past its edge only under a hop's opaque cloud.
    let before = fly.pos_m;
    let (next, bump) = if let Some(OrbitStep {
        pivot: OrbitPivot::Region(pivot),
        delta,
    }) = intent.orbit
        && controls.horizontal > 0.0
    {
        orbit_fly_step(
            *fly,
            pivot,
            delta,
            input.dt_s,
            input.confined,
            input.indoors,
            &ground,
            obstacles,
        )
    } else {
        match trace {
            Some(mut trace) => trace.region(*fly, input, &ground, obstacles),
            None => fly_step_reporting(*fly, input, &ground, obstacles),
        }
    };
    if let Some(bump) = bump {
        // Stop a latched cruise within 30 degrees of directly into the bark or a wall.
        // A glancing impact still carries the fly along the trunk or the wall.
        let cruise = throttles.cruise();
        let stops = matches!(bump.surface, BumpSurface::Wood | BumpSurface::Wall);
        if stops && cruise != 0.0 {
            let heading = Quat::from_rotation_y(next.yaw) * Vec3::NEG_Z * cruise.signum();
            if -heading.dot(bump.normal) >= 30f32.to_radians().cos() {
                throttles.stop_cruise();
            }
        }
        bumps.write(bump);
    }
    if next != *fly {
        *fly = next;
    }
    // The throttles' limits (`crate::flight_input`): a descent that was asked for and went
    // nowhere down is resting on a floor (ground, water, a boulder or a trunk top) and stops.
    let q = next.pos_m;
    let at = ThrottleLimits {
        at_floor: input.move_local.y + input.scroll_climb < 0.0
            && input.dt_s > 0.0
            && q.y >= before.y - FLOOR_TOLERANCE_M,
        agl_m: (q.y - ground(q.x, q.z)) as f32,
        ..default()
    };
    if *limits != at {
        *limits = at;
    }
}

/// A descending step that lowers the fly by less than this (m) counts as resting on a floor,
/// for the throttles' limits.
const FLOOR_TOLERANCE_M: f64 = 1e-3;

#[cfg(test)]
mod tests;
