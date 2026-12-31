//! The open dumpsters behind the bigger buildings of North America's towns, and the raccoons in
//! them (Tony, 2026-12-28: "racoons in open dumpsters scattered around some towns").
//!
//! From sources: the Dempster brothers of Knoxville made the first dumpsters in the middle 1930s,
//! and their front-loading truck, which made them common, in the 1950s (Wikipedia, "Dumpster").
//! Raccoons live from Canada to Panama; one was seen in a suburb of Cincinnati in the 1920s, and by
//! the 1950s they lived in Washington, Chicago, Toronto and New York. They are out mostly at night,
//! but by day too where there is food to be had (Wikipedia, "Raccoon"). Germany's and Japan's towns have
//! raccoons as well, let go there since 1934 and the 1970s, but not this kind of dumpster.
//!
//! How many there are, and in how many a raccoon sits, are estimates.

use crate::deep_time::YearCe;
use crate::geo::{GeoDir, geo_to_latlon};
use crate::settlement::city::sign_language::nearest_city;

/// The year (CE) from which dumpsters stand behind buildings.
pub const DUMPSTERS_FROM_CE: YearCe = YearCe(1950.0);
/// The share (0 to 1) of a town's squares that have one, in the years from
/// [`DUMPSTERS_FROM_CE`] on, and evenly between them.
const SHARE: [(YearCe, f64); 3] = [
    (DUMPSTERS_FROM_CE, 0.3),
    (YearCe(1975.0), 0.7),
    (YearCe(1990.0), 0.85),
];

/// Where raccoons don't live (south, north, west and east, degrees): Hawaii, the far north,
/// Newfoundland, and the deserts of the south-west.
const NO_RACCOONS: [[f64; 4]; 4] = [
    [18.0, 23.0, -161.0, -154.0],
    [52.5, 84.0, -180.0, -50.0],
    [46.0, 52.5, -60.0, -52.0],
    [31.0, 37.5, -116.5, -110.5],
];

/// A dumpster's paint.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DumpsterPaint {
    Green,
    Blue,
    Brown,
    Grey,
}

impl DumpsterPaint {
    pub const ALL: [Self; 4] = [Self::Green, Self::Blue, Self::Brown, Self::Grey];

    pub fn colour(self) -> [u8; 3] {
        match self {
            Self::Green => [44, 84, 58],
            Self::Blue => [40, 74, 118],
            Self::Brown => [96, 70, 50],
            Self::Grey => [104, 108, 108],
        }
    }

    /// The paint of the dumpster that rolls `dice` (0 to 1).
    pub fn of(dice: f64) -> Self {
        match dice {
            d if d < 0.5 => Self::Green,
            d if d < 0.75 => Self::Blue,
            d if d < 0.88 => Self::Brown,
            _ => Self::Grey,
        }
    }
}

/// The share (0 to 1) of the squares of a town at `geo` in `year` that have a dumpster; `None`
/// where there are none.
pub fn dumpsters(geo: GeoDir, year: YearCe) -> Option<f64> {
    if year < DUMPSTERS_FROM_CE {
        return None;
    }
    let (_, country) = nearest_city(geo, year)?;
    if !matches!(country, "Canada" | "United States of America") {
        return None;
    }
    let (lat, lon) = geo_to_latlon(geo);
    let without = |[south, north, west, east]: &[f64; 4]| {
        (*south..=*north).contains(&lat) && (*west..=*east).contains(&lon)
    };
    if NO_RACCOONS.iter().any(without) {
        return None;
    }
    let between = SHARE.windows(2).find(|pair| year < pair[1].0);
    Some(match between {
        Some(&[(from, a), (to, b)]) => a + (b - a) * (year - from) / (to - from),
        _ => SHARE[SHARE.len() - 1].1,
    })
}

/// How many raccoons are in a dumpster, by its `dice` (0 to 1): most have some.
pub fn raccoons(dice: f64) -> usize {
    match dice {
        d if d < 0.25 => 0,
        d if d < 0.6 => 1,
        d if d < 0.88 => 2,
        _ => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn at(lat: f64, lon: f64, year: f64) -> Option<f64> {
        dumpsters(latlon_to_geo(lat, lon), YearCe(year))
    }

    #[test]
    fn dumpsters_stand_where_raccoons_live_from_1950() {
        for (lat, lon) in [
            (40.71, -74.0),
            (43.66, -79.39),
            (35.96, -83.92),
            (47.6, -122.3),
        ] {
            let shares = [1950.0, 1974.0, 1991.0, 2026.0].map(|year| at(lat, lon, year).unwrap());
            assert!(shares.is_sorted() && shares[0] < shares[3], "{shares:?}");
            assert!(shares.iter().all(|s| (0.0..=1.0).contains(s)));
            assert_eq!(at(lat, lon, 1929.0), None);
        }
        for (place, lat, lon) in [
            ("Honolulu", 21.31, -157.86),
            ("Phoenix", 33.45, -112.07),
            ("St. John's", 47.56, -52.71),
            ("London", 51.51, -0.13),
            ("Tokyo", 35.68, 139.76),
        ] {
            assert_eq!(at(lat, lon, 2026.0), None, "{place}");
        }
    }

    #[test]
    fn most_have_a_raccoon_and_few_have_three() {
        let mut found = [0; 4];
        for k in 0..100 {
            found[raccoons(f64::from(k) / 100.0)] += 1;
        }
        assert!(
            found[0] < 40 && found[1] > found[3] && found[3] > 0,
            "{found:?}"
        );
        let paints = DumpsterPaint::ALL.map(|p| {
            (0..100)
                .filter(|k| DumpsterPaint::of(f64::from(*k) / 100.0) == p)
                .count()
        });
        assert!(paints.iter().all(|&n| n > 5));
    }
}
