//! The chase camera for the fly, in one world's units (m in regions, km on the globe).

use super::altitudes::*;
use super::cloud::smoothstep;
use super::globe::GlobeFlight;
use bevy_math::DVec3;

/// How far below the view's centre the underwater nymph sits (degrees): `orbit_elevation_deg`
/// keeps this offset when tilting under water.
pub const CHASE_FLY_BELOW_CENTRE_DEG: f64 = 5.0;
/// The chase view's look-down pitch at the region's start pitch (degrees): equal to
/// [`CHASE_ELEVATION_DEG`], so `FlyState::pitch` matches the look pitch directly with zero offset.
pub const CHASE_START_LOOK_DEG: f64 = CHASE_ELEVATION_DEG;
/// The lowest a tilt of the view brings the region's eye outdoors (degrees above the fly's
/// horizon): level with the fly when directly behind pointing straight ahead.
pub const CHASE_LOWEST_ELEVATION_DEG: f64 = 0.0;
/// Looking up further than this (degrees above the horizontal), which only a roof allows, the
/// region's eye sinks below the fly...
pub const CHASE_SINK_FROM_DEG: f64 = 5.0;
/// ...and this many degrees of tilt later it is back on the tilt's own circle round the fly.
pub const CHASE_SINK_OVER_DEG: f64 = 20.0;
/// The chase camera looking directly behind the fly along the horizon (0°).
pub const CHASE_BEHIND_DEG: f64 = 0.0;
/// The chase camera looking directly overhead (90° down through the fly toward Earth's centre).
pub const CHASE_OVERHEAD_DEG: f64 = 90.0;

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
/// on the vertical line through the fly that the eye sees at that pitch when the eye is well back
/// from the fly; near overhead it stays `d` out along the view ray. `pose.up` is the
/// singularity-free camera up vector in the `(fwd, world_up)` plane.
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
/// centre.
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
/// region passes [`chase_distance_m`] (M4 Task 11). Singularity-free across
/// `look_pitch_deg ∈ [-90°, 90°]`, including exact 90° straight down.
pub fn chase_pose_at(
    fly: DVec3,
    forward: DVec3,
    up: DVec3,
    d: f64,
    elevation_deg: f64,
    look_pitch_deg: f64,
) -> ChasePose {
    let world_up = up.try_normalize().unwrap_or(DVec3::Y);
    let horizontal = forward - world_up * forward.dot(world_up);
    let fwd = if horizontal.length_squared() > forward.length_squared() * 1e-24 {
        horizontal.normalize()
    } else {
        world_up.any_orthonormal_vector()
    };
    let elev = elevation_deg.to_radians();
    let eye = fly - fwd * (d * elev.cos()) + world_up * (d * elev.sin());
    let look = look_pitch_deg.to_radians();
    let view_dir = fwd * look.cos() - world_up * look.sin();
    // Target on the fly's vertical line when well behind it; distance `d` when near overhead
    // (so target == fly when elev == look == 90°).
    let dist = if elev.cos().abs() > 0.25 && look.cos().abs() > 0.25 {
        d * elev.cos() / look.cos()
    } else {
        d
    };
    let target = eye + view_dir * dist;
    // Singularity-free camera up in the (fwd, world_up) plane: world_up at look=0°,
    // smoothly tilting to +fwd at look=90°, zero roll everywhere.
    let cam_up = fwd * look.sin() + world_up * look.cos();
    ChasePose {
        eye,
        target,
        up: cam_up,
    }
}

/// The eye's elevation above the fly's horizon (degrees) that shows the underwater nymph
/// [`CHASE_FLY_BELOW_CENTRE_DEG`] below the centre of a view looking `look_deg` below the
/// horizontal.
pub fn orbit_elevation_deg(look_deg: f64) -> f64 {
    look_deg + CHASE_FLY_BELOW_CENTRE_DEG
}

/// The region chase eye's elevation above the fly's horizon (degrees) for a view looking
/// `look_deg` below the horizontal. For `look_deg >= 0°` the eye sits directly opposite the
/// view ray (`elevation == look`), looking straight through the fly from `0°` straight ahead to
/// `90°` straight down. Outdoors (`look_deg >= -5°`) the eye never drops below
/// [`CHASE_LOWEST_ELEVATION_DEG`] (`0°`). Under a roof, past `-5°`, the eye sinks down to catch
/// the tilt up over [`CHASE_SINK_OVER_DEG`].
pub fn region_chase_elevation_deg(look_deg: f64) -> f64 {
    let outdoors = look_deg.max(-CHASE_SINK_FROM_DEG);
    let kept_up = (CHASE_LOWEST_ELEVATION_DEG - outdoors).max(0.0);
    let sunk = ((-look_deg - CHASE_SINK_FROM_DEG) / CHASE_SINK_OVER_DEG).clamp(0.0, 1.0);
    look_deg + kept_up * (1.0 - sunk)
}

/// Maximum motion-driven look-down pitch (degrees in `[0°, 90°]`) at `agl_m`: `0°` directly behind
/// at and below [`CHASE_LOW_BEHIND_MAX_AGL_M`] (10 m), `90°` directly overhead at and above
/// [`CHASE_LOW_OVERHEAD_MIN_AGL_M`] (25 m), and smoothly blended with `smoothstep` between them in
/// both directions.
pub fn low_altitude_max_look_pitch_deg(agl_m: f64) -> f64 {
    if !agl_m.is_finite() {
        return CHASE_OVERHEAD_DEG;
    }
    let t = smoothstep(
        CHASE_LOW_BEHIND_MAX_AGL_M,
        CHASE_LOW_OVERHEAD_MIN_AGL_M,
        agl_m,
    );
    CHASE_BEHIND_DEG + (CHASE_OVERHEAD_DEG - CHASE_BEHIND_DEG) * t
}

/// The baseline look-down pitch (degrees in `[0°, 90°]`) for level and ascending forward
/// cruising (and level reversing) at `agl_m`: `0°` directly behind at and below
/// [`CHASE_LEVEL_BEHIND_MAX_AGL_M`] (100 m), `90°` directly overhead at and above
/// [`CHASE_OVERHEAD_MIN_AGL_M`] (800 m), and smoothly blended with `smoothstep` between them in
/// both directions.
pub fn level_look_pitch_deg(agl_m: f64) -> f64 {
    if !agl_m.is_finite() {
        return CHASE_BEHIND_DEG;
    }
    let t = smoothstep(
        CHASE_LEVEL_BEHIND_MAX_AGL_M,
        CHASE_OVERHEAD_MIN_AGL_M,
        agl_m,
    );
    CHASE_BEHIND_DEG + (CHASE_OVERHEAD_DEG - CHASE_BEHIND_DEG) * t
}

/// The desired look-down pitch (degrees in `[0°, 90°]`) driven by the fly's altitude (`agl_m`
/// above the surface) and motion in its vertical heading plane (`forward_mps` along heading,
/// `vertical_mps` up), across all region altitudes:
///
/// - Hovering or pure strafing (`|forward| <= EPS && |vertical| <= EPS`), or non-finite velocity:
///   `None` (hold angle).
/// - Cruising forward (`forward > 0`), level or ascending (`vertical >= -EPS`), or reversing at
///   constant altitude (`forward < 0 && |vertical| <= EPS`):
///   `Some(level_look_pitch_deg(agl_m))` (`0°` behind at and below 100 m, smoothly swinging to
///   `90°` overhead between 100 m and 800 m, `90°` overhead at and above 800 m).
/// - Cruising forward (`forward > 0`), descending (`vertical < -EPS`):
///   `(-vertical).atan2(forward).to_degrees()`, capped by [`low_altitude_max_look_pitch_deg`]
///   below 25 m AGL so it smoothly levels out to `0°` by 10 m AGL.
/// - Reversing (`forward < 0`), ascending (`vertical > EPS`):
///   `vertical.atan2(-forward).to_degrees()`, capped by [`low_altitude_max_look_pitch_deg`].
/// - Pure descending, pure ascending, or reversing while descending: `90°` directly overhead at
///   and above [`CHASE_LOW_OVERHEAD_MIN_AGL_M`] (25 m), smoothly transitioning to `0°` directly
///   behind at [`CHASE_LOW_BEHIND_MAX_AGL_M`] (10 m).
pub fn motion_look_pitch_deg(agl_m: f64, forward_mps: f64, vertical_mps: f64) -> Option<f64> {
    const EPS: f64 = 1e-4;
    if !forward_mps.is_finite() || !vertical_mps.is_finite() {
        return None;
    }
    let has_fwd = forward_mps.abs() > EPS;
    let has_vert = vertical_mps.abs() > EPS;
    if !has_fwd && !has_vert {
        return None;
    }
    let raw = if !has_fwd {
        CHASE_OVERHEAD_DEG
    } else if forward_mps > 0.0 {
        if vertical_mps < -EPS {
            (-vertical_mps).atan2(forward_mps).to_degrees()
        } else {
            level_look_pitch_deg(agl_m)
        }
    } else if vertical_mps < -EPS {
        CHASE_OVERHEAD_DEG
    } else if vertical_mps > EPS {
        vertical_mps.atan2(-forward_mps).to_degrees()
    } else {
        level_look_pitch_deg(agl_m)
    };
    Some(raw.min(low_altitude_max_look_pitch_deg(agl_m)))
}

/// The globe camera's look-down pitch (degrees): always directly overhead (90°).
pub fn globe_look_pitch_deg(_altitude_km: f64) -> f64 {
    CHASE_OVERHEAD_DEG
}

/// The globe camera eye's elevation above the fly's horizon (degrees): follows
/// [`region_chase_elevation_deg`] at [`globe_look_pitch_deg`].
pub fn globe_chase_elevation_deg(altitude_km: f64) -> f64 {
    region_chase_elevation_deg(globe_look_pitch_deg(altitude_km))
}

/// How far below the view's centre the globe camera shows the fly (degrees): always dead-centre.
pub fn globe_fly_below_centre_deg(_altitude_km: f64) -> f64 {
    0.0
}

/// The globe chase distance (km) at `altitude_km`: as [`chase_pose`] reckons it, with the
/// floor in kilometres (ruling P1).
pub fn globe_chase_distance_km(altitude_km: f64) -> f64 {
    (CHASE_MIN_DISTANCE_M / 1000.0).max(CHASE_DISTANCE_PER_AGL * altitude_km)
}

/// The globe camera's eye elevation and look pitch (degrees), derived from altitude and offset.
pub fn globe_view_pitches_deg(altitude_km: f64, offset_deg: f64) -> (f64, f64) {
    let (lo, hi) = globe_look_offset_range(altitude_km);
    let look = (globe_look_pitch_deg(altitude_km) + offset_deg.clamp(lo, hi))
        .clamp(CHASE_BEHIND_DEG, CHASE_OVERHEAD_DEG);
    (region_chase_elevation_deg(look), look)
}

/// The range of the view drag's vertical offset on the globe: disabled (`0.0..=0.0`) so the
/// globe camera stays directly overhead.
pub fn globe_look_offset_range(_altitude_km: f64) -> (f64, f64) {
    (0.0, 0.0)
}

/// The globe camera pose for `flight` (km, render frame): delegates to [`chase_pose_at`] using
/// the pitches from [`globe_view_pitches_deg`], putting the eye directly overhead looking straight
/// down through the fly toward Earth's centre, with the fly's heading pointing up on screen.
pub fn globe_chase_pose(flight: &GlobeFlight, look_offset_deg: f64) -> ChasePose {
    let (elevation, look) = globe_view_pitches_deg(flight.altitude_km, look_offset_deg);
    let d = globe_chase_distance_km(flight.altitude_km);
    chase_pose_at(
        flight.position_km(),
        flight.heading,
        flight.up(),
        d,
        elevation,
        look,
    )
}

/// Raise the eye over terrain (world `+Y`), keeping the target.
///
/// `ground_at(p)` is the ground level under `p` on the same scale as the eye's height (`eye.y`).
/// When the eye is below `ground + clearance` it rises to that height and its horizontal offset
/// from the target shrinks so the eye-to-target distance is preserved; this repeats as the ground
/// is resampled at the new position, and a final plain rise guarantees the clearance. If the eye
/// was lifted, `up` is updated to preserve zero roll around the view axis.
pub fn lift_above_ground(
    pose: ChasePose,
    ground_at: impl Fn(DVec3) -> f64,
    clearance: f64,
) -> ChasePose {
    let ChasePose {
        mut eye,
        target,
        up: orig_up,
    } = pose;
    let dist = (eye - target).length();
    let right = (target - pose.eye).cross(orig_up).try_normalize();
    let mut lifted = false;
    for _ in 0..8 {
        let need = ground_at(eye) + clearance;
        if eye.y >= need {
            break;
        }
        lifted = true;
        let off = eye - target;
        let horiz = DVec3::new(off.x, 0.0, off.z);
        let vert = need - target.y;
        let horiz_len = (dist * dist - vert * vert).max(0.0).sqrt();
        let dir = horiz.try_normalize().unwrap_or(DVec3::ZERO);
        eye = target + DVec3::Y * vert + dir * horiz_len;
    }
    let short = ground_at(eye) + clearance - eye.y;
    if short > 0.0 {
        lifted = true;
        eye.y += short;
    }
    if !lifted {
        return pose;
    }
    let up = right
        .and_then(|r| {
            (target - eye)
                .try_normalize()
                .and_then(|v| r.cross(v).try_normalize())
        })
        .unwrap_or(orig_up);
    ChasePose { eye, target, up }
}

/// Uniform scale for the fly model (1 unit tall) so it spans `FLY_SCREEN_FRACTION` of the view
/// height at `view_depth` along the view's axis, for a vertical field of view of `vfov_rad`.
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
    use crate::globe::EARTH_RADIUS_KM;

    #[test]
    fn vertical_forward_keeps_a_finite_chase_and_look_bounds_are_ordered() {
        let up = DVec3::new(1.0, 2.0, 3.0).normalize();
        for forward in [up, -up, DVec3::ZERO] {
            let pose = chase_pose(DVec3::ZERO, forward, up, 15.0, 20.0, 1.0);
            assert!(pose.eye.is_finite() && pose.target.is_finite() && pose.up.is_finite());
            assert!((pose.eye - pose.target).length() > 1.0);
        }
        for altitude in [f64::NAN, f64::INFINITY, 1e30] {
            assert_eq!(globe_look_offset_range(altitude), (0.0, 0.0));
        }
        let (lo, hi) = globe_look_offset_range(-1e30);
        assert!(lo <= 0.0 && hi >= 0.0, "{lo}..={hi}");
    }

    #[test]
    fn motion_look_pitch_covers_all_flight_directions() {
        let low = 80.0;
        let mid = 0.5 * (CHASE_LEVEL_BEHIND_MAX_AGL_M + CHASE_OVERHEAD_MIN_AGL_M);
        // Hovering and near-zero motion hold the last angle at any altitude.
        for agl in [50.0, low, mid, 30_000.0] {
            assert_eq!(motion_look_pitch_deg(agl, 0.0, 0.0), None);
            assert_eq!(motion_look_pitch_deg(agl, 1e-5, -1e-5), None);
            assert_eq!(motion_look_pitch_deg(agl, f64::NAN, 1.0), None);
            assert_eq!(motion_look_pitch_deg(agl, 1.0, f64::INFINITY), None);
        }

        // Cruising forward (level or ascending) and level reversing: 0° at and below 100 m,
        // smoothly swinging to 90° between 100 m and 800 m, 90° at and above 800 m.
        for agl in [0.0, 50.0, low, CHASE_LEVEL_BEHIND_MAX_AGL_M] {
            assert_eq!(motion_look_pitch_deg(agl, 10.0, 0.0), Some(0.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, 10.0, 10.0), Some(0.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, -10.0, 0.0), Some(0.0), "{agl}");
        }
        assert!(
            (motion_look_pitch_deg(mid, 10.0, 0.0).unwrap() - 45.0).abs() < 1e-9,
            "midpoint of 100 m..800 m"
        );
        assert!(
            (motion_look_pitch_deg(mid, 10.0, 10.0).unwrap() - 45.0).abs() < 1e-9,
            "midpoint while cruising + ascending"
        );
        let mut prev = 0.0;
        for step in 0..=150 {
            let agl = CHASE_LEVEL_BEHIND_MAX_AGL_M
                + (CHASE_OVERHEAD_MIN_AGL_M - CHASE_LEVEL_BEHIND_MAX_AGL_M) * f64::from(step)
                    / 150.0;
            let pitch = motion_look_pitch_deg(agl, 10.0, 0.0).unwrap();
            assert!(
                pitch >= prev - 1e-12 && pitch <= 90.0 + 1e-12,
                "{agl}: {pitch}"
            );
            assert_eq!(motion_look_pitch_deg(agl, 10.0, 10.0), Some(pitch));
            assert_eq!(motion_look_pitch_deg(agl, -10.0, 0.0), Some(pitch));
            prev = pitch;
        }
        assert!((prev - 90.0).abs() < 1e-9);
        for agl in [CHASE_OVERHEAD_MIN_AGL_M, 2_000.0, 17_500.0, 300_000.0] {
            assert_eq!(motion_look_pitch_deg(agl, 10.0, 0.0), Some(90.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, 10.0, 10.0), Some(90.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, -10.0, 0.0), Some(90.0), "{agl}");
        }

        // Cruising forward while descending, reversing while ascending, and pure vertical follow
        // the motion angle at and above 25 m AGL.
        for agl in [
            CHASE_LOW_OVERHEAD_MIN_AGL_M,
            50.0,
            low,
            mid,
            17_500.0,
            200_000.0,
        ] {
            // Cruising forward and descending: along velocity direction.
            assert!((motion_look_pitch_deg(agl, 10.0, -10.0).unwrap() - 45.0).abs() < 1e-9);
            let shallow = motion_look_pitch_deg(agl, 4.0, -1.0).unwrap();
            assert!((shallow - 1f64.atan2(4.0).to_degrees()).abs() < 1e-9);
            let steep = motion_look_pitch_deg(agl, 1.0, -4.0).unwrap();
            assert!((steep - 4f64.atan2(1.0).to_degrees()).abs() < 1e-9);

            // Reversing and ascending: facing -v (forward and down).
            assert!((motion_look_pitch_deg(agl, -10.0, 10.0).unwrap() - 45.0).abs() < 1e-9);
            let rev_up = motion_look_pitch_deg(agl, -4.0, 1.0).unwrap();
            assert!((rev_up - 1f64.atan2(4.0).to_degrees()).abs() < 1e-9);

            // Pure vertical (up or down) or reversing while descending: directly overhead (90°).
            assert_eq!(motion_look_pitch_deg(agl, 0.0, -10.0), Some(90.0));
            assert_eq!(motion_look_pitch_deg(agl, 0.0, 10.0), Some(90.0));
            assert_eq!(motion_look_pitch_deg(agl, -10.0, -10.0), Some(90.0));
        }

        // Below 25 m AGL: smoothly transitions from 90° overhead at 25 m down to 0° directly
        // behind at 10 m AGL (and stays 0° at and below 10 m AGL) for all motion modes.
        for agl in [0.0, 0.5, 5.0, CHASE_LOW_BEHIND_MAX_AGL_M] {
            assert_eq!(motion_look_pitch_deg(agl, 0.0, 0.0), None);
            assert_eq!(motion_look_pitch_deg(agl, 0.0, -10.0), Some(0.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, 0.0, 10.0), Some(0.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, 10.0, -3.0), Some(0.0), "{agl}");
            assert_eq!(motion_look_pitch_deg(agl, -10.0, -10.0), Some(0.0), "{agl}");
        }
        let mid_low = 0.5 * (CHASE_LOW_BEHIND_MAX_AGL_M + CHASE_LOW_OVERHEAD_MIN_AGL_M);
        assert!(
            (motion_look_pitch_deg(mid_low, 0.0, -10.0).unwrap() - 45.0).abs() < 1e-9,
            "midpoint of 10 m..25 m"
        );
        assert!(
            (motion_look_pitch_deg(mid_low, 0.0, 10.0).unwrap() - 45.0).abs() < 1e-9,
            "midpoint while ascending"
        );
        let mut prev_low = 0.0;
        for step in 0..=150 {
            let agl = CHASE_LOW_BEHIND_MAX_AGL_M + f64::from(step) * 0.1;
            let pitch = motion_look_pitch_deg(agl, 0.0, -10.0).unwrap();
            assert!(
                pitch >= prev_low - 1e-12 && pitch <= 90.0 + 1e-12,
                "{agl}: {pitch}"
            );
            assert_eq!(motion_look_pitch_deg(agl, 0.0, 10.0), Some(pitch));
            assert!(
                motion_look_pitch_deg(agl, 10.0, -3.0).unwrap() <= pitch + 1e-12,
                "{agl}"
            );
            prev_low = pitch;
        }
        assert!((prev_low - 90.0).abs() < 1e-9);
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
        for k in 0..=1_650 {
            let look = 90.0 - f64::from(k) * 0.1;
            let elevation = region_chase_elevation_deg(look);
            assert!(elevation <= last + 1e-12, "{look}: {last} -> {elevation}");
            assert!(
                k == 0 || last - elevation < 0.3,
                "{look}: {last} -> {elevation}"
            );
            last = elevation;
            let below = elevation - look;
            assert!(
                (-1e-9..=CHASE_SINK_FROM_DEG + 1e-9).contains(&below),
                "{look}: {below}"
            );
            if look >= 0.0 {
                assert!((elevation - look).abs() < 1e-12, "{look}: {elevation}");
            }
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
        for pitch in [0.0, 10.0, 45.0, 75.0, 85.0, 90.0] {
            let p = chase_pose_at(fly, FWD, UP, 400.0, pitch, pitch);
            let v = p.target - p.eye;
            assert!(v.is_finite() && v.length() > 1.0);
            let below = (-v.y).atan2(-v.z).to_degrees();
            assert!((below - pitch).abs() < 1e-9, "{below} vs {pitch}");
            assert!(p.up.dot(v).abs() < 1e-9, "up not orthogonal to view");
            assert!((p.up.length() - 1.0).abs() < 1e-9);
        }
        // Straight down: eye directly above fly, target at fly, camera up == heading.
        let top = chase_pose_at(fly, FWD, UP, 400.0, 90.0, 90.0);
        assert!((top.eye - (fly + UP * 400.0)).length() < 1e-9);
        assert!((top.target - fly).length() < 1e-9);
        assert!((top.up - FWD).length() < 1e-9);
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
        // Zero roll preserved (right stays horizontal).
        let right = (lifted.target - lifted.eye).cross(lifted.up).normalize();
        assert!(right.y.abs() < 1e-9, "{right}");
    }

    #[test]
    fn a_clear_eye_is_left_alone() {
        let pose = chase_pose(DVec3::new(0.0, 500.0, 0.0), FWD, UP, 1000.0, 20.0, 60.0);
        assert_eq!(lift_above_ground(pose, |_| 0.0, 50.0), pose);
    }

    #[test]
    fn lifting_pulls_the_eye_in_toward_the_fly_at_constant_range() {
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
        for (elev, look) in [(0.0, 0.0), (20.0, 15.0), (45.0, 45.0), (75.0, 75.0)] {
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
        let a = chase_pose(fly, FWD, UP, 800.0, 33.0, 1.0);
        let b = chase_pose_with_elevation(fly, FWD, UP, 800.0, CHASE_ELEVATION_DEG, 33.0, 1.0);
        assert_eq!(a, b);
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
    fn the_globe_camera_is_always_directly_overhead() {
        let (lo, hi) = (GLOBE_MIN_ALTITUDE_KM.ln(), GLOBE_MAX_ALTITUDE_KM.ln());
        for i in 0..=24 {
            let alt = (lo + (hi - lo) * f64::from(i) / 24.0).exp();
            assert_eq!(globe_look_pitch_deg(alt), CHASE_OVERHEAD_DEG);
            assert_eq!(globe_chase_elevation_deg(alt), CHASE_OVERHEAD_DEG);
            assert_eq!(globe_fly_below_centre_deg(alt), 0.0);
            assert_eq!(globe_look_offset_range(alt), (0.0, 0.0));
            assert_eq!(
                globe_view_pitches_deg(alt, 25.0),
                (CHASE_OVERHEAD_DEG, CHASE_OVERHEAD_DEG)
            );
            for mut f in flights() {
                f.altitude_km = alt;
                for offset in [-100.0, 0.0, 100.0] {
                    let p = globe_chase_pose(&f, offset);
                    let r = p.eye.length();
                    assert!(
                        r <= GLOBE_MAX_CAMERA_DISTANCE_KM + 1e-6,
                        "{alt} km, offset {offset}: eye at {r} km"
                    );
                    assert!(r > EARTH_RADIUS_KM + alt);
                    let up = f.up();
                    let back = p.eye - f.position_km();
                    assert!((back.normalize() - up).length() < 1e-12);
                    assert!((back.length() - globe_chase_distance_km(alt)).abs() < 1e-9);
                    assert!((p.target - f.position_km()).length() < 1e-9);
                    assert!((p.up - f.heading).length() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn an_eye_straight_over_the_fly_still_has_a_view_direction() {
        let fly = DVec3::new(0.0, 14_653.0, 0.0);
        let p = chase_pose_with_elevation(fly, FWD, UP, 8_282.0, 90.0, 90.0, 1.0);
        let v = p.target - p.eye;
        assert!(v.length() > 100.0, "{p:?}");
        assert!((p.target - fly).length() < 1e-9);
        assert!((v.normalize() + UP).length() < 1e-9);
        assert!((p.up - FWD).length() < 1e-9);
    }
}

/// The chase's invariants over generated poses.
#[cfg(test)]
mod properties {
    use super::*;
    use crate::flight::globe::GLOBE_MIN_ALTITUDE_KM;
    use crate::globe::EARTH_RADIUS_KM;
    use proptest::prelude::*;

    fn unit() -> impl Strategy<Value = DVec3> {
        (-1.0f64..1.0, -1.0f64..1.0, -1.0f64..1.0).prop_filter_map("a direction", |(x, y, z)| {
            DVec3::new(x, y, z).try_normalize()
        })
    }

    fn up_and_forward() -> impl Strategy<Value = (DVec3, DVec3)> {
        (unit(), unit()).prop_filter("forward off the vertical", |(up, fwd)| {
            up.dot(*fwd).abs() < 0.99
        })
    }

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
        #[test]
        fn the_chase_distance_is_floored_and_never_shrinks_with_height(a in agl(), b in agl()) {
            prop_assert!(chase_distance_m(a) >= CHASE_NEAR_M, "{a}");
            if a <= b {
                prop_assert!(chase_distance_m(a) <= chase_distance_m(b), "{a} {b}");
            }
        }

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

        #[test]
        fn the_globe_camera_stays_overhead_and_within_cap(
            f in flight(),
            offset in -200.0f64..200.0,
        ) {
            let p = globe_chase_pose(&f, offset);
            let r = p.eye.length();
            prop_assert!(r <= GLOBE_MAX_CAMERA_DISTANCE_KM + 1e-6, "{r}");
            prop_assert!(r > EARTH_RADIUS_KM + f.altitude_km, "{r}");
            let d = (p.eye - f.position_km()).length();
            let want = globe_chase_distance_km(f.altitude_km);
            prop_assert!((d - want).abs() <= 1e-9 * want, "{d} vs {want}");
            prop_assert!(((p.eye - f.position_km()).normalize() - f.up()).length() < 1e-12);
            prop_assert!((p.up - f.heading).length() < 1e-12);
        }

        #[test]
        fn the_look_offset_range_is_disabled(altitude_km in any::<f64>()) {
            prop_assert_eq!(globe_look_offset_range(altitude_km), (0.0, 0.0));
        }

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
            if pose.eye.y >= ground(pose.eye) + clearance {
                prop_assert_eq!(lifted, pose);
            }
        }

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
