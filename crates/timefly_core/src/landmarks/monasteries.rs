//! Medieval monasteries: the Cistercian abbeys and the Franciscan friaries of 90 regions of Europe
//! between 1000 and 1600 (Boranbay & Guerriero 2019, `data/landmarks/monasteries/`).
//!
//! The authors' two tables ship whole and unaltered, as their licence (CC BY-NC-ND 4.0) asks. What
//! the game knows better is kept apart in `places.json`, by the row's number, and joined here when
//! the tables load: a better position for a house, never a changed table.
//!
//! - **The Cistercians** settled in remote valleys, so each abbey becomes a landmark [`Entry`] of its
//!   own ([`shipped`]: rank 0, group `monasteries`), as the generic stadiums do
//!   ([`super::stadiums`]): it reserves its ground, grades its pad and draws as a landmark does, but
//!   neither captions nor counts as a sight. It stands for as long as the table has it active. In
//!   Britain and Ireland, where the houses were unroofed at the Dissolution and left, it then stands
//!   as a ruin; elsewhere most were sold for their stone, so it is gone.
//! - **The Franciscans** settled in the towns: [`friaries`] lists their houses for
//!   [`crate::settlement::friaries`], which builds them into the towns' own plans.
//!
//! A house on the ground of a named landmark is left to the landmark ([`covered`]).

use super::params::Params;
use super::params::monuments::{Masonry, Monastery, MonasteryState};
use super::table::{self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Stage, State};
use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

/// The landmark group the abbeys draw in.
pub const GROUP: &str = "monasteries";
/// An abbey's inner precinct (m), east to west and north to south: the church (which faces east),
/// the cloister and its ranges, the gatehouse, the barn and the wall round them.
pub const PRECINCT_M: [f64; 2] = [150.0, 130.0];
/// The feather band (m) round an abbey's pad.
const SHOULDER_M: f64 = 25.0;
/// An abbey gives way to a named landmark whose footprint comes within this (m) of its own.
const LANDMARK_CLEARANCE_M: f64 = 150.0;
/// The authors write this year for a house still active when they compiled the tables.
const STILL_ACTIVE: CalendarYear = CalendarYear(2011);
/// The abbeys' coordinates are cut off, not rounded, to a hundredth of a degree, so the houses lie
/// half that farther from the equator and the Greenwich meridian on average.
const CUT_OFF_DEG: f64 = 0.005;
const SOURCE: &str = "Boranbay & Guerriero 2019, doi:10.1016/j.dib.2019.104731 (CC BY-NC-ND 4.0)";

/// One row of the authors' tables.
#[derive(Clone, Debug, PartialEq)]
pub struct House {
    /// Its number among the table's houses, from 0.
    pub row: usize,
    pub name: String,
    /// The present-day town or village it is in or near.
    pub town: String,
    /// `[lat, lon]` as published.
    pub at: [f64; 2],
    /// In lower case.
    pub country: String,
    /// Its administrative and its historical region.
    pub regions: [String; 2],
    pub from: CalendarYear,
    /// The year it closed; none, still active.
    pub until: Option<CalendarYear>,
}

/// The fields of a line of CSV: separated by commas, except inside double quotes. (No field of
/// these tables holds a quotation mark or a line break.)
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            _ => out.last_mut().expect("a field").push(c),
        }
    }
    out
}

/// The houses of one of the authors' tables. Its first line names the columns, and notes on them
/// follow the houses: every line without a position and a founding year is one of those.
pub fn parse(text: &str) -> Vec<House> {
    let house = |line: &str| {
        let f = fields(line);
        // A few longitudes have a byte-order mark stuck to them.
        let number = |i: usize| -> Option<f64> {
            let cell = f.get(i)?.trim().trim_matches('\u{feff}').trim();
            cell.parse().ok()
        };
        let year = |i: usize| CalendarYear::from_chronology(number(i)? as i32);
        Some(House {
            row: 0,
            name: f[0].trim().into(),
            town: f[3].trim().into(),
            at: [number(1)?, number(2)?],
            country: f[4].trim().to_lowercase(),
            regions: [5, 6].map(|i| f[i].trim().into()),
            from: year(7)?,
            until: year(8).filter(|y| *y < STILL_ACTIVE),
        })
    };
    let houses = text.lines().filter_map(house).enumerate();
    houses.map(|(row, h)| House { row, ..h }).collect()
}

/// Our own positions, `[row, lat, lon]` each.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Places {
    /// Each abbey's dry and gentle ground.
    abbeys: Vec<(usize, f64, f64)>,
    /// The towns of the friaries.
    towns: Vec<(usize, f64, f64)>,
}

static PLACES: LazyLock<Places> = LazyLock::new(|| {
    serde_json::from_str(crate::packed::packed_text!(
        "landmarks/monasteries/places.json"
    ))
    .expect("the monasteries' places")
});

fn by_row(places: &[(usize, f64, f64)]) -> HashMap<usize, [f64; 2]> {
    places.iter().map(|&(i, a, b)| (i, [a, b])).collect()
}

/// A row's published position, taken to the middle of the hundredth of a degree it was cut to.
fn uncut([lat, lon]: [f64; 2]) -> [f64; 2] {
    [lat, lon].map(|v| v + CUT_OFF_DEG.copysign(v))
}

/// The Franciscan friaries, each at its town.
pub fn friaries() -> Vec<House> {
    let towns = by_row(&PLACES.towns);
    let mut houses = parse(crate::packed::packed_text!(
        "landmarks/monasteries/franciscans.csv"
    ));
    for h in &mut houses {
        h.at = towns.get(&h.row).copied().unwrap_or(h.at);
    }
    houses
}

/// Whether a house stood in Britain or Ireland.
fn in_the_isles(h: &House) -> bool {
    matches!(h.country.as_str(), "uk" | "united kingdom" | "ireland")
}

/// What an abbey is built of: brick on the stoneless northern plain (Chorin, Doberan, Ter Doest), pale
/// stone under clay tiles in the south, grey stone under slate elsewhere.
fn masonry(h: &House, [lat, lon]: [f64; 2]) -> Masonry {
    if lat > 51.0 && lon > 3.0 && !in_the_isles(h) && (lat > 52.3 || lon < 6.5) {
        Masonry::Brick
    } else if lat < 46.5 {
        Masonry::Pale
    } else {
        Masonry::Grey
    }
}

/// The landmark entry of an abbey standing at `at`.
fn entry(h: &House, at: [f64; 2]) -> Entry {
    let seed = (h.row as u32 + 1).wrapping_mul(0x9E37_79B1);
    let stage = |from: CalendarYear, state: State, shown: MonasteryState, caption: &str| Stage {
        from,
        state,
        params: Params::Monastery(Monastery {
            state: shown,
            masonry: masonry(h, at),
            // The English built their churches' east ends square, and so did one in two elsewhere.
            apse: !in_the_isles(h) && seed >> 30 & 1 == 0,
            // The cloister lies on the sunny side, but for the odd house whose water ran north.
            cloister_north: seed >> 27 & 7 == 0,
            seed,
        }),
        spots_m: None,
        caption: caption.into(),
        top_m: None,
        steam_m: Vec::new(),
        sources: vec![SOURCE.into()],
    };
    let mut stages = vec![stage(
        h.from,
        State::Built,
        MonasteryState::Standing,
        "Cistercian abbey",
    )];
    stages.extend(h.until.map(|y| {
        if in_the_isles(h) {
            stage(y, State::Ruined, MonasteryState::Ruined, "in ruin")
        } else {
            stage(y, State::Destroyed, MonasteryState::Gone, "gone")
        }
    }));
    Entry {
        id: format!("cistercians-{}", h.row),
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: h.name.clone(),
        category: "abbey".into(),
        anchor: at,
        // The church faces east, give or take the few degrees of the old builders.
        yaw_deg: 84.0 + f64::from(seed >> 20 & 15) * 0.8,
        footprint: Footprint {
            rect: PRECINCT_M,
            clear_m: None,
            spots_m: None,
            by_outline: false,
        },
        ground: Ground {
            kind: GroundKind::Pad,
            shoulder_m: SHOULDER_M,
            height_m: None,
            walled: false,
            lawn: false,
            paved: false,
            inland_until: None,
            halls_m: 0.0,
            cut_m: 0.0,
        },
        tier: 2,
        kind: Kind::Schematic,
        stages,
        part_of: None,
        precinct: None,
        ruins: None,
        relief: None,
    }
}

/// Whether a named landmark stands on an abbey's ground, or on the next plot to it.
fn covered(e: &Entry, named: &table::Table) -> bool {
    use super::stadiums::{closer_than, within_north};

    let own = e.reach_m();
    named.entries.iter().any(|n| {
        // As in `stadiums::covered_by`: the sides bound the reach without a square root.
        let [l, w] = n.footprint.rect;
        let at_most = own + 0.5 * (l.abs() + w.abs()) + n.ground.shoulder_m + LANDMARK_CLEARANCE_M;
        within_north(e.anchor, n.anchor, at_most)
            && closer_than(e.anchor, n.anchor, own + n.reach_m() + LANDMARK_CLEARANCE_M)
    })
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let places = by_row(&PLACES.abbeys);
    let houses = parse(crate::packed::packed_text!(
        "landmarks/monasteries/cistercians.csv"
    ));
    table::Table {
        version: 1,
        entries: houses
            .iter()
            .filter(|h| h.until.is_none_or(|end| end > h.from))
            // Savigny is listed twice: from its founding, and from when it joined the order.
            .filter(|h| {
                let mut before = houses[..h.row].iter();
                !before.any(|b| b.name == h.name && b.at == h.at)
            })
            .map(|h| {
                entry(
                    h,
                    places.get(&h.row).copied().unwrap_or_else(|| uncut(h.at)),
                )
            })
            .filter(|e| !covered(e, table::shipped()))
            .collect(),
    }
});

/// The shipped abbeys as landmark entries, less those a named landmark stands for.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

#[cfg(test)]
#[path = "monasteries_tests.rs"]
mod tests;
