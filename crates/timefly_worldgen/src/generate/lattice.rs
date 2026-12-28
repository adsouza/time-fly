//! The global coarse lattice: cube-map texel centres whose face-centre texel spans
//! `max(spacing/4, texel)`, upsampled with [`bilinear_taps`]. A region precomputes the nodes it
//! touches (planned, then filled, a bounded number of units at a time); any other node is
//! computed on demand, through the same quantisation, so a texel never depends on what was
//! precomputed.

use std::sync::OnceLock;

use timefly_core::cube::{CubeFace, bilinear_taps, dir_to_texel, texel_center_dir};
use timefly_core::geo::RenderDir;
use timefly_core::region::coarse::{CoarseField, CoarseSample, KeyKind};
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis};
use timefly_core::region::tiles::SourceLevel;

/// Sample points per side when planning which nodes a region touches.
const PLAN_POINTS: u32 = 128;
/// Planning units per lattice: one per sample point.
pub(super) const PLAN_UNITS: u32 = (PLAN_POINTS + 1) * (PLAN_POINTS + 1);

/// A coarse node: elevation, ice (quantised to bytes, as the output is), Köppen code (0 = none)
/// and its key's kind. Precomputed and on-demand nodes go through the same quantisation, so a
/// texel never depends on which nodes a region happened to precompute.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Node {
    pub(super) elevation_m: f32,
    pub(super) ice: u8,
    pub(super) koppen: u8,
    pub(super) kind: KeyKind,
}

impl Node {
    fn from_sample(s: CoarseSample) -> Node {
        let e = s.elevation_m;
        // Never let a bad source value become NaN terrain: NaN is sea, infinities clamp.
        let e = if e.is_nan() {
            -1.0
        } else {
            e.clamp(-12_000.0, 12_000.0)
        };
        let ice = if s.ice.is_finite() {
            s.ice.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Node {
            elevation_m: e as f32,
            ice: (ice * 255.0).round() as u8,
            koppen: s.koppen.unwrap_or(0),
            kind: s.lattice.kind(),
        }
    }
}

/// Nodes per allocation of a lattice's node store ([`NodeStore`]): 64 Ki nodes, 512 KiB.
pub(super) const NODE_CHUNK: usize = 1 << 16;

/// A block's nodes in order, in allocations of exactly [`NODE_CHUNK`] nodes. A region's lattice
/// holds 17-31 MiB of nodes, and its size varies with the region. macOS keeps a freed block
/// resident and reuses it only for a request of the same size, so one allocation per block
/// left each region's lattice in the process footprint after it was freed. In chunks of one
/// size, the next region's lattice reuses them (M3 hop memory).
#[derive(Clone, Debug, Default)]
pub(super) struct NodeStore {
    chunks: Vec<Vec<PackedNode>>,
    len: usize,
}

impl NodeStore {
    pub(super) fn len(&self) -> usize {
        self.len
    }

    pub(super) fn push(&mut self, node: PackedNode, total_nodes: usize) {
        if self.len.is_multiple_of(NODE_CHUNK) {
            // Native hops reuse fixed-size allocations. On wasm a short final
            // chunk would otherwise permanently grow linear memory.
            let capacity = if cfg!(target_arch = "wasm32") {
                NODE_CHUNK.min(total_nodes - self.len)
            } else {
                NODE_CHUNK
            };
            self.chunks.push(Vec::with_capacity(capacity));
        }
        self.chunks
            .last_mut()
            .expect("a chunk was just added")
            .push(node);
        self.len += 1;
    }

    pub(super) fn get(&self, i: usize) -> Option<PackedNode> {
        self.chunks
            .get(i / NODE_CHUNK)?
            .get(i % NODE_CHUNK)
            .copied()
    }

    /// Each allocation's size in bytes.
    pub(super) fn allocation_bytes(&self) -> impl Iterator<Item = usize> + '_ {
        self.chunks
            .iter()
            .map(|c| c.capacity() * std::mem::size_of::<PackedNode>())
    }
}

impl std::ops::Index<usize> for NodeStore {
    type Output = PackedNode;

    fn index(&self, i: usize) -> &PackedNode {
        &self.chunks[i / NODE_CHUNK][i % NODE_CHUNK]
    }
}

/// A stored node: 8 bytes, with the key kind as an index into [`Lattice::kinds`]. A recent
/// region near a cube corner precomputes about 4 million nodes.
#[derive(Copy, Clone, Debug)]
pub(super) struct PackedNode {
    pub(super) elevation_m: f32,
    ice: u8,
    koppen: u8,
    kind: u16,
}

#[cfg(test)]
impl PackedNode {
    pub(super) fn test_node(elevation_m: f32) -> PackedNode {
        PackedNode {
            elevation_m,
            ice: 0,
            koppen: 0,
            kind: 0,
        }
    }
}

/// Precomputed nodes of one cube face, over a column/row rectangle, filled row by row.
#[derive(Clone, Debug)]
pub(super) struct Block {
    pub(super) c0: u32,
    pub(super) r0: u32,
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) nodes: NodeStore,
}

impl Block {
    fn get(&self, col: u32, row: u32) -> Option<PackedNode> {
        let (c, r) = (col.wrapping_sub(self.c0), row.wrapping_sub(self.r0));
        if c < self.w && r < self.h {
            self.nodes.get((r * self.w + c) as usize)
        } else {
            None
        }
    }

    fn len(&self) -> usize {
        (self.w * self.h) as usize
    }
}

/// Nodes of one cube face beside the planned ones, sampled when first read
/// ([`Lattice::keep_around`]).
#[derive(Clone, Debug)]
struct Kept {
    c0: u32,
    r0: u32,
    w: u32,
    nodes: Vec<OnceLock<Node>>,
}

impl Kept {
    fn get(&self, col: u32, row: u32) -> Option<&OnceLock<Node>> {
        let (c, r) = (col.wrapping_sub(self.c0), row.wrapping_sub(self.r0));
        (c < self.w)
            .then(|| (r as usize).checked_mul(self.w as usize))?
            .and_then(|start| self.nodes.get(start + c as usize))
    }
}

/// How many nodes past the ground it is told of [`Lattice::keep_around`] keeps: a height's
/// corners lie half a source sample (two nodes) off it, in nodes that shrink to under half
/// toward a cube's corner.
const KEEP_GROW: u32 = 8;

/// The interpolated coarse field at a direction.
pub(super) struct Coarse {
    pub(super) elevation_m: f64,
    pub(super) ice: f64,
    /// The highest-weight tap's key kind: the texel's plate.
    pub(super) kind: KeyKind,
    /// The highest-weight tap with a Köppen code, if any.
    pub(super) koppen: Option<u8>,
    /// Every tap's key kind and bilinear weight, so detail can blend across key boundaries.
    pub(super) taps: [(KeyKind, f64); 4],
}

/// The global coarse lattice of one cube size and source level, with the nodes a region needs
/// precomputed.
#[derive(Clone, Debug)]
pub(super) struct Lattice {
    pub(super) n: u32,
    /// Which data the nodes read: the apron's lattice reads only the overview (ruling R7).
    level: SourceLevel,
    /// Half-side (m) of the square whose taps are precomputed.
    half_m: f64,
    pub(super) blocks: [Option<Block>; 6],
    /// The distinct key kinds of the stored nodes.
    pub(super) kinds: Vec<KeyKind>,
    /// Planning progress (sample points done) and the faces' column/row bounds so far.
    next_point: u32,
    bbox: [Option<[u32; 4]>; 6],
    /// Filling progress: the face being filled.
    fill_face: usize,
    /// The fine relief boxes ([`timefly_core::region::fine_relief`]) reads add where the taps are
    /// today's ground ([`KeyKind::Geographic`]), by index: those within reach of the inner
    /// field's lattice in eras drawn from today's terrain, none elsewhere (so a region far from
    /// every canyon pays nothing per read).
    relief: Vec<usize>,
    /// The nodes kept beside the planned ones, by face.
    kept: [Option<Kept>; 6],
}

impl Lattice {
    /// An unplanned lattice: nothing is sampled until [`plan`](Self::plan) and
    /// [`fill`](Self::fill) run.
    pub(super) fn new(n: u32, level: SourceLevel, half_m: f64) -> Lattice {
        Lattice {
            n,
            level,
            half_m,
            blocks: Default::default(),
            kinds: Vec::new(),
            next_point: 0,
            bbox: [None; 6],
            fill_face: 0,
            relief: Vec::new(),
            kept: Default::default(),
        }
    }

    /// This lattice with the fine relief boxes `relief` (indices) added to its reads (see the
    /// field).
    pub(super) fn with_fine_relief(self, relief: Vec<usize>) -> Lattice {
        Lattice { relief, ..self }
    }

    /// The fine relief (m) at `dir` for taps whose today's-ground weight is `geographic`.
    fn relief_m(&self, dir: RenderDir, geographic: f64) -> f64 {
        if self.relief.is_empty() || geographic <= 0.0 {
            return 0.0;
        }
        geographic * timefly_core::region::fine_relief::shipped().residual_at_in(&self.relief, dir)
    }

    /// How much of the detail noise is left out at `dir`, over a surveyed lake bed (0 to 1).
    pub(super) fn levelled(&self, dir: RenderDir) -> f64 {
        if self.relief.is_empty() {
            return 0.0;
        }
        timefly_core::region::fine_relief::shipped().levelled_at_in(&self.relief, dir)
    }

    /// The distance between nodes at a face centre (m): `2R / n`.
    pub(super) fn spacing_m(&self) -> f64 {
        2.0 * EARTH_RADIUS_M / f64::from(self.n)
    }

    /// Plans up to `budget` sample points of the square; returns how many it did. When the last
    /// point is done the face blocks are sized: between sample points the footprint can reach
    /// one point step further, in nodes as small as a cube corner's (under half a face-centre
    /// node).
    pub(super) fn plan(&mut self, basis: &FrameBasis, budget: u32) -> u32 {
        let start = self.next_point;
        let end = start.saturating_add(budget).min(PLAN_UNITS);
        let half = self.half_m;
        for k in start..end {
            let (a, b) = (k / (PLAN_POINTS + 1), k % (PLAN_POINTS + 1));
            let x = -half + 2.0 * half * f64::from(a) / f64::from(PLAN_POINTS);
            let z = -half + 2.0 * half * f64::from(b) / f64::from(PLAN_POINTS);
            for ((face, col, row), _) in bilinear_taps(basis.local_to_dir(x, z), self.n) {
                let bb = &mut self.bbox[face as usize];
                *bb = Some(match *bb {
                    None => [col, col, row, row],
                    Some([c0, c1, r0, r1]) => [c0.min(col), c1.max(col), r0.min(row), r1.max(row)],
                });
            }
        }
        self.next_point = end;
        if end == PLAN_UNITS && start < end {
            let node_m = 2.0 * EARTH_RADIUS_M / f64::from(self.n);
            let step_m = 2.0 * half / f64::from(PLAN_POINTS);
            let grow = (step_m / (0.45 * node_m)).ceil() as u32 + 2;
            let last = self.n - 1;
            for face in CubeFace::ALL {
                let Some([c0, c1, r0, r1]) = self.bbox[face as usize] else {
                    continue;
                };
                let (c0, r0) = (c0.saturating_sub(grow), r0.saturating_sub(grow));
                let (c1, r1) = ((c1 + grow).min(last), (r1 + grow).min(last));
                let (w, h) = (c1 - c0 + 1, r1 - r0 + 1);
                self.blocks[face as usize] = Some(Block {
                    c0,
                    r0,
                    w,
                    h,
                    nodes: NodeStore::default(),
                });
            }
        }
        end - start
    }

    /// Whether `other` covers the same nodes from the same source: a lattice of the same size,
    /// level and reach.
    pub(super) fn same_layout(&self, other: &Lattice) -> bool {
        self.n == other.n && self.level == other.level && self.half_m == other.half_m
    }

    pub(super) fn planned(&self) -> bool {
        self.next_point == PLAN_UNITS
    }

    /// Samples up to `budget` more nodes, face by face and row by row; returns how many.
    pub(super) fn fill<F: CoarseField>(&mut self, field: &F, budget: u32) -> u32 {
        let mut used = 0;
        while used < budget && self.fill_face < 6 {
            let Some(block) = self.blocks[self.fill_face].as_mut() else {
                self.fill_face += 1;
                continue;
            };
            while used < budget && block.nodes.len() < block.len() {
                let k = block.nodes.len() as u32;
                let (col, row) = (block.c0 + k % block.w, block.r0 + k / block.w);
                let face = CubeFace::ALL[self.fill_face];
                let node = sample_node(field, self.level, face, col, row, self.n);
                // Kinds repeat in long runs (one plate, or geographic everywhere).
                let kind = match self.kinds.iter().rposition(|&k| k == node.kind) {
                    Some(i) => i,
                    None => {
                        self.kinds.push(node.kind);
                        self.kinds.len() - 1
                    }
                };
                block.nodes.push(
                    PackedNode {
                        elevation_m: node.elevation_m,
                        ice: node.ice,
                        koppen: node.koppen,
                        kind: u16::try_from(kind).expect("fewer than 65,536 plates"),
                    },
                    block.len(),
                );
                used += 1;
            }
            if block.nodes.len() == block.len() {
                self.fill_face += 1;
            }
        }
        used
    }

    /// The nodes [`fill`](Self::fill) has yet to sample, in its order, in runs of at most
    /// `chunk` nodes within one face: `(face index, node indices in its block)`.
    pub(super) fn fill_runs(&self, chunk: usize) -> Vec<(usize, std::ops::Range<usize>)> {
        let mut runs = Vec::new();
        for (face, block) in self.blocks.iter().enumerate().skip(self.fill_face) {
            let Some(block) = block.as_ref() else {
                continue;
            };
            let mut start = block.nodes.len();
            while start < block.len() {
                let end = (start + chunk.max(1)).min(block.len());
                runs.push((face, start..end));
                start = end;
            }
        }
        runs
    }

    /// The nodes of one of [`fill_runs`](Self::fill_runs)' runs, sampled as [`fill`](Self::fill)
    /// samples them; reads only the field, so runs can be sampled side by side.
    pub(super) fn sample_run<F: CoarseField>(
        &self,
        field: &F,
        face: usize,
        nodes: std::ops::Range<usize>,
    ) -> Vec<Node> {
        let Some(block) = self.blocks[face].as_ref() else {
            return Vec::new();
        };
        nodes
            .map(|k| {
                let k = k as u32;
                let (col, row) = (block.c0 + k % block.w, block.r0 + k / block.w);
                sample_node(field, self.level, CubeFace::ALL[face], col, row, self.n)
            })
            .collect()
    }

    /// Stores a sampled run, which must start where the face's filled nodes end (runs added in
    /// [`fill_runs`](Self::fill_runs)' order), exactly as [`fill`](Self::fill) would have.
    pub(super) fn add_run(&mut self, face: usize, start: usize, nodes: Vec<Node>) {
        let Some(block) = self.blocks[face].as_mut() else {
            return;
        };
        assert_eq!(start, block.nodes.len(), "fill runs are added in order");
        for node in nodes {
            let kind = match self.kinds.iter().rposition(|&k| k == node.kind) {
                Some(i) => i,
                None => {
                    self.kinds.push(node.kind);
                    self.kinds.len() - 1
                }
            };
            block.nodes.push(
                PackedNode {
                    elevation_m: node.elevation_m,
                    ice: node.ice,
                    koppen: node.koppen,
                    kind: u16::try_from(kind).expect("fewer than 65,536 plates"),
                },
                block.len(),
            );
        }
        while self.fill_face < 6
            && self.blocks[self.fill_face]
                .as_ref()
                .is_none_or(|b| b.nodes.len() == b.len())
        {
            self.fill_face += 1;
        }
    }

    pub(super) fn filled(&self) -> bool {
        self.fill_face == 6
    }

    /// Keeps the nodes under the ground `rim` runs round from their first read on, in place of
    /// any kept before. Only for speed: a trace past the planned square reads each node hundreds
    /// of times, and sampling one costs far more than looking it up.
    pub(super) fn keep_around(&mut self, rim: &[RenderDir]) {
        let mut bounds: [Option<[u32; 4]>; 6] = [None; 6];
        for &dir in rim {
            let (face, col, row) = dir_to_texel(dir, self.n);
            let b = bounds[face as usize].get_or_insert([col, col, row, row]);
            *b = [b[0].min(col), b[1].max(col), b[2].min(row), b[3].max(row)];
        }
        let last = self.n - 1;
        for (face, bounds) in bounds.into_iter().enumerate() {
            self.kept[face] = bounds.and_then(|[c0, c1, r0, r1]| {
                let (c0, r0) = (c0.saturating_sub(KEEP_GROW), r0.saturating_sub(KEEP_GROW));
                let (c1, r1) = ((c1 + KEEP_GROW).min(last), (r1 + KEEP_GROW).min(last));
                let planned = self.blocks[face]
                    .as_ref()
                    .is_some_and(|b| b.get(c0, r0).is_some() && b.get(c1, r1).is_some());
                let (w, h) = (c1 - c0 + 1, r1 - r0 + 1);
                (!planned).then(|| Kept {
                    c0,
                    r0,
                    w,
                    nodes: vec![OnceLock::new(); w as usize * h as usize],
                })
            });
        }
    }

    /// Lets go of what [`keep_around`](Self::keep_around) kept.
    pub(super) fn keep_none(&mut self) {
        self.kept = Default::default();
    }

    fn node<F: CoarseField>(&self, field: &F, face: CubeFace, col: u32, row: u32) -> Node {
        match self.blocks[face as usize]
            .as_ref()
            .and_then(|b| b.get(col, row))
        {
            Some(p) => Node {
                elevation_m: p.elevation_m,
                ice: p.ice,
                koppen: p.koppen,
                kind: self.kinds[p.kind as usize],
            },
            None => {
                let sample = || sample_node(field, self.level, face, col, row, self.n);
                match self.kept[face as usize]
                    .as_ref()
                    .and_then(|k| k.get(col, row))
                {
                    Some(node) => *node.get_or_init(sample),
                    None => sample(),
                }
            }
        }
    }

    pub(super) fn interp<F: CoarseField>(&self, field: &F, dir: RenderDir) -> Coarse {
        let (mut e, mut ice) = (0.0, 0.0);
        let (mut best_w, mut kind) = (-1.0, KeyKind::EraFixed);
        let (mut koppen_w, mut koppen) = (-1.0, None);
        let mut taps = [(KeyKind::EraFixed, 0.0); 4];
        let mut geographic = 0.0;
        for (k, ((face, col, row), w)) in bilinear_taps(dir, self.n).into_iter().enumerate() {
            let node = self.node(field, face, col, row);
            taps[k] = (node.kind, w);
            e += w * f64::from(node.elevation_m);
            if node.kind == KeyKind::Geographic {
                geographic += w;
            }
            ice += w * f64::from(node.ice) / 255.0;
            if w > best_w {
                best_w = w;
                kind = node.kind;
            }
            if node.koppen != 0 && w > koppen_w {
                koppen_w = w;
                koppen = Some(node.koppen);
            }
        }
        Coarse {
            elevation_m: e + self.relief_m(dir, geographic),
            ice,
            kind,
            koppen,
            taps,
        }
    }

    /// The highest-weight tap's key kind at a direction: [`interp`](Self::interp)'s `kind`.
    pub(super) fn kind_at<F: CoarseField>(&self, field: &F, dir: RenderDir) -> KeyKind {
        let (mut best_w, mut kind) = (-1.0, KeyKind::EraFixed);
        for ((face, col, row), w) in bilinear_taps(dir, self.n) {
            if w > best_w {
                best_w = w;
                kind = self.node(field, face, col, row).kind;
            }
        }
        kind
    }

    /// [`interp`](Self::interp)'s elevation alone.
    pub(super) fn elevation<F: CoarseField>(&self, field: &F, dir: RenderDir) -> f64 {
        let (mut e, mut geographic) = (0.0, 0.0);
        for ((face, col, row), w) in bilinear_taps(dir, self.n) {
            let node = self.node(field, face, col, row);
            e += w * f64::from(node.elevation_m);
            if node.kind == KeyKind::Geographic {
                geographic += w;
            }
        }
        e + self.relief_m(dir, geographic)
    }
}

fn sample_node<F: CoarseField>(
    field: &F,
    level: SourceLevel,
    face: CubeFace,
    col: u32,
    row: u32,
    n: u32,
) -> Node {
    let dir = texel_center_dir(face, col, row, n);
    Node::from_sample(match level {
        SourceLevel::Tiles => field.sample(dir),
        SourceLevel::Overview => field.sample_overview(dir),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use timefly_core::geo::latlon_to_geo;
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::testkit::FnField;

    /// Ground read beside the planned square is the same kept or not, and sampled once if kept.
    #[test]
    fn kept_nodes_read_the_same_and_are_sampled_once() {
        let sampled = AtomicUsize::new(0);
        let field = FnField {
            f: |d: RenderDir| {
                sampled.fetch_add(1, Ordering::Relaxed);
                1_000.0 * (d.0.x * 900.0).sin() + 1_000.0 * (d.0.z * 700.0).cos()
            },
            spacing_m: 1852.0,
            koppen: Some(26),
        };
        let basis = RegionFrame {
            center: timefly_core::geo::geo_to_render(latlon_to_geo(16.0, 108.0)),
        }
        .basis();
        let mut lattice = Lattice::new(16_384, SourceLevel::Tiles, 5_000.0);
        while !lattice.planned() {
            lattice.plan(&basis, u32::MAX);
        }
        while !lattice.filled() {
            lattice.fill(&field, u32::MAX);
        }
        let reads = |lattice: &Lattice| -> (Vec<u64>, usize) {
            let before = sampled.load(Ordering::Relaxed);
            let heights = (0..80 * 80)
                .map(|k| {
                    basis.local_to_dir(20e3 + 250.0 * f64::from(k / 80), 250.0 * f64::from(k % 80))
                })
                .map(|d| lattice.elevation(&field, d).to_bits())
                .collect();
            (heights, sampled.load(Ordering::Relaxed) - before)
        };
        let (plain, samples) = reads(&lattice);
        assert_eq!(samples, 4 * plain.len());
        let rim: Vec<RenderDir> = (0..=80)
            .map(|k| 250.0 * f64::from(k))
            .flat_map(|m| [(20e3 + m, 0.0), (20e3 + m, 20e3), (20e3, m), (40e3, m)])
            .map(|(x, z)| basis.local_to_dir(x, z))
            .collect();
        lattice.keep_around(&rim);
        let (kept, samples) = reads(&lattice);
        assert_eq!(kept, plain);
        assert!(samples * 8 < 4 * plain.len(), "{samples}");
        assert_eq!(reads(&lattice), (plain.clone(), 0));
        // Ground inside the planned square needs none, and other ground takes its place.
        lattice.keep_around(&[basis.local_to_dir(0.0, 0.0)]);
        assert!(lattice.kept.iter().all(Option::is_none));
        assert_eq!(reads(&lattice).1, 4 * plain.len());
    }
}
