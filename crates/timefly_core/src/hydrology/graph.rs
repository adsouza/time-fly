//! The river graph (rivers and lakes design §4.1, "Output"): the lattice nodes that carry a river,
//! each with the node it drains to, its discharge and its bed.
//!
//! A river node is not ocean, not ice, not in a lake's footprint, and carries at least
//! [`RIVER_MIN_DISCHARGE_M3S`]. Its bed is the lowest of its own elevation and its upstream river
//! nodes' beds, so beds never rise downstream. Every chain of [`Down::River`] links ends in the
//! ocean, a lake, the ice or a closed basin's dry sink.
//!
//! Graded flats (water-fit Task 9): where those beds run flat for longer than
//! [`FINE_FLOOR_WINDOW_M`] (a lattice depression a narrow valley cuts through, which the pass
//! filled) and then fall, the flat is graded down a straight line from its top to the foot of
//! the drop that ends it: of the nodes within [`FLAT_DROP_MAX_M`] below the flat, the one the
//! steepest line from the top reaches, so every bed between lies on or above the line. The line
//! runs on down the drop to the foot, and beds take the minimum downstream again. Without it the
//! region's fine floor could not reach a valley more than its window above the drop (the Ohio
//! near Cincinnati at 2,000 years ago held 30–50 m over its valley floor for 300 km above a
//! lattice drop of 48 m at Louisville).
//!
//! [`RIVER_MIN_DISCHARGE_M3S`]: super::params::RIVER_MIN_DISCHARGE_M3S

use std::collections::{BTreeMap, HashMap, VecDeque};

use bevy_math::DVec3;

use super::params::{FINE_FLOOR_WINDOW_M, FLAT_DROP_MAX_M};
use super::{CubeLattice, HydroGraph, Lake};
use crate::geo::RenderDir;
use crate::region::frame::EARTH_RADIUS_M;

/// The side of [`RiverGraph::near`]'s buckets, in lattice texels.
pub const NEAR_BUCKET_TEXELS: u32 = 32;

/// Where a river node drains.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Down {
    /// Another river node, by index into [`RiverGraph::nodes`].
    River(u32),
    /// The ocean, at this lattice node.
    Ocean(u32),
    /// A lake (index into `EraHydrology::lakes`), entered at this lattice node.
    Lake(u16, u32),
    /// An ice node.
    Ice(u32),
    /// The river ends at a closed-basin sink or at a receiver below the channel threshold.
    Sink(u32),
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RiverNode {
    /// The lattice node.
    pub node: u32,
    pub down: Down,
    /// The area draining through the node.
    pub area_km2: f32,
    pub discharge_m3s: f32,
    pub bed_m: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiverGraph {
    /// Sorted by lattice node.
    nodes: Vec<RiverNode>,
    /// CSR: river node `i`'s upstream river nodes are
    /// `upstream[upstream_start[i]..upstream_start[i + 1]]`, ascending.
    upstream_start: Vec<u32>,
    upstream: Vec<u32>,
    down_bed: Vec<f32>,
    /// Buckets of `NEAR_BUCKET_TEXELS²` texels, face-major: bucket `b`'s river nodes are
    /// `bucket_items[bucket_start[b]..bucket_start[b + 1]]`. Each non-empty bucket has a cap
    /// `[centre x, y, z, angular radius]` holding all its nodes.
    bucket_start: Vec<u32>,
    bucket_items: Vec<u32>,
    bucket_caps: Vec<[f64; 4]>,
}

/// The angle between unit vectors, accurate at small angles.
fn angle(a: DVec3, b: DVec3) -> f64 {
    2.0 * (0.5 * (a - b).length()).min(1.0).asin()
}

impl RiverGraph {
    /// Builds the graph from the river nodes (ascending lattice ids). `down_of(v)` classifies
    /// where node `v` drains, giving [`Down::River`] the receiver's *lattice* node, which must be
    /// a river node; `info(v)` is its `(discharge, drainage area, elevation)`. `lakes` gives the
    /// lake levels for [`RiverGraph::down_bed_m`]. The same as stepping a [`GraphBuild`] to the
    /// end. (The pass steps a [`GraphBuild`] itself; tests build at once.)
    #[cfg(any(test, feature = "test-tables"))]
    pub fn build(
        lattice: &CubeLattice,
        river_nodes: Vec<u32>,
        down_of: impl Fn(u32) -> Down,
        info: impl Fn(u32) -> (f32, f32, f32),
        lakes: &[Lake],
    ) -> RiverGraph {
        let mut build = GraphBuild::new(river_nodes);
        while !build.step(lattice, &down_of, &info, lakes, u32::MAX).0 {}
        build.finish()
    }

    pub fn nodes(&self) -> &[RiverNode] {
        &self.nodes
    }

    /// The river node at a lattice node, if it carries one.
    pub fn index_of(&self, lattice_node: u32) -> Option<u32> {
        let i = self.nodes.partition_point(|n| n.node < lattice_node);
        self.nodes
            .get(i)
            .filter(|n| n.node == lattice_node)
            .map(|_| i as u32)
    }

    /// The river nodes draining into river node `i`, ascending.
    pub fn upstream(&self, i: u32) -> &[u32] {
        let i = i as usize;
        &self.upstream[self.upstream_start[i] as usize..self.upstream_start[i + 1] as usize]
    }

    /// The bed where river node `i` ends: the next node's bed, `min(0, bed)` at the ocean,
    /// `min(level, bed)` at a lake, and its own bed at the ice.
    pub fn down_bed_m(&self, i: u32) -> f32 {
        self.down_bed[i as usize]
    }

    /// Every river node within `radius_m` (great-circle, through the nodes' texel centres) of
    /// `dir`, ascending, into `out` (cleared first). Buckets are tested by angular distance, so
    /// the search is the same across cube seams and corners.
    pub fn near(&self, lattice: &CubeLattice, dir: RenderDir, radius_m: f64, out: &mut Vec<u32>) {
        out.clear();
        let d = dir.0.normalize();
        let reach = radius_m / EARTH_RADIUS_M;
        for (b, cap) in self.bucket_caps.iter().enumerate() {
            let (start, end) = (self.bucket_start[b], self.bucket_start[b + 1]);
            if start == end {
                continue;
            }
            let centre = DVec3::new(cap[0], cap[1], cap[2]);
            if angle(d, centre) - cap[3] > reach + 1e-12 {
                continue;
            }
            for &k in &self.bucket_items[start as usize..end as usize] {
                if angle(d, lattice.dir(self.nodes[k as usize].node).0) <= reach {
                    out.push(k);
                }
            }
        }
        out.sort_unstable();
    }

    /// The bytes the graph holds, by capacity.
    pub fn bytes(&self) -> usize {
        self.nodes.capacity() * std::mem::size_of::<RiverNode>()
            + 4 * (self.upstream_start.capacity()
                + self.upstream.capacity()
                + self.down_bed.capacity()
                + self.bucket_start.capacity()
                + self.bucket_items.capacity())
            + self.bucket_caps.capacity() * 32
    }
}

/// Where a [`GraphBuild`] stands.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum BuildPhase {
    /// Classifying each river node.
    Nodes,
    /// Counting each node's upstream links, then their prefix sums.
    Count,
    Prefix,
    /// Filling the upstream lists.
    Link,
    /// Each node's pending upstream count, then the nodes with none.
    Pending,
    Seed,
    /// Beds, upstream first.
    Beds,
    /// Grading long flats (water-fit Task 9): each node's longest flat run upstream (upstream
    /// first), the graded beds (downstream first), then the beds' minimum again over every link.
    FlatRuns,
    Grade,
    Remin,
    DownBed,
    /// Bucketing the nodes for [`RiverGraph::near`]: counts, prefix sums, items, caps.
    BucketCount,
    BucketPrefix,
    BucketFill,
    Caps,
    Done,
}

/// [`RiverGraph::build`] in resumable steps, so a time-boxed pass (rivers and lakes Task 10,
/// fix round 1: the build in one go took 12.8 ms natively at 0 ka) never builds the graph at
/// once. A node, a link, a prefix entry or a bucket is a unit; a bucket's cap costs its items
/// as well. The work and its order are [`RiverGraph::build`]'s, so the graph is the same.
pub(crate) struct GraphBuild {
    // Consecutive edges at one physical head. The first is its primary channel.
    side: BTreeMap<usize, (Down, f32, f32)>,
    diverted: BTreeMap<usize, (f32, f32)>,
    river_nodes: Vec<u32>,
    /// The nodes came with their beds as a build left them ([`GraphBuild::of_nodes`]).
    settled: bool,
    phase: BuildPhase,
    next: usize,
    nodes: Vec<RiverNode>,
    upstream_start: Vec<u32>,
    fill: Vec<u32>,
    upstream: Vec<u32>,
    pending: Vec<u32>,
    queue: VecDeque<usize>,
    /// The nodes in the order the beds settled (upstream first).
    order: Vec<u32>,
    /// Per node, while grading: its bed before grading, its flat run's longest path upstream
    /// (m), and its flat's grade `(the foot's bed, path to the foot (m), the grade's longest
    /// path (m), the flat's own longest path (m))`.
    flat_bed: Vec<f32>,
    run_up: Vec<f64>,
    /// The flat's grade by node, the foot's bed apart from the three paths: a tuple of both
    /// pads to 32 bytes a node, the pair to 28.
    flat_end_bed: Vec<f32>,
    flat_end: Vec<(f64, f64, f64)>,
    /// While grading, the graded line `(slope, path to its foot (m))` through the nodes that
    /// have one: a few percent of them (50k of 1.5M at 0 ka), so a map, not 16 bytes a node.
    line: HashMap<u32, (f64, f64)>,
    down_bed: Vec<f32>,
    bucket_start: Vec<u32>,
    bucket_items: Vec<u32>,
    bucket_caps: Vec<[f64; 4]>,
}

/// In addition to the primary receiver, the canonical vertex feeds the
/// colocated outgoing arms at the same bed elevation.
/// The near bucket (a square of [`NEAR_BUCKET_TEXELS`] on a face) that holds node `v`.
fn near_bucket(lattice: &CubeLattice, v: u32) -> usize {
    let side = lattice.n.div_ceil(NEAR_BUCKET_TEXELS);
    let (face, col, row) = lattice.face_col_row(v);
    let (bc, br) = (col / NEAR_BUCKET_TEXELS, row / NEAR_BUCKET_TEXELS);
    ((face as u32 * side + br) * side + bc) as usize
}

fn outgoing(ids: &[u32], k: usize, down: Down) -> impl Iterator<Item = u32> + '_ {
    let primary = match down {
        Down::River(t) => Some(t),
        _ => None,
    };
    let head = ids[k];
    let canonical = k == 0 || ids[k - 1] != head;
    let sides = (k + 1..ids.len())
        .take_while(move |&j| canonical && ids[j] == head)
        .map(|j| j as u32);
    primary.into_iter().chain(sides)
}

impl GraphBuild {
    #[cfg(any(test, feature = "test-tables"))]
    pub(crate) fn new(river_nodes: Vec<u32>) -> GraphBuild {
        let mut build = Self::unreserved(river_nodes);
        build.nodes.reserve_exact(build.river_nodes.len());
        build
    }

    /// A build whose nodes are not sized yet.
    fn unreserved(river_nodes: Vec<u32>) -> GraphBuild {
        GraphBuild {
            side: Default::default(),
            diverted: Default::default(),
            nodes: Vec::new(),
            river_nodes,
            settled: false,
            phase: BuildPhase::Nodes,
            next: 0,
            upstream_start: Vec::new(),
            fill: Vec::new(),
            upstream: Vec::new(),
            pending: Vec::new(),
            queue: VecDeque::new(),
            order: Vec::new(),
            flat_bed: Vec::new(),
            run_up: Vec::new(),
            flat_end_bed: Vec::new(),
            flat_end: Vec::new(),
            line: HashMap::new(),
            down_bed: Vec::new(),
            bucket_start: Vec::new(),
            bucket_items: Vec::new(),
            bucket_caps: Vec::new(),
        }
    }

    /// A build that only derives the graph's lists again from its finished `nodes`, by
    /// [`GraphBuild::derive`]. Every receiver must be one of the nodes.
    pub(super) fn of_nodes(nodes: Vec<RiverNode>) -> GraphBuild {
        let mut build = Self::unreserved(nodes.iter().map(|n| n.node).collect());
        build.settled = true;
        build.upstream_start = vec![0; nodes.len() + 1];
        build.phase = BuildPhase::Count;
        build.nodes = nodes;
        build
    }

    /// [`GraphBuild::step`] for a build of finished nodes; whether it is done.
    pub(super) fn derive(&mut self, lattice: &CubeLattice, lakes: &[Lake], budget: u32) -> bool {
        self.step(
            lattice,
            &|_| unreachable!("the nodes are gathered"),
            &|_| unreachable!("the nodes are gathered"),
            lakes,
            budget,
        )
        .0
    }

    pub(crate) fn with_deltas(
        mut self,
        deltas: &super::delta::Deltas,
        total: impl Fn(u32) -> f32,
        classify: impl Fn(u32) -> Down,
    ) -> Self {
        for (head, arms) in &deltas.forks {
            let Ok(i) = self.river_nodes.binary_search(head) else {
                continue;
            };
            let mut count = 0;
            let sum: f32 = arms.iter().map(|a| a.flow).sum();
            let mut replace_primary =
                f64::from(total(*head) - sum) < super::params::RIVER_MIN_DISCHARGE_M3S;
            let mut diverted = (0., 0.);
            for arm in arms {
                diverted.0 += arm.flow;
                diverted.1 += arm.area;
                if f64::from(arm.flow) >= super::params::RIVER_MIN_DISCHARGE_M3S {
                    if replace_primary {
                        replace_primary = false;
                    } else {
                        count += 1;
                        self.river_nodes.insert(i + count, *head);
                    }
                    self.side
                        .insert(i + count, (classify(arm.to), arm.flow, arm.area));
                }
            }
            self.diverted.insert(i, diverted);
        }
        self
    }

    /// A build of `river_nodes` with [`GraphBuild::with_deltas`]'s forks, its nodes sized once
    /// their arms are in the list. Sized for the list without them, the nodes grew by doubling at the
    /// first arm: the old and new lists at once were the pass's peak, and the era's graph kept
    /// the slack. `river_nodes` may have room to spare (the pass reserves for every land node).
    pub(crate) fn with_forks(
        river_nodes: Vec<u32>,
        deltas: &super::delta::Deltas,
        total: impl Fn(u32) -> f32,
        classify: impl Fn(u32) -> Down,
    ) -> Self {
        let mut build = Self::unreserved(river_nodes).with_deltas(deltas, total, classify);
        build.river_nodes.shrink_to_fit();
        build.nodes.reserve_exact(build.river_nodes.len());
        build
    }

    pub(crate) fn done(&self) -> bool {
        self.phase == BuildPhase::Done
    }

    /// Whether [`GraphBuild::step`] still reads its `down_of` and `info`: only while it gathers
    /// the nodes. The pass frees its routing and runoff once it does not.
    pub(crate) fn needs_sources(&self) -> bool {
        self.phase == BuildPhase::Nodes
    }

    /// The bytes it holds, by capacity.
    pub(crate) fn working_bytes(&self) -> usize {
        4 * (self.river_nodes.capacity()
            + self.upstream_start.capacity()
            + self.fill.capacity()
            + self.upstream.capacity()
            + self.pending.capacity()
            + self.down_bed.capacity()
            + self.bucket_start.capacity()
            + self.bucket_items.capacity())
            + self.nodes.capacity() * std::mem::size_of::<RiverNode>()
            + self.queue.capacity() * std::mem::size_of::<usize>()
            + self.bucket_caps.capacity() * 32
    }

    /// Does up to about `budget` units (a bucket's cap may finish past it); `(done, used)`. The
    /// arguments are [`RiverGraph::build`]'s and must be the same on every call.
    pub(crate) fn step(
        &mut self,
        lattice: &CubeLattice,
        down_of: &impl Fn(u32) -> Down,
        info: &impl Fn(u32) -> (f32, f32, f32),
        lakes: &[Lake],
        budget: u32,
    ) -> (bool, u32) {
        let r = self.river_nodes.len();
        let side = lattice.n.div_ceil(NEAR_BUCKET_TEXELS);
        let buckets = (6 * side * side) as usize;
        let mut used: u32 = 0;
        while used < budget && self.phase != BuildPhase::Done {
            used += 1;
            let k = self.next;
            let moved_on = match self.phase {
                BuildPhase::Nodes => self.nodes_step(k, r, down_of, info),
                BuildPhase::Count => self.count_step(k, r),
                BuildPhase::Prefix => self.prefix_step(k, r),
                BuildPhase::Link => self.link_step(k, r),
                BuildPhase::Pending => self.pending_step(k, r),
                BuildPhase::Seed => self.seed_step(k, r),
                BuildPhase::Beds => {
                    self.beds_step(r);
                    true
                }
                BuildPhase::FlatRuns => self.flat_runs_step(k, r, lattice),
                BuildPhase::Grade => self.grade_step(k, lattice),
                BuildPhase::Remin => self.remin_step(k, r, lattice),
                BuildPhase::DownBed => self.down_bed_step(k, r, buckets, lakes),
                BuildPhase::BucketCount => self.bucket_count_step(k, r, lattice),
                BuildPhase::BucketPrefix => self.bucket_prefix_step(k, r, buckets),
                BuildPhase::BucketFill => self.bucket_fill_step(k, r, buckets, lattice),
                BuildPhase::Caps => self.caps_step(k, buckets, lattice, &mut used),
                BuildPhase::Done => unreachable!("the loop stops at Done"),
            };
            if !moved_on {
                self.next += 1;
            }
        }
        (self.phase == BuildPhase::Done, used)
    }

    /// Takes the next river node in, with its receiver and flow. `true` once it moves on to the next phase.
    fn nodes_step(
        &mut self,
        k: usize,
        r: usize,
        down_of: &impl Fn(u32) -> Down,
        info: &impl Fn(u32) -> (f32, f32, f32),
    ) -> bool {
        if k == r {
            self.upstream_start = vec![0u32; r + 1];
            self.phase = BuildPhase::Count;
            self.next = 0;
            return true;
        }
        let v = self.river_nodes[k];
        let (q, a, elevation_m) = info(v);
        let (target, discharge_m3s, area_km2) = self.side.get(&k).copied().unwrap_or_else(|| {
            let (dq, da) = self.diverted.get(&k).copied().unwrap_or_default();
            (down_of(v), q - dq, a - da)
        });
        let down = match target {
            Down::River(j) => match self.river_nodes.partition_point(|&v| v < j) {
                t if self.river_nodes.get(t) == Some(&j) => Down::River(t as u32),
                _ => {
                    // Discharge never shrinks off a lake, so a river's receiver is
                    // a river unless it is ocean, lake or ice.
                    debug_assert!(false, "river node {v} drains to non-river land {j}");
                    Down::Ice(j)
                }
            },
            other => other,
        };
        self.nodes.push(RiverNode {
            node: v,
            down,
            area_km2,
            discharge_m3s,
            bed_m: elevation_m,
        });

        false
    }

    /// Counts each node's upstream links. `true` once it moves on to the next phase.
    fn count_step(&mut self, k: usize, r: usize) -> bool {
        if k == r {
            self.phase = BuildPhase::Prefix;
            self.next = 0;
            return true;
        }
        for t in outgoing(&self.river_nodes, k, self.nodes[k].down) {
            self.upstream_start[t as usize + 1] += 1;
        }

        false
    }

    /// Sums the counts into the upstream lists' starts. `true` once it moves on to the next phase.
    fn prefix_step(&mut self, k: usize, r: usize) -> bool {
        if k == r {
            self.fill = self.upstream_start.clone();
            self.upstream = vec![0u32; self.upstream_start[r] as usize];
            self.phase = BuildPhase::Link;
            self.next = 0;
            return true;
        }
        self.upstream_start[k + 1] += self.upstream_start[k];

        false
    }

    /// Fills in the upstream lists. `true` once it moves on to the next phase.
    fn link_step(&mut self, k: usize, r: usize) -> bool {
        if k == r {
            self.fill = Vec::new();
            self.phase = if self.settled {
                self.down_bed = Vec::with_capacity(r);
                BuildPhase::DownBed
            } else {
                self.pending = Vec::with_capacity(r);
                BuildPhase::Pending
            };
            self.next = 0;
            return true;
        }
        for t in outgoing(&self.river_nodes, k, self.nodes[k].down) {
            let t = t as usize;
            self.upstream[self.fill[t] as usize] = k as u32;
            self.fill[t] += 1;
        }

        false
    }

    /// Counts the links each node waits on. `true` once it moves on to the next phase.
    fn pending_step(&mut self, k: usize, r: usize) -> bool {
        if k == r {
            self.phase = BuildPhase::Seed;
            self.next = 0;
            return true;
        }
        self.pending
            .push(self.upstream_start[k + 1] - self.upstream_start[k]);

        false
    }

    /// Queues the nodes with nothing upstream. `true` once it moves on to the next phase.
    fn seed_step(&mut self, k: usize, r: usize) -> bool {
        if k == r {
            self.phase = BuildPhase::Beds;
            self.next = 0;
            return true;
        }
        if self.pending[k] == 0 {
            self.queue.push_back(k);
        }

        false
    }

    /// Lowers the beds downstream in topological order: one node a call.
    fn beds_step(&mut self, r: usize) {
        // `min` is exact, so any topological order gives the same beds.
        let Some(k) = self.queue.pop_front() else {
            debug_assert!(
                self.pending.iter().all(|&p| p == 0),
                "river links form a cycle"
            );
            self.pending = Vec::new();
            self.queue = VecDeque::new();
            self.flat_bed = self.nodes.iter().map(|n| n.bed_m).collect();
            self.run_up = vec![0.0; r];
            self.phase = BuildPhase::FlatRuns;
            self.next = 0;
            return;
        };
        self.order.push(k as u32);
        for t in outgoing(&self.river_nodes, k, self.nodes[k].down) {
            let t = t as usize;
            self.nodes[t].bed_m = self.nodes[t].bed_m.min(self.nodes[k].bed_m);
            self.pending[t] -= 1;
            if self.pending[t] == 0 {
                self.queue.push_back(t);
            }
        }
    }

    /// Measures how far each flat bed runs up. `true` once it moves on to the next phase.
    fn flat_runs_step(&mut self, k: usize, r: usize, lattice: &CubeLattice) -> bool {
        if k == self.order.len() {
            self.flat_end_bed = vec![0.0; r];
            self.flat_end = vec![(0.0, 0.0, 0.0); r];
            self.line = HashMap::new();
            self.phase = BuildPhase::Grade;
            self.next = 0;
            return true;
        }
        let v = self.order[k] as usize;
        let bed = self.flat_bed[v];
        let ups = self.upstream_start[v] as usize..self.upstream_start[v + 1] as usize;
        let mut run = 0.0f64;
        for &u in &self.upstream[ups] {
            let u = u as usize;
            if self.nodes[u].down == Down::River(v as u32) && self.flat_bed[u] == bed {
                let step = lattice.distance_m(self.nodes[u].node, self.nodes[v].node);
                run = run.max(self.run_up[u] + step);
            }
        }
        self.run_up[v] = run;

        false
    }

    /// Grades long flats down to their foot, downstream first. `true` once it moves on to the next phase.
    fn grade_step(&mut self, k: usize, lattice: &CubeLattice) -> bool {
        if k == self.order.len() {
            self.run_up = Vec::new();
            self.phase = BuildPhase::Remin;
            self.next = 0;
            return true;
        }
        // Downstream first: the reverse of the beds' order.
        let v = self.order[self.order.len() - 1 - k] as usize;
        let bed = self.flat_bed[v];
        let end = match self.nodes[v].down {
            Down::River(t) => {
                let t = t as usize;
                let step = lattice.distance_m(self.nodes[v].node, self.nodes[t].node);
                if self.flat_bed[t] < bed {
                    // The flat ends at `v`: its foot is the point within
                    // FLAT_DROP_MAX_M below it that the steepest line from the
                    // flat's top reaches, so every bed between lies on or above it.
                    let top = self.run_up[v];
                    let mut foot = (self.flat_bed[t], step);
                    let mut z = t;
                    let mut path = step;
                    while let Down::River(n) = self.nodes[z].down {
                        let n = n as usize;
                        path += lattice.distance_m(self.nodes[z].node, self.nodes[n].node);
                        if path > FLAT_DROP_MAX_M {
                            break;
                        }
                        let steeper = f64::from(bed - self.flat_bed[n]) * (top + foot.1)
                            > f64::from(bed - foot.0) * (top + path);
                        if steeper {
                            foot = (self.flat_bed[n], path);
                        }
                        z = n;
                    }
                    (foot.0, foot.1, top + foot.1, top + step)
                } else {
                    let (to_end, longest, flat) = self.flat_end[t];
                    (self.flat_end_bed[t], to_end + step, longest, flat)
                }
            }
            _ => (bed, 0.0, 0.0, 0.0),
        };
        let (below, to_end, longest, flat) = end;
        self.flat_end_bed[v] = below;
        self.flat_end[v] = (to_end, longest, flat);
        if flat > FINE_FLOOR_WINDOW_M && below < bed {
            let slope = f64::from(bed - below) / longest;
            let graded = f64::from(below) + slope * to_end;
            self.nodes[v].bed_m = (graded as f32).min(bed);
            self.line.insert(v as u32, (slope, to_end));
        }

        false
    }

    /// Carries graded lines down their drops and keeps beds falling. `true` once it moves on to the next phase.
    fn remin_step(&mut self, k: usize, r: usize, lattice: &CubeLattice) -> bool {
        if k == self.order.len() {
            self.order = Vec::new();
            self.flat_bed = Vec::new();
            self.flat_end_bed = Vec::new();
            self.flat_end = Vec::new();
            self.line = HashMap::new();
            self.down_bed = Vec::with_capacity(r);
            self.phase = BuildPhase::DownBed;
            self.next = 0;
            return true;
        }
        let v = self.order[k] as usize;
        let bed = self.nodes[v].bed_m;
        // A graded flat's line runs on down its drop to the foot.
        let (slope, to_end) = self.line.get(&(v as u32)).copied().unwrap_or((0.0, 0.0));
        if let Down::River(t) = self.nodes[v].down
            && slope > 0.0
        {
            let t = t as usize;
            let step = lattice.distance_m(self.nodes[v].node, self.nodes[t].node);
            let rest = to_end - step;
            if rest > 0.0 {
                let on_line = f64::from(bed) - slope * step;
                if (on_line as f32) < self.nodes[t].bed_m {
                    self.nodes[t].bed_m = on_line as f32;
                    self.line.insert(t as u32, (slope, rest));
                }
            }
        }
        for t in outgoing(&self.river_nodes, v, self.nodes[v].down) {
            let t = t as usize;
            self.nodes[t].bed_m = self.nodes[t].bed_m.min(bed);
        }

        false
    }

    /// Records the bed each node drains to. `true` once it moves on to the next phase.
    fn down_bed_step(&mut self, k: usize, r: usize, buckets: usize, lakes: &[Lake]) -> bool {
        if k == r {
            self.bucket_start = vec![0u32; buckets + 1];
            self.phase = BuildPhase::BucketCount;
            self.next = 0;
            return true;
        }
        let n = &self.nodes[k];
        self.down_bed.push(match n.down {
            Down::River(t) => self.nodes[t as usize].bed_m,
            Down::Ocean(_) => n.bed_m.min(0.0),
            Down::Lake(l, _) => n.bed_m.min(lakes[l as usize].level_m),
            Down::Ice(_) | Down::Sink(_) => n.bed_m,
        });

        false
    }

    /// Counts the nodes in each near bucket. `true` once it moves on to the next phase.
    fn bucket_count_step(&mut self, k: usize, r: usize, lattice: &CubeLattice) -> bool {
        if k == r {
            self.phase = BuildPhase::BucketPrefix;
            self.next = 0;
            return true;
        }
        self.bucket_start[near_bucket(lattice, self.nodes[k].node) + 1] += 1;

        false
    }

    /// Sums the bucket counts into their starts. `true` once it moves on to the next phase.
    fn bucket_prefix_step(&mut self, k: usize, r: usize, buckets: usize) -> bool {
        if k == buckets {
            self.fill = self.bucket_start.clone();
            self.bucket_items = vec![0u32; r];
            self.phase = BuildPhase::BucketFill;
            self.next = 0;
            return true;
        }
        self.bucket_start[k + 1] += self.bucket_start[k];

        false
    }

    /// Files each node in its bucket. `true` once it moves on to the next phase.
    fn bucket_fill_step(
        &mut self,
        k: usize,
        r: usize,
        buckets: usize,
        lattice: &CubeLattice,
    ) -> bool {
        if k == r {
            self.fill = Vec::new();
            self.bucket_caps = Vec::with_capacity(buckets);
            self.phase = BuildPhase::Caps;
            self.next = 0;
            return true;
        }
        let b = near_bucket(lattice, self.nodes[k].node);
        self.bucket_items[self.fill[b] as usize] = k as u32;
        self.fill[b] += 1;

        false
    }

    /// Bounds each bucket by a cap; charges its items to `used`. `true` once it moves on to the next phase.
    fn caps_step(
        &mut self,
        k: usize,
        buckets: usize,
        lattice: &CubeLattice,
        used: &mut u32,
    ) -> bool {
        if k == buckets {
            self.phase = BuildPhase::Done;
            return true;
        }
        let items =
            &self.bucket_items[self.bucket_start[k] as usize..self.bucket_start[k + 1] as usize];
        *used = used.saturating_add(items.len() as u32);
        let cap = match items.first() {
            None => [0.0; 4],
            Some(&first) => {
                let (face, col, row) = lattice.face_col_row(self.nodes[first as usize].node);
                let half = NEAR_BUCKET_TEXELS / 2;
                let mid = |c: u32| {
                    ((c / NEAR_BUCKET_TEXELS) * NEAR_BUCKET_TEXELS + half).min(lattice.n - 1)
                };
                let centre = crate::cube::texel_center_dir(face, mid(col), mid(row), lattice.n).0;
                let radius = items
                    .iter()
                    .map(|&i| angle(centre, lattice.dir(self.nodes[i as usize].node).0))
                    .fold(0.0, f64::max);
                [centre.x, centre.y, centre.z, radius]
            }
        };
        self.bucket_caps.push(cap);

        false
    }

    /// The graph, once [`step`](Self::step) has returned done.
    pub(crate) fn finish(self) -> RiverGraph {
        assert!(self.done(), "the graph build is not finished");
        RiverGraph {
            nodes: self.nodes,
            upstream_start: self.upstream_start,
            upstream: self.upstream,
            down_bed: self.down_bed,
            bucket_start: self.bucket_start,
            bucket_items: self.bucket_items,
            bucket_caps: self.bucket_caps,
        }
    }
}

/// Bytes for [`super::codec`]: every list whole, in field order.
impl RiverGraph {
    pub(crate) fn write(&self, w: &mut crate::region::grid_codec::Writer) {
        w.len(self.nodes.len());
        for n in &self.nodes {
            w.u32(n.node);
            let (tag, a, b) = match n.down {
                Down::River(i) => (0, i, 0),
                Down::Ocean(v) => (1, v, 0),
                Down::Lake(l, v) => (2, u32::from(l), v),
                Down::Ice(v) => (3, v, 0),
                Down::Sink(v) => (4, v, 0),
            };
            w.u8(tag);
            w.u32(a);
            w.u32(b);
            w.f32(n.area_km2);
            w.f32(n.discharge_m3s);
            w.f32(n.bed_m);
        }
        w.u32s(&self.upstream_start);
        w.u32s(&self.upstream);
        w.f32s(&self.down_bed);
        w.u32s(&self.bucket_start);
        w.u32s(&self.bucket_items);
        w.len(self.bucket_caps.len());
        for cap in &self.bucket_caps {
            for x in cap {
                w.f64(*x);
            }
        }
    }

    /// Both adjacency and spatial lookup use offsets into lists of river indices.
    /// Validate them once at the wire boundary, before any slices are taken.
    pub(super) fn valid_indices(&self, lattice: CubeLattice, cells: u32, lakes: usize) -> bool {
        let count = self.nodes.len();
        let valid_list = |offsets: &[u32], items: &[u32], groups: usize| {
            offsets.len() == groups + 1
                && offsets.first() == Some(&0)
                && offsets
                    .last()
                    .is_some_and(|&end| end as usize == items.len())
                && offsets.is_sorted()
                && items.iter().all(|&i| (i as usize) < count)
        };
        let side = lattice.n.div_ceil(NEAR_BUCKET_TEXELS) as usize;
        self.down_bed.len() == count
            && self.bucket_items.len() == count
            && self.bucket_caps.len() == 6 * side * side
            && valid_list(
                &self.bucket_start,
                &self.bucket_items,
                self.bucket_caps.len(),
            )
            && valid_list(&self.upstream_start, &self.upstream, count)
            // A delta fork's arms repeat their head's lattice node ([`GraphBuild::with_deltas`]),
            // so the nodes ascend but are not strictly increasing.
            && self.nodes.is_sorted_by_key(|n| n.node)
            && self.nodes.iter().all(|node| {
                node.node < cells
                    && match node.down {
                        Down::River(i) => (i as usize) < count,
                        Down::Lake(l, v) => (l as usize) < lakes && v < cells,
                        Down::Ocean(v) | Down::Ice(v) | Down::Sink(v) => v < cells,
                    }
            })
    }

    pub(crate) fn read(
        r: &mut crate::region::grid_codec::Reader,
    ) -> Result<RiverGraph, crate::region::grid_codec::GridDecodeError> {
        use crate::region::grid_codec::GridDecodeError;
        let n = r.len(25)?;
        let mut nodes = Vec::with_capacity(n);
        for _ in 0..n {
            let node = r.u32()?;
            let (tag, a, b) = (r.u8()?, r.u32()?, r.u32()?);
            let down = match tag {
                0 => Down::River(a),
                1 => Down::Ocean(a),
                2 => Down::Lake(
                    u16::try_from(a).map_err(|_| GridDecodeError::Invalid("river lake"))?,
                    b,
                ),
                3 => Down::Ice(a),
                4 => Down::Sink(a),
                _ => return Err(GridDecodeError::Invalid("river down")),
            };
            nodes.push(RiverNode {
                node,
                down,
                area_km2: r.f32()?,
                discharge_m3s: r.f32()?,
                bed_m: r.f32()?,
            });
        }
        let upstream_start = r.u32s()?;
        let upstream = r.u32s()?;
        let down_bed = r.f32s()?;
        let bucket_start = r.u32s()?;
        let bucket_items = r.u32s()?;
        let caps = r.len(32)?;
        let mut bucket_caps = Vec::with_capacity(caps);
        for _ in 0..caps {
            bucket_caps.push([r.f64()?, r.f64()?, r.f64()?, r.f64()?]);
        }
        Ok(RiverGraph {
            nodes,
            upstream_start,
            upstream,
            down_bed,
            bucket_start,
            bucket_items,
            bucket_caps,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{RiverChain, river_hydro};

    const N: u32 = 819;
    const LAT: CubeLattice = CubeLattice { n: N };

    fn eq(col: u32) -> u32 {
        LAT.node(crate::cube::CubeFace::PosX, col, 409)
    }

    /// The beds down a chain east along an equator row, `bed(k)` at its k-th node.
    fn beds(count: u32, bed: impl Fn(u32) -> f32) -> Vec<f32> {
        let cols: Vec<u32> = (380..380 + count).collect();
        let chain = RiverChain {
            nodes: cols.iter().map(|&c| eq(c)).collect(),
            q: vec![500.0; cols.len()],
            bed: (0..count).map(&bed).collect(),
            end: Down::Ocean(eq(380 + count)),
        };
        let hydro = river_hydro(LAT, &[chain], vec![]);
        let graph = &hydro.rivers;
        cols.iter()
            .map(|&c| {
                let n = graph
                    .nodes()
                    .iter()
                    .find(|n| n.node == eq(c))
                    .expect("a river node");
                n.bed_m
            })
            .collect()
    }

    /// A 24-node flat (about 370 km at 15.6 km a step) at 200 m that falls to 150 m over two
    /// steps grades evenly from its top to the foot; the beds below keep theirs.
    #[test]
    fn a_long_flat_grades_down_to_the_foot_of_its_drop() {
        let bed = |k: u32| match k {
            0..=23 => 200.0,
            24 => 180.0,
            25 => 150.0,
            k => 150.0 - (k - 25) as f32,
        };
        let got = beds(32, bed);
        assert_eq!(got[0], 200.0, "the flat's top keeps its bed");
        let step = 50.0 / 25.0;
        for k in 1..=25 {
            let want = 200.0 - step * k as f32;
            assert!(
                (got[k] - want).abs() < 0.5,
                "node {k}: {} vs {want}: {got:?}",
                got[k]
            );
        }
        for k in 26..32 {
            assert_eq!(got[k], bed(k as u32), "below the foot: {got:?}");
        }
    }

    /// A flat no longer than the fine floor's window keeps its beds, as does a long flat that
    /// ends in the ocean.
    #[test]
    fn short_flats_and_flats_into_the_sea_keep_their_beds() {
        // 7 steps of 15.6 km, 109 km.
        let short = |k: u32| match k {
            0..=6 => 200.0,
            k => 100.0 - k as f32,
        };
        let got = beds(12, short);
        assert!((0..12).all(|k| got[k] == short(k as u32)), "{got:?}");
        let got = beds(30, |_| 200.0);
        assert!(got.iter().all(|&b| b == 200.0), "{got:?}");
    }
}

#[cfg(test)]
mod codec_tests {
    use super::*;

    #[test]
    fn invalid_graph_indices_are_rejected_by_the_era_decoder() {
        let lattice = CubeLattice { n: 2 };
        let graph = RiverGraph::build(&lattice, vec![1], Down::Sink, |_| (0., 0., 0.), &[]);
        let decode = |g| {
            let era = crate::hydrology::EraHydrology::with_rivers(lattice, vec![], g);
            crate::hydrology::EraHydrology::from_bytes(&era.to_bytes())
        };
        assert!(decode(graph.clone()).is_ok());
        for corrupt in [
            (|g: &mut RiverGraph| g.upstream_start[1] = 1) as fn(&mut RiverGraph),
            |g| g.bucket_items[0] = 1,
            |g| g.nodes[0].down = Down::River(1),
            |g| g.nodes[0].down = Down::Lake(0, 0),
            |g| g.down_bed.clear(),
        ] {
            let mut bad = graph.clone();
            corrupt(&mut bad);
            assert!(decode(bad).is_err());
        }
    }
}
