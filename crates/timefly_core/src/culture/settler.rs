//! Lands a settler state holds, named as Siberia's are: close up the
//! occupation takes the state's slot; from high up the peoples' lands lead,
//! with the peoples' own words. Scope, dates and sources in
//! data/culture/political/README.md.

use super::territories::{Area, date};

struct Status {
    /// The occupying power, in the slot of the state's own name.
    occupier: &'static str,
    /// The survey's names for the settler state, which the occupier replaces.
    states: &'static [&'static str],
    /// The peoples' lands where no local community names them.
    lands: &'static str,
    /// The peoples' own words for the land's status.
    words: &'static str,
}

const NEW_ZEALAND: &[&str] = &[
    "Colony of New Zealand",
    "Dominion of New Zealand",
    "New Zealand",
];

/// The Dominion of New Zealand (survey record start).
const DOMINION: f64 = date(1907, 9, 26);

fn status(area: Option<Area>, year: f64) -> Option<Status> {
    use Area::*;
    let (start, lands) = match area? {
        // The Crown's proclamation of sovereignty over both main islands.
        Aotearoa | Northland | Waikato => (date(1840, 5, 21), "Aotearoa"),
        // Rēkohu was declared part of the colony in 1842.
        Rekohu => (1842., "Rēkohu"),
        _ => return None,
    };
    (year >= start).then_some(Status {
        occupier: if year < DOMINION {
            "British occupation"
        } else {
            "New Zealand occupation"
        },
        states: NEW_ZEALAND,
        lands,
        words: "Te Tiriti o Waitangi",
    })
}

/// A line that already says who holds the land, such as a claim or an invasion.
fn says_who_holds(labels: &[String]) -> bool {
    labels.iter().any(|label| {
        ["occupation", "claim", "invasion"]
            .iter()
            .any(|word| label.ends_with(word))
    })
}

/// Name the occupation in a political line, or from high up the peoples' lands.
pub(super) fn with_status(
    mut labels: Vec<String>,
    area: Option<Area>,
    (lon, lat, year): (f64, f64, f64),
    local: bool,
    english: bool,
) -> Vec<String> {
    let Some(status) = status(area, year).filter(|_| english && !labels.is_empty()) else {
        return labels;
    };
    if !local {
        let lands = super::homelands::land(lon, lat, year).unwrap_or(status.lands);
        return vec![lands.to_owned(), status.words.to_owned()];
    }
    if !says_who_holds(&labels) {
        labels.retain(|label| !status.states.contains(&label.as_str()));
        labels.push(status.occupier.to_owned());
    }
    labels
}
