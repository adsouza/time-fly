//! The stars of a date, and the figures (constellations) drawn between them.
//!
//! The bright stars and the 88 figures come from `data/sky/stars.json`
//! (`tools/bakers/bake_stars.py`). Two things move them as the years go back:
//!
//! - **The Earth's axis** swings round the pole of the ecliptic once in [`PRECESSION_YEARS`], so
//!   the whole sky turns about another pole star: Thuban when the pyramids rose, Vega in the Ice
//!   Age.
//! - **Each star drifts** at its own measured rate. The figures hardly change over the whole of
//!   history; a hundred thousand years bend the Plough out of shape.
//!
//! A star is taken to drift in a straight line across the sky, which leaves out its motion toward or
//! away from us. By [`FIGURES_UNTIL_YEARS`] that no longer tells what the figures were, and they are
//! left out; from [`KNOWN_UNTIL_YEARS`] on none of today's stars can be placed at all, and most of
//! them weren't in our part of the Galaxy, so the older skies are made up: as many stars, as
//! bright, strewn toward the Milky Way as today's are.

use std::sync::LazyLock;

use bevy_math::{DMat3, DQuat, DVec3};
use serde::Deserialize;

use crate::deep_time::YearsBp;

/// The years the axis takes to swing once round the ecliptic's pole.
pub const PRECESSION_YEARS: f64 = 25_772.0;
/// The tilt of the axis (degrees), held at today's as the polar circles are.
const TILT_DEG: f64 = 23.44;
/// The figures are drawn back to this age (years before present).
pub const FIGURES_UNTIL_YEARS: f64 = 300_000.0;
/// Today's stars are placed back to this age.
pub const KNOWN_UNTIL_YEARS: f64 = 1.0e6;

/// The Milky Way's north pole and its centre (J2000 right ascension and declination, degrees).
const GALACTIC_POLE_DEG: (f64, f64) = (192.8595, 27.1283);
const GALACTIC_CENTRE_DEG: (f64, f64) = (266.4050, -28.9362);

#[derive(Deserialize)]
struct Table {
    /// Right ascension and declination (degrees, J2000), drift east and north (arcseconds a year),
    /// V magnitude and B-V colour; brightest first.
    stars: Vec<[f64; 6]>,
    figures: std::collections::BTreeMap<String, Vec<Vec<u16>>>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/sky/stars.json"))
        .expect("data/sky/stars.json is checked by the tests")
});

/// A star as it stands on one date.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    /// Its direction in the date's equatorial frame: x toward the spring equinox, z the north
    /// celestial pole.
    pub dir: DVec3,
    /// V magnitude: smaller is brighter.
    pub magnitude: f64,
    /// B-V colour: about -0.3 for the bluest, 0.6 for the Sun, 1.8 for the reddest.
    pub colour: f64,
}

/// The sky of one date.
#[derive(Clone, Debug, PartialEq)]
pub struct Sky {
    pub stars: Vec<Star>,
    /// The figures' lines, each between two of `stars`.
    pub lines: Vec<[u16; 2]>,
    /// The Milky Way's north pole and its centre, in the stars' frame.
    pub galactic_pole: DVec3,
    pub galactic_centre: DVec3,
}

fn direction(ra_deg: f64, dec_deg: f64) -> DVec3 {
    let ((sr, cr), (sd, cd)) = (
        ra_deg.to_radians().sin_cos(),
        dec_deg.to_radians().sin_cos(),
    );
    DVec3::new(cd * cr, cd * sr, sd)
}

/// From the equatorial frame of J2000 to that of `age`.
fn precession(age: YearsBp) -> DQuat {
    let tilt = DQuat::from_rotation_x(TILT_DEG.to_radians());
    // A star's longitude along the ecliptic grows as the equinox backs along it, so it was less.
    let turned = -std::f64::consts::TAU * (age.0 / PRECESSION_YEARS).fract();
    tilt * DQuat::from_rotation_z(turned) * tilt.inverse()
}

/// Where the star of `row` stood at `age` among today's directions.
fn drifted([ra, dec, east, north, ..]: [f64; 6], age: YearsBp) -> DVec3 {
    let dir = direction(ra, dec);
    let toward_east = DVec3::new(-ra.to_radians().sin(), ra.to_radians().cos(), 0.0);
    let toward_north = dir.cross(toward_east);
    let per_year = (toward_east * east + toward_north * north) * (1.0 / 3600.0f64).to_radians();
    (dir - per_year * age.0).normalize()
}

/// A number in 0..1 from `seed` (SplitMix64).
fn random(seed: u64) -> f64 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// A made-up place for star `i` of the sky at `age`, denser toward the Milky Way's plane.
fn made_up(i: usize, age: YearsBp, pole: DVec3, centre: DVec3) -> DVec3 {
    let seed = age.0.to_bits() ^ ((i as u64) << 20);
    let (sin_lon, cos_lon) = (std::f64::consts::TAU * random(seed)).sin_cos();
    let across = 2.0 * random(seed.wrapping_add(1)) - 1.0;
    let sin_lat = across * across.abs().sqrt();
    let level = (1.0 - sin_lat * sin_lat).sqrt();
    (centre * cos_lon + pole.cross(centre) * sin_lon) * level + pole * sin_lat
}

/// The sky at `age`.
pub fn sky_at(age: YearsBp) -> Sky {
    let turn = precession(age);
    let pole = direction(GALACTIC_POLE_DEG.0, GALACTIC_POLE_DEG.1);
    let centre = direction(GALACTIC_CENTRE_DEG.0, GALACTIC_CENTRE_DEG.1);
    let centre = (centre - pole * centre.dot(pole)).normalize();
    let known = age.0 < KNOWN_UNTIL_YEARS;
    let stars = TABLE
        .stars
        .iter()
        .enumerate()
        .map(|(i, &row)| {
            let dir = if known {
                drifted(row, age)
            } else {
                made_up(i, age, pole, centre)
            };
            Star {
                dir: turn * dir,
                magnitude: row[4],
                colour: row[5],
            }
        })
        .collect();
    let lines = if age.0 <= FIGURES_UNTIL_YEARS {
        TABLE
            .figures
            .values()
            .flatten()
            .flat_map(|line| line.windows(2).map(|ends| [ends[0], ends[1]]))
            .collect()
    } else {
        Vec::new()
    };
    Sky {
        stars,
        lines,
        galactic_pole: turn * pole,
        galactic_centre: turn * centre,
    }
}

/// The turn from a sky's equatorial frame to a region's own at latitude `lat_deg`: x east, y up, z
/// south. It is midnight at midwinter there, as it is polar night: the sun stands opposite, below
/// the horizon, so Orion is up in the north and the Milky Way's heart in the south.
pub fn sky_to_region(lat_deg: f64) -> DMat3 {
    let (sl, cl) = lat_deg.to_radians().sin_cos();
    // The right ascension overhead: opposite the sun's at the winter solstice of each half.
    let (st, ct) = if lat_deg < 0.0 {
        (-1.0, 0.0)
    } else {
        (1.0, 0.0)
    };
    let up = DVec3::new(cl * ct, cl * st, sl);
    let east = DVec3::new(-st, ct, 0.0);
    let south = east.cross(up);
    DMat3::from_cols(east, up, south).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The catalogue's star nearest a J2000 place, by its index.
    fn star(ra_deg: f64, dec_deg: f64) -> usize {
        let at = direction(ra_deg, dec_deg);
        let sky = sky_at(YearsBp(0.0));
        let near = |i: &usize| sky.stars[*i].dir.angle_between(at);
        let i = (0..sky.stars.len())
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .unwrap();
        assert!(near(&i).to_degrees() < 0.02);
        i
    }

    fn from_pole_deg(i: usize, age: f64) -> f64 {
        sky_at(YearsBp(age)).stars[i]
            .dir
            .angle_between(DVec3::Z)
            .to_degrees()
    }

    #[test]
    fn the_table_is_whole() {
        let sky = sky_at(YearsBp(0.0));
        assert!(sky.stars.len() > 2_800 && sky.lines.len() > 700);
        assert_eq!(TABLE.figures.len(), 88);
        assert!(TABLE.stars.is_sorted_by(|a, b| a[4] <= b[4]));
        // Sirius first.
        assert!((sky.stars[0].magnitude + 1.46).abs() < 1e-9);
        for [a, b] in &sky.lines {
            assert!(usize::from(*a.max(b)) < sky.stars.len());
        }
        assert!(
            sky.stars
                .iter()
                .all(|s| (s.dir.length() - 1.0).abs() < 1e-9)
        );
    }

    #[test]
    fn the_pole_star_changes_as_the_axis_swings() {
        let (polaris, thuban, vega) = (
            star(37.95, 89.264),
            star(211.097, 64.376),
            star(279.234, 38.784),
        );
        assert!(from_pole_deg(polaris, 0.0) < 1.0);
        // The pyramids' pole star, about 2800 BCE.
        assert!(
            from_pole_deg(thuban, 4_800.0) < 1.5,
            "{}",
            from_pole_deg(thuban, 4_800.0)
        );
        assert!(from_pole_deg(polaris, 4_800.0) > 20.0);
        // Vega about 12,000 BCE, never nearer than 4 degrees or so.
        assert!(
            from_pole_deg(vega, 14_000.0) < 7.0,
            "{}",
            from_pole_deg(vega, 14_000.0)
        );
        // A whole swing later the axis is back.
        assert!(from_pole_deg(polaris, PRECESSION_YEARS) < 1.0);
    }

    #[test]
    fn the_figures_bend_only_over_the_ice_ages() {
        // The Plough's two ends, Dubhe and Alkaid, drift the other way from the five between.
        let (dubhe, merak) = (star(165.932, 61.751), star(165.460, 56.382));
        let apart = |age: f64| {
            let sky = sky_at(YearsBp(age));
            sky.stars[dubhe]
                .dir
                .angle_between(sky.stars[merak].dir)
                .to_degrees()
        };
        assert!((apart(5_000.0) - apart(0.0)).abs() < 0.3);
        assert!((apart(100_000.0) - apart(0.0)).abs() > 2.0);
        assert!(!sky_at(YearsBp(FIGURES_UNTIL_YEARS)).lines.is_empty());
        assert!(sky_at(YearsBp(KNOWN_UNTIL_YEARS)).lines.is_empty());
    }

    #[test]
    fn older_skies_are_made_up_and_each_its_own() {
        let (a, b) = (sky_at(YearsBp(66.0e6)), sky_at(YearsBp(150.0e6)));
        assert_eq!(a, sky_at(YearsBp(66.0e6)));
        let shared = a
            .stars
            .iter()
            .zip(&b.stars)
            .filter(|(a, b)| a.dir.angle_between(b.dir) < 0.1);
        assert!(shared.count() < 60);
        // Denser toward the Milky Way, and on every side of the sky.
        let near = a
            .stars
            .iter()
            .filter(|s| s.dir.dot(a.galactic_pole).abs() < 0.25)
            .count();
        assert!(
            near > a.stars.len() * 3 / 10 && near < a.stars.len() * 6 / 10,
            "{near}"
        );
        let north = a.stars.iter().filter(|s| s.dir.z > 0.0).count();
        assert!((1_200..1_700).contains(&north), "{north}");
    }

    #[test]
    fn the_sky_hangs_as_it_does_on_a_midwinter_midnight() {
        let sky = sky_at(YearsBp(0.0));
        // Over Tromso the pole star stands north, as high as the latitude.
        let turn = sky_to_region(69.65);
        let polaris = turn * sky.stars[star(37.95, 89.264)].dir;
        assert!((polaris.y.asin().to_degrees() - 69.65).abs() < 1.0 && polaris.z < 0.0);
        // Orion's belt is up in the south.
        let belt = turn * sky.stars[star(84.053, -1.202)].dir;
        assert!(belt.y > 0.25 && belt.z > 0.8, "{belt}");
        // East is east: Leo rises there as Pisces sets.
        assert!((turn * direction(180.0, 0.0)).x > 0.9);
        // Over the Antarctic the Milky Way's heart is up in the north, and the Southern Cross high.
        let turn = sky_to_region(-77.85);
        let heart = turn * sky.galactic_centre;
        assert!(heart.y > 0.5 && heart.z < 0.0, "{heart}");
        assert!((turn * direction(187.79, -57.11)).y > 0.7);
        assert!((turn.determinant() - 1.0).abs() < 1e-9);
    }
}
