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

/// Survey contribution in the site's own frame. Precompute the signed sum
/// on a fine lattice once, then convolve at the 60 arcsecond sample centres.
/// The four-sigma apron includes features just outside a sample's cell.
pub(super) struct Survey {
    step: [f64; 2],
    half: [usize; 2],
    values: Vec<f32>,
}
impl Survey {
    pub fn new(lat: f64, radius: f64, delta: impl Fn(f64, f64) -> f64) -> Self {
        let step = [1853.25 * lat.to_radians().cos().abs().max(0.1), 1853.25];
        let half = step.map(|s| (radius / s).ceil() as usize + 1);
        let [nx, nz] = half.map(|n| 2 * n + 1);
        let width = (nx - 1) * 8 + 33;
        let rows = (nz - 1) * 8 + 33;
        let mut fine = Vec::with_capacity(width * rows);
        for j in 0..rows {
            for i in 0..width {
                let u = i as f64 - (width / 2) as f64;
                let v = j as f64 - (rows / 2) as f64;
                fine.push(delta(u * step[0] / 8., v * step[1] / 8.));
            }
        }
        let weights: [f64; 33] = std::array::from_fn(|i| (-((i as f64 - 16.).powi(2)) / 32.).exp());
        let norm = weights.iter().sum::<f64>().powi(2);
        let mut values = Vec::with_capacity(nx * nz);
        for j in 0..nz {
            for i in 0..nx {
                let mut sum = 0.;
                for (k, w) in weights.iter().enumerate() {
                    let start = (j * 8 + k) * width + i * 8;
                    sum += w * fine[start..start + 33]
                        .iter()
                        .zip(&weights)
                        .map(|(v, w)| v * w)
                        .sum::<f64>();
                }
                values.push((sum / norm) as f32);
            }
        }
        Self { step, half, values }
    }
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let u = x / self.step[0] + self.half[0] as f64;
        let v = z / self.step[1] + self.half[1] as f64;
        let stride = self.half[0] * 2 + 1;
        let k = v.floor() as usize * stride + u.floor() as usize;
        let row = |i: usize| {
            f64::from(self.values[i]) * (1. - u.fract()) + f64::from(self.values[i + 1]) * u.fract()
        };
        row(k) * (1. - v.fract()) + row(k + stride) * v.fract()
    }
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
            let survey = Survey::new(lat, 3000., |x, z| {
                (-0.5 * (x * x + z * z) / width.powi(2)).exp()
            });
            assert!((survey.at(0., 0.) - observed).abs() < 1e-6);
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
