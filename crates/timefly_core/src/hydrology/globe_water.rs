//! The era's rivers and lakes as the globe draws them (Plan B step 4): the continental water
//! pass ([`EraHydrology`]), already computed and cached per era for the regions, packed for
//! `globe.wesl`.
//!
//! **Lakes** ([`GlobeWater::lake_levels`]): one level per lattice node, laid out as the cube
//! texels of a cube map of the lattice's size (face-major, then row, then column, so node
//! `face·n² + row·n + col` is texel `(face, col, row)`), [`NO_LAKE_M`] off every lake. The shader
//! gathers the four texels a bilinear sample reads and keeps the highest level, as
//! [`EraHydrology::lake_tap`] picks the highest-level lake among its taps; water shows where the
//! globe's detailed ground lies below that level, raised inside the footprint and lowered past
//! it by the detail noise's reach so the shore follows the ground, not the lattice's cells.
//!
//! **Rivers** ([`GlobeWater::points`], [`GlobeWater::index`]): every river node carrying at
//! least [`APRON_RIVER_MIN_DISCHARGE_M3S`] (what a region's apron draws) joins its receiver, and
//! the last node of a river joins the lattice node it drains into (the sea, a lake, ice or a
//! sink); a river rising beside a lake's exit starts on the exit. The edges form chains between
//! sources, confluences and mouths; each chain is placed at its nodes' anchors on today's
//! courses where it has them (else the lattice node), meandered by midpoint displacement where
//! it has none, smoothed by corner cutting with its ends held, and drawn as capsules
//! [`hydraulic_geometry`] wide.
//! Segments are grouped into runs of [`RIVER_RUN_SEGMENTS`] consecutive points
//! ([`GlobeWater::runs`], each with a bounding cap), and runs are listed per bucket of a coarse
//! cube grid (`bucket_n` per face side, the cube tie rule of [`dir_to_texel`]) for every bucket
//! one of their segments reaches, so a pixel tests only its own bucket's runs, and the
//! segments of a run only where its cap is near (Plan B step 6: a meandered, smoothed river
//! has a segment every few hundred metres, and the Amazon's buckets listed over a thousand).

use bevy_math::DVec3;

use super::params::APRON_RIVER_MIN_DISCHARGE_M3S;
use super::{Down, EraHydrology, HydroGraph, hydraulic_geometry};
use crate::cube::dir_to_texel;
use crate::geo::RenderDir;
use crate::work::Checkpoint;

/// The level of a lattice node on no lake (m): far below any ground, and exact in `f16`.
pub const NO_LAKE_M: f32 = -60_000.0;

/// How far past its half width a river's segment is listed in a bucket (m): the reach of the
/// shader's pixel-wide minimum width and antialiasing beyond the channel, which `globe.wesl`
/// holds within it (`RIVER_BUCKET_MARGIN_M` there), so no river is cut at a bucket's edge; from
/// orbit, where pixels pass a few km, rivers draw thinner and fainter instead. 4 km cut them at
/// the edges of buckets from about 1,500 km up (Plan B step 6).
pub const RIVER_BUCKET_MARGIN_M: f64 = 8_000.0;

/// Lattice spacings per bucket side. Every pixel on land tests each run its bucket lists, so a
/// bucket ~30 km across keeps the list to the few rivers near it: at eight spacings (~90 km) a
/// bucket listed hundreds of runs and the rivers cost the 66 Ma globe 13 ms of a 23 ms frame at
/// 1,500 km on the Mac (Plan B step 6).
pub const RIVER_BUCKET_SPACINGS: u32 = 3;

/// Consecutive points' segments per run: run `r` holds the segments starting at points
/// `RIVER_RUN_SEGMENTS·r` to `RIVER_RUN_SEGMENTS·(r + 1) − 1` (the shader's inner loop; a
/// segment starting at a chain's last point is none).
pub const RIVER_RUN_SEGMENTS: usize = 16;

/// Corner-cutting rounds a chain takes.
pub const RIVER_SMOOTHING_ROUNDS: u32 = 2;

/// Midpoint-displacement levels a run between lattice nodes takes: a river placed on the
/// lattice alone (no anchor on today's courses, so every deep-time river) would otherwise run in
/// straight lines a lattice spacing long, often parallel diagonals.
pub const RIVER_MEANDER_LEVELS: u32 = 3;

/// How far a meander's midpoint moves across its run, at most, as a share of the run's length.
pub const RIVER_MEANDER_SHARE: f64 = 0.22;

/// Lattice nodes, and river nodes, segments or runs, between two of [`GlobeWater::build_sliced`]'s checkpoints:
/// a small part of a millisecond each.
const CHECK_NODES: usize = 4096;
const CHECK_SEGMENTS: usize = 64;

/// The era's water, packed for the globe shader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobeWater {
    /// The lattice size: the lake cube's texels per face side.
    pub lake_n: u32,
    /// Lake level (m, at the era's sea level) per lattice node, [`NO_LAKE_M`] off lakes.
    pub lake_levels: Vec<f32>,
    /// The river buckets per face side.
    pub bucket_n: u32,
    /// `index[b]..index[b + 1]` (for `b < 6·bucket_n²`) bound bucket `b`'s entries, which are
    /// the words `index[k]` at those absolute positions: each the index of a segment's first
    /// point in [`GlobeWater::points`].
    pub index: Vec<u32>,
    /// River points: unit era-frame direction and the channel's half width (m). A negative half
    /// width marks a chain's last point: no segment starts there.
    pub points: Vec<[f32; 4]>,
    /// Each run's bounding cap: its centre (unit era-frame direction) and its reach (m): the
    /// farthest of its segments' points from the centre plus their widest half width, so every
    /// point a run's capsules cover lies within the reach of the centre.
    pub runs: Vec<[f32; 4]>,
}

/// The bucket grid's size for a lattice of `n` nodes per face side: about
/// [`RIVER_BUCKET_SPACINGS`] lattice spacings per bucket, and at least 16 per face side.
pub fn bucket_size(n: u32) -> u32 {
    (n / RIVER_BUCKET_SPACINGS).max(16)
}

/// The bucket of era-frame direction `dir` (face-major, row-major), as `globe.wesl` finds it.
pub fn bucket_of(dir: RenderDir, bucket_n: u32) -> u32 {
    let (face, col, row) = dir_to_texel(dir, bucket_n);
    (face as u32 * bucket_n + row) * bucket_n + col
}

impl GlobeWater {
    /// Packs `hydro`'s lakes and its rivers of at least [`APRON_RIVER_MIN_DISCHARGE_M3S`].
    pub fn build(hydro: &EraHydrology) -> GlobeWater {
        futures_lite::future::block_on(Self::build_sliced(hydro, None, &mut ()))
    }

    /// Packs `hydro`'s lakes (including dated historical lakes when `hydro.data_lakes` and
    /// `year` is supplied) and its rivers of at least [`APRON_RIVER_MIN_DISCHARGE_M3S`].
    pub async fn build_sliced(
        hydro: &EraHydrology,
        year: Option<crate::deep_time::CalendarYear>,
        checkpoint: &mut impl Checkpoint,
    ) -> GlobeWater {
        let lattice = hydro.lattice;
        let n = lattice.n;
        let mut lake_levels = vec![NO_LAKE_M; 6 * n as usize * n as usize];
        for (node, lake) in hydro.lake_footprints() {
            if let Some(l) = hydro.lakes.get(lake as usize) {
                lake_levels[node as usize] = l.level_m;
            }
        }
        if hydro.data_lakes
            && let Some(year) = year
        {
            let band = super::historical_lakes::y_band();
            for (node, slot) in lake_levels.iter_mut().enumerate() {
                if node.is_multiple_of(CHECK_NODES) {
                    checkpoint.checkpoint().await;
                }
                let dir = lattice.dir(node as u32);
                if !band.contains(&dir.0.normalize().y) {
                    continue;
                }
                let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(dir));
                if let Some(level_m) = super::historical_lakes::level_at(lat, lon, year) {
                    *slot = (*slot).max(level_m);
                }
            }
        }
        checkpoint.checkpoint().await;
        let chains = river_chains(hydro, checkpoint).await;
        let mut points: Vec<[f32; 4]> = Vec::new();
        for chain in &chains {
            checkpoint.checkpoint().await;
            let smooth = smooth_chain(&meander(chain), RIVER_SMOOTHING_ROUNDS);
            for (k, (dir, half)) in smooth.iter().enumerate() {
                let last = k + 1 == smooth.len();
                let d = dir.as_vec3();
                let h = *half as f32;
                points.push([d.x, d.y, d.z, if last { -h.max(0.5) } else { h }]);
            }
        }
        let bucket_n = bucket_size(n);
        let index = bucket_index(&points, bucket_n, checkpoint).await;
        checkpoint.checkpoint().await;
        let runs = run_caps(&points, checkpoint).await;
        GlobeWater {
            lake_n: n,
            lake_levels,
            bucket_n,
            index,
            points,
            runs,
        }
    }

    /// The segments of the runs listed in `dir`'s bucket, as `(start, end)` point pairs.
    pub fn segments_near(&self, dir: RenderDir) -> impl Iterator<Item = ([f32; 4], [f32; 4])> + '_ {
        let b = bucket_of(dir, self.bucket_n) as usize;
        let (start, end) = (self.index[b] as usize, self.index[b + 1] as usize);
        self.index[start..end]
            .iter()
            .flat_map(|&r| self.run_segments(r as usize))
    }

    /// Run `r`'s segments, as `(start, end)` point pairs.
    pub fn run_segments(&self, r: usize) -> impl Iterator<Item = ([f32; 4], [f32; 4])> + '_ {
        let first = r * RIVER_RUN_SEGMENTS;
        let last = (first + RIVER_RUN_SEGMENTS).min(self.points.len().saturating_sub(1));
        (first..last)
            .filter(|&s| self.points[s][3] >= 0.0)
            .map(|s| (self.points[s], self.points[s + 1]))
    }

    /// The points' data texture rows: the points, then the runs' caps from
    /// [`GlobeWater::run_base`].
    pub fn point_texels(&self) -> Vec<[f32; 4]> {
        self.points.iter().chain(&self.runs).copied().collect()
    }

    /// Where the runs' caps start in [`GlobeWater::point_texels`].
    pub fn run_base(&self) -> u32 {
        self.points.len() as u32
    }

    /// The lake level at `dir` (era frame): the highest of the four bilinear taps' levels, as
    /// the shader gathers them, or `None` where every tap is off the lakes.
    pub fn lake_level_at(&self, hydro: &EraHydrology, dir: RenderDir) -> Option<f32> {
        hydro
            .lattice
            .taps(dir)
            .iter()
            .map(|&(node, _)| self.lake_levels[node as usize])
            .filter(|&l| l > NO_LAKE_M)
            .reduce(f32::max)
    }

    /// The packed sizes (bytes).
    pub fn bytes(&self) -> usize {
        self.lake_levels.len() * 2
            + self.index.len() * 4
            + (self.points.len() + self.runs.len()) * 16
    }
}

/// Two unit tangents at unit `p`, orthogonal to it and each other.
fn tangent_frame(p: DVec3) -> (DVec3, DVec3) {
    let helper = if p.x.abs() < 0.9 { DVec3::X } else { DVec3::Y };
    let u = p.cross(helper).normalize();
    (u, p.cross(u))
}

fn point_dir(p: [f32; 4]) -> DVec3 {
    DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))
}

/// A chain point: direction, half width (m) and whether it sits on an anchor (today's mapped
/// course), which meandering leaves in place.
type ChainPoint = (DVec3, f64, bool);

/// The river chains: each a run of points from a source, a confluence or the node below a
/// confluence, down to the next confluence or the water it ends in. A source at or next to a
/// lake's exit starts on the lake (its footprint node by the exit, then the exit), so a lake's
/// outflow leaves its shore.
async fn river_chains(
    hydro: &EraHydrology,
    checkpoint: &mut impl Checkpoint,
) -> Vec<Vec<ChainPoint>> {
    let graph = &hydro.rivers;
    let nodes = graph.nodes();
    let min_q = APRON_RIVER_MIN_DISCHARGE_M3S as f32;
    let drawn = |i: u32| nodes[i as usize].discharge_m3s >= min_q;
    let upstream_drawn = |i: u32| graph.upstream(i).iter().filter(|&&u| drawn(u)).count();
    let place = |node: u32| -> ChainPoint {
        match hydro.anchor(node) {
            Some(a) => (a.normalize(), 0.0, true),
            None => (hydro.lattice.dir(node).0.normalize(), 0.0, false),
        }
    };
    let half = |q: f32| f64::from(hydraulic_geometry(q).0) * 0.5;
    let mut exits: Vec<(u32, usize)> = (hydro.lakes.iter().enumerate())
        .map(|(k, l)| (l.exit, k))
        .collect();
    exits.sort_unstable();
    let exit_lake = |v: u32| {
        exits
            .binary_search_by_key(&v, |e| e.0)
            .ok()
            .map(|k| exits[k].1)
    };
    // The exit beside (or at) a source, and the lake's footprint node at or beside the exit
    // (an exit can sit on the rim, a node past the footprint).
    let lake_outlet = |v: u32| -> Option<(u32, Option<u32>)> {
        let neighbours = hydro.lattice.neighbours(v);
        let exit = std::iter::once(v)
            .chain(neighbours.into_iter().flatten())
            .find(|&u| exit_lake(u).is_some())?;
        let lake = exit_lake(exit)?;
        let on_lake = |u: u32| hydro.lake_of(u).is_some_and(|l| usize::from(l) == lake);
        let shore = std::iter::once(exit)
            .chain(hydro.lattice.neighbours(exit).into_iter().flatten())
            .find(|&u| on_lake(u));
        Some((exit, shore))
    };
    let mut chains = Vec::new();
    for i in 0..nodes.len() as u32 {
        if (i as usize).is_multiple_of(CHECK_SEGMENTS) {
            checkpoint.checkpoint().await;
        }
        // A chain starts at every drawn node that is not the single drawn tributary's
        // continuation: a source (no drawn upstream) or a confluence (two or more). A fork's
        // side arm starts its own too: it repeats its head's lattice node right after the head,
        // whose chain goes on down the main arm.
        let ups = upstream_drawn(i);
        let side_arm = i > 0 && nodes[i as usize - 1].node == nodes[i as usize].node;
        if !drawn(i) || (ups == 1 && !side_arm) {
            continue;
        }
        let mut chain = Vec::new();
        let source = nodes[i as usize].node;
        if ups == 0
            && let Some((exit, shore)) = lake_outlet(source)
        {
            let h = half(nodes[i as usize].discharge_m3s);
            for u in shore.into_iter().chain(std::iter::once(exit)) {
                if u != source && chain.last().is_none_or(|p: &ChainPoint| p.0 != place(u).0) {
                    chain.push((place(u).0, h, place(u).2));
                }
            }
        }
        let mut at = i;
        loop {
            let node = &nodes[at as usize];
            let (d, _, anchored) = place(node.node);
            chain.push((d, half(node.discharge_m3s), anchored));
            match node.down {
                Down::River(j) => {
                    if !drawn(j) {
                        break;
                    }
                    if upstream_drawn(j) != 1 {
                        // A confluence: the chain ends on it, and it starts its own.
                        let r = &nodes[j as usize];
                        let (d, _, anchored) = place(r.node);
                        chain.push((d, half(r.discharge_m3s), anchored));
                        break;
                    }
                    at = j;
                }
                Down::Ocean(v) | Down::Lake(_, v) | Down::Ice(v) | Down::Sink(v) => {
                    if v != node.node {
                        let d = hydro.lattice.dir(v).0.normalize();
                        chain.push((d, half(node.discharge_m3s), false));
                    }
                    break;
                }
            }
            if chain.len() > nodes.len() {
                // Defensive: the graph is acyclic by construction.
                break;
            }
        }
        if chain.len() >= 2 {
            chains.push(chain);
        }
    }
    chains
}

/// A value in `[-1, 1]` fixed by the run between `a` and `b` (either way round), so a run
/// meanders the same way every time the era is packed.
fn run_hash(a: DVec3, b: DVec3, level: u32) -> f64 {
    let key = |p: DVec3| {
        let q = (p * 1.0e6).round();
        (q.x as i64 as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((q.y as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
            .wrapping_add((q.z as i64 as u64).wrapping_mul(0x1656_67B1_9E37_79F9))
    };
    let mut h = key(a) ^ key(b) ^ u64::from(level).wrapping_mul(0x2545_F491_4F6C_DD1D);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Midpoint displacement of every run that has an end off the anchors: each level splits the
/// run and moves the new point across it by up to [`RIVER_MEANDER_SHARE`] of its length.
fn meander(chain: &[ChainPoint]) -> Vec<(DVec3, f64)> {
    let mut pts: Vec<ChainPoint> = chain.to_vec();
    for level in 0..RIVER_MEANDER_LEVELS {
        let mut next = Vec::with_capacity(pts.len() * 2);
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            next.push(a);
            if a.2 && b.2 {
                continue;
            }
            let mid = (a.0 + b.0).normalize();
            let across = (b.0 - a.0).cross(mid).normalize_or_zero();
            let shift = run_hash(a.0, b.0, level) * RIVER_MEANDER_SHARE * (b.0 - a.0).length();
            next.push(((mid + across * shift).normalize(), 0.5 * (a.1 + b.1), false));
        }
        next.push(*pts.last().expect("a chain has points"));
        pts = next;
    }
    pts.into_iter().map(|(d, h, _)| (d, h)).collect()
}

/// Chaikin corner cutting, `rounds` times, holding both ends.
fn smooth_chain(chain: &[(DVec3, f64)], rounds: u32) -> Vec<(DVec3, f64)> {
    let mut pts = chain.to_vec();
    for _ in 0..rounds {
        if pts.len() < 3 {
            break;
        }
        let mut next = Vec::with_capacity(pts.len() * 2);
        next.push(pts[0]);
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            next.push((
                (a.0 * 0.75 + b.0 * 0.25).normalize(),
                a.1 * 0.75 + b.1 * 0.25,
            ));
            next.push((
                (a.0 * 0.25 + b.0 * 0.75).normalize(),
                a.1 * 0.25 + b.1 * 0.75,
            ));
        }
        next.push(*pts.last().expect("at least 3 points"));
        // The first and last cut points sit a quarter along the end segments; the held ends
        // replace the cuts nearest them.
        next.remove(1);
        next.remove(next.len() - 2);
        pts = next;
    }
    pts
}

/// Each run's bounding cap ([`GlobeWater::runs`]).
async fn run_caps(points: &[[f32; 4]], checkpoint: &mut impl Checkpoint) -> Vec<[f32; 4]> {
    let runs = points.len().saturating_sub(1).div_ceil(RIVER_RUN_SEGMENTS);
    let mut caps = Vec::with_capacity(runs);
    for r in 0..runs {
        if r.is_multiple_of(CHECK_SEGMENTS) {
            checkpoint.checkpoint().await;
        }
        caps.push(run_cap(points, r));
    }
    caps
}

/// Run `r`'s bounding cap.
fn run_cap(points: &[[f32; 4]], r: usize) -> [f32; 4] {
    let radius_m = crate::geo::EARTH_RADIUS_KM * 1000.0;
    let first = r * RIVER_RUN_SEGMENTS;
    let last = (first + RIVER_RUN_SEGMENTS).min(points.len().saturating_sub(1));
    // Every point a segment of the run touches: the starts, and each segment's end.
    let touched: Vec<[f32; 4]> = (first..last)
        .filter(|&s| points[s][3] >= 0.0)
        .flat_map(|s| [points[s], points[s + 1]])
        .collect();
    if touched.is_empty() {
        // No segment: a cap nothing is near.
        return [0.0, 0.0, 1.0, -1.0];
    }
    let centre = touched
        .iter()
        .map(|&p| point_dir(p))
        .sum::<DVec3>()
        .normalize();
    let c = centre.as_vec3();
    // Measured from the centre as stored, with a metre to spare for the f32 rounding.
    let stored = point_dir([c.x, c.y, c.z, 0.0]);
    let half = touched
        .iter()
        .map(|p| f64::from(p[3].abs()))
        .fold(0.0, f64::max);
    let far = touched
        .iter()
        .map(|&p| (point_dir(p) - stored).length())
        .fold(0.0, f64::max);
    [c.x, c.y, c.z, (far * radius_m + half + 1.0) as f32]
}

/// Where [`bucket_index`] samples round a point of a segment, in units of its reach: the point,
/// and the reach's circle every 45°, so a capsule's round edge that clips a bucket's corner
/// lists it too.
const REACH_OFFSETS: [(f64, f64); 9] = {
    const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [
        (0.0, 0.0),
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (D, D),
        (D, -D),
        (-D, D),
        (-D, -D),
    ]
};

/// The bucket lists: each run in every bucket a sample along one of its segments, or a sample
/// offset by the segment's half width and [`RIVER_BUCKET_MARGIN_M`] round it, falls in.
async fn bucket_index(
    points: &[[f32; 4]],
    bucket_n: u32,
    checkpoint: &mut impl Checkpoint,
) -> Vec<u32> {
    let buckets = 6 * bucket_n as usize * bucket_n as usize;
    let bucket_rad = std::f64::consts::FRAC_PI_2 / f64::from(bucket_n);
    let radius_m = crate::geo::EARTH_RADIUS_KM * 1000.0;
    // (bucket, run) in run order. A run is listed once per bucket, however many of its segments
    // reach it: `latest` holds one past the last run each bucket took.
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    let mut latest = vec![0u32; buckets];
    for s in 0..points.len().saturating_sub(1) {
        if s.is_multiple_of(CHECK_SEGMENTS) {
            checkpoint.checkpoint().await;
        }
        let run = (s / RIVER_RUN_SEGMENTS) as u32;
        let (a, b) = (points[s], points[s + 1]);
        if a[3] < 0.0 {
            continue;
        }
        let (pa, pb) = (point_dir(a), point_dir(b));
        let reach = (f64::from(a[3].abs().max(b[3].abs())) + RIVER_BUCKET_MARGIN_M) / radius_m;
        let len = (pb - pa).length();
        let steps = (len / (0.25 * bucket_rad)).ceil().max(1.0) as u32;
        for k in 0..=steps {
            let t = f64::from(k) / f64::from(steps);
            let c = (pa + (pb - pa) * t).normalize();
            let (u, v) = tangent_frame(c);
            for (du, dv) in REACH_OFFSETS {
                let q = (c + (u * du + v * dv) * reach).normalize();
                let bucket = bucket_of(RenderDir(q), bucket_n);
                let taken = &mut latest[bucket as usize];
                if *taken != run + 1 {
                    *taken = run + 1;
                    pairs.push((bucket, run));
                }
            }
        }
    }
    checkpoint.checkpoint().await;
    // Each bucket's bounds from its count, then the runs dropped into place, which keeps every
    // list in run order.
    let base = buckets + 1;
    let mut index = vec![0u32; base + pairs.len()];
    for &(bucket, _) in &pairs {
        index[bucket as usize + 1] += 1;
    }
    index[0] = base as u32;
    for b in 0..buckets {
        index[b + 1] += index[b];
    }
    let mut next = index[..buckets].to_vec();
    for (bucket, run) in pairs {
        let at = &mut next[bucket as usize];
        index[*at as usize] = run;
        *at += 1;
    }
    index
}

#[cfg(test)]
mod tests;
