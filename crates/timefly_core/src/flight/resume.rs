//! A resumed flight's descent over the globe to its saved place while its region loads (pure
//! logic; the app's restore drives it).
//!
//! The game opens over the globe. A flight saved in a region swings round to the saved place
//! and descends toward it ([`descent_pose`]) while its region loads, the era's continental pass
//! included (a fresh launch has none cached). The descent is the one wait (owner, 2026-12-15:
//! a descent that ended early and then waited in the cloud felt like waiting twice): it is
//! paced to reach [`RESUME_HOLD_KM`], just above the cloud, about when the region is expected
//! ([`RESUME_DESCENT_S_NATIVE`], [`RESUME_DESCENT_S_WEB`]), slowing as it nears it so it keeps
//! moving down however long the region takes ([`descent_progress`]). Once the region is in, the
//! rest, through the cloud to [`DIVE_ALTITUDE_KM`] where the region swaps in under full cover,
//! takes [`RESUME_FINISH_S`].

use bevy_math::DVec3;

use super::altitudes::{CLOUD_TOP_KM, DIVE_ALTITUDE_KM, EXPECTED_GEN_S_NATIVE, EXPECTED_GEN_S_WEB};
use super::globe::GlobeFlight;

/// How long a fresh launch's continental pass for the saved era is expected to take natively
/// (s): 2.3–2.5 s on the owner's M4 (debug build, 2026-12-14/15 logs).
pub const EXPECTED_PASS_S_NATIVE: f64 = 2.5;
/// ...and on the web (s): the main thread's pass at its large budget, about 9 s (live site in
/// Chrome on the M4, 2026-12-15), which the region waits for.
pub const EXPECTED_PASS_S_WEB: f64 = 9.0;
/// The native descent's pace (s): the era's pass, then the region.
pub const RESUME_DESCENT_S_NATIVE: f64 = EXPECTED_PASS_S_NATIVE + EXPECTED_GEN_S_NATIVE;
/// The web descent's pace (s): the era's pass, then the region (the first web region took about
/// 17 s in all, 2026-12-15).
pub const RESUME_DESCENT_S_WEB: f64 = EXPECTED_PASS_S_WEB + EXPECTED_GEN_S_WEB;
/// How long the rest of a descent takes once its region is ready (s): down through the cloud
/// from wherever the descent is.
pub const RESUME_FINISH_S: f64 = 1.0;
/// The share of the descent by which the view has swung round over the saved place, so the
/// last of it is a straight descent onto the place.
pub const RESUME_TURN_SHARE: f64 = 0.6;
/// Where a descent whose region is not in yet slows toward (km): a little above
/// [`CLOUD_TOP_KM`], so the globe stays in view, close below, while the region loads.
pub const RESUME_HOLD_KM: f64 = 1.1 * CLOUD_TOP_KM;
/// The share of the way to [`RESUME_HOLD_KM`] covered at an even pace; past it the descent eases
/// toward the hold, never reaching it before the region is in.
pub const RESUME_EVEN_SHARE: f64 = 0.7;

/// This platform's descent pace ([`RESUME_DESCENT_S_NATIVE`] or [`RESUME_DESCENT_S_WEB`]).
pub fn resume_descent_s() -> f64 {
    if cfg!(target_arch = "wasm32") {
        RESUME_DESCENT_S_WEB
    } else {
        RESUME_DESCENT_S_NATIVE
    }
}

/// The progress at which the descent from `from` to `to` ([`descent_pose`]) reaches
/// [`RESUME_HOLD_KM`]: where it holds while its region loads. Never before the view is over the
/// place ([`RESUME_TURN_SHARE`]); a descent starting below the hold holds there.
pub fn hold_progress(from: GlobeFlight, to: GlobeFlight) -> f64 {
    let hi = from.altitude_km.max(to.altitude_km).max(1e-3).ln();
    let lo = to.altitude_km.max(1e-3).ln();
    let hold = RESUME_HOLD_KM.ln();
    if !(hi > hold && hold > lo) {
        return RESUME_TURN_SHARE;
    }
    // The eased share of the way down in log altitude where it reaches the hold.
    let share = (hi - hold) / (hi - lo);
    let (mut a, mut b) = (0.0_f64, 1.0_f64);
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        if ease01(m) < share {
            a = m;
        } else {
            b = m;
        }
    }
    a.max(RESUME_TURN_SHARE)
}

/// The descent's progress (0 to exactly 1) after `dt_s` more seconds.
///
/// Before its region is in (`loaded_at` is `None`), the descent covers [`RESUME_EVEN_SHARE`]
/// of the way to `hold` ([`hold_progress`]) at an even pace that would reach the hold in
/// `descent_s`, then eases toward it, the gap shrinking by `e` every
/// `(1 - RESUME_EVEN_SHARE) × descent_s`: still moving, never there. Once the region is in
/// (`loaded_at`, the progress then), the rest takes [`RESUME_FINISH_S`].
pub fn descent_progress(
    progress: f64,
    dt_s: f64,
    descent_s: f64,
    hold: f64,
    loaded_at: Option<f64>,
) -> f64 {
    let dt = dt_s.max(0.0);
    if let Some(from) = loaded_at {
        let rate = ((1.0 - from) / RESUME_FINISH_S).max(1.0 / descent_s.max(1e-6));
        return (progress + dt * rate).clamp(0.0, 1.0);
    }
    let hold = hold.clamp(0.0, 1.0);
    if progress >= hold {
        return progress.min(1.0);
    }
    let rate = hold / descent_s.max(1e-6);
    let even_end = RESUME_EVEN_SHARE * hold;
    let tau = (1.0 - RESUME_EVEN_SHARE) * descent_s.max(1e-6);
    let (mut p, mut t) = (progress.max(0.0), dt);
    if p < even_end {
        let to_end = (even_end - p) / rate.max(1e-12);
        if t <= to_end {
            return p + t * rate;
        }
        p = even_end;
        t -= to_end;
    }
    hold - (hold - p) * (-t / tau).exp()
}

/// Whether a descent `elapsed_s` into a pace of `descent_s` has outlasted it: its region is
/// late, and the descent shows that it waits (the hourglass).
pub fn descent_overdue(elapsed_s: f64, descent_s: f64) -> bool {
    elapsed_s >= descent_s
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
        let (from, to) = (opening(), saved());
        let s = RESUME_DESCENT_S_NATIVE;
        let hold = hold_progress(from, to);
        // Ready at the start: done within RESUME_FINISH_S.
        let mut p = 0.0;
        let mut t = 0.0;
        while p < 1.0 {
            p = descent_progress(p, 0.1, s, hold, Some(0.0));
            t += 0.1;
        }
        assert!(t <= RESUME_FINISH_S + 0.1 + 1e-9, "{t}");
        // Ready late, at the hold: the rest, through the cloud, takes RESUME_FINISH_S too.
        let mut p = hold;
        let mut t = 0.0;
        while p < 1.0 {
            p = descent_progress(p, 0.05, s, hold, Some(hold));
            t += 0.05;
        }
        assert!((t - RESUME_FINISH_S).abs() <= 0.05 + 1e-9, "{t}");
        assert_eq!(descent_progress(0.3, -1.0, s, hold, None), 0.3);
    }

    #[test]
    fn the_hold_is_just_above_the_cloud_and_over_the_place() {
        let (from, to) = (opening(), saved());
        let hold = hold_progress(from, to);
        let at = descent_pose(from, to, hold);
        assert!(
            (at.altitude_km - RESUME_HOLD_KM).abs() < 1e-3,
            "{}",
            at.altitude_km
        );
        assert_eq!(globe_density(at.altitude_km), 0.0);
        assert!((RESUME_TURN_SHARE..1.0).contains(&hold), "{hold}");
        assert!((at.dir - to.dir).length() < 1e-9);
        // A descent starting below the hold holds once over the place.
        let low = GlobeFlight {
            altitude_km: 450.0,
            ..from
        };
        assert_eq!(hold_progress(low, to), RESUME_TURN_SHARE);
    }

    /// The owner's single wait: however late the region, the descent keeps going down, above
    /// the cloud, and never sits in it.
    #[test]
    fn a_late_region_keeps_the_descent_moving_above_the_cloud() {
        let (from, to) = (opening(), saved());
        let s = RESUME_DESCENT_S_WEB;
        let hold = hold_progress(from, to);
        // Even at first: a tenth of the way to the hold in a tenth of the pace.
        let tenth = descent_progress(0.0, s / 10.0, s, hold, None);
        assert!((tenth - hold / 10.0).abs() < 1e-9, "{tenth}");
        let (mut p, mut last) = (0.0, 0.0);
        let mut alt_at_pace = None;
        for k in 1..=600 {
            p = descent_progress(p, 0.1, s, hold, None);
            assert!(p > last && p < hold, "{k}: {p}");
            last = p;
            let alt = descent_pose(from, to, p).altitude_km;
            assert!(alt > RESUME_HOLD_KM, "{k}: {alt}");
            if k == (s * 10.0) as usize {
                alt_at_pace = Some(alt);
            }
        }
        // By the expected time it is close above the cloud.
        let alt = alt_at_pace.unwrap();
        assert!(alt < 1.5 * RESUME_HOLD_KM, "{alt}");
        // Continuous where the even pace hands over to the easing.
        let even_end = RESUME_EVEN_SHARE * hold;
        let before = descent_progress(even_end - 1e-6, 1e-3, s, hold, None) - (even_end - 1e-6);
        let after = descent_progress(even_end, 1e-3, s, hold, None) - even_end;
        assert!((before - after).abs() < 1e-6 * hold, "{before} {after}");
        assert!(!descent_overdue(s - 0.1, s) && descent_overdue(s, s));
    }
}
