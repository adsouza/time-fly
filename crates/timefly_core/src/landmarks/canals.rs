//! Canals (landmark plan Task 11, D8; scope doc §2.5): navigation canals drawn as still water at
//! a fixed level per pound, from their dated table (`data/landmarks/canal_sources`) and their
//! courses, baked from OpenStreetMap into a separate ODbL asset (`canals.tfc2`, read by
//! [`Courses::parse`]).
//!
//! - **Decide:** [`look_at`] gives a reach's state at a year (water, dry, or gone) and its width.
//!   [`for_region`] cuts the reaches standing at the region's age into region-local pieces.
//! - **Grade:** [`grade`] writes the pieces holding water into the inner field after the works
//!   grade: each texel near the course takes the pound's level and a river texel with the
//!   canal's true width and no flow, so the water shader draws it as a still river; texels within
//!   a texel and a half of the course are lowered just under the level, so the water has
//!   thickness everywhere across its width ([`CARVE_M`]). Pound levels follow the ground along
//!   the course, a lock wherever the cut would grow deeper than [`MAX_CUT_M`] or the water would
//!   come within [`MIN_CUT_M`] of the bank's top ([`levels`]). A reach with a surveyed level
//!   ([`Reach::level_m`]: the Panama Canal's sea-level reaches, Gatun Lake's 26 m and
//!   Miraflores Lake's 16.5 m) is one pound at that level from end to end, cut down through
//!   whatever ground it crosses (the Culebra Cut), and left to the lake wherever the ground lies
//!   more than [`MAX_CUT_M`] under it, unless it is embanked ([`Reach::embanked`]: its channel's
//!   ground raised to the pound); its locks are landmarks of their own. No canal texel holds
//!   water over ground more than [`MAX_CUT_M`] under it.
//!
//! Texels that already hold water (rivers, lakes, the sea) are never written: a canal meets a
//! river or a lake and yields to it, as the Grand Canal crosses the Yangtze and the Yellow River.
//!
//! - **Paint:** a city's canals finer than the texels ([`Reach::painted`]: Amsterdam's, 10 to
//!   35 m wide and 100 m apart, where one 293 m texel would have to hold three) are not graded.
//!   [`water_marks`] gives the terrain paint their water as strokes at their true width, with
//!   stone quay edges, over flat ground.
//! - **Dig:** painted canals can be dug into the terrain's own surface too ([`Reach::dug`]:
//!   Venice's), as [`dug`]'s records: a bed at their true width under real water. From afar, where
//!   the ground is drawn too coarsely for it, the paint still shows them. A narrow one runs between
//!   stone quays ([`Reach::walled`], [`quays`]), which hide how coarse its banks are close by,
//!   and its bed runs on over the shoal at its end ([`dredged`]) so that the nymph swims out.
//! - **Keep off:** the works index keeps houses and plants off every canal standing at the
//!   region's age and its banks ([`crate::works::Work::Canal`], [`BANK_M`]).

use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::marks::Mark;
use crate::region::REGION_SIZE_M;
use crate::region::grid::{
    Field, MAX_GRADED_STEP_M, RegionGrid, RegionSpec, decode_river, encode_river,
};
use crate::region::ground_feature::{GroundFeature, GroundShape};
use bevy_math::DVec2;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The baked courses' magic: "Time Fly canals", version 1.
pub const MAGIC: &[u8; 4] = b"TFC1";

/// A reach's course as baked: its id (the table's reach id) and `[lat, lon]` points.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub id: String,
    pub points: Vec<[f64; 2]>,
}

/// The baked courses ([`Courses::parse`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Courses {
    courses: Vec<Course>,
}

/// Why a baked course file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Magic,
    Truncated,
    Id(usize),
    Short(usize),
}

impl Courses {
    pub fn new(courses: Vec<Course>) -> Courses {
        Courses { courses }
    }

    pub fn courses(&self) -> &[Course] {
        &self.courses
    }

    /// The course of reach `id`.
    pub fn get(&self, id: &str) -> Option<&Course> {
        self.courses.iter().find(|c| c.id == id)
    }

    /// Parses the baked layout (little-endian): [`MAGIC`], a `u32` reach count, then per reach
    /// a `u8` id length, the id in UTF-8, a `u32` point count and that many `i32` pairs of
    /// latitude and longitude in millionths of a degree.
    pub fn parse(bytes: &[u8]) -> Result<Courses, ParseError> {
        let mut at = 0usize;
        let mut take = |n: usize| -> Result<&[u8], ParseError> {
            let s = bytes.get(at..at + n).ok_or(ParseError::Truncated)?;
            at += n;
            Ok(s)
        };
        if take(4)? != MAGIC {
            return Err(ParseError::Magic);
        }
        let u32_of = |s: &[u8]| u32::from_le_bytes(s.try_into().expect("4 bytes"));
        let count = u32_of(take(4)?) as usize;
        let mut courses = Vec::with_capacity(count.min(1 << 12));
        for k in 0..count {
            let len = take(1)?[0] as usize;
            let id = std::str::from_utf8(take(len)?)
                .map_err(|_| ParseError::Id(k))?
                .to_string();
            let n = u32_of(take(4)?) as usize;
            if n < 2 {
                return Err(ParseError::Short(k));
            }
            let mut points = Vec::with_capacity(n.min(1 << 20));
            for _ in 0..n {
                let s = take(8)?;
                let lat = i32::from_le_bytes(s[..4].try_into().expect("4 bytes"));
                let lon = i32::from_le_bytes(s[4..].try_into().expect("4 bytes"));
                points.push([f64::from(lat) * 1e-6, f64::from(lon) * 1e-6]);
            }
            courses.push(Course { id, points });
        }
        if at != bytes.len() {
            return Err(ParseError::Truncated);
        }
        Ok(Courses { courses })
    }

    /// The baked layout of these courses, as [`Courses::parse`] reads it.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend((self.courses.len() as u32).to_le_bytes());
        for c in &self.courses {
            out.push(c.id.len() as u8);
            out.extend(c.id.as_bytes());
            out.extend((c.points.len() as u32).to_le_bytes());
            for [lat, lon] in &c.points {
                out.extend(((lat * 1e6).round() as i32).to_le_bytes());
                out.extend(((lon * 1e6).round() as i32).to_le_bytes());
            }
        }
        out
    }
}

/// What a reach holds at a stage.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// In use: still water at its pounds' levels.
    Water,
    /// Silted or drained: its bed stays, without water.
    Dry,
    /// Filled in or ploughed over: nothing is drawn.
    Gone,
}

/// A dated stage of a reach: from its calendar year (written negative BCE, no year zero) until
/// the next.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Stage {
    #[serde(with = "crate::deep_time::chronology_year")]
    pub from: CalendarYear,
    pub state: State,
    /// The width (m) in this stage, where it differs from the reach's own (today's).
    #[serde(default)]
    pub width_m: Option<f64>,
    pub caption: String,
    pub sources: Vec<String>,
}

/// A local narrowing along a painted canal reach (e.g. the Grand Canal at the Rialto pinch).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Narrow {
    /// `[lat, lon]` centre of the narrow section.
    pub at: [f64; 2],
    /// Channel width (m) at the narrowest part (must be `> 0` and `<= reach.width_m`).
    pub width_m: f64,
    /// Half-length (m) of the constant-width narrow section around `at`.
    pub half_span_m: f64,
    /// Distance (m) over which the width tapers smoothly back to `reach.width_m`.
    pub taper_m: f64,
}

/// A reach of a canal: a stretch with one history, between two named places.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Reach {
    pub id: String,
    pub name: String,
    pub width_m: f64,
    pub depth_m: f64,
    /// The pound's level (m above sea level) where it is surveyed: one pound the whole reach,
    /// in place of the levels [`levels`] finds from the ground.
    #[serde(default)]
    pub level_m: Option<f64>,
    /// Whether the surveyed pound runs on banks over low ground (Cocolí's approach, held up by
    /// the Borinquen dams) instead of leaving it to a lake: there the channel's ground is raised
    /// to the pound.
    #[serde(default)]
    pub embanked: bool,
    /// Whether the terrain paint draws its water ([`water_marks`]) in place of the grade: a
    /// city canal too narrow, and too close to its neighbours, for the texels.
    #[serde(default)]
    pub painted: bool,
    /// Whether a painted reach is dug into the ground too ([`dug`]).
    #[serde(default)]
    pub dug: bool,
    /// Whether a dug reach runs between upright quay walls ([`quays`]), as a side canal does, not
    /// between banks.
    #[serde(default)]
    pub walled: bool,
    /// How far (m) on each side a painted reach waters fields, 0 for none: the ecology pass
    /// greens its banks and gathers a dry land's fields by it, as by a river
    /// (`timefly_worldgen`'s `EcologyPass::with_canals`).
    #[serde(default)]
    pub fields_m: f64,
    /// Local tapered narrowings along the reach.
    #[serde(default)]
    pub narrows: Vec<Narrow>,
    pub stages: Vec<Stage>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Canal {
    pub id: String,
    pub name: String,
    /// Its rank among the landmarks (plan D1), if it is one.
    #[serde(default)]
    pub rank: Option<u32>,
    pub reaches: Vec<Reach>,
}

/// The canal table (`data/landmarks/canal_sources`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Table {
    pub version: u32,
    pub canals: Vec<Canal>,
}

/// Why the canal table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum TableError {
    Json(String),
    Version(u32),
    DuplicateReach(String),
    NoStages(String),
    StagesOutOfOrder(String),
    NoSources(String, CalendarYear),
    BadSize(String),
    BadLevel(String),
}

impl Table {
    pub fn parse(json: &str) -> Result<Table, TableError> {
        let t: Table = serde_json::from_str(json).map_err(|e| TableError::Json(e.to_string()))?;
        t.validate()?;
        Ok(t)
    }

    fn validate(&self) -> Result<(), TableError> {
        if self.version != 1 {
            return Err(TableError::Version(self.version));
        }
        let mut seen = std::collections::HashSet::new();
        for r in self.reaches() {
            if !seen.insert(r.id.as_str()) {
                return Err(TableError::DuplicateReach(r.id.clone()));
            }
            if r.stages.is_empty() {
                return Err(TableError::NoStages(r.id.clone()));
            }
            if r.stages.windows(2).any(|w| w[0].from >= w[1].from) {
                return Err(TableError::StagesOutOfOrder(r.id.clone()));
            }
            if let Some(s) = r.stages.iter().find(|s| s.sources.is_empty()) {
                return Err(TableError::NoSources(r.id.clone(), s.from));
            }
            let sizes = [Some(r.width_m), Some(r.depth_m)]
                .into_iter()
                .chain(r.stages.iter().map(|s| s.width_m));
            if sizes.flatten().any(|v| !(v > 0.0 && v < 1_000.0)) {
                return Err(TableError::BadSize(r.id.clone()));
            }
            // Digging needs a level to fill the bed to, and paint for the distance.
            if r.walled && !r.dug || r.dug && !(r.painted && r.level_m.is_some()) {
                return Err(TableError::BadLevel(r.id.clone()));
            }
            // Only the paint's canals are missing from the water that the fields gather by.
            if !(0.0..=12_000.0).contains(&r.fields_m) || r.fields_m > 0.0 && !r.painted {
                return Err(TableError::BadSize(r.id.clone()));
            }
            if r.level_m.is_some_and(|l| !(-500.0..=5_000.0).contains(&l)) {
                return Err(TableError::BadLevel(r.id.clone()));
            }
            if r.narrows.iter().any(|n| {
                !(n.width_m > 0.0
                    && n.width_m <= r.width_m
                    && n.half_span_m >= 0.0
                    && n.taper_m > 0.0)
            }) {
                return Err(TableError::BadSize(r.id.clone()));
            }
        }
        Ok(())
    }

    /// Every reach of every canal, with its canal.
    pub fn reaches(&self) -> impl Iterator<Item = &Reach> {
        self.canals.iter().flat_map(|c| c.reaches.iter())
    }

    /// The canal holding reach `id`, and the reach.
    pub fn reach(&self, id: &str) -> Option<(&Canal, &Reach)> {
        self.canals
            .iter()
            .find_map(|c| c.reaches.iter().find(|r| r.id == id).map(|r| (c, r)))
    }
}

/// The dated table and binary courses are published together after all surveys validate.
pub fn shipped_parts() -> (&'static str, &'static [u8]) {
    let bytes = crate::packed::packed_bytes!("landmarks/canals.tfc2");
    assert_eq!(&bytes[..4], b"TFC2");
    let length = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let (table, courses) = bytes[8..].split_at(length);
    (
        std::str::from_utf8(table).expect("shipped canal metadata is UTF-8"),
        courses,
    )
}

/// The shipped canal courses, parsed once.
pub fn shipped_courses() -> &'static Courses {
    static COURSES: OnceLock<Courses> = OnceLock::new();
    COURSES.get_or_init(|| Courses::parse(shipped_parts().1).expect("the shipped canal courses"))
}

/// The shipped canal table.
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::parse(shipped_parts().0).expect("the shipped canal table"))
}

/// A reach as it stands at a year.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub state: State,
    pub width_m: f64,
    pub depth_m: f64,
    /// The reach's surveyed level ([`Reach::level_m`]).
    pub level_m: Option<f64>,
    /// Whether it runs on banks over low ground ([`Reach::embanked`]).
    pub embanked: bool,
    /// Whether the paint draws it ([`Reach::painted`]).
    pub painted: bool,
    /// How far (m) on each side it waters fields ([`Reach::fields_m`]).
    pub fields_m: f64,
    pub caption: String,
}

/// How `reach` stands in calendar year `year`: its last stage begun by then, or `None` before
/// its first stage and once it is gone.
pub fn look_at(reach: &Reach, year: CalendarYear) -> Option<Look> {
    let stage = reach.stages.iter().take_while(|s| s.from <= year).last()?;
    (stage.state != State::Gone).then(|| Look {
        state: stage.state,
        width_m: stage.width_m.unwrap_or(reach.width_m),
        depth_m: reach.depth_m,
        level_m: reach.level_m,
        embanked: reach.embanked,
        painted: reach.painted,
        fields_m: reach.fields_m,
        caption: stage.caption.clone(),
    })
}

/// How far past the region's edge (m) a course is kept, so canals meet across regions.
const EDGE_MARGIN_M: f64 = 2_000.0;

/// A stretch of a reach in the region frame, unbroken, in one look.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub reach: String,
    pub look: Look,
    /// The course in region-local metres (`+x` east, `-z` north).
    pub points: Vec<DVec2>,
    /// Per-vertex half-widths (m) when narrowed; empty means uniform `look.width_m * 0.5`.
    pub half_widths: Vec<f64>,
}

impl Piece {
    /// Half-width (m) at vertex `i`.
    pub fn half_width(&self, i: usize) -> f64 {
        self.half_widths
            .get(i)
            .copied()
            .unwrap_or(self.look.width_m * 0.5)
    }

    /// Half-widths (m) at the start and end of segment `seg`.
    pub fn segment_half_widths(&self, seg: usize) -> [f64; 2] {
        [self.half_width(seg), self.half_width(seg + 1)]
    }
}

/// The reach whose water holds `p` (region-local metres) among a region's `pieces`: the one `p` is
/// deepest inside.
pub fn reach_at(pieces: &[Piece], p: DVec2) -> Option<&str> {
    let inside_m = |piece: &Piece| {
        let stretches = piece.points.windows(2).enumerate().map(|(i, w)| {
            let [a, b] = piece.segment_half_widths(i);
            let along = w[1] - w[0];
            let t = (p - w[0]).dot(along) / along.length_squared().max(1e-9);
            let t = t.clamp(0.0, 1.0);
            a + (b - a) * t - p.distance(w[0] + along * t)
        });
        stretches.fold(f64::NEG_INFINITY, f64::max)
    };
    pieces
        .iter()
        .filter(|piece| piece.look.state == State::Water)
        .map(|piece| (inside_m(piece), piece))
        .filter(|(m, _)| *m > 0.0)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, piece)| piece.reach.as_str())
}

/// Whether the reach `id` holds water in calendar year `year`.
pub fn holds_water(id: &str, year: CalendarYear) -> bool {
    table()
        .reach(id)
        .and_then(|(_, reach)| look_at(reach, year))
        .is_some_and(|look| look.state == State::Water)
}

/// The pieces of the reaches in `courses` that stand at the region's age, each an unbroken run
/// of its course within the region (and a margin), in the table's order.
pub fn for_region(courses: &Courses, spec: &RegionSpec) -> Vec<Piece> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let limit = REGION_SIZE_M / 2.0 + EDGE_MARGIN_M;
    let mut out = Vec::new();
    for reach in table().reaches() {
        let (Some(look), Some(course)) = (look_at(reach, year), courses.get(&reach.id)) else {
            continue;
        };
        let local_narrows: Vec<(DVec2, &Narrow)> = reach
            .narrows
            .iter()
            .filter_map(|n| {
                let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(n.at[0], n.at[1])))?;
                let reach_m = limit + n.half_span_m + n.taper_m;
                (x.abs().max(z.abs()) <= reach_m).then_some((DVec2::new(x, z), n))
            })
            .collect();
        let mut run: Vec<DVec2> = Vec::new();
        let flush = |run: &mut Vec<DVec2>, out: &mut Vec<Piece>| {
            if run.len() >= 2 {
                let (points, half_widths) = if local_narrows.is_empty() {
                    (std::mem::take(run), Vec::new())
                } else {
                    let base_half = look.width_m * 0.5;
                    let mut pts = Vec::with_capacity(run.len());
                    pts.push(run[0]);
                    for w in run.windows(2) {
                        let (a, b) = (w[0], w[1]);
                        let len = a.distance(b);
                        let ab = b - a;
                        let ab2 = ab.length_squared().max(1e-12);
                        let near = local_narrows.iter().any(|&(c, n)| {
                            let t = ((c - a).dot(ab) / ab2).clamp(0.0, 1.0);
                            c.distance(a + ab * t) <= n.half_span_m + n.taper_m
                        });
                        if near {
                            let k = (len / 30.0).ceil().clamp(1.0, 4.0) as usize;
                            for step in 1..=k {
                                pts.push(a.lerp(b, step as f64 / k as f64));
                            }
                        } else {
                            pts.push(b);
                        }
                    }
                    run.clear();
                    let hw = pts
                        .iter()
                        .map(|&p| {
                            let mut half = base_half;
                            for &(c, n) in &local_narrows {
                                let d = p.distance(c);
                                let t = ((d - n.half_span_m) / n.taper_m).clamp(0.0, 1.0);
                                let s = t * t * (3.0 - 2.0 * t);
                                let w = n.width_m * 0.5 + (base_half - n.width_m * 0.5) * s;
                                half = half.min(w);
                            }
                            half
                        })
                        .collect();
                    (pts, hw)
                };
                out.push(Piece {
                    reach: reach.id.clone(),
                    look: look.clone(),
                    points,
                    half_widths,
                });
            }
            run.clear();
        };
        for &[lat, lon] in &course.points {
            match basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon))) {
                Some((x, z)) if x.abs().max(z.abs()) <= limit => run.push(DVec2::new(x, z)),
                _ => flush(&mut run, &mut out),
            }
        }
        flush(&mut run, &mut out);
    }
    join_mouths(&mut out);
    out
}

/// How far (m) under its pound's level the texels near a canal are lowered, so its water has
/// thickness across its whole width between them.
pub const CARVE_M: f32 = 0.6;
/// How far (m) under the ground beside it a pound is set where a lock starts it.
pub const FREEBOARD_M: f64 = 1.0;
/// The deepest (m) a pound is cut under the ground beside it before a lock lifts the next.
pub const MAX_CUT_M: f64 = 4.0;
/// The least (m) the ground stands over a pound before a lock drops the next.
pub const MIN_CUT_M: f64 = 0.3;
/// Coarser texels than this (m) are not written: the globe's own grid, where a canal is far
/// under a texel.
const MAX_STEP_M: f64 = 320.0;

/// The level of the pound at each point of `ground` (the ground beside the course at evenly
/// spaced points along it): the first pound [`FREEBOARD_M`] under the ground at the start, and a
/// lock to a new pound at that freeboard wherever the ground rises more than [`MAX_CUT_M`] over
/// the level or falls within [`MIN_CUT_M`] of it.
pub fn levels(ground: &[f64]) -> Vec<f64> {
    let mut level = match ground.first() {
        Some(g) => g - FREEBOARD_M,
        None => return Vec::new(),
    };
    ground
        .iter()
        .map(|&g| {
            let cut = g - level;
            if !(MIN_CUT_M..=MAX_CUT_M).contains(&cut) {
                level = g - FREEBOARD_M;
            }
            level
        })
        .collect()
}

/// Sets each pound of `level` (a run of equal levels along the course) that `touch`es water
/// (a river's or a lake's level at that point) to the first such level, where it lies within
/// [`MAX_CUT_M`] of the pound's own.
pub fn meet_water(level: &mut [f64], touch: &[Option<f64>]) {
    let mut start = 0;
    while start < level.len() {
        let pound = level[start];
        let end = (start..level.len())
            .find(|&k| level[k].to_bits() != pound.to_bits())
            .unwrap_or(level.len());
        let water = touch[start..end]
            .iter()
            .flatten()
            .find(|&&w| !pound.is_nan() && (w - pound).abs() <= MAX_CUT_M);
        if let Some(&w) = water {
            level[start..end].fill(w);
        }
        start = end;
    }
}

/// The best claim on a texel: the nearest course point's signed offset (positive on the left
/// looking along the course), its half-width and its pound's level.
#[derive(Clone, Copy)]
struct Claim {
    offset: f64,
    half: f64,
    level: f64,
    /// The course's direction there (unit, region-local).
    along: DVec2,
    /// Whether the texel's ground is raised to the pound: an embanked reach's channel
    /// ([`Reach::embanked`]), within half a texel of its width.
    raise: bool,
}

/// Write the region's canals holding water into its inner field ([module docs](self)).
pub fn grade(grid: &mut RegionGrid, courses: &Courses) {
    let pieces = for_region(courses, &grid.spec);
    grade_pieces(&mut grid.inner, &pieces);
    if grid.inner.spacing_m() <= MAX_GRADED_STEP_M {
        grid.inner.ground_features_mut().extend(dug(&pieces));
    }
}

/// Dredge the shoals off the mouths of the region's walled canals ([`dredged`]), once its shores
/// are laid. `sounding` tells the water there ([`crate::terrain::drawn::sounding`]).
pub fn dredge(grid: &mut RegionGrid, courses: &Courses, sounding: Sounding) {
    if grid.inner.spacing_m() <= MAX_GRADED_STEP_M {
        let pieces = for_region(courses, &grid.spec);
        let dredged = dredged(&pieces, &|p| sounding(grid, p));
        grid.inner.ground_features_mut().extend(dredged);
    }
}

/// The beds of the walled canals among `pieces` run on out over the shoal at their ends, straight
/// ahead to where the water is deep enough to dive in: a lagoon too shallow to swim in off a rio's
/// end would shut the nymph in. None where the end meets land, or no deep water within
/// [`DREDGE_M`].
fn dredged(pieces: &[Piece], water: &dyn Fn(DVec2) -> Option<[f64; 2]>) -> Vec<GroundFeature> {
    let mut out = Vec::new();
    for (piece, level_m) in dug_pieces(pieces).filter(|(p, _)| is_walled(p)) {
        let bed_m = level_m - piece.look.depth_m.min(DUG_DEPTH_M);
        let last = piece.points.len() - 1;
        for (end, before) in [(0, 1), (last, last - 1)] {
            let from = piece.points[end];
            let ahead = (from - piece.points[before]).normalize_or_zero();
            let half = piece.half_width(end);
            let steps = ((DREDGE_M - half) / DREDGE_STEP_M) as usize;
            // The first is just past the canal's own round end.
            let shoal = (0..steps)
                .map(|k| from + ahead * (half + 1.0 + k as f64 * DREDGE_STEP_M))
                .map_while(|p| {
                    let [level, depth_m] = water(p)?;
                    ((level - level_m).abs() < SAME_LEVEL_M).then_some((p, depth_m))
                });
            let deep = shoal
                .enumerate()
                .find(|(_, (_, depth_m))| *depth_m >= DREDGE_DEPTH_M);
            if let Some((1.., (to, _))) = deep {
                out.push(bed([from, to], bed_m, half, DUG_BANK_M));
            }
        }
    }
    out
}

/// How deep (m) under its level a dug canal's bed is laid, at most: deep enough for the nymph to
/// dive in, and shallow enough that its banks stay smooth on the ground's mesh.
const DUG_DEPTH_M: f64 = 3.0;
/// How wide (m) a dug canal's bank is, from the bed's edge to a metre past the water's.
const DUG_BANK_M: f64 = 5.0;
/// How far (m) past a dug canal's edges its water reaches wherever the ground lies under it.
const DUG_BAND_M: f64 = 6.0;
/// The longest stretch (m) of a dug canal laid at one width where it narrows.
const DUG_STEP_M: f64 = 10.0;

/// How far (m) inside a dug canal's edge a side canal's course ends.
const MOUTH_IN_M: f64 = 3.0;
/// The widest gap (m) between a side canal's end and a dug canal's edge that is still its mouth:
/// the survey draws the narrow ones to the wide one's true bank.
const MOUTH_GAP_M: f64 = 18.0;
/// How far (m) past a side canal's end its bed is dredged at most to reach deep water.
const DREDGE_M: f64 = 80.0;
/// How finely (m) the shoal ahead of a side canal's end is sounded.
const DREDGE_STEP_M: f64 = 4.0;
/// How deep (m) the water is where that bed ends: room for the nymph
/// ([`ROOMY_DEPTH_M`](crate::water::ROOMY_DEPTH_M)).
const DREDGE_DEPTH_M: f64 = 1.5;
/// Water within this (m) of a canal's level is the same water.
const SAME_LEVEL_M: f64 = 0.3;

/// The level and the depth (m) of the water a region draws at a point; `None` on dry land.
pub type Sounding<'a> = &'a dyn Fn(&RegionGrid, DVec2) -> Option<[f64; 2]>;

/// The pieces among `pieces` that are dug and hold water ([`Reach::dug`]), and their levels (m).
fn dug_pieces(pieces: &[Piece]) -> impl Iterator<Item = (&Piece, f64)> {
    pieces.iter().filter_map(|piece| {
        let is_dug = table().reach(&piece.reach).is_some_and(|(_, r)| r.dug);
        let level_m = piece.look.level_m?;
        (is_dug && piece.look.state == State::Water).then_some((piece, level_m))
    })
}

/// How far (m) `p` lies outside `piece`'s water (negative inside it), and the nearest point of its
/// course.
fn outside_m(piece: &Piece, p: DVec2) -> (f64, DVec2) {
    let stretches = piece.points.windows(2).enumerate().map(|(i, w)| {
        let [from, to] = piece.segment_half_widths(i);
        let along = w[1] - w[0];
        let t = ((p - w[0]).dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let on = w[0] + along * t;
        (p.distance(on) - (from + (to - from) * t), on)
    });
    stretches
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((f64::INFINITY, p))
}

/// A walled canal's bed past its water's edge, its bank's width, and its water past its edge (m):
/// all under its quay ([`QUAY_M`]), whose straight edge hides how coarse the ground's mesh is.
const WALLED_M: [f64; 3] = [0.6, 0.8, 0.5];
/// How wide (m) the stone edge of a walled canal's quay is.
const QUAY_M: f64 = 2.0;
/// The longest slab (m) of it, laid level.
const QUAY_SLAB_M: f64 = 8.0;
/// How finely (m) a quay is cut where another canal opens into its own.
const QUAY_CUT_M: f64 = 0.5;

/// How far (m) in from its edge a dug canal's bank comes up to the water, or near enough to it to
/// ground a boat: nothing where it runs between quays.
pub fn shoal_m(piece: &Piece) -> f64 {
    if is_walled(piece) { 0.0 } else { 2.6 }
}

/// Whether `piece` runs between quay walls ([`Reach::walled`]).
fn is_walled(piece: &Piece) -> bool {
    table().reach(&piece.reach).is_some_and(|(_, r)| r.walled)
}

/// A slab of a walled canal's quay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quay {
    /// Its corners: two along the water's edge, then two along the street's.
    pub ring: [DVec2; 4],
    /// The water's level (m).
    pub level_m: f64,
}

/// The quays along both sides and round the blind ends of the walled canals among `pieces`, left
/// open where another canal's water runs in.
pub fn quays(pieces: &[Piece]) -> Vec<Quay> {
    let waters: Vec<(&Piece, [DVec2; 2])> = pieces
        .iter()
        .filter(|p| p.look.state == State::Water)
        .map(|p| {
            let reach = DVec2::splat(
                (0..p.points.len())
                    .map(|i| p.half_width(i))
                    .fold(0.0, f64::max),
            );
            let fold = |f: fn(DVec2, DVec2) -> DVec2| {
                p.points.iter().copied().reduce(f).unwrap_or_default()
            };
            (p, [fold(DVec2::min) - reach, fold(DVec2::max) + reach])
        })
        .collect();
    let mut out = Vec::new();
    for (piece, level_m) in dug_pieces(pieces).filter(|(p, _)| is_walled(p)) {
        let wet = |p: DVec2| {
            waters.iter().any(|(other, [lo, hi])| {
                // Its own water ends at the quay's edge.
                let least_m = if std::ptr::eq(*other, piece) {
                    -0.25
                } else {
                    0.0
                };
                p.cmpge(*lo).all() && p.cmple(*hi).all() && outside_m(other, p).0 < least_m
            })
        };
        let edge = quay_line(piece);
        for (a, b) in edge.iter().zip(edge.iter().cycle().skip(1)) {
            let at = |t: f64| [a[0].lerp(b[0], t), a[1].lerp(b[1], t)];
            let cuts = (a[0].distance(b[0]) / QUAY_CUT_M).ceil().max(1.0) as usize;
            let most = (QUAY_SLAB_M / QUAY_CUT_M) as usize;
            let mut from = None;
            for k in 0..=cuts {
                let [edge, street] = at((k as f64 + 0.5) / cuts as f64);
                let open = k == cuts || wet(edge) || wet((edge + street) * 0.5);
                let start = *from.get_or_insert(k);
                if open || k - start == most {
                    if k > start {
                        let [[a, d], [b, c]] = [start, k].map(|k| at(k as f64 / cuts as f64));
                        out.push(Quay {
                            ring: [a, b, c, d],
                            level_m,
                        });
                    }
                    from = (!open).then_some(k);
                }
            }
        }
    }
    out
}

/// The closed line round `piece`'s water, each point with the one across the quay from it.
fn quay_line(piece: &Piece) -> Vec<[DVec2; 2]> {
    const ROUND: usize = 6;
    let points = &piece.points;
    let last = points.len() - 1;
    let along = |i: usize| (points[i + 1] - points[i]).normalize_or(DVec2::X);
    // Square to the course at each point, longer round a bend so that both sides keep their width.
    let across = |i: usize| {
        let [a, b] = [
            along(i.saturating_sub(1).min(last - 1)),
            along(i.min(last - 1)),
        ];
        let mid = (a + b).normalize_or(b).perp();
        mid / mid.dot(b.perp()).max(0.5)
    };
    let beside = |i: usize, way: DVec2| {
        let half = piece.half_width(i);
        [points[i] + way * half, points[i] + way * (half + QUAY_M)]
    };
    let round = |i: usize, from: DVec2| {
        (1..ROUND).map(move |k| {
            let turn = DVec2::from_angle(-std::f64::consts::PI * k as f64 / ROUND as f64);
            beside(i, turn.rotate(from))
        })
    };
    (0..=last)
        .map(|i| beside(i, across(i)))
        .chain(round(last, across(last)))
        .chain((0..=last).rev().map(|i| beside(i, -across(i))))
        .chain(round(0, -across(0)))
        .collect()
}

/// Runs the walled canals among `pieces` that end just short of a wider dug one on into its water.
fn join_mouths(pieces: &mut [Piece]) {
    let (narrow, wide): (Vec<_>, Vec<_>) = dug_pieces(pieces)
        .map(|(piece, _)| piece.clone())
        .partition(is_walled);
    if narrow.is_empty() || wide.is_empty() {
        return;
    }
    for piece in pieces.iter_mut().filter(|p| narrow.contains(p)) {
        for _ in 0..2 {
            let end = piece.points[piece.points.len() - 1];
            let near = wide
                .iter()
                .map(|w| outside_m(w, end))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .filter(|(gap_m, _)| (-MOUTH_IN_M..MOUTH_GAP_M).contains(gap_m));
            if let Some((gap_m, on)) = near {
                piece.points.push(end.move_towards(on, gap_m + MOUTH_IN_M));
                if let Some(&half) = piece.half_widths.last() {
                    piece.half_widths.push(half);
                }
            }
            // Its other end next, then back to its own order.
            piece.points.reverse();
            piece.half_widths.reverse();
        }
    }
}

/// A stretch of a canal's bed at `floor_m`, `half_m` wide either side of `a`–`b`, and its banks.
fn bed([a, b]: [DVec2; 2], floor_m: f64, half_m: f64, bank_m: f64) -> GroundFeature {
    GroundFeature {
        centre: ((a + b) * 0.5).as_vec2().to_array(),
        half_span_m: (a.distance(b) * 0.5) as f32,
        elevation_m: floor_m as f32,
        shape: GroundShape::Bed {
            yaw_rad: (b - a).to_angle() as f32,
            half_width_m: half_m as f32,
            shoulder_m: bank_m as f32,
        },
    }
}

/// The beds and the water of the dug canals among `pieces` ([`Reach::dug`]).
pub fn dug(pieces: &[Piece]) -> Vec<GroundFeature> {
    let mut out = Vec::new();
    for (piece, level_m) in dug_pieces(pieces) {
        let bed_m = level_m - piece.look.depth_m.min(DUG_DEPTH_M);
        // How far the bed reaches past the water's edge, its bank's width, and how far the water does.
        let [past_m, bank_m, band_m] = if is_walled(piece) {
            WALLED_M
        } else {
            [1.0 - DUG_BANK_M, DUG_BANK_M, DUG_BAND_M]
        };
        for (i, w) in piece.points.windows(2).enumerate() {
            let [from, to] = piece.segment_half_widths(i);
            let steps = if (from - to).abs() < 0.1 {
                1
            } else {
                (w[0].distance(w[1]) / DUG_STEP_M).ceil().max(1.0) as usize
            };
            for k in 0..steps {
                let at = |j: usize| w[0].lerp(w[1], j as f64 / steps as f64);
                let half = from + (to - from) * (k as f64 + 0.5) / steps as f64;
                let ends = [at(k), at(k + 1)];
                let bed_half = (half + past_m).max(0.5);
                out.push(bed(ends, bed_m, bed_half, bank_m));
                let [a, b] = ends.map(|p| p.as_vec2().to_array());
                out.push(GroundFeature::gorge_water(
                    a,
                    b,
                    [level_m as f32; 2],
                    (half + band_m) as f32,
                ));
            }
        }
    }
    out
}

/// [`grade`] for given pieces.
pub fn grade_pieces(f: &mut Field, pieces: &[Piece]) {
    grade_channels(f, pieces, CANAL_FLOW_MPS, false);
}

/// Grade surface channels at their mapped width and characteristic flow speed.
pub fn grade_channels(f: &mut Field, pieces: &[Piece], speed: f64, update_water_fade: bool) {
    grade_channels_with(f, pieces, speed, update_water_fade, false);
}

/// Grade surface channels, skipping unlevelled channels whose course never touches water.
pub fn grade_connected_channels(
    f: &mut Field,
    pieces: &[Piece],
    speed: f64,
    update_water_fade: bool,
) {
    grade_channels_with(f, pieces, speed, update_water_fade, true);
}

fn grade_channels_with(
    f: &mut Field,
    pieces: &[Piece],
    speed: f64,
    update_water_fade: bool,
    require_water_touch: bool,
) {
    let step = f.spacing_m();
    if step > MAX_STEP_M || pieces.is_empty() {
        return;
    }
    let grader = Grader {
        f,
        step,
        n: f.res() as usize,
        half_size: f.size_m / 2.0,
    };
    let mut claims: HashMap<usize, Claim> = HashMap::new();
    for piece in pieces
        .iter()
        .filter(|p| p.look.state == State::Water && !p.look.painted)
    {
        grader.claim_piece(piece, &mut claims, require_water_touch);
    }
    // Each texel's write reads and writes only that texel, so any order makes the same field.
    for (i, c) in claims {
        write_claim(f, i, &c, speed, update_water_fade);
    }
}

/// What a texel held before any canal: a river's water or a lake is never written; a texel
/// beside a river (outside its width) goes to the canal only where the canal's course is nearer
/// than the river's centreline, so each texel describes its nearer channel. `Some(-1)` for
/// water, `Some(d)` for a texel `d` m from a river's centreline, `None` for dry land.
///
/// Read where a course passes, not kept for the whole field: a region's field has a million
/// texels and a course touches a few thousand, so per-texel scratch for the field cost ~64 MB a
/// region (2026-12-15, the web worker's peak).
fn held(f: &Field, i: usize) -> Option<f64> {
    if f.is_river(i) {
        match f.river().get(i).map(|&r| decode_river(r)) {
            Some([ribbon, _, _, offset]) if ribbon < 0.0 => Some(f64::from(offset.abs())),
            _ => Some(-1.0),
        }
    } else if f.water_level_m()[i] > f.elevation_m()[i] {
        Some(-1.0)
    } else {
        None
    }
}

/// Whether texel `i` draws a river beside it where rivers meet: a canal there would part them.
fn joins_rivers(f: &Field, i: usize) -> bool {
    let n = f.res() as usize;
    f.is_river(i)
        && f64::from(decode_river(f.river()[i])[0]) > -1.5 * f.spacing_m()
        && f.river_joins().draws_texel((i % n) as u32, (i / n) as u32)
}

/// The course resampled every half texel of `step`.
fn resample(points: &[DVec2], step: f64) -> Vec<DVec2> {
    let mut course = vec![points[0]];
    for w in points.windows(2) {
        let k = (w[0].distance(w[1]) / (step / 2.0)).ceil().max(1.0) as usize;
        course.extend((1..=k).map(|j| w[0].lerp(w[1], j as f64 / k as f64)));
    }
    course
}

/// The pound levels along a course from the `ground` beside it, per unbroken run on the field:
/// off it (NaN ground), the run starts again.
fn pound_levels(look_level: Option<f64>, embanked: bool, ground: &[f64]) -> Vec<f64> {
    let mut level = vec![f64::NAN; ground.len()];
    let mut i = 0;
    while i < ground.len() {
        let j = (i..ground.len())
            .find(|&j| ground[j].is_nan())
            .unwrap_or(ground.len());
        match look_level {
            // Where the ground lies well under a surveyed pound, the water there is a lake's
            // (Gatun's, Miraflores'), not the canal's to stand over the land.
            Some(l) => {
                for (pound, &g) in level[i..j].iter_mut().zip(&ground[i..j]) {
                    let low = g < l - MAX_CUT_M && !embanked;
                    *pound = if low { f64::NAN } else { l };
                }
            }
            None => level[i..j].copy_from_slice(&levels(&ground[i..j])),
        }
        i = j + 1;
    }
    level
}

/// The field being graded and its texel grid.
struct Grader<'f> {
    f: &'f Field,
    step: f64,
    n: usize,
    half_size: f64,
}

impl Grader<'_> {
    fn texel_of(&self, v: f64) -> f64 {
        (v + self.half_size) / self.step
    }

    /// The water level of the river or lake at `p`, if it holds one.
    fn touch(&self, p: DVec2) -> Option<f64> {
        let n = self.n as f64;
        let (c, r) = (self.texel_of(p.x).round(), self.texel_of(p.y).round());
        if !(0.0..n).contains(&c) || !(0.0..n).contains(&r) {
            return None;
        }
        let i = r as usize * self.n + c as usize;
        held(self.f, i)
            .is_some_and(|river| river < 0.0)
            .then(|| f64::from(self.f.water_level_m()[i]))
    }

    /// Claims the texels along one piece's course for its pounds.
    fn claim_piece(
        &self,
        piece: &Piece,
        claims: &mut HashMap<usize, Claim>,
        require_water_touch: bool,
    ) {
        let course = resample(&piece.points, self.step);
        let ground: Vec<f64> = course
            .iter()
            .map(|p| self.f.height_at(p.x, p.y).map_or(f64::NAN, f64::from))
            .collect();
        let mut level = pound_levels(piece.look.level_m, piece.look.embanked, &ground);
        // Where the course runs into a river or a lake, the pound meeting it takes the water's
        // level, so the two join without a step (within a lock's rise; past it, the junction
        // is a lock).
        let touch: Vec<Option<f64>> = course.iter().map(|&p| self.touch(p)).collect();
        if require_water_touch && piece.look.level_m.is_none() && touch.iter().all(Option::is_none)
        {
            return;
        }
        meet_water(&mut level, &touch);
        for (k, w) in course.windows(2).enumerate() {
            if !level[k].is_nan() {
                self.claim_segment(piece, (w[0], w[1]), level[k], claims);
            }
        }
    }

    /// The texel indices `lo..=hi` (in texels) clipped to the field.
    fn span(&self, lo: f64, hi: f64) -> std::ops::RangeInclusive<usize> {
        let first = lo.ceil().max(0.0);
        let last = hi.floor().min((self.n - 1) as f64);
        (first as usize)..=(last.max(first - 1.0) as usize)
    }

    /// Claims the texels within reach of one segment `a`–`b` of a course at `pound`.
    fn claim_segment(
        &self,
        piece: &Piece,
        (a, b): (DVec2, DVec2),
        pound: f64,
        claims: &mut HashMap<usize, Claim>,
    ) {
        let half = piece.look.width_m / 2.0;
        let reach = half + 1.5 * self.step;
        let d = b - a;
        let len2 = d.length_squared().max(1e-12);
        let lo = (a.min(b) - reach).map(|v| self.texel_of(v));
        let hi = (a.max(b) + reach).map(|v| self.texel_of(v));
        let last = (self.n - 1) as f64;
        if hi.x < 0.0 || hi.y < 0.0 || lo.x > last || lo.y > last {
            return;
        }
        for r in self.span(lo.y, hi.y) {
            for c in self.span(lo.x, hi.x) {
                let i = r * self.n + c;
                let held = held(self.f, i);
                if held.is_some_and(|river| river < 0.0) || joins_rivers(self.f, i) {
                    continue;
                }
                let (x, z) = self.f.local_of(r as u32, c as u32);
                let p = DVec2::new(x, z);
                let t = ((p - a).dot(d) / len2).clamp(0.0, 1.0);
                let dist = p.distance(a + d * t);
                if dist > reach || held.is_some_and(|river| river <= dist) {
                    continue;
                }
                // Left of the course, looking along it (`-z` is north): `perp` of `d`
                // negated, as `+x` east and `+z` south turn the plane over.
                let left = -d.perp().dot(p - a).signum();
                let offset = if dist < 1e-9 { 0.0 } else { left * dist };
                if claims.get(&i).is_none_or(|c| dist < c.offset.abs()) {
                    claims.insert(
                        i,
                        Claim {
                            offset,
                            half,
                            level: pound,
                            along: d / len2.sqrt(),
                            raise: piece.look.embanked && dist <= half + 0.5 * self.step,
                        },
                    );
                }
            }
        }
    }
}

/// Writes one claimed texel's water, flow and carved ground.
fn write_claim(f: &mut Field, i: usize, c: &Claim, speed: f64, update_water_fade: bool) {
    // Water never stands over land lying far under it (a valley beside the course, within the
    // claim's reach): that would float, and its surface would cast a shadow over the land
    // beside it. An embanked channel raises its ground instead.
    let ground = f64::from(f.elevation_m()[i]);
    if !c.raise && ground < c.level - MAX_CUT_M {
        return;
    }
    let level = c.level as f32;
    let ribbon = (c.half - c.offset.abs()) as f32;
    f.water_level_m_mut()[i] = level;
    // Region-local `+x` is east and `-z` north.
    let flow = c.along * speed;
    let river = encode_river(ribbon, flow.x as f32, -flow.y as f32, c.offset as f32);
    f.redraw_river(i, river);
    if update_water_fade {
        let distance = (-ribbon).max(0.);
        let fade = (distance / 600. * 255.).clamp(0., 255.) as u8;
        let existing = &mut f.ecology_mut()[i][crate::region::grid::ECOLOGY_WATER_FADE];
        *existing = (*existing).min(fade);
    }
    let h = &mut f.elevation_m_mut()[i];
    *h = if c.raise {
        level - CARVE_M
    } else {
        h.min(level - CARVE_M)
    };
}

/// How far (m) past a canal's water no house or plant stands: its quay, the street along it.
pub const BANK_M: f64 = 8.0;

/// The painted canals' water among `pieces` ([`Reach::painted`], holding water), as strokes for
/// the terrain paint.
pub fn water_marks(pieces: &[Piece]) -> Vec<Mark> {
    pieces
        .iter()
        .filter(|p| p.look.painted && p.look.state == State::Water)
        .flat_map(|p| {
            p.points
                .windows(2)
                .enumerate()
                .map(move |(i, w)| Mark::Water {
                    a: w[0],
                    b: w[1],
                    half: p.segment_half_widths(i),
                })
        })
        .collect()
}

/// Whether `pieces` are the canals of a city in a lagoon, Venice, whose tide fills them with the
/// lagoon's green water, not the dark still water of a town's grachten.
pub fn in_lagoon(pieces: &[Piece]) -> bool {
    pieces.iter().any(|p| {
        let canal = table().reach(&p.reach).map(|(canal, _)| canal);
        p.look.painted && canal.is_some_and(|c| c.id == "venice-canals")
    })
}

/// The speed (m/s) a canal's texels flow at along the course: slow enough to read as a canal's
/// silty water, and a speed no river texel has (rivers run at `LOWLAND_SPEED_MS`'s 0.3 m/s or
/// more, standing water at none), so the terrain's paint knows a canal's tap by it
/// (`terrain_cdlod.wesl`'s `CANAL_TAP_SPEED_MPS`) and keeps its bank only damp.
pub const CANAL_FLOW_MPS: f64 = 0.2;

/// How far (m) from a canal its caption shows.
pub const CAPTION_RADIUS_M: f64 = 600.0;

/// The nearest canal reach holding water or a dry bed within `radius_m` of `[lat, lon]` at
/// `age`: its canal, its caption ("Name · stage", ruling L3) and the distance (m).
pub fn near(
    courses: &Courses,
    at: [f64; 2],
    age: YearsBp,
    radius_m: f64,
) -> Option<(&'static Canal, String, f64)> {
    let year = age.year();
    let k = at[0].to_radians().cos();
    let m = 111_195.0;
    let to = |q: [f64; 2]| DVec2::new((q[1] - at[1]) * k * m, (q[0] - at[0]) * m);
    let mut best: Option<(&'static Canal, &'static Reach, Look, f64)> = None;
    for canal in &table().canals {
        for reach in &canal.reaches {
            let (Some(look), Some(course)) = (look_at(reach, year), courses.get(&reach.id)) else {
                continue;
            };
            if look.caption.is_empty() {
                continue;
            }
            for w in course.points.windows(2) {
                let (a, b) = (to(w[0]), to(w[1]));
                let span = a.distance(b) + radius_m;
                if a.x.abs().min(b.x.abs()) > span || a.y.abs().min(b.y.abs()) > span {
                    continue;
                }
                let d = b - a;
                let t = (-a.dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let dist = (a + d * t).length();
                if dist <= radius_m && best.as_ref().is_none_or(|b| dist < b.3) {
                    best = Some((canal, reach, look.clone(), dist));
                }
            }
        }
    }
    best.map(|(canal, _, look, d)| (canal, format!("{} · {}", canal.name, look.caption), d))
}

/// A caption's code on the caption line: FNV-1a of its text.
pub fn caption_code(text: &str) -> usize {
    text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    }) as usize
}

#[cfg(test)]
#[path = "canals_tests.rs"]
mod tests;
