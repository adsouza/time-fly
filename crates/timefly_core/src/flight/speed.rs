//! The region fly's cruise speed: a multiple of its height above the drawn surface, so the
//! ground streams by at a readable rate at any height.

/// Speed per metre of height above ground, per second *(call)*: linear 1× AGL, so at 8 km the
/// camera flies at 8 km/s and at 150 m it skims at 150 m/s.
pub const SPEED_PER_M_AGL: f32 = 1.0;
/// The slowest cruise (m/s), near the ground.
pub const MIN_SPEED_MPS: f32 = 2.0;
/// The fastest cruise (m/s), high up.
pub const MAX_SPEED_MPS: f32 = 10_000.0;

/// The 1x speed (m/s) at `agl_m` above the drawn surface; the input scales it.
pub fn fly_speed(agl_m: f32) -> f32 {
    (agl_m * SPEED_PER_M_AGL).clamp(MIN_SPEED_MPS, MAX_SPEED_MPS)
}

/// The vertical speed multiple near the ground ($R_{\min}$): gentle enough that descending or
/// climbing near the surface — whether stationary or cruising — never feels like a nosedive.
pub const VERTICAL_SPEED_MIN_MULTIPLE: f64 = 0.3;
/// The vertical speed multiple high up ($R_{\max}$): matches the climb axis's 4× top so long
/// climbs and descents from cloud base or orbit stay quick.
pub const VERTICAL_SPEED_MAX_MULTIPLE: f64 = 4.0;
/// Reference altitude (m) for the vertical speed curve ($h_0$): puts the 1.0× crossover near
/// 10 km AGL.
pub const VERTICAL_SPEED_SCALE_AGL_M: f64 = 19_000.0;

/// The unified altitude-driven vertical speed multiple $R(h)$ of [`fly_speed`] (or the globe's
/// 1× speed) at `agl_m` metres above the surface:
///
/// `R(h) = 4.0 - 3.7 / sqrt(1 + h / 19_000)`
///
/// Rises monotonically from [`VERTICAL_SPEED_MIN_MULTIPLE`] (0.3×) near the ground, crosses
/// 1.0× near 10 km, and approaches [`VERTICAL_SPEED_MAX_MULTIPLE`] (4.0×) high up. Applies to
/// all ascent and descent, both stationary and cruising. Non-positive or NaN heights return
/// [`VERTICAL_SPEED_MIN_MULTIPLE`].
pub fn vertical_speed_multiple(agl_m: f64) -> f64 {
    if agl_m.is_nan() || agl_m <= 0.0 {
        return VERTICAL_SPEED_MIN_MULTIPLE;
    }
    if agl_m.is_infinite() {
        return VERTICAL_SPEED_MAX_MULTIPLE;
    }
    let span = VERTICAL_SPEED_MAX_MULTIPLE - VERTICAL_SPEED_MIN_MULTIPLE;
    let r = VERTICAL_SPEED_MIN_MULTIPLE
        + span * (1.0 - 1.0 / (1.0 + agl_m / VERTICAL_SPEED_SCALE_AGL_M).sqrt());
    r.clamp(VERTICAL_SPEED_MIN_MULTIPLE, VERTICAL_SPEED_MAX_MULTIPLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speed_follows_the_height_between_its_bounds() {
        assert_eq!(fly_speed(0.0), MIN_SPEED_MPS);
        assert_eq!(fly_speed(150.0), 150.0);
        assert_eq!(fly_speed(10_000.0), MAX_SPEED_MPS);
        assert_eq!(fly_speed(1.0e9), MAX_SPEED_MPS);
    }

    #[test]
    fn vertical_speed_curve_matches_formula_and_anchors() {
        for agl in [-5.0, 0.0, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(
                vertical_speed_multiple(agl),
                VERTICAL_SPEED_MIN_MULTIPLE,
                "{agl}"
            );
        }
        assert_eq!(
            vertical_speed_multiple(f64::INFINITY),
            VERTICAL_SPEED_MAX_MULTIPLE
        );
        // 1.0x crossover near 10 km AGL.
        let at_10k = vertical_speed_multiple(10_000.0);
        assert!((at_10k - 1.0).abs() < 0.01, "at 10 km: {at_10k}");
        // Formula check across altitudes from ground to globe orbit.
        for agl in [
            1.0_f64, 50.0, 100.0, 1_000.0, 10_000.0, 19_000.0, 300_000.0, 7.6e6,
        ] {
            let expected = 4.0 - 3.7 / (1.0 + agl / 19_000.0).sqrt();
            let actual = vertical_speed_multiple(agl);
            assert!(
                (actual - expected).abs() < 1e-12,
                "{agl} m: {actual} vs {expected}"
            );
        }
    }

    #[test]
    fn vertical_speed_curve_is_monotone_within_bounds() {
        let mut before = vertical_speed_multiple(0.0);
        let mut agl = 1e-6;
        while agl < 1.0e8 {
            let r = vertical_speed_multiple(agl);
            assert!(r >= before, "{agl}: {r} < {before}");
            assert!(
                (VERTICAL_SPEED_MIN_MULTIPLE..=VERTICAL_SPEED_MAX_MULTIPLE).contains(&r),
                "{agl}: {r}"
            );
            before = r;
            agl *= 1.25;
        }
        assert!(before > 3.9, "approaches 4.0 high up: {before}");
    }
}
