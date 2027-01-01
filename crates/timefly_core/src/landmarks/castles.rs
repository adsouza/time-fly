//! Castles, fortresses, palaces and ruins from Castles of the World
//! (`data/landmarks/castles/castles.json`, CC0 1.0, curated upstream from Wikidata).
//!
//! Generic uncaptioned tier-2 entries ([`GENERIC_RANK`], group `castles`), as the power plants
//! ([`super::power_plants`]) and Cistercian abbeys ([`super::monasteries`]) are: each reserves its
//! pad and gives way to any named landmark whose footprint, precinct or ruins overlap it
//! ([`taken`]).
//!
//! Upstream supplies founding years only, not destruction or abandonment dates:
//! - `castle`, `fortress` and `palace` entries stand as [`State::Built`] from their founding year
//!   (or [`CalendarYear::PRESENT`] when undated, so no founding year is invented).
//! - `ruin` entries stand as [`State::Ruined`] from their documented founding year (or
//!   [`CalendarYear::PRESENT`] when undated) without fabricating a destruction date.

use super::params::Params;
use super::params::castle::{CastleFort, CastleMasonry, CastleStyle};
use super::stadiums::{seed_of, within_north};
use super::table::{self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Stage, State};
use crate::deep_time::CalendarYear;
use bevy_math::DVec2;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The landmark group Castles of the World entries draw in.
pub const GROUP: &str = "castles";
/// The feather band (m) round a castle pad.
const SHOULDER_M: f64 = 12.0;
/// Extra clearance (m) when testing overlap against curated landmarks at load time.
const TAKEN_MARGIN_M: f64 = 10.0;
/// Footprint base + rank-scaled sizes (m): `[base_l, span_l, base_w, span_w]`, mirrored in
/// `tools/bakers/bake_castles.py`.
const FOOTPRINT_BASE_M: [[f64; 4]; 4] = [
    [44.0, 18.0, 36.0, 14.0], // castle
    [52.0, 22.0, 44.0, 20.0], // fortress
    [50.0, 22.0, 38.0, 16.0], // palace
    [40.0, 16.0, 34.0, 12.0], // ruin
];
const SOURCE: &str =
    "Castles of the World v2.5.0 (Flightmussy/castlemap-dataset, CC0 1.0); Wikidata (CC0)";

/// One row of `castles.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Row(
    /// Wikidata QID (e.g. `Q42646`).
    pub String,
    /// English display name (kept for table readers and tests; never captioned).
    pub String,
    /// Index into [`CastleStyle::ALL`] (`0=castle`, `1=fortress`, `2=palace`, `3=ruin`).
    pub u8,
    /// WGS84 latitude and longitude.
    pub f64,
    pub f64,
    /// Chronology founding date (negative = BCE, no year zero); `0` means unknown.
    pub i32,
    /// `1` when the founding date is approximate, else `0`.
    pub u8,
    /// Global fame rank (`1..=9911`).
    pub u32,
);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    licence: String,
    sources: Vec<String>,
    #[expect(dead_code, reason = "column guide for readers of the table")]
    columns: String,
    castles: Vec<Row>,
}

/// Why a castles table was rejected.
#[derive(Clone, Debug, PartialEq)]
pub enum CastlesError {
    Malformed(String),
    Row(String, &'static str),
}

/// Parses and validates a Castles of the World table.
pub fn parse(text: &str) -> Result<Vec<Row>, CastlesError> {
    let malformed = |why: &str| CastlesError::Malformed(why.into());
    let file: File = serde_json::from_str(text).map_err(|e| malformed(&e.to_string()))?;
    if file.version != 1 || file.licence.trim().is_empty() || file.sources.is_empty() {
        return Err(malformed("no version, licence or source"));
    }
    let mut ids = HashSet::new();
    for r in &file.castles {
        check(r).map_err(|why| CastlesError::Row(r.0.clone(), why))?;
        if !ids.insert(r.0.as_str()) {
            return Err(CastlesError::Row(r.0.clone(), "duplicate qid"));
        }
    }
    Ok(file.castles)
}

fn check(r: &Row) -> Result<(), &'static str> {
    let &Row(ref qid, ref name, style, lat, lon, built, approx, fame_rank) = r;
    let qid_ok = qid.starts_with('Q')
        && qid.len() > 1
        && qid.as_bytes()[1] != b'0'
        && qid.as_bytes()[1..].iter().all(u8::is_ascii_digit);
    let date_ok = built == 0
        || CalendarYear::from_chronology(built)
            .is_some_and(|y| (table::OLDEST_YEAR..=CalendarYear::PRESENT).contains(&y));
    let rules = [
        (qid_ok, "bad qid"),
        (!name.trim().is_empty(), "no name"),
        (usize::from(style) < CastleStyle::ALL.len(), "no such style"),
        (
            lat.is_finite() && lat.abs() <= 85.0 && lon.is_finite() && lon.abs() <= 180.0,
            "off the map",
        ),
        (date_ok, "founding date out of range"),
        (
            approx <= 1 && (built != 0 || approx == 0),
            "bad approx flag",
        ),
        (fame_rank >= 1, "bad fame_rank"),
    ];
    let broken = rules.iter().find(|(kept, _)| !kept);
    broken.map_or(Ok(()), |&(_, why)| Err(why))
}

impl Row {
    /// Entry ID slug derived from the lowercase Wikidata QID.
    pub fn id(&self) -> String {
        format!("castle-{}", self.0.to_ascii_lowercase())
    }

    /// Style from [`CastleStyle::ALL`].
    pub fn style(&self) -> CastleStyle {
        CastleStyle::ALL[usize::from(self.2)]
    }

    /// Deterministic `[length, width]` footprint (m), mirroring `bake_castles.py`.
    pub fn rect_m(&self) -> [f64; 2] {
        let [base_l, span_l, base_w, span_w] = FOOTPRINT_BASE_M[usize::from(self.2)];
        let t = 1.0 - f64::from(self.7.saturating_sub(1).min(9_999)) / 10_000.0;
        let scale = t * t * t;
        [base_l + span_l * scale, base_w + span_w * scale]
    }

    /// Astronomical founding date, or [`CalendarYear::PRESENT`] when undocumented.
    pub fn start_date(&self) -> CalendarYear {
        CalendarYear::from_chronology(self.5).unwrap_or(CalendarYear::PRESENT)
    }
}

/// Broad regional palette inferred from latitude and longitude.
fn masonry_at([lat, lon]: [f64; 2]) -> CastleMasonry {
    if (24.0..=46.0).contains(&lat) && (110.0..=146.0).contains(&lon) {
        CastleMasonry::Timber
    } else if (12.0..=36.0).contains(&lat) && (-17.0..=65.0).contains(&lon) {
        CastleMasonry::Sandstone
    } else if (51.0..=56.0).contains(&lat) && (4.0..=24.0).contains(&lon) {
        CastleMasonry::Brick
    } else if (34.0..=45.5).contains(&lat) && (-10.0..=26.0).contains(&lon) {
        CastleMasonry::Pale
    } else {
        CastleMasonry::Grey
    }
}

fn format_chronology(raw: i32) -> String {
    if raw < 0 {
        format!("{} BCE", raw.saturating_abs())
    } else {
        format!("{raw} CE")
    }
}

fn stage_caption(style: CastleStyle, raw: i32, approx: bool) -> String {
    let label = if style == CastleStyle::Ruin {
        "ruins"
    } else {
        style.name()
    };
    if raw == 0 {
        return format!("{label} (date unknown)");
    }
    let prefix = if approx { "c. " } else { "" };
    let verb = if style == CastleStyle::Ruin {
        "founded"
    } else {
        "built"
    };
    format!("{label} ({verb} {prefix}{})", format_chronology(raw))
}

/// Converts a row into a generic tier-2 landmark [`Entry`].
pub fn entry(r: &Row) -> Entry {
    let id = r.id();
    let seed = seed_of(&id);
    let style = r.style();
    let rect = r.rect_m();
    let yaw_deg = f64::from(seed % 3600) / 10.0;
    let state = if style == CastleStyle::Ruin {
        State::Ruined
    } else {
        State::Built
    };
    let stage = Stage {
        from: r.start_date(),
        state,
        spots_m: None,
        caption: stage_caption(style, r.5, r.6 != 0),
        top_m: None,
        steam_m: Vec::new(),
        sources: vec![SOURCE.into()],
        params: Params::CastleFort(CastleFort {
            style,
            masonry: masonry_at([r.3, r.4]),
            size_m: rect.map(|v| v as f32),
            seed,
        }),
    };
    Entry {
        id,
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.1.clone(),
        category: style.name().into(),
        anchor: [r.3, r.4],
        yaw_deg,
        footprint: Footprint {
            rect,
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
        stages: vec![stage],
        part_of: None,
        precinct: None,
        ruins: None,
        relief: None,
    }
}

fn rect_overlaps(
    a_anchor: [f64; 2],
    a_yaw: f64,
    a_rect: [f64; 2],
    b_anchor: [f64; 2],
    b_yaw: f64,
    b_rect: [f64; 2],
    margin_m: f64,
) -> bool {
    let [lat, lon] = a_anchor;
    let delta = DVec2::new(
        ((b_anchor[1] - lon + 180.0).rem_euclid(360.0) - 180.0) * lat.to_radians().cos(),
        b_anchor[0] - lat,
    ) * 111_195.0;
    let axis = |yaw: f64| {
        let (sin, cos) = yaw.to_radians().sin_cos();
        DVec2::new(sin, cos)
    };
    super::rects_overlap(
        (
            DVec2::ZERO,
            axis(a_yaw),
            DVec2::from_array(a_rect) * 0.5 + DVec2::splat(margin_m),
        ),
        (delta, axis(b_yaw), DVec2::from_array(b_rect) * 0.5),
    )
}

/// Whether any curated landmark's footprint, precinct or ruins overlaps `e`.
fn taken(e: &Entry, named: &table::Table) -> bool {
    let own = 0.5 * (e.footprint.rect[0] + e.footprint.rect[1]) + TAKEN_MARGIN_M;
    named.entries.iter().any(|n| {
        let check = |anchor: [f64; 2], yaw: f64, rect: [f64; 2]| {
            let reach = own + 0.5 * (rect[0] + rect[1]);
            within_north(e.anchor, anchor, reach)
                && rect_overlaps(
                    e.anchor,
                    e.yaw_deg,
                    e.footprint.rect,
                    anchor,
                    yaw,
                    rect,
                    TAKEN_MARGIN_M,
                )
        };
        check(n.anchor, n.yaw_deg, n.footprint.rect)
            || n.precinct
                .as_ref()
                .is_some_and(|p| check(p.anchor, p.yaw_deg, p.rect))
            || n.ruins
                .as_ref()
                .is_some_and(|r| check(r.anchor, r.yaw_deg, r.rect))
    })
}

struct CanalSpan {
    lat_lo: f64,
    lat_hi: f64,
    lon_lo: f64,
    lon_hi: f64,
    half_w: f64,
    points: &'static [[f64; 2]],
}

fn canal_spans() -> Vec<CanalSpan> {
    let reaches = super::canals::table();
    super::canals::shipped_courses()
        .courses()
        .iter()
        .filter(|c| c.points.len() >= 2)
        .map(|course| {
            let (mut lat_lo, mut lat_hi) = (f64::INFINITY, f64::NEG_INFINITY);
            let (mut lon_lo, mut lon_hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for &[lat, lon] in &course.points {
                lat_lo = lat_lo.min(lat);
                lat_hi = lat_hi.max(lat);
                lon_lo = lon_lo.min(lon);
                lon_hi = lon_hi.max(lon);
            }
            let half_w = reaches
                .reach(&course.id)
                .map_or(0.0, |(_, r)| 0.5 * r.width_m);
            CanalSpan {
                lat_lo,
                lat_hi,
                lon_lo,
                lon_hi,
                half_w,
                points: &course.points,
            }
        })
        .collect()
}

fn seg_dist_m(anchor: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let cos_lat = anchor[0].to_radians().cos();
    let project = |[lat, lon]: [f64; 2]| {
        let dlon = (lon - anchor[1] + 180.0).rem_euclid(360.0) - 180.0;
        DVec2::new(dlon * cos_lat, lat - anchor[0]) * 111_195.0
    };
    let (pa, pb) = (project(a), project(b));
    let ab = pb - pa;
    let len2 = ab.length_squared();
    let t = if len2 < 1e-9 {
        0.0
    } else {
        (-pa.dot(ab) / len2).clamp(0.0, 1.0)
    };
    (pa + ab * t).length()
}

fn on_canal(e: &Entry, spans: &[CanalSpan]) -> bool {
    let pad_r = 0.5 * e.footprint.rect[0].hypot(e.footprint.rect[1]);
    let cos_lat = e.anchor[0].to_radians().cos().abs().max(0.1);
    spans.iter().any(|span| {
        let reach = pad_r + span.half_w;
        let lat_pad = reach / 111_195.0 + 0.002;
        let lon_pad = lat_pad / cos_lat;
        e.anchor[0] >= span.lat_lo - lat_pad
            && e.anchor[0] <= span.lat_hi + lat_pad
            && e.anchor[1] >= span.lon_lo - lon_pad
            && e.anchor[1] <= span.lon_hi + lon_pad
            && span
                .points
                .windows(2)
                .any(|w| seg_dist_m(e.anchor, w[0], w[1]) <= reach)
    })
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("landmarks/castles/castles.json")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let rows = parse(shipped_text()).expect("the shipped castles table validates");
    let canals = canal_spans();
    table::Table {
        version: 1,
        entries: rows
            .iter()
            .map(entry)
            .filter(|e| !taken(e, table::shipped()) && !on_canal(e, &canals))
            .collect(),
    }
});

/// The shipped Castles of the World entries, less any covered by a curated landmark or overlapping
/// a shipped canal.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is a generic Castles of the World entry.
pub fn is_generic(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

#[cfg(test)]
#[path = "castles_tests.rs"]
mod tests;
