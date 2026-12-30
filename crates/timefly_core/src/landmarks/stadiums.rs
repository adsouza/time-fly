//! Generic stadiums (owner request 2026-12-09: "add a stadium model to the city kit & add
//! stadiums to major cities that had/have them"): the Roman amphitheatres and circuses of the
//! empire's towns and the large stadiums of the modern cities, from a cited table
//! (`data/landmarks/stadiums.json`), each drawn from its own plan at its real site
//! between the years it stood.
//!
//! They are not named landmarks: they don't caption and carry no rank. Each becomes a landmark
//! [`Entry`] (rank 0, group `stadiums`) so that it reaches a region, reserves its ground from
//! houses, plants and fields, grades its pad and draws its tiers exactly as a landmark does.
//! A stadium that a named landmark already stands on or beside (the Colosseum,
//! for example) is left to the landmark ([`covered_by`]), so that ground never holds both.

use super::params::Params;
use super::params::modern::{Stadium, StadiumState};
use super::table::{
    self, Entry, Footprint, Ground, GroundKind, Kind, Precinct, PrecinctGround, Stage, State,
};
use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::sync::LazyLock;

/// The rank every generic stadium carries: below the catalog's ranked entries.
pub use table::GENERIC_RANK;
/// The landmark group they draw in.
pub const GROUP: &str = "stadiums";
/// The feather band (m) round a stadium's pad.
pub const SHOULDER_M: f64 = 20.0;
/// A modern stadium's forecourt, concourse and car parks, which no house, field or tree takes:
/// its footprint grown by this share each way.
pub const FORECOURT_SCALE: f64 = 1.35;
/// A generic stadium gives way to a named landmark whose footprint comes within this (m) of its
/// own: the same ground, or the next plot to it.
pub const LANDMARK_CLEARANCE_M: f64 = 150.0;

/// A stadium's era style: which generic model draws it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// An oval of stone seating round a sand arena, arcaded outside (the Roman amphitheatre,
    /// 1st century BCE to 4th century CE).
    Amphitheatre,
    /// A long sand track round a central barrier (spina), seats down both sides and round one
    /// rounded end, the starting gates across the other (the Roman circus).
    Circus,
    /// An open bowl of concrete terraces round a pitch and running track, floodlight towers
    /// at its corners (the 20th-century stadium).
    Bowl,
    /// Steep stands close round the pitch under a ring roof open over it (stadiums since about
    /// 1990).
    Canopy,
    /// A fixed or retractable roof over the whole (the domed stadiums since the Astrodome).
    Dome,
}

impl Style {
    /// Its name in the table and in the stage's params.
    pub fn name(self) -> &'static str {
        match self {
            Style::Amphitheatre => "amphitheatre",
            Style::Circus => "circus",
            Style::Bowl => "bowl",
            Style::Canopy => "canopy",
            Style::Dome => "dome",
        }
    }

    /// Whether it is an ancient style, which falls to ruin rather than being pulled down.
    pub fn ancient(self) -> bool {
        matches!(self, Style::Amphitheatre | Style::Circus)
    }
}

/// One row of the table.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    pub city: String,
    /// Its own name, for the table's readers (never captioned).
    pub name: String,
    pub style: Style,
    /// `[lat, lon]` of the footprint's centre.
    pub anchor: [f64; 2],
    /// The footprint's length axis, degrees clockwise from north.
    pub yaw_deg: f64,
    /// A ballpark's bearing from home plate to centre field, degrees clockwise from north, where
    /// it is known: the length axis else.
    #[serde(default)]
    pub centre_field_deg: Option<f64>,
    /// `[length, width]` (m) of the outer wall.
    pub rect: [f64; 2],
    /// The year it opened (written negative BCE, no year zero).
    #[serde(with = "crate::deep_time::chronology_year")]
    pub built: CalendarYear,
    /// The year a later stand, facade or roof replaces the original design.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub refit: Option<CalendarYear>,
    /// An ancient stadium's last games, after which it stands in ruin.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub disused: Option<CalendarYear>,
    /// The year it was pulled down, quarried away or built over.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub gone: Option<CalendarYear>,
    /// Its seats, where recorded.
    #[serde(default)]
    pub capacity: Option<u32>,
    pub kind: Kind,
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    stadiums: Vec<Row>,
}

/// Why the table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum StadiumsError {
    Malformed(String),
    Row(String, &'static str),
}

/// Parses and checks a stadium table.
pub fn parse(text: &str) -> Result<Vec<Row>, StadiumsError> {
    let file: File =
        serde_json::from_str(text).map_err(|e| StadiumsError::Malformed(e.to_string()))?;
    let mut ids = std::collections::HashSet::new();
    for r in &file.stadiums {
        let bad = |why| Err(StadiumsError::Row(r.id.clone(), why));
        if r.id.is_empty()
            || !r
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return bad("id must be lowercase letters, digits and hyphens");
        }
        if !ids.insert(r.id.as_str()) {
            return bad("duplicate id");
        }
        let [lat, lon] = r.anchor;
        if !(lat.abs() <= 90.0 && lon.abs() <= 180.0) {
            return bad("anchor out of range");
        }
        if r.centre_field_deg
            .is_some_and(|b| !(0.0..360.0).contains(&b))
        {
            return bad("centre_field_deg must be a bearing");
        }
        let [l, w] = r.rect;
        if !(l.is_finite() && w.is_finite() && l >= w && w >= 20.0 && l <= 700.0) {
            return bad("rect must be [length, width] with 20 <= width <= length <= 700 m");
        }
        let year_ok = |y: CalendarYear| (table::OLDEST_YEAR..=CalendarYear::PRESENT).contains(&y);
        if !year_ok(r.built) {
            return bad("built out of range");
        }
        if let Some(y) = r.refit
            && (r.style.ancient()
                || !year_ok(y)
                || y <= r.built
                || r.gone.is_some_and(|end| y >= end))
        {
            return bad("refit must be within a modern stadium's lifetime");
        }
        let mut last = r.built;
        for y in [r.disused, r.gone].into_iter().flatten() {
            if !year_ok(y) || y <= last {
                return bad("disused and gone must follow built, in order");
            }
            last = y;
        }
        if r.disused.is_some() && !r.style.ancient() {
            return bad("only an ancient stadium falls to ruin");
        }
        if r.sources.iter().all(|s| s.trim().is_empty()) {
            return bad("no source");
        }
    }
    Ok(file.stadiums)
}

/// The landmark entry a row draws as: built, then (ancient) in ruin, then gone (a `destroyed`
/// stage, which [`super::for_region`] leaves out for generic stadiums).
pub fn entry(r: &Row) -> Entry {
    let params = |state: StadiumState| Stadium {
        venue: r.id.clone(),
        style: r.style,
        state,
        length_m: r.rect[0] as f32,
        width_m: r.rect[1] as f32,
        seed: seed_of(&r.id),
        capacity: r.capacity,
        original: false,
        height_m: None,
        outline_power: None,
        field_turn_deg: r.centre_field_deg.map(|b| (b - r.yaw_deg) as f32),
    };
    let stage = |from: CalendarYear, state: State, label: StadiumState, caption: &str| Stage {
        from,
        state,
        params: Params::Stadium(params(label)),
        spots_m: None,
        caption: caption.into(),
        top_m: None,
        steam_m: Vec::new(),
        sources: r.sources.clone(),
    };
    let mut stages = vec![stage(
        r.built,
        State::Built,
        StadiumState::Standing,
        "in use",
    )];
    if let Some(y) = r.refit {
        if let Params::Stadium(p) = &mut stages[0].params {
            p.original = true;
        }
        stages.push(stage(y, State::Built, StadiumState::Standing, "remodelled"));
    }
    if let Some(y) = r.disused {
        stages.push(stage(y, State::Ruined, StadiumState::Ruined, "in ruin"));
    }
    if let Some(y) = r.gone {
        stages.push(stage(y, State::Destroyed, StadiumState::Gone, "gone"));
    }
    let precinct = (!r.style.ancient()).then(|| Precinct {
        anchor: r.anchor,
        rect: r.rect.map(|s| s * FORECOURT_SCALE),
        yaw_deg: r.yaw_deg,
        sources: r.sources.clone(),
        ground: PrecinctGround::Open,
    });
    Entry {
        id: format!("stadium-{}", r.id),
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.name.clone(),
        category: "stadium".into(),
        anchor: r.anchor,
        yaw_deg: r.yaw_deg,
        footprint: Footprint {
            rect: r.rect,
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
        kind: r.kind,
        stages,
        part_of: None,
        precinct,
        ruins: None,
        relief: None,
    }
}

/// A stable seed from a row's id (FNV-1a), for the model's ruin.
pub(crate) fn seed_of(id: &str) -> u32 {
    id.bytes().fold(0x811C_9DC5u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

// Dense city sites may share a precinct with a stadium, or succeed it
// decades later. Test the actual rectangles in the stadium's local frame
// once the bounding circles have narrowed the search to close neighbours.
pub(super) fn shares_site(e: &Entry, n: &Entry) -> bool {
    use bevy_math::DVec2;
    if let (Some(last), Some(first)) = (e.stages.last(), n.stages.first())
        && last.state == State::Destroyed
        && last.from <= first.from
    {
        return false;
    }
    let [lat, lon] = e.anchor;
    let delta = DVec2::new(
        n.anchor[0] - lat,
        ((n.anchor[1] - lon + 180.).rem_euclid(360.) - 180.) * lat.to_radians().cos(),
    ) * 111_195.;
    let rect = |entry: &Entry, centre| {
        (
            centre,
            DVec2::from_angle(entry.yaw_deg.to_radians()),
            DVec2::from_array(entry.footprint.rect) * 0.5,
        )
    };
    super::rects_overlap(rect(e, DVec2::ZERO), rect(n, delta))
}

/// Whether a named landmark takes a stadium's ground. Site-specific
/// architecture can stand next door inside the usual clearance band.
pub fn covered_by(e: &Entry, named: &table::Table) -> bool {
    let reach = |x: &Entry| 0.5 * x.footprint.rect[0].hypot(x.footprint.rect[1]);
    let own = reach(e);
    named.entries.iter().any(|n| {
        // No circle round a rectangle is wider than its two sides together. Few pairs of a
        // world-wide table get past this, and a browser has no fast `hypot` for the rest.
        let [l, w] = n.footprint.rect;
        let at_most = own + 0.5 * (l.abs() + w.abs()) + LANDMARK_CLEARANCE_M;
        if !within_north(e.anchor, n.anchor, at_most) {
            return false;
        }
        // The city plan spans both axes of Brasilia. Its actual streets and ministries
        // leave the sports complex clear, despite the overlap of the bounding circles.
        if n.id == "brasilia" && e.id == "stadium-estadio-nacional-de-brasilia" {
            return false;
        }
        let near = own + reach(n) + LANDMARK_CLEARANCE_M;
        closer_than(e.anchor, n.anchor, near)
            && (n.stages.first().is_none_or(|s| s.model() != "world_site") || shares_site(e, n))
    })
}

/// Whether two `[lat, lon]` points are less than `near_m` apart. Most pairs of a world-wide table
/// are told apart by their latitudes, which spares the great circle.
pub(super) fn closer_than(a: [f64; 2], b: [f64; 2], near_m: f64) -> bool {
    within_north(a, b, near_m) && distance_m(a, b) < near_m
}

/// Whether two `[lat, lon]` points may be less than `near_m` apart, by their latitudes alone.
pub(super) fn within_north(a: [f64; 2], b: [f64; 2], near_m: f64) -> bool {
    let north_m = (a[0] - b[0]).abs().to_radians() * crate::geo::EARTH_RADIUS_KM * 1_000.0;
    // A metre covers the rounding.
    north_m < near_m + 1.0
}

/// The great-circle distance (m) between two `[lat, lon]` points.
pub(super) fn distance_m(a: [f64; 2], b: [f64; 2]) -> f64 {
    use crate::geo::{EARTH_RADIUS_KM, latlon_to_geo};
    let cos = latlon_to_geo(a[0], a[1])
        .0
        .dot(latlon_to_geo(b[0], b[1]).0)
        .clamp(-1.0, 1.0);
    cos.acos() * EARTH_RADIUS_KM * 1_000.0
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("landmarks/stadiums.json")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let rows = parse(shipped_text()).expect("the shipped stadium table validates");
    table::Table {
        version: 1,
        entries: rows
            .iter()
            .map(entry)
            .filter(|e| !covered_by(e, table::shipped()))
            .collect(),
    }
});

/// The shipped generic stadiums as landmark entries, less those a named landmark covers.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is a generic stadium.
pub fn is_generic(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

/// A stadium stage's style (for tests and tools).
pub fn style_of(stage: &Stage) -> Option<Style> {
    match &stage.params {
        Params::Stadium(p) => Some(p.style),
        _ => None,
    }
}

#[cfg(test)]
#[path = "stadiums_tests.rs"]
mod tests;
