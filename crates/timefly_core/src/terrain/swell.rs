//! How high the sea's swell may stand: the waves that raise and lower the drawn surface of
//! standing water off the shore (`water.wesl`'s vertex stage). The fly takes the highest of them
//! for the water's surface, so none ever rises over it or its camera.

use super::WaterSample;
use crate::hydrology::params::RIBBON_NONE_M;

/// The swell's directional components.
pub const SWELL_COMPONENTS: usize = 3;
/// Each swell component's height amplitude (m).
pub const SWELL_AMPLITUDE_M: f32 = 0.5;
/// The highest the swell raises the water (m): every component cresting together.
pub const SWELL_TALLEST_M: f32 = SWELL_AMPLITUDE_M * SWELL_COMPONENTS as f32;
/// Sea-floor depths (m): no displacement shallower than the first, full deeper than the second,
/// so the swell doesn't pile up on beaches.
pub const SWELL_FADE_DEPTH_M: [f32; 2] = [2.0, 10.0];

/// How high (m) the tallest swell stands over the level of `water` at rest: 0 on rivers, which
/// have none, and in the shallows. A tide in a river's mouth or a creek stills the swell further,
/// which this leaves out.
pub fn swell_crest_m(water: &WaterSample) -> f32 {
    if f64::from(water.ribbon_m) < RIBBON_NONE_M {
        return 0.0;
    }
    let [none, full] = SWELL_FADE_DEPTH_M;
    let t = ((water.thickness_m - none) / (full - none)).clamp(0.0, 1.0);
    SWELL_TALLEST_M * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_standing_water_off_the_shore_has_a_swell() {
        let crest = |thickness_m: f32, ribbon_m: f64| {
            swell_crest_m(&WaterSample {
                level_m: 0.0,
                thickness_m,
                ribbon_m: ribbon_m as f32,
                half_width_m: 0.0,
                flow: [0.0; 2],
            })
        };
        assert_eq!(crest(30.0, RIBBON_NONE_M), SWELL_TALLEST_M);
        assert_eq!(crest(10.0, RIBBON_NONE_M), SWELL_TALLEST_M);
        assert_eq!(crest(6.0, RIBBON_NONE_M), 0.5 * SWELL_TALLEST_M);
        assert_eq!(crest(2.0, RIBBON_NONE_M), 0.0);
        assert_eq!(crest(-3.0, RIBBON_NONE_M), 0.0);
        assert_eq!(crest(30.0, 400.0), 0.0);
        assert_eq!(crest(30.0, -RIBBON_NONE_M), 0.0);
    }
}
