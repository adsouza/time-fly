//! The fly's state in each world, the write models the flight use cases share: the region's
//! [`FlyState`] and the globe's [`GlobeFlightState`] and [`GlobeLook`]. Their systems live in
//! `fly_camera` and `globe_flight`, which also hold the types' constructors; placements go
//! through [`FlyPlacer`](super::placement::FlyPlacer), and the HUD reads the projections in
//! [`position`](super::position).

use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::obstacles::Obstacle;

/// Where the fly is and how the view looks: local metres in the region's frame (`+x` east, `−z`
/// north, `+y` up from sea level) in f64, so it moves exactly anywhere in the field (M4 Task 1),
/// `yaw` (the fly's heading) about `+y` from north (positive turns west, as Bevy's rotations go)
/// and `pitch`, the view's tilt (negative looks down; the chase camera reads it through
/// `fly_camera::chase_look_pitch_deg`). `FlyState::transform` is the M2 free-camera pose at that
/// position, kept for scripted drivers and tests.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct FlyState {
    pub pos_m: DVec3,
    pub yaw: f32,
    pub pitch: f32,
    /// The last bounce's velocity as it started (m/s, region-local; zero once it has faded):
    /// it adds `bounce × (1 − since_bounce_s / BOUNCE_DECAY_S)` to the player's motion
    /// (`fly_camera::bounce_share`).
    pub bounce: Vec3,
    /// Seconds since the last bounce began, held at `fly_camera::BOUNCE_COOLDOWN_S` once the cooldown is
    /// over (so a fly left alone settles to a fixed state).
    pub since_bounce_s: f32,
    /// The obstacle the last bounce came off and its contact normal, while the player keeps
    /// pushing into it (ruling R11-2, one bounce per push): it cannot bounce the fly again until
    /// the keys' wish into that normal drops under `fly_camera::BOUNCE_MIN_MPS` (released or turned
    /// away) or the fly has slid clear of it (`fly_camera::heads_into`: a throttle held into it pushes
    /// forever); until then a contact with it only slides or rests.
    pub pushing: Option<(Obstacle, Vec3)>,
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
