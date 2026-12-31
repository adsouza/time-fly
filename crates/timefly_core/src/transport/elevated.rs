//! New York's elevated lines: their stations, the tracks through them and the trains' trips.
//! `data/railways/nyc_elevated.json`, baked by `tools/bakers/bake_elevated.py` from the MTA's lists
//! and OpenStreetMap's tracks and platforms.
//!
//! The table holds every track in the open that the trains of these lines run on, so it stands in
//! for the regional rail tile's there: those are a metre coarser than a platform's edge allows,
//! and say nothing of the years before the Present. [`decks`] finds how high they run, [`trips`]
//! when the trains do.
//!
//! A station has its own frame, as an underground one ([`super::subway`]) has: metres east and
//! north of its anchor. Its platforms and tracks lie along its halls' axes.

pub mod decks;
pub mod trips;

use std::sync::LazyLock;

use bevy_math::DVec2;

use super::subway::{Division, Hall, Site};
use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::frame::FrameBasis,
};

/// Every line in the table ran through by this year. The first ones, over wooden trains of the
/// 1880s, are the dated survey's.
pub const FIRST_STATIONS: CalendarYear = CalendarYear(1920);
/// The latitude and longitude (degrees) that the tracks are measured from, and a degree of each
/// there (m), as in `tools/bakers/subway_hall.py`.
const ORIGIN: [f64; 2] = [40.74, -73.95];
const NORTH_M: f64 = 111_050.0;
static EAST_M: LazyLock<f64> = LazyLock::new(|| 111_319.5 * ORIGIN[0].to_radians().cos());
/// Farther than any part of a station lies from its anchor (m).
const REACH_M: f64 = 190.0;

/// An elevated station.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Station {
    pub name: String,
    /// The MTA's id of its stop.
    pub stop: String,
    pub division: Division,
    /// The routes that stop there today.
    pub routes: Vec<String>,
    opened: u16,
    /// Latitude and longitude (degrees).
    pub(super) at: [f64; 2],
    /// The platforms and tracks, the lower deck's first where there are two.
    pub halls: Vec<Hall>,
    /// The station houses under the tracks: from where to where they lie along the first hall's
    /// axis, and across it (m).
    pub rooms: Vec<[f64; 4]>,
    pub stairs: Vec<Stair>,
    /// The stairs from the houses up to the first hall's platforms.
    pub flights: Vec<Flight>,
}

/// A stair from the sidewalk up to a station house.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Stair {
    /// The middle of its lowest step, and the unit direction it goes up in.
    pub at: [f64; 2],
    pub dir: [f64; 2],
}

/// How long (m) a street stair is, and one up to a platform, whatever they climb.
pub const STAIR_RUN_M: f64 = 6.4;
pub const FLIGHT_RUN_M: f64 = 8.63;

/// A stair from a station house up to a platform.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Flight {
    /// The middle of its lowest step: how far along the hall's axis, and to its left.
    pub at: [f64; 2],
    /// Whether it goes up along the axis, 1, or back, -1.
    pub way: f64,
    pub platform: usize,
}

/// A length of track between two switches.
#[derive(Clone, Debug, serde::Deserialize)]
struct Track {
    /// How far (m) over the ground it runs: 0 on the ground.
    rise: f64,
    since: u16,
    /// Whether it is under a street or a building, where nothing is drawn.
    #[serde(default)]
    under: bool,
    /// Its points, in cm: the first from the origin, and each from the one before.
    at: Vec<i32>,
}

#[derive(serde::Deserialize)]
struct Table {
    stations: Vec<Station>,
    tracks: Vec<Track>,
    trips: Vec<trips::Trip>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/railways/nyc_elevated.json"))
        .expect("the elevated lines")
});

/// A place in metres east and north of the tracks' origin.
pub(super) fn metres(lat: f64, lon: f64) -> DVec2 {
    DVec2::new((lon - ORIGIN[1]) * *EAST_M, (lat - ORIGIN[0]) * NORTH_M)
}

/// Every station of the table, which is compiled in and checked by its tests.
pub fn stations() -> &'static [Station] {
    &TABLE.stations
}

impl Station {
    /// Whether it is open in `year`.
    pub fn is_open(&self, year: CalendarYear) -> bool {
        year >= CalendarYear(i32::from(self.opened))
    }

    /// Its frame in the region of `basis`; `None` on the far side of the Earth. It keeps the
    /// table's own proportions, so that the tracks lie in it where they do in the region.
    pub fn site(&self, basis: &FrameBasis) -> Option<Site> {
        const STEP_M: f64 = 100.0;
        let [lat, lon] = self.at;
        let anchor = point(basis, lat, lon)?;
        let to = |lat, lon| Some((point(basis, lat, lon)? - anchor) / STEP_M);
        Some(Site {
            anchor,
            east: to(lat, lon + STEP_M / *EAST_M)?,
            north: to(lat + STEP_M / NORTH_M, lon)?,
        })
    }

    /// A point of its frame, from the tracks' origin.
    fn measured(&self, p: DVec2) -> DVec2 {
        let [lat, lon] = self.at;
        metres(lat, lon) + p
    }
}

/// The region's point at a latitude and longitude.
fn point(basis: &FrameBasis, lat: f64, lon: f64) -> Option<DVec2> {
    let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
    Some(DVec2::new(x, z))
}

/// Whether the region of `basis` reaches the city.
fn in_new_york(basis: &FrameBasis) -> bool {
    const FAR_M: f64 = 400_000.0;
    point(basis, ORIGIN[0], ORIGIN[1]).is_some_and(|p| p.length() < FAR_M)
}

/// The stations open in `year` that reach within `reach_m` of `near`, with their numbers in
/// [`stations`].
pub fn near_by(
    basis: &FrameBasis,
    year: CalendarYear,
    near: DVec2,
    reach_m: f64,
) -> impl Iterator<Item = (usize, &'static Station, Site)> {
    let open = year >= FIRST_STATIONS && in_new_york(basis);
    let found = if open { stations() } else { &[] };
    found.iter().enumerate().filter_map(move |(i, s)| {
        let site = s.is_open(year).then(|| s.site(basis))??;
        (site.anchor.distance(near) <= reach_m + REACH_M).then_some((i, s, site))
    })
}

/// The ground that the street stairs open in `year` take within `reach_m` of `near`, as
/// [`super::subway::Opening::ground`] has it: each one's centre, the direction of its first side,
/// and half its sides. The landing at its top counts too: a house or a pole would reach it.
pub fn stairs_near(
    basis: &FrameBasis,
    year: CalendarYear,
    near: DVec2,
    reach_m: f64,
) -> Vec<[DVec2; 3]> {
    const BEFORE_M: f64 = 1.8;
    const LANDING_M: f64 = 2.0;
    let long = STAIR_RUN_M + LANDING_M;
    near_by(basis, year, near, reach_m)
        .flat_map(|(_, station, site)| station.stairs.iter().map(move |s| (s, site)))
        .map(|(stair, site)| {
            let along = site.along(stair.dir).normalize();
            [
                site.at(stair.at) + along * (long - BEFORE_M) / 2.0,
                along,
                DVec2::new((long + BEFORE_M) / 2.0, 1.4),
            ]
        })
        .filter(|g| g[0].distance(near) <= reach_m)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::region::grid::RegionSpec;

    fn basis(lat: f64, lon: f64) -> FrameBasis {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        RegionSpec::new(dir, YearsBp::of_year(1950), 1)
            .frame()
            .basis()
    }

    #[test]
    fn the_table_holds_the_elevated_stations() {
        assert_eq!(stations().len(), 152);
        for s in stations() {
            assert!(!s.halls.is_empty() && !s.rooms.is_empty(), "{}", s.name);
            assert!(s.stairs.len() >= 2, "{} has no two ways in", s.name);
            assert!(i32::from(s.opened) >= FIRST_STATIONS.get());
            for hall in &s.halls {
                let length = hall.length_m();
                assert!((120.0..300.0).contains(&length), "{} {length}", s.name);
                assert!(s.rooms.iter().all(|r| r[0] > 5.0 && r[1] < length - 5.0));
                assert!(hall.tracks.windows(2).all(|t| t[1] - t[0] > 3.5));
                for &[low, high] in &hall.platforms {
                    assert!(high - low > 2.9, "{}: {low} {high}", s.name);
                    let beside = |edge: f64| {
                        let mut away = hall.tracks.iter().map(|t| (t - edge).abs());
                        away.any(|d| (1.6..1.7).contains(&d))
                    };
                    assert!(beside(low) || beside(high), "{} has no track", s.name);
                    // No train through a platform.
                    let clear = |t: &f64| *t < low - 1.6 || *t > high + 1.6;
                    assert!(hall.tracks.iter().all(clear), "{}", s.name);
                }
            }
        }
    }

    #[test]
    fn stations_open_with_their_lines() {
        let basis = basis(40.75, -73.9);
        let open = |year| near_by(&basis, CalendarYear(year), DVec2::ZERO, 60_000.0).count();
        let counts = [1900, 1919, 1929, 1950, 1974, 2026].map(open);
        assert_eq!(counts, [0, 0, 141, 143, 152, 152]);
        let near = near_by(&basis, CalendarYear(1950), DVec2::ZERO, 1_000.0).count();
        assert!((1..12).contains(&near), "{near}");
    }

    #[test]
    fn stairs_keep_to_the_sidewalks() {
        for s in stations() {
            let hall = &s.halls[0];
            for stair in &s.stairs {
                let [x, y] = stair.dir;
                assert!((x.hypot(y) - 1.0).abs() < 1e-3);
                let near = (0..=20)
                    .map(|i| hall.point(hall.length_m() * f64::from(i) / 20.0, 0.0))
                    .map(|p| DVec2::from(p).distance(DVec2::from(stair.at)))
                    .fold(f64::INFINITY, f64::min);
                assert!(near < 75.0, "{} {near}", s.name);
            }
        }
    }

    #[test]
    fn a_stations_frame_is_the_tracks() {
        let basis = basis(40.88, -73.87);
        let s = stations().iter().find(|s| s.stop == "401").unwrap();
        let site = s.site(&basis).unwrap();
        let p = DVec2::new(60.0, -70.0);
        let m = s.measured(p);
        let there = point(&basis, ORIGIN[0] + m.y / NORTH_M, ORIGIN[1] + m.x / *EAST_M);
        assert!(site.at(p.to_array()).distance(there.unwrap()) < 0.01);
    }
}
