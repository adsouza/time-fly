//! The world's power plants (`data/landmarks/power_plants/`): coal, oil, gas, nuclear, geothermal,
//! biomass and hydro, each on the ground the map gives it and from the year it was built.
//!
//! Generic uncaptioned entries ([`GENERIC_RANK`], group `power_plants`), as the stadiums are
//! ([`super::stadiums`]): each reserves its ground and grades its pad, and gives way to a named
//! landmark on the same ground ([`covered_by`]). Wind and solar farms are
//! [`crate::settlement::wind`]'s and [`crate::settlement::solar`]'s.

use super::params::Params;
use super::params::modern::{PowerPlant, PowerPlantStyle as Style};
use super::stadiums::{seed_of, shares_site, within_north};
use super::table::{
    self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Ruins, Stage, State,
};
use crate::deep_time::CalendarYear;
use bevy_math::DVec2;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The landmark group power plants draw in.
pub const GROUP: &str = "power_plants";
/// Before this a power plant was a brick hall with chimneys.
const BRICK_UNTIL: CalendarYear = CalendarYear(1946);
/// The largest brick hall (m): a plant rebuilt since has the ground of the later one.
const BRICK_MOST_M: [f64; 2] = [170.0, 90.0];
/// The feather band (m) round a plant's pad.
const SHOULDER_M: f64 = 20.0;
/// What a plant keeps clear round a cooling tower (m).
const TOWER_CLEAR_M: f64 = 8.0;
/// The year of what never happened.
const NEVER: CalendarYear = CalendarYear(0);
/// The most ground (m) a plant's works may take, and the farthest a cooling tower may stand.
const WORKS_MOST_M: f64 = 900.0;
const TOWER_REACH_M: f64 = 1_000.0;
const SOURCE: &str = "OpenStreetMap (ODbL); WRI Global Power Plant Database v1.3.0 (CC BY 4.0); \
                      Wikidata (CC0)";

/// One plant, in the columns of `plants.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Row(
    /// Its name.
    pub String,
    /// The number of its style in [`Style::ALL`].
    pub u8,
    /// The latitude and the longitude of the middle of its works.
    pub f64,
    pub f64,
    /// Which way the works' length runs, in degrees clockwise from north, and their length and
    /// width (m).
    pub f64,
    pub f64,
    pub f64,
    /// Its capacity (MW), and how many boilers, reactors or turbines share it.
    pub f32,
    pub u8,
    /// The years it was built, built anew on its ground, and pulled down: 0 ([`NEVER`]) for the last two where
    /// it was not.
    pub CalendarYear,
    pub CalendarYear,
    pub CalendarYear,
    /// How many low cooling cells it has.
    pub u8,
    /// Its great cooling towers, three numbers each: along and across from the middle of the works,
    /// and the width of the foot (m).
    pub Vec<f64>,
    /// The whole plant's ground, where a map gives it: how far its middle lies along and across
    /// from the works' and its length and width (m), with the works' turn.
    pub Vec<f64>,
);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    licence: String,
    sources: Vec<String>,
    #[expect(dead_code, reason = "the columns' names, for a reader of the file")]
    columns: String,
    plants: Vec<Row>,
}

/// Why a power plant table was rejected.
#[derive(Clone, Debug, PartialEq)]
pub enum PowerPlantsError {
    Malformed(String),
    Row(String, &'static str),
}

/// Parses and validates a power plant table.
pub fn parse(text: &str) -> Result<Vec<Row>, PowerPlantsError> {
    let malformed = |why: &str| PowerPlantsError::Malformed(why.into());
    let file: File = serde_json::from_str(text).map_err(|e| malformed(&e.to_string()))?;
    if file.version != 1 || file.licence.trim().is_empty() || file.sources.is_empty() {
        return Err(malformed("no version, licence or source"));
    }
    let mut ids = HashSet::new();
    for r in &file.plants {
        check(r).map_err(|why| PowerPlantsError::Row(r.0.clone(), why))?;
        if !ids.insert(r.id()) {
            return Err(PowerPlantsError::Row(r.0.clone(), "the same plant twice"));
        }
    }
    Ok(file.plants)
}

fn check(r: &Row) -> Result<(), &'static str> {
    let &Row(ref name, style, lat, lon, yaw, length, width, mw, units, built, rebuilt, gone, ..) =
        r;
    let years = CalendarYear(1880)..=CalendarYear::PRESENT;
    let later = |year| year == NEVER || (year > built && years.contains(&year));
    let rules = [
        (!name.trim().is_empty(), "no name"),
        (usize::from(style) < Style::ALL.len(), "no such style"),
        (lat.abs() <= 85.0 && lon.abs() <= 180.0, "off the map"),
        ((0.0..360.0).contains(&yaw), "yaw must be in 0..360"),
        (
            length >= width.min(20.0) && width >= 10.0 && length <= WORKS_MOST_M,
            "works too small or too large",
        ),
        (mw > 0.0 && units > 0, "no capacity"),
        (years.contains(&built), "built year out of range"),
        (later(rebuilt) && later(gone), "a later year comes first"),
        (r.13.len().is_multiple_of(3), "half a cooling tower"),
        (
            match r.14[..] {
                [] => true,
                [a, c, l, w] => a.hypot(c) <= 2.0 * TOWER_REACH_M && l >= length && w >= width,
                _ => false,
            },
            "a site smaller than its works",
        ),
        (
            r.towers()
                .all(|[a, c, d]| a.hypot(c) <= TOWER_REACH_M && (20.0..=250.0).contains(&d)),
            "a cooling tower out of reach",
        ),
    ];
    let broken = rules.iter().find(|(kept, _)| !kept);
    broken.map_or(Ok(()), |&(_, why)| Err(why))
}

impl Row {
    /// Its place in hundred-thousandths of a degree and its year: a plant may follow another.
    fn id(&self) -> String {
        let steps = |deg: f64, from: f64| ((deg + from) * 1e5).round() as i64;
        let (lat, lon) = (steps(self.2, 90.0), steps(self.3, 180.0));
        format!("power-plant-{lat}-{lon}-{}", self.9)
    }

    /// Its cooling towers: along, across and the width of the foot (m).
    fn towers(&self) -> impl Iterator<Item = [f64; 3]> + '_ {
        self.13.as_chunks::<3>().0.iter().copied()
    }

    /// The plant as built first and, where it was built anew, before that.
    fn plants(&self, to: DVec2) -> Vec<(CalendarYear, PowerPlant)> {
        let &Row(_, style, .., length, width, mw, units, built, rebuilt, _, cells, _, _) = self;
        let now = PowerPlant {
            style: Style::ALL[usize::from(style)],
            at_m: to.as_vec2().to_array(),
            works_m: [length as f32, width as f32],
            mw,
            units,
            cells,
            towers_m: self
                .towers()
                .map(|[a, c, d]| [(a + to.x) as f32, (c + to.y) as f32, d as f32])
                .collect(),
            seed: seed_of(&self.id()),
        };
        if rebuilt == NEVER {
            return vec![(built, now)];
        }
        let brick = built < BRICK_UNTIL;
        let [most_l, most_w] = BRICK_MOST_M;
        let before = PowerPlant {
            style: if brick { Style::Brick } else { Style::Steam },
            works_m: if brick {
                [length.min(most_l) as f32, width.min(most_w) as f32]
            } else {
                now.works_m
            },
            units: units.min(4),
            cells: 0,
            towers_m: Vec::new(),
            ..now.clone()
        };
        vec![(built, before), (rebuilt, now)]
    }
}

/// Converts a row into a generic landmark [`Entry`]: its footprint is the rectangle round the works
/// and the cooling towers.
pub fn entry(r: &Row) -> Entry {
    let half = DVec2::new(r.5, r.6) / 2.0;
    let (mut lo, mut hi) = (-half, half);
    for [a, c, d] in r.towers() {
        let (at, foot) = (DVec2::new(a, c), DVec2::splat(d / 2.0 + TOWER_CLEAR_M));
        lo = lo.min(at - foot);
        hi = hi.max(at + foot);
    }
    let (middle, size) = ((lo + hi) / 2.0, hi - lo);
    let stage = |from: CalendarYear, state: State, plant: PowerPlant| Stage {
        from,
        state,
        spots_m: None,
        caption: "power plant".into(),
        top_m: None,
        steam_m: Vec::new(),
        sources: vec![SOURCE.into()],
        params: Params::PowerPlant(plant),
    };
    let plants = r.plants(-middle);
    let last = plants
        .last()
        .expect("a plant is built once at least")
        .1
        .clone();
    let mut stages: Vec<Stage> = plants
        .into_iter()
        .map(|(from, plant)| stage(from, State::Built, plant))
        .collect();
    if r.11 != NEVER {
        stages.push(stage(r.11, State::Gone, last));
    }
    Entry {
        id: r.id(),
        outside_city: false,
        castle: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.0.clone(),
        category: "engineering".into(),
        anchor: moved([r.2, r.3], r.4, middle),
        yaw_deg: r.4,
        footprint: Footprint {
            rect: size.to_array(),
            clear_m: None,
            spots_m: (!r.13.is_empty()).then(|| spots(r, -middle)),
            by_outline: true,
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
        kind: Kind::Schematic,
        stages,
        part_of: None,
        precinct: None,
        // The buildings mapped there are its own, which its model takes the place of.
        ruins: site(r),
        relief: None,
    }
}

/// The whole plant's ground, on which no mapped building is raised.
fn site(r: &Row) -> Option<Ruins> {
    let &[along, across, length, width] = &r.14[..] else {
        return None;
    };
    Some(Ruins {
        anchor: moved([r.2, r.3], r.4, DVec2::new(along, across)),
        rect: [length, width],
        yaw_deg: r.4,
        sources: vec![SOURCE.into()],
    })
}

/// What a plant with cooling towers clears: circles over its works and one round each tower, so
/// that the land between them keeps its own cover.
fn spots(r: &Row, to: DVec2) -> Vec<[f64; 3]> {
    let (long, across) = (r.5.max(r.6), r.5.min(r.6));
    let n = (long / across).ceil().max(1.0);
    let along = |k: f64| (k + 0.5) * long / n - long / 2.0;
    let radius = (across / 2.0).hypot(long / n / 2.0);
    let works = (0..n as usize).map(|k| {
        let d = along(k as f64);
        let at = if r.5 >= r.6 {
            DVec2::new(d, 0.0)
        } else {
            DVec2::new(0.0, d)
        };
        [at.x + to.x, at.y + to.y, radius]
    });
    let towers = r
        .towers()
        .map(|[a, c, d]| [a + to.x, c + to.y, d / 2.0 + TOWER_CLEAR_M]);
    works.chain(towers).collect()
}

/// The point `along` and across (m) from `[lat, lon]`, along an axis `yaw_deg` clockwise from
/// north.
fn moved([lat, lon]: [f64; 2], yaw_deg: f64, by: DVec2) -> [f64; 2] {
    let (sin, cos) = yaw_deg.to_radians().sin_cos();
    let (north, east) = (by.x * cos - by.y * sin, by.x * sin + by.y * cos);
    super::lighthouses::offset([lat, lon], [east, north])
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("landmarks/power_plants/plants.json")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let rows = parse(shipped_text()).expect("the shipped power plants validate");
    table::Table {
        version: 1,
        entries: rows
            .iter()
            .map(entry)
            .filter(|e| !taken(e, table::shipped()))
            .collect(),
    }
});

/// Whether a landmark of `named` stands on a plant's ground. The circles round both that keep the
/// stadiums clear would take the plants a long bridge off (Ravenswood, by the Queensboro Bridge).
fn taken(e: &Entry, named: &table::Table) -> bool {
    let reach = |x: &Entry| (x.footprint.rect[0] + x.footprint.rect[1]) / 2.0;
    named
        .entries
        .iter()
        .any(|n| within_north(e.anchor, n.anchor, reach(e) + reach(n)) && shares_site(e, n))
}

/// The shipped power plants as landmark entries, less those a named landmark covers.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is a generic power plant.
pub fn is_generic(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

#[cfg(test)]
#[path = "power_plants_tests.rs"]
mod tests;
