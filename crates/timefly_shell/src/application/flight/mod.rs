//! The fly's state in each world and the rules that move it, which the flight use cases share:
//! the region's [`FlyState`] and its step ([`fly_step`]), the globe's [`GlobeFlightState`] and
//! [`GlobeLook`], and the axes every control speaks ([`FlightAxes`]). Their systems live in
//! `fly_camera` and `globe_flight`; placements go through
//! [`FlyPlacer`](super::placement::FlyPlacer), and the HUD reads the projections in
//! [`position`](super::position).

mod axes;
mod step;

pub use axes::{
    CLIMB_AXIS_RANGE, CLIMB_RANGE, CRUISE_RANGE, FlightAxes, HORIZONTAL_AXIS_RANGE, clamp_axes,
};
pub use step::{
    FlyWish, bounce_share, fly_step, fly_step_reporting, fly_wish, heads_into, look_step,
    orbit_fly_step, sweep_fly,
};

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::altitudes::{REGION_CLOUD_BAND_M, REGION_CLOUD_BASE_M};
use timefly_core::flight::chase::CHASE_START_LOOK_DEG;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::LodSettings;
use timefly_core::terrain::swell::swell_crest_m;

/// The region camera's starting height above the ground at the region centre (design §6.1).
pub const CAMERA_START_ALTITUDE_M: f32 = 8_000.0;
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
/// [`CHASE_LOOK_MIN_DEG`]..=[`CHASE_LOOK_MAX_DEG`], so a drag never has a dead zone: −90° (looking
/// straight down overhead) to 5° (looking 5° up outdoors).
pub const MIN_PITCH_DEG: f32 = pitch_for_look_deg(CHASE_LOOK_MAX_DEG);
/// See [`MIN_PITCH_DEG`].
pub const MAX_PITCH_DEG: f32 = pitch_for_look_deg(CHASE_LOOK_MIN_DEG);
/// The highest view pitch under a roof (degrees): 75°, the look [`INDOOR_LOOK_MIN_DEG`].
pub const INDOOR_MAX_PITCH_DEG: f32 = pitch_for_look_deg(INDOOR_LOOK_MIN_DEG);
/// How fast a view tilted above [`MAX_PITCH_DEG`] comes back down to it as the fly flies out from
/// under the roof.
pub const OUTDOOR_PITCH_DEG_PER_S: f32 = 60.0;
/// Smoothing time constant (s) for motion-driven chase pitch alignment.
pub const AUTO_PITCH_EASE_S: f32 = 0.25;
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

/// Where the fly is and how the view looks: local metres in the region's frame (`+x` east, `−z`
/// north, `+y` up from sea level) in f64, so it moves exactly anywhere in the field (M4 Task 1),
/// `yaw` (the fly's heading) about `+y` from north (positive turns west, as Bevy's rotations go)
/// and `pitch`, the view's tilt (negative looks down; the chase camera reads it through
/// [`chase_look_pitch_deg`]). `FlyState::transform` is the M2 free-camera pose at that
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

/// Where the region's fly is, for what draws around it: the one part of [`FlyState`] that
/// presentation reads (review 3, F9). Local metres in the region's frame, as `FlyState::pos_m`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FlySpot {
    pub pos_m: DVec3,
}

/// The read side of [`FlyState`] for presentation: the fly's [`FlySpot`], or `None` with no
/// flight state. Features read the fly through this, never the write model itself (the
/// architecture check refuses `FlyState` in a presentation module), so the bounce, push and
/// view angles stay the flight's own.
#[derive(SystemParam)]
pub struct FlyEye<'w> {
    fly: Option<Res<'w, FlyState>>,
}

impl FlyEye<'_> {
    /// Where the fly is now.
    pub fn spot(&self) -> Option<FlySpot> {
        self.fly.as_deref().map(|f| FlySpot { pos_m: f.pos_m })
    }
}

/// How the vehicle the fly is in has moved in this frame, written in
/// [`CarrySystems`](super::schedule::CarrySystems) and taken by the fly's camera at once.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct FlyCarry(pub Option<Carry>);

/// A move of a vehicle with the fly in it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Carry {
    /// Where the fly is now.
    pub pos_m: DVec3,
    /// How far the vehicle turned about the vertical (radians).
    pub yaw: f32,
}

/// The fly over the globe, as a resource.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct GlobeFlightState(pub GlobeFlight);

impl Default for GlobeFlightState {
    fn default() -> Self {
        GlobeFlightState(GlobeFlight::start(0.0, 0.0))
    }
}

/// The globe view's drag offset (degrees, positive looks further down), added to both the
/// chase look and the eye's elevation; kept within `globe_look_offset_range` at the current
/// altitude.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct GlobeLook {
    pub offset_deg: f64,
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
    /// The wheel's forward dolly this frame (positive forward along heading), as a multiple of
    /// [`fly_speed`] added after [`clamp_axes`] when scrolling dollies along the look ray.
    pub scroll_forward: f32,
    /// Pointer movement while dragging, in logical pixels (y down).
    pub look_delta: Vec2,
    /// Turning in [−1, 1], `+1` to the right (`→`), at [`TURN_DEG_PER_S`].
    pub turn: f32,
    /// Descending, the step descends at least this fast (m/s): a hop's return the player
    /// descends through keeps its pace (`NavPhase::return_descent_mps`, review fix round 1).
    pub min_descent_mps: f32,
    pub dt_s: f32,
    /// Keep the fly inside the inner field ([`timefly_core::flight::hop::confine`]), before the
    /// substeps, so their floors follow only the path it takes.
    pub confined: bool,
    /// Whether the fly is in a building, where the view tilts up to [`INDOOR_MAX_PITCH_DEG`].
    pub indoors: bool,
    /// The view keeps the player's own tilt: the motion doesn't turn it.
    pub keep_tilt: bool,
}

/// The chase camera's look-down pitch stays within this margin of what would show the fly at the
/// view's edge from a fixed eye. Outdoors, the eye now swings round the fly with the view
/// ([`region_chase_elevation_deg`](timefly_core::flight::chase::region_chase_elevation_deg)).
pub const CHASE_LOOK_MARGIN_DEG: f64 = 5.0;
/// The shallowest chase look outdoors (degrees below the horizontal; negative looks up): 5° up.
pub const CHASE_LOOK_MIN_DEG: f64 = -5.0;
/// The steepest chase look: 90° down (directly overhead).
pub const CHASE_LOOK_MAX_DEG: f64 = 90.0;
/// The shallowest chase look under a roof (Tony, 2026-12-22): 75° up, so a vault right overhead
/// is well inside the view.
pub const INDOOR_LOOK_MIN_DEG: f64 = -75.0;

/// The view pitch (degrees) whose chase look is `look_deg` (degrees below the horizontal): the
/// inverse of [`chase_look_pitch_deg`].
pub const fn pitch_for_look_deg(look_deg: f64) -> f32 {
    (-(START_PITCH_DEG as f64) + CHASE_START_LOOK_DEG - look_deg) as f32
}

/// How far below the horizontal the chase camera looks (degrees) for the view `pitch`
/// (radians, negative looks down): [`CHASE_START_LOOK_DEG`] at the start pitch, and one degree
/// further down per degree the pitch drops, so dragging down looks further down, as in M2.
/// Because `CHASE_START_LOOK_DEG == START_PITCH_DEG`, this is simply `-pitch.to_degrees()`.
/// [`fly_step`] keeps the pitch within [`MIN_PITCH_DEG`]..=[`MAX_PITCH_DEG`]
/// (under a roof, [`INDOOR_MAX_PITCH_DEG`]), which maps exactly onto
/// [`CHASE_LOOK_MIN_DEG`]..=[`CHASE_LOOK_MAX_DEG`] (from [`INDOOR_LOOK_MIN_DEG`]); the clamp here
/// only guards scripted poses.
pub fn chase_look_pitch_deg(pitch: f32) -> f64 {
    let start = -f64::from(START_PITCH_DEG);
    (CHASE_START_LOOK_DEG - (f64::from(pitch).to_degrees() - start))
        .clamp(INDOOR_LOOK_MIN_DEG, CHASE_LOOK_MAX_DEG)
}

/// The surface the fly flies over and its camera keeps clear of (m): the higher of the drawn
/// ground (LOD 0's triangles with every octave of detail relief,
/// [`drawn_ground_m`](timefly_core::terrain::drawn_ground_m), "what the fly hits is what is
/// drawn") and any drawn water covering that point, as high as its tallest swell stands
/// ([`swell_crest_m`]): the water isn't drawn from below, so a crest over the eye showed the bed
/// as if there were no sea (the owner's shot of 2026-12-24).
pub fn flight_surface_m(grid: &RegionGrid, settings: &LodSettings, x_m: f64, z_m: f64) -> f64 {
    let ground = drawn_floor_m(grid, settings, x_m, z_m);
    let water = timefly_core::terrain::blended_water(grid, x_m, z_m);
    if water.ribbon_m >= 0.0 && water.thickness_m > 0.0 {
        ground.max(f64::from(water.level_m + swell_crest_m(&water)))
    } else {
        ground
    }
}

/// How far (m) a fly saved at region-local `p` rises to its clearance over the highest swell, if it
/// was over the water but lower than that (it once flew among the swells); 0 under the water. The
/// camera saved with it goes up as far, so the view keeps its framing.
pub fn lift_over_swell_m(grid: &RegionGrid, p: DVec3) -> f64 {
    let water = timefly_core::terrain::blended_water(grid, p.x, p.z);
    let (level, crest) = (f64::from(water.level_m), f64::from(swell_crest_m(&water)));
    if crest <= 0.0 || p.y < level {
        return 0.0;
    }
    (level + crest + f64::from(FLY_CLEARANCE_M) - p.y).max(0.0)
}

/// The drawn ground alone (m), the water's bed where there is water: the other half of
/// [`flight_surface_m`].
pub fn drawn_floor_m(grid: &RegionGrid, settings: &LodSettings, x_m: f64, z_m: f64) -> f64 {
    let ground = timefly_core::terrain::drawn_ground_m(grid, settings, x_m, z_m, 0);
    let mound =
        timefly_landmarks::surveyed_ground::floor(grid, settings, bevy::math::DVec2::new(x_m, z_m));
    f64::from(mound.map_or(ground, |mound| ground.max(mound as f32)))
}
