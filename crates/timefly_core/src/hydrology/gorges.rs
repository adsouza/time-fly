//! The surveyed gorges at dams and in cities (`data/hydrology/gorges.json`): the lines, floors
//! and dated waters that [`crate::works::gorges`] cuts into the drawn ground, and that the mapped
//! rivers follow through a dam's canyon ([`super::surveyed_reaches`]).

use std::sync::OnceLock;

use serde::Deserialize;

use super::surveyed_reaches::locate;
use crate::deep_time::{CalendarYear, YearCe};
use crate::table_read::{Fault, ReadError};

/// The shipped gorges' JSON.
pub fn gorges_json() -> &'static str {
    crate::packed::packed_text!("hydrology/gorges.json")
}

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

/// How near (m) a gorge's line a point on it lies: a course that follows the line has its
/// vertices, so only rounding separates them.
const ON_LINE_M: f64 = 50.0;

impl Gorge {
    /// Whether it is a dam's canyon: one from the table of the world's dams (Global Dam Watch,
    /// `gdw-*`), or one with a lake that starts in some year. The other gorges are a city's banks,
    /// a moat, or ground beside a surveyed channel.
    pub fn at_dam(&self) -> bool {
        self.id.starts_with("gdw-")
            || self
                .waters
                .iter()
                .any(|w| w.level_m.is_some() && w.from.is_some())
    }

    /// The level (m) in `year` of the river running over the line at `at` (`(lat, lon)`), where
    /// `at` lies on the line and a river, not a lake, stands there.
    pub fn river_level_m(&self, at: (f64, f64), year: YearCe) -> Option<f64> {
        let points: Vec<[f64; 2]> = self.points.iter().map(|p| [p.lat(), p.lon()]).collect();
        let (i, t, off_m) = locate(&points, at);
        let depth_m = self
            .waters
            .iter()
            .find(|w| w.stands_at(year) && w.first <= i && i < w.last)?
            .depth_m?;
        let (a, b) = (self.points[i].floor_m(), self.points[i + 1].floor_m());
        (off_m <= ON_LINE_M).then_some(a + (b - a) * t + depth_m)
    }

    /// Where the river in it ends in `year`: the index of its last point, and its level (m)
    /// there.
    pub fn foot(&self, year: YearCe) -> Option<(usize, f64)> {
        let w = self
            .waters
            .iter()
            .filter(|w| w.stands_at(year) && w.depth_m.is_some())
            .max_by_key(|w| w.last)?;
        Some((w.last, w.level_at(self.points[w.last].floor_m())))
    }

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
    GORGES.get_or_init(|| parse(gorges_json()).expect("the shipped gorges parse"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year(y: f64) -> YearCe {
        YearCe(y)
    }

    fn gorge(id: &str) -> &'static Gorge {
        shipped().iter().find(|g| g.id == id).expect(id)
    }

    #[test]
    fn dams_canyons_are_told_from_a_citys_banks() {
        // The Zeya's holds no lake: its reservoir starts above the line.
        for id in ["gdw-95", "gdw-46", "glen-dam-gorge", "black-canyon"] {
            assert!(gorge(id).at_dam(), "{id}");
        }
        for id in ["berlin-spreebogen", "st-louis-mississippi"] {
            assert!(!gorge(id).at_dam(), "{id}");
        }
    }

    #[test]
    fn a_dams_river_has_a_level_on_its_line_below_the_lake() {
        // Manicouagan 2's: a lake to its line's point 6 from 1965, a river 3 m deep below it.
        let g = gorge("gdw-95");
        let at = |i: usize| (g.points[i].lat(), g.points[i].lon());
        let level = |i: usize, y: f64| g.river_level_m(at(i), year(y));
        assert_eq!(level(3, 1929.0), Some(g.points[3].floor_m() + 3.0));
        assert_eq!(level(3, 2026.0), None, "under the lake");
        let below = level(12, 2026.0).unwrap();
        assert!((below - g.points[12].floor_m() - 3.0).abs() < 1e-6);
        // Halfway between two points, halfway between their levels.
        let ((a, b), (c, d)) = (at(12), at(13));
        let half = g
            .river_level_m((0.5 * (a + c), 0.5 * (b + d)), year(2026.0))
            .unwrap();
        let mean = 0.5 * (g.points[12].floor_m() + g.points[13].floor_m()) + 3.0;
        assert!((half - mean).abs() < 0.05, "{half} {mean}");
        // Off the line, and past the river's end, none.
        assert_eq!(g.river_level_m((a + 0.01, b), year(2026.0)), None);
        assert_eq!(level(30, 2026.0), None);
    }

    #[test]
    fn a_dams_river_ends_at_its_runs_last_point() {
        let g = gorge("gdw-95");
        let foot = Some((24, g.points[24].floor_m() + 3.0));
        assert_eq!(g.foot(year(1929.0)), foot);
        assert_eq!(g.foot(year(2026.0)), foot);
    }
}
