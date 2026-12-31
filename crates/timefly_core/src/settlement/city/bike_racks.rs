//! Bicycle racks on city pavements and the bicycles left in them (Tony, 2026-12-28: "bike racks
//! of a few different types/designs", "with bikes of a few different forms attached to them").
//!
//! The street data the game carries records no racks, so a place's cycling ([`Cycling`], by
//! country and year) says how often one stands along the kerb and how full it is. The year and the
//! country say which designs ([`Rack`]) and which bicycles ([`Bike`]) are about. The shell stands
//! them where the pavement is wide enough to walk past ([`Lay`]).
//!
//! Dated from sources: Toronto's post and ring (1984, City of Toronto). The other dates, and the
//! countries' levels, are general knowledge, set to the decade.

use super::street_detail::{Mounting, Style};
use crate::deep_time::YearCe;

/// The year (CE) from which racks stand on city pavements: the bicycle boom of the 1890s put
/// them outside shops and stations. Horse troughs line the streets until then.
pub const RACKS_FROM_CE: YearCe = YearCe(1900.0);
/// The years from which each newer design is about: the bent tube of the Sheffield stand and the
/// wave rack, and Toronto's post and ring.
const STAPLES_FROM_CE: YearCe = YearCe(1980.0);
const RINGS_FROM_CE: YearCe = YearCe(1984.0);
/// The years from which the newer bicycles are about.
const RACERS_FROM_CE: YearCe = YearCe(1960.0);
const MOUNTAIN_BIKES_FROM_CE: YearCe = YearCe(1983.0);
const CARGO_BIKES_FROM_CE: YearCe = YearCe(2005.0);

/// How much a place cycles.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Cycling {
    Little,
    Some,
    Much,
}

/// The countries (as `data/culture/cities/cities.json` names them) where cycling to work and to the
/// shops is ordinary, from which year until which.
const MUCH: &[(&str, f64, f64)] = &[
    ("Belgium", 1900.0, f64::INFINITY),
    ("Britain", 1900.0, 1960.0),
    ("China", 1950.0, f64::INFINITY),
    ("Denmark", 1900.0, f64::INFINITY),
    ("Finland", 1920.0, f64::INFINITY),
    ("Germany", 1900.0, f64::INFINITY),
    ("Japan", 1920.0, f64::INFINITY),
    ("Netherlands", 1900.0, f64::INFINITY),
    ("Sweden", 1900.0, f64::INFINITY),
    ("Switzerland", 1900.0, f64::INFINITY),
    ("United Kingdom", 1900.0, 1960.0),
    ("Vietnam", 1950.0, 2000.0),
];

/// The countries where some do, from which year. North America rode in the 1890s and again from
/// the boom of the early 1970s.
const SOME: &[(&str, f64)] = &[
    ("Argentina", 1920.0),
    ("Australia", 1900.0),
    ("Austria", 1900.0),
    ("Brazil", 1990.0),
    ("Britain", 1960.0),
    ("Canada", 1970.0),
    ("Chile", 1990.0),
    ("Colombia", 1990.0),
    ("Croatia", 1920.0),
    ("Cuba", 1990.0),
    ("Czech Republic", 1900.0),
    ("Estonia", 1920.0),
    ("France", 1900.0),
    ("Hungary", 1900.0),
    ("India", 1930.0),
    ("Ireland", 1900.0),
    ("Israel", 1990.0),
    ("Italy", 1900.0),
    ("Latvia", 1920.0),
    ("Lithuania", 1920.0),
    ("Mexico", 2005.0),
    ("New Zealand", 1900.0),
    ("Norway", 1900.0),
    ("Poland", 1920.0),
    ("Republic of Korea", 1970.0),
    ("Singapore", 2005.0),
    ("Slovakia", 1920.0),
    ("Slovenia", 1920.0),
    ("Spain", 2005.0),
    ("Taiwan", 1950.0),
    ("United Kingdom", 1960.0),
    ("United States of America", 1970.0),
    ("Vietnam", 2000.0),
    ("Wales", 1900.0),
];

/// How much `country` cycles in calendar `year`.
pub fn cycling_in(country: &str, year: YearCe) -> Cycling {
    let much = MUCH
        .iter()
        .any(|&(c, from, until)| c == country && year >= YearCe(from) && year < YearCe(until));
    if much {
        Cycling::Much
    } else if SOME
        .iter()
        .any(|&(c, from)| c == country && year >= YearCe(from))
    {
        Cycling::Some
    } else {
        Cycling::Little
    }
}

/// Bicycles with two wheels of one size and air in their tyres: from the 1890s.
const RIDDEN_FROM_CE: YearCe = YearCe(1895.0);
/// And from when a few people had one even where cycling never caught on.
const EVERYWHERE_FROM_CE: YearCe = YearCe(1920.0);

/// Whether people rode bicycles in the streets in `year`, in a country where they cycle as much
/// as `cycling` then.
pub fn ridden(year: YearCe, cycling: Cycling) -> bool {
    year >= EVERYWHERE_FROM_CE || (year >= RIDDEN_FROM_CE && cycling > Cycling::Little)
}

/// A rack's design.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Rack {
    /// Low pairs of hoops on a rail, each holding a front wheel: the oldest kind.
    WheelSlots,
    /// Separate upside-down Us of steel tube, a bicycle leaning on either side (the Sheffield
    /// stand).
    Staples,
    /// A post through a ring, a bicycle on either side (Toronto's, then other North American
    /// cities').
    PostAndRing,
    /// One tube bent up and down in waves, bicycles standing through it.
    Wave,
}

/// A bicycle's form.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Bike {
    /// An upright roadster: diamond frame, mudguards, a carrier.
    Roadster,
    /// The same with a low, stepped-through frame, often with a basket.
    StepThrough,
    /// Dropped handlebars, thin tyres, no mudguards.
    Racer,
    /// Fat tyres, flat bars, a sloping top tube.
    Mountain,
    /// A long bicycle with a wooden box before the rider.
    Cargo,
}

/// How a rack stands on its pavement.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Lay {
    /// Its bicycles run along the kerb.
    Along,
    /// They stand slantwise to it.
    Slanted,
    /// They stand square to it.
    Across,
}

/// The least a pavement leaves (m) beside a rack to walk past, and the gap from a rack to the kerb.
const WALK_PAST_M: f64 = 0.9;
pub const KERB_GAP_M: f64 = 0.3;

impl Lay {
    /// How much of the pavement (m) a rack laid so takes with its bicycles.
    pub fn depth_m(self) -> f64 {
        match self {
            Lay::Along => 1.0,
            Lay::Slanted => 1.7,
            Lay::Across => 1.9,
        }
    }

    /// Whether a rack laid so leaves room to walk on a pavement `sidewalk_m` wide.
    pub fn fits(self, sidewalk_m: f64) -> bool {
        sidewalk_m >= KERB_GAP_M + self.depth_m() + WALK_PAST_M
    }
}

/// Picks from `weighted` by `roll` (0 to 1): each entry as often as its share of the whole.
fn pick<T: Copy>(weighted: &[(T, f64)], roll: f64) -> Option<T> {
    let total: f64 = weighted.iter().map(|w| w.1).sum();
    let mut left = roll * total;
    weighted
        .iter()
        .filter(|w| w.1 > 0.0)
        .find(|w| {
            left -= w.1;
            left < 0.0
        })
        .map(|w| w.0)
}

/// The rack, and its lay, for a pavement `sidewalk_m` wide in `style`'s country in calendar
/// `year`, by `roll` (0 to 1); none where no design leaves room to walk.
pub fn rack_in(year: YearCe, style: Style, sidewalk_m: f64, roll: f64) -> Option<(Rack, Lay)> {
    if year < RACKS_FROM_CE {
        return None;
    }
    let from = |start: YearCe, share: f64| if year >= start { share } else { 0.0 };
    let american = style.north_american();
    let ring = if american { 0.3 } else { 0.0 };
    let wave = if american { 0.25 } else { 0.08 };
    // Once the bent tubes came, few of the wheel-bending slots were still being put in where they
    // did not have the kerb to themselves.
    let slots = match year {
        y if y < STAPLES_FROM_CE => 1.0,
        _ if american => 0.1,
        _ => 0.3,
    };
    let options = [
        ((Rack::WheelSlots, Lay::Across), slots * 0.6),
        ((Rack::WheelSlots, Lay::Slanted), slots * 0.4),
        ((Rack::Staples, Lay::Across), from(STAPLES_FROM_CE, 0.25)),
        ((Rack::Staples, Lay::Along), from(STAPLES_FROM_CE, 0.35)),
        ((Rack::PostAndRing, Lay::Along), from(RINGS_FROM_CE, ring)),
        ((Rack::Wave, Lay::Across), from(STAPLES_FROM_CE, wave)),
    ]
    .map(|((rack, lay), share)| {
        let share = if lay.fits(sidewalk_m) { share } else { 0.0 };
        ((rack, lay), share)
    });
    pick(&options, roll)
}

/// How likely each spot tried along a kerb ([`TRY_EVERY_M`]) has a rack: more where people cycle
/// more, on the main streets (`main`), and as racks spread.
pub fn rack_chance(cycling: Cycling, main: bool, year: YearCe) -> f64 {
    let base = match cycling {
        Cycling::Little => 0.015,
        Cycling::Some => 0.12,
        Cycling::Much => 0.3,
    };
    let spread = match year {
        y if y < RACKS_FROM_CE => 0.0,
        y if y < YearCe(1920.0) => 0.4,
        y if y < YearCe(2000.0) => 0.7,
        _ => 1.0,
    };
    base * spread * if main { 1.0 } else { 0.6 }
}

/// How far apart (m) the spots tried for a rack lie along a kerb.
pub const TRY_EVERY_M: f64 = 14.0;

/// How likely a rack's place has a bicycle in it.
pub fn filled(cycling: Cycling) -> f64 {
    match cycling {
        Cycling::Little => 0.4,
        Cycling::Some => 0.6,
        Cycling::Much => 0.85,
    }
}

/// The bicycle in a rack's place in calendar `year`, by `roll` (0 to 1). One with a box needs
/// `room` for its length.
pub fn bike_in(year: YearCe, cycling: Cycling, room: bool, roll: f64) -> Bike {
    let from = |start: YearCe, share: f64| if year >= start { share } else { 0.0 };
    // Everyday cycling is done on upright bicycles; where few cycle, more of them do it for sport.
    let sport = if cycling == Cycling::Much { 0.12 } else { 0.4 };
    let cargo = if room && cycling >= Cycling::Some {
        0.15
    } else {
        0.0
    };
    pick(
        &[
            (Bike::Roadster, 0.5),
            (Bike::StepThrough, 0.35),
            (Bike::Racer, from(RACERS_FROM_CE, sport)),
            (Bike::Mountain, from(MOUNTAIN_BIKES_FROM_CE, sport)),
            (Bike::Cargo, from(CARGO_BIKES_FROM_CE, cargo)),
        ],
        roll,
    )
    .unwrap_or(Bike::Roadster)
}

impl Style {
    /// Whether it hangs its signals or paints its crossings as North America does.
    fn north_american(self) -> bool {
        self.mounting() == Mounting::MastArms || self.paints_two_lines()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::city::street_detail::country_style;
    use std::collections::HashSet;

    fn racks(name: &str, country: &str, year: f64, sidewalk_m: f64) -> HashSet<(Rack, Lay)> {
        let year = YearCe(year);
        let style = country_style(name, country, year);
        (0..200)
            .filter_map(|i| rack_in(year, style, sidewalk_m, f64::from(i) / 200.0))
            .collect()
    }

    fn designs(racks: &HashSet<(Rack, Lay)>) -> HashSet<Rack> {
        racks.iter().map(|r| r.0).collect()
    }

    #[test]
    fn each_design_keeps_to_its_years_and_places() {
        assert!(racks("London", "United Kingdom", 1857.0, 3.5).is_empty());
        for year in [1900.0, 1929.0, 1974.0] {
            let old = designs(&racks("London", "United Kingdom", year, 3.5));
            assert_eq!(old, [Rack::WheelSlots].into(), "{year}");
        }
        let london = designs(&racks("London", "United Kingdom", 2026.0, 3.5));
        assert_eq!(
            london,
            [Rack::WheelSlots, Rack::Staples, Rack::Wave].into(),
            "Toronto's rings are North American"
        );
        let toronto = designs(&racks("Toronto", "Canada", 2026.0, 3.5));
        assert_eq!(toronto.len(), 4);
    }

    #[test]
    fn a_narrow_pavement_takes_only_racks_that_leave_room_to_walk() {
        let lays = |w| -> HashSet<Lay> {
            racks("Toronto", "Canada", 2026.0, w)
                .into_iter()
                .map(|r| r.1)
                .collect()
        };
        assert_eq!(lays(3.5).len(), 3);
        assert_eq!(lays(3.0), [Lay::Along, Lay::Slanted].into());
        assert_eq!(lays(2.2), [Lay::Along].into());
        assert!(lays(2.0).is_empty());
        // The old slots have no lay for a side street's pavement.
        assert!(racks("London", "United Kingdom", 1929.0, 2.2).is_empty());
    }

    #[test]
    fn bicycles_come_in_the_forms_of_their_day() {
        let forms = |year, cycling, room| -> HashSet<Bike> {
            (0..200)
                .map(|i| bike_in(YearCe(year), cycling, room, f64::from(i) / 200.0))
                .collect()
        };
        let old = [Bike::Roadster, Bike::StepThrough];
        assert_eq!(forms(1929.0, Cycling::Much, true), old.into());
        assert_eq!(forms(1974.0, Cycling::Some, true).len(), 3);
        assert_eq!(forms(1991.0, Cycling::Some, true).len(), 4);
        assert_eq!(forms(2026.0, Cycling::Much, true).len(), 5);
        assert!(!forms(2026.0, Cycling::Much, false).contains(&Bike::Cargo));
    }

    #[test]
    fn a_citys_country_says_how_much_it_cycles() {
        let at = |country, year| cycling_in(country, YearCe(year));
        assert_eq!(at("Netherlands", 1929.0), Cycling::Much);
        assert_eq!(at("United Kingdom", 1950.0), Cycling::Much);
        assert_eq!(at("United Kingdom", 2026.0), Cycling::Some);
        assert_eq!(at("United States of America", 1950.0), Cycling::Little);
        assert_eq!(at("United States of America", 1974.0), Cycling::Some);
        assert_eq!(at("Nigeria", 2026.0), Cycling::Little);
        // The style carries the level, and a present-day street takes it from its city.
        for (name, country) in [("Copenhagen", "Denmark"), ("Paris", "France")] {
            let year = YearCe(2026.0);
            let city = country_style(name, country, year);
            assert_eq!(city.cycling(), cycling_in(country, year));
            assert_eq!(
                Style::default().with_lanes_of(city).cycling(),
                city.cycling()
            );
        }
        // Every country named is one the cities' table names.
        let known: HashSet<_> = crate::settlement::recorded::shipped_cities()
            .iter()
            .map(|c| c.country.as_str())
            .collect();
        let named = MUCH.iter().map(|c| c.0).chain(SOME.iter().map(|c| c.0));
        for country in named {
            assert!(known.contains(country), "{country}");
        }
    }

    #[test]
    fn racks_are_commonest_where_people_cycle_most() {
        let year = YearCe(2026.0);
        let [little, some, much] =
            [Cycling::Little, Cycling::Some, Cycling::Much].map(|c| rack_chance(c, true, year));
        assert!(little < some && some < much && much < 0.5);
        assert!(rack_chance(Cycling::Much, false, year) < much);
        assert_eq!(rack_chance(Cycling::Much, true, YearCe(1857.0)), 0.0);
    }

    /// Few rode before the 1920s but where many do, and nobody before the 1890s.
    #[test]
    fn people_ride_from_when_they_did() {
        let years = |cycling| [1857.0, 1900.0, 1929.0, 2026.0].map(|y| ridden(YearCe(y), cycling));
        assert_eq!(years(Cycling::Little), [false, false, true, true]);
        assert_eq!(years(Cycling::Some), [false, true, true, true]);
    }
}
