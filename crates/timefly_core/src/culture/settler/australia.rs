//! Australia: the colonies, then the Commonwealth from Federation.

use super::super::territories::date;
use super::{Hold, Settler, Start, boxed};
use crate::deep_time::YearCe;

/// The Uluru Statement from the Heart: sovereignty "has never been ceded or
/// extinguished".
const NEVER: &str = "never ceded";

/// Where the colonies held the land rather than only claiming it: the first
/// lasting settlement or station in each area.
const FRONTIER: &[Hold] = &[
    // lutruwita: Risdon Cove.
    ([143.5, -44.0, 149.0, -39.5], date(1803, 9, 12), NEVER, ""),
    // Arnhem Land: the reserve's first stations after the Caledon Bay killings.
    ([132.5, -15.0, 137.5, -11.0], YearCe(1935.), NEVER, ""),
    // The Western Desert: Ernabella mission.
    ([123.0, -27.0, 133.0, -20.0], YearCe(1937.), NEVER, ""),
    // Central Australia: the Alice Springs telegraph station.
    ([129.0, -27.0, 138.0, -20.0], YearCe(1872.), NEVER, ""),
    // The Top End: Palmerston (Darwin).
    ([129.0, -17.0, 138.0, -10.5], date(1869, 2, 5), NEVER, ""),
    // The Kimberley: Derby.
    ([121.0, -19.0, 129.0, -13.5], YearCe(1883.), NEVER, ""),
    // Cape York and the Torres Strait: Cooktown and the Palmer gold rush.
    ([138.0, -16.0, 146.0, -9.0], YearCe(1873.), NEVER, ""),
    // North Queensland: Townsville.
    ([138.0, -23.0, 154.0, -16.0], YearCe(1864.), NEVER, ""),
    // South-east Queensland: the Moreton Bay penal settlement.
    ([138.0, -29.0, 154.0, -23.0], date(1824, 9, 14), NEVER, ""),
    // The Goldfields and the Nullarbor: Coolgardie.
    ([121.0, -35.0, 129.0, -27.0], YearCe(1892.), NEVER, ""),
    // The South-west: the Swan River Colony.
    ([113.0, -35.5, 121.0, -30.0], date(1829, 6, 18), NEVER, ""),
    // The Pilbara and Gascoyne: the first pastoral leases.
    ([113.0, -30.0, 129.0, -19.0], YearCe(1863.), NEVER, ""),
    // South Australia: Holdfast Bay.
    ([129.0, -38.5, 141.0, -27.0], date(1836, 12, 28), NEVER, ""),
    // Sydney, the Hawkesbury, the Hunter and the Illawarra: the first
    // settlements from Warrane (Sydney Cove).
    ([150.0, -34.8, 152.5, -32.0], date(1788, 1, 26), NEVER, ""),
    // The Bathurst plains: Bathurst.
    ([148.5, -34.5, 150.0, -32.5], YearCe(1815.), NEVER, ""),
    // The Limestone Plains and the Monaro: the first stations.
    ([148.5, -36.5, 150.5, -34.5], YearCe(1824.), NEVER, ""),
    // Victoria and the Murray: Portland and Melbourne.
    ([140.9, -39.5, 150.0, -36.0], YearCe(1835.), NEVER, ""),
    // Elsewhere in New South Wales: the squatters' runs beyond the limits of
    // location, from Governor Bourke's 1836 squatting act.
    ([-180.0, -90.0, 180.0, 90.0], YearCe(1836.), NEVER, ""),
];

fn start(lon: f64, lat: f64) -> Start {
    boxed(FRONTIER, lon, lat)
}

pub(super) const AUSTRALIA: Settler = Settler {
    names: &[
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
    ],
    // Papua, which the survey shows under Queensland in the 1880s.
    foreign: &[
        "Territory of Papua",
        "Territory of Papua and New Guinea",
        "Papua New Guinea",
        "Indonesia",
    ],
    states: &["Australia"],
    // The Commonwealth of Australia from Federation, 1 January 1901.
    occupiers: &[("Australia", "Australian")],
    occupier: "British",
    start,
    lands: "First Nations Country",
    own: None,
};
