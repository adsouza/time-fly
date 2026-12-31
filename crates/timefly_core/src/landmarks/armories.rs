//! The castle-like armories of the older cities of the United States (owner request 2026-12-29:
//! "make a custom model for an armory and then use that for all of them that are currently just
//! generic buildings"), from a cited table (`data/landmarks/armories.json`).
//!
//! The states built them for their militias between the railway strikes of 1877 and the First World
//! War, with battlements, towers and a drill hall. One model draws them all
//! ([`Params::Armory`]); the table gives each its own size, masonry, roof and towers.
//!
//! Like the generic stadiums ([`super::stadiums`]) they are not named landmarks: rank 0, group
//! [`GROUP`], no caption. Each keeps the mapped building off its ground and stands for its own years.
//! One on the ground of a named landmark is left to the landmark.

use super::params::Params;
use super::params::armory::{
    Armory, ArmoryMasonry, ArmoryTower, DrillHallRoof, GateGable, TowerPlan,
};
use super::stadiums::shares_site;
use super::table::{self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Stage, State};
use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The landmark group they draw in.
pub const GROUP: &str = "armories";
/// The feather band (m) round an armory's pad: they stand close to the street.
const SHOULDER_M: f64 = 3.0;

/// One armory of the table.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    /// Its own name and its city, for the table's readers (never captioned).
    pub name: String,
    pub city: String,
    /// `[lat, lon]` of the footprint's middle.
    pub anchor: [f64; 2],
    /// The way its front looks, degrees clockwise from north.
    pub faces_deg: f64,
    /// From the front to the back, and along the front (m).
    pub size_m: [f64; 2],
    #[serde(with = "crate::deep_time::chronology_year")]
    pub built: CalendarYear,
    /// The year it was pulled down.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub gone: Option<CalendarYear>,
    pub masonry: ArmoryMasonry,
    pub roof: DrillHallRoof,
    /// How deep the head house is (m).
    pub head_m: f32,
    /// How much of the front's width the drill hall takes; 0 where only the head house stands.
    #[serde(default = "whole")]
    pub hall: f32,
    /// The floors of the head house.
    pub floors: u8,
    /// What rises over the gate, if anything but battlements does.
    #[serde(default)]
    pub gable: Option<GateGable>,
    /// Whether the head house lies under a hipped roof, without battlements.
    #[serde(default)]
    pub hip: bool,
    /// Whether a second, equal head house closes the drill hall's far end.
    #[serde(default)]
    pub twin: bool,
    /// Where the gate stands along the front, from -1 at the left end to 1 at the right.
    #[serde(default)]
    pub gate: f32,
    /// Its towers; none, where it has none or where no source describes them.
    #[serde(default)]
    pub towers: Vec<ArmoryTower>,
    pub kind: Kind,
    pub sources: Vec<String>,
}

fn whole() -> f32 {
    1.0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    armories: Vec<Row>,
}

/// Why the table was refused: the row, where it is one row's fault, and what is wrong with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused(pub String, pub String);

/// What is wrong with a row, if anything is.
fn fault(r: &Row) -> Option<&'static str> {
    let [depth, wide] = r.size_m;
    let share = |v: f32| (-1.0..=1.0).contains(&v);
    let tower = |t: &ArmoryTower| {
        let square = t.plan == TowerPlan::Square;
        share(t.at[0])
            && (0.0..=1.0).contains(&t.at[1])
            && (0.8..=9.0).contains(&t.half_m)
            && (6.0..=75.0).contains(&t.height_m)
            // Only a round turret hangs from a wall, and only a square tower has corners.
            && if square { t.from_m == 0.0 } else { !t.turrets }
            && (t.from_m == 0.0 || (3.0..t.height_m - 3.0).contains(&t.from_m))
    };
    let heads = if r.twin { 2.0 } else { 1.0 };
    let id_ok = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    let checks = [
        (
            !r.id.is_empty() && r.id.bytes().all(id_ok),
            "id must be lowercase letters, digits and hyphens",
        ),
        (
            r.anchor[0].abs() <= 90.0 && r.anchor[1].abs() <= 180.0,
            "anchor out of range",
        ),
        (
            (0.0..360.0).contains(&r.faces_deg),
            "faces_deg must be a bearing",
        ),
        (
            (10.0..=200.0).contains(&depth) && (10.0..=200.0).contains(&wide),
            "size_m out of range",
        ),
        (
            (6.0..=depth / heads).contains(&f64::from(r.head_m)) && (0.0..=1.0).contains(&r.hall),
            "the head house and the hall must fit the footprint",
        ),
        ((1..=6).contains(&r.floors), "floors out of range"),
        (share(r.gate), "the gate must stand on the front"),
        (r.towers.iter().all(tower), "a tower out of range"),
        (
            r.built <= CalendarYear::PRESENT && r.gone.is_none_or(|end| end > r.built),
            "gone must follow built",
        ),
        (r.sources.iter().any(|s| !s.trim().is_empty()), "no source"),
    ];
    checks.iter().find(|(ok, _)| !ok).map(|(_, why)| *why)
}

/// Parses and checks a table of armories.
pub fn parse(text: &str) -> Result<Vec<Row>, Refused> {
    let file: File =
        serde_json::from_str(text).map_err(|e| Refused(String::new(), e.to_string()))?;
    if file.version != 1 {
        return Err(Refused(String::new(), "unknown version".into()));
    }
    let mut ids = HashSet::new();
    for r in &file.armories {
        let why = fault(r).or_else(|| (!ids.insert(r.id.as_str())).then_some("duplicate id"));
        if let Some(why) = why {
            return Err(Refused(r.id.clone(), why.into()));
        }
    }
    Ok(file.armories)
}

/// The landmark entry a row draws as.
pub fn entry(r: &Row) -> Entry {
    let stage = |from: CalendarYear, state: State, caption: &str| Stage {
        from,
        state,
        params: Params::Armory(Armory {
            size_m: r.size_m.map(|v| v as f32),
            masonry: r.masonry,
            roof: r.roof,
            head_m: r.head_m,
            hall: r.hall,
            floors: r.floors,
            gable: r.gable,
            hip: r.hip,
            twin: r.twin,
            gate: r.gate,
            towers: r.towers.clone(),
        }),
        spots_m: None,
        caption: caption.into(),
        top_m: None,
        steam_m: Vec::new(),
        sources: r.sources.clone(),
    };
    let mut stages = vec![stage(r.built, State::Built, "armory")];
    stages.extend(r.gone.map(|y| stage(y, State::Destroyed, "gone")));
    Entry {
        id: format!("armory-{}", r.id),
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.name.clone(),
        category: "armory".into(),
        anchor: r.anchor,
        yaw_deg: r.faces_deg,
        footprint: Footprint {
            rect: r.size_m,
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
            paved: true,
            inland_until: None,
            halls_m: 0.0,
            cut_m: 0.0,
        },
        tier: 2,
        kind: r.kind,
        stages,
        part_of: None,
        precinct: None,
        ruins: None,
        relief: None,
    }
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    include_str!("../../../../data/landmarks/armories.json")
}

/// Whether a named landmark stands on an armory's ground.
fn covered(e: &Entry) -> bool {
    let apart = |n: &Entry| e.reach_m() + n.reach_m();
    table::shipped()
        .entries
        .iter()
        .any(|n| super::stadiums::closer_than(e.anchor, n.anchor, apart(n)) && shares_site(e, n))
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let rows = parse(shipped_text()).expect("the shipped table of armories validates");
    table::Table {
        version: 1,
        entries: rows.iter().map(entry).filter(|e| !covered(e)).collect(),
    }
});

/// The shipped armories as landmark entries, less those a named landmark stands for.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

#[cfg(test)]
#[path = "armories_tests.rs"]
mod tests;
