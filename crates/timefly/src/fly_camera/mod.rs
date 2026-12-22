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
//! The step is a pure function ([`fly_step`]), like M1's orbit camera. Its rules:
//!
//! - **Speed scales with height above the surface** ([`fly_speed`]): one [`SPEED_PER_M_AGL`] of
//!   the height per second, so every height feels as quick to cross, never under
//!   [`MIN_SPEED_MPS`] (2 m/s since M4: grass height is slow enough to look at).
//! - **Clearance.** The fly never ends a step below `surface + FLY_CLEARANCE_M` (0.5 m since M4
//!   Task 11; M3's 150 m is navigation's `NAV_FLOOR_M`), the surface being the drawn one
//!   ([`flight_surface_m`]): the higher of LOD 0's drawn ground (with its detail relief) and the
//!   water (the sea at `y = 0`, a lake, a river). A dry basin below sea level is ground like any
//!   other. A step is split into substeps of at most [`MAX_SUBSTEP_M`], or [`LOW_SUBSTEP_M`]
//!   below [`LOW_SUBSTEP_AGL_M`] or among obstacles reaching the fly's height, and the floor is
//!   applied after each, so a long boosted step follows the terrain instead of tunnelling
//!   through a ridge, and a low one never steps over a thin trunk.
//! - **Obstacles: bounce, or slide** (M4 design §5.5, §8 A6). After each substep the fly (a
//!   [`FLY_RADIUS_M`] sphere) is pushed out of every trunk ([`Obstacle::Capsule`], horizontally),
//!   boulder ([`Obstacle::Sphere`]), building and hull ([`Obstacle::OrientedBox`], M5 Task 11)
//!   it is in, along the contact normal, and its motion into
//!   the obstacle is removed for the rest of the step: it slides. Faster than [`BOUNCE_MIN_MPS`]
//!   into it, and with no bounce in the last [`BOUNCE_COOLDOWN_S`], it also bounces: a velocity
//!   of [`BOUNCE_RESTITUTION`] times the speed in, along the normal, held in
//!   [`FlyState::bounce`] and fading to nothing over [`BOUNCE_DECAY_S`] ([`bounce_share`]),
//!   added to the player's motion, once per push (ruling R11-2: a further bounce off the same
//!   obstacle waits until the keys stop pushing into it or the fly slides clear of it,
//!   [`FlyState::pushing`]); each bounce is
//!   reported ([`fly_step_reporting`]) and the shell
//!   sends it as [`FlyBumped`]. A substep the push-outs cannot resolve (wedged between two
//!   obstacles) is undone, so the fly never ends inside one. Contacts never turn the fly. The
//!   obstacles are the drawn trunks, boulders, buildings and hulls near it, [`NearObstacles`].
//! - **A soft ceiling** at [`CAMERA_CEILING_M`], the region's cloud base: climbing slows over
//!   the last [`CEILING_EASE_M`] (to no less than [`CEILING_MIN_EASE`] of its speed) and stops
//!   at the ceiling.
//! - **No edge here:** the inner field's edge ([`EDGE_M`]) is crossed by a hop to the
//!   neighbouring region (M3 Task 9, `crate::region::navigate`), which replaced M2's soft edge.
//!   Navigation also decides when the keys fly at all ([`crate::region::navigate::NavPhase::fly_controls`]): during a
//!   hop's lift the height is the lift's, and while it holds in the cloud the fly drifts. A
//!   confined step stops on the edge exactly (in f64, `confine_m`).
//!
//! (The clearance and ceiling hold the fly; the chase camera keeps its own clearance,
//! [`CHASE_CLEARANCE_M`].)
//!
//! **The chase camera** is the terrain scene's own `RegionCamera` entity (a root entity, so its
//! `Transform` is its world transform, which the patch planner reads). [`FlyState`] is a
//! resource: the step system ([`FlySystems::Step`]) writes it from flight intent while
//! the player is flying, and [`FlySystems::Apply`] places the camera every frame:
//! [`region_chase_pose`] puts the eye behind the fly's heading and above it at
//! `chase_distance_m` (close behind low down, about 1 m at grass height, M3's distance from
//! 118 m up), looking [`chase_look_pitch_deg`] below the horizontal (so the view pitch tilts the
//! view), lifted clear of the ground. The smoothing works in the fly's frame: the eye's and the
//! target's offsets from the fly glide with [`critically_damped`] smoothing
//! ([`CHASE_SMOOTHING_S`]) and are added to the fly's current position, so the camera follows
//! the fly's motion rigidly and only turns and view changes glide. Then a spring arm
//! ([`chase::ChaseArm`], ruling R11-1) pulls the eye in toward the fly when a trunk or boulder stands
//! on the line between them (and eases it back out), and the result is lifted again to
//! [`CHASE_CLEARANCE_M`], so the camera never enters a hill or looks at the fly through bark.
//! The near plane follows the eye's distance to the fly ([`region_near_m`]). While the fly's
//! landing spot ([`LandingSpot`], found after the step) would sit low in the view, the eye drops
//! lower relative to the fly and then pulls further back
//! ([`timefly_core::flight::landing::landing_rig`], eased over [`LANDING_RIG_EASE_S`]), leaving
//! the view's pitch alone, so the spot's ring stays in sight above the HUD (owner's requests,
//! 2026-12-08). Under a roof the view tilts on up to [`INDOOR_MAX_PITCH_DEG`], the eye swinging
//! down round the fly to keep it in sight. The same set writes the dragonfly's `FlyPose` (scaled by `region_fly_scale`: its true 8 cm low down, holding its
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
mod step;

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
pub use chase::{
    CHASE_ARM_EASE_S, CHASE_ARM_RADIUS_M, CHASE_LOOK_MARGIN_DEG, CHASE_LOOK_MAX_DEG,
    CHASE_LOOK_MIN_DEG, CHASE_SMOOTHING_S, CHASE_SNAP_DISTANCES, INDOOR_FAR_M, INDOOR_LOOK_MIN_DEG,
    INDOOR_NEAREST_M, LANDING_RIG_EASE_S, chase_look_pitch_deg, critically_damped,
    pitch_for_look_deg, region_chase_pose, region_chase_pose_rigged, region_near_m,
};
pub(crate) use chase::{ChaseGlide, FlyChase, FlyFlourish, FlyTurn, apply_fly};
pub use landing::LandingSpot;
pub use step::{
    FlyWish, bounce_share, fly_step, fly_step_reporting, fly_wish, heads_into, sweep_fly,
};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::LodSettings;

use timefly_core::flight::altitudes::{
    CHASE_CLEARANCE_M, CHASE_ELEVATION_DEG, REGION_CLOUD_BAND_M, REGION_CLOUD_BASE_M,
};
pub use timefly_core::flight::chase::CHASE_START_LOOK_DEG;
use timefly_core::flight::chase::{
    ChasePose, chase_distance_m, chase_pose_at, lift_above_ground, region_fly_scale,
};
use timefly_core::flight::obstacles::CONTACT_SLOP_M;
pub use timefly_core::flight::obstacles::Obstacle;

use crate::application::position::{Altitude, FlyAltitude};
use crate::application::view::NearObstacles;
use crate::application::view::REGION_FOV_DEG;
use crate::application::view::Underground;
use crate::application::view::{DrawnRegion, RegionViewSystems, TerrainSceneSystems};
use crate::creature::{FlyPose, HOVER_EASE_S, bank_step, hover_offset, pitch_step};
use crate::diagnostics::aspects::DiagnosticsAppExt;
pub use crate::flight_input::{CLIMB_RANGE, CRUISE_RANGE, FlightAxes as KeyInput, clamp_axes};
use crate::flight_input::{FlightIntent, ThrottleControl, ThrottleLimits, add_flight_input};
use crate::region::navigate::{NavPhase, Navigation, NavigationSystems};
use crate::region::{ActiveRegion, CAMERA_START_ALTITUDE_M};
use crate::render_origin::{RenderOrigin, add_render_origin};

/// The least height above the drawn surface ([`flight_surface_m`]: the drawn ground or the water
/// over it) the fly ends any step at (M4 design §5.5; M2/M3's was 150 m, kept by navigation as
/// `NAV_FLOOR_M`).
pub const FLY_CLEARANCE_M: f32 = 0.5;
/// The fly's ceiling above sea level: the region's cloud base (M3 design §7.3; M2's was 60 km).
pub const CAMERA_CEILING_M: f32 = REGION_CLOUD_BASE_M as f32;
/// Climbing slows over this last stretch below the ceiling: the cloud base's band.
pub const CEILING_EASE_M: f32 = REGION_CLOUD_BAND_M as f32;
/// The slowest the climb gets under the ceiling, as a fraction of the climb speed *(call)*: the
/// ease never stalls short of the base, so the climb out (`REGION_CLOUD_BASE_M − 1 km`, ruling
/// P3) is always reached, and the fly stops at the base itself.
pub const CEILING_MIN_EASE: f32 = 0.1;
/// The starting pitch: looking north and down this much (M2 design §6.1).
pub const START_PITCH_DEG: f32 = 20.0;
pub use timefly_core::flight::speed::{MAX_SPEED_MPS, MIN_SPEED_MPS, SPEED_PER_M_AGL, fly_speed};
/// Radians of turn per dragged pixel.
pub const LOOK_RADIANS_PER_PX: f32 = 0.003;
/// How fast `←` / `→` turn the camera.
pub const TURN_DEG_PER_S: f32 = 60.0;
/// The view pitch's range (degrees): exactly the pitches whose chase look stays within
/// [`CHASE_LOOK_MIN_DEG`]..=[`CHASE_LOOK_MAX_DEG`], so a drag never has a dead zone. With a 60°
/// view: −50° (looking 45° down) to 0° (looking 5° up).
pub const MIN_PITCH_DEG: f32 = pitch_for_look_deg(CHASE_LOOK_MAX_DEG);
/// See [`MIN_PITCH_DEG`].
pub const MAX_PITCH_DEG: f32 = pitch_for_look_deg(CHASE_LOOK_MIN_DEG);
/// The highest view pitch under a roof (degrees): 70°, the look [`INDOOR_LOOK_MIN_DEG`].
pub const INDOOR_MAX_PITCH_DEG: f32 = pitch_for_look_deg(INDOOR_LOOK_MIN_DEG);
/// How fast a view tilted above [`MAX_PITCH_DEG`] comes back down to it as the fly flies out from
/// under the roof.
pub const OUTDOOR_PITCH_DEG_PER_S: f32 = 60.0;
/// A frame longer than this moves the camera only this far: a hitch never flings it.
pub const MAX_STEP_S: f32 = 0.5;
/// The longest horizontal move between two floor checks within a step.
pub const MAX_SUBSTEP_M: f32 = 250.0;
/// Below [`LOW_SUBSTEP_AGL_M`] the substeps are at most this long (m, 3D), so the fly cannot
/// pass through a thin trunk between two checks.
pub const LOW_SUBSTEP_M: f32 = 0.1;
/// See [`LOW_SUBSTEP_M`].
pub const LOW_SUBSTEP_AGL_M: f32 = 20.0;
/// The fly's collision radius (m; parent §11.1).
pub const FLY_RADIUS_M: f32 = 0.1;
/// A contact faster than this (m/s, into the obstacle) bounces (design §8 A6)...
pub const BOUNCE_MIN_MPS: f32 = 0.5;
/// ...back along the contact normal at this share of the speed into it...
pub const BOUNCE_RESTITUTION: f32 = 0.4;
/// ...the bounce fading to nothing over this long (s)...
pub const BOUNCE_DECAY_S: f32 = 0.3;
/// ...and no second bounce starts within this long of the last (s): it only slides.
pub const BOUNCE_COOLDOWN_S: f32 = 0.4;
/// Half the inner field: a hop crosses the edge here, on either axis.
pub use timefly_core::flight::hop::EDGE_M;

pub use crate::application::flight::FlyState;

impl Default for FlyState {
    fn default() -> Self {
        FlyState {
            pos_m: DVec3::new(0.0, f64::from(CAMERA_START_ALTITUDE_M), 0.0),
            yaw: 0.0,
            pitch: -START_PITCH_DEG.to_radians(),
            bounce: Vec3::ZERO,
            since_bounce_s: BOUNCE_COOLDOWN_S,
            pushing: None,
        }
    }
}

impl FlyState {
    /// The start of a region (M2 design §6.1): [`CAMERA_START_ALTITUDE_M`] above the drawn
    /// surface at the centre (the higher of the ground and the water), looking north and pitched
    /// down [`START_PITCH_DEG`].
    pub fn start(grid: &RegionGrid) -> FlyState {
        let ground = flight_surface_m(grid, &LodSettings::region(), 0.0, 0.0);
        FlyState {
            pos_m: DVec3::new(0.0, ground + f64::from(CAMERA_START_ALTITUDE_M), 0.0),
            ..default()
        }
    }

    /// The camera's orientation.
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }

    /// The camera's transform, in region-local metres (cast to f32).
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.pos_m.as_vec3()).with_rotation(self.rotation())
    }
}

/// What the fly bounced off: a trunk ([`Obstacle::Capsule`]), a boulder ([`Obstacle::Sphere`]),
/// or a building or hull ([`Obstacle::OrientedBox`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BumpSurface {
    Wood,
    Rock,
    Wall,
}

/// The fly bounced off an obstacle (a domain event, sent once per bounce, for the sound
/// milestone's bump sounds; M4 plays none): what it hit and its speed into it (m/s).
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct FlyBumped {
    pub surface: BumpSurface,
    /// Unit normal pointing away from the obstacle at impact.
    pub normal: Vec3,
    pub speed_mps: f32,
}

/// One frame of flight input.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlyInput {
    /// Movement in the camera's axes, as multiples of [`fly_speed`] (limited by
    /// [`clamp_axes`]): `x` right in [−1, 1], `y` up in [`CLIMB_RANGE`] and `−z` forward in
    /// [`CRUISE_RANGE`], as Bevy's camera looks down `−z`. The horizontal speed is the larger of
    /// `|x|` and `|z|` along the normalised horizontal direction, and the vertical speed is
    /// `y`: the two are independent.
    pub move_local: Vec3,
    /// The wheel's climb this frame, as a multiple of [`fly_speed`] added to `move_local.y`
    /// after [`clamp_axes`] (a line is a burst of seconds, beyond the throttle range) and
    /// before the floor and the ceiling.
    pub scroll_climb: f32,
    /// Pointer movement while dragging, in logical pixels (y down).
    pub look_delta: Vec2,
    /// Turning in [−1, 1], `+1` to the right (`→`), at [`TURN_DEG_PER_S`].
    pub turn: f32,
    /// Descending, the step descends at least this fast (m/s): a hop's return the player
    /// descends through keeps its pace ([`NavPhase::return_descent_mps`], review fix round 1).
    pub min_descent_mps: f32,
    pub dt_s: f32,
    /// Keep the fly inside the inner field ([`timefly_core::flight::hop::confine`]), before the
    /// substeps, so their floors follow only the path it takes.
    pub confined: bool,
    /// Whether the fly is in a building, where the view tilts up to [`INDOOR_MAX_PITCH_DEG`].
    pub indoors: bool,
}

/// The fly camera's systems: [`FlySystems::Step`] turns input into [`FlyState`] while flying;
/// [`FlySystems::Apply`] moves the region camera to it. A scripted driver writes [`FlyState`]
/// after `Step` and before `Apply`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlySystems {
    Step,
    Apply,
}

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
                (step_fly, landing::find_landing_spot)
                    .chain()
                    .in_set(FlySystems::Step),
            )
            .add_systems(Update, apply_fly.in_set(FlySystems::Apply));
    }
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
    (path, indoors): (path::FlightPath, indoors::Indoors),
    mut bumps: MessageWriter<FlyBumped>,
    mut throttles: ThrottleControl,
    mut limits: ResMut<ThrottleLimits>,
) {
    // Around a hop's lift, navigation owns height and slows the fly in the cloud.
    let controls = nav.as_ref().and_then(|n| n.phase.fly_controls());
    let (Some(controls), Some(region)) = (controls, region) else {
        return;
    };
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
    let input = FlyInput {
        move_local: Vec3::new(
            m.x * controls.horizontal,
            if controls.vertical { m.y } else { 0.0 },
            m.z * controls.horizontal,
        ),
        scroll_climb: if controls.vertical {
            intent.scroll_climb()
        } else {
            0.0
        },
        look_delta: intent.look_delta,
        turn: intent.movement.turn,
        min_descent_mps,
        dt_s: intent.dt_s as f32,
        confined: controls.confined,
        indoors: indoors.at(p),
    };
    let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
    let candidates = path.obstacles(obstacles, &fly, &input, &ground);
    let obstacles = candidates.as_ref();
    // Inside the inner field (`input.confined`): past its edge only under a hop's opaque cloud.
    let before = fly.pos_m;
    let (next, bump) = match trace {
        Some(mut trace) => trace.region(*fly, input, &ground, obstacles),
        None => fly_step_reporting(*fly, input, &ground, obstacles),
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

/// The surface the fly flies over and its camera keeps clear of (m): the higher of the drawn
/// ground (LOD 0's triangles with every octave of detail relief,
/// [`drawn_ground_m`](timefly_core::terrain::drawn_ground_m), "what the fly hits is what is
/// drawn") and any drawn water covering that point.
pub fn flight_surface_m(grid: &RegionGrid, settings: &LodSettings, x_m: f64, z_m: f64) -> f64 {
    let ground = timefly_core::terrain::drawn_ground_m(grid, settings, x_m, z_m, 0);
    let ground =
        timefly_landmarks::surveyed_ground::floor(grid, settings, bevy::math::DVec2::new(x_m, z_m))
            .map_or(ground, |mound| ground.max(mound as f32));
    let water = timefly_core::terrain::blended_water(grid, x_m, z_m);
    if water.ribbon_m >= 0.0 && water.thickness_m > 0.0 {
        f64::from(ground.max(water.level_m))
    } else {
        f64::from(ground)
    }
}

#[cfg(test)]
mod tests;
