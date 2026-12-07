//! Signed corrections for the relief represented by a 60 arcsecond survey.
//! Use a local reference bed instead where the source cannot resolve a shoreline.
pub(super) fn reconstruct(dem: f64, survey: f64, requested: f64, weight: f64) -> f64 {
    dem + (requested - survey) * weight
}

/// Half a sample standard deviation, integrated over ±4 sigma. All overlapping
/// deltas must be evaluated together by the callback at the source epoch.
#[cfg(test)]
pub(super) fn low_pass(latitude: f64, relief: impl Fn(f64, f64) -> f64) -> f64 {
    let sy = 1853.25 / 2.;
    let sx = sy * latitude.to_radians().cos();
    let mut sum = 0.;
    let mut norm = 0.;
    for i in -16..=16 {
        for j in -16..=16 {
            let w = (-f64::from(i * i + j * j) / 32.).exp();
            sum += w * relief(f64::from(i) * sx * 0.25, f64::from(j) * sy * 0.25);
            norm += w;
        }
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_pass_matches_a_reference_gaussian() {
        // A Gaussian convolved with a normalized Gaussian has a closed form.
        for lat in [0_f64, 63.4] {
            let sy = 1853.25 / 2.;
            let sx = sy * lat.to_radians().cos();
            let width: f64 = 1050.;
            let observed = low_pass(lat, |x, z| (-0.5 * (x * x + z * z) / width.powi(2)).exp());
            let expected = width.powi(2) / (width.hypot(sx) * width.hypot(sy));
            assert!(
                (observed - expected).abs() < 0.001,
                "{lat}: {observed} vs {expected}"
            );
        }
    }

    #[test]
    fn small_feature_leaves_no_pit_before_it_formed() {
        let blurred = low_pass(63.43, |x, z| 180. * (1. - x.hypot(z) / 500.).max(0.));
        assert!(blurred > 0. && blurred < 40.);
        assert!((reconstruct(20. + blurred, blurred, 0., 1.) - 20.).abs() < 1e-10);
    }

    #[test]
    fn large_feature_does_not_double_today() {
        let blurred = low_pass(-36.79, |x, z| 270. * (1. - x.hypot(z) / 2750.).max(0.));
        assert!(blurred > 100.);
        assert_eq!(reconstruct(blurred - 10., blurred, 270., 1.), 260.);
    }

    #[test]
    fn signed_overlaps_respect_the_survey_and_taper() {
        // Survey sees a dome and collapse. The younger flow is absent.
        let survey = 80. - 50.;
        assert_eq!(reconstruct(230., survey, 80. - 50. + 12., 1.), 242.);
        assert_eq!(reconstruct(230., survey, 80., 1.), 280.);
        assert_eq!(reconstruct(230., survey, 0., 0.), 230.);
    }
}
