//! A resumed flight's descent over the globe to its saved place while its region loads (pure
//! logic; the app's restore drives it).
//!
//! The game opens over the globe. A flight saved in a region swings round to the saved place
//! and descends toward it ([`descent_pose`]), paced to finish about when the region is expected
//! ([`RESUME_DESCENT_S_NATIVE`], [`RESUME_DESCENT_S_WEB`]); a region ready sooner finishes the
//! descent within [`RESUME_FINISH_S`] ([`descent_progress`]). The descent ends at
//! [`DIVE_ALTITUDE_KM`], inside the opaque cloud, where the region swaps in under full cover.

use bevy_math::DVec3;

use super::altitudes::{DIVE_ALTITUDE_KM, EXPECTED_GEN_S_NATIVE, EXPECTED_GEN_S_WEB};
use super::globe::GlobeFlight;

/// The native descent's length (s): a second past the region's expected generation.
pub const RESUME_DESCENT_S_NATIVE: f64 = EXPECTED_GEN_S_NATIVE + 1.0;
/// The web descent's length (s): the web's expected generation.
pub const RESUME_DESCENT_S_WEB: f64 = EXPECTED_GEN_S_WEB;
/// The longest the rest of a descent takes once its region is ready (s).
pub const RESUME_FINISH_S: f64 = 1.0;
/// The share of the descent by which the view has swung round over the saved place, so the
/// last of it is a straight descent onto the place.
pub const RESUME_TURN_SHARE: f64 = 0.6;

/// The descent's progress (0 to exactly 1) after `dt_s` more seconds of a descent lasting
/// `descent_s`; once the region is `loaded`, the rest takes at most [`RESUME_FINISH_S`].
pub fn descent_progress(progress: f64, dt_s: f64, descent_s: f64, loaded: bool) -> f64 {
    let full = descent_s.max(1e-6);
    let s = if loaded {
        full.min(RESUME_FINISH_S)
    } else {
        full
    };
    (progress + dt_s.max(0.0) / s).clamp(0.0, 1.0)
}

/// The end of the descent: over `dir` with `heading`, at [`DIVE_ALTITUDE_KM`].
pub fn descent_target(dir: DVec3, heading: DVec3) -> GlobeFlight {
    GlobeFlight {
        dir: dir.normalize(),
        heading: heading.reject_from(dir).normalize(),
        altitude_km: DIVE_ALTITUDE_KM,
    }
}

fn ease01(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The globe's fly `progress` of the way from `from` to `to`: it swings round over the great
/// circle to `to.dir` by [`RESUME_TURN_SHARE`] of the way, and descends evenly in the logarithm
/// of its altitude (a steady zoom), both eased. Exactly `to` at 1.
pub fn descent_pose(from: GlobeFlight, to: GlobeFlight, progress: f64) -> GlobeFlight {
    if progress >= 1.0 {
        return to;
    }
    let turn = ease01(progress / RESUME_TURN_SHARE);
    let (a, b) = (from.dir.normalize(), to.dir.normalize());
    let angle = a.angle_between(b);
    let dir = if angle < 1e-9 {
        b
    } else if angle > std::f64::consts::PI - 1e-6 {
        // Antipodes: any great circle will do; turn through the starting heading.
        let mid = from
            .heading
            .reject_from(a)
            .normalize_or(a.any_orthogonal_vector());
        let t = turn * std::f64::consts::PI;
        (a * t.cos() + mid * t.sin()).normalize()
    } else {
        let s = angle.sin();
        (a * ((1.0 - turn) * angle).sin() / s + b * (turn * angle).sin() / s).normalize()
    };
    let blend = from.heading.lerp(to.heading, turn).reject_from(dir);
    let heading = if blend.length() > 1e-6 {
        blend.normalize()
    } else {
        to.heading
            .reject_from(dir)
            .normalize_or(dir.any_orthogonal_vector())
    };
    let (lo, hi) = (
        to.altitude_km.max(1e-3).ln(),
        from.altitude_km.max(to.altitude_km).max(1e-3).ln(),
    );
    GlobeFlight {
        dir,
        heading,
        altitude_km: (hi + (lo - hi) * ease01(progress)).exp(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::altitudes::{CLOUD_TOP_KM, GLOBE_START_ALTITUDE_KM};
    use crate::flight::cloud::globe_density;

    fn opening() -> GlobeFlight {
        GlobeFlight::start(20.0, 0.0)
    }

    fn saved() -> GlobeFlight {
        let at = GlobeFlight::start(46.5, 10.0);
        descent_target(at.dir, at.heading)
    }

    #[test]
    fn the_descent_starts_where_the_globe_is_and_ends_in_the_opaque_cloud_over_the_place() {
        let (from, to) = (opening(), saved());
        let start = descent_pose(from, to, 0.0);
        assert!((start.dir - from.dir).length() < 1e-9);
        assert!((start.altitude_km - GLOBE_START_ALTITUDE_KM).abs() < 1e-6);
        assert_eq!(descent_pose(from, to, 1.0), to);
        assert_eq!(globe_density(to.altitude_km), 1.0);
        // Over the place before the cloud: the last of it is a straight descent.
        let turned = descent_pose(from, to, RESUME_TURN_SHARE);
        assert!((turned.dir - to.dir).length() < 1e-9);
        assert!(turned.altitude_km > CLOUD_TOP_KM, "{}", turned.altitude_km);
    }

    #[test]
    fn the_descent_only_goes_down_and_keeps_a_level_heading() {
        let (from, to) = (opening(), saved());
        let mut last = f64::INFINITY;
        for k in 0..=100 {
            let pose = descent_pose(from, to, f64::from(k) / 100.0);
            assert!(pose.altitude_km <= last + 1e-9, "{k}");
            last = pose.altitude_km;
            assert!((pose.dir.length() - 1.0).abs() < 1e-9);
            assert!((pose.heading.length() - 1.0).abs() < 1e-9);
            assert!(pose.heading.dot(pose.dir).abs() < 1e-9, "{k}");
        }
    }

    #[test]
    fn antipodes_and_the_same_place_still_descend() {
        let to = saved();
        for from in [
            GlobeFlight {
                dir: -to.dir,
                ..opening()
            },
            GlobeFlight {
                dir: to.dir,
                ..opening()
            },
        ] {
            for k in 0..=10 {
                let pose = descent_pose(from, to, f64::from(k) / 10.0);
                assert!(pose.dir.is_finite() && pose.heading.is_finite(), "{k}");
                assert!((pose.dir.length() - 1.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_region_ready_early_finishes_the_descent_within_a_second() {
        let s = RESUME_DESCENT_S_NATIVE;
        // Paced: half way after half the time.
        let half = descent_progress(0.0, s / 2.0, s, false);
        assert!((half - 0.5).abs() < 1e-9);
        // Ready at the start: done within RESUME_FINISH_S.
        let mut p = 0.0;
        let mut t = 0.0;
        while p < 1.0 {
            p = descent_progress(p, 0.1, s, true);
            t += 0.1;
        }
        assert!(t <= RESUME_FINISH_S + 0.1 + 1e-9, "{t}");
        assert_eq!(descent_progress(0.99, 10.0, s, false), 1.0);
        assert_eq!(descent_progress(0.3, -1.0, s, false), 0.3);
    }
}
