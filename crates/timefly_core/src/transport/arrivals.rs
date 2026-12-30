//! The next trains at a platform of New York's subway, as the countdown clocks over it tell them:
//! which route, where it is bound for and how soon it stands there. The trains run by the clock
//! alone ([`super::subway::trains`], [`super::elevated::trips`]), so nothing here is a guess.

use bevy_math::DVec2;

use super::elevated::{self, trips::Run};
use super::routes::{Stop, bound_for};
use super::subway::{self, Hall, trains::Service};
use crate::deep_time::CalendarYear;

/// The first lines had the clocks in the late 2000s and the last in 2017.
const FIRST_CLOCKS: CalendarYear = CalendarYear(2012);
/// How many trains a clock tells.
pub const TOLD: usize = 3;

/// Whether the platforms of `year` have clocks.
pub fn has_clocks(year: CalendarYear) -> bool {
    year >= FIRST_CLOCKS
}

/// A train on its way to a platform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival {
    pub route: &'static str,
    /// The end of the line it goes to.
    pub to: &'static str,
    /// In how many seconds it stands there; less than none while its doors are open.
    pub in_s: f64,
}

/// Whether trains on the track number `track` stop beside the platform number `platform`.
fn beside(hall: &Hall, platform: usize, track: usize) -> bool {
    const BESIDE_M: f64 = 4.0;
    let [low, high] = hall.platforms[platform];
    let t = hall.tracks[track];
    (low - BESIDE_M..low).contains(&t) || (high..high + BESIDE_M).contains(&t)
}

fn soonest(mut all: Vec<Arrival>) -> Vec<Arrival> {
    all.sort_by(|a, b| a.in_s.total_cmp(&b.in_s));
    all.truncate(TOLD);
    all
}

/// The next trains at a platform of the underground station `index`, whose trains are `services`.
pub fn under(
    index: usize,
    services: &[Service],
    [hall, platform]: [usize; 2],
    year: CalendarYear,
    clock_s: f64,
) -> Vec<Arrival> {
    let own = &subway::stations()[index].halls[hall];
    let here = services
        .iter()
        .filter(|s| s.hall == hall && !s.routes.is_empty() && beside(own, platform, s.track));
    let all = here.flat_map(|service| {
        let ahead = service.ahead(own);
        let next = service.coming(clock_s).take(TOLD);
        next.filter_map(move |(number, in_s)| {
            let route = service.routes[number as usize % service.routes.len()];
            let to = bound_for(route, number, year, Stop::Under(index), ahead, None)?;
            Some(Arrival {
                route,
                to: to.name(year),
                in_s,
            })
        })
    });
    soonest(all.collect())
}

/// The next trains at a platform of the elevated station `index`, by the lines' own clock.
pub fn raised(
    index: usize,
    runs: &[Run],
    [hall, platform]: [usize; 2],
    year: CalendarYear,
    clock_s: f64,
) -> Vec<Arrival> {
    let (station, here) = (&elevated::stations()[index], Stop::Raised(index));
    let mut all = Vec::new();
    for run in runs.iter().filter(|r| !r.routes.is_empty()) {
        for stand in run.stands_at(index) {
            let call = stand.call;
            if call.hall != hall || !beside(&station.halls[hall], platform, call.track) {
                continue;
            }
            // Toward the station it goes on to, or away from the one before.
            let toward = |i| Stop::Raised(i).place() - here.place();
            let ahead = match (stand.next, stand.before) {
                (Some(next), _) if next != index => toward(next),
                (_, Some(before)) => -toward(before),
                _ => DVec2::ZERO,
            };
            let ahead = ahead.normalize_or_zero();
            for (number, in_s) in run.coming(stand.from_s, clock_s).take(TOLD) {
                let route = run.routes[number as usize % run.routes.len()];
                if let Some(to) = bound_for(route, number, year, here, ahead, None) {
                    all.push(Arrival {
                        route,
                        to: to.name(year),
                        in_s,
                    });
                }
            }
        }
    }
    soonest(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::elevated::trips::runs;
    use crate::transport::subway::trains::{Stage, services};

    const NOW: CalendarYear = CalendarYear(2026);

    #[test]
    fn a_clock_tells_when_a_train_stands_at_its_platform() {
        for (index, station) in subway::stations().iter().enumerate() {
            let trains = services(station, NOW);
            for (h, hall) in station.halls.iter().enumerate() {
                for p in 0..hall.platforms.len() {
                    let told = under(index, &trains, [h, p], NOW, 500.0);
                    let stops = trains
                        .iter()
                        .any(|s| s.hall == h && s.platform.is_some() && beside(hall, p, s.track));
                    assert_eq!(!told.is_empty(), stops, "{} {h} {p}", station.name);
                    assert!(told.is_sorted_by(|a, b| a.in_s <= b.in_s));
                    for arrival in &told {
                        assert!(arrival.to != station.name, "{arrival:?}");
                        let stands = trains.iter().filter(|s| s.hall == h).any(|s| {
                            let there = s.at(500.0 + arrival.in_s + 0.01);
                            there.is_some_and(|m| {
                                matches!(m.stage, Stage::Standing(s) if s < 0.1)
                                    && s.routes[m.number as usize % s.routes.len()] == arrival.route
                            })
                        });
                        assert!(stands, "{}: {arrival:?}", station.name);
                    }
                }
            }
        }
    }

    #[test]
    fn the_elevated_lines_clocks_agree_with_their_trains() {
        let runs = runs(NOW);
        let clock_s = 5_000.0;
        for (index, station) in elevated::stations().iter().enumerate() {
            let mut any = false;
            for (h, hall) in station.halls.iter().enumerate() {
                for p in 0..hall.platforms.len() {
                    for arrival in raised(index, &runs, [h, p], NOW, clock_s) {
                        any = true;
                        let at = clock_s + arrival.in_s + 0.01;
                        let stands = runs.iter().any(|run| {
                            let mut trains = run.at(at);
                            trains.any(|m| {
                                matches!(m.stage, Stage::Standing(s) if s < 0.1)
                                    && m.call.and_then(|c| c.station) == Some(index)
                                    && run.routes[m.number as usize % run.routes.len()]
                                        == arrival.route
                            })
                        });
                        assert!(stands, "{}: {arrival:?}", station.name);
                    }
                }
            }
            assert!(any, "{} tells no train", station.name);
        }
    }

    #[test]
    fn a_clock_names_the_end_of_the_line() {
        let find = |stop: &str| {
            let all = subway::stations();
            all.iter().position(|s| s.stop == stop).expect("the stop")
        };
        // 125th Street on the 1: uptown to the Bronx and downtown to the ferry.
        let index = find("125");
        let trains = services(&subway::stations()[index], NOW);
        let platforms = 0..subway::stations()[index].halls[0].platforms.len();
        let told = platforms.flat_map(|p| under(index, &trains, [0, p], NOW, 60.0));
        let mut ends: Vec<_> = told.filter(|a| a.route == "1").map(|a| a.to).collect();
        ends.sort_unstable();
        ends.dedup();
        assert_eq!(ends, ["South Ferry", "Van Cortlandt Park-242 St"]);
    }
}
