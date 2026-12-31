//! The underground stations of New York and of the other cities with a subway ([`City`],
//! [`cities`]): where each lies, what its stairs, ticket halls and platforms are, and when it
//! opened. New York's are in `data/railways/nyc_subway.json`, baked by
//! `tools/bakers/bake_subway.py` from the MTA's list of entrances and OpenStreetMap's platforms.
//!
//! Each station has its own frame: metres east and north of its anchor, and heights down from its
//! **datum**, the lowest ground over its hall and at its entrances ([`Station::datum`]). A hall's
//! platforms and tracks lie along its axis, which may bend, at offsets to the axis's left.
//!
//! The streets are open over the top [`OPEN_M`] of every street stair ([`openings`]): the terrain,
//! the roads and the sidewalks all leave that rectangle out.
//!
//! A station built by hand has a [`Design`]. Grand Central and Times Square are each one station
//! here (`tools/bakers/subway_joined.py` joins their lines'). The first City Hall station is no longer on any of
//! those lists, so [`city_hall`] lays it out from the plans of 1904.

pub mod cities;
mod city_hall;
pub mod gates;
pub mod trains;

use std::sync::LazyLock;

use bevy_math::DVec2;

use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::frame::FrameBasis,
};

/// How steeply a stair falls.
pub const SLOPE: f64 = 0.62;
/// Half the clear width of a stair (m), and the thickness of its side walls.
pub const STAIR_HALF_M: f64 = 1.1;
pub const STAIR_WALL_M: f64 = 0.2;
/// How much (m) of a street stair lies open to the sky, from its top step.
pub const OPEN_M: f64 = 4.8;
/// Half the width (m) of a passage, and the length of the landing at a street stair's foot.
pub const PASSAGE_HALF_M: f64 = 1.4;
pub const LANDING_M: f64 = 2.6;
/// How far (m) the track bed lies under the platforms.
pub const BED_M: f64 = 1.1;
/// Heights (m) from floor to ceiling: of a ticket hall, of platforms right under the street, and
/// of deeper platforms.
pub const TICKET_HALL_M: f64 = 2.8;
pub const SHALLOW_HALL_M: f64 = 3.6;
pub const DEEP_HALL_M: f64 = 3.8;
/// Farther than any part of a station lies from its anchor (m).
const REACH_M: f64 = 420.0;

/// A subway station.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Station {
    pub name: String,
    /// Its name in Chinese or Korean, where its signs have that first.
    #[serde(default)]
    pub zh: Option<String>,
    /// The last year it had another name, and that name.
    #[serde(default)]
    was: Option<(u16, String)>,
    /// That name in Chinese or Korean.
    #[serde(default)]
    was_zh: Option<String>,
    /// It has an entrance of the first years that is kept as a monument.
    #[serde(default)]
    pub listed: bool,
    /// The MTA's id of its stop, or its line and its number on it.
    pub stop: String,
    /// The company that built it, which set its look, or its city.
    pub division: Division,
    /// The routes that stop there today.
    pub routes: Vec<String>,
    opened: u16,
    /// Latitude and longitude (degrees).
    pub(super) at: [f64; 2],
    /// How far (m) under the datum the street stairs arrive.
    pub floor: f64,
    /// The street stairs arrive on the platforms of the first hall; else in ticket halls over it.
    pub direct: bool,
    /// The platform halls, from the top down.
    pub halls: Vec<Hall>,
    /// The ticket halls: the lengths of the first hall's axis they lie over (m).
    pub rooms: Vec<[f64; 2]>,
    pub stairs: Vec<Stair>,
    pub flights: Vec<Flight>,
    /// Rooms beside the halls that the street stairs arrive in.
    #[serde(default)]
    pub chambers: Vec<Chamber>,
    #[serde(default)]
    pub design: Design,
}

/// How a station is built and fitted out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub enum Design {
    /// As its company built them all, from the table alone.
    #[default]
    Plain,
    /// The first subway's showpiece of 1904: tiled vaults over one curved platform.
    CityHall,
    /// Three lines' stations and the concourse under 42nd Street that joins them.
    GrandCentral,
    /// Four lines' stations and the ring of concourses between them.
    TimesSquare,
}

/// A rectangular room on the level the street stairs arrive on.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Chamber {
    pub centre: [f64; 2],
    /// The unit direction of its first side, and half its sides (m).
    pub dir: [f64; 2],
    pub half: [f64; 2],
    pub height: f64,
}

/// A city with a subway.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum City {
    NewYork,
    Beijing,
    Paris,
    Shanghai,
    Seoul,
}

impl City {
    pub const ALL: [City; 5] = [
        City::NewYork,
        City::Beijing,
        City::Paris,
        City::Shanghai,
        City::Seoul,
    ];

    /// The latitude and longitude (degrees) of its middle.
    pub fn middle(self) -> [f64; 2] {
        match self {
            City::NewYork => [40.74, -73.95],
            City::Beijing => [39.93, 116.40],
            City::Paris => [48.86, 2.35],
            City::Shanghai => [31.23, 121.47],
            City::Seoul => [37.55, 126.99],
        }
    }

    /// Whether its signs have two scripts: its own large, and Latin letters under it.
    pub fn has_two_scripts(self) -> bool {
        matches!(self, City::Beijing | City::Shanghai | City::Seoul)
    }

    /// The one that the region of `basis` reaches.
    pub fn near(basis: &FrameBasis) -> Option<Self> {
        const FAR_M: f64 = 400_000.0;
        let away_m = |city: City| {
            let [lat, lon] = city.middle();
            let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
            Some(DVec2::new(x, z).length())
        };
        let reaches = |city: &City| away_m(*city).is_some_and(|m| m < FAR_M);
        Self::ALL.into_iter().find(reaches)
    }
}

/// The three systems that became New York's subway, and those of the other cities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Division {
    #[serde(rename = "IRT")]
    Irt,
    #[serde(rename = "BMT")]
    Bmt,
    #[serde(rename = "IND")]
    Ind,
    Beijing,
    Paris,
    Shanghai,
    Seoul,
}

impl Division {
    pub fn city(self) -> City {
        match self {
            Division::Irt | Division::Bmt | Division::Ind => City::NewYork,
            Division::Beijing => City::Beijing,
            Division::Paris => City::Paris,
            Division::Shanghai => City::Shanghai,
            Division::Seoul => City::Seoul,
        }
    }
}

/// Platforms and tracks side by side.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Hall {
    /// How far (m) its platforms lie under the datum; an elevated station has no use for it.
    #[serde(default)]
    pub depth: f64,
    pub axis: Vec<[f64; 2]>,
    /// The offsets of its two walls.
    pub walls: [f64; 2],
    /// Each platform's two edges, and each track's middle, as offsets in order.
    pub platforms: Vec<[f64; 2]>,
    pub tracks: Vec<f64>,
    /// Its height (m) from its platforms to its ceiling, where that is its own.
    #[serde(default)]
    pub height: Option<f64>,
    /// The routes that stop at it today, where the station's others stop elsewhere.
    #[serde(default)]
    pub routes: Vec<String>,
}

/// A stair from the sidewalk.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Stair {
    /// The middle of its top step, and the unit direction it goes down in.
    pub at: [f64; 2],
    pub dir: [f64; 2],
    /// The length (m) kept free for it, from above.
    pub run: f64,
    /// People may only leave by it.
    #[serde(default)]
    pub exit: bool,
    /// Where the passage from its foot leads, if it needs one.
    #[serde(default)]
    pub to: Option<[f64; 2]>,
    /// The last year it was open; a slab covers it since.
    #[serde(default)]
    pub until: Option<u16>,
}

impl Stair {
    /// Whether it is open in `year`, in a station that is.
    pub fn is_open(&self, year: CalendarYear) -> bool {
        self.until
            .is_none_or(|last| year <= CalendarYear(i32::from(last)))
    }
}

/// A stair inside the station, down to a platform.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Flight {
    pub at: [f64; 2],
    pub dir: [f64; 2],
    /// The hall it goes down to.
    pub hall: usize,
    pub drop: f64,
    /// Half its clear width (m), where that is not [`STAIR_HALF_M`].
    #[serde(default)]
    pub half: Option<f64>,
}

static STATIONS: LazyLock<Vec<Station>> = LazyLock::new(|| {
    let table = include_str!("../../../../data/railways/nyc_subway.json");
    let mut all: Vec<Station> = serde_json::from_str(table).expect("the subway stations");
    all.push(city_hall::station());
    all.extend(cities::stations());
    all
});

/// Every station: the tables', which are compiled in and checked by their tests, and City Hall's.
pub fn stations() -> &'static [Station] {
    &STATIONS
}

/// A station's frame in a region: its anchor and its east and north there (m, `x` and `z`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub anchor: DVec2,
    pub east: DVec2,
    pub north: DVec2,
}

impl Site {
    /// The region's point at the station's `p`.
    pub fn at(&self, p: [f64; 2]) -> DVec2 {
        self.anchor + self.along(p)
    }

    /// The region's direction of the station's `d`.
    pub fn along(&self, d: [f64; 2]) -> DVec2 {
        self.east * d[0] + self.north * d[1]
    }
}

impl Station {
    /// Whether it is open in `year`.
    pub fn is_open(&self, year: CalendarYear) -> bool {
        year >= CalendarYear(i32::from(self.opened))
    }

    /// Its name in `year`, in letters that all can read.
    pub fn name_in(&self, year: CalendarYear) -> &str {
        match &self.was {
            Some((last, name)) if year <= CalendarYear(i32::from(*last)) => name,
            _ => &self.name,
        }
    }

    /// Its name as its signs have it in `year`.
    pub fn sign(&self, year: CalendarYear) -> &str {
        let old = self
            .was
            .as_ref()
            .is_some_and(|w| year <= CalendarYear(i32::from(w.0)));
        let own = self.was_zh.as_deref().filter(|_| old);
        own.or(self.zh.as_deref())
            .unwrap_or_else(|| self.name_in(year))
    }

    /// The year it opened.
    pub fn opened(&self) -> CalendarYear {
        CalendarYear(i32::from(self.opened))
    }

    /// Its frame in the region of `basis`; `None` on the far side of the Earth.
    pub fn site(&self, basis: &FrameBasis) -> Option<Site> {
        const STEP_M: f64 = 100.0;
        let point = |lat, lon| {
            let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
            Some(DVec2::new(x, z))
        };
        let [lat, lon] = self.at;
        let anchor = point(lat, lon)?;
        let north = (point(lat + STEP_M / 111_050.0, lon)? - anchor).normalize();
        // The region keeps shapes, so east is a quarter turn from north: `z` runs south.
        let east = DVec2::new(-north.y, north.x);
        Some(Site {
            anchor,
            east,
            north,
        })
    }

    /// Its datum: the lowest `ground` (m) over its first hall and at its street stairs.
    pub fn datum(&self, site: &Site, ground: impl Fn(DVec2) -> f64) -> f64 {
        const ACROSS: usize = 12;
        let hall = &self.halls[0];
        let length = hall.length_m();
        let over = (0..=ACROSS).flat_map(|i| {
            let s = length * i as f64 / ACROSS as f64;
            [hall.walls[0], 0.0, hall.walls[1]].map(|t| hall.point(s, t))
        });
        let stairs = self.stairs.iter().map(|s| s.at);
        over.chain(stairs)
            .map(|p| ground(site.at(p)))
            .fold(f64::INFINITY, f64::min)
    }

    /// The hall's height (m) from its platforms to its ceiling.
    pub fn height_m(&self, hall: usize) -> f64 {
        if let Some(own) = self.halls[hall].height {
            own
        } else if self.direct && hall == 0 {
            SHALLOW_HALL_M
        } else {
            DEEP_HALL_M
        }
    }

    /// The height (m) of the space the street stairs arrive in.
    pub fn arrival_height_m(&self) -> f64 {
        if self.direct {
            SHALLOW_HALL_M
        } else {
            TICKET_HALL_M
        }
    }
}

impl Hall {
    fn legs(&self) -> impl Iterator<Item = (DVec2, DVec2, f64)> + '_ {
        self.axis.windows(2).map(|w| {
            let [a, b] = [w[0], w[1]].map(DVec2::from);
            let length = a.distance(b);
            (a, (b - a) / length, length)
        })
    }

    pub fn length_m(&self) -> f64 {
        self.legs().map(|(_, _, l)| l).sum()
    }

    /// The point `s` metres along its axis and `t` to the axis's left.
    pub fn point(&self, s: f64, t: f64) -> [f64; 2] {
        let mut from = 0.0;
        let last = self.axis.len() - 2;
        for (i, (a, dir, length)) in self.legs().enumerate() {
            if s <= from + length || i == last {
                return (a + dir * (s - from) + dir.perp() * t).to_array();
            }
            from += length;
        }
        self.axis[0]
    }

    /// The axis moved `t` to its left, its corners mitred.
    pub fn line(&self, t: f64) -> Vec<DVec2> {
        let dirs: Vec<DVec2> = self.legs().map(|(_, d, _)| d).collect();
        let n = dirs.len();
        self.axis
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let (before, after) = (dirs[i.saturating_sub(1)], dirs[i.min(n - 1)]);
                let mid = (before + after).normalize();
                DVec2::from(p) + mid.perp() * t / mid.dot(before).max(0.5)
            })
            .collect()
    }

    /// The part of its axis from `s0` to `s1`, corners included.
    pub fn part(&self, s0: f64, s1: f64) -> Hall {
        let mut axis = vec![self.point(s0, 0.0)];
        let mut from = 0.0;
        for (a, _, length) in self.legs() {
            if from > s0 + 0.05 && from < s1 - 0.05 {
                axis.push(a.to_array());
            }
            from += length;
        }
        axis.push(self.point(s1, 0.0));
        Hall {
            axis,
            ..self.clone()
        }
    }
}

/// Where the street is open over a stair, in region metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    /// The middle of the top step, and the unit direction the stair goes down in.
    pub top: DVec2,
    pub along: DVec2,
}

impl Opening {
    /// The four corners of its rectangle, `margin` metres past its sides and its far end and
    /// `before` metres past its top step.
    pub fn corners(&self, margin: f64, before: f64) -> [DVec2; 4] {
        let side = self.along.perp() * (STAIR_HALF_M + margin);
        let (a, b) = (
            self.top - self.along * before,
            self.top + self.along * (OPEN_M + margin),
        );
        [a - side, b - side, b + side, a + side]
    }

    /// The ends of the line down the middle of it, and half its width: what the street is cut to,
    /// just inside the stair's walls and railings.
    pub fn cut(&self) -> ([DVec2; 2], f64) {
        let ends = [0.0, OPEN_M + STAIR_WALL_M / 2.0].map(|u| self.top + self.along * u);
        (ends, STAIR_HALF_M + STAIR_WALL_M / 2.0)
    }

    /// The ground it takes: the stair and its railing, and the sidewalk kept free before its top
    /// step. Its centre, the direction of its first side, and half its sides.
    pub fn ground(&self) -> [DVec2; 3] {
        const BEFORE_M: f64 = 1.8;
        const RAILING_M: f64 = 0.4;
        let far = OPEN_M + RAILING_M;
        [
            self.top + self.along * (far - BEFORE_M) / 2.0,
            self.along,
            DVec2::new((far + BEFORE_M) / 2.0, STAIR_HALF_M + RAILING_M),
        ]
    }

    /// The ground that the houses the game makes up leave open about it, so that people and the
    /// fly get to it: a stair stands by a street of today's map, and theirs may run elsewhere.
    pub fn forecourt(&self) -> [DVec2; 3] {
        const BEFORE_M: f64 = 9.0;
        const ROUND_M: f64 = 2.5;
        let far = OPEN_M + ROUND_M;
        [
            self.top + self.along * (far - BEFORE_M) / 2.0,
            self.along,
            DVec2::new((far + BEFORE_M) / 2.0, STAIR_HALF_M + ROUND_M),
        ]
    }

    /// Whether `p` is within `margin` metres of the stair or in the way of people going down it:
    /// nothing else may stand on the sidewalk there.
    pub fn in_the_way(&self, p: DVec2, margin: f64) -> bool {
        on_ground(self.ground(), p, margin)
    }
}

/// Whether `p` is within `margin` metres of the `ground` a stair takes ([`Opening::ground`]).
pub fn on_ground([centre, axis, half]: [DVec2; 3], p: DVec2, margin: f64) -> bool {
    let d = p - centre;
    let off = DVec2::new(d.dot(axis), d.dot(axis.perp())).abs();
    off.cmple(half + margin).all()
}

/// The street stairs open in `year` within `reach_m` of `near`, in the region of `basis`.
pub fn openings(basis: &FrameBasis, year: CalendarYear, near: DVec2, reach_m: f64) -> Vec<Opening> {
    near_by(basis, year, near, reach_m)
        .flat_map(|(station, site)| {
            let open = station.stairs.iter().filter(move |s| s.is_open(year));
            open.map(move |s| Opening {
                top: site.at(s.at),
                along: site.along(s.dir),
            })
        })
        .filter(|o| o.top.distance(near) <= reach_m)
        .collect()
}

/// The stations open in `year` that reach within `reach_m` of `near`.
pub fn near_by(
    basis: &FrameBasis,
    year: CalendarYear,
    near: DVec2,
    reach_m: f64,
) -> impl Iterator<Item = (&'static Station, Site)> {
    let city = City::near(basis);
    let found = if city.is_some() { stations() } else { &[] };
    let own = move |s: &&Station| Some(s.division.city()) == city && s.is_open(year);
    found.iter().filter(own).filter_map(move |s| {
        let site = s.site(basis)?;
        (site.anchor.distance(near) <= reach_m + REACH_M).then_some((s, site))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    fn basis() -> FrameBasis {
        let center = geo_to_render(latlon_to_geo(40.7, -74.1));
        RegionFrame { center }.basis()
    }

    #[test]
    fn the_table_holds_every_underground_station() {
        let of = |city| stations().iter().filter(move |s| s.division.city() == city);
        let new_york = of(City::NewYork);
        assert_eq!(new_york.clone().count(), 276);
        let stairs: usize = new_york.map(|s| s.stairs.len()).sum();
        assert!(stairs > 1_100, "{stairs}");
        assert_eq!(of(City::Beijing).count(), 436);
        assert_eq!(of(City::Paris).count(), 373);
        assert_eq!(of(City::Shanghai).count(), 380);
        assert_eq!(of(City::Seoul).count(), 463);
        for s in stations() {
            assert!((1900..=2026).contains(&s.opened), "{}", s.name);
            assert!(!s.stairs.is_empty(), "{} has no way in", s.name);
            let above = s.rooms.len() + s.chambers.len();
            assert!(!s.halls.is_empty() && s.direct == (above == 0));
            for h in &s.halls {
                assert!(h.platforms.iter().all(|p| p[1] - p[0] > 3.5), "{}", s.name);
                assert!(!h.tracks.is_empty(), "{}", s.name);
                // The first City Hall station's trains had five cars, as Paris's have, and Seoul's
                // light lines have two or three.
                let few = [Division::Paris, Division::Seoul];
                let short = s.design == Design::CityHall || few.contains(&s.division);
                let least = if short { 59.0 } else { 89.0 };
                assert!(h.length_m() > least, "{}", s.name);
            }
            for i in 0..s.halls.len() {
                let reached = s.flights.iter().any(|f| f.hall == i) || (i == 0 && s.direct);
                assert!(reached, "{}: hall {i} has no stair", s.name);
            }
            for d in s
                .stairs
                .iter()
                .map(|q| q.dir)
                .chain(s.flights.iter().map(|f| f.dir))
            {
                assert!((DVec2::from(d).length() - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn stations_open_in_their_year() {
        let at = |year| near_by(&basis(), CalendarYear(year), DVec2::ZERO, 60_000.0).count();
        assert_eq!(at(1903), 0);
        assert!(at(1929) > 100 && at(1929) < at(1950));
        assert_eq!(at(2026), 276);
        let grand = stations().iter().find(|s| s.stop == "635").unwrap();
        assert_eq!(grand.opened(), CalendarYear(1904));
    }

    #[test]
    fn an_opening_lies_at_its_mapped_corner() {
        // The stair down to the uptown 6 at Astor Place, on Lafayette Street's traffic island.
        let b = basis();
        let (x, z) = b
            .dir_to_local(geo_to_render(latlon_to_geo(40.730_05, -73.991_07)))
            .unwrap();
        let near = openings(&b, CalendarYear::PRESENT, DVec2::new(x, z), 60.0);
        assert!(!near.is_empty());
        for o in near {
            assert!((o.along.length() - 1.0).abs() < 1e-3);
            assert!(o.in_the_way(o.top - o.along, 0.0));
            assert!(!o.in_the_way(o.top - o.along * 4.0, 0.0));
            assert!(!o.in_the_way(o.top + o.along.perp() * 3.0, 0.0));
        }
    }

    #[test]
    fn a_halls_line_keeps_its_offset_round_a_bend() {
        let hall = Hall {
            depth: 5.0,
            axis: vec![[0.0, 0.0], [100.0, 0.0], [180.0, 60.0]],
            walls: [-5.0, 5.0],
            platforms: vec![[-5.0, 5.0]],
            tracks: vec![],
            height: None,
            routes: Vec::new(),
        };
        assert_eq!(hall.length_m(), 200.0);
        let left = hall.line(5.0);
        assert_eq!(left[0], DVec2::new(0.0, 5.0));
        assert!((left[1].y - 5.0).abs() < 1e-9);
        assert_eq!(hall.point(50.0, 2.0), [50.0, 2.0]);
        let end = DVec2::from(hall.point(200.0, 0.0));
        assert!(end.distance(DVec2::new(180.0, 60.0)) < 1e-9);
        let part = hall.part(90.0, 110.0);
        assert_eq!(part.axis.len(), 3);
        assert!((part.length_m() - 20.0).abs() < 1e-9);
    }
}
