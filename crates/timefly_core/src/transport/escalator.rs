//! Outdoor escalators: the table, when each runs, its straight flights and the ground they take.
//! `data/escalators/lines.bin`, baked by `tools/bakers/bake_escalators.py`.
use super::aerial::Footprint;
use crate::{
    deep_time::CalendarYear,
    region::{REGION_SIZE_M, frame::FrameBasis, grid::RegionSpec},
};
use bevy_math::DVec2;

const DATABASE: &[u8] = include_bytes!("../../../../data/escalators/lines.bin");
const HEADER: usize = 8;
const POINT: usize = 8;

/// No escalator in the table ran before this year, so earlier regions draw none.
pub const FIRST_YEAR: CalendarYear = CalendarYear(1992);
/// How near the eye (m) an escalator's foot comes for the region to draw it.
pub const RANGE: f64 = 1_400.;
/// Half an escalator's width, balustrades and all (m).
pub const HALF_WIDTH_M: f64 = 0.8;
/// Longer than any escalator's path in the table (m).
const LONGEST_M: f64 = 520.;
/// A longer run is split into flights of at most this, with a landing between (m).
const FLIGHT_M: f64 = 32.;
const LANDING_M: f64 = 1.6;
/// A shorter piece of a bent path is a landing people walk over (m).
pub const SHORTEST_FLIGHT_M: f64 = 4.5;
/// The slopes (rise over run) that carry an escalator: neither nearly level ground nor a cliff.
pub const CLIMBS: std::ops::RangeInclusive<f32> = 0.05..=0.9;

/// What is over an escalator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roof {
    Open,
    Glass,
    /// Medellín's Comuna 13.
    Orange,
}

/// One escalator, its path as table points from its foot to its top (latitude and longitude in
/// 1e-7 degrees; [`super::local`] places them).
#[derive(Clone, Copy)]
pub struct Escalator {
    pub id: u32,
    pub opened: u16,
    /// Whether the steps carry people down.
    pub down: bool,
    pub roof: Roof,
    points: &'static [[u8; POINT]],
}

/// Whether the game has the surveyed streets of the town at a latitude and longitude (degrees).
/// Among made-up streets an escalator would lead nowhere.
pub type Surveyed = fn(f64, f64) -> bool;

/// The escalators drawn in `year`: those that run then, on `surveyed` streets.
pub fn running(year: CalendarYear, surveyed: Surveyed) -> impl Iterator<Item = Escalator> {
    escalators().filter(move |e| e.runs(year) && e.stands_on(surveyed))
}

/// Every escalator in the table. The table is compiled in and checked by its tests.
fn escalators() -> impl Iterator<Item = Escalator> {
    let mut data = DATABASE;
    std::iter::from_fn(move || {
        if data.is_empty() {
            return None;
        }
        let (header, rest) = data.split_at(HEADER);
        let (points, next) = rest.split_at(POINT * usize::from(header[7]));
        data = next;
        Some(Escalator {
            id: u32::from_le_bytes(header[..4].try_into().unwrap()),
            opened: u16::from_le_bytes(header[4..6].try_into().unwrap()),
            down: header[6] & 1 != 0,
            roof: match header[6] >> 1 {
                0 => Roof::Open,
                1 => Roof::Glass,
                2 => Roof::Orange,
                _ => unreachable!("unknown escalator roof"),
            },
            points: points.as_chunks::<POINT>().0,
        })
    })
}

impl Escalator {
    /// Whether the escalator runs in `year` ([`super::open`]).
    fn runs(self, year: CalendarYear) -> bool {
        super::open(self.opened, year)
    }

    /// Whether its foot stands on `surveyed` streets.
    fn stands_on(self, surveyed: Surveyed) -> bool {
        let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
        let (lat, lon) = self.points[0].split_at(4);
        surveyed(degrees(lat), degrees(lon))
    }

    /// Its straight flights in the region's frame, each from foot to top, if its foot lies
    /// within `reach` (m) of `eye`.
    pub fn flights(self, basis: &FrameBasis, eye: DVec2, reach: f64) -> Option<Vec<[DVec2; 2]>> {
        if super::local(basis, &self.points[0])?.distance(eye) > reach {
            return None;
        }
        let points: Option<Vec<_>> = self.points.iter().map(|p| super::local(basis, p)).collect();
        Some(flights(&points?))
    }
}

/// The straight flights along a path. At a bend, half a landing is left on either side.
fn flights(path: &[DVec2]) -> Vec<[DVec2; 2]> {
    let mut out = Vec::new();
    let last = path.len() - 2;
    for (i, leg) in path.windows(2).enumerate() {
        let way = (leg[1] - leg[0]).normalize_or_zero();
        let foot = leg[0] + way * if i == 0 { 0. } else { LANDING_M / 2. };
        let top = leg[1] - way * if i == last { 0. } else { LANDING_M / 2. };
        let length = (top - foot).dot(way);
        if length < SHORTEST_FLIGHT_M {
            continue;
        }
        let count = ((length + LANDING_M) / (FLIGHT_M + LANDING_M)).ceil();
        let each = (length + LANDING_M) / count - LANDING_M;
        out.extend((0..count as usize).map(|k| {
            let start = foot + way * (k as f64 * (each + LANDING_M));
            [start, start + way * each]
        }));
    }
    out
}

/// The ground the escalators running in the region take.
pub fn supports(spec: &RegionSpec, surveyed: Surveyed) -> Vec<Footprint> {
    let year = spec.snapshot.year();
    if year < FIRST_YEAR {
        return Vec::new();
    }
    let basis = spec.frame().basis();
    let reach = REGION_SIZE_M / 2. * std::f64::consts::SQRT_2 + LONGEST_M;
    running(year, surveyed)
        .filter_map(|e| e.flights(&basis, DVec2::ZERO, reach))
        .flatten()
        .map(|[foot, top]| Footprint {
            centre: (foot + top) / 2.,
            axis: -(top - foot).normalize().perp(),
            half: DVec2::new(HALF_WIDTH_M, foot.distance(top) / 2.),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        geo::{geo_to_render, latlon_to_geo},
        region::frame::RegionFrame,
        settlement::city::in_building_window,
    };

    fn frame(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    fn running_near(lat: f64, lon: f64, year: CalendarYear) -> usize {
        let basis = frame(lat, lon);
        running(year, in_building_window)
            .filter(|e| e.flights(&basis, DVec2::ZERO, RANGE).is_some())
            .count()
    }

    #[test]
    fn the_table_is_well_formed_and_unknown_dates_are_present_only() {
        let mut ids = std::collections::BTreeSet::new();
        let mut first = CalendarYear::PRESENT;
        let mut flightless = 0;
        for e in escalators() {
            assert!(ids.insert(e.id));
            assert!(e.points.len() >= 2);
            assert!(e.runs(CalendarYear::PRESENT));
            if e.opened == 0 {
                assert!(!e.runs(CalendarYear::PRESENT - 1));
            } else {
                first = first.min(CalendarYear(e.opened.into()));
            }
            let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
            let foot = e.points[0];
            let basis = frame(degrees(&foot[..4]), degrees(&foot[4..]));
            let flights = e.flights(&basis, DVec2::ZERO, 1.).unwrap();
            flightless += usize::from(flights.is_empty());
            for [a, b] in flights {
                assert!(a.length() < LONGEST_M && b.length() < LONGEST_M, "{}", e.id);
                let length = a.distance(b);
                assert!((SHORTEST_FLIGHT_M..=FLIGHT_M).contains(&length), "{length}");
            }
        }
        assert_eq!(first, FIRST_YEAR);
        assert!(flightless < 5, "{flightless} have only short, bent pieces");
    }

    #[test]
    fn the_hill_towns_have_theirs_from_their_opening() {
        let present = CalendarYear::PRESENT;
        assert!(running_near(41.4125, 2.1500, present) >= 8, "Park Güell");
        assert!(running_near(41.3690, 2.1530, present) >= 4, "Montjuïc");
        // Hong Kong's Central–Mid-Levels escalators opened in 1993, Comuna 13's in 2011.
        for (lat, lon, opened, least) in
            [(22.2805, 114.1517, 1993, 12), (6.2487, -75.6217, 2011, 1)]
        {
            assert_eq!(running_near(lat, lon, CalendarYear(opened - 1)), 0);
            assert!(running_near(lat, lon, CalendarYear(opened)) >= least);
        }
        assert_eq!(running_near(0., 0., present), 0);
        assert!(running_near(43.4654, -3.8033, present) >= 4, "Santander");
        assert!(running_near(43.1840, -2.4750, present) >= 8, "Eibar");
        // Andoain's streets aren't surveyed.
        assert_eq!(running_near(43.2194, -2.0219, present), 0);
    }

    #[test]
    fn a_long_or_bent_path_has_landings_between_its_flights() {
        let straight = flights(&[DVec2::ZERO, DVec2::X * 100.]);
        assert_eq!(straight.len(), 4);
        assert_eq!(straight[0][0], DVec2::ZERO);
        assert!((straight[3][1] - DVec2::X * 100.).length() < 1e-9);
        for pair in straight.windows(2) {
            assert!((pair[0][1].distance(pair[1][0]) - LANDING_M).abs() < 1e-9);
        }
        let bent = flights(&[
            DVec2::ZERO,
            DVec2::X * 20.,
            DVec2::new(20., 3.),
            DVec2::new(0., 3.),
        ]);
        assert_eq!(bent.len(), 2, "the short turn is walked");
        assert!((bent[0][1].x - (20. - LANDING_M / 2.)).abs() < 1e-9);
        assert_eq!(bent[1][1], DVec2::new(0., 3.));
    }
}
