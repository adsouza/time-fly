//! The United States and the colonies before it. A cession in Royce's survey
//! only dates when the US reached an area; where no ratified treaty took the
//! land it was never ceded. The US is named an occupation only where it took
//! the land by war or armed removal; elsewhere the line keeps its own name.

use crate::deep_time::YearCe;
use std::sync::LazyLock;

use super::super::territories::date;
use super::{Hold, Own, Settler, Start, Status, boxed, find, settled};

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
    ([-180.0, -90.0, 180.0, 90.0], YearCe::NEG_INFINITY, "", ""),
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

/// Where the US took land with no cession, by force: the Hawaiian kingdom's
/// overthrow, the islands seized in war, the conquest of California and
/// Texas, and the Seminole wars. HELD's rows for the same places.
const TAKEN: &[[f64; 4]] = &[
    [-161.0, 18.5, -154.5, 22.5],
    [144.5, 13.2, 145.1, 13.7],
    [145.0, 14.0, 146.1, 20.6],
    [-124.5, 32.5, -114.0, 42.0],
    [-106.7, 25.8, -93.5, 36.6],
    [-82.5, 24.4, -79.9, 28.0],
];

/// Taken by force whatever the cession says: the Black Hills and the Rio
/// Grande pueblos Kearny's army entered. EARLY's rows for the same places.
const SEIZED: &[[f64; 4]] = &[[-104.1, 43.4, -103.0, 44.7], [-107.2, 34.8, -105.7, 36.2]];

/// How the grid tags a cession: 0 a negotiated treaty, 1 a treaty or act
/// after a war, 2 armed removal.
const HOW: u32 = 100_000_000;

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
    /// The cell's cession: YYYYMMDD plus HOW times how the US took it.
    fn cell(&self, col: i64, row: i64) -> Option<u32> {
        let cells = self.rows.get(usize::try_from(row).ok()?)?;
        let value = *cells.get(usize::try_from(col).ok()?)?;
        (value > 0).then_some(value)
    }

    /// The cession at a point, or the earliest of its neighbours' where the
    /// point's own cell is water: when, and whether it was taken by force.
    fn at(&self, lon: f64, lat: f64) -> Option<(YearCe, bool)> {
        let col = ((lon - self.west) / self.step).floor() as i64;
        let row = ((lat - self.south) / self.step).floor() as i64;
        let near = || (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (col + dx, row + dy)));
        debug_assert!(self.rows.iter().all(|cells| cells.len() == self.cols));
        self.cell(col, row)
            .or_else(|| {
                near()
                    .filter_map(|(c, r)| self.cell(c, r))
                    .min_by_key(|value| value % HOW)
            })
            .map(|value| {
                let yyyymmdd = value % HOW;
                let part = |div: u32, modulo: u32| (yyyymmdd / div % modulo) as u16;
                let when = date(
                    part(10_000, 10_000),
                    usize::from(part(100, 100)),
                    part(1, 100),
                );
                (when, value >= HOW)
            })
    }
}

fn start(lon: f64, lat: f64) -> Start {
    let Some((ceded, _)) = CESSIONS.at(lon, lat) else {
        return boxed(HELD, lon, lat);
    };
    find(EARLY, lon, lat).map_or((ceded, "", ""), |&(_, from, words, lands)| {
        (ceded.min(from), words, lands)
    })
}

fn in_box([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    (w..=e).contains(&lon) && (s..=n).contains(&lat)
}

/// The US took the land here by war or armed removal (Tony, 2026-12-16).
fn taken(lon: f64, lat: f64) -> bool {
    let inside = |areas: &[[f64; 4]]| areas.iter().any(|&area| in_box(area, lon, lat));
    let by_cession = CESSIONS
        .at(lon, lat)
        .map_or_else(|| inside(TAKEN), |(_, forced)| forced);
    by_cession || inside(SEIZED)
}

/// On the UN list of non-self-governing territories since its first year.
const LISTED: &[&str] = &["Guam", "American Samoa"];

const UN_LIST: YearCe = date(1946, 12, 14);

/// Puerto Rico keeps the survey's wording.
const PUERTO_RICO: [f64; 4] = [-68.0, 17.8, -65.2, 18.6];

/// Lands that read as colonies (colonies.rs), not as US land: the
/// Philippines, the Virgin Islands bought from Denmark, the Panama Canal
/// Zone and Guantánamo Bay.
const COLONIES: &[[f64; 4]] = &[
    [116.0, 4.5, 127.0, 21.5],
    [-65.2, 17.6, -64.5, 18.5],
    [-80.2, 8.7, -79.3, 9.5],
    [-75.3, 19.8, -75.0, 20.05],
];

/// The occupation in a US line, or none for Puerto Rico and the lands that
/// read as colonies.
pub(super) fn status(labels: &[String], (lon, lat, year): (f64, f64, YearCe)) -> Option<Status> {
    (!in_box(PUERTO_RICO, lon, lat) && !COLONIES.iter().any(|&area| in_box(area, lon, lat)))
        .then(|| settled(&US, labels, (lon, lat, year)))
        .flatten()
        .map(|status| listed(status, labels, year))
}

/// The territories the UN lists are named so from 1946.
fn listed(status: Status, labels: &[String], year: YearCe) -> Status {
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
        "Spanish Louisiana",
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
        // Spain's other provinces; Spanish Louisiana is the state's.
        "Spanish Florida",
        "Spanish East Florida",
        "Spanish West Florida",
        "Nuevo México",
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
        // Spain held Louisiana until the 1803 handover, after the 1800
        // retrocession.
        ("Spanish Louisiana", "Spanish"),
        ("French Louisiana", "French"),
        ("Upper Louisiana", "French"),
        ("Illinois Country", "French"),
    ],
    occupier: "British",
    start,
    lands: "Native nations’ lands",
    own: Some(Own {
        who: "US",
        name: "United States",
        taken,
    }),
};
