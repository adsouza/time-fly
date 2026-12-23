//! The lights of England and Wales (issue #964): the lighthouses, leading lights, harbour lights
//! and lightships that marked the coast from the Middle Ages to 1911, from a survey of the
//! Admiralty's light lists and older charts (`data/landmarks/lighthouses/lights.json`, its own
//! database under CC BY-NC-SA 4.0).
//!
//! The survey says how many lights each station showed at six dates ([`Benchmark`]). A stage
//! takes the count of the date nearest it, so a light comes or goes halfway between two of them
//! ([`Benchmark::from`]), unless the survey gives the year it was built. It gives no tower's
//! height: `lantern_ft` is the lantern's height above the *sea* in 1831, cliff and all. So the
//! towers are generic ones ([`Era`]), and that height only places the lantern, once the ground
//! under the tower is known (the `lighthouse` model does it on the drawn ground).
//!
//! The survey ends in 1911. Which of its lights still stand comes from a second file under a
//! licence of its own, the lighthouses and light vessels OpenStreetMap maps today
//! (`standing.json`, ODbL), joined to it here ([`survivors`]). No source dates the losses, so a
//! light with none of them near it goes at [`LOST_BY`].
//!
//! The game's shore is coarser than the real one, by a few hundred metres at a headland. The
//! same file says which stations really stand off the shore, and a light that the drawn shore
//! puts on the wrong side is moved to the nearest place on its own side ([`beside_the_shore`]).
//!
//! Like the generic stadiums ([`super::stadiums`]) they are not named landmarks: they don't
//! caption and carry no rank. A light that a named landmark covers is left to the landmark.

use super::params::Params;
use super::params::modern::Lighthouse;
use super::stadiums::covered_by;
use super::table::{self, Entry, Footprint, GENERIC_RANK, Ground, GroundKind, Kind, Stage, State};
use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::sync::LazyLock;

/// The landmark group they draw in.
pub const GROUP: &str = "lighthouses";
/// How far apart (m) the towers of a station with two or more lights stand: a builder's
/// estimate, since the survey gives a station one position.
pub const PAIR_M: f64 = 44.0;
/// The most towers drawn at one station.
pub const MAX_TOWERS: u8 = 3;
/// The year a light of 1911 that nothing maps today is taken to have gone: an assumption, midway
/// through the decades when the small harbours closed and buoys and unmanned lights took over.
pub const LOST_BY: i32 = 1960;
/// How far (m) from a station a tower mapped today is still the station's own.
const TOWER_REACH_M: f64 = 200.0;
/// The same for a light vessel, which has been laid afresh as its shoal moved.
const VESSEL_REACH_M: f64 = 10_000.0;
/// The year whose shore the lights are placed by: the survey's last list. They stand at one
/// place at every stop.
const SHORE_YEAR: CalendarYear = CalendarYear(1911);
/// The step (m) in which a place for a light is looked for.
const SHORE_STEP_M: f64 = 40.0;
/// How near (m) another light one may be moved.
const APART_M: f64 = 60.0;

/// A date the survey counts the lights at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Benchmark {
    /// Before the first Trinity House charter of 1514.
    Medieval,
    /// Collins's charts, 1693.
    Collins,
    /// 1753.
    Georgian,
    /// The light list of 1832.
    List1831,
    /// The light list for 1851.
    List1851,
    /// The light list for 1911.
    List1911,
}

impl Benchmark {
    pub const ALL: [Benchmark; 6] = [
        Benchmark::Medieval,
        Benchmark::Collins,
        Benchmark::Georgian,
        Benchmark::List1831,
        Benchmark::List1851,
        Benchmark::List1911,
    ];

    /// The year its count was good for.
    pub fn year(self) -> i32 {
        match self {
            Benchmark::Medieval => 1514,
            Benchmark::Collins => 1693,
            Benchmark::Georgian => 1753,
            Benchmark::List1831 => 1831,
            Benchmark::List1851 => 1851,
            Benchmark::List1911 => 1911,
        }
    }

    /// The first year nearer it than the date before.
    pub fn from(self) -> i32 {
        match (self as usize).checked_sub(1) {
            None => self.year(),
            Some(k) => (Self::ALL[k].year() + self.year()) / 2 + 1,
        }
    }

    /// How a tower of its time shows its light.
    pub fn era(self) -> Era {
        match self {
            Benchmark::Medieval => Era::Medieval,
            Benchmark::Collins | Benchmark::Georgian => Era::CoalFire,
            _ => Era::Lantern,
        }
    }
}

/// How a tower shows its light.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Era {
    /// A squat stone turret, as the monks and hermits who kept them built, a fire basket on top.
    Medieval,
    /// A plain stone or brick tower, coals burning in an open grate on its roof.
    CoalFire,
    /// A round tower with a gallery and a glazed lantern under a dome (from the Argand lamps
    /// and reflectors of the 1780s on).
    Lantern,
}

/// What carries a light.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// A tower on a headland, a beach or a rock in the sea.
    Tower,
    /// A small tower at a harbour's mouth or on its pier.
    Harbour,
    /// A moored ship with a lantern on its mast.
    Lightship,
}

impl Style {
    /// The ground `[length, width]` (m) that `towers` of it take.
    fn rect(self, towers: u8) -> [f64; 2] {
        let row = f64::from(towers.saturating_sub(1)) * PAIR_M;
        match self {
            // Room for the keepers' house and yard, and no wood close enough to hide the light.
            Style::Tower => [90.0 + row, 90.0],
            Style::Harbour => [14.0 + row, 14.0],
            Style::Lightship => [36.0, 12.0],
        }
    }
}

impl Style {
    /// How far (m) a light is kept from the drawn shore, and how far it may be moved to get
    /// there. A headland's tower has a yard round it, and follows its headland, which can be drawn
    /// 3 km short (Portland Bill). A harbour's stands at the water's edge, by its own town.
    fn shore_m(self) -> (f64, f64) {
        match self {
            Style::Harbour => (40.0, 1_000.0),
            Style::Tower | Style::Lightship => (150.0, 3_500.0),
        }
    }
}

/// One station of the survey.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    /// Its name, for the table's readers (never captioned).
    pub name: String,
    pub style: Style,
    /// `[lat, lon]`.
    pub anchor: [f64; 2],
    /// How many lights it showed at each [`Benchmark`].
    pub lights: [u8; 6],
    /// How far (nautical miles) its light was seen by night, by the lists of 1831, 1851 and 1911.
    #[serde(default)]
    pub range_nmi: [Option<f64>; 3],
    /// The lantern's height above the sea (ft) in 1831.
    #[serde(default)]
    pub lantern_ft: Option<f64>,
    /// The year it was built, where the survey gives one.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub built: Option<CalendarYear>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    licence: String,
    sources: Vec<String>,
    lights: Vec<Row>,
}

/// A light mapped today.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mapped {
    /// Its OpenStreetMap element.
    pub osm: String,
    /// `[lat, lon]`.
    pub at: [f64; 2],
}

/// The lights mapped today near the survey's stations.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Standing {
    pub version: u32,
    pub licence: String,
    pub sources: Vec<String>,
    /// The stations, less the lightships, that stand on a rock, a pier or a sandbank off the
    /// mapped shore. The rest stand on land.
    pub at_sea: Vec<String>,
    pub towers: Vec<Mapped>,
    pub vessels: Vec<Mapped>,
}

/// How many of each row's lights still stand: each light mapped today counts for the one
/// station of its kind nearest it, if that is within reach.
pub fn survivors(rows: &[Row], today: &Standing) -> Vec<u8> {
    let mut left = vec![0u8; rows.len()];
    for (mapped, afloat, reach) in [
        (&today.towers, false, TOWER_REACH_M),
        (&today.vessels, true, VESSEL_REACH_M),
    ] {
        for light in mapped {
            let near = rows
                .iter()
                .enumerate()
                .filter(|(_, r)| (r.style == Style::Lightship) == afloat)
                .map(|(k, r)| (k, distance_m(light.at, r.anchor)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((k, _)) = near.filter(|&(_, d)| d <= reach) {
                left[k] = left[k].saturating_add(1);
            }
        }
    }
    left
}

/// The place nearest `anchor` where a light of `style` stands clear of the drawn shore on its own
/// side, by `water`; on an islet too small for that, one that is just on it. Where there is none in
/// reach (a dock or a river the game doesn't draw, a rock far out), the light keeps its own. It
/// isn't moved onto one of `others`, the places of the other lights.
pub fn beside_the_shore(
    anchor: [f64; 2],
    style: Style,
    at_sea: bool,
    others: &[[f64; 2]],
    water: impl Fn([f64; 2]) -> bool,
) -> [f64; 2] {
    let (clear, reach) = style.shore_m();
    let fits = |at: [f64; 2], clear: f64| {
        water(at) == at_sea
            && (0..8).all(|k| water(off(at, clear, k, 8)) == at_sea)
            && (at == anchor || others.iter().all(|&o| distance_m(at, o) >= APART_M))
    };
    let nearest = |clear: f64| {
        (0..=(reach / SHORE_STEP_M) as u32)
            .flat_map(|ring| {
                // Places about 125 m apart round each ring.
                let of = if ring == 0 { 1 } else { 8 + 2 * ring };
                (0..of).map(move |k| off(anchor, f64::from(ring) * SHORE_STEP_M, k, of))
            })
            .find(|&at| fits(at, clear))
    };
    nearest(clear)
        .or_else(|| nearest(clear / 4.0))
        .unwrap_or(anchor)
}

/// The place `m` metres from `[lat, lon]` on the `k`th of `of` even bearings, from north.
fn off([lat, lon]: [f64; 2], m: f64, k: u32, of: u32) -> [f64; 2] {
    let (east, north) = (std::f64::consts::TAU * f64::from(k) / f64::from(of)).sin_cos();
    let degrees = (m / crate::region::frame::EARTH_RADIUS_M).to_degrees();
    [
        lat + north * degrees,
        lon + east * degrees / lat.to_radians().cos(),
    ]
}

/// Where each light is drawn: by the game's shore, on the side that `today` puts it.
fn places(rows: &[Row], today: &Standing) -> Vec<[f64; 2]> {
    let at_sea: std::collections::HashSet<_> = today.at_sea.iter().collect();
    let mut places: Vec<_> = rows.iter().map(|r| r.anchor).collect();
    for (i, r) in rows.iter().enumerate() {
        let sea = r.style == Style::Lightship || at_sea.contains(&r.id);
        let others = [&places[..i], &places[i + 1..]].concat();
        places[i] = beside_the_shore(r.anchor, r.style, sea, &others, drawn_water);
    }
    places
}

/// Whether the game's shore has water at `[lat, lon]`.
fn drawn_water([lat, lon]: [f64; 2]) -> bool {
    let dir = crate::geo::geo_to_render(crate::geo::latlon_to_geo(lat, lon));
    crate::hydrology::coastmask::surveyed_water(dir, SHORE_YEAR)
}

/// The distance (m) between two `[lat, lon]` points a few kilometres apart.
fn distance_m(a: [f64; 2], b: [f64; 2]) -> f64 {
    let north = (a[0] - b[0]).to_radians();
    let east = (a[1] - b[1]).to_radians() * a[0].to_radians().cos();
    north.hypot(east) * crate::region::frame::EARTH_RADIUS_M
}

/// Why the table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum LightsError {
    Malformed(String),
    Row(String, &'static str),
}

/// Parses and checks a table of lights: its rows and its sources.
pub fn parse(text: &str) -> Result<(Vec<Row>, Vec<String>), LightsError> {
    let file: File =
        serde_json::from_str(text).map_err(|e| LightsError::Malformed(e.to_string()))?;
    if file.licence.trim().is_empty() || file.sources.iter().all(|s| s.trim().is_empty()) {
        return Err(LightsError::Malformed("no licence or source".into()));
    }
    let mut ids = std::collections::HashSet::new();
    for r in &file.lights {
        let fresh = ids.insert(r.id.as_str());
        check(r, fresh).map_err(|why| LightsError::Row(r.id.clone(), why))?;
    }
    Ok((file.lights, file.sources))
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
    if !(49.0..=56.5).contains(&lat) || !(-7.5..=3.0).contains(&lon) {
        return Err("anchor off the coasts of England and Wales");
    }
    if r.lights.iter().all(|&n| n == 0) {
        return Err("never lit");
    }
    if r.range_nmi
        .iter()
        .flatten()
        .any(|v| !(0.0..=40.0).contains(v))
    {
        return Err("range out of range");
    }
    if r.lantern_ft.is_some_and(|v| !(1.0..=900.0).contains(&v)) {
        return Err("lantern height out of range");
    }
    let last_list = CalendarYear(Benchmark::List1911.year());
    if r.built.is_some_and(|y| y > last_list) {
        return Err("built after the survey's last list");
    }
    Ok(())
}

/// The year a light first counted at `b` starts to show: the year it was built, where that falls
/// between the date before and `b`, else the year `b` becomes the nearest date.
fn lit_from(r: &Row, b: Benchmark) -> CalendarYear {
    let before = (b as usize)
        .checked_sub(1)
        .map_or(i32::MIN, |k| Benchmark::ALL[k].year());
    match r.built {
        Some(y) if y.get() > before && y.get() <= b.year() => y,
        _ => CalendarYear(b.from()),
    }
}

/// The landmark entry a row draws as: a stage for each change in its lights, its lamp or its
/// range. Out, it is left out ([`State::Gone`]), unless it is a tower that is there still.
/// `left` is how many of its lights stand today ([`survivors`]).
pub fn entry(r: &Row, left: u8, sources: &[String]) -> Entry {
    let stage = |from: CalendarYear, state: State, params: Lighthouse, caption: &str| Stage {
        from,
        state,
        params: Params::Lighthouse(params),
        spots_m: None,
        caption: caption.into(),
        top_m: None,
        steam_m: Vec::new(),
        sources: sources.to_vec(),
    };
    let params = |b: Benchmark, lights: u8| Lighthouse {
        style: r.style,
        era: b.era(),
        lights: lights.clamp(1, MAX_TOWERS),
        // The lists begin with 1831's; the ranges with them.
        range_nmi: (b as usize)
            .checked_sub(Benchmark::List1831 as usize)
            .and_then(|k| r.range_nmi[k])
            .map(|v| v as f32),
        lantern_m: r.lantern_ft.map(|ft| (ft * 0.3048) as f32),
        seed: super::stadiums::seed_of(&r.id),
    };
    let mut stages: Vec<Stage> = Vec::new();
    let mut lit = false;
    // A tower that stands today is the last one the survey counts there, lit or not.
    let last = r.lights.iter().rposition(|&n| n > 0);
    let kept = |b: Benchmark| left > 0 && last.is_some_and(|k| b as usize > k);
    for (b, &n) in Benchmark::ALL.into_iter().zip(&r.lights) {
        if n > 0 {
            let p = params(b, n);
            let same = |s: &Stage| s.params == Params::Lighthouse(p.clone());
            if !lit {
                stages.push(stage(lit_from(r, b), State::Built, p, "lit"));
            } else if !stages.last().is_some_and(same) {
                stages.push(stage(CalendarYear(b.from()), State::Altered, p, "altered"));
            }
        } else if lit && kept(b) {
            break;
        } else if lit {
            let p = params(b, 1);
            stages.push(stage(CalendarYear(b.from()), State::Gone, p, "out"));
        }
        lit = n > 0;
    }
    let shown = last.map_or(0, |k| r.lights[k]).min(MAX_TOWERS);
    if lit && left < shown {
        let state = if left == 0 {
            State::Gone
        } else {
            State::Altered
        };
        let at = last.map_or(Benchmark::List1911, |k| Benchmark::ALL[k]);
        stages.push(stage(
            CalendarYear(LOST_BY),
            state,
            params(at, left),
            "after 1911",
        ));
    }
    let towers = r.lights.iter().copied().max().unwrap_or(1).min(MAX_TOWERS);
    Entry {
        id: format!("light-{}", r.id),
        outside_city: false,
        rank: GENERIC_RANK,
        group: GROUP.into(),
        name: r.name.clone(),
        category: "lighthouse".into(),
        anchor: r.anchor,
        yaw_deg: f64::from(super::stadiums::seed_of(&r.id) % 180),
        footprint: Footprint {
            rect: r.style.rect(towers),
            clear_m: None,
            spots_m: None,
        },
        // The model stands on the sea or on the drawn land, whichever it finds.
        ground: Ground {
            kind: GroundKind::Fixed,
            shoulder_m: 0.0,
            height_m: Some(0.0),
            walled: false,
            // A keepers' yard is grass; without this a town's would be bare soil.
            lawn: r.style == Style::Tower,
            inland_until: None,
            halls_m: 0.0,
            cut_m: 0.0,
        },
        tier: 2,
        kind: Kind::Schematic,
        stages,
        part_of: None,
        precinct: None,
        ruins: None,
        relief: None,
    }
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("landmarks/lighthouses/lights.json")
}

/// The shipped lights of today.
pub fn shipped_standing() -> Standing {
    serde_json::from_str(crate::packed::packed_text!(
        "landmarks/lighthouses/standing.json"
    ))
    .expect("the shipped lights of today parse")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    let (rows, sources) = parse(shipped_text()).expect("the shipped lights validate");
    let today = shipped_standing();
    let left = survivors(&rows, &today);
    let places = places(&rows, &today);
    let sources = [sources, today.sources].concat();
    // A named landmark covers a light by where it really stands, and by where it is drawn.
    let uncovered = |e: &Entry| !covered_by(e, table::shipped());
    table::Table {
        version: 1,
        entries: rows
            .iter()
            .zip(left)
            .zip(places)
            .map(|((r, left), place)| (entry(r, left, &sources), place))
            .filter(|(e, _)| uncovered(e))
            .map(|(e, anchor)| Entry { anchor, ..e })
            .filter(uncovered)
            .collect(),
    }
});

/// The shipped lights as landmark entries, less those a named landmark covers.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is one of the survey's lights.
pub fn is_generic(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

#[cfg(test)]
#[path = "lighthouses_tests.rs"]
mod tests;
