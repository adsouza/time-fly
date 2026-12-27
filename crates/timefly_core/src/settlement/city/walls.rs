//! City walls by rule (the dense city fabric's sixth step, first half): the wall round each
//! recorded city whose style walled its towns, traced from the city's own footprint.
//!
//! - **Which cities** ([`wall_rule`]): a city keeps a wall while its style at the region's age
//!   ([`crate::settlement::style_at`]) walled its towns, within that style's years: the Chinese capitals'
//!   wards ([`Style::Wards`]) in brick-faced earth 12 m high ([`Build::Rampart`]) until the
//!   walls came down in the 1950s (held to 1960, when the region turns modern); the
//!   medieval European town in stone from 1000 until about 1800, when most came down for
//!   boulevards; Greek and Roman towns in stone; the Islamic town in mud brick until about 1900;
//!   the tell towns of the Near East in mud brick. Other styles (villages, the colonial grid,
//!   the modern town, Mesoamerica) lay none. A city of the fabric's size that stood at a
//!   documented site keeps its documented layout and lays no wall, as it lays no footprint.
//!   A few big cities' walls came down long before their style's end ([`DEMOLISHED`]).
//! - **Where**: a wall encloses the city as it stood [`WALL_LAG_YEARS`] before the region's
//!   age (no earlier than its style's first year), so suburbs spill past it as the city grows.
//!   Its outline is the edge of that footprint ([`super::footprint::footprint_of`]): its
//!   cells closed over gaps up to [`CLOSE_M`] (a river through the town stays inside), holes
//!   filled, the largest piece kept, traced round its cell edges and smoothed ([`trace`]).
//!   Planned capitals keep their rectangle's corners.
//! - **Gates and water**: the ring is cut into runs at [`GATE_M`] gaps spaced evenly round it
//!   from its northernmost point ([`gates`]), and wherever it crosses drawn water.
//! - **Laid** as line landmarks of [`Era::City`] ([`crate::landmarks::lines`]): the shell sweeps
//!   them as it sweeps the Great Wall, and the works index keeps houses and plants off them.
//!
//! - **Traced walls** ([`traced`]): the best-recorded walls that still stand largely whole
//!   (Xi'an, Nanjing, Rome's Aurelian Walls, Constantinople's, Seoul's, Fez, York and some
//!   thirty in all) keep their real course, traced from OpenStreetMap into
//!   `data/culture/cities/walls.tfl` (`tools/bakers/bake_city_walls.py`; listed with their dates in
//!   `walls.json`). One stands from its year built to the year it came down, at every age,
//!   the modern stops too, and its city lays no wall by rule from its year built on. While it
//!   stands, its city's footprint fills what it encloses ([`traced_interior`]: the wall, or
//!   the water a walled shore stops at, on most sides) before spilling past it. Walls pulled
//!   down for a ring road on their line (Vienna's Ringstraße, Cologne's Ringe, Milan's Bastioni,
//!   Moscow's Garden and Boulevard Rings, Beijing's Second Ring Road) are traced from those
//!   roads and stand until they came down. A traced wall opens where a river of the region
//!   crosses it ([`open_at_rivers`]): Nanjing's stood across the Qinhuai (the owner's shot).
//!
//! A rule wall stops at a landmark's cleared ground and goes on beyond it: Isfahan's crossed the
//! open square the shah laid out over its line.
//!
//! Like a footprint, a rule wall is a function of the city, the age and the drawn ground, so
//! overlapping regions agree to their ground's interpolation.

use std::sync::Arc;

use super::footprint::{CityFootprint, footprint_of, region_footprints, region_key, wet_at};
use crate::deep_time::{CalendarYear, YearCe, YearsBp};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::landmarks::enclosure::{ENCLOSE_RAYS, ENCLOSE_SHARE, WallLine, enclosing_rays, outside};
use crate::landmarks::lines::{Build, Era, Section, Sections};
use crate::maritime::drawn::{DrawnWater, drawn_water_at};
use crate::region::grid::RegionGrid;
use crate::settlement::Style;
use crate::settlement::recorded::{RecordedCity, shipped_cities};
use crate::table_read::{Fault, ReadError, list, rows, text};
use bevy_math::DVec2;

/// A wall encloses the city as it stood this many years before the region's age.
pub const WALL_LAG_YEARS: f64 = 150.0;
/// The fewest people a wall is drawn round, even where the city was smaller (or not yet
/// recorded) [`WALL_LAG_YEARS`] earlier.
pub const MIN_WALLED_PEOPLE: f64 = 5_000.0;
/// Gaps (m) up to this wide between built cells are closed inside the wall.
pub const CLOSE_M: f64 = 300.0;
/// A gate's gap (m) in the wall.
pub const GATE_M: f64 = 14.0;
/// About one gate per this many metres of wall, at least [`MIN_GATES`] and at most
/// [`MAX_GATES`].
pub const GATE_SPACING_M: f64 = 1_500.0;
pub const MIN_GATES: usize = 4;
pub const MAX_GATES: usize = 16;
/// The ring is probed for water every this many metres.
const PROBE_M: f64 = 20.0;
/// A traced wall is probed for rivers every this many metres: a stream a few metres wide is seen.
const RIVER_PROBE_M: f64 = 4.0;
/// Runs shorter than this (m) between gaps are left out.
pub const MIN_RUN_M: f64 = 60.0;
/// The outline is simplified to this share of a cell before smoothing.
const SIMPLIFY_CELLS: f64 = 0.75;

/// A style's walls: how they were built and the calendar years they stood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallRule {
    pub build: Build,
    pub from: f64,
    pub until: f64,
}

/// The wall `style` gave its towns, if any (module docs).
pub fn wall_rule(style: Style) -> Option<WallRule> {
    let rule = |build, from, until| Some(WallRule { build, from, until });
    match style {
        Style::Wards => rule(Build::Rampart, -1000.0, 1960.0),
        Style::Medieval => rule(Build::PaleStone, 1000.0, 1800.0),
        Style::Castrum | Style::Hippodamian => rule(Build::PaleStone, -800.0, 1800.0),
        Style::Medina => rule(Build::Earth, 600.0, 1900.0),
        Style::Tell => rule(Build::Earth, -4000.0, 1950.0),
        _ => None,
    }
}

/// Where the Islamic town's walls were cut stone, not rammed earth or mud brick: Egypt, the
/// Levant and Anatolia (`[south, west, north, east]` degrees). Cairo's Fatimid and Ayyubid
/// walls (1087, 1176) and those of Aleppo, Damascus and Jerusalem are ashlar; the Maghreb's are
/// pisé and Iraq's, Iran's and Central Asia's mud brick.
pub const STONE_MEDINA: [f64; 4] = [29.0, 25.0, 42.0, 43.0];

/// `rule` for `city`: a [`Build::Earth`] medina wall in [`STONE_MEDINA`] is built of stone.
fn local_build(rule: WallRule, style: Style, city: &RecordedCity) -> WallRule {
    let [s, w, n, e] = STONE_MEDINA;
    let stone = style == Style::Medina
        && (s..=n).contains(&city.lat_deg)
        && (w..=e).contains(&city.lon_deg);
    if stone {
        WallRule {
            build: Build::PaleStone,
            ..rule
        }
    } else {
        rule
    }
}

/// Cities whose inhabited centre ceased to be enclosed before the style rule ends.
/// Entries give the city name, latitude, longitude and first year without a generated ring.
pub const DEMOLISHED: &[(&str, f64, f64, f64)] = &[
    // The gates were sold and pulled down in 1760–1767 (Corporation of London), the wall
    // built over long before.
    ("London", 51.51, -0.09, 1760.0),
    // Louis XIV had the Charles V and Louis XIII walls razed for the Grands Boulevards from
    // 1670; the Farmers-General customs wall (1784) was no defence.
    ("Paris", 48.86, 2.35, 1670.0),
    // The Ottoman quarter grew outside the medieval enclosure, on the isthmus. Its
    // 1693 location handoff is dated in the city history. The old walls stood inland.
    ("Alexandria", 31.20082, 29.88723, 1693.0),
    // Stanev: last attested as functioning in 1410, described as destroyed in 1433.
    ("Plovdiv", 42.1496, 24.7521, 1433.0),
];

/// How near (degrees) a recorded city's point lies to a [`DEMOLISHED`] entry's to be it.
const DEMOLISHED_NEAR_DEG: f64 = 0.2;

/// The calendar year `city`'s wall came down early, if it did.
fn demolished(city: &RecordedCity) -> Option<f64> {
    DEMOLISHED
        .iter()
        .find(|&&(name, lat, lon, _)| {
            city.name == name
                && (city.lat_deg - lat).abs() < DEMOLISHED_NEAR_DEG
                && (city.lon_deg - lon).abs() < DEMOLISHED_NEAR_DEG
        })
        .map(|e| e.3)
}

/// One city's wall in a region: its build, the year it went up, and its runs as `[lat, lon]`
/// courses (a whole ring repeats its first point last).
#[derive(Clone, Debug, PartialEq)]
pub struct CityWall {
    pub name: String,
    pub build: Build,
    pub built: CalendarYear,
    pub runs: Vec<Vec<[f64; 2]>>,
    /// A point `[lat, lon]` inside its ring (the ring's centroid), its parapets facing away.
    pub inside: [f64; 2],
}

/// The walls by rule of the recorded cities whose footprints `grid` lays
/// ([`region_footprints`]), save those a [`traced`] wall stands for.
pub fn walls(grid: &RegionGrid) -> Vec<CityWall> {
    let age = grid.spec.snapshot;
    let year = age.date();
    region_footprints(grid)
        .iter()
        .filter_map(|fp| {
            let rule = wall_rule(fp.style)?;
            if year < rule.from || year >= rule.until {
                return None;
            }
            let city = city_of(fp, year)?;
            let latest_built = traced_matches(city)
                .map(|(_, wall)| wall.built.as_f64())
                .reduce(f64::max);
            if traced_matches(city).any(|(_, wall)| {
                if city.occupation.as_ref().is_some_and(|o| o.wall.is_some()) {
                    // The archaeological course replaces the generated ring even before the
                    // Romans built it. After the medieval realignment the later rule takes over.
                    wall.until.is_none_or(|end| year < end.as_f64())
                } else {
                    wall.stands(year)
                        || (latest_built == Some(wall.built.as_f64())
                            && year >= wall.built.as_f64())
                }
            }) {
                return None;
            }
            if demolished(city).is_some_and(|y| year >= y) {
                return None;
            }
            wall_of(grid, city, fp, local_build(rule, fp.style, city))
        })
        .collect()
}

/// The recorded city `fp` was laid for.
fn city_of(fp: &CityFootprint, year: YearCe) -> Option<&'static RecordedCity> {
    let here = fp.frame.center;
    shipped_cities().iter().find(|c| {
        c.years.contains(&year)
            && c.name_in(year) == fp.name
            && geo_to_render(c.centre).0.distance(here) < 1e-6
    })
}

/// A procedural rule wall overhanging a river bank is pulled inward up to this many cells.
const BANK_PULL_MAX_CELLS: f64 = 1.25;
/// Step size (m) when probing inward from a wet bank overhang.
const BANK_PULL_STEP_M: f64 = 10.0;
/// Setback (m) from the dry edge of a river bank.
const BANK_SETBACK_M: f64 = 12.0;
/// Additional inward probe (m) that must stay dry so a narrow bar isn't mistaken for the bank.
const BANK_DRY_CHECK_M: f64 = 15.0;

/// Pulls vertices of a traced rule wall that overhang a river bank back onto dry built ground,
/// leaving true cross-river bridge crossings open for [`runs`] to cut water gates.
fn pull_off_banks(grid: &RegionGrid, then: &CityFootprint, ring: &[DVec2]) -> Vec<DVec2> {
    if ring.len() < 4 {
        return ring.to_vec();
    }
    let mut dense = Vec::new();
    for w in ring.windows(2) {
        let len = w[0].distance(w[1]);
        let n = (len / PROBE_M).ceil().max(1.0) as usize;
        for k in 0..n {
            dense.push(w[0].lerp(w[1], k as f64 / n as f64));
        }
    }
    let n = dense.len();
    if n < 3 {
        return ring.to_vec();
    }
    let area2: f64 = (0..n).map(|i| dense[i].perp_dot(dense[(i + 1) % n])).sum();
    let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };
    let is_wet = |p: DVec2| wet_at(grid, then.frame.local_to_dir(p.x, p.y)).unwrap_or(false);
    let side = then.side() as usize;
    let half_i = i64::from(then.half);
    let near_built = |p: DVec2, reach_m: f64| {
        let r_cells = (reach_m / then.cell_m).ceil() as i64;
        let cx = (p.x / then.cell_m + f64::from(then.half)).floor() as i64;
        let cz = (p.y / then.cell_m + f64::from(then.half)).floor() as i64;
        let reach2 = reach_m * reach_m;
        for dz in -r_cells..=r_cells {
            let j = cz + dz;
            if j < 0 || j >= side as i64 {
                continue;
            }
            for dx in -r_cells..=r_cells {
                let i = cx + dx;
                if i < 0 || i >= side as i64 {
                    continue;
                }
                if then.cells[j as usize * side + i as usize] == 0 {
                    continue;
                }
                let mx = ((i - half_i) as f64 + 0.5) * then.cell_m;
                let mz = ((j - half_i) as f64 + 0.5) * then.cell_m;
                if p.distance_squared(DVec2::new(mx, mz)) <= reach2 {
                    return true;
                }
            }
        }
        false
    };
    let max_pull = BANK_PULL_MAX_CELLS * then.cell_m;
    let mut out = dense.clone();
    let mut moved = vec![false; n];
    for i in 0..n {
        let p = dense[i];
        if !is_wet(p) {
            continue;
        }
        let tangent = (dense[(i + 1) % n] - dense[(i + n - 1) % n]).normalize_or_zero();
        if tangent == DVec2::ZERO {
            continue;
        }
        let inward = tangent.perp() * sign;
        let mut d = BANK_PULL_STEP_M;
        while d <= max_pull {
            let q = p + inward * (d + BANK_SETBACK_M);
            if !is_wet(q) && !is_wet(q + inward * BANK_DRY_CHECK_M) {
                if near_built(q, 0.6 * then.cell_m) {
                    out[i] = q;
                    moved[i] = true;
                }
                break;
            }
            d += BANK_PULL_STEP_M;
        }
    }
    let mut smoothed = out.clone();
    for i in 0..n {
        let prev = (i + n - 1) % n;
        let next = (i + 1) % n;
        if moved[i] || moved[prev] || moved[next] {
            let avg = out[prev] * 0.25 + out[i] * 0.5 + out[next] * 0.25;
            if !is_wet(avg) {
                smoothed[i] = avg;
            }
        }
    }
    smoothed.push(smoothed[0]);
    smoothed
}

/// `city`'s wall under `rule`, its footprint now `fp` (module docs).
fn wall_of(
    grid: &RegionGrid,
    city: &RecordedCity,
    fp: &CityFootprint,
    rule: WallRule,
) -> Option<CityWall> {
    let year = grid.spec.snapshot.date();
    let built = YearCe((year.0 - WALL_LAG_YEARS).max(rule.from).round());
    let people = city
        .people_in(built)
        .unwrap_or(0.0)
        .clamp(MIN_WALLED_PEOPLE.min(fp.people), fp.people);
    let then = footprint_of(grid, city, people, YearsBp::of_year(built.0 as i32));
    let traced_ring = trace(&then, then.style != Style::Wards)?;
    let ring = pull_off_banks(grid, &then, &traced_ring);
    let to_latlon = |p: DVec2| {
        let (lat, lon) = geo_to_latlon(render_to_geo(then.frame.local_to_dir(p.x, p.y)));
        [lat, lon]
    };
    // A generated ring can cut across the short street leading into
    // town. Leave a gate while the crossing stands. Traced historical
    // walls never pass through this generator.
    let approach = match city.name.as_str() {
        "Florence" => Some(("ponte-vecchio", 50., 205., 0.06)),
        "Prague" => Some(("crossing-charles", 256., 282., -0.27)),
        _ => None,
    };
    let street = approach.and_then(|(id, start, end, slope)| {
        crate::landmarks::for_region_in(crate::landmarks::table::shipped(), &grid.spec)
            .into_iter()
            .find(|p| p.entry.id == id)
            .map(|p| (p, start, end, slope))
    });
    let landmarks = crate::landmarks::for_region_in(crate::landmarks::table::shipped(), &grid.spec);
    let frame = grid.spec.frame().basis();
    let open = |p: DVec2| {
        let dir = then.frame.local_to_dir(p.x, p.y);
        let on_landmark = || {
            frame.dir_to_local(dir).is_some_and(|(x, z)| {
                let here = DVec2::new(x, z);
                landmarks.iter().any(|l| l.in_clearing(here, 0.))
            })
        };
        wet_at(grid, dir).unwrap_or(false)
            || on_landmark()
            || street.as_ref().is_some_and(|(bridge, start, end, slope)| {
                frame.dir_to_local(dir).is_some_and(|(x, z)| {
                    let delta = DVec2::new(x, z) - bridge.centre;
                    let along = delta.dot(bridge.axis);
                    let across = delta.dot(bridge.axis.perp()) - slope * (along - start);
                    (start - PROBE_M..end + PROBE_M).contains(&along) && across.abs() <= PROBE_M
                })
            })
    };
    let runs = runs(&ring, &gates(&ring), open)
        .into_iter()
        .map(|run| run.into_iter().map(to_latlon).collect())
        .collect::<Vec<_>>();
    (!runs.is_empty()).then(|| CityWall {
        name: fp.name.clone(),
        build: rule.build,
        built: CalendarYear(built.0 as i32),
        runs,
        inside: to_latlon(centroid(&ring)),
    })
}

/// A wall traced from OpenStreetMap (module docs): its entry in `walls.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct TracedWall {
    pub id: String,
    /// The recorded city it walled, if one of the fabric's.
    pub city: Option<String>,
    /// The id of the city's own wall this one adds a further quarter to, if it does.
    pub joins: Option<String>,
    /// Its box: centre `[lat, lon]` and half sides (m) east-west and north-south.
    pub at: [f64; 2],
    pub half_m: [f64; 2],
    pub built: CalendarYear,
    /// The year it came down, if it did.
    pub until: Option<CalendarYear>,
    pub build: Build,
}

impl TracedWall {
    /// Whether `[lat, lon]` lies in its box.
    pub fn holds(&self, p: [f64; 2]) -> bool {
        let k = self.at[0].to_radians().cos();
        ((p[1] - self.at[1]) * k * M_PER_DEG).abs() <= self.half_m[0] + 1.0
            && ((p[0] - self.at[0]) * M_PER_DEG).abs() <= self.half_m[1] + 1.0
    }

    /// Whether it stands in calendar `year`.
    pub fn stands(&self, year: YearCe) -> bool {
        year >= self.built.as_f64() && self.until.is_none_or(|u| year < u.as_f64())
    }
}

const M_PER_DEG: f64 = 111_195.0;

/// A year written the chronology's way (negative BCE, no year zero).
fn chronology(v: &serde_json::Value) -> Option<CalendarYear> {
    CalendarYear::from_chronology(i32::try_from(v.as_i64()?).ok()?)
}

/// Parses `walls.json` (module docs).
pub fn traced_from_json(text: &str) -> Result<Vec<TracedWall>, ReadError> {
    let v: serde_json::Value = serde_json::from_str(text)?;
    rows("wall", list(&v, "walls")?, traced_wall)
}

/// One wall of `walls.json`.
fn traced_wall(w: &serde_json::Value) -> Result<TracedWall, Fault> {
    let pair = |v: &serde_json::Value| -> Option<[f64; 2]> {
        Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?])
    };
    let half = match &w["half_km"] {
        serde_json::Value::Number(n) => n.as_f64().map(|h| [h, h]),
        other => pair(other),
    }
    .ok_or(Fault::Missing("half_km"))?;
    Ok(TracedWall {
        id: text(w, "id")?.to_owned(),
        city: w["city"].as_str().map(str::to_owned),
        joins: w["joins"].as_str().map(str::to_owned),
        at: pair(&w["at"]).ok_or(Fault::Missing("at"))?,
        half_m: [half[0] * 1000.0, half[1] * 1000.0],
        built: chronology(&w["built"]).ok_or(Fault::Missing("built"))?,
        until: match &w["until"] {
            serde_json::Value::Null => None,
            until => Some(chronology(until).ok_or(Fault::Missing("until"))?),
        },
        build: match w["build"].as_str() {
            Some("masonry") => Build::Masonry,
            Some("pale-stone") => Build::PaleStone,
            Some("red-stone") => Build::RedStone,
            Some("earth") => Build::Earth,
            Some("rampart") => Build::Rampart,
            _ => return Err(Fault::Missing("build")),
        },
    })
}

/// The traced walls and their sections, each section with the index of its wall.
pub type Traced = (Vec<TracedWall>, Vec<(usize, Section)>);

/// The shipped traced walls and their sections (`walls.json`, `walls.tfl`): each section with
/// the index of the wall whose box holds its first point and that went up the year it did.
pub fn traced() -> &'static Traced {
    static DATA: std::sync::OnceLock<Traced> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let walls = traced_from_json(include_str!(
            "../../../../../data/culture/cities/walls.json"
        ))
        .expect("the shipped wall table");
        let lines = Sections::parse(include_bytes!(
            "../../../../../data/culture/cities/walls.tfl"
        ))
        .expect("the baked walls");
        let sections = lines
            .sections()
            .iter()
            .filter_map(|s| {
                // Its box, and its year built: a ring road's wall can stand inside another's
                // box (Moscow's White City inside its Earth Town).
                let i = walls
                    .iter()
                    .position(|w| w.holds(s.points[0]) && w.built == s.built)?;
                let inside = Some(walls[i].at);
                Some((
                    i,
                    Section {
                        inside,
                        ..s.clone()
                    },
                ))
            })
            .collect();
        (walls, sections)
    })
}

/// The traced walls matching `city` (index in `traced().0` and entry).
fn traced_matches(city: &RecordedCity) -> impl Iterator<Item = (usize, &'static TracedWall)> {
    let known = city.occupation.as_ref().and_then(|o| o.wall.as_deref());
    traced().0.iter().enumerate().filter(move |(_, w)| {
        (known == Some(w.id.as_str()) || w.city.as_deref() == Some(city.name.as_str()))
            && w.holds([city.lat_deg, city.lon_deg])
    })
}

/// The sections of the traced walls standing in calendar `year` whose box comes within
/// `reach_m` of `[lat, lon]`.
pub fn traced_standing(
    year: YearCe,
    at: [f64; 2],
    reach_m: f64,
) -> impl Iterator<Item = &'static Section> {
    let (walls, sections) = traced();
    let near: Vec<bool> = walls
        .iter()
        .map(|w| {
            let k = w.at[0].to_radians().cos();
            let dx = ((at[1] - w.at[1]) * k * M_PER_DEG).abs() - w.half_m[0];
            let dy = ((at[0] - w.at[0]) * M_PER_DEG).abs() - w.half_m[1];
            dx.max(0.0).hypot(dy.max(0.0)) <= reach_m && w.stands(year)
        })
        .collect();
    sections
        .iter()
        .filter(move |(i, _)| near[*i])
        .map(|(_, s)| s)
}

/// The traced wall standing for `city` in calendar `year`, if there is one.
pub(super) fn traced_standing_for(city: &RecordedCity, year: YearCe) -> Option<usize> {
    traced_matches(city)
        .find(|(_, w)| w.stands(year))
        .map(|(i, _)| i)
}

/// The traced walls whose circuit `city`'s footprint fills in calendar `year`: its own
/// standing wall ([`traced_standing_for`]) first, then every standalone traced wall
/// (`city: None`) that joins it (Beijing's outer city) or stands round its point, as
/// Constantinople's sea walls close the circuit
/// its land walls leave open on the shores (1450 renders, 2026-12-21: with the land walls
/// alone, the enclosure stopped at their box, so the city filled the west and left the
/// peninsula's tip bare east of a straight line). Empty without a wall of its own.
pub(super) fn traced_circuit_for(city: &RecordedCity, year: YearCe) -> Vec<usize> {
    let Some(own) = traced_standing_for(city, year) else {
        return Vec::new();
    };
    let at = [city.lat_deg, city.lon_deg];
    let id = traced().0[own].id.as_str();
    std::iter::once(own)
        .chain(
            traced()
                .0
                .iter()
                .enumerate()
                .filter(|(_, w)| {
                    w.city.is_none()
                        && w.stands(year)
                        && (w.holds(at) || w.joins.as_deref() == Some(id))
                })
                .map(|(i, _)| i),
        )
        .collect()
}

/// Whether `city` has a standing traced wall in calendar `year`.
pub(in crate::settlement) fn has_traced_wall_at(city: &RecordedCity, year: YearCe) -> bool {
    traced_standing_for(city, year).is_some()
}

/// Whether any standalone traced wall (`city: None`) stands in calendar `year` and encloses
/// `[lat, lon]`.
pub(in crate::settlement) fn standalone_traced_wall_holds(
    lat: f64,
    lon: f64,
    year: YearCe,
) -> bool {
    traced()
        .0
        .iter()
        .any(|w| w.city.is_none() && w.stands(year) && w.holds([lat, lon]))
}

/// How far (m) from `city`'s point the box of traced wall `wall` reaches.
pub(super) fn traced_reach_m(city: &RecordedCity, wall: usize) -> f64 {
    let w = &traced().0[wall];
    let k = w.at[0].to_radians().cos();
    let dx = ((city.lon_deg - w.at[1]) * k * M_PER_DEG).abs() + w.half_m[0];
    let dy = ((city.lat_deg - w.at[0]) * M_PER_DEG).abs() + w.half_m[1];
    dx.hypot(dy)
}

/// Water this near (m) a traced wall is a shore the wall stops at.
const WALLED_SHORE_M: f64 = 300.0;

/// The waters of `water` (by cell, `side` a row) that come within `near` cells of a wall
/// (`mask`), each whole. A river farther off closes no town: with the Yangtze 2.6 km south of
/// Jingzhou counted as its south side, the town filled the fields between them (1900 picture,
/// 2026-12-25).
fn walled_shores(mask: &[bool], water: &[bool], side: usize, near: usize) -> Vec<bool> {
    let around = |k: usize, reach: usize| {
        let (i, j) = (k % side, k / side);
        let rows = j.saturating_sub(reach)..=(j + reach).min(side - 1);
        rows.flat_map(move |j| {
            (i.saturating_sub(reach)..=(i + reach).min(side - 1)).map(move |i| j * side + i)
        })
    };
    let mut shores = vec![false; water.len()];
    let mut open: Vec<usize> = Vec::new();
    let mut reach = |k: usize, open: &mut Vec<usize>| {
        if water[k] && !shores[k] {
            shores[k] = true;
            open.push(k);
        }
    };
    for (k, _) in mask.iter().enumerate().filter(|(_, wall)| **wall) {
        around(k, near).for_each(|m| reach(m, &mut open));
    }
    while let Some(k) = open.pop() {
        around(k, 1).for_each(|m| reach(m, &mut open));
    }
    shores
}

/// The cells of a footprint grid (`cell_m`, `half`, in `frame`) that traced walls `walls`
/// enclose together: of the cells the walls themselves cross, those whose middle is not
/// [`outside`], so a town leaves no fringe of houses beyond its wall; of the rest, a cell is
/// enclosed when at least
/// [`ENCLOSE_SHARE`] of [`ENCLOSE_RAYS`] rays from it meet a wall, or the drawn water
/// (`water`, by cell) a walled shore stops at ([`walled_shores`]), within `reach_m`. Water cells are never
/// enclosed. `None` if they enclose fewer cells than they cover (a stretch of wall, not a
/// circuit).
pub(super) fn traced_interior(
    walls: &[usize],
    frame: &crate::region::frame::FrameBasis,
    cell_m: f64,
    half: u32,
    reach_m: f64,
    water: &[bool],
) -> Option<Vec<bool>> {
    let side = (half * 2) as usize;
    let mut mask = vec![false; side * side];
    let cell = |x: f64, z: f64| -> Option<usize> {
        let i = (x / cell_m + f64::from(half)).floor();
        let j = (z / cell_m + f64::from(half)).floor();
        (i >= 0.0 && j >= 0.0 && i < side as f64 && j < side as f64)
            .then(|| j as usize * side + i as usize)
    };
    let local = |[lat, lon]: [f64; 2]| {
        frame.dir_to_local(geo_to_render(crate::geo::latlon_to_geo(lat, lon)))
    };
    let mut lines = Vec::new();
    for (_, s) in traced().1.iter().filter(|(i, _)| walls.contains(i)) {
        let town = s.inside.and_then(local);
        for w in s.points.windows(2) {
            let (Some(a), Some(b)) = (local(w[0]), local(w[1])) else {
                continue;
            };
            lines.extend(town.map(|town| WallLine {
                ends: [a.into(), b.into()],
                inside: town.into(),
            }));
            let steps = ((b.0 - a.0).hypot(b.1 - a.1) / (cell_m / 4.0))
                .ceil()
                .max(1.0) as usize;
            for t in 0..=steps {
                let f = t as f64 / steps as f64;
                if let Some(k) = cell(a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f) {
                    mask[k] = true;
                }
            }
        }
    }
    let band = mask.iter().filter(|m| **m).count();
    if band == 0 {
        return None;
    }
    let shores = walled_shores(
        &mask,
        water,
        side,
        (WALLED_SHORE_M / cell_m).ceil() as usize,
    );
    let need = (ENCLOSE_RAYS as f64 * ENCLOSE_SHARE).ceil() as usize;
    let dirs: Vec<(f64, f64)> = enclosing_rays().map(DVec2::into).collect();
    let step = cell_m / 2.0;
    let steps = (reach_m / step).ceil() as usize;
    // Only cells within the walls' bounding box can be enclosed.
    let (mut lo, mut hi) = ((side, side), (0, 0));
    for (k, _) in mask.iter().enumerate().filter(|(_, m)| **m) {
        let (i, j) = (k % side, k / side);
        lo = (lo.0.min(i), lo.1.min(j));
        hi = (hi.0.max(i), hi.1.max(j));
    }
    let middle = |k: usize| {
        let (x, z) =
            super::footprint::cell_centre(cell_m, half, (k % side) as u32, (k / side) as u32);
        DVec2::new(x, z)
    };
    let shore = |p: DVec2, dir: DVec2| {
        (1..=steps).any(|s| {
            let q = p + dir * (s as f64 * step);
            cell(q.x, q.y).is_some_and(|m| shores[m])
        })
    };
    let mut inside: Vec<bool> = mask
        .iter()
        .enumerate()
        .map(|(k, on_wall)| *on_wall && !outside(&lines, middle(k), reach_m, shore))
        .collect();
    let mut enclosed = 0;
    for j in lo.1..=hi.1 {
        for i in lo.0..=hi.0 {
            let k = j * side + i;
            if mask[k] || water[k] {
                continue;
            }
            let (x, z) = (
                (i as f64 - f64::from(half) + 0.5) * cell_m,
                (j as f64 - f64::from(half) + 0.5) * cell_m,
            );
            let mut hits = 0;
            for (n, (dx, dz)) in dirs.iter().enumerate() {
                // Too few rays left to reach `need`.
                if hits + (ENCLOSE_RAYS - n) < need {
                    break;
                }
                let hit = (1..=steps).any(|s| {
                    let d = s as f64 * step;
                    cell(x + dx * d, z + dz * d).is_some_and(|m| mask[m] || shores[m])
                });
                hits += usize::from(hit);
            }
            inside[k] = hits >= need;
            enclosed += usize::from(inside[k]);
        }
    }
    (enclosed >= band).then_some(inside)
}

/// The walls of [`walls`] as line sections of [`Era::City`].
pub fn sections_of(walls: &[CityWall]) -> Sections {
    Sections::new(
        walls
            .iter()
            .flat_map(|w| {
                w.runs.iter().map(|run| Section {
                    era: Era::City,
                    build: w.build,
                    built: w.built,
                    points: run.clone(),
                    inside: Some(w.inside),
                })
            })
            .collect(),
    )
}

/// Regions whose walls [`region_walls`] keeps.
const KEPT_REGIONS: usize = 4;

thread_local! {
    static KEPT: std::cell::RefCell<Vec<(super::footprint::RegionKey, Arc<Sections>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The city walls of the region `grid` as sections: its rule walls ([`walls`], [`sections_of`])
/// and the traced walls standing at its age ([`traced_standing`]), open where a drawn river
/// crosses them ([`open_at_rivers`]). Found once per region and thread.
pub fn region_walls(grid: &RegionGrid) -> Arc<Sections> {
    let key = region_key(grid);
    if let Some(found) = KEPT.with(|k| {
        k.borrow()
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, s)| s.clone())
    }) {
        return found;
    }
    let year = grid.spec.snapshot.date();
    // Within the region's half-diagonal (300 km side) of its centre.
    let (lat, lon) = geo_to_latlon(render_to_geo(grid.spec.center));
    let mut all = sections_of(&walls(grid)).sections().to_vec();
    let traced = traced_standing(year, [lat, lon], crate::region::REGION_SIZE_M);
    all.extend(traced.flat_map(|s| open_at_rivers(grid, s)));
    let out = Arc::new(Sections::new(all));
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        k.retain(|(kk, _)| *kk != key);
        k.push((key, out.clone()));
        if k.len() > KEPT_REGIONS {
            k.remove(0);
        }
    });
    out
}

/// The traced `section` as it stands in `grid`: whole, or in the pieces left where a drawn river
/// runs through its course. The survey knows the wall's real gates and water gates, not where the
/// region draws its rivers. Only a river opens it: a sea wall's course may lie a little out from
/// the region's coarser shore, and must still stand.
fn open_at_rivers(grid: &RegionGrid, section: &Section) -> Vec<Section> {
    let frame = grid.spec.frame().basis();
    let half = grid.apron.size_m / 2.0;
    let in_river = |[lat, lon]: [f64; 2]| {
        frame
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .is_some_and(|(x, z)| {
                x.abs() < half
                    && z.abs() < half
                    && matches!(
                        drawn_water_at(grid, DVec2::new(x, z)),
                        DrawnWater::River { .. }
                    )
            })
    };
    let mut pieces: Vec<Vec<[f64; 2]>> = vec![Vec::new()];
    let mut opened = false;
    let mut visit = |p: [f64; 2], corner: bool, last_dry: &mut Option<[f64; 2]>| {
        let piece = pieces.last_mut().expect("starts with one");
        if in_river(p) {
            opened = true;
            // The wall runs to the bank: the last dry probe before the water.
            if let Some(bank) = last_dry.take()
                && piece.last() != Some(&bank)
            {
                piece.push(bank);
            }
            if !piece.is_empty() {
                pieces.push(Vec::new());
            }
        } else {
            if corner || piece.is_empty() {
                piece.push(p);
            }
            *last_dry = Some(p);
        }
    };
    let mut last_dry = None;
    for ab in section.points.windows(2) {
        let ([lat_a, lon_a], [lat_b, lon_b]) = (ab[0], ab[1]);
        let east = (lon_b - lon_a) * lat_a.to_radians().cos();
        let n = ((lat_b - lat_a).hypot(east) * M_PER_DEG / RIVER_PROBE_M).ceil();
        for k in 0..n.max(1.0) as usize {
            let t = k as f64 / n.max(1.0);
            let p = [lat_a + (lat_b - lat_a) * t, lon_a + (lon_b - lon_a) * t];
            visit(p, k == 0, &mut last_dry);
        }
    }
    if let Some(&end) = section.points.last() {
        visit(end, true, &mut last_dry);
    }
    if !opened {
        return vec![section.clone()];
    }
    pieces
        .into_iter()
        .filter(|points| points.len() >= 2)
        .map(|points| Section {
            points,
            ..section.clone()
        })
        .collect()
}

/// The area centroid of the closed ring `ring` (its mean point if it has no area).
fn centroid(ring: &[DVec2]) -> DVec2 {
    let (mut a, mut c) = (0.0, DVec2::ZERO);
    for w in ring.windows(2) {
        let cross = w[0].perp_dot(w[1]);
        a += cross;
        c += (w[0] + w[1]) * cross;
    }
    if a.abs() < 1e-9 {
        return ring.iter().copied().sum::<DVec2>() / ring.len().max(1) as f64;
    }
    c / (3.0 * a)
}

/// The outline of `fp`'s built cells in its city frame (module docs), counter-clockwise as seen
/// from above (east `+x`, south `+z`), closed (its first point repeated last); `smooth` rounds
/// its corners. `None` for an empty footprint.
pub fn trace(fp: &CityFootprint, smooth: bool) -> Option<Vec<DVec2>> {
    let side = fp.side() as usize;
    let mut mask: Vec<bool> = fp.cells.iter().map(|&c| c > 0).collect();
    let r = (CLOSE_M / fp.cell_m).ceil().max(1.0) as usize;
    mask = close(&mask, side, r);
    fill_holes(&mut mask, side);
    let mask = largest(&mask, side)?;
    let ring = boundary(&mask, side)?;
    let to_frame = |(i, j): (i64, i64)| {
        DVec2::new(
            (i as f64 - f64::from(fp.half)) * fp.cell_m,
            (j as f64 - f64::from(fp.half)) * fp.cell_m,
        )
    };
    let ring: Vec<DVec2> = ring.into_iter().map(to_frame).collect();
    let mut ring = simplify(&ring, fp.cell_m * SIMPLIFY_CELLS);
    if smooth {
        ring = chaikin(&chaikin(&ring));
    }
    ring.push(ring[0]);
    Some(ring)
}

/// `mask` dilated then eroded by `r` cells (a square), so gaps up to `2 r` cells close; the
/// grid is padded by `r` so the erosion never eats the edge.
fn close(mask: &[bool], side: usize, r: usize) -> Vec<bool> {
    let n = side + 2 * r;
    let at = |m: &[bool], i: i64, j: i64, w: usize| {
        i >= 0 && j >= 0 && (i as usize) < w && (j as usize) < w && m[j as usize * w + i as usize]
    };
    let mut padded = vec![false; n * n];
    for j in 0..side {
        for i in 0..side {
            padded[(j + r) * n + i + r] = mask[j * side + i];
        }
    }
    let ri = r as i64;
    let sweep = |m: &[bool], any: bool| -> Vec<bool> {
        // Separable: rows then columns.
        let mut rows = vec![false; n * n];
        for j in 0..n {
            for i in 0..n {
                let hit = (-ri..=ri).map(|d| at(m, i as i64 + d, j as i64, n));
                rows[j * n + i] = if any {
                    hit.into_iter().any(|v| v)
                } else {
                    (-ri..=ri).all(|d| {
                        let x = i as i64 + d;
                        // Past the padded edge counts as outside only for dilation.
                        x < 0 || x >= n as i64 || m[j * n + x as usize]
                    })
                };
            }
        }
        let mut out = vec![false; n * n];
        for j in 0..n {
            for i in 0..n {
                out[j * n + i] = if any {
                    (-ri..=ri).any(|d| at(&rows, i as i64, j as i64 + d, n))
                } else {
                    (-ri..=ri).all(|d| {
                        let y = j as i64 + d;
                        y < 0 || y >= n as i64 || rows[y as usize * n + i]
                    })
                };
            }
        }
        out
    };
    let closed = sweep(&sweep(&padded, true), false);
    let mut out = vec![false; side * side];
    for j in 0..side {
        for i in 0..side {
            out[j * side + i] = closed[(j + r) * n + i + r] || mask[j * side + i];
        }
    }
    out
}

/// Marks every cell no path of outside cells joins to the grid's edge as inside.
fn fill_holes(mask: &mut [bool], side: usize) {
    let mut outside = vec![false; side * side];
    let mut stack: Vec<usize> = (0..side)
        .flat_map(|k| [k, (side - 1) * side + k, k * side, k * side + side - 1])
        .filter(|&k| !mask[k])
        .collect();
    while let Some(k) = stack.pop() {
        if outside[k] || mask[k] {
            continue;
        }
        outside[k] = true;
        let (i, j) = (k % side, k / side);
        if i > 0 {
            stack.push(k - 1);
        }
        if i + 1 < side {
            stack.push(k + 1);
        }
        if j > 0 {
            stack.push(k - side);
        }
        if j + 1 < side {
            stack.push(k + side);
        }
    }
    for (m, o) in mask.iter_mut().zip(&outside) {
        *m = !o;
    }
}

/// The largest 4-connected piece of `mask`, or `None` if it is empty.
fn largest(mask: &[bool], side: usize) -> Option<Vec<bool>> {
    let mut label = vec![0u32; side * side];
    let mut best = (0usize, 0u32);
    let mut next = 0u32;
    for start in 0..side * side {
        if !mask[start] || label[start] != 0 {
            continue;
        }
        next += 1;
        let mut size = 0;
        let mut stack = vec![start];
        while let Some(k) = stack.pop() {
            if !mask[k] || label[k] != 0 {
                continue;
            }
            label[k] = next;
            size += 1;
            let (i, j) = (k % side, k / side);
            if i > 0 {
                stack.push(k - 1);
            }
            if i + 1 < side {
                stack.push(k + 1);
            }
            if j > 0 {
                stack.push(k - side);
            }
            if j + 1 < side {
                stack.push(k + side);
            }
        }
        if size > best.0 {
            best = (size, next);
        }
    }
    (best.0 > 0).then(|| label.iter().map(|&l| l == best.1).collect())
}

/// The outer boundary of `mask`'s cells as lattice corners `(i, j)`, the cells on the left of
/// each step, not closed. Where the edge touches itself at a corner the longest loop is kept.
fn boundary(mask: &[bool], side: usize) -> Option<Vec<(i64, i64)>> {
    let s = side as i64;
    let inside = |i: i64, j: i64| i >= 0 && j >= 0 && i < s && j < s && mask[(j * s + i) as usize];
    // Directed edges with the cell on the left, keyed by their start corner.
    let mut from: std::collections::HashMap<(i64, i64), Vec<(i64, i64)>> =
        std::collections::HashMap::new();
    for j in 0..s {
        for i in 0..s {
            if !inside(i, j) {
                continue;
            }
            // In (i, j) with j down the screen, "left" of a step is its clockwise side on a
            // y-up drawing; each side's edge runs so the cell lies on that side.
            if !inside(i, j - 1) {
                from.entry((i + 1, j)).or_default().push((i, j));
            }
            if !inside(i, j + 1) {
                from.entry((i, j + 1)).or_default().push((i + 1, j + 1));
            }
            if !inside(i - 1, j) {
                from.entry((i, j)).or_default().push((i, j + 1));
            }
            if !inside(i + 1, j) {
                from.entry((i + 1, j + 1)).or_default().push((i + 1, j));
            }
        }
    }
    let mut starts: Vec<(i64, i64)> = from.keys().copied().collect();
    starts.sort_unstable();
    let mut best: Option<Vec<(i64, i64)>> = None;
    for start in starts {
        while from.get(&start).is_some_and(|v| !v.is_empty()) {
            let mut loop_ = vec![start];
            let mut at = start;
            let mut dir = (0i64, 0i64);
            loop {
                let outs = from
                    .get_mut(&at)
                    .expect("every corner reached has its edges");
                // At a corner the edge touches twice, turn the way that keeps to this loop:
                // the sharpest turn toward the cells.
                let k = (0..outs.len())
                    .max_by_key(|&k| {
                        let d = (outs[k].0 - at.0, outs[k].1 - at.1);
                        dir.0 * d.1 - dir.1 * d.0
                    })
                    .expect("non-empty");
                let to = outs.swap_remove(k);
                dir = (to.0 - at.0, to.1 - at.1);
                at = to;
                if at == start {
                    break;
                }
                loop_.push(at);
            }
            if best.as_ref().is_none_or(|b| loop_.len() > b.len()) {
                best = Some(loop_);
            }
        }
    }
    best.filter(|b| b.len() >= 4)
}

/// `ring` (closed implicitly) simplified by Douglas–Peucker to `tol` metres, its corners
/// split at its two farthest-apart points.
fn simplify(ring: &[DVec2], tol: f64) -> Vec<DVec2> {
    if ring.len() < 4 {
        return ring.to_vec();
    }
    let far = (1..ring.len())
        .max_by(|&a, &b| {
            ring[a]
                .distance_squared(ring[0])
                .total_cmp(&ring[b].distance_squared(ring[0]))
        })
        .expect("long enough");
    let mut out = Vec::new();
    douglas_peucker(&ring[..=far], tol, &mut out);
    out.pop();
    let mut back: Vec<DVec2> = ring[far..].to_vec();
    back.push(ring[0]);
    douglas_peucker(&back, tol, &mut out);
    out.pop();
    out
}

/// Appends the Douglas–Peucker simplification of the open line `pts` to `out`, both ends kept.
fn douglas_peucker(pts: &[DVec2], tol: f64, out: &mut Vec<DVec2>) {
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let d = b - a;
    let len = d.length();
    let off = |p: DVec2| {
        if len < 1e-9 {
            p.distance(a)
        } else {
            (p - a).perp_dot(d).abs() / len
        }
    };
    let worst =
        (1..pts.len().saturating_sub(1)).max_by(|&x, &y| off(pts[x]).total_cmp(&off(pts[y])));
    match worst {
        Some(k) if off(pts[k]) > tol => {
            douglas_peucker(&pts[..=k], tol, out);
            out.pop();
            douglas_peucker(&pts[k..], tol, out);
        }
        _ => {
            out.push(a);
            out.push(b);
        }
    }
}

/// One pass of Chaikin's corner cutting over the closed ring `ring`.
fn chaikin(ring: &[DVec2]) -> Vec<DVec2> {
    let n = ring.len();
    (0..n)
        .flat_map(|k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            [a.lerp(b, 0.25), a.lerp(b, 0.75)]
        })
        .collect()
}

/// Where the gates stand along the closed `ring`: metres from its first point, spaced evenly
/// from its northernmost point (least `z`), [`GATE_SPACING_M`] apart or so.
pub fn gates(ring: &[DVec2]) -> Vec<f64> {
    let mut along = vec![0.0];
    for w in ring.windows(2) {
        along.push(along.last().expect("starts with 0") + w[0].distance(w[1]));
    }
    let total = *along.last().expect("starts with 0");
    if total <= 0.0 {
        return Vec::new();
    }
    let north = (0..ring.len())
        .min_by(|&a, &b| ring[a].y.total_cmp(&ring[b].y))
        .expect("non-empty");
    // The northernmost point of the segment it starts or ends, where a straight side is.
    let mut start = along[north];
    if let Some(next) = ring.get(north + 1)
        && (next.y - ring[north].y).abs() < 1e-6
    {
        start += ring[north].distance(*next) / 2.0;
    }
    let n = ((total / GATE_SPACING_M).round() as usize).clamp(MIN_GATES, MAX_GATES);
    (0..n)
        .map(|k| (start + total * k as f64 / n as f64) % total)
        .collect()
}

/// The closed `ring` cut into the runs of wall that stand: probed every [`PROBE_M`], with
/// [`GATE_M`] gaps at `gates` (metres along) and gaps wherever `wet`; runs shorter than
/// [`MIN_RUN_M`] are left out. A ring with no gap is one run, closed.
pub fn runs(ring: &[DVec2], gates: &[f64], wet: impl Fn(DVec2) -> bool) -> Vec<Vec<DVec2>> {
    let mut cum = vec![0.0];
    for w in ring.windows(2) {
        cum.push(cum.last().expect("starts with 0") + w[0].distance(w[1]));
    }
    let total = *cum.last().expect("starts with 0");
    if ring.len() < 2 || total <= 0.0 {
        return Vec::new();
    }
    // Probe positions along the ring: every corner, every [`PROBE_M`] between, and each gate's
    // edges and middle, so a gap is never missed between probes.
    let mut at: Vec<f64> = Vec::new();
    for w in cum.windows(2) {
        let n = ((w[1] - w[0]) / PROBE_M).ceil().max(1.0) as usize;
        at.extend((0..n).map(|k| w[0] + (w[1] - w[0]) * k as f64 / n as f64));
    }
    for &g in gates {
        for d in [-GATE_M / 2.0, 0.0, GATE_M / 2.0] {
            at.push((g + d).rem_euclid(total));
        }
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let point = |s: f64| {
        let k = cum.partition_point(|&c| c <= s).clamp(1, ring.len() - 1) - 1;
        let len = cum[k + 1] - cum[k];
        ring[k].lerp(
            ring[k + 1],
            if len > 0.0 { (s - cum[k]) / len } else { 0.0 },
        )
    };
    let mut pts: Vec<(DVec2, f64)> = at.into_iter().map(|s| (point(s), s)).collect();
    pts.push((ring[0], total));
    let near_gate = |s: f64| {
        gates.iter().any(|&g| {
            let d = (s - g).abs();
            d.min(total - d) < GATE_M / 2.0 - 1e-6
        })
    };
    let open: Vec<bool> = pts.iter().map(|&(p, s)| near_gate(s) || wet(p)).collect();
    if !open.iter().any(|&o| o) {
        return vec![pts.into_iter().map(|(p, _)| p).collect()];
    }
    // Start at a gap, so a run never wraps past the ring's first point.
    let m = pts.len() - 1;
    let shift = open.iter().position(|&o| o).expect("checked");
    let mut out = Vec::new();
    let mut run: Vec<DVec2> = Vec::new();
    for step in 0..=m {
        let k = (shift + step) % m;
        if open[k] {
            if run.len() >= 2 && length(&run) >= MIN_RUN_M {
                out.push(std::mem::take(&mut run));
            }
            run.clear();
        } else {
            run.push(pts[k].0);
        }
    }
    out
}

fn length(run: &[DVec2]) -> f64 {
    run.windows(2).map(|w| w[0].distance(w[1])).sum()
}

#[cfg(test)]
#[path = "walls_tests.rs"]
mod tests;
