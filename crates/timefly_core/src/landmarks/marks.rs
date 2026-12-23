//! Ground marks (landmark plan Task 12, D4's `line` kind): geoglyphs drawn as paler ground, with
//! no height: the Nazca lines (rank 7), from `data/landmarks/nazca.json` (baked by
//! `tools/bakers/bake_nazca.py`: the figures and cleared fields from OpenStreetMap, the long lines
//! and most trapezoids drawn by rule); and footpaths, from the hand-written
//! `data/landmarks/marks.json`: the Wickquasgeck Trail down Manhattan (Tony, 2026-12-09) and the
//! Lenape paths off it and across the harbour (traced from Bolton's 1922 map), each a trodden
//! line through a narrow corridor the trees keep off ([`Path`]).
//!
//! - **Decide:** [`for_region`] gives the marks of every site standing at the region's age, in
//!   region-local metres: strokes (a figure's line, a long line, a trapezoid: a segment whose
//!   width changes along it) and fills (a cleared field's triangles).
//! - **Caption:** [`near`] names the nearest site within [`CAPTION_RADIUS_M`] of a mark
//!   ("Nazca lines · drawn from about 400 BCE", ruling L3).
//!
//! The shell paints them (`terrain.wesl`'s `ground_marks`).

use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use bevy_math::DVec2;
use serde::Deserialize;
use std::sync::OnceLock;

/// A figure: the line its outline traces, `width_m` wide.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    pub name: String,
    pub osm_way: u64,
    pub width_m: f64,
    /// `[lat, lon]` degrees.
    pub points: Vec<[f64; 2]>,
}

/// A cleared field, as triangles of `[lat, lon]` corners.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// Exposed white chalk on turf, as at Uffington.
    #[serde(default)]
    pub chalk: bool,
    pub name: String,
    pub osm_way: u64,
    pub triangles: Vec<[[f64; 2]; 3]>,
}

/// A straight line or a trapezoid: from the first point to the last, its width going from the
/// first value to the second.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub width_m: [f64; 2],
    pub points: Vec<[f64; 2]>,
}

/// A footpath: a trodden line `width_m` wide along its points, the trees and fields kept
/// `clear_m` off each side of it (each leg its own corridor, so a trail the length of an
/// island clears only its own line).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Path {
    pub name: String,
    pub width_m: f64,
    pub clear_m: f64,
    /// `[lat, lon]` degrees.
    pub points: Vec<[f64; 2]>,
}

/// One site of marks.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub rank: u32,
    /// The year from which the marks show (written negative BCE, no year zero)...
    #[serde(with = "crate::deep_time::chronology_year")]
    pub from: CalendarYear,
    /// ...and the year from which they no longer do (a trail that became a road), if any.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub until: Option<CalendarYear>,
    /// The stage half of the caption ("drawn from about 400 BCE").
    pub caption: String,
    pub sources: Vec<String>,
    pub figures: Vec<Figure>,
    pub fields: Vec<Field>,
    pub lines: Vec<Line>,
    pub trapezoids: Vec<Line>,
    #[serde(default)]
    pub paths: Vec<Path>,
}

impl Site {
    /// Whether its marks show in `year`.
    pub fn stands(&self, year: CalendarYear) -> bool {
        year >= self.from && self.until.is_none_or(|u| year < u)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub version: u32,
    pub sites: Vec<Site>,
}

/// Why the marks table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum TableError {
    Json(String),
    Version(u32),
    /// A site, and what is wrong with it.
    Site(String, &'static str),
}

impl Table {
    pub fn parse(json: &str) -> Result<Table, TableError> {
        let table: Table =
            serde_json::from_str(json).map_err(|e| TableError::Json(e.to_string()))?;
        if table.version != 1 {
            return Err(TableError::Version(table.version));
        }
        for s in &table.sites {
            let bad = |why| Err(TableError::Site(s.id.clone(), why));
            let points = s
                .figures
                .iter()
                .flat_map(|f| &f.points)
                .chain(s.fields.iter().flat_map(|f| f.triangles.iter().flatten()))
                .chain(s.lines.iter().chain(&s.trapezoids).flat_map(|l| &l.points))
                .chain(s.paths.iter().flat_map(|p| &p.points));
            if points
                .clone()
                .any(|p| p[0].abs() > 90.0 || p[1].abs() > 180.0)
            {
                return bad("a point out of range");
            }
            if s.figures
                .iter()
                .any(|f| f.points.len() < 2 || f.width_m <= 0.0)
            {
                return bad("a figure needs two points and a width");
            }
            if s.lines
                .iter()
                .chain(&s.trapezoids)
                .any(|l| l.points.len() != 2 || l.width_m.iter().any(|w| *w <= 0.0))
            {
                return bad("a line needs two points and widths");
            }
            if s.paths
                .iter()
                .any(|p| p.points.len() < 2 || p.width_m <= 0.0 || p.clear_m < 0.0)
            {
                return bad("a path needs two points, a width and a clearance");
            }
            if s.until.is_some_and(|u| u <= s.from) {
                return bad("its marks end before they begin");
            }
            if s.sources.is_empty() {
                return bad("no source");
            }
            if s.caption.is_empty() {
                return bad("no caption");
            }
        }
        Ok(table)
    }
}

/// The shipped table: the baked Nazca lines and the hand-written marks.
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Table::parse(include_str!("../../../../data/landmarks/nazca.json"))
            .expect("the shipped marks table parses");
        let more = Table::parse(include_str!("../../../../data/landmarks/marks.json"))
            .expect("the shipped hand-written marks parse");
        table.sites.extend(more.sites);
        let giant = Table::parse(include_str!("../../../../data/landmarks/atacama.json"))
            .expect("the shipped Atacama geoglyph parses");
        table.sites.extend(giant.sites);
        let horse = Table::parse(include_str!("../../../../data/landmarks/uffington.json"))
            .expect("the shipped White Horse outline parses");
        table.sites.extend(horse.sites);
        table
    })
}

/// One mark in region-local metres (`+x` east, `-z` north).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Mark {
    /// A segment from `a` to `b`, its half-width going from `half[0]` to `half[1]`.
    Stroke { a: DVec2, b: DVec2, half: [f64; 2] },
    /// A triangle, wound so that `(b - a) × (c - a)` (x by z) is positive.
    Fill { a: DVec2, b: DVec2, c: DVec2 },
    /// An exposed chalk triangle, wound as for a fill.
    Chalk { a: DVec2, b: DVec2, c: DVec2 },
    /// A painted canal's water from `a` to `b`, `half` its half-width at `a` and `b`, with its
    /// quays' stone edges [`QUAY_EDGE_M`] wide either side ([`super::canals::water_marks`]).
    Water { a: DVec2, b: DVec2, half: [f64; 2] },
}

/// The width (m) of the stone edge the paint draws along each bank of a painted canal.
pub const QUAY_EDGE_M: f64 = 1.5;

fn segment_distance(p: DVec2, a: DVec2, b: DVec2) -> (f64, f64) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
    ((p - (a + ab * t)).length(), t)
}

impl Mark {
    /// The mark's bounds, `(min, max)`.
    pub fn bounds(&self) -> (DVec2, DVec2) {
        match *self {
            Mark::Stroke { a, b, half } => {
                let r = half[0].max(half[1]);
                (a.min(b) - r, a.max(b) + r)
            }
            Mark::Fill { a, b, c } | Mark::Chalk { a, b, c } => (a.min(b).min(c), a.max(b).max(c)),
            Mark::Water { a, b, half } => {
                let r = half[0].max(half[1]) + QUAY_EDGE_M;
                (a.min(b) - r, a.max(b) + r)
            }
        }
    }

    /// The distance (m) from `p` to the mark's painted ground (a canal's quay edges included): 0
    /// on it.
    pub fn distance(&self, p: DVec2) -> f64 {
        match *self {
            Mark::Stroke { a, b, half } => {
                let (d, t) = segment_distance(p, a, b);
                (d - (half[0] + (half[1] - half[0]) * t)).max(0.0)
            }
            Mark::Water { a, b, half } => {
                let (d, t) = segment_distance(p, a, b);
                (d - (half[0] + (half[1] - half[0]) * t) - QUAY_EDGE_M).max(0.0)
            }
            Mark::Fill { a, b, c } | Mark::Chalk { a, b, c } => [(a, b), (b, c), (c, a)]
                .iter()
                .map(|&(p0, p1)| {
                    let e = p1 - p0;
                    (p - p0).dot(DVec2::new(e.y, -e.x)) / e.length().max(1e-12)
                })
                .fold(f64::MIN, f64::max)
                .max(0.0),
        }
    }
}

/// How far (m) outside the region a mark may start and still be kept.
const EDGE_MARGIN_M: f64 = 2_000.0;

/// The marks of every site standing at the region's age, within the region (and a margin).
pub fn for_region(spec: &RegionSpec) -> Vec<Mark> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let limit = REGION_SIZE_M / 2.0 + EDGE_MARGIN_M;
    let local = |[lat, lon]: [f64; 2]| {
        basis
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .filter(|(x, z)| x.abs().max(z.abs()) <= limit)
            .map(|(x, z)| DVec2::new(x, z))
    };
    let mut out = Vec::new();
    for site in table().sites.iter().filter(|s| s.stands(year)) {
        for p in &site.paths {
            let half = p.width_m / 2.0;
            for w in p.points.windows(2) {
                if let (Some(a), Some(b)) = (local(w[0]), local(w[1])) {
                    out.push(Mark::Stroke {
                        a,
                        b,
                        half: [half; 2],
                    });
                }
            }
        }
        for f in &site.figures {
            let half = f.width_m / 2.0;
            for w in f.points.windows(2) {
                if let (Some(a), Some(b)) = (local(w[0]), local(w[1])) {
                    out.push(Mark::Stroke {
                        a,
                        b,
                        half: [half; 2],
                    });
                }
            }
        }
        for l in site.lines.iter().chain(&site.trapezoids) {
            if let (Some(a), Some(b)) = (local(l.points[0]), local(l.points[1])) {
                out.push(Mark::Stroke {
                    a,
                    b,
                    half: l.width_m.map(|w| w / 2.0),
                });
            }
        }
        for f in &site.fields {
            for t in &f.triangles {
                let (Some(a), Some(b), Some(c)) = (local(t[0]), local(t[1]), local(t[2])) else {
                    continue;
                };
                let turn = (b - a).perp_dot(c - a);
                if turn.abs() < 1e-6 {
                    continue;
                }
                let (b, c) = if turn > 0.0 { (b, c) } else { (c, b) };
                out.push(if f.chalk {
                    Mark::Chalk { a, b, c }
                } else {
                    Mark::Fill { a, b, c }
                });
            }
        }
    }
    out
}

/// How far (m) round a figure's bounds the ground stays open: no field, track, house or plant
/// (the pampa is bare desert; the land model's farmland crossed the Hummingbird and the Spider).
pub const OPEN_MARGIN_M: f64 = 40.0;

/// The open ground round every figure standing at the region's age: its bounds, widened by
/// [`OPEN_MARGIN_M`], as region-frame rectangles (the cleared fields, kilometres long, keep the
/// land round them).
pub fn open_areas(spec: &RegionSpec) -> Vec<super::Area> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let limit = REGION_SIZE_M / 2.0 + EDGE_MARGIN_M;
    let mut out = Vec::new();
    let local = |&[lat, lon]: &[f64; 2]| {
        basis
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .filter(|(x, z)| x.abs().max(z.abs()) <= limit)
            .map(|(x, z)| DVec2::new(x, z))
    };
    for site in table().sites.iter().filter(|s| s.stands(year)) {
        // A path's corridor: each leg its own rectangle, its width and clearance either side,
        // reaching the clearance past each end so the legs' corners meet.
        for p in &site.paths {
            let side = p.width_m / 2.0 + p.clear_m;
            for w in p.points.windows(2) {
                let (Some(a), Some(b)) = (local(&w[0]), local(&w[1])) else {
                    continue;
                };
                let d = b - a;
                let len = d.length();
                if len < 1e-6 {
                    continue;
                }
                out.push(super::Area {
                    centre: (a + b) / 2.0,
                    axis: d / len,
                    half: DVec2::new(len / 2.0 + side, side),
                });
            }
        }
        let chalk = site.fields.iter().filter(|f| f.chalk).map(|f| {
            f.triangles
                .iter()
                .flatten()
                .filter_map(local)
                .collect::<Vec<_>>()
        });
        let figures = site
            .figures
            .iter()
            .map(|f| f.points.iter().filter_map(local).collect::<Vec<_>>());
        for points in figures.chain(chalk) {
            let Some(&first) = points.first() else {
                continue;
            };
            let (lo, hi) = points
                .iter()
                .fold((first, first), |(lo, hi), &p| (lo.min(p), hi.max(p)));
            out.push(super::Area {
                centre: (lo + hi) / 2.0,
                axis: DVec2::X,
                half: (hi - lo) / 2.0 + OPEN_MARGIN_M,
            });
        }
    }
    out
}

/// How far (m) from a mark its site's caption shows.
pub const CAPTION_RADIUS_M: f64 = 800.0;

/// The nearest site standing at `age` with a mark within `radius_m` of `[lat, lon]`: the site,
/// its caption ("Name · stage", ruling L3) and the distance (m).
pub fn near(at: [f64; 2], age: YearsBp, radius_m: f64) -> Option<(&'static Site, String, f64)> {
    let year = age.year();
    let k = at[0].to_radians().cos();
    let m = 111_195.0;
    let to = |q: [f64; 2]| DVec2::new((q[1] - at[1]) * k * m, (q[0] - at[0]) * m);
    let mut best: Option<(&'static Site, f64)> = None;
    for site in table().sites.iter().filter(|s| s.stands(year)) {
        let strokes = site
            .figures
            .iter()
            .flat_map(|f| f.points.windows(2).map(|w| (w[0], w[1], f.width_m / 2.0)))
            .chain(
                site.paths
                    .iter()
                    .flat_map(|p| p.points.windows(2).map(|w| (w[0], w[1], p.width_m / 2.0))),
            )
            .chain(site.lines.iter().chain(&site.trapezoids).map(|l| {
                (
                    l.points[0],
                    l.points[1],
                    l.width_m[0].max(l.width_m[1]) / 2.0,
                )
            }));
        let fields = site
            .fields
            .iter()
            .flat_map(|f| f.triangles.iter().flatten());
        let d = strokes
            .map(|(a, b, h)| {
                Mark::Stroke {
                    a: to(a),
                    b: to(b),
                    half: [h; 2],
                }
                .distance(DVec2::ZERO)
            })
            .chain(fields.map(|&p| to(p).length()))
            .fold(f64::INFINITY, f64::min);
        if d <= radius_m && best.is_none_or(|b| d < b.1) {
            best = Some((site, d));
        }
    }
    best.map(|(site, d)| (site, format!("{} · {}", site.name, site.caption), d))
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
