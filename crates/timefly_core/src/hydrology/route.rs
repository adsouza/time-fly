//! Priority-flood routing (design §4.1, steps 1 and 2): the ocean, the filled surface, one
//! receiver per node and the basins. Resumable, so the shell can time-slice it on the web; the
//! result does not depend on how the work is sliced.
//!
//! The rules, which the golden fixture (`tests/fixtures/hydro_golden.json`) and the Python
//! reference pin:
//!
//! - **Ocean:** nodes with `e < 0`, by 8-connected component. Start from the largest component
//!   (ties: the lowest node id). Repeat until nothing changes: dilate the ocean by
//!   `ceil(OCEAN_STRAIT_M / spacing)` graph steps through any node, and add every below-zero
//!   component the dilation touches. Dilated land stays land.
//! - **The course corridor** ([`Routing::with_corridor`], Task 11d fix round 3): a burnt
//!   course's interior node that the rules above make ocean is land after all, at its course's
//!   land-chain elevation (never below 0 m): ETOPO's channel and lagoon floors otherwise carry
//!   the sea up estuaries. The labelling itself is unchanged. Each course's corridor ends at its
//!   first such node below [`OPEN_SEA_M`] (open sea: a line drawn past the coast), which
//!   becomes one of the ends an inland node may drain to.
//! - **Estuary mouths** ([`Routing::with_mouths`], 2026-12-04): after the corridor, a node that
//!   surveyed water covers outside every course's interior (the pass decides which) and that is
//!   not ocean turns ocean, at `min(e, 0)`, where some ocean node lies within
//!   `ceil(SURVEYED_SEA_REACH_M / spacing)` graph steps through any node. A mapped river whose
//!   course stops at the head of an estuary narrower than the lattice (the Hudson's at
//!   Peekskill) meets the sea there, and so does any other water reaching a bay or fjord the DEM
//!   fills in (New Jersey's Hackensack ends in Newark Bay), instead of routing on over the land
//!   to the lattice's own ocean (across Brooklyn).
//! - **Course order** ([`Routing::with_courses`], Task 11d fix round 4): after the corridor,
//!   each burnt course's interior node that is land, whose course successor is its neighbour and
//!   land or a course's end, is *held*: the flood reaches it from its successor alone, so its
//!   parent and its receiver are the successor and its filled level is never below the
//!   successor's. The successors hold no loop, so every held node is reached; should the flood
//!   reseed at one, it is held no more. Submerged (2026-12-05): a held node below the sea that
//!   the flood meets from another neighbour at a level more than `DEPRESSION_EPS_M` over it is
//!   reached from that neighbour and held no more ([`Routed::submerged`] keeps its successor for
//!   the basin's rewrite). The Jordan, reached only up from the Dead Sea at its 138 m rim, cut
//!   the Sea of Galilee's basin off from it, and the lake spilled west to the Mediterranean at
//!   132 m. Only below the sea (rifts and the Caspian's rivers): on every course it rerouted
//!   about 900 nodes through the lattice's depressions and shrank Athabasca from 6,190 to
//!   377 km² at 100 years ago. Not where the course runs on down to an ocean node (New Orleans,
//!   2026-12-05): the Mississippi's burnt bed below the sea there drained to Lake Pontchartrain.
//! - **Inland nodes** ([`Routing::with_inland`]): an ocean node that ends no course pushes no
//!   inland neighbour in the flood, so an inland node's parent is never such an ocean node.
//!   Should the flood run out with nodes unreached, the lowest of them seeds it again.
//! - **Sinks** ([`Routing::with_sinks`], Task 11d fix round 2): for each `(node, level)` of an
//!   endorheic lake, the non-ocean nodes with `e ≤ level` 8-connected to `node` (none if `node`
//!   is ocean or above `level`) are pushed first, keyed `(level, seq)`, with `filled = level` and
//!   no parent: they seed the flood like the sea at that level, and have no receiver. They make
//!   one basin together (whatever `e − level`), its exit the first popped, its rim the exit.
//! - **Ridged steps** ([`Routing::with_blocked`], Task 11g): a blocked `(u, c)` (a node off
//!   today's courses and a course node across a ridge, [`super::ridged`]) is no step for `u`: the
//!   flood never reaches `u` from `c`, and `u` never takes `c` as its receiver.
//! - **Flood:** push every ocean node with a non-ocean neighbour, in ascending id, keyed
//!   `(e, seq)`. Pop the minimum `(filled, seq)`; for each unvisited non-ocean neighbour `n`, in
//!   neighbour order: `filled[n] = max(e[n], filled[c])`, `parent[n] = c`, push
//!   `(filled[n], seq++)`. `seq` is a running u64; f32 keys compare by total order. With no ocean
//!   at all, seed the lowest node (ties: the lowest id).
//! - **Receiver:** a held node's successor. Otherwise the neighbour with a strictly lower filled
//!   level and the largest
//!   `(filled[i] − filled[j]) / distance` (ties: first in neighbour order); with none strictly
//!   lower, the parent. A burnt course's interior node ([`Routing::with_inland`]) takes no ocean
//!   neighbour as its receiver unless that neighbour ends a course: a course meets the sea only
//!   at its own end (Task 11d fix rounds 2 and 3).
//! - **Basins:** 8-connected components of nodes with `filled > e + DEPRESSION_EPS_M` at one
//!   filled level (without held nodes neighbouring depressed nodes always share it). The exit
//!   is the basin node popped first; the rim is its parent. Every other basin node whose receiver
//!   leaves the basin is redirected to the exit, so pop order is a topological order (receiver
//!   before node).

use super::HydroGraph;
use super::params::{DEPRESSION_EPS_M, OCEAN_STRAIT_M, OPEN_SEA_M, SURVEYED_SEA_REACH_M};
use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// `Routed::receiver` for a node with no receiver: an ocean node, or the seed of a graph with no
/// ocean.
pub const RECEIVER_NONE: u8 = 8;
/// `Routed::receiver` for a basin node redirected to its basin's exit, which need not be a
/// neighbour.
pub const RECEIVER_EXIT: u8 = 9;
/// `Routed::basin_of` for a node in no basin.
pub const NO_BASIN: u32 = u32::MAX;

const NO_PARENT: u8 = RECEIVER_NONE;
/// A parent slot's flag for a node held to its course successor ([`Routing::with_courses`]):
/// the low bits name the successor's neighbour index.
const FORCED: u8 = 0x10;
const NEIGHBOUR_BITS: u8 = 0x0f;
const NO_COMPONENT: u32 = u32::MAX;

/// A depression on the filled surface: where a lake may stand (Task 3 decides how full).
#[derive(Clone, Debug, PartialEq)]
pub struct Basin {
    /// The basin's nodes, sorted by id.
    pub nodes: Vec<u32>,
    /// The filled level, the same at every node of the basin.
    pub spill_m: f32,
    /// The basin node popped first; the rest of the basin drains to it.
    pub exit: u32,
    /// The exit's parent, outside the basin: where the basin spills.
    pub rim: u32,
}

/// The routing of one elevation field over one graph.
#[derive(Clone, Debug, PartialEq)]
pub struct Routed {
    /// The elevation routed, one value per node.
    pub elevation_m: Vec<f32>,
    pub ocean: Vec<bool>,
    /// The depression-filled surface. Equal to the elevation on the ocean.
    pub filled_m: Vec<f32>,
    /// The neighbour index of each node's receiver, or [`RECEIVER_NONE`] or [`RECEIVER_EXIT`].
    /// Read it through [`receiver_of`].
    pub receiver: Vec<u8>,
    /// The non-ocean nodes in pop order: every receiver comes before its node.
    pub order: Vec<u32>,
    /// Basins in the order their exits were popped. With data lakes, `HydroPrep` appends the
    /// data's flats after them (their `spill_m` is the flat's level).
    pub basins: Vec<Basin>,
    /// Each node's index into `basins`, or [`NO_BASIN`].
    pub basin_of: Vec<u32>,
    /// The nodes held to their course successors ([`Routing::with_courses`]), sorted: a basin's
    /// rewrite keeps such a receiver where it leads a step closer to the basin's lake.
    pub held: Vec<u32>,
    /// Held nodes the flood reached from beside, under its level, so held no more, each with
    /// its course successor's neighbour slot, sorted: a basin's rewrite keeps that successor
    /// where it leads a step closer to the basin's lake, as for a held node.
    pub submerged: Vec<(u32, u8)>,
    /// The ridged steps ([`Routing::with_blocked`]), sorted: a basin's rewrite takes none of
    /// them where it has another way (Task 11g).
    pub blocked: Vec<(u32, u32)>,
}

/// The node `i` drains to, or `None` for the ocean and a no-ocean graph's seed.
pub fn receiver_of(g: &impl HydroGraph, routed: &Routed, i: u32) -> Option<u32> {
    match routed.receiver[i as usize] {
        RECEIVER_NONE => None,
        RECEIVER_EXIT => Some(routed.basins[routed.basin_of[i as usize] as usize].exit),
        k => g.neighbours(i)[usize::from(k)],
    }
}

/// An f32 as a u32 whose unsigned order is [`f32::total_cmp`]'s.
fn ordered(x: f32) -> u32 {
    let bits = x.to_bits();
    if bits & 0x8000_0000 != 0 {
        !bits
    } else {
        bits | 0x8000_0000
    }
}

/// The larger of `a` and `b` by total order.
fn max_total(a: f32, b: f32) -> f32 {
    if a.total_cmp(&b).is_ge() { a } else { b }
}

/// The neighbour index of `of` among `at`'s neighbours.
fn back_index(g: &impl HydroGraph, at: u32, of: u32) -> u8 {
    let k = g.neighbours(at).iter().position(|&j| j == Some(of));
    k.expect("hydrology graphs have symmetric neighbours") as u8
}

/// Nodes per unit call in [`Phase::Steps`] and [`Phase::Ocean`].
const BLOCK_UNITS: u32 = 1024;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Phase {
    /// Labelling below-zero components; `next` is the next id to scan.
    Label {
        next: u32,
    },
    /// Filling the dilation's step counts, then making component `c` (the largest) ocean from
    /// its `k`-th node on, in blocks: in one unit they took 6.8 ms at n = 900 (rivers and
    /// lakes Task 10, fix round 1).
    Steps {
        c: u32,
    },
    Ocean {
        c: u32,
        k: u32,
    },
    /// Dilating the ocean across straits.
    Dilate,
    /// Holding course nodes to their successors, from the `k`-th.
    Courses {
        k: u32,
    },
    /// Growing and pushing the endorheic lakes' sinks.
    Sinks,
    /// Pushing the flood's seeds; `next` is the next id to scan.
    Seed {
        next: u32,
    },
    Flood,
    /// Picking receivers; `next` is the next id.
    Receivers {
        next: u32,
    },
    /// Labelling basins; `next` is the next position in pop order.
    Basins {
        next: u32,
    },
    /// Redirecting basin `basin`'s nodes from `k` on.
    Redirect {
        basin: u32,
        k: u32,
    },
    Done,
}

/// A resumable router. Call [`Routing::step`] with the same graph until it returns `true`, then
/// [`Routing::finish`].
pub struct Routing {
    coast_land: Vec<bool>,
    elevation: Vec<f32>,
    strait_m: f64,
    phase: Phase,
    queue: VecDeque<u32>,
    // Below-zero components, numbered in scan order (so by their lowest id), and the dilation's
    // step counts. Freed once the ocean is known.
    component: Vec<u32>,
    component_start: Vec<u32>,
    component_nodes: Vec<u32>,
    component_ocean: Vec<bool>,
    steps: Vec<u32>,
    reach: u32,
    lowest: u32,
    ocean: Vec<bool>,
    ocean_count: u32,
    any_ocean: bool,
    heap: BinaryHeap<Reverse<(u32, u64, u32)>>,
    seq: u64,
    visited: Vec<bool>,
    filled: Vec<f32>,
    parent: Vec<u8>,
    order: Vec<u32>,
    receiver: Vec<u8>,
    basins: Vec<Basin>,
    basin_of: Vec<u32>,
    open: Option<Basin>,
    units: u64,
    /// Nodes (sorted) that take no ocean neighbour as their receiver.
    inland: Vec<u32>,
    /// Nodes (sorted) that end a burnt course: the only ocean an inland node may drain to.
    ends: Vec<u32>,
    /// Each course's interior nodes below the sea, in course order: `(node, land elevation,
    /// own elevation)`.
    corridor: Vec<Vec<(u32, f32, f32)>>,
    /// Course ends in surveyed water, sorted ([`Routing::with_mouths`]).
    mouths: Vec<u32>,
    /// Non-ocean nodes the flood has reached.
    reached: u32,
    /// The corridor's nodes made land (sorted), while it is applied.
    made_land: Vec<u32>,
    /// Burnt courses' interior nodes and their course successors, sorted by node.
    courses: Vec<(u32, u32)>,
    /// The nodes held to them, sorted.
    held: Vec<u32>,
    /// Held nodes below the sea whose course runs on down to the ocean, sorted: the flood never
    /// reaches them from beside (module docs, Course order).
    seaward: Vec<u32>,
    /// Held nodes the flood reached from beside, under its level, with their successor's
    /// neighbour slot; sorted once the flood ends (see `flood`).
    submerged: Vec<(u32, u8)>,
    /// Endorheic lakes' `(node, level)`, and once grown, each node's sink flag (empty with none).
    sink_points: Vec<(u32, f32)>,
    sink: Vec<bool>,
    /// Ridged `(node, course node)` steps neither the flood nor the receivers take, sorted.
    blocked: Cow<'static, [(u32, u32)]>,
    /// One bit per node: some ridged step leads into it (empty with none), so most checks are a
    /// bit test.
    blocked_into: Vec<u64>,
}

impl Routing {
    /// A router for `elevation_m`, one value per graph node.
    pub fn new(elevation_m: Vec<f32>) -> Self {
        Self::with_strait_m(elevation_m, OCEAN_STRAIT_M)
    }

    /// As [`Routing::new`], with another strait reach (tests show it is what decides).
    pub(crate) fn with_strait_m(elevation_m: Vec<f32>, strait_m: f64) -> Self {
        let len = elevation_m.len();
        assert!(u32::try_from(len).is_ok(), "too many nodes");
        // Arrays the later phases need are allocated when those phases start, so they do not add
        // to the ocean dilation's peak (`working_bytes`).
        Self {
            filled: Vec::new(),
            elevation: elevation_m,
            coast_land: Vec::new(),
            strait_m,
            phase: Phase::Label { next: 0 },
            queue: VecDeque::new(),
            component: vec![NO_COMPONENT; len],
            component_start: Vec::new(),
            component_nodes: Vec::new(),
            component_ocean: Vec::new(),
            steps: Vec::new(),
            reach: 0,
            lowest: 0,
            ocean: vec![false; len],
            ocean_count: 0,
            any_ocean: false,
            heap: BinaryHeap::new(),
            seq: 0,
            visited: Vec::new(),
            parent: Vec::new(),
            order: Vec::new(),
            receiver: Vec::new(),
            basins: Vec::new(),
            basin_of: Vec::new(),
            open: None,
            units: 0,
            inland: Vec::new(),
            ends: Vec::new(),
            corridor: Vec::new(),
            mouths: Vec::new(),
            reached: 0,
            made_land: Vec::new(),
            courses: Vec::new(),
            held: Vec::new(),
            seaward: Vec::new(),
            submerged: Vec::new(),
            sink_points: Vec::new(),
            sink: Vec::new(),
            blocked: Cow::Borrowed(&[]),
            blocked_into: Vec::new(),
        }
    }

    /// The router, with ridged steps `(node, course node)`, sorted (Task 11g; the module's
    /// rules): `node` neither is reached from the course node nor drains to it.
    pub fn with_blocked(mut self, blocked: impl Into<Cow<'static, [(u32, u32)]>>) -> Self {
        let blocked = blocked.into();
        debug_assert!(blocked.is_sorted());
        self.blocked_into = if blocked.is_empty() {
            Vec::new()
        } else {
            let mut bits = vec![0u64; self.elevation.len().div_ceil(64)];
            for &(_, c) in blocked.iter() {
                bits[(c / 64) as usize] |= 1 << (c % 64);
            }
            bits
        };
        self.blocked = blocked;
        self
    }

    /// Whether the step from `u` to `c` is ridged ([`Routing::with_blocked`]).
    fn is_blocked(&self, u: u32, c: u32) -> bool {
        self.blocked_into
            .get((c / 64) as usize)
            .is_some_and(|w| w >> (c % 64) & 1 == 1)
            && self.blocked.binary_search(&(u, c)).is_ok()
    }

    /// The router, with each burnt course's interior nodes below the sea in course order,
    /// `(node, land elevation, own elevation)`: any the rules make ocean stays land at its land
    /// elevation, up to the course's first open-sea node (Task 11d fix round 3).
    pub fn with_corridor(mut self, corridor: Vec<Vec<(u32, f32, f32)>>) -> Self {
        self.corridor = corridor;
        self
    }

    /// The router, with the nodes that surveyed water covers outside every course's interior
    /// (sorted): any that is not ocean, with an ocean node within [`SURVEYED_SEA_REACH_M`] of
    /// graph steps, turns ocean (the module's rules).
    pub fn with_mouths(mut self, mouths: Vec<u32>) -> Self {
        debug_assert!(mouths.is_sorted());
        self.mouths = mouths;
        self
    }

    /// The router, with burnt courses' interior nodes and their course successors (sorted by
    /// node): each drains to its successor (Task 11d fix round 4; the module's rules).
    pub fn with_courses(mut self, courses: Vec<(u32, u32)>) -> Self {
        debug_assert!(courses.is_sorted());
        self.courses = courses;
        self
    }

    fn is_inland(&self, i: u32) -> bool {
        self.inland.binary_search(&i).is_ok()
    }

    fn is_end(&self, i: u32) -> bool {
        self.ends.binary_search(&i).is_ok()
    }

    /// The router, with each endorheic lake's `(node, level)` seeding the flood like the sea at
    /// its level (Task 11d fix round 2; the module's rules).
    pub fn with_sinks(mut self, points: Vec<(u32, f32)>) -> Self {
        self.sink_points = points;
        self
    }

    /// The router, with `inland` (sorted node ids) never draining into an ocean neighbour: a
    /// burnt course's nodes other than its end (Task 11d fix round 2).
    pub fn with_inland(mut self, inland: Vec<u32>, ends: Vec<u32>) -> Self {
        debug_assert!(inland.is_sorted() && ends.is_sorted());
        self.inland = inland;
        self.ends = ends;
        self
    }

    /// Does up to `budget` units of work (one unit is a node visit or a heap pop) and returns
    /// `true` once routing is complete. `g` must be the same graph on every call.
    pub fn step(&mut self, g: &impl HydroGraph, budget: u32) -> bool {
        assert_eq!(
            g.len() as usize,
            self.elevation.len(),
            "one elevation per node"
        );
        let mut left = budget;
        while left > 0 && self.phase != Phase::Done {
            let cost = self.unit(g);
            self.units += u64::from(cost);
            left = left.saturating_sub(cost);
        }
        self.phase == Phase::Done
    }

    /// The units of work done so far.
    pub fn units_done(&self) -> u64 {
        self.units
    }

    /// The bytes the router holds now, by capacity.
    pub fn working_bytes(&self) -> usize {
        use std::mem::size_of;
        let basins: usize = self
            .basins
            .iter()
            .chain(self.open.as_ref())
            .map(|b| size_of::<Basin>() + b.nodes.capacity() * 4)
            .sum();
        4 * (self.elevation.capacity()
            + self.filled.capacity()
            + self.component.capacity()
            + self.component_start.capacity()
            + self.component_nodes.capacity()
            + self.steps.capacity()
            + self.queue.capacity()
            + self.order.capacity()
            + self.basin_of.capacity()
            + self.inland.capacity()
            + self.ends.capacity()
            + self.mouths.capacity()
            + self.made_land.capacity()
            + 2 * self.courses.capacity()
            + self.held.capacity()
            + self.seaward.capacity()
            + 8 * self.submerged.capacity()
            + 3 * self.corridor.iter().map(Vec::capacity).sum::<usize>()
            + 2 * self.sink_points.capacity())
            + self.sink.capacity()
            + self.coast_land.capacity()
            + self.component_ocean.capacity()
            + self.ocean.capacity()
            + self.visited.capacity()
            + self.parent.capacity()
            + self.receiver.capacity()
            + self.heap.capacity() * size_of::<Reverse<(u32, u64, u32)>>()
            + match &self.blocked {
                Cow::Owned(v) => 8 * v.capacity(),
                Cow::Borrowed(_) => 0,
            }
            + 8 * self.blocked_into.capacity()
            + basins
    }

    /// The result. Panics unless [`Routing::step`] has returned `true`.
    pub fn finish(self) -> Routed {
        assert_eq!(self.phase, Phase::Done, "routing is not finished");
        Routed {
            elevation_m: self.elevation,
            ocean: self.ocean,
            filled_m: self.filled,
            receiver: self.receiver,
            order: self.order,
            basins: self.basins,
            basin_of: self.basin_of,
            held: self.held,
            submerged: self.submerged,
            blocked: self.blocked.into_owned(),
        }
    }

    fn len(&self) -> u32 {
        self.elevation.len() as u32
    }

    /// One unit of work. Returns its cost, at least 1.
    fn unit(&mut self, g: &impl HydroGraph) -> u32 {
        match self.phase {
            Phase::Label { next } => self.label(g, next),
            Phase::Steps { c } => self.fill_steps(c),
            Phase::Ocean { c, k } => self.add_largest(c, k),
            Phase::Dilate => self.dilate(g),
            Phase::Courses { k } => self.hold_courses(g, k),
            Phase::Sinks => self.sinks(g),
            Phase::Seed { next } => self.seed(g, next),
            Phase::Flood => self.flood(g),
            Phase::Receivers { next } => self.pick_receiver(g, next),
            Phase::Basins { next } => self.label_basin(g, next),
            Phase::Redirect { basin, k } => self.redirect(g, basin, k),
            Phase::Done => 1,
        }
    }

    /// Surveyed dry land can stand below mean sea level.
    pub(crate) fn with_coast_land(mut self, nodes: &[u32]) -> Self {
        if !nodes.is_empty() {
            self.coast_land = vec![false; self.elevation.len()];
            for &v in nodes {
                self.coast_land[v as usize] = true;
            }
        }
        self
    }

    fn below_coast(&self, i: usize) -> bool {
        self.elevation[i] < 0.0 && !self.coast_land.get(i).copied().unwrap_or(false)
    }

    fn label(&mut self, g: &impl HydroGraph, next: u32) -> u32 {
        if let Some(v) = self.queue.pop_front() {
            let c = self.component[v as usize];
            for u in g.neighbours(v).into_iter().flatten() {
                let uu = u as usize;
                if self.below_coast(uu) && self.component[uu] == NO_COMPONENT {
                    self.component[uu] = c;
                    self.component_nodes.push(u);
                    self.queue.push_back(u);
                }
            }
            return 1;
        }
        if next == self.len() {
            self.start_dilation(g);
            return 1;
        }
        let i = next as usize;
        let e = self.elevation[i];
        if e.total_cmp(&self.elevation[self.lowest as usize]).is_lt() {
            self.lowest = next;
        }
        if self.below_coast(i) && self.component[i] == NO_COMPONENT {
            self.component[i] = self.component_start.len() as u32;
            self.component_start.push(self.component_nodes.len() as u32);
            self.component_nodes.push(next);
            self.queue.push_back(next);
        }
        self.phase = Phase::Label { next: next + 1 };
        1
    }

    fn start_dilation(&mut self, g: &impl HydroGraph) {
        self.component_start.push(self.component_nodes.len() as u32);
        let count = self.component_start.len() - 1;
        self.component_ocean = vec![false; count];
        let size = |c: usize| self.component_start[c + 1] - self.component_start[c];
        let mut largest: Option<usize> = None;
        for c in 0..count {
            if largest.is_none_or(|l| size(c) > size(l)) {
                largest = Some(c);
            }
        }
        match largest {
            Some(c) => {
                self.reach = (self.strait_m / g.mean_spacing_m()).ceil() as u32;
                self.steps = Vec::with_capacity(self.elevation.len());
                self.phase = Phase::Steps { c: c as u32 };
            }
            None => self.end_ocean(g),
        }
    }

    /// Up to [`BLOCK_UNITS`] more step counts, all `u32::MAX`; then component `c` turns ocean.
    fn fill_steps(&mut self, c: u32) -> u32 {
        let len = self.elevation.len();
        let n = (len - self.steps.len()).min(BLOCK_UNITS as usize);
        self.steps.resize(self.steps.len() + n, u32::MAX);
        if self.steps.len() == len {
            let c = c as usize;
            self.component_ocean[c] = true;
            self.any_ocean = true;
            self.ocean_count += self.component_start[c + 1] - self.component_start[c];
            self.phase = Phase::Ocean {
                c: c as u32,
                k: self.component_start[c],
            };
        }
        (n as u32).max(1)
    }

    /// [`Routing::add_component`]'s nodes for the largest component, from its `k`-th node, up
    /// to [`BLOCK_UNITS`] of them; then the dilation.
    fn add_largest(&mut self, c: u32, k: u32) -> u32 {
        let end = self.component_start[c as usize + 1];
        let stop = end.min(k.saturating_add(BLOCK_UNITS));
        for i in k..stop {
            let v = self.component_nodes[i as usize];
            self.ocean[v as usize] = true;
            self.steps[v as usize] = 0;
            self.queue.push_back(v);
        }
        self.phase = if stop == end {
            Phase::Dilate
        } else {
            Phase::Ocean { c, k: stop }
        };
        (stop - k).max(1)
    }

    /// Makes component `c` ocean, at step 0. Returns the nodes visited.
    fn add_component(&mut self, c: usize) -> u32 {
        self.component_ocean[c] = true;
        self.any_ocean = true;
        let (start, end) = (self.component_start[c], self.component_start[c + 1]);
        self.ocean_count += end - start;
        for k in start..end {
            let v = self.component_nodes[k as usize];
            self.ocean[v as usize] = true;
            self.steps[v as usize] = 0;
            self.queue.push_back(v);
        }
        end - start
    }

    /// One node of the strait dilation. A node's step count only ever falls, and a node is
    /// expanded again when it does, so the result is the fixed point whatever the visit order.
    fn dilate(&mut self, g: &impl HydroGraph) -> u32 {
        let Some(v) = self.queue.pop_front() else {
            self.end_ocean(g);
            return 1;
        };
        let d = self.steps[v as usize];
        let mut cost = 1;
        if d < self.reach {
            for u in g.neighbours(v).into_iter().flatten() {
                let uu = u as usize;
                if d + 1 < self.steps[uu] {
                    self.steps[uu] = d + 1;
                    let c = self.component[uu];
                    if c != NO_COMPONENT && !self.component_ocean[c as usize] {
                        cost += self.add_component(c as usize);
                    } else {
                        self.queue.push_back(u);
                    }
                }
            }
        }
        cost
    }

    fn end_ocean(&mut self, g: &impl HydroGraph) {
        self.coast_land = Vec::new();
        // The course corridor: interior course nodes the sea reached are land, up to each
        // course's first open-sea node, which ends it. A node another course already made land
        // keeps the lower land elevation.
        for course in std::mem::take(&mut self.corridor) {
            for (v, r, e) in course {
                let i = v as usize;
                if !self.ocean[i] {
                    if self.made_land.binary_search(&v).is_ok() {
                        self.elevation[i] = self.elevation[i].min(r);
                    }
                    continue;
                }
                if e < OPEN_SEA_M {
                    if let Err(at) = self.ends.binary_search(&v) {
                        self.ends.insert(at, v);
                    }
                    break;
                }
                self.ocean[i] = false;
                self.ocean_count -= 1;
                self.elevation[i] = r;
                if let Err(at) = self.made_land.binary_search(&v) {
                    self.made_land.insert(at, v);
                }
            }
        }
        self.made_land = Vec::new();
        self.open_mouths(g);
        self.component = Vec::new();
        self.component_start = Vec::new();
        self.component_nodes = Vec::new();
        self.component_ocean = Vec::new();
        self.steps = Vec::new();
        self.queue = VecDeque::new();
        let len = self.elevation.len();
        self.filled = self.elevation.clone();
        self.visited = vec![false; len];
        self.parent = vec![NO_PARENT; len];
        self.order = Vec::with_capacity(len - self.ocean_count as usize);
        self.phase = Phase::Courses { k: 0 };
    }

    /// Turns each mouth ocean that has an ocean node within the inlet reach (the module's
    /// rules). Each mouth's search stamps the nodes it visits in `steps`, which the dilation no
    /// longer needs (a stamp is never a step count: those are at most the strait reach, or
    /// `u32::MAX`), so it visits at most the nodes within the reach. One unit.
    fn open_mouths(&mut self, g: &impl HydroGraph) {
        let mouths = std::mem::take(&mut self.mouths);
        if !self.any_ocean || mouths.is_empty() {
            return;
        }
        let reach = (SURVEYED_SEA_REACH_M / g.mean_spacing_m()).ceil() as usize;
        let mut open = Vec::new();
        let (mut ring, mut next) = (Vec::new(), Vec::new());
        for (k, &v) in mouths.iter().enumerate() {
            if self.ocean[v as usize] {
                continue;
            }
            let stamp = u32::MAX - 1 - k as u32;
            self.steps[v as usize] = stamp;
            ring.clear();
            ring.push(v);
            let mut found = false;
            for _ in 0..reach {
                next.clear();
                for &u in &ring {
                    for w in g.neighbours(u).into_iter().flatten() {
                        if self.steps[w as usize] != stamp {
                            self.steps[w as usize] = stamp;
                            found |= self.ocean[w as usize];
                            next.push(w);
                        }
                    }
                }
                if found || next.is_empty() {
                    break;
                }
                std::mem::swap(&mut ring, &mut next);
            }
            if found {
                open.push(v);
            }
        }
        // Decided against the ocean before any mouth opens, so the order does not matter.
        for v in open {
            let i = v as usize;
            self.ocean[i] = true;
            self.ocean_count += 1;
            self.elevation[i] = self.elevation[i].min(0.0);
        }
    }

    /// Up to [`BLOCK_UNITS`] course nodes from the `k`-th: a land node whose successor is a
    /// neighbour and land or a course's end is held to it ([`FORCED`] in its parent slot). The
    /// successors hold no loop ([`super::today_rivers`]), so every held node is reached.
    fn hold_courses(&mut self, g: &impl HydroGraph, k: u32) -> u32 {
        let end = (k as usize + BLOCK_UNITS as usize).min(self.courses.len());
        for i in k as usize..end {
            let (v, s) = self.courses[i];
            if self.ocean[v as usize] || (self.ocean[s as usize] && !self.is_end(s)) {
                continue;
            }
            if let Some(n) = g.neighbours(v).iter().position(|&j| j == Some(s)) {
                self.parent[v as usize] = FORCED | n as u8;
                self.held.push(v);
            }
        }
        self.phase = if end == self.courses.len() {
            self.mark_seaward(g);
            self.courses = Vec::new();
            Phase::Sinks
        } else {
            Phase::Courses { k: end as u32 }
        };
        (end as u32 - k).max(1)
    }

    /// Finds the held nodes below the sea whose course successors lead on to an ocean node, or
    /// to a course's end beside one: such a course already meets the sea, so no depression
    /// beside it takes it (the Mississippi below New Orleans, whose burnt bed lies under the sea
    /// beside Lake Pontchartrain). A course ending inland (the Jordan in the Dead Sea, the Volga
    /// in the Caspian) is left to the flood. One unit: about 200 held nodes lie below the sea,
    /// each walking its course once.
    fn mark_seaward(&mut self, g: &impl HydroGraph) {
        let below: Vec<u32> = self
            .held
            .iter()
            .copied()
            .filter(|&v| self.elevation[v as usize] < 0.0)
            .collect();
        for v in below {
            let mut at = v;
            for _ in 0..self.courses.len() {
                let Ok(k) = self.courses.binary_search_by_key(&at, |&(n, _)| n) else {
                    break;
                };
                at = self.courses[k].1;
                let coast = || {
                    self.is_end(at)
                        && g.neighbours(at)
                            .into_iter()
                            .flatten()
                            .any(|n| self.ocean[n as usize])
                };
                if self.ocean[at as usize] || coast() {
                    self.seaward.push(v);
                    break;
                }
            }
        }
        self.seaward.sort_unstable();
    }

    /// Whether `i` is held to its course successor ([`Routing::hold_courses`]).
    fn is_held(&self, i: u32) -> bool {
        self.parent[i as usize] & FORCED != 0
    }

    /// The neighbour index in `i`'s parent slot.
    fn parent_index(&self, i: u32) -> usize {
        usize::from(self.parent[i as usize] & NEIGHBOUR_BITS)
    }

    /// Grows and pushes every endorheic lake's sinks in one unit, costing the nodes visited.
    fn sinks(&mut self, g: &impl HydroGraph) -> u32 {
        self.phase = Phase::Seed { next: 0 };
        if self.sink_points.is_empty() {
            return 1;
        }
        self.sink = vec![false; self.elevation.len()];
        let mut cost = 1u32;
        for &(node, level) in &std::mem::take(&mut self.sink_points) {
            let n = node as usize;
            if self.ocean[n] || self.visited[n] || self.elevation[n] > level {
                continue;
            }
            let mut queue = VecDeque::from([node]);
            self.visited[n] = true;
            self.reached += 1;
            while let Some(v) = queue.pop_front() {
                cost = cost.saturating_add(1);
                self.sink[v as usize] = true;
                self.filled[v as usize] = level;
                self.push(v);
                for u in g.neighbours(v).into_iter().flatten() {
                    let uu = u as usize;
                    if !self.ocean[uu] && !self.visited[uu] && self.elevation[uu] <= level {
                        self.visited[uu] = true;
                        self.reached += 1;
                        queue.push_back(u);
                    }
                }
            }
        }
        cost
    }

    fn is_sink(&self, i: u32) -> bool {
        self.sink.get(i as usize).copied().unwrap_or(false)
    }

    fn push(&mut self, i: u32) {
        self.heap
            .push(Reverse((ordered(self.filled[i as usize]), self.seq, i)));
        self.seq += 1;
    }

    fn seed(&mut self, g: &impl HydroGraph, next: u32) -> u32 {
        if !self.any_ocean {
            if self.len() > 0 {
                self.visited[self.lowest as usize] = true;
                self.reached += 1;
                self.push(self.lowest);
            }
            self.phase = Phase::Flood;
            return 1;
        }
        if next == self.len() {
            self.phase = Phase::Flood;
            return 1;
        }
        let coast = g
            .neighbours(next)
            .into_iter()
            .flatten()
            .any(|u| !self.ocean[u as usize]);
        if self.ocean[next as usize] && coast {
            self.push(next);
        }
        self.phase = Phase::Seed { next: next + 1 };
        1
    }

    fn flood(&mut self, g: &impl HydroGraph) -> u32 {
        if self.heap.is_empty() && self.reached < self.len() - self.ocean_count {
            // Nodes the flood could not reach (an inland node walled in by ocean that ends no
            // course): the lowest seeds it again. One scan; never seen on real data.
            let lowest = (0..self.len())
                .filter(|&i| !self.ocean[i as usize] && !self.visited[i as usize])
                .min_by(|&a, &b| {
                    self.elevation[a as usize]
                        .total_cmp(&self.elevation[b as usize])
                        .then(a.cmp(&b))
                })
                .expect("an unreached node");
            self.parent[lowest as usize] = NO_PARENT;
            self.visited[lowest as usize] = true;
            self.reached += 1;
            self.push(lowest);
            return self.len();
        }
        let Some(Reverse((_, _, c))) = self.heap.pop() else {
            self.heap = BinaryHeap::new();
            self.visited = Vec::new();
            self.receiver = vec![RECEIVER_NONE; self.elevation.len()];
            self.submerged.sort_unstable();
            self.phase = Phase::Receivers { next: 0 };
            return 1;
        };
        if !self.ocean[c as usize] {
            self.order.push(c);
        }
        let level = self.filled[c as usize];
        // An ocean node that ends no course reaches no inland node.
        let shut = self.ocean[c as usize] && !self.inland.is_empty() && !self.is_end(c);
        for u in g.neighbours(c).into_iter().flatten() {
            let uu = u as usize;
            if self.ocean[uu]
                || self.visited[uu]
                || (shut && self.is_inland(u))
                || self.is_blocked(u, c)
            {
                continue;
            }
            // A node held to its course successor is reached from it alone, unless it lies below
            // the sea and the flood's level here stands over it (module docs, Course order).
            let mut hold = FORCED;
            if self.is_held(u) && g.neighbours(u)[self.parent_index(u)] != Some(c) {
                if self.elevation[uu] >= 0.0
                    || self.seaward.binary_search(&u).is_ok()
                    || f64::from(level) - f64::from(self.elevation[uu]) <= DEPRESSION_EPS_M
                {
                    continue;
                }
                self.submerged.push((u, self.parent[uu] & NEIGHBOUR_BITS));
                hold = 0;
            }
            self.visited[uu] = true;
            self.reached += 1;
            self.filled[uu] = max_total(self.elevation[uu], level);
            self.parent[uu] = (self.parent[uu] & hold) | back_index(g, u, c);
            self.push(u);
        }
        1
    }

    fn pick_receiver(&mut self, g: &impl HydroGraph, next: u32) -> u32 {
        if next == self.len() {
            self.basin_of = vec![NO_BASIN; self.elevation.len()];
            self.phase = Phase::Basins { next: 0 };
            return 1;
        }
        let i = next as usize;
        if !self.ocean[i] && !self.is_sink(next) && self.is_held(next) {
            // Reached from its successor alone, so its parent: never above it.
            self.receiver[i] = self.parent[i] & NEIGHBOUR_BITS;
        } else if !self.ocean[i] && !self.is_sink(next) {
            let level = self.filled[i];
            let inland = self.is_inland(next);
            let mut best: Option<(u8, f64)> = None;
            for (k, j) in g.neighbours(next).into_iter().enumerate() {
                let Some(j) = j else { continue };
                if (inland && self.ocean[j as usize] && !self.is_end(j)) || self.is_blocked(next, j)
                {
                    continue;
                }
                let other = self.filled[j as usize];
                if other < level {
                    let slope = (f64::from(level) - f64::from(other)) / g.distance_m(next, j);
                    if best.is_none_or(|(_, s)| slope > s) {
                        best = Some((k as u8, slope));
                    }
                }
            }
            self.receiver[i] = best.map_or(self.parent[i] & NEIGHBOUR_BITS, |(k, _)| k);
        }
        self.phase = Phase::Receivers { next: next + 1 };
        1
    }

    fn depressed(&self, i: u32) -> bool {
        let i = i as usize;
        f64::from(self.filled[i]) - f64::from(self.elevation[i]) > DEPRESSION_EPS_M
    }

    fn label_basin(&mut self, g: &impl HydroGraph, next: u32) -> u32 {
        if let Some(v) = self.queue.pop_front() {
            let b = self.basins.len() as u32;
            let spill = self.open.as_ref().expect("a basin is open").spill_m;
            for u in g.neighbours(v).into_iter().flatten() {
                // One level: without held course nodes neighbouring depressed nodes always share
                // it; a held node can stand filled to its successor's lake beside a lower pit.
                if self.basin_of[u as usize] == NO_BASIN
                    && (self.depressed(u) || self.is_sink(u))
                    && self.filled[u as usize].to_bits() == spill.to_bits()
                {
                    self.basin_of[u as usize] = b;
                    let open = self.open.as_mut().expect("a basin is open");
                    open.nodes.push(u);
                    self.queue.push_back(u);
                }
            }
            if self.queue.is_empty() {
                let mut basin = self.open.take().expect("a basin is open");
                basin.nodes.sort_unstable();
                self.basins.push(basin);
            }
            return 1;
        }
        if next as usize == self.order.len() {
            self.phase = Phase::Redirect { basin: 0, k: 0 };
            return 1;
        }
        let v = self.order[next as usize];
        if self.basin_of[v as usize] == NO_BASIN && (self.depressed(v) || self.is_sink(v)) {
            // Scanning in pop order, the first node met of a basin is the one popped first.
            self.basin_of[v as usize] = self.basins.len() as u32;
            let parent = self.parent_index(v);
            // An endorheic lake's sinks spill nowhere: the rim is the exit.
            let rim = if self.is_sink(v) {
                v
            } else {
                g.neighbours(v)[parent].expect("a depressed node has a parent")
            };
            self.open = Some(Basin {
                nodes: vec![v],
                spill_m: self.filled[v as usize],
                exit: v,
                rim,
            });
            self.queue.push_back(v);
        }
        self.phase = Phase::Basins { next: next + 1 };
        1
    }

    fn redirect(&mut self, g: &impl HydroGraph, basin: u32, k: u32) -> u32 {
        let Some(b) = self.basins.get(basin as usize) else {
            self.parent = Vec::new();
            self.sink = Vec::new();
            self.queue = VecDeque::new();
            self.phase = Phase::Done;
            return 1;
        };
        let Some(&v) = b.nodes.get(k as usize) else {
            self.phase = Phase::Redirect {
                basin: basin + 1,
                k: 0,
            };
            return 1;
        };
        if v != b.exit && self.receiver[v as usize] != RECEIVER_NONE {
            let r = usize::from(self.receiver[v as usize]);
            let to = g.neighbours(v)[r].expect("a basin node has a receiver");
            if self.basin_of[to as usize] != basin {
                self.receiver[v as usize] = RECEIVER_EXIT;
            }
        }
        self.phase = Phase::Redirect { basin, k: k + 1 };
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cube::CubeFace;
    use crate::geo::RenderDir;
    use crate::hydrology::{CubeLattice, GridGraph, HydroGraph};
    use bevy_math::DVec3;
    use proptest::prelude::*;
    use serde_json::Value;

    const GOLDEN: &str = include_str!("../../tests/fixtures/hydro_golden.json");

    fn route(g: &impl HydroGraph, elevation: Vec<f32>, budget: u32) -> Routed {
        let mut routing = Routing::new(elevation);
        while !routing.step(g, budget) {}
        routing.finish()
    }

    #[test]
    fn surveyed_polder_below_sea_level_keeps_its_elevation_and_drains_as_land() {
        let g = GridGraph {
            rows: 3,
            cols: 4,
            spacing_m: 1000.0,
        };
        let mut height = vec![5.0; 12];
        for row in 0..3 {
            height[g.node(row, 0) as usize] = -2.0;
        }
        let polder = g.node(0, 1);
        height[polder as usize] = -3.0;
        let mut routing = Routing::new(height.clone()).with_coast_land(&[polder]);
        while !routing.step(&g, 1) {}
        let result = routing.finish();
        assert!(!result.ocean[polder as usize]);
        assert_eq!(result.elevation_m, height);
    }

    /// Rivers and lakes Task 10, fix round 1: the largest ocean component turns ocean (and the
    /// dilation's step counts fill) over several steps, not in one unit (6.8 ms natively at
    /// n = 900), with the same result.
    /// Task 11d fix round 3: an inland node (a burnt course's interior) never takes an ocean
    /// receiver, even when its only lower neighbour is the sea and the flood reached it from
    /// the sea (`pick_receiver`'s parent fallback).
    #[test]
    fn an_inland_node_never_takes_an_ocean_receiver() {
        let g = GridGraph {
            rows: 3,
            cols: 5,
            spacing_m: 1000.0,
        };
        // Ocean in column 0; (1, 1) at 1 m between the sea and 5 m land.
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (1, 1) => 1.0,
                _ => 5.0,
            })
            .collect();
        let inland = g.node(1, 1);
        let run = |inland: Vec<u32>| {
            let mut routing = Routing::new(elevation.clone()).with_inland(inland, Vec::new());
            while !routing.step(&g, 3) {}
            routing.finish()
        };
        // The hazard: alone, it drains to the sea.
        let plain = run(Vec::new());
        let to = receiver_of(&g, &plain, inland).unwrap();
        assert!(plain.ocean[to as usize]);
        let r = run(vec![inland]);
        assert!(receiver_of(&g, &r, inland).is_none_or(|j| !r.ocean[j as usize]));
        // Every other node routes as before.
        for v in (0..g.len()).filter(|&v| v != inland) {
            assert_eq!(r.ocean[v as usize], plain.ocean[v as usize]);
        }
    }

    /// 2026-12-04 (the Hudson at Peekskill): a course that ends in surveyed water within the
    /// inlet reach of the ocean meets the sea there, not over the land below it; past the
    /// reach, it routes on as before.
    #[test]
    fn a_course_ending_in_an_estuary_meets_the_sea_there() {
        // 10 km spacing: the reach is 8 steps. The sea fills the last row; the land falls
        // 1 m a row toward it, with a valley 2 m deep down column 2. The course runs down the
        // valley from row 0 to its end at row 8.
        let run = |rows: u32, mouths: Vec<u32>, budget: u32| {
            let g = GridGraph {
                rows,
                cols: 5,
                spacing_m: 10_000.0,
            };
            let elevation: Vec<f32> = (0..g.len())
                .map(|i| match g.row_col(i) {
                    (r, _) if r == rows - 1 => -10.0,
                    (r, c) => 10.0 + (rows - r) as f32 - if c == 2 { 2.0 } else { 0.0 },
                })
                .collect();
            let course: Vec<u32> = (0..=8).map(|r| g.node(r, 2)).collect();
            let successors: Vec<(u32, u32)> = course.windows(2).map(|w| (w[0], w[1])).collect();
            let mut routing = Routing::new(elevation)
                .with_inland(course[..8].to_vec(), vec![course[8]])
                .with_mouths(mouths)
                .with_courses(successors);
            while !routing.step(&g, budget) {}
            (g, course, routing.finish())
        };
        // Ocean 7 steps below the end: within reach.
        let (g, course, plain) = run(16, Vec::new(), u32::MAX);
        let end = course[8];
        let below = g.node(9, 2);
        assert!(!plain.ocean[end as usize]);
        assert!(path(&g, &plain, course[0]).contains(&below));
        let (_, _, r) = run(16, vec![end], u32::MAX);
        assert!(r.ocean[end as usize]);
        assert_eq!(r.elevation_m[end as usize], 0.0);
        assert_eq!(path(&g, &r, course[0]), course);
        assert_eq!(run(16, vec![end], 3).2, r);
        // Ocean 11 steps below the end: past the reach, nothing changes.
        let (_, _, far_plain) = run(20, Vec::new(), u32::MAX);
        let (_, _, far) = run(20, vec![end], u32::MAX);
        assert_eq!(far, far_plain);
    }

    /// 2026-12-05 (the Sea of Galilee over the Jordan): a held course below the sea that a
    /// neighbouring depression's flood stands over joins that depression and still drains down
    /// its course; one above the sea stays held, reached from its successor alone.
    #[test]
    fn a_course_below_the_sea_joins_the_depression_over_it() {
        // One row at 10 km: the sea, a low rim, a lake's node, the course's head and its next
        // node, the course's end, a higher rim, the sea. Each rim is four nodes wide, past the
        // strait's reach, and each sea six, more than the depression's four.
        let g = GridGraph {
            rows: 1,
            cols: 24,
            spacing_m: 10_000.0,
        };
        let run = |shift: f32| {
            let elevation: Vec<f32> = (0..24)
                .map(|c| match c {
                    0..=5 | 18.. => -10.0,
                    6..=9 => 50.0 + shift,
                    10 => -100.0 + shift,
                    11 => -200.0 + shift,
                    12 => -250.0 + shift,
                    13 => -300.0 + shift,
                    _ => 80.0 + shift,
                })
                .collect();
            let mut routing = Routing::new(elevation)
                .with_inland(vec![11, 12], vec![13])
                .with_courses(vec![(11, 12), (12, 13)]);
            while !routing.step(&g, u32::MAX) {}
            routing.finish()
        };
        let slot =
            |u: u32, s: u32| g.neighbours(u).iter().position(|&j| j == Some(s)).unwrap() as u8;
        let r = run(0.0);
        assert_eq!(r.submerged, vec![(11, slot(11, 12)), (12, slot(12, 13))]);
        // One depression filled to the low rim: the lake's node, the course and its end.
        let b = r.basin_of[10];
        assert!(b != NO_BASIN && (11..=13).all(|v| r.basin_of[v] == b));
        assert_eq!(r.basins[b as usize].spill_m, 50.0);
        // Above the sea the course is held: its depression fills to its own, higher rim.
        let r = run(400.0);
        assert!(r.submerged.is_empty());
        assert_ne!(r.basin_of[10], r.basin_of[13]);
        assert_eq!(r.filled_m[13], 480.0);
        assert_eq!(receiver_of(&g, &r, 11), Some(12));
    }

    /// 2026-12-05 (New Orleans): a course below the sea that runs on down to the ocean stays
    /// held although a depression beside it stands over it: #164 let Lake Pontchartrain's shore
    /// take the Mississippi's burnt bed, and the river ended in the lake 22.7 km from the city.
    #[test]
    fn a_course_below_the_sea_that_reaches_the_ocean_stays_held() {
        // One row at 10 km: a sea, a low shore four nodes wide, the course's two burnt nodes, a
        // bar on the course above the sea, then the sea the course ends in.
        let g = GridGraph {
            rows: 1,
            cols: 24,
            spacing_m: 10_000.0,
        };
        let elevation: Vec<f32> = (0..24)
            .map(|c| match c {
                0..=5 | 13.. => -20.0,
                6..=9 => 1.0,
                10 | 11 => -30.0,
                _ => 3.0,
            })
            .collect();
        let mut routing = Routing::new(elevation)
            .with_corridor(vec![vec![(10, -30.0, -5.0), (11, -30.0, -5.0)]])
            .with_inland(vec![10, 11, 12], vec![13])
            .with_courses(vec![(10, 11), (11, 12), (12, 13)]);
        while !routing.step(&g, u32::MAX) {}
        let r = routing.finish();
        assert!(r.submerged.is_empty(), "{:?}", r.submerged);
        assert_eq!(receiver_of(&g, &r, 10), Some(11));
        assert_eq!(receiver_of(&g, &r, 11), Some(12));
        assert_eq!(r.filled_m[10], 3.0);
    }

    #[test]
    fn water_reaching_a_filled_in_bay_meets_the_sea_there() {
        // 10 km spacing: the reach is 8 steps. The sea fills the last of 16 rows; the land
        // falls 1 m a row toward it, with no course. Surveyed water covers rows 9 and 10 of
        // column 4 (a bay the DEM fills in, 5 and 4 steps from the sea) and row 2 of column 0
        // (13 steps away, past the reach).
        let g = GridGraph {
            rows: 16,
            cols: 5,
            spacing_m: 10_000.0,
        };
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (15, _) => -10.0,
                (r, _) => 10.0 + (16 - r) as f32,
            })
            .collect();
        let bay = [g.node(9, 4), g.node(10, 4)];
        let far = g.node(2, 0);
        let mut mouths = vec![bay[0], bay[1], far];
        mouths.sort_unstable();
        let run = |mouths: Vec<u32>, budget: u32| {
            let mut routing = Routing::new(elevation.clone()).with_mouths(mouths);
            while !routing.step(&g, budget) {}
            routing.finish()
        };
        let plain = run(Vec::new(), u32::MAX);
        let r = run(mouths.clone(), u32::MAX);
        for v in bay {
            assert!(!plain.ocean[v as usize]);
            assert!(r.ocean[v as usize]);
            assert_eq!(r.elevation_m[v as usize], 0.0);
        }
        assert!(!r.ocean[far as usize]);
        // The land above the bay drains into it, not on down the coast.
        let above = g.node(8, 4);
        assert_eq!(path(&g, &r, above), vec![above, bay[0]]);
        assert!(path(&g, &plain, above).len() > 2);
        assert_eq!(run(mouths, 3), r);
    }

    #[test]
    fn the_largest_ocean_is_marked_over_several_steps() {
        // An 80 × 80 grid, its western half sea (3,200 nodes, one component).
        let g = GridGraph {
            rows: 80,
            cols: 80,
            spacing_m: 1_000.0,
        };
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| {
                let (r, c) = g.row_col(i);
                if c < 40 {
                    -10.0
                } else {
                    (c as f32 - 39.0) * 5.0 + (r % 3) as f32
                }
            })
            .collect();
        let at_once = route(&g, elevation.clone(), u32::MAX);
        let mut routing = Routing::new(elevation);
        let (mut filling, mut marking) = (0, 0);
        while !routing.step(&g, 64) {
            match routing.phase {
                Phase::Steps { .. } => filling += 1,
                Phase::Ocean { .. } => marking += 1,
                _ => {}
            }
        }
        assert!(filling >= 2 && marking >= 2, "{filling} {marking}");
        assert_eq!(routing.finish(), at_once);
    }

    fn cell(g: &GridGraph, v: &Value) -> u32 {
        g.node(v[0].as_u64().unwrap() as u32, v[1].as_u64().unwrap() as u32)
    }

    fn grid_of<T>(v: &Value, f: impl Fn(&Value) -> T) -> Vec<T> {
        v.as_array()
            .unwrap()
            .iter()
            .flat_map(|row| row.as_array().unwrap().iter().map(&f))
            .collect()
    }

    #[test]
    fn golden_grid_matches_the_fixture() {
        let fx: Value = serde_json::from_str(GOLDEN).unwrap();
        let g = GridGraph {
            rows: fx["rows"].as_u64().unwrap() as u32,
            cols: fx["cols"].as_u64().unwrap() as u32,
            spacing_m: fx["spacing_m"].as_f64().unwrap(),
        };
        let elevation = grid_of(&fx["elevation_m"], |v| v.as_f64().unwrap() as f32);
        let r = route(&g, elevation, u32::MAX);

        assert_eq!(r.ocean, grid_of(&fx["ocean"], |v| v.as_bool().unwrap()));
        assert_eq!(
            r.filled_m,
            grid_of(&fx["filled_m"], |v| v.as_f64().unwrap() as f32)
        );
        let order: Vec<u32> = fx["order"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| cell(&g, v))
            .collect();
        assert_eq!(r.order, order);
        let receivers = grid_of(&fx["receiver"], |v| (!v.is_null()).then(|| cell(&g, v)));
        for i in 0..g.len() {
            assert_eq!(
                receiver_of(&g, &r, i),
                receivers[i as usize],
                "receiver of {:?}",
                g.row_col(i)
            );
        }
        let basins: Vec<Basin> = fx["basins"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| Basin {
                nodes: b["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| cell(&g, v))
                    .collect(),
                spill_m: b["spill_m"].as_f64().unwrap() as f32,
                exit: cell(&g, &b["exit"]),
                rim: cell(&g, &b["rim"]),
            })
            .collect();
        assert_eq!(r.basins, basins);
        for (b, basin) in r.basins.iter().enumerate() {
            assert!(
                basin
                    .nodes
                    .iter()
                    .all(|&v| r.basin_of[v as usize] == b as u32)
            );
        }
        assert_eq!(r.basin_of.iter().filter(|&&b| b != NO_BASIN).count(), 4);
        // (2,2)'s parent is the rim, outside the basin, so it is redirected to the exit.
        assert_eq!(r.receiver[g.node(2, 2) as usize], RECEIVER_EXIT);

        // The fixture's case A discharge is consistent with these receivers (Task 3 checks q).
        let mut q: Vec<f64> = r.ocean.iter().map(|&o| if o { 0.0 } else { 1.0 }).collect();
        for &i in r.order.iter().rev() {
            if let Some(j) = receiver_of(&g, &r, i).filter(|&j| !r.ocean[j as usize]) {
                q[j as usize] += q[i as usize];
            }
        }
        let expected = grid_of(&fx["q"]["A"]["q"], |v| v.as_f64());
        for i in 0..g.len() as usize {
            assert_eq!(
                expected[i],
                (!r.ocean[i]).then_some(q[i]),
                "q at {:?}",
                g.row_col(i as u32)
            );
        }
    }

    /// Follows receivers from `start` to the node that has none. Panics on a cycle.
    fn path(g: &impl HydroGraph, r: &Routed, start: u32) -> Vec<u32> {
        let mut path = vec![start];
        while let Some(next) = receiver_of(g, r, *path.last().unwrap()) {
            path.push(next);
            assert!(
                path.len() <= g.len() as usize,
                "receivers cycle from {start}"
            );
        }
        path
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(128)))]

        #[test]
        fn no_node_drains_uphill_on_the_filled_surface(
            levels in prop::collection::vec(-4i32..12, 144),
            spacing_km in prop::sample::select(vec![1.0, 10.0, 30.0]),
        ) {
            // Coarse levels make flats, ties and several below-zero components common.
            let g = GridGraph { rows: 12, cols: 12, spacing_m: spacing_km * 1000.0 };
            let elevation: Vec<f32> = levels.iter().map(|&l| l as f32 * 10.0).collect();
            let r = route(&g, elevation.clone(), u32::MAX);
            for budget in [1, 7] {
                prop_assert_eq!(&route(&g, elevation.clone(), budget), &r);
            }
            let mut rank = vec![u32::MAX; 144];
            for (p, &i) in r.order.iter().enumerate() {
                rank[i as usize] = p as u32;
            }
            let any_ocean = r.ocean.iter().any(|&o| o);
            for i in 0..g.len() {
                let iu = i as usize;
                prop_assert!(r.filled_m[iu] >= elevation[iu]);
                if r.ocean[iu] {
                    prop_assert!(elevation[iu] < 0.0);
                    prop_assert_eq!(receiver_of(&g, &r, i), None);
                    prop_assert_eq!(rank[iu], u32::MAX);
                    continue;
                }
                prop_assert!(rank[iu] != u32::MAX, "land node {} never popped", i);
                if let Some(j) = receiver_of(&g, &r, i) {
                    prop_assert!(r.filled_m[j as usize] <= r.filled_m[iu]);
                    prop_assert!(r.ocean[j as usize] || rank[j as usize] < rank[iu]);
                }
                let p = path(&g, &r, i);
                prop_assert!(p.len() < g.len() as usize);
                let end = *p.last().unwrap() as usize;
                if any_ocean {
                    prop_assert!(r.ocean[end], "{} ends on land at {}", i, end);
                } else {
                    prop_assert_eq!(end as u32, r.order[0]);
                }
            }
        }
    }

    /// Angle from +Z, for the seam fixture: an ocean cap on +Z, land rising away from it.
    fn seam_elevation(lattice: &CubeLattice) -> Vec<f32> {
        let cap = 25f64.to_radians();
        (0..lattice.len())
            .map(|i| {
                let angle = lattice.dir(i).0.angle_between(DVec3::Z);
                if angle < cap {
                    -100.0
                } else {
                    (10.0 + 1000.0 * (angle - cap)) as f32
                }
            })
            .collect()
    }

    #[test]
    fn routing_crosses_cube_face_seams() {
        // 16 is the brief's size; 15 is odd and non-dyadic.
        for n in [16, 15] {
            let lattice = CubeLattice { n };
            let r = route(&lattice, seam_elevation(&lattice), u32::MAX);
            let face = |i: u32| lattice.face_col_row(i).0;
            // The hazard: +X holds no ocean, so its centre can only drain across a seam.
            assert!(
                (0..lattice.len())
                    .filter(|&i| face(i) == CubeFace::PosX)
                    .all(|i| !r.ocean[i as usize])
            );
            let start = lattice.nearest(RenderDir(DVec3::X));
            let p = path(&lattice, &r, start);
            assert!(
                r.ocean[*p.last().unwrap() as usize],
                "n = {n}: path ends on land"
            );
            let faces: Vec<CubeFace> = p.iter().map(|&i| face(i)).collect();
            let crossing = faces.iter().position(|&f| f != CubeFace::PosX).unwrap();
            assert!(crossing > 1, "n = {n}: {faces:?}");
            assert!(
                faces[crossing..].iter().all(|&f| f == CubeFace::PosZ),
                "n = {n}: {faces:?}"
            );
            // The seam is crossed between two land nodes, not by dropping straight into the sea.
            assert!(!r.ocean[p[crossing] as usize], "n = {n}");
        }
    }

    const SEA_ROWS: u32 = 12;

    /// A 10 km grid: ocean in columns 0..=7, then `land_cols` of land, then a −50 m basin in
    /// rows 4..=7 three columns wide, then land. Land is 100 m except a 30 m channel along row 5
    /// from the ocean to the basin, so the basin's spill is 30 m.
    fn strait_fixture(land_cols: u32) -> (GridGraph, Vec<f32>, Vec<u32>) {
        let g = GridGraph {
            rows: SEA_ROWS,
            cols: 8 + land_cols + 3 + 4,
            spacing_m: 10_000.0,
        };
        let basin_cols = 8 + land_cols..8 + land_cols + 3;
        let mut elevation = vec![100.0f32; g.len() as usize];
        let mut basin = Vec::new();
        for row in 0..g.rows {
            for col in 0..g.cols {
                let i = g.node(row, col);
                elevation[i as usize] = if col < 8 {
                    -100.0
                } else if basin_cols.contains(&col) && (4..=7).contains(&row) {
                    basin.push(i);
                    -50.0
                } else if row == 5 && col < basin_cols.start {
                    30.0
                } else {
                    100.0
                };
            }
        }
        (g, elevation, basin)
    }

    fn route_with_strait(g: &GridGraph, elevation: Vec<f32>, strait_m: f64) -> Routed {
        let mut routing = Routing::with_strait_m(elevation, strait_m);
        while !routing.step(g, u32::MAX) {}
        routing.finish()
    }

    #[test]
    fn a_sea_behind_a_narrow_strait_stays_ocean() {
        let (g, elevation, basin) = strait_fixture(1);
        // The hazard: the strip is land, so the basin is not 8-connected to the ocean, and with
        // no strait reach it would be an inland basin.
        assert!((0..SEA_ROWS).all(|row| elevation[g.node(row, 8) as usize] >= 0.0));
        let none = route_with_strait(&g, elevation.clone(), 0.0);
        assert!(basin.iter().all(|&i| !none.ocean[i as usize]));
        let r = route(&g, elevation, u32::MAX);
        assert!(basin.iter().all(|&i| r.ocean[i as usize]));
        assert!(
            (0..SEA_ROWS).all(|row| !r.ocean[g.node(row, 8) as usize]),
            "dilated land stays land"
        );
        assert!(r.basins.is_empty());
        // The reach is ceil(25 km / 10 km) = 3 steps, so a basin 3 steps out is still joined.
        let (g, elevation, basin) = strait_fixture(2);
        let r = route(&g, elevation, u32::MAX);
        assert!(basin.iter().all(|&i| r.ocean[i as usize]));
    }

    #[test]
    fn a_basin_beyond_the_strait_distance_is_not_ocean() {
        let (g, elevation, basin) = strait_fixture(4);
        let r = route(&g, elevation.clone(), u32::MAX);
        assert!(basin.iter().all(|&i| !r.ocean[i as usize]));
        assert!(basin.iter().all(|&i| r.filled_m[i as usize] == 30.0));
        assert_eq!(r.basins.len(), 1);
        let b = &r.basins[0];
        assert_eq!(b.nodes, basin);
        assert_eq!(b.spill_m, 30.0);
        assert_eq!(b.exit, g.node(5, 12));
        assert_eq!(b.rim, g.node(5, 11));
        // Every basin node drains to the exit, and the exit over the rim.
        for &i in &basin {
            let p = path(&g, &r, i);
            assert!(i == b.exit || p.contains(&b.exit));
            assert!(r.ocean[*p.last().unwrap() as usize]);
        }
        // Only the distance decides: a 60 km reach (6 steps) would join the basin to the ocean.
        let wide = route_with_strait(&g, elevation, 60_000.0);
        assert!(basin.iter().all(|&i| wide.ocean[i as usize]));
    }

    #[test]
    fn flats_drain_in_flood_order() {
        // Ocean round the border; 50 m walls; a 10 m plateau in rows 2..=4, columns 2..=8; two
        // 5 m outlets at (3, 1) and (3, 9). The west outlet is reached first (lower seq), so the
        // plateau splits by flood distance, with the middle column going west.
        let g = GridGraph {
            rows: 7,
            cols: 11,
            spacing_m: 1_000.0,
        };
        let (west, east) = (g.node(3, 1), g.node(3, 9));
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (0 | 6, _) | (_, 0 | 10) => -10.0,
                (3, 1 | 9) => 5.0,
                (2..=4, 2..=8) => 10.0,
                _ => 50.0,
            })
            .collect();
        let r = route(&g, elevation.clone(), u32::MAX);
        for budget in [1, 3, 1000] {
            assert_eq!(route(&g, elevation.clone(), budget), r);
        }
        assert!(r.basins.is_empty());
        let mut flat = 0;
        for row in 2..=4 {
            for col in 2..=8 {
                let i = g.node(row, col);
                let lower = g
                    .neighbours(i)
                    .iter()
                    .flatten()
                    .any(|&j| r.filled_m[j as usize] < 10.0);
                flat += u32::from(!lower);
                let p = path(&g, &r, i);
                let outlet = if col <= 5 { west } else { east };
                assert!(p.contains(&outlet), "({row}, {col}) drains by {p:?}");
            }
        }
        // The hazard: most of the plateau has no strictly lower neighbour.
        assert_eq!(flat, 3 * 5);
    }

    #[test]
    fn no_ocean_seeds_the_lowest_node() {
        let g = GridGraph {
            rows: 3,
            cols: 3,
            spacing_m: 1_000.0,
        };
        let elevation = vec![5.0, 4.0, 6.0, 7.0, 2.0, 2.0, 9.0, 8.0, 3.0];
        let r = route(&g, elevation, u32::MAX);
        assert!(r.ocean.iter().all(|&o| !o));
        assert_eq!(r.order[0], 4, "ties go to the lowest id");
        assert_eq!(r.receiver[4], RECEIVER_NONE);
        for i in 0..g.len() {
            assert_eq!(*path(&g, &r, i).last().unwrap(), 4);
        }
    }

    /// [`ridge_fixture`]'s lattice, routing elevation, course and ridged steps.
    type RidgeFixture = (CubeLattice, Vec<f32>, Vec<u32>, Vec<(u32, u32)>);

    /// Task 11g's fixture: on +X of an n = 101 lattice (about 100 km steps), a burnt trench
    /// along row 50 from column 30 east to the sea past column 75, on a plateau that falls away
    /// from it north and south (1 m/km) and gently east (5 cm/km). Routing reads the trench at 300 m, its
    /// unburnt height the plateau's; a fine ridge 1,500 m high runs half a spacing off the
    /// trench on both sides, missing north of column `saddle` (when given), where the land
    /// between the plateau and the trench stays below both. Returns the lattice, routing's
    /// elevation, the course and its ridged steps at [`JOIN_RIDGE_M`].
    fn ridge_fixture(saddle: Option<u32>) -> RidgeFixture {
        use crate::hydrology::params::JOIN_RIDGE_M;
        use crate::hydrology::ridged::ridged_steps;
        use crate::region::frame::EARTH_RADIUS_M;
        let lattice = CubeLattice { n: 101 };
        let at = |col: u32, row: u32| lattice.node(CubeFace::PosX, col, row);
        let east = |d: DVec3| (-d.z).atan2(d.x) * EARTH_RADIUS_M;
        let north = |d: DVec3| d.y.clamp(-1.0, 1.0).asin() * EARTH_RADIUS_M;
        let east0 = east(lattice.dir(at(30, 50)).0);
        let half_row = 0.5 * north(lattice.dir(at(50, 49)).0);
        let saddle_east = saddle.map(|c| east(lattice.dir(at(c, 49)).0));
        let spacing = lattice.mean_spacing_m();
        let course: Vec<u32> = (30..=75).map(|c| at(c, 50)).collect();
        let mut sorted = course.clone();
        sorted.sort_unstable();
        let land = |v: u32| {
            let (face, col, row) = lattice.face_col_row(v);
            face == CubeFace::PosX && (25..=75).contains(&col) && (25..=75).contains(&row)
        };
        // The plateau before any burn, as a surface.
        let plateau = |d: DVec3| 1000.0 - 0.001 * north(d).abs() - 0.00005 * (east(d) - east0);
        let elevation: Vec<f32> = (0..lattice.len())
            .map(|v| {
                let d = lattice.dir(v).0;
                if sorted.binary_search(&v).is_ok() {
                    (300.0 - 0.00001 * (east(d) - east0)) as f32
                } else if land(v) {
                    plateau(d) as f32
                } else {
                    -500.0
                }
            })
            .collect();
        let unburnt = |v: u32| plateau(lattice.dir(v).0);
        let fine = |d: DVec3| {
            let ridge = (north(d).abs() - half_row).abs() < 1000.0
                && !saddle_east
                    .is_some_and(|s| north(d) > 0.0 && (east(d) - s).abs() < 0.6 * spacing);
            if ridge {
                plateau(d).max(1500.0)
            } else {
                plateau(d)
            }
        };
        let blocked = ridged_steps(&lattice, &sorted, &unburnt, &fine, JOIN_RIDGE_M);
        (lattice, elevation, course, blocked)
    }

    fn route_blocked(
        g: &CubeLattice,
        elevation: Vec<f32>,
        blocked: Vec<(u32, u32)>,
        budget: u32,
    ) -> Routed {
        let mut routing = Routing::new(elevation).with_blocked(blocked);
        while !routing.step(g, budget) {}
        routing.finish()
    }

    /// Task 11g: a plateau node beside a burnt trench, a fine ridge between them, drains the way
    /// its own land falls, not over the ridge into the trench.
    #[test]
    fn a_tributary_never_drains_into_a_course_across_a_ridge() {
        let (lattice, elevation, course, blocked) = ridge_fixture(None);
        let at = |col: u32, row: u32| lattice.node(CubeFace::PosX, col, row);
        let on_course = |v: u32| course.contains(&v);
        let beside: Vec<u32> = (32..=70).flat_map(|c| [at(c, 49), at(c, 51)]).collect();
        // Every step from the plateau into the trench crosses the ridge.
        for &u in &beside {
            for c in lattice
                .neighbours(u)
                .into_iter()
                .flatten()
                .filter(|&c| on_course(c))
            {
                assert!(blocked.binary_search(&(u, c)).is_ok(), "{u} -> {c}");
            }
        }
        // The hazard: without the rule, the trench captures the plateau beside it.
        let plain = route(&lattice, elevation.clone(), u32::MAX);
        let into = |r: &Routed, u: u32| receiver_of(&lattice, r, u).is_some_and(on_course);
        assert!(beside.iter().all(|&u| into(&plain, u)));
        // With it, none of them drains into the trench, and each drains away from it.
        let r = route_blocked(&lattice, elevation.clone(), blocked.clone(), u32::MAX);
        for &u in &beside {
            let to = receiver_of(&lattice, &r, u).expect("a receiver");
            assert!(!on_course(to), "{u} -> {to}");
            let row = lattice.face_col_row(u).2;
            let to_row = lattice.face_col_row(to).2;
            assert!(to_row.abs_diff(50) > row.abs_diff(50), "{u} -> {to}");
        }
        // The trench still runs to the sea, and the result is the same for any budget.
        let end = *path(&lattice, &r, course[0]).last().unwrap();
        assert!(r.ocean[end as usize]);
        assert_eq!(
            route_blocked(&lattice, elevation.clone(), blocked.clone(), 7),
            r
        );
        // A pit beside the trench, above it but below the plateau (fix round 1): were the flood
        // to reach it from the trench, its parent, its receiver, would be the trench node.
        let pit = at(45, 49);
        let mut pitted = elevation;
        pitted[pit as usize] = 500.0;
        assert!(into(&route(&lattice, pitted.clone(), u32::MAX), pit));
        assert!(!into(
            &route_blocked(&lattice, pitted, blocked, u32::MAX),
            pit
        ));
    }

    /// Task 11g: where the land between them stays low (a saddle below the threshold), the
    /// plateau node still joins the trench.
    #[test]
    fn a_tributary_through_a_saddle_still_joins() {
        let (lattice, elevation, course, blocked) = ridge_fixture(Some(52));
        let at = |col: u32, row: u32| lattice.node(CubeFace::PosX, col, row);
        let (u, c) = (at(52, 49), at(52, 50));
        assert!(blocked.binary_search(&(u, c)).is_err());
        // Away from the saddle the ridge still blocks.
        assert!(blocked.binary_search(&(at(40, 49), at(40, 50))).is_ok());
        let r = route_blocked(&lattice, elevation, blocked, u32::MAX);
        let to = receiver_of(&lattice, &r, u).expect("a receiver");
        assert!(course.contains(&to), "{u} -> {to}");
        assert!(!course.contains(&receiver_of(&lattice, &r, at(40, 49)).unwrap()));
    }

    /// Times one full route on the recent lattice (6 × 900²) over synthetic elevation. Not a
    /// gate: run with `cargo test --release -p timefly_core -- --ignored --nocapture
    /// time_a_full_route`.
    #[test]
    #[ignore = "timing; run in release"]
    fn time_a_full_route_on_the_recent_lattice() {
        let lattice = CubeLattice {
            n: crate::hydrology::params::HYDRO_RECENT_N,
        };
        let elevation: Vec<f32> = (0..lattice.len())
            .map(|i| {
                let d = lattice.dir(i).0;
                let e = 2500.0 * (3.1 * d.x + 1.3).sin() * (2.3 * d.y - 0.4).cos()
                    + 900.0 * (7.7 * d.z + 2.1 * d.x).sin()
                    + 300.0 * (17.0 * d.y + 5.0 * d.z).sin()
                    + 120.0 * (61.0 * d.x + 7.0).sin() * (53.0 * d.z - 3.0).sin()
                    + 40.0 * (233.0 * d.y + 1.0).sin() * (197.0 * d.x).cos()
                    + 900.0;
                e as f32
            })
            .collect();
        let start = std::time::Instant::now();
        let r = route(&lattice, elevation, u32::MAX);
        let elapsed = start.elapsed();
        let ocean = r.ocean.iter().filter(|&&o| o).count();
        let in_basins: usize = r.basins.iter().map(|b| b.nodes.len()).sum();
        println!(
            "6 x 900^2 route: {:.3} s, {} nodes, {:.1}% ocean, {} basins holding {} nodes",
            elapsed.as_secs_f64(),
            lattice.len(),
            100.0 * ocean as f64 / f64::from(lattice.len()),
            r.basins.len(),
            in_basins
        );
    }
}
