//! Lands a settler state holds, named as Siberia's are: close up the
//! occupation takes the state's slot; from high up the peoples' lands lead,
//! with the peoples' own words. Scope, dates and sources in
//! data/culture/political/README.md.

use super::territories::{Area, date};

struct Status {
    /// The occupying power, in the slot of the state's own name.
    occupier: String,
    /// The survey's names for the settler state, which the occupier replaces.
    states: &'static [&'static str],
    /// The peoples' lands where no local community names them.
    lands: &'static str,
    /// The peoples' own words for the land's status.
    words: &'static str,
}

/// The survey's colonies keep their own names, without the prefix.
const COLONY: &str = "Colony of ";

const NEW_ZEALAND: &[&str] = &["New Zealand", "Dominion of New Zealand"];

/// The Dominion of New Zealand (survey record start).
const DOMINION: f64 = date(1907, 9, 26);

fn aotearoa(area: Option<Area>, year: f64) -> Option<Status> {
    use Area::*;
    let (start, lands) = match area? {
        // The Crown's proclamation of sovereignty over both main islands.
        Aotearoa | Northland | Waikato => (date(1840, 5, 21), "Aotearoa"),
        // Rēkohu was declared part of the colony in 1842.
        Rekohu => (1842., "Rēkohu"),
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

/// The survey's names for the Australian colonies, states and territories.
const AUSTRALIAN: &[&str] = &[
    "New South Wales",
    "Van Diemen's Land",
    "Tasmania",
    "Swan River Colony",
    "Western Australia",
    "South Australia",
    "Victoria",
    "Queensland",
    "North Australia",
    "Central Australia",
    "Northern Territory",
    "Federal Capital Territory",
    "Australian Capital Territory",
    "Australia",
];

const AUSTRALIA: &[&str] = &["Australia", "British Empire"];

/// The Commonwealth of Australia (Federation).
const FEDERATION: f64 = date(1901, 1, 1);

/// Where the colonies held the land rather than only claiming it: the first
/// lasting settlement or station in each area, first box first. Boxes are
/// west, south, east, north in degrees.
const FRONTIER: &[([f64; 4], f64)] = &[
    // lutruwita: Risdon Cove.
    ([143.5, -44.0, 149.0, -39.5], date(1803, 9, 12)),
    // Arnhem Land: the reserve's first stations after the Caledon Bay killings.
    ([132.5, -15.0, 137.5, -11.0], 1935.),
    // The Western Desert: Ernabella mission.
    ([123.0, -27.0, 133.0, -20.0], 1937.),
    // Central Australia: the Alice Springs telegraph station.
    ([129.0, -27.0, 138.0, -20.0], 1872.),
    // The Top End: Palmerston (Darwin).
    ([129.0, -17.0, 138.0, -10.5], date(1869, 2, 5)),
    // The Kimberley: Derby.
    ([121.0, -19.0, 129.0, -13.5], 1883.),
    // Cape York and the Torres Strait: Cooktown and the Palmer gold rush.
    ([138.0, -16.0, 146.0, -9.0], 1873.),
    // North Queensland: Townsville.
    ([138.0, -23.0, 154.0, -16.0], 1864.),
    // South-east Queensland: the Moreton Bay penal settlement.
    ([138.0, -29.0, 154.0, -23.0], date(1824, 9, 14)),
    // The Goldfields and the Nullarbor: Coolgardie.
    ([121.0, -35.0, 129.0, -27.0], 1892.),
    // The South-west: the Swan River Colony.
    ([113.0, -35.5, 121.0, -30.0], date(1829, 6, 18)),
    // The Pilbara and Gascoyne: the first pastoral leases.
    ([113.0, -30.0, 129.0, -19.0], 1863.),
    // South Australia: Holdfast Bay.
    ([129.0, -38.5, 141.0, -27.0], date(1836, 12, 28)),
    // Sydney, the Hawkesbury, the Hunter and the Illawarra: the first
    // settlements from Warrane (Sydney Cove).
    ([150.0, -34.8, 152.5, -32.0], date(1788, 1, 26)),
    // The Bathurst plains: Bathurst.
    ([148.5, -34.5, 150.0, -32.5], 1815.),
    // The Limestone Plains and the Monaro: the first stations.
    ([148.5, -36.5, 150.5, -34.5], 1824.),
    // Victoria and the Murray: Portland and Melbourne.
    ([140.9, -39.5, 150.0, -36.0], 1835.),
];

/// Elsewhere in New South Wales: the squatters' runs beyond the limits of
/// location, from Governor Bourke's 1836 squatting act.
const SQUATTERS: f64 = 1836.;

fn held_from(lon: f64, lat: f64) -> f64 {
    FRONTIER
        .iter()
        .find(|([w, s, e, n], _)| (*w..=*e).contains(&lon) && (*s..=*n).contains(&lat))
        .map_or(SQUATTERS, |&(_, start)| start)
}

/// Every label names an Australian colony, state or territory.
fn australian(labels: &[String]) -> bool {
    let name = |label: &String| label.strip_prefix(COLONY).unwrap_or(label).to_owned();
    labels
        .iter()
        .any(|label| AUSTRALIAN.contains(&name(label).as_str()))
        && labels
            .iter()
            .all(|label| AUSTRALIAN.contains(&name(label).as_str()) || label == "British Empire")
}

fn australia(labels: &[String], (lon, lat, year): (f64, f64, f64)) -> Option<Status> {
    let occupier = if year < FEDERATION {
        "British"
    } else {
        "Australian"
    };
    let hold = if year < held_from(lon, lat) {
        "claim"
    } else {
        "occupation"
    };
    australian(labels).then(|| Status {
        occupier: format!("{occupier} {hold}"),
        states: AUSTRALIA,
        lands: "First Nations Country",
        // The Uluru Statement from the Heart: sovereignty "has never been
        // ceded or extinguished".
        words: "never ceded",
    })
}

fn status(area: Option<Area>, labels: &[String], place: (f64, f64, f64)) -> Option<Status> {
    aotearoa(area, place.2).or_else(|| australia(labels, place))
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
    labels: Vec<String>,
    area: Option<Area>,
    (lon, lat, year): (f64, f64, f64),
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
        return vec![lands.to_owned(), status.words.to_owned()];
    }
    if says_who_holds(&labels) {
        return labels;
    }
    let mut labels: Vec<String> = labels
        .into_iter()
        .map(|label| {
            label
                .strip_prefix(COLONY)
                .map_or(label.clone(), str::to_owned)
        })
        .filter(|label| !status.states.contains(&label.as_str()))
        .collect();
    labels.push(status.occupier);
    labels
}
