//! The world's great waterfalls: the surveyed ground round each brink, the river above and below
//! it, and the sheets of water between.
//!
//! `data/terrain/falls.bin` (tools/bakers/falls) holds, per falls, the rasters the generator lays
//! into a region ([`crate::region::falls_ground`]) and the curtains the shell hangs over their
//! cliffs. A falls that has worn its way upstream keeps one [`Phase`] for each stretch of dates its
//! brink stood somewhere else: Niagara's stood 7 km down its gorge 12,000 years ago.
//!
//! The file: `TFFL`, the length of a JSON header, the header ([`Table`]), then zstd frames, so that
//! only the falls a region holds are unpacked.

pub mod made;

use std::sync::OnceLock;

use serde::Deserialize;

use self::made::{Land, Made};
use crate::deep_time::YearsBp;
use crate::geo::{EARTH_RADIUS_KM, RenderDir, geo_to_render, latlon_to_geo};
use crate::region::falls_ground::{FallsPatch, NodeWater};
use crate::region::frame::FrameBasis;
use crate::region::grid::RegionGrid;
use crate::table_read::{Fault, ReadError, inflated};

/// The shipped falls.
pub fn falls_bin() -> &'static [u8] {
    crate::packed::packed_bytes!("terrain/falls.bin")
}

/// See `sink_under_brinks`.
const UNDER_LEVEL_M: f32 = 3.0;
/// The deepest (m) a river stands over the nodes at its edge under a brink. Water further over a
/// node there is the river above's.
const FOOT_DEEPEST_M: f32 = 5.0;

/// How far (m) a sheet goes on under what it falls on...
const SHEET_SET_IN_M: f32 = 0.6;
/// ...how far down it is followed to get there, in what steps, and how far out a step takes it at
/// the most.
const SHEET_LONGER_M: f32 = 40.0;
const SHEET_STEP_M: f32 = 0.2;
const SHEET_LEAN: f32 = 0.4;

/// How many of a survey's edge nodes apart its heights are held against the region's.
const EDGE_STRIDE: usize = 5;

/// The points down a curtain's column.
pub const PROFILE_POINTS: usize = 12;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    profile_points: usize,
    height_step_m: f32,
    /// Each frame's place after the header and its length.
    frames: Vec<[usize; 2]>,
    falls: Vec<Falls>,
}

/// One of the great waterfalls.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Falls {
    pub id: String,
    pub name: String,
    /// The middle of today's brink.
    pub lat: f64,
    pub lon: f64,
    /// The river has fallen here since this long ago.
    pub to_age_years: f64,
    /// The river's cited mean flow over the brink (m³/s) before anyone took it away
    /// ([`Self::flow_at`]); a seasonal river's, in its flood.
    pub flow_m3s: f32,
    pub sources: String,
    pub patches: Vec<Patch>,
    /// Youngest first.
    phases: Vec<Phase>,
    ground: usize,
    curtains: usize,
    #[serde(default)]
    changes: Option<usize>,
    /// What a listed falls is made from in each of its phases ([`made`]), in place of the frames.
    #[serde(skip)]
    made: Vec<Made>,
}

/// One raster's frame: a centre, a turn, and its nodes' step and number.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    lat: f64,
    lon: f64,
    /// The angle of +u from east toward south.
    yaw_deg: f64,
    pub step_m: f32,
    pub(crate) shoulder_m: f32,
    pub base_m: f32,
    pub(crate) columns: u32,
    pub(crate) rows: u32,
}

/// The ground and the curtains up to an age: what they change of the phase before.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Phase {
    to_age_years: f64,
    changes: Vec<Change>,
    curtains: Vec<CurtainRun>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    patch: usize,
    runs: usize,
    nodes: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CurtainRun {
    patch: usize,
    columns: usize,
}

/// A sheet of falling water along a stretch of brink.
#[derive(Clone, Debug, PartialEq)]
pub struct Curtain {
    /// Which of the falls' patches it hangs over.
    pub patch: usize,
    pub columns: Vec<Column>,
}

/// The way the water falls from one point of the brink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    /// The point, along the patch's u and v (m).
    pub brink: [f32; 2],
    /// The unit way it leaves, along u and v.
    pub out: [f32; 2],
    /// How far out (m) and how high over the patch's base (m) it is, from just upstream of the
    /// brink to its foot.
    pub profile: [[f32; 2]; PROFILE_POINTS],
}

impl Column {
    /// A point of its profile in the patch's own axes and its height over the patch's base.
    pub fn point(&self, k: usize) -> [f32; 3] {
        let [s, y] = self.profile[k];
        [
            self.brink[0] + self.out[0] * s,
            y,
            self.brink[1] + self.out[1] * s,
        ]
    }

    pub fn drop_m(&self) -> f32 {
        self.profile[0][1] - self.profile[PROFILE_POINTS - 1][1]
    }
}

impl Curtain {
    /// Lets each column down into the water or the ground drawn under it in `patch`, the one it
    /// hangs over: the survey ends some metres over them.
    fn land(&mut self, patch: &FallsPatch) {
        let last = self.columns.len() - 1;
        let survey = self.columns.clone();
        for (k, column) in self.columns.iter_mut().enumerate() {
            let sides = [&survey[k.saturating_sub(1)], &survey[(k + 1).min(last)]];
            // The lowest thing under it and halfway to the columns beside it.
            let under = |s: f32| {
                let own = survey[k].out_at(s);
                sides
                    .map(|c| c.out_at(s))
                    .map(|side| [0.5 * (own[0] + side[0]), 0.5 * (own[1] + side[1])])
                    .into_iter()
                    .map(|[u, v]| patch.surface_m(u, v))
                    .fold(patch.surface_m(own[0], own[1]), f32::min)
            };
            column.let_down(under);
        }
        for k in 0..last {
            let feet = [k, k + 1].map(|k| self.columns[k].point(PROFILE_POINTS - 1));
            let short = [0.25, 0.5, 0.75]
                .map(|t| std::array::from_fn(|a| feet[0][a] + t * (feet[1][a] - feet[0][a])))
                .map(|[u, y, v]: [f32; 3]| y - patch.surface_m(u, v) + SHEET_SET_IN_M)
                .into_iter()
                .fold(0.0, f32::max);
            for column in &mut self.columns[k..=k + 1] {
                column.profile[PROFILE_POINTS - 1][1] -= short;
            }
        }
    }
}

impl Column {
    /// The point `s` metres out from its brink, along the patch's u and v.
    fn out_at(&self, s: f32) -> [f32; 2] {
        [0, 1].map(|a| self.brink[a] + self.out[a] * s)
    }

    /// Moves its foot on the way it falls until it is [`SHEET_SET_IN_M`] below `under`, the height
    /// of what lies `s` metres out.
    fn let_down(&mut self, under: impl Fn(f32) -> f32) {
        let [before, [s, y]] = [PROFILE_POINTS - 2, PROFILE_POINTS - 1].map(|k| self.profile[k]);
        let lean = ((s - before[0]) / (before[1] - y).max(0.1)).clamp(0.0, SHEET_LEAN);
        let steps = (SHEET_LONGER_M / SHEET_STEP_M) as usize;
        let foot = (0..=steps)
            .map(|n| n as f32 * SHEET_STEP_M)
            .map(|down| [s + lean * down, y - down])
            .find(|&[s, y]| y <= under(s) - SHEET_SET_IN_M);
        if let Some(foot) = foot {
            self.profile[PROFILE_POINTS - 1] = foot;
        }
    }
}

/// Every falls, in the table's order.
pub fn all() -> &'static [Falls] {
    &table().falls
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let (mut table, _) = parse(falls_bin()).unwrap_or_else(|e| panic!("falls.bin: {e}"));
        let listed = made::parse(made::LISTED_FALLS_JSON);
        table.falls.extend(listed.expect("the listed falls parse"));
        table
    })
}

/// The header and where the frames start.
fn parse(bytes: &[u8]) -> Result<(Table, usize), ReadError> {
    let (length, rest) = bytes
        .strip_prefix(b"TFFL")
        .and_then(|b| b.split_first_chunk::<4>())
        .ok_or(Fault::Header("TFFL"))?;
    let length = u32::from_le_bytes(*length) as usize;
    let head = rest
        .get(..length)
        .ok_or(Fault::Truncated { at: 8 + length })?;
    let table: Table = serde_json::from_slice(head)?;
    if table.profile_points != PROFILE_POINTS {
        return Err(Fault::rule("columns of another number of points").into());
    }
    let start = 8 + length;
    let end = table.frames.iter().map(|[at, n]| at + n).max().unwrap_or(0);
    if start + end != bytes.len() {
        return Err(Fault::Length {
            found: bytes.len(),
            expected: start + end,
        }
        .into());
    }
    for f in &table.falls {
        f.check(table.frames.len()).map_err(|e| e.at(&f.id))?;
    }
    Ok((table, start))
}

fn frame(k: usize) -> Vec<u8> {
    let bytes = falls_bin();
    let head = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let [at, length] = table().frames[k];
    let start = 8 + head as usize + at;
    inflated(&bytes[start..start + length]).unwrap_or_else(|e| panic!("falls.bin: {e:?}"))
}

/// A frame's bytes, read front to back.
pub(crate) struct Bytes<'a>(pub(crate) &'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        head
    }

    fn u32s(&mut self, n: usize) -> Vec<u32> {
        let (words, _) = self.take(4 * n).as_chunks::<4>();
        words.iter().map(|b| u32::from_le_bytes(*b)).collect()
    }

    fn i16(&mut self) -> i16 {
        let b = self.take(2);
        i16::from_le_bytes([b[0], b[1]])
    }

    fn u16(&mut self) -> u16 {
        self.i16() as u16
    }

    /// `n` signed differences of 16 bits, zigzag, their low bytes before their high ones.
    pub(crate) fn differences(&mut self, n: usize) -> Vec<u16> {
        let (low, high) = (self.take(n), self.take(n));
        low.iter()
            .zip(high)
            .map(|(&l, &h)| {
                let z = u16::from_le_bytes([l, h]);
                (z >> 1) ^ (z & 1).wrapping_neg()
            })
            .collect()
    }

    /// `n` nodes: heights, levels, ways and speeds, the first two undone by `undo`.
    fn nodes(
        &mut self,
        n: usize,
        step_m: f32,
        base_m: f32,
        undo: impl Fn(&mut [u16]),
    ) -> Vec<[f32; 2]> {
        let mut heights = self.differences(n);
        undo(&mut heights);
        let mut levels = self.differences(n);
        undo(&mut levels);
        let (ways, speeds) = (self.take(n), self.take(n));
        (0..n)
            .map(|k| {
                let water = NodeWater {
                    level_m: f32::from(levels[k]) * step_m,
                    way: ways[k] & 63,
                    speed_mps: speeds[k],
                    shown: ways[k] >> 6 == 1,
                };
                [base_m + f32::from(heights[k]) * step_m, water.pack()]
            })
            .collect()
    }
}

/// Marks the dry nodes of `p` that lie under a brink the baker left out: more than `UNDER_LEVEL_M`
/// below the river at a node beside them, and on down the cliff. Else the water of the nodes above
/// stands over them as deep as the cliff is high.
fn sink_under_brinks(p: &mut FallsPatch) {
    let (columns, rows) = (p.columns as usize, p.rows as usize);
    let shown = |node: &[f32; 2]| Some(NodeWater::unpack(node[1])).filter(|w| w.shown);
    let mut todo: Vec<usize> = (0..p.nodes.len())
        .filter(|&k| shown(&p.nodes[k]).is_some())
        .collect();
    while let Some(k) = todo.pop() {
        let Some(water) = shown(&p.nodes[k]) else {
            continue;
        };
        let lowest = match water.speed_mps {
            0 => water.blended_m(p.nodes[k][0] - p.base_m),
            _ => water.level_m - UNDER_LEVEL_M,
        };
        let (i, j) = (k % columns, k / columns);
        for j in j.saturating_sub(1)..=(j + 1).min(rows - 1) {
            for i in i.saturating_sub(1)..=(i + 1).min(columns - 1) {
                let node = &mut p.nodes[j * columns + i];
                let water = NodeWater::unpack(node[1]);
                if !water.shown && node[0] - p.base_m < lowest {
                    let under = NodeWater {
                        speed_mps: 0,
                        shown: true,
                        ..water
                    };
                    node[1] = under.pack();
                    todo.push(j * columns + i);
                }
            }
        }
    }
}

/// Brings the river below each brink of `p` in to the cliff. The baker leaves every node beside a
/// brink out of both rivers, those too that the lower one reaches: rock showed between it and the
/// falling water. Such a node takes the lower river's level, over its ground
/// ([`NodeWater::is_pool`]); the others' own lie under theirs.
fn pool_under_brinks(p: &mut FallsPatch) {
    let (columns, rows) = (p.columns as usize, p.rows as usize);
    let (heights, waters): (Vec<f32>, Vec<NodeWater>) = (p.nodes.iter())
        .map(|n| (n[0] - p.base_m, NodeWater::unpack(n[1])))
        .unzip();
    let beside = |k: usize| {
        let (i, j) = (k % columns, k / columns);
        (j.saturating_sub(1)..=(j + 1).min(rows - 1)).flat_map(move |j| {
            (i.saturating_sub(1)..=(i + 1).min(columns - 1)).map(move |i| j * columns + i)
        })
    };
    let runs = |k: usize| waters[k].shown && waters[k].speed_mps > 0;
    let is_under = |k: usize| waters[k].shown && waters[k].speed_mps == 0;
    // Water that stands at a brink of its own is the river above.
    let at_brink =
        |k: usize, level: f32| beside(k).any(|n| !runs(n) && heights[n] < level - FOOT_DEEPEST_M);
    let mut levels: Vec<Option<f32>> = vec![None; heights.len()];
    let mut todo: Vec<(usize, f32)> = (0..heights.len())
        .filter(|&k| runs(k) && waters[k].level_m > heights[k])
        .filter(|&k| beside(k).any(is_under) && !at_brink(k, waters[k].level_m))
        .map(|k| (k, waters[k].level_m))
        .collect();
    // The lowest river to reach a node has it.
    todo.sort_by(|a, b| b.1.total_cmp(&a.1));
    while let Some((k, level)) = todo.pop() {
        for n in beside(k) {
            let reached = is_under(n) && levels[n].is_none() && heights[n] < level;
            if reached && !at_brink(n, level) {
                levels[n] = Some(level);
                todo.push((n, level));
            }
        }
    }
    for k in (0..heights.len()).filter(|&k| is_under(k)) {
        let level_m = levels[k].unwrap_or_else(|| waters[k].blended_m(heights[k]));
        p.nodes[k][1] = NodeWater {
            level_m,
            ..waters[k]
        }
        .pack();
    }
}

/// Each value foretold by its left, upper and upper-left neighbours.
pub(crate) fn undo_planar(columns: usize) -> impl Fn(&mut [u16]) {
    move |v| {
        for k in 0..v.len() {
            let left = if k % columns > 0 { v[k - 1] } else { 0 };
            let up = if k >= columns { v[k - columns] } else { 0 };
            let corner = if k % columns > 0 && k >= columns {
                v[k - columns - 1]
            } else {
                0
            };
            v[k] = v[k]
                .wrapping_add(left)
                .wrapping_add(up)
                .wrapping_sub(corner);
        }
    }
}

fn undo_running(v: &mut [u16]) {
    let mut last = 0u16;
    for v in v {
        last = last.wrapping_add(*v);
        *v = last;
    }
}

impl Patch {
    pub(crate) fn nodes(&self) -> usize {
        self.columns as usize * self.rows as usize
    }

    /// How far (m) from its centre it reaches.
    pub fn reach_m(&self) -> f64 {
        let half = |n: u32| 0.5 * f64::from(n - 1) * f64::from(self.step_m);
        half(self.columns).hypot(half(self.rows))
    }

    /// The latitude and longitude of a point along its u and v (m).
    fn latlon(&self, u: f32, v: f32) -> [f64; 2] {
        let (sin, cos) = self.yaw_deg.to_radians().sin_cos();
        let (u, v) = (f64::from(u), f64::from(v));
        let degrees = |m: f64| (m / (EARTH_RADIUS_KM * 1000.0)).to_degrees();
        [
            self.lat - degrees(u * sin + v * cos),
            self.lon + degrees(u * cos - v * sin) / self.lat.to_radians().cos(),
        ]
    }

    /// Where its centre lies in a region, and the angle of its +u from the region's +x toward +z;
    /// `None` on the other side of the globe.
    pub fn place(&self, basis: &FrameBasis) -> Option<([f64; 2], f64)> {
        let at = |lat: f64, lon: f64| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
        let (x, z) = at(self.lat, self.lon)?;
        // The region's north and the patch's own differ by the meridians' turn between them.
        let (nx, nz) = at(self.lat + 0.01, self.lon)?;
        let north = (nx - x).atan2(-(nz - z));
        Some(([x, z], self.yaw_deg.to_radians() + north))
    }

    /// It in a region, with its nodes.
    fn laid(&self, basis: &FrameBasis, nodes: Vec<[f32; 2]>) -> Option<FallsPatch> {
        let (centre, yaw) = self.place(basis)?;
        Some(FallsPatch {
            centre: centre.map(|m| m as f32),
            yaw_rad: yaw as f32,
            step_m: self.step_m,
            shoulder_m: self.shoulder_m,
            base_m: self.base_m,
            columns: self.columns,
            rows: self.rows,
            land: false,
            nodes,
        })
    }
}

impl Falls {
    fn check(&self, frames: usize) -> Result<(), Fault> {
        if self.patches.is_empty() || self.patches.iter().any(|p| p.columns < 2 || p.rows < 2) {
            return Err(Fault::rule("a patch without nodes"));
        }
        if !self
            .phases
            .is_sorted_by(|a, b| a.to_age_years < b.to_age_years)
            || self
                .phases
                .last()
                .is_none_or(|p| p.to_age_years < self.to_age_years)
        {
            return Err(Fault::Order("phases"));
        }
        let patches = self.patches.len();
        let known = self.phases.iter().all(|p| {
            p.changes.iter().all(|c| c.patch < patches)
                && p.curtains.iter().all(|c| c.patch < patches)
        });
        let in_file = self
            .ground
            .max(self.curtains)
            .max(self.changes.unwrap_or(0))
            < frames;
        if !known || !in_file {
            return Err(Fault::rule("a patch or a frame that is not there"));
        }
        Ok(())
    }

    /// The phase it is in at an age; `None` before the river fell here.
    fn phase(&self, age: YearsBp) -> Option<usize> {
        if age.0 > self.to_age_years {
            return None;
        }
        self.phases.iter().position(|p| age.0 <= p.to_age_years)
    }

    /// What a listed falls is made from at an age: `None` for any other, or before it fell.
    fn made_at(&self, age: YearsBp) -> Option<&Made> {
        self.made.get(self.phase(age)?)
    }

    /// The river's mean flow over the brink (m³/s) at an age: a power station may have taken it.
    pub fn flow_at(&self, age: YearsBp) -> f32 {
        self.made_at(age).map_or(self.flow_m3s, |m| m.flow_m3s)
    }

    /// Its ground at an age, laid out in a region: `None` before the river fell here or where the
    /// region doesn't reach it. `moved_m` is how far the region's ground stands over today's there,
    /// of the places and heights it is given.
    pub fn ground(
        &self,
        age: YearsBp,
        basis: &FrameBasis,
        land: &impl Land,
        moved_m: impl Fn(&[([f32; 2], f32)]) -> f32,
    ) -> Option<Vec<FallsPatch>> {
        self.phase(age)?;
        if let Some(made) = self.made_at(age) {
            let around: Vec<([f32; 2], f32)> = (made.around(self.lat, self.lon))
                .filter_map(|([lat, lon], h)| {
                    let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                    Some(([x as f32, z as f32], h))
                })
                .collect();
            let bare = self.patches[0].laid(basis, Vec::new())?;
            let mut laid = made.ground(bare, land, moved_m(&around));
            sink_under_brinks(&mut laid);
            pool_under_brinks(&mut laid);
            return Some(vec![laid]);
        }
        let mut laid = self.surveyed(age, basis)?;
        let edges: Vec<_> = (laid.iter())
            .flat_map(|p| p.edge_nodes(EDGE_STRIDE))
            .collect();
        let moved = moved_m(&edges);
        for p in &mut laid {
            p.raise(moved);
        }
        Some(laid)
    }

    fn surveyed(&self, age: YearsBp, basis: &FrameBasis) -> Option<Vec<FallsPatch>> {
        let phase = self.phase(age)?;
        let step = table().height_step_m;
        let raw = frame(self.ground);
        let mut bytes = Bytes(&raw);
        let mut out = Vec::with_capacity(self.patches.len());
        for p in &self.patches {
            let nodes = bytes.nodes(p.nodes(), step, p.base_m, undo_planar(p.columns as usize));
            out.push(p.laid(basis, nodes)?);
        }
        if let Some(changes) = self.changes {
            let raw = frame(changes);
            let mut bytes = Bytes(&raw);
            for c in self.phases[..=phase].iter().flat_map(|p| &p.changes) {
                let (starts, lengths) = (bytes.u32s(c.runs), bytes.u32s(c.runs));
                let nodes = bytes.nodes(c.nodes, step, self.patches[c.patch].base_m, undo_running);
                let mut nodes = nodes.into_iter();
                for (start, length) in starts.into_iter().zip(lengths) {
                    let run = start as usize..(start + length) as usize;
                    for (node, new) in out[c.patch].nodes[run].iter_mut().zip(&mut nodes) {
                        *node = new;
                    }
                }
            }
        }
        for p in &mut out {
            sink_under_brinks(p);
            pool_under_brinks(p);
        }
        Some(out)
    }

    /// Where it has stood, youngest first.
    fn sites(&'static self) -> Vec<Site> {
        let mut younger = 0.0;
        let mut out = Vec::with_capacity(self.phases.len());
        for phase in &self.phases {
            let older = phase.to_age_years.min(self.to_age_years);
            let curtains = self.curtains(YearsBp(older));
            let widest = curtains.iter().max_by_key(|c| c.columns.len());
            if let Some(c) = widest {
                let middle = &c.columns[c.columns.len() / 2];
                let [u, _, v] = middle.point(1);
                let brinks = c.columns.windows(2);
                let width_m = brinks
                    .map(|w| {
                        let [a, b] = [w[0].brink, w[1].brink];
                        f64::from((a[0] - b[0]).hypot(a[1] - b[1]))
                    })
                    .sum();
                out.push(Site {
                    falls: self,
                    older,
                    younger,
                    at: self.patches[c.patch].latlon(u, v),
                    width_m,
                    drop_m: f64::from(middle.drop_m()),
                });
            }
            younger = older;
        }
        out
    }

    /// The sheets of water it falls in at an age.
    pub fn curtains(&self, age: YearsBp) -> Vec<Curtain> {
        let Some(phase) = self.phase(age) else {
            return Vec::new();
        };
        if let Some(made) = self.made.get(phase) {
            return made.curtains(&self.patches[0]);
        }
        let step = table().height_step_m;
        let raw = frame(self.curtains);
        let before: usize = self.phases[..phase]
            .iter()
            .flat_map(|p| &p.curtains)
            .map(|c| c.columns)
            .sum();
        let mut bytes = Bytes(&raw[before * COLUMN_BYTES..]);
        let runs = self.phases[phase].curtains.iter();
        runs.map(|c| Curtain {
            patch: c.patch,
            columns: (0..c.columns).map(|_| column(&mut bytes, step)).collect(),
        })
        .collect()
    }
}

/// A column in the file: its brink in eighths of a metre, the way out in ten-thousandths of a
/// radian, and its points' centimetres out and heights.
const COLUMN_BYTES: usize = 6 + 4 * PROFILE_POINTS;

fn column(bytes: &mut Bytes, step: f32) -> Column {
    let brink = [bytes.i16(), bytes.i16()].map(|m| f32::from(m) / 8.0);
    let (sin, cos) = (f32::from(bytes.i16()) * 1e-4).sin_cos();
    Column {
        brink,
        out: [cos, sin],
        profile: std::array::from_fn(|_| {
            [f32::from(bytes.i16()) * 0.01, f32::from(bytes.u16()) * step]
        }),
    }
}

/// Where a falls stands for a stretch of dates: what the globe marks and the captions name.
#[derive(Debug)]
pub struct Site {
    pub falls: &'static Falls,
    /// The dates (years ago) it stands here, from the older to just after the younger.
    older: f64,
    younger: f64,
    /// The middle of its widest sheet's brink: latitude and longitude.
    pub at: [f64; 2],
    /// How wide that sheet is along its brink, and how far it falls (m).
    pub width_m: f64,
    pub drop_m: f64,
}

/// Within this (m) of the middle of its brink the fly is at a falls.
pub const AT_FALLS_M: f64 = 3_000.0;

/// The falls that stand at an age.
pub fn sites(age: YearsBp) -> impl Iterator<Item = &'static Site> {
    static SITES: OnceLock<Vec<Site>> = OnceLock::new();
    let sites = SITES.get_or_init(|| all().iter().flat_map(Falls::sites).collect());
    sites
        .iter()
        .filter(move |s| age.0 <= s.older && (age.0 > s.younger || s.younger == 0.0))
}

/// The falls the fly is at at an age, with how far (m) its brink's middle is.
pub fn near(dir: RenderDir, age: YearsBp) -> impl Iterator<Item = (&'static Site, f64)> {
    sites(age).filter_map(move |site| {
        let there = geo_to_render(latlon_to_geo(site.at[0], site.at[1]));
        let away_m = (dir.0 - there.0).length() * EARTH_RADIUS_KM * 1000.0;
        (away_m <= AT_FALLS_M).then_some((site, away_m))
    })
}

impl Site {
    /// Its name, and how far its edge has still to wear back to where it is today.
    pub fn caption(&self) -> String {
        let [here, now] = [self.at, [self.falls.lat, self.falls.lon]]
            .map(|[lat, lon]| geo_to_render(latlon_to_geo(lat, lon)).0);
        let km = (here - now).length() * EARTH_RADIUS_KM;
        let name = &self.falls.name;
        if self.younger < 100.0 || km < 0.25 {
            name.clone()
        } else if km < 0.95 {
            format!(
                "{name} · {:.0} m downstream of today's",
                (km * 20.0).round() * 50.0
            )
        } else {
            format!("{name} · {km:.0} km downstream of today's")
        }
    }
}

/// A falls as it stands in a region.
#[derive(Debug)]
pub struct Standing {
    pub falls: &'static Falls,
    /// How much water falls there (m³/s).
    pub flow_m3s: f32,
    /// Its sheets, `patch` counting among the region's own patches.
    pub curtains: Vec<Curtain>,
}

/// The falls whose ground the generator laid into a region.
pub fn standing(grid: &RegionGrid) -> Vec<Standing> {
    let laid = grid.inner.falls().patches();
    let basis = grid.spec.frame().basis();
    let mut first = 0;
    let mut out = Vec::new();
    for falls in all() {
        // The generator lays each falls' patches together, in the table's order.
        let here = laid.get(first).is_some_and(|p| {
            falls.patches[0].place(&basis).is_some_and(|(c, _)| {
                (c[0] as f32 - p.centre[0]).hypot(c[1] as f32 - p.centre[1]) < 1.0
            })
        });
        if !here {
            continue;
        }
        let mut curtains = falls.curtains(grid.spec.snapshot);
        for c in &mut curtains {
            c.patch += first;
            c.land(&laid[c.patch]);
        }
        out.push(Standing {
            falls,
            flow_m3s: falls.flow_at(grid.spec.snapshot),
            curtains,
        });
        first += falls.patches.len();
    }
    out
}

/// Where a sheet's foot throws up mist: a stretch of it at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MistSource {
    /// Which of the falls' patches it lies in.
    pub patch: usize,
    /// The foot's place along the patch's u and v, and its height over the patch's base (m).
    pub foot: [f32; 3],
    /// The way the water leaves the brink.
    pub out: [f32; 2],
    /// How wide a stretch it stands for, and how far the water fell to it (m).
    pub width_m: f32,
    pub drop_m: f32,
}

/// The curtains' feet in stretches of about `every_m`.
pub fn mist_sources(curtains: &[Curtain], every_m: f32) -> Vec<MistSource> {
    let mut out = Vec::new();
    for c in curtains {
        let feet: Vec<[f32; 3]> = c
            .columns
            .iter()
            .map(|c| c.point(PROFILE_POINTS - 1))
            .collect();
        let width: f32 = feet
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]))
            .sum();
        let count = (width / every_m).round().max(1.0) as usize;
        for k in 0..count {
            let part = k * c.columns.len() / count..(k + 1) * c.columns.len() / count;
            if part.is_empty() {
                continue;
            }
            let n = part.len() as f32;
            let mean = |f: &dyn Fn(usize) -> f32| part.clone().map(f).sum::<f32>() / n;
            let drop_m = mean(&|i| c.columns[i].drop_m());
            out.push(MistSource {
                patch: c.patch,
                foot: std::array::from_fn(|a| mean(&|i| feet[i][a])),
                out: std::array::from_fn(|a| mean(&|i| c.columns[i].out[a])),
                width_m: (width / count as f32).max(4.0),
                drop_m,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests;
