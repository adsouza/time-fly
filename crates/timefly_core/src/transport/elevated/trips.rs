//! When the trains of the elevated lines run, and where each is at any moment.
//!
//! As under the ground ([`crate::transport::subway::trains`]) a train's place is a function of the
//! clock alone. But in the open one can be followed: so a train runs the whole of its line, out of
//! the tunnel to the terminal and back, stopping at each station on the way. Every [`EVERY_S`]
//! another sets out, and the lines that share a track share out the time on it.

use std::collections::HashMap;

use super::{TABLE, decks, stations};
use crate::deep_time::CalendarYear;
use crate::transport::subway::Division;
use crate::transport::subway::trains::{
    ALL_ROUTES, BRAKING, CHIME_S, CLOSE_S, OPEN_S, SPEED_MPS, STAND_S, Sound, Stage, Stock, slid,
};

/// The time (s) from one train of a trip to its next.
pub const EVERY_S: f64 = 240.0;
/// How long (s) a train stands at its terminal.
const LAYOVER_S: f64 = 50.0;
/// How long (s) after it sets off a train is leaving, and before it stops it is coming.
const LEAVING_S: f64 = 14.0;
const COMING_S: f64 = 12.0;
/// The least time (s) between the fronts of two trains on one track.
const APART_S: f64 = 45.0;

/// The way of a line's trains.
#[derive(Debug, serde::Deserialize)]
pub struct Trip {
    pub line: String,
    division: Division,
    routes: Vec<String>,
    pub(super) since: u16,
    /// The year the city's own system took the line over.
    #[serde(default)]
    ind: Option<u16>,
    /// It stops at the express stations only.
    #[serde(default)]
    pub express: bool,
    /// Its way there, and back where it turns at a terminal.
    pub legs: Vec<Leg>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Leg {
    /// The tracks it takes, from 1: a negative one from its end to its start.
    pub(super) tracks: Vec<i32>,
    calls: Vec<(f64, Option<usize>, usize, usize, i8)>,
    /// Whether it comes out of a tunnel, and goes into one.
    pub tunnels: [bool; 2],
}

/// A station that a train calls at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    /// The middle of its platforms, along the way (m).
    pub at_m: f64,
    /// Its number in [`stations`]; none is drawn at a terminal that has no number.
    pub station: Option<usize>,
    pub hall: usize,
    pub track: usize,
    /// Which side of the train the platform is on: 1 its left, -1 its right.
    pub side: f64,
}

impl Leg {
    pub fn calls(&self) -> impl Iterator<Item = Call> + '_ {
        self.calls
            .iter()
            .map(|&(at_m, station, hall, track, side)| Call {
                at_m,
                station,
                hall,
                track,
                side: f64::from(side),
            })
    }
}

/// What a train does for a while.
#[derive(Clone, Copy, Debug)]
struct Spell {
    from_s: f64,
    until_s: f64,
    leg: usize,
    does: Does,
}

#[derive(Clone, Copy, Debug)]
enum Does {
    /// It stands with its front here.
    Stand { nose_m: f64, call: Call },
    /// It runs on from here.
    Run { from_m: f64, hop: Hop },
}

/// A run from one place to another: at full speed, but where it sets off from a stand or comes
/// to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hop {
    pub way_m: f64,
    pub from_stand: bool,
    pub to_stand: bool,
}

/// A run's stand at a station ([`Run::stands_at`]).
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub from_s: f64,
    pub call: Call,
    pub before: Option<usize>,
    pub next: Option<usize>,
}

/// A trip's trains in a year.
#[derive(Clone, Debug)]
pub struct Run {
    pub trip: &'static Trip,
    pub stock: Stock,
    pub routes: Vec<&'static str>,
    pub cars: usize,
    spells: Vec<Spell>,
    first_s: f64,
}

/// Where a train is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Which of its trip's legs it is on, and how far along that its front is (m).
    pub leg: usize,
    pub nose_m: f64,
    pub speed_mps: f64,
    /// How far its doors are open, from 0 to 1.
    pub doors: f64,
    pub stage: Stage,
    /// The station it stands at, or comes to next.
    pub call: Option<Call>,
    /// Which train of the day it is.
    pub number: u64,
}

/// The trains of every line in `year`.
pub fn runs(year: CalendarYear) -> Vec<Run> {
    if year < super::FIRST_STATIONS {
        return Vec::new();
    }
    let mut found: Vec<Run> = Vec::new();
    let mut entries: Vec<HashMap<i32, f64>> = Vec::new();
    for trip in TABLE.trips.iter() {
        if year < CalendarYear(i32::from(trip.since)) {
            continue;
        }
        let mut run = Run::new(trip, year);
        let own = run.entries();
        // The time that keeps it farthest from the trains it shares a track with.
        let gap = |first: f64| {
            let mut least = EVERY_S / 2.0;
            for (other, theirs) in found.iter().zip(&entries) {
                for (track, at) in &own {
                    if let Some(at_theirs) = theirs.get(track) {
                        let apart = (at - first - at_theirs + other.first_s).rem_euclid(EVERY_S);
                        least = least.min(apart.min(EVERY_S - apart));
                    }
                }
            }
            least
        };
        let seed = found.len() as f64 * 37.0;
        let times = (0..80).map(|i| (seed + 3.0 * f64::from(i)) % EVERY_S);
        let best = times
            .map(|t| (gap(t), t))
            .fold((-1.0, 0.0), |a, b| if b.0 > a.0 + 1e-9 { b } else { a });
        debug_assert!(best.0 >= APART_S, "{} {}", trip.line, best.0);
        run.first_s = best.1;
        entries.push(own);
        found.push(run);
    }
    found
}

impl Hop {
    /// How long (s) it takes.
    pub fn takes_s(&self) -> f64 {
        let stands = usize::from(self.from_stand) + usize::from(self.to_stand);
        let full = SPEED_MPS / BRAKING;
        let ramp = SPEED_MPS * full / 2.0;
        if stands < 2 || self.way_m >= ramp * 2.0 {
            self.way_m / SPEED_MPS + full / 2.0 * stands as f64
        } else {
            // Too short to come to full speed: half of it starting and half stopping.
            2.0 * (self.way_m / BRAKING).sqrt()
        }
    }

    /// How far (m) along it a train is `s` seconds after it began, its speed (m/s), and what it
    /// is doing.
    pub fn at(&self, s: f64) -> (f64, f64, Stage) {
        let whole = self.takes_s();
        let left = whole - s;
        let (from_stand, to_stand) = (self.from_stand, self.to_stand);
        let braking = to_stand && left < SPEED_MPS / BRAKING && (!from_stand || left < whole / 2.0);
        let share = if from_stand && to_stand {
            self.way_m
        } else {
            f64::MAX
        };
        let (gone, speed) = if braking {
            let (short, speed) = past_start(left, share);
            (self.way_m - short, speed)
        } else if from_stand {
            past_start(s, share)
        } else {
            (SPEED_MPS * s, SPEED_MPS)
        };
        let stage = if from_stand && s < LEAVING_S.min(whole / 2.0) {
            Stage::Leaving(s)
        } else if to_stand && left < COMING_S {
            Stage::Coming(left)
        } else {
            Stage::Between
        };
        (gone, speed, stage)
    }
}

/// How far (m) a train is `s` seconds after it set off, of the way it has, and its speed.
fn past_start(s: f64, way_m: f64) -> (f64, f64) {
    let top = SPEED_MPS.min((way_m * BRAKING).sqrt());
    let full = top / BRAKING;
    if s < full {
        (BRAKING * s * s / 2.0, BRAKING * s)
    } else {
        (top * (s - full / 2.0), top)
    }
}

impl Run {
    fn new(trip: &'static Trip, year: CalendarYear) -> Self {
        let division = match trip.ind {
            Some(since) if year >= CalendarYear(i32::from(since)) => Division::Ind,
            _ => trip.division,
        };
        let known = |r: &String| ALL_ROUTES.into_iter().find(|k| k == r);
        let routes: Vec<_> = trip.routes.iter().filter_map(known).collect();
        // The newest cars are the A's and the C's.
        let stock = match Stock::of(division, year) {
            Stock::R211 if !routes.iter().any(|r| ["A", "C"].contains(r)) => Stock::R160,
            usual => usual,
        };
        let open = |call: &Call| {
            let station = call.station.map(|i| &stations()[i]);
            station.is_none_or(|s| s.is_open(year))
        };
        let calls = || trip.legs.iter().flat_map(Leg::calls).filter(open);
        let shortest = calls()
            .filter_map(|c| Some(stations()[c.station?].halls[c.hall].length_m()))
            .fold(f64::INFINITY, f64::min);
        let cars = ((shortest / stock.length_m()) as usize).clamp(3, 10);
        let mut run = Self {
            trip,
            stock,
            routes,
            cars,
            spells: Vec::new(),
            first_s: 0.0,
        };
        for (leg, way) in trip.legs.iter().enumerate() {
            let calls: Vec<Call> = way.calls().filter(open).collect();
            let turns = leg + 1 < trip.legs.len();
            run.lay(leg, way, &calls, turns);
        }
        run
    }

    /// Adds a leg's spells. A train that turns stands at its last station until it goes back.
    fn lay(&mut self, leg: usize, way: &Leg, calls: &[Call], turns: bool) {
        let half = self.length_m() / 2.0;
        // The stand at the terminal is the leg's before.
        let (mut nose, mut stood, rest) = match calls.split_first() {
            Some((first, rest)) if leg > 0 => (first.at_m + half, true, rest),
            _ => (0.0, false, calls),
        };
        let run_to = |run: &mut Self, nose: f64, to_m: f64, from_stand, to_stand| {
            let hop = Hop {
                way_m: to_m - nose,
                from_stand,
                to_stand,
            };
            run.add(leg, hop.takes_s(), Does::Run { from_m: nose, hop });
        };
        for (i, call) in rest.iter().enumerate() {
            let stop = call.at_m + half;
            run_to(self, nose, stop, stood, true);
            let last = turns && i + 1 == rest.len();
            let stand = if last { LAYOVER_S } else { STAND_S };
            let does = Does::Stand {
                nose_m: stop,
                call: *call,
            };
            self.add(leg, stand, does);
            (nose, stood) = (stop, true);
        }
        if !turns {
            // Until all of it is in the tunnel.
            let end = decks::length_m(&way.tracks) + self.length_m() + 5.0;
            run_to(self, nose, end, stood, false);
        }
    }

    fn add(&mut self, leg: usize, takes_s: f64, does: Does) {
        let from_s = self.takes_s();
        self.spells.push(Spell {
            from_s,
            until_s: from_s + takes_s,
            leg,
            does,
        });
    }

    /// The station its trains come to first, by its index; `None` if it isn't one of the table's.
    pub fn comes_to(&self) -> Option<usize> {
        self.stands().next().and_then(|(_, call)| call.station)
    }

    /// The last station its trains come to.
    pub fn ends_at(&self) -> Option<usize> {
        self.stands().filter_map(|(_, call)| call.station).last()
    }

    /// Where its trains' fronts stand, one after another.
    fn stands(&self) -> impl Iterator<Item = (f64, Call)> + '_ {
        self.spells.iter().filter_map(|s| match s.does {
            Does::Stand { nose_m, call } => Some((nose_m, call)),
            Does::Run { .. } => None,
        })
    }

    /// The stands of its trains at the station `index`: when each begins (s after a train sets out)
    /// and its call, with the stations its trains come from and go on to.
    pub fn stands_at(&self, index: usize) -> Vec<Stand> {
        let stands: Vec<(f64, Call)> = self
            .spells
            .iter()
            .filter_map(|s| match s.does {
                Does::Stand { call, .. } => Some((s.from_s, call)),
                Does::Run { .. } => None,
            })
            .collect();
        let station = |i: Option<usize>| stands.get(i?)?.1.station;
        let here = stands.iter().enumerate();
        here.filter(|(_, (_, call))| call.station == Some(index))
            .map(|(i, &(from_s, call))| Stand {
                from_s,
                call,
                before: station(i.checked_sub(1)),
                next: station(Some(i + 1)),
            })
            .collect()
    }

    /// The trains that come to a stand that begins `from_s` after they set out, as
    /// [`Service::coming`](crate::transport::subway::trains::Service::coming) has them.
    pub fn coming(&self, from_s: f64, clock_s: f64) -> impl Iterator<Item = (u64, f64)> + use<> {
        let since = clock_s + self.first_s - from_s;
        let first = ((since - CLOSE_S) / EVERY_S).ceil().max(0.0) as u64;
        (first..).map(move |number| (number, number as f64 * EVERY_S - since))
    }

    /// Which train comes to its first stand at `clock_s`, if the lines' clock is put on by so much
    /// (s, not less than 0).
    pub fn joining(&self, clock_s: f64) -> (u64, f64) {
        let mut spells = self.spells.iter();
        let first = spells.find(|s| matches!(s.does, Does::Stand { .. }));
        let began = clock_s + self.first_s - first.map_or(0.0, |s| s.from_s);
        let number = (began / EVERY_S).ceil().max(0.0);
        (number as u64, number * EVERY_S - began)
    }

    /// A whole train's length (m).
    pub fn length_m(&self) -> f64 {
        self.cars as f64 * self.stock.length_m()
    }

    /// How long (s) a train is about, from first to last.
    pub fn takes_s(&self) -> f64 {
        self.spells.last().map_or(0.0, |s| s.until_s)
    }

    /// The trains about at `clock_s`.
    pub fn at(&self, clock_s: f64) -> impl Iterator<Item = Moment> + '_ {
        let since = clock_s + self.first_s;
        let last = (since / EVERY_S).floor().max(0.0) as u64;
        let about = (self.takes_s() / EVERY_S).ceil() as u64;
        (last.saturating_sub(about)..=last)
            .filter_map(move |number| self.train(number, since - number as f64 * EVERY_S))
    }

    /// The train of this number at `clock_s`, if it is about.
    pub fn one(&self, number: u64, clock_s: f64) -> Option<Moment> {
        self.train(number, clock_s + self.first_s - number as f64 * EVERY_S)
    }

    /// Train `number`, `into` seconds after it first came.
    fn train(&self, number: u64, into: f64) -> Option<Moment> {
        if into < 0.0 {
            return None;
        }
        let i = self.spells.partition_point(|s| s.until_s <= into);
        let spell = self.spells.get(i)?;
        let s = into - spell.from_s;
        Some(match spell.does {
            Does::Stand { nose_m, call } => {
                let takes = spell.until_s - spell.from_s;
                let shut_s = takes - (STAND_S - CLOSE_S);
                let doors = slid(s - OPEN_S) - slid(s - shut_s);
                Moment {
                    leg: spell.leg,
                    nose_m,
                    speed_mps: 0.0,
                    doors: if call.station.is_some() { doors } else { 0.0 },
                    stage: Stage::Standing(s),
                    call: Some(call),
                    number,
                }
            }
            Does::Run { from_m, hop } => {
                let (gone, speed_mps, stage) = hop.at(s);
                let nose_m = from_m + gone;
                let next = self.spells.get(i + 1).and_then(|n| match n.does {
                    Does::Stand { call, .. } => Some(call),
                    Does::Run { .. } => None,
                });
                Moment {
                    leg: spell.leg,
                    nose_m,
                    speed_mps,
                    doors: 0.0,
                    stage,
                    call: next,
                    number,
                }
            }
        })
    }

    /// What is heard once of train `number` between the two times: `from_s` left out and `to_s`
    /// included.
    pub fn sounds(
        &self,
        number: u64,
        from_s: f64,
        to_s: f64,
    ) -> impl Iterator<Item = Sound> + use<> {
        let since = |clock_s: f64| clock_s + self.first_s - number as f64 * EVERY_S;
        let into = since(to_s);
        let spell = self.spells.iter().find(|s| into < s.until_s);
        let stand = spell.filter(|s| {
            matches!(s.does, Does::Stand { call, .. } if call.station.is_some()) && into >= s.from_s
        });
        let to = stand.map_or(0.0, |s| into - s.from_s);
        let shut_s = stand.map_or(0.0, |s| s.until_s - s.from_s) - (STAND_S - CLOSE_S);
        // Too long a gap is nothing to catch up on.
        let from = stand.map_or(0.0, |s| since(from_s.max(to_s - 1.0)) - s.from_s);
        let chimes = self.stock.chimes();
        [
            (OPEN_S, Sound::DoorsOpen),
            (shut_s - CHIME_S, Sound::Chime),
            (shut_s, Sound::DoorsClose),
        ]
        .into_iter()
        .filter(move |&(at, sound)| {
            to > 0.0 && from < at && at <= to && (chimes || sound != Sound::Chime)
        })
        .map(|(_, sound)| sound)
    }

    /// When (s) its front comes to each of its tracks.
    fn entries(&self) -> HashMap<i32, f64> {
        let mut found = HashMap::new();
        for (leg, way) in self.trip.legs.iter().enumerate() {
            let mut from = 0.0;
            for &track in &way.tracks {
                found.entry(track).or_insert_with(|| self.when(leg, from));
                from += decks::length_m(&[track]);
            }
        }
        found
    }

    /// When (s) its front is `nose_m` along a leg.
    fn when(&self, leg: usize, nose_m: f64) -> f64 {
        let of = || self.spells.iter().filter(|s| s.leg == leg);
        let (mut low, mut high) = (
            of().next().map_or(0.0, |s| s.from_s),
            of().next_back().map_or(0.0, |s| s.until_s),
        );
        while high - low > 0.05 {
            let middle = (low + high) / 2.0;
            if self.train(0, middle).is_some_and(|m| m.nose_m < nose_m) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEARS: [i32; 5] = [1929, 1950, 1974, 1991, 2026];

    #[test]
    fn lines_run_with_the_cars_of_their_time() {
        let of = |year| runs(CalendarYear(year));
        assert!(of(1900).is_empty());
        let counts = YEARS.map(|y| of(y).len());
        assert_eq!(counts, [28, 31, 33, 33, 33]);
        let stock = |year, line: &str| {
            let all = of(year);
            let run = all.iter().find(|r| r.trip.line == line).unwrap();
            (run.stock, run.cars)
        };
        assert_eq!(stock(1929, "Culver"), (Stock::Standard, 9));
        assert_eq!(stock(1974, "Pelham").0, Stock::R36);
        assert_eq!(stock(1991, "Culver").0, Stock::R32);
        assert_eq!(stock(2026, "Culver").0, Stock::R160);
        assert_eq!(stock(2026, "Liberty").0, Stock::R211);
        assert_eq!(stock(1950, "Liberty").0, Stock::Standard);
        for run in YEARS.into_iter().flat_map(of) {
            assert!(!run.routes.is_empty());
            assert!(
                (6..=10).contains(&run.cars),
                "{} {}",
                run.trip.line,
                run.cars
            );
        }
    }

    #[test]
    fn a_train_that_joins_a_line_stands_at_its_first_station() {
        for run in runs(CalendarYear::PRESENT) {
            for clock in [2_000.0, 5_000.5] {
                let (number, ahead) = run.joining(clock);
                assert!((0.0..EVERY_S).contains(&ahead));
                let moment = run.one(number, clock + ahead + 0.01).expect("a train");
                assert!(matches!(moment.stage, Stage::Standing(s) if s < 0.02));
                assert_eq!(moment.call.expect("a stop").station, run.comes_to());
            }
        }
    }

    #[test]
    fn a_train_runs_its_whole_line_without_a_jump() {
        let all = runs(CalendarYear::PRESENT);
        for run in &all {
            let step = 0.1;
            let mut last: Option<Moment> = None;
            let (mut stood, mut heard) = (Vec::new(), 0);
            let first = run.first_s;
            for i in 0..(run.takes_s() / step) as usize {
                let [before, clock] = [i as f64 - 1.0, i as f64].map(|i| i * step - first);
                let now = run.one(0, clock).unwrap();
                heard += run.sounds(0, before, clock).count();
                if let Some(before) = last
                    && before.leg == now.leg
                {
                    let moved = now.nose_m - before.nose_m;
                    assert!(
                        (-1e-6..=SPEED_MPS * step + 1e-6).contains(&moved),
                        "{} {moved}",
                        run.trip.line
                    );
                    let faster = (now.speed_mps - before.speed_mps).abs();
                    assert!(faster < 0.25, "{} {faster}", run.trip.line);
                }
                assert!(now.doors == 0.0 || now.speed_mps == 0.0);
                if now.doors == 1.0 {
                    let call = now.call.unwrap();
                    assert_eq!(now.nose_m, call.at_m + run.length_m() / 2.0);
                    // The first station back can be the last one there.
                    let stand = (now.leg, call.station);
                    if stood.last() != Some(&stand) {
                        stood.push(stand);
                    }
                }
                last = Some(now);
            }
            assert!(!stood.is_empty(), "{}", run.trip.line);
            // Opened, chimed and shut at each.
            assert_eq!(
                heard,
                stood.len() * 3,
                "{} {}",
                run.trip.line,
                run.trip.express
            );
        }
    }

    #[test]
    fn trains_never_share_a_place() {
        for year in YEARS {
            let all = runs(CalendarYear(year));
            let entries: Vec<_> = all.iter().map(Run::entries).collect();
            for (i, a) in all.iter().enumerate() {
                for (j, b) in all.iter().enumerate().take(i) {
                    for (track, at) in &entries[i] {
                        if let Some(other) = entries[j].get(track) {
                            let apart = (at - a.first_s - other + b.first_s).rem_euclid(EVERY_S);
                            let least = apart.min(EVERY_S - apart);
                            let names = (&a.trip.line, &b.trip.line);
                            assert!(least >= APART_S, "{names:?} {least} in {year}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn expresses_pass_the_local_stations() {
        let all = runs(CalendarYear::PRESENT);
        let calls = |line: &str, express| -> Vec<&str> {
            let run = all
                .iter()
                .find(|r| r.trip.line == line && r.trip.express == express)
                .unwrap();
            let calls = run.trip.legs[0].calls();
            calls
                .filter_map(|c| Some(stations()[c.station?].name.as_str()))
                .collect()
        };
        assert_eq!(calls("Pelham", true), ["Parkchester", "Pelham Bay Park"]);
        assert_eq!(calls("Pelham", false).len(), 11);
        assert_eq!(calls("Jerome", true), ["Burnside Av", "Woodlawn"]);
    }
}
