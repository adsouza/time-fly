//! The region fly's cruise speed: a multiple of its height above the drawn surface, so the
//! ground streams by at a readable rate at any height.

/// Speed per metre of height above ground, per second *(call)*: at the 8 km start the camera
/// crosses the 300 km inner field in about 40 s; at the clearance it skims at 120 m/s.
pub const SPEED_PER_M_AGL: f32 = 0.8;
/// The slowest cruise (m/s), near the ground.
pub const MIN_SPEED_MPS: f32 = 2.0;
/// The fastest cruise (m/s), high up.
pub const MAX_SPEED_MPS: f32 = 10_000.0;

/// The 1x speed (m/s) at `agl_m` above the drawn surface; the input scales it.
pub fn fly_speed(agl_m: f32) -> f32 {
    (agl_m * SPEED_PER_M_AGL).clamp(MIN_SPEED_MPS, MAX_SPEED_MPS)
}

/// At and below this height above the surface (m) the Minecraft keys' climb and descent
/// (`Space` / `Shift`) are plain 1x [`fly_speed`] *(call)*: gentle near the ground.
pub const HELD_CLIMB_GENTLE_AGL_M: f32 = 100.0;
/// At and above this height (m) they reach [`HELD_CLIMB_MAX_MULTIPLE`] *(call)*.
pub const HELD_CLIMB_FULL_AGL_M: f32 = 10_000.0;
/// The held climb's multiple high up: the throttles' fastest descent (`CLIMB_RANGE`'s 4x), now
/// both ways (owner's ask, 2026-12-16: "descent/ascent faster at higher altitudes").
pub const HELD_CLIMB_MAX_MULTIPLE: f32 = 4.0;

/// The multiple of [`fly_speed`] the Minecraft keys climb and descend at, `agl_m` above the
/// surface (the globe's altitude above sea level on the globe): 1x up to
/// [`HELD_CLIMB_GENTLE_AGL_M`], rising with the height's logarithm (the same step for each
/// doubling) to [`HELD_CLIMB_MAX_MULTIPLE`] at [`HELD_CLIMB_FULL_AGL_M`] and above. On top of
/// `fly_speed`'s own scaling with the height, so a long climb or descent high up takes a
/// fraction of the time while the last hundred metres stay as slow as before. 1x for a height
/// that is not a number.
pub fn held_climb_multiple(agl_m: f32) -> f32 {
    if agl_m.is_nan() || agl_m <= HELD_CLIMB_GENTLE_AGL_M {
        return 1.0;
    }
    let t = (agl_m / HELD_CLIMB_GENTLE_AGL_M).ln()
        / (HELD_CLIMB_FULL_AGL_M / HELD_CLIMB_GENTLE_AGL_M).ln();
    1.0 + (HELD_CLIMB_MAX_MULTIPLE - 1.0) * t.min(1.0)
}

/// The maximum share of the horizontal cruise speed allowed for simultaneous elevation changes
/// while cruising: keeps descending/climbing on the move from feeling like a nosedive.
pub const CRUISE_VERTICAL_SPEED_SHARE: f64 = 0.5;
/// The cruise multiple at which the vertical-speed cap reaches full strength (matches
/// `THROTTLE_STEP`): smoothly releases below this so tiny steering inputs and scroll tails
/// never stall pure vertical motion.
pub const CRUISE_CAP_FULL_MULTIPLE: f64 = 0.25;

/// Caps `vertical_speed` to `[-CRUISE_VERTICAL_SPEED_SHARE * cruise_speed,
/// +CRUISE_VERTICAL_SPEED_SHARE * cruise_speed]` when `cruise_multiple >= CRUISE_CAP_FULL_MULTIPLE`,
/// easing linearly from uncapped at `0.0` to full strength at `CRUISE_CAP_FULL_MULTIPLE`.
/// Pure vertical motion and non-finite inputs are left unchanged.
pub fn cap_vertical_speed_while_cruising(
    vertical_speed: f64,
    cruise_speed: f64,
    cruise_multiple: f64,
) -> f64 {
    if !vertical_speed.is_finite()
        || !cruise_speed.is_finite()
        || !cruise_multiple.is_finite()
        || cruise_speed <= 0.0
        || cruise_multiple <= 0.0
    {
        return vertical_speed;
    }
    let t = (cruise_multiple / CRUISE_CAP_FULL_MULTIPLE).clamp(0.0, 1.0);
    let limit = cruise_speed * CRUISE_VERTICAL_SPEED_SHARE;
    let capped = vertical_speed.clamp(-limit, limit);
    vertical_speed + (capped - vertical_speed) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speed_follows_the_height_between_its_bounds() {
        assert_eq!(fly_speed(0.0), MIN_SPEED_MPS);
        assert_eq!(fly_speed(150.0), 120.0);
        assert_eq!(fly_speed(1.0e9), MAX_SPEED_MPS);
    }

    #[test]
    fn the_held_climb_is_gentle_low_and_quick_high() {
        for agl in [-5.0, 0.0, 0.5, 50.0, HELD_CLIMB_GENTLE_AGL_M, f32::NAN] {
            assert_eq!(held_climb_multiple(agl), 1.0, "{agl}");
        }
        for agl in [
            HELD_CLIMB_FULL_AGL_M,
            60_000.0,
            400_000.0,
            7.6e6,
            f32::INFINITY,
        ] {
            assert_eq!(held_climb_multiple(agl), HELD_CLIMB_MAX_MULTIPLE, "{agl}");
        }
        // Halfway up the logarithm (1 km), halfway to the top multiple.
        let mid = held_climb_multiple(1_000.0);
        assert!((mid - 2.5).abs() < 1e-5, "{mid}");
    }

    #[test]
    fn the_held_climb_never_falls_as_the_height_rises() {
        let mut before = held_climb_multiple(0.0);
        let mut agl = 1.0;
        while agl < 1.0e7 {
            let m = held_climb_multiple(agl);
            assert!(m >= before, "{agl}: {m} < {before}");
            assert!((1.0..=HELD_CLIMB_MAX_MULTIPLE).contains(&m), "{agl}: {m}");
            before = m;
            agl *= 1.1;
        }
    }

    /// The point of it: a held climb from 100 m to the region's cloud base (300 km) takes
    /// under half as long as at a steady 1x, and the last 100 m down take as long as before.
    #[test]
    fn a_long_climb_takes_under_half_the_time() {
        let seconds = |from: f32, to: f32, boosted: bool| {
            let (mut h, mut t, dt) = (from, 0.0f32, 1.0 / 240.0);
            while h < to {
                let m = if boosted { held_climb_multiple(h) } else { 1.0 };
                h += fly_speed(h) * m * dt;
                t += dt;
            }
            t
        };
        let (plain, boosted) = (
            seconds(100.0, 300_000.0, false),
            seconds(100.0, 300_000.0, true),
        );
        assert!(boosted < 0.5 * plain, "{boosted} s against {plain} s");
        assert_eq!(seconds(2.0, 100.0, true), seconds(2.0, 100.0, false));
    }

    #[test]
    fn vertical_speed_is_capped_at_half_cruise_speed_while_cruising() {
        // Pure vertical motion (not cruising) is uncapped.
        assert_eq!(cap_vertical_speed_while_cruising(-400.0, 0.0, 0.0), -400.0);
        assert_eq!(cap_vertical_speed_while_cruising(400.0, 0.0, 0.0), 400.0);
        // Tiny steering inputs release smoothly instead of stalling vertical motion.
        let tiny = cap_vertical_speed_while_cruising(-400.0, 1e-11, 1e-13);
        assert!((tiny - (-400.0)).abs() < 1e-9, "{tiny}");
        // Halfway to CRUISE_CAP_FULL_MULTIPLE eases halfway toward the cap.
        let half = cap_vertical_speed_while_cruising(-400.0, 100.0, 0.125);
        assert!((half - (-225.0)).abs() < 1e-9, "{half}");
        // At and above CRUISE_CAP_FULL_MULTIPLE caps both descent and ascent to half cruise speed.
        assert_eq!(
            cap_vertical_speed_while_cruising(-400.0, 100.0, CRUISE_CAP_FULL_MULTIPLE),
            -50.0
        );
        assert_eq!(cap_vertical_speed_while_cruising(-400.0, 100.0, 1.0), -50.0);
        assert_eq!(cap_vertical_speed_while_cruising(400.0, 100.0, 1.0), 50.0);
        // Vertical speeds already within half the cruise speed are unchanged.
        assert_eq!(cap_vertical_speed_while_cruising(-40.0, 100.0, 1.0), -40.0);
        assert_eq!(cap_vertical_speed_while_cruising(25.0, 100.0, 1.0), 25.0);
        // Non-finite inputs are left unchanged.
        assert!(cap_vertical_speed_while_cruising(f64::NAN, 100.0, 1.0).is_nan());
        assert_eq!(
            cap_vertical_speed_while_cruising(-400.0, f64::NAN, 1.0),
            -400.0
        );
        assert_eq!(
            cap_vertical_speed_while_cruising(-400.0, f64::INFINITY, 1.0),
            -400.0
        );
        assert_eq!(
            cap_vertical_speed_while_cruising(-400.0, 100.0, f64::NAN),
            -400.0
        );
    }
}
