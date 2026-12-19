//! Lands a settler state holds, named as Siberia's are: close up the
//! occupation takes the state's slot; from high up the peoples' lands lead,
//! with the peoples' own words. Scope, dates and sources in
//! data/culture/political/README.md.

mod australia;
mod canada;
mod us;

use super::territories::{Area, date};
use crate::deep_time::YearCe;

struct Status {
    /// The occupying power, in the slot of the state's own name.
    occupier: String,
    /// The survey's names for the settler state, which the occupier replaces.
    states: &'static [&'static str],
    /// The peoples' lands where no local community names them.
    lands: &'static str,
    /// The peoples' own words for the land's status, if any.
    words: &'static str,
}

/// A settler state the survey names by its colonies, provinces and states.
struct Settler {
    /// The survey's names that place a point in the state, with or without
    /// "Colony of ".
    names: &'static [&'static str],
    /// Names that place it elsewhere, such as a neighbour's.
    foreign: &'static [&'static str],
    /// The survey's names for the state itself, which the occupier replaces.
    states: &'static [&'static str],
    /// Who holds the land, by a name in the line; the first match wins.
    occupiers: &'static [(&'static str, &'static str)],
    /// The occupier where no name says.
    occupier: &'static str,
    /// When the occupation began at a point, with the peoples' words and lands.
    start: fn(f64, f64) -> Start,
    /// The peoples' lands where neither a community nor the row names them.
    lands: &'static str,
    /// Where the state names itself rather than an occupation.
    own: Option<Own>,
}

/// A state that took some land by force and the rest by treaty: its own
/// name stands where it took the land without war or armed removal.
struct Own {
    /// The occupier's word for the state, as in `occupiers`.
    who: &'static str,
    /// The state's own name, in the occupier's slot.
    name: &'static str,
    /// Whether the state took the land at a point by force.
    taken: fn(f64, f64) -> bool,
}

/// An area of the frontier: west, south, east, north in degrees; the year
/// the occupation began; the peoples' words for its status; and the peoples'
/// lands where no community names them. Empty strings fall back to the state's.
type Hold = ([f64; 4], YearCe, &'static str, &'static str);

/// A Hold's year, words and lands.
type Start = (YearCe, &'static str, &'static str);

/// Names of empires above the state, which the occupier also replaces.
const EMPIRES: &[&str] = &[
    "British Empire",
    "English Empire",
    "French Colonial Empire",
    "Spanish Empire",
];

/// The Acts of Union made England's colonies British.
const UNION: YearCe = date(1707, 5, 1);

/// The survey's colonies keep their own names, without the prefix.
const COLONY: &str = "Colony of ";

const NEW_ZEALAND: &[&str] = &["New Zealand", "Dominion of New Zealand"];

/// The Dominion of New Zealand (survey record start).
const DOMINION: YearCe = date(1907, 9, 26);

fn aotearoa(area: Option<Area>, year: YearCe) -> Option<Status> {
    use Area::*;
    let (start, lands) = match area? {
        // The Crown's proclamation of sovereignty over both main islands.
        Aotearoa | Northland | Waikato => (date(1840, 5, 21), "Aotearoa"),
        // Rēkohu was declared part of the colony in 1842.
        Rekohu => (YearCe(1842.), "Rēkohu"),
        _ => return None,
    };
    let occupier = if year < DOMINION {
        "British"
    } else {
        "New Zealand"
    };
    (year >= start).then(|| Status {
        occupier: format!("{occupier} occupation"),
        states: NEW_ZEALAND,
        lands,
        words: "Te Tiriti o Waitangi",
    })
}

fn name(label: &str) -> &str {
    label.strip_prefix(COLONY).unwrap_or(label)
}

/// The line names one of the state's parts and nothing foreign.
fn names_part_of(settler: &Settler, labels: &[String]) -> bool {
    let names = || {
        labels
            .iter()
            .flat_map(|label| [label.as_str(), name(label)])
    };
    names().any(|n| settler.names.contains(&n)) && !names().any(|n| settler.foreign.contains(&n))
}

/// The first box holding the point.
fn find(frontier: &'static [Hold], lon: f64, lat: f64) -> Option<&'static Hold> {
    let inside = |([w, s, e, n], ..): &&Hold| (*w..=*e).contains(&lon) && (*s..=*n).contains(&lat);
    frontier.iter().find(inside)
}

/// The first box holding the point, or the last row, which covers the rest.
fn boxed(frontier: &'static [Hold], lon: f64, lat: f64) -> Start {
    let &(_, from, words, lands) =
        find(frontier, lon, lat).unwrap_or(&frontier[frontier.len() - 1]);
    (from, words, lands)
}

fn or<'a>(value: &'a str, default: &'a str) -> &'a str {
    if value.is_empty() { default } else { value }
}

fn settled(
    settler: &Settler,
    labels: &[String],
    (lon, lat, year): (f64, f64, YearCe),
) -> Option<Status> {
    let (from, words, lands) = (settler.start)(lon, lat);
    let who = settler
        .occupiers
        .iter()
        .find(|(n, _)| labels.iter().any(|label| name(label) == *n))
        .map_or(settler.occupier, |(_, who)| who);
    // England's colonies before the Acts of Union.
    let who = if who == "British" && year < UNION {
        "English"
    } else {
        who
    };
    let held = if year < from { "claim" } else { "occupation" };
    let occupier = match &settler.own {
        Some(own) if who == own.who && year >= from && !(own.taken)(lon, lat) => {
            own.name.to_owned()
        }
        _ => format!("{who} {held}"),
    };
    names_part_of(settler, labels).then(|| Status {
        occupier,
        states: settler.states,
        lands: or(lands, settler.lands),
        words,
    })
}

fn status(area: Option<Area>, labels: &[String], place: (f64, f64, YearCe)) -> Option<Status> {
    aotearoa(area, place.2)
        .or_else(|| settled(&australia::AUSTRALIA, labels, place))
        .or_else(|| us::status(labels, place))
        .or_else(|| settled(&canada::CANADA, labels, place))
}

/// A line that already says who holds the land, such as a claim or an invasion.
pub(super) fn says_who_holds(labels: &[String]) -> bool {
    labels.iter().any(|label| {
        ["occupation", "claim", "invasion", "overlordship"]
            .iter()
            .any(|word| label.ends_with(word))
    })
}

/// Name the occupation in a political line, or from high up the peoples' lands.
pub(super) fn with_status(
    labels: Vec<String>,
    area: Option<Area>,
    (lon, lat, year): (f64, f64, YearCe),
    local: bool,
    english: bool,
) -> Vec<String> {
    let status = (english && !labels.is_empty())
        .then(|| status(area, &labels, (lon, lat, year)))
        .flatten();
    let Some(status) = status else {
        return labels;
    };
    if !local {
        let lands = super::homelands::land(lon, lat, year).unwrap_or(status.lands);
        let words = (!status.words.is_empty()).then_some(status.words);
        return [lands]
            .into_iter()
            .chain(words)
            .map(str::to_owned)
            .collect();
    }
    if says_who_holds(&labels) {
        return labels;
    }
    let replaced = |label: &String| {
        status.states.contains(&label.as_str()) || EMPIRES.contains(&label.as_str())
    };
    let mut labels: Vec<String> = labels
        .iter()
        .map(|label| name(label).to_owned())
        .filter(|label| !replaced(label))
        .collect();
    labels.push(status.occupier);
    labels
}
