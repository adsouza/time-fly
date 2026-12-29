//! Beijing's underground stations and its lines, whose trains and halls are as New York's: the
//! same table and the same code. `data/railways/beijing_subway.json`, baked by
//! `tools/bakers/bake_beijing_subway.py` from Wikidata's lines and years, OpenStreetMap's tracks
//! and streets, and a font's letters.
//!
//! Each line has stations of its own where two meet, as most of them do. The stations in the open
//! are not there yet, so a train goes on past them to the next one under the ground.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::Station;

/// How many squares a letter of the signs is wide and high.
pub const LETTER: usize = 24;

/// A line of today.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Line {
    /// What its trains' route is called here: `BJ` and what is on its signs.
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
    letters: HashMap<char, String>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let table = include_str!("../../../../../data/railways/beijing_subway.json");
    serde_json::from_str(table).expect("Beijing's subway")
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

/// A Chinese letter's squares from the top row, the leftmost the highest of [`LETTER`] bits.
pub fn letter(c: char) -> Option<&'static [u32; LETTER]> {
    LETTERS.get(&c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::CalendarYear;
    use crate::transport::subway::Division;

    #[test]
    fn the_lines_have_their_stations_in_order() {
        let stations = stations();
        for line in lines() {
            assert!(line.stops.len() >= 3, "{}", line.route);
            for stop in &line.stops {
                let s = stations
                    .iter()
                    .find(|s| s.stop == *stop)
                    .expect("a station");
                assert_eq!(s.routes, std::slice::from_ref(&line.route));
                assert_eq!(s.division, Division::Beijing);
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
    fn two_lines_were_open_in_1991() {
        let open = |year| {
            let open = move |s: &Station| s.is_open(CalendarYear(year));
            let mut routes: Vec<_> = stations()
                .into_iter()
                .filter(open)
                .flat_map(|s| s.routes)
                .collect();
            routes.sort();
            routes
        };
        let (then, now) = (open(1991), open(2026));
        assert_eq!(then.iter().filter(|r| *r == "BJ2").count(), 18);
        assert!(then.iter().all(|r| r == "BJ1" || r == "BJ2"));
        assert!(now.len() > 400);
        assert!(open(1960).is_empty());
    }

    #[test]
    fn every_letter_of_every_name_has_a_shape() {
        for s in stations() {
            let name = s.zh.as_deref().expect("a Chinese name");
            for c in name.chars().filter(|c| !c.is_ascii()) {
                let inked = letter(c).map_or(0, |rows| rows.iter().map(|r| r.count_ones()).sum());
                assert!((20..500).contains(&inked), "{c} in {name}");
            }
        }
    }
}
