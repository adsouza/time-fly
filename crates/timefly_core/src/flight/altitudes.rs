//! Altitude, timing and camera constants for the fly and the zoom-and-swap.

use crate::globe::EARTH_RADIUS_KM;

pub const GLOBE_MAX_CAMERA_DISTANCE_KM: f64 = 2.75 * EARTH_RADIUS_KM;
/// The overhead chase eye reaches [`GLOBE_MAX_CAMERA_DISTANCE_KM`] here.
pub const GLOBE_MAX_ALTITUDE_KM: f64 =
    (GLOBE_MAX_CAMERA_DISTANCE_KM - EARTH_RADIUS_KM) / (1.0 + CHASE_DISTANCE_PER_AGL);
pub const GLOBE_START_ALTITUDE_KM: f64 = GLOBE_MAX_ALTITUDE_KM;
/// The cloud starts to gather above the altitude where the globe hands off to terrain.
pub const CLOUD_TOP_KM: f64 = 500.0;
/// The lowest globe flight altitude and the altitude where a dive commits. 400 km since the
/// globe draws level-of-detail geometry, the era's water and the coming region's own paint near
/// the fly (Plan B step 5, owner's ruling of 2026-12-04); 600 km with the tile clipmap alone
/// (step 1), 800 km with the 5′ overview (option A), 2,000 km before that.
pub const DIVE_ALTITUDE_KM: f64 = 400.0;
/// Below this, a descending globe fly already has the region it will dive into generating in
/// the background (the approach, owner's ask 2026-12-13), centred where its descent will reach
/// [`DIVE_ALTITUDE_KM`]; the dive adopts it.
pub const APPROACH_ALTITUDE_KM: f64 = 800.0;
/// A fast descent starts the approach higher: once it would reach the dive within this many
/// seconds (owner, 2026-12-13: "start preload higher if descent is happening fast").
pub const APPROACH_LEAD_S: f64 = 2.0;
/// ...but never above this altitude, where a descent's dive point is too uncertain to be worth a
/// region.
pub const APPROACH_MAX_ALTITUDE_KM: f64 = 2_500.0;
/// ...and a descent that would take longer than this (s) to reach the dive has no dive point yet:
/// the ground it covers goes with how slowly it sinks, so as a scroll's coast dies away the point
/// it would reach runs round the world.
pub const APPROACH_FORESIGHT_S: f64 = 4.0;
pub const GLOBE_EXAGGERATION_FULL_KM: f64 = 6_000.0;
pub const GLOBE_EXAGGERATION_AT_CLOUD: f64 = 2.0;
pub const REGION_CLOUD_BASE_M: f64 = 300_000.0;
pub const REGION_CLOUD_BAND_M: f64 = 60_000.0;
pub const REGION_EMERGE_TO_M: f64 = 230_000.0;
pub const HOP_ALTITUDE_M: f64 = 60_000.0;
pub const PRELOAD_MIN_M: f64 = 50_000.0;
pub const NEIGHBOUR_PAST_EDGE_M: f64 = 100_000.0;
/// Between the three fixed neighbours past an edge.
pub const NEIGHBOUR_ALONG_M: f64 = 100_000.0;
/// A hop into a region made for another place lands at least this far inside it, and at least
/// this far short of its middle.
pub const REUSE_MARGIN_M: f64 = 40_000.0;
/// How near its edge the fly must be for the neighbour ahead to be made in place of another.
pub const REMAKE_WITHIN_M: f64 = 100_000.0;
pub const LIFT_LEAD_M: f64 = 20_000.0;
pub const EXPECTED_GEN_S_NATIVE: f64 = 3.0;
pub const EXPECTED_GEN_S_WEB: f64 = 8.0;
pub const GLOBE_MAX_TURN_DEG_PER_S: f64 = 30.0;
pub const CHASE_DISTANCE_PER_AGL: f64 = 0.5;
pub const CHASE_MIN_DISTANCE_M: f64 = 60.0;
pub const CHASE_ELEVATION_DEG: f64 = 20.0;
/// At and below this height above the ground (m), motion-driven chase camera alignment stays
/// directly behind the fly (`0°`), even when ascending or descending without cruising (owner,
/// 2026-12-27: 10 m on every device). Below it pinching and spreading on a touchscreen do nothing:
/// the camera doesn't see the ground come closer.
pub const CHASE_LOW_BEHIND_MAX_AGL_M: f64 = 10.0;
/// Below this height above the ground (m), motion-driven chase camera look-down pitch smoothly
/// transitions from `90°` directly overhead at this height down to `0°` directly behind at
/// [`CHASE_LOW_BEHIND_MAX_AGL_M`].
pub const CHASE_LOW_OVERHEAD_MIN_AGL_M: f64 = 25.0;
/// At and below this height above the ground (m), level and ascending forward cruising keeps the
/// chase camera directly behind the fly (`0°`). Between this and [`CHASE_OVERHEAD_MIN_AGL_M`], it
/// smoothly swings between behind (`0°`) and directly overhead (`90°`) (owner, 2026-12-30: 100 m
/// and 800 m).
pub const CHASE_LEVEL_BEHIND_MAX_AGL_M: f64 = 100.0;
/// At and above this height above the ground (m), level and ascending forward cruising keeps the
/// chase camera directly overhead (`90°`), and entering a region at or above it (e.g. diving from
/// the globe at [`REGION_CLOUD_BASE_M`]) starts overhead to match the globe camera.
pub const CHASE_OVERHEAD_MIN_AGL_M: f64 = 800.0;
/// Low down (M4 Task 11) the chase closes in: `CHASE_NEAR_M + CHASE_NEAR_PER_AGL × agl` (m),
/// until that reaches M3's distance at 118 m ([`crate::flight::chase::chase_distance_m`]).
pub const CHASE_NEAR_M: f64 = 1.0;
pub const CHASE_NEAR_PER_AGL: f64 = 0.5;
/// The region chase camera's own clearance over the drawn surface (m, M4 Task 11).
pub const CHASE_CLEARANCE_M: f64 = 0.3;
/// The dragonfly's true length (m): what it is drawn at low down (M4 design §5.5, §8 A1).
pub const FLY_TRUE_LENGTH_M: f64 = 0.08;
/// At and below this height above the ground the dragonfly is drawn at its true size...
pub const TRUE_SIZE_FULL_AGL_M: f64 = 10.0;
/// ...and from this height up at M3's screen share ([`FLY_SCREEN_FRACTION`]), smooth between.
pub const TRUE_SIZE_START_AGL_M: f64 = 30.0;
pub const FLY_SCREEN_FRACTION: f64 = 0.05;
pub const CLOUD_GATHER_S: f64 = 0.6;
pub const CLOUD_CLEAR_S: f64 = 1.2;
pub const EMERGE_S: f64 = 2.0;
