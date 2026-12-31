//! The trains at the underground stations: which cars run on a line in a year ([`Stock`]),
//! which tracks they call at and which they run through ([`services`]), and where each is at any
//! moment ([`Service::at`]).
//!
//! A train's place is a function of the clock alone, so a station the fly comes back to is as it
//! would have been had the fly stayed. They come far oftener than the real ones, so that there is
//! nearly always one to see. The cars are each system's best known of their years; their dates
//! are when most of the line's trains were of that kind, rounded to what the game's stops show.

use bevy_math::DVec2;

use super::{BED_M, Design, Division, Hall, Station, cities};
use crate::deep_time::CalendarYear;

/// How far (m) the rails' tops lie over the track bed, and the cars' floors over those: level
/// with the platforms.
pub const RAIL_M: f64 = 0.23;
pub const FLOOR_M: f64 = BED_M - RAIL_M;

/// The speed (m/s) trains come in and leave at, how fast (m/s²) they stop and start, and the
/// speed those that don't stop run through at.
pub(in crate::transport) const SPEED_MPS: f64 = 14.0;
pub(in crate::transport) const BRAKING: f64 = 1.2;
const THROUGH_MPS: f64 = 16.0;
/// How long (s) before it comes out of the tunnel a train is on its way, to be heard.
const LEAD_S: f64 = 5.0;
/// How long (s) a train stands, when its doors begin to open and to close, and how long they take.
pub const STAND_S: f64 = 15.0;
pub(in crate::transport) const OPEN_S: f64 = 1.0;
pub(in crate::transport) const CLOSE_S: f64 = 11.4;
const SLIDE_S: f64 = 2.2;
/// How long (s) before the doors close the chime sounds.
pub(in crate::transport) const CHIME_S: f64 = 1.6;
/// The least time (s) between two trains on one track.
const EVERY_S: f64 = 100.0;

/// A kind of subway car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stock {
    /// The first company's steel cars of the 1910s and 1920s ("Lo-V").
    LowV,
    /// The BMT's long cars of 1914 on.
    Standard,
    /// The city's own first cars, of 1931 to 1940 (R1 to R9).
    R9,
    /// The numbered lines' cars of the early 1960s in the silver and blue of 1970.
    R36,
    /// The same cars painted red from 1984 on.
    Redbird,
    /// The numbered lines' stainless cars of 1999 on.
    R142,
    /// The first stainless cars, fluted, of 1964.
    R32,
    /// The lettered lines' cars of 2005 on.
    R160,
    /// Their blue-faced cars of 2023.
    R211,
    /// Beijing's white cars of the 1970s and 1980s, with a stripe in their line's colour.
    Changchun,
    /// Its cars of today, of bare metal with their line's colour.
    BeijingB,
    /// Shanghai's long cars of today, with five doors.
    ShanghaiA,
    /// The narrow ones of its lines 5, 6 and 8.
    ShanghaiC,
    /// The first trains under Seoul, of 1974: red, with a white band.
    SeoulFirst,
    /// The cars of its later lines up to the 2000s: cream over their line's colour.
    SeoulOld,
    /// Those of today, of bare metal.
    SeoulNew,
    /// The short ones of its light lines.
    SeoulLight,
    /// Paris's first short cars, of varnished teak.
    Teak,
    /// Its steel cars of 1908 to 1983 ("Sprague-Thomson").
    Sprague,
    /// The steel-wheeled cars of 1967 on (MF 67).
    Mf67,
    /// The cars on rubber tyres of 1956 to 1974 (MP 55, MP 59 and MP 73).
    Mp59,
    /// The cars of 1978 on whose sides bulge (MF 77).
    Mf77,
    /// Those of this century (MF 01, MP 05 and MP 14).
    Mp14,
}

impl Stock {
    pub const ALL: [Stock; 23] = [
        Stock::LowV,
        Stock::Standard,
        Stock::R9,
        Stock::R36,
        Stock::Redbird,
        Stock::R142,
        Stock::R32,
        Stock::R160,
        Stock::R211,
        Stock::Changchun,
        Stock::BeijingB,
        Stock::ShanghaiA,
        Stock::ShanghaiC,
        Stock::SeoulFirst,
        Stock::SeoulOld,
        Stock::SeoulNew,
        Stock::SeoulLight,
        Stock::Teak,
        Stock::Sprague,
        Stock::Mf67,
        Stock::Mp59,
        Stock::Mf77,
        Stock::Mp14,
    ];

    /// The cars of a line of `division` in `year`.
    pub fn of(division: Division, year: CalendarYear) -> Self {
        match (division, year.get()) {
            // The last of the old ones went in the 2010s.
            (Division::Beijing, ..=2007) => Stock::Changchun,
            (Division::Beijing, _) => Stock::BeijingB,
            (Division::Shanghai, _) => Stock::ShanghaiA,
            (Division::Seoul, ..=1979) => Stock::SeoulFirst,
            (Division::Seoul, ..=2005) => Stock::SeoulOld,
            (Division::Seoul, _) => Stock::SeoulNew,
            (Division::Paris, ..=1919) => Stock::Teak,
            (Division::Paris, _) => Stock::Sprague,
            (Division::Irt, ..=1959) => Stock::LowV,
            (Division::Irt, ..=1983) => Stock::R36,
            (Division::Irt, ..=2001) => Stock::Redbird,
            (Division::Irt, _) => Stock::R142,
            (Division::Bmt, ..=1964) => Stock::Standard,
            (Division::Ind, ..=1969) => Stock::R9,
            (_, ..=2006) => Stock::R32,
            (Division::Ind, 2023..) => Stock::R211,
            _ => Stock::R160,
        }
    }

    /// The cars of `route` in `year`, where most of its city's are others.
    fn on(self, route: &str, year: CalendarYear) -> Self {
        match (self, route) {
            (Stock::ShanghaiA, "SH5" | "SH6" | "SH8") => return Stock::ShanghaiC,
            (Stock::SeoulOld, "SL1") if year <= CalendarYear(1998) => return Stock::SeoulFirst,
            (Stock::SeoulNew, "SLUI" | "SLSL" | "SLGG" | "SLI2") => return Stock::SeoulLight,
            (Stock::Sprague, _) => {}
            _ => return self,
        }
        match (route.get(2..).unwrap_or_default(), year.get()) {
            (_, ..=1956) => Stock::Sprague,
            ("1" | "4" | "6" | "11", ..=2005) => Stock::Mp59,
            ("3" | "3B" | "7" | "7I" | "7B", ..=1977) => Stock::Mf67,
            (_, ..=1977) => Stock::Sprague,
            ("7" | "7I" | "8" | "13" | "13C", _) => Stock::Mf77,
            ("3" | "3B" | "10" | "10M" | "12", _) | (_, ..=2005) => Stock::Mf67,
            _ => Stock::Mp14,
        }
    }

    /// A car's length with the gap to the next, and half its width (m). The first company's
    /// tunnels were narrower, and its successors' trains still are.
    pub fn length_m(self) -> f64 {
        match self {
            Stock::LowV | Stock::R36 | Stock::Redbird | Stock::R142 => 15.6,
            Stock::Standard => 20.4,
            Stock::Changchun | Stock::BeijingB | Stock::ShanghaiC => 19.5,
            Stock::ShanghaiA => 23.5,
            Stock::SeoulFirst | Stock::SeoulOld | Stock::SeoulNew => 20.0,
            Stock::SeoulLight => 14.0,
            Stock::R9 | Stock::R32 | Stock::R160 | Stock::R211 => 18.4,
            Stock::Teak => 9.9,
            Stock::Sprague => 14.2,
            Stock::Mf67 | Stock::Mp59 | Stock::Mf77 | Stock::Mp14 => 14.9,
        }
    }

    pub fn half_width_m(self) -> f64 {
        match self {
            Stock::LowV | Stock::R36 | Stock::Redbird | Stock::R142 => 1.4,
            Stock::Changchun | Stock::BeijingB => 1.4,
            Stock::ShanghaiC | Stock::SeoulLight => 1.32,
            Stock::Teak
            | Stock::Sprague
            | Stock::Mf67
            | Stock::Mp59
            | Stock::Mf77
            | Stock::Mp14 => 1.22,
            _ => 1.53,
        }
    }

    /// Whether a chime says that the doors are closing.
    pub fn chimes(self) -> bool {
        matches!(
            self,
            Stock::R142
                | Stock::R160
                | Stock::R211
                | Stock::BeijingB
                | Stock::ShanghaiA
                | Stock::ShanghaiC
                | Stock::SeoulNew
                | Stock::SeoulLight
                | Stock::Mf67
                | Stock::Mp59
                | Stock::Mf77
                | Stock::Mp14
        )
    }

    /// Whether it has the lit signs and the dark front of this century's.
    pub fn modern(self) -> bool {
        matches!(
            self,
            Stock::R142
                | Stock::R160
                | Stock::R211
                | Stock::BeijingB
                | Stock::ShanghaiA
                | Stock::ShanghaiC
                | Stock::SeoulNew
                | Stock::SeoulLight
                | Stock::Mp14
        )
    }

    /// Whether its motors sing as it starts and stops, as those fed by inverters do.
    pub fn sings(self) -> bool {
        self.modern()
    }
}

/// The trains on one track of a station.
#[derive(Clone, Debug, PartialEq)]
pub struct Service {
    /// The hall's index, and its track's.
    pub hall: usize,
    pub track: usize,
    /// They run from the end of the hall's axis to its start.
    pub backward: bool,
    /// Which side of the axis the platform is on that their doors open to: 1 to its left, -1 to
    /// its right. `None` where they run through.
    pub platform: Option<f64>,
    pub stock: Stock,
    /// Today's routes on this track, one train after another.
    pub routes: Vec<&'static str>,
    pub cars: usize,
    /// The hall's length (m), and the speed they come at (m/s).
    hall_m: f64,
    speed_mps: f64,
    /// The time (s) from one to the next, and when the first comes.
    every_s: f64,
    first_s: f64,
}

/// What a train is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// It stops in this many seconds.
    Coming(f64),
    /// It stopped this many seconds ago.
    Standing(f64),
    /// It set off this many seconds ago.
    Leaving(f64),
    /// Its middle passes the hall's this many seconds from now, or did where that is negative.
    Through(f64),
    /// It runs between two stations, neither of them near.
    Between,
}

/// Where a train is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// How far (m) its front is into the hall, from the end it comes in at.
    pub nose_m: f64,
    pub speed_mps: f64,
    /// How far its doors are open, from 0 to 1.
    pub doors: f64,
    pub stage: Stage,
    /// Which train of the day it is.
    pub number: u64,
}

/// What is heard once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    DoorsOpen,
    Chime,
    DoorsClose,
}

/// The routes that run on the inner tracks where there are four, or on the middle one of three.
const EXPRESSES: [&str; 9] = ["2", "3", "4", "5", "A", "B", "D", "N", "Q"];

/// The expresses that pass where only these stop.
fn passing(local: &str) -> &'static [&'static str] {
    match local {
        "1" => &["2", "3"],
        "6" => &["4", "5"],
        "7" => &["7"],
        "C" | "E" => &["A", "D"],
        "F" | "M" => &["B", "D"],
        "R" | "W" => &["N", "Q"],
        _ => &[],
    }
}

/// Today's routes on a track, of those that stop at its hall.
fn routes(station: &Station, hall: &Hall, track: usize, stops: bool) -> Vec<&'static str> {
    let stopping = if hall.routes.is_empty() {
        &station.routes
    } else {
        &hall.routes
    };
    let known = |r: &String| {
        let new_york = ALL_ROUTES.into_iter().find(|k| k == r);
        new_york.or_else(|| cities::line(r).map(|l| l.route.as_str()))
    };
    let all: Vec<_> = stopping.iter().filter_map(known).collect();
    let mut own = all.clone();
    if !stops {
        own = all.iter().flat_map(|r| passing(r)).copied().collect();
        own.dedup();
    } else if hall.tracks.len() > 2 {
        let inner = track > 0 && track + 1 < hall.tracks.len();
        own.retain(|r| EXPRESSES.contains(r) == inner);
    }
    if own.is_empty() { all } else { own }
}

pub(in crate::transport) const ALL_ROUTES: [&str; 23] = [
    "1", "2", "3", "4", "5", "6", "7", "A", "B", "C", "D", "E", "F", "G", "J", "L", "M", "N", "Q",
    "R", "S", "W", "Z",
];

/// The company whose trains run in `hall`: where several stations are joined, each has its own.
fn division(station: &Station, hall: &Hall) -> Division {
    match hall.routes.first().map(String::as_str) {
        None => station.division,
        Some("S" | "1" | "2" | "3" | "4" | "5" | "6" | "7") => Division::Irt,
        Some(_) if station.division == Division::Irt => Division::Bmt,
        Some(_) => station.division,
    }
}

/// The trains of each of `station`'s tracks in `year`.
pub fn services(station: &Station, year: CalendarYear) -> Vec<Service> {
    /// No platform farther than this (m) from a track's middle is beside it.
    const BESIDE_M: f64 = 4.0;
    let count: usize = station.halls.iter().map(|h| h.tracks.len()).sum();
    let seed = station
        .stop
        .bytes()
        .fold(11u32, |h, b| h.wrapping_mul(33).wrapping_add(u32::from(b)));
    let closed = station.design == Design::CityHall && year > CalendarYear(1945);
    let mut found = Vec::with_capacity(count);
    for (index, hall) in station.halls.iter().enumerate() {
        let n = hall.tracks.len();
        let usual = Stock::of(division(station, hall), year);
        for (track, &t) in hall.tracks.iter().enumerate() {
            // Trains keep to the right. A hall with one track has its other way elsewhere, and
            // City Hall's trains went round its loop with the platform to their right.
            let backward = match n {
                1 => station.design == Design::CityHall || index % 2 == 1,
                _ => track > (n - 1) / 2,
            };
            let right = if backward { 1.0 } else { -1.0 };
            let beside = |side: f64| {
                let edges = hall.platforms.iter().flatten();
                edges
                    .map(|e| (e - t) * side)
                    .any(|off| (0.0..BESIDE_M).contains(&off))
            };
            let platform = [right, -right].into_iter().find(|&s| beside(s) && !closed);
            let mut routes = routes(station, hall, track, platform.is_some());
            // The newest cars are the A's and the C's.
            let newest = |r: &&str| ["A", "C"].contains(r);
            let first = routes.first().copied().unwrap_or_default();
            let stock = match usual.on(first, year) {
                Stock::R211 if !routes.iter().any(newest) => Stock::R160,
                usual => usual,
            };
            if stock == Stock::R211 {
                routes.retain(newest);
            }
            let (cars, speed_mps) = match (station.design, platform) {
                // Its platform was as long as five cars less the ends of the outer two.
                (Design::CityHall, Some(_)) => (5, 7.0),
                (Design::CityHall, None) => (10, 7.0),
                (_, Some(_)) => (cars(hall, stock), SPEED_MPS),
                (_, None) => (cars(hall, stock), THROUGH_MPS),
            };
            let mut service = Service {
                hall: index,
                track,
                backward,
                platform,
                stock,
                routes,
                cars,
                hall_m: hall.length_m(),
                speed_mps,
                every_s: 0.0,
                first_s: 0.0,
            };
            service.every_s = EVERY_S.max(service.takes_s() + 8.0);
            // One after another round the station's tracks.
            let turn = found.len() as f64 / count as f64;
            service.first_s = service.every_s * (turn + f64::from(seed % 97) / 97.0);
            found.push(service);
        }
    }
    found
}

/// As many cars as the hall has room for, up to a full train.
fn cars(hall: &Hall, stock: Stock) -> usize {
    ((hall.length_m() / stock.length_m()) as usize).clamp(3, 10)
}

impl Service {
    /// A whole train's length (m).
    pub fn length_m(&self) -> f64 {
        self.cars as f64 * self.stock.length_m()
    }

    /// How far (m) into the hall its front is when it stands, in the hall's middle.
    pub fn stop_m(&self) -> f64 {
        (self.hall_m + self.length_m()) / 2.0
    }

    /// A train that stands, its doors still shut.
    pub fn stood(&self) -> Moment {
        Moment {
            nose_m: self.stop_m(),
            speed_mps: 0.0,
            doors: 0.0,
            stage: Stage::Standing(0.0),
            number: 0,
        }
    }

    /// The way they run through the middle of `hall`, theirs: a unit vector east and north.
    pub fn ahead(&self, hall: &Hall) -> DVec2 {
        let middle = hall.length_m() / 2.0;
        let [a, b] = [middle - 0.5, middle + 0.5].map(|s| DVec2::from(hall.point(s, 0.0)));
        (b - a) * if self.backward { -1.0 } else { 1.0 }
    }

    /// Has a train of `route` come to a stand at `clock_s`, and the others keep their distance
    /// from it. Its number.
    pub fn meet(&mut self, route: &'static str, clock_s: f64) -> u64 {
        let own = self.routes.iter().position(|r| *r == route);
        let own = own.unwrap_or_else(|| {
            self.routes.push(route);
            self.routes.len() - 1
        });
        let sets_out = clock_s - self.comes_s();
        // One of its route that comes late enough for the time to stay ahead of the clock.
        let round = self.routes.len() as u64;
        let number = (sets_out / self.every_s).ceil().max(0.0) as u64 / round * round + round;
        let number = number + own as u64;
        self.first_s = number as f64 * self.every_s - sets_out;
        number
    }

    /// Has every train wait where it is for `by_s` more.
    pub fn wait(&mut self, by_s: f64) {
        self.first_s -= by_s;
    }

    fn lead_m(&self) -> f64 {
        LEAD_S * self.speed_mps
    }

    /// How long (s) it takes to come to a stand, or to be gone again.
    fn comes_s(&self) -> f64 {
        let way = self.lead_m() + self.stop_m();
        way / self.speed_mps + self.speed_mps / BRAKING / 2.0
    }

    /// How long (s) one is about, from first to last.
    fn takes_s(&self) -> f64 {
        match self.platform {
            Some(_) => 2.0 * self.comes_s() + STAND_S,
            None => 2.0 * (self.lead_m() + self.stop_m()) / self.speed_mps,
        }
    }

    /// The way (m) and the speed `s` seconds before it stands, or after it set off.
    fn past_stop(&self, s: f64) -> (f64, f64) {
        let full = self.speed_mps / BRAKING;
        if s < full {
            (BRAKING * s * s / 2.0, BRAKING * s)
        } else {
            (self.speed_mps * (s - full / 2.0), self.speed_mps)
        }
    }

    /// The train on the track at `clock_s`, if there is one.
    pub fn at(&self, clock_s: f64) -> Option<Moment> {
        let since = clock_s + self.first_s;
        let number = (since / self.every_s).floor().max(0.0) as u64;
        let into = since.rem_euclid(self.every_s);
        if into >= self.takes_s() {
            return None;
        }
        let moment = |nose_m, speed_mps, doors, stage| Moment {
            nose_m,
            speed_mps,
            doors,
            stage,
            number,
        };
        let stop = self.stop_m();
        if self.platform.is_none() {
            let to_middle = self.takes_s() / 2.0 - into;
            let nose = stop - to_middle * self.speed_mps;
            return Some(moment(nose, self.speed_mps, 0.0, Stage::Through(to_middle)));
        }
        let left = self.comes_s() - into;
        if left > 0.0 {
            let (way, speed) = self.past_stop(left);
            return Some(moment(stop - way, speed, 0.0, Stage::Coming(left)));
        }
        let stood = -left;
        if stood < STAND_S {
            let doors = slid(stood - OPEN_S) - slid(stood - CLOSE_S);
            return Some(moment(stop, 0.0, doors, Stage::Standing(stood)));
        }
        let gone = stood - STAND_S;
        let (way, speed) = self.past_stop(gone);
        Some(moment(stop + way, speed, 0.0, Stage::Leaving(gone)))
    }

    /// The trains that stand here next: each one's number, and in how many seconds it comes to a
    /// stand. One whose doors are still open counts, with less than none.
    pub fn coming(&self, clock_s: f64) -> impl Iterator<Item = (u64, f64)> + use<> {
        let since = clock_s + self.first_s - self.comes_s();
        let every_s = self.every_s;
        let first = ((since - CLOSE_S) / every_s).ceil().max(0.0) as u64;
        let stops = self.platform.is_some();
        let numbers = (first..).take_while(move |_| stops);
        numbers.map(move |number| (number, number as f64 * every_s - since))
    }

    /// What was heard once between the two times: `from_s` left out and `to_s` included.
    pub fn sounds(&self, from_s: f64, to_s: f64) -> impl Iterator<Item = Sound> {
        let stood = |clock: f64| match self.at(clock).map(|m| m.stage) {
            Some(Stage::Standing(s)) => s,
            _ => 0.0,
        };
        let to = stood(to_s);
        // Too long a gap (the station was not there) is nothing to catch up on.
        let from = to - (to_s - from_s).clamp(0.0, 1.0);
        let chimes = self.stock.chimes();
        [
            (OPEN_S, Sound::DoorsOpen),
            (CLOSE_S - CHIME_S, Sound::Chime),
            (CLOSE_S, Sound::DoorsClose),
        ]
        .into_iter()
        .filter(move |&(at, sound)| {
            to > 0.0 && from < at && at <= to && (chimes || sound != Sound::Chime)
        })
        .map(|(_, sound)| sound)
    }
}

/// How far a door has slid `s` seconds after it began to: gently at both ends.
pub(in crate::transport) fn slid(s: f64) -> f64 {
    let t = (s / SLIDE_S).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::super::stations;
    use super::*;

    fn all(year: i32) -> impl Iterator<Item = (&'static Station, Service)> {
        let year = CalendarYear(year);
        let open = stations().iter().filter(move |s| s.is_open(year));
        open.flat_map(move |s| services(s, year).into_iter().map(move |v| (s, v)))
    }

    #[test]
    fn a_train_stands_when_it_is_called() {
        for (station, mut v) in all(2026).filter(|(_, v)| v.platform.is_some()) {
            for (route, clock) in [("Z", 20.0), ("A", 112.5), ("6", 4_321.0)] {
                let number = v.meet(route, clock);
                let moment = v.at(clock + 0.01).expect("a train");
                assert_eq!(moment.number, number, "{}", station.name);
                assert_eq!(v.routes[number as usize % v.routes.len()], route);
                assert!(matches!(moment.stage, Stage::Standing(s) if s < 0.02));
                assert!(v.first_s >= 0.0);
            }
        }
    }

    #[test]
    fn every_track_has_its_trains() {
        for year in [1900, 1929, 1950, 1974, 1991, 2026] {
            for (station, v) in all(year) {
                let hall = &station.halls[v.hall];
                assert_eq!(v.hall_m, hall.length_m());
                assert!(v.takes_s() < v.every_s, "{}", station.name);
                assert!((3..=10).contains(&v.cars), "{}", station.name);
                let stands = v.platform.is_some();
                if stands && station.design != Design::CityHall {
                    assert!(v.length_m() <= v.hall_m.max(60.0), "{}", station.name);
                }
            }
        }
        let calls = all(2026).filter(|(_, v)| v.platform.is_some()).count();
        assert!(calls > 650, "{calls}");
        // Every hall has a train that stops, but for the closed one.
        for s in stations().iter().filter(|s| s.design != Design::CityHall) {
            let found = services(s, CalendarYear::PRESENT);
            for hall in 0..s.halls.len() {
                let mut own = found.iter().filter(|v| v.hall == hall);
                assert!(own.any(|v| v.platform.is_some()), "{} {hall}", s.name);
            }
        }
    }

    #[test]
    fn trains_keep_to_the_right() {
        for (station, v) in all(2026) {
            let tracks = &station.halls[v.hall].tracks;
            if tracks.len() > 1 {
                let right_of_axis = v.track < tracks.len().div_ceil(2);
                assert_eq!(v.backward, !right_of_axis, "{}", station.name);
            }
        }
    }

    #[test]
    fn a_train_comes_stands_and_goes_without_a_jump() {
        let astor = stations().iter().find(|s| s.stop == "636").unwrap();
        let v = services(astor, CalendarYear::PRESENT)
            .into_iter()
            .find(|v| v.platform.is_some())
            .unwrap();
        let step = 0.02;
        let (mut last, mut stood, mut heard) = (None::<Moment>, 0.0, Vec::new());
        for i in 0..(3.0 * v.every_s / step) as usize {
            let clock = i as f64 * step;
            heard.extend(v.sounds(clock - step, clock));
            let now = v.at(clock);
            if let (Some(a), Some(b)) = (last, now)
                && a.number == b.number
            {
                let moved = b.nose_m - a.nose_m;
                assert!((0.0..=SPEED_MPS * step + 1e-6).contains(&moved), "{moved}");
                assert!((b.speed_mps - a.speed_mps).abs() < 0.05);
                assert!((b.doors - a.doors).abs() < 0.05);
            }
            if let Some(m) = now {
                assert!(m.doors == 0.0 || m.speed_mps == 0.0);
                if m.speed_mps == 0.0 {
                    stood += step;
                    assert_eq!(m.nose_m, v.stop_m());
                }
            } else if let Some(gone) = last {
                assert!(gone.nose_m - v.length_m() > v.hall_m + 40.0);
            }
            last = now;
        }
        assert!((stood - 3.0 * STAND_S).abs() < STAND_S, "{stood}");
        assert!(heard.len() >= 6, "{heard:?}");
        let first = heard.iter().position(|s| *s == Sound::DoorsOpen).unwrap();
        assert_eq!(
            heard[first..first + 3],
            [Sound::DoorsOpen, Sound::Chime, Sound::DoorsClose]
        );
    }

    #[test]
    fn expresses_run_through() {
        let (_, v) = all(2026).find(|(_, v)| v.platform.is_none()).unwrap();
        let middle = (0..10_000)
            .filter_map(|i| v.at(f64::from(i) * 0.05))
            .find(|m| matches!(m.stage, Stage::Through(s) if s.abs() < 0.05))
            .unwrap();
        assert!((middle.nose_m - v.stop_m()).abs() < 1.0);
        assert_eq!(middle.speed_mps, THROUGH_MPS);
        assert_eq!(v.sounds(0.0, 1.0).count(), 0);
    }

    #[test]
    fn the_first_station_is_passed_since_1945() {
        let hall = stations().iter().find(|s| s.design == Design::CityHall);
        let hall = hall.unwrap();
        assert_eq!(hall.design, Design::CityHall);
        let v = |year| services(hall, CalendarYear(year)).remove(0);
        assert_eq!(v(1929).stock, Stock::LowV);
        assert!(v(1929).platform.is_some() && v(1950).platform.is_none());
        // The platform is outside the loop, to the trains' right.
        assert!(v(1929).backward && v(1929).platform == Some(1.0));
    }

    #[test]
    fn each_track_has_its_routes() {
        let on = |stop: &str| -> Vec<Vec<&str>> {
            let s = stations().iter().find(|s| s.stop == stop).unwrap();
            let all = services(s, CalendarYear::PRESENT);
            all.into_iter().map(|v| v.routes).collect()
        };
        // Astor Place: the 6 outside, and the 4 and 5 run through between.
        let (local, express) = (vec!["6"], vec!["4", "5"]);
        let four = [&local, &express, &express, &local].map(Clone::clone);
        assert_eq!(on("636"), four);
        // Grand Central: the same with a platform to every track, then the 7 and the shuttle.
        let grand = on("631");
        assert_eq!(grand[..4], four);
        assert_eq!(grand[4..], [["7"], ["7"], ["S"], ["S"]]);
        for s in stations().iter().filter(|s| !s.routes.is_empty()) {
            for v in services(s, CalendarYear::PRESENT) {
                assert!(!v.routes.is_empty(), "{}", s.name);
            }
        }
    }

    #[test]
    fn joined_stations_keep_each_lines_cars() {
        let times = stations().iter().find(|s| s.stop == "127").unwrap();
        for v in services(times, CalendarYear::PRESENT) {
            let numbered = v.routes[0] == "S" || v.routes[0].parse::<u8>().is_ok();
            assert_eq!(v.stock, if numbered { Stock::R142 } else { Stock::R160 });
        }
    }

    #[test]
    fn each_line_has_the_cars_of_its_time() {
        let of = |d, y| Stock::of(d, CalendarYear(y));
        assert_eq!(of(Division::Irt, 1929), Stock::LowV);
        assert_eq!(of(Division::Bmt, 1950), Stock::Standard);
        assert_eq!(of(Division::Ind, 1950), Stock::R9);
        assert_eq!(of(Division::Irt, 1974), Stock::R36);
        assert_eq!(of(Division::Irt, 1991), Stock::Redbird);
        assert_eq!(of(Division::Bmt, 1991), Stock::R32);
        assert_eq!(of(Division::Bmt, 2026), Stock::R160);
        assert_eq!(of(Division::Ind, 2026), Stock::R211);
        let paris = |route: &str, year: i32| {
            let on = |s: &&Station| s.routes.iter().any(|r| r == route);
            let station = stations().iter().find(on).expect(route);
            services(station, CalendarYear(year))[0].stock
        };
        assert_eq!(paris("PA1", 1900), Stock::Teak);
        assert_eq!(paris("PA9", 1974), Stock::Sprague);
        assert_eq!(paris("PA4", 1974), Stock::Mp59);
        assert_eq!(paris("PA7", 1991), Stock::Mf77);
        assert_eq!(paris("PA14", 2026), Stock::Mp14);
    }
}
