//! The continental water pass (rivers and lakes design §4.1): a pure function of an era's
//! elevation, ice and climate on a global lattice. Routing fills depressions, picks the ocean,
//! routes every node to a receiver and lists the basins ([`Routing`]). The climate gives each
//! node its runoff and each basin its evaporation ([`climate`]); the lakes settle by water
//! balance; the rivers form a graph ([`RiverGraph`]). [`HydroPrep`] runs the whole pass for an
//! era, resumably, and returns an [`EraHydrology`].
//!
//! Every rule here is mirrored by the Python reference pass (Task 11), so the neighbour order,
//! the tie rules and the float formats are part of the contract, not implementation details.

pub mod bankside;
pub mod climate;
pub mod coastmask;
mod codec;
pub mod compare;
pub mod course_floor;
pub mod course_lines;
mod course_seats;
mod delta;
mod floodplain;
pub mod globe_paint;
pub mod globe_water;
pub mod gorges;
mod graph;
pub mod historical_lakes;
mod lake_blocks;
pub mod lake_outlines;
pub mod lakemap;
mod lakes;
mod lattice;
pub mod levels;
pub mod made_land;
pub mod open_sea;
mod packed;
pub mod params;
mod pass;
pub mod ridged;
mod rings;
mod route;
pub mod same_water;
mod squares;
pub mod straits;
pub mod surveyed_reaches;
mod today;
pub mod today_rivers;

pub use graph::{Down, NEAR_BUCKET_TEXELS, RiverGraph, RiverNode};
pub use lake_blocks::LAKE_NEAR_STEPS;
pub use lakes::{Lake, LakeKind};
pub use lattice::{CubeLattice, GridGraph, NEIGHBOUR_STEPS};
pub use pass::{
    HydroPrep, LatticeSizes, MappedLake, NodeBlock, NodeSample, NodeSource, SnapshotSource,
    SourceMode, hydro_lattice_for,
};
pub use route::{Basin, NO_BASIN, RECEIVER_EXIT, RECEIVER_NONE, Routed, Routing, receiver_of};

use crate::deep_time::YearsBp;
use crate::geo::RenderDir;
use lake_blocks::LakeBlocks;
use lakes::LakeNode;

/// A channel's `(width, depth)` in metres for a discharge in m³/s: `w = 5·Q^0.5`,
/// `d = 0.27·Q^0.39`, with `Q` clamped to `[0, MAX_CHANNEL_DISCHARGE_M3S]`. The region generator
/// carves channels with it and the climate table sizes floodplains with it.
pub fn hydraulic_geometry(q_m3s: f32) -> (f32, f32) {
    let q = if q_m3s.is_nan() {
        0.0
    } else {
        f64::from(q_m3s).clamp(0.0, params::MAX_CHANNEL_DISCHARGE_M3S)
    };
    (
        (params::WIDTH_COEFF * q.powf(params::WIDTH_EXP)) as f32,
        (params::DEPTH_COEFF * q.powf(params::DEPTH_EXP)) as f32,
    )
}

/// A graph the pass routes over. Node ids are `0..len()`.
pub trait HydroGraph: Sync {
    /// The number of nodes.
    fn len(&self) -> u32;

    /// `true` when the graph has no nodes.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The neighbours of `i` in the order E, NE, N, NW, W, SW, S, SE ([`NEIGHBOUR_STEPS`]).
    /// `None` where a step leaves the graph or would repeat a neighbour (cube corners).
    /// Neighbourhood is symmetric: `j` is a neighbour of `i` exactly when `i` is one of `j`.
    fn neighbours(&self, i: u32) -> [Option<u32>; 8];

    /// The distance between nodes `i` and `j` in metres.
    fn distance_m(&self, i: u32, j: u32) -> f64;

    /// The area node `i` stands for, in square metres.
    fn area_m2(&self, i: u32) -> f64;

    /// The mean distance between neighbouring nodes in metres. Sets the ocean's strait reach.
    fn mean_spacing_m(&self) -> f64;
}

/// The lake at a direction, from the lattice's four bilinear taps.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LakeTap {
    pub lake: u16,
    pub level_m: f32,
    pub kind: LakeKind,
    /// The taps' distance from the shore in nodes (1 on a shore node, 0 off the lake),
    /// interpolated bilinearly.
    pub shore_steps: f32,
}

/// The continental pass's result for one era.
#[derive(Clone, Debug, PartialEq)]
pub struct EraHydrology {
    pub age: YearsBp,
    pub lattice: CubeLattice,
    pub lakes: Vec<Lake>,
    pub rivers: RiverGraph,
    /// Whether lakes held by the data's own surfaces were looked for (present-day sources).
    pub data_lakes: bool,
    /// Lake level table entries whose point lies in no depression basin, by name: the shell
    /// warns about each. Empty without data lakes, when the table is not used.
    pub unplaced_lake_levels: Vec<String>,
    /// Deep-era continental coast distance, in half lattice spacings.
    coast: Vec<u16>,
    /// One bit per node.
    ocean: Vec<u64>,
    /// Lake footprint nodes, sorted by node.
    lake_nodes: Vec<LakeNode>,
    /// Where those nodes are, for the many points with none near.
    lake_blocks: LakeBlocks,
    /// The river nodes on today's burnt courses ([`today_rivers`]), sorted by node, each with
    /// its anchor: the nearest point on its course (unit, era frame), at most
    /// [`TODAY_RIVER_ANCHOR_MAX_SPACINGS`](params::TODAY_RIVER_ANCHOR_MAX_SPACINGS) mean
    /// spacings from the node. The regions relax such a node to its anchor.
    anchors: Vec<(u32, [f64; 3])>,
    /// Course nodes held to their course successors whose receivers a basin's rewrite changed
    /// (Task 11d fix round 4: the successor was no step closer to the basin's lake), sorted.
    basin_routed: Vec<u32>,
    /// Selected course edges removed to keep routing acyclic, sorted by source and target.
    course_cycle_cuts: Vec<(u32, u32)>,
    /// Memo space for the era's regions: generation keeps the fine ground they have read here,
    /// shared between them (water-fit Task 2).
    memo: EraMemo,
    /// Which nodes lie within [`SURVEYED_SEA_REACH_M`](params::SURVEYED_SEA_REACH_M) of an
    /// ocean node, filled as regions ask.
    inlets: InletCache,
}

/// Memo space that the era's consumers fill as they go: region generation keeps its fine
/// heights and lake fits here (`timefly_worldgen::generate::fine`), so the era's regions
/// share them. Like [`InletCache`], it is a deterministic memo: a clone starts empty, every memo
/// equals every other, and it holds nothing a region could not compute. Hydrology does not know
/// what is kept, so generation can keep it without hydrology importing generation. This and
/// [`InletCache`] are the core's sanctioned memo slots (ARCHITECTURE.md, "Deterministic memos").
#[derive(Default)]
pub struct EraMemo(std::sync::OnceLock<Box<dyn std::any::Any + Send + Sync>>);

impl EraMemo {
    /// The memo of type `T`, made empty on first use. One type per era (generation's).
    pub fn get_or_default<T: std::any::Any + Send + Sync + Default>(&self) -> &T {
        self.0
            .get_or_init(|| Box::new(T::default()))
            .downcast_ref::<T>()
            .expect("an era's memo holds one type")
    }

    /// Whether anything has been kept.
    pub fn is_empty(&self) -> bool {
        self.0.get().is_none()
    }
}

impl Clone for EraMemo {
    fn clone(&self) -> EraMemo {
        EraMemo::default()
    }
}

impl PartialEq for EraMemo {
    fn eq(&self, _: &EraMemo) -> bool {
        true
    }
}

impl std::fmt::Debug for EraMemo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "EraMemo")
    }
}

/// Per node, two bits: whether [`EraHydrology::ocean_within_inlet_reach`] has been worked out
/// and its answer. Filled lazily and lock-free, since every region texel on surveyed water
/// away from the ocean taps asks (the whole Caspian). Like [`FineCache`], a clone starts empty
/// and every cache equals every other: it holds nothing a region could not compute.
#[derive(Default)]
struct InletCache {
    bits: std::sync::OnceLock<Vec<std::sync::atomic::AtomicU64>>,
}

impl Clone for InletCache {
    fn clone(&self) -> InletCache {
        InletCache::default()
    }
}

impl PartialEq for InletCache {
    fn eq(&self, _: &InletCache) -> bool {
        true
    }
}

impl std::fmt::Debug for InletCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "InletCache")
    }
}

impl EraHydrology {
    /// The era's memo space ([`EraMemo`]).
    pub fn memo(&self) -> &EraMemo {
        &self.memo
    }

    pub fn has_coast_distances(&self) -> bool {
        !self.coast.is_empty()
    }

    /// The same continental climate input for every region at this direction.
    pub fn coast_km(&self, dir: RenderDir) -> f32 {
        let steps: f64 = self
            .lattice
            .taps(dir)
            .into_iter()
            .map(|(v, w)| f64::from(self.coast[v as usize]) * w)
            .sum();
        (steps * self.lattice.mean_spacing_m() * 0.0005) as f32
    }

    /// Whether an ocean node lies within [`SURVEYED_SEA_REACH_M`](params::SURVEYED_SEA_REACH_M)
    /// of `node`, counted in lattice steps (any of the eight neighbours).
    pub fn ocean_within_inlet_reach(&self, node: u32) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        let bits = self.inlets.bits.get_or_init(|| {
            (0..(self.lattice.len() as usize * 2).div_ceil(64))
                .map(|_| std::sync::atomic::AtomicU64::new(0))
                .collect()
        });
        let (word, shift) = ((node as usize * 2) / 64, (node as usize * 2) % 64);
        let known = bits[word].load(Relaxed) >> shift;
        if known & 1 == 1 {
            return known & 2 == 2;
        }
        let steps = (params::SURVEYED_SEA_REACH_M / self.lattice.mean_spacing_m()).ceil() as usize;
        let mut seen = vec![node];
        let mut ring = vec![node];
        let mut found = self.is_ocean(node);
        for _ in 0..steps {
            if found || ring.is_empty() {
                break;
            }
            let mut next = Vec::new();
            for &v in &ring {
                for u in self.lattice.neighbours(v).into_iter().flatten() {
                    if !seen.contains(&u) {
                        seen.push(u);
                        found |= self.is_ocean(u);
                        next.push(u);
                    }
                }
            }
            ring = next;
        }
        bits[word].fetch_or((1 | if found { 2 } else { 0 }) << shift, Relaxed);
        found
    }

    pub fn is_ocean(&self, node: u32) -> bool {
        self.ocean[(node / 64) as usize] >> (node % 64) & 1 == 1
    }

    /// Whether any of the four bilinear taps at `dir` is ocean.
    pub fn ocean_tap(&self, dir: RenderDir) -> bool {
        self.lattice
            .taps(dir)
            .iter()
            .any(|&(node, _)| self.is_ocean(node))
    }

    /// The anchor of a river node on one of today's courses: where the regions relax it.
    pub fn anchor(&self, node: u32) -> Option<bevy_math::DVec3> {
        self.anchors
            .binary_search_by_key(&node, |a| a.0)
            .ok()
            .map(|k| bevy_math::DVec3::from_array(self.anchors[k].1))
    }

    /// How far (m) off its course the anchor `at` of `node` may lie: up to
    /// [`PULLED_M`](course_lines::PULLED_M) where the pass pulled it toward the node, to the most
    /// it may lie from there.
    pub fn anchor_off_course_m(&self, node: u32, at: bevy_math::DVec3) -> f64 {
        let reach_m = params::TODAY_RIVER_ANCHOR_MAX_SPACINGS * self.lattice.mean_spacing_m();
        let from_node_m =
            self.lattice.dir(node).0.angle_between(at) * crate::region::frame::EARTH_RADIUS_M;
        if from_node_m > reach_m - 1.0 {
            course_lines::PULLED_M
        } else {
            course_lines::ON_LINE_M
        }
    }

    fn lake_node(&self, node: u32) -> Option<&LakeNode> {
        self.lake_nodes
            .binary_search_by_key(&node, |n| n.node)
            .ok()
            .map(|k| &self.lake_nodes[k])
    }

    /// The lake whose footprint holds `node`.
    pub fn lake_of(&self, node: u32) -> Option<u16> {
        self.lake_node(node).map(|n| n.lake)
    }

    /// Whether a lake's footprint may come within [`LAKE_NEAR_STEPS`] columns and rows of
    /// `node`: if not, no node so near has a lake.
    pub fn lakes_near(&self, node: u32) -> bool {
        self.lake_blocks.near(self.lattice, node)
    }

    /// Every lake footprint node with its lake, sorted by node.
    pub fn lake_footprints(&self) -> impl Iterator<Item = (u32, u16)> + '_ {
        self.lake_nodes.iter().map(|n| (n.node, n.lake))
    }

    /// `node`'s distance from its lake's shore in nodes, 0 off every lake.
    pub fn shore_steps(&self, node: u32) -> u16 {
        self.lake_node(node).map_or(0, |n| n.shore_steps)
    }

    /// The highest-level lake among the four taps at `dir` (ties: the lowest lake index), with
    /// the taps' shore distance in that lake interpolated bilinearly (0 for taps off it).
    pub fn lake_tap(&self, dir: RenderDir) -> Option<LakeTap> {
        self.lake_tap_at_levels(dir, |l| Some(self.lakes[l as usize].level_m))
    }

    /// [`lake_tap`](Self::lake_tap) with each lake at `level(lake)` instead of its planned
    /// level, and no lake where that is `None` (a region's lakes after the fine check,
    /// `timefly_worldgen::generate::lakefit`).
    pub fn lake_tap_at_levels(
        &self,
        dir: RenderDir,
        level: impl Fn(u16) -> Option<f32>,
    ) -> Option<LakeTap> {
        let taps = self.lattice.taps(dir);
        if !self.lakes_near(taps[0].0) {
            return None;
        }
        let taps =
            taps.map(|(node, w)| (self.lake_node(node).filter(|n| level(n.lake).is_some()), w));
        let mut best: Option<(u16, f32)> = None;
        for (n, _) in &taps {
            let Some(n) = n else { continue };
            let ln = level(n.lake).expect("filtered above");
            let better = best.is_none_or(|(b, lb)| ln > lb || (ln == lb && n.lake < b));
            if better {
                best = Some((n.lake, ln));
            }
        }
        let (lake, level_m) = best?;
        let shore_steps = taps
            .iter()
            .filter_map(|(n, w)| {
                n.filter(|n| n.lake == lake)
                    .map(|n| w * f64::from(n.shore_steps))
            })
            .sum::<f64>() as f32;
        Some(LakeTap {
            lake,
            level_m,
            kind: self.lakes[lake as usize].kind,
            shore_steps,
        })
    }

    /// A result holding only `rivers` and `lakes`: no ocean bits, no lake footprints. For the
    /// refinement's fixtures.
    #[cfg(any(test, feature = "test-tables"))]
    pub fn with_rivers(lattice: CubeLattice, lakes: Vec<Lake>, rivers: RiverGraph) -> EraHydrology {
        EraHydrology {
            age: YearsBp(0.0),
            lattice,
            lakes,
            rivers,
            data_lakes: false,
            unplaced_lake_levels: Vec::new(),
            coast: Vec::new(),
            ocean: vec![0; lattice.len().div_ceil(64) as usize],
            lake_nodes: Vec::new(),
            lake_blocks: LakeBlocks::of(lattice, &[]),
            anchors: Vec::new(),
            basin_routed: Vec::new(),
            course_cycle_cuts: Vec::new(),
            memo: EraMemo::default(),
            inlets: InletCache::default(),
        }
    }

    /// This result with `anchors` (`(node, anchor)`, any order). For the refinement's fixtures.
    #[cfg(any(test, feature = "test-tables"))]
    pub fn with_anchors(mut self, anchors: &[(u32, bevy_math::DVec3)]) -> EraHydrology {
        let mut a: Vec<(u32, [f64; 3])> = anchors.iter().map(|&(v, d)| (v, d.to_array())).collect();
        a.sort_by_key(|x| x.0);
        self.anchors = a;
        self
    }

    /// This result with lake footprints `nodes` (`(node, lake)`), shore steps 1 on nodes with a
    /// neighbour off their lake and 2 inside. For the generator's fixtures.
    #[cfg(any(test, feature = "test-tables"))]
    pub fn with_lake_nodes(mut self, nodes: &[(u32, u16)]) -> EraHydrology {
        let mut nodes = nodes.to_vec();
        nodes.sort_unstable();
        nodes.dedup_by_key(|n| n.0);
        let lake_of = |v: u32| {
            nodes
                .binary_search_by_key(&v, |n| n.0)
                .ok()
                .map(|k| nodes[k].1)
        };
        self.lake_nodes = nodes
            .iter()
            .map(|&(node, lake)| {
                let inside = self
                    .lattice
                    .neighbours(node)
                    .iter()
                    .flatten()
                    .all(|&u| lake_of(u) == Some(lake));
                LakeNode {
                    node,
                    lake,
                    shore_steps: if inside { 2 } else { 1 },
                }
            })
            .collect();
        self.lake_blocks = LakeBlocks::of(self.lattice, &self.lake_nodes);
        self
    }

    /// The bytes the result holds, by capacity.
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.lakes.capacity() * std::mem::size_of::<Lake>()
            + self.rivers.bytes()
            + 2 * self.coast.capacity()
            + 8 * self.ocean.capacity()
            + self.lake_nodes.capacity() * std::mem::size_of::<LakeNode>()
            + self.lake_blocks.bytes()
            + self.anchors.capacity() * std::mem::size_of::<(u32, [f64; 3])>()
            + 4 * self.basin_routed.capacity()
            + 8 * self.course_cycle_cuts.capacity()
    }

    /// Whether `node` is a course node held to its course successor whose receiver a basin's
    /// rewrite changed ([`route::Routed::held`]).
    pub fn basin_routed(&self, node: u32) -> bool {
        self.basin_routed.binary_search(&node).is_ok()
    }
}

#[cfg(test)]
mod inlet_tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    #[test]
    fn inlet_reach_counts_lattice_steps_to_the_ocean() {
        let lattice = CubeLattice { n: 900 };
        let mut h = EraHydrology::with_rivers(lattice, Vec::new(), RiverGraph::default());
        // One ocean node at New York's Upper Bay.
        let bay = lattice.nearest(geo_to_render(latlon_to_geo(40.66, -74.05)));
        h.ocean[(bay / 64) as usize] |= 1 << (bay % 64);
        let at = |lat: f64, lon: f64| lattice.nearest(geo_to_render(latlon_to_geo(lat, lon)));
        // The Hudson at the Tappan Zee, about 50 km up: past the 25 km strait rule, within reach.
        assert!(h.ocean_within_inlet_reach(at(41.07, -73.89)));
        // Asked again, the cached answer agrees.
        assert!(h.ocean_within_inlet_reach(at(41.07, -73.89)));
        assert!(h.ocean_within_inlet_reach(bay));
        // Albany, about 220 km up, and the Caspian, far from any ocean node.
        assert!(!h.ocean_within_inlet_reach(at(42.65, -73.75)));
        assert!(!h.ocean_within_inlet_reach(at(42.0, 50.5)));
        // A clone starts with an empty cache and gives the same answers.
        let c = h.clone();
        assert!(c.ocean_within_inlet_reach(at(41.07, -73.89)));
        assert!(!c.ocean_within_inlet_reach(at(42.65, -73.75)));
    }
}
