//! Passenger ropeways (aerial trams and gondolas): the line table, when each line runs and
//! which lines pass near a point. `data/aerialways/lines.bin`, baked by
//! `tools/bakers/bake_aerialways.py`.
use crate::{
    deep_time::CalendarYear,
    region::{REGION_SIZE_M, frame::FrameBasis, grid::RegionSpec},
};
use bevy_math::DVec2;

/// The shipped lines.
fn database() -> &'static [u8] {
    crate::packed::packed_bytes!("aerialways/lines.bin")
}

/// No line in the table ran before this year, so earlier regions draw none.
pub const FIRST_YEAR: CalendarYear = CalendarYear(1912);
/// How near the eye (m) a line's path comes for the region to draw it.
pub const RANGE: f64 = 3200.;
/// Longer than any line's path in the table, bends included (m).
const LONGEST_M: f64 = 15_000.;
/// A station's platform reaches this far (m) either side of its middle along the line.
pub const STATION_HALF_M: f64 = 9.5;
/// The ground a tower takes, half across the line and half along it (m): the feet of a high
/// tower's splayed legs and its concrete base.
const TOWER_HALF_M: DVec2 = DVec2::new(2.5, 1.5);

/// The ground a support takes, in the region's frame: a rectangle's centre, the unit direction
/// of its first side (across the line) and its half sizes (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    pub centre: DVec2,
    pub axis: DVec2,
    pub half: DVec2,
}

/// One line, its path as table points (latitude and longitude in 1e-7 degrees, then the
/// support height in metres; [`super::local`] places them).
#[derive(Clone, Copy)]
pub struct Line {
    pub id: u32,
    pub opened: u16,
    /// An aerial tram (two large cabins shuttling), else a gondola (many small ones).
    pub tram: bool,
    pub colour: [u8; 3],
    /// Cabin speed (m/s).
    pub speed: f32,
    pub points: &'static [[u8; 9]],
}

/// Every line in the table. The table is compiled in and checked by its tests; the records
/// are borrowed straight from it, even on wasm.
pub fn lines() -> impl Iterator<Item = Line> {
    let mut data = database();
    std::iter::from_fn(move || {
        if data.is_empty() {
            return None;
        }
        let (header, rest) = data.split_at(12);
        let (points, next) = rest.split_at(9 * usize::from(header[11]));
        data = next;
        Some(Line {
            id: u32::from_le_bytes(header[..4].try_into().unwrap()),
            opened: u16::from_le_bytes(header[4..6].try_into().unwrap()),
            tram: header[6] != 0,
            colour: header[7..10].try_into().unwrap(),
            speed: f32::from(header[10]) / 10.,
            points: points.as_chunks::<9>().0,
        })
    })
}

impl Line {
    /// Whether the line runs in `year` ([`super::open`]).
    pub fn runs(self, year: CalendarYear) -> bool {
        super::open(self.opened, year)
    }

    /// How far (m) either side of the line's middle its two runs hang.
    pub fn half_gauge_m(self) -> f64 {
        if self.tram { 4. } else { 2.85 }
    }

    /// Whether the support at `points[i]` is a station (the table gives those no height).
    pub fn station(self, i: usize) -> bool {
        self.points[i][8] == 0
    }

    /// The ground each support takes, its first side across the line. `points` is the line's
    /// path in the region's frame.
    pub fn footprints(self, points: &[DVec2]) -> impl Iterator<Item = Footprint> {
        (0..points.len()).map(move |i| Footprint {
            centre: points[i],
            axis: -heading(points, i).perp(),
            half: if self.station(i) {
                DVec2::new(self.half_gauge_m() + 3., STATION_HALF_M)
            } else {
                TOWER_HALF_M
            },
        })
    }

    fn path(self, basis: &FrameBasis) -> Option<Vec<DVec2>> {
        self.points.iter().map(|p| super::local(basis, p)).collect()
    }

    /// The line's path in the region's frame, if it passes within [`RANGE`] of `eye`.
    pub fn nearby(self, basis: &FrameBasis, eye: DVec2) -> Option<Vec<DVec2>> {
        if super::local(basis, &self.points[0])?.distance(eye) > RANGE + LONGEST_M {
            return None;
        }
        let points = self.path(basis)?;
        points
            .windows(2)
            .any(|p| {
                let d = p[1] - p[0];
                let t = ((eye - p[0]).dot(d) / d.length_squared()).clamp(0., 1.);
                (p[0] + d * t).distance_squared(eye) < RANGE * RANGE
            })
            .then_some(points)
    }
}

/// The unit direction a line passes `points[i]` in: halfway between the spans it joins.
pub fn heading(points: &[DVec2], i: usize) -> DVec2 {
    let before = points[i] - points[i.saturating_sub(1)];
    let after = points[(i + 1).min(points.len() - 1)] - points[i];
    (before.normalize_or_zero() + after.normalize_or_zero())
        .try_normalize()
        .unwrap_or(DVec2::Y)
}

/// The ground the stations and towers standing in the region take.
pub fn supports(spec: &RegionSpec) -> Vec<Footprint> {
    let year = spec.snapshot.year();
    if year < FIRST_YEAR {
        return Vec::new();
    }
    let basis = spec.frame().basis();
    let half = REGION_SIZE_M / 2.;
    let near = |p: DVec2, reach: f64| p.abs().max_element() < half + reach;
    lines()
        .filter(|l| l.runs(year))
        .filter(|l| super::local(&basis, &l.points[0]).is_some_and(|p| near(p, LONGEST_M)))
        .filter_map(|l| Some((l, l.path(&basis)?)))
        .flat_map(|(l, points)| l.footprints(&points).collect::<Vec<_>>())
        .filter(|a| near(a.centre, STATION_HALF_M))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::frame::RegionFrame;

    fn line(id: u32) -> Line {
        lines().find(|l| l.id == id).unwrap()
    }

    fn frame(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    #[test]
    fn database_is_well_formed_and_unknown_dates_are_present_only() {
        let mut ids = std::collections::BTreeSet::new();
        for l in lines() {
            assert!(ids.insert(l.id));
            assert!(l.points.len() >= 2 && l.speed > 0.);
            assert_eq!(l.points[0][8], 0);
            assert_eq!(l.points.last().unwrap()[8], 0);
            assert!(l.runs(CalendarYear::PRESENT));
            assert!(!l.runs(CalendarYear(1911)));
            if l.opened == 0 {
                assert!(!l.runs(CalendarYear(crate::deep_time::PRESENT_YEAR_CE - 1)));
            }
            let mut length = 0.;
            for pair in l.points.windows(2) {
                let pos = |p: &[u8; 9]| {
                    let deg =
                        |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
                    latlon_to_geo(deg(&p[..4]), deg(&p[4..8])).0
                };
                let d = pos(&pair[0]).distance(pos(&pair[1])) * 6371000.;
                assert!(d > 1.);
                length += d;
            }
            assert!(length < LONGEST_M, "way {} beyond search margin", l.id);
        }
        assert_eq!(ids.len(), 3141);
        assert!(!ids.contains(&1383312630)); // under construction
    }

    #[test]
    fn six_cities_open_in_stages_and_project_into_the_right_region() {
        for (lat, lon, openings) in [
            (40.759, -73.959, &[(22886820, 1976)][..]),
            (-22.951, -43.162, &[(29189291, 1912), (29189293, 1913)]),
            (4.603, -74.059, &[(360392328, 1955)]),
            (4.56, -74.15, &[(1383308360, 2018)]),
            (22.24, 114.174, &[(949698608, 1977), (949698609, 1977)]),
            (22.27, 113.91, &[(26351045, 2006)]),
            (19.51, -99.13, &[(732032987, 2021)]),
            (19.336, -99.019, &[(733415474, 2021), (971830671, 2021)]),
            (19.4, -99.21, &[(1185737684, 2024)]),
            (
                -16.50,
                -68.14,
                &[
                    (303448772, 2014),
                    (525274552, 2017),
                    (656749456, 2018),
                    (675876725, 2019),
                ],
            ),
            (41.044, 28.992, &[(280627255, 1993)]),
            (41.052, 28.934, &[(35384825, 2005)]),
        ] {
            for &(id, year) in openings {
                let l = line(id);
                assert!(
                    !l.runs(CalendarYear(year - 1)) && l.runs(CalendarYear(year)),
                    "{id}"
                );
                assert!(l.nearby(&frame(lat, lon), DVec2::ZERO).is_some(), "{id}");
                assert!(l.nearby(&frame(0., 0.), DVec2::ZERO).is_none());
            }
        }
    }
}
