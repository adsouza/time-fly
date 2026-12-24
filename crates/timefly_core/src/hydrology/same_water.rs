//! The same river, the same lake at another time (nymph mode).
//!
//! A nymph that travels through time stays in its water: it comes out in the same river or lake,
//! and years in which that water did not exist are closed to it. That needs to be known before
//! anything of the other year is built, so it is worked out ahead for every stop whose terrain is
//! today's ([`OLDEST`]) and shipped as a table ([`SameWater`], `data/hydrology/same_water.bin`).
//!
//! **What the table holds**, on the pass's own lattice (nodes about 10 km apart):
//!
//! - *Rivers*: each node a mapped course runs through, with the river it belongs to and the stops
//!   at which it carries at least [`deep_discharge_m3s`] there, enough water to dive into. A river
//!   is its mapped course and not its name ([`river_ids`]): most have none, and many share one.
//!   Its dated old channels belong to it, and so does a reservoir it fills. A river no map has
//!   (number [`UNMAPPED`]) is only the same river where it stands.
//! - *Lakes*: each node of a lake's footprint, with the stops at which it is under a lake. A lake
//!   is the same one where its footprints overlap ([`SameWater::elsewhen`]); if it has split, its
//!   largest part. A reservoir before it was filled is the river that ran there.
//!
//! The table is baked from the pass of every such stop by the `same_water` example
//! (`crates/timefly/examples/same_water.rs`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

use bevy_math::DVec3;

use super::lakemap::{shipped_reservoir_lakes, shipped_reservoir_map};
use super::params::{DEPTH_COEFF, DEPTH_EXP, HYDRO_RECENT_N, WIDTH_COEFF, WIDTH_EXP};
use super::today_rivers::{
    TodayRiver, era_detours, historical_rivers, past_rivers_at, shipped_past_rivers,
    shipped_today_rivers, today_river_nodes, uses_hybrid,
};
use super::{CubeLattice, EraHydrology, HydroGraph};
use crate::deep_time::{StopCatalog, YearsBp};
use crate::geo::{
    EARTH_RADIUS_KM, RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo,
};
use crate::table_read::{Fault, ReadError};

/// The oldest stop whose rivers and lakes can be told from their mapped places.
pub const OLDEST: YearsBp = YearsBp(3.0e5);
/// The number of every river that no map has.
pub const UNMAPPED: u32 = 0;

/// The nymph's river is the table's nearest within this (km)...
const RIVER_NEAR_KM: f64 = 16.0;
/// ...and its lake the one whose nodes come this near.
const LAKE_NEAR_KM: f64 = 16.0;
/// A river no map has is the same one within this (km).
const UNMAPPED_NEAR_KM: f64 = 16.0;

/// Two pieces of one river meet within this (km).
const JOIN_KM: f64 = 1.2;
/// A course of one table is a course of the other when, taken every [`MATCH_STEP_KM`], it runs
/// this near (km) on average...
const MATCH_MEAN_KM: f64 = 4.0;
const MATCH_STEP_KM: f64 = 5.0;
/// ...counting no point as farther than this.
const MATCH_FAR_KM: f64 = 12.0;

/// Water this deep (m) or deeper holds the nymph with room all round it
/// (`flight::dive::ROOMY_DEPTH_M`, which the shell checks it against). It can dive into shallower
/// rivers, which are not in the table.
pub const HOLDS_NYMPH_M: f64 = 1.5;

/// The discharge (m³/s) that makes a river deep enough to dive into
/// ([`HOLDS_NYMPH_M`]).
pub fn deep_discharge_m3s() -> f64 {
    (HOLDS_NYMPH_M / DEPTH_COEFF).powf(1.0 / DEPTH_EXP)
}

/// The width (m) of the river that carries that much.
pub fn deep_width_m() -> f64 {
    WIDTH_COEFF * deep_discharge_m3s().powf(WIDTH_EXP)
}

/// The stops the table covers, the present first.
pub fn covered_stops() -> Vec<YearsBp> {
    let stops = StopCatalog::shipped().stops().iter().map(|s| s.age);
    stops.filter(|age| age.0 <= OLDEST.0).collect()
}

/// A set of the covered stops: bit k is the k-th.
pub type StopSet = u64;

/// A river at one of its nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiverPoint {
    pub node: u32,
    /// Its place on the river's own course (unit).
    pub at: DVec3,
    pub river: u32,
    /// The stops at which it is deep there.
    pub stops: StopSet,
}

/// A node of a lake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LakePoint {
    pub node: u32,
    /// Whether a dam holds it.
    pub reservoir: bool,
    /// The stops at which it is under the lake.
    pub stops: StopSet,
}

/// Where every river and lake is at each stop.
#[derive(Clone, Debug, PartialEq)]
pub struct SameWater {
    pub lattice: CubeLattice,
    pub stops: Vec<YearsBp>,
    /// Sorted by node, then river.
    pub rivers: Vec<RiverPoint>,
    /// Sorted by node.
    pub lakes: Vec<LakePoint>,
}

/// What the nymph is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    River,
    Lake,
}

fn km_between(a: DVec3, b: DVec3) -> f64 {
    2.0 * (0.5 * (a - b).length()).min(1.0).asin() * EARTH_RADIUS_KM
}

impl SameWater {
    fn bit(&self, age: YearsBp) -> Option<StopSet> {
        let k = self
            .stops
            .iter()
            .position(|s| (s.0 - age.0).abs() < 0.5)
            .filter(|k| *k < StopSet::BITS as usize)?;
        Some(1 << k)
    }

    /// Where the water the nymph is in at `p` and the stop `now` is at every covered stop: `None`
    /// where it does not exist then. Its own stop is always itself. An empty answer: the water is
    /// in no table, so no other year is known to have it.
    pub fn elsewhen(
        &self,
        body: Body,
        p: RenderDir,
        now: YearsBp,
    ) -> Vec<(YearsBp, Option<RenderDir>)> {
        let p = p.0.normalize();
        let Some(bit) = self.bit(now) else {
            return Vec::new();
        };
        let places = match body {
            Body::River => self.river_elsewhen(p, bit),
            Body::Lake => self.lake_elsewhen(p, bit),
        };
        let Some(places) = places else {
            return Vec::new();
        };
        let mut all: Vec<_> = self
            .stops
            .iter()
            .copied()
            .zip(places.into_iter().map(|at| at.map(RenderDir)))
            .collect();
        for (stop, at) in &mut all {
            if self.bit(*stop) == Some(bit) {
                *at = Some(RenderDir(p));
            }
        }
        all
    }

    /// The river points within `km` of `p` that hold `with`, with their distances.
    fn rivers_near(
        &self,
        p: DVec3,
        km: f64,
        with: impl Fn(&RiverPoint) -> bool,
    ) -> impl Iterator<Item = (f64, &RiverPoint)> {
        self.rivers
            .iter()
            .filter(move |r| with(r))
            .map(move |r| (km_between(p, r.at), r))
            .filter(move |(d, _)| *d <= km)
    }

    fn river_elsewhen(&self, p: DVec3, now: StopSet) -> Option<Vec<Option<DVec3>>> {
        let nearest = |with: &dyn Fn(&RiverPoint) -> bool| {
            self.rivers_near(p, RIVER_NEAR_KM, with)
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        // A mapped river before one no map has, though that is nearer.
        let (_, own) = nearest(&|r| r.stops & now != 0 && r.river != UNMAPPED)
            .or_else(|| nearest(&|r| r.stops & now != 0))?;
        let (river, reach_km) = if own.river == UNMAPPED {
            (UNMAPPED, UNMAPPED_NEAR_KM)
        } else {
            (own.river, f64::INFINITY)
        };
        let mut best: Vec<Option<(f64, DVec3)>> = vec![None; self.stops.len()];
        for (d, r) in self.rivers_near(p, reach_km, |r| r.river == river) {
            for (k, best) in best.iter_mut().enumerate() {
                if r.stops >> k & 1 == 1 && best.is_none_or(|(least, _)| d < least) {
                    *best = Some((d, r.at));
                }
            }
        }
        Some(best.into_iter().map(|b| b.map(|(_, at)| at)).collect())
    }

    fn lake_point(&self, node: u32) -> Option<&LakePoint> {
        let k = self.lakes.binary_search_by_key(&node, |l| l.node).ok()?;
        self.lakes.get(k)
    }

    /// The basin of the lake at `node`, which is its first point.
    fn basin(&self, node: u32) -> Basin<'_> {
        let mut points: Vec<_> = self.lake_point(node).into_iter().collect();
        let mut at = HashMap::from([(node, 0)]);
        let mut beside = Vec::new();
        while let Some(point) = points.get(beside.len()).copied() {
            let mut near = Vec::new();
            for u in self.lattice.neighbours(point.node).into_iter().flatten() {
                let Some(lake) = self.lake_point(u) else {
                    continue;
                };
                near.push(*at.entry(u).or_insert_with(|| {
                    points.push(lake);
                    points.len() - 1
                }));
            }
            beside.push(near);
        }
        Basin { points, beside }
    }

    fn lake_elsewhen(&self, p: DVec3, now: StopSet) -> Option<Vec<Option<DVec3>>> {
        let place = |node: u32| self.lattice.dir(node).0;
        let (_, own) = self
            .lakes
            .iter()
            .filter(|l| l.stops & now != 0)
            .map(|l| (km_between(p, place(l.node)), l))
            .filter(|(d, _)| *d <= LAKE_NEAR_KM)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let basin = self.basin(own.node);
        let lake = basin.joined(0, now);
        let nodes: HashSet<u32> = lake.iter().map(|&i| basin.points[i].node).collect();
        let nearest = |places: &mut dyn Iterator<Item = DVec3>| {
            places.min_by(|a, b| km_between(p, *a).total_cmp(&km_between(p, *b)))
        };
        let at_stop = |k: usize| {
            let bit = 1 << k;
            let mut left = lake.clone();
            left.retain(|&i| basin.points[i].stops & bit != 0);
            // The largest of the lakes that stand where this one does.
            let mut largest: Vec<usize> = Vec::new();
            while let Some(&from) = left.first() {
                let part = basin.joined(from, bit);
                left.retain(|i| part.binary_search(i).is_err());
                if part.len() > largest.len() {
                    largest = part;
                }
            }
            if !largest.is_empty() {
                return nearest(&mut largest.iter().map(|&i| place(basin.points[i].node)));
            }
            // Before its dam, the river.
            let rivers = self
                .rivers
                .iter()
                .filter(|r| own.reservoir && r.stops & bit != 0 && nodes.contains(&r.node));
            nearest(&mut rivers.map(|r| r.at))
        };
        Some((0..self.stops.len()).map(at_stop).collect())
    }
}

/// The lake nodes joined to one another through the lakes of any stop: every flood of one lake
/// stays within them.
struct Basin<'a> {
    points: Vec<&'a LakePoint>,
    /// The points beside each.
    beside: Vec<Vec<usize>>,
}

impl Basin<'_> {
    /// The points joined to `from` by lakes that hold `bit`, in order.
    fn joined(&self, from: usize, bit: StopSet) -> Vec<usize> {
        let mut seen = vec![false; self.points.len()];
        seen[from] = true;
        let mut all = vec![from];
        let mut next = 0;
        while let Some(&i) = all.get(next) {
            next += 1;
            for &j in &self.beside[i] {
                if !seen[j] && self.points[j].stops & bit != 0 {
                    seen[j] = true;
                    all.push(j);
                }
            }
        }
        all.sort_unstable();
        all
    }
}

/// The shipped table.
pub fn shipped_same_water() -> &'static SameWater {
    static TABLE: OnceLock<SameWater> = OnceLock::new();
    TABLE.get_or_init(|| {
        SameWater::parse(include_bytes!("../../../../data/hydrology/same_water.bin"))
            .expect("the shipped same-water table parses")
    })
}

// ---------------------------------------------------------------------------------------------
// The file

const MAGIC: &[u8; 8] = b"TFWATER2";
/// A river point's place is kept as steps of this many km east and north of its node.
const OFFSET_STEP_KM: f64 = 0.25;

/// Writes `v` as an LEB128 number.
pub(super) fn put(out: &mut Vec<u8>, mut v: u32) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

/// Reads a file's numbers in turn.
pub(super) struct Bytes<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Bytes<'a> {
    /// What follows `magic`; `None` for a file that does not begin with it.
    pub(super) fn after(magic: &[u8], bytes: &'a [u8]) -> Option<Bytes<'a>> {
        bytes.starts_with(magic).then_some(Bytes {
            bytes,
            at: magic.len(),
        })
    }

    pub(super) fn take(&mut self) -> Result<u8, Fault> {
        let b = self.bytes.get(self.at).copied();
        self.at += 1;
        b.ok_or_else(|| Fault::rule("ends early"))
    }

    pub(super) fn number(&mut self) -> Result<u32, Fault> {
        let mut v = 0u32;
        for shift in (0..32).step_by(7) {
            let b = self.take()?;
            v |= u32::from(b & 0x7F) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(Fault::rule("a number runs on"))
    }

    pub(super) fn word(&mut self) -> Result<u32, Fault> {
        let mut le = [0; 4];
        for b in &mut le {
            *b = self.take()?;
        }
        Ok(u32::from_le_bytes(le))
    }
}

/// East and north at `up`.
fn level_axes(up: DVec3) -> (DVec3, DVec3) {
    let pole = geo_to_render(latlon_to_geo(90.0, 0.0)).0;
    let east = pole.cross(up).try_normalize().unwrap_or(DVec3::X);
    (east, up.cross(east))
}

impl SameWater {
    /// The table as a file: the magic, the lattice's size, the stops (years before the present,
    /// `u32`), the sets of stops that occur (`u64` each) and then the rivers' and the lakes'
    /// points in LEB128 numbers, each by its step from the one before.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut sets: BTreeMap<StopSet, usize> = BTreeMap::new();
        let masks = self.rivers.iter().map(|r| r.stops);
        for stops in masks.chain(self.lakes.iter().map(|l| l.stops)) {
            *sets.entry(stops).or_default() += 1;
        }
        let mut order: Vec<StopSet> = sets.keys().copied().collect();
        order.sort_by_key(|s| (std::cmp::Reverse(sets[s]), *s));
        let index: HashMap<StopSet, u32> = order.iter().copied().zip(0..).collect();

        let mut out = MAGIC.to_vec();
        out.extend(self.lattice.n.to_le_bytes());
        out.push(self.stops.len() as u8);
        for stop in &self.stops {
            out.extend((stop.0.round() as u32).to_le_bytes());
        }
        put(&mut out, order.len() as u32);
        for set in &order {
            out.extend(set.to_le_bytes());
        }
        put(&mut out, self.rivers.len() as u32);
        let mut node = 0;
        for r in &self.rivers {
            put(&mut out, r.node - node);
            node = r.node;
            put(&mut out, r.river);
            put(&mut out, index[&r.stops]);
            let up = self.lattice.dir(r.node).0;
            let (east, north) = level_axes(up);
            for axis in [east, north] {
                let km = (r.at - up).dot(axis) * EARTH_RADIUS_KM;
                let step = (km / OFFSET_STEP_KM).round();
                out.push(step.clamp(-127.0, 127.0) as i8 as u8);
            }
        }
        put(&mut out, self.lakes.len() as u32);
        let mut node = 0;
        for l in &self.lakes {
            put(&mut out, l.node - node);
            node = l.node;
            put(&mut out, (index[&l.stops] << 1) | u32::from(l.reservoir));
        }
        out
    }

    pub fn parse(bytes: &[u8]) -> Result<SameWater, ReadError> {
        SameWater::read(bytes).map_err(|fault| ReadError::from(fault).within("same_water.bin"))
    }

    fn read(bytes: &[u8]) -> Result<SameWater, Fault> {
        let mut from =
            Bytes::after(MAGIC, bytes).ok_or_else(|| Fault::rule("not a same-water table"))?;
        let lattice = CubeLattice { n: from.word()? };
        let count = from.take()?;
        let stops = (0..count)
            .map(|_| Ok(YearsBp(f64::from(from.word()?))))
            .collect::<Result<Vec<_>, Fault>>()?;
        let sets = (0..from.number()?)
            .map(|_| Ok(StopSet::from(from.word()?) | StopSet::from(from.word()?) << 32))
            .collect::<Result<Vec<_>, Fault>>()?;
        let set = |k: u32| {
            let set = sets.get(k as usize).copied();
            set.ok_or_else(|| Fault::rule("no such set of stops"))
        };
        let on_lattice = |node: u32| {
            if node < lattice.len() {
                Ok(node)
            } else {
                Err(Fault::rule("a node off the lattice"))
            }
        };
        let mut rivers = Vec::new();
        let mut node = 0;
        for _ in 0..from.number()? {
            node = on_lattice(node + from.number()?)?;
            let river = from.number()?;
            let stops = set(from.number()?)?;
            let up = lattice.dir(node).0;
            let (east, north) = level_axes(up);
            let mut at = up;
            for axis in [east, north] {
                let km = f64::from(from.take()? as i8) * OFFSET_STEP_KM;
                at += axis * (km / EARTH_RADIUS_KM);
            }
            rivers.push(RiverPoint {
                node,
                at: at.normalize(),
                river,
                stops,
            });
        }
        let mut lakes = Vec::new();
        let mut node = 0;
        for _ in 0..from.number()? {
            node = on_lattice(node + from.number()?)?;
            let packed = from.number()?;
            lakes.push(LakePoint {
                node,
                reservoir: packed & 1 == 1,
                stops: set(packed >> 1)?,
            });
        }
        Ok(SameWater {
            lattice,
            stops,
            rivers,
            lakes,
        })
    }
}

// ---------------------------------------------------------------------------------------------
// The bake

/// Which river each course of the tables belongs to, numbered from 1.
#[derive(Clone, Debug, PartialEq)]
pub struct RiverIds {
    /// By the course's place in the table the eras of the last 250 years burn.
    hybrid: Vec<u32>,
    /// By its place in the table the older eras burn.
    historical: Vec<u32>,
    /// By its place among the past courses (a detour is numbered with the course it leaves).
    past: Vec<u32>,
}

/// Sets that grow together.
struct Groups(Vec<usize>);

impl Groups {
    fn of(&mut self, k: usize) -> usize {
        let mut root = k;
        while self.0[root] != root {
            root = self.0[root];
        }
        let mut k = k;
        while self.0[k] != root {
            k = std::mem::replace(&mut self.0[k], root);
        }
        root
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.of(a), self.of(b));
        self.0[a.max(b)] = a.min(b);
    }
}

fn unit((lat, lon): (f64, f64)) -> DVec3 {
    geo_to_render(latlon_to_geo(lat, lon)).0
}

/// The course's places every [`MATCH_STEP_KM`] or so.
fn along(course: &TodayRiver) -> Vec<DVec3> {
    let points: Vec<DVec3> = course.points.iter().map(|&p| unit(p)).collect();
    let mut out = Vec::new();
    for pair in points.windows(2) {
        let steps = (km_between(pair[0], pair[1]) / MATCH_STEP_KM)
            .ceil()
            .max(1.0) as usize;
        for k in 0..steps {
            out.push(pair[0].lerp(pair[1], k as f64 / steps as f64).normalize());
        }
    }
    out.extend(points.last());
    out
}

/// Points by the cell of space they fall in, to find those near one.
struct Cells {
    side: f64,
    cells: HashMap<[i32; 3], Vec<(usize, DVec3)>>,
}

impl Cells {
    fn new(reach_km: f64) -> Cells {
        Cells {
            side: reach_km / EARTH_RADIUS_KM,
            cells: HashMap::new(),
        }
    }

    fn cell(&self, p: DVec3) -> [i32; 3] {
        (p / self.side).floor().as_ivec3().to_array()
    }

    fn insert(&mut self, of: usize, p: DVec3) {
        self.cells.entry(self.cell(p)).or_default().push((of, p));
    }

    /// Everything within a cell's side of `p`, and its distance (km).
    fn near(&self, p: DVec3) -> impl Iterator<Item = (usize, f64)> {
        let [x, y, z] = self.cell(p);
        let reach_km = self.side * EARTH_RADIUS_KM;
        (0..27)
            .map(move |k| [x + k % 3 - 1, y + k / 3 % 3 - 1, z + k / 9 - 1])
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .map(move |&(of, q)| (of, km_between(p, q)))
            .filter(move |(_, d)| *d <= reach_km)
    }
}

/// Joins the pieces of one river within a table: end to start, where they carry one name or where
/// no other piece meets them.
fn join_pieces(groups: &mut Groups, first: usize, table: &[TodayRiver]) {
    let end = |r: &TodayRiver| unit(*r.points.last().expect("a course has points"));
    let start = |r: &TodayRiver| unit(r.points[0]);
    let mut starts = Cells::new(JOIN_KM);
    let mut ends = Cells::new(JOIN_KM);
    for (k, r) in table.iter().enumerate() {
        starts.insert(k, start(r));
        ends.insert(k, end(r));
    }
    for (k, r) in table.iter().enumerate() {
        let after: Vec<usize> = starts.near(end(r)).map(|(j, _)| j).collect();
        for &j in &after {
            let named = !r.name.is_empty() && r.name == table[j].name;
            let alone = after.len() == 1 && ends.near(end(r)).count() == 1;
            if j != k && (named || alone) {
                groups.join(first + k, first + j);
            }
        }
    }
}

/// Joins each course of `from` to the course of `to` it runs along.
fn join_tables(
    groups: &mut Groups,
    (first_from, from): (usize, &[TodayRiver]),
    (first_to, to): (usize, &[TodayRiver]),
) {
    let mut cells = Cells::new(MATCH_FAR_KM);
    for (k, r) in to.iter().enumerate() {
        for p in along(r) {
            cells.insert(k, p);
        }
    }
    for (k, r) in from.iter().enumerate() {
        let places = along(r);
        let mut near: HashMap<usize, f64> = HashMap::new();
        for &p in &places {
            let mut least: HashMap<usize, f64> = HashMap::new();
            for (of, d) in cells.near(p) {
                let l = least.entry(of).or_insert(d);
                *l = l.min(d);
            }
            for (of, d) in least {
                *near.entry(of).or_default() += MATCH_FAR_KM - d;
            }
        }
        let best = near
            .into_iter()
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        if let Some((of, sum)) = best
            && MATCH_FAR_KM - sum / places.len() as f64 <= MATCH_MEAN_KM
        {
            groups.join(first_from + k, first_to + of);
        }
    }
}

/// The rivers of the shipped tables.
pub fn river_ids() -> RiverIds {
    let (hybrid, historical) = (shipped_today_rivers(), historical_rivers());
    let past = shipped_past_rivers();
    let (h, o) = (hybrid.len(), hybrid.len() + historical.len());
    let mut groups = Groups((0..o + past.len()).collect());
    join_pieces(&mut groups, 0, hybrid);
    join_pieces(&mut groups, h, historical);
    join_tables(&mut groups, (0, hybrid), (h, historical));
    join_tables(&mut groups, (h, historical), (0, hybrid));
    let mut numbers: HashMap<usize, u32> = HashMap::new();
    let mut ids = Vec::with_capacity(groups.0.len());
    for k in 0..groups.0.len() {
        let next = numbers.len() as u32 + 1;
        ids.push(*numbers.entry(groups.of(k)).or_insert(next));
    }
    RiverIds {
        past: ids.split_off(o),
        historical: ids.split_off(h),
        hybrid: ids,
    }
}

/// The courses that run at `age`, each with its river's number: a course its era's detour moves
/// is where the detour takes it.
fn numbered_courses(ids: &RiverIds, age: YearsBp) -> Vec<(u32, TodayRiver)> {
    let detours = era_detours(age);
    let (table, numbers) = if uses_hybrid(age) {
        (shipped_today_rivers(), &ids.hybrid)
    } else {
        (historical_rivers(), &ids.historical)
    };
    let todays = table.iter().zip(numbers).map(|(course, &id)| {
        let moved = detours
            .iter()
            .find_map(|(past, plan)| past.detoured(plan, course));
        (id, moved.unwrap_or_else(|| course.clone()))
    });
    let running: Vec<_> = past_rivers_at(age).map(std::ptr::from_ref).collect();
    let past = shipped_past_rivers()
        .iter()
        .zip(&ids.past)
        .filter(|(p, _)| !p.detour && running.contains(&std::ptr::from_ref(*p)))
        .map(|(p, &id)| (id, p.river.clone()));
    todays
        .chain(past)
        .filter(|(_, r)| !r.points.is_empty())
        .collect()
}

/// Whether a dam's lake lies at `dir`, at any time.
fn dammed(dir: RenderDir) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    shipped_reservoir_lakes().reservoir_at(lat, lon).is_some()
        || shipped_reservoir_map().reservoir_at(lat, lon).is_some()
}

/// Gathers the table from the stops' passes.
pub struct Bake {
    ids: RiverIds,
    table: SameWater,
    rivers: BTreeMap<(u32, u32), RiverPoint>,
    lakes: BTreeMap<u32, LakePoint>,
}

impl Bake {
    pub fn new(ids: RiverIds) -> Bake {
        Bake {
            ids,
            table: SameWater {
                lattice: CubeLattice { n: HYDRO_RECENT_N },
                stops: covered_stops(),
                rivers: Vec::new(),
                lakes: Vec::new(),
            },
            rivers: BTreeMap::new(),
            lakes: BTreeMap::new(),
        }
    }

    /// Adds a stop's pass.
    pub fn add(&mut self, hydro: &EraHydrology) {
        let Some(bit) = self.table.bit(hydro.age) else {
            return;
        };
        let lattice = hydro.lattice;
        self.table.lattice = lattice;
        let deep = deep_discharge_m3s();
        let mut mapped: HashSet<u32> = HashSet::new();
        for (river, course) in numbered_courses(&self.ids, hydro.age) {
            for node in today_river_nodes(&lattice, &course) {
                let carries = hydro.rivers.index_of(node).is_some_and(|i| {
                    f64::from(hydro.rivers.nodes()[i as usize].discharge_m3s) >= deep
                });
                if carries || hydro.lake_of(node).is_some() {
                    mapped.insert(node);
                    self.river(hydro, node, river, bit);
                }
            }
        }
        for r in hydro.rivers.nodes() {
            if f64::from(r.discharge_m3s) >= deep && !mapped.contains(&r.node) {
                self.river(hydro, r.node, UNMAPPED, bit);
            }
        }
        for (node, _) in hydro.lake_footprints() {
            let point = self.lakes.entry(node).or_insert_with(|| LakePoint {
                node,
                reservoir: dammed(lattice.dir(node)),
                stops: 0,
            });
            point.stops |= bit;
        }
    }

    fn river(&mut self, hydro: &EraHydrology, node: u32, river: u32, bit: StopSet) {
        let at = || hydro.anchor(node).unwrap_or(hydro.lattice.dir(node).0);
        let point = self
            .rivers
            .entry((node, river))
            .or_insert_with(|| RiverPoint {
                node,
                at: at(),
                river,
                stops: 0,
            });
        point.stops |= bit;
    }

    /// The table, its rivers numbered afresh by how often they occur.
    pub fn finish(self) -> SameWater {
        let mut rivers: Vec<RiverPoint> = self.rivers.into_values().collect();
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for r in &rivers {
            *counts.entry(r.river).or_default() += 1;
        }
        counts.remove(&UNMAPPED);
        let mut order: Vec<_> = counts.into_iter().collect();
        order.sort_by_key(|&(id, n)| (std::cmp::Reverse(n), id));
        let fresh: HashMap<u32, u32> = order.into_iter().map(|(id, _)| id).zip(1..).collect();
        for r in &mut rivers {
            r.river = fresh.get(&r.river).copied().unwrap_or(UNMAPPED);
        }
        rivers.sort_by_key(|r| (r.node, r.river));
        SameWater {
            rivers,
            lakes: self.lakes.into_values().collect(),
            ..self.table
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: u32 = 64;
    const NOW: YearsBp = YearsBp(0.0);

    fn lattice() -> CubeLattice {
        CubeLattice { n: N }
    }

    fn node(col: u32, row: u32) -> u32 {
        lattice().node(crate::cube::CubeFace::ALL[0], col, row)
    }

    fn river(col: u32, row: u32, river: u32, stops: StopSet) -> RiverPoint {
        let node = node(col, row);
        RiverPoint {
            node,
            at: lattice().dir(node).0,
            river,
            stops,
        }
    }

    fn lake(col: u32, row: u32, stops: StopSet) -> LakePoint {
        LakePoint {
            node: node(col, row),
            reservoir: false,
            stops,
        }
    }

    fn table(mut rivers: Vec<RiverPoint>, mut lakes: Vec<LakePoint>) -> SameWater {
        rivers.sort_by_key(|r| (r.node, r.river));
        lakes.sort_by_key(|l| l.node);
        SameWater {
            lattice: lattice(),
            stops: vec![NOW, YearsBp(1_000.0), YearsBp(21_000.0)],
            rivers,
            lakes,
        }
    }

    fn at(col: u32, row: u32) -> RenderDir {
        lattice().dir(node(col, row))
    }

    fn places(table: &SameWater, body: Body, p: RenderDir) -> Vec<Option<u32>> {
        let all = table.elsewhen(body, p, NOW);
        all.iter()
            .map(|(_, at)| at.map(|at| table.lattice.nearest(at)))
            .collect()
    }

    #[test]
    fn a_river_is_followed_and_not_its_neighbour() {
        let t = table(
            vec![
                river(20, 20, 1, 0b011),
                river(21, 20, 1, 0b010),
                river(30, 20, 1, 0b100),
                // Another river, nearer at 21 ka.
                river(20, 21, 2, 0b111),
            ],
            vec![],
        );
        assert_eq!(
            places(&t, Body::River, at(20, 20)),
            [Some(node(20, 20)), Some(node(20, 20)), Some(node(30, 20))]
        );
    }

    #[test]
    fn a_river_that_did_not_run_closes_that_stop() {
        let t = table(vec![river(20, 20, 1, 0b101)], vec![]);
        assert_eq!(
            places(&t, Body::River, at(20, 20)),
            [Some(node(20, 20)), None, Some(node(20, 20))]
        );
        // Water the table doesn't know has no other years at all.
        assert!(t.elsewhen(Body::River, at(40, 40), NOW).is_empty());
        assert!(t.elsewhen(Body::Lake, at(20, 20), NOW).is_empty());
    }

    #[test]
    fn an_unmapped_river_is_the_same_only_where_it_stands() {
        let t = table(
            vec![
                river(20, 20, UNMAPPED, 0b011),
                river(25, 20, UNMAPPED, 0b111),
            ],
            vec![],
        );
        assert_eq!(
            places(&t, Body::River, at(20, 20)),
            [Some(node(20, 20)), Some(node(20, 20)), None]
        );
    }

    #[test]
    fn a_lake_goes_to_the_largest_part_that_stands_where_it_does() {
        // One lake five nodes long now; at 1 ka it had split in one node and three, beside
        // another lake that never overlapped it; at 21 ka it was dry.
        let mut lakes: Vec<_> = (20..25)
            .map(|col| lake(col, 20, if col == 21 { 0b001 } else { 0b011 }))
            .collect();
        lakes.push(lake(20, 24, 0b111));
        let t = table(vec![], lakes);
        assert_eq!(
            places(&t, Body::Lake, at(20, 20)),
            [Some(node(20, 20)), Some(node(22, 20)), None]
        );
    }

    #[test]
    fn a_reservoir_was_a_river_before_its_dam() {
        let lakes = (20..23).map(|col| LakePoint {
            reservoir: true,
            ..lake(col, 20, 0b001)
        });
        let rivers = vec![river(22, 20, 3, 0b011), river(24, 20, 3, 0b111)];
        let t = table(rivers, lakes.collect());
        assert_eq!(
            places(&t, Body::Lake, at(20, 20)),
            [Some(node(20, 20)), Some(node(22, 20)), None]
        );
    }

    /// The stops (years before the present) at which the shipped table has the water of kind
    /// `body` at a place of today, and how far (km) from it at the most.
    fn shipped(body: Body, lat: f64, lon: f64) -> (Vec<f64>, f64) {
        let p = geo_to_render(latlon_to_geo(lat, lon));
        let all = shipped_same_water().elsewhen(body, p, NOW);
        let there: Vec<_> = all
            .iter()
            .filter_map(|(stop, at)| at.map(|at| (stop.0, km_between(p.0, at.0))))
            .collect();
        let far = there.iter().map(|(_, km)| *km).fold(0.0, f64::max);
        (there.into_iter().map(|(stop, _)| stop).collect(), far)
    }

    #[test]
    fn the_shipped_table_was_made_for_the_games_stops() {
        assert_eq!(shipped_same_water().stops, covered_stops());
    }

    #[test]
    fn great_rivers_and_lakes_can_be_followed_through_every_stop() {
        for (name, body, lat, lon, within_km) in [
            ("the Rhine", Body::River, 50.94, 6.97, 10.0),
            ("the Nile", Body::River, 26.0, 32.75, 10.0),
            ("the Danube", Body::River, 48.17, 16.5, 10.0),
            ("the Mississippi", Body::River, 35.1, -90.1, 15.0),
            ("the Amazon", Body::River, -3.2, -59.0, 15.0),
            ("the Volga", Body::River, 48.7, 44.6, 15.0),
            // Its mouth moves with the sea.
            ("the Thames", Body::River, 51.5, -0.1, 50.0),
            ("Lake Geneva", Body::Lake, 46.42, 6.55, 15.0),
            ("Lake Baikal", Body::Lake, 53.5, 108.2, 15.0),
            ("Lake Victoria", Body::Lake, -1.0, 33.0, 15.0),
        ] {
            let (there, far) = shipped(body, lat, lon);
            assert_eq!(there.len(), covered_stops().len(), "{name}");
            assert!(far < within_km, "{name}: {far} km");
        }
    }

    #[test]
    fn a_lake_under_the_ice_sheet_is_closed_and_a_dammed_river_is_not() {
        let (superior, _) = shipped(Body::Lake, 47.5, -88.0);
        assert!(!superior.contains(&21_000.0), "Lake Superior in the ice");
        assert!(superior.contains(&10_000.0) && superior.contains(&50_000.0));
        // Hoover Dam (1936): before it the nymph is in the Colorado.
        let (mead, far) = shipped(Body::Lake, 36.15, -114.4);
        assert_eq!(mead.len(), covered_stops().len());
        assert!(far < 15.0, "{far} km");
        let mead = geo_to_render(latlon_to_geo(36.15, -114.4)).0;
        let table = shipped_same_water();
        let node = |l: &&LakePoint| km_between(mead, table.lattice.dir(l.node).0);
        let lake = table
            .lakes
            .iter()
            .min_by(|a, b| node(a).total_cmp(&node(b)));
        let in_1929 = table.bit(YearsBp(97.0)).expect("the stop at 1929");
        assert!(lake.is_some_and(|l| l.reservoir && l.stops & in_1929 == 0));
    }

    #[test]
    fn the_table_survives_its_file() {
        let mut t = table(
            vec![river(20, 20, 1, 0b011), river(63, 63, 300, 0b101)],
            vec![lake(3, 4, 0b111), lake(5, 4, 0b001)],
        );
        t.lakes[1].reservoir = true;
        let (east, _) = level_axes(t.rivers[0].at);
        t.rivers[0].at = (t.rivers[0].at + east * 7.0 / EARTH_RADIUS_KM).normalize();
        let back = SameWater::parse(&t.to_bytes()).unwrap();
        assert_eq!((back.stops, back.lakes), (t.stops.clone(), t.lakes.clone()));
        for (a, b) in back.rivers.iter().zip(&t.rivers) {
            assert_eq!((a.node, a.river, a.stops), (b.node, b.river, b.stops));
            assert!(km_between(a.at, b.at) < 0.3);
        }
        let bytes = t.to_bytes();
        assert!(SameWater::parse(&bytes[..bytes.len() - 1]).is_err());
        assert!(SameWater::parse(b"TFWATER0").is_err());
    }

    #[test]
    fn the_covered_stops_fit_their_bits() {
        let stops = covered_stops();
        assert!(stops.len() <= StopSet::BITS as usize, "{}", stops.len());
        assert_eq!(stops[0], NOW);
        assert_eq!(stops.last(), Some(&OLDEST));
    }

    #[test]
    fn the_same_river_has_one_number_in_both_tables() {
        let ids = river_ids();
        let numbers = |table: &[TodayRiver], ids: &[u32], p: (f64, f64)| {
            let p = unit(p);
            let near = table
                .iter()
                .zip(ids)
                .filter(|(r, _)| along(r).iter().any(|q| km_between(p, *q) < MATCH_STEP_KM));
            near.map(|(_, &id)| id).collect::<HashSet<u32>>()
        };
        for (name, p) in [
            ("the Nile at Luxor", (25.7, 32.63)),
            ("the Rhine at Cologne", (50.94, 6.965)),
            ("the Mississippi at Memphis", (35.14, -90.08)),
            ("the Danube at Budapest", (47.5, 19.05)),
        ] {
            let now = numbers(shipped_today_rivers(), &ids.hybrid, p);
            let then = numbers(historical_rivers(), &ids.historical, p);
            assert!(!now.is_disjoint(&then), "{name}: {now:?} {then:?}");
        }
        // Two great rivers are never one.
        let nile = numbers(shipped_today_rivers(), &ids.hybrid, (25.7, 32.63));
        let rhine = numbers(shipped_today_rivers(), &ids.hybrid, (50.94, 6.965));
        assert!(nile.is_disjoint(&rhine));
    }

    #[test]
    fn the_bake_gathers_each_stops_deep_rivers_and_lakes() {
        use crate::hydrology::Down;
        use crate::testkit::{RiverChain, dir, river_hydro};

        let lattice = lattice();
        // Every course a river of its own: which pieces join is `river_ids`' affair.
        let mut numbers = 1..;
        let mut each = |n: usize| numbers.by_ref().take(n).collect();
        let ids = RiverIds {
            hybrid: each(shipped_today_rivers().len()),
            historical: each(historical_rivers().len()),
            past: each(shipped_past_rivers().len()),
        };
        // A mapped course long enough to have a node for a river and one for a lake.
        let (id, course) = numbered_courses(&ids, NOW)
            .into_iter()
            .map(|(id, course)| (id, today_river_nodes(&lattice, &course)))
            .find(|(_, nodes)| nodes.len() >= 3)
            .unwrap();
        let (deep_mapped, filled) = (course[0], course[2]);
        // The middle of the Pacific, where no map has a river.
        let deep_unmapped = lattice.nearest(dir(0.0, -140.0));
        let shallow = lattice.nearest(dir(-20.0, -120.0));
        let lone_lake = lattice.nearest(dir(-40.0, -120.0));

        let deep = deep_discharge_m3s() as f32;
        let chain = |node: u32, q: f32| RiverChain {
            nodes: vec![node],
            q: vec![q],
            bed: vec![10.0],
            end: Down::Sink(
                lattice
                    .neighbours(node)
                    .into_iter()
                    .flatten()
                    .next()
                    .unwrap(),
            ),
        };
        let pass = |age: YearsBp| {
            let mut hydro = river_hydro(
                lattice,
                &[
                    chain(deep_mapped, 2.0 * deep),
                    chain(deep_unmapped, 2.0 * deep),
                    chain(shallow, 0.5 * deep),
                ],
                vec![],
            )
            .with_lake_nodes(&[(filled, 0), (lone_lake, 1)]);
            hydro.age = age;
            hydro
        };

        let mut bake = Bake::new(ids);
        let stops = covered_stops();
        bake.add(&pass(stops[0]));
        bake.add(&pass(YearsBp(OLDEST.0 * 10.0)));
        let one =
            |bake: &Bake, node: u32, river: u32| bake.rivers.get(&(node, river)).map(|r| r.stops);
        assert_eq!(one(&bake, deep_mapped, id), Some(0b1));
        assert_eq!(one(&bake, filled, id), Some(0b1), "a lake on its course");
        assert_eq!(one(&bake, deep_unmapped, UNMAPPED), Some(0b1));
        assert_eq!(one(&bake, deep_mapped, UNMAPPED), None, "it has its number");
        assert!(bake.rivers.keys().all(|&(node, _)| node != shallow));

        bake.add(&pass(stops[1]));
        assert_eq!(one(&bake, deep_unmapped, UNMAPPED), Some(0b11));

        let table = bake.finish();
        assert_eq!(table.lattice.n, N, "the pass's own lattice");
        let lakes: Vec<_> = table.lakes.iter().map(|l| (l.node, l.stops)).collect();
        let mut expected = vec![(filled, 0b11), (lone_lake, 0b11)];
        expected.sort_unstable();
        assert_eq!(lakes, expected);
        assert!(
            table
                .rivers
                .iter()
                .any(|r| r.node == deep_mapped && r.river != UNMAPPED)
        );
    }
}
