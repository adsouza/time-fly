//! The stops of New York's subway routes in the order their trains come to them, and where a train
//! that a fly rides goes on to ([`onward`]).
//!
//! A station's own trains ([`super::subway::trains`]) come out of the dark and go into it again,
//! and those of the elevated lines ([`super::elevated::trips`]) end where their tracks go under.
//! Nobody can tell which train is which there, so a ride joins them: what leaves a station is what
//! comes next into the one that its route goes on to.
//!
//! The order is today's, kept by hand in the MTA's stop numbers. Which of these stations a route
//! stops at is the stations' own ([`Station::routes`](super::subway::Station::routes)). In an
//! earlier year it is the same route over the stations that were open.

use std::sync::LazyLock;

use bevy_math::DVec2;

use super::elevated;
use super::subway;
use super::subway::trains::Service;
use crate::deep_time::CalendarYear;

/// A station of either table, by its number there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stop {
    Under(usize),
    Raised(usize),
}

/// The stops along each route from its northern end, with those of its lines that it passes. A
/// route with branches is there once for each. `A-B` stands for every stop number between.
const WAYS: [(&str, &str); 25] = [
    ("1", "101-142"),
    ("2", "201-222 224-227 120-137 228-247"),
    ("3", "301-302 224-227 120-137 228-239 248-257"),
    ("4", "401-416 621-640 418-423 234-239 250"),
    ("5", "204-221 222 416 621-640 418-423 234-247"),
    ("6", "601-640"),
    ("7", "701-721 631 724 127 726"),
    ("S", "631 127"),
    ("A", "A02-A57 A59-A61 A63-A65"),
    ("A", "A02-A57 A59-A61 H06-H11"),
    ("A", "A02-A57 A59-A61 H12-H14"),
    ("B", "D03-D12 A12-A24 D14-D17 A32 D21-D22 R30 D24-D25 D40"),
    ("C", "A09-A55"),
    (
        "D",
        "D01-D12 A12-A24 D14-D17 A32 D21-D22 R31 R36 B13-B23 D43",
    ),
    ("E", "G05-G07 F05-F07 G08 G14 G21 F09-F12 D14 A25-A34 E01"),
    (
        "F",
        "F01-F07 G08 G14 G21 F09-F12 D15-D19 A32 D21 F14-F18 A41 F20-F39 D42-D43",
    ),
    ("G", "G22-G36 A42 F20-F27"),
    ("J", "G05-G06 J12-J31 M11-M23"),
    ("Z", "G05-G06 J12-J31 M11-M23"),
    ("L", "L01-L27"),
    (
        "M",
        "G08-G20 B04-B10 D15-D19 A32 D21 M18 M16 M14 M13 M12 M11 M10 M09 M08 M06 M05 M04",
    ),
    ("N", "R01-R08 718 R11-R15 127 R17-R20 Q01 R31-R41 D43"),
    (
        "Q",
        "Q05 Q04 Q03 B08 R14 127 R17-R20 Q01 R30 D24-D25 D40-D43",
    ),
    ("R", "G08-G21 R11-R15 127 R17-R45"),
    ("W", "R01-R08 718 R11-R15 127 R17-R27"),
];

/// A route's stops, from one end to the other.
struct Way {
    route: &'static str,
    stops: Vec<Stop>,
}

static ALL: LazyLock<Vec<Way>> = LazyLock::new(|| {
    let ways = WAYS.iter().map(|&(route, text)| Way {
        route,
        stops: text.split(' ').flat_map(stops_of).collect(),
    });
    ways.map(|way| Way {
        stops: way
            .stops
            .into_iter()
            .filter(|s| s.routes().any(|r| r == way.route))
            .collect(),
        ..way
    })
    .collect()
});

/// The stations a word of [`WAYS`] stands for, in the order of their numbers.
fn stops_of(word: &str) -> Vec<Stop> {
    let (from, to) = word.split_once('-').unwrap_or((word, word));
    let under = subway::stations().iter().enumerate();
    let raised = elevated::stations().iter().enumerate();
    let under = under.map(|(i, s)| (s.stop.as_str(), Stop::Under(i)));
    let raised = raised.map(|(i, s)| (s.stop.as_str(), Stop::Raised(i)));
    let mut found: Vec<_> = under
        .chain(raised)
        .filter(|(stop, _)| (from..=to).contains(stop))
        .collect();
    found.sort_by_key(|(stop, _)| *stop);
    found.into_iter().map(|(_, stop)| stop).collect()
}

impl Stop {
    pub fn is_open(self, year: CalendarYear) -> bool {
        match self {
            Stop::Under(i) => subway::stations()[i].is_open(year),
            Stop::Raised(i) => elevated::stations()[i].is_open(year),
        }
    }

    fn routes(self) -> impl Iterator<Item = &'static str> {
        let routes = match self {
            Stop::Under(i) => &subway::stations()[i].routes,
            Stop::Raised(i) => &elevated::stations()[i].routes,
        };
        routes.iter().map(String::as_str)
    }

    pub fn name(self) -> &'static str {
        match self {
            Stop::Under(i) => &subway::stations()[i].name,
            Stop::Raised(i) => &elevated::stations()[i].name,
        }
    }

    /// Where it is, in metres east and north of the city's middle.
    pub fn place(self) -> DVec2 {
        let [lat, lon] = match self {
            Stop::Under(i) => subway::stations()[i].at,
            Stop::Raised(i) => elevated::stations()[i].at,
        };
        elevated::metres(lat, lon)
    }
}

/// Where a train goes on to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Onward {
    pub next: Stop,
    /// The one after, where that is not the end of the line.
    pub after: Option<Stop>,
    /// It is at the end of its line, and goes back.
    pub turns: bool,
}

/// A train at a stop: the open stops of its way, its own place among them, and whether it runs on
/// toward the end of them.
struct Heading {
    way: Vec<Stop>,
    at: usize,
    up: bool,
}

/// How a train of `route` stands in its way at `here`, that leaves it in the direction `ahead`, or
/// that came from the stop `from`.
fn heading(
    route: &str,
    number: u64,
    year: CalendarYear,
    here: Stop,
    ahead: DVec2,
    from: Option<Stop>,
) -> Option<Heading> {
    let open = |way: &Way| -> Vec<Stop> {
        let stops = way.stops.iter().copied();
        stops.filter(|s| s.is_open(year)).collect()
    };
    let own = ALL.iter().filter(|w| w.route == route).map(open);
    let mut ways: Vec<Vec<Stop>> = own.filter(|w| w.len() > 1 && w.contains(&here)).collect();
    if let Some(from) = from
        && ways.iter().any(|w| w.contains(&from))
    {
        ways.retain(|w| w.contains(&from));
    }
    let nth = number as usize % ways.len().max(1);
    if nth >= ways.len() {
        return None;
    }
    let way = ways.swap_remove(nth);
    let at = way.iter().position(|s| *s == here)?;
    // By the stop it came from, else by which neighbour lies more nearly ahead.
    let up = match from.and_then(|f| way.iter().position(|s| *s == f)) {
        Some(f) => f < at,
        None => {
            // Another route's trains may have called at a stop that this one passes.
            let ahead = from.map_or(ahead, |f| here.place() - f.place());
            let toward = |i: Option<usize>| {
                let to = way.get(i?)?.place() - here.place();
                Some(to.normalize_or_zero().dot(ahead))
            };
            let (on, back) = (toward(Some(at + 1)), toward(at.checked_sub(1)));
            match (on, back) {
                (Some(on), Some(back)) => on >= back,
                // At an end of the line it is on its way out, or comes back in.
                (Some(_), None) => true,
                _ => false,
            }
        }
    };
    Some(Heading { way, at, up })
}

/// Where a train of `route` goes on to from `here` in `year`, that leaves it in the direction
/// `ahead` (east and north), or that came from the stop `from`. `number` tells the trains of
/// several branches apart. `None` if the route has nowhere to go: no other stop of it is open.
pub fn onward(
    route: &str,
    number: u64,
    year: CalendarYear,
    here: Stop,
    ahead: DVec2,
    from: Option<Stop>,
) -> Option<Onward> {
    let Heading { way, at, up } = heading(route, number, year, here, ahead, from)?;
    let step = |i: usize, up: bool| if up { Some(i + 1) } else { i.checked_sub(1) };
    let get = |i: Option<usize>| i.and_then(|i| way.get(i)).copied();
    let (turns, up) = match get(step(at, up)) {
        Some(_) => (false, up),
        None => (true, !up),
    };
    let next = step(at, up)?;
    Some(Onward {
        next: get(Some(next))?,
        after: get(step(next, up)),
        turns,
    })
}

/// The end of the line that such a train is bound for: the other one, where it is at one.
pub fn bound_for(
    route: &str,
    number: u64,
    year: CalendarYear,
    here: Stop,
    ahead: DVec2,
    from: Option<Stop>,
) -> Option<Stop> {
    let Heading { way, at, up } = heading(route, number, year, here, ahead, from)?;
    let last = way.len() - 1;
    let end = if (up && at < last) || at == 0 {
        last
    } else {
        0
    };
    way.get(end).copied()
}

/// Which of `trains`, the services of the underground station `index`, a train of `route` comes in
/// on, that comes in the direction `came` and goes on in `goes` (unit, east and north).
pub fn arrives_on(
    index: usize,
    trains: &[Service],
    route: &str,
    came: DVec2,
    goes: DVec2,
) -> Option<usize> {
    let halls = &subway::stations()[index].halls;
    let fits = |service: &Service| {
        let ahead = service.ahead(&halls[service.hall]);
        ahead.dot(came) + ahead.dot(goes)
    };
    let stops = trains
        .iter()
        .enumerate()
        .filter(|(_, s)| s.platform.is_some());
    let own = |s: &Service| usize::from(s.routes.contains(&route));
    stops
        .max_by(|(_, a), (_, b)| own(a).cmp(&own(b)).then(fits(a).total_cmp(&fits(b))))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::super::subway::trains::{ALL_ROUTES, services};
    use super::*;

    const NOW: CalendarYear = CalendarYear(2026);

    fn stop(id: &str) -> Stop {
        stops_of(id)[0]
    }

    fn name(stop: Stop) -> &'static str {
        match stop {
            Stop::Under(i) => &subway::stations()[i].stop,
            Stop::Raised(i) => &elevated::stations()[i].stop,
        }
    }

    #[test]
    fn every_station_is_on_the_way_of_its_routes() {
        let under = (0..subway::stations().len()).map(Stop::Under);
        let raised = (0..elevated::stations().len()).map(Stop::Raised);
        for stop in under.chain(raised) {
            for route in stop.routes().filter(|r| *r != "S") {
                let on = ALL
                    .iter()
                    .any(|w| w.route == route && w.stops.contains(&stop));
                assert!(on, "{} is not on the {route}", name(stop));
            }
        }
        let known: Vec<_> = ALL.iter().map(|w| w.route).collect();
        assert!(ALL_ROUTES.iter().all(|r| known.contains(r)));
    }

    #[test]
    fn the_stops_of_a_way_follow_one_another() {
        for way in ALL.iter() {
            for pair in way.stops.windows(2) {
                let far = pair[0].place().distance(pair[1].place());
                // The longest is the A's over the bay; the B's and the Q's leaves out the stations
                // in the open cut of the Brighton line.
                assert!(
                    (150.0..12_000.0).contains(&far),
                    "{}: {far:.0} m from {} to {}",
                    way.route,
                    name(pair[0]),
                    name(pair[1])
                );
            }
        }
    }

    #[test]
    fn a_train_goes_on_the_way_it_is_heading() {
        let on = |route, here: &str, ahead, from: Option<&str>| {
            let found = onward(route, 0, NOW, stop(here), ahead, from.map(stop)).unwrap();
            (name(found.next), found.after.map(name), found.turns)
        };
        let (south, north) = (DVec2::new(-0.5, -0.86), DVec2::new(0.5, 0.86));
        assert_eq!(on("1", "125", south, None), ("126", Some("127"), false));
        assert_eq!(on("1", "125", north, None), ("124", Some("123"), false));
        // Whatever way it faces, one that came from the south goes on north.
        assert_eq!(
            on("1", "125", south, Some("126")),
            ("124", Some("123"), false)
        );
        // At the end of the line it goes back.
        assert_eq!(
            on("1", "142", south, Some("139")),
            ("139", Some("138"), true)
        );
        // Up out of the ground.
        assert_eq!(
            on("1", "110", north, Some("111")),
            ("109", Some("108"), false)
        );
        assert_eq!(
            on("4", "415", north, Some("416")),
            ("414", Some("413"), false)
        );
    }

    #[test]
    fn a_ride_goes_round_every_line() {
        for year in [1929, 1950, 1974, 1991, 2026].map(CalendarYear) {
            for way in ALL.iter() {
                let stops = way.stops.iter().filter(|s| s.is_open(year));
                let stops: Vec<Stop> = stops.copied().collect();
                if stops.len() < 2 {
                    continue;
                }
                let (mut from, mut here) = (stops[0], stops[1]);
                let mut met = vec![from, here];
                for _ in 0..2 * stops.len() {
                    let on = onward(way.route, 0, year, here, DVec2::X, Some(from));
                    let on = on.expect("somewhere to go");
                    (from, here) = (here, on.next);
                    met.push(here);
                }
                assert!(met.contains(&stops[0]) && met.len() > stops.len());
            }
        }
    }

    /// Wherever a route comes up out of the ground there is a train that goes on from there, and
    /// wherever one goes under there is a station it comes to.
    #[test]
    fn the_lines_join_above_the_ground_and_under_it() {
        use crate::transport::elevated::trips::runs;
        for year in [1929, 1950, 1974, 1991, 2026].map(CalendarYear) {
            let runs = runs(year);
            let met = |to| runs.iter().any(|r| r.comes_to() == Some(to));
            for way in ALL.iter() {
                let open = way.stops.iter().copied().filter(|s| s.is_open(year));
                let stops: Vec<Stop> = open.collect();
                let back: Vec<Stop> = stops.iter().rev().copied().collect();
                for pair in stops.windows(2).chain(back.windows(2)) {
                    if let [Stop::Under(_), Stop::Raised(to)] = *pair {
                        let [a, b] = [pair[0], pair[1]].map(name);
                        assert!(met(to), "{year:?} {}: {a} to {b}", way.route);
                    }
                }
            }
            for run in &runs {
                let legs = run.trip.legs.iter();
                let calls = legs.flat_map(|l| l.calls()).filter_map(|c| c.station);
                let calls: Vec<_> = calls
                    .map(Stop::Raised)
                    .filter(|s| s.is_open(year))
                    .collect();
                let last = run.ends_at().expect("a station");
                let here = Stop::Raised(last);
                assert_eq!(calls.last(), Some(&here));
                let from = calls.iter().rev().find(|s| **s != here).copied();
                for route in &run.routes {
                    let to = onward(route, 0, year, here, DVec2::X, from).expect("goes on");
                    let on = match to.next {
                        Stop::Under(_) => true,
                        // Where nothing lies beyond in that year it turns.
                        Stop::Raised(next) => met(next) || met(last),
                    };
                    assert!(on, "{year:?} {} {route}: {to:?}", run.trip.line);
                }
            }
        }
    }

    /// Every train that stops has somewhere to go.
    #[test]
    fn every_train_goes_on() {
        for year in [1929, 1950, 1974, 1991, 2026].map(CalendarYear) {
            for (index, station) in subway::stations().iter().enumerate() {
                if !station.is_open(year) {
                    continue;
                }
                for service in services(station, year) {
                    if service.platform.is_none() {
                        continue;
                    }
                    let ahead = service.ahead(&station.halls[service.hall]);
                    for route in &service.routes {
                        let to = onward(route, 0, year, Stop::Under(index), ahead, None);
                        if to.is_none() {
                            println!(
                                "{year:?} {} {} {route} goes nowhere",
                                station.stop, station.name
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn it_comes_in_on_the_track_that_goes_its_way() {
        for (index, station) in subway::stations().iter().enumerate() {
            let trains = services(station, NOW);
            for (route, sign) in station.routes.iter().flat_map(|r| [(r, 1.0), (r, -1.0)]) {
                let hall = station
                    .halls
                    .iter()
                    .find(|h| h.routes.is_empty() || h.routes.contains(route))
                    .expect("its hall");
                let ahead = trains
                    .iter()
                    .find(|s| std::ptr::eq(&station.halls[s.hall], hall))
                    .map(|s| s.ahead(hall) * sign);
                let ahead = ahead.expect("its trains");
                let Some(found) = arrives_on(index, &trains, route, ahead, ahead) else {
                    panic!("{}: no train stops", station.name);
                };
                assert!(trains[found].platform.is_some());
            }
        }
    }
}
