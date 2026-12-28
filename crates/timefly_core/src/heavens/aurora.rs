//! Where the auroras stand: ovals round the magnetic poles, pushed toward midnight.
//!
//! An auroral oval lies about 23° from the magnetic pole at midnight and 13° from it at noon (the
//! quiet-to-moderate oval of Feldstein and Starkov, 1967), which is a circle whose centre is moved
//! about 5° toward the night. Quiet nights draw it in and storms push it out, over some 58° to 80°
//! of magnetic latitude, so a region's night can fairly have it stand near the fly: every polar
//! night in the game is a good one.
//!
//! **The magnetic poles** are the dipole's, today at 80.8° N, 72.8° W and its antipode. The dipole
//! leans about 10° from the spin axis and its lean wanders round it over centuries; averaged over a
//! few thousand years it stands along the axis (the geocentric axial dipole, which palaeomagnetic
//! reconstructions such as the game's plate model rest on). So past [`LEAN_KEPT_YEARS`] the poles
//! ease onto the axis, by [`LEAN_GONE_YEARS`]. Reversals swap the poles' signs, not the ovals.

use bevy_math::DVec3;

use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};

/// The dipole's north pole today (degrees north, degrees east).
const MAGNETIC_NORTH_DEG: (f64, f64) = (80.8, -72.8);
/// Back to this age (years before present) the dipole leans as it does today.
pub const LEAN_KEPT_YEARS: f64 = 500.0;
/// From this age on it stands along the spin axis.
pub const LEAN_GONE_YEARS: f64 = 3_000.0;

/// An oval's radius (degrees).
pub const OVAL_RADIUS_DEG: f64 = 18.5;
/// How far (degrees) an oval's centre lies from its magnetic pole, toward midnight.
pub const NIGHT_SHIFT_DEG: f64 = 4.5;

/// The least and most a region's nearest arc may lie from its magnetic pole (degrees).
const REGION_COLATITUDE_DEG: (f64, f64) = (5.0, 32.0);

/// The magnetic north pole at `age`, in the era's frame; the south pole is its antipode.
pub fn magnetic_north(age: YearsBp) -> RenderDir {
    let (lat, lon) = MAGNETIC_NORTH_DEG;
    let lean =
        1.0 - ((age.0 - LEAN_KEPT_YEARS) / (LEAN_GONE_YEARS - LEAN_KEPT_YEARS)).clamp(0.0, 1.0);
    geo_to_render(latlon_to_geo(90.0 - (90.0 - lat) * lean, lon))
}

/// The ovals of one moment: the same north and south, mirrored through the Earth's centre but for
/// the push toward midnight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ovals {
    /// The magnetic axis, toward the north.
    pub axis: DVec3,
    /// Square to it, toward midnight.
    pub midnight: DVec3,
    /// How far each oval's centre is moved toward midnight (radians).
    pub shift: f64,
    /// Each arc's distance from the oval's centre (radians), from the pole outward.
    pub arcs: [f64; 4],
}

/// `toward`, made square to `axis`; any square direction where they line up.
fn square_to(axis: DVec3, toward: DVec3) -> DVec3 {
    let across = toward - axis * toward.dot(axis);
    if across.length() > 1e-6 {
        across.normalize()
    } else {
        axis.any_orthonormal_vector()
    }
}

/// The ovals seen from orbit at `age`, under a sun in direction `sun`.
pub fn over_the_globe(age: YearsBp, sun: DVec3) -> Ovals {
    let axis = magnetic_north(age).0;
    Ovals {
        axis,
        midnight: square_to(axis, -sun),
        shift: NIGHT_SHIFT_DEG.to_radians(),
        arcs: [-2.6, -0.7, 0.4, 2.0].map(|d: f64| (OVAL_RADIUS_DEG + d).to_radians()),
    }
}

/// The arcs of a region's sky, in degrees farther from the magnetic pole than its centre: one low
/// toward the pole, one high up on that side, one almost overhead and one toward the equator.
const REGION_ARCS_DEG: [f64; 4] = [-4.6, -1.5, 0.25, 2.4];

/// The ovals over a region centred in direction `centre` at `age`: midnight is there, and the arcs
/// stand round its zenith, as near as an oval comes.
pub fn over_a_region(age: YearsBp, centre: RenderDir) -> Ovals {
    let axis = magnetic_north(age).0;
    let centre = centre.0.normalize();
    let from_pole = centre.dot(axis).abs().clamp(0.0, 1.0).acos().to_degrees();
    let (least, most) = REGION_COLATITUDE_DEG;
    let near = from_pole.clamp(least, most) - NIGHT_SHIFT_DEG;
    Ovals {
        axis,
        midnight: square_to(axis, centre),
        shift: NIGHT_SHIFT_DEG.to_radians(),
        arcs: REGION_ARCS_DEG.map(|d| (near + d).max(1.0).to_radians()),
    }
}

impl Ovals {
    /// The centre of the oval on the side of `at`.
    pub fn centre(&self, at: DVec3) -> DVec3 {
        let pole = self.axis * at.dot(self.axis).signum();
        (pole + self.midnight * self.shift.tan()).normalize()
    }

    /// How far (radians) `at` lies from the centre of the oval on its side.
    pub fn from_centre(&self, at: DVec3) -> f64 {
        self.centre(at).angle_between(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_latlon, render_to_geo};

    fn at(lat: f64, lon: f64) -> DVec3 {
        geo_to_render(latlon_to_geo(lat, lon)).0
    }

    #[test]
    fn the_magnetic_pole_leans_today_and_stands_on_the_axis_long_ago() {
        let (lat, lon) = geo_to_latlon(render_to_geo(magnetic_north(YearsBp(0.0))));
        assert!((lat - 80.8).abs() < 1e-9 && (lon + 72.8).abs() < 1e-9);
        for age in [LEAN_GONE_YEARS, 20_000.0, 66.0e6] {
            assert!(
                magnetic_north(YearsBp(age)).0.distance(DVec3::Y) < 1e-9,
                "{age}"
            );
        }
        let (lat, _) = geo_to_latlon(render_to_geo(magnetic_north(YearsBp(1_750.0))));
        assert!((85.0..86.0).contains(&lat), "{lat}");
    }

    #[test]
    fn the_oval_hangs_lower_at_midnight_than_at_noon() {
        let sun = DVec3::new(0.55, 0.32, 0.77).normalize();
        let ovals = over_the_globe(YearsBp(0.0), sun);
        for side in [1.0, -1.0] {
            let pole = ovals.axis * side;
            let from_pole = |toward: DVec3| {
                (1..4_000)
                    .map(|k| f64::from(k) / 100.0)
                    .find(|deg| {
                        let (s, c) = deg.to_radians().sin_cos();
                        ovals.from_centre(pole * c + toward * s) >= OVAL_RADIUS_DEG.to_radians()
                    })
                    .unwrap()
            };
            let (midnight, noon) = (from_pole(ovals.midnight), from_pole(-ovals.midnight));
            assert!((22.5..23.5).contains(&midnight), "{midnight}");
            assert!((13.5..14.5).contains(&noon), "{noon}");
        }
        assert!(ovals.midnight.dot(sun) < 0.0 && ovals.midnight.dot(ovals.axis).abs() < 1e-12);
    }

    #[test]
    fn a_polar_region_has_arcs_round_its_zenith() {
        // Tromso, Longyearbyen, Utqiagvik, Murmansk, the Antarctic Peninsula and McMurdo.
        for (lat, lon) in [
            (69.65, 18.96),
            (78.22, 15.65),
            (71.29, -156.79),
            (68.97, 33.08),
            (-68.0, -67.0),
            (-77.85, 166.67),
        ] {
            let here = at(lat, lon);
            let ovals = over_a_region(YearsBp(0.0), RenderDir(here));
            let from = ovals.from_centre(here).to_degrees();
            let away = ovals.arcs.map(|a| a.to_degrees() - from);
            // One within 200 km of overhead, others to both sides, all in sight.
            assert!(away.iter().any(|a| a.abs() < 1.8), "{lat} {lon}: {away:?}");
            assert!(away[0] < -1.0 && away[3] > 1.0, "{lat} {lon}: {away:?}");
            assert!(away.iter().all(|a| a.abs() < 8.0), "{lat} {lon}: {away:?}");
        }
        // At a magnetic pole itself they still ring it, within the horizon's reach.
        let pole = magnetic_north(YearsBp(0.0));
        let ovals = over_a_region(YearsBp(0.0), pole);
        assert!(ovals.midnight.is_finite());
        assert!(
            ovals
                .arcs
                .iter()
                .all(|a| a.to_degrees() >= 1.0 && a.to_degrees() < 10.0)
        );
    }
}
