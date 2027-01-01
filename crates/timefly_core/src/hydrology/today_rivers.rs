//! Hybrid modern courses: HydroRIVERS ≥20 m³/s in Africa, South America and Eurasia,
//! with curated exceptions and Natural Earth elsewhere. See tools/bakers/hybrid.
//! Eras through [`HYBRID_UNTIL_BP`] burn that table; older ones burn the curated baseline
//! (Natural Earth, which every past course is fitted to) with the hybrid's small courses
//! ([`past_table_json`]).
//!
//! Where the terrain is today's ([`NodeSource::todays_terrain`](super::NodeSource)), the pass
//! burns each course into its routing after the straits: along the course's nodes
//! ([`today_river_nodes`]), upstream first, the level is the running minimum of the era's own
//! node elevations (a node within reach of a mapped lake reads at least its surface:
//! `lake_surface_near`), and the node routes at `level − TODAY_RIVER_BURN_M`
//! ([`TODAY_RIVER_BURN_M`](super::params::TODAY_RIVER_BURN_M)), chained over every course so
//! each falls toward its end (`BurntNodes`); routing drains each interior node to its course
//! successor (`route`'s course order). The river graph's bed there is
//! the level itself, so the regions carve no trench; the flats, the climate and the lakes read the
//! burnt surface, as routing did, so every basin agrees with its own spill. Without it the lattice routes rivers across
//! flat plains by its own lines: the lower Indus ran about 90 km east of its course through the
//! Sindh (Task 11's reality check).
//!
//! The time-boxed pass reads it one river at a time
//! ([`TodayRiverReader`]) and finds each course's nodes in blocks ([`RiverNodes`]).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::OnceLock;

use bevy_math::DVec3;
use serde_json::Value;

use super::course_floor::shipped_course_floors;
use super::course_seats::{self, Seat};
use super::gorges::Gorge;
use super::params::{DEPRESSION_EPS_M, HYDRO_RECENT_N, TODAY_RIVER_BURN_M};
use super::surveyed_reaches;
use super::{CubeLattice, HydroGraph, MappedLake, NodeSource};
use crate::deep_time::{CalendarYear, PRESENT_YEAR_CE, YearCe, YearsBp};
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use crate::table_read::{Fault, ReadError, list, rows, text};

/// The shipped table's JSON.
pub fn today_rivers_json() -> &'static str {
    crate::packed::packed_text!("hydrology/rivers_hybrid.json")
}

/// The last age (years BP) whose eras burn the modern hybrid table ([`uses_hybrid`]).
pub(super) const HYBRID_UNTIL_BP: YearsBp = YearsBp(250.0);

/// Reuse surveyed geography through 250 years BP. Modern engineered
/// diversions and reservoir rules keep their own present-day gate.
pub(super) fn uses_hybrid(age: YearsBp) -> bool {
    age <= HYBRID_UNTIL_BP
}

/// The curated baseline's JSON: Natural Earth's courses, which every past course is fitted
/// to ([`small_courses`] adds the small ones for the past eras).
fn curated_json() -> &'static str {
    crate::packed::packed_text!("hydrology/rivers_today.json")
}

/// The curated baseline, parsed once (the surveyed reaches spliced in).
fn curated_rivers() -> &'static [TodayRiver] {
    static BASE: OnceLock<Vec<TodayRiver>> = OnceLock::new();
    BASE.get_or_init(|| parse_today_rivers(curated_json()).expect("curated historical baseline"))
}

/// The courses the eras older than [`HYBRID_UNTIL_BP`] burn: the curated baseline, then
/// [`small_courses`]. Built once.
pub(super) fn historical_rivers() -> &'static [TodayRiver] {
    static BASE: OnceLock<Vec<TodayRiver>> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut all = curated_rivers().to_vec();
        all.extend_from_slice(small_courses());
        all
    })
}

/// How near (km, straight through the Earth) a small course's points may come to the curated
/// baseline's courses or to a past course before the past eras' table cuts the edge between them
/// ([`small_course_rule`]): the hybrid's own merge rule (`tools/bakers/hybrid/combine.py`).
pub const SMALL_COURSE_CLEAR_KM: f64 = 12.0;

/// The largest share of a small course's edges [`small_course_pieces`] may cut and still keep its
/// rest.
pub const SMALL_COURSE_MAX_CUT: f64 = 0.5;

/// The protected lines are filled in to points this far apart (degrees of latitude or
/// longitude) before the [`SMALL_COURSE_CLEAR_KM`] test, as the hybrid's merge does.
const SMALL_COURSE_FILL_DEG: f64 = 0.02;

/// The shipped small courses' bytes ([`SmallCourses`]).
pub fn small_courses_bytes() -> &'static [u8] {
    include_bytes!("../../../../data/hydrology/small_courses.bin")
}

/// The past eras' small courses (2026-12-21): stretches of the hybrid table's HydroRIVERS
/// reaches of 20 m³/s and more, which the eras older than [`HYBRID_UNTIL_BP`] burn after the
/// curated baseline ([`small_course_rule`]). Before them the past eras burned the baseline alone,
/// so the lattice drew every smaller river along its 10 km links: straight chords across plains
/// (the North China Plain by Xuzhou at 1200–1526). Small valleys barely move in the Holocene;
/// the large rivers that did keep their curated and dated courses.
///
/// **The data.** `data/hydrology/small_courses.bin`, written by `hybrid_terrain DIR
/// --historical` (it bakes the past eras' floors and ridged steps against the same table).
/// Little-endian: `"TFSMALL1"`, `stamp: u64` ([`small_course_stamp`] of the tables it was cut
/// from; a test fails when it is stale), `count: u32`, then `count` stretches, each as three
/// unsigned LEB128 numbers: its hybrid course's index (as [`TodayRiverReader::raw`] reads the
/// table) less the one before's (the first less 0), its first point's index, and its point
/// count less 2. Ordered by course, then first point.
#[derive(Clone, Debug, PartialEq)]
pub struct SmallCourses {
    pub stamp: u64,
    /// `(hybrid course, first point, last point)`.
    pub stretches: Vec<(u32, u32, u32)>,
}

const SMALL_MAGIC: &[u8; 8] = b"TFSMALL1";

fn leb128(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn read_leb128(bytes: &[u8], at: &mut usize) -> Result<u32, Fault> {
    let mut v: u64 = 0;
    for shift in (0..35).step_by(7) {
        let b = *bytes.get(*at).ok_or(Fault::Truncated { at: *at })?;
        *at += 1;
        v |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return u32::try_from(v).map_err(|_| Fault::rule("number too large"));
        }
    }
    Err(Fault::rule("number too long"))
}

impl SmallCourses {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = SMALL_MAGIC.to_vec();
        out.extend_from_slice(&self.stamp.to_le_bytes());
        out.extend_from_slice(&(self.stretches.len() as u32).to_le_bytes());
        let mut last = 0;
        for &(course, first, end) in &self.stretches {
            leb128(&mut out, course - last);
            leb128(&mut out, first);
            leb128(&mut out, end - first - 1);
            last = course;
        }
        out
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, ReadError> {
        if bytes.len() < 20 || &bytes[..8] != SMALL_MAGIC {
            return Err(Fault::Header("small-courses").into());
        }
        let stamp = u64::from_le_bytes(bytes[8..16].try_into().expect("8 bytes"));
        let count = u32::from_le_bytes(bytes[16..20].try_into().expect("4 bytes"));
        let mut at = 20;
        let mut course = 0u32;
        let mut stretches = Vec::with_capacity(count as usize);
        for _ in 0..count {
            course = course
                .checked_add(read_leb128(bytes, &mut at)?)
                .ok_or(Fault::rule("course overflows"))?;
            let first = read_leb128(bytes, &mut at)?;
            let end = first
                .checked_add(read_leb128(bytes, &mut at)? + 1)
                .ok_or(Fault::rule("point overflows"))?;
            stretches.push((course, first, end));
        }
        if at != bytes.len() {
            return Err(Fault::Length {
                found: bytes.len(),
                expected: at,
            }
            .into());
        }
        Ok(Self { stamp, stretches })
    }
}

/// FNV-1a over the tables the small courses are cut from: the curated baseline, the hybrid
/// and the past courses, then the lake map, the canal lakes and the listed reservoirs whose
/// lakes cut them ([`off_mapped_lakes`]), in that order.
pub fn small_course_stamp() -> u64 {
    use super::lakemap::{CANAL_LAKES_JSON, LAKE_MAP, RESERVOIR_LAKES, RESERVOIR_LAKES_JSON};
    [
        curated_json().as_bytes(),
        today_rivers_json().as_bytes(),
        past_rivers_json().as_bytes(),
        LAKE_MAP,
        CANAL_LAKES_JSON.as_bytes(),
        RESERVOIR_LAKES,
        RESERVOIR_LAKES_JSON.as_bytes(),
    ]
    .iter()
    .flat_map(|t| t.iter().copied())
    .fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The shipped stretches as courses, built once: each a stretch of its hybrid course's points
/// as the table holds them, through the surveyed reaches and the dams' canyons on it.
pub fn small_courses() -> &'static [TodayRiver] {
    static SMALL: OnceLock<Vec<TodayRiver>> = OnceLock::new();
    SMALL.get_or_init(|| {
        let index = SmallCourses::parse(small_courses_bytes()).expect("the small courses parse");
        courses_of(&index.stretches)
            .into_iter()
            .map(through_surveys)
            .collect()
    })
}

/// `stretches` of the hybrid table's courses (read raw) as courses.
fn courses_of(stretches: &[(u32, u32, u32)]) -> Vec<TodayRiver> {
    let mut reader = TodayRiverReader::raw(today_rivers_json());
    let mut out = Vec::with_capacity(stretches.len());
    let mut at = 0u32;
    let mut current = reader.next_river().expect("the shipped rivers parse");
    for &(course, first, end) in stretches {
        while at < course {
            current = reader.next_river().expect("the shipped rivers parse");
            at += 1;
        }
        let r = current.as_ref().expect("a small course's hybrid course");
        out.push(stretch_of(r, first, end));
    }
    out
}

/// Points `first..=end` of the hybrid course `r`.
fn stretch_of(r: &TodayRiver, first: u32, end: u32) -> TodayRiver {
    TodayRiver {
        points: r.points[first as usize..=end as usize].to_vec(),
        ..r.clone()
    }
}

/// `small`, a small course as the table holds it, through the surveyed reaches and the dams'
/// canyons on it, as [`TodayRiverReader::new`] reads a course.
fn through_surveys(mut small: TodayRiver) -> TodayRiver {
    surveyed_reaches::splice(&mut small.points, surveyed_reaches::all());
    small
}

/// The small courses by the rule (what `small_courses.bin` holds): every hybrid course that is
/// unnamed, of scalerank 8 and not a course of the curated baseline (HydroRIVERS' reaches, as
/// read raw), cut by [`small_course_pieces`] against the baseline's courses and every past
/// course and at the shores of mapped lakes ([`off_mapped_lakes`]).
pub fn small_course_rule() -> SmallCourses {
    let curated = rivers_past_canyons(curated_json()).expect("the shipped rivers parse");
    let mut protected: Vec<&[(f64, f64)]> = Vec::new();
    protected.extend(curated.iter().map(|r| r.points.as_slice()));
    protected.extend(
        shipped_past_rivers()
            .iter()
            .map(|p| p.river.points.as_slice()),
    );
    let mut raw = TodayRiverReader::raw(curated_json());
    let mut own = std::collections::HashSet::new();
    while let Some(r) = raw.next_river().expect("the curated rivers parse") {
        own.insert(point_bits(&r.points));
    }
    let mut reader = TodayRiverReader::raw(today_rivers_json());
    let mut courses = Vec::new();
    let mut index = Vec::new();
    let mut k = 0u32;
    while let Some(r) = reader.next_river().expect("the shipped rivers parse") {
        if r.name.is_empty() && r.scalerank == 8 && !own.contains(&point_bits(&r.points)) {
            courses.push(r);
            index.push(k);
        }
        k += 1;
    }
    let lattice = CubeLattice {
        n: super::params::HYDRO_RECENT_N,
    };
    let stretches = small_course_pieces(&courses, &protected)
        .into_iter()
        .flat_map(|(c, first, end)| {
            let k = index[c];
            off_mapped_lakes(&courses[c].points, first, end, |p| {
                on_a_mapped_lake(&lattice, p, None)
            })
            .into_iter()
            .map(move |(first, end)| (k, first as u32, end as u32))
        })
        .collect();
    SmallCourses {
        stamp: small_course_stamp(),
        stretches,
    }
}

/// The runs of points `first..=end` of `points` that `on_lake` leaves dry, as
/// `(first, end)`, each of two points or more. HydroRIVERS runs a lake's feeders on through
/// the lake to its outlet or centre, and a course burns its nodes [`TODAY_RIVER_BURN_M`] below
/// the lake's surface: the burn dug a trench through the lake bed and a closed basin's lake
/// shrank into it (Lake Urmia, 4,644 km² to 812 at 1 ka, 2026-12-21). A small course stops at
/// the shore, as Natural Earth's do.
pub fn off_mapped_lakes(
    points: &[(f64, f64)],
    first: usize,
    end: usize,
    mut on_lake: impl FnMut((f64, f64)) -> bool,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut run: Option<usize> = None;
    for (j, &p) in points.iter().enumerate().take(end + 1).skip(first) {
        let wet = on_lake(p);
        match (run, wet) {
            (None, false) => run = Some(j),
            (Some(a), true) => {
                if j - 1 > a {
                    out.push((a, j - 1));
                }
                run = None;
            }
            _ => {}
        }
    }
    if let Some(a) = run.filter(|&a| end > a) {
        out.push((a, end));
    }
    out
}

/// Whether the node of `lattice` nearest `(lat, lon)` holds a lake of the shipped map, as the
/// pass reads it ([`super::SnapshotSource`]'s `mapped`): not a lake a listed reservoir replaces
/// (dry before its dam), and a canal's only when its canal filled it by `filled_by` (never
/// without: the past eras' small courses run on through a basin a canal later flooded).
fn on_a_mapped_lake(
    lattice: &CubeLattice,
    (lat, lon): (f64, f64),
    filled_by: Option<CalendarYear>,
) -> bool {
    use super::lakemap::{canal_lake_year, shipped_lake_map, shipped_reservoir_lakes};
    let v = lattice.nearest(geo_to_render(latlon_to_geo(lat, lon)));
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(lattice.dir(v)));
    let listed = shipped_reservoir_lakes();
    let replaced = listed
        .reservoir_at(lat, lon)
        .is_some_and(|r| listed.lake(r).replaces_lake_map);
    !replaced
        && shipped_lake_map().lake_at(lat, lon).is_some_and(|id| {
            canal_lake_year(id).is_none_or(|y| filled_by.is_some_and(|by| y <= by))
        })
}

/// The hybrid table `json` (one course per line, as `tools/bakers/hybrid/combine.py` writes it)
/// with each unnamed course (HydroRIVERS') stopped at the shores of the lake map's lakes
/// ([`off_mapped_lakes`]; a canal's lake where its canal had filled it by the first hybrid era,
/// [`HYBRID_UNTIL_BP`]), and the number of courses it cut. Each piece keeps the course's other
/// fields and its points as written. HydroRIVERS runs a lake's feeders on through the lake, and
/// the burn routes every course node [`TODAY_RIVER_BURN_M`] below the lake's surface: the
/// trench drained the lakes the past eras size by their basins (Weishan Lake was dry at 1776,
/// 2026-12-21). Cutting a cut table changes nothing.
pub fn hybrid_cut_at_lakes(json: &str) -> (String, usize) {
    let lattice = CubeLattice {
        n: super::params::HYDRO_RECENT_N,
    };
    let first = HYBRID_UNTIL_BP.year();
    let mut out = String::with_capacity(json.len());
    let mut cut = 0;
    for line in json.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', ',']);
        let course = body
            .starts_with("{\"name\":\"\",")
            .then(|| body.split_once("\"points\":[["))
            .flatten();
        let Some((head, rest)) = course else {
            out.push_str(line);
            continue;
        };
        let inner = rest
            .strip_suffix("]]}")
            .expect("a course line ends its points");
        let tokens: Vec<&str> = inner.split("],[").collect();
        let points: Vec<(f64, f64)> = tokens
            .iter()
            .map(|t| {
                let (a, b) = t.split_once(',').expect("a point is lat,lon");
                (
                    a.parse().expect("a latitude"),
                    b.parse().expect("a longitude"),
                )
            })
            .collect();
        let runs = off_mapped_lakes(&points, 0, points.len() - 1, |p| {
            on_a_mapped_lake(&lattice, p, Some(first))
        });
        if runs == [(0, points.len() - 1)] {
            out.push_str(line);
            continue;
        }
        cut += 1;
        let tail = &line[body.len()..];
        let pieces: Vec<String> = runs
            .iter()
            .map(|&(a, b)| format!("{head}\"points\":[[{}]]}}", tokens[a..=b].join("],[")))
            .collect();
        if pieces.is_empty() {
            // A course wholly in a lake: drop it, and the comma before it if it was the last.
            if !tail.contains(',') && out.ends_with(",\n") {
                out.truncate(out.len() - 2);
                out.push('\n');
            }
            continue;
        }
        out.push_str(&pieces.join(",\n"));
        out.push_str(tail);
    }
    (out, cut)
}

/// The past eras' table as JSON, for baking its floors and ridged steps and for their stamps:
/// the curated baseline's JSON with the courses of `small` added at the end of its array.
pub fn past_table_json_of(small: &SmallCourses) -> String {
    with_courses(curated_json(), &courses_of(&small.stretches))
}

/// [`past_table_json_of`] the shipped small courses, built once.
pub fn past_table_json() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        past_table_json_of(&SmallCourses::parse(small_courses_bytes()).expect("small courses"))
    })
}

fn point_bits(points: &[(f64, f64)]) -> Vec<[u64; 2]> {
    points
        .iter()
        .map(|p| [p.0.to_bits(), p.1.to_bits()])
        .collect()
}

/// A (lat, lon) point on a sphere of the Earth's mean radius (km).
fn earth_km(p: (f64, f64)) -> [f64; 3] {
    let (lat, lon) = (p.0.to_radians(), p.1.to_radians());
    let r = 6371.0;
    [
        r * lat.cos() * lon.cos(),
        r * lat.cos() * lon.sin(),
        r * lat.sin(),
    ]
}

/// The stretches `(course, first point, last point)` of `courses` left once every edge whose two
/// points both lie within [`SMALL_COURSE_CLEAR_KM`] of a point of `protected` (its lines filled
/// in every [`SMALL_COURSE_FILL_DEG`]) is cut out; a stretch needs two points. A course joining
/// a protected line keeps the first point inside its corridor, so it still reaches the river.
/// A course with more than [`SMALL_COURSE_MAX_CUT`] of its edges cut is a protected river
/// mapped again and is left out whole: the hybrid maps the Yellow River by HydroRIVERS, and
/// its stretch over the delta built since 1855 would have run to today's mouth in 1200.
pub fn small_course_pieces(
    courses: &[TodayRiver],
    protected: &[&[(f64, f64)]],
) -> Vec<(usize, usize, usize)> {
    let cell = |p: [f64; 3]| p.map(|c| (c / SMALL_COURSE_CLEAR_KM).floor() as i32);
    let mut grid: HashMap<[i32; 3], Vec<[f64; 3]>> = HashMap::new();
    for line in protected {
        for (k, &a) in line.iter().enumerate() {
            let b = line.get(k + 1).copied().unwrap_or(a);
            let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) / SMALL_COURSE_FILL_DEG)
                .ceil()
                .max(1.0) as usize;
            let last = if k + 1 == line.len() { 1 } else { steps };
            for i in 0..last {
                let t = i as f64 / steps as f64;
                let p = earth_km((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                grid.entry(cell(p)).or_default().push(p);
            }
        }
    }
    let clear2 = SMALL_COURSE_CLEAR_KM * SMALL_COURSE_CLEAR_KM;
    let near = |p: (f64, f64)| {
        let q = earth_km(p);
        let c = cell(q);
        (-1..=1).any(|i| {
            (-1..=1).any(|j| {
                (-1..=1).any(|k| {
                    grid.get(&[c[0] + i, c[1] + j, c[2] + k]).is_some_and(|v| {
                        v.iter().any(|o| {
                            (0..3).map(|d| (o[d] - q[d]) * (o[d] - q[d])).sum::<f64>() < clear2
                        })
                    })
                })
            })
        })
    };
    let mut out = Vec::new();
    for (c, r) in courses.iter().enumerate() {
        let p = &r.points;
        let close: Vec<bool> = p.iter().map(|&q| near(q)).collect();
        let cut = close.windows(2).filter(|w| w[0] && w[1]).count();
        if cut as f64 > SMALL_COURSE_MAX_CUT * (p.len() - 1) as f64 {
            continue;
        }
        let mut start = 0;
        for j in 0..p.len().saturating_sub(1) {
            if close[j] && close[j + 1] {
                if j > start {
                    out.push((c, start, j));
                }
                start = j + 1;
            }
        }
        if start + 1 < p.len() {
            out.push((c, start, p.len() - 1));
        }
    }
    out
}

/// `json` (a table: `{ …, "rivers": [ … ] }`, the array closed by its last `]`) with `courses`
/// added at the end of its array.
fn with_courses(json: &str, courses: &[TodayRiver]) -> String {
    use std::fmt::Write;
    let close = json.rfind(']').expect("a table's rivers array");
    let mut out = String::with_capacity(json.len() + courses.len() * 400);
    out.push_str(json[..close].trim_end());
    for r in courses {
        let name = serde_json::to_string(&r.name).expect("a name serialises");
        write!(
            out,
            ",\n{{\"name\":{name},\"scalerank\":{},\"points\":[",
            r.scalerank
        )
        .expect("writing to a String");
        for (k, (lat, lon)) in r.points.iter().enumerate() {
            let sep = if k == 0 { "" } else { "," };
            write!(out, "{sep}[{lat},{lon}]").expect("writing to a String");
        }
        out.push_str("]}");
    }
    out.push('\n');
    out.push_str(&json[close..]);
    out
}

/// One course: its name (empty where Natural Earth gives none) and its centreline (lat, lon
/// degrees), upstream first.
#[derive(Clone, Debug, PartialEq)]
pub struct TodayRiver {
    pub name: String,
    pub scalerank: u8,
    pub points: Vec<(f64, f64)>,
}

/// A river of the table as [`TodayRiverReader`] reads it: straight into its numbers, in a third
/// of the time a JSON value of every point takes (the table holds 600,000).
#[derive(serde::Deserialize)]
struct Row {
    name: String,
    scalerank: f64,
    points: Vec<(f64, f64)>,
}

impl Row {
    /// The river, unless a value is out of its range ([`river_from`] says which).
    fn river(mut self) -> Option<TodayRiver> {
        let placed = |&(lat, lon): &(f64, f64)| {
            (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
        };
        let ranked = (0.0..=255.0).contains(&self.scalerank) && self.scalerank.fract() == 0.0;
        let fits = ranked && self.points.len() >= 2 && self.points.iter().all(placed);
        self.points.shrink_to_fit();
        fits.then_some(TodayRiver {
            name: self.name,
            scalerank: self.scalerank as u8,
            points: self.points,
        })
    }
}

/// A river of the table from its JSON object, or what is wrong with it.
fn river_from(r: &Value) -> Result<TodayRiver, Fault> {
    let name = text(r, "name")?.to_owned();
    let scalerank = r["scalerank"]
        .as_f64()
        .filter(|r| (0.0..=255.0).contains(r) && r.fract() == 0.0)
        .ok_or(Fault::Missing("scalerank"))? as u8;
    let points = list(r, "points")?
        .iter()
        .map(
            |p| match (p.as_array().map(Vec::len), p[0].as_f64(), p[1].as_f64()) {
                (Some(2), Some(lat), Some(lon))
                    if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) =>
                {
                    Ok((lat, lon))
                }
                _ => Err(Fault::rule(format!("bad point {p}"))),
            },
        )
        .collect::<Result<Vec<_>, _>>()?;
    if points.len() < 2 {
        return Err(Fault::rule("needs two points"));
    }
    Ok(TodayRiver {
        name,
        scalerank,
        points,
    })
}

/// Reads a table's rivers one at a time: the top-level `"rivers"` array, element by element,
/// each with the shipped surveyed reaches spliced in ([`super::surveyed_reaches`]). It does not
/// check the rest of the document ([`parse_today_rivers`] does).
pub struct TodayRiverReader<'a> {
    text: &'a str,
    /// Which surveyed reaches are spliced in.
    splice: Splice,
    /// Where the next element starts, once the array is found.
    pos: Option<usize>,
    done: bool,
    count: usize,
}

/// The surveyed reaches a reader splices into its courses.
#[derive(Clone, Copy, PartialEq)]
enum Splice {
    None,
    /// The shipped reaches alone, as the small courses were cut against
    /// ([`small_course_rule`]).
    Shipped,
    /// Those and the dams' canyons.
    All,
}

impl<'a> TodayRiverReader<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            splice: Splice::All,
            ..Self::raw(text)
        }
    }

    /// A reader of the courses as the table holds them, without the surveyed reaches.
    pub fn raw(text: &'a str) -> Self {
        Self {
            text,
            splice: Splice::None,
            pos: None,
            done: false,
            count: 0,
        }
    }

    fn skip_ws(&self, mut at: usize) -> usize {
        let bytes = self.text.as_bytes();
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        at
    }

    /// The position after the `[` of the `"rivers"` array. A JSON string cannot hold an
    /// unescaped `"`, so `"rivers"` followed by `:` is a key.
    fn find_array(&self) -> Result<usize, Fault> {
        let bytes = self.text.as_bytes();
        let mut from = 0;
        while let Some(k) = self.text[from..].find("\"rivers\"") {
            let at = self.skip_ws(from + k + "\"rivers\"".len());
            if bytes.get(at) == Some(&b':') {
                let at = self.skip_ws(at + 1);
                return if bytes.get(at) == Some(&b'[') {
                    Ok(at + 1)
                } else {
                    Err(Fault::Missing("rivers"))
                };
            }
            from += k + 1;
        }
        Err(Fault::Missing("rivers"))
    }

    /// The next river, or `None` after the last.
    pub fn next_river(&mut self) -> Result<Option<TodayRiver>, ReadError> {
        if self.done {
            return Ok(None);
        }
        let pos = match self.pos {
            Some(p) => p,
            None => {
                let p = self.skip_ws(self.find_array()?);
                if self.text.as_bytes().get(p) == Some(&b']') {
                    self.done = true;
                    return Ok(None);
                }
                p
            }
        };
        let text = &self.text[pos..];
        let mut rows = serde_json::Deserializer::from_str(text).into_iter::<Row>();
        let row = format!("river {}", self.count);
        let (mut river, read) = match rows.next().and_then(Result::ok).and_then(Row::river) {
            Some(river) => (river, rows.byte_offset()),
            None => {
                let mut values = serde_json::Deserializer::from_str(text).into_iter::<Value>();
                let river = values
                    .next()
                    .ok_or(Fault::Truncated { at: pos })
                    .and_then(|v| v.map_err(Fault::Json))
                    .and_then(|v| river_from(&v))
                    .map_err(|f| f.at(&row))?;
                (river, values.byte_offset())
            }
        };
        // A surveyed reach replaces the mapped course through a landmark city.
        match self.splice {
            Splice::None => {}
            Splice::Shipped => {
                surveyed_reaches::splice(&mut river.points, surveyed_reaches::shipped());
            }
            Splice::All => {
                surveyed_reaches::splice(&mut river.points, surveyed_reaches::all());
            }
        }
        self.count += 1;
        let at = self.skip_ws(pos + read);
        match self.text.as_bytes().get(at) {
            Some(b',') => self.pos = Some(self.skip_ws(at + 1)),
            Some(b']') => self.done = true,
            _ => return Err(Fault::rule("no ',' or ']' after it").at(row)),
        }
        Ok(Some(river))
    }
}

/// Parses `{ "comment", "source", "rivers": [{ "name", "scalerank", "points": [[lat, lon], …]
/// }] }`, checking the whole document.
pub fn parse_today_rivers(json: &str) -> Result<Vec<TodayRiver>, ReadError> {
    let v: Value = serde_json::from_str(json)?;
    let want = list(&v, "rivers")?.len();
    let mut reader = TodayRiverReader::new(json);
    let mut out = Vec::with_capacity(want);
    while let Some(river) = reader.next_river()? {
        out.push(river);
    }
    if out.len() != want {
        return Err(
            Fault::Mismatch(format!("read {} rivers, the table holds {want}", out.len())).into(),
        );
    }
    Ok(out)
}

/// The rivers of `json` as mapped past the dams' canyons, with the shipped reaches alone (for the
/// bakes that compare the two).
pub fn rivers_past_canyons(json: &str) -> Result<Vec<TodayRiver>, ReadError> {
    let mut reader = TodayRiverReader {
        splice: Splice::Shipped,
        ..TodayRiverReader::raw(json)
    };
    std::iter::from_fn(|| reader.next_river().transpose()).collect()
}

/// The shipped table, parsed once. Its tests guarantee it parses.
pub fn shipped_today_rivers() -> &'static [TodayRiver] {
    static RIVERS: OnceLock<Vec<TodayRiver>> = OnceLock::new();
    RIVERS.get_or_init(|| {
        // Validate the full document in tests. Avoid building a second, JSON-shaped
        // copy of half a million vertices when first creating the spatial index.
        let mut reader = TodayRiverReader::new(today_rivers_json());
        let mut rivers = Vec::new();
        while let Some(river) = reader.next_river().expect("the shipped rivers parse") {
            rivers.push(river);
        }
        rivers
    })
}

/// The shipped past courses' JSON (`data/hydrology/rivers_past.json`).
pub fn past_rivers_json() -> &'static str {
    crate::packed::packed_text!("hydrology/rivers_past.json")
}

/// A course that ran only for a span of the past: a river's bed since abandoned, or a channel
/// since dried, such as the Ravi beside Harappa or the Hakra through Cholistan. Where the terrain
/// is today's, a pass whose age falls in its span burns it: a whole course after today's, or a
/// [`detour`](Self::detour) in place of the stretch of today's course it bypasses.
#[derive(Clone, Debug, PartialEq)]
pub struct PastRiver {
    /// The course; a detour's first and last points lie on today's course ([`DetourPlan`]).
    pub river: TodayRiver,
    /// Its span, in years before the present: the oldest age first.
    pub span: (YearsBp, YearsBp),
    /// Whether it is a detour of today's course: during its span that course runs from where
    /// this one's first point lies along this one's points, to where its last point lies (or to
    /// the sea: [`mouth`](Self::mouth)). Each table of today's courses the span reaches fits it
    /// its own way ([`resolve`](Self::resolve)).
    pub detour: bool,
    /// Whether a detour runs to its own mouth: it rejoins nothing, and today's course below
    /// where it leaves runs dry (`"mouth"`, false when absent), as the Yellow River's lower
    /// course to the Bohai did while the river ran to the Yellow Sea.
    pub mouth: bool,
    /// Whether a detour runs from its own head: it leaves nothing, and today's course above
    /// where it rejoins runs dry (`"head"`, false when absent), as the Churchill came down over
    /// its falls until 1971, where today's course is the branch south of them.
    pub head: bool,
    /// Today's courses of other names that run dry during a detour's span: channels of the
    /// course it bypasses that the river cut later (`"dries"`, none when absent).
    pub dries: Vec<String>,
    /// The share of its parent's water a whole course took where it left it (`"share"`, none
    /// when absent): a distributary of its era, such as the Nile's Pelusiac branch beside the
    /// Damietta, whose first point is a point of today's course it left ([`era_offtakes`]).
    pub share: Option<f32>,
}

/// A piece of today's course, by its first and last points.
pub type PieceKey = [(f64, f64); 2];

fn piece_key(r: &TodayRiver) -> Option<PieceKey> {
    Some([*r.points.first()?, *r.points.last()?])
}

/// How a detour fits one table of today's courses ([`PastRiver::resolve`]).
#[derive(Clone, Debug, PartialEq)]
pub struct DetourPlan {
    /// The piece the detour leaves, and its point the course runs to before the detour; no
    /// point for a detour from its own head, which takes the start of the piece it rejoins.
    pub leaves: (PieceKey, Option<usize>),
    /// The pieces downstream of it that the detour bypasses, left out whole.
    pub bypassed: Vec<PieceKey>,
    /// The piece the detour rejoins (the leaving piece itself where one piece holds both ends),
    /// and its point the course runs on from; none for a detour to its own mouth.
    pub rejoins: Option<(PieceKey, usize)>,
}

/// How near (degrees) one piece of today's course ends to the start of the next, for a detour to
/// follow the river from piece to piece: the Euphrates' pieces meet within 0.004° (400 m).
const PIECE_JOIN_DEG: f64 = 0.01;

/// How far (km) a detour's end may lie from today's course where no point of that course is the
/// end itself: the modern hybrid table draws the rivers on other points than the curated one,
/// and Natural Earth's Yellow River passes 4.3 km from the 1855 breach at Tongwaxiang.
const DETOUR_END_KM: f64 = 6.0;

/// The distance (km) between two (lat, lon) points, on a flat patch at the first's latitude.
fn patch_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = (b.1 - a.1) * a.0.to_radians().cos();
    111.2 * (dx * dx + (b.0 - a.0) * (b.0 - a.0)).sqrt()
}

/// Where `at` lies on today's courses in `table`: a course named `name` holding it among the
/// points `allowed` lets through (by index and count), else that course's nearest point within
/// [`DETOUR_END_KM`], else the nearest point of an unnamed course (the hybrid's HydroRIVERS
/// courses carry no names) within that.
fn detour_end<'a>(
    table: &'a [TodayRiver],
    name: &str,
    at: (f64, f64),
    allowed: impl Fn(usize, usize) -> bool,
) -> Option<(&'a TodayRiver, usize)> {
    let named = || table.iter().filter(|r| r.name == name);
    if let Some(hit) = named().find_map(|r| {
        r.points
            .iter()
            .enumerate()
            .position(|(k, p)| *p == at && allowed(k, r.points.len()))
            .map(|k| (r, k))
    }) {
        return Some(hit);
    }
    let nearest = |courses: &mut dyn Iterator<Item = &'a TodayRiver>| {
        courses
            .flat_map(|r| {
                r.points
                    .iter()
                    .enumerate()
                    .filter(|&(k, _)| allowed(k, r.points.len()))
                    .map(move |(k, &p)| (patch_km(at, p), r, k))
            })
            .filter(|e| e.0 <= DETOUR_END_KM)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, r, k)| (r, k))
    };
    nearest(&mut named()).or_else(|| nearest(&mut table.iter().filter(|r| r.name.is_empty())))
}

impl PastRiver {
    /// Whether it ran at `age`.
    pub fn runs_at(&self, age: YearsBp) -> bool {
        (self.span.1.0..=self.span.0.0).contains(&age.0)
    }

    /// How this detour fits `table` (today's courses as an era burns them; none for a whole
    /// course): the piece holding its first point ([`detour_end`]: of its name, or else the
    /// nearest unnamed course) runs to that point and on along the detour. Where one piece
    /// holds its last point further down, the detour rejoins it there; else the river's next
    /// piece is the one of the leaving piece's name that starts within [`PIECE_JOIN_DEG`] of
    /// where the last ended, until the piece holding its last point; the pieces between are
    /// bypassed. A detour to its [`mouth`](Self::mouth) rejoins nothing and bypasses every piece
    /// downstream of the one it leaves; one from its [`head`](Self::head) leaves nothing and
    /// takes the place of its last point's piece down to there. Errors where its ends lie on no piece or the pieces do
    /// not chain to the last.
    pub fn resolve(&self, table: &[TodayRiver]) -> Result<Option<DetourPlan>, ReadError> {
        let pts = &self.river.points;
        let (Some(&first), Some(&last)) = (pts.first(), pts.last()) else {
            return Ok(None);
        };
        if !self.detour {
            return Ok(None);
        }
        let name = &self.river.name;
        let broken = |what: String| Fault::Mismatch(what).at(format_args!("detour {name}"));
        let key = |r: &TodayRiver| piece_key(r).expect("a course has points");
        let rejoined = || {
            detour_end(table, name, last, |k, _| k > 0)
                .ok_or_else(|| broken("no piece holds its last point".into()))
        };
        if self.head {
            let (piece, to) = rejoined()?;
            return Ok(Some(DetourPlan {
                leaves: (key(piece), None),
                bypassed: Vec::new(),
                rejoins: Some((key(piece), to)),
            }));
        }
        let (leaves, from) = detour_end(table, name, first, |k, n| k + 1 < n)
            .ok_or_else(|| broken("no piece holds its first point".into()))?;
        let rejoin = if self.mouth {
            None
        } else {
            let to = rejoined()?;
            if std::ptr::eq(to.0, leaves) && to.1 > from {
                return Ok(Some(DetourPlan {
                    leaves: (key(leaves), Some(from)),
                    bypassed: Vec::new(),
                    rejoins: Some((key(leaves), to.1)),
                }));
            }
            Some(to)
        };
        let pieces: Vec<&TodayRiver> = table
            .iter()
            .filter(|r| !leaves.name.is_empty() && r.name == leaves.name)
            .collect();
        let mut at = leaves;
        let mut bypassed = Vec::new();
        for _ in 0..=pieces.len() {
            let end = *at.points.last().expect("a course has points");
            let next = pieces.iter().find(|r| {
                let s = r.points[0];
                !std::ptr::eq(**r, at)
                    && (s.0 - end.0).abs() <= PIECE_JOIN_DEG
                    && (s.1 - end.1).abs() <= PIECE_JOIN_DEG
            });
            match (next, rejoin) {
                (Some(next), Some((to, k))) if std::ptr::eq(*next, to) => {
                    return Ok(Some(DetourPlan {
                        leaves: (key(leaves), Some(from)),
                        bypassed,
                        rejoins: Some((key(to), k)),
                    }));
                }
                (Some(next), _) => {
                    bypassed.push(key(next));
                    at = next;
                }
                (None, None) => {
                    return Ok(Some(DetourPlan {
                        leaves: (key(leaves), Some(from)),
                        bypassed,
                        rejoins: None,
                    }));
                }
                (None, Some(_)) => return Err(broken(format!("no piece follows {end:?}"))),
            }
        }
        Err(broken("the pieces never reach its last point".into()))
    }

    /// `course` as it runs during this detour, fitted to its table by `plan`: the piece it
    /// leaves runs to its leaving point, then along the detour (and on below the rejoining
    /// point where the same piece rejoins); the piece it rejoins starts at the detour's last
    /// point, then runs on from its rejoining point; a bypassed piece has no points. A course
    /// it [`dries`](Self::dries) has no points either. Other courses give `None`.
    pub fn detoured(&self, plan: &DetourPlan, course: &TodayRiver) -> Option<TodayRiver> {
        let with = |points: Vec<(f64, f64)>| {
            Some(TodayRiver {
                points,
                ..course.clone()
            })
        };
        if self.dries.contains(&course.name) {
            return with(Vec::new());
        }
        let key = piece_key(course)?;
        // Each stretch after the first, without a point repeating the one before it.
        let join = |out: &mut Vec<(f64, f64)>, more: &[(f64, f64)]| {
            let skip = usize::from(more.first().is_some_and(|p| out.last() == Some(p)));
            out.extend_from_slice(&more[skip..]);
        };
        let pts = &self.river.points;
        if key == plan.leaves.0 {
            let before = plan.leaves.1.map_or(0, |from| from + 1);
            let mut out = course.points[..before].to_vec();
            join(&mut out, pts);
            if let Some((_, to)) = plan.rejoins.filter(|r| r.0 == key) {
                join(&mut out, &course.points[to..]);
            }
            return with(out);
        }
        if let Some((_, to)) = plan.rejoins.filter(|r| r.0 == key) {
            let mut out = pts.last().into_iter().copied().collect();
            join(&mut out, &course.points[to..]);
            return with(out);
        }
        plan.bypassed.contains(&key).then(|| with(Vec::new()))?
    }
}

/// Years before the present of the calendar year `bce` BCE.
fn bce_to_bp(bce: f64) -> YearsBp {
    YearsBp(f64::from(PRESENT_YEAR_CE) + bce - 1.0)
}

/// Parses `{ "comment", "rivers": [{ "name", "scalerank", "bce": [from, to], "detour": bool,
/// "mouth": bool, "head": bool, "dries": [name, …], "points": [[lat, lon], …], … }] }`: each course as in
/// today's table, with the calendar years (BCE, `from` the older; a CE year is negative) it
/// ran, whether it is a detour of today's course (`"detour"`, false when absent), and for a
/// detour whether it runs to its own mouth (`"mouth"`, false when absent) or from its own head
/// (`"head"`, the same) and the names of today's courses that run dry meanwhile (`"dries"`, none when absent); a whole course may
/// give the share of its parent's water it took (`"share"`, in (0, 1)).
pub fn parse_past_rivers(json: &str) -> Result<Vec<PastRiver>, ReadError> {
    let v: Value = serde_json::from_str(json)?;
    rows("past river", list(&v, "rivers")?, past_river_from)
}

/// A past river of the table from its JSON object.
fn past_river_from(r: &Value) -> Result<PastRiver, Fault> {
    let river = river_from(r)?;
    let years: Option<Vec<Option<f64>>> = r["bce"]
        .as_array()
        .map(|a| a.iter().map(Value::as_f64).collect());
    let span = match years.as_deref() {
        Some(&[Some(from), Some(to)]) if from > to => (bce_to_bp(from), bce_to_bp(to)),
        _ => return Err(Fault::rule("\"bce\" needs [older, younger]")),
    };
    let flag = |key| match &r[key] {
        Value::Null => Ok(false),
        Value::Bool(b) => Ok(*b),
        _ => Err(Fault::Missing(key)),
    };
    let (detour, mouth, head) = (flag("detour")?, flag("mouth")?, flag("head")?);
    let dries = match &r["dries"] {
        Value::Null => Some(Vec::new()),
        Value::Array(a) => a.iter().map(|n| n.as_str().map(str::to_owned)).collect(),
        _ => None,
    }
    .ok_or(Fault::Missing("dries"))?;
    if !detour && (mouth || head || !dries.is_empty()) {
        return Err(Fault::rule(
            "only a detour runs to a mouth, from a head or dries other courses",
        ));
    }
    if mouth && head {
        return Err(Fault::rule(
            "a detour with a head and a mouth is a whole course",
        ));
    }
    let share = match &r["share"] {
        Value::Null => None,
        v => match v.as_f64() {
            Some(s) if s > 0.0 && s < 1.0 && !detour => Some(s as f32),
            _ => {
                return Err(Fault::rule(
                    "\"share\" needs a whole course and a share in (0, 1)",
                ));
            }
        },
    };
    Ok(PastRiver {
        river,
        span,
        detour,
        mouth,
        head,
        dries,
        share,
    })
}

/// The shipped past courses, parsed once. Its tests guarantee it parses.
pub fn shipped_past_rivers() -> &'static [PastRiver] {
    static RIVERS: OnceLock<Vec<PastRiver>> = OnceLock::new();
    RIVERS.get_or_init(|| parse_past_rivers(past_rivers_json()).expect("the past rivers parse"))
}

/// How each shipped past course fits the table an era of the hybrid (`hybrid`) or of the
/// curated baseline burns, in [`shipped_past_rivers`]' order: none for a whole course or one
/// whose span never reaches that table's ages. Resolved once per table (the hybrid's only once
/// a past course runs in its years); its tests guarantee every detour fits.
fn shipped_plans(hybrid: bool) -> &'static [Option<DetourPlan>] {
    static PLANS: [OnceLock<Vec<Option<DetourPlan>>>; 2] = [OnceLock::new(), OnceLock::new()];
    PLANS[usize::from(hybrid)].get_or_init(|| {
        shipped_past_rivers()
            .iter()
            .map(|p| {
                let reaches = if hybrid {
                    uses_hybrid(p.span.1)
                } else {
                    !uses_hybrid(p.span.0)
                };
                if !reaches {
                    return None;
                }
                // The past courses are fitted to the curated baseline, never to a small course.
                let table = if hybrid {
                    shipped_today_rivers()
                } else {
                    curated_rivers()
                };
                p.resolve(table)
                    .expect("the past detours fit today's courses")
            })
            .collect()
    })
}

/// The past courses that ran at `age`.
pub fn past_rivers_at(age: YearsBp) -> impl Iterator<Item = &'static PastRiver> {
    shipped_past_rivers().iter().filter(move |p| p.runs_at(age))
}

/// The detours that ran at `age`, each with how it fits the table the era burns.
pub fn era_detours(age: YearsBp) -> Vec<(&'static PastRiver, &'static DetourPlan)> {
    if !shipped_past_rivers()
        .iter()
        .any(|p| p.detour && p.runs_at(age))
    {
        return Vec::new();
    }
    shipped_past_rivers()
        .iter()
        .zip(shipped_plans(uses_hybrid(age)))
        .filter(|(p, _)| p.detour && p.runs_at(age))
        .map(|(p, plan)| (p, plan.as_ref().expect("a running detour has its plan")))
        .collect()
}

/// `course` as the era's detours (`detours`, from [`era_detours`]) run it.
fn era_course(detours: &[(&PastRiver, &DetourPlan)], course: TodayRiver) -> TodayRiver {
    detours
        .iter()
        .find_map(|(d, plan)| d.detoured(plan, &course))
        .unwrap_or(course)
}

/// The shipped courses as the pass burns them at `age` ([`TodayBurn`]): today's in table order,
/// each with the era's detour of it, then the era's whole past courses.
pub fn era_courses(age: YearsBp) -> Vec<TodayRiver> {
    let detours = era_detours(age);
    (if uses_hybrid(age) {
        shipped_today_rivers()
    } else {
        historical_rivers()
    })
    .iter()
    .map(|r| era_course(&detours, r.clone()))
    .filter(|r| !r.points.is_empty())
    .chain(
        past_rivers_at(age)
            .filter(|p| !p.detour)
            .map(|p| p.river.clone()),
    )
    .collect()
}

/// Where a past distributary leaves today's course on a lattice ([`era_offtakes`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Offtake {
    /// The node where it leaves: its first point's.
    pub head: u32,
    /// Its own next node, and the course it left's next node.
    pub arm: u32,
    pub parent: u32,
    /// The share of the water at the head it takes.
    pub share: f32,
    /// The left course's node above the head, if any: the burnt distributary beside it must not
    /// draw the river past the head (at Kut the Tigris's node above the town would drain
    /// straight into the Gharraf, bypassing the fork).
    pub above: Option<u32>,
}

/// How many of the left course's points below the offtake to find its next node in: a few
/// lattice spacings of river, however finely the table draws it.
const OFFTAKE_PARENT_POINTS: usize = 64;

/// How many of the left course's points above the offtake to find its nodes from, so that they
/// are the burnt course's own there: [`RiverNodes`] cuts a corner by the nodes before it.
const OFFTAKE_LEAD_POINTS: usize = 8;

/// Where the distributaries running at `age` ([`PastRiver::share`]) leave the course of today's
/// table the era burns that holds their first point (not as its last), on `lattice`. The left
/// course's nodes there are its burnt nodes from a few points above the offtake to a few below,
/// where the offtake is near a piece's start, the nodes of the piece of its name above it first
/// (the pieces burn apart). The head is the distributary's last node on those before its first
/// node off them, the arm; the left course runs on from the head to its next node not on the
/// distributary, and comes in from its last such node above the head. One whose first point lies
/// on no such course, or that never leaves it, is left out (its tests guarantee the shipped ones
/// fit). At Kafr el-Zayat the Canopic and the meandering Rosetta share a node below the Canopic's
/// first point; at Kut the Tigris's first piece ends on the Gharraf's second node, where the
/// river forks.
pub(crate) fn era_offtakes(lattice: &CubeLattice, age: YearsBp) -> Vec<Offtake> {
    let shared: Vec<&PastRiver> = past_rivers_at(age).filter(|p| p.share.is_some()).collect();
    if shared.is_empty() {
        return Vec::new();
    }
    let table = if uses_hybrid(age) {
        shipped_today_rivers()
    } else {
        curated_rivers()
    };
    let nodes = |course: &TodayRiver, points: &[(f64, f64)]| {
        let course = TodayRiver {
            points: points.to_vec(),
            ..course.clone()
        };
        today_river_nodes(lattice, &course)
    };
    // The piece of `piece`'s name that ends where it starts.
    let piece_above = |piece: &TodayRiver| {
        let start = *piece.points.first()?;
        table.iter().find(|r| {
            !piece.name.is_empty()
                && r.name == piece.name
                && !std::ptr::eq(*r, piece)
                && r.points.last().is_some_and(|e| {
                    (e.0 - start.0).abs() <= PIECE_JOIN_DEG
                        && (e.1 - start.1).abs() <= PIECE_JOIN_DEG
                })
        })
    };
    shared
        .into_iter()
        .filter_map(|p| {
            let first = *p.river.points.first()?;
            let (parent, k) = table.iter().find_map(|r| {
                let n = r.points.len();
                r.points[..n.saturating_sub(1)]
                    .iter()
                    .position(|q| *q == first)
                    .map(|k| (r, k))
            })?;
            let own = today_river_nodes(lattice, &p.river);
            let end = (k + OFFTAKE_PARENT_POINTS).min(parent.points.len());
            let mut left = Vec::new();
            if let (true, Some(up)) = (k < OFFTAKE_LEAD_POINTS, piece_above(parent)) {
                let n = up.points.len();
                left = nodes(up, &up.points[n.saturating_sub(OFFTAKE_LEAD_POINTS)..]);
            }
            for v in nodes(
                parent,
                &parent.points[k.saturating_sub(OFFTAKE_LEAD_POINTS)..end],
            ) {
                if left.last() != Some(&v) {
                    left.push(v);
                }
            }
            // It leaves at its last node on the left course before its first off it.
            let off = own.iter().position(|v| !left.contains(v))?;
            let head = own[off.checked_sub(1)?];
            let at = left.iter().position(|&v| v == head)?;
            let arm = own[off];
            let next = *left[at + 1..].iter().find(|v| !own.contains(v))?;
            let above = left[..at].iter().rev().find(|v| !own.contains(v)).copied();
            lattice
                .neighbours(head)
                .contains(&Some(next))
                .then_some(Offtake {
                    head,
                    arm,
                    parent: next,
                    share: p.share?,
                    above: above.filter(|u| lattice.neighbours(head).contains(&Some(*u))),
                })
        })
        .collect()
}

/// A course's lattice nodes, found a step at a time ([`today_river_nodes`]).
pub struct RiverNodes {
    dirs: Vec<DVec3>,
    /// The step between samples (radians).
    step: f64,
    /// The polyline segment being sampled, its sample count (0 until it is started) and the
    /// next sample.
    seg: usize,
    samples: u32,
    k: u32,
    nodes: Vec<u32>,
    /// Each node's position in `nodes`.
    at: HashMap<u32, usize>,
    /// Each node's anchor so far: the nearest point to its centre on the polyline segments
    /// whose samples fell in it, that point's angle from the centre, and its segment.
    anchors: HashMap<u32, (f64, DVec3, usize)>,
    /// The dams' canyons the course runs through.
    gorges: Vec<OnCourse>,
    /// The stretches whose nodes are given ([`course_seats`]).
    seats: Vec<Vec<Seat>>,
}

/// A dam's canyon on a course: the course's point `point` is the canyon's line's `gorge_point`,
/// and those before it are the line's too, back to where the reach they belong to starts.
struct OnCourse {
    gorge: &'static Gorge,
    point: usize,
    gorge_point: usize,
}

/// The dams' canyons whose reaches ([`surveyed_reaches::gorge_reaches`]) `points` takes.
fn gorges_on(points: &[(f64, f64)]) -> Vec<OnCourse> {
    static LAST: OnceLock<HashMap<[u64; 2], (&'static Gorge, usize)>> = OnceLock::new();
    let bits = |lat: f64, lon: f64| [lat.to_bits(), lon.to_bits()];
    let last = LAST.get_or_init(|| {
        let found = |&[lat, lon]: &[f64; 2]| {
            super::gorges::shipped().iter().find_map(|g| {
                let at = g
                    .points
                    .iter()
                    .rposition(|p| (p.lat(), p.lon()) == (lat, lon));
                at.map(|k| (bits(lat, lon), (g, k)))
            })
        };
        surveyed_reaches::gorge_reaches()
            .iter()
            .filter_map(|r| r.points.last().and_then(found))
            .collect()
    });
    let on = |(point, &(lat, lon)): (usize, &(f64, f64))| {
        let &(gorge, gorge_point) = last.get(&bits(lat, lon))?;
        Some(OnCourse {
            gorge,
            point,
            gorge_point,
        })
    };
    points.iter().enumerate().filter_map(on).collect()
}

/// The point of the minor arc `a`–`b` nearest to `c` (unit vectors).
fn nearest_on_arc(c: DVec3, a: DVec3, b: DVec3) -> DVec3 {
    let n = a.cross(b);
    let len = n.length();
    if len > 1e-15 {
        let n = n / len;
        let foot = c - n * c.dot(n);
        let fl = foot.length();
        if fl > 1e-15 {
            let f = foot / fl;
            if a.cross(f).dot(n) >= 0.0 && f.cross(b).dot(n) >= 0.0 {
                return f;
            }
        }
    }
    if c.angle_between(a) <= c.angle_between(b) {
        a
    } else {
        b
    }
}

/// How near (in lattice spacings) a surveyed reach's centreline passes a corner node's centre
/// for the corner to stay on its course.
const REACH_CORNER_SPACINGS: f64 = 0.5;

/// Whether a surveyed reach ([`super::surveyed_reaches`]) runs through node `v`'s texel: its
/// centreline passes within [`REACH_CORNER_SPACINGS`] of the node's centre. Such a corner is
/// the reach's own valley, kept on the course rather than cut: at Leshan the historical
/// table's Min turns from the Dadu's texel through the Buddha's to the one below, and cutting
/// that corner left the reach past the Buddha with neither water nor its burnt valley at 1526
/// (2026-12-10).
fn reach_corner(lattice: &CubeLattice, v: u32) -> bool {
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(lattice.dir(v)));
    let reach_m = REACH_CORNER_SPACINGS * lattice.mean_spacing_m();
    surveyed_reaches::all().any(|r| r.near_line(lat, lon, reach_m))
}

/// Whether `v` is a seat, kept where the course turns in it.
fn seated(seats: &[Vec<Seat>], v: u32) -> bool {
    seats.iter().flatten().any(|s| s.node == v)
}

impl RiverNodes {
    pub fn new(lattice: &CubeLattice, river: &TodayRiver) -> Self {
        let seats = course_seats::seats_on(lattice, &river.points);
        let anchored = seats.iter().flatten();
        Self {
            dirs: river
                .points
                .iter()
                .map(|&(lat, lon)| geo_to_render(latlon_to_geo(lat, lon)).0.normalize())
                .collect(),
            step: 0.25 * lattice.mean_spacing_m() / crate::region::frame::EARTH_RADIUS_M,
            seg: 0,
            samples: 0,
            k: 0,
            nodes: Vec::new(),
            at: HashMap::new(),
            // At no angle from the centre: no segment comes nearer.
            anchors: anchored.map(|s| (s.node, (0.0, s.at, s.along.0))).collect(),
            gorges: gorges_on(&river.points),
            seats,
        }
    }

    /// The node given to the course at `along` ([`course_seats`]): the nearer seat's of the two
    /// either side.
    fn seat(&self, along: f64) -> Option<u32> {
        let at = |s: &Seat| s.along.0 as f64 + s.along.1;
        let holds = |s: &&Vec<Seat>| {
            s.len() > 1 && at(&s[0]) <= along && along <= at(&s[s.len() - 1]) + 1e-9
        };
        let near = |a: &&Seat, b: &&Seat| (at(a) - along).abs().total_cmp(&(at(b) - along).abs());
        let seats = self.seats.iter().find(holds)?;
        seats.iter().min_by(near).map(|s| s.node)
    }

    /// The level (m) in `year` of the water in the dams' canyons at the course's nodes on them,
    /// and at the nodes either side of where each canyon's river ends: the 1' ground there
    /// stands tens to hundreds of metres over the canyon, and a course seated on it flowed
    /// beside the dam's river and far above it. The course runs on from that level
    /// ([`course_levels`]'s running minimum). And the level a seat states at its node
    /// ([`course_seats`]).
    pub(super) fn stated_levels(&self, year: YearCe) -> HashMap<u32, f32> {
        let mut out: HashMap<u32, f32> = HashMap::new();
        let mut lower = |v: u32, level_m: f64| {
            let l = out.entry(v).or_insert(f32::INFINITY);
            *l = l.min(level_m as f32);
        };
        for on in &self.gorges {
            for &v in &self.nodes {
                let anchor = RenderDir(self.anchors[&v].1);
                let at = crate::geo::geo_to_latlon(crate::geo::render_to_geo(anchor));
                if let Some(level_m) = on.gorge.river_level_m(at, year) {
                    lower(v, level_m);
                }
            }
            let Some((foot, level_m)) = on.gorge.foot(year).filter(|f| f.0 <= on.gorge_point)
            else {
                continue;
            };
            // The first node past the river's end, and the one before it.
            let foot = on.point.saturating_sub(on.gorge_point - foot);
            let past = |v: &u32| self.anchors[v].2 >= foot;
            let k = self.nodes.iter().position(past);
            let k = k.unwrap_or(self.nodes.len());
            for &v in self.nodes.iter().take(k + 1).skip(k.saturating_sub(1)) {
                lower(v, level_m);
            }
        }
        for s in self.seats.iter().flatten() {
            if let Some(level_m) = s.level_m {
                lower(s.node, f64::from(level_m));
            }
        }
        out
    }

    /// Offers the segment `a`–`b` as `v`'s anchor: kept when it passes nearer `v`'s centre
    /// (ties: the first).
    fn offer_anchor(&mut self, lattice: &CubeLattice, v: u32, a: DVec3, b: DVec3) {
        let c = lattice.dir(v).0;
        let p = nearest_on_arc(c, a, b);
        let angle = c.angle_between(p);
        match self.anchors.entry(v) {
            Entry::Occupied(mut o) => {
                if angle < o.get().0 {
                    o.insert((angle, p, self.seg));
                }
            }
            Entry::Vacant(e) => {
                e.insert((angle, p, self.seg));
            }
        }
    }

    /// Adds `v`: a repeat of the last node is skipped, and a return to an earlier node cuts the
    /// loop since it, so the course never repeats a node and consecutive nodes stay neighbours.
    /// An L-shaped corner is cut too: when `v` is a diagonal neighbour of the node before the
    /// last, the last goes, so the steepest way down a burnt course is its next node, not a
    /// diagonal past it. A V-shaped turn (two diagonal steps, its ends side by side) keeps its
    /// apex: at a hairpin that is the bend's own valley (the Jhelum at Muzaffarabad). A corner
    /// a surveyed reach runs through keeps it too ([`reach_corner`]).
    fn push(&mut self, lattice: &CubeLattice, v: u32) {
        if let Some(&p) = self.at.get(&v) {
            for u in self.nodes.drain(p + 1..) {
                self.at.remove(&u);
                // Come back to later, it is anchored where the course comes back: the Qinhuai
                // passes one node before and after its bend at Nanjing. Only on a surveyed
                // reach: the mapped courses keep the anchors their tables were baked with.
                if reach_corner(lattice, u) && !seated(&self.seats, u) {
                    self.anchors.remove(&u);
                }
            }
            return;
        }
        while let [.., x, corner] = self.nodes[..] {
            // Odd neighbour slots are the diagonals (`NEIGHBOUR_STEPS`).
            let diagonal = lattice
                .neighbours(x)
                .iter()
                .position(|&u| u == Some(v))
                .is_some_and(|k| k % 2 == 1);
            if !diagonal || seated(&self.seats, corner) || reach_corner(lattice, corner) {
                break;
            }
            self.nodes.pop();
            self.at.remove(&corner);
        }
        self.at.insert(v, self.nodes.len());
        self.nodes.push(v);
    }

    /// Samples up to `budget` points; returns whether the course is done and the samples taken.
    pub fn step(&mut self, lattice: &CubeLattice, budget: u32) -> (bool, u32) {
        let mut used = 0;
        while used < budget {
            let Some(&[a, b]) = self.dirs.get(self.seg..self.seg + 2) else {
                return (true, used);
            };
            if self.samples == 0 {
                self.samples = (a.angle_between(b) / self.step).ceil().max(1.0) as u32;
            }
            let t = f64::from(self.k) / f64::from(self.samples);
            let v = self
                .seat(self.seg as f64 + t)
                .unwrap_or_else(|| lattice.nearest(RenderDir(a.lerp(b, t).normalize())));
            self.push(lattice, v);
            self.offer_anchor(lattice, v, a, b);
            used += 1;
            self.k += 1;
            if self.k > self.samples {
                self.seg += 1;
                self.k = 0;
                self.samples = 0;
            }
        }
        (self.dirs.len() < self.seg + 2, used)
    }

    /// The course's nodes, upstream first.
    pub fn finish(self) -> Vec<u32> {
        self.nodes
    }

    /// The course's nodes, upstream first, each with its anchor: the nearest point to its
    /// centre on the polyline's segments that sampled it.
    pub fn finish_with_anchors(self) -> Vec<(u32, DVec3)> {
        let anchors = self.anchors;
        self.nodes.into_iter().map(|v| (v, anchors[&v].1)).collect()
    }

    /// The bytes held, by capacity.
    pub fn bytes(&self) -> usize {
        24 * self.dirs.capacity()
            + 4 * self.nodes.capacity()
            + 16 * self.at.capacity()
            + 44 * self.anchors.capacity()
    }
}

/// The lattice nodes along a course, upstream first: the nearest node to points a quarter of the
/// mean spacing apart, so consecutive nodes are neighbours, without repeats (a loop back to an
/// earlier node is cut) and without L-shaped corners (a node whose neighbours on the course are
/// diagonal neighbours themselves is dropped).
pub fn today_river_nodes(lattice: &CubeLattice, river: &TodayRiver) -> Vec<u32> {
    let mut nodes = RiverNodes::new(lattice, river);
    while !nodes.step(lattice, u32::MAX).0 {}
    nodes.finish()
}

/// One node's burn along a course ([`course_levels`]).
#[derive(Copy, Clone, Debug, PartialEq)]
struct CourseLevel {
    node: u32,
    /// Routing's level: the running minimum.
    level: f32,
    /// `level − TODAY_RIVER_BURN_M`, before any floor: routing's elevation is built from it over
    /// every course at once ([`BurntNodes`]).
    base: f32,
    /// The node's own elevation as the course read it ([`course_levels`]'s `elevation`).
    own: f32,
    /// The course's last burnable node: the only one that may meet the sea.
    last: bool,
    /// The next node, for an interior node whose next node is burnable (Task 11d fix round 4:
    /// an interior node drains to it), with the course's own chain there: `max(level − burn,
    /// 0 m)`, and at least `DEPRESSION_EPS_M` above the chain at the node after, from the
    /// course's end upstream (how this course alone would route it).
    succ: Option<(u32, f32)>,
    /// The river graph's bed: the running minimum, sloped across held stretches.
    bed: f32,
    anchor: DVec3,
}

/// The levels along one course's nodes (upstream first, with their anchors), never below 0 m on
/// a node at or above sea level:
/// - routing's level is the running minimum of `elevation`;
/// - the bed is that level, except across a held stretch (the nodes after one that set the
///   minimum, up to the next that lowers it): there it falls linearly by path length (`dist`
///   between consecutive nodes) from the held level toward the next lower one, so it never
///   rises and never stands above the level. After the last lowering it stays level.
///
/// Routing's elevation is built from `level − TODAY_RIVER_BURN_M` over every course at once
/// ([`BurntNodes::chain_step`]).
///
/// `add` gets each node that `burnable` allows; the others still feed the running minimum.
fn course_levels(
    nodes: &[(u32, DVec3)],
    elevation: impl Fn(u32) -> f32,
    burnable: impl Fn(u32) -> bool,
    dist: impl Fn(u32, u32) -> f64,
    mut add: impl FnMut(CourseLevel),
) {
    let e: Vec<f32> = nodes.iter().map(|&(v, _)| elevation(v)).collect();
    // The running minimum, and the nodes that lowered it (the first included).
    let mut level = Vec::with_capacity(e.len());
    let mut setters = Vec::new();
    let mut run = f32::INFINITY;
    for (k, &ek) in e.iter().enumerate() {
        if ek < run {
            run = ek;
            setters.push(k);
        }
        level.push(run);
    }
    // Path length from the first node.
    let mut path = Vec::with_capacity(e.len());
    let mut m = 0.0;
    for (k, &(v, _)) in nodes.iter().enumerate() {
        if k > 0 {
            m += dist(nodes[k - 1].0, v);
        }
        path.push(m);
    }
    let burn = TODAY_RIVER_BURN_M as f32;
    let eps = DEPRESSION_EPS_M as f32;
    let mut own_chain = vec![0.0f32; e.len()];
    for k in (0..e.len()).rev() {
        let raw = (level[k] - burn).max(0.0);
        own_chain[k] = own_chain
            .get(k + 1)
            .map_or(raw, |&down| raw.max(down + eps));
    }
    let last = nodes.iter().rposition(|&(v, _)| burnable(v));
    let mut next = 0;
    for (k, &(v, anchor)) in nodes.iter().enumerate() {
        while next < setters.len() && setters[next] <= k {
            next += 1;
        }
        let land = e[k] >= 0.0;
        let clamp = |x: f32| if land { x.max(0.0) } else { x };
        let held = level[k];
        let bed = match setters.get(next) {
            Some(&t) if setters[next - 1] != k => {
                let s = setters[next - 1];
                let target = clamp(level[t]);
                let from = clamp(held);
                let frac = (path[k] - path[s]) / (path[t] - path[s]);
                (f64::from(from) + (f64::from(target) - f64::from(from)) * frac) as f32
            }
            _ => clamp(held),
        };
        if burnable(v) {
            let interior = last.is_some_and(|l| k < l);
            add(CourseLevel {
                node: v,
                level: clamp(held),
                base: level[k] - burn,
                own: e[k],
                last: last == Some(k),
                succ: nodes
                    .get(k + 1)
                    .map(|&(s, _)| (s, own_chain[k + 1]))
                    .filter(|&(s, _)| interior && burnable(s)),
                bed: bed.min(clamp(held)),
                anchor,
            });
        }
    }
}

/// One burnt node as the pass leaves it, for measuring the burn (the reality check).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CourseBed {
    pub node: u32,
    /// The course (index into the table) that gave the node its level.
    pub course: usize,
    /// The era's own elevation there, before any burn.
    pub elevation_m: f32,
    /// The river graph's bed there: the lowest level any course gave it.
    pub bed_m: f32,
    /// Whether the course had passed a node below sea level upstream while this node stands
    /// above it, so its bed is pinned at 0 m.
    pub pinned_at_sea_level: bool,
}

/// The beds the pass gives `rivers` over `source` (a present-day era: data lakes) with the lake
/// level table `levels`, the straits burnt first as the pass does ([`super::straits`]). Not
/// time-boxed: for checks.
pub fn course_beds<S: NodeSource>(
    lattice: &CubeLattice,
    rivers: &[TodayRiver],
    source: &S,
    levels: &[super::levels::LakeLevel],
) -> Vec<CourseBed> {
    use super::params::ICE_NODE_FRACTION;
    use super::straits::{shipped_straits, strait_levels};
    let mut sample: HashMap<u32, (f32, bool)> = HashMap::new();
    let mut sampled = |v: u32| {
        *sample.entry(v).or_insert_with(|| {
            let s = source.node(lattice.dir(v));
            (s.elevation_m, f64::from(s.ice) >= ICE_NODE_FRACTION)
        })
    };
    // The mapped lakes' surfaces at nodes, as the pass reads them.
    let table = table_surfaces(levels, source);
    let mut lakes: HashMap<u32, Option<f32>> = HashMap::new();
    let mut lake = |u: u32| {
        *lakes.entry(u).or_insert_with(|| {
            source
                .mapped(lattice.dir(u))
                .map(|l| lake_surface(l, &table))
        })
    };
    // The straits' burn, as the pass's.
    let mut strait: HashMap<u32, f32> = HashMap::new();
    for s in shipped_straits() {
        for (v, level) in strait_levels(lattice, s) {
            if let Some(shift) = source.present_shift_m(lattice.dir(v)) {
                let l = strait.entry(v).or_insert(f32::INFINITY);
                *l = l.min(level + shift);
            }
        }
    }
    // The floors, as the pass reads them for the shipped courses on their lattice.
    let floors = Some(shipped_course_floors()).filter(|f| f.n == lattice.n);
    let mut out: Vec<CourseBed> = Vec::new();
    let mut at: HashMap<u32, usize> = HashMap::new();
    for (k, river) in rivers.iter().enumerate() {
        let mut course = RiverNodes::new(lattice, river);
        while !course.step(lattice, u32::MAX).0 {}
        let canyons = course.stated_levels(YearsBp(0.0).date());
        let nodes = course.finish_with_anchors();
        let own: Vec<(f32, bool)> = nodes.iter().map(|&(v, _)| sampled(v)).collect();
        let routed = |v: u32, e: f32| strait.get(&v).map_or(e, |&l| e.min(l));
        let index: HashMap<u32, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, &(v, _))| (v, i))
            .collect();
        let (lat, lon) = river.points[0];
        let start = source
            .mapped(geo_to_render(latlon_to_geo(lat, lon)))
            .map(|l| lake_surface(l, &table));
        let mut below_sea = false;
        let mut levels: Vec<(u32, f32, bool)> = Vec::new();
        for (i, &(v, _)) in nodes.iter().enumerate() {
            let near = lake_surface_near(lattice, v, &mut lake);
            let floored = floors.map_or(own[i].0, |f| f.floored(v, own[i].0));
            let e = course_height(routed(v, floored), near, start.filter(|_| i == 0));
            let e = canyons.get(&v).map_or(e, |&l| e.min(l));
            let pinned = below_sea && e >= 0.0;
            below_sea |= e < 0.0;
            levels.push((v, e, pinned));
        }
        course_levels(
            &nodes,
            |v| levels[index[&v]].1,
            |v| !own[index[&v]].1 && source.todays_terrain(lattice.dir(v)),
            |a, b| lattice.distance_m(a, b),
            |c| {
                let (v, level) = (c.node, c.bed);
                let i = index[&v];
                let bed = CourseBed {
                    node: v,
                    course: k,
                    elevation_m: own[i].0,
                    bed_m: level,
                    pinned_at_sea_level: levels[i].2,
                };
                match at.get(&v) {
                    Some(&j) if out[j].bed_m <= level => {}
                    Some(&j) => out[j] = bed,
                    None => {
                        at.insert(v, out.len());
                        out.push(bed);
                    }
                }
            },
        );
    }
    out
}

/// How one interior node of a course drains, against its course successor (Task 11d fix round
/// 4: every interior node's receiver is its successor, apart from these counted exceptions).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CourseStep {
    /// It drains to its successor.
    Follows,
    /// A node several courses pass through, draining to another course's successor there (the
    /// node's owner: `BurntNodes`).
    SharedNode,
    /// The node's single selected edge was removed to break a loop. This releases
    /// every course sharing the node, including those with another preferred edge.
    CycleCut,
    /// It is ocean: past its course's open-sea end (`route`'s corridor).
    Ocean,
    /// Its successor is ocean past its course's open-sea end: a course that left the coast and
    /// came back to land, which meets the sea where routing takes it.
    PastSeaEnd,
    /// Its successor is not burnt (ice, or not today's terrain).
    NotBurnt,
    /// It lies in a lake and carries no river.
    InLake,
    /// It carries no river: too little water.
    NoRiver,
    /// A river node redirected to its basin's exit, which is not its neighbour.
    BasinExit,
    /// A river node in a basin whose rewrite routes it a step closer to the basin's lake or
    /// sink, where its successor is none ([`super::EraHydrology::basin_routed`]).
    BasinRoute,
    /// A river node ending in a dry sink.
    Sink,
    /// Anything else: a river node draining to a neighbour that is no course's successor there.
    Other,
}

/// Each interior node of each of `rivers` (every burnable node but a course's last), in table
/// and course order: `(course, node, successor, how it drains)`, over the pass's result `h`
/// for `source` (a present-day era with today's terrain).
pub fn course_steps<S: NodeSource>(
    h: &super::EraHydrology,
    rivers: &[TodayRiver],
    source: &S,
) -> Vec<(usize, u32, u32, CourseStep)> {
    use super::params::ICE_NODE_FRACTION;
    let lattice = &h.lattice;
    let mut burnable_at: HashMap<u32, bool> = HashMap::new();
    let mut burnable = |v: u32| {
        *burnable_at.entry(v).or_insert_with(|| {
            let d = lattice.dir(v);
            f64::from(source.node(d).ice) < ICE_NODE_FRACTION && source.todays_terrain(d)
        })
    };
    let courses: Vec<Vec<u32>> = rivers
        .iter()
        .map(|r| today_river_nodes(lattice, r))
        .collect();
    // Each course's interior nodes and their successors (None: not burnt).
    let mut interior: Vec<(usize, u32, Option<u32>)> = Vec::new();
    for (k, nodes) in courses.iter().enumerate() {
        let Some(last) = nodes.iter().rposition(|&v| burnable(v)) else {
            continue;
        };
        for i in 0..last {
            if burnable(nodes[i]) {
                let next = nodes[i + 1];
                interior.push((k, nodes[i], burnable(next).then_some(next)));
            }
        }
    }
    let mut successors: HashMap<u32, Vec<u32>> = HashMap::new();
    for &(_, v, s) in &interior {
        if let Some(s) = s {
            successors.entry(v).or_default().push(s);
        }
    }
    interior
        .iter()
        .map(|&(k, v, s)| {
            let Some(s) = s else {
                return (k, v, v, CourseStep::NotBurnt);
            };
            let step = if h.is_ocean(v) {
                CourseStep::Ocean
            } else if let Some(i) = h.rivers.index_of(v) {
                let n = h.rivers.nodes()[i as usize];
                let to = match n.down {
                    super::Down::River(t) => Some(h.rivers.nodes()[t as usize].node),
                    super::Down::Ocean(j) | super::Down::Lake(_, j) | super::Down::Ice(j) => {
                        Some(j)
                    }
                    super::Down::Sink(_) => None,
                };
                match to {
                    Some(j) if j == s => CourseStep::Follows,
                    Some(j) if successors[&v].contains(&j) => CourseStep::SharedNode,
                    Some(_)
                        if h.course_cycle_cuts
                            .binary_search_by_key(&v, |&(node, _)| node)
                            .is_ok() =>
                    {
                        CourseStep::CycleCut
                    }
                    Some(_) if h.is_ocean(s) => CourseStep::PastSeaEnd,
                    // A shared cell may follow a different course to open water.
                    // Beyond its corridor the router can pick another ocean neighbour.
                    Some(j) if h.is_ocean(j) && successors[&v].iter().any(|&t| h.is_ocean(t)) => {
                        CourseStep::PastSeaEnd
                    }
                    Some(_) if h.basin_routed(v) => CourseStep::BasinRoute,
                    Some(j) if !lattice.neighbours(v).contains(&Some(j)) => CourseStep::BasinExit,
                    Some(_) => CourseStep::Other,
                    None => CourseStep::Sink,
                }
            } else if h.lake_of(v).is_some() {
                CourseStep::InLake
            } else {
                CourseStep::NoRiver
            };
            (k, v, s, step)
        })
        .collect()
}

/// A node's successor slot with none.
const NO_SUCC: u32 = u32::MAX;

/// Per-node levels gathered from many courses: each node once, in the order first burnt, with
/// the lowest routing level any course gave it, and the lowest bed with that bed's course's
/// anchor (ties: the first).
///
/// **Routing's elevation** (Task 11d fix round 4) is built over every course at once, so the
/// courses' order agrees where they meet. Each interior node's **successor** is its next node on
/// one of the courses that pass it as an interior node. Ranks 0–7 precede rank 8 when they fork.
/// Within each group, take the course whose own chain is lowest at
/// that next node (`max(level − TODAY_RIVER_BURN_M, 0 m)`, at least `DEPRESSION_EPS_M` above the
/// node after, from that course's own end), ties to the first in the table. At a fork, or where
/// a distributary leaves a stem, that is the branch whose own course falls lowest there, as
/// steepest descent picked it when each course routed on its own chain (Task 11d fix round 2).
/// Then from the courses' ends upstream along the successors, the **land chain** is
/// `max(base, 0 m, chain(successor) + DEPRESSION_EPS_M)`, where `base` is the lowest
/// `level − TODAY_RIVER_BURN_M` any course gave the node. A node at or above sea level routes at
/// its chain; one below the sea at `base`, unless routing finds it an interior node joined to the
/// ocean (the corridor), when it takes the chain. A successor that would close a loop is dropped
/// (the node where the walk, in the order nodes were first burnt, meets its own path keeps none).
#[derive(Default)]
pub(crate) struct BurntNodes {
    /// Each node and the lowest level any course gave it.
    list: Vec<(u32, f32)>,
    /// Each node's routing elevation (`list`'s order), once [`BurntNodes::chain_step`] is done.
    routes: Vec<f32>,
    /// Each node's lowest `level − burn` (`list`'s order).
    base: Vec<f32>,
    /// Each node's own elevation as read by its courses (the highest; `list`'s order).
    own: Vec<f32>,
    /// Each node's successor and its course's own chain there (`list`'s order).
    succ: Vec<(u32, f32)>,
    /// A smaller added watercourse must not divert the entire main stem (Bayou Lafourche).
    /// At a fork between two major courses, or two minor ones, the lower chain still wins.
    successor_minor: Vec<bool>,
    cycle_cuts: Vec<(u32, u32)>,
    course_minor: bool,
    beds: Vec<(f32, DVec3)>,
    at: HashMap<u32, u32>,
    /// The nodes that end a course (its last burnable node), which alone may meet the sea.
    ends: Vec<u32>,
    /// The least some nodes carry (m³/s, [`course_seats::least_m3s`]).
    least: Vec<(u32, f32)>,
    /// The nodes inside some course (any but its last).
    interior: Vec<u32>,
    /// Each course's interior nodes below the sea, in course order: `(node, own elevation)`.
    corridor: Vec<Vec<(u32, f32)>>,
    /// The land chain (`list`'s order), while it is built: NaN where not yet known.
    chain: Vec<f32>,
    /// The next node to chain from, while the chain is built.
    chained: usize,
}

impl BurntNodes {
    /// Selected edges removed while breaking loops in the rasterized courses.
    pub(crate) fn take_cycle_cuts(&mut self) -> Vec<(u32, u32)> {
        self.cycle_cuts.sort_unstable();
        std::mem::take(&mut self.cycle_cuts)
    }

    /// The river graph's bed at `v`, if any course burnt it.
    pub(crate) fn get(&self, v: u32) -> Option<f32> {
        self.at.get(&v).map(|&k| self.beds[k as usize].0)
    }

    /// The anchor of `v`, if any course burnt it.
    pub(crate) fn anchor(&self, v: u32) -> Option<DVec3> {
        self.at.get(&v).map(|&k| self.beds[k as usize].1)
    }

    /// Raises `q` (m³/s, by node) to the least the courses carry.
    pub(crate) fn carry_least(&self, q: &mut [f32]) {
        for &(v, least) in &self.least {
            let q = &mut q[v as usize];
            *q = q.max(least);
        }
    }

    /// Burnt nodes at 0 m with no successors (tests of what reads the burnt set).
    #[cfg(test)]
    pub(crate) fn of_nodes(nodes: &[u32]) -> Self {
        let mut b = BurntNodes::default();
        for &node in nodes {
            b.add(CourseLevel {
                node,
                level: 0.0,
                base: 0.0,
                own: 0.0,
                last: false,
                succ: None,
                bed: 0.0,
                anchor: DVec3::X,
            });
        }
        b
    }

    /// The burnt nodes and their beds, in the order first burnt.
    #[cfg(test)]
    pub(crate) fn beds(&self) -> Vec<(u32, f32)> {
        self.list
            .iter()
            .zip(&self.beds)
            .map(|(&(v, _), &(bed, _))| (v, bed))
            .collect()
    }

    /// The burnt nodes and their levels, in the order first burnt.
    #[cfg(test)]
    pub(crate) fn list(&self) -> &[(u32, f32)] {
        &self.list
    }

    /// The burnt nodes and their routing elevations, in the order first burnt.
    #[cfg(test)]
    pub(crate) fn routes(&self) -> Vec<(u32, f32)> {
        self.list
            .iter()
            .map(|&(v, _)| v)
            .zip(self.routes.iter().copied())
            .collect()
    }

    /// The nodes inside some course (any node but a course's last), sorted: routing never
    /// drains them into the ocean (Task 11d fix rounds 2 and 3: a course meets the sea only at
    /// its own end, and a node that ends one course but lies inside another is inland).
    pub(crate) fn inland(&self) -> Vec<u32> {
        let mut out = self.interior.clone();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Each course's interior nodes below the sea, in course order, `(node, land-chain
    /// elevation, own elevation)`: routing keeps them out of the ocean up to the first open-sea
    /// node (Task 11d fix round 3). Once the chain is built.
    pub(crate) fn corridor(&self) -> Vec<Vec<(u32, f32, f32)>> {
        self.corridor
            .iter()
            .filter(|c| !c.is_empty())
            .map(|c| {
                c.iter()
                    .map(|&(v, e)| (v, self.chain[self.at[&v] as usize], e))
                    .collect()
            })
            .collect()
    }

    /// Each interior node with a successor and that successor, sorted by node (Task 11d fix
    /// round 4: routing drains the node there). Once the chain is built: no loops.
    pub(crate) fn successors(&self) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = self
            .list
            .iter()
            .zip(&self.succ)
            .filter(|&(_, &(s, _))| s != NO_SUCC)
            .map(|(&(v, _), &(s, _))| (v, s))
            .collect();
        out.sort_unstable();
        out
    }

    /// Starts the next course's corridor.
    pub(crate) fn begin_course(&mut self) {
        if self.corridor.last().is_none_or(|c| !c.is_empty()) {
            self.corridor.push(Vec::new());
        }
    }

    /// The nodes that end some course, sorted.
    pub(crate) fn ends(&self) -> Vec<u32> {
        let mut ends = self.ends.clone();
        ends.sort_unstable();
        ends.dedup();
        ends
    }

    fn add(&mut self, c: CourseLevel) {
        if c.last {
            self.ends.push(c.node);
        } else {
            self.interior.push(c.node);
        }
        if !c.last && c.own < 0.0 {
            if self.corridor.is_empty() {
                self.corridor.push(Vec::new());
            }
            self.corridor
                .last_mut()
                .expect("a course")
                .push((c.node, c.own));
        }
        match self.at.entry(c.node) {
            Entry::Occupied(o) => {
                let k = *o.get() as usize;
                let l = &mut self.list[k].1;
                *l = l.min(c.level);
                self.base[k] = self.base[k].min(c.base);
                self.own[k] = self.own[k].max(c.own);
                if let Some(s) = c.succ
                    && (self.succ[k].0 == NO_SUCC
                        || (self.course_minor, s.1) < (self.successor_minor[k], self.succ[k].1))
                {
                    self.succ[k] = s;
                    self.successor_minor[k] = self.course_minor;
                }
                if c.bed < self.beds[k].0 {
                    self.beds[k] = (c.bed, c.anchor);
                }
            }
            Entry::Vacant(e) => {
                e.insert(self.list.len() as u32);
                self.list.push((c.node, c.level));
                self.base.push(c.base);
                self.own.push(c.own);
                self.succ.push(c.succ.unwrap_or((NO_SUCC, f32::INFINITY)));
                self.successor_minor.push(self.course_minor);
                self.beds.push((c.bed, c.anchor));
            }
        }
    }

    /// Builds the land chain and the routing elevations from about `budget` more nodes (a walk
    /// along successors is not split); returns whether it is done, and the units used (a unit
    /// per node walked from, and one per further node a walk chains: independent of the slicing).
    pub(crate) fn chain_step(&mut self, budget: u32) -> (bool, u32) {
        let n = self.list.len();
        if self.chain.len() != n {
            self.chain = vec![f32::NAN; n];
            self.routes = vec![0.0; n];
        }
        let eps = DEPRESSION_EPS_M as f32;
        let mut used = 0u32;
        let mut path: Vec<usize> = Vec::new();
        // Nodes on the current walk, so a loop is seen.
        let mut on_path: HashMap<usize, ()> = HashMap::new();
        while self.chained < n && used < budget {
            let start = self.chained;
            self.chained += 1;
            used += 1;
            if !self.chain[start].is_nan() {
                continue;
            }
            path.clear();
            on_path.clear();
            let mut k = start;
            // Walk down the successors to a node already chained, a root, or a loop.
            let mut below = loop {
                path.push(k);
                on_path.insert(k, ());
                let s = self.succ[k].0;
                if s == NO_SUCC {
                    break None;
                }
                let j = self.at[&s] as usize;
                if on_path.contains_key(&j) {
                    // A loop: this node keeps no successor.
                    self.cycle_cuts.push((self.list[k].0, s));
                    self.succ[k] = (NO_SUCC, f32::INFINITY);
                    break None;
                }
                if !self.chain[j].is_nan() {
                    break Some(self.chain[j]);
                }
                k = j;
            };
            for &k in path.iter().rev() {
                let floor = self.base[k].max(0.0);
                let c = below.map_or(floor, |down| floor.max(down + eps));
                self.chain[k] = c;
                self.routes[k] = if self.own[k] >= 0.0 { c } else { self.base[k] };
                below = Some(c);
                used += u32::from(k != start);
            }
        }
        (self.chained == n, used.max(1))
    }

    pub(crate) fn bytes(&self) -> usize {
        8 * self.list.capacity()
            + 32 * self.beds.capacity()
            + 12 * self.at.capacity()
            + 4 * self.ends.capacity()
            + 8 * self.least.capacity()
            + 4 * self.interior.capacity()
            + self
                .corridor
                .iter()
                .map(|c| 24 + 8 * c.capacity())
                .sum::<usize>()
            + 4 * (self.routes.capacity()
                + self.base.capacity()
                + self.own.capacity()
                + self.chain.capacity())
            + 8 * self.succ.capacity()
            + self.successor_minor.capacity()
    }
}

/// Which courses a pass burns.
#[derive(Clone, Debug)]
pub(crate) enum TodayTable {
    /// The compiled-in table, read a river at a time.
    Shipped,
    /// Tests' own courses.
    #[cfg_attr(not(test), allow(dead_code))]
    Given(Vec<TodayRiver>),
}

/// Today's river courses, burnt resumably: each course is read, its nodes found and its levels
/// gathered ([`BurntNodes`]) while the elevation stays the era's own, then every burnt node is
/// lowered ([`TODAY_RIVER_BURN_M`] below its level, never across sea level).
pub(crate) struct TodayBurn {
    age: YearsBp,
    /// The past courses the era burns after today's ([`past_rivers_at`]), and the next of them.
    past: Vec<&'static TodayRiver>,
    next_past: usize,
    /// The era's detours of today's courses ([`era_detours`]).
    detours: Vec<(&'static PastRiver, &'static DetourPlan)>,
    reader: TodayRiverReader<'static>,
    /// After the curated baseline, a past era's small courses ([`small_courses`]), read as the
    /// burn goes; none for the hybrid's eras.
    small: Option<SmallReader>,
    /// The next of [`TodayTable::Given`]'s courses.
    next: usize,
    /// The course whose nodes are being found, and the surface of the mapped lake its first
    /// point lies in.
    course: Option<(RiverNodes, Option<f32>)>,
    /// The least that course carries (m³/s, [`course_seats::least_m3s`]).
    least_m3s: f32,
    burnt: BurntNodes,
    /// Every course is read; the land chain is being built.
    chaining: bool,
    /// The chain is built; the burnt nodes are being lowered from this one on.
    applying: Option<usize>,
    /// The level table's lakes by map id ([`table_surfaces`]).
    table: Vec<(u16, f32)>,
}

/// The shipped small courses read one at a time, in the order [`small_courses`] holds them, from
/// the hybrid table as the burn goes (the time-boxed pass reads no table whole at once).
struct SmallReader {
    reader: TodayRiverReader<'static>,
    stretches: &'static [(u32, u32, u32)],
    next: usize,
    /// The hybrid course read last, and its index.
    current: Option<(u32, TodayRiver)>,
}

/// The shipped small courses' stretches, parsed once.
fn small_stretches() -> &'static [(u32, u32, u32)] {
    static INDEX: OnceLock<Vec<(u32, u32, u32)>> = OnceLock::new();
    INDEX.get_or_init(|| {
        SmallCourses::parse(small_courses_bytes())
            .expect("the small courses parse")
            .stretches
    })
}

impl SmallReader {
    fn new() -> Self {
        Self {
            reader: TodayRiverReader::raw(today_rivers_json()),
            stretches: small_stretches(),
            next: 0,
            current: None,
        }
    }

    fn next_course(&mut self) -> Option<TodayRiver> {
        let &(course, first, end) = self.stretches.get(self.next)?;
        self.next += 1;
        while self.current.as_ref().is_none_or(|(k, _)| *k < course) {
            let k = self.current.as_ref().map_or(0, |(k, _)| k + 1);
            let r = self
                .reader
                .next_river()
                .expect("the shipped rivers parse")
                .expect("a small course's hybrid course");
            self.current = Some((k, r));
        }
        let (_, r) = self.current.as_ref().expect("the course just read");
        Some(through_surveys(stretch_of(r, first, end)))
    }
}

/// How near a mapped lake's node a course node reads that lake's surface, in mean spacings: a
/// node's footprint reaches about half a spacing, so 1.5 is one spacing from the footprint.
const LAKE_REACH_SPACINGS: f64 = 1.5;

/// The highest surface of the mapped lakes (`lake`) at `v` or at a lattice neighbour within
/// [`LAKE_REACH_SPACINGS`] of it (Task 11d fix round 4): a course node there reads its height as
/// at least that surface, so a deep lake's bed (Baikal's lies 1,186 m below the sea), mixed into
/// a shore node's sample, never sets a course's level.
fn lake_surface_near(
    lattice: &CubeLattice,
    v: u32,
    lake: impl FnMut(u32) -> Option<f32>,
) -> Option<f32> {
    let reach = LAKE_REACH_SPACINGS * lattice.mean_spacing_m();
    std::iter::once(Some(v))
        .chain(lattice.neighbours(v))
        .flatten()
        .filter(|&u| u == v || lattice.distance_m(v, u) <= reach)
        .filter_map(lake)
        .reduce(f32::max)
}

/// The lake level table's lakes as mapped lakes: each table point's map id and its table level,
/// sorted by id ([`super::levels`]). A course reads such a lake at its table level, as the pass
/// fills it, including when a source supplies its own mapped surfaces.
pub(crate) fn table_surfaces<S: NodeSource>(
    levels: &[super::levels::LakeLevel],
    source: &S,
) -> Vec<(u16, f32)> {
    let mut out: Vec<(u16, f32)> = levels
        .iter()
        .filter_map(|l| {
            let m = source.mapped(geo_to_render(latlon_to_geo(l.lat, l.lon)))?;
            Some((m.id, l.level_m))
        })
        .collect();
    out.sort_by_key(|e| e.0);
    out.dedup_by_key(|e| e.0);
    out
}

/// A mapped lake's surface for a course: its table level where the level table holds it
/// (`table`, from [`table_surfaces`]), else the map's.
fn lake_surface(lake: MappedLake, table: &[(u16, f32)]) -> f32 {
    table
        .binary_search_by_key(&lake.id, |e| e.0)
        .map_or(lake.surface_m, |k| table[k].1)
}

/// A course node's height for its levels: its own `e`, and at least the surface of a mapped lake
/// within reach ([`lake_surface_near`]), or of the lake its course leaves (`start`, for its first
/// node).
fn course_height(e: f32, near: Option<f32>, start: Option<f32>) -> f32 {
    [near, start].into_iter().flatten().fold(e, f32::max)
}

/// Units for reading one course: a unit a point, plus one.
fn course_read_units(river: &TodayRiver) -> u32 {
    1 + river.points.len() as u32
}

/// Units for gathering one node's level.
const LEVEL_UNITS: u32 = 2;

impl TodayBurn {
    /// The burn at `age`, with the level table's lakes by map id ([`table_surfaces`]).
    pub(crate) fn new(table: Vec<(u16, f32)>, age: YearsBp) -> Self {
        Self {
            table,
            age,
            detours: era_detours(age),
            past: past_rivers_at(age)
                .filter(|p| !p.detour)
                .map(|p| &p.river)
                .collect(),
            next_past: 0,
            reader: TodayRiverReader::new(if uses_hybrid(age) {
                today_rivers_json()
            } else {
                curated_json()
            }),
            small: (!uses_hybrid(age)).then(SmallReader::new),
            next: 0,
            course: None,
            least_m3s: 0.0,
            burnt: BurntNodes::default(),
            chaining: false,
            applying: None,
        }
    }

    pub(crate) fn bytes(&self) -> usize {
        self.burnt.bytes() + self.course.as_ref().map_or(0, |c| c.0.bytes())
    }

    /// The shipped table's next course at the burn's age: today's courses in table order, each
    /// with the era's detour of it, then the era's whole past courses.
    /// A piece of today's course that the era's detour bypasses is skipped.
    fn next_shipped(&mut self) -> Option<TodayRiver> {
        loop {
            match self
                .reader
                .next_river()
                .expect("the shipped rivers parse (their tests say so)")
            {
                Some(r) => {
                    let r = era_course(&self.detours, r);
                    if !r.points.is_empty() {
                        return Some(r);
                    }
                }
                None => {
                    if let Some(r) = self.small.as_mut().and_then(SmallReader::next_course) {
                        return Some(r);
                    }
                    self.next_past += 1;
                    return self.past.get(self.next_past - 1).map(|&r| r.clone());
                }
            }
        }
    }

    /// The burnt nodes and their levels, for the river graph's beds.
    pub(crate) fn into_beds(self) -> BurntNodes {
        self.burnt
    }

    /// Up to about `budget` units (a course's reading and its levels are not split); returns
    /// whether every burnt node is lowered, and the units used (at least 1). The units do not
    /// depend on how the work is sliced. `mapped` holds the mapped lakes' nodes, ascending.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step<S: NodeSource>(
        &mut self,
        table: &TodayTable,
        lattice: &CubeLattice,
        elevation: &mut [f32],
        mapped: &[(u32, MappedLake)],
        is_ice: &dyn Fn(u32) -> bool,
        source: &S,
        budget: u32,
    ) -> (bool, u32) {
        let mut used = 0;
        while used < budget {
            if let Some(start) = self.applying {
                let burnt = &self.burnt;
                let end = start
                    .saturating_add((budget - used) as usize)
                    .min(burnt.list.len());
                for k in start..end {
                    let e = &mut elevation[burnt.list[k].0 as usize];
                    let route = burnt.routes[k];
                    // Never across sea level, so the burn changes no ocean (`route` is never below
                    // 0 m on land), except beside a mapped lake, where a node the course reads as
                    // land at the lake's surface is land. On land it is set: the course's fall of
                    // DEPRESSION_EPS_M a node may stand a little above the node's own height.
                    *e = if burnt.own[k] >= 0.0 {
                        route
                    } else {
                        e.min(route)
                    };
                }
                used += (end - start) as u32;
                self.applying = Some(end);
                if end == burnt.list.len() {
                    return (true, used);
                }
                continue;
            }
            if self.chaining {
                let (done, u) = self.burnt.chain_step(budget - used);
                used += u;
                if done {
                    self.chaining = false;
                    self.applying = Some(0);
                }
                continue;
            }
            if let Some((course, _)) = &mut self.course {
                let (done, u) = course.step(lattice, budget - used);
                used += u;
                if !done {
                    continue;
                }
                let (course, start) = self.course.take().expect("a course");
                let canyons = match table {
                    TodayTable::Shipped => course.stated_levels(self.age.date()),
                    TodayTable::Given(_) => HashMap::new(),
                };
                let nodes = course.finish_with_anchors();
                used += LEVEL_UNITS * nodes.len() as u32;
                // The shipped courses read their nodes' floors where the lattice is theirs.
                let floors = matches!(table, TodayTable::Shipped)
                    .then(|| {
                        if uses_hybrid(self.age) {
                            shipped_course_floors()
                        } else {
                            super::course_floor::historical_course_floors()
                        }
                    })
                    .filter(|f| f.n == lattice.n);
                let burnable = |v: u32| !is_ice(v) && source.todays_terrain(lattice.dir(v));
                let table = &self.table;
                let lake = |u: u32| {
                    mapped
                        .binary_search_by_key(&u, |&(i, _)| i)
                        .ok()
                        .map(|k| lake_surface(mapped[k].1, table))
                };
                let first = nodes.first().map(|&(v, _)| v);
                let burnt = &mut self.burnt;
                burnt.begin_course();
                if self.least_m3s > 0.0 {
                    let least = nodes.iter().map(|&(v, _)| (v, self.least_m3s));
                    burnt.least.extend(least);
                }
                course_levels(
                    &nodes,
                    |v| {
                        let near = lake_surface_near(lattice, v, lake);
                        let start = start.filter(|_| Some(v) == first);
                        let e = elevation[v as usize];
                        let e = floors.map_or(e, |f| f.floored(v, e));
                        let e = course_height(e, near, start);
                        canyons.get(&v).map_or(e, |&l| e.min(l))
                    },
                    burnable,
                    |a, b| lattice.distance_m(a, b),
                    |c| burnt.add(c),
                );
                continue;
            }
            let river = match table {
                TodayTable::Shipped => self.next_shipped(),
                TodayTable::Given(rivers) => {
                    self.next += 1;
                    rivers.get(self.next - 1).cloned()
                }
            };
            match river {
                Some(mut river) => {
                    used += course_read_units(&river);
                    // Retain the Bhagirathi downstream of the feeder junction.
                    if !super::params::is_present_day(self.age)
                        && river.name == "Ganges"
                        && river.points.first() == Some(&(24.806, 87.938))
                        && let Some(junction) =
                            river.points.iter().position(|p| *p == (24.516, 88.057))
                    {
                        river.points.drain(..junction);
                    }
                    let (lat, lon) = river.points[0];
                    let start = source
                        .mapped(geo_to_render(latlon_to_geo(lat, lon)))
                        .map(|l| lake_surface(l, &self.table));
                    self.burnt.course_minor = river.scalerank >= 8;
                    self.least_m3s = match table {
                        TodayTable::Shipped if lattice.n == HYDRO_RECENT_N => {
                            course_seats::least_m3s(&river.points, self.age)
                        }
                        _ => 0.0,
                    };
                    self.course = Some((RiverNodes::new(lattice, &river), start));
                }
                None => {
                    used += 1;
                    if self.burnt.list.is_empty() {
                        return (true, used);
                    }
                    self.chaining = true;
                }
            }
        }
        (false, used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_latlon, render_to_geo};

    /// Task 11d fix round 4: a course node reads a mapped lake's surface at its own node or a
    /// neighbour within reach, and a course's first node the lake its first point lies in.
    #[test]
    fn a_course_node_reads_a_lake_within_reach_at_its_surface() {
        let lattice = CubeLattice { n: 300 };
        let v = lattice.nearest(geo_to_render(latlon_to_geo(10.0, 10.0)));
        let u = lattice.neighbours(v)[0].expect("a neighbour");
        let lake = |x: u32| (x == u).then_some(120.0f32);
        assert_eq!(lake_surface_near(&lattice, v, lake), Some(120.0));
        assert_eq!(lake_surface_near(&lattice, u, lake), Some(120.0));
        // Two steps away the lake is out of reach.
        let far = lattice
            .neighbours(v)
            .into_iter()
            .flatten()
            .flat_map(|w| lattice.neighbours(w).into_iter().flatten())
            .find(|&w| lattice.distance_m(w, u) > 2.0 * lattice.mean_spacing_m())
            .expect("a node two steps off");
        assert_eq!(lake_surface_near(&lattice, far, lake), None);
        // A lake raises a node read below it; it never lowers one.
        assert_eq!(course_height(-50.0, Some(120.0), None), 120.0);
        assert_eq!(course_height(300.0, Some(120.0), None), 300.0);
        assert_eq!(course_height(-300.0, None, Some(120.0)), 120.0);
        assert_eq!(course_height(-300.0, None, None), -300.0);
    }

    #[test]
    fn a_minor_branch_cannot_capture_the_main_stem_in_either_table_order() {
        for order in [[false, true], [true, false]] {
            let mut burnt = BurntNodes::default();
            for minor in order {
                burnt.course_minor = minor;
                let successor = if minor { (22, 0.0) } else { (11, 2.0) };
                burnt.add(CourseLevel {
                    node: 1,
                    level: 5.0,
                    base: 1.0,
                    own: 5.0,
                    last: false,
                    succ: Some(successor),
                    bed: 3.0,
                    anchor: DVec3::X,
                });
            }
            assert_eq!(burnt.successors(), [(1, 11)]);
        }
    }

    #[test]
    fn the_shipped_table_parses() {
        assert!(
            today_rivers_json().len() <= 10_500_000,
            "{}",
            today_rivers_json().len()
        );
        let rivers = shipped_today_rivers();
        assert_eq!(parse_today_rivers(today_rivers_json()).unwrap(), rivers);
        assert!(rivers.len() >= 15_000, "{}", rivers.len());
        assert!(rivers.iter().any(|r| r.name == "Indus"));
        assert!(rivers.iter().any(|r| r.name == "Jhelum"));
        // The reader alone reads the same rivers.
        let mut reader = TodayRiverReader::new(today_rivers_json());
        let mut k = 0;
        while let Some(r) = reader.next_river().unwrap() {
            assert_eq!(&r, &rivers[k]);
            k += 1;
        }
        assert_eq!(k, rivers.len());
        assert_eq!(reader.next_river().unwrap(), None);
    }

    /// The shipped past courses parse; each detour fits each table its span reaches, and the
    /// Hakra and the Chautang join the Ghaggar's course, so the burn chains them.
    #[test]
    fn the_past_courses_fit_todays() {
        let past = shipped_past_rivers();
        let names: Vec<&str> = past.iter().map(|p| p.river.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Ravi",
                "Indus",
                "Hakra",
                "Chautang",
                "Euphrates",
                "Huang",
                "Brahmaputra",
                "Meghna",
                "Tista",
                "Pelusiac",
                "Canopic",
                "Gharraf",
                "Huang",
                "Indus",
                "Mississippi",
                "Mississippi",
                "Mississippi",
                "Shatt al Hillah",
                "Churchill"
            ]
        );
        for hybrid in [false, true] {
            let today = if hybrid {
                shipped_today_rivers()
            } else {
                historical_rivers()
            };
            for (p, plan) in past.iter().zip(shipped_plans(hybrid)) {
                let name = &p.river.name;
                assert!(p.span.0.0 > p.span.1.0, "{name}");
                let reaches = if hybrid {
                    uses_hybrid(p.span.1)
                } else {
                    !uses_hybrid(p.span.0)
                };
                assert_eq!(plan.is_some(), p.detour && reaches, "{name}");
                let Some(plan) = plan else { continue };
                let fits = today.iter().filter_map(|r| p.detoured(plan, r)).count();
                let rejoins_another = plan.rejoins.is_some_and(|r| r.0 != plan.leaves.0);
                let pieces = 1 + plan.bypassed.len() + usize::from(rejoins_another);
                let dried = today.iter().filter(|r| p.dries.contains(&r.name)).count();
                assert_eq!(
                    dried,
                    p.dries.len(),
                    "{name}: each dried course is in the table"
                );
                assert_eq!(fits, pieces + dried, "{name} (hybrid {hybrid})");
            }
        }
        let today = historical_rivers();
        let ghaggar = &today
            .iter()
            .find(|r| r.name == "Ghaggar-Hakra")
            .expect("the Ghaggar")
            .points;
        let course = |name: &str| &past.iter().find(|p| p.river.name == name).unwrap().river;
        assert_eq!(course("Hakra").points.first(), ghaggar.last());
        assert!(ghaggar.contains(course("Chautang").points.last().unwrap()));
        // A detour keeps the course's ends and replaces only the stretch between its own.
        let ravi = today.iter().find(|r| r.name == "Ravi").unwrap();
        let plan = shipped_plans(false)[0].as_ref().unwrap();
        let detoured = past[0].detoured(plan, ravi).unwrap();
        assert_eq!(detoured.points.first(), ravi.points.first());
        assert_eq!(detoured.points.last(), ravi.points.last());
        // The old bed passes Harappa (30.629 N, 72.864 E) a little north of the town.
        let by_harappa = |pts: &[(f64, f64)]| {
            pts.iter()
                .any(|&(la, lo)| (la - 30.642).abs() < 0.01 && (lo - 72.864).abs() < 0.01)
        };
        assert!(by_harappa(&detoured.points));
        assert!(!by_harappa(&ravi.points));
    }

    /// Harappa's age (2260 BCE) burns the detoured Ravi and Indus and the Hakra and Chautang
    /// after the curated courses. The last 250 years use the modern hybrid.
    #[test]
    fn the_burn_takes_the_eras_past_courses() {
        let courses = |age: YearsBp| {
            let mut burn = TodayBurn::new(Vec::new(), age);
            std::iter::from_fn(move || burn.next_shipped()).collect::<Vec<_>>()
        };
        assert_eq!(courses(YearsBp(0.0)), shipped_today_rivers());
        let changed = |now: &[TodayRiver], from: &[TodayRiver]| -> Vec<String> {
            assert_eq!(now.len(), from.len());
            let pairs = now.iter().zip(from).filter(|(a, b)| a != b);
            pairs.map(|(a, _)| a.name.clone()).collect()
        };
        // The Churchill ran over its falls until 1971.
        for age in [100.0, 169.0] {
            let modern = courses(YearsBp(age));
            assert_eq!(changed(&modern, shipped_today_rivers()), ["Churchill"]);
        }
        // In 1776 the Yellow River still ran to the Yellow Sea, the Brahmaputra east of the
        // Madhupur Tract and the Tista south from Jalpaiguri: the hybrid's one course of each
        // turns there, the rest is today's.
        let modern = courses(YearsBp(250.0));
        assert_eq!(changed(&modern, shipped_today_rivers()).len(), 4);
        assert_eq!(modern, era_courses(YearsBp(250.0)));
        let baseline = historical_rivers();
        // 1001 CE, and 1127 CE, before the Yellow River's span.
        for bce in [-1000.0, -1126.0] {
            assert_eq!(changed(&courses(bce_to_bp(bce)), baseline), ["Churchill"]);
        }
        let hash = crate::hydrology::ridged::table_hash(past_table_json());
        assert_eq!(
            crate::hydrology::ridged::historical_ridged_steps().table_hash,
            hash
        );
        assert_eq!(
            crate::hydrology::course_floor::historical_course_floors().table_hash,
            hash
        );
        let harappan = courses(bce_to_bp(2260.0));
        // Sumer's Euphrates bypasses today's middle piece and dries three western channels; the
        // Nile's Pelusiac and Canopic branches run beside today's two, and the Tigris's Gharraf
        // branch beside today's Tigris; the Mississippi runs down Bayou Teche.
        assert_eq!(harappan.len(), baseline.len() + 5 - 4);
        let tail: Vec<&str> = harappan[harappan.len() - 5..]
            .iter()
            .map(|r| r.name.as_str())
            .collect();
        assert_eq!(
            tail,
            ["Hakra", "Chautang", "Pelusiac", "Canopic", "Gharraf"]
        );
        let mut changed: Vec<&str> = baseline
            .iter()
            .filter(|b| !harappan.contains(b))
            .map(|b| b.name.as_str())
            .collect();
        changed.sort_unstable();
        changed.dedup();
        assert_eq!(
            changed,
            [
                "Atshan",
                "Churchill",
                "Euphrates",
                "Hindiyah Channel",
                "Indus",
                "Mississippi",
                "Ravi",
                "Shatt al Hillah"
            ]
        );
        assert_eq!(harappan, era_courses(bce_to_bp(2260.0)));
    }

    /// Until 1970 the Churchill comes down from its own head over the falls (53.594 N, 64.308 W)
    /// and takes today's course from the mouth of the southern branch, which has no course of its
    /// own then; from 1971 on it is today's alone.
    #[test]
    fn the_churchill_ran_over_its_falls_until_1970() {
        let churchill = |year: i32| -> TodayRiver {
            // Labrador's, down to Goose Bay: Manitoba has a Churchill too.
            let at_falls = |r: &TodayRiver| {
                r.name == "Churchill" && r.points.last().is_some_and(|p| p.1 > -61.0)
            };
            let courses = era_courses(YearsBp::of_year(year));
            let mut found: Vec<_> = courses.into_iter().filter(at_falls).collect();
            assert_eq!(found.len(), 1, "{year}");
            found.remove(0)
        };
        let by = |r: &TodayRiver, at: (f64, f64)| r.points.iter().any(|&p| patch_km(at, p) < 0.5);
        let (falls, south, below) = ((53.594, -64.308), (53.495, -64.54), (53.52328, -64.17241));
        let (old, new) = (churchill(1970), churchill(1971));
        assert!(by(&old, falls) && !by(&old, south) && by(&old, below));
        assert!(!by(&new, falls) && by(&new, south) && by(&new, below));
        assert_eq!(old.points.last(), new.points.last());
        let from = |r: &TodayRiver| {
            let k = r
                .points
                .iter()
                .position(|p| *p == below)
                .expect("the meeting");
            r.points[k..].to_vec()
        };
        assert_eq!(from(&old), from(&new));
    }

    /// A detour from its own head is one, and has no mouth of its own.
    #[test]
    fn only_a_detour_that_rejoins_has_a_head() {
        let row = |flags: &str| {
            format!(
                r#"{{"rivers": [{{"name": "A", "scalerank": 6, "bce": [10, 5], {flags}
                "points": [[1.0, 1.0], [2.0, 2.0]]}}]}}"#
            )
        };
        assert!(parse_past_rivers(&row(r#""detour": true, "head": true,"#)).unwrap()[0].head);
        assert!(!parse_past_rivers(&row(r#""detour": true,"#)).unwrap()[0].head);
        for wrong in [
            r#""head": true,"#,
            r#""detour": true, "head": true, "mouth": true,"#,
            r#""detour": true, "head": 1,"#,
        ] {
            assert!(parse_past_rivers(&row(wrong)).is_err(), "{wrong}");
        }
    }

    /// Sumer's Euphrates (3500-1720 BCE) leaves today's first piece of the river above Sippar
    /// and rejoins its third piece below Ur: at 2610 BCE the course runs on unbroken past Kish,
    /// Nippur, Shuruppak, Uruk and Ur, today's stretch by Samawah is gone, and in 1620 BCE
    /// today's course is back.
    #[test]
    fn sumers_euphrates_runs_past_its_cities() {
        let near = |pts: &[(f64, f64)], (lat, lon): (f64, f64), km: f64| {
            pts.iter().any(|&(a, b)| {
                let dx = (b - lon) * lat.to_radians().cos();
                111.2 * (dx * dx + (a - lat) * (a - lat)).sqrt() < km
            })
        };
        let euphrates = |age: f64| -> Vec<TodayRiver> {
            era_courses(bce_to_bp(age))
                .into_iter()
                .filter(|r| r.name == "Euphrates")
                .collect()
        };
        let sumer = euphrates(2610.0);
        assert_eq!(sumer.len(), 2, "the leaving piece, then the rejoined one");
        let (first, rest) = (&sumer[0].points, &sumer[1].points);
        assert_eq!(first.last(), rest.first(), "the pieces meet below Ur");
        for (town, at) in [
            ("Sippar", (33.059, 44.252)),
            ("Kish", (32.541, 44.599)),
            ("Nippur", (32.127, 45.230)),
            ("Shuruppak", (31.778, 45.510)),
            ("Uruk", (31.322, 45.638)),
            ("Ur", (30.962, 46.103)),
        ] {
            assert!(near(first, at, 3.0), "{town}");
        }
        let flat = |v: &[TodayRiver]| v.iter().flat_map(|r| r.points.clone()).collect::<Vec<_>>();
        let today = euphrates(1620.0);
        assert_eq!(today.len(), 3);
        assert!(
            !near(&flat(&today), (31.322, 45.638), 8.0),
            "today's passes 11 km off Uruk"
        );
        assert!(
            near(&flat(&today), (31.31, 45.28), 5.0),
            "and through Samawah"
        );
        assert!(
            !near(&flat(&sumer), (31.31, 45.28), 20.0),
            "which Sumer's does not"
        );
    }

    /// From 1128 to 1855 CE the Yellow River left today's course at Tongwaxiang (Lankao) for
    /// the Yellow Sea, past Xuzhou, Suqian and Huai'an: at the medieval stops and 1526 (the
    /// curated table) and 1776 (the modern hybrid) its course runs on unbroken from the Loess
    /// Plateau to the shore by Binhai, and today's lower river to the Bohai is gone; from 1857
    /// today's is back.
    #[test]
    fn the_yellow_river_ran_to_the_yellow_sea() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let lanzhou = (36.06, 103.83);
        let bohai_mouth = (37.77, 119.17);
        for (year, hybrid) in [
            (1200.0, false),
            (1350.0, false),
            (1450.0, false),
            (1526.0, false),
            (1776.0, true),
        ] {
            let courses = era_courses(bce_to_bp(1.0 - year));
            let river: Vec<&TodayRiver> = courses
                .iter()
                .filter(|r| r.points.last() == Some(&(34.2, 120.31)))
                .collect();
            assert_eq!(river.len(), 1, "{year}: one course reaches the old mouth");
            let pts = &river[0].points;
            if hybrid {
                assert!(
                    near(pts, lanzhou, 5.0),
                    "the hybrid's course runs from upstream"
                );
            }
            for (town, at, km) in [
                ("Lankao", (34.913, 114.776), 5.0),
                ("Xuzhou", (34.262, 117.185), 3.0),
                ("Suqian", (33.963, 118.278), 3.0),
                ("Qingkou", (33.577, 118.941), 1.0),
                ("Binhai", (34.018, 119.714), 1.0),
            ] {
                assert!(near(pts, at, km), "{year}: {town}");
            }
            let all: Vec<(f64, f64)> = courses.iter().flat_map(|r| r.points.clone()).collect();
            assert!(
                !near(&all, bohai_mouth, 5.0),
                "{year}: today's lower river is dry"
            );
        }
        let now: Vec<(f64, f64)> = era_courses(YearsBp(169.0))
            .iter()
            .flat_map(|r| r.points.clone())
            .collect();
        assert!(near(&now, bohai_mouth, 5.0), "1857 has today's course");
        assert!(!near(&now, (34.2, 120.31), 1.0));
    }

    /// The Mississippi's earlier delta courses: down Bayou Teche to Atchafalaya Bay (about
    /// 5700-3500 years ago), down Bayou La Loutre to Lake Borgne (the St. Bernard course, to about
    /// 1700 years ago) and down Bayou Lafourche to Port Fourchon (326-1000 CE). At a stop in each
    /// span one course runs to that mouth past its towns and today's river below where it leaves
    /// is dry; at 1026 CE today's course is back.
    #[test]
    fn the_mississippi_ran_down_its_older_courses() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let baton_rouge = (30.445, -91.192);
        let new_orleans = (29.949, -90.14);
        let belle_chasse = (29.786, -90.024);
        let spans = [
            (
                2260.0,
                (29.53, -91.28),
                vec![
                    ("Port Barre", (30.56, -91.954)),
                    ("New Iberia", (30.004, -91.819)),
                    ("Franklin", (29.793, -91.501)),
                ],
                vec![baton_rouge, new_orleans],
            ),
            (
                630.0,
                (29.9, -89.66),
                vec![
                    ("Violet", (29.896, -89.898)),
                    ("Yscloskey", (29.842, -89.688)),
                ],
                vec![belle_chasse],
            ),
            (
                -749.0,
                (29.119, -90.162),
                vec![
                    ("Thibodaux", (29.796, -90.823)),
                    ("Golden Meadow", (29.379, -90.26)),
                ],
                vec![new_orleans],
            ),
        ];
        for (bce, mouth, towns, dry) in &spans {
            let courses = era_courses(bce_to_bp(*bce));
            let river: Vec<&TodayRiver> = courses
                .iter()
                .filter(|r| r.name == "Mississippi" && r.points.last() == Some(mouth))
                .collect();
            assert_eq!(river.len(), 1, "{bce}: one course to {mouth:?}");
            let pts = &river[0].points;
            assert!(
                near(pts, (31.293, -91.529), 1.0),
                "{bce}: it runs from upstream"
            );
            for (town, at) in towns {
                assert!(near(pts, *at, 3.0), "{bce}: {town}");
            }
            let all: Vec<(f64, f64)> = courses
                .iter()
                .filter(|r| r.name == "Mississippi")
                .flat_map(|r| r.points.clone())
                .collect();
            for at in dry {
                assert!(
                    !near(&all, *at, 2.0),
                    "{bce}: today's river by {at:?} is dry"
                );
            }
        }
        let courses = era_courses(bce_to_bp(-1025.0));
        let all: Vec<(f64, f64)> = courses.iter().flat_map(|r| r.points.clone()).collect();
        assert!(
            near(&all, new_orleans, 1.0),
            "1026 CE: today's river by New Orleans"
        );
        assert!(near(&all, belle_chasse, 1.0), "1026 CE: and below it");
        for (_, mouth, _, _) in &spans {
            assert!(
                !courses
                    .iter()
                    .any(|r| r.name == "Mississippi" && r.points.last() == Some(mouth)),
                "1026 CE: no course to {mouth:?}"
            );
        }
    }

    /// Until 1758 the Indus left today's course below Hala for the Nasarpur course, east of
    /// Hyderabad, past Nasarpur to the delta's apex by Tando Muhammad Khan and back west to
    /// today's at Jherruck: at each stop from 1200 to 1526 its course runs on unbroken past both
    /// towns and today's river by Kotri is dry; at 1776 today's course is back.
    #[test]
    fn the_indus_ran_past_nasarpur() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let kotri = (25.395, 68.31);
        for year in [1200.0, 1350.0, 1450.0, 1526.0] {
            let courses = era_courses(bce_to_bp(1.0 - year));
            let indus: Vec<&TodayRiver> = courses
                .iter()
                .filter(|r| {
                    // From the head of Tarbela Dam's canyon, or from the mapped course's own.
                    let head = r.points.first().copied().unwrap();
                    r.name == "Indus" && patch_km((34.086, 72.707), head) < 3.0
                })
                .collect();
            assert_eq!(indus.len(), 1, "{year}: one course runs from Attock");
            let pts = &indus[0].points;
            for (town, at) in [
                ("Nasarpur", (25.52, 68.62)),
                ("Tando Muhammad Khan", (25.12, 68.54)),
                ("Thatta", (24.747, 67.924)),
            ] {
                assert!(near(pts, at, 9.0), "{year}: {town}");
            }
            assert!(near(pts, (25.52, 68.62), 3.0), "{year}: by Nasarpur");
            let all: Vec<(f64, f64)> = courses.iter().flat_map(|r| r.points.clone()).collect();
            assert!(
                !near(&all, kotri, 3.0),
                "{year}: today's river by Kotri is dry"
            );
        }
        let later: Vec<(f64, f64)> = era_courses(bce_to_bp(-1775.0))
            .iter()
            .flat_map(|r| r.points.clone())
            .collect();
        assert!(near(&later, kotri, 3.0), "1776: today's river by Kotri");
        assert!(!near(&later, (25.52, 68.62), 3.0), "1776: none by Nasarpur");
    }

    /// From 602 BCE to 11 CE the Yellow River left today's course below Guangwu for the Bohai
    /// north of Shandong, past Hua, Daming, Guantao, Gaotang and Dezhou to the sea east of
    /// Huanghua: at 420 and 230 BCE its course runs on unbroken from Sanmenxia, and today's
    /// lower river past Kaifeng and Jinan is gone; at 630 BCE and 26 CE neither holds.
    #[test]
    fn the_yellow_river_ran_north_to_huanghua() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let mouth = (38.38, 117.62);
        let reaching = |courses: &[TodayRiver]| -> Vec<TodayRiver> {
            courses
                .iter()
                .filter(|r| r.points.last() == Some(&mouth))
                .cloned()
                .collect()
        };
        for bce in [420.0, 230.0] {
            let courses = era_courses(bce_to_bp(bce));
            let river = reaching(&courses);
            assert_eq!(river.len(), 1, "{bce} BCE: one course reaches Huanghua");
            let pts = &river[0].points;
            assert!(
                near(pts, (34.637, 110.27), 1.0),
                "{bce} BCE: it runs from Sanmenxia"
            );
            for (town, at, km) in [
                ("Hua", (35.577, 114.518), 5.0),
                ("Daming", (36.282, 115.141), 7.0),
                ("Guantao", (36.544, 115.281), 5.0),
                ("Gaotang", (36.857, 116.222), 3.0),
                ("Dezhou", (37.436, 116.353), 3.0),
                ("Dongguang", (37.882, 116.543), 5.0),
            ] {
                assert!(near(pts, at, km), "{bce} BCE: {town}");
            }
            let all: Vec<(f64, f64)> = courses.iter().flat_map(|r| r.points.clone()).collect();
            for (place, at) in [("Kaifeng", (34.898, 114.303)), ("Jinan", (36.74, 116.859))] {
                assert!(
                    !near(&all, at, 3.0),
                    "{bce} BCE: today's river by {place} is dry"
                );
            }
        }
        for bce in [630.0, -25.0] {
            let courses = era_courses(bce_to_bp(bce));
            assert!(
                reaching(&courses).is_empty(),
                "{bce}: no course to Huanghua"
            );
            let all: Vec<(f64, f64)> = courses.iter().flat_map(|r| r.points.clone()).collect();
            assert!(
                near(&all, (36.74, 116.859), 3.0),
                "{bce}: today's river by Jinan"
            );
        }
    }

    /// Before about 1800 the Brahmaputra ran east of the Madhupur Tract, past Jamalpur,
    /// Mymensingh and Toke to the Meghna at Bhairab Bazar (which the curated table lacks, so a
    /// course of the Meghna joins it there), and the Jamuna below its offtake was dry; in 1776 the Tista ran south from Jalpaiguri down the Karatoya, its lower course to
    /// Chilmari dry. Both tables (1200 to 1526, and 1776); 1857 has today's courses.
    #[test]
    fn the_brahmaputra_ran_east_of_the_madhupur_tract() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let all = |courses: &[TodayRiver]| -> Vec<(f64, f64)> {
            courses.iter().flat_map(|r| r.points.clone()).collect()
        };
        let dibrugarh = (27.48, 94.91);
        let jamuna = (24.55, 89.768);
        let lower_tista = (25.674, 89.538);
        for year in [1200.0, 1350.0, 1450.0, 1526.0, 1776.0] {
            let courses = era_courses(bce_to_bp(1.0 - year));
            let old: Vec<&TodayRiver> = courses
                .iter()
                .filter(|r| r.name == "Brahmaputra" && r.points.last() == Some(&(24.027, 90.981)))
                .collect();
            assert_eq!(old.len(), 1, "{year}: one course reaches Bhairab Bazar");
            let pts = &old[0].points;
            assert!(near(pts, dibrugarh, 6.0), "{year}: it runs from upstream");
            for (town, at) in [
                ("Jamalpur", (24.925, 89.95)),
                ("Mymensingh", (24.75, 90.40)),
                ("Toke", (24.26, 90.65)),
            ] {
                assert!(near(pts, at, 2.0), "{year}: {town}");
            }
            assert!(
                !near(&all(&courses), jamuna, 1.0),
                "{year}: the Jamuna is dry"
            );
            // The curated table has no Meghna to carry it on from Bhairab Bazar; the hybrid has.
            let meghna: Vec<&TodayRiver> = courses.iter().filter(|r| r.name == "Meghna").collect();
            assert_eq!(
                meghna.len(),
                usize::from(year < 1776.0),
                "{year}: the Meghna"
            );
            if let Some(meghna) = meghna.first() {
                assert_eq!(meghna.points.first(), pts.last());
                assert!(near(&meghna.points, (23.23, 90.63), 2.0), "past Chandpur");
            }
            let tista: Vec<&TodayRiver> = courses
                .iter()
                .filter(|r| r.points.last() == Some(&(26.235, 88.685)))
                .collect();
            assert_eq!(
                tista.len(),
                usize::from(year == 1776.0),
                "{year}: the Tista south"
            );
            if let Some(tista) = tista.first() {
                assert!(
                    near(&tista.points, (27.18, 88.53), 3.0),
                    "it runs from Sikkim"
                );
                assert!(
                    near(&tista.points, (26.35, 88.737), 1.0),
                    "down the Karatoya"
                );
            }
            assert_eq!(
                near(&all(&courses), lower_tista, 2.0),
                year < 1776.0,
                "{year}: the Tista to Chilmari"
            );
        }
        let now = all(&era_courses(YearsBp(169.0)));
        assert!(near(&now, jamuna, 0.1), "1857 has the Jamuna");
        assert!(
            near(&now, lower_tista, 2.0),
            "1857 has the Tista to Chilmari"
        );
    }

    /// The Nile's Pelusiac (3000 BCE-25 CE) and Canopic (3000 BCE-900 CE) branches run as
    /// distributaries beside today's Damietta and Rosetta branches: whole courses past their
    /// towns that leave a point of today's branch, where each offtake splits the water on the
    /// recent lattice, away from the barrages' fork.
    #[test]
    fn the_niles_old_branches_leave_todays() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let lattice = CubeLattice {
            n: super::super::params::HYDRO_RECENT_N,
        };
        let course = |name: &str, bce: f64| {
            era_courses(bce_to_bp(bce))
                .into_iter()
                .find(|r| r.name == name)
        };
        let barrages = super::super::delta::surveyed_heads(false);
        for bce in [2975.0, 630.0, 230.0] {
            let pelusiac = course("Pelusiac", bce).expect("the Pelusiac runs");
            for (site, at) in [
                ("Bubastis", (30.573, 31.51)),
                ("Avaris", (30.787, 31.821)),
                ("Pelusium", (31.042, 32.545)),
            ] {
                assert!(near(&pelusiac.points, at, 3.0), "{bce} BCE: {site}");
            }
            let canopic = course("Canopic", bce).expect("the Canopic runs");
            for (site, at) in [
                ("Naukratis", (30.901, 30.593)),
                ("Schedia", (31.138, 30.189)),
            ] {
                assert!(near(&canopic.points, at, 2.0), "{bce} BCE: {site}");
            }
            for branch in ["Damietta Branch", "Rosetta Branch"] {
                assert!(
                    course(branch, bce).is_some(),
                    "{bce} BCE: {branch} still runs"
                );
            }
            let burnt: Vec<u32> = ["Damietta Branch", "Rosetta Branch"]
                .iter()
                .flat_map(|name| today_river_nodes(&lattice, &course(name, bce).unwrap()))
                .collect();
            let offtakes: Vec<Offtake> = era_offtakes(&lattice, bce_to_bp(bce))
                .into_iter()
                .filter(|o| burnt.contains(&o.head))
                .collect();
            assert_eq!(offtakes.len(), 2, "{bce} BCE");
            for o in offtakes {
                assert_eq!(o.share, 0.5);
                assert!(
                    burnt.contains(&o.head) && burnt.contains(&o.parent),
                    "{o:?}"
                );
                assert!(!barrages.contains(&o.head), "{o:?}");
                let ns = lattice.neighbours(o.head);
                assert!(
                    ns.contains(&Some(o.arm)) && ns.contains(&Some(o.parent)),
                    "{o:?}"
                );
            }
        }
        // In 850 CE only the Canopic still ran; by 1026 neither.
        assert!(course("Pelusiac", -849.0).is_none());
        assert!(course("Canopic", -849.0).is_some());
        assert_eq!(era_offtakes(&lattice, bce_to_bp(-849.0)).len(), 1);
        assert_eq!(
            era_offtakes(&lattice, bce_to_bp(2975.0)).len(),
            3,
            "with the Gharraf"
        );
        assert!(era_offtakes(&lattice, bce_to_bp(-1025.0)).is_empty());
    }

    /// In the third millennium BCE (3000-2000) a branch of the Tigris ran along today's Shatt
    /// al-Gharraf: from Kut past Girsu, Lagash and Nina to the Euphrates, taking half the water
    /// at Kut while today's Tigris to Qurna still ran. By 1930 BCE it is gone.
    #[test]
    fn the_tigris_ran_past_girsu_and_lagash() {
        let near =
            |pts: &[(f64, f64)], at: (f64, f64), km: f64| pts.iter().any(|&p| patch_km(at, p) < km);
        let lattice = CubeLattice {
            n: super::super::params::HYDRO_RECENT_N,
        };
        let course = |name: &str, bce: f64| {
            era_courses(bce_to_bp(bce))
                .into_iter()
                .filter(|r| r.name == name)
                .collect::<Vec<_>>()
        };
        for bce in [2975.0, 2610.0, 2260.0] {
            let gharraf = course("Gharraf", bce);
            assert_eq!(gharraf.len(), 1, "{bce} BCE");
            let pts = &gharraf[0].points;
            for (site, at, km) in [
                ("Kut", (32.511, 45.807), 0.1),
                ("Qalat Sukkar", (31.86, 46.08), 2.0),
                ("Girsu", (31.56, 46.1747), 4.0),
                ("Lagash", (31.4182, 46.411), 4.0),
                ("Nina", (31.35, 46.45), 4.5),
            ] {
                assert!(near(pts, at, km), "{bce} BCE: {site}");
            }
            let tigris = course("Tigris", bce);
            let all =
                |rs: &[TodayRiver]| rs.iter().flat_map(|r| r.points.clone()).collect::<Vec<_>>();
            assert!(
                all(&tigris).contains(&(31.019, 47.434)),
                "{bce} BCE: today's Tigris still runs to Qurna"
            );
            let euphrates = all(&course("Euphrates", bce));
            assert!(
                euphrates.contains(pts.last().unwrap()),
                "{bce} BCE: it joins the Euphrates"
            );
            let tigris_nodes: Vec<u32> = tigris
                .iter()
                .flat_map(|r| today_river_nodes(&lattice, r))
                .collect();
            let at_kut: Vec<Offtake> = era_offtakes(&lattice, bce_to_bp(bce))
                .into_iter()
                .filter(|o| tigris_nodes.contains(&o.head))
                .collect();
            assert_eq!(at_kut.len(), 1, "{bce} BCE");
            assert!(tigris_nodes.contains(&at_kut[0].parent), "{at_kut:?}");
            // The Tigris's first piece ends at Kut: its node above holds the river to the fork.
            let above = at_kut[0].above.expect("a node above Kut");
            assert!(tigris_nodes.contains(&above), "{at_kut:?}");
            assert!(lattice.neighbours(at_kut[0].head).contains(&Some(above)));
        }
        assert!(course("Gharraf", 1930.0).is_empty());
    }

    /// A detour may leave one piece of a course and rejoin a later one: the piece it leaves ends
    /// along it, the piece it rejoins starts at its last point, the pieces between run dry, and
    /// so do the courses it names in "dries".
    #[test]
    fn a_detour_can_span_pieces_of_a_course() {
        let river = |name: &str, pts: &[(f64, f64)]| TodayRiver {
            name: name.into(),
            scalerank: 3,
            points: pts.to_vec(),
        };
        let table = vec![
            river("r", &[(0.0, 0.0), (0.0, 1.0), (0.0, 2.0)]),
            river("r", &[(0.0, 2.0), (0.0, 3.0)]),
            river("r", &[(0.0, 3.004), (0.0, 4.0), (0.0, 5.0), (0.0, 6.0)]),
            river("r", &[(5.0, 5.0), (6.0, 6.0)]),
            river("side", &[(0.0, 2.0), (1.0, 2.0)]),
        ];
        let json = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "dries": ["side"],
            "points": [[0, 1], [1, 2], [1, 3], [0, 5]]}]}"#;
        let p = parse_past_rivers(json).unwrap().remove(0);
        assert_eq!(p.dries, ["side"]);
        let plan = p.resolve(&table).unwrap().unwrap();
        assert_eq!(plan.bypassed, [[(0.0, 2.0), (0.0, 3.0)]]);
        let got: Vec<Option<Vec<(f64, f64)>>> = table
            .iter()
            .map(|r| p.detoured(&plan, r).map(|r| r.points))
            .collect();
        assert_eq!(
            got,
            [
                Some(vec![
                    (0.0, 0.0),
                    (0.0, 1.0),
                    (1.0, 2.0),
                    (1.0, 3.0),
                    (0.0, 5.0)
                ]),
                Some(vec![]),
                Some(vec![(0.0, 5.0), (0.0, 6.0)]),
                None,
                Some(vec![]),
            ]
        );
        // On one piece, the detour splices as before, bypassing nothing.
        let one = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "points": [[0, 4], [1, 4.5], [0, 6]]}]}"#;
        let q = parse_past_rivers(one).unwrap().remove(0);
        let plan = q.resolve(&table).unwrap().unwrap();
        assert!(plan.bypassed.is_empty());
        assert_eq!(plan.rejoins.unwrap().0, plan.leaves.0);
        assert_eq!(
            q.detoured(&plan, &table[2]).unwrap().points,
            [(0.0, 3.004), (0.0, 4.0), (1.0, 4.5), (0.0, 6.0)]
        );
        assert_eq!(q.detoured(&plan, &table[1]), None);
        // Pieces that do not chain to the last point are an error.
        let lost = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "points": [[0, 1], [5.5, 5.5], [6, 6]]}]}"#;
        let l = parse_past_rivers(lost).unwrap().remove(0);
        assert!(l.resolve(&table).is_err());
    }

    /// A detour to its own mouth leaves today's course and rejoins nothing: the pieces below
    /// run dry. Where no point of today's course is the detour's end (the hybrid's courses lie on
    /// other points), the course runs to its point nearest the end, if within
    /// [`DETOUR_END_KM`], and an unnamed course stands in where no course of the name is near.
    #[test]
    fn a_detour_can_run_to_its_own_mouth_from_near_a_course() {
        let river = |name: &str, pts: &[(f64, f64)]| TodayRiver {
            name: name.into(),
            scalerank: 3,
            points: pts.to_vec(),
        };
        let named = vec![
            river("r", &[(0.0, 0.0), (0.0, 1.0), (0.0, 2.0)]),
            river("r", &[(0.0, 2.0), (0.0, 3.0)]),
            river("r", &[(0.0, 3.0), (0.0, 4.0)]),
            river("s", &[(0.0, 2.0), (1.0, 2.0)]),
        ];
        let json = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "mouth": true, "points": [[0.02, 1], [-1, 1.5], [-2, 2]]}]}"#;
        let p = parse_past_rivers(json).unwrap().remove(0);
        assert!(p.mouth);
        let plan = p.resolve(&named).unwrap().unwrap();
        assert_eq!(plan.leaves, ([(0.0, 0.0), (0.0, 2.0)], Some(1)));
        assert_eq!(plan.rejoins, None);
        let got: Vec<Option<Vec<(f64, f64)>>> = named
            .iter()
            .map(|r| p.detoured(&plan, r).map(|r| r.points))
            .collect();
        assert_eq!(
            got,
            [
                Some(vec![
                    (0.0, 0.0),
                    (0.0, 1.0),
                    (0.02, 1.0),
                    (-1.0, 1.5),
                    (-2.0, 2.0)
                ]),
                Some(vec![]),
                Some(vec![]),
                None,
            ]
        );
        // An unnamed course (the hybrid's) is cut at its point nearest the detour's start.
        let unnamed = vec![
            river("", &[(0.0, 0.0), (0.01, 0.99), (0.0, 2.0), (0.0, 4.0)]),
            river("", &[(1.0, 1.0), (0.03, 1.0)]),
        ];
        let plan = p.resolve(&unnamed).unwrap().unwrap();
        assert_eq!(plan.leaves.1, Some(1));
        assert_eq!(
            p.detoured(&plan, &unnamed[0]).unwrap().points,
            [
                (0.0, 0.0),
                (0.01, 0.99),
                (0.02, 1.0),
                (-1.0, 1.5),
                (-2.0, 2.0)
            ]
        );
        assert_eq!(p.detoured(&plan, &unnamed[1]), None);
        // Past the reach, nothing holds the start.
        let far = vec![river("", &[(0.0, 0.0), (0.1, 1.0), (0.0, 2.0)])];
        assert!(p.resolve(&far).is_err());
        // A rejoining end near a later point of the same course splices in between.
        let back = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "points": [[0.02, 1], [1, 1.5], [0.01, 2.0]]}]}"#;
        let b = parse_past_rivers(back).unwrap().remove(0);
        let plan = b.resolve(&unnamed).unwrap().unwrap();
        assert_eq!(plan.rejoins, Some((plan.leaves.0, 2)));
        assert_eq!(
            b.detoured(&plan, &unnamed[0]).unwrap().points,
            [
                (0.0, 0.0),
                (0.01, 0.99),
                (0.02, 1.0),
                (1.0, 1.5),
                (0.01, 2.0),
                (0.0, 2.0),
                (0.0, 4.0)
            ]
        );
    }

    #[test]
    fn bad_past_tables_are_errors() {
        let table = |extra: &str| {
            format!(
                r#"{{"rivers": [{{"name": "a", "scalerank": 8, "points": [[1, 2], [3, 4]]{extra}}}]}}"#
            )
        };
        assert!(parse_past_rivers(&table(r#", "bce": [2000, 1000]"#)).is_ok());
        assert!(parse_past_rivers(&table("")).is_err());
        assert!(parse_past_rivers(&table(r#", "bce": [1000, 2000]"#)).is_err());
        assert!(parse_past_rivers(&table(r#", "bce": [2000]"#)).is_err());
        assert!(parse_past_rivers(&table(r#", "bce": [2000, 1000], "detour": 1"#)).is_err());
        assert!(parse_past_rivers(&table(r#", "bce": [2000, 1000], "dries": ["b"]"#)).is_err());
        assert!(parse_past_rivers(&table(r#", "bce": [2000, 1000], "mouth": true"#)).is_err());
        assert!(
            parse_past_rivers(&table(
                r#", "bce": [2000, 1000], "detour": true, "mouth": 1"#
            ))
            .is_err()
        );
        assert!(
            parse_past_rivers(&table(
                r#", "bce": [2000, 1000], "detour": true, "dries": "b""#
            ))
            .is_err()
        );
        assert!(
            parse_past_rivers(&table(
                r#", "bce": [2000, 1000], "detour": true, "dries": [1]"#
            ))
            .is_err()
        );
        let p = parse_past_rivers(&table(r#", "bce": [2000, 1000], "detour": true"#)).unwrap();
        assert!(p[0].detour);
        assert!(p[0].runs_at(bce_to_bp(1500.0)));
        assert!(p[0].runs_at(bce_to_bp(2000.0)) && p[0].runs_at(bce_to_bp(1000.0)));
        assert!(!p[0].runs_at(bce_to_bp(2001.0)) && !p[0].runs_at(bce_to_bp(999.0)));
    }

    #[test]
    fn bad_river_tables_are_errors() {
        let ok = r#"{"comment": "the \"rivers\" here", "rivers": [
            {"name": "a", "scalerank": 3, "points": [[1, 2], [1.5, 2]]},
            {"name": "", "scalerank": 7, "points": [[1, 2], [1.5, 2.5], [2, 3]]}
        ], "source": "s"}"#;
        let got = parse_today_rivers(ok).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[1].points, vec![(1.0, 2.0), (1.5, 2.5), (2.0, 3.0)]);
        assert_eq!(parse_today_rivers(r#"{"rivers": []}"#).unwrap(), vec![]);
        for bad in [
            "{}",
            r#"{"rivers": {}}"#,
            r#"{"rivers": [{"name": "a", "scalerank": 3, "points": [[1, 2]]}]}"#,
            r#"{"rivers": [{"name": "a", "scalerank": 3, "points": [[1, 2], [95, 2]]}]}"#,
            r#"{"rivers": [{"name": "a", "scalerank": 3, "points": [[1, 2], [1, 2, 3]]}]}"#,
            r#"{"rivers": [{"scalerank": 3, "points": [[1, 2], [1, 3]]}]}"#,
            r#"{"rivers": [{"name": "a", "points": [[1, 2], [1, 3]]}]}"#,
            r#"{"rivers": [{"name": "a", "scalerank": 3, "points": [[1, 2], [1, 3]]}"#,
        ] {
            assert!(parse_today_rivers(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn river_nodes_run_node_to_node() {
        let lattice = CubeLattice { n: 900 };
        let mut total = 0;
        for river in shipped_today_rivers() {
            let nodes = today_river_nodes(&lattice, river);
            assert!(!nodes.is_empty(), "{}", river.name);
            for w in nodes.windows(2) {
                assert!(
                    lattice.neighbours(w[0]).contains(&Some(w[1])),
                    "{}: {w:?}",
                    river.name
                );
            }
            let seats = course_seats::seats_on(&lattice, &river.points);
            for w in nodes.windows(3) {
                let k = lattice
                    .neighbours(w[0])
                    .iter()
                    .position(|&u| u == Some(w[2]));
                assert!(
                    k.is_none_or(|k| k % 2 == 0)
                        || seated(&seats, w[1])
                        || reach_corner(&lattice, w[1]),
                    "{}: an L-shaped corner at {w:?}",
                    river.name
                );
            }
            let mut sorted = nodes.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), nodes.len(), "{}: a repeat", river.name);
            total += nodes.len();
        }
        assert!(total > 25_000, "{total}");
        // Stepping in small blocks finds the same nodes.
        let river = shipped_today_rivers()
            .iter()
            .find(|r| r.name == "Indus")
            .unwrap();
        let mut blocks = RiverNodes::new(&lattice, river);
        let mut steps = 0;
        while !blocks.step(&lattice, 3).0 {
            steps += 1;
        }
        assert!(steps > 10);
        assert_eq!(blocks.finish(), today_river_nodes(&lattice, river));
        // A loop back to an earlier node is cut: out 50 km east and back again.
        let there_and_back = TodayRiver {
            scalerank: 1,
            name: "loop".into(),
            points: vec![(10.0, 20.0), (10.0, 20.45), (10.0, 20.0), (10.5, 20.0)],
        };
        let nodes = today_river_nodes(&lattice, &there_and_back);
        assert_eq!(
            nodes[0],
            lattice.nearest(geo_to_render(latlon_to_geo(10.0, 20.0)))
        );
        for w in nodes.windows(2) {
            assert!(lattice.neighbours(w[0]).contains(&Some(w[1])), "{w:?}");
        }
        let lon = |v: u32| geo_to_latlon(render_to_geo(lattice.dir(v))).1;
        assert!(
            nodes.iter().all(|&v| lon(v) < 20.1),
            "the eastward loop is gone"
        );
        // A hairpin keeps its apex: the Jhelum turns south at Muzaffarabad (34.335, 73.454).
        let jhelum = shipped_today_rivers()
            .iter()
            .find(|r| r.name == "Jhelum" && r.points[0].0 > 34.0)
            .unwrap();
        let apex = lattice.nearest(geo_to_render(latlon_to_geo(34.335, 73.454)));
        assert!(today_river_nodes(&lattice, jhelum).contains(&apex));
    }

    /// Task 11d fix round 1 (the owner: "Hand-add delta channels"): each cited channel runs node
    /// to node (as every course, above) to within 10 km of its cited mouth, and the three that
    /// continue a Natural Earth course start on its last point.
    #[test]
    fn the_hand_added_delta_channels_reach_their_mouths() {
        let lattice = CubeLattice { n: 900 };
        let rivers = shipped_today_rivers();
        let km = |a: DVec3, b: DVec3| a.angle_between(b) * 6_371.0;
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0;
        for (name, mouth, continues) in [
            ("Yangtze estuary", (31.39361, 121.98306), true),
            ("Hau (Bassac)", (9.51667, 106.21667), true),
            ("Tien", (10.19, 106.75), true),
            ("Rio Grande (Orinoco)", (8.60722, -60.41083), false),
        ] {
            let river = rivers
                .iter()
                .find(|r| r.name == name)
                .unwrap_or_else(|| panic!("no {name}"));
            let nodes = today_river_nodes(&lattice, river);
            assert!(nodes.len() >= 5, "{name}: {nodes:?}");
            let last = lattice.dir(nodes[nodes.len() - 1]).0;
            assert!(km(last, at(mouth.0, mouth.1)) < 10.0, "{name}");
            let first = river.points[0];
            let joins = rivers
                .iter()
                .any(|r| r.name != name && r.points[r.points.len() - 1] == first);
            assert_eq!(joins, continues, "{name}");
        }
    }

    #[test]
    fn the_lower_indus_runs_upstream_first() {
        // The Indus's longest part reaches the sea.
        let indus = shipped_today_rivers()
            .iter()
            .filter(|r| r.name == "Indus")
            .max_by_key(|r| r.points.len())
            .unwrap();
        let (first, last) = (indus.points[0], indus.points[indus.points.len() - 1]);
        assert!(first.0 > last.0 + 5.0, "{first:?} to {last:?}");
        assert!(last.0 < 25.0, "it ends by the sea: {last:?}");
        // By Sehwan (26.4, 67.9), west of where the lattice ran it.
        assert!(
            indus
                .points
                .iter()
                .any(|&(lat, lon)| (lat - 26.4).abs() < 0.15 && (lon - 67.9).abs() < 0.15),
            "{:?}",
            indus.points
        );
    }

    #[test]
    fn small_courses_are_cut_where_they_run_beside_a_protected_line() {
        // A protected line due north along 30° E; a small course runs east to it, follows it
        // for a while about 5 km off, then leaves eastward.
        let line: Vec<(f64, f64)> = (0..=20)
            .map(|k| (10.0 + 0.05 * f64::from(k), 30.0))
            .collect();
        let course = TodayRiver {
            name: String::new(),
            scalerank: 8,
            points: vec![
                (10.2, 30.5),
                (10.2, 30.3),
                (10.2, 30.045),
                (10.4, 30.045),
                (10.6, 30.045),
                (10.6, 30.3),
                (10.6, 30.5),
            ],
        };
        // The first stretch keeps the point inside the corridor, so it still reaches the line;
        // the edges beside it go; the last stretch starts at the last point beside it.
        let far = TodayRiver {
            points: vec![(20.0, 40.0), (20.1, 40.1)],
            ..course.clone()
        };
        // A course mostly beside the line maps that river again: left out whole.
        let again = TodayRiver {
            points: vec![(10.0, 30.02), (10.3, 30.02), (10.6, 30.02), (10.7, 30.3)],
            ..course.clone()
        };
        assert_eq!(
            small_course_pieces(&[course, far, again], &[&line]),
            [(0, 0, 2), (0, 4, 6), (1, 0, 1)]
        );
    }

    #[test]
    fn the_shipped_hybrid_courses_stop_at_lake_shores() {
        // `hybrid_terrain DIR` cut the table before it was installed; cutting it again changes
        // nothing, so its floors and steps were baked against these bytes.
        let (again, cut) = hybrid_cut_at_lakes(today_rivers_json());
        assert_eq!(cut, 0);
        assert_eq!(again, today_rivers_json());
    }

    #[test]
    fn a_hybrid_course_through_a_lake_splits_at_its_shores() {
        // Lake Victoria's nodes lie on the equator at 33° E; a course across it splits into the
        // reach above the lake and the reach below, each written as it was, and one wholly in
        // the lake, last in the array, goes with the comma before it.
        let json = "{\"comment\": \"t\",\n\"rivers\": [\n\
            {\"name\":\"Kept\",\"scalerank\":3,\"points\":[[-1.0,33.0],[1.0,33.0]]},\n\
            {\"name\":\"\",\"scalerank\":8,\"points\":[[-3.0,33.0],[-2.5,33.0],[-1.0,33.0],[0.0,33.0],[2.5,34.0],[3.0,34.0]]},\n\
            {\"name\":\"\",\"scalerank\":8,\"points\":[[-1.0,33.0],[-0.5,33.0]]}\n]}\n";
        let (cut, n) = hybrid_cut_at_lakes(json);
        assert_eq!(n, 2);
        assert_eq!(
            cut,
            "{\"comment\": \"t\",\n\"rivers\": [\n\
            {\"name\":\"Kept\",\"scalerank\":3,\"points\":[[-1.0,33.0],[1.0,33.0]]},\n\
            {\"name\":\"\",\"scalerank\":8,\"points\":[[-3.0,33.0],[-2.5,33.0]]},\n\
            {\"name\":\"\",\"scalerank\":8,\"points\":[[2.5,34.0],[3.0,34.0]]}\n]}\n"
        );
        parse_today_rivers(&cut).expect("the cut table parses");
    }

    #[test]
    fn small_courses_stop_at_lake_shores() {
        let p: Vec<(f64, f64)> = (0..10).map(|i| (0.0, f64::from(i))).collect();
        // Points 3-4 and 7 lie in lakes: the stretch 1..=9 splits round them.
        let wet = |q: (f64, f64)| [3.0, 4.0, 7.0].contains(&q.1);
        assert_eq!(
            off_mapped_lakes(&p, 1, 9, wet),
            vec![(1, 2), (5, 6), (8, 9)]
        );
        assert_eq!(off_mapped_lakes(&p, 0, 9, |_| false), vec![(0, 9)]);
        assert!(off_mapped_lakes(&p, 0, 9, |_| true).is_empty());
        // A lone dry point between two lakes (5) is no course.
        assert_eq!(
            off_mapped_lakes(&p, 0, 9, |q| q.1 != 5.0 && q.1 > 2.0),
            vec![(0, 2)]
        );
    }

    #[test]
    fn the_small_courses_round_trip() {
        let small = SmallCourses {
            stamp: 7,
            stretches: vec![(0, 0, 1), (0, 3, 300), (200, 5, 9)],
        };
        assert_eq!(SmallCourses::parse(&small.to_bytes()).unwrap(), small);
        let mut bytes = small.to_bytes();
        bytes.push(0);
        assert!(SmallCourses::parse(&bytes).is_err());
        assert!(SmallCourses::parse(&small.to_bytes()[..25]).is_err());
    }

    #[test]
    fn the_shipped_small_courses_are_the_rules() {
        // Re-bake with `hybrid_terrain DIR --historical` when this fails (tools/bakers/hybrid).
        let shipped = SmallCourses::parse(small_courses_bytes()).unwrap();
        assert_eq!(
            shipped.stamp,
            small_course_stamp(),
            "stale small_courses.bin"
        );
        assert!(
            shipped == small_course_rule(),
            "small_courses.bin is not the rule's"
        );
    }

    #[test]
    fn the_past_eras_burn_the_baseline_then_the_small_courses() {
        let past = historical_rivers();
        let curated = curated_rivers();
        assert_eq!(&past[..curated.len()], curated);
        let small = &past[curated.len()..];
        assert_eq!(small, small_courses());
        assert!(small.len() > 10_000, "{} small courses", small.len());
        assert!(small.iter().all(|r| r.name.is_empty() && r.scalerank == 8));
        // The table the floors and ridged steps are stamped with reads as the same courses.
        assert_eq!(parse_today_rivers(past_table_json()).unwrap(), past);
        // The burn reads them in the same order, one at a time.
        let mut reader = SmallReader::new();
        let mut read = Vec::new();
        while let Some(r) = reader.next_course() {
            read.push(r);
        }
        assert_eq!(read, small);
        // By Xuzhou the lattice drew a straight channel north-east of the city at 1200–1526,
        // where HydroRIVERS maps a course from the 1776 stop on (2026-12-21).
        assert!(small.iter().any(|r| {
            r.points
                .iter()
                .any(|&(la, lo)| (34.0..34.6).contains(&la) && (116.9..117.6).contains(&lo))
        }));
    }

    #[test]
    fn the_historical_min_keeps_the_corner_past_the_leshan_buddha() {
        // The baseline's Min starts at the Dadu's mouth and turns south past Lingyun Hill: the
        // texel holding the reach past the Buddha is an L-corner, kept because the 'leshan'
        // reach runs through it, so the burn carves its valley and the region draws the river
        // there at 1526 (2026-12-10).
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::hydrology::params::HYDRO_RECENT_N;
        let lattice = CubeLattice { n: HYDRO_RECENT_N };
        let min = historical_rivers()
            .iter()
            .find(|r| r.name == "Min" && r.points.contains(&(29.54537, 103.76855)))
            .expect("the baseline Min with the Leshan reach spliced in");
        let nodes = today_river_nodes(&lattice, min);
        let past = lattice.nearest(geo_to_render(latlon_to_geo(29.52, 103.77)));
        assert!(nodes.contains(&past), "{past} not in {nodes:?}");
        assert!(reach_corner(&lattice, past));
        // Far from any reach a corner is still cut: no course node is a diagonal neighbour of
        // the node two before it unless a reach runs through the one between.
        for r in historical_rivers().iter().take(200) {
            let ns = today_river_nodes(&lattice, r);
            for w in ns.windows(3) {
                let diagonal = lattice
                    .neighbours(w[0])
                    .iter()
                    .position(|&u| u == Some(w[2]))
                    .is_some_and(|k| k % 2 == 1);
                assert!(!diagonal || reach_corner(&lattice, w[1]), "{w:?}");
            }
        }
    }

    /// A course goes where both its points lie within [`SMALL_COURSE_CLEAR_KM`] of a protected
    /// point, in whichever direction from it.
    #[test]
    fn small_courses_keep_their_distance_every_way() {
        for (lat, lon) in [(0.3, 0.2), (47.0, 8.0), (-33.0, 151.0), (12.0, -120.0)] {
            let line = [(lat, lon)];
            for k in 0..24 {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 24.0).sin_cos();
                let at = |km: f64| {
                    let north = lat + km * c / 111.195;
                    (north, lon + km * s / (111.195 * f64::to_radians(lat).cos()))
                };
                let course = |km: f64| TodayRiver {
                    name: String::new(),
                    scalerank: 8,
                    points: vec![at(km), at(km + 0.1)],
                };
                let kept = |km: f64| !small_course_pieces(&[course(km)], &[&line]).is_empty();
                assert!(!kept(1.0) && !kept(11.8), "{lat} {lon} {k}");
                assert!(kept(12.1) && kept(30.0), "{lat} {lon} {k}");
            }
        }
    }

    /// Where courses share a node its bed is the lowest of theirs, with that course's anchor,
    /// whichever is burnt first.
    #[test]
    fn a_shared_node_takes_the_lowest_bed() {
        let level = |bed: f32, anchor: DVec3| CourseLevel {
            node: 7,
            level: 50.0,
            base: 40.0,
            own: 60.0,
            last: false,
            succ: None,
            bed,
            anchor,
        };
        for beds in [[30.0, 20.0, 25.0], [20.0, 25.0, 30.0], [25.0, 30.0, 20.0]] {
            let mut burnt = BurntNodes::default();
            for bed in beds {
                let anchor = if bed == 20.0 { DVec3::X } else { DVec3::Y };
                burnt.add(level(bed, anchor));
            }
            assert_eq!(burnt.beds(), [(7, 20.0)], "{beds:?}");
            assert_eq!(burnt.beds[0].1, DVec3::X, "{beds:?}");
        }
    }
}
