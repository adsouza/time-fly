//! Worldwide offshore and standalone onshore oil & gas rigs (`data/landmarks/oil_rigs/`).
//!
//! Generic uncaptioned entries ([`GENERIC_RANK`], group `oil_rigs`), following the same pattern as
//! [`super::lighthouses`] and [`super::stadiums`]. Bespoke named oil landmarks in
//! `data/landmarks/landmarks.json` take precedence via [`covered_by`].

use super::params::Params;
use super::params::modern::{OilRig, OilRigStyle};
use super::stadiums::{covered_by, seed_of};
use super::table::{self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Stage, State};
use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

/// The landmark group oil rigs draw in.
pub const GROUP: &str = "oil_rigs";

/// One rig row in `data/landmarks/oil_rigs/rigs.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub style: OilRigStyle,
    /// `[lat, lon]`.
    pub anchor: [f64; 2],
    /// Installation year.
    pub built: i32,
    /// Removal/decommissioning year, if removed.
    #[serde(default)]
    pub gone: Option<i32>,
    /// Water depth (m) for offshore rigs.
    #[serde(default)]
    pub water_m: Option<f32>,
    /// Size tier: 1 (small wellhead/caisson), 2 (medium platform), 3 (major complex).
    #[serde(default = "default_size")]
    pub size: u8,
    /// Whether the rig carries a lit gas flare.
    #[serde(default)]
    pub flare: bool,
}

fn default_size() -> u8 {
    2
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    licence: String,
    sources: Vec<String>,
    rigs: Vec<Row>,
}

/// Optional shore-side offsets (`[east_m, north_m]`) for nearshore rigs.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub version: u32,
    pub licence: String,
    pub sources: Vec<String>,
    pub moved: BTreeMap<String, [f64; 2]>,
}

/// Why an oil rigs table was rejected.
#[derive(Clone, Debug, PartialEq)]
pub enum OilRigsError {
    Malformed(String),
    Row(String, &'static str),
}

/// Parses and validates an oil rigs table.
pub fn parse(text: &str) -> Result<(Vec<Row>, Vec<String>), OilRigsError> {
    let file: File =
        serde_json::from_str(text).map_err(|e| OilRigsError::Malformed(e.to_string()))?;
    if file.licence.trim().is_empty() || file.sources.iter().all(|s| s.trim().is_empty()) {
        return Err(OilRigsError::Malformed("no licence or source".into()));
    }
    let mut ids = HashSet::new();
    for r in &file.rigs {
        let fresh = ids.insert(r.id.as_str());
        check(r, fresh).map_err(|why| OilRigsError::Row(r.id.clone(), why))?;
    }
    Ok((file.rigs, file.sources))
}

fn check(r: &Row, fresh: bool) -> Result<(), &'static str> {
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if r.id.is_empty() || !r.id.bytes().all(plain) {
        return Err("id must be lowercase letters, digits and hyphens");
    }
    if !fresh {
        return Err("duplicate id");
    }
    let [lat, lon] = r.anchor;
    if !(lat.is_finite() && lon.is_finite() && lat.abs() <= 85.0 && lon.abs() <= 180.0) {
        return Err("anchor out of range");
    }
    if !(1850..=CalendarYear::PRESENT.get()).contains(&r.built) {
        return Err("built year out of range");
    }
    if let Some(gone) = r.gone
        && (gone <= r.built || gone > CalendarYear::PRESENT.get() + 1)
    {
        return Err("gone year must follow built");
    }
    if !(1..=3).contains(&r.size) {
        return Err("size must be 1..=3");
    }
    if r.water_m.is_some_and(|w| !w.is_finite() || w < 0.0) {
        return Err("water_m must be finite and non-negative");
    }
    Ok(())
}

/// Footprint `[length, width]` (m) for a style and size tier.
pub fn footprint_m(style: OilRigStyle, size: u8) -> [f64; 2] {
    match (style, size) {
        (OilRigStyle::WoodenDerrick, _) => [18.0, 18.0],
        (OilRigStyle::Pumpjack, _) => [22.0, 16.0],
        (OilRigStyle::LandRig, _) => [44.0, 32.0],
        (OilRigStyle::OffshorePier, _) => [80.0, 24.0],
        (OilRigStyle::OffshoreJacket, 1) => [28.0, 28.0],
        (OilRigStyle::OffshoreJacket, 2) => [48.0, 48.0],
        (OilRigStyle::OffshoreJacket, _) => [72.0, 72.0],
        (OilRigStyle::OffshoreGravityBase, 1) => [75.0, 75.0],
        (OilRigStyle::OffshoreGravityBase, 2) => [92.0, 92.0],
        (OilRigStyle::OffshoreGravityBase, _) => [110.0, 110.0],
        (OilRigStyle::OffshoreFloating, 1) => [85.0, 85.0],
        (OilRigStyle::OffshoreFloating, 2) => [100.0, 100.0],
        (OilRigStyle::OffshoreFloating, _) => [115.0, 115.0],
    }
}

/// Converts a row into a generic landmark [`Entry`].
pub fn entry(r: &Row, sources: &[String]) -> Entry {
    let params = OilRig {
        style: r.style,
        size: r.size,
        water_m: r.water_m,
        flare: r.flare,
        seed: seed_of(&r.id),
    };
    let mut stages = vec![Stage {
        from: CalendarYear(r.built),
        state: State::Built,
        params: Params::OilRig(params.clone()),
        spots_m: None,
        caption: "oil rig".into(),
        top_m: None,
        steam_m: Vec::new(),
        sources: sources.to_vec(),
    }];
    if let Some(gone) = r.gone {
        stages.push(Stage {
            from: CalendarYear(gone),
            state: State::Gone,
            params: Params::OilRig(params),
            spots_m: None,
            caption: "removed".into(),
            top_m: None,
            steam_m: Vec::new(),
            sources: sources.to_vec(),
        });
    }
    let ground = if r.style.offshore() {
        Ground {
            kind: GroundKind::Fixed,
            shoulder_m: 0.0,
            height_m: Some(0.0),
            walled: false,
            lawn: false,
            paved: false,
            inland_until: None,
            halls_m: 0.0,
            cut_m: 0.0,
        }
    } else {
        Ground {
            kind: GroundKind::Pad,
            shoulder_m: 8.0,
            height_m: None,
            walled: false,
            lawn: false,
            paved: false,
            inland_until: None,
            halls_m: 0.0,
            cut_m: 0.0,
        }
    };
    Entry {
        id: format!("oil-rig-{}", r.id),
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.name.clone(),
        category: "engineering".into(),
        anchor: r.anchor,
        yaw_deg: f64::from(seed_of(&r.id) % 360),
        footprint: Footprint {
            rect: footprint_m(r.style, r.size),
            clear_m: None,
            spots_m: None,
            by_outline: false,
        },
        ground,
        tier: 2,
        kind: Kind::Schematic,
        stages,
        part_of: None,
        precinct: None,
        ruins: None,
        relief: None,
    }
}

/// The shipped rigs table text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("landmarks/oil_rigs/rigs.json")
}

/// The shipped shore-side move offsets.
pub fn shipped_moves() -> Moves {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/oil_rigs/moved.json"
    ))
    .expect("the moved oil rigs parse")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let (rows, sources) = parse(shipped_text()).expect("the shipped oil rigs validate");
    let moved = shipped_moves().moved;
    let uncovered = |e: &Entry| !covered_by(e, table::shipped());
    table::Table {
        version: 1,
        entries: rows
            .iter()
            .map(|r| (r, entry(r, &sources)))
            .filter(|(_, e)| uncovered(e))
            .map(|(r, e)| Entry {
                anchor: moved
                    .get(&r.id)
                    .map_or(r.anchor, |&m| super::lighthouses::offset(r.anchor, m)),
                ..e
            })
            .filter(uncovered)
            .collect(),
    }
});

/// The shipped oil rigs as landmark entries, less those covered by named landmarks.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is a generic oil rig.
pub fn is_generic(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

#[cfg(test)]
#[path = "oil_rigs_tests.rs"]
mod tests;
