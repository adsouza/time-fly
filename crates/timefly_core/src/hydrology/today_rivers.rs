//! Hybrid modern courses: HydroRIVERS ≥20 m³/s in Africa, South America and Eurasia,
//! with curated exceptions and Natural Earth elsewhere. See tools/dev/hybrid.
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
use super::params::{DEPRESSION_EPS_M, TODAY_RIVER_BURN_M};
use super::{CubeLattice, HydroGraph, MappedLake, NodeSource};
use crate::deep_time::{PRESENT_YEAR_CE, YearsBp};
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};

/// The shipped table's JSON.
pub fn today_rivers_json() -> &'static str {
    crate::packed::packed_text!("hydrology/rivers_hybrid.json")
}

/// Reuse surveyed geography through 250 years BP. Modern engineered
/// diversions and reservoir rules keep their own present-day gate.
pub(super) fn uses_hybrid(age: YearsBp) -> bool {
    age.0 <= 250.0
}

fn historical_json() -> &'static str {
    crate::packed::packed_text!("hydrology/rivers_today.json")
}

fn historical_rivers() -> &'static [TodayRiver] {
    static BASE: OnceLock<Vec<TodayRiver>> = OnceLock::new();
    BASE.get_or_init(|| parse_today_rivers(historical_json()).expect("curated historical baseline"))
}

/// One course: its name (empty where Natural Earth gives none) and its centreline (lat, lon
/// degrees), upstream first.
#[derive(Clone, Debug, PartialEq)]
pub struct TodayRiver {
    pub name: String,
    pub scalerank: u8,
    pub points: Vec<(f64, f64)>,
}

/// River `k` of the table from its JSON object.
fn river_from(k: usize, r: &Value) -> Result<TodayRiver, String> {
    let name = r["name"]
        .as_str()
        .ok_or(format!("river {k}: no \"name\""))?
        .to_owned();
    let scalerank = r["scalerank"]
        .as_f64()
        .filter(|r| (0.0..=255.0).contains(r) && r.fract() == 0.0)
        .ok_or_else(|| format!("river {k}: invalid scalerank"))? as u8;
    let points = r["points"]
        .as_array()
        .ok_or(format!("river {k}: no \"points\""))?
        .iter()
        .map(
            |p| match (p.as_array().map(Vec::len), p[0].as_f64(), p[1].as_f64()) {
                (Some(2), Some(lat), Some(lon))
                    if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) =>
                {
                    Ok((lat, lon))
                }
                _ => Err(format!("river {k}: bad point {p}")),
            },
        )
        .collect::<Result<Vec<_>, _>>()?;
    if points.len() < 2 {
        return Err(format!("river {k}: needs two points"));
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
    /// Where the next element starts, once the array is found.
    pos: Option<usize>,
    done: bool,
    count: usize,
}

impl<'a> TodayRiverReader<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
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
    fn find_array(&self) -> Result<usize, String> {
        let bytes = self.text.as_bytes();
        let mut from = 0;
        while let Some(k) = self.text[from..].find("\"rivers\"") {
            let at = self.skip_ws(from + k + "\"rivers\"".len());
            if bytes.get(at) == Some(&b':') {
                let at = self.skip_ws(at + 1);
                return if bytes.get(at) == Some(&b'[') {
                    Ok(at + 1)
                } else {
                    Err("\"rivers\" is not an array".into())
                };
            }
            from += k + 1;
        }
        Err("no \"rivers\" array".into())
    }

    /// The next river, or `None` after the last.
    pub fn next_river(&mut self) -> Result<Option<TodayRiver>, String> {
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
        let mut values = serde_json::Deserializer::from_str(&self.text[pos..]).into_iter::<Value>();
        let value = values
            .next()
            .ok_or(format!("river {}: the table ends", self.count))?
            .map_err(|e| format!("river {}: {e}", self.count))?;
        let mut river = river_from(self.count, &value)?;
        // A surveyed reach replaces the mapped course through a landmark city.
        super::surveyed_reaches::splice(&mut river.points, super::surveyed_reaches::shipped());
        self.count += 1;
        let at = self.skip_ws(pos + values.byte_offset());
        match self.text.as_bytes().get(at) {
            Some(b',') => self.pos = Some(self.skip_ws(at + 1)),
            Some(b']') => self.done = true,
            _ => return Err(format!("river {}: no ',' or ']' after it", self.count - 1)),
        }
        Ok(Some(river))
    }
}

/// Parses `{ "comment", "source", "rivers": [{ "name", "scalerank", "points": [[lat, lon], …]
/// }] }`, checking the whole document.
pub fn parse_today_rivers(json: &str) -> Result<Vec<TodayRiver>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let want = v["rivers"].as_array().ok_or("no \"rivers\" array")?.len();
    let mut reader = TodayRiverReader::new(json);
    let mut out = Vec::with_capacity(want);
    while let Some(river) = reader.next_river()? {
        out.push(river);
    }
    if out.len() != want {
        return Err(format!("read {} rivers, the table holds {want}", out.len()));
    }
    Ok(out)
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
pub const PAST_RIVERS_JSON: &str = include_str!("../../../../data/hydrology/rivers_past.json");

/// A course that ran only for a span of the past: a river's bed since abandoned, or a channel
/// since dried, such as the Ravi beside Harappa or the Hakra through Cholistan. Where the terrain
/// is today's, a pass whose age falls in its span burns it: a whole course after today's, or a
/// [`detour`](Self::detour) in place of the stretch of today's course it bypasses.
#[derive(Clone, Debug, PartialEq)]
pub struct PastRiver {
    /// The course; a detour's first and last points are points of today's course.
    pub river: TodayRiver,
    /// Its span, in years before the present: the oldest age first.
    pub span: (YearsBp, YearsBp),
    /// Whether it is a detour of today's course of the same name: during its span that course
    /// runs from its first point along this one's points to its last point. The two ends may lie
    /// on different pieces of today's course (the table breaks a river at its junctions): see
    /// [`pieces`](Self::pieces).
    pub detour: bool,
    /// Where a detour's ends lie on different pieces of today's course, those pieces
    /// ([`resolve_pieces`](Self::resolve_pieces)): the piece holding the first point ends along
    /// the detour, the piece holding the last starts there, and the pieces between run dry.
    pub pieces: Option<DetourPieces>,
    /// Today's courses of other names that run dry during a detour's span: channels of the
    /// course it bypasses that the river cut later (`"dries"`, none when absent).
    pub dries: Vec<String>,
}

/// A piece of today's course, by its first and last points.
pub type PieceKey = [(f64, f64); 2];

fn piece_key(r: &TodayRiver) -> Option<PieceKey> {
    Some([*r.points.first()?, *r.points.last()?])
}

/// The pieces of today's course that a detour between two of them changes.
#[derive(Clone, Debug, PartialEq)]
pub struct DetourPieces {
    /// The piece the detour leaves (it holds the detour's first point).
    pub leaves: PieceKey,
    /// The pieces between, left out whole.
    pub bypassed: Vec<PieceKey>,
    /// The piece the detour rejoins (it holds the detour's last point).
    pub rejoins: PieceKey,
}

/// How near (degrees) one piece of today's course ends to the start of the next, for a detour to
/// follow the river from piece to piece: the Euphrates' pieces meet within 0.004° (400 m).
const PIECE_JOIN_DEG: f64 = 0.01;

impl PastRiver {
    /// Whether it ran at `age`.
    pub fn runs_at(&self, age: YearsBp) -> bool {
        (self.span.1.0..=self.span.0.0).contains(&age.0)
    }

    /// Sets [`pieces`](Self::pieces) from `table` (today's courses as the era burns them): none
    /// where one piece of the detour's name holds both its ends in order; else, from the piece
    /// holding its first point, the river's next piece is the one of its name that starts within
    /// [`PIECE_JOIN_DEG`] of where the last ended, until the piece holding its last point. Errors
    /// when no piece holds the first point or the pieces do not chain to the last.
    pub fn resolve_pieces(&mut self, table: &[TodayRiver]) -> Result<(), String> {
        self.pieces = None;
        let pts = &self.river.points;
        let (Some(first), Some(last)) = (pts.first(), pts.last()) else {
            return Ok(());
        };
        if !self.detour {
            return Ok(());
        }
        let name = &self.river.name;
        let pieces: Vec<&TodayRiver> = table.iter().filter(|r| &r.name == name).collect();
        let holds_both = |r: &TodayRiver| {
            r.points
                .iter()
                .position(|p| p == first)
                .is_some_and(|k| r.points[k..].contains(last))
        };
        if pieces.iter().any(|r| holds_both(r)) {
            return Ok(());
        }
        let leaves = *pieces
            .iter()
            .find(|r| r.points[..r.points.len() - 1].contains(first))
            .ok_or(format!("detour {name}: no piece holds its first point"))?;
        let mut at = leaves;
        let mut bypassed = Vec::new();
        for _ in 0..pieces.len() {
            let end = *at.points.last().expect("a course has points");
            let next = *pieces
                .iter()
                .find(|r| {
                    let s = r.points[0];
                    !std::ptr::eq(**r, at)
                        && (s.0 - end.0).abs() <= PIECE_JOIN_DEG
                        && (s.1 - end.1).abs() <= PIECE_JOIN_DEG
                })
                .ok_or(format!("detour {name}: no piece follows {end:?}"))?;
            if next.points[1..].contains(last) {
                self.pieces = Some(DetourPieces {
                    leaves: piece_key(leaves).expect("points"),
                    bypassed,
                    rejoins: piece_key(next).expect("points"),
                });
                return Ok(());
            }
            bypassed.extend(piece_key(next));
            at = next;
        }
        Err(format!(
            "detour {name}: the pieces never reach its last point"
        ))
    }

    /// `course` as it runs during this detour, if `course` is a piece of the today's course it
    /// detours (its name): with the detour in place of the stretch between the detour's ends where
    /// it holds both in order; and where the ends lie on different pieces
    /// ([`pieces`](Self::pieces)), the piece it leaves ending along the detour, the piece it
    /// rejoins starting at the detour's last point, and a bypassed piece with no points. A course
    /// it [`dries`](Self::dries) has no points either. Other courses give `None`.
    pub fn detoured(&self, course: &TodayRiver) -> Option<TodayRiver> {
        let pts = &self.river.points;
        if self.detour && self.dries.contains(&course.name) {
            return Some(TodayRiver {
                points: Vec::new(),
                ..course.clone()
            });
        }
        if !self.detour || course.name != self.river.name {
            return None;
        }
        let (first, last) = (pts.first()?, pts.last()?);
        let with = |points: Vec<(f64, f64)>| {
            Some(TodayRiver {
                points,
                ..course.clone()
            })
        };
        if let Some(pieces) = &self.pieces {
            let key = piece_key(course)?;
            if key == pieces.leaves {
                let from = course.points.iter().position(|p| p == first)?;
                return with(course.points[..from].iter().chain(pts).copied().collect());
            }
            if key == pieces.rejoins {
                let to = course.points.iter().position(|p| p == last)?;
                return with(course.points[to..].to_vec());
            }
            if pieces.bypassed.contains(&key) {
                return with(Vec::new());
            }
            return None;
        }
        let from = course.points.iter().position(|p| p == first)?;
        let to = from + course.points[from..].iter().position(|p| p == last)?;
        with(
            course.points[..from]
                .iter()
                .chain(pts)
                .chain(&course.points[to + 1..])
                .copied()
                .collect(),
        )
    }
}

/// Years before the present of the calendar year `bce` BCE.
fn bce_to_bp(bce: f64) -> YearsBp {
    YearsBp(f64::from(PRESENT_YEAR_CE) + bce - 1.0)
}

/// Parses `{ "comment", "rivers": [{ "name", "scalerank", "bce": [from, to], "detour": bool,
/// "dries": [name, …], "points": [[lat, lon], …], … }] }`: each course as in today's table, with
/// the calendar years (BCE, `from` the older) it ran, whether it is a detour of today's course of
/// its name (`"detour"`, false when absent), and for a detour the names of today's courses that
/// run dry meanwhile (`"dries"`, none when absent).
pub fn parse_past_rivers(json: &str) -> Result<Vec<PastRiver>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let rivers = v["rivers"].as_array().ok_or("no \"rivers\" array")?;
    rivers
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let river = river_from(k, r)?;
            let years: Option<Vec<Option<f64>>> = r["bce"]
                .as_array()
                .map(|a| a.iter().map(Value::as_f64).collect());
            let span = match years.as_deref() {
                Some(&[Some(from), Some(to)]) if from > to => (bce_to_bp(from), bce_to_bp(to)),
                _ => return Err(format!("past river {k}: \"bce\" needs [older, younger]")),
            };
            let detour = match &r["detour"] {
                Value::Null => false,
                Value::Bool(b) => *b,
                _ => return Err(format!("past river {k}: \"detour\" is not a bool")),
            };
            let dries = match &r["dries"] {
                Value::Null => Vec::new(),
                Value::Array(a) => a
                    .iter()
                    .map(|n| n.as_str().map(str::to_owned))
                    .collect::<Option<Vec<_>>>()
                    .ok_or(format!("past river {k}: \"dries\" holds a non-name"))?,
                _ => return Err(format!("past river {k}: \"dries\" is not a list")),
            };
            if !detour && !dries.is_empty() {
                return Err(format!("past river {k}: only a detour dries other courses"));
            }
            Ok(PastRiver {
                river,
                span,
                detour,
                pieces: None,
                dries,
            })
        })
        .collect()
}

/// The shipped past courses, parsed once. Its tests guarantee it parses.
pub fn shipped_past_rivers() -> &'static [PastRiver] {
    static RIVERS: OnceLock<Vec<PastRiver>> = OnceLock::new();
    RIVERS.get_or_init(|| {
        let mut past = parse_past_rivers(PAST_RIVERS_JSON).expect("the past rivers parse");
        for p in &mut past {
            p.resolve_pieces(historical_rivers())
                .expect("the past detours fit today's courses");
        }
        past
    })
}

/// The past courses that ran at `age`.
pub fn past_rivers_at(age: YearsBp) -> impl Iterator<Item = &'static PastRiver> {
    shipped_past_rivers().iter().filter(move |p| p.runs_at(age))
}

/// The shipped courses as the pass burns them at `age` ([`TodayBurn`]): today's in table order,
/// each with the era's detour of it, then the era's whole past courses.
pub fn era_courses(age: YearsBp) -> Vec<TodayRiver> {
    let (detours, past): (Vec<&PastRiver>, Vec<_>) = past_rivers_at(age).partition(|p| p.detour);
    (if uses_hybrid(age) {
        shipped_today_rivers()
    } else {
        historical_rivers()
    })
    .iter()
    .map(|r| {
        detours
            .iter()
            .find_map(|d| d.detoured(r))
            .unwrap_or_else(|| r.clone())
    })
    .filter(|r| !r.points.is_empty())
    .chain(past.iter().map(|p| p.river.clone()))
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
    /// whose samples fell in it, and that point's angle from the centre.
    anchors: HashMap<u32, (f64, DVec3)>,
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
    super::surveyed_reaches::shipped()
        .iter()
        .any(|r| r.near_line(lat, lon, reach_m))
}

impl RiverNodes {
    pub fn new(lattice: &CubeLattice, river: &TodayRiver) -> Self {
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
            anchors: HashMap::new(),
        }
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
                    o.insert((angle, p));
                }
            }
            Entry::Vacant(e) => {
                e.insert((angle, p));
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
            if !diagonal || reach_corner(lattice, corner) {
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
            let v = lattice.nearest(RenderDir(a.lerp(b, t).normalize()));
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
            + 36 * self.anchors.capacity()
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
    /// The era's detours of today's courses.
    detours: Vec<&'static PastRiver>,
    reader: TodayRiverReader<'static>,
    /// The next of [`TodayTable::Given`]'s courses.
    next: usize,
    /// The course whose nodes are being found, and the surface of the mapped lake its first
    /// point lies in.
    course: Option<(RiverNodes, Option<f32>)>,
    burnt: BurntNodes,
    /// Every course is read; the land chain is being built.
    chaining: bool,
    /// The chain is built; the burnt nodes are being lowered from this one on.
    applying: Option<usize>,
    /// The level table's lakes by map id ([`table_surfaces`]).
    table: Vec<(u16, f32)>,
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
        let (detours, past): (Vec<&'static PastRiver>, Vec<_>) =
            past_rivers_at(age).partition(|p| p.detour);
        Self {
            table,
            age,
            detours,
            past: past.iter().map(|p| &p.river).collect(),
            next_past: 0,
            reader: TodayRiverReader::new(if uses_hybrid(age) {
                today_rivers_json()
            } else {
                historical_json()
            }),
            next: 0,
            course: None,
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
                    let r = self
                        .detours
                        .iter()
                        .find_map(|d| d.detoured(&r))
                        .unwrap_or(r);
                    if !r.points.is_empty() {
                        return Some(r);
                    }
                }
                None => {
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
                course_levels(
                    &nodes,
                    |v| {
                        let near = lake_surface_near(lattice, v, lake);
                        let start = start.filter(|_| Some(v) == first);
                        let e = elevation[v as usize];
                        let e = floors.map_or(e, |f| f.floored(v, e));
                        course_height(e, near, start)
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
                    if !super::pass::is_present_day(self.age)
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
        assert_eq!(reader.next_river(), Ok(None));
    }

    /// The shipped past courses parse; each detour fits exactly one of today's courses of its
    /// name, and the Hakra and the Chautang join the Ghaggar's course, so the burn chains them.
    #[test]
    fn the_past_courses_fit_todays() {
        let past = shipped_past_rivers();
        let names: Vec<&str> = past.iter().map(|p| p.river.name.as_str()).collect();
        assert_eq!(names, ["Ravi", "Indus", "Hakra", "Chautang", "Euphrates"]);
        // The past spans are older than the hybrid's 250 years, so the curated table is theirs.
        let today = historical_rivers();
        for p in past {
            assert!(
                p.span.0.0 > p.span.1.0 && p.span.1.0 > 250.0,
                "{}",
                p.river.name
            );
            let fits = today.iter().filter_map(|r| p.detoured(r)).count();
            let pieces = p.pieces.as_ref().map_or(1, |k| 2 + k.bypassed.len());
            let dried = today.iter().filter(|r| p.dries.contains(&r.name)).count();
            assert_eq!(
                dried,
                p.dries.len(),
                "{}: each dried course is in the table",
                p.river.name
            );
            assert_eq!(
                fits,
                if p.detour { pieces + dried } else { 0 },
                "{}",
                p.river.name
            );
        }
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
        let detoured = past[0].detoured(ravi).unwrap();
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
        for age in [0.0, 100.0, 250.0] {
            assert_eq!(courses(YearsBp(age)), shipped_today_rivers());
        }
        assert_eq!(courses(YearsBp(251.0)), historical_rivers());
        let baseline = historical_rivers();
        assert_eq!(courses(bce_to_bp(1000.0)), baseline);
        let hash = crate::hydrology::ridged::table_hash(historical_json());
        assert_eq!(
            crate::hydrology::ridged::historical_ridged_steps().table_hash,
            hash
        );
        assert_eq!(
            crate::hydrology::course_floor::historical_course_floors().table_hash,
            hash
        );
        let harappan = courses(bce_to_bp(2260.0));
        // Sumer's Euphrates bypasses today's middle piece and dries three western channels.
        assert_eq!(harappan.len(), baseline.len() + 2 - 4);
        let tail: Vec<&str> = harappan[harappan.len() - 2..]
            .iter()
            .map(|r| r.name.as_str())
            .collect();
        assert_eq!(tail, ["Hakra", "Chautang"]);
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
                "Euphrates",
                "Hindiyah Channel",
                "Indus",
                "Ravi",
                "Shatt al Hillah"
            ]
        );
        assert_eq!(harappan, era_courses(bce_to_bp(2260.0)));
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
        let mut p = parse_past_rivers(json).unwrap().remove(0);
        assert_eq!(p.dries, ["side"]);
        p.resolve_pieces(&table).unwrap();
        let pieces = p.pieces.clone().unwrap();
        assert_eq!(pieces.bypassed, [[(0.0, 2.0), (0.0, 3.0)]]);
        let got: Vec<Option<Vec<(f64, f64)>>> = table
            .iter()
            .map(|r| p.detoured(r).map(|r| r.points))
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
        // On one piece, the detour splices as before, and resolves to no pieces.
        let one = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "points": [[0, 4], [1, 4.5], [0, 6]]}]}"#;
        let mut q = parse_past_rivers(one).unwrap().remove(0);
        q.resolve_pieces(&table).unwrap();
        assert_eq!(q.pieces, None);
        assert_eq!(
            q.detoured(&table[2]).unwrap().points,
            [(0.0, 3.004), (0.0, 4.0), (1.0, 4.5), (0.0, 6.0)]
        );
        // Pieces that do not chain to the last point are an error.
        let lost = r#"{"rivers": [{"name": "r", "scalerank": 3, "bce": [2000, 1000],
            "detour": true, "points": [[0, 1], [5.5, 5.5], [6, 6]]}]}"#;
        let mut l = parse_past_rivers(lost).unwrap().remove(0);
        assert!(l.resolve_pieces(&table).is_err());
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
            for w in nodes.windows(3) {
                let k = lattice
                    .neighbours(w[0])
                    .iter()
                    .position(|&u| u == Some(w[2]));
                assert!(
                    k.is_none_or(|k| k % 2 == 0) || reach_corner(&lattice, w[1]),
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
}
