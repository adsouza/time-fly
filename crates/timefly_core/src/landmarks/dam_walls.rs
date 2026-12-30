//! Simple dam walls (M6 landmarks plan D8, Task 21: "listed dams are modelled; the others get
//! simple walls"): one wall across the river at each of the reservoir table's canyon dams
//! (`data/landmarks/dam_walls.json`, generated from Global Dam Watch and Copernicus GLO-90 by
//! `tools/bakers/bake_dam_gorges.py`), from the reservoir's fill year, drawn by the `dam` model as an
//! embankment or a concrete wall. Each stands on the floor of its gorge
//! (`data/hydrology/gorges.json`, cut by [`crate::works::gorges`]): the 1' terrain can't hold
//! the canyons these dams close, so without the gorge the wall would stand on ground drawn tens
//! to hundreds of metres above the river. Dams in open valleys get no wall yet.
//!
//! Like the generic stadiums ([`super::stadiums`]) they are not named landmarks: they don't
//! caption and carry no rank. Each becomes a landmark [`Entry`] (rank 0, group `dams`) so that it
//! reaches a region, keeps houses and plants off its footprint and draws as a landmark does. A
//! wall that a named landmark covers (the Aswan High Dam, and later Three Gorges, Kariba and Grand
//! Coulee) is left to the landmark ([`super::stadiums::covered_by`]).

use super::params::Params;
use super::params::bridges::{Dam, DamFinish, DamStyle};
use super::stadiums::covered_by;
use super::table::{self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Stage, State};
use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::sync::LazyLock;

/// The landmark group they draw in.
pub const GROUP: &str = "dams";
/// The crest's width (m): a road along an embankment, a walkway on a concrete wall.
pub const EMBANKMENT_CREST_M: f64 = 12.0;
pub const CONCRETE_CREST_M: f64 = 10.0;
/// An embankment's faces, run per rise: upstream (rip-rap) and downstream (rockfill).
pub const EMBANKMENT_SLOPES: [f64; 2] = [2.5, 2.2];
/// A concrete gravity wall's base, as a share of its height.
pub const CONCRETE_BASE_SHARE: f64 = 0.8;
/// How far (m) a wall's faces reach plumb below its riverbed: the drawn valley, smoothed from
/// the elevation data, can lie below the published foundation.
pub const FOOTING_M: f64 = 20.0;
/// The longest wall (m): longer published crests are dikes that follow the hills, which one
/// straight wall can't.
pub const MAX_LENGTH_M: f64 = 4_000.0;

/// A wall's build.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Rockfill or earth faces either side of a crest road.
    Embankment,
    /// A concrete gravity wall, plumb upstream, its spillway gates near the top.
    Concrete,
}

/// One row of the table.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The reservoir's Global Dam Watch id, as in the reservoir table.
    pub gdw_id: u32,
    pub dam: String,
    /// `[lat, lon]` of the crest's middle.
    pub anchor: [f64; 2],
    /// The crest's bearing, degrees clockwise from north; the reservoir lies on its right.
    pub yaw_deg: f64,
    pub length_m: f64,
    /// The crest's height above sea level (m).
    pub crest_m: f64,
    /// The wall's height from its riverbed to its crest (m).
    pub height_m: f64,
    pub style: Style,
    /// The year (CE) the reservoir behind it first holds water.
    pub built: CalendarYear,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    description: String,
    sources: Vec<String>,
    walls: Vec<Row>,
}

/// Why the table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum WallsError {
    Malformed(String),
    Row(u32, &'static str),
}

/// Parses and checks a wall table: its rows and its sources.
pub fn parse(text: &str) -> Result<(Vec<Row>, Vec<String>), WallsError> {
    let file: File =
        serde_json::from_str(text).map_err(|e| WallsError::Malformed(e.to_string()))?;
    if file.sources.iter().all(|s| s.trim().is_empty()) {
        return Err(WallsError::Malformed("no source".into()));
    }
    let mut ids = std::collections::HashSet::new();
    for r in &file.walls {
        let bad = |why| Err(WallsError::Row(r.gdw_id, why));
        if !ids.insert(r.gdw_id) {
            return bad("duplicate GDW id");
        }
        let [lat, lon] = r.anchor;
        if !(lat.abs() <= 90.0 && lon.abs() <= 180.0) {
            return bad("anchor out of range");
        }
        if !(r.yaw_deg.is_finite() && (0.0..360.0).contains(&r.yaw_deg)) {
            return bad("yaw must lie in [0, 360)");
        }
        if !(r.length_m.is_finite() && (20.0..=MAX_LENGTH_M).contains(&r.length_m)) {
            return bad("length must lie between 20 m and the longest wall");
        }
        if !(r.height_m.is_finite() && (3.0..=350.0).contains(&r.height_m)) {
            return bad("height must lie between 3 and 350 m");
        }
        if !(r.crest_m.is_finite() && (-30.0..=5_000.0).contains(&r.crest_m)) {
            return bad("crest out of range");
        }
        if !(CalendarYear(1800)..=CalendarYear::PRESENT).contains(&r.built) {
            return bad("built must lie in the dam era");
        }
    }
    Ok((file.walls, file.sources))
}

/// The landmark entry a row draws as: the `dam` model standing on its riverbed from the year
/// its reservoir fills.
pub fn entry(r: &Row, sources: &[String]) -> Entry {
    let half = (r.length_m / 2.0) as f32;
    let mut p = Dam {
        crest_m: vec![[-half, 0.0], [half, 0.0]],
        height_m: r.height_m as f32,
        crest_width_m: 0.0,
        footing_m: FOOTING_M as f32,
        style: DamStyle::Embankment,
        slopes: None,
        base_width_m: None,
        sluices: None,
        finish: DamFinish::Granite,
        towers_m: Vec::new(),
        halls: Vec::new(),
        gate_chainage_m: None,
    };
    let width = match r.style {
        Style::Embankment => {
            p.crest_width_m = EMBANKMENT_CREST_M as f32;
            p.slopes = Some(EMBANKMENT_SLOPES.map(|s| s as f32));
            EMBANKMENT_CREST_M + r.height_m * (EMBANKMENT_SLOPES[0] + EMBANKMENT_SLOPES[1])
        }
        Style::Concrete => {
            let base = (CONCRETE_BASE_SHARE * r.height_m).max(CONCRETE_CREST_M);
            // Spillway gates 12 m wide, one per 80 m of crest (4 to 16), their sills a fifth
            // of the height under the crest road.
            let count = (r.length_m / 80.0).round().clamp(4.0, 16.0);
            let gate = (0.12 * r.height_m).max(2.0);
            let sill = r.height_m - gate - (0.08 * r.height_m).max(1.0);
            p.style = DamStyle::Masonry;
            p.finish = DamFinish::Concrete;
            p.crest_width_m = CONCRETE_CREST_M as f32;
            p.base_width_m = Some(base as f32);
            p.sluices = Some([count, 12.0, gate, sill].map(|v| v as f32));
            base
        }
    };
    Entry {
        id: format!("dam-gdw-{}", r.gdw_id),
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.dam.clone(),
        category: "dam".into(),
        anchor: r.anchor,
        yaw_deg: r.yaw_deg,
        // Symmetric about the crest: the wider face decides.
        footprint: Footprint {
            rect: [r.length_m, 2.0 * width],
            clear_m: None,
            spots_m: None,
            by_outline: false,
        },
        ground: Ground {
            kind: GroundKind::Fixed,
            shoulder_m: 0.0,
            height_m: Some(r.crest_m - r.height_m),
            walled: false,
            lawn: false,
            paved: false,
            inland_until: None,
            halls_m: 0.0,
            cut_m: 0.0,
        },
        tier: 2,
        kind: Kind::Schematic,
        stages: vec![Stage {
            from: r.built,
            state: State::Built,
            params: Params::Dam(p),
            spots_m: None,
            caption: "built".into(),
            top_m: None,
            steam_m: Vec::new(),
            sources: sources.to_vec(),
        }],
        part_of: None,
        precinct: None,
        ruins: None,
        relief: None,
    }
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    include_str!("../../../../data/landmarks/dam_walls.json")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let (rows, sources) = parse(shipped_text()).expect("the shipped dam walls validate");
    table::Table {
        version: 1,
        entries: rows
            .iter()
            .map(|r| entry(r, &sources))
            .filter(|e| !covered_by(e, table::shipped()))
            .collect(),
    }
});

/// The shipped walls as landmark entries, less those a named landmark covers.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is a generated wall.
pub fn is_generic(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

#[cfg(test)]
#[path = "dam_walls_tests.rs"]
mod tests;
