//! The chase camera behind the fly, in one world's units (m in regions, km on the globe).

use super::altitudes::*;
use super::cloud::smoothstep;
use super::globe::GlobeFlight;
use crate::globe::EARTH_RADIUS_KM;
use bevy_math::DVec3;

/// How far below the view's centre the fly sits (degrees): the chase look is this much
/// shallower than the eye's elevation above the fly (M3 design §5.3, "a little below centre").
pub const CHASE_FLY_BELOW_CENTRE_DEG: f64 = 5.0;
/// The chase view's look-down pitch at the region's start pitch (degrees):
/// [`CHASE_FLY_BELOW_CENTRE_DEG`] shallower than [`CHASE_ELEVATION_DEG`].
pub const CHASE_START_LOOK_DEG: f64 = CHASE_ELEVATION_DEG - CHASE_FLY_BELOW_CENTRE_DEG;
/// The lowest a tilt of the view brings the region's eye outdoors (degrees above the fly's
/// horizon): always a little above the fly, looking slightly down on it (owner, 2026-12-23).
pub const CHASE_LOWEST_ELEVATION_DEG: f64 = 5.0;
/// Looking up further than this (degrees above the horizontal), which only a roof allows, the
/// region's eye sinks below the fly...
pub const CHASE_SINK_FROM_DEG: f64 = 5.0;
/// ...and this many degrees of tilt later it is back on the tilt's own circle round the fly.
pub const CHASE_SINK_OVER_DEG: f64 = 20.0;
/// The globe chase's look-down pitch at and below [`DIVE_ALTITUDE_KM`] (degrees), tuned so the
/// ground under the fly fills at least the lower two-thirds of the frame there, landscape or
/// portrait.
pub const GLOBE_CHASE_DIVE_LOOK_DEG: f64 = 58.0;
/// The lowest the globe's chase eye may sit above the fly's horizon (degrees): the region's
/// [`CHASE_ELEVATION_DEG`]. A drag moves the eye and the look together, so at and below
/// [`DIVE_ALTITUDE_KM`] a drag up stops with the view looking 15° down, the region's start look.
/// It stops at 35° at the top. Lower,
/// a fly descending nose down shows the eye its wings edge-on (M3 Task 14:
/// below about 15°; 2° of wing at the old floor of 5°, `creature`'s edge-on test).
pub const GLOBE_CHASE_MIN_ELEVATION_DEG: f64 = CHASE_ELEVATION_DEG;
/// The globe chase eye's elevation above the fly's horizon at and below [`DIVE_ALTITUDE_KM`]
/// (degrees): [`CHASE_FLY_BELOW_CENTRE_DEG`] above [`GLOBE_CHASE_DIVE_LOOK_DEG`], so at the dive
/// the fly sits that far below the view's centre, as in a region.
pub const GLOBE_CHASE_DIVE_ELEVATION_DEG: f64 =
    GLOBE_CHASE_DIVE_LOOK_DEG + CHASE_FLY_BELOW_CENTRE_DEG;
/// The globe chase eye's elevation at [`GLOBE_MAX_ALTITUDE_KM`] (degrees), owner's choice
/// "A: globe centred" (M3 Task 14): behind the fly, never overhead, and high enough that the
/// globe is behind the fly. From an eye at elevation `E` behind a fly at radius `r` the fly is
/// seen over the globe only when `r·cos E < R`; at 70° the fly sits over the
/// globe's upper part, and the look ([`CHASE_GLOBE_TOP_PITCH_DEG`]) centres the whole globe.
pub const GLOBE_CHASE_TOP_ELEVATION_DEG: f64 = 70.0;
/// The highest a drag may raise the globe's chase eye (degrees): still behind the fly.
pub const GLOBE_CHASE_MAX_ELEVATION_DEG: f64 = 75.0;
/// The steepest the globe's chase may look (degrees below the fly's horizon): 5° short of
/// straight down, so the camera's up (the fly's) stays well defined.
pub const GLOBE_CHASE_MAX_LOOK_DEG: f64 = 85.0;
/// Half the globe view's vertical field of view in landscape (degrees): Bevy's default 45°,
/// which `fit_globe_projection` keeps across the shorter axis (portrait sees more).
pub const GLOBE_VIEW_HALF_FOV_DEG: f64 = 22.5;
/// The highest the globe chase may show the fly, as a share of the view's height from the
/// bottom, when a drag up slides the eye down behind it ([`globe_view_pitches_deg`]): a little
/// above where the top of the globe's range already shows it (15° above the centre).
pub const GLOBE_FLY_HIGHEST_IN_VIEW: f64 = 0.85;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChasePose {
    pub eye: DVec3,
    pub target: DVec3,
    pub up: DVec3,
}

/// Chase pose behind `fly`.
///
/// `forward` is the fly's heading and `up` the local vertical (both need not be unit or
/// orthogonal; the heading is projected onto the horizon). The eye sits `d` behind the fly,
/// where `d = max(min_distance, CHASE_DISTANCE_PER_AGL * agl)`, raised so the fly-to-eye line
/// makes `CHASE_ELEVATION_DEG` with the fly's horizon.
///
/// `look_pitch_deg` is how far below the horizontal the camera looks. The target is the point
/// on the vertical line through the fly that the eye sees at that pitch: with
/// `look_pitch_deg == CHASE_ELEVATION_DEG` the target is the fly itself; steeper looks aim
/// below it. (Only the view ray matters: with the eye nearly over the fly, as at the globe's
/// top, the target moves out along the same ray, see [`chase_pose_with_elevation`].)
pub fn chase_pose(
    fly: DVec3,
    forward: DVec3,
    up: DVec3,
    agl: f64,
    look_pitch_deg: f64,
    min_distance: f64,
) -> ChasePose {
    chase_pose_with_elevation(
        fly,
        forward,
        up,
        agl,
        CHASE_ELEVATION_DEG,
        look_pitch_deg,
        min_distance,
    )
}

/// [`chase_pose`] with the eye `elevation_deg` above the fly's horizon instead of
/// [`CHASE_ELEVATION_DEG`]; the fly then sits `elevation_deg − look_pitch_deg` below the view's
/// centre. The globe raises both with altitude ([`globe_chase_pose`]).
pub fn chase_pose_with_elevation(
    fly: DVec3,
    forward: DVec3,
    up: DVec3,
    agl: f64,
    elevation_deg: f64,
    look_pitch_deg: f64,
    min_distance: f64,
) -> ChasePose {
    let d = min_distance.max(CHASE_DISTANCE_PER_AGL * agl);
    chase_pose_at(fly, forward, up, d, elevation_deg, look_pitch_deg)
}

/// [`chase_pose_with_elevation`] with the eye `d` from the fly (in the caller's units): the
/// region passes [`chase_distance_m`] (M4 Task 11).
pub fn chase_pose_at(
    fly: DVec3,
    forward: DVec3,
    up: DVec3,
    d: f64,
    elevation_deg: f64,
    look_pitch_deg: f64,
) -> ChasePose {
    let up = up.try_normalize().unwrap_or(DVec3::Y);
    let horizontal = forward - up * forward.dot(up);
    let fwd = if horizontal.length_squared() > forward.length_squared() * 1e-24 {
        horizontal.normalize()
    } else {
        up.any_orthonormal_vector()
    };
    let elev = elevation_deg.to_radians();
    let eye = fly - fwd * (d * elev.cos()) + up * (d * elev.sin());
    // The target is on the fly's vertical line while the eye is well back from it; nearer
    // overhead (a steep eye on the globe) that point closes on the eye, so the target stays at
    // least a quarter of the chase distance out along the same view ray.
    let reach = (d * elev.cos()).max(0.25 * d);
    let look = look_pitch_deg.to_radians();
    let target = eye + fwd * reach - up * (reach * look.tan());
    ChasePose { eye, target, up }
}

/// The eye's elevation above the fly's horizon (degrees) that shows the fly
/// [`CHASE_FLY_BELOW_CENTRE_DEG`] below the centre of a view looking `look_deg` below the
/// horizontal: tilting the view swings the eye round the fly.
pub fn orbit_elevation_deg(look_deg: f64) -> f64 {
    look_deg + CHASE_FLY_BELOW_CENTRE_DEG
}

/// The region chase eye's elevation above the fly's horizon (degrees) for a view looking
/// `look_deg` below the horizontal. The tilt moves the eye with the view
/// ([`orbit_elevation_deg`]; [`CHASE_ELEVATION_DEG`] at the start look), so the fly keeps its
/// place near the view's centre (owner, 2026-12-23), but outdoors the eye stays
/// [`CHASE_LOWEST_ELEVATION_DEG`] above the fly: over the last of the tilt up the fly sinks to
/// twice its usual distance below the centre. Only under a roof does the view tilt higher than
/// [`CHASE_SINK_FROM_DEG`]; there the eye sinks below the fly and catches the tilt up again.
/// Continuous, and never rising as the view tilts up.
pub fn region_chase_elevation_deg(look_deg: f64) -> f64 {
    // What keeps the eye up outdoors, at most what the outdoor limit of the tilt takes; past
    // that it goes again.
    let outdoors = look_deg.max(-CHASE_SINK_FROM_DEG);
    let kept_up = (CHASE_LOWEST_ELEVATION_DEG - orbit_elevation_deg(outdoors)).max(0.0);
    let sunk = ((-look_deg - CHASE_SINK_FROM_DEG) / CHASE_SINK_OVER_DEG).clamp(0.0, 1.0);
    orbit_elevation_deg(look_deg) + kept_up * (1.0 - sunk)
}

/// How far the globe chase's framing has gone from the dive's to the top's at `altitude_km`: 0
/// at and below [`GLOBE_FRAMING_LOW_KM`] (down to the dive), 1 at [`GLOBE_MAX_ALTITUDE_KM`], smoothstep in
/// `ln(altitude)` between (controller rulings, Task 4).
fn globe_framing(altitude_km: f64) -> f64 {
    smoothstep(
        GLOBE_FRAMING_LOW_KM.ln(),
        GLOBE_MAX_ALTITUDE_KM.ln(),
        altitude_km.max(f64::MIN_POSITIVE).ln(),
    )
}

/// The globe chase's look-down pitch (degrees) at `altitude_km`: [`GLOBE_CHASE_DIVE_LOOK_DEG`]
/// at and below [`DIVE_ALTITUDE_KM`], rising to [`CHASE_GLOBE_TOP_PITCH_DEG`] at
/// [`GLOBE_MAX_ALTITUDE_KM`], where it centres the whole globe ([`globe_framing`]).
pub fn globe_look_pitch_deg(altitude_km: f64) -> f64 {
    let t = globe_framing(altitude_km);
    GLOBE_CHASE_DIVE_LOOK_DEG + (CHASE_GLOBE_TOP_PITCH_DEG - GLOBE_CHASE_DIVE_LOOK_DEG) * t
}

/// The globe chase eye's elevation above the fly's horizon (degrees) at `altitude_km`:
/// [`GLOBE_CHASE_DIVE_ELEVATION_DEG`] at and below the dive (the fly
/// [`CHASE_FLY_BELOW_CENTRE_DEG`] below the view's centre, as in a region), rising on the look's
/// curve to [`GLOBE_CHASE_TOP_ELEVATION_DEG`] at the top (behind the fly, the globe behind it;
/// the fly then over the globe's upper part, [`globe_fly_below_centre_deg`]).
pub fn globe_chase_elevation_deg(altitude_km: f64) -> f64 {
    let t = globe_framing(altitude_km);
    GLOBE_CHASE_DIVE_ELEVATION_DEG
        + (GLOBE_CHASE_TOP_ELEVATION_DEG - GLOBE_CHASE_DIVE_ELEVATION_DEG) * t
}

/// How far below the view's centre the globe chase shows the fly at `altitude_km` (degrees,
/// negative above): the eye's elevation less the look's pitch, which a drag moves together.
pub fn globe_fly_below_centre_deg(altitude_km: f64) -> f64 {
    globe_chase_elevation_deg(altitude_km) - globe_look_pitch_deg(altitude_km)
}

/// The globe chase distance (km) at `altitude_km`: as [`chase_pose`] reckons it, with the
/// floor in kilometres (ruling P1).
pub fn globe_chase_distance_km(altitude_km: f64) -> f64 {
    (CHASE_MIN_DISTANCE_M / 1000.0).max(CHASE_DISTANCE_PER_AGL * altitude_km)
}

/// How far below the fly's horizon (degrees) the globe's upper limb lies, seen from the
/// chase eye at `elevation_deg` above the horizon of a fly `altitude_km` up, along the heading
/// (the plane the view tilts in). Relief is left out: the sphere is [`EARTH_RADIUS_KM`].
pub fn globe_limb_below_horizon_deg(altitude_km: f64, elevation_deg: f64) -> f64 {
    let r = EARTH_RADIUS_KM + altitude_km.max(0.0);
    let d = globe_chase_distance_km(altitude_km);
    let e = elevation_deg.to_radians();
    // The eye in the fly's vertical plane: `back` behind it, `up` from the globe's centre.
    let (back, up) = (d * e.cos(), r + d * e.sin());
    let eye_r = back.hypot(up);
    // The eye's own vertical leans back from the fly's by the arc between them; its horizon
    // dips to the limb by acos(R / eye_r).
    let lean = back.atan2(up);
    ((EARTH_RADIUS_KM / eye_r).clamp(-1.0, 1.0).acos() - lean).to_degrees()
}

/// The most the globe chase may show the fly above the view's centre (degrees):
/// [`GLOBE_FLY_HIGHEST_IN_VIEW`] of the landscape view's height.
pub fn globe_fly_max_above_centre_deg() -> f64 {
    ((2.0 * GLOBE_FLY_HIGHEST_IN_VIEW - 1.0) * GLOBE_VIEW_HALF_FOV_DEG.to_radians().tan())
        .atan()
        .to_degrees()
}

/// The globe chase eye's elevation and look pitch (degrees) at `altitude_km` for a drag
/// `offset_deg` within [`globe_look_offset_range`]. The drag moves the eye and the look
/// together, except that the look never rises past the globe's upper limb
/// ([`globe_limb_below_horizon_deg`]): dragged up past that, the eye keeps sliding down behind
/// the fly while the view stays on the globe, which then fills at least the lower half of the
/// view (owner, 2026-12-08: "slide the camera so that the globe remains in view").
pub fn globe_view_pitches_deg(altitude_km: f64, offset_deg: f64) -> (f64, f64) {
    let elevation = globe_chase_elevation_deg(altitude_km) + offset_deg;
    let look = (globe_look_pitch_deg(altitude_km) + offset_deg)
        .max(globe_limb_below_horizon_deg(altitude_km, elevation))
        .min(GLOBE_CHASE_MAX_LOOK_DEG);
    (elevation, look)
}

/// The lowest the globe's chase eye may sit at `altitude_km` (degrees above the fly's
/// horizon): [`GLOBE_CHASE_MIN_ELEVATION_DEG`], or higher where a view held on the globe's limb
/// would otherwise show the fly more than [`globe_fly_max_above_centre_deg`] above the view's
/// centre (the higher the fly, the further the globe falls below it). Low down this is the
/// region's 15°; it rises to about 42° at the top.
pub fn globe_chase_lowest_elevation_deg(altitude_km: f64) -> f64 {
    let room = globe_fly_max_above_centre_deg();
    let fits = |e: f64| globe_limb_below_horizon_deg(altitude_km, e) - e <= room;
    let (mut lo, mut hi) = (
        GLOBE_CHASE_MIN_ELEVATION_DEG,
        globe_chase_elevation_deg(altitude_km),
    );
    if fits(lo) || !fits(hi) {
        return if fits(lo) { lo } else { hi };
    }
    // The limb's dip less the eye's elevation falls as the eye rises: bisect for the edge.
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if fits(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// The range of the view drag's offset (degrees, added to both the look pitch and the eye's
/// elevation; positive looks further down) at `altitude_km`: the eye stays between
/// [`globe_chase_lowest_elevation_deg`] and [`GLOBE_CHASE_MAX_ELEVATION_DEG`] above the fly's
/// horizon and within [`GLOBE_MAX_CAMERA_DISTANCE_KM`] of the centre, and the look no steeper
/// than [`GLOBE_CHASE_MAX_LOOK_DEG`] (at the top, where the look centres the globe, that leaves
/// a drag down little room).
pub fn globe_look_offset_range(altitude_km: f64) -> (f64, f64) {
    // |eye|² = r² + 2·r·d·sin(e) + d² for the eye at elevation e, distance d behind a fly at
    // radius r: the camera distance cap bounds sin(e).
    let altitude_km = if altitude_km.is_finite() {
        altitude_km.clamp(0.0, GLOBE_MAX_ALTITUDE_KM)
    } else {
        return (0.0, 0.0);
    };
    let r = EARTH_RADIUS_KM + altitude_km;
    let d = globe_chase_distance_km(altitude_km);
    let cap = GLOBE_MAX_CAMERA_DISTANCE_KM;
    let sin_cap = ((cap * cap - r * r - d * d) / (2.0 * r * d)).clamp(-1.0, 1.0);
    let top = GLOBE_CHASE_MAX_ELEVATION_DEG.min(sin_cap.asin().to_degrees());
    let base = globe_chase_elevation_deg(altitude_km);
    let steepest = GLOBE_CHASE_MAX_LOOK_DEG - globe_look_pitch_deg(altitude_km);
    (
        globe_chase_lowest_elevation_deg(altitude_km) - base,
        (top - base).min(steepest),
    )
}

/// The globe chase pose for `flight` (km, render frame) with the view drag's `look_offset_deg`
/// (clamped to [`globe_look_offset_range`], then [`globe_view_pitches_deg`]).
pub fn globe_chase_pose(flight: &GlobeFlight, look_offset_deg: f64) -> ChasePose {
    let alt = flight.altitude_km;
    let (lo, hi) = globe_look_offset_range(alt);
    let (elevation, look) = globe_view_pitches_deg(alt, look_offset_deg.clamp(lo, hi));
    chase_pose_with_elevation(
        flight.position_km(),
        flight.heading,
        flight.up(),
        alt,
        elevation,
        look,
        CHASE_MIN_DISTANCE_M / 1000.0,
    )
}

/// Raise the eye over terrain, keeping the target.
///
/// `ground_at(p)` is the ground level under `p` on the same scale as the eye's height, which is
/// `eye.dot(pose.up)` (a flat world's height, or the radius on the globe). When the eye is below
/// `ground + clearance` it rises to that height and its horizontal offset from the target
/// shrinks so the eye-to-target distance is preserved; this repeats as the ground is resampled
/// at the new position, and a final plain rise guarantees the clearance.
pub fn lift_above_ground(
    pose: ChasePose,
    ground_at: impl Fn(DVec3) -> f64,
    clearance: f64,
) -> ChasePose {
    let ChasePose {
        mut eye,
        target,
        up,
    } = pose;
    let dist = (eye - target).length();
    for _ in 0..8 {
        let need = ground_at(eye) + clearance;
        let h = eye.dot(up);
        if h >= need {
            return ChasePose { eye, target, up };
        }
        let off = eye - target;
        let horiz = off - up * off.dot(up);
        let vert = need - target.dot(up);
        let horiz_len = (dist * dist - vert * vert).max(0.0).sqrt();
        let dir = horiz.try_normalize().unwrap_or(DVec3::ZERO);
        eye = target + up * vert + dir * horiz_len;
    }
    let short = ground_at(eye) + clearance - eye.dot(up);
    if short > 0.0 {
        eye += up * short;
    }
    ChasePose { eye, target, up }
}

/// Uniform scale for the fly model (1 unit tall) so it spans `FLY_SCREEN_FRACTION` of the view
/// height at `view_depth` along the view's axis, for a vertical field of view of `vfov_rad`.
/// Regions pass the eye-to-fly distance (the fly is near the view's centre); the globe passes
/// the depth, since off the centre perspective draws the fly 1 / cos larger.
pub fn fly_scale(view_depth: f64, vfov_rad: f64) -> f64 {
    2.0 * view_depth * (vfov_rad / 2.0).tan() * FLY_SCREEN_FRACTION
}

/// The region chase distance (m) at `agl_m` above the ground (M4 Task 11): close behind low
/// down, `CHASE_NEAR_M + CHASE_NEAR_PER_AGL × agl` (1.25 m at grass height), pulling back as
/// the fly climbs, until it meets M3's `max(CHASE_MIN_DISTANCE_M, CHASE_DISTANCE_PER_AGL × agl)`
/// at 118 m and follows it above. Continuous.
pub fn chase_distance_m(agl_m: f64) -> f64 {
    // Never closer than `CHASE_NEAR_M`, whatever the height says (a fly a moment under the drawn
    // ground, a NaN): review fix round 1.
    let agl_m = if agl_m > 0.0 { agl_m } else { 0.0 };
    (CHASE_NEAR_M + CHASE_NEAR_PER_AGL * agl_m)
        .min(CHASE_MIN_DISTANCE_M.max(CHASE_DISTANCE_PER_AGL * agl_m))
}

/// The region dragonfly's scale (M4 design §5.5, §8 A1): [`fly_scale`]'s screen share from
/// [`TRUE_SIZE_START_AGL_M`] up, its true length [`FLY_TRUE_LENGTH_M`] at and below
/// [`TRUE_SIZE_FULL_AGL_M`], mixed by a smoothstep between. The globe and the cloud keep
/// [`fly_scale`].
pub fn region_fly_scale(view_depth: f64, vfov_rad: f64, agl_m: f64) -> f64 {
    let screen = fly_scale(view_depth, vfov_rad);
    let t = 1.0 - smoothstep(TRUE_SIZE_FULL_AGL_M, TRUE_SIZE_START_AGL_M, agl_m);
    screen + (FLY_TRUE_LENGTH_M - screen) * t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::globe::GLOBE_MIN_ALTITUDE_KM;

    #[test]
    fn vertical_forward_keeps_a_finite_chase_and_look_bounds_are_ordered() {
        let up = DVec3::new(1.0, 2.0, 3.0).normalize();
        for forward in [up, -up, DVec3::ZERO] {
            let pose = chase_pose(DVec3::ZERO, forward, up, 15.0, 20.0, 1.0);
            assert!(pose.eye.is_finite() && pose.target.is_finite());
            assert!((pose.eye - pose.target).length() > 1.0);
        }
        for altitude in [f64::NAN, f64::INFINITY, -1e30, 1e30] {
            let (low, high) = globe_look_offset_range(altitude);
            assert!(low.is_finite() && high.is_finite() && low <= high);
        }
    }

    #[test]
    fn the_chase_closes_in_and_matches_m3_high() {
        let m3 = |agl: f64| CHASE_MIN_DISTANCE_M.max(CHASE_DISTANCE_PER_AGL * agl);
        assert!((chase_distance_m(0.5) - 1.25).abs() < 1e-12);
        assert!((chase_distance_m(20.0) - 11.0).abs() < 1e-12);
        for agl in [118.0, 500.0, 5_000.0] {
            assert_eq!(chase_distance_m(agl), m3(agl), "{agl}");
        }
        // Continuous and never decreasing with height.
        let mut last = chase_distance_m(0.0);
        for k in 1..=20_000 {
            let agl = f64::from(k) * 0.01;
            let d = chase_distance_m(agl);
            assert!(d >= last && d - last < 0.01, "{agl}: {last} -> {d}");
            last = d;
        }
    }

    #[test]
    fn the_chase_never_closes_below_its_near_distance() {
        // Review fix round 1: a fly under the drawn ground (a negative height above it) must
        // not bring the eye to the fly or past it.
        for agl in [-0.5, -1.9, -2.0, -3.0, -100.0] {
            assert_eq!(chase_distance_m(agl), CHASE_NEAR_M, "{agl}");
        }
        assert_eq!(chase_distance_m(f64::NAN), CHASE_NEAR_M);
    }

    #[test]
    fn the_dragonfly_reaches_true_size_low() {
        let vfov = 60f64.to_radians();
        for agl in [0.0, 0.5, 5.0, TRUE_SIZE_FULL_AGL_M] {
            let d = chase_distance_m(agl);
            assert!(
                (region_fly_scale(d, vfov, agl) - FLY_TRUE_LENGTH_M).abs() < 1e-12,
                "{agl}"
            );
        }
        for agl in [TRUE_SIZE_START_AGL_M, 100.0, 8_000.0] {
            let d = chase_distance_m(agl);
            assert_eq!(region_fly_scale(d, vfov, agl), fly_scale(d, vfov), "{agl}");
        }
        // Monotone between, along the chase.
        let mut last = 0.0;
        for k in 0..=400 {
            let agl = TRUE_SIZE_FULL_AGL_M
                + (TRUE_SIZE_START_AGL_M - TRUE_SIZE_FULL_AGL_M) * f64::from(k) / 400.0;
            let s = region_fly_scale(chase_distance_m(agl), vfov, agl);
            assert!(s >= last, "{agl}: {s} < {last}");
            last = s;
        }
    }

    #[test]
    fn a_tilt_swings_the_region_eye_round_the_fly() {
        // The start look keeps the start's eye.
        let start = region_chase_elevation_deg(CHASE_START_LOOK_DEG);
        assert!((start - CHASE_ELEVATION_DEG).abs() < 1e-12, "{start}");
        let mut last = f64::INFINITY;
        for k in 0..=1_300 {
            let look = 55.0 - f64::from(k) * 0.1;
            let elevation = region_chase_elevation_deg(look);
            // The eye follows the tilt without a jump.
            assert!(elevation <= last, "{look}: {last} -> {elevation}");
            assert!(
                k == 0 || last - elevation < 0.3,
                "{look}: {last} -> {elevation}"
            );
            last = elevation;
            // The fly stays near the view's centre, a little below it.
            let below = elevation - look;
            let most = 2.0 * CHASE_FLY_BELOW_CENTRE_DEG;
            assert!(
                (CHASE_FLY_BELOW_CENTRE_DEG - 1e-9..=most + 1e-9).contains(&below),
                "{look}: {below}"
            );
            // Outdoors the eye never sinks to the fly's level.
            if look >= -CHASE_SINK_FROM_DEG {
                assert!(elevation >= CHASE_LOWEST_ELEVATION_DEG - 1e-9, "{look}");
            }
        }
    }

    const UP: DVec3 = DVec3::Y;
    const FWD: DVec3 = DVec3::NEG_Z;

    #[test]
    fn the_chase_eye_is_behind_and_above_the_fly() {
        let fly = DVec3::new(10.0, 1000.0, 20.0);
        let p = chase_pose(fly, FWD, UP, 400.0, 20.0, CHASE_MIN_DISTANCE_M);
        assert!(p.eye.z > fly.z);
        assert!(p.eye.y > fly.y);
        assert!((p.eye.x - fly.x).abs() < 1e-9);
        assert!(((p.eye - fly).length() - 0.5 * 400.0).abs() < 1e-9);
        let rise = (p.eye.y - fly.y).atan2(p.eye.z - fly.z).to_degrees();
        assert!((rise - CHASE_ELEVATION_DEG).abs() < 1e-9);
    }

    #[test]
    fn the_chase_distance_has_a_floor_in_the_callers_units() {
        let fly = DVec3::ZERO;
        let m = chase_pose(fly, FWD, UP, 10.0, 20.0, CHASE_MIN_DISTANCE_M);
        assert!(((m.eye - fly).length() - CHASE_MIN_DISTANCE_M).abs() < 1e-9);
        let km = chase_pose(fly, FWD, UP, 0.0, 20.0, CHASE_MIN_DISTANCE_M / 1000.0);
        assert!(((km.eye - fly).length() - 0.06).abs() < 1e-12);
    }

    #[test]
    fn heading_is_projected_onto_the_horizon() {
        let tilted = DVec3::new(0.0, -0.5, -1.0);
        let a = chase_pose(DVec3::ZERO, tilted, UP, 400.0, 20.0, 1.0);
        let b = chase_pose(DVec3::ZERO, FWD, UP, 400.0, 20.0, 1.0);
        assert!((a.eye - b.eye).length() < 1e-9);
    }

    #[test]
    fn look_pitch_sets_the_view_angle_below_the_horizontal() {
        let fly = DVec3::new(0.0, 500.0, 0.0);
        let at_fly = chase_pose(fly, FWD, UP, 800.0, CHASE_ELEVATION_DEG, 1.0);
        assert!((at_fly.target - fly).length() < 1e-9);
        for pitch in [10.0, 45.0, CHASE_GLOBE_TOP_PITCH_DEG] {
            let p = chase_pose(fly, FWD, UP, 800.0, pitch, 1.0);
            let v = p.target - p.eye;
            let below = (-v.y).atan2(-v.z).to_degrees();
            assert!((below - pitch).abs() < 1e-9, "{below} vs {pitch}");
            // The target stays on the vertical line through the fly.
            assert!((p.target.x - fly.x).abs() < 1e-9 && (p.target.z - fly.z).abs() < 1e-9);
        }
    }

    #[test]
    fn the_fly_keeps_its_screen_size_across_heights() {
        let vfov = 45f64.to_radians();
        for agl in [150.0, 8_000.0, 60_000.0, 300_000.0] {
            let p = chase_pose(
                DVec3::new(0.0, agl, 0.0),
                FWD,
                UP,
                agl,
                20.0,
                CHASE_MIN_DISTANCE_M,
            );
            let d = (p.eye - DVec3::new(0.0, agl, 0.0)).length();
            let body = fly_scale(d, vfov);
            let fraction = body / (2.0 * d * (vfov / 2.0).tan());
            assert!((fraction - FLY_SCREEN_FRACTION).abs() < 0.01 * FLY_SCREEN_FRACTION);
        }
    }

    #[test]
    fn the_eye_rises_over_a_ridge_behind_the_fly() {
        let fly = DVec3::new(0.0, 500.0, 0.0);
        let pose = chase_pose(fly, FWD, UP, 1000.0, 20.0, CHASE_MIN_DISTANCE_M);
        assert!(pose.eye.y < 2000.0, "unlifted eye starts below the ridge");
        let ridge = |p: DVec3| if p.z > 10.0 { 2000.0 } else { 0.0 };
        let lifted = lift_above_ground(pose, ridge, 50.0);
        assert!(lifted.eye.y >= ridge(lifted.eye) + 50.0);
        assert_eq!(lifted.target, pose.target);
        assert_eq!(lifted.up, pose.up);
    }

    #[test]
    fn a_clear_eye_is_left_alone() {
        let pose = chase_pose(DVec3::new(0.0, 500.0, 0.0), FWD, UP, 1000.0, 20.0, 60.0);
        assert_eq!(lift_above_ground(pose, |_| 0.0, 50.0), pose);
    }

    #[test]
    fn lifting_pulls_the_eye_in_toward_the_fly_at_constant_range() {
        // Ground rises steeply toward the camera: the eye must climb, and it keeps its
        // range to the target by closing the horizontal gap.
        let fly = DVec3::new(0.0, 500.0, 0.0);
        let pose = chase_pose(fly, FWD, UP, 1000.0, 20.0, 60.0);
        let slope = |p: DVec3| (p.z * 2.0).max(0.0);
        let lifted = lift_above_ground(pose, slope, 10.0);
        assert!(lifted.eye.y >= slope(lifted.eye) + 10.0);
        assert!(lifted.eye.y > pose.eye.y);
        assert!(lifted.eye.z < pose.eye.z);
        let range = |p: &ChasePose| (p.eye - p.target).length();
        assert!((range(&lifted) - range(&pose)).abs() < 1e-6);
    }

    #[test]
    fn fly_scale_is_linear_in_distance_and_matches_the_formula() {
        let vfov = 1.0;
        let s = fly_scale(100.0, vfov);
        assert!((s - 2.0 * 100.0 * 0.5f64.tan() * FLY_SCREEN_FRACTION).abs() < 1e-12);
        assert!((fly_scale(200.0, vfov) - 2.0 * s).abs() < 1e-12);
    }

    #[test]
    fn the_elevation_sets_the_eye_and_the_fly_sits_the_difference_below_centre() {
        let fly = DVec3::new(0.0, 500.0, 0.0);
        for (elev, look) in [(20.0, 15.0), (45.0, 40.0), (75.0, 70.0), (85.0, 60.0)] {
            let p = chase_pose_with_elevation(fly, FWD, UP, 800.0, elev, look, 1.0);
            let back = p.eye - fly;
            assert!(((back).length() - 400.0).abs() < 1e-9);
            let rise = back.y.atan2(back.z).to_degrees();
            assert!((rise - elev).abs() < 1e-9, "{rise} vs {elev}");
            let v = (p.target - p.eye).normalize();
            let to_fly = (fly - p.eye).normalize();
            let below = v.angle_between(to_fly).to_degrees();
            assert!((below - (elev - look)).abs() < 1e-9, "{below}");
        }
        // `chase_pose` is the fixed-elevation case.
        let a = chase_pose(fly, FWD, UP, 800.0, 33.0, 1.0);
        let b = chase_pose_with_elevation(fly, FWD, UP, 800.0, CHASE_ELEVATION_DEG, 33.0, 1.0);
        assert_eq!(a, b);
    }

    #[test]
    fn the_globe_look_rises_from_the_dive_to_the_top() {
        let dive = GLOBE_CHASE_DIVE_LOOK_DEG;
        assert!((globe_look_pitch_deg(DIVE_ALTITUDE_KM) - dive).abs() < 1e-12);
        assert!((globe_look_pitch_deg(GLOBE_MIN_ALTITUDE_KM) - dive).abs() < 1e-12);
        assert!(
            (globe_look_pitch_deg(GLOBE_MAX_ALTITUDE_KM) - CHASE_GLOBE_TOP_PITCH_DEG).abs() < 1e-12
        );
        let (lo, hi) = (GLOBE_FRAMING_LOW_KM.ln(), GLOBE_MAX_ALTITUDE_KM.ln());
        let mut prev = dive;
        for i in 1..100 {
            let alt = (lo + (hi - lo) * f64::from(i) / 100.0).exp();
            let p = globe_look_pitch_deg(alt);
            assert!(p > prev, "{alt} km: {p} <= {prev}");
            prev = p;
        }
        // Smoothstep in ln(altitude): halfway in ln is halfway in pitch.
        let mid = ((lo + hi) / 2.0).exp();
        let half = (dive + CHASE_GLOBE_TOP_PITCH_DEG) / 2.0;
        assert!((globe_look_pitch_deg(mid) - half).abs() < 1e-9);
        // The eye rises from the dive to the top on the same curve: behind the fly
        // at every altitude, never overhead.
        let elevation = globe_chase_elevation_deg;
        assert!((elevation(GLOBE_MIN_ALTITUDE_KM) - GLOBE_CHASE_DIVE_ELEVATION_DEG).abs() < 1e-12);
        assert!((elevation(DIVE_ALTITUDE_KM) - GLOBE_CHASE_DIVE_ELEVATION_DEG).abs() < 1e-12);
        assert!((elevation(GLOBE_MAX_ALTITUDE_KM) - GLOBE_CHASE_TOP_ELEVATION_DEG).abs() < 1e-12);
        let half_elevation = (GLOBE_CHASE_DIVE_ELEVATION_DEG + GLOBE_CHASE_TOP_ELEVATION_DEG) / 2.0;
        assert!((elevation(mid) - half_elevation).abs() < 1e-9);
        // At the dive the fly sits 5° below the centre, as in a region; at the top above it,
        // where the look centres the globe.
        assert!(
            (globe_fly_below_centre_deg(DIVE_ALTITUDE_KM) - CHASE_FLY_BELOW_CENTRE_DEG).abs()
                < 1e-12
        );
        assert!(globe_fly_below_centre_deg(GLOBE_MAX_ALTITUDE_KM) < -10.0);
    }

    #[test]
    fn the_globe_chase_stays_behind_the_fly() {
        // Owner, M3 Task 14 ("A: globe centred"): at every altitude, heading and drag offset
        // (past its range too, which the pose clamps) the eye is behind the fly, at most
        // GLOBE_CHASE_MAX_ELEVATION_DEG up (never overhead), and the look stays short of
        // straight down.
        const { assert!(GLOBE_CHASE_MAX_ELEVATION_DEG <= 80.0) };
        let (lo, hi) = (GLOBE_MIN_ALTITUDE_KM.ln(), GLOBE_MAX_ALTITUDE_KM.ln());
        for i in 0..=24 {
            let alt = (lo + (hi - lo) * f64::from(i) / 24.0).exp();
            let (low, high) = globe_look_offset_range(alt);
            assert!(low < 0.0 && high >= 0.0, "{alt} km: {low}..{high}");
            let base = globe_chase_elevation_deg(alt);
            assert!(
                (GLOBE_CHASE_DIVE_ELEVATION_DEG..=GLOBE_CHASE_TOP_ELEVATION_DEG).contains(&base),
                "{alt}: {base}"
            );
            for mut f in flights() {
                f.altitude_km = alt;
                for k in 0..=16 {
                    let offset = -100.0 + 200.0 * f64::from(k) / 16.0;
                    let p = globe_chase_pose(&f, offset);
                    let back = p.eye - f.position_km();
                    let d = back.length();
                    let rise = back.dot(f.up()).atan2(-back.dot(f.heading)).to_degrees();
                    assert!(
                        rise <= GLOBE_CHASE_MAX_ELEVATION_DEG + 1e-6,
                        "{alt} km, offset {offset}: eye {rise}° up"
                    );
                    // Behind along the heading by at least the steepest eye's share.
                    let behind = -back.dot(f.heading);
                    assert!(
                        behind >= d * GLOBE_CHASE_MAX_ELEVATION_DEG.to_radians().cos() - 1e-6,
                        "{alt} km, offset {offset}: {behind} of {d} km behind"
                    );
                    let v = (p.target - p.eye).normalize();
                    let look = -v.dot(f.up()).asin().to_degrees();
                    assert!(
                        look <= GLOBE_CHASE_MAX_LOOK_DEG + 1e-6,
                        "{alt} km, offset {offset}: looking {look}° down"
                    );
                }
            }
        }
    }

    fn flights() -> Vec<GlobeFlight> {
        let mut out = Vec::new();
        for i in 0..64 {
            let a = std::f64::consts::TAU * f64::from(i) / 64.0;
            let mut f =
                GlobeFlight::start(-70.0 + 140.0 * f64::from(i) / 63.0, 3.0 * a.to_degrees());
            let east = f.dir.cross(f.heading);
            f.heading = (f.heading * a.cos() + east * a.sin()).normalize();
            out.push(f);
        }
        out
    }

    #[test]
    fn the_camera_stays_within_two_and_three_quarter_radii() {
        // 64 headings, and look pitches across the drag's whole range (and beyond, which the
        // pose clamps), at the top altitude and on the way down.
        for alt in [
            GLOBE_MAX_ALTITUDE_KM,
            4_000.0,
            DIVE_ALTITUDE_KM,
            GLOBE_MIN_ALTITUDE_KM,
        ] {
            let (lo, hi) = globe_look_offset_range(alt);
            assert!(lo < 0.0 && hi >= 0.0, "{alt}: {lo}..{hi}");
            for mut f in flights() {
                f.altitude_km = alt;
                for k in 0..=16 {
                    let offset = -100.0 + 200.0 * f64::from(k) / 16.0;
                    let p = globe_chase_pose(&f, offset);
                    let r = p.eye.length();
                    assert!(
                        r <= GLOBE_MAX_CAMERA_DISTANCE_KM + 1e-6,
                        "{alt} km, offset {offset}: eye at {r} km"
                    );
                    // Outside the fly's altitude, and above its horizon.
                    assert!(r > EARTH_RADIUS_KM + alt, "{alt} km, offset {offset}: {r}");
                }
            }
        }
    }

    #[test]
    fn the_globe_drag_offset_keeps_the_eye_between_its_limits() {
        for alt in [
            GLOBE_MIN_ALTITUDE_KM,
            DIVE_ALTITUDE_KM,
            3_000.0,
            GLOBE_MAX_ALTITUDE_KM,
        ] {
            let (lo, hi) = globe_look_offset_range(alt);
            let base = globe_chase_elevation_deg(alt);
            assert!(
                (base + lo - globe_chase_lowest_elevation_deg(alt)).abs() < 1e-9,
                "{alt}"
            );
            assert!(base + hi <= GLOBE_CHASE_MAX_ELEVATION_DEG + 1e-9, "{alt}");
            assert!(
                globe_look_pitch_deg(alt) + hi <= GLOBE_CHASE_MAX_LOOK_DEG + 1e-9,
                "{alt}"
            );
            // At the bottom of the drag the fly sits where the altitude puts it in the view (the
            // drag moves the eye and the look together); at the top the look may have stopped
            // at the globe's limb, which leaves the fly higher, but no higher than GLOBE_FLY_HIGHEST_IN_VIEW.
            let fly_below = globe_fly_below_centre_deg(alt);
            let f = GlobeFlight {
                altitude_km: alt,
                ..GlobeFlight::start(10.0, 20.0)
            };
            for offset in [lo, hi] {
                let p = globe_chase_pose(&f, offset);
                let v = (p.target - p.eye).normalize();
                let to_fly = (f.position_km() - p.eye).normalize();
                let below = v.angle_between(to_fly).to_degrees();
                // The view angle is unsigned: the fly may sit above the centre.
                if offset == hi {
                    assert!((below - fly_below.abs()).abs() < 1e-6, "{alt}: {below}");
                } else {
                    assert!(
                        below <= globe_fly_max_above_centre_deg() + 1e-6,
                        "{alt}: {below}"
                    );
                }
                let back = p.eye - f.position_km();
                let rise = back.dot(f.up()).atan2(-back.dot(f.heading)).to_degrees();
                assert!((rise - (base + offset)).abs() < 1e-6, "{alt}: {rise}");
            }
            // Past the limits the pose clamps.
            assert_eq!(globe_chase_pose(&f, hi + 30.0), globe_chase_pose(&f, hi));
            assert_eq!(globe_chase_pose(&f, lo - 30.0), globe_chase_pose(&f, lo));
        }
    }

    /// The view's centre ray from `p` meets the globe (the limb at or above the centre: the
    /// globe fills at least the lower half of the view), and how far above the view's centre
    /// the fly is seen (degrees, negative below).
    fn globe_view_framing(p: &ChasePose, f: &GlobeFlight) -> (bool, f64) {
        let v = (p.target - p.eye).normalize();
        // Closest approach of the centre ray to the globe's centre.
        let along = -p.eye.dot(v);
        let miss = (p.eye + v * along.max(0.0)).length();
        let hits = along > 0.0 && miss <= EARTH_RADIUS_KM * (1.0 + 1e-9);
        let to_fly = (f.position_km() - p.eye).normalize();
        let side = v.cross(f.up()).normalize();
        let view_up = side.cross(v);
        let above = to_fly.dot(view_up).atan2(to_fly.dot(v)).to_degrees();
        (hits, above)
    }

    #[test]
    fn dragged_up_the_globe_keeps_the_lower_half_of_the_view() {
        // Owner, 2026-12-08: tilting up on the globe slid most of it out of the view. Now, at
        // every altitude and every drag across the range (and past it, which the pose clamps),
        // the view's centre ray still meets the globe and the fly stays in the view, no higher
        // than GLOBE_FLY_HIGHEST_IN_VIEW of its height.
        let room = globe_fly_max_above_centre_deg();
        let (lo, hi) = (GLOBE_MIN_ALTITUDE_KM.ln(), GLOBE_MAX_ALTITUDE_KM.ln());
        for i in 0..=24 {
            let alt = (lo + (hi - lo) * f64::from(i) / 24.0).exp();
            let (low, high) = globe_look_offset_range(alt);
            for f in flights().into_iter().step_by(7) {
                let f = GlobeFlight {
                    altitude_km: alt,
                    ..f
                };
                for k in -4..=44 {
                    let offset = low + (high - low) * f64::from(k) / 40.0;
                    let p = globe_chase_pose(&f, offset);
                    let (hits, above) = globe_view_framing(&p, &f);
                    assert!(
                        hits,
                        "{alt:.0} km, drag {offset:.1}: the view misses the globe"
                    );
                    assert!(
                        above <= room + 1e-6,
                        "{alt:.0} km, drag {offset:.1}: the fly {above:.2}° above centre"
                    );
                }
            }
        }
    }

    #[test]
    fn near_the_dive_the_drag_up_keeps_its_whole_range() {
        // The slide replaces the cap low down: at the dive the eye still drags down to the
        // region's 15°, as before; only higher up does the fly's place in the view stop it, at
        // about 42° at the top.
        for alt in [GLOBE_MIN_ALTITUDE_KM, DIVE_ALTITUDE_KM, 1_000.0] {
            let low = globe_chase_lowest_elevation_deg(alt);
            assert!(
                (low - GLOBE_CHASE_MIN_ELEVATION_DEG).abs() < 1e-9,
                "{alt}: {low}"
            );
        }
        let top = globe_chase_lowest_elevation_deg(GLOBE_MAX_ALTITUDE_KM);
        assert!((40.0..50.0).contains(&top), "{top}");
        // Rising with altitude, so a climb only ever lifts a dragged-down eye.
        let mut last = 0.0;
        for i in 0..=60 {
            let alt = GLOBE_MIN_ALTITUDE_KM
                + (GLOBE_MAX_ALTITUDE_KM - GLOBE_MIN_ALTITUDE_KM) * f64::from(i) / 60.0;
            let low = globe_chase_lowest_elevation_deg(alt);
            assert!(low >= last - 1e-9, "{alt}: {low} < {last}");
            last = low;
        }
    }

    #[test]
    fn the_look_follows_the_drag_until_the_limb_then_the_eye_slides() {
        // Small drags move the eye and the look together, as before; past the limb the look
        // holds the globe's limb at the view's centre while the eye keeps going down. Both
        // stay continuous in the drag.
        for alt in [DIVE_ALTITUDE_KM, 2_000.0, 4_289.0, GLOBE_MAX_ALTITUDE_KM] {
            let (lo, hi) = globe_look_offset_range(alt);
            let (e0, l0) = globe_view_pitches_deg(alt, 0.0);
            assert!((e0 - globe_chase_elevation_deg(alt)).abs() < 1e-12);
            assert!((l0 - globe_look_pitch_deg(alt)).abs() < 1e-12);
            let (mut last_e, mut last_l) = globe_view_pitches_deg(alt, lo);
            let mut slid = false;
            for k in 1..=400 {
                let offset = lo + (hi - lo) * f64::from(k) / 400.0;
                let (e, l) = globe_view_pitches_deg(alt, offset);
                let step = (hi - lo) / 400.0;
                assert!(
                    (e - last_e - step).abs() < 1e-9,
                    "{alt}: eye {last_e} -> {e}"
                );
                assert!(
                    l >= last_l - 1e-9 && l - last_l <= step + 1e-6,
                    "{alt}: {last_l} -> {l}"
                );
                let limb = globe_limb_below_horizon_deg(alt, e);
                assert!(
                    l >= limb - 1e-9,
                    "{alt}, {offset}: look {l} above the limb {limb}"
                );
                if (l - limb).abs() < 1e-9 && offset < 0.0 {
                    slid = true;
                }
                (last_e, last_l) = (e, l);
            }
            assert!(slid, "{alt}: the look never stopped at the limb");
        }
    }

    #[test]
    fn at_the_top_the_globe_fills_the_view_ahead() {
        // The view looks (nearly) at the globe's centre, and the eye sits behind the fly.
        for f in flights() {
            let f = GlobeFlight {
                altitude_km: GLOBE_MAX_ALTITUDE_KM,
                ..f
            };
            let p = globe_chase_pose(&f, 0.0);
            let look = (p.target - p.eye).normalize();
            assert!(look.dot(-p.eye.normalize()) > 0.99, "{p:?}");
            // Behind the fly, looking ahead and down past it.
            let back = p.eye - f.position_km();
            assert!(-back.dot(f.heading) > 0.3 * back.length(), "{p:?}");
            assert!(look.dot(f.heading) > 0.0);
        }
    }

    #[test]
    fn an_eye_straight_over_the_fly_still_has_a_view_direction() {
        // At 90° elevation the eye is on the fly's vertical line: the target must still sit a
        // well-conditioned distance along the view ray (not on the eye).
        let fly = DVec3::new(0.0, 14_653.0, 0.0);
        let p = chase_pose_with_elevation(fly, FWD, UP, 8_282.0, 90.0, 85.0, 1.0);
        let v = p.target - p.eye;
        assert!(v.length() > 100.0, "{p:?}");
        let v = v.normalize();
        let below = (-v.y).atan2(-v.z).to_degrees();
        assert!((below - 85.0).abs() < 1e-9, "{below}");
        let to_fly = (fly - p.eye).normalize();
        assert!((v.angle_between(to_fly).to_degrees() - 5.0).abs() < 1e-9);
    }
}

/// The chase's invariants over generated poses (the examples above pin particular values).
#[cfg(test)]
mod properties {
    use super::*;
    use crate::flight::globe::GLOBE_MIN_ALTITUDE_KM;
    use proptest::prelude::*;

    fn unit() -> impl Strategy<Value = DVec3> {
        (-1.0f64..1.0, -1.0f64..1.0, -1.0f64..1.0).prop_filter_map("a direction", |(x, y, z)| {
            DVec3::new(x, y, z).try_normalize()
        })
    }

    /// An up and a forward that is not along it (the near-vertical case has its own example).
    fn up_and_forward() -> impl Strategy<Value = (DVec3, DVec3)> {
        (unit(), unit()).prop_filter("forward off the vertical", |(up, fwd)| {
            up.dot(*fwd).abs() < 0.99
        })
    }

    /// A height above the ground: often negative, zero, NaN or infinite (a fly a moment under
    /// the drawn ground, a bad sample), otherwise up to the globe's.
    fn agl() -> impl Strategy<Value = f64> {
        prop_oneof![
            6 => -10.0f64..10_000.0,
            2 => 0.0f64..1.0e7,
            1 => Just(0.0),
            1 => Just(f64::NAN),
            1 => Just(f64::INFINITY),
            1 => Just(f64::NEG_INFINITY),
        ]
    }

    /// A globe flight anywhere, heading anywhere along the surface.
    fn flight() -> impl Strategy<Value = GlobeFlight> {
        (
            unit(),
            unit(),
            GLOBE_MIN_ALTITUDE_KM..=GLOBE_MAX_ALTITUDE_KM,
        )
            .prop_filter_map("a heading along the surface", |(dir, h, altitude_km)| {
                let heading = (h - dir * h.dot(dir)).try_normalize()?;
                Some(GlobeFlight {
                    dir,
                    heading,
                    altitude_km,
                })
            })
    }

    proptest! {
        /// Never nearer than `CHASE_NEAR_M`, whatever the height says, and never nearer for a
        /// higher fly.
        #[test]
        fn the_chase_distance_is_floored_and_never_shrinks_with_height(a in agl(), b in agl()) {
            prop_assert!(chase_distance_m(a) >= CHASE_NEAR_M, "{a}");
            if a <= b {
                prop_assert!(chase_distance_m(a) <= chase_distance_m(b), "{a} {b}");
            }
        }

        /// The eye sits behind the fly and above it, in the vertical plane of its heading, at
        /// the chase distance; only the heading's horizontal part matters; and the view drops
        /// below the horizontal by the look pitch.
        #[test]
        fn the_eye_is_behind_and_above_at_the_chase_distance(
            fly in (-1.0e6f64..1.0e6, -1.0e6f64..1.0e6, -1.0e6f64..1.0e6),
            (up, forward) in up_and_forward(),
            agl in 0.0f64..1.0e6,
            pitch in -80.0f64..80.0,
            min_distance in 0.01f64..100.0,
        ) {
            let fly = DVec3::new(fly.0, fly.1, fly.2);
            let p = chase_pose(fly, forward, up, agl, pitch, min_distance);
            let fwd = (forward - up * forward.dot(up)).normalize();
            let back = p.eye - fly;
            let d = min_distance.max(CHASE_DISTANCE_PER_AGL * agl);
            let tol = 1e-9 * (1.0 + fly.length() + d);
            prop_assert!((back.length() - d).abs() <= tol, "{} vs {d}", back.length());
            prop_assert!(back.dot(fwd) < 0.0);
            prop_assert!(back.dot(up) > 0.0);
            prop_assert!(back.dot(up.cross(fwd)).abs() <= tol);
            let level = chase_pose(fly, fwd, up, agl, pitch, min_distance);
            prop_assert!((p.eye - level.eye).length() <= tol);
            let view = p.target - p.eye;
            let below = (-view.dot(up)).atan2(view.dot(fwd)).to_degrees();
            prop_assert!((below - pitch).abs() < 1e-6, "{below} vs {pitch}");
        }

        /// Whatever the altitude, heading and drag, the globe's camera stays outside the fly's
        /// own sphere and inside `GLOBE_MAX_CAMERA_DISTANCE_KM`, behind the fly.
        #[test]
        fn the_globe_camera_stays_between_the_fly_and_its_cap(
            f in flight(),
            offset in -200.0f64..200.0,
        ) {
            let p = globe_chase_pose(&f, offset);
            let r = p.eye.length();
            prop_assert!(r <= GLOBE_MAX_CAMERA_DISTANCE_KM + 1e-6, "{r}");
            prop_assert!(r > EARTH_RADIUS_KM + f.altitude_km, "{r}");
            prop_assert!((p.eye - f.position_km()).dot(f.heading) < 0.0);
            let d = (p.eye - f.position_km()).length();
            let want = globe_chase_distance_km(f.altitude_km);
            prop_assert!((d - want).abs() <= 1e-9 * want, "{d} vs {want}");
        }

        /// At the bottom of the drag the eye sits at the lowest elevation the altitude allows; at
        /// the top it is no higher than the highest, the look no steeper than the steepest, and
        /// one of those limits or the camera distance cap stops it.
        #[test]
        fn the_drag_ends_at_the_elevation_and_look_limits(
            altitude_km in 0.0f64..=GLOBE_MAX_ALTITUDE_KM,
        ) {
            let (lo, hi) = globe_look_offset_range(altitude_km);
            let base = globe_chase_elevation_deg(altitude_km);
            prop_assert!(
                (base + lo - globe_chase_lowest_elevation_deg(altitude_km)).abs() < 1e-9,
                "{lo}"
            );
            prop_assert!(
                globe_chase_lowest_elevation_deg(altitude_km) >= GLOBE_CHASE_MIN_ELEVATION_DEG,
                "{lo}"
            );
            prop_assert!(base + hi <= GLOBE_CHASE_MAX_ELEVATION_DEG + 1e-9, "{hi}");
            let look = globe_look_pitch_deg(altitude_km) + hi;
            prop_assert!(look <= GLOBE_CHASE_MAX_LOOK_DEG + 1e-9, "{look}");
            let (r, d) = (EARTH_RADIUS_KM + altitude_km, globe_chase_distance_km(altitude_km));
            let e = (base + hi).to_radians();
            let eye_r = (r * r + 2.0 * r * d * e.sin() + d * d).sqrt();
            let cap = GLOBE_MAX_CAMERA_DISTANCE_KM;
            prop_assert!(
                (base + hi - GLOBE_CHASE_MAX_ELEVATION_DEG).abs() < 1e-9
                    || (look - GLOBE_CHASE_MAX_LOOK_DEG).abs() < 1e-9
                    || (eye_r - cap).abs() < 1e-9 * cap,
                "{hi} stops short of every limit"
            );
        }

        /// The drag's range is ordered and finite for any altitude, even a nonsense one.
        #[test]
        fn the_look_offset_range_is_ordered(altitude_km in any::<f64>()) {
            let (lo, hi) = globe_look_offset_range(altitude_km);
            prop_assert!(lo.is_finite() && hi.is_finite() && lo <= hi, "{lo} {hi}");
        }

        /// A lifted eye clears the ground by the clearance, at the same range from the same
        /// target; an eye already clear is left alone.
        #[test]
        fn lifting_clears_the_ground_and_keeps_the_view(
            fly_y in 0.0f64..5_000.0,
            agl in 0.0f64..5_000.0,
            ridge_at in -2_000.0f64..2_000.0,
            ridge_m in 0.0f64..10_000.0,
            clearance in 0.0f64..100.0,
        ) {
            let fly = DVec3::new(0.0, fly_y, 0.0);
            let pose = chase_pose(fly, DVec3::NEG_Z, DVec3::Y, agl, 20.0, CHASE_MIN_DISTANCE_M);
            let ground = |p: DVec3| if p.z > ridge_at { ridge_m } else { 0.0 };
            let lifted = lift_above_ground(pose, ground, clearance);
            prop_assert!(lifted.eye.y >= ground(lifted.eye) + clearance - 1e-6);
            prop_assert_eq!(lifted.target, pose.target);
            prop_assert_eq!(lifted.up, pose.up);
            if pose.eye.y >= ground(pose.eye) + clearance {
                prop_assert_eq!(lifted.eye, pose.eye);
            }
        }

        /// Over level ground an eye below the clearance swings up about the target to exactly
        /// the clearance, keeping its range and its side of the target; when the range cannot
        /// reach that high, it rises straight above the target.
        #[test]
        fn lifting_over_level_ground_swings_the_eye_up_at_its_range(
            (fly_x, fly_y, fly_z) in (-1.0e4f64..1.0e4, -1_000.0f64..5_000.0, -1.0e4f64..1.0e4),
            agl in 0.0f64..5_000.0,
            pitch in -10.0f64..60.0,
            ground_m in -1_000.0f64..6_000.0,
            clearance in 0.0f64..100.0,
        ) {
            let fly = DVec3::new(fly_x, fly_y, fly_z);
            let pose = chase_pose(fly, DVec3::NEG_Z, DVec3::Y, agl, pitch, CHASE_MIN_DISTANCE_M);
            let lifted = lift_above_ground(pose, |_| ground_m, clearance);
            let need = ground_m + clearance;
            if pose.eye.y >= need {
                prop_assert_eq!(lifted, pose);
            } else {
                let tol = 1e-9 * (1.0 + need.abs() + fly.length() + agl);
                prop_assert!((lifted.eye.y - need).abs() <= tol, "{} vs {need}", lifted.eye.y);
                let range = (pose.eye - pose.target).length();
                let rise = need - pose.target.y;
                let off = lifted.eye - pose.target;
                prop_assert!((off.length() - range.max(rise)).abs() <= 1e-6 * (1.0 + range), "{off}");
                prop_assert!(off.x.abs() <= tol && off.z >= -tol, "{off}");
                if rise < range - 1e-6 {
                    prop_assert!(off.z > 0.0, "{off}");
                }
            }
        }

        /// However the ground rises towards the target, so that every swing inward meets
        /// higher ground (gently, so the swings close in on it more slowly than the loop
        /// runs), the eye ends clear of the ground beneath it.
        #[test]
        fn lifting_ends_clear_of_ground_rising_towards_the_target(
            agl in 0.0f64..5_000.0,
            peak_m in 0.0f64..20_000.0,
            slope in prop_oneof![0.0f64..1.0, 0.0f64..100.0],
            clearance in 0.0f64..100.0,
        ) {
            let pose = chase_pose(DVec3::ZERO, DVec3::NEG_Z, DVec3::Y, agl, 20.0, CHASE_MIN_DISTANCE_M);
            let target = pose.target;
            let ground = |p: DVec3| {
                let off = p - target;
                peak_m - slope * off.x.hypot(off.z)
            };
            let lifted = lift_above_ground(pose, ground, clearance);
            let short = ground(lifted.eye) + clearance - lifted.eye.y;
            prop_assert!(short <= 1e-9, "{short}");
        }

        /// The fly's drawn size is proportional to its distance (so its screen size is fixed).
        #[test]
        fn fly_scale_is_linear_in_distance(
            d in 0.0f64..1.0e7,
            k in 0.0f64..100.0,
            vfov in 0.1f64..3.0,
        ) {
            let (a, b) = (fly_scale(k * d, vfov), k * fly_scale(d, vfov));
            prop_assert!((a - b).abs() <= 1e-9 * (1.0 + b.abs()));
        }
    }
}
