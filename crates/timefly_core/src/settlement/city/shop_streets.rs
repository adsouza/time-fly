//! Which sides of Manhattan's streets are lined with shops, from the city's own records
//! (`tools/bakers/bake_manhattan_shops.py`): the avenues nearly end to end, the main cross
//! streets, and few of the side streets between them.
//!
//! Elsewhere the shops of a street are guessed from its width.

use crate::deep_time::YearCe;

/// Each run of shops: four 16-bit numbers, its ends' latitudes and longitudes across [`BOX`].
const RUNS: &[u8] = include_bytes!("../../../../../data/buildings/modern/manhattan_shops.bin");

/// South, west, north, east: `BOX` in the baker.
const BOX: [f64; 4] = [40.68, -74.03, 40.89, -73.90];

/// The middle of [`BOX`], and how far (m) its corners are from there.
pub const MIDDLE: [f64; 2] = [(BOX[0] + BOX[2]) / 2.0, (BOX[1] + BOX[3]) / 2.0];
pub const RADIUS_M: f64 = 13_000.0;

/// The first year (CE) the records are read for. The city drew today's shopping streets in its
/// zoning of 1961.
const FROM_CE: f64 = 1961.0;

/// Manhattan with Marble Hill, Roosevelt Island and Governors Island, down the middle of the rivers round it: latitude and
/// longitude.
const MANHATTAN: [[f64; 2]; 20] = [
    [40.6840, -74.0270],
    [40.7200, -74.0225],
    [40.7600, -74.0080],
    [40.8200, -73.9660],
    [40.8800, -73.9330],
    [40.8785, -73.9240],
    [40.8790, -73.9075],
    [40.8755, -73.9065],
    [40.8730, -73.9070],
    [40.8660, -73.9120],
    [40.8450, -73.9300],
    [40.8280, -73.9345],
    [40.8080, -73.9325],
    [40.8000, -73.9270],
    [40.7760, -73.9390],
    [40.7480, -73.9590],
    [40.7280, -73.9680],
    [40.7085, -73.9760],
    [40.7030, -74.0030],
    [40.6880, -74.0110],
];

/// One side of a street with shops: its ends on the street's centreline as latitude and
/// longitude, the shops on the right as one goes from `from` to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShopRun {
    pub from: [f64; 2],
    pub to: [f64; 2],
}

/// Whether the records tell where shops stood round `(lat, lon)` in `year`: a street there with
/// no run has none.
pub fn recorded(lat: f64, lon: f64, year: YearCe) -> bool {
    if year < FROM_CE {
        return false;
    }
    let n = MANHATTAN.len();
    (0..n).fold(false, |inside, i| {
        let ([ay, ax], [by, bx]) = (MANHATTAN[i], MANHATTAN[(i + 1) % n]);
        let crosses = (ay > lat) != (by > lat) && lon < ax + (bx - ax) * (lat - ay) / (by - ay);
        inside != crosses
    })
}

/// Every run, from south to north.
pub fn runs() -> impl Iterator<Item = ShopRun> {
    let [south, west, north, east] = BOX;
    RUNS.as_chunks().0.iter().map(move |bytes: &[u8; 8]| {
        let at = |k: usize| f64::from(u16::from_le_bytes([bytes[k], bytes[k + 1]])) / 65_535.0;
        let point = |k| {
            [
                south + (north - south) * at(k),
                west + (east - west) * at(k + 2),
            ]
        };
        ShopRun {
            from: point(0),
            to: point(4),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Metres east and north of `at`.
    fn metres(at: [f64; 2], p: [f64; 2]) -> [f64; 2] {
        let east = 111_320.0 * at[0].to_radians().cos();
        [(p[1] - at[1]) * east, (p[0] - at[0]) * 110_574.0]
    }

    /// The length (m) of shops along the streets that pass within 25 m of `at`, over 400 m of
    /// a street running `bearing` degrees.
    fn shops_by(at: [f64; 2], bearing: f64) -> f64 {
        let (e, n) = bearing.to_radians().sin_cos();
        runs()
            .map(|r| {
                let along = |p| {
                    let [x, y] = metres(at, p);
                    let (along, across): (f64, f64) = (x * e + y * n, x * n - y * e);
                    (across.abs() < 25.0).then_some(along.clamp(-200.0, 200.0))
                };
                match (along(r.from), along(r.to)) {
                    (Some(a), Some(b)) => (a - b).abs(),
                    _ => 0.0,
                }
            })
            .sum()
    }

    #[test]
    fn avenues_have_shops_and_side_streets_hardly_any() {
        // Both sides of 400 m, less the streets that cross.
        for (name, at) in [
            ("Broadway at 95th", [40.79415, -73.97215]),
            ("Amsterdam at 82nd", [40.78555, -73.97645]),
            ("Third Avenue at 80th", [40.77500, -73.95655]),
        ] {
            let m = shops_by(at, 29.0);
            assert!(m > 350.0, "{name}: {m} m of shops");
        }
        // The brownstones between West End Avenue and Riverside Drive.
        let m = shops_by([40.79330, -73.97560], 119.0);
        assert!(m < 60.0, "West 91st Street: {m} m of shops");
    }

    #[test]
    fn records_cover_manhattan_from_1961_alone() {
        let now = YearCe(2026.0);
        for (lat, lon) in [
            (40.7580, -73.9855),
            (40.8680, -73.9200),
            (40.7050, -74.0130),
        ] {
            assert!(recorded(lat, lon, now), "{lat}, {lon}");
            assert!(!recorded(lat, lon, YearCe(1950.0)));
        }
        // Brooklyn, Long Island City, Hoboken and the Bronx.
        for (lat, lon) in [
            (40.6930, -73.9900),
            (40.7470, -73.9450),
            (40.7440, -74.0300),
            (40.8280, -73.9250),
        ] {
            assert!(!recorded(lat, lon, now), "{lat}, {lon}");
        }
    }

    #[test]
    fn every_run_is_a_stretch_of_one_street_in_manhattan() {
        let mut most = 0.0f64;
        for r in runs() {
            let [x, y] = metres(r.from, r.to);
            most = most.max(x.hypot(y));
            assert!(x.hypot(y) > 3.0, "{r:?}");
            let mid = [0, 1].map(|k| (r.from[k] + r.to[k]) / 2.0);
            assert!(recorded(mid[0], mid[1], YearCe(2026.0)), "{r:?}");
        }
        assert!(runs().count() > 8_000 && most < 400.0, "{most}");
    }
}
