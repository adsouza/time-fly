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
//!   [`FLY_RADIUS_M`] sphere) is pushed out of every trunk ([`Obstacle::Capsule`], horizontally)
//!   and boulder ([`Obstacle::Sphere`]) it is in, along the contact normal, and its motion into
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
//!   obstacles are the drawn trunks and boulders near it, [`NearObstacles`].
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
//! ([`ChaseArm`], ruling R11-1) pulls the eye in toward the fly when a trunk or boulder stands
//! on the line between them (and eases it back out), and the result is lifted again to
//! [`CHASE_CLEARANCE_M`], so the camera never enters a hill or looks at the fly through bark.
//! The near plane follows the eye's distance to the fly ([`region_near_m`]). The same set writes
//! the dragonfly's `FlyPose` (scaled by `region_fly_scale`: its true 8 cm low down, holding its
//! screen share from 30 m up; banked and bobbing) and the overlay's `FlyAltitude`. A scripted
//! driver (Task 10's bench) writes [`FlyState`] between the two sets.
//!
//! **Two spaces (M4 Task 1).** [`FlyState`] and the chase pose are region-local f64 metres, so
//! a 3 cm step 149 km out is exact. The camera's and the fly's transforms are drawn in render
//! space ([`crate::render_origin`]): [`apply_fly`] recentres the [`RenderOrigin`] on the chase
//! eye, then writes both transforms against it.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use timefly_core::terrain::LodSettings;
use timefly_core::worldgen::generate::RegionGrid;

use timefly_core::flight::altitudes::{
    CHASE_CLEARANCE_M, CHASE_ELEVATION_DEG, REGION_CLOUD_BAND_M, REGION_CLOUD_BASE_M,
};
pub use timefly_core::flight::chase::CHASE_START_LOOK_DEG;
use timefly_core::flight::chase::{
    ChasePose, chase_distance_m, chase_pose_at, lift_above_ground, region_fly_scale,
};
use timefly_core::flight::obstacles::CONTACT_SLOP_M;
pub use timefly_core::flight::obstacles::Obstacle;

use crate::creature::{FlyPose, HOVER_EASE_S, bank_step, hover_offset, pitch_step};
use crate::diagnostics::aspects::DiagnosticsAppExt;
pub use crate::flight_input::{CLIMB_RANGE, CRUISE_RANGE, FlightAxes as KeyInput, clamp_axes};
use crate::flight_input::{FlightIntent, ThrottleLimits, add_flight_input};
use crate::plants::obstacles::NearObstacles;
use crate::region::navigate::{NavPhase, Navigation, NavigationSystems};
use crate::region::{ActiveRegion, CAMERA_START_ALTITUDE_M};
use crate::render_origin::{RenderOrigin, add_render_origin};
use crate::terrain::view::REGION_FOV_DEG;
use crate::terrain::{RegionViewSystems, TerrainScene, TerrainSceneSystems};
use crate::ui::altitude::{Altitude, FlyAltitude};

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
/// Speed per metre of height above ground, per second *(call)*: at the 8 km start the camera
/// crosses the 300 km inner field in about 40 s; at the clearance it skims at 120 m/s.
pub const SPEED_PER_M_AGL: f32 = 0.8;
/// The slowest cruise (m/s), near the ground.
pub const MIN_SPEED_MPS: f32 = 2.0;
/// The fastest cruise (m/s), high up.
pub const MAX_SPEED_MPS: f32 = 10_000.0;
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
/// The chase camera's smoothing time constant (s).
pub const CHASE_SMOOTHING_S: f64 = 0.2;
/// The chase camera's look-down pitch stays within this margin of the view's edge, so the fly
/// (seen [`CHASE_ELEVATION_DEG`] below the horizontal) never leaves the frame.
pub const CHASE_LOOK_MARGIN_DEG: f64 = 5.0;
/// The shallowest chase look (degrees below the horizontal; negative looks up): the fly stays
/// [`CHASE_LOOK_MARGIN_DEG`] inside the bottom of the frame.
pub const CHASE_LOOK_MIN_DEG: f64 =
    CHASE_ELEVATION_DEG - (REGION_FOV_DEG as f64 / 2.0 - CHASE_LOOK_MARGIN_DEG);
/// The steepest chase look: the fly stays [`CHASE_LOOK_MARGIN_DEG`] inside the top of the frame.
pub const CHASE_LOOK_MAX_DEG: f64 =
    CHASE_ELEVATION_DEG + (REGION_FOV_DEG as f64 / 2.0 - CHASE_LOOK_MARGIN_DEG);

/// The view pitch (degrees) whose chase look is `look_deg` (degrees below the horizontal): the
/// inverse of [`chase_look_pitch_deg`].
pub const fn pitch_for_look_deg(look_deg: f64) -> f32 {
    (-(START_PITCH_DEG as f64) + CHASE_START_LOOK_DEG - look_deg) as f32
}

/// The chase camera's spring arm (ruling R11-1): the line from the fly out to the camera is
/// swept with a sphere this big (m) against the trunks and boulders...
pub const CHASE_ARM_RADIUS_M: f64 = 0.05;
/// ...pulled in to the first hit at once, and eased back out with this time constant (s), so
/// strafing past a row of trunks does not pump the camera in and out.
pub const CHASE_ARM_EASE_S: f64 = 0.5;

/// The region camera's near plane (m) for an eye `eye_to_fly_m` from the fly: 5% of that,
/// between 2 cm and [`REGION_NEAR_M`](crate::terrain::view::REGION_NEAR_M).
pub fn region_near_m(eye_to_fly_m: f64) -> f32 {
    (0.05 * eye_to_fly_m as f32).clamp(0.02, crate::terrain::view::REGION_NEAR_M)
}

/// The chase camera's spring arm (ruling R11-1): how much of the fly→eye line the camera may
/// take, as a share of it. Each frame the line from the fly out to the glided eye is swept
/// with a [`CHASE_ARM_RADIUS_M`] sphere against the trunks and boulders; a hit pulls the arm
/// in to it at once (the fly is never hidden behind bark or rock), and with the line clear it
/// eases back out ([`CHASE_ARM_EASE_S`]). A trunk beside the camera but off the line changes
/// nothing. The eye and the target scale toward the fly together, so the view keeps its
/// direction and the fly its place on screen. Foliage never shortens it (the plants' shader
/// fades leaves along the line instead).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChaseArm {
    share: f64,
}

impl Default for ChaseArm {
    fn default() -> Self {
        ChaseArm { share: 1.0 }
    }
}

impl ChaseArm {
    /// The eye and target for a camera wanting `eye` and `target` behind the fly at `fly`,
    /// `dt_s` after the last frame.
    pub(crate) fn follow(
        &mut self,
        fly: DVec3,
        eye: DVec3,
        target: DVec3,
        obstacles: &[Obstacle],
        dt_s: f64,
    ) -> (DVec3, DVec3) {
        let hit =
            timefly_core::flight::obstacles::sweep_share(fly, eye, CHASE_ARM_RADIUS_M, obstacles);
        if hit <= self.share {
            self.share = hit;
        } else if dt_s > 0.0 {
            self.share += (hit - self.share) * (1.0 - (-dt_s / CHASE_ARM_EASE_S).exp());
        }
        Self::scaled(fly, eye, target, self.share)
    }

    /// `eye` and `target` cut in to the first hit of the fly→eye line, if any (after the
    /// clearance lift has moved the eye), the arm's share shortened to match.
    pub(crate) fn cut(
        &mut self,
        fly: DVec3,
        eye: DVec3,
        target: DVec3,
        obstacles: &[Obstacle],
    ) -> (DVec3, DVec3) {
        let hit =
            timefly_core::flight::obstacles::sweep_share(fly, eye, CHASE_ARM_RADIUS_M, obstacles);
        if hit < 1.0 {
            self.share *= hit;
            return Self::scaled(fly, eye, target, hit);
        }
        (eye, target)
    }

    fn scaled(fly: DVec3, eye: DVec3, target: DVec3, share: f64) -> (DVec3, DVec3) {
        (fly + (eye - fly) * share, fly + (target - fly) * share)
    }
}

/// When the wanted eye offset from the fly jumps by more than this many chase distances (a
/// region entered, a scripted height), the camera takes it at once instead of gliding.
pub const CHASE_SNAP_DISTANCES: f64 = 4.0;

/// How far below the horizontal the chase camera looks (degrees) for the view `pitch`
/// (radians, negative looks down): [`CHASE_START_LOOK_DEG`] at the start pitch, and one degree
/// further down per degree the pitch drops, so dragging down looks further down, as in M2
/// (controller ruling, fix round 1). The start pose looks 15° down with the fly 5° below the
/// view's centre. [`fly_step`] keeps the pitch within [`MIN_PITCH_DEG`]..=[`MAX_PITCH_DEG`],
/// which maps exactly onto [`CHASE_LOOK_MIN_DEG`]..=[`CHASE_LOOK_MAX_DEG`]; the clamp here only
/// guards scripted poses.
pub fn chase_look_pitch_deg(pitch: f32) -> f64 {
    let start = -f64::from(START_PITCH_DEG);
    (CHASE_START_LOOK_DEG - (f64::from(pitch).to_degrees() - start))
        .clamp(CHASE_LOOK_MIN_DEG, CHASE_LOOK_MAX_DEG)
}

/// One critically damped step of `dt_s` toward a fixed `target`, with time constant `tau_s`
/// (`x'' = −2x'/τ − (x − target)/τ²`, integrated exactly): from rest it never overshoots, and
/// after one time constant `2/e` of the gap remains. Returns the new position and velocity.
pub fn critically_damped(
    x: DVec3,
    v: DVec3,
    target: DVec3,
    dt_s: f64,
    tau_s: f64,
) -> (DVec3, DVec3) {
    let stepping = dt_s > 0.0 && tau_s > 0.0;
    if !stepping {
        return (x, v);
    }
    let omega = 1.0 / tau_s;
    let gap = x - target;
    let decay = (-omega * dt_s).exp();
    let temp = (v + gap * omega) * dt_s;
    (target + (gap + temp) * decay, (v - temp * omega) * decay)
}

/// The chase pose the camera wants for `fly`: [`chase_pose_at`] behind and above it at
/// [`chase_distance_m`] (close behind low down, M3's distance from 118 m up) and
/// [`chase_look_pitch_deg`], then lifted to [`CHASE_CLEARANCE_M`] over `ground_m(x, z)` (the
/// drawn surface, [`flight_surface_m`]: the higher of the drawn ground and the water).
pub fn region_chase_pose(fly: &FlyState, ground_m: impl Fn(f64, f64) -> f64) -> ChasePose {
    let p = fly.pos_m;
    let forward = (Quat::from_rotation_y(fly.yaw) * Vec3::NEG_Z).as_dvec3();
    let agl = p.y - ground_m(p.x, p.z);
    let pose = chase_pose_at(
        p,
        forward,
        DVec3::Y,
        chase_distance_m(agl),
        CHASE_ELEVATION_DEG,
        chase_look_pitch_deg(fly.pitch),
    );
    lift_above_ground(pose, |e| ground_m(e.x, e.z), CHASE_CLEARANCE_M)
}

/// Half the inner field: a hop crosses the edge here, on either axis.
pub use timefly_core::flight::hop::EDGE_M;

/// Where the fly is and how the view looks: local metres in the region's frame (`+x` east, `−z`
/// north, `+y` up from sea level) in f64, so it moves exactly anywhere in the field (M4 Task 1),
/// `yaw` (the fly's heading) about `+y` from north (positive turns west, as Bevy's rotations go)
/// and `pitch`, the view's tilt (negative looks down; the chase camera reads it through
/// [`chase_look_pitch_deg`]). [`FlyState::transform`] is the M2 free-camera pose at that
/// position, kept for scripted drivers and tests.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct FlyState {
    pub pos_m: DVec3,
    pub yaw: f32,
    pub pitch: f32,
    /// The last bounce's velocity as it started (m/s, region-local; zero once it has faded):
    /// it adds `bounce × (1 − since_bounce_s / BOUNCE_DECAY_S)` to the player's motion
    /// ([`bounce_share`]).
    pub bounce: Vec3,
    /// Seconds since the last bounce began, held at [`BOUNCE_COOLDOWN_S`] once the cooldown is
    /// over (so a fly left alone settles to a fixed state).
    pub since_bounce_s: f32,
    /// The obstacle the last bounce came off and its contact normal, while the player keeps
    /// pushing into it (ruling R11-2, one bounce per push): it cannot bounce the fly again until
    /// the keys' wish into that normal drops under [`BOUNCE_MIN_MPS`] (released or turned
    /// away) or the fly has slid clear of it ([`heads_into`]: a throttle held into it pushes
    /// forever); until then a contact with it only slides or rests.
    pub pushing: Option<(Obstacle, Vec3)>,
}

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

/// What the fly bounced off: a trunk ([`Obstacle::Capsule`]) or a boulder ([`Obstacle::Sphere`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BumpSurface {
    Wood,
    Rock,
}

/// The fly bounced off an obstacle (a domain event, sent once per bounce, for the sound
/// milestone's bump sounds; M4 plays none): what it hit and its speed into it (m/s).
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct FlyBumped {
    pub surface: BumpSurface,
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
}

/// The 1x speed (m/s) at `agl_m` above the drawn surface; the input scales it.
pub fn fly_speed(agl_m: f32) -> f32 {
    (agl_m * SPEED_PER_M_AGL).clamp(MIN_SPEED_MPS, MAX_SPEED_MPS)
}

/// The next camera state. `surface_m(x, z)` is the drawn surface's height at local metres, the
/// floor: the region's [`flight_surface_m`] (the drawn ground with its relief, or the water
/// standing over it; sea level is `y = 0`). See the module docs for the rules. The position moves in f64; the
/// direction and speed are worked out in f32.
pub fn fly_step(
    state: FlyState,
    input: FlyInput,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> FlyState {
    fly_step_reporting(state, input, surface_m, obstacles).0
}

/// [`fly_step`], and the bounce it started, if any (the shell sends it as [`FlyBumped`]).
pub fn fly_step_reporting(
    state: FlyState,
    input: FlyInput,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> (FlyState, Option<FlyBumped>) {
    let dt = step_dt(&input);
    let FlyWish {
        yaw,
        pitch,
        velocity,
        ..
    } = fly_wish(&state, &input, &surface_m);
    let (moved, bumped) = sweep_fly(state, velocity, dt, input.confined, surface_m, obstacles);
    (
        FlyState {
            yaw,
            pitch,
            ..moved
        },
        bumped,
    )
}

/// The moving half of [`fly_step`] (its sweep): the fly moved at `velocity` (region-local m/s,
/// plus any bounce it carries) for `dt_s` seconds over `surface_m`, in substeps floored at
/// [`FLY_CLEARANCE_M`] and pushed out of `obstacles` (the module docs' rules), and the bounce it
/// started, if any. The heading and pitch are left as they are. A scripted driver (the
/// low-flight bench, M4 Task 13) moves the fly with it too, so its path never passes through a
/// trunk or a boulder.
///
/// **Descent-aware substeps** (M4 Task 13, F1 review): a step that descends into the low band
/// (or among obstacles) from above it takes long substeps down to the top of that band (the
/// higher of [`LOW_SUBSTEP_AGL_M`] over the surface under its start and its end and the
/// highest obstacle's top) and the short ones only below, so the 1,024-substep cap applies to
/// the part near the ground: a 0.5 s hitch frame's fast descent from 1 km no longer steps over
/// a boulder's flank.
pub fn sweep_fly(
    state: FlyState,
    velocity: DVec3,
    dt_s: f32,
    confined: bool,
    surface_m: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
) -> (FlyState, Option<FlyBumped>) {
    let dt = if dt_s.is_finite() { dt_s.max(0.0) } else { 0.0 };
    let mut velocity = velocity;
    let p = state.pos_m;
    let agl = (p.y - surface_m(p.x, p.z)) as f32;

    // One bounce per push (ruling R11-2): re-armed once the keys stop pushing into the last
    // bounce's normal, or once the fly has slid clear of that obstacle (a throttle held into
    // it pushes forever).
    let mut pushing = state.pushing.filter(|(o, n)| {
        -velocity.dot(n.as_dvec3()) >= f64::from(BOUNCE_MIN_MPS) && heads_into(o, p, velocity)
    });

    // Substeps: short low down or among obstacles that reach the fly's height, so a thin trunk
    // is never stepped over; else long, each still floored.
    let mut bounce = state.bounce.as_dvec3();
    let mut since = state.since_bounce_s;
    let sink = velocity.y.min(0.0) + bounce.y.min(0.0);
    let descent = sink * f64::from(dt);
    let obstacle_top = obstacles
        .iter()
        .map(|o| o.top_m() + f64::from(FLY_RADIUS_M))
        .fold(f64::NEG_INFINITY, f64::max);
    let among = obstacle_top >= p.y + descent;
    let low = f64::from(agl) + descent < f64::from(LOW_SUBSTEP_AGL_M) || among;
    // The substeps' phases, each `(seconds, longest substep)`: long above the low band, short in
    // it. A descent from above the band (and every obstacle) reaches it after `band_s` and the
    // floor after `floor_s`; each phase's substeps follow the distance moved in it (after the
    // floor, only the horizontal motion), so a fast drop's few metres near the ground get the
    // short substeps whatever it covered above.
    let horizontal = velocity.xz().length() + bounce.length();
    let long = f64::from(MAX_SUBSTEP_M);
    let short = f64::from(LOW_SUBSTEP_M);
    let phases: [(f32, f64, f64); 3] = if !low {
        [
            (dt, horizontal * f64::from(dt), long),
            (0.0, 0.0, short),
            (0.0, 0.0, short),
        ]
    } else if sink < 0.0 {
        let end = p + (velocity + bounce) * f64::from(dt);
        let (under, under_end) = (surface_m(p.x, p.z), surface_m(end.x, end.z));
        let band_top = (under.max(under_end) + f64::from(LOW_SUBSTEP_AGL_M)).max(obstacle_top);
        let floor = under.min(under_end) + f64::from(FLY_CLEARANCE_M);
        let whole = f64::from(dt);
        let band_s = ((p.y - band_top) / -sink).clamp(0.0, whole);
        let floor_s = ((p.y - floor) / -sink).clamp(band_s, whole);
        let speed = horizontal - sink;
        let (band, floor) = (band_s as f32, floor_s as f32);
        [
            (band, speed * band_s, long),
            (floor - band, speed * (floor_s - band_s), short),
            (dt - floor, horizontal * (whole - floor_s), short),
        ]
    } else {
        let reach = (velocity.length() + bounce.length()) * f64::from(dt);
        [(dt, reach, short), (0.0, 0.0, short), (0.0, 0.0, short)]
    };
    let steps = phases
        .into_iter()
        .filter(|&(secs, _, _)| secs > 0.0)
        .flat_map(|(secs, reach, longest)| {
            let n = (reach / longest).ceil().clamp(1.0, 1_024.0) as u32;
            (0..n).map(move |_| secs / n as f32)
        })
        // Even with no elapsed time the floor and obstacle checks still apply.
        .chain((dt == 0.0).then_some(0.0));
    let radius = f64::from(FLY_RADIUS_M);
    let floor_at = |q: DVec3| surface_m(q.x, q.z) + f64::from(FLY_CLEARANCE_M);
    let confine = |next: &mut DVec3, from: DVec3| {
        if confined {
            let to = timefly_core::flight::hop::confine_m(from.xz(), next.xz());
            next.x = to.x;
            next.z = to.y;
        }
    };
    let mut pos = p;
    let mut bumped = None;
    for h in steps {
        let from = pos;
        let fade = bounce_share(since, since + h);
        let mut next = pos + (velocity + bounce * f64::from(fade)) * f64::from(h);
        confine(&mut next, from);
        since += h;
        next.y = next.y.min(f64::from(CAMERA_CEILING_M)).max(floor_at(next));
        // Out of every obstacle the fly is in: pushed out along the contact normal, its motion
        // into it removed for the rest of the step, and a bounce if it came in fast enough.
        let mut clear = obstacles.is_empty();
        for _ in 0..4 {
            let mut touched = false;
            for o in obstacles {
                let Some(c) = o.contact(next, radius) else {
                    continue;
                };
                touched = true;
                next += c.normal * (c.depth_m + CONTACT_SLOP_M);
                confine(&mut next, from);
                next.y = next.y.max(floor_at(next));
                let now = bounce * f64::from(bounce_share(since, since));
                let into = -(velocity + now).dot(c.normal);
                if into <= 0.0 {
                    continue;
                }
                velocity -= c.normal * velocity.dot(c.normal).min(0.0);
                bounce -= c.normal * bounce.dot(c.normal).min(0.0);
                let fast = into as f32 > BOUNCE_MIN_MPS;
                let pushed = pushing.is_some_and(|(held, _)| held == *o);
                if fast && since >= BOUNCE_COOLDOWN_S && bumped.is_none() && !pushed {
                    bounce = c.normal * into * f64::from(BOUNCE_RESTITUTION);
                    since = 0.0;
                    pushing = Some((*o, c.normal.as_vec3()));
                    bumped = Some(FlyBumped {
                        surface: match o {
                            Obstacle::Capsule { .. } => BumpSurface::Wood,
                            Obstacle::Sphere { .. } => BumpSurface::Rock,
                        },
                        speed_mps: into as f32,
                    });
                }
            }
            if !touched {
                clear = true;
                break;
            }
        }
        // Wedged where the push-outs disagree (between two obstacles, or a boulder over the
        // floor): the substep is undone, so the fly never ends inside anything.
        let wedged = !clear && obstacles.iter().any(|o| o.holds(next, radius));
        pos = if wedged { from } else { next };
    }
    // The bounce is over once it has faded; the cooldown's clock stops at its end, so a fly
    // left alone settles.
    if since >= BOUNCE_DECAY_S {
        bounce = DVec3::ZERO;
    }
    (
        FlyState {
            pos_m: pos,
            bounce: bounce.as_vec3(),
            since_bounce_s: since.min(BOUNCE_COOLDOWN_S),
            pushing,
            ..state
        },
        bumped,
    )
}

/// Whether the fly at `p`, moving at `velocity`, is against `obstacle` or would meet it going
/// straight on: a [`FLY_RADIUS_M`] sphere swept along the velocity's direction, far enough to
/// pass it, touches it. Once it no longer does the fly has slid clear (or stopped, or turned
/// away), and the obstacle may bounce it again ([`FlyState::pushing`]).
pub fn heads_into(obstacle: &Obstacle, p: DVec3, velocity: DVec3) -> bool {
    let radius = f64::from(FLY_RADIUS_M);
    if obstacle.holds(p, radius) {
        return true;
    }
    let Some(dir) = velocity.try_normalize() else {
        return false;
    };
    let (anchor, extent) = match *obstacle {
        Obstacle::Capsule {
            base_m,
            height_m,
            radius_m,
        } => (base_m, f64::from(height_m) + f64::from(radius_m)),
        Obstacle::Sphere { centre_m, radius_m } => (centre_m, f64::from(radius_m)),
    };
    let reach = p.distance(anchor) + extent + radius;
    obstacle.sweep(p, p + dir * reach, radius).is_some()
}

/// A step's frame time: `input.dt_s` within `0..=MAX_STEP_S` (0 when not finite).
fn step_dt(input: &FlyInput) -> f32 {
    if input.dt_s.is_finite() {
        input.dt_s.clamp(0.0, MAX_STEP_S)
    } else {
        0.0
    }
}

/// What a step's keys and drag ask for, before any contact: the new heading and view pitch,
/// the velocity (region-local m/s) and the height above the surface it was reckoned at.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FlyWish {
    pub yaw: f32,
    pub pitch: f32,
    pub velocity: DVec3,
    pub agl: f32,
}

/// [`FlyWish`] for `state` under `input` over `surface_m` (the start of [`fly_step`]).
pub fn fly_wish(
    state: &FlyState,
    input: &FlyInput,
    surface_m: &impl Fn(f64, f64) -> f64,
) -> FlyWish {
    let dt = step_dt(input);
    let turn = input.turn.clamp(-1.0, 1.0) * TURN_DEG_PER_S.to_radians() * dt;
    let yaw = state.yaw - input.look_delta.x * LOOK_RADIANS_PER_PX - turn;
    let pitch = (state.pitch - input.look_delta.y * LOOK_RADIANS_PER_PX)
        .clamp(MIN_PITCH_DEG.to_radians(), MAX_PITCH_DEG.to_radians());
    let p = state.pos_m;
    // The direction asked for, in world axes: forward along the heading and strafing, both
    // level (the pitch tilts only the chase view, M3 design §5.2); climbing straight up or down.
    // The horizontal speed is the larger of the two horizontal multiples, so a diagonal is no
    // faster than its larger part; the vertical speed is its own multiple (a fast descent is
    // never slowed by forward input, ruling F1-R1).
    let m = clamp_axes(input.move_local);
    let heading = Quat::from_rotation_y(yaw);
    let forward = heading * Vec3::NEG_Z;
    let level = heading * Vec3::X * m.x + forward * -m.z;
    let level = level.normalize_or_zero() * m.x.abs().max(m.z.abs());
    let agl = (p.y - surface_m(p.x, p.z)) as f32;
    let speed = f64::from(fly_speed(agl));
    let scroll = if input.scroll_climb.is_finite() {
        input.scroll_climb
    } else {
        0.0
    };
    let mut velocity = level.as_dvec3() * speed + DVec3::Y * (f64::from(m.y + scroll) * speed);
    if velocity.y < 0.0 {
        // A hop's return the player descends through keeps its pace (review fix round 1).
        velocity.y = velocity.y.min(-f64::from(input.min_descent_mps));
    }
    if velocity.y > 0.0 {
        let ease = ((f64::from(CAMERA_CEILING_M) - p.y) / f64::from(CEILING_EASE_M))
            .clamp(f64::from(CEILING_MIN_EASE), 1.0);
        velocity.y *= ease;
    }
    FlyWish {
        yaw,
        pitch,
        velocity,
        agl,
    }
}

/// The share of a bounce's starting velocity it still adds, on average, from `t0` to `t1`
/// seconds after it began: `1 − t / BOUNCE_DECAY_S`, down to nothing at
/// [`BOUNCE_DECAY_S`] (its value at `t0` when `t1 == t0`).
pub fn bounce_share(t0: f32, t1: f32) -> f32 {
    let d = BOUNCE_DECAY_S;
    // The integral of the share from 0 to t.
    let area = |t: f32| {
        let t = t.clamp(0.0, d);
        t - t * t / (2.0 * d)
    };
    if t1 > t0 {
        (area(t1) - area(t0)) / (t1 - t0)
    } else {
        (1.0 - t0 / d).max(0.0)
    }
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
    fn build(&self, app: &mut App) {
        add_render_origin(app);
        add_flight_input(app);
        app.init_resource::<FlyState>()
            .init_resource::<FlyChase>()
            .init_resource::<FlyPose>()
            .init_resource::<FlyAltitude>()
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
            .add_systems(Update, step_fly.in_set(FlySystems::Step))
            .add_systems(Update, apply_fly.in_set(FlySystems::Apply));
    }
}

/// Applies flight intent while navigation gives the region fly control.
fn step_fly(
    nav: Option<Res<Navigation>>,
    region: Option<Res<ActiveRegion>>,
    intent: Res<FlightIntent>,
    mut fly: ResMut<FlyState>,
    near: Option<Res<NearObstacles>>,
    mut bumps: MessageWriter<FlyBumped>,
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
    let ground = |x: f64, z: f64| flight_surface_m(grid, &settings, x, z);
    let p = fly.pos_m;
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
    };
    let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
    // Inside the inner field (`input.confined`): past its edge only under a hop's opaque cloud.
    let before = fly.pos_m;
    let (next, bump) = fly_step_reporting(*fly, input, ground, obstacles);
    if let Some(bump) = bump {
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
    let water = timefly_core::terrain::blended_water(grid, x_m, z_m);
    if water.ribbon_m >= 0.0 && water.thickness_m > 0.0 {
        f64::from(ground.max(water.level_m))
    } else {
        f64::from(ground)
    }
}

/// The chase camera's glide, shared by the region and the globe: the eye's and the target's
/// **offsets from the fly** glide with [`critically_damped`] smoothing ([`CHASE_SMOOTHING_S`])
/// and are added to where the fly is now. Translation is followed rigidly (a world-space
/// follower lags 2τ·v behind steady flight, which at 0.8–3.2 × AGL per second is as long as the
/// chase distance itself and runs the fly off the top of the frame); only turns, view changes
/// and height changes glide.
#[derive(Clone, Debug, Default)]
pub(crate) struct ChaseGlide {
    /// The smoothed eye and target offsets and their velocities; `None` until a world shows
    /// (and after it goes), so the next one starts in place.
    smooth: Option<[DVec3; 4]>,
}

impl ChaseGlide {
    pub(crate) fn reset(&mut self) {
        self.smooth = None;
    }

    /// The eye and target this frame for the fly at `fly` wanting `want`. `carry` turns the held
    /// offsets first: the rotation of the fly's frame since last frame that is travel, not a
    /// turn (the globe's up turning beneath a fly crossing it; identity in a flat region). A
    /// wanted eye more than [`CHASE_SNAP_DISTANCES`] × `chase_distance` from the held one is
    /// taken at once.
    pub(crate) fn follow(
        &mut self,
        fly: DVec3,
        want: &ChasePose,
        chase_distance: f64,
        carry: DQuat,
        dt_s: f64,
    ) -> (DVec3, DVec3) {
        let (want_eye, want_target) = (want.eye - fly, want.target - fly);
        let [eye_off, eye_v, target_off, target_v] = match self.smooth {
            Some(held) => {
                let [eye, eye_v, target, target_v] = held.map(|v| carry * v);
                if (eye - want_eye).length() <= CHASE_SNAP_DISTANCES * chase_distance {
                    let (eye, eye_v) =
                        critically_damped(eye, eye_v, want_eye, dt_s, CHASE_SMOOTHING_S);
                    let (target, target_v) =
                        critically_damped(target, target_v, want_target, dt_s, CHASE_SMOOTHING_S);
                    [eye, eye_v, target, target_v]
                } else {
                    [want_eye, DVec3::ZERO, want_target, DVec3::ZERO]
                }
            }
            None => [want_eye, DVec3::ZERO, want_target, DVec3::ZERO],
        };
        self.smooth = Some([eye_off, eye_v, target_off, target_v]);
        (fly + eye_off, fly + target_off)
    }
}

/// The fly's drawn-only motion, shared by the region and the globe: the bank into turns
/// ([`bank_step`]), the pitch with climbs ([`pitch_step`]) and the idle bob ([`hover_offset`]),
/// which fades in while the fly is left alone. None of them moves the flight state.
#[derive(Clone, Debug, Default)]
pub(crate) struct FlyFlourish {
    bank_rad: f32,
    pitch_rad: f32,
    /// How much of the idle bob shows, 0 to 1.
    hover: f32,
}

impl FlyFlourish {
    /// Steps the bank toward `yaw_rate` (rad/s, positive to the left), the pitch toward
    /// `climb` (the vertical speed over the climb keys' speed, [`pitch_step`]) and the bob toward
    /// `idle`; returns the bank, the pitch and the bob's height (along up) for a fly drawn at
    /// `scale`.
    pub(crate) fn step(
        &mut self,
        turn: FlyTurn,
        dt_s: f32,
        t_s: f32,
        scale: f32,
    ) -> (f32, f32, f32) {
        self.bank_rad = bank_step(self.bank_rad, turn.yaw_rate, dt_s);
        self.pitch_rad = pitch_step(self.pitch_rad, turn.climb, dt_s);
        let ease = 1.0 - (-dt_s / HOVER_EASE_S).exp();
        self.hover += (f32::from(u8::from(turn.idle)) - self.hover) * ease;
        (
            self.bank_rad,
            self.pitch_rad,
            self.hover * hover_offset(t_s, scale),
        )
    }
}

/// How the fly moved over the last frame, for [`FlyFlourish::step`].
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(crate) struct FlyTurn {
    /// The heading's turn rate (rad/s, positive to the left).
    pub(crate) yaw_rate: f32,
    /// The vertical speed over the speed the climb keys fly at (1 climbing at full speed).
    pub(crate) climb: f32,
    /// Whether the fly did not move at all.
    pub(crate) idle: bool,
}

/// The chase camera's smoothed pose and the fly's visual state between frames.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) struct FlyChase {
    glide: ChaseGlide,
    arm: ChaseArm,
    /// The fly's state last frame, for the yaw rate and whether it is idle.
    last: Option<FlyState>,
    flourish: FlyFlourish,
}

impl FlyChase {
    /// Forgets the glide, the last state and the flourish: the next frame starts at the wanted
    /// pose (a placement into the region: the dive's swap, the launch region).
    pub(crate) fn reset(&mut self) {
        *self = FlyChase::default();
    }
}

/// Places the region camera behind and above [`FlyState`] (smoothed, and always clear of the
/// ground) and writes the dragonfly's [`FlyPose`] and the overlay's [`FlyAltitude`]. The pose is
/// worked out in region-local f64; the [`RenderOrigin`] recentres on the eye, and the camera's
/// and the fly's transforms are written in render space against it.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(crate) fn apply_fly(
    fly: Res<FlyState>,
    scene: Option<Res<TerrainScene>>,
    time: Res<Time>,
    mut origin: ResMut<RenderOrigin>,
    mut chase: ResMut<FlyChase>,
    mut pose: ResMut<FlyPose>,
    mut altitude: ResMut<FlyAltitude>,
    near: Option<Res<NearObstacles>>,
    mut cameras: Query<(&mut Transform, &Camera, Option<&mut Projection>)>,
) {
    let region = scene
        .as_ref()
        .and_then(|s| cameras.get_mut(s.camera).ok().map(|c| (s, c)));
    let Some((scene, (mut camera, camera_settings, projection))) = region else {
        chase.glide.reset();
        chase.arm = ChaseArm::default();
        chase.last = None;
        if matches!(altitude.0, Some(Altitude::Metres(_))) {
            altitude.0 = None;
        }
        return;
    };
    let grid = &scene.grid;
    let settings = scene.settings;
    let ground = |x: f64, z: f64| flight_surface_m(grid, &settings, x, z);
    let want = region_chase_pose(&fly, ground);
    let dt = time.delta_secs_f64();
    let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);

    // Smooth in the fly's frame (`ChaseGlide`); then the spring arm keeps trunks and boulders
    // from between the camera and the fly (ruling R11-1), and the result is lifted again, so
    // the glide never dips into the ground (cut again if the lift put a trunk in the way).
    let fly_m = fly.pos_m;
    let agl = fly_m.y - ground(fly_m.x, fly_m.z);
    let (eye, target) =
        chase
            .glide
            .follow(fly_m, &want, chase_distance_m(agl), DQuat::IDENTITY, dt);
    let (eye, target) = chase.arm.follow(fly_m, eye, target, obstacles, dt);
    let lifted = lift_above_ground(
        ChasePose {
            eye,
            target,
            up: DVec3::Y,
        },
        |e| ground(e.x, e.z),
        CHASE_CLEARANCE_M,
    );
    let (eye, target) = chase.arm.cut(fly_m, lifted.eye, lifted.target, obstacles);
    let shown = ChasePose {
        eye,
        target,
        up: DVec3::Y,
    };
    // The near plane follows the eye's distance to the fly (reverse-Z makes a small one cheap).
    let near_m = region_near_m((shown.eye - fly_m).length());
    if let Some(mut projection) = projection
        && let Projection::Perspective(p) = projection.as_ref()
        && (p.near != near_m || p.near_clip_plane.w != -near_m)
        && let Projection::Perspective(p) = projection.as_mut()
    {
        p.near = near_m;
        p.near_clip_plane.w = -near_m;
    }
    // Render space, recentred on the eye first, so everything drawn this frame shares one
    // origin (on screen or held off it, the region is drawn around its own camera). Changed
    // only when it moves.
    let mut recentred = *origin;
    if recentred.recentre(shown.eye.xz()) {
        *origin = recentred;
        debug!(origin_m = ?origin.origin_m, "render origin recentred");
    }
    let want_camera = Transform::from_translation(origin.to_render(shown.eye))
        .looking_at(origin.to_render(shown.target), Vec3::Y);
    if *camera != want_camera {
        *camera = want_camera;
    }

    // The fly: its size on screen held by the camera's distance; banked by its turn rate,
    // pitched by its climb and bobbing while left alone (all drawn only, never moving
    // `FlyState`).
    let dt_s = time.delta_secs();
    let turn = match chase.last {
        Some(last) if dt_s > 0.0 => {
            // Against the speed the climb keys flew at from last frame's height.
            let full = fly_speed((last.pos_m.y - ground(last.pos_m.x, last.pos_m.z)) as f32);
            FlyTurn {
                yaw_rate: (fly.yaw - last.yaw) / dt_s,
                climb: (fly.pos_m.y - last.pos_m.y) as f32 / dt_s / full,
                idle: last == *fly,
            }
        }
        Some(last) => FlyTurn {
            idle: last == *fly,
            ..default()
        },
        None => FlyTurn {
            idle: true,
            ..default()
        },
    };
    chase.last = Some(*fly);
    // True size low down, the screen share high up.
    let scale = region_fly_scale(
        (shown.eye - fly_m).length(),
        f64::from(REGION_FOV_DEG.to_radians()),
        agl,
    ) as f32;
    let (bank_rad, pitch_rad, bob) = chase.flourish.step(turn, dt_s, time.elapsed_secs(), scale);
    let next = FlyPose {
        translation: origin.to_render(fly_m + DVec3::Y * f64::from(bob)),
        rotation: Quat::from_rotation_y(fly.yaw),
        scale,
        bank_rad,
        pitch_rad,
    };
    // Only the world on screen writes the pose: a region held while the globe draws (a
    // preload, a swap) leaves it to the globe.
    if camera_settings.is_active && *pose != next {
        *pose = next;
    }

    // The overlay shows the fly's altitude while the region is on screen.
    let reading = if camera_settings.is_active {
        Some(Altitude::Metres(fly.pos_m.y as f32))
    } else if matches!(altitude.0, Some(Altitude::Metres(_))) {
        None
    } else {
        altitude.0
    };
    if altitude.0 != reading {
        altitude.0 = reading;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use timefly_core::flight::obstacles::clear_height_m;

    /// [`super::fly_step`] with no obstacles (every M3 test).
    fn fly_step(state: FlyState, input: FlyInput, surface_m: impl Fn(f64, f64) -> f64) -> FlyState {
        super::fly_step(state, input, surface_m, &[])
    }

    fn flat(h: f64) -> impl Fn(f64, f64) -> f64 {
        move |_, _| h
    }

    fn input(move_local: Vec3, dt_s: f32) -> FlyInput {
        FlyInput {
            move_local,
            scroll_climb: 0.0,
            look_delta: Vec2::ZERO,
            turn: 0.0,
            min_descent_mps: 0.0,
            dt_s,
            confined: false,
        }
    }

    /// The axes the keys give with the throttles at `cruise` and `climb` and `codes` held.
    fn held(cruise: f32, climb: f32, codes: &[KeyCode]) -> KeyInput {
        let mut throttles = crate::flight_input::Throttles::default();
        throttles.set(cruise, climb);
        let mut keys = ButtonInput::<KeyCode>::default();
        for &code in codes {
            keys.press(code);
        }
        crate::flight_input::throttle_step(throttles, &keys, 0.01, true).1
    }

    /// The clearance and the ceiling in f64, as the fly's height is.
    const CLEARANCE: f64 = FLY_CLEARANCE_M as f64;
    const CEILING: f64 = CAMERA_CEILING_M as f64;
    const EDGE: f64 = EDGE_M as f64;

    fn floor(surface: &impl Fn(f64, f64) -> f64, p: DVec3) -> f64 {
        surface(p.x, p.z) + f64::from(FLY_CLEARANCE_M)
    }

    /// Steep, rough terrain spanning −5,000 to +8,000 m: two crossed ridgelines, a short-wave
    /// ripple and a cliff, with the parameters from the strategy.
    fn terrain(a: f32, b: f32, k: f32, cliff: f32) -> impl Fn(f64, f64) -> f64 {
        move |x: f64, z: f64| {
            let (x, z) = (x as f32, z as f32);
            let ridges = (x * k).sin() * (z * k * 1.3 + a).cos();
            let ripple = (x * 0.01 + z * 0.013 + b).sin();
            let step = if x > cliff { 4_000.0 } else { 0.0 };
            f64::from(
                (1_500.0 + 4_500.0 * ridges + 1_500.0 * ripple + step).clamp(-5_000.0, 8_000.0),
            )
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(400))]

        /// After every step, the camera is at least the clearance above the surface and at
        /// most at the ceiling, at boost speed and frame times up to 0.5 s, over steep terrain.
        #[test]
        fn clearance_holds_for_large_steps(
            a in -3.0f32..3.0,
            b in -3.0f32..3.0,
            k in 1e-5f32..2e-3,
            cliff in -200_000.0f32..200_000.0,
            x in -200_000.0f64..200_000.0,
            z in -200_000.0f64..200_000.0,
            above in 0.0f64..60_000.0,
            yaw in -4.0f32..4.0,
            pitch in -1.5f32..1.5,
            steps in prop::collection::vec(
                (
                    (-1.0f32..1.0, -1.0f32..1.0, -1.0f32..1.0),
                    (-300.0f32..300.0, -300.0f32..300.0),
                    0.0f32..=0.5,
                    any::<bool>(),
                    // The wheel's burst: about -7.5 per line at 60 fps (mostly a few lines), a
                    // flick far more.
                    prop_oneof![
                        2 => Just(0.0f32),
                        3 => -20.0f32..20.0,
                        1 => -200.0f32..200.0,
                    ],
                ),
                1..24,
            ),
        ) {
            let ground = terrain(a, b, k, cliff);
            let start = DVec3::new(x, 0.0, z);
            let y = (floor(&ground, start) + above).min(CEILING);
            let mut state = FlyState { pos_m: DVec3::new(x, y, z), yaw, pitch, ..Default::default()  };
            for ((mx, my, mz), (lx, ly), dt_s, boost, scroll) in steps {
                // Most steps cruise at 4x: the brief's worst case. Half the descents are fast
                // (−4x, F1).
                let cruise = if boost || dt_s > 0.1 { 4.0 } else { 1.0 };
                let climb = if lx > 0.0 && my < 0.0 { 4.0 * my } else { my };
                let step = FlyInput {
                    move_local: Vec3::new(mx, climb, mz * cruise),
                    scroll_climb: scroll,
                    look_delta: Vec2::new(lx, ly),
                    turn: 0.0,
                    min_descent_mps: 0.0,
                    dt_s,
                    confined: false,
                };
                state = fly_step(state, step, &ground);
                let p = state.pos_m;
                prop_assert!(p.is_finite(), "{state:?}");
                prop_assert!(p.y >= floor(&ground, p), "{p} under {}", floor(&ground, p));
                prop_assert!(p.y <= CEILING, "{p} over the ceiling");
                let deg = state.pitch.to_degrees();
                prop_assert!((MIN_PITCH_DEG - 1e-3..=MAX_PITCH_DEG + 1e-3).contains(&deg));
            }
        }
    }

    // --- Low flight: obstacles, bounce and slide (M4 Task 11) ---------------------------------

    const DT: f32 = 1.0 / 60.0;
    const R: f64 = FLY_RADIUS_M as f64;

    /// A fly 2 m over flat ground at sea level (cruising at the 2 m/s floor), facing north.
    fn low(x: f64, z: f64, yaw: f32) -> FlyState {
        FlyState {
            pos_m: DVec3::new(x, 2.0, z),
            yaw,
            pitch: 0.0,
            ..default()
        }
    }

    /// A 10 m trunk of radius 0.2 m standing at `(x, z)` on the ground.
    fn trunk(x: f64, z: f64, radius_m: f32) -> Obstacle {
        Obstacle::Capsule {
            base_m: DVec3::new(x, 0.0, z),
            height_m: 10.0,
            radius_m,
        }
    }

    fn forward(throttle: f32) -> FlyInput {
        input(Vec3::new(0.0, 0.0, -throttle), DT)
    }

    /// The horizontal distance from `p` to a trunk's axis.
    fn axis_m(o: &Obstacle, p: DVec3) -> f64 {
        (p.xz() - o.xz()).length()
    }

    #[test]
    fn grass_height_is_slow() {
        assert_eq!(MIN_SPEED_MPS, 2.0);
        assert_eq!(fly_speed(0.5), 2.0);
        assert_eq!(fly_speed(FLY_CLEARANCE_M), 2.0);
        assert_eq!(FLY_CLEARANCE_M, 0.5);
    }

    #[test]
    fn flying_into_a_trunk_bounces_back() {
        let t = trunk(0.0, -1.0, 0.2);
        let mut s = low(0.0, 0.0, 0.0);
        assert_eq!(fly_speed(2.0), 2.0, "the fixture flies at 2 m/s");
        let mut bumped = None;
        for frame in 0..120 {
            let (next, bump) = fly_step_reporting(s, forward(1.0), flat(0.0), &[t]);
            s = next;
            assert!(!t.holds(s.pos_m, R), "frame {frame}: inside at {}", s.pos_m);
            if bump.is_some() {
                bumped = bump;
                break;
            }
        }
        let bump = bumped.expect("the fly hit the trunk");
        assert!((bump.speed_mps - 2.0).abs() < 0.05, "{bump:?}");
        // The bounce: 0.8 m/s back along the normal (+z, away from the trunk).
        assert!((s.bounce.length() - 0.8).abs() < 0.05, "{s:?}");
        assert!(s.bounce.normalize().dot(Vec3::Z) > 0.999, "{s:?}");
        // Released, the fly reverses at about 0.8 m/s, fading under 0.05 m/s within 0.3 s.
        let mut prev = s.pos_m;
        for frame in 0..60 {
            s = fly_step(s, input(Vec3::ZERO, DT), flat(0.0));
            let v = (s.pos_m - prev) / f64::from(DT);
            prev = s.pos_m;
            assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
            assert_eq!(s.yaw, 0.0, "a contact never turns the fly");
            if frame == 0 {
                assert!(
                    v.z > 0.0 && (v.length() - 0.8).abs() < 0.05,
                    "reversing at {v}"
                );
            }
            if frame as f32 * DT >= BOUNCE_DECAY_S {
                assert!(v.length() < 0.05, "frame {frame}: still moving at {v}");
            }
        }
    }

    #[test]
    fn holding_forward_does_not_bounce_twice() {
        let t = trunk(0.0, -1.0, 0.2);
        let mut s = low(0.0, 0.0, 0.0);
        let mut bumps = Vec::new();
        let mut touching = None;
        for frame in 0..120 {
            let (next, bump) = fly_step_reporting(s, forward(1.0), flat(0.0), &[t]);
            s = next;
            if bump.is_some() {
                bumps.push(frame);
                touching.get_or_insert(frame);
            }
            assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
            // After the first contact it rests against the trunk (held forward, it never
            // leaves it by more than a few millimetres).
            if touching.is_some() {
                let d = axis_m(&t, s.pos_m);
                assert!(
                    (0.3 - 1e-4..0.3 + 0.03).contains(&d),
                    "frame {frame}: {d} from the axis"
                );
            }
        }
        // Ruling R11-2: one bounce per push. Held forward against the trunk for 2 s (five
        // cooldowns), it bounces once and then rests.
        assert_eq!(bumps.len(), 1, "{bumps:?}");
        assert!(
            touching.is_some_and(|f| f < 40),
            "the fixture reaches the trunk"
        );
    }

    /// Ruling R11-2: letting go (or turning away) re-arms the bounce, so pushing in again bounces
    /// again.
    #[test]
    fn releasing_and_pressing_again_bounces_again() {
        let t = trunk(0.0, -1.0, 0.2);
        let mut s = low(0.0, 0.0, 0.0);
        let mut bumps = Vec::new();
        // In until the first bump; let go for half a second (the bounce carries it off); in
        // again for a second.
        let mut released_at = None;
        for frame in 0..240 {
            let throttle = match released_at {
                None => 1.0,
                Some(at) if frame < at + 30 => 0.0,
                Some(_) => 1.0,
            };
            let (next, bump) = fly_step_reporting(s, forward(throttle), flat(0.0), &[t]);
            s = next;
            if bump.is_some() {
                bumps.push(frame);
                released_at.get_or_insert(frame + 1);
            }
            assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
        }
        assert_eq!(bumps.len(), 2, "{bumps:?}");
        assert!(bumps[1] > bumps[0] + 30, "{bumps:?}");
    }

    /// Review Focus 5: under a cruise throttle held forward throughout, a bounce re-arms once the
    /// fly has slid clear of the trunk (not only once the keys stop pushing), so turning back
    /// into it bounces again.
    #[test]
    fn a_cruise_into_a_trunk_bounces_again_after_sliding_clear() {
        let t = trunk(0.0, -1.0, 0.2);
        // Off the axis, so the contact normal is 60° from the path: it bounces (1 m/s in) and
        // slides off the trunk's east side.
        let mut s = low(0.3 * 60f64.to_radians().sin(), 0.0, 0.0);
        let step = |s: FlyState| fly_step_reporting(s, forward(1.0), flat(0.0), &[t]);
        let mut first = None;
        for _ in 0..120 {
            let (next, bump) = step(s);
            s = next;
            if bump.is_some() {
                first = s.pushing;
                break;
            }
        }
        let (held, n) = first.expect("the fixture bounces off the trunk");
        assert_eq!(held, t);
        // Held on, it slides off without bouncing again, past the trunk's axis and a cooldown on.
        for frame in 0..120 {
            let (next, bump) = step(s);
            s = next;
            assert!(bump.is_none(), "frame {frame}: bounced while sliding");
            assert!(!t.holds(s.pos_m, R));
            if s.pos_m.z < -1.1 && s.since_bounce_s >= BOUNCE_COOLDOWN_S {
                break;
            }
        }
        assert!(s.pos_m.z < -1.1 && s.since_bounce_s >= BOUNCE_COOLDOWN_S);
        assert!(axis_m(&t, s.pos_m) > 0.3 + 0.05, "slid clear: {}", s.pos_m);
        // Turned back into it: a heading inside the cone that meets the trunk, near the cone's
        // western edge, so the keys still push into the first bounce's normal.
        let to_axis = (t.xz() - s.pos_m.xz()).normalize();
        let half = (0.3 / axis_m(&t, s.pos_m)).asin();
        // (x, z) as a plane's (x, y): a positive angle turns from south (+z) toward west (−x).
        let dir = bevy::math::DVec2::from_angle(0.8 * half).rotate(to_axis);
        assert!(
            dir.x < 0.0 && dir.y > 0.0,
            "{dir}: toward the trunk, from its north-east"
        );
        s.yaw = (-dir.x).atan2(-dir.y) as f32;
        let mut second = None;
        for frame in 0..120 {
            let wish = fly_wish(&s, &forward(1.0), &flat(0.0)).velocity;
            // The hazard: the old rule (pushing into the first normal) still holds the bounce.
            assert!(
                -wish.dot(n.as_dvec3()) > f64::from(BOUNCE_MIN_MPS),
                "frame {frame}: no longer pushing into {n}: at {}, {wish}",
                s.pos_m
            );
            let (next, bump) = step(s);
            s = next;
            assert!(!t.holds(s.pos_m, R));
            if bump.is_some() {
                second = bump;
                break;
            }
        }
        let bump = second.expect("a second bounce off the trunk");
        assert!(bump.speed_mps > BOUNCE_MIN_MPS, "{bump:?}");
    }

    #[test]
    fn a_bounce_reports_its_surface_and_speed() {
        let rock = Obstacle::Sphere {
            centre_m: DVec3::new(0.0, 2.0, -2.0),
            radius_m: 0.8,
        };
        for (o, surface) in [
            (trunk(0.0, -1.0, 0.2), BumpSurface::Wood),
            (rock, BumpSurface::Rock),
        ] {
            let mut s = low(0.0, 0.0, 0.0);
            // Forward until the first bump, then let go.
            let mut bumps = Vec::new();
            for _ in 0..90 {
                let held = if bumps.is_empty() { 1.0 } else { 0.0 };
                let (next, bump) = fly_step_reporting(s, forward(held), flat(0.0), &[o]);
                s = next;
                bumps.extend(bump);
            }
            assert_eq!(bumps.len(), 1, "{surface:?}: {bumps:?}");
            assert_eq!(bumps[0].surface, surface);
            assert!((bumps[0].speed_mps - 2.0).abs() < 0.05, "{bumps:?}");
        }
    }

    #[test]
    fn slow_contacts_only_slide() {
        let t = trunk(0.0, -1.0, 0.2);
        let mut s = low(0.0, 0.0, 0.0);
        let throttle = 0.3 / fly_speed(2.0);
        let mut touched = false;
        for frame in 0..300 {
            let (next, bump) = fly_step_reporting(s, forward(throttle), flat(0.0), &[t]);
            s = next;
            assert!(bump.is_none(), "frame {frame}: a 0.3 m/s touch bounced");
            assert!(!t.holds(s.pos_m, R));
            touched |= axis_m(&t, s.pos_m) < 0.3 + 1e-3;
        }
        assert!(touched, "the fixture reaches the trunk");
        assert_eq!(s.bounce, Vec3::ZERO);
    }

    #[test]
    fn a_glancing_contact_slides_along() {
        // A wide trunk (5 m) met at 30° to its surface: the normal at the contact is +x and the
        // fly comes in along (−sin 30°, 0, −cos 30°), yaw 30°.
        let t = trunk(0.0, 0.0, 5.0);
        let contact = DVec3::new(5.1, 2.0, 0.0);
        let dir = DVec3::new(-0.5, 0.0, -(3f64.sqrt() / 2.0));
        let yaw = 30f32.to_radians();
        let start = contact - dir * 1.0;
        let mut s = FlyState {
            pos_m: start,
            ..low(0.0, 0.0, yaw)
        };
        let mut sliding = Vec::new();
        for frame in 0..90 {
            let prev = s.pos_m;
            s = super::fly_step(s, forward(1.0), flat(0.0), &[t]);
            assert!(!t.holds(s.pos_m, R), "frame {frame}: inside");
            assert_eq!(s.yaw, yaw);
            if axis_m(&t, s.pos_m) < 5.1 + 1e-3 {
                // Along the surface: the motion less its component along the normal.
                let n = (prev - DVec3::ZERO).with_y(0.0).normalize();
                let v = (s.pos_m - prev) / f64::from(DT);
                sliding.push((v - n * v.dot(n)).length());
            }
        }
        assert!(
            sliding.len() > 20,
            "the fixture slides along the trunk: {sliding:?}"
        );
        for along in &sliding {
            assert!(*along >= 0.8 * 2.0, "slid at {along} m/s of 2: {sliding:?}");
        }
    }

    /// Straight down at `dt_s` at `multiple` times the descend speed (4 is the fast descent).
    fn descend(multiple: f32, dt_s: f32) -> FlyInput {
        input(Vec3::new(0.0, -multiple, 0.0), dt_s)
    }

    /// F1: a −4 climb descends 4x as fast as −1 (high up and in the low band), only vertically:
    /// a strafe beside it keeps its speed.
    #[test]
    fn a_minus_four_climb_is_the_old_fast_descent() {
        for agl in [500.0, 12.0, 1.5] {
            let s = FlyState {
                pos_m: DVec3::new(0.0, agl, 0.0),
                ..default()
            };
            // One short step, so neither ends on the floor.
            let drop =
                |multiple: f32| s.pos_m.y - fly_step(s, descend(multiple, 0.01), flat(0.0)).pos_m.y;
            let (plain, fast) = (drop(1.0), drop(4.0));
            assert!(plain > 0.0, "{agl} m: descends at all");
            assert!(
                (fast / plain - 4.0).abs() < 1e-3,
                "{agl} m: {fast} m against {plain} m"
            );
        }
        // Descending at 4x at 500 m: exactly 4x F1's speed.
        let s = FlyState {
            pos_m: DVec3::new(0.0, 500.0, 0.0),
            ..default()
        };
        let wish = |m: Vec3| fly_wish(&s, &input(m, 0.01), &flat(0.0)).velocity;
        let alone = wish(Vec3::new(0.0, -4.0, 0.0));
        assert!(
            (alone.y + f64::from(4.0 * fly_speed(500.0))).abs() < 1e-3,
            "{alone}"
        );
        // Strafing while descending fast: the strafe keeps its speed, and the descent is 4x
        // the plain speed (ruling F1-R1: whatever the horizontal input), never slowed by
        // forward input.
        let strafe = |down: f32| wish(Vec3::new(1.0, -down, 0.0));
        assert!((strafe(4.0).x - strafe(1.0).x).abs() < 1e-9);
        assert!((strafe(4.0).y - alone.y).abs() < 1e-9);
        for horizontal in [
            Vec3::new(0.0, -4.0, -4.0),
            Vec3::new(0.0, -4.0, -1.0),
            Vec3::new(1.0, -4.0, -4.0),
            Vec3::new(1.0, -4.0, 0.0),
            Vec3::new(0.0, -4.0, 1.0),
        ] {
            let y = wish(horizontal).y;
            assert!(y <= alone.y + 1e-9, "{horizontal}: {y} against {}", alone.y);
        }
        // Climbing at 1x is the plain speed up.
        assert!((wish(Vec3::Y).y - f64::from(fly_speed(500.0))).abs() < 1e-3);
    }

    /// The cruise and the climb are independent: a 4x cruise with a 1x climb moves horizontally
    /// at four times the speed and up at one time it, never normalised together.
    #[test]
    fn cruise_and_climb_are_independent() {
        let s = FlyState {
            pos_m: DVec3::new(0.0, 100.0, 0.0),
            ..default()
        };
        let v = fly_wish(&s, &input(Vec3::new(0.0, 1.0, -4.0), 0.01), &flat(0.0)).velocity;
        let base = f64::from(fly_speed(100.0));
        // Facing north (yaw 0): forward is -z.
        assert!((-v.z - 4.0 * base).abs() < 4.0 * base * 1e-3, "{v}");
        assert!((v.y - base).abs() < base * 1e-3, "{v}");
        assert!(v.x.abs() < 1e-9);
    }

    /// A strafe with the cruise running is no faster than the larger of the two, along the
    /// normalised sum.
    #[test]
    fn strafe_with_cruise_is_no_faster_than_the_larger() {
        let s = FlyState {
            pos_m: DVec3::new(0.0, 100.0, 0.0),
            ..default()
        };
        let base = f64::from(fly_speed(100.0));
        let h = |m: Vec3| {
            let v = fly_wish(&s, &input(m, 0.01), &flat(0.0)).velocity;
            (v.x, v.z)
        };
        let (x, z) = h(Vec3::new(1.0, 0.0, -4.0));
        assert!((x.hypot(z) - 4.0 * base).abs() < 4.0 * base * 1e-3);
        // The direction is the normalised sum: x : -z = 1 : 4.
        assert!((x / -z - 0.25).abs() < 1e-6, "{x} {z}");
        let (x, z) = h(Vec3::new(1.0, 0.0, -0.5));
        assert!((x.hypot(z) - base).abs() < base * 1e-3);
        assert!((-z / x - 0.5).abs() < 1e-6, "{x} {z}");
        // Strafe alone, and a diagonal of equal parts, are 1x.
        let (x, z) = h(Vec3::new(1.0, 0.0, -1.0));
        assert!((x.hypot(z) - base).abs() < base * 1e-3);
        assert!((x - -z).abs() < 1e-9);
    }

    /// Review fix round 1 (ruling F1-R1): horizontal input never slows the full descent. With
    /// the climb throttle at −4x and any cruise or a strafe, the fly descends at least as fast
    /// as with the descent alone: 4x the descend speed.
    #[test]
    fn horizontal_input_never_slows_the_full_descent() {
        let s = FlyState {
            pos_m: DVec3::new(0.0, 500.0, 0.0),
            ..default()
        };
        let vertical = |cruise: f32, codes: &[KeyCode]| {
            let k = held(cruise, CLIMB_RANGE.0, codes);
            let i = FlyInput {
                move_local: k.move_local,
                ..input(Vec3::ZERO, 0.01)
            };
            fly_wish(&s, &i, &flat(0.0)).velocity.y
        };
        let alone = vertical(0.0, &[]);
        assert!(
            (alone + f64::from(4.0 * fly_speed(500.0))).abs() < 1e-3,
            "{alone}"
        );
        for (cruise, codes) in [
            (4.0, &[][..]),
            (1.0, &[]),
            (-1.0, &[]),
            (0.0, &[KeyCode::ShiftLeft, KeyCode::ArrowLeft]),
            (4.0, &[KeyCode::ShiftLeft, KeyCode::ArrowRight]),
        ] {
            let y = vertical(cruise, codes);
            assert!(
                y <= alone + 1e-9,
                "cruise {cruise}, {codes:?}: {y} m/s against {alone} m/s"
            );
        }
        // Full cruise still flies at 4x, with the descent beside it.
        let k = held(CRUISE_RANGE.1, CLIMB_RANGE.0, &[]);
        assert_eq!((k.move_local.y, k.move_local.z), (-4.0, -4.0));
    }

    /// Review fix round 1: a hop's return pace (`min_descent_mps`) floors only a descent the
    /// keys ask for; it never moves a fly that is climbing or left alone, and a faster descent of
    /// the player's own is kept.
    #[test]
    fn a_return_pace_floors_only_a_descent() {
        let s = FlyState {
            pos_m: DVec3::new(0.0, 500.0, 0.0),
            ..default()
        };
        let vertical = |m: Vec3, min: f32| {
            let i = FlyInput {
                min_descent_mps: min,
                ..input(m, 0.01)
            };
            fly_wish(&s, &i, &flat(0.0)).velocity.y
        };
        let down = Vec3::new(0.0, -1.0, 0.0);
        let fast_down = Vec3::new(0.0, -4.0, 0.0);
        let plain = f64::from(fly_speed(500.0));
        assert!((vertical(down, 1_000.0) + 1_000.0).abs() < 1e-6);
        assert!((vertical(down, 1.0) + plain).abs() < 1e-6);
        assert!((vertical(fast_down, 1_000.0) + 4.0 * plain).abs() < 1e-3);
        assert_eq!(
            vertical(Vec3::new(0.0, 1.0, 0.0), 1_000.0),
            vertical(Vec3::new(0.0, 1.0, 0.0), 0.0)
        );
        assert_eq!(vertical(Vec3::ZERO, 1_000.0), 0.0);
        assert_eq!(vertical(Vec3::new(0.0, 0.0, -1.0), 1_000.0), 0.0);
    }

    /// F1: a fast descent never ends a step below the floor, over steep ground and at frame
    /// times up to [`MAX_STEP_S`], and lands on it.
    #[test]
    fn a_fast_descent_never_goes_below_the_floor() {
        let ground = terrain(0.7, -1.1, 1e-3, 50_000.0);
        for dt in [DT, 0.1, MAX_STEP_S] {
            for (x, z) in [(0.0, 0.0), (1_234.5, -987.0), (-20_000.0, 7_500.0)] {
                let mut s = FlyState {
                    pos_m: DVec3::new(x, ground(x, z) + 3_000.0, z),
                    ..default()
                };
                let mut overshoots = false;
                for _ in 0..400 {
                    let wish = fly_wish(&s, &descend(4.0, dt), &ground).velocity;
                    // The hazard: unfloored, this step would end below the floor.
                    overshoots |=
                        s.pos_m.y + wish.y * f64::from(dt) < floor(&ground, s.pos_m) - 1e-9;
                    s = fly_step(s, descend(4.0, dt), &ground);
                    assert!(
                        s.pos_m.y >= floor(&ground, s.pos_m) - 1e-9,
                        "{dt} s at ({x}, {z}): {} under {}",
                        s.pos_m.y,
                        floor(&ground, s.pos_m)
                    );
                }
                assert!(overshoots, "{dt} s at ({x}, {z}): the floor never engaged");
                assert!((s.pos_m.y - floor(&ground, s.pos_m)).abs() < 1e-9, "landed");
            }
        }
    }

    /// F1: a fast descent onto a boulder or a trunk's top never tunnels through it, at long
    /// frame times up to [`MAX_STEP_S`] (a step that, unsplit, would carry the fly from over its
    /// top to below its middle), and bounces at most once while it is held (ruling R11-2).
    #[test]
    fn a_fast_descent_onto_a_boulder_or_trunk_never_tunnels() {
        let boulder = Obstacle::Sphere {
            centre_m: DVec3::new(0.0, 1.0, 0.0),
            radius_m: 1.0,
        };
        let stump = Obstacle::Capsule {
            base_m: DVec3::ZERO,
            height_m: 3.0,
            radius_m: 0.25,
        };
        for (o, x) in [(boulder, 0.0), (stump, 0.05)] {
            for dt in [0.3, MAX_STEP_S] {
                // Half a metre over its top.
                let mut s = FlyState {
                    pos_m: DVec3::new(x, o.top_m() + 0.5, 0.0),
                    ..default()
                };
                // The hazard: one unsplit step from there ends below its middle.
                let wish = fly_wish(&s, &descend(4.0, dt), &flat(0.0)).velocity;
                assert!(
                    s.pos_m.y + wish.y * f64::from(dt) < o.top_m() / 2.0,
                    "{o:?} at {dt} s: {} m/s",
                    wish.y
                );
                let mut bumps = 0;
                for _ in 0..60 {
                    let (next, bump) =
                        super::fly_step_reporting(s, descend(4.0, dt), flat(0.0), &[o]);
                    s = next;
                    bumps += usize::from(bump.is_some());
                    assert!(
                        !o.holds(s.pos_m, R),
                        "{o:?} at {dt} s: inside at {}",
                        s.pos_m
                    );
                }
                match o {
                    // Straight down onto its crown: it bounces once and rests on top.
                    Obstacle::Sphere { .. } => {
                        assert_eq!(bumps, 1, "{o:?} at {dt} s");
                        assert!(s.pos_m.y >= o.top_m(), "{o:?} at {dt} s: {}", s.pos_m);
                    }
                    // A trunk pushes out sideways only (no vertical motion into it, so no
                    // bounce): the fly slides off its top and down its side to the floor.
                    Obstacle::Capsule { .. } => {
                        assert!(bumps <= 1, "{o:?} at {dt} s: {bumps} bounces");
                        assert!(axis_m(&o, s.pos_m) >= 0.35 - 1e-6, "{}", s.pos_m);
                    }
                }
            }
        }
    }

    /// Task 13 (F1 review): a fast descent in one [`MAX_STEP_S`] hitch frame from about 300 m and
    /// 1,000 m above the ground onto a boulder is caught where its path first meets the boulder,
    /// across the boulder's whole catch width: from the crown out to its flank, where the chord
    /// the path cuts through it is shorter than an even share of the step under the 1,024-substep
    /// cap. Boulders seated on flat ground, from the smallest field boulder's collider
    /// (0.3 m × 1.15) to the largest (2.5 m × 1.15).
    #[test]
    fn a_hitch_frames_fast_descent_never_tunnels_through_a_boulder() {
        for agl in [300.0, 1_000.0] {
            for radius in [0.345, 1.0, 1.84, 2.875] {
                let boulder = Obstacle::Sphere {
                    centre_m: DVec3::new(0.0, radius, 0.0),
                    radius_m: radius as f32,
                };
                let catch = radius + R;
                for share in [0.0, 0.5, 0.9, 0.97, 0.995] {
                    let d = share * catch;
                    let s = FlyState {
                        pos_m: DVec3::new(d, agl, 0.0),
                        ..default()
                    };
                    // The hazard: the step reaches the floor (one unsplit step goes far below).
                    let wish = fly_wish(&s, &descend(4.0, MAX_STEP_S), &flat(0.0)).velocity;
                    assert!(
                        agl + wish.y * f64::from(MAX_STEP_S) < 0.0,
                        "{agl} m: {wish}"
                    );
                    let next = super::fly_step(s, descend(4.0, MAX_STEP_S), flat(0.0), &[boulder]);
                    assert!(
                        !boulder.holds(next.pos_m, R),
                        "{agl} m, r {radius}, d {d}: inside at {}",
                        next.pos_m
                    );
                    // Where the path first meets the boulder (its upper surface at this offset).
                    let first = radius + (catch * catch - d * d).sqrt();
                    let dx = next.pos_m.x - d;
                    assert!(
                        next.pos_m.y >= first - 1e-3 || dx.abs() > 1e-6,
                        "{agl} m, r {radius}, d {d}: through it to {}",
                        next.pos_m
                    );
                }
            }
        }
    }

    #[test]
    fn descending_across_a_trunk_top_bounces_before_passing_it() {
        let state = FlyState {
            pos_m: DVec3::new(0.0, 21.0, 2.0),
            ..low(0.0, 2.0, 0.0)
        };
        let trunk = Obstacle::Capsule {
            base_m: DVec3::ZERO,
            height_m: 20.0,
            radius_m: 0.25,
        };
        let (next, hit) = super::fly_step_reporting(
            state,
            input(Vec3::new(0.0, -4.0, -4.0), 0.1),
            flat(0.0),
            &[trunk],
        );
        assert!(hit.is_some());
        assert!(next.pos_m.z > 0.0);
    }

    #[test]
    fn low_substeps_never_tunnel_through_a_thin_trunk() {
        // Boosted at 19 m AGL (61 m/s) through a 5 cm trunk in one 0.1 s step.
        let t = Obstacle::Capsule {
            base_m: DVec3::new(0.0, 0.0, -3.0),
            height_m: 40.0,
            radius_m: 0.05,
        };
        let s = FlyState {
            pos_m: DVec3::new(0.0, 19.0, 0.0),
            ..low(0.0, 0.0, 0.0)
        };
        let next = super::fly_step(s, input(Vec3::new(0.0, 0.0, -4.0), 0.1), flat(0.0), &[t]);
        assert!(next.pos_m.z > -3.0, "tunnelled to {}", next.pos_m);
        assert!(axis_m(&t, next.pos_m) >= 0.15 - 1e-4, "{}", next.pos_m);
    }

    #[test]
    fn a_fly_left_alone_after_a_bounce_settles() {
        let t = trunk(0.0, -1.0, 0.2);
        let mut s = low(0.0, 0.0, 0.0);
        for _ in 0..40 {
            s = super::fly_step(s, forward(1.0), flat(0.0), &[t]);
        }
        for _ in 0..60 {
            s = super::fly_step(s, input(Vec3::ZERO, DT), flat(0.0), &[t]);
        }
        let next = super::fly_step(s, input(Vec3::ZERO, DT), flat(0.0), &[t]);
        assert_eq!(next, s, "a fly left alone holds still");
        assert_eq!(s.bounce, Vec3::ZERO);
        assert_eq!(s.since_bounce_s, BOUNCE_COOLDOWN_S);
    }

    /// Task 1 minor M1: the f32 edge rule left an axis it did not stop alone, so the f64 step
    /// could end up to half an f32 ulp (8 mm at 150 km) past the edge.
    #[test]
    fn a_confined_step_never_passes_the_edge() {
        // 1 cm short of the east edge, flying 1.2 cm east: f32 rounds the start down and the
        // end onto the edge, so the old rule kept the f64 step, 2 mm past.
        let s = FlyState {
            pos_m: DVec3::new(EDGE - 0.01, 2.0, 0.0),
            ..low(0.0, 0.0, -std::f32::consts::FRAC_PI_2)
        };
        let step = FlyInput {
            confined: true,
            ..input(Vec3::new(0.0, 0.0, -1.0), 0.006)
        };
        let next = fly_step(s, step, flat(0.0));
        assert!(
            next.pos_m.x <= EDGE,
            "{} past the edge",
            next.pos_m.x - EDGE
        );
        assert_eq!(next.pos_m.x, EDGE);
        // At the edge already, pushing out holds it there.
        let held = fly_step(next, step, flat(0.0));
        assert_eq!(held.pos_m.x, EDGE);
    }

    #[test]
    fn a_trunk_cannot_push_a_confined_fly_over_the_edge() {
        let tree = trunk(EDGE - 0.12, 0.0, 0.2);
        let start = low(EDGE - 0.001, 0.31, 0.0);
        let advance = |confined| sweep_fly(start, -DVec3::Z, 0.08, confined, flat(0.0), &[tree]).0;
        assert!(!tree.holds(start.pos_m, R));
        assert!(advance(false).pos_m.x > EDGE);
        let end = advance(true).pos_m;
        assert!(end.x <= EDGE);
        assert!(!tree.holds(end, R));
    }

    /// Gentle hills (±30 m) for the obstacle property.
    fn hills(a: f64, b: f64) -> impl Fn(f64, f64) -> f64 {
        move |x: f64, z: f64| 30.0 * (x * 0.05 + a).sin() * (z * 0.07 + b).cos()
    }

    /// One case of [`the_fly_never_ends_inside_an_obstacle`]: returns how many steps ended
    /// touching an obstacle and how many bounced. Every step it checks the step's state machine
    /// (the bounce, its cooldown and its fade) as well as the geometry.
    #[expect(clippy::type_complexity, reason = "a proptest case's raw draws")]
    fn obstacle_case(
        (a, b, above, yaw): (f64, f64, f64, f32),
        trunks: Vec<(f64, f64, f32, f32)>,
        rocks: Vec<(f64, f64, f32, f64)>,
        steps: Vec<((f32, f32, f32), f32, f32, bool, f32)>,
    ) -> Result<(usize, usize), TestCaseError> {
        let ground = hills(a, b);
        let mut obstacles = Vec::new();
        for (dx, dz, height, radius) in trunks {
            obstacles.push(Obstacle::Capsule {
                base_m: DVec3::new(dx, ground(dx, dz) - 1.0, dz),
                height_m: height,
                radius_m: radius,
            });
        }
        for (dx, dz, radius, sink) in rocks {
            obstacles.push(Obstacle::Sphere {
                centre_m: DVec3::new(dx, ground(dx, dz) + f64::from(radius) * sink, dz),
                radius_m: radius,
            });
        }
        let start = DVec3::new(0.0, ground(0.0, 0.0) + CLEARANCE + above, 0.0);
        let y = clear_height_m(start, R, &obstacles);
        let mut state = FlyState {
            pos_m: DVec3::new(0.0, y, 0.0),
            yaw,
            pitch: 0.0,
            ..default()
        };
        let mut touching = 0;
        let mut bounced = 0;
        // Seconds since the last bounce, counted from the end of its step (`None` before one).
        let mut since_bump: Option<f32> = None;
        for ((mx, my, mz), turn, dt_s, boost, scroll) in steps {
            // Some steps cruise at 4x, and half of the unboosted ones descend fast (F1).
            let cruise = if boost { 4.0 } else { 1.0 };
            let climb = if !boost && turn > 0.0 && my < 0.0 {
                4.0 * my
            } else {
                my
            };
            let step = FlyInput {
                move_local: Vec3::new(mx, climb, mz * cruise),
                scroll_climb: scroll,
                look_delta: Vec2::ZERO,
                turn,
                min_descent_mps: 0.0,
                dt_s,
                confined: false,
            };
            let before = state;
            let (next, bump) = fly_step_reporting(before, step, &ground, &obstacles);
            state = next;
            // A contact never turns the fly: the heading and view are the obstacle-free step's.
            let free = super::fly_step(before, step, &ground, &[]);
            prop_assert_eq!((state.yaw, state.pitch), (free.yaw, free.pitch));
            // The bounce's clock stops at the cooldown, and a faded bounce is gone.
            prop_assert!(state.since_bounce_s <= BOUNCE_COOLDOWN_S, "{state:?}");
            if state.since_bounce_s >= BOUNCE_DECAY_S {
                prop_assert_eq!(state.bounce, Vec3::ZERO, "{:?}", state);
            }
            let dt = step.dt_s.clamp(0.0, MAX_STEP_S);
            if let Some(bump) = bump {
                bounced += 1;
                // One bounce per push (ruling R11-2): never off the obstacle the last bounce
                // came off while the keys still push into it and the fly heads into it.
                let wish = fly_wish(&before, &step, &ground).velocity;
                if let (Some((held, n)), Some((now, _))) = (before.pushing, state.pushing) {
                    prop_assert!(
                        held != now
                            || -wish.dot(n.as_dvec3()) < f64::from(BOUNCE_MIN_MPS)
                            || !heads_into(&held, before.pos_m, wish),
                        "bounced again off {now:?} while pushing into it"
                    );
                }
                // Bounces are a cooldown apart: the rest of the last bounce's step, the steps
                // since and this one's time cover it.
                if let Some(since) = since_bump {
                    prop_assert!(
                        since + dt >= BOUNCE_COOLDOWN_S - 1e-5,
                        "bounces {} s apart",
                        since + dt
                    );
                }
                since_bump = Some(state.since_bounce_s);
                // At most the restitution of the fastest it could have come in: the keys'
                // speed: the larger horizontal multiple and the vertical one, at right angles
                // (4 each at most: √2 × 4, ruling F1-R1; a faded bounce adds nothing once the
                // cooldown is over).
                let agl = (before.pos_m.y - ground(before.pos_m.x, before.pos_m.z)) as f32;
                let m = clamp_axes(step.move_local);
                let share = m.x.abs().max(m.z.abs()).hypot(m.y + step.scroll_climb);
                let fastest = fly_speed(agl) * share;
                prop_assert!(
                    bump.speed_mps <= fastest * (1.0 + 1e-5),
                    "{bump:?} vs {fastest}"
                );
                prop_assert!(
                    state.bounce.length() <= BOUNCE_RESTITUTION * fastest * (1.0 + 1e-4),
                    "{:?} from {fastest} m/s",
                    state.bounce
                );
            } else {
                // Between bounces it only fades (or loses what pushes into an obstacle).
                prop_assert!(
                    state.bounce.length() <= before.bounce.length() + 1e-6,
                    "{:?} grew from {:?}",
                    state.bounce,
                    before.bounce
                );
                since_bump = since_bump.map(|s| s + dt);
            }
            let p = state.pos_m;
            prop_assert!(p.is_finite(), "{state:?}");
            prop_assert!(
                p.y >= floor(&ground, p) - 1e-9,
                "{p} under {}",
                floor(&ground, p)
            );
            for o in &obstacles {
                prop_assert!(!o.holds(p, R), "{p} inside {o:?}");
            }
            touching += usize::from(obstacles.iter().any(|o| o.contact(p, R + 1e-2).is_some()));
        }
        Ok((touching, bounced))
    }

    /// The mutation check's shrunk case (review fix round 1): wedged between two overlapping
    /// boulders, where the push-outs disagree, the substep is undone and the fly never ends
    /// inside either (without the undo it ended 0.17 m inside the first).
    #[test]
    fn wedged_between_two_boulders_the_step_is_undone() {
        let case = obstacle_case(
            (-1.8317337051345801, 1.802816105327648, 0.0, -2.9510663),
            vec![],
            vec![
                (0.0, 0.798836339664461, 1.9194275, -0.45021643758923735),
                (0.0, 2.1533625677820343, 1.8928336, 0.0),
            ],
            vec![
                ((0.0, 0.0, -0.6797439), 0.0, 0.08276266, true, 0.0),
                ((0.13866763, 0.0, -0.3362775), 0.0, 0.1050667, true, 0.0),
                ((0.0, 0.0, -0.8640012), 0.0, 0.046199564, false, 0.0),
                ((0.0, -0.5388592, -0.4286418), 0.0, 0.08990151, false, 0.0),
            ],
        );
        let (touching, _) = case.expect("never inside, never under the floor");
        assert!(touching > 0, "the fly reaches the boulders");
    }

    /// The fly is never inside a trunk or a boulder and never below the floor, over random
    /// hills, obstacles, inputs and frame times (extending [`clearance_holds_for_large_steps`]).
    /// Run by hand so the cases' contacts can be counted: the property must not hold only
    /// because the fly never met anything.
    #[test]
    fn the_fly_never_ends_inside_an_obstacle() {
        use proptest::test_runner::{Config, TestRunner};
        let strategy = (
            (-3.0f64..3.0, -3.0f64..3.0, 0.0f64..3.0, -4.0f32..4.0),
            prop::collection::vec(
                (-5.0f64..5.0, -5.0f64..5.0, 2.0f32..30.0, 0.05f32..1.5),
                0..24,
            ),
            prop::collection::vec(
                (-5.0f64..5.0, -5.0f64..5.0, 0.3f32..2.5, -0.5f64..0.6),
                0..12,
            ),
            prop::collection::vec(
                (
                    // Mostly forward and down, so the fly meets what stands round it.
                    (-1.0f32..1.0, -0.6f32..0.3, -1.0f32..0.2),
                    -1.0f32..1.0,
                    0.0f32..=0.12,
                    any::<bool>(),
                    // Rare, as a flick sends the fly away from what it should meet.
                    prop_oneof![49 => Just(0.0f32), 1 => -200.0f32..200.0],
                ),
                1..120,
            ),
        );
        let touching = std::sync::atomic::AtomicUsize::new(0);
        let bounced = std::sync::atomic::AtomicUsize::new(0);
        // `source_file` so a failing case's seed is saved to `proptest-regressions` and replayed.
        let mut runner = TestRunner::new(Config {
            source_file: Some(file!()),
            ..Config::with_cases(400)
        });
        runner
            .run(&strategy, |(terrain, trunks, rocks, steps)| {
                let (n, b) = obstacle_case(terrain, trunks, rocks, steps)?;
                touching.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
                bounced.fetch_add(b, std::sync::atomic::Ordering::Relaxed);
                Ok(())
            })
            .unwrap();
        let touching = touching.into_inner();
        let bounced = bounced.into_inner();
        println!("{touching} steps ended touching an obstacle; {bounced} bounced");
        assert!(
            bounced > 100,
            "only {bounced} bounces: the bounce rules are vacuous"
        );
        assert!(
            touching > 1_000,
            "only {touching} contacts: the property is vacuous"
        );
    }

    /// [`the_fly_never_ends_inside_an_obstacle`] with the wheel on about half the steps, mostly
    /// a few lines' bursts (a line is about 7.5 at 60 fps) and now and then a flick, with the
    /// fly starting up to 12 m over the obstacles, so bursts land on trunk and boulder tops.
    /// The bounce-speed bounds in [`obstacle_case`] include the scroll's climb (it is part of
    /// the wish speed), so they stay true on scroll steps.
    #[test]
    fn a_scroll_burst_never_puts_the_fly_inside_an_obstacle() {
        use proptest::test_runner::{Config, TestRunner};
        let strategy = (
            (-3.0f64..3.0, -3.0f64..3.0, 0.0f64..12.0, -4.0f32..4.0),
            prop::collection::vec(
                (-5.0f64..5.0, -5.0f64..5.0, 2.0f32..30.0, 0.05f32..1.5),
                0..24,
            ),
            prop::collection::vec(
                (-5.0f64..5.0, -5.0f64..5.0, 0.3f32..2.5, -0.5f64..0.6),
                0..12,
            ),
            prop::collection::vec(
                (
                    (-1.0f32..1.0, -0.6f32..0.3, -1.0f32..0.2),
                    -1.0f32..1.0,
                    0.0f32..=0.12,
                    any::<bool>(),
                    prop_oneof![
                        1 => Just(0.0f32),
                        1 => prop_oneof![3 => -20.0f32..20.0, 1 => -200.0f32..200.0],
                    ],
                ),
                1..120,
            ),
        );
        let touching = std::sync::atomic::AtomicUsize::new(0);
        let mut runner = TestRunner::new(Config {
            source_file: Some(file!()),
            ..Config::with_cases(400)
        });
        runner
            .run(&strategy, |(terrain, trunks, rocks, steps)| {
                let (n, _) = obstacle_case(terrain, trunks, rocks, steps)?;
                touching.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
                Ok(())
            })
            .unwrap();
        let touching = touching.into_inner();
        println!("{touching} steps ended touching an obstacle");
        assert!(
            touching >= 100,
            "only {touching} contacts: the property is vacuous"
        );
    }

    /// Review Focus 1: grass height at the field's edge. A 2 m/s step of one 60 Hz frame
    /// (3.3 cm) at 149 km out moves the fly exactly, though f32 positions there are 1.6 cm
    /// apart, and the camera's render translation moves with it.
    #[test]
    fn a_slow_step_at_the_field_edge_moves_exactly() {
        // The ground 150 m under the fly, so the clearance holds it at 2.5 m.
        let ground = flat(2.5 - f64::from(FLY_CLEARANCE_M));
        let start = FlyState {
            pos_m: DVec3::new(149_000.0, 2.5, -149_000.0),
            // Facing south: the chase eye sits north of the fly, nearer the render origin.
            yaw: std::f32::consts::PI,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let dt = 1.0 / 60.0;
        let throttle = 2.0 / fly_speed(FLY_CLEARANCE_M);
        let next = fly_step(start, input(Vec3::new(0.0, 0.0, -throttle), dt), &ground);
        let moved = next.pos_m - start.pos_m;
        assert!(
            (moved.length() - 2.0 / 60.0).abs() < 1e-6,
            "moved {moved} ({} m)",
            moved.length()
        );
        assert_eq!(next.pos_m.y, 2.5);

        let eye = |s: &FlyState| region_chase_pose(s, &ground).eye;
        let mut origin = crate::render_origin::RenderOrigin::default();
        assert!(origin.recentre(eye(&start).xz()));
        assert_eq!(
            origin.origin_m,
            bevy::math::DVec2::new(150_000.0, -150_000.0)
        );
        let shift = origin.to_render(eye(&next)) - origin.to_render(eye(&start));
        assert!(
            (shift.as_dvec3() - moved).length() < 1e-4,
            "the camera moved {shift}, the fly {moved}"
        );
    }

    #[test]
    fn speed_scales_with_height_above_ground() {
        // Level flight north over flat land: the distance covered per second grows with the
        // height, within the cruise limits; the cruise multiple multiplies it.
        let level = |y: f64, multiple: f32| {
            let forward = Vec3::new(0.0, 0.0, -multiple);
            let s = FlyState {
                pos_m: DVec3::new(0.0, y, 0.0),
                yaw: 0.0,
                pitch: 0.0,
                ..Default::default()
            };
            let next = fly_step(s, input(forward, 0.1), flat(500.0));
            assert!((next.pos_m.y - y).abs() < 1e-3, "level flight stays level");
            (-(next.pos_m.z - s.pos_m.z) / 0.1) as f32
        };
        let low = level(500.0 + 400.0, 1.0);
        let high = level(500.0 + 8_000.0, 1.0);
        assert!((low - fly_speed(400.0)).abs() < 0.5, "{low}");
        assert!((high - 8_000.0 * SPEED_PER_M_AGL).abs() < 1.0, "{high}");
        assert!(high > 10.0 * low, "{low} vs {high}");
        assert!((level(500.0 + 8_000.0, 4.0) - 4.0 * high).abs() < 2.0);
        // Height counts from the surface, wherever it is: over a dry basin below sea level, from
        // its floor.
        let basin = fly_step(
            FlyState {
                pos_m: DVec3::new(0.0, 1_000.0, 0.0),
                yaw: 0.0,
                pitch: 0.0,
                ..Default::default()
            },
            input(Vec3::new(0.0, 0.0, -1.0), 0.1),
            flat(-300.0),
        );
        assert!((-basin.pos_m.z as f32 / 0.1 - fly_speed(1_300.0)).abs() < 0.5);
        // The limits.
        assert_eq!(fly_speed(0.0), MIN_SPEED_MPS);
        assert_eq!(fly_speed(1.0e6), MAX_SPEED_MPS);
    }

    #[test]
    fn a_confined_step_stops_at_the_edge_and_climbs_nothing_beyond_it() {
        // Flat inside; a 20 km wall just past the east edge, which a confined fly never reaches.
        let ground = |x: f64, _z: f64| if x > EDGE + 100.0 { 20_000.0 } else { 100.0 };
        let s = FlyState {
            pos_m: DVec3::new(EDGE - 100.0, 5_000.0, 0.0),
            yaw: -std::f32::consts::FRAC_PI_2, // facing east
            pitch: 0.0,
            ..Default::default()
        };
        let step = FlyInput {
            confined: true,
            ..input(Vec3::new(0.0, 0.0, -4.0), 0.1)
        };
        let next = fly_step(s, step, ground);
        assert_eq!(next.pos_m.x, EDGE, "{next:?}");
        assert_eq!(
            next.pos_m.y, 5_000.0,
            "lifted over ground it never reached: {next:?}"
        );
        // Unconfined, the same step flies out over the wall.
        let free = fly_step(s, input(Vec3::new(0.0, 0.0, -4.0), 0.1), ground);
        assert!(
            free.pos_m.x > EDGE + 1_000.0 && free.pos_m.y > 20_000.0,
            "{free:?}"
        );
    }

    #[test]
    fn fly_step_has_no_edge() {
        // The step itself neither pushes back nor stops at the field's edge (M3 Task 9): the
        // shell keeps the fly inside it (`FlyControls::confined`) except under a hop's cloud.
        let ground = flat(100.0);
        let out = FlyState {
            pos_m: DVec3::new(EDGE + 10_000.0, 5_000.0, -EDGE - 4_000.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Default::default()
        };
        assert_eq!(fly_step(out, input(Vec3::ZERO, 0.1), &ground), out);
        let mut s = FlyState {
            pos_m: DVec3::new(EDGE - 1_000.0, 8_000.0, 0.0),
            yaw: -std::f32::consts::FRAC_PI_2, // facing east
            pitch: 0.0,
            ..Default::default()
        };
        for _ in 0..20 {
            let next = fly_step(s, input(Vec3::new(0.0, 0.0, -1.0), 0.1), &ground);
            assert!(
                (next.pos_m.x - s.pos_m.x - f64::from(fly_speed(8_000.0 - 100.0)) * 0.1).abs()
                    < 1.0,
                "{next:?}"
            );
            s = next;
        }
        assert!(s.pos_m.x > EDGE + 10_000.0, "{s:?}");
    }

    #[test]
    fn look_turns_and_stays_within_the_chase_range() {
        let s = FlyState::default();
        let look = |dx: f32, dy: f32| {
            fly_step(
                s,
                FlyInput {
                    look_delta: Vec2::new(dx, dy),
                    dt_s: 0.016,
                    ..default()
                },
                flat(0.0),
            )
        };
        // Dragging right turns right (east): yaw decreases.
        assert!(look(10.0, 0.0).yaw < s.yaw);
        // Dragging down looks down further.
        assert!(look(0.0, 10.0).pitch < s.pitch);
        assert_eq!(look(0.0, 1.0e6).pitch, MIN_PITCH_DEG.to_radians());
        assert_eq!(look(0.0, -1.0e6).pitch, MAX_PITCH_DEG.to_radians());
        assert_eq!(look(0.0, 0.0).pos_m, s.pos_m);
    }

    #[test]
    fn moves_follow_the_heading_and_the_keys() {
        // M3: the drag tilts the view, not the flight path (design §5.2, brief Task 3), so `W`
        // flies level along the heading even while the view looks down. (M2 flew along the
        // pitched view.)
        let s = FlyState {
            pos_m: DVec3::new(0.0, 5_000.0, 0.0),
            yaw: 0.0,
            pitch: -START_PITCH_DEG.to_radians(),
            ..Default::default()
        };
        let step = |m: Vec3| fly_step(s, input(m, 0.1), flat(0.0)).pos_m - s.pos_m;
        // W flies north, level.
        let w = step(Vec3::new(0.0, 0.0, -1.0));
        assert!(w.z < 0.0 && w.y.abs() < 1e-3 && w.x.abs() < 1e-3, "{w}");
        // D strafes east, level.
        let d = step(Vec3::X);
        assert!(d.x > 0.0 && d.y.abs() < 1e-3 && d.z.abs() < 1e-3, "{d}");
        // Space climbs straight up.
        let up = step(Vec3::Y);
        assert!(up.y > 0.0 && up.x.abs() < 1e-3 && up.z.abs() < 1e-3, "{up}");
        // Diagonal input is no faster than straight input.
        let diag = step(Vec3::new(1.0, 0.0, -1.0));
        assert!(diag.length() <= w.length() + 1e-2, "{diag} vs {w}");
        // A long hitch moves no farther than MAX_STEP_S.
        let hitch = fly_step(s, input(Vec3::X, 5.0), flat(0.0)).pos_m - s.pos_m;
        let capped = fly_step(s, input(Vec3::X, MAX_STEP_S), flat(0.0)).pos_m - s.pos_m;
        assert!((hitch - capped).length() < 1e-2);
    }

    #[test]
    fn forward_flight_is_level_whatever_the_view_pitch() {
        let level = FlyState {
            pos_m: DVec3::new(0.0, 5_000.0, 0.0),
            yaw: 0.7,
            pitch: 0.0,
            ..Default::default()
        };
        let reference = fly_step(level, input(Vec3::new(0.0, 0.0, -1.0), 0.1), flat(0.0));
        for deg in [MIN_PITCH_DEG, -35.0, -START_PITCH_DEG, -5.0, MAX_PITCH_DEG] {
            let s = FlyState {
                pitch: deg.to_radians(),
                ..level
            };
            for m in [
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, -1.0),
            ] {
                let moved = fly_step(s, input(m, 0.1), flat(0.0)).pos_m - s.pos_m;
                assert!(moved.y.abs() < 1e-3, "pitch {deg}: {m} moved {moved}");
                assert!(moved.xz().length() > 1.0, "{deg}: {moved}");
            }
            // The same ground covered as with a level view.
            let w = fly_step(s, input(Vec3::new(0.0, 0.0, -1.0), 0.1), flat(0.0));
            assert!((w.pos_m - reference.pos_m).length() < 1e-2, "{deg}: {w:?}");
        }
    }

    #[test]
    fn dragging_down_looks_further_down() {
        let s = FlyState::default();
        let dragged = |dy: f32| {
            fly_step(
                s,
                FlyInput {
                    look_delta: Vec2::new(0.0, dy),
                    dt_s: 0.016,
                    ..default()
                },
                flat(0.0),
            )
        };
        let start = chase_look_pitch_deg(s.pitch);
        assert!(chase_look_pitch_deg(dragged(20.0).pitch) > start);
        assert!(chase_look_pitch_deg(dragged(-20.0).pitch) < start);
        // Monotonic over the whole range, and the range ends exactly at the look limits: no
        // dead zone where the pitch moves but the view does not.
        let mut last = f64::MIN;
        for k in 0..=100 {
            let deg = MAX_PITCH_DEG + (MIN_PITCH_DEG - MAX_PITCH_DEG) * k as f32 / 100.0;
            let look = chase_look_pitch_deg(deg.to_radians());
            assert!(look > last, "{deg}: {look} after {last}");
            last = look;
        }
        assert!(
            (chase_look_pitch_deg(MIN_PITCH_DEG.to_radians()) - CHASE_LOOK_MAX_DEG).abs() < 1e-4
        );
        assert!(
            (chase_look_pitch_deg(MAX_PITCH_DEG.to_radians()) - CHASE_LOOK_MIN_DEG).abs() < 1e-4
        );
        assert_eq!((MIN_PITCH_DEG, MAX_PITCH_DEG), (-50.0, 0.0));
    }

    #[test]
    fn at_the_start_pitch_the_fly_sits_a_little_below_centre() {
        let s = FlyState::start(&RegionGrid {
            spec: timefly_core::worldgen::generate::RegionSpec::new(
                timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(46.5, 10.0)),
                timefly_core::deep_time::YearsBp(0.0),
                1,
            ),
            inner: flat_field(timefly_core::worldgen::REGION_SIZE_M),
            apron: flat_field(timefly_core::worldgen::APRON_SIZE_M),
            boulders: Vec::new(),
        });
        let look = chase_look_pitch_deg(s.pitch);
        assert!((look - CHASE_START_LOOK_DEG).abs() < 1e-4, "{look}");
        let pose = region_chase_pose(&s, |_, _| 0.0);
        // The target sits above the fly on its vertical, so the fly shows below the centre:
        // by the elevation less the look, 5°.
        assert!(pose.target.y > s.pos_m.y, "{pose:?}");
        let to_fly = (s.pos_m - pose.eye).normalize();
        let to_target = (pose.target - pose.eye).normalize();
        let below = to_fly.angle_between(to_target).to_degrees();
        assert!((below - 5.0).abs() < 1e-3, "{below}");
    }

    fn flat_field(size_m: f64) -> timefly_core::worldgen::generate::Field {
        timefly_core::worldgen::generate::Field::dry(3, size_m, vec![0.0; 9], vec![[0, 0, 0, 0]; 9])
    }

    #[test]
    fn climbing_slows_near_the_ceiling() {
        let near = |y: f64| FlyState {
            pos_m: DVec3::new(0.0, y, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Default::default()
        };
        let climb = |y: f64| fly_step(near(y), input(Vec3::Y, 0.1), flat(0.0)).pos_m.y - y;
        let ease = f64::from(CEILING_EASE_M);
        let mid = climb(CEILING - 2.0 * ease);
        let top = climb(CEILING - 0.2 * ease);
        assert!(top < 0.5 * mid, "{top} vs {mid}");
        assert_eq!(
            fly_step(near(CEILING), input(Vec3::Y, 0.5), flat(0.0))
                .pos_m
                .y,
            CEILING
        );
    }

    /// Ruling P3: the climb out triggers at `REGION_CLOUD_BASE_M − 1 km`, so the eased ceiling
    /// must reach that height (and hold at the base), not creep toward it forever.
    #[test]
    fn the_eased_ceiling_reaches_the_climb_trigger() {
        use timefly_core::flight::altitudes::{REGION_CLOUD_BAND_M, REGION_CLOUD_BASE_M};
        assert_eq!(CAMERA_CEILING_M, REGION_CLOUD_BASE_M as f32);
        assert_eq!(CEILING_EASE_M, REGION_CLOUD_BAND_M as f32);
        let trigger = REGION_CLOUD_BASE_M - 1_000.0;
        let mut s = FlyState {
            pos_m: DVec3::new(0.0, CEILING - f64::from(CEILING_EASE_M), 0.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Default::default()
        };
        // Holding climb, unboosted, at 60 fps: the trigger within 30 s.
        let mut reached = None;
        for frame in 0..60 * 30 {
            s = fly_step(s, input(Vec3::Y, 1.0 / 60.0), flat(0.0));
            assert!(s.pos_m.y <= CEILING, "{}", s.pos_m);
            if s.pos_m.y >= trigger && reached.is_none() {
                reached = Some(frame);
            }
        }
        assert!(reached.is_some(), "stuck at {} m", s.pos_m.y);
        assert_eq!(s.pos_m.y, CEILING, "held at the base");
    }

    #[test]
    fn a_long_boosted_step_ends_above_a_wall() {
        // A 4 km wall within one boosted half-second step (2.4 km): the camera ends past the
        // wall and above it.
        let wall = |x: f64, _z: f64| if x > 2_000.0 { 4_000.0 } else { 0.0 };
        let s = FlyState {
            pos_m: DVec3::new(0.0, 1_500.0, 0.0),
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: 0.0,
            ..Default::default()
        };
        let next = fly_step(s, input(Vec3::new(0.0, 0.0, -4.0), 0.5), wall);
        assert!(next.pos_m.x > 2_000.0, "{next:?}");
        assert!(next.pos_m.y >= 4_000.0 + CLEARANCE, "{next:?}");
    }

    #[test]
    fn turning_turns_like_a_drag() {
        let s = FlyState::default();
        let turned = |turn: f32| {
            fly_step(
                s,
                FlyInput {
                    turn,
                    dt_s: 0.5,
                    ..input(Vec3::ZERO, 0.5)
                },
                flat(0.0),
            )
        };
        let right = turned(1.0);
        let expected = TURN_DEG_PER_S.to_radians() * 0.5;
        assert!((s.yaw - right.yaw - expected).abs() < 1e-6, "{right:?}");
        assert!((turned(-1.0).yaw - s.yaw - expected).abs() < 1e-6);
        // A drag to the right turns the same way as the right arrow.
        let dragged = fly_step(
            s,
            FlyInput {
                look_delta: Vec2::new(100.0, 0.0),
                ..input(Vec3::ZERO, 0.5)
            },
            flat(0.0),
        );
        assert!(dragged.yaw < s.yaw && right.yaw < s.yaw);
        assert_eq!(right.pos_m, s.pos_m, "turning alone does not move");
    }

    #[test]
    fn start_is_above_the_centre_looking_north_and_down() {
        let s = FlyState::default();
        let t = s.transform();
        let forward = t.forward().as_vec3();
        assert!(forward.z < 0.0 && forward.x.abs() < 1e-6, "{forward}");
        let down = (-forward.y).asin().to_degrees();
        assert!((down - START_PITCH_DEG).abs() < 1e-3, "{down}");
        // The same pose as Task 7's debug camera.
        let debug = Transform::from_xyz(0.0, CAMERA_START_ALTITUDE_M, 0.0)
            .with_rotation(Quat::from_rotation_x(-START_PITCH_DEG.to_radians()));
        assert!(t.rotation.abs_diff_eq(debug.rotation, 1e-6));
        assert_eq!(t.translation, debug.translation);
    }

    #[test]
    fn critically_damped_smoothing_settles_without_overshoot() {
        let target = DVec3::new(100.0, -40.0, 7.0);
        let (mut x, mut v) = (DVec3::ZERO, DVec3::ZERO);
        let dt = 1.0 / 120.0;
        let mut t = 0.0;
        while t < CHASE_SMOOTHING_S - 1e-9 {
            (x, v) = critically_damped(x, v, target, dt, CHASE_SMOOTHING_S);
            t += dt;
            // Never past the target on any axis.
            for i in 0..3 {
                assert!(
                    x[i].abs() <= target[i].abs() + 1e-9,
                    "{x} overshot {target}"
                );
            }
        }
        // After one time constant, (1 + 1) e^(−1) of the gap remains.
        let left = (target - x).length() / target.length();
        assert!((left - 2.0 / std::f64::consts::E).abs() < 1e-6, "{left}");
        // Exact for a fixed target: one long step equals many short ones.
        let (one, _) = critically_damped(DVec3::ZERO, DVec3::ZERO, target, t, CHASE_SMOOTHING_S);
        assert!((one - x).length() < 1e-9, "{one} vs {x}");
        for _ in 0..600 {
            (x, v) = critically_damped(x, v, target, dt, CHASE_SMOOTHING_S);
        }
        assert!((x - target).length() < 1e-6 && v.length() < 1e-6);
        // A zero step changes nothing.
        assert_eq!(critically_damped(x, v, DVec3::ONE, 0.0, 0.2), (x, v));
    }

    /// The chase camera in a headless app: the real terrain scene (its `RegionCamera`) over a
    /// fake grid, the fly camera's systems and a fixed 60 Hz step.
    mod chase {
        use std::sync::Arc;

        use bevy::asset::AssetPlugin;
        use bevy::render::storage::ShaderBuffer;
        use bevy::time::TimeUpdateStrategy;
        use timefly_core::deep_time::YearsBp;
        use timefly_core::flight::altitudes::{
            CHASE_DISTANCE_PER_AGL, CHASE_ELEVATION_DEG, CHASE_MIN_DISTANCE_M,
        };
        use timefly_core::flight::chase::fly_scale;
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::worldgen::frame::RegionFrame;
        use timefly_core::worldgen::generate::{Field, RegionSpec};
        use timefly_core::worldgen::{APRON_SIZE_M, REGION_SIZE_M};

        use super::super::*;
        use crate::creature::FlyPose;
        use crate::terrain::add_terrain_systems;
        use crate::terrain::material::TerrainMaterial;
        use crate::terrain::view::{REGION_FOV_DEG, RegionCamera};
        use crate::ui::altitude::{Altitude, FlyAltitude};
        use timefly_core::terrain::{blended_height_m, blended_surface_m, blended_water};

        const STEP: std::time::Duration = std::time::Duration::from_micros(16_667);

        fn field(res: u32, size_m: f64, height: impl Fn(f64, f64) -> f32) -> Field {
            let spacing = size_m / f64::from(res - 1);
            let mut elevation_m = Vec::new();
            for row in 0..res {
                for col in 0..res {
                    let x = -size_m / 2.0 + f64::from(col) * spacing;
                    let z = -size_m / 2.0 + f64::from(row) * spacing;
                    elevation_m.push(height(x, z));
                }
            }
            Field::dry(
                res,
                size_m,
                elevation_m,
                vec![[0, 0, 0, 0]; (res * res) as usize],
            )
        }

        /// A grid with heights `height(x, z)`. The apron is fine enough (9.4 km) that the blend
        /// toward it starts 112 km out, beyond anywhere these tests fly.
        fn grid(height: impl Fn(f64, f64) -> f32 + Copy) -> Arc<RegionGrid> {
            let center = geo_to_render(latlon_to_geo(46.5, 10.0));
            Arc::new(RegionGrid {
                spec: RegionSpec {
                    inner_res: 257,
                    apron_res: 257,
                    ..RegionSpec::new(center, YearsBp(0.0), 1)
                },
                inner: field(257, REGION_SIZE_M, height),
                apron: field(257, APRON_SIZE_M, height),
                boulders: Vec::new(),
            })
        }

        #[test]
        fn dry_flight_floor_follows_negative_detail_relief() {
            let mut grid = grid(|_, _| 100.0);
            Arc::get_mut(&mut grid)
                .unwrap()
                .inner
                .ecology_mut()
                .fill([0, 0, 255, 255]);
            let settings = LodSettings::region();
            let (x, ground) = (0..256)
                .map(|i| {
                    let x = f64::from(i);
                    (
                        x,
                        timefly_core::terrain::drawn_ground_m(&grid, &settings, x, 0.0, 0),
                    )
                })
                .find(|(_, h)| *h < 99.95)
                .unwrap();
            assert_eq!(
                flight_surface_m(&grid, &settings, x, 0.0),
                f64::from(ground)
            );
        }

        fn app(grid: &Arc<RegionGrid>, fly: FlyState) -> App {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Image>()
                .init_asset::<Mesh>()
                .init_asset::<ShaderBuffer>()
                .init_asset::<TerrainMaterial>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(STEP));
            add_terrain_systems(&mut app);
            app.add_plugins(FlyCameraPlugin)
                .insert_resource(ActiveRegion {
                    grid: grid.clone(),
                    frame: RegionFrame {
                        center: grid.spec.center,
                    },
                })
                .insert_resource(fly);
            app
        }

        /// The region camera's transform as drawn: in render space.
        fn render_camera(app: &mut App) -> Transform {
            let world = app.world_mut();
            *world
                .query_filtered::<&Transform, With<RegionCamera>>()
                .single(world)
                .expect("one region camera")
        }

        /// The region camera's transform with its translation in region-local metres.
        fn camera(app: &mut App) -> Transform {
            let render = render_camera(app);
            let origin = *app.world().resource::<crate::render_origin::RenderOrigin>();
            render.with_translation(origin.to_local(render.translation).as_vec3())
        }

        fn ground(grid: &RegionGrid, p: Vec3) -> f32 {
            blended_surface_m(grid, f64::from(p.x), f64::from(p.z))
        }

        /// The angle (degrees) by which `p` sits below the camera's view centre, and its
        /// sideways offset (as a sine) from the view's vertical plane.
        fn seen(cam: &Transform, p: Vec3) -> (f32, f32) {
            let to = (p - cam.translation).normalize();
            let forward = cam.forward().as_vec3();
            let below = -(to.dot(cam.up().as_vec3()))
                .atan2(to.dot(forward))
                .to_degrees();
            (below, to.dot(cam.right().as_vec3()))
        }

        /// The region app flying (navigation hands the fly the controls), with the HUD column
        /// and the speed meter.
        use crate::flight_input::FlightAxes;

        fn hud_app(grid: &Arc<RegionGrid>, fly: FlyState) -> App {
            use crate::region::navigate::NavPhase;

            let mut app = app(grid, fly);
            crate::ui::throttle::test_hud::add_hud(&mut app);
            app.init_resource::<Navigation>();
            app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
            app
        }

        /// Writes `axes` into the flight intent each frame after the devices are gathered, as
        /// the benches do, and sets `throttles` there too (so the throttles' own limits cannot
        /// stop them before the HUD reads them).
        fn script(app: &mut App, axes: FlightAxes, throttles: Option<(f32, f32)>) {
            use crate::flight_input::{FlightInputSystems, Throttles};

            app.add_systems(
                Update,
                (move |mut intent: ResMut<FlightIntent>, mut t: ResMut<Throttles>| {
                    intent.movement = axes;
                    if let Some((cruise, climb)) = throttles {
                        t.set(cruise, climb);
                    }
                })
                .after(FlightInputSystems::Gather)
                .before(FlySystems::Step),
            );
        }

        fn measured(app: &App) -> crate::ui::measured_speed::MeasuredSpeeds {
            *app.world()
                .resource::<crate::ui::measured_speed::MeasuredSpeeds>()
        }

        /// The anti-goal: a fly resting on the floor with the descent still set (throttle and
        /// intent) reads `Climb stopped`, after reading its descent on the way down.
        #[test]
        fn a_descent_held_on_the_floor_reads_stopped() {
            use crate::ui::throttle::{ThrottleKind, test_hud::hud_line};

            let grid = grid(|_, _| 0.0);
            let mut start = FlyState::start(&grid);
            start.pos_m.y = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + 30.0;
            let mut app = hud_app(&grid, start);
            let descend = FlightAxes {
                move_local: Vec3::new(0.0, -1.0, 0.0),
                ..default()
            };
            script(&mut app, descend, Some((0.0, -1.0)));
            // The descent slows with height (2 m/s at the least): down in about 4 s, then rest.
            let mut descending = false;
            for _ in 0..360 {
                app.update();
                descending |= measured(&app).climb_mps < -1.0;
            }
            let rested = app.world().resource::<FlyState>().pos_m;
            app.update();
            assert_eq!(
                app.world().resource::<FlyState>().pos_m,
                rested,
                "on the floor"
            );
            assert_eq!(
                app.world()
                    .resource::<crate::flight_input::Throttles>()
                    .climb(),
                -1.0
            );
            assert_eq!(hud_line(&mut app, ThrottleKind::Climb), "Climb stopped");
            assert_eq!(hud_line(&mut app, ThrottleKind::Cruise), "Cruise stopped");
            assert!(descending, "the descent read on the way down");
        }

        /// A bench's script writes the flight intent directly, never the throttles: the HUD
        /// shows the speed it flies.
        #[test]
        fn a_bench_driven_move_shows_its_speed() {
            use crate::ui::throttle::{ThrottleKind, test_hud::hud_line};

            let grid = grid(|_, _| 0.0);
            let mut start = FlyState::start(&grid);
            start.pos_m.y = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + 100.0;
            let mut app = hud_app(&grid, start);
            let forward = FlightAxes {
                move_local: Vec3::new(0.0, 0.0, -1.0),
                ..default()
            };
            script(&mut app, forward, None);
            for _ in 0..120 {
                app.update();
            }
            let from = app.world().resource::<FlyState>().pos_m;
            for _ in 0..60 {
                app.update();
            }
            let to = app.world().resource::<FlyState>().pos_m;
            let true_mps = (to - from).length() / (60.0 * STEP.as_secs_f64());
            let got = measured(&app);
            assert!(true_mps > 10.0, "{true_mps}");
            assert!(
                (got.cruise_mps - true_mps).abs() <= 0.01 * true_mps,
                "{got:?} vs {true_mps}"
            );
            assert_ne!(hud_line(&mut app, ThrottleKind::Cruise), "Cruise stopped");
            assert_eq!(hud_line(&mut app, ThrottleKind::Climb), "Climb stopped");
        }

        /// Scrolling down climbs, with every throttle stopped: the HUD shows the climb.
        #[test]
        fn a_scroll_climb_shows_its_speed() {
            use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};

            use crate::ui::throttle::{ThrottleKind, test_hud::hud_line};

            let grid = grid(|_, _| 0.0);
            let mut start = FlyState::start(&grid);
            start.pos_m.y = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0) + 100.0;
            let mut app = hud_app(&grid, start);
            // Without the input plugin the accumulated scroll stays as set: a line down every
            // twelfth frame, five a second, a climb at 0.625 of the keys' full climb.
            app.insert_resource(AccumulatedMouseScroll {
                unit: MouseScrollUnit::Line,
                delta: Vec2::new(0.0, -1.0 / 12.0),
            });
            let mut last = app.world().resource::<FlyState>().pos_m.y;
            let mut true_mps = 0.0;
            for _ in 0..60 {
                app.update();
                let y = app.world().resource::<FlyState>().pos_m.y;
                true_mps = (y - last) / STEP.as_secs_f64();
                last = y;
            }
            let got = measured(&app);
            assert_eq!(
                app.world()
                    .resource::<crate::flight_input::Throttles>()
                    .climb(),
                0.0
            );
            assert!(true_mps > 1.0, "{true_mps}");
            // The climb speeds up with height (50 % a second); the smoothing trails it by
            // about 1 / (1 + 0.5 × 0.3).
            assert!(
                got.climb_mps > 0.8 * true_mps && got.climb_mps <= true_mps,
                "{got:?} vs {true_mps}"
            );
            assert_ne!(hud_line(&mut app, ThrottleKind::Climb), "Climb stopped");
        }

        #[test]
        fn flight_input_touch_moves_the_region_fly() {
            use bevy::input::touch::TouchPhase::{Ended, Moved, Started};

            use crate::flight_input::tests::{send, spawn_touch_window};
            use crate::region::navigate::NavPhase;

            let grid = grid(|_, _| 0.0);
            let start = FlyState::start(&grid);
            let mut app = app(&grid, start);
            app.init_resource::<Navigation>();
            app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
            let window = spawn_touch_window(&mut app);
            app.update();
            let a = Vec2::new(120.0, 300.0);
            let b = Vec2::new(280.0, 300.0);

            send(&mut app, window, &[(0, Started, a), (1, Started, b)]);
            let pan = Vec2::new(40.0, -80.0);
            send(
                &mut app,
                window,
                &[(0, Moved, a + pan), (1, Moved, b + pan)],
            );
            let fly = *app.world().resource::<FlyState>();
            assert!(fly.pos_m.x > start.pos_m.x);
            assert!(fly.pos_m.y > start.pos_m.y);
            assert_eq!(fly.pos_m.z, start.pos_m.z);

            send(
                &mut app,
                window,
                &[(0, Ended, a + pan), (1, Ended, b + pan)],
            );
            let drag = Vec2::new(60.0, 30.0);
            send(&mut app, window, &[(2, Started, a), (2, Moved, a + drag)]);
            let turned = *app.world().resource::<FlyState>();
            assert!(turned.yaw < fly.yaw);
            assert!(turned.pitch < fly.pitch);
            assert_eq!(turned.pos_m, fly.pos_m);
        }

        #[test]
        fn flight_input_double_tap_turns_and_flies_to_region_terrain() {
            use bevy::input::touch::TouchPhase::{Ended, Started};

            use crate::flight_input::tests::{SIZE, prepare_camera, send, spawn_touch_window};
            use crate::region::navigate::NavPhase;

            let grid = grid(|_, _| 500.0);
            let start = FlyState::start(&grid);
            let mut app = app(&grid, start);
            app.init_resource::<Navigation>();
            app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Flying;
            let window = spawn_touch_window(&mut app);
            app.update();

            let target = Vec3::new(4_000.0, 500.0, -6_000.0);
            let pose = Transform::from_xyz(0.0, 10_000.0, 1_000.0).looking_at(target, Vec3::Y);
            let world = app.world_mut();
            let (mut camera, projection, mut transform) = world
                .query_filtered::<(&mut Camera, &Projection, &mut GlobalTransform), With<RegionCamera>>()
                .single_mut(world)
                .unwrap();
            prepare_camera(&mut camera, projection);
            *transform = GlobalTransform::from(pose);

            let center = SIZE.as_vec2() * 0.5;
            for id in [0, 1] {
                send(
                    &mut app,
                    window,
                    &[(id, Started, center), (id, Ended, center)],
                );
            }
            let turning = *app.world().resource::<FlyState>();
            assert!(turning.yaw < 0.0);
            assert_eq!(turning.pos_m, start.pos_m);
            for _ in 0..50 {
                app.update();
            }
            let arrived = *app.world().resource::<FlyState>();
            assert!((arrived.pos_m.xz() - target.xz().as_dvec2()).length() <= 2.0);
            assert_eq!(arrived.pos_m.y, start.pos_m.y);
            app.update();
            assert_eq!(*app.world().resource::<FlyState>(), arrived);
        }

        #[test]
        fn the_region_camera_chases_the_fly() {
            let grid = grid(|_, _| 500.0);
            let agl = 4_000.0;
            let fly = FlyState {
                pos_m: DVec3::new(1_000.0, 500.0 + agl, -2_000.0),
                yaw: 0.3,
                pitch: -START_PITCH_DEG.to_radians(),
                ..Default::default()
            };
            let mut app = app(&grid, fly);
            for _ in 0..10 {
                app.update();
            }
            let cam = camera(&mut app);
            let heading = Quat::from_rotation_y(fly.yaw) * Vec3::NEG_Z;
            let to_fly = fly.pos_m.as_vec3() - cam.translation;
            // Behind (along the heading), above, and at the chase distance.
            assert!(to_fly.dot(heading) > 0.0, "{cam:?} is not behind {fly:?}");
            assert!(
                cam.translation.y > fly.pos_m.y as f32,
                "{cam:?} is not above"
            );
            let d = to_fly.length();
            let want = (CHASE_DISTANCE_PER_AGL * agl) as f32;
            assert!((d - want).abs() < 1e-3 * want, "distance {d} vs {want}");
            let rise = (-to_fly.y).atan2(to_fly.dot(heading)).to_degrees();
            assert!((rise - CHASE_ELEVATION_DEG as f32).abs() < 0.05, "{rise}");
            // No roll, and the fly is in view: on the view's vertical centre line, below the
            // centre by the elevation less the look-down pitch.
            assert!(cam.right().y.abs() < 1e-5, "the camera rolled: {cam:?}");
            let (below, side) = seen(&cam, fly.pos_m.as_vec3());
            let look = chase_look_pitch_deg(fly.pitch) as f32;
            assert!(side.abs() < 1e-4, "{side}");
            assert!(
                (below - (CHASE_ELEVATION_DEG as f32 - look)).abs() < 0.05,
                "{below}"
            );
            assert!(below.abs() < REGION_FOV_DEG / 2.0, "out of view: {below}");
            // At a 25° drag down from level (look = elevation) the camera looks straight at
            // the fly.
            app.world_mut().resource_mut::<FlyState>().pitch = (-25f32).to_radians();
            for _ in 0..180 {
                app.update();
            }
            let (below, side) = seen(&camera(&mut app), fly.pos_m.as_vec3());
            assert!(below.abs() < 0.05 && side.abs() < 1e-4, "{below} {side}");
            // The fly is drawn where it is, at the scale that holds its size on screen.
            let cam = camera(&mut app);
            let pose = *app.world().resource::<FlyPose>();
            let scale = fly_scale(
                (fly.pos_m - cam.translation.as_dvec3()).length(),
                f64::from(REGION_FOV_DEG.to_radians()),
            ) as f32;
            assert!(
                (pose.scale - scale).abs() < 1e-3 * scale,
                "{pose:?} vs {scale}"
            );
            let bob = crate::creature::HOVER_AMPLITUDE * scale;
            assert!(
                (pose.translation - fly.pos_m.as_vec3()).length() <= bob + 1e-2,
                "{pose:?}"
            );
            let heading_of = |q: Quat| q * Vec3::NEG_Z;
            assert!(
                heading_of(pose.rotation).abs_diff_eq(heading, 1e-4),
                "{pose:?}"
            );
            // The overlay reads the fly's altitude.
            assert_eq!(
                app.world().resource::<FlyAltitude>().0,
                Some(Altitude::Metres(fly.pos_m.y as f32))
            );
        }

        /// A scripted 150 km flight from one corner of the field toward the other: every frame
        /// the camera's render translation stays within the recentre distance of the origin on
        /// both axes, while its region-local position follows the fly.
        #[test]
        fn render_space_keeps_the_camera_near_zero() {
            use crate::render_origin::{RENDER_ORIGIN_RECENTRE_M, RenderOrigin};
            let grid = grid(|_, _| 0.0);
            let heading = DVec3::new(1.0, 0.0, -1.0).normalize();
            let mut state = FlyState {
                pos_m: DVec3::new(-74_000.0, 2_000.0, 74_000.0),
                // North-east, along `heading`.
                yaw: -std::f32::consts::FRAC_PI_4,
                pitch: -START_PITCH_DEG.to_radians(),
                ..Default::default()
            };
            let mut app = app(&grid, state);
            app.update();
            let frames = 1_500;
            let mut recentres = 0;
            let mut last = *app.world().resource::<RenderOrigin>();
            for frame in 0..frames {
                state.pos_m += heading * (150_000.0 / f64::from(frames));
                app.world_mut().insert_resource(state);
                app.update();
                let render = render_camera(&mut app).translation;
                let reach = render.x.abs().max(render.z.abs());
                assert!(
                    f64::from(reach) <= RENDER_ORIGIN_RECENTRE_M + 1.0,
                    "frame {frame}: the camera is {render} from the origin"
                );
                let origin = *app.world().resource::<RenderOrigin>();
                recentres += usize::from(origin != last);
                last = origin;
                let behind = (origin.to_local(render) - state.pos_m).xz().length();
                assert!(
                    behind < 2_000.0,
                    "frame {frame}: the camera is {behind} m away"
                );
            }
            assert!(recentres >= 10, "only {recentres} recentres over 150 km");
        }

        /// The bearing (radians, as `yaw`) of the camera from the fly: `rot_y(yaw) · +z` is behind.
        fn bearing(cam: &Transform, fly: Vec3) -> f32 {
            let o = cam.translation - fly;
            o.x.atan2(o.z)
        }

        #[test]
        fn the_chase_camera_follows_moves_rigidly_and_turns_smoothly() {
            let grid = grid(|_, _| 0.0);
            let fly = FlyState {
                pos_m: DVec3::new(0.0, 2_000.0, 0.0),
                yaw: 0.0,
                pitch: -START_PITCH_DEG.to_radians(),
                ..Default::default()
            };
            let mut app = app(&grid, fly);
            for _ in 0..10 {
                app.update();
            }
            let offset = camera(&mut app).translation - fly.pos_m.as_vec3();
            // A move is followed in the same frame: the camera keeps its place behind the fly.
            app.world_mut().resource_mut::<FlyState>().pos_m.z -= 100.0;
            app.update();
            let moved = *app.world().resource::<FlyState>();
            let now = camera(&mut app).translation - moved.pos_m.as_vec3();
            assert!((now - offset).length() < 1e-2, "{now} vs {offset}");
            // A turn glides: the camera swings round behind the fly over a few frames, never
            // past the new heading.
            app.world_mut().resource_mut::<FlyState>().yaw = 0.5;
            app.update();
            let first = bearing(&camera(&mut app), moved.pos_m.as_vec3());
            assert!(first > 0.0 && first < 0.25, "{first}");
            let mut last = first;
            for _ in 0..150 {
                app.update();
                let b = bearing(&camera(&mut app), moved.pos_m.as_vec3());
                assert!(b >= last - 1e-5 && b <= 0.5 + 1e-4, "{b} after {last}");
                last = b;
            }
            assert!((last - 0.5).abs() < 1e-3, "{last}");
            // A jump of many chase distances (entering a region, a script) is followed at once.
            app.world_mut().resource_mut::<FlyState>().pos_m.x += 50_000.0;
            app.update();
            let fly = *app.world().resource::<FlyState>();
            let cam = camera(&mut app);
            let (below, side) = seen(&cam, fly.pos_m.as_vec3());
            assert!(
                (below - 5.0).abs() < 0.05 && side.abs() < 1e-3,
                "{below} {side}"
            );
        }

        #[test]
        fn the_fly_stays_in_frame_in_sustained_flight() {
            // Steady level flight north for 2 s, plain and boosted, at the steepest, start and
            // shallowest view pitches: the fly never leaves the frame, and at the start pitch it
            // holds its place a little below the centre.
            let grid = grid(|_, _| 0.0);
            let agl = 2_000.0;
            let dt = STEP.as_secs_f32();
            for pitch_deg in [MIN_PITCH_DEG, -START_PITCH_DEG, MAX_PITCH_DEG] {
                for multiple in [1.0, 4.0] {
                    let mut state = FlyState {
                        pos_m: DVec3::new(0.0, agl, 60_000.0),
                        yaw: 0.0,
                        pitch: pitch_deg.to_radians(),
                        ..Default::default()
                    };
                    let mut app = app(&grid, state);
                    for _ in 0..5 {
                        app.update();
                    }
                    let speed = fly_speed(agl as f32) * multiple;
                    let at_rest =
                        CHASE_ELEVATION_DEG as f32 - chase_look_pitch_deg(state.pitch) as f32;
                    for frame in 0..120 {
                        state.pos_m.z -= f64::from(speed * dt);
                        app.world_mut().insert_resource(state);
                        app.update();
                        let (below, side) = seen(&camera(&mut app), state.pos_m.as_vec3());
                        let what = format!("pitch {pitch_deg}, cruise {multiple}, frame {frame}");
                        assert!(
                            below.abs() <= REGION_FOV_DEG / 2.0 - 4.0,
                            "{what}: {below}° from the centre"
                        );
                        assert!(side.abs() < 1e-3, "{what}: {side}");
                        // The view holds the fly where it sits at rest.
                        assert!(
                            (below - at_rest).abs() < 0.1,
                            "{what}: {below} vs {at_rest}"
                        );
                        if pitch_deg == -START_PITCH_DEG {
                            assert!(below > 4.0, "{what}: {below}");
                        }
                    }
                }
            }
        }

        #[test]
        fn the_fly_never_hides_behind_a_ridge() {
            // Flat ground north of z = 2 km, then a 76° slope climbing to 40 km behind the fly.
            let slope = |_: f64, z: f64| ((z - 2_000.0) * 4.0).clamp(0.0, 40_000.0) as f32;
            let grid = grid(slope);
            let fly = FlyState {
                pos_m: DVec3::new(0.0, 20_000.0, 0.0),
                yaw: 0.0,
                pitch: -START_PITCH_DEG.to_radians(),
                ..Default::default()
            };
            let mut app = app(&grid, fly);
            // Unlifted, the eye would be inside the slope.
            let unlifted = CHASE_DISTANCE_PER_AGL as f32 * 20_000.0;
            let elev = (CHASE_ELEVATION_DEG as f32).to_radians();
            let behind = Vec3::new(0.0, 20_000.0 + unlifted * elev.sin(), unlifted * elev.cos());
            assert!(
                behind.y < ground(&grid, behind),
                "the test needs a buried eye"
            );
            // Hover, then fly south toward the slope and turn about, checking every frame.
            let mut state = fly;
            for frame in 0..240 {
                if frame >= 30 {
                    state.pos_m.z += 15.0;
                    state.yaw += 0.01;
                }
                app.world_mut().insert_resource(state);
                app.update();
                let cam = camera(&mut app).translation;
                let floor = ground(&grid, cam) + CHASE_CLEARANCE_M as f32;
                assert!(cam.y >= floor - 1e-2, "frame {frame}: {cam} under {floor}");
                // Still a chase camera: back from the fly and above it.
                let back = cam - state.pos_m.as_vec3();
                assert!(
                    back.length() >= CHASE_MIN_DISTANCE_M as f32 && back.y > 0.0,
                    "frame {frame}: {cam} is not chasing {:?}",
                    state.pos_m
                );
                // Nothing between the camera and the fly.
                for k in 1..64 {
                    let p = cam.lerp(state.pos_m.as_vec3(), k as f32 / 64.0);
                    assert!(
                        p.y > ground(&grid, p),
                        "frame {frame}: the slope hides the fly"
                    );
                }
            }
        }

        /// [`grid`] with water standing at `level(x, z)` where it is `Some` (a lake or a river
        /// surface), dry elsewhere.
        fn wet_grid(
            height: impl Fn(f64, f64) -> f32 + Copy,
            level: impl Fn(f64, f64) -> Option<f32> + Copy,
        ) -> Arc<RegionGrid> {
            let mut grid = (*grid(height)).clone();
            for f in [&mut grid.inner, &mut grid.apron] {
                for row in 0..f.res() {
                    for col in 0..f.res() {
                        let (x, z) = f.local_of(row, col);
                        if let Some(w) = level(x, z) {
                            let i = (row * f.res() + col) as usize;
                            f.water_level_m_mut()[i] = w;
                        }
                    }
                }
            }
            Arc::new(grid)
        }

        /// The fly in flight (the navigation's `Flying`), with the throttles at `cruise` and
        /// `climb`.
        fn flying(app: &mut App, cruise: f32, climb: f32) {
            let mut throttles = crate::flight_input::Throttles::default();
            throttles.set(cruise, climb);
            app.insert_resource(throttles).insert_resource(Navigation {
                phase: crate::region::navigate::NavPhase::Flying,
                ..default()
            });
        }

        /// Descends at full cruise and full descent (so it also crosses the water) until the
        /// height stops changing; returns every frame's fly and camera positions.
        fn descend(app: &mut App) -> Vec<(Vec3, Vec3)> {
            flying(app, CRUISE_RANGE.1, CLIMB_RANGE.0);
            let mut frames = Vec::new();
            for _ in 0..3_000 {
                app.update();
                let p = app.world().resource::<FlyState>().pos_m;
                frames.push((p.as_vec3(), camera(app).translation));
                let n = frames.len();
                if n > 60 && frames[n - 60].0.y == p.y as f32 {
                    break;
                }
            }
            frames
        }

        /// Review Focus 4: over Titicaca (a 3,812 m lake on a 3,700 m bed) the fly keeps its
        /// clearance over the water, not over the lake bed.
        #[test]
        fn the_fly_stays_above_a_lake_surface() {
            const LAKE_M: f32 = 3_812.0;
            let grid = wet_grid(|_, _| 3_700.0, |_, _| Some(LAKE_M));
            let floor = LAKE_M + FLY_CLEARANCE_M;
            // The hazard: the water really stands over the ground, higher than the clearance
            // over the ground alone would keep the fly.
            for (x, z) in [(0.0, 0.0), (5_000.0, -60_000.0), (-149_000.0, 149_000.0)] {
                let h = blended_height_m(&grid, x, z);
                assert_eq!(h, 3_700.0);
                assert_eq!(blended_surface_m(&grid, x, z), LAKE_M);
                assert!(h + FLY_CLEARANCE_M < floor - 100.0);
            }
            let start = FlyState {
                pos_m: DVec3::new(0.0, f64::from(LAKE_M + 2_000.0), 0.0),
                yaw: 0.0,
                pitch: -START_PITCH_DEG.to_radians(),
                ..Default::default()
            };
            let mut app = app(&grid, start);
            let frames = descend(&mut app);
            for (i, (fly, eye)) in frames.iter().enumerate() {
                assert!(
                    fly.y >= floor,
                    "frame {i}: the fly at {fly} is under {floor}"
                );
                let eye_floor = LAKE_M + CHASE_CLEARANCE_M as f32;
                assert!(
                    eye.y >= eye_floor - 1e-2,
                    "frame {i}: the camera at {eye} is under {eye_floor}"
                );
            }
            let (last, _) = *frames.last().unwrap();
            assert_eq!(last.y, floor, "the fly settles at the lake's clearance");
            assert!(last.z < -1_000.0, "the fly crossed the lake: {last}");
        }

        /// Review Focus 4: a dry basin below sea level (no sea in it) is ground the fly may
        /// descend into, down to its clearance over the basin's floor.
        #[test]
        fn the_fly_descends_into_a_dry_basin_below_sea_level() {
            const BASIN_M: f32 = -300.0;
            let grid = grid(|_, _| BASIN_M);
            // The hazard: the basin is below the sea, and no water stands in it.
            assert_eq!(blended_height_m(&grid, 0.0, 0.0), BASIN_M);
            assert_eq!(blended_surface_m(&grid, 0.0, 0.0), BASIN_M);
            assert!(blended_water(&grid, 0.0, 0.0).thickness_m < 0.0);
            let start = FlyState::start(&grid);
            assert_eq!(start.pos_m.y, f64::from(BASIN_M + CAMERA_START_ALTITUDE_M));
            let mut app = app(&grid, start);
            let frames = descend(&mut app);
            let floor = BASIN_M + FLY_CLEARANCE_M;
            for (i, (fly, eye)) in frames.iter().enumerate() {
                assert!(
                    fly.y >= floor,
                    "frame {i}: the fly at {fly} is under {floor}"
                );
                let eye_floor = BASIN_M + CHASE_CLEARANCE_M as f32;
                assert!(eye.y >= eye_floor - 1e-2, "frame {i}: the camera at {eye}");
            }
            let (last, _) = *frames.last().unwrap();
            assert_eq!(
                last.y, floor,
                "the fly settles at the basin's clearance, below the sea"
            );
            assert!(last.y < 0.0);
        }

        /// The fly 2 m over flat ground at sea level, facing north.
        fn skimming() -> FlyState {
            FlyState {
                pos_m: DVec3::new(0.0, 2.0, 0.0),
                yaw: 0.0,
                pitch: -START_PITCH_DEG.to_radians(),
                ..default()
            }
        }

        /// Design "Limits": the descent throttle stops at the floor, so the HUD never shows a
        /// descent that is not happening.
        #[test]
        fn the_descent_throttle_zeroes_at_the_floor() {
            let grid = grid(|_, _| 0.0);
            let start = FlyState {
                pos_m: DVec3::new(0.0, 3.0, 0.0),
                ..skimming()
            };
            let mut app = app(&grid, start);
            flying(&mut app, 0.0, -1.0);
            let floor = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0)
                + f64::from(FLY_CLEARANCE_M);
            let climb = |app: &App| {
                app.world()
                    .resource::<crate::flight_input::Throttles>()
                    .climb()
            };
            let height = |app: &App| app.world().resource::<FlyState>().pos_m.y;
            app.update();
            // The hazard: the throttle descends from above the floor.
            assert_eq!(climb(&app), -1.0);
            assert!(height(&app) > floor + 1.0, "{} over {floor}", height(&app));
            let seconds = 2.0 / STEP.as_secs_f64();
            let mut zeroed = None;
            for frame in 0..seconds.ceil() as usize {
                app.update();
                if climb(&app) == 0.0 {
                    zeroed = Some(frame);
                    break;
                }
                assert_eq!(climb(&app), -1.0, "frame {frame}");
            }
            assert!(
                zeroed.is_some(),
                "still {} at {}",
                climb(&app),
                height(&app)
            );
            assert!(
                (height(&app) - floor).abs() < 1e-3,
                "{} vs {floor}",
                height(&app)
            );
        }

        /// Final review: a descent that ends resting on a boulder's crown, or that has slid off a
        /// trunk's top, is on a floor too, so the HUD does not keep showing a climb rate of -1
        /// that is not happening.
        #[test]
        fn the_descent_throttle_zeroes_on_a_boulder_or_trunk() {
            let boulder = Obstacle::Sphere {
                centre_m: DVec3::new(0.0, 1.0, 0.0),
                radius_m: 1.0,
            };
            let trunk = Obstacle::Capsule {
                base_m: DVec3::ZERO,
                height_m: 4.0,
                radius_m: 0.25,
            };
            let grid = grid(|_, _| 0.0);
            let floor = f64::from(FLY_CLEARANCE_M);
            for (o, x, rests) in [(boulder, 0.0, true), (trunk, 0.05, false)] {
                let start = FlyState {
                    pos_m: DVec3::new(x, 8.0, 0.0),
                    ..skimming()
                };
                let mut app = app(&grid, start);
                app.insert_resource(crate::plants::obstacles::NearObstacles(vec![o]));
                flying(&mut app, 0.0, -1.0);
                for _ in 0..600 {
                    app.update();
                }
                let climb = app
                    .world()
                    .resource::<crate::flight_input::Throttles>()
                    .climb();
                let y = app.world().resource::<FlyState>().pos_m.y;
                if rests {
                    // The hazard: it rests on the crown, well above the ground's floor.
                    assert!(y > floor + 1.0, "{o:?}: {y} over {floor}");
                }
                assert_eq!(climb, 0.0, "{o:?}: still {climb} at {y}");
            }
        }

        /// One frame with `lines` of wheel motion (positive scrolls up), then none.
        fn scroll_lines_once(app: &mut App, lines: f32) {
            use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
            let mut scroll = app
                .world_mut()
                .get_resource_or_insert_with(AccumulatedMouseScroll::default);
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, lines);
            app.update();
            app.world_mut()
                .resource_mut::<AccumulatedMouseScroll>()
                .delta = Vec2::ZERO;
        }

        fn fly_height(app: &App) -> f64 {
            app.world().resource::<FlyState>().pos_m.y
        }

        /// Review-round owner decision 2026-11-30: the wheel climbs in a region too, a line
        /// being `SCROLL_CLIMB_S_PER_LINE` seconds of a 1x climb at the fly's speed.
        #[test]
        fn scrolling_down_climbs_in_a_region() {
            let grid = grid(|_, _| 0.0);
            let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
            let start = FlyState {
                pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
                ..skimming()
            };
            let mut app = app(&grid, start);
            flying(&mut app, 0.0, 0.0);
            app.update();
            let before = fly_height(&app);
            let agl = (before - ground) as f32;
            scroll_lines_once(&mut app, -1.0);
            for _ in 0..240 {
                app.update();
            }
            let rise = fly_height(&app) - before;
            let line = crate::flight_input::SCROLL_CLIMB_S_PER_LINE * f64::from(fly_speed(agl));
            assert!(
                (rise - line).abs() < 0.05 * line,
                "rose {rise} m, a line is {line} m"
            );
            let climb = app
                .world()
                .resource::<crate::flight_input::Throttles>()
                .climb();
            assert_eq!(climb, 0.0);
        }

        #[test]
        fn scrolling_up_descends_in_a_region_and_stops_at_the_floor() {
            let grid = grid(|_, _| 0.0);
            let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
            let floor = ground + f64::from(FLY_CLEARANCE_M);
            let start = FlyState {
                pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
                ..skimming()
            };
            let mut app = app(&grid, start);
            flying(&mut app, 0.0, 0.0);
            app.update();
            let before = fly_height(&app);
            scroll_lines_once(&mut app, 1.0);
            for _ in 0..240 {
                app.update();
            }
            let fell = before - fly_height(&app);
            assert!(fell > 5.0, "fell {fell} m");
            // Plenty more lines than the height holds: it rests on the floor, no lower.
            for _ in 0..40 {
                scroll_lines_once(&mut app, 3.0);
                for _ in 0..30 {
                    app.update();
                    assert!(fly_height(&app) >= floor - 1e-6, "{}", fly_height(&app));
                }
            }
            assert!(
                (fly_height(&app) - floor).abs() < 1e-3,
                "{}",
                fly_height(&app)
            );
            let climb = app
                .world()
                .resource::<crate::flight_input::Throttles>()
                .climb();
            assert_eq!(climb, 0.0, "a scroll never sets a throttle");
        }

        #[test]
        fn scrolling_adds_to_the_climb_throttle_without_changing_it() {
            let grid = grid(|_, _| 0.0);
            let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
            let start = FlyState {
                pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
                ..skimming()
            };
            let rise_after = |lines: f32| {
                let mut app = app(&grid, start);
                flying(&mut app, 0.0, 1.0);
                app.update();
                let before = fly_height(&app);
                scroll_lines_once(&mut app, lines);
                let climb = app
                    .world()
                    .resource::<crate::flight_input::Throttles>()
                    .climb();
                assert_eq!(climb, 1.0, "the throttle is untouched");
                fly_height(&app) - before
            };
            let plain = rise_after(0.0);
            let scrolled = rise_after(-1.0);
            assert!(scrolled > plain * 1.5, "{scrolled} m vs {plain} m");
        }

        #[test]
        fn scrolling_over_the_slider_does_not_climb() {
            let grid = grid(|_, _| 0.0);
            let ground = flight_surface_m(&grid, &LodSettings::region(), 0.0, 0.0);
            let start = FlyState {
                pos_m: DVec3::new(0.0, ground + 100.0, 0.0),
                ..skimming()
            };
            let mut app = app(&grid, start);
            flying(&mut app, 0.0, 0.0);
            app.insert_resource(crate::ui::PointerOverUi(true));
            app.update();
            let before = fly_height(&app);
            scroll_lines_once(&mut app, -3.0);
            for _ in 0..120 {
                app.update();
            }
            assert_eq!(fly_height(&app), before);
        }

        fn near_plane(app: &mut App) -> (f32, f32) {
            let world = app.world_mut();
            let projection = world
                .query_filtered::<&Projection, With<RegionCamera>>()
                .single(world)
                .expect("one region camera");
            match projection {
                Projection::Perspective(p) => (p.near, p.near_clip_plane.w),
                other => panic!("{other:?}"),
            }
        }

        #[test]
        fn the_chase_closes_in_and_the_dragonfly_is_true_size_low() {
            use timefly_core::flight::altitudes::FLY_TRUE_LENGTH_M;
            use timefly_core::flight::chase::chase_distance_m;
            let grid = grid(|_, _| 0.0);
            let mut app = app(&grid, skimming());
            for _ in 0..10 {
                app.update();
            }
            let cam = camera(&mut app);
            let d = (cam.translation.as_dvec3() - DVec3::new(0.0, 2.0, 0.0)).length();
            assert!((d - chase_distance_m(2.0)).abs() < 1e-3, "{d}");
            let pose = *app.world().resource::<FlyPose>();
            assert!(
                (f64::from(pose.scale) - FLY_TRUE_LENGTH_M).abs() < 1e-6,
                "{pose:?}"
            );
        }

        #[test]
        fn the_near_plane_follows_the_chase() {
            use crate::terrain::view::REGION_NEAR_M;
            let grid = grid(|_, _| 0.0);
            let mut app = app(&grid, skimming());
            for _ in 0..10 {
                app.update();
            }
            let fly = app.world().resource::<FlyState>().pos_m;
            let d = (camera(&mut app).translation.as_dvec3() - fly).length() as f32;
            let (near, w) = near_plane(&mut app);
            assert!((near - 0.05 * d).abs() < 1e-6, "{near} at {d} m");
            assert!(near < 0.2, "{near}");
            assert_eq!(w, -near, "the clip plane moves with it");
            // High up, M3's near plane.
            app.world_mut().resource_mut::<FlyState>().pos_m.y = 4_000.0;
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(near_plane(&mut app), (REGION_NEAR_M, -REGION_NEAR_M));
            // Never under 2 cm, however close the arm pulls in.
            assert_eq!(region_near_m(0.1), 0.02);
            assert_eq!(region_near_m(1e6), REGION_NEAR_M);
        }

        #[test]
        fn a_low_steady_flight_keeps_the_fly_in_frame() {
            // Level flight north at the 2 m/s floor, 2 m up, for 3 s: the camera keeps its
            // distance behind and the fly its place in the view (the glide is in the fly's
            // frame, so steady motion never lags it).
            let grid = grid(|_, _| 0.0);
            let mut state = skimming();
            let mut app = app(&grid, state);
            for _ in 0..5 {
                app.update();
            }
            let at_rest = CHASE_ELEVATION_DEG as f32 - chase_look_pitch_deg(state.pitch) as f32;
            let want = timefly_core::flight::chase::chase_distance_m(2.0);
            for frame in 0..180 {
                state.pos_m.z -= 2.0 * f64::from(STEP.as_secs_f32());
                app.world_mut().insert_resource(state);
                app.update();
                let cam = camera(&mut app);
                let (below, side) = seen(&cam, state.pos_m.as_vec3());
                assert!((below - at_rest).abs() < 0.1, "frame {frame}: {below}");
                assert!(side.abs() < 1e-3, "frame {frame}: {side}");
                let d = (cam.translation.as_dvec3() - state.pos_m).length();
                assert!((d - want).abs() < 1e-3, "frame {frame}: {d} m behind");
            }
        }

        /// Ruling R11-1: the arm. The fly strafes east at 2 m/s past two trunks: one standing
        /// just behind the camera (beside it, never between), one between the camera and the
        /// fly. The fly→camera line never crosses a trunk, the arm is whole while only the first
        /// is near, and it eases back out no faster than its limit.
        #[test]
        fn the_chase_arm_shortens_only_for_a_trunk_between() {
            use timefly_core::flight::chase::chase_distance_m;
            use timefly_core::flight::obstacles::sweep_share;
            let grid = grid(|_, _| 0.0);
            let mut state = skimming();
            let mut app = app(&grid, state);
            for _ in 0..5 {
                app.update();
            }
            let eye_z = camera(&mut app).translation.z as f64;
            let behind = trunk_at(1.5, eye_z + 0.3, 0.15);
            let between = trunk_at(4.0, eye_z * 0.5, 0.15);
            app.insert_resource(crate::plants::obstacles::NearObstacles(vec![
                behind, between,
            ]));
            let want = chase_distance_m(2.0);
            let mut shares = Vec::new();
            let mut beside = 0;
            let dt = f64::from(STEP.as_secs_f32());
            for frame in 0..360 {
                state.pos_m.x += 2.0 * dt;
                app.world_mut().insert_resource(state);
                app.update();
                let eye = camera(&mut app).translation.as_dvec3();
                let fly = state.pos_m;
                // Nothing between: the line from the fly to the eye (as thick as the arm's
                // sphere, less a hair) touches no trunk.
                let clear = sweep_share(fly, eye, CHASE_ARM_RADIUS_M - 1e-4, &[behind, between]);
                assert_eq!(clear, 1.0, "frame {frame}: a trunk hides the fly");
                let share = (eye - fly).length() / want;
                // The first trunk beside the camera (within 1 m of the eye): the arm is whole.
                let near_behind = (eye.xz() - behind.xz()).length() < 1.0;
                let wanted_clear = {
                    let wanted = fly + DVec3::new(0.0, want * 0.342, want * 0.940);
                    sweep_share(fly, wanted, CHASE_ARM_RADIUS_M, &[between]) == 1.0
                };
                if near_behind && wanted_clear && shares.iter().all(|&s: &f64| s > 0.999) {
                    beside += 1;
                    assert!(
                        (share - 1.0).abs() < 1e-6,
                        "frame {frame}: the arm is {share}"
                    );
                }
                shares.push(share);
            }
            assert!(
                beside > 10,
                "the camera passed the first trunk: {beside} frames"
            );
            let shortest = shares.iter().copied().fold(f64::MAX, f64::min);
            assert!(
                shortest < 0.7,
                "the second trunk shortened the arm: {shortest}"
            );
            assert!(
                shares.last().unwrap() > &0.99,
                "the arm grew back: {shares:?}"
            );
            let fastest = shares
                .windows(2)
                .map(|w| (w[1] - w[0]) / dt)
                .fold(f64::MIN, f64::max);
            assert!(
                fastest <= 1.0 / CHASE_ARM_EASE_S + 1e-6,
                "the arm grew at {fastest} per s"
            );
            assert!(fastest > 0.1, "the arm eased out: {fastest}");
        }

        fn trunk_at(x: f64, z: f64, radius_m: f32) -> Obstacle {
            Obstacle::Capsule {
                base_m: DVec3::new(x, 0.0, z),
                height_m: 15.0,
                radius_m,
            }
        }

        /// The fly bumped into `obstacle` cruising at 1x (stopped at the first bump): the
        /// shell sends one [`FlyBumped`], its surface the obstacle's.
        fn bumps_into(obstacle: Obstacle) -> Vec<FlyBumped> {
            #[derive(Resource, Default)]
            struct Seen(Vec<FlyBumped>);
            fn record(mut seen: ResMut<Seen>, mut bumps: MessageReader<FlyBumped>) {
                seen.0.extend(bumps.read().copied());
            }
            let grid = grid(|_, _| 0.0);
            let mut app = app(&grid, skimming());
            app.init_resource::<Seen>().add_systems(Last, record);
            app.insert_resource(crate::plants::obstacles::NearObstacles(vec![obstacle]));
            flying(&mut app, 1.0, 0.0);
            for _ in 0..150 {
                app.update();
                if !app.world().resource::<Seen>().0.is_empty() {
                    app.world_mut()
                        .resource_mut::<crate::flight_input::Throttles>()
                        .stop();
                }
            }
            app.world().resource::<Seen>().0.clone()
        }

        #[test]
        fn a_bounce_sends_one_bump_event() {
            let wood = bumps_into(trunk_at(0.0, -1.0, 0.2));
            assert_eq!(wood.len(), 1, "{wood:?}");
            assert_eq!(wood[0].surface, BumpSurface::Wood);
            assert!((wood[0].speed_mps - 2.0).abs() < 0.05, "{wood:?}");
            let rock = bumps_into(Obstacle::Sphere {
                centre_m: DVec3::new(0.0, 2.0, -2.0),
                radius_m: 0.8,
            });
            assert_eq!(rock.len(), 1, "{rock:?}");
            assert_eq!(rock[0].surface, BumpSurface::Rock);
            assert!((rock[0].speed_mps - 2.0).abs() < 0.05, "{rock:?}");
        }

        /// Spec §5.1: the body "banks into turns and pitches with climbs" (the final review).
        #[test]
        fn the_fly_pitches_with_climbs() {
            let grid = grid(|_, _| 0.0);
            let fly = FlyState::start(&grid);
            let mut app = app(&grid, fly);
            app.update();
            let dt = STEP.as_secs_f32();
            let pitch_after = |app: &mut App, sign: f32| {
                for _ in 0..90 {
                    let mut f = app.world_mut().resource_mut::<FlyState>();
                    // Straight up or down at the climb keys' full speed.
                    f.pos_m.y += f64::from(sign * fly_speed(f.pos_m.y as f32) * dt);
                    app.update();
                }
                app.world().resource::<FlyPose>().pitch_rad
            };
            let full = crate::creature::MAX_PITCH_DEG.to_radians();
            let up = pitch_after(&mut app, 1.0);
            assert!((up - full).abs() < 0.02, "{up} vs {full}");
            // The nose rises: the drawn forward points up.
            let pose = *app.world().resource::<FlyPose>();
            assert!(
                (pose.transform().rotation * Vec3::NEG_Z).y > 0.3,
                "{pose:?}"
            );
            let down = pitch_after(&mut app, -1.0);
            assert!((down + full).abs() < 0.02, "{down} vs {full}");
            // Level flight settles level.
            let level = pitch_after(&mut app, 0.0);
            assert!(level.abs() < 0.01, "{level}");
        }

        #[test]
        fn the_fly_shows_only_with_the_region() {
            // The region claims the altitude while it is on screen and gives it up after.
            let grid = grid(|_, _| 0.0);
            let fly = FlyState::start(&grid);
            let mut app = app(&grid, fly);
            for _ in 0..3 {
                app.update();
            }
            let shown = Some(Altitude::Metres(fly.pos_m.y as f32));
            assert_eq!(app.world().resource::<FlyAltitude>().0, shown);
            // A region held off screen (the globe drawing, a preload, a swap) writes neither
            // the fly's pose nor its altitude: the active world owns them.
            app.world_mut()
                .resource_mut::<crate::terrain::TerrainSettings>()
                .visible = false;
            app.update();
            let other = FlyPose {
                translation: Vec3::new(1.0, 2.0, 3.0),
                ..default()
            };
            app.insert_resource(other);
            app.world_mut().resource_mut::<FlyState>().pos_m.z -= 500.0;
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(*app.world().resource::<FlyPose>(), other);
            assert_eq!(app.world().resource::<FlyAltitude>().0, None);
            // Back on screen, the region writes them again.
            app.world_mut()
                .resource_mut::<crate::terrain::TerrainSettings>()
                .visible = true;
            for _ in 0..3 {
                app.update();
            }
            assert_ne!(*app.world().resource::<FlyPose>(), other);
            assert!(app.world().resource::<FlyAltitude>().0.is_some());
            app.world_mut().remove_resource::<ActiveRegion>();
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(app.world().resource::<FlyAltitude>().0, None);
            // A value another world wrote (the globe's, Task 4) is left alone.
            let globe = Some(Altitude::Kilometres(2_000.0));
            app.world_mut().resource_mut::<FlyAltitude>().0 = globe;
            app.update();
            assert_eq!(app.world().resource::<FlyAltitude>().0, globe);
        }
    }
}
