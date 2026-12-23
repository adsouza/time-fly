//! Gorges cut at dams (landmark plan, Hoover Dam, 2026-12-11): the canyons the terrain's texels
//! are too coarse to hold, cut into the drawn ground along a surveyed line, with the water that
//! stands or runs in them at each date.
//!
//! **Why.** The region's land comes from a 1′ grid (about 1.85 km) carried on 293 m texels, so a
//! canyon a few hundred metres wide is smoothed away: past the Hoover Dam the game drew the
//! Colorado's Black Canyon as rolling ground 135 to 165 m above its real floor, with no river,
//! and Lake Mead and Lake Mohave stopped short of the dam (2026-12-11 probe).
//!
//! **The rule.** `data/hydrology/gorges.json` holds, per gorge, a surveyed line (`[lat, lon,
//! floor_m, floor_half_m]` per point, upstream first) and its waters, each a run of the line's
//! points (`first` to `last`) dated `from` (inclusive) `until` (exclusive) calendar years: a
//! lake's `level_m`, or a river `depth_m` over the floor. Each piece of the line between two
//! points is one gorge record ([`GroundFeature::gorge`]: the floor linear between the points' floors,
//! [`floor_half_m`](Point) either side, walls at
//! [`GORGE_WALL_SLOPE`](crate::region::ground_feature::GORGE_WALL_SLOPE)) and one water record
//! ([`GroundFeature::gorge_water`]) whose band reaches the walls' top, so the gorge's water, not the
//! fields' (drawn over the land before the cut), stands in it. A gorge is cut from its `from`
//! year on (its canyon's age, long before any stop the game draws it at).
//!
//! A water that keeps to its mapped banks along a surveyed river reach is the river itself, and
//! the region draws none of its own there (`timefly_worldgen::generate::rivers`' mapped channels).
//!
//! The survey is a separate database (OpenStreetMap, ODbL; Copernicus GLO-30), joined to the
//! region only here.

use std::sync::OnceLock;

use crate::deep_time::{CalendarYear, YearCe};
use crate::table_read::{Fault, ReadError};
use bevy_math::DVec2;
use serde::Deserialize;

use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use crate::region::ground_feature::{GORGE_RELIEF_M, GORGE_WALL_SLOPE, GroundFeature};

/// The shipped gorges' JSON.
pub const GORGES_JSON: &str = include_str!("../../../../data/hydrology/gorges.json");

/// A gorge's pieces are kept while either end lies within this (m) of the region's inner
/// field.
const REGION_MARGIN_M: f64 = 2_000.0;

/// One point of a gorge's line: `[lat, lon, floor_m, floor_half_m]`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Point(pub [f64; 4]);

impl Point {
    pub fn lat(&self) -> f64 {
        self.0[0]
    }
    pub fn lon(&self) -> f64 {
        self.0[1]
    }
    /// The floor (m): the bed under a river or a lake.
    pub fn floor_m(&self) -> f64 {
        self.0[2]
    }
    /// The floor's half width (m) either side of the line.
    pub fn floor_half_m(&self) -> f64 {
        self.0[3]
    }
}

/// The water in a run of a gorge's points over a span of years.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Water {
    /// The first calendar year it stands (inclusive); none: always before `until`.
    #[serde(default)]
    pub from: Option<CalendarYear>,
    /// The year it is gone (exclusive); none: still there.
    #[serde(default)]
    pub until: Option<CalendarYear>,
    /// The run of the line's points it fills, `first` to `last` (indices, inclusive).
    pub first: usize,
    pub last: usize,
    /// A lake's level (m), the same over the run.
    #[serde(default)]
    pub level_m: Option<f64>,
    /// The measured widths bound the water itself as well as the bed (a shallow,
    /// sub-texel lake). Else the gorge's walls contain a wider water surface.
    #[serde(default)]
    pub mapped_banks: bool,
    /// A river's depth (m) over each point's floor, where no `level_m` is given.
    #[serde(default)]
    pub depth_m: Option<f64>,
    /// What it is (a lake's or river's name and dates), for readers of the table.
    pub note: String,
}

impl Water {
    /// Whether it stands in `year`.
    pub fn stands_at(&self, year: YearCe) -> bool {
        self.from.is_none_or(|f| year >= f64::from(f))
            && self.until.is_none_or(|u| year < f64::from(u))
    }

    /// The water's level (m) at a point of floor `floor_m`.
    pub fn level_at(&self, floor_m: f64) -> f64 {
        self.level_m
            .unwrap_or(floor_m + self.depth_m.unwrap_or(0.0))
    }
}

/// One surveyed gorge.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gorge {
    pub id: String,
    pub name: String,
    pub source: String,
    /// The calendar year the gorge is cut from (inclusive).
    pub from: CalendarYear,
    /// Upstream first.
    pub points: Vec<Point>,
    pub waters: Vec<Water>,
}

impl Gorge {
    fn check(&self) -> Result<(), Fault> {
        if self.points.len() < 2 || self.source.trim().is_empty() {
            return Err(Fault::rule("needs two points and a source"));
        }
        for p in &self.points {
            let ok = (-90.0..=90.0).contains(&p.lat())
                && (-180.0..=180.0).contains(&p.lon())
                && p.floor_half_m() > 0.0;
            if !ok {
                return Err(Fault::rule(format!("a bad point {:?}", p.0)));
            }
        }
        for w in &self.waters {
            if w.first >= w.last || w.last >= self.points.len() {
                return Err(Fault::rule(format!(
                    "water '{}' runs {}..={}",
                    w.note, w.first, w.last
                )));
            }
            if w.level_m.is_some() == w.depth_m.is_some() {
                return Err(Fault::rule(format!(
                    "water '{}' needs a level or a depth",
                    w.note
                )));
            }
            if let (Some(f), Some(u)) = (w.from, w.until)
                && f >= u
            {
                return Err(Fault::rule(format!(
                    "water '{}' ends before it starts",
                    w.note
                )));
            }
            let floors = self.points[w.first..=w.last].iter().map(Point::floor_m);
            if floors.clone().any(|f| w.level_at(f) < f) {
                return Err(Fault::rule(format!(
                    "water '{}' stands below its floor",
                    w.note
                )));
            }
        }
        // No two waters fill the same piece at the same date.
        for (i, a) in self.waters.iter().enumerate() {
            for b in &self.waters[i + 1..] {
                let pieces = a.first.max(b.first) < a.last.min(b.last);
                let never = CalendarYear(i32::MAX);
                let years = a.from.max(b.from).unwrap_or(CalendarYear(i32::MIN))
                    < a.until.unwrap_or(never).min(b.until.unwrap_or(never));
                if pieces && years {
                    return Err(Fault::rule(format!(
                        "'{}' and '{}' overlap",
                        a.note, b.note
                    )));
                }
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[allow(dead_code)]
    comment: String,
    gorges: Vec<Gorge>,
}

/// Parses `{ "comment", "gorges": [...] }` ([module docs](self)) and checks every gorge.
pub fn parse(json: &str) -> Result<Vec<Gorge>, ReadError> {
    let t: Table = serde_json::from_str(json)?;
    for g in &t.gorges {
        g.check().map_err(|f| f.at(&g.id))?;
    }
    Ok(t.gorges)
}

/// The shipped gorges, parsed once. Their tests guarantee they parse.
pub fn shipped() -> &'static [Gorge] {
    static GORGES: OnceLock<Vec<Gorge>> = OnceLock::new();
    GORGES.get_or_init(|| parse(GORGES_JSON).expect("the shipped gorges parse"))
}

/// The gorge and gorge-water records of `gorges` in `spec`'s region at its date, in the region
/// frame: one pair per piece of a cut gorge's line within reach of the inner field.
pub fn records_in(gorges: &[Gorge], spec: &RegionSpec) -> Vec<GroundFeature> {
    let basis = spec.frame().basis();
    let year = spec.snapshot.date();
    let reach = REGION_SIZE_M / 2.0 + REGION_MARGIN_M;
    let local = |p: &Point| {
        basis
            .dir_to_local(geo_to_render(latlon_to_geo(p.lat(), p.lon())))
            .map(|(x, z)| DVec2::new(x, z))
            .filter(|v| v.abs().max_element() <= reach)
    };
    let band = f64::from(GORGE_RELIEF_M / GORGE_WALL_SLOPE);
    let mut out = Vec::new();
    for g in gorges.iter().filter(|g| year >= f64::from(g.from)) {
        let at: Vec<Option<DVec2>> = g.points.iter().map(local).collect();
        for (i, w) in g.points.windows(2).enumerate() {
            let (Some(a), Some(b)) = (at[i], at[i + 1]) else {
                continue;
            };
            let (pa, pb) = ([a.x as f32, a.y as f32], [b.x as f32, b.y as f32]);
            let half = 0.5 * (w[0].floor_half_m() + w[1].floor_half_m());
            out.push(GroundFeature::gorge(
                pa,
                pb,
                [w[0].floor_m() as f32, w[1].floor_m() as f32],
                half as f32,
            ));
            if let Some(water) = g
                .waters
                .iter()
                .find(|x| x.stands_at(year) && x.first <= i && i < x.last)
            {
                let level = |p: &Point| water.level_at(p.floor_m()) as f32;
                out.push(GroundFeature::gorge_water(
                    pa,
                    pb,
                    [level(&w[0]), level(&w[1])],
                    if water.mapped_banks {
                        half
                    } else {
                        half + band
                    } as f32,
                ));
            }
        }
    }
    out
}

/// [`records_in`] over the shipped gorges.
pub fn records(spec: &RegionSpec) -> Vec<GroundFeature> {
    records_in(shipped(), spec)
}

#[cfg(test)]
#[path = "gorges_tests.rs"]
mod tests;
