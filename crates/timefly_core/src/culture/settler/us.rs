//! The United States and the colonies before it. A cession in Royce's survey
//! only dates when the occupation reached an area; where no ratified treaty
//! took the land it was never ceded.

use std::sync::LazyLock;

use super::super::territories::date;
use super::{Hold, Settler, Start, Status, boxed, find, settled};

const NEVER: &str = "never ceded";

/// Where no ratified cession took the land: when the colonists held it. The
/// colonies' own lands are held from the survey's first line naming them.
const HELD: &[Hold] = &[
    // Hawaiʻi: annexation by joint resolution, against the 1897 petitions.
    (
        [-161.0, 18.5, -154.5, 22.5],
        date(1898, 8, 12),
        "",
        "Hawaiʻi",
    ),
    // Alaska: the Alaska Native Claims Settlement Act.
    (
        [-180.0, 51.0, -129.0, 72.0],
        date(1971, 12, 18),
        "",
        "Alaska Native lands",
    ),
    (
        [172.0, 51.0, 180.0, 54.0],
        date(1971, 12, 18),
        "",
        "Alaska Native lands",
    ),
    // Guåhan: taken from Spain in 1898.
    ([144.5, 13.2, 145.1, 13.7], date(1898, 6, 21), "", "Guåhan"),
    // The Northern Marianas: the US invasion of Saipan.
    (
        [145.0, 14.0, 146.1, 20.6],
        date(1944, 7, 9),
        "",
        "CHamoru and Refaluwasch lands",
    ),
    // American Sāmoa: the deed of cession of Tutuila.
    (
        [-171.2, -14.6, -168.0, -11.0],
        date(1900, 4, 17),
        "",
        "Sāmoa",
    ),
    // The Virgin Islands: bought from Denmark.
    (
        [-65.2, 17.6, -64.5, 18.5],
        date(1917, 3, 31),
        "",
        "Virgin Islands",
    ),
    // California: the Monterey landing. The Senate never ratified the
    // eighteen treaties of 1851–52.
    ([-124.5, 32.5, -114.0, 42.0], date(1846, 7, 7), NEVER, ""),
    // Texas: annexation. The Republic and the state made no lasting cession.
    ([-106.7, 25.8, -93.5, 36.6], date(1845, 12, 29), NEVER, ""),
    // Southern Florida: the Seminole lands the Moultrie Creek and later
    // treaties left out, from Spain's handover.
    ([-82.5, 24.4, -79.9, 28.0], date(1821, 7, 17), NEVER, ""),
    // New Orleans and the lower Mississippi: the French founding.
    ([-91.5, 28.9, -89.0, 30.6], date(1718, 5, 7), "", ""),
    // The colonies: from the survey's first line naming them.
    ([-180.0, -90.0, 180.0, 90.0], f64::NEG_INFINITY, "", ""),
];

/// Towns the colonists held before the cession around them was signed.
const EARLY: &[Hold] = &[
    // The Black Hills, taken by the Act of 28 February 1877 (US v. Sioux
    // Nation, 1980).
    (
        [-104.1, 43.4, -103.0, 44.7],
        date(1877, 2, 28),
        "taken 1877",
        "",
    ),
    // Santa Fe and the Rio Grande pueblos: Kearny's entry.
    ([-107.2, 34.8, -105.7, 36.2], date(1846, 8, 18), "", ""),
    // Tucson: the US garrison after the Gadsden Purchase.
    ([-111.3, 31.3, -110.5, 32.6], date(1856, 11, 14), "", ""),
];

/// Royce's cessions on a quarter-degree grid: the earliest ratified cession
/// in each cell, or none.
struct Cessions {
    west: f64,
    south: f64,
    step: f64,
    cols: usize,
    rows: Vec<Vec<u32>>,
}

#[derive(serde::Deserialize)]
struct Grid {
    west: f64,
    south: f64,
    step: f64,
    cols: usize,
    rows: Vec<String>,
}

/// One run-length row: "date" or "datexN" per run.
fn row(runs: &str) -> Vec<u32> {
    runs.split(' ')
        .flat_map(|run| {
            let (value, count) = run.split_once('x').unwrap_or((run, "1"));
            let value: u32 = value.parse().expect("cession date");
            std::iter::repeat_n(value, count.parse().expect("cession run"))
        })
        .collect()
}

static CESSIONS: LazyLock<Cessions> = LazyLock::new(|| {
    let grid: Grid = serde_json::from_str(include_str!(
        "../../../../../data/culture/political/us-cessions.json"
    ))
    .expect("cession grid");
    Cessions {
        west: grid.west,
        south: grid.south,
        step: grid.step,
        cols: grid.cols,
        rows: grid.rows.iter().map(|runs| row(runs)).collect(),
    }
});

impl Cessions {
    fn cell(&self, col: i64, row: i64) -> Option<u32> {
        let cells = self.rows.get(usize::try_from(row).ok()?)?;
        let value = *cells.get(usize::try_from(col).ok()?)?;
        (value > 0).then_some(value)
    }

    /// The cession at a point, or at the earliest of its neighbours where
    /// the point's own cell is water.
    fn at(&self, lon: f64, lat: f64) -> Option<f64> {
        let col = ((lon - self.west) / self.step).floor() as i64;
        let row = ((lat - self.south) / self.step).floor() as i64;
        let near = || (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (col + dx, row + dy)));
        debug_assert!(self.rows.iter().all(|cells| cells.len() == self.cols));
        self.cell(col, row)
            .or_else(|| near().filter_map(|(c, r)| self.cell(c, r)).min())
            .map(|yyyymmdd| {
                let part = |div: u32, modulo: u32| (yyyymmdd / div % modulo) as u16;
                date(
                    part(10_000, 10_000),
                    usize::from(part(100, 100)),
                    part(1, 100),
                )
            })
    }
}

fn start(lon: f64, lat: f64) -> Start {
    let Some(ceded) = CESSIONS.at(lon, lat) else {
        return boxed(HELD, lon, lat);
    };
    find(EARLY, lon, lat).map_or((ceded, "", ""), |&(_, from, words, lands)| {
        (ceded.min(from), words, lands)
    })
}

/// On the UN list of non-self-governing territories since its first year.
const LISTED: &[&str] = &["Guam", "American Samoa", "United States Virgin Islands"];

const UN_LIST: f64 = date(1946, 12, 14);

/// Puerto Rico keeps the survey's wording.
const PUERTO_RICO: [f64; 4] = [-68.0, 17.8, -65.2, 18.6];

/// The occupation in a US line, or none for Puerto Rico.
pub(super) fn status(labels: &[String], (lon, lat, year): (f64, f64, f64)) -> Option<Status> {
    let [w, s, e, n] = PUERTO_RICO;
    let puerto_rico = (w..=e).contains(&lon) && (s..=n).contains(&lat);
    (!puerto_rico)
        .then(|| settled(&US, labels, (lon, lat, year)))
        .flatten()
        .map(|status| listed(status, labels, year))
}

/// The territories the UN lists are named so from 1946.
fn listed(status: Status, labels: &[String], year: f64) -> Status {
    let on_list = labels.iter().any(|label| LISTED.contains(&label.as_str()));
    if on_list && year >= UN_LIST {
        Status {
            occupier: "US non-self-governing territory".to_owned(),
            ..status
        }
    } else {
        status
    }
}

const US: Settler = Settler {
    names: &[
        "United States",
        "US annexation",
        "French Louisiana",
        "Upper Louisiana",
        "Illinois Country",
        // The colonies, as the survey names them.
        "New Netherland",
        "New Sweden",
        "Province of Virginia",
        "Colony of Virginia",
        "Province of Maryland",
        "Maryland Palatinate",
        "Plymouth Colony",
        "Massachusetts Bay Colony",
        "Massachusetts Colony",
        "Province of Massachusetts Bay",
        "Dominion of New England",
        "Province of Maine",
        "New Hampshire Colony",
        "Colony of Connecticut",
        "Rhode Island",
        "Province of New York",
        "Colony of New York",
        "East Jersey Colony",
        "West Jersey Colony",
        "New Jersey Colony",
        "Colony of Pennsylvania",
        "Lower Counties on the Delaware",
        "Province of Carolana",
        "Province of Carolina",
        "Province of North Carolina",
        "Colony of North Carolina",
        "Province of South Carolina",
        "Colony of South Carolina",
        "Province of Georgia",
        "Colony of Georgia",
        "Transylvania Colony",
    ],
    foreign: &[
        "United States (disputed)",
        // The joint occupation with Britain keeps its own line.
        "Oregon Country",
        "Spanish Empire",
        "Viceroyalty of New Spain",
        "Captaincy General of Cuba",
        "Mexico",
        "Mexican Empire",
        "Republic of Texas",
    ],
    states: &["United States", "US annexation"],
    occupiers: &[
        ("United States", "US"),
        ("US annexation", "US"),
        ("New Sweden", "Swedish"),
        ("New Netherland", "Dutch"),
        ("French Louisiana", "French"),
        ("Upper Louisiana", "French"),
        ("Illinois Country", "French"),
    ],
    occupier: "British",
    start,
    lands: "Native nations’ lands",
};
