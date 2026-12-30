//! The underground stations and lines of the cities besides New York, whose trains and halls are
//! as New York's: the same tables and the same code. `data/railways/*_subway.json`, baked by
//! `tools/bakers/bake_city_subways.py` from Wikidata's lines and years, OpenStreetMap's tracks
//! and streets, and for signs in Chinese a font's letters.
//!
//! Each line has stations of its own where two meet, as most of them do. The stations in the open
//! are not there yet, so a train goes on past them to the next one under the ground. A line with
//! branches is there once for each, which share the stations where both stop.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::{City, Station};

/// How many squares a letter of the signs is wide and high.
pub const LETTER: usize = 24;

/// A line of today.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Line {
    /// What its trains' route is called here: two letters for its city and what is on its signs.
    pub route: String,
    /// What is on its signs: a number, or two letters for a line that has a name.
    pub sign: String,
    #[serde(deserialize_with = "colour")]
    pub colour: u32,
    /// Its trains go round.
    #[serde(rename = "loop")]
    pub round: bool,
    /// Its stations' stops, in order.
    pub stops: Vec<String>,
}

#[derive(serde::Deserialize)]
struct Table {
    lines: Vec<Line>,
    stations: Vec<Station>,
    /// Each letter's rows from the top, in hexadecimal digits, the leftmost square highest.
    #[serde(default)]
    letters: HashMap<char, String>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let tables = [
        include_str!("../../../../../data/railways/beijing_subway.json"),
        include_str!("../../../../../data/railways/paris_subway.json"),
    ];
    let mut all = Table {
        lines: Vec::new(),
        stations: Vec::new(),
        letters: HashMap::new(),
    };
    for text in tables {
        let table: Table = serde_json::from_str(text).expect("a city's subway");
        all.lines.extend(table.lines);
        all.stations.extend(table.stations);
        all.letters.extend(table.letters);
    }
    all
});

static LETTERS: LazyLock<HashMap<char, [u32; LETTER]>> = LazyLock::new(|| {
    let row = |digits: &str, i: usize| {
        let wide = LETTER / 4;
        let row = digits.get(i * wide..(i + 1) * wide);
        row.and_then(|r| u32::from_str_radix(r, 16).ok())
            .unwrap_or(0)
    };
    let all = TABLE.letters.iter();
    all.map(|(c, digits)| (*c, std::array::from_fn(|i| row(digits, i))))
        .collect()
});

fn colour<'de, D: serde::Deserializer<'de>>(from: D) -> Result<u32, D::Error> {
    let digits: String = serde::Deserialize::deserialize(from)?;
    u32::from_str_radix(&digits, 16).map_err(serde::de::Error::custom)
}

pub(super) fn stations() -> Vec<Station> {
    TABLE.stations.clone()
}

pub fn lines() -> &'static [Line] {
    &TABLE.lines
}

/// The line whose trains' route is `route`; `None` for one of New York's.
pub fn line(route: &str) -> Option<&'static Line> {
    lines().iter().find(|l| l.route == route)
}

/// The city whose trains' route is `route`.
pub fn city_of(route: &str) -> City {
    match route.get(..2) {
        Some("BJ") => City::Beijing,
        Some("PA") => City::Paris,
        _ => City::NewYork,
    }
}

/// A Chinese letter's squares from the top row, the leftmost the highest of [`LETTER`] bits.
pub fn letter(c: char) -> Option<&'static [u32; LETTER]> {
    LETTERS.get(&c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::CalendarYear;

    fn of(city: City) -> Vec<Station> {
        let own = |s: &Station| s.division.city() == city;
        stations().into_iter().filter(own).collect()
    }

    /// The routes of the stations open in `year`, one for each line at each.
    fn open(city: City, year: i32) -> Vec<String> {
        let open = |s: &Station| s.is_open(CalendarYear(year));
        let open = of(city).into_iter().filter(open);
        open.flat_map(|s| s.routes).collect()
    }

    #[test]
    fn the_lines_have_their_stations_in_order() {
        let stations = stations();
        for line in lines() {
            assert!(line.stops.len() >= 3, "{}", line.route);
            for stop in &line.stops {
                let s = stations.iter().find(|s| s.stop == *stop);
                let s = s.expect("a station");
                assert!(s.routes.contains(&line.route), "{} {}", line.route, s.name);
                // Its other routes are the line's branches.
                let signs = s
                    .routes
                    .iter()
                    .map(|r| &super::line(r).expect("a line").sign);
                assert!(signs.into_iter().all(|sign| *sign == line.sign));
            }
        }
        for s in &stations {
            for route in &s.routes {
                assert!(line(route).expect("a line").stops.contains(&s.stop));
            }
        }
        assert_eq!(lines().iter().filter(|l| l.round).count(), 2);
    }

    #[test]
    fn trains_each_way_have_a_track_of_their_own() {
        for s in stations() {
            for hall in &s.halls {
                assert_eq!(hall.tracks.len(), 2, "{}", s.name);
                assert!(hall.tracks[1] - hall.tracks[0] > 2.8, "{}", s.name);
            }
        }
    }

    #[test]
    fn a_route_tells_its_city() {
        for s in super::super::stations() {
            let city = s.division.city();
            assert!(s.routes.iter().all(|r| city_of(r) == city), "{}", s.name);
        }
    }

    #[test]
    fn beijing_had_two_lines_in_1991() {
        let (then, now) = (open(City::Beijing, 1991), open(City::Beijing, 2026));
        assert_eq!(then.iter().filter(|r| *r == "BJ2").count(), 18);
        assert!(then.iter().all(|r| r == "BJ1" || r == "BJ2"));
        assert!(now.len() > 400);
        assert!(open(City::Beijing, 1960).is_empty());
    }

    #[test]
    fn paris_grew_from_one_line() {
        let count = |year, route: &str| {
            let open = open(City::Paris, year);
            open.iter().filter(|r| *r == route).count()
        };
        // The first line and the starts of two more, in the year of the exhibition.
        let first = open(City::Paris, 1900);
        assert!((18..=30).contains(&first.len()), "{}", first.len());
        assert!(count(1900, "PA1") == 18, "{}", count(1900, "PA1"));
        assert!(open(City::Paris, 1899).is_empty());
        assert!(count(1950, "PA14") == 0 && count(1991, "PA14") == 0);
        assert!(count(1950, "PA9") > 30, "{}", count(1950, "PA9"));
        assert_eq!(count(1950, "PA13"), 13);
        assert_eq!(count(2026, "PA14"), 21);
    }

    #[test]
    fn a_station_had_another_name_before() {
        let stations = of(City::Paris);
        let star = stations.iter().find(|s| s.name.ends_with("Étoile"));
        let star = star.expect("the station under the arch");
        let named = |year| star.sign(CalendarYear(year));
        assert_eq!(named(1950), "Étoile");
        assert_eq!(named(1974), "Charles de Gaulle - Étoile");
        let combat = stations
            .iter()
            .find(|s| s.sign(CalendarYear(1929)) == "Combat");
        assert!(combat.expect("the Colonel's").listed && !star.listed);
    }

    #[test]
    fn every_letter_of_every_chinese_name_has_a_shape() {
        for s in of(City::Beijing) {
            let name = s.zh.as_deref().expect("a Chinese name");
            for c in name.chars().filter(|c| !c.is_ascii()) {
                let inked = letter(c).map_or(0, |rows| rows.iter().map(|r| r.count_ones()).sum());
                assert!((20..500).contains(&inked), "{c} in {name}");
            }
        }
    }
}
