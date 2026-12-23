//! Discharge and the lake water balance (rivers and lakes design §4.1, steps 3 and 4).
//!
//! The rules, which the golden fixture (`tests/fixtures/hydro_golden.json`) and the Python
//! reference (Task 11) pin. `e` is a node's elevation, `c` its evaporation capacity (net
//! evaporation × area, m³/s; 0 on ice), "tol" is `DATA_LAKE_FLAT_TOL_M`. "Mapped" nodes are
//! those today's lake map holds ([`super::lakemap`]), each with its lake's id and baked
//! surface; only with data lakes (the terrain is today's): without, no node is mapped and the
//! map rules below never apply.
//!
//! Present mode (data lakes at the present-day snapshot, round 2 of Task 8b): the map decides
//! every lake. No data flats are looked for; table lakes are as below; every other basin makes
//! no lake: Open by the balance, it passes Q_in through its spill (as a breached basin); else
//! it ends at one sink, which keeps the water: its lowest non-ice mapped node if it has one, so
//! the map's lake there takes the basin's rivers and a lake above it overflows into it
//! (2026-12-04: the Omo, the Amu Darya, the Ili and the Chari had ended in dry hollows beside
//! Turkana, the Aral, Balkhash and Lake Chad), else its lowest node (a dry sink); ties: the
//! lowest id. The map's lakes then come after the walk ([`super::today`]'s rules).
//!
//! The anchor (a past era with data lakes, when the climate has today's:
//! [`Accumulation::set_anchored`]): the 1° climate smears the mountains' rain into the
//! rain-shadow basins, so the balance alone filled Konya, the Great Basin and the Gobi even at
//! 1 ka, and underfed the Dead Sea and Urmia; no global knob fixes both. Each basin's lake is
//! therefore corrected against today's: a shadow discharge of today's runoff (Q_today) follows
//! the era's routing, taking each loss, delta split and basin outflow in the era's proportion;
//! C_map = today's capacity of the basin's mapped non-ice nodes, less reservoirs yet to fill.
//! Where the balance on Q_in is not Open, it is rerun on Q_lake = max(Q_in − Q_today + C_map,
//! C_map × Q_in / Q_today, 0) for the level, the footprint and the playa test (an Open result
//! passes on at most Q_in); the lake still evaporates Q_in. A terminal lake whose mapped area the
//! lattice wets only more than OPEN_LAKE_MAP_TOL_M above its mapped surface S stands at S when it
//! is as large as today, and rises to the spill in proportion to its area (`sounded_level`: the Dead Sea,
//! whose bed the lattice draws 70 m too high). The basins over `UNANCHORED_LAKES`
//! (the Aral Sea, whose mapped outline is its modern remnant) keep the balance alone.
//!
//! ```text
//! Data flats (only if data_lakes), before discharge, after routing:
//!   eligible: non-ocean, non-ice, in no depression basin.
//!   Scan node ids ascending; each eligible node not yet in a component seeds one. Grow it by BFS
//!     (FIFO, neighbour order) over eligible free neighbours, taking a node only if the
//!     component's max e − min e stays ≤ tol. Every grown node is taken, kept or not.
//!   Keep a component of ≥ DATA_LAKE_FLAT_MIN_NODES nodes only if at most
//!     DATA_LAKE_FLAT_MAX_OUTLETS of its nodes have a strictly lower neighbour off it (a lake
//!     drains through a narrow outlet; an F16 stair or a delta has a long lower edge).
//!   Split it by routing: a node's outlet is where following its receivers first leaves the
//!     component (a node with no receiver is its own outlet). Group outlets by 8-adjacency
//!     among themselves (ascending id); a group's sub-flat is every node whose outlet is in it.
//!   Keep sub-flats of ≥ DATA_LAKE_FLAT_MIN_NODES nodes. Each becomes a basin appended after
//!     routing's, in scan order: its nodes, spill_m = its minimum e, exit = its outlet first in
//!     pop order, rim = the exit's receiver. Its other outlets are redirected to the exit.
//! Lake level table (only if data_lakes), after the flats: each table point's nearest lattice
//!   node; if that node is in a depression basin with a non-ice node below the point's level,
//!   the basin takes the level (the first point in table order wins; a later point within tol
//!   of it is silent). Unplaced, for the shell to warn: a point in no depression, one whose
//!   basin has no non-ice node below its level, or one more than tol from the basin's level.
//!   The level is the present one; the era's elevation change is not added.
//! Discharge: own runoff per land node, then nodes in reverse pop order. A node outside every
//!   basin adds its q to its receiver (none into the ocean). A basin node other than the exit
//!   keeps its q (own runoff + inflow from outside the basin). At the exit the basin resolves:
//!   Q_in = Σ q over its nodes, ascending node id, in f64. Lakes are numbered in the order their
//!   exits resolve (reverse pop order), which lake_tap's tie-break uses.
//! A depression basin with a table level L: a lake at L, kept even above the spill (the table
//!   is trusted over the data's 10 km spill); footprint = non-ice nodes with e < L. It drains
//!   by its surplus, whatever L is against the spill: Open if Q_in > Σc over the nodes below L
//!   (outflow = Q_in − Σc, evaporation = Σc, and the exit then joins the footprint as its
//!   outlet unless ice), else Terminal (outflow 0, evaporation = Q_in). An endorheic table lake
//!   (the Caspian; its basin is the sinks routing seeded) is Terminal whatever its balance, its
//!   surplus max(0, Q_in − Σc) reported, not routed (Task 11d fix round 2). It overrides every
//!   rule below.
//! A basin whose main mapped lake (below) is a listed reservoir the era has filled, past eras
//!   only (the present day's map decides): its dam holds it at S whatever the balance, as the
//!   depression basin's Data lake for spill > S + OPEN_LAKE_MAP_TOL_M below (Aswan round 1:
//!   levelled at the flat's median, the burnt trench under Lake Nasser drew a chain of pools in
//!   1991). It comes after the table, before the rules below.
//! A flat basin: if Q_in ≥ DATA_LAKE_MIN_BALANCE × Σc and at least DATA_LAKE_MIN_NODES of its
//!   nodes are mapped: Data lake at level = spill = min e, footprint = all its nodes, outflow =
//!   max(0, Q_in − Σc), evaporation = Q_in − outflow. Otherwise no lake (it passes Q_in on).
//!   Either way it routes as a spilling basin (below).
//! A depression basin:
//!   - Data (only if data_lakes): F = the connected non-ice basin nodes within tol of the basin
//!     minimum (ties: lowest id), grown by BFS from it. If |F| ≥ DATA_LAKE_MIN_NODES and
//!     DATA_LAKE_MIN_BALANCE × Σ_F c ≤ Q_in ≤ DATA_LAKE_MAX_BALANCE × Σ_F c: level = median e of F
//!     (mean of the middle two for an even count); candidate = F ∪ {e < level}; it is a lake only
//!     if at least DATA_LAKE_MIN_NODES candidate nodes are mapped (else the balance decides):
//!     footprint = candidate minus ice; outflow = max(0, Q_in − Σ_footprint c) if level ≥
//!     spill − tol, else 0.
//!   - Otherwise the balance: group basin nodes by distinct e, ascending; C_g = Σc through g.
//!     C_last < Q_in: Open. The main mapped lake is the map id holding the most basin nodes
//!       (any node, ice included; ties: the lowest id); S = the highest surface among its nodes.
//!       - Data lakes and no mapped node: no lake (breached: the lattice dammed a valley that
//!         holds no lake today; Q_in passes through the spill).
//!       - spill > S + OPEN_LAKE_MAP_TOL_M: Data lake at level = S, footprint = the main mapped
//!         lake's non-ice nodes (round 2: never every basin node below S, which flooded plains
//!         between lakes, and never the basin's exit off the map: fix round 1). The basin routes
//!         as one with no lake (BFS from the exit alone); the footprint's water gathers at the
//!         lake's outlet, its node nearest the exit by BFS steps (ties: the highest id; the exit
//!         itself when mapped), whose inflow Q_lake gives outflow = max(0, Q_lake − Σ_footprint
//!         c), evaporation = Q_lake − outflow; the outlet passes the outflow on toward the exit,
//!         which passes everything over the rim. The lake's `exit` is its outlet.
//!       - Otherwise: level = spill, evaporation = C_last, outflow = Q_in − C_last, footprint =
//!         all non-ice basin nodes; no lake if spill − min e < MIN_LAKE_DEPTH_M.
//!     Else Terminal: g = first group with C_g ≥ Q_in, level = e_g + (Q_in − C_{g−1}) /
//!       (C_g − C_{g−1}) × (e_{g+1} − e_g) (0 when that step is 0; e_{last+1} = spill),
//!       evaporation = Q_in, outflow = 0; sinks = nodes with e ≤ e_g; footprint = sinks minus
//!       ice; no lake if the footprint is empty, or if level − min e < MIN_LAKE_DEPTH_M and
//!       Q_in < RIVER_MIN_DISCHARGE_M3S (a playa). Data lakes, no mapped node and fewer than
//!       UNMAPPED_LAKE_MIN_NODES footprint nodes: no lake, and the lowest node (ties: the lowest
//!       id) is the only sink (a pit in the lattice: a ridge node or a gorge it cannot see).
//!       Data lakes, no mapped node, and at least half the non-ice nodes with e ≤ e_g on a
//!       reservoir yet to fill in the era (a listed reservoir before its fill year, else today's
//!       reservoir map before its dam year; none at the present day; water-fit Task 8): no
//!       lake, breached as above (Q_in passes through the spill). This comes first.
//! Routing inside a basin, always local: sources are, for a basin that passes water on (Open,
//!   Data lake with outflow, an Open table lake, a flat, no lake), its footprint plus its exit (a
//!   lake with outflow adds the exit to its footprint unless ice); for any other basin
//!   (Terminal, a playa, Data lake without outflow, a Terminal table lake), its sinks (Data and
//!   table lakes: the nodes in the footprint or with e below the level, ice included). BFS from the sources over the
//!   basin's nodes. Every other node routes to the neighbour one step closer with the lowest e
//!   (ties: neighbour order). A ridged step (`Routed::blocked`, Task 11g) is no step for the BFS
//!   or the choice, unless a node can be reached no other way. Re-accumulate q and area in descending distance, ties ascending id.
//!   A basin that passes water on then adds each other source's q and area to the exit
//!   (ascending id) and redirects it to the exit; the outflow (the lake's, or q[exit] with no
//!   lake) and the exit's area go to the exit's receiver (the rim, or a lower neighbour outside),
//!   unless ocean. Sinks of any other basin keep their water and have no receiver.
//! Perched lakes (2026-12-05; a past era with data lakes, not a flat): each map id in the basin
//!   whose nodes include no source and no node of the basin's lake, with at least
//!   DATA_LAKE_MIN_NODES non-ice nodes, is a lake of its own: Data, at the highest surface of its
//!   nodes, over those non-ice nodes. Its outlet is its node with the least BFS distance to the
//!   sources (ties: the highest id). In the re-accumulation its other nodes add their q and area
//!   to the outlet, which takes Q_in = q there, passes max(0, Q_in − Σ_footprint c) on to its
//!   target and evaporates the rest (counted with the channels' losses, so the basin's lake
//!   receives less). It is kept only if Q_in ≥ DATA_LAKE_MIN_BALANCE × Σ_footprint c (else a
//!   playa); kept lakes follow the basin's lake in the lake list, in map id order. A basin holds
//!   one lake by the rules above, and the Sea of Galilee, once its basin joined the Dead Sea's
//!   (`route`'s Submerged rule), vanished; so did Titicaca above Poopó at 100 years ago.
//! Surface lakes (2026-12-23; a past era with data lakes, after the walk): the Open lake with the
//!   most nodes of a mapped lake (no listed reservoir), at most OPEN_LAKE_MAP_TOL_M off its
//!   highest surface S, where at least half the mapped nodes have e ≥ their surface −
//!   LAKE_SURFACE_TOL_M (the terrain is the lake's surface): Data, level = max(level, S),
//!   footprint also every mapped node in no lake, off ice and ocean. The balance stays.
//! Shore steps: 1 on a footprint node with a neighbour that is off the footprint (in the basin
//!   or outside it); a missing neighbour (a cube corner's duplicate, a grid's edge) does not
//!   count. Then BFS inward.
//! ```

use std::collections::{HashMap, HashSet, VecDeque};

use super::params::{
    DATA_LAKE_FLAT_MAX_OUTLETS, DATA_LAKE_FLAT_MIN_NODES, DATA_LAKE_FLAT_TOL_M,
    DATA_LAKE_MAX_BALANCE, DATA_LAKE_MIN_BALANCE, DATA_LAKE_MIN_NODES, LAKE_SURFACE_TOL_M,
    MIN_LAKE_DEPTH_M, OPEN_LAKE_MAP_TOL_M, RIVER_MIN_DISCHARGE_M3S, UNMAPPED_LAKE_MIN_NODES,
};
use super::today::Today;
use super::{HydroGraph, MappedLake, NO_BASIN, RECEIVER_EXIT, RECEIVER_NONE, Routed};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LakeKind {
    /// Fills to its spill and overflows.
    Open,
    /// Evaporates all its inflow below the spill.
    Terminal,
    /// Holds the level of a lake surface in the present-day data.
    Data,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lake {
    pub level_m: f32,
    /// The basin's filled level: where it would overflow.
    pub spill_m: f32,
    pub kind: LakeKind,
    pub inflow_m3s: f64,
    pub evaporation_m3s: f64,
    pub outflow_m3s: f64,
    /// The footprint's area.
    pub area_km2: f64,
    /// Where the lake's outflow leaves it: the basin's exit node (an outflow leaves over the
    /// basin's rim), or for a past era's capped mapped lake its outlet among its own nodes, and
    /// for a present-day mapped lake its outlet ([`super::today`]).
    pub exit: u32,
    /// What an endorheic table lake (the Caspian) receives beyond its evaporation capacity
    /// (m³/s): it is terminal whatever its balance, and the surplus is reported, not routed
    /// (Task 11d fix round 2). 0 for every other lake.
    pub surplus_m3s: f64,
}

/// A footprint node: its lake and its distance from the shore in nodes (1 on the shore).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LakeNode {
    pub node: u32,
    pub lake: u16,
    pub shore_steps: u16,
}

/// The water balance of a basin by evaporation capacity alone.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Balance {
    /// `Open` or `Terminal`.
    pub kind: LakeKind,
    pub level_m: f64,
    pub evaporation_m3s: f64,
    pub outflow_m3s: f64,
    /// The elevation of the highest group the water reaches: nodes at or below it are wet.
    /// The spill for an open basin.
    pub wet_through_m: f32,
}

/// The balance of a basin whose nodes have elevations `e` and capacities `capacity` (m³/s),
/// spilling at `spill_m`, receiving `q_in` (m³/s). The groups are the distinct elevations.
pub(crate) fn balance(e: &[f32], capacity: &[f64], spill_m: f32, q_in: f64) -> Balance {
    let mut by_e: Vec<usize> = (0..e.len()).collect();
    by_e.sort_by(|&a, &b| e[a].total_cmp(&e[b]).then(a.cmp(&b)));
    // (elevation, cumulative capacity through the group).
    let mut groups: Vec<(f32, f64)> = Vec::new();
    let mut total = 0.0;
    for &k in &by_e {
        total += capacity[k];
        match groups.last_mut() {
            Some(g) if g.0 == e[k] => g.1 = total,
            _ => groups.push((e[k], total)),
        }
    }
    if total < q_in || groups.is_empty() {
        return Balance {
            kind: LakeKind::Open,
            level_m: f64::from(spill_m),
            evaporation_m3s: total,
            outflow_m3s: q_in - total,
            wet_through_m: spill_m,
        };
    }
    let g = groups.partition_point(|&(_, c)| c < q_in);
    let below = if g == 0 { 0.0 } else { groups[g - 1].1 };
    let step = groups[g].1 - below;
    let frac = if step > 0.0 {
        (q_in - below) / step
    } else {
        0.0
    };
    let next = groups.get(g + 1).map_or(spill_m, |&(e, _)| e);
    let e_g = f64::from(groups[g].0);
    Balance {
        kind: LakeKind::Terminal,
        level_m: e_g + frac * (f64::from(next) - e_g),
        evaporation_m3s: q_in,
        outflow_m3s: 0.0,
        wet_through_m: groups[g].0,
    }
}

/// How a basin's water leaves it.
enum Outcome {
    /// Routing's tree into the exit, then the rim. `lake` is `None` for a basin too shallow for
    /// one, which passes everything through.
    Spill { lake: Option<(Lake, Vec<bool>)> },
    /// Routing's tree into the exit, then the rim, as with no lake, through a lake that need
    /// not hold the exit (a past era's capped mapped lake): its footprint's water gathers at its
    /// outlet, the footprint node nearest the exit (ties: the highest id), which passes on what
    /// its surface does not evaporate (`capacity`, m³/s).
    Through {
        lake: (Lake, Vec<bool>),
        capacity: f64,
    },
    /// The sinks keep their water.
    Sink {
        lake: Option<(Lake, Vec<bool>)>,
        sinks: Vec<bool>,
        evaporation_m3s: f64,
    },
}

/// Computes the withdrawal on a flowing reach from its nodes, terrain and inflow.
pub(super) type ReachLoss<'a> = dyn Fn(u32, u32, &[f32], f32) -> f32 + 'a;

/// Withdraw only available water and account for the actual rounded change.
pub(super) fn after_loss(q: f32, demand: f32, evaporated: &mut f64) -> f32 {
    let out = (q - demand).max(0.0);
    *evaporated += f64::from(q) - f64::from(out);
    out
}

/// The share of a flow `before` that is left as `after` (1 where there was none to lose).
fn kept(after: f32, before: f32) -> f32 {
    if before > 0.0 {
        (after / before).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Discharge (m³/s) and drainage area (km²) per node, resumable: [`Accumulation::init_step`]
/// until it returns true, then [`Accumulation::walk_step`] until it returns true.
pub(crate) struct Accumulation {
    pub deltas: super::delta::Deltas,
    pub q: Vec<f32>,
    pub area_km2: Vec<f32>,
    pub lakes: Vec<Lake>,
    /// Footprint nodes, sorted by node once the walk is done.
    pub lake_nodes: Vec<LakeNode>,
    /// Held course nodes whose receivers a basin's rewrite changed, sorted once the walk is
    /// done ([`Routed::held`]).
    pub basin_routed: Vec<u32>,
    /// All the water evaporated in basins, lakes or not (a check on conservation).
    pub evaporated_m3s: f64,
    next_init: u32,
    next_walk: u32,
    /// `routed.basins[first_flat..]` are the data's flats ([`Flats`]), not depressions.
    first_flat: u32,
    /// `(basin, level)` from the lake level table, sorted by basin ([`place_levels`]).
    levels: Vec<(u32, f32)>,
    /// Endorheic table lakes' basins, sorted ([`Accumulation::set_endorheic`]).
    endorheic: Vec<u32>,
    /// The nodes a present-day mapped lake holds, sorted by node ([`Accumulation::set_mapped`]).
    /// Empty without data lakes.
    mapped: Vec<(u32, MappedLake)>,
    /// The nodes on today's reservoirs yet to fill in the era, sorted
    /// ([`Accumulation::set_dammed`]).
    dammed: Vec<u32>,
    /// The present-day snapshot with today's terrain: the map decides every lake
    /// ([`super::today`]).
    present: bool,
    /// Present mode: each land node's own runoff, kept for the overlay (its own area it reads
    /// off the graph again, [`own_areas_km2`]).
    own: Option<Vec<f32>>,
    /// Present mode: the overlay, once the walk is done.
    today: Option<Box<Today>>,
    /// A large basin being gathered ([`GATHER_AT_ONCE`]); the walk waits for it.
    gathering: Option<Box<BasinInputs>>,
    /// Past eras on today's terrain with today's climate ([`Accumulation::set_anchored`]):
    /// each node's discharge under today's climate, carried along the era's own routing (its
    /// losses, lakes and splits taken in proportion). Empty otherwise.
    shadow: Vec<f32>,
    /// Today's evaporation capacity (m³/s) of each node in `mapped`, by index there.
    mapped_today_cap: Vec<f64>,
    /// Basins left to the balance alone though anchored, sorted
    /// ([`UNANCHORED_LAKES`](super::params::UNANCHORED_LAKES)).
    unanchored: Vec<u32>,
    /// The highest surface on record (m) of anchored basins' lakes
    /// ([`RECORDED_HIGHS`](super::params::RECORDED_HIGHS)).
    recorded_highs: Vec<(u32, f64)>,
}

/// Each land node's own area (km²), as [`Accumulation::init_step`] sets it before the walk
/// carries it down (0 on the ocean): the overlay's start, rebuilt rather than kept as a copy
/// through the walk.
fn own_areas_km2(g: &impl HydroGraph, routed: &Routed) -> Vec<f32> {
    (0..g.len())
        .map(|i| match routed.ocean[i as usize] {
            true => 0.0,
            false => (g.area_m2(i) * 1e-6) as f32,
        })
        .collect()
}

/// Places lake level table points `(nearest node, level)`: each point whose node lies in a
/// depression basin with a non-ice node below the level gives that basin its level (the first
/// point wins). Returns the `(basin, level)` pairs, sorted, and the indices of the points that
/// are unplaced: in no depression, with no non-ice basin node below the level, or giving a
/// basin that already has a level another one more than `DATA_LAKE_FLAT_TOL_M` apart.
pub(crate) fn place_levels(
    routed: &Routed,
    first_flat: u32,
    ice: &impl Fn(u32) -> bool,
    points: &[(u32, f32)],
) -> (Vec<(u32, f32)>, Vec<usize>) {
    let mut placed: Vec<(u32, f32)> = Vec::new();
    let mut unplaced = Vec::new();
    for (k, &(node, level)) in points.iter().enumerate() {
        let b = routed.basin_of[node as usize];
        if b == NO_BASIN || b >= first_flat {
            unplaced.push(k);
            continue;
        }
        let wet = routed.basins[b as usize]
            .nodes
            .iter()
            .any(|&v| !ice(v) && routed.elevation_m[v as usize] < level);
        match placed.iter().find(|&&(p, _)| p == b) {
            _ if !wet => unplaced.push(k),
            Some(&(_, other)) => {
                // One water body at one level (Michigan and Huron) is silent; another level is not.
                if f64::from((other - level).abs()) > DATA_LAKE_FLAT_TOL_M {
                    unplaced.push(k);
                }
            }
            None => placed.push((b, level)),
        }
    }
    placed.sort_by_key(|&(b, _)| b);
    (placed, unplaced)
}

/// The data's flats outside every depression, found resumably and registered as basins after
/// routing's own ([`Flats::register`]).
pub(crate) struct Flats {
    /// The next node id to scan.
    next: u32,
    /// One bit per node: already in a component.
    taken: Vec<u64>,
    /// One bit per node: an outlet of a kept group.
    outlet: Vec<u64>,
    queue: VecDeque<u32>,
    /// Kept groups: each one's nodes, sorted, and its outlets.
    groups: Vec<(Vec<u32>, Vec<u32>)>,
    /// `(outlet, group)`, sorted by node once the scan is done.
    lookup: Vec<(u32, u32)>,
    /// Each group's exit (its outlet popped first), `u32::MAX` until found.
    exits: Vec<u32>,
    /// The next position in `routed.order` for the exit search.
    pos: u32,
    found: usize,
    scanned: bool,
}

fn bit_of(bits: &[u64], i: u32) -> bool {
    bits[(i / 64) as usize] >> (i % 64) & 1 == 1
}

fn set_bit(bits: &mut [u64], i: u32) {
    bits[(i / 64) as usize] |= 1 << (i % 64);
}

/// Node `v`'s receiver under routing's own rule (`RECEIVER_EXIT` never occurs outside basins).
fn plain_receiver(g: &impl HydroGraph, routed: &Routed, v: u32) -> Option<u32> {
    match routed.receiver[v as usize] {
        RECEIVER_NONE => None,
        k => g.neighbours(v)[usize::from(k)],
    }
}

impl Flats {
    pub fn new(len: u32) -> Self {
        let words = len.div_ceil(64) as usize;
        Self {
            next: 0,
            taken: vec![0; words],
            outlet: vec![0; words],
            queue: VecDeque::new(),
            groups: Vec::new(),
            lookup: Vec::new(),
            exits: Vec::new(),
            pos: 0,
            found: 0,
            scanned: false,
        }
    }

    pub fn working_bytes(&self) -> usize {
        8 * (self.taken.capacity() + self.outlet.capacity() + self.lookup.capacity())
            + 4 * (self.queue.capacity()
                + self.exits.capacity()
                + self
                    .groups
                    .iter()
                    .map(|(n, o)| n.capacity() + o.capacity())
                    .sum::<usize>())
    }

    /// Scans for flats in ascending node id, then finds each group's exit. Returns `(done,
    /// units used)`.
    pub fn step(
        &mut self,
        g: &impl HydroGraph,
        routed: &Routed,
        ice: &impl Fn(u32) -> bool,
        budget: u32,
    ) -> (bool, u32) {
        let len = g.len();
        let mut used = 0;
        let free = |taken: &[u64], i: u32| {
            !bit_of(taken, i)
                && !routed.ocean[i as usize]
                && routed.basin_of[i as usize] == NO_BASIN
                && !ice(i)
        };
        let e = |i: u32| routed.elevation_m[i as usize];
        while used < budget {
            used += 1;
            if self.next < len {
                let seed = self.next;
                self.next += 1;
                if !free(&self.taken, seed) {
                    continue;
                }
                // Grow while the component's range stays within the tolerance.
                let (mut lo, mut hi) = (e(seed), e(seed));
                set_bit(&mut self.taken, seed);
                let mut component = vec![seed];
                self.queue.push_back(seed);
                while let Some(v) = self.queue.pop_front() {
                    used += 1;
                    for u in g.neighbours(v).into_iter().flatten() {
                        if !free(&self.taken, u) {
                            continue;
                        }
                        let (l, h) = (lo.min(e(u)), hi.max(e(u)));
                        if f64::from(h) - f64::from(l) <= DATA_LAKE_FLAT_TOL_M {
                            (lo, hi) = (l, h);
                            set_bit(&mut self.taken, u);
                            component.push(u);
                            self.queue.push_back(u);
                        }
                    }
                }
                if component.len() >= DATA_LAKE_FLAT_MIN_NODES as usize {
                    component.sort_unstable();
                    used = used.saturating_add(component.len() as u32);
                    self.keep(g, routed, component);
                }
                continue;
            }
            if !self.scanned {
                self.scanned = true;
                self.taken = Vec::new();
                self.queue = VecDeque::new();
                self.lookup.sort_unstable();
                self.exits = vec![u32::MAX; self.groups.len()];
                continue;
            }
            if self.found == self.groups.len() || self.pos as usize == routed.order.len() {
                return (true, used);
            }
            let v = routed.order[self.pos as usize];
            self.pos += 1;
            if bit_of(&self.outlet, v) {
                let k = self
                    .lookup
                    .binary_search_by_key(&v, |&(n, _)| n)
                    .expect("an outlet is listed");
                let f = self.lookup[k].1 as usize;
                if self.exits[f] == u32::MAX {
                    self.exits[f] = v;
                    self.found += 1;
                }
            }
        }
        (false, used)
    }

    /// A component big enough: keep it if its downhill boundary is small, split by the outlet
    /// each node's routing reaches, outlets grouped by adjacency.
    fn keep(&mut self, g: &impl HydroGraph, routed: &Routed, flat: Vec<u32>) {
        let e = |i: u32| routed.elevation_m[i as usize];
        let local = |v: u32| flat.binary_search(&v).ok();
        let downhill = flat
            .iter()
            .filter(|&&v| {
                g.neighbours(v)
                    .into_iter()
                    .flatten()
                    .any(|u| local(u).is_none() && e(u) < e(v))
            })
            .count();
        if downhill > DATA_LAKE_FLAT_MAX_OUTLETS as usize {
            return;
        }
        // Each node's outlet: follow routing's receivers until one leaves the flat.
        let m = flat.len();
        let next: Vec<Option<usize>> = flat
            .iter()
            .map(|&v| plain_receiver(g, routed, v).and_then(local))
            .collect();
        let mut root = vec![usize::MAX; m];
        let mut path = Vec::new();
        for k in 0..m {
            let mut at = k;
            while root[at] == usize::MAX {
                match next[at] {
                    Some(n) => {
                        path.push(at);
                        at = n;
                    }
                    None => root[at] = at,
                }
            }
            let r = root[at];
            for p in path.drain(..) {
                root[p] = r;
            }
        }
        // Outlets (ascending id) grouped by 8-adjacency, in order of their lowest outlet.
        let outlets: Vec<usize> = (0..m).filter(|&k| next[k].is_none()).collect();
        let mut group_of = vec![usize::MAX; m];
        let mut groups = 0;
        for &o in &outlets {
            if group_of[o] != usize::MAX {
                continue;
            }
            group_of[o] = groups;
            let mut queue = VecDeque::from([o]);
            while let Some(k) = queue.pop_front() {
                for j in g
                    .neighbours(flat[k])
                    .into_iter()
                    .flatten()
                    .filter_map(local)
                {
                    if next[j].is_none() && group_of[j] == usize::MAX {
                        group_of[j] = groups;
                        queue.push_back(j);
                    }
                }
            }
            groups += 1;
        }
        for gr in 0..groups {
            let nodes: Vec<u32> = (0..m)
                .filter(|&k| group_of[root[k]] == gr)
                .map(|k| flat[k])
                .collect();
            if nodes.len() < DATA_LAKE_FLAT_MIN_NODES as usize {
                continue;
            }
            let id = self.groups.len() as u32;
            let outs: Vec<u32> = outlets
                .iter()
                .filter(|&&o| group_of[o] == gr)
                .map(|&o| flat[o])
                .collect();
            for &o in &outs {
                set_bit(&mut self.outlet, o);
                self.lookup.push((o, id));
            }
            self.groups.push((nodes, outs));
        }
    }

    /// Appends each kept group to `routed.basins`, with its lowest elevation as its `spill_m`
    /// and its exit's receiver as its rim, and redirects its other outlets to the exit (they
    /// are adjacent outlets of one channel). Returns the index of the first flat basin.
    pub fn register(self, g: &impl HydroGraph, routed: &mut Routed) -> u32 {
        let first = routed.basins.len() as u32;
        for (f, (nodes, outlets)) in self.groups.into_iter().enumerate() {
            let exit = self.exits[f];
            assert_ne!(exit, u32::MAX, "every flat node is popped");
            let b = first + f as u32;
            let rim = plain_receiver(g, routed, exit).unwrap_or(exit);
            let level = nodes
                .iter()
                .map(|&v| routed.elevation_m[v as usize])
                .fold(f32::INFINITY, f32::min);
            for &v in &nodes {
                routed.basin_of[v as usize] = b;
            }
            for &o in outlets.iter().filter(|&&o| o != exit) {
                routed.receiver[o as usize] = RECEIVER_EXIT;
            }
            routed.basins.push(super::Basin {
                nodes,
                spill_m: level,
                exit,
                rim,
            });
        }
        first
    }
}

/// A basin's neighbours inside it, by local index: `NOT_IN` outside the basin, `ABSENT` where
/// the graph has no neighbour (a cube corner's duplicate, a grid's edge).
const NOT_IN: u32 = u32::MAX;
const ABSENT: u32 = u32::MAX - 1;

/// Each node's distance from the shore of the lake over `footprint`: 1 where a lattice neighbour
/// is not in the lake, then inward.
fn shore_steps_over(g: &impl HydroGraph, footprint: &[u32]) -> HashMap<u32, u16> {
    let mut steps: HashMap<u32, u16> = footprint.iter().map(|&v| (v, 0)).collect();
    let mut queue = VecDeque::new();
    for &v in footprint {
        if g.neighbours(v)
            .iter()
            .any(|j| j.is_none_or(|j| !steps.contains_key(&j)))
        {
            steps.insert(v, 1);
            queue.push_back(v);
        }
    }
    while let Some(v) = queue.pop_front() {
        let next = steps[&v].saturating_add(1);
        for j in g.neighbours(v).into_iter().flatten() {
            if steps.get(&j) == Some(&0) {
                steps.insert(j, next);
                queue.push_back(j);
            }
        }
    }
    steps
}

/// Basins larger than this many nodes gather their inputs over several walk steps: resolving
/// a 13,459-node basin at once took 2.6 ms natively (rivers and lakes Task 10, fix round 1).
pub(crate) const GATHER_AT_ONCE: usize = 1024;
/// Units a gathered node costs: about 150 ns natively (its area, its climate and eight
/// in-basin neighbour searches), four times a typical walk unit.
const GATHER_NODE_UNITS: u32 = 4;

/// A basin's per-node inputs to [`Accumulation::resolve_with`], gathered in node order (so
/// `q_in` sums in the same order as at once).
#[derive(Clone, Debug)]
struct BasinInputs {
    b: usize,
    e: Vec<f32>,
    iced: Vec<bool>,
    area: Vec<f64>,
    cap: Vec<f64>,
    inside: Vec<[u32; 8]>,
    mapped: Vec<Option<MappedLake>>,
    dammed: Vec<bool>,
    q_in: f64,
    /// The anchor's terms ([`Accumulation::set_anchored`]): today's inflow (the shadow's) and
    /// today's capacity of the basin's mapped non-ice nodes.
    today_q_in: f64,
    today_mapped_cap: f64,
}

impl BasinInputs {
    fn new(b: usize, m: usize) -> BasinInputs {
        BasinInputs {
            b,
            e: Vec::with_capacity(m),
            iced: Vec::with_capacity(m),
            area: Vec::with_capacity(m),
            cap: Vec::with_capacity(m),
            inside: Vec::with_capacity(m),
            mapped: Vec::with_capacity(m),
            dammed: Vec::with_capacity(m),
            q_in: 0.0,
            today_q_in: 0.0,
            today_mapped_cap: 0.0,
        }
    }

    fn complete(&self, routed: &Routed) -> bool {
        self.e.len() == routed.basins[self.b].nodes.len()
    }

    fn bytes(&self) -> usize {
        self.e.capacity() * 4
            + self.iced.capacity()
            + 16 * self.area.capacity()
            + 32 * self.inside.capacity()
            + self.mapped.capacity() * std::mem::size_of::<Option<MappedLake>>()
            + self.dammed.capacity()
    }
}

impl Accumulation {
    /// `first_flat` is the index of the first basin [`Flats::register`] added, or the basin
    /// count when there are none.
    pub fn new(len: u32, first_flat: u32) -> Self {
        Self {
            deltas: Default::default(),
            first_flat,
            levels: Vec::new(),
            endorheic: Vec::new(),
            mapped: Vec::new(),
            dammed: Vec::new(),
            present: false,
            own: None,
            today: None,
            gathering: None,
            shadow: Vec::new(),
            mapped_today_cap: Vec::new(),
            unanchored: Vec::new(),
            recorded_highs: Vec::new(),
            q: vec![0.0; len as usize],
            area_km2: vec![0.0; len as usize],
            lakes: Vec::new(),
            lake_nodes: Vec::new(),
            basin_routed: Vec::new(),
            evaporated_m3s: 0.0,
            next_init: 0,
            next_walk: 0,
        }
    }

    /// Sets the table's basin levels ([`place_levels`]).
    /// The basins of endorheic table lakes, sorted: terminal whatever their balance (Task 11d
    /// fix round 2).
    pub fn set_endorheic(&mut self, mut basins: Vec<u32>) {
        basins.sort_unstable();
        self.endorheic = basins;
    }

    /// Whether basin `b` holds an endorheic table lake.
    pub(crate) fn is_endorheic(&self, b: u32) -> bool {
        self.endorheic.binary_search(&b).is_ok()
    }

    pub fn set_levels(&mut self, levels: Vec<(u32, f32)>) {
        self.levels = levels;
    }

    /// Sets the nodes the present-day lake map holds, sorted by node (only used with data
    /// lakes).
    pub fn set_mapped(&mut self, mapped: Vec<(u32, MappedLake)>) {
        debug_assert!(mapped.windows(2).all(|w| w[0].0 < w[1].0));
        self.mapped = mapped;
    }

    /// Sets the nodes on today's reservoirs yet to fill in the era, sorted (only used with data
    /// lakes; water-fit Task 8).
    pub fn set_dammed(&mut self, dammed: Vec<u32>) {
        debug_assert!(dammed.windows(2).all(|w| w[0] < w[1]));
        self.dammed = dammed;
    }

    /// Present mode, with data lakes at the present-day snapshot: the walk makes no lake but
    /// the table's, and the map's lakes come after it ([`super::today`]).
    pub fn set_present(&mut self, present: bool) {
        self.present = present;
    }

    /// Anchors the closed basins to today's lake map (a past era on today's terrain, with
    /// today's climate): [`Accumulation::init_today_step`] then sets each node's runoff and each
    /// mapped node's capacity under today's climate. Call after [`Accumulation::set_mapped`].
    /// The `unanchored` basins keep the balance alone
    /// ([`UNANCHORED_LAKES`](super::params::UNANCHORED_LAKES)).
    pub fn set_anchored(&mut self, mut unanchored: Vec<u32>) {
        debug_assert!(!self.present, "the present needs no anchor");
        self.shadow = vec![0.0; self.q.len()];
        self.mapped_today_cap = vec![0.0; self.mapped.len()];
        unanchored.sort_unstable();
        unanchored.dedup();
        self.unanchored = unanchored;
    }

    /// Keeps each listed basin's anchored lake at or below its highest surface on record (m).
    pub fn set_recorded_highs(&mut self, highs: Vec<(u32, f64)>) {
        self.recorded_highs = highs;
    }

    /// The level (m) an anchored lake of basin `b` never stands above.
    fn recorded_high(&self, b: u32) -> f64 {
        let high = self.recorded_highs.iter().find(|h| h.0 == b);
        high.map_or(f64::INFINITY, |h| h.1)
    }

    /// Whether the closed basins are anchored to today's map.
    pub fn anchored(&self) -> bool {
        !self.shadow.is_empty()
    }

    /// The mapped lake at `node`, if the map holds it.
    pub(super) fn mapped_at(&self, node: u32) -> Option<MappedLake> {
        self.mapped
            .binary_search_by_key(&node, |&(n, _)| n)
            .ok()
            .map(|k| self.mapped[k].1)
    }

    pub fn working_bytes(&self) -> usize {
        self.deltas.order_bytes()
            + 12 * self.mapped.capacity()
            + 4 * self.dammed.capacity()
            + self.own.as_ref().map_or(0, |q| 4 * q.capacity())
            + self.today.as_ref().map_or(0, |t| t.working_bytes())
            + self.gathering.as_ref().map_or(0, |i| i.bytes())
            + 4 * (self.q.capacity() + self.area_km2.capacity() + self.shadow.capacity())
            + 8 * self.mapped_today_cap.capacity()
            + self.lakes.capacity() * std::mem::size_of::<Lake>()
            + self.lake_nodes.capacity() * std::mem::size_of::<LakeNode>()
    }

    /// Sets each land node's own runoff (`own(i, area m²)`, m³/s) and area. Returns
    /// `(done, units used)`.
    #[cfg(test)]
    pub fn init_step(
        &mut self,
        g: &impl HydroGraph,
        routed: &Routed,
        own: impl FnMut(u32, f64) -> f32,
        budget: u32,
    ) -> (bool, u32) {
        self.init_today_step(g, routed, own, |_, _| (0.0, 0.0), budget)
    }

    /// [`Accumulation::init_step`], with `today(i, area m²)`: a land node's own runoff (m³/s)
    /// and evaporation capacity (m³/s, 0 on ice) under today's climate, read only when anchored
    /// ([`Accumulation::set_anchored`]).
    pub fn init_today_step(
        &mut self,
        g: &impl HydroGraph,
        routed: &Routed,
        mut own: impl FnMut(u32, f64) -> f32,
        mut today: impl FnMut(u32, f64) -> (f32, f64),
        budget: u32,
    ) -> (bool, u32) {
        let mut used = 0;
        let anchored = self.anchored();
        while used < budget && self.next_init < g.len() {
            let i = self.next_init;
            if !routed.ocean[i as usize] {
                let area = g.area_m2(i);
                self.q[i as usize] = own(i, area);
                self.area_km2[i as usize] = (area * 1e-6) as f32;
                if anchored {
                    let (runoff, cap) = today(i, area);
                    self.shadow[i as usize] = runoff;
                    if let Ok(k) = self.mapped.binary_search_by_key(&i, |&(n, _)| n) {
                        self.mapped_today_cap[k] = cap;
                    }
                }
            }
            self.next_init += 1;
            used += 1;
        }
        let done = self.next_init == g.len();
        if done && self.present && self.own.is_none() {
            self.own = Some(self.q.clone());
        }
        (done, used)
    }

    /// Walks the nodes upstream first, resolving each basin at its exit. `capacity(i, e, area)`
    /// is a non-ice node's evaporation capacity (m³/s) at its elevation `e` over its area (m²);
    /// `ice(i)` says a node is an ice node. Rewrites
    /// `routed.receiver` inside terminal basins. Returns `(done, units used)`.
    #[allow(clippy::too_many_arguments)]
    pub fn walk_step(
        &mut self,
        g: &impl HydroGraph,
        routed: &mut Routed,
        ice: &impl Fn(u32) -> bool,
        mut capacity: impl FnMut(u32, f32, f64) -> f64,
        loss: &ReachLoss,
        data_lakes: bool,
        budget: u32,
    ) -> (bool, u32) {
        let (ordered, mut used) = self.deltas.order_step(g, routed, budget);
        if !ordered || used == budget {
            return (false, used);
        }
        let len = routed.order.len() as u32;
        while used < budget && (self.next_walk < len || self.gathering.is_some()) {
            if let Some(mut inputs) = self.gathering.take() {
                let left = budget - used;
                used += self.gather(g, routed, &mut inputs, ice, &mut capacity, data_lakes, left);
                if inputs.complete(routed) {
                    used += self.resolve_with(g, routed, *inputs, data_lakes, loss);
                } else {
                    self.gathering = Some(inputs);
                }
                continue;
            }
            let i = routed.order[(len - 1 - self.next_walk) as usize];
            self.next_walk += 1;
            let b = routed.basin_of[i as usize];
            if b == NO_BASIN {
                used += 1;
                self.walk_node(g, routed, i, loss);
            } else if routed.basins[b as usize].exit == i {
                let m = routed.basins[b as usize].nodes.len();
                if m <= GATHER_AT_ONCE {
                    used +=
                        self.resolve(g, routed, b as usize, ice, &mut capacity, data_lakes, loss);
                } else {
                    self.gathering = Some(Box::new(BasinInputs::new(b as usize, m)));
                }
            } else {
                used += 1;
            }
        }
        let walked = self.next_walk == len && self.gathering.is_none();
        if walked {
            if data_lakes && !self.present {
                self.reservoir_lakes(g, &*routed, ice);
                self.surface_lakes(g, &*routed, ice);
            }
            self.lake_nodes.sort_unstable_by_key(|n| n.node);
            self.basin_routed.sort_unstable();
        }
        if !walked || !(self.present && data_lakes) {
            return (walked, used);
        }
        // Present mode: the map's lakes, after the walk.
        let mut today = match self.today.take() {
            Some(t) => t,
            None => {
                let q = self.own.take().expect("init_step kept the own runoff");
                // The overlay puts its own areas in place of the walk's ([`Today`]), and reads
                // none of these: freed, they leave the pass's peak.
                self.area_km2 = Vec::new();
                self.deltas.connect(g, routed);
                Box::new(Today::new(q, own_areas_km2(g, routed)))
            }
        };
        let mapped = std::mem::take(&mut self.mapped);
        let (done, u) = today.step(
            self,
            &mapped,
            g,
            routed,
            ice,
            &mut capacity,
            loss,
            budget.saturating_sub(used).max(1),
        );
        self.mapped = mapped;
        self.today = Some(today);
        (done, used.saturating_add(u))
    }

    /// A node outside every basin passes its water, less its reach's withdrawal, to its
    /// receiver (and a delta's arms): today's water in the same shares.
    fn walk_node(&mut self, g: &impl HydroGraph, routed: &Routed, i: u32, loss: &ReachLoss) {
        let to = match routed.receiver[i as usize] {
            RECEIVER_NONE => None,
            k => g.neighbours(i)[usize::from(k)],
        };
        if let Some(j) = to {
            let qi = self.q[i as usize];
            self.q[i as usize] = after_loss(
                qi,
                loss(i, j, &routed.elevation_m, qi),
                &mut self.evaporated_m3s,
            );
            // Today's water loses the same share.
            if let Some(s) = self.shadow.get_mut(i as usize) {
                *s *= kept(self.q[i as usize], qi);
            }
        }
        if let Some(j) = to {
            let q_left = self.q[i as usize];
            let s_left = self.shadow.get(i as usize).copied().unwrap_or(0.0);
            let mut main = (q_left, self.area_km2[i as usize]);
            if !self.present && !self.deltas.forks.is_empty() {
                main = self.deltas.distribute(i, main.0, main.1, |arm, q, a| {
                    self.q[arm as usize] += q;
                    self.area_km2[arm as usize] += a;
                    if let Some(s) = self.shadow.get_mut(arm as usize) {
                        *s += if q_left > 0.0 {
                            s_left * q / q_left
                        } else {
                            0.0
                        };
                    }
                });
            }
            if !routed.ocean[j as usize] {
                self.q[j as usize] += main.0;
                self.area_km2[j as usize] += main.1;
                if let Some(s) = self.shadow.get_mut(j as usize) {
                    *s += s_left * kept(main.0, q_left);
                }
            }
        }
    }

    /// Past eras with data lakes, after the walk (M6 Task 21): each listed reservoir filled by
    /// the era that no basin made a lake stands at its mapped surface over its own nodes. The
    /// lattice cannot see a dam, so a reservoir's flat surface drains down the river past it
    /// and forms no basin (Lake Volta, Itaipu); the present day's map draws them, the walk alone
    /// lost them in every past era. The lake takes no water: its outlet, the node of its
    /// footprint with the largest discharge, passes its inflow on (as a dam's spillway does).
    /// A reservoir half of whose nodes already hold a lake (Lake Nasser's) is left as it is.
    fn reservoir_lakes(
        &mut self,
        g: &impl HydroGraph,
        routed: &Routed,
        ice: &impl Fn(u32) -> bool,
    ) {
        let in_lake: HashSet<u32> = self.lake_nodes.iter().map(|n| n.node).collect();
        let mut groups: Vec<(u16, f32, Vec<u32>)> = Vec::new();
        for &(v, l) in self.mapped.iter().filter(|(_, l)| l.reservoir) {
            match groups.iter_mut().find(|g| g.0 == l.id) {
                Some(group) => {
                    group.1 = group.1.max(l.surface_m);
                    group.2.push(v);
                }
                None => groups.push((l.id, l.surface_m, vec![v])),
            }
        }
        groups.sort_unstable_by_key(|g| g.0);
        for (_, surface, nodes) in groups {
            let held = nodes.iter().filter(|v| in_lake.contains(v)).count();
            if 2 * held >= nodes.len() {
                continue;
            }
            let footprint: Vec<u32> = nodes
                .into_iter()
                .filter(|&v| !in_lake.contains(&v) && !ice(v) && !routed.ocean[v as usize])
                .collect();
            let Some(&outlet) = footprint.iter().max_by(|&&a, &&b| {
                self.q[a as usize]
                    .total_cmp(&self.q[b as usize])
                    .then(b.cmp(&a))
            }) else {
                continue;
            };
            let id = u16::try_from(self.lakes.len()).expect("at most 65,535 lakes per era");
            let inflow = f64::from(self.q[outlet as usize]);
            self.lakes.push(Lake {
                level_m: surface,
                spill_m: surface,
                kind: LakeKind::Data,
                inflow_m3s: inflow,
                evaporation_m3s: 0.0,
                outflow_m3s: inflow,
                area_km2: footprint.iter().map(|&v| g.area_m2(v) * 1e-6).sum(),
                exit: outlet,
                surplus_m3s: 0.0,
            });
            let steps = shore_steps_over(g, &footprint);
            for v in footprint {
                self.lake_nodes.push(LakeNode {
                    node: v,
                    lake: id,
                    shore_steps: steps[&v],
                });
            }
        }
    }

    /// Past eras with data lakes, after the walk (2026-12-23): an Open lake over a mapped lake
    /// whose terrain is the lake's own surface, not its bed, takes that lake's outline and gets a
    /// bed as today ([`LakeKind::Data`]). Such a surface is flat but for its rounding, so the
    /// basin's spill stood centimetres over half its nodes and the other half were dry land: Lake
    /// Tanganyika was half a metre deep 100,000 years ago, and Victoria and Malawi as shallow
    /// 5,000 years ago already. A lake whose bed the terrain holds (Superior, Baikal) keeps it.
    /// Only the shape changes: the lake's water balance and the rivers' water stay the walk's.
    fn surface_lakes(&mut self, g: &impl HydroGraph, routed: &Routed, ice: &impl Fn(u32) -> bool) {
        let mut held: HashMap<u32, u16> = HashMap::new();
        let mut natural: HashMap<u16, Vec<(u32, f32)>> = HashMap::new();
        for n in &self.lake_nodes {
            held.insert(n.node, n.lake);
        }
        for &(v, l) in self.mapped.iter().filter(|(_, l)| !l.reservoir) {
            natural.entry(l.id).or_default().push((v, l.surface_m));
        }
        let mut ids: Vec<u16> = natural.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let own = &natural[&id];
            // The Open lake with the most of its nodes (ties: the first).
            let mut on: Vec<u16> = own
                .iter()
                .filter_map(|(v, _)| held.get(v).copied())
                .collect();
            on.sort_unstable();
            let Some(lake) = on
                .chunk_by(|a, b| a == b)
                .filter(|c| self.lakes[usize::from(c[0])].kind == LakeKind::Open)
                .max_by(|a, b| a.len().cmp(&b.len()).then(b[0].cmp(&a[0])))
                .map(|c| c[0])
            else {
                continue;
            };
            let surface = own.iter().map(|o| o.1).fold(f32::NEG_INFINITY, f32::max);
            let level = self.lakes[usize::from(lake)].level_m;
            let at_surface = own
                .iter()
                .filter(|&&(v, s)| {
                    f64::from(routed.elevation_m[v as usize]) >= f64::from(s) - LAKE_SURFACE_TOL_M
                })
                .count();
            if f64::from((level - surface).abs()) > OPEN_LAKE_MAP_TOL_M
                || 2 * at_surface < own.len()
            {
                continue;
            }
            let more: Vec<u32> = own
                .iter()
                .map(|o| o.0)
                .filter(|&v| !held.contains_key(&v) && !ice(v) && !routed.ocean[v as usize])
                .collect();
            let l = &mut self.lakes[usize::from(lake)];
            l.kind = LakeKind::Data;
            l.level_m = level.max(surface);
            l.area_km2 += more.iter().map(|&v| g.area_m2(v) * 1e-6).sum::<f64>();
            for v in more {
                held.insert(v, lake);
                self.lake_nodes.push(LakeNode {
                    node: v,
                    lake,
                    shore_steps: 0,
                });
            }
            let mut nodes: Vec<&mut LakeNode> = self
                .lake_nodes
                .iter_mut()
                .filter(|n| n.lake == lake)
                .collect();
            let steps = shore_steps_over(g, &nodes.iter().map(|n| n.node).collect::<Vec<_>>());
            for n in &mut nodes {
                n.shore_steps = steps[&n.node];
            }
        }
    }

    /// Resolves basin `b` at once ([`Accumulation::gather`] to the end, then
    /// [`Accumulation::resolve_with`]); returns its size in units.
    #[allow(clippy::too_many_arguments)]
    fn resolve(
        &mut self,
        g: &impl HydroGraph,
        routed: &mut Routed,
        b: usize,
        ice: &impl Fn(u32) -> bool,
        capacity: &mut impl FnMut(u32, f32, f64) -> f64,
        data_lakes: bool,
        loss: &ReachLoss,
    ) -> u32 {
        let mut inputs = BasinInputs::new(b, routed.basins[b].nodes.len());
        let used = self.gather(g, routed, &mut inputs, ice, capacity, data_lakes, u32::MAX);
        self.resolve_with(g, routed, inputs, data_lakes, loss);
        used
    }

    /// Gathers about `budget` units more of a basin's per-node inputs ([`BasinInputs`]), in node
    /// order, at [`GATHER_NODE_UNITS`] a node. Returns the units used (at least 1); the inputs
    /// are complete once [`BasinInputs::complete`].
    #[expect(clippy::too_many_arguments, reason = "resolve's own inputs, in steps")]
    fn gather(
        &self,
        g: &impl HydroGraph,
        routed: &Routed,
        inputs: &mut BasinInputs,
        ice: &impl Fn(u32) -> bool,
        capacity: &mut impl FnMut(u32, f32, f64) -> f64,
        data_lakes: bool,
        budget: u32,
    ) -> u32 {
        let nodes = &routed.basins[inputs.b].nodes;
        let start = inputs.e.len();
        let count = (budget / GATHER_NODE_UNITS).max(1) as usize;
        let end = nodes.len().min(start.saturating_add(count));
        for &v in &nodes[start..end] {
            let e = routed.elevation_m[v as usize];
            let iced = ice(v);
            let area = g.area_m2(v);
            inputs.e.push(e);
            inputs.iced.push(iced);
            inputs.area.push(area);
            inputs
                .cap
                .push(if iced { 0.0 } else { capacity(v, e, area) });
            inputs.q_in += f64::from(self.q[v as usize]);
            if let Some(&s) = self.shadow.get(v as usize) {
                inputs.today_q_in += f64::from(s);
                // A reservoir yet to fill held no water in the era.
                if !iced
                    && self.dammed.binary_search(&v).is_err()
                    && let Ok(k) = self.mapped.binary_search_by_key(&v, |&(n, _)| n)
                {
                    inputs.today_mapped_cap += self.mapped_today_cap[k];
                }
            }
            inputs.inside.push(g.neighbours(v).map(|j| match j {
                None => ABSENT,
                Some(j) => nodes.binary_search(&j).map_or(NOT_IN, |k| k as u32),
            }));
            inputs
                .mapped
                .push(if data_lakes { self.mapped_at(v) } else { None });
            inputs
                .dammed
                .push(data_lakes && self.dammed.binary_search(&v).is_ok());
        }
        ((end - start) as u32 * GATHER_NODE_UNITS).max(1)
    }

    /// Resolves basin `inputs.b` from its gathered inputs. Returns the units it adds (1: the
    /// gathering counted the nodes).
    fn resolve_with(
        &mut self,
        g: &impl HydroGraph,
        routed: &mut Routed,
        inputs: BasinInputs,
        data_lakes: bool,
        loss: &ReachLoss,
    ) -> u32 {
        debug_assert!(inputs.complete(routed));
        let b = inputs.b;
        let anchor = (self.anchored() && self.unanchored.binary_search(&(b as u32)).is_err())
            .then(|| self.recorded_high(b as u32));
        let Routed {
            ocean,
            receiver,
            basins,
            held,
            submerged,
            blocked,
            elevation_m,
            ..
        } = routed;
        let elevation_m: &[f32] = elevation_m;
        let basin = &basins[b];
        let s = Shape::new(
            &inputs,
            basin,
            b as u32 >= self.first_flat,
            // The present-day map, only where the terrain is today's.
            self.present && data_lakes,
            data_lakes,
        );
        let m = s.m;
        let lake_id = self.lakes.len();
        let outcome = self.outcome(&s, anchor);
        // Sources: a spilling basin's footprint and exit, or a terminal basin's sinks. Every
        // other node routes to the neighbour one BFS step closer to them, lowest e first.
        let (mut lake, sources, spill, sink_evaporation, through) = outcome.sources(s.exit_k, m);
        // The step from basin node `k` to `j` is ridged (Task 11g): the BFS takes it only for a
        // node it cannot reach otherwise.
        let ridged = |k: usize, j: usize| {
            !blocked.is_empty() && blocked.binary_search(&(s.nodes[k], s.nodes[j])).is_ok()
        };
        let dist = s.distances(&sources, &ridged);
        let target = self.targets(&s, &dist, &sources, &ridged, held, submerged, receiver);
        // A lake the basin passes through: its outlet, and its overflow once its footprint's
        // water has gathered there.
        let outlet: Option<usize> = through.map(|_| {
            let footprint = &lake.as_ref().expect("a lake to pass through").1;
            nearest(m, footprint, &dist)
        });
        let (mut perched, perched_of) = if data_lakes && !s.present && !s.is_flat {
            s.perched(&sources, lake.as_ref().map(|(_, f)| f.as_slice()), &dist)
        } else {
            (Vec::new(), vec![None; m])
        };
        let channel_evaporation = self.pass_down(
            &s,
            &Gathering {
                sources: &sources,
                target: &target,
                dist: &dist,
                perched_of: &perched_of,
                outlet,
                through,
            },
            &mut perched,
            &mut lake,
            &|v, to, q| loss(v, to, elevation_m, q),
        );
        // A through-lake computed its balance at its outlet above. Other
        // basins were sized from inflow before routing their tributary channels.
        if through.is_none()
            && let Some((l, _)) = lake.as_mut()
        {
            l.inflow_m3s = (l.inflow_m3s - channel_evaporation).max(0.0);
            l.evaporation_m3s = l.evaporation_m3s.min(l.inflow_m3s);
            l.outflow_m3s = if spill {
                (l.inflow_m3s - l.evaporation_m3s).max(0.0)
            } else {
                0.0
            };
            l.surplus_m3s = (l.surplus_m3s - channel_evaporation).max(0.0);
        }
        self.evaporated_m3s += channel_evaporation;
        if let Some((l, _)) = lake.as_mut().filter(|_| through.is_some()) {
            l.exit = s.nodes[outlet.expect("an outlet")];
        }
        if spill {
            let out = self.drain_exit(&s, &sources, receiver, outlet, through, &mut lake);
            self.leave_basin(g, &s, receiver, ocean, out, &lake, &|v, to, q| {
                loss(v, to, elevation_m, q)
            });
        } else {
            self.evaporated_m3s += (sink_evaporation - channel_evaporation).max(0.0);
            for k in (0..m).filter(|&k| sources[k]) {
                receiver[s.nodes[k] as usize] = RECEIVER_NONE;
            }
        }
        if let Some((lake, footprint)) = lake {
            let id = u16::try_from(lake_id).expect("at most 65,535 lakes per era");
            self.add_lake(&s, id, lake, &footprint);
        }
        // A perched lake its inflow cannot keep wet is a playa: its water evaporates there, and
        // it makes no lake (Eyre's and Frome's salt pans).
        for (lake, footprint, _, _) in perched
            .into_iter()
            .filter(|(l, _, _, c)| l.inflow_m3s >= DATA_LAKE_MIN_BALANCE * c)
        {
            let id = u16::try_from(self.lakes.len()).expect("at most 65,535 lakes per era");
            self.add_lake(&s, id, lake, &footprint);
        }
        1
    }

    /// What the basin holds: the table's lake, the present-day map's, a reservoir, the data's
    /// flat or own lake, or else its balance.
    fn outcome(&self, s: &Shape, anchor: Option<f64>) -> Outcome {
        let b = s.i.b as u32;
        // The lake level table: this basin's lake stands at the table's level.
        let table_level = (!s.is_flat)
            .then(|| self.levels.binary_search_by_key(&b, |&(x, _)| x).ok())
            .flatten()
            .map(|k| f64::from(self.levels[k].1));
        let endorheic = self.endorheic.binary_search(&b).is_ok();
        let main_lake = s.main_lake();
        if let Some(table) = table_level.and_then(|level| s.table_outcome(level, endorheic)) {
            table
        } else if s.present {
            s.present_outcome()
        } else if let Some((surface, own, _)) = main_lake.as_ref().filter(|l| l.2) {
            // A listed reservoir filled by the era (Lake Nasser from 1970): its dam holds it at
            // the mapped surface whatever the balance. Levelled at the flat's median, the burnt
            // trench under it drew a chain of pools (Aswan round 1, 1991).
            s.through_at(*surface, own)
        } else if s.is_flat {
            s.flat_outcome()
        } else if let Some((level, flat)) = s.data_surface() {
            s.data_outcome(level, &flat)
        } else {
            s.balance_outcome(anchor, main_lake)
        }
    }

    /// Routes each non-source node to its neighbour a step closer to the sources (lowest
    /// first), keeping a held course's own step where it can; returns each node's target.
    #[expect(
        clippy::too_many_arguments,
        reason = "the basin's routing parts, borrowed apart"
    )]
    fn targets(
        &mut self,
        s: &Shape,
        dist: &[u32],
        sources: &[bool],
        ridged: &impl Fn(usize, usize) -> bool,
        held: &[u32],
        submerged: &[(u32, u8)],
        receiver: &mut [u8],
    ) -> Vec<usize> {
        let (m, nodes) = (s.m, s.nodes);
        let mut target = vec![usize::MAX; m];
        for k in (0..m).filter(|&k| !sources[k]) {
            // A course node held to its successor keeps it where the successor is a step closer
            // (Task 11d fix round 4); so does one the flood reached from beside, under its level
            // (`Routed::submerged`).
            let sunk = submerged
                .binary_search_by_key(&nodes[k], |&(v, _)| v)
                .ok()
                .map(|i| usize::from(submerged[i].1));
            let is_held = held.binary_search(&nodes[k]).is_ok();
            let kept = is_held
                .then(|| sunk.unwrap_or(usize::from(receiver[nodes[k] as usize])))
                .filter(|&slot| slot < 8)
                .and_then(|slot| s.neighbours_in(k)[slot].map(|j| (slot, j)))
                .filter(|&(_, j)| dist[j] < dist[k]);
            let (slot, j) = kept
                .or_else(|| s.closer(k, dist, ridged))
                .expect("a basin is connected to its sources");
            if is_held && kept.is_none() {
                self.basin_routed.push(nodes[k]);
            }
            receiver[nodes[k] as usize] = slot as u8;
            target[k] = j;
        }
        target
    }

    /// Passes the water down the basin's tree, farthest first: perched lakes and a through
    /// lake gather theirs at their outlets; other reaches lose their withdrawal. Returns what
    /// the channels evaporated.
    fn pass_down(
        &mut self,
        s: &Shape,
        w: &Gathering,
        perched: &mut [(Lake, Vec<bool>, usize, f64)],
        lake: &mut Option<(Lake, Vec<bool>)>,
        loss: &dyn Fn(u32, u32, f32) -> f32,
    ) -> f64 {
        let (m, nodes) = (s.m, s.nodes);
        let mut by_dist: Vec<usize> = (0..m).filter(|&k| !w.sources[k]).collect();
        by_dist.sort_by(|&a, &b| w.dist[b].cmp(&w.dist[a]).then(a.cmp(&b)));
        let mut channel_evaporation = 0.0;
        for k in by_dist {
            let (from, to) = (nodes[k] as usize, nodes[w.target[k]] as usize);
            let in_lake = w.through.is_some() && lake.as_ref().is_some_and(|(_, f)| f[k]);
            // The footprint gathers at its outlet (which every one of its nodes precedes).
            let gathers_at = match w.perched_of[k] {
                Some(p) => Some(perched[p].2),
                None => w.outlet.filter(|&o| in_lake && k != o),
            };
            if let Some(o) = gathers_at.filter(|&o| o != k) {
                let o = nodes[o] as usize;
                self.q[o] += self.q[from];
                self.area_km2[o] += self.area_km2[from];
                continue;
            }
            let pass = if let Some(p) = w.perched_of[k] {
                let (l, _, _, capacity) = &mut perched[p];
                l.inflow_m3s = f64::from(self.q[from]);
                l.outflow_m3s = (l.inflow_m3s - *capacity).max(0.0);
                l.evaporation_m3s = l.inflow_m3s - l.outflow_m3s;
                channel_evaporation += l.evaporation_m3s;
                self.q[from] = l.outflow_m3s as f32;
                self.q[from]
            } else if w.outlet == Some(k) {
                overflow(w.through, self.q[from], lake)
            } else {
                let q = self.q[from];
                self.q[from] = after_loss(
                    q,
                    loss(nodes[k], nodes[w.target[k]], q),
                    &mut channel_evaporation,
                );
                self.q[from]
            };
            self.q[to] += pass;
            self.area_km2[to] += self.area_km2[from];
        }
        channel_evaporation
    }

    /// A spilling basin: the lake's nodes gather at the exit, which drains over the rim (or to
    /// a lower neighbour outside the basin). Returns what the exit passes on.
    fn drain_exit(
        &mut self,
        s: &Shape,
        sources: &[bool],
        receiver: &mut [u8],
        outlet: Option<usize>,
        through: Option<f64>,
        lake: &mut Option<(Lake, Vec<bool>)>,
    ) -> f32 {
        let exit = s.exit as usize;
        for k in (0..s.m).filter(|&k| sources[k] && k != s.exit_k) {
            let v = s.nodes[k] as usize;
            receiver[v] = RECEIVER_EXIT;
            self.q[exit] += self.q[v];
            self.area_km2[exit] += self.area_km2[v];
        }
        match (outlet, &*lake) {
            // The lake's outlet is the exit itself.
            (Some(o), Some(_)) if o == s.exit_k => {
                let out = overflow(through, self.q[exit], lake);
                self.evaporated_m3s += lake.as_ref().expect("a lake").0.evaporation_m3s;
                out
            }
            // It overflowed upstream of the exit, which passes everything on.
            (Some(_), Some((l, _))) => {
                self.evaporated_m3s += l.evaporation_m3s;
                self.q[exit]
            }
            (_, Some((l, _))) => {
                self.evaporated_m3s += l.evaporation_m3s;
                l.outflow_m3s as f32
            }
            (_, None) => self.q[exit],
        }
    }

    /// The exit's water `out` leaves the basin over its rim, losing its withdrawal on the way
    /// unless the lake covers the exit; today's water leaves in the share the era's does.
    #[expect(
        clippy::too_many_arguments,
        reason = "the basin's routing parts, borrowed apart"
    )]
    fn leave_basin(
        &mut self,
        g: &impl HydroGraph,
        s: &Shape,
        receiver: &[u8],
        ocean: &[bool],
        out: f32,
        lake: &Option<(Lake, Vec<bool>)>,
        loss: &dyn Fn(u32, u32, f32) -> f32,
    ) {
        let exit = s.exit as usize;
        let down = match receiver[exit] {
            RECEIVER_NONE => None,
            k => g.neighbours(s.exit)[usize::from(k)],
        };
        let out = if let Some(j) = down
            && !lake
                .as_ref()
                .is_some_and(|(_, footprint)| footprint[s.exit_k])
        {
            let out = after_loss(out, loss(s.exit, j, out), &mut self.evaporated_m3s);
            self.q[exit] = out;
            out
        } else {
            out
        };
        if let Some(j) = down.filter(|&j| !ocean[j as usize]) {
            self.q[j as usize] += out;
            self.area_km2[j as usize] += self.area_km2[exit];
            // Today's water leaves the basin in the share the era's does.
            if let Some(share) = self.shadow.get_mut(j as usize) {
                let q_in = s.i.q_in;
                let left = if q_in > 0.0 {
                    f64::from(out) / q_in
                } else {
                    1.0
                };
                *share += (s.i.today_q_in * left.clamp(0.0, 1.0)) as f32;
            }
        }
    }

    /// Adds a lake and its footprint's nodes, with their distance from the shore.
    fn add_lake(&mut self, s: &Shape, id: u16, lake: Lake, footprint: &[bool]) {
        let steps = s.shore_steps(footprint);
        for k in (0..s.m).filter(|&k| footprint[k]) {
            self.lake_nodes.push(LakeNode {
                node: s.nodes[k],
                lake: id,
                shore_steps: steps[k],
            });
        }
        self.lakes.push(lake);
    }
}

/// How a basin's water gathers ([`Accumulation::pass_down`]).
struct Gathering<'a> {
    sources: &'a [bool],
    target: &'a [usize],
    dist: &'a [u32],
    perched_of: &'a [Option<usize>],
    outlet: Option<usize>,
    /// What a lake the basin passes through evaporates at most.
    through: Option<f64>,
}

/// A lake passed through overflows what its surface does not evaporate of `q_lake`.
fn overflow(through: Option<f64>, q_lake: f32, lake: &mut Option<(Lake, Vec<bool>)>) -> f32 {
    let capacity = through.expect("a lake passed through");
    let (l, _) = lake.as_mut().expect("a lake passed through");
    l.inflow_m3s = f64::from(q_lake);
    l.outflow_m3s = (l.inflow_m3s - capacity).max(0.0);
    l.evaporation_m3s = l.inflow_m3s - l.outflow_m3s;
    l.outflow_m3s as f32
}

/// The footprint node nearest the sources (ties: the highest index).
fn nearest(m: usize, footprint: &[bool], dist: &[u32]) -> usize {
    (0..m)
        .filter(|&k| footprint[k])
        .min_by(|&a, &b| dist[a].cmp(&dist[b]).then(b.cmp(&a)))
        .expect("a footprint")
}

impl Outcome {
    /// The lake, the routing's sources, whether the basin spills, what its sinks evaporate,
    /// and a through lake's capacity.
    #[expect(clippy::type_complexity, reason = "the parts resolve_with takes apart")]
    fn sources(
        self,
        exit_k: usize,
        m: usize,
    ) -> (Option<(Lake, Vec<bool>)>, Vec<bool>, bool, f64, Option<f64>) {
        match self {
            Outcome::Spill { lake } => {
                let mut sources = match &lake {
                    Some((_, footprint)) => footprint.clone(),
                    None => vec![false; m],
                };
                sources[exit_k] = true;
                (lake, sources, true, 0.0, None)
            }
            Outcome::Through { lake, capacity } => {
                let mut sources = vec![false; m];
                sources[exit_k] = true;
                (Some(lake), sources, true, 0.0, Some(capacity))
            }
            Outcome::Sink {
                lake,
                sinks,
                evaporation_m3s,
            } => (lake, sinks, false, evaporation_m3s, None),
        }
    }
}

/// A basin as [`Accumulation::resolve_with`] reads it: its inputs, nodes and exit, lowest
/// node, spill, and how the era treats it.
struct Shape<'a> {
    i: &'a BasinInputs,
    nodes: &'a [u32],
    m: usize,
    exit: u32,
    exit_k: usize,
    kmin: usize,
    e_min: f64,
    spill: f32,
    /// A data flat, not a depression.
    is_flat: bool,
    /// The present-day map decides its lakes.
    present: bool,
    data_lakes: bool,
}

impl<'a> Shape<'a> {
    fn new(
        i: &'a BasinInputs,
        basin: &'a super::Basin,
        is_flat: bool,
        present: bool,
        data_lakes: bool,
    ) -> Self {
        let nodes = &basin.nodes;
        let m = nodes.len();
        let exit_k = nodes
            .binary_search(&basin.exit)
            .expect("the exit is a basin node");
        let mut kmin = 0;
        for k in 1..m {
            if i.e[k] < i.e[kmin] {
                kmin = k;
            }
        }
        Shape {
            i,
            nodes,
            m,
            exit: basin.exit,
            exit_k,
            kmin,
            e_min: f64::from(i.e[kmin]),
            spill: basin.spill_m,
            is_flat,
            present,
            data_lakes,
        }
    }

    fn neighbours_in(&self, k: usize) -> [Option<usize>; 8] {
        self.i.inside[k].map(|j| (j < ABSENT).then_some(j as usize))
    }

    /// Whether the map holds enough of the nodes in `set`.
    fn on_map(&self, set: &[bool]) -> bool {
        let mapped = &self.i.mapped;
        (0..self.m)
            .filter(|&k| set[k] && mapped[k].is_some())
            .count()
            >= DATA_LAKE_MIN_NODES as usize
    }

    /// The capacity of the nodes in `footprint`.
    fn capacity(&self, footprint: &[bool]) -> f64 {
        (0..self.m)
            .filter(|&k| footprint[k])
            .map(|k| self.i.cap[k])
            .sum()
    }

    /// The mapped lake holding the most basin nodes (ties: the lowest id): its surface (the
    /// highest of its nodes'), its nodes, and whether it is a listed reservoir.
    fn main_lake(&self) -> Option<(f32, Vec<bool>, bool)> {
        let (m, mapped) = (self.m, &self.i.mapped);
        let mut ids: Vec<u16> = mapped.iter().flatten().map(|l| l.id).collect();
        ids.sort_unstable();
        ids.chunk_by(|a, b| a == b)
            .max_by(|a, b| a.len().cmp(&b.len()).then(b[0].cmp(&a[0])))
            .map(|best| {
                let id = best[0];
                let of = |k: usize| mapped[k].filter(|l| l.id == id);
                let surface = (0..m)
                    .filter_map(of)
                    .map(|l| l.surface_m)
                    .fold(f32::NEG_INFINITY, f32::max);
                let reservoir = (0..m).filter_map(of).any(|l| l.reservoir);
                (
                    surface,
                    (0..m).map(|k| of(k).is_some()).collect(),
                    reservoir,
                )
            })
    }

    fn make_lake(
        &self,
        kind: LakeKind,
        level: f64,
        evaporation: f64,
        outflow: f64,
        footprint: &[bool],
    ) -> Lake {
        let area: f64 = (0..self.m)
            .filter(|&k| footprint[k])
            .map(|k| self.i.area[k] * 1e-6)
            .sum();
        Lake {
            level_m: level as f32,
            spill_m: self.spill,
            kind,
            inflow_m3s: self.i.q_in,
            evaporation_m3s: evaporation,
            outflow_m3s: outflow,
            area_km2: area,
            exit: self.exit,
            surplus_m3s: 0.0,
        }
    }

    /// A lake at the mapped `surface` over the mapped lake's `own` nodes alone (fix round 1:
    /// never the basin's exit off the map), overflowing from its own node nearest the exit
    /// (Outcome::Through): the real outlet is a gorge, or a dam, below the lattice.
    fn through_at(&self, surface: f32, own: &[bool]) -> Outcome {
        let footprint: Vec<bool> = (0..self.m).map(|k| !self.i.iced[k] && own[k]).collect();
        let capacity = self.capacity(&footprint);
        if footprint.contains(&true) {
            let lake = self.make_lake(LakeKind::Data, f64::from(surface), 0.0, 0.0, &footprint);
            Outcome::Through {
                lake: (lake, footprint),
                capacity,
            }
        } else {
            Outcome::Spill { lake: None }
        }
    }

    /// The data's own lake surface: the flat round the lowest node, levelled at its median,
    /// where its inflow balances and the map holds it (data lakes in a past era, never on a
    /// data flat or under ice).
    fn data_surface(&self) -> Option<(f64, Vec<bool>)> {
        let (m, e, iced, kmin) = (self.m, &self.i.e, &self.i.iced, self.kmin);
        if !(self.data_lakes && !self.present && !iced[kmin] && !self.is_flat) {
            return None;
        }
        let mut flat = vec![false; m];
        let mut queue = VecDeque::from([kmin]);
        flat[kmin] = true;
        let mut members = vec![kmin];
        while let Some(k) = queue.pop_front() {
            for j in self.neighbours_in(k).into_iter().flatten() {
                if !flat[j] && !iced[j] && f64::from(e[j]) <= self.e_min + DATA_LAKE_FLAT_TOL_M {
                    flat[j] = true;
                    members.push(j);
                    queue.push_back(j);
                }
            }
        }
        let flat_capacity: f64 = members.iter().map(|&k| self.i.cap[k]).sum();
        let q_in = self.i.q_in;
        if members.len() < DATA_LAKE_MIN_NODES as usize
            || q_in < DATA_LAKE_MIN_BALANCE * flat_capacity
            || q_in > DATA_LAKE_MAX_BALANCE * flat_capacity
        {
            return None;
        }
        let mut levels: Vec<f64> = members.iter().map(|&k| f64::from(e[k])).collect();
        levels.sort_by(f64::total_cmp);
        let h = levels.len() / 2;
        let level = if levels.len() % 2 == 1 {
            levels[h]
        } else {
            0.5 * (levels[h - 1] + levels[h])
        };
        // A candidate the map does not hold is no lake: the balance decides.
        let candidate: Vec<bool> = (0..m).map(|k| flat[k] || f64::from(e[k]) < level).collect();
        self.on_map(&candidate).then_some((level, flat))
    }

    /// The table's lake at `level`: it drains by its surplus, whatever its level against the
    /// data's spill (the table's levels are low-water datums, and the data's outlet can stand
    /// above them). An endorheic lake (the Caspian; Task 11d fix round 2) is terminal whatever
    /// its balance: its surplus is reported, not routed. `None` when nothing lies below it.
    fn table_outcome(&self, level: f64, endorheic: bool) -> Option<Outcome> {
        let (m, iced, q_in) = (self.m, &self.i.iced, self.i.q_in);
        let sinks: Vec<bool> = self.i.e.iter().map(|&x| f64::from(x) < level).collect();
        let mut footprint: Vec<bool> = (0..m).map(|k| sinks[k] && !iced[k]).collect();
        if !footprint.contains(&true) {
            return None;
        }
        let capacity = self.capacity(&footprint);
        Some(if q_in > capacity && !endorheic {
            footprint[self.exit_k] |= !iced[self.exit_k];
            let outflow = q_in - capacity;
            let lake = self.make_lake(LakeKind::Open, level, capacity, outflow, &footprint);
            Outcome::Spill {
                lake: Some((lake, footprint)),
            }
        } else {
            let mut lake = self.make_lake(LakeKind::Terminal, level, q_in, 0.0, &footprint);
            if endorheic {
                lake.surplus_m3s = (q_in - capacity).max(0.0);
            }
            Outcome::Sink {
                lake: Some((lake, footprint)),
                sinks,
                evaporation_m3s: q_in,
            }
        })
    }

    /// The map decides every lake (super::today): an open basin passes its water through its
    /// spill; a closed one ends at a single sink, a dry one unless the map lays a lake on it:
    /// its lowest non-ice mapped node if it has one, else its lowest node. On the lattice a
    /// river's delta can be lower than the lake it feeds (the Omo beside Turkana, the Amu Darya
    /// beside the Aral's remnant), and ending there left the lake without its river. The lowest
    /// mapped node, not the biggest lake's, so a chain of lakes (Titicaca over Poopó) still
    /// overflows down to the last.
    fn present_outcome(&self) -> Outcome {
        let (e, iced, mapped) = (&self.i.e, &self.i.iced, &self.i.mapped);
        match balance(e, &self.i.cap, self.spill, self.i.q_in).kind {
            LakeKind::Open => Outcome::Spill { lake: None },
            _ => {
                let lake_sink = (0..self.m)
                    .filter(|&k| mapped[k].is_some() && !iced[k])
                    .min_by(|&a, &b| e[a].total_cmp(&e[b]).then(a.cmp(&b)));
                let mut sinks = vec![false; self.m];
                sinks[lake_sink.unwrap_or(self.kmin)] = true;
                Outcome::Sink {
                    lake: None,
                    sinks,
                    evaporation_m3s: self.i.q_in,
                }
            }
        }
    }

    /// The data's flat: a lake at its lowest level that passes its inflow on, less what its
    /// surface evaporates, if the inflow meets the veto. Its nodes are never ice.
    fn flat_outcome(&self) -> Outcome {
        let q_in = self.i.q_in;
        let footprint = vec![true; self.m];
        let capacity: f64 = self.i.cap.iter().sum();
        if q_in >= DATA_LAKE_MIN_BALANCE * capacity && self.on_map(&footprint) {
            let outflow = (q_in - capacity).max(0.0);
            let lake = self.make_lake(
                LakeKind::Data,
                self.e_min,
                q_in - outflow,
                outflow,
                &footprint,
            );
            Outcome::Spill {
                lake: Some((lake, footprint)),
            }
        } else {
            Outcome::Spill { lake: None }
        }
    }

    /// The data's own lake at `level` over its `flat` and the nodes below it: it spills what
    /// its surface does not evaporate once it reaches the spill.
    fn data_outcome(&self, level: f64, flat: &[bool]) -> Outcome {
        let (m, e, iced, q_in) = (self.m, &self.i.e, &self.i.iced, self.i.q_in);
        let sinks: Vec<bool> = (0..m).map(|k| flat[k] || f64::from(e[k]) < level).collect();
        let mut footprint: Vec<bool> = (0..m).map(|k| sinks[k] && !iced[k]).collect();
        let below = self.capacity(&footprint);
        let outflow = if level >= f64::from(self.spill) - DATA_LAKE_FLAT_TOL_M {
            (q_in - below).max(0.0)
        } else {
            0.0
        };
        if outflow > 0.0 {
            footprint[self.exit_k] |= !iced[self.exit_k];
            let lake = self.make_lake(LakeKind::Data, level, q_in - outflow, outflow, &footprint);
            Outcome::Spill {
                lake: Some((lake, footprint)),
            }
        } else {
            let lake = self.make_lake(LakeKind::Data, level, q_in, 0.0, &footprint);
            Outcome::Sink {
                lake: Some((lake, footprint)),
                sinks,
                evaporation_m3s: q_in,
            }
        }
    }

    /// The balance's lake. The anchor (a past era on today's terrain): a closed basin's lake
    /// takes today's real inflow, what its mapped lakes evaporate under today's climate, plus
    /// the era's change in inflow against today's. The coarse climate smears the mountains'
    /// rain into the rain-shadow basins, so the balance alone filled Konya, the Great Basin and
    /// the Gobi at 1 ka where today they hold little or no water.
    ///
    /// That added change can take a lake whose modelled inflow far exceeds its real one dry in
    /// an era a little drier than today (Van at 8.5 ka), so the lake keeps at least today's
    /// real inflow scaled by the era's ratio to today's.
    ///
    /// `anchor` is the highest surface on record of an anchored basin's lake, else none.
    fn balance_outcome(
        &self,
        anchor: Option<f64>,
        main_lake: Option<(f32, Vec<bool>, bool)>,
    ) -> Outcome {
        let i = self.i;
        let (e, cap, q_in) = (&i.e, &i.cap, i.q_in);
        let mut bal = balance(e, cap, self.spill, q_in);
        let mut q_lake = q_in;
        if anchor.is_some() && bal.kind != LakeKind::Open {
            let added = q_in - i.today_q_in + i.today_mapped_cap;
            let scaled = if i.today_q_in > 0.0 {
                i.today_mapped_cap * q_in / i.today_q_in
            } else {
                0.0
            };
            q_lake = added.max(scaled).max(0.0);
            bal = balance(e, cap, self.spill, q_lake);
        }
        let tol = OPEN_LAKE_MAP_TOL_M as f32;
        match (bal.kind, main_lake) {
            // Today's terrain and no mapped lake: the lattice dammed the valley. Breached:
            // the inflow passes through the spill.
            (LakeKind::Open, None) if self.data_lakes => Outcome::Spill { lake: None },
            // Above the mapped lake: it stands at the mapped surface over the mapped lake's
            // own nodes, and passes the rest of its inflow on (the real outlet is a gorge
            // below the lattice).
            (LakeKind::Open, Some((surface, own, _))) if self.spill > surface + tol => {
                self.through_at(surface, &own)
            }
            (LakeKind::Open, _) => self.open_outcome(&bal, q_lake),
            // Today's terrain, no mapped lake, and a reservoir yet to fill under at least
            // half the wet nodes: the lattice holds the water behind a dam the era lacks,
            // in a gorge it cannot see (Lake Powell 2,000 years ago; water-fit Task 8).
            // Breached, as an open basin with no mapped lake.
            (_, None) if self.data_lakes && self.behind_a_dam(bal.wet_through_m) => {
                Outcome::Spill { lake: None }
            }
            (_, None) => self.terminal_outcome(&bal, bal.level_m, q_lake, true),
            (_, Some((surface, own, _))) => {
                let level = anchor.map_or(bal.level_m, |high| {
                    let sounded = self.sounded_level(bal.level_m, q_lake, surface, &own);
                    sounded.min(high)
                });
                self.terminal_outcome(&bal, level, q_lake, false)
            }
        }
    }

    /// The level of an anchored closed basin's lake whose bed the lattice draws too high. The
    /// balance's level is the lattice's: under the Dead Sea its nodes stand at -340 m, not -430,
    /// so every past Dead Sea stood 70 m too deep and drowned the Jordan's plain. Where the
    /// level that wets today's mapped area stands more than [`OPEN_LAKE_MAP_TOL_M`] above the
    /// lake's mapped surface, that surface is today's level and the basin's spill stays where it
    /// is. A larger lake stands between the two by its evaporation `q_lake`: the area of a bowl
    /// grows evenly with its height. A smaller one stands as far below the surface as the
    /// balance took it.
    fn sounded_level(&self, level: f64, q_lake: f64, surface: f32, own: &[bool]) -> f64 {
        let i = self.i;
        let mapped: f64 = (0..self.m).filter(|&k| own[k]).map(|k| i.cap[k]).sum();
        let brimful: f64 = i.cap.iter().sum();
        let today = balance(&i.e, &i.cap, self.spill, mapped).level_m;
        let (surface, spill) = (f64::from(surface), f64::from(self.spill));
        if today <= surface + OPEN_LAKE_MAP_TOL_M || today >= spill || brimful <= mapped {
            level
        } else if q_lake <= mapped {
            surface + (level - today).min(0.0)
        } else {
            let share = ((q_lake - mapped) / (brimful - mapped)).min(1.0);
            surface + share * (spill - surface)
        }
    }

    /// Whether at least half the non-ice nodes wet through `level` lie on a reservoir yet to
    /// fill.
    fn behind_a_dam(&self, level: f32) -> bool {
        let (e, iced, dammed) = (&self.i.e, &self.i.iced, &self.i.dammed);
        let wet = (0..self.m).filter(|&k| e[k] <= level && !iced[k]);
        let (n, on) = wet.fold((0, 0), |(n, on), k| (n + 1, on + usize::from(dammed[k])));
        n > 0 && 2 * on >= n
    }

    /// An open basin's lake over its non-ice nodes, if deep enough. An anchored lake
    /// evaporates and passes on the water that reached it, no more: its level is the anchor's,
    /// its budget the era's.
    fn open_outcome(&self, bal: &Balance, q_lake: f64) -> Outcome {
        let q_in = self.i.q_in;
        let footprint: Vec<bool> = self.i.iced.iter().map(|&i| !i).collect();
        let deep = f64::from(self.spill) - self.e_min >= MIN_LAKE_DEPTH_M;
        let (evaporation, outflow) = if q_lake == q_in {
            (bal.evaporation_m3s, bal.outflow_m3s)
        } else {
            let outflow = bal.outflow_m3s.min(q_in);
            (q_in - outflow, outflow)
        };
        Outcome::Spill {
            lake: (deep && footprint.contains(&true)).then(|| {
                let lake = self.make_lake(
                    LakeKind::Open,
                    bal.level_m,
                    evaporation,
                    outflow,
                    &footprint,
                );
                (lake, footprint)
            }),
        }
    }

    /// A closed basin's terminal lake over the nodes wet through the balance. Today's terrain
    /// and no mapped lake (`unmapped`): a closed basin of a few nodes is a pit in the lattice,
    /// and ends at its lowest node, a dry sink, as at the present.
    fn terminal_outcome(
        &self,
        bal: &Balance,
        level_m: f64,
        q_lake: f64,
        unmapped: bool,
    ) -> Outcome {
        let (m, iced, q_in) = (self.m, &self.i.iced, self.i.q_in);
        let sinks: Vec<bool> = self.i.e.iter().map(|&x| x <= bal.wet_through_m).collect();
        let footprint: Vec<bool> = (0..m).map(|k| sinks[k] && !iced[k]).collect();
        let wet = footprint.iter().filter(|&&f| f).count();
        let pit = self.data_lakes && unmapped && wet < UNMAPPED_LAKE_MIN_NODES;
        let sinks = if pit {
            (0..m).map(|k| k == self.kmin).collect()
        } else {
            sinks
        };
        let playa = bal.level_m - self.e_min < MIN_LAKE_DEPTH_M && q_lake < RIVER_MIN_DISCHARGE_M3S;
        let lake = (!playa && !pit && footprint.contains(&true)).then(|| {
            let lake = self.make_lake(LakeKind::Terminal, level_m, q_in, 0.0, &footprint);
            (lake, footprint)
        });
        Outcome::Sink {
            lake,
            sinks,
            evaporation_m3s: q_in,
        }
    }

    /// Each node's BFS steps to the sources, unridged steps first; a node reached only over a
    /// ridge takes one.
    fn distances(&self, sources: &[bool], ridged: &impl Fn(usize, usize) -> bool) -> Vec<u32> {
        let m = self.m;
        let mut dist = vec![u32::MAX; m];
        let mut queue: VecDeque<usize> = (0..m).filter(|&k| sources[k]).collect();
        for &k in &queue {
            dist[k] = 0;
        }
        for allow_ridged in [false, true] {
            if allow_ridged {
                if !dist.contains(&u32::MAX) {
                    break;
                }
                let mut reached: Vec<usize> = (0..m).filter(|&k| dist[k] < u32::MAX).collect();
                reached.sort_by_key(|&k| (dist[k], k));
                queue = reached.into();
            }
            while let Some(k) = queue.pop_front() {
                for j in self.neighbours_in(k).into_iter().flatten() {
                    // `j` would drain to `k`.
                    if dist[j] == u32::MAX && (allow_ridged || !ridged(j, k)) {
                        dist[j] = dist[k] + 1;
                        queue.push_back(j);
                    }
                }
            }
        }
        dist
    }

    /// The lowest neighbour a step closer to the sources: unridged steps first; a node the BFS
    /// reached only by a ridged step takes one.
    fn closer(
        &self,
        k: usize,
        dist: &[u32],
        ridged: &impl Fn(usize, usize) -> bool,
    ) -> Option<(usize, usize)> {
        let e = &self.i.e;
        let mut best: Option<(usize, usize)> = None;
        for any in [false, true] {
            if best.is_some() {
                break;
            }
            for (slot, j) in self.neighbours_in(k).into_iter().enumerate() {
                let Some(j) = j else { continue };
                if dist[j] < dist[k]
                    && (any || !ridged(k, j))
                    && best.is_none_or(|(_, b)| e[j] < e[b])
                {
                    best = Some((slot, j));
                }
            }
        }
        best
    }

    /// Perched lakes (2026-12-05): in a past era on today's terrain, each other mapped lake of
    /// the basin, apart from its lake (`footprint`) and its sources, stands at its mapped
    /// surface over its own non-ice nodes. Its water gathers at its outlet, its node nearest
    /// the sources (ties: the highest id), which passes on what its surface does not evaporate.
    /// Each with its outlet and capacity, and each node's perched lake.
    #[expect(clippy::type_complexity, reason = "the perched lakes and their index")]
    fn perched(
        &self,
        sources: &[bool],
        footprint: Option<&[bool]>,
        dist: &[u32],
    ) -> (Vec<(Lake, Vec<bool>, usize, f64)>, Vec<Option<usize>>) {
        let (m, mapped, iced) = (self.m, &self.i.mapped, &self.i.iced);
        let mut perched: Vec<(Lake, Vec<bool>, usize, f64)> = Vec::new();
        let mut perched_of: Vec<Option<usize>> = vec![None; m];
        let taken = |k: usize| sources[k] || footprint.is_some_and(|f| f[k]);
        let mut ids: Vec<u16> = mapped.iter().flatten().map(|l| l.id).collect();
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            let of = |k: usize| mapped[k].filter(|l| l.id == id);
            let own: Vec<bool> = (0..m).map(|k| of(k).is_some() && !iced[k]).collect();
            let count = own.iter().filter(|&&o| o).count();
            if count < DATA_LAKE_MIN_NODES as usize || (0..m).any(|k| of(k).is_some() && taken(k)) {
                continue;
            }
            let surface = (0..m)
                .filter_map(of)
                .map(|l| l.surface_m)
                .fold(f32::NEG_INFINITY, f32::max);
            let capacity = self.capacity(&own);
            let o = nearest(m, &own, dist);
            for k in (0..m).filter(|&k| own[k]) {
                perched_of[k] = Some(perched.len());
            }
            let mut l = self.make_lake(LakeKind::Data, f64::from(surface), 0.0, 0.0, &own);
            l.exit = self.nodes[o];
            perched.push((l, own, o, capacity));
        }
        (perched, perched_of)
    }

    /// Each footprint node's distance from the shore: 1 where a neighbour is not lake, then BFS
    /// inward.
    fn shore_steps(&self, footprint: &[bool]) -> Vec<u16> {
        let mut steps = vec![0u16; self.m];
        let mut queue = VecDeque::new();
        for k in (0..self.m).filter(|&k| footprint[k]) {
            let shore = self.i.inside[k]
                .iter()
                .any(|&j| j == NOT_IN || (j < ABSENT && !footprint[j as usize]));
            if shore {
                steps[k] = 1;
                queue.push_back(k);
            }
        }
        while let Some(k) = queue.pop_front() {
            for j in self.neighbours_in(k).into_iter().flatten() {
                if footprint[j] && steps[j] == 0 {
                    steps[j] = steps[k].saturating_add(1);
                    queue.push_back(j);
                }
            }
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hydrology::climate::tests::shipped_table;
    use crate::hydrology::climate::{Climate, SECONDS_PER_YEAR};
    use crate::hydrology::{GridGraph, Routing, receiver_of};
    use proptest::prelude::*;
    use serde_json::Value;

    const GOLDEN: &str = include_str!("../../tests/fixtures/hydro_golden.json");

    fn route(g: &impl HydroGraph, elevation: Vec<f32>) -> Routed {
        let mut routing = Routing::new(elevation);
        while !routing.step(g, u32::MAX) {}
        routing.finish()
    }

    #[test]
    fn a_losing_reach_can_dry_out_and_conserves_its_runoff() {
        let grid = GridGraph {
            rows: 1,
            cols: 4,
            spacing_m: 1000.0,
        };
        for present in [false, true] {
            let mut routed = route(&grid, vec![3.0, 2.0, 1.0, -5.0]);
            let mut acc = Accumulation::new(4, 0);
            acc.set_present(present);
            while !acc
                .init_step(&grid, &routed, |v, _| if v == 0 { 50.0 } else { 0.0 }, 1)
                .0
            {}
            let loss = |v, _, _: &[f32], _: f32| match v {
                0 => 5.0,
                1 => 60.0,
                _ => 0.0,
            };
            while !acc
                .walk_step(
                    &grid,
                    &mut routed,
                    &|_| false,
                    |_, _, _| 0.0,
                    &loss,
                    present,
                    1,
                )
                .0
            {}
            assert_eq!(acc.q, [45.0, 0.0, 0.0, 0.0]);
            assert_eq!(acc.evaporated_m3s, 50.0);
        }
    }

    /// Runs the accumulation to the end with `own` runoff and `capacity` per node.
    fn accumulate(
        g: &impl HydroGraph,
        routed: &mut Routed,
        own: impl Fn(u32) -> f32,
        capacity: impl Fn(u32) -> f64,
        ice: impl Fn(u32) -> bool,
        data_lakes: bool,
        budget: u32,
    ) -> Accumulation {
        accumulate_with(g, routed, own, capacity, ice, data_lakes, budget, &[], &[]).0
    }

    /// [`accumulate`] with lake level table points `(node, level)`, placed only with data
    /// lakes, and mapped nodes `(node, surface)`. Also returns the placed `(basin, level)` pairs
    /// and the unplaced point indices.
    #[allow(clippy::too_many_arguments)]
    fn accumulate_with(
        g: &impl HydroGraph,
        routed: &mut Routed,
        own: impl Fn(u32) -> f32,
        capacity: impl Fn(u32) -> f64,
        ice: impl Fn(u32) -> bool,
        data_lakes: bool,
        budget: u32,
        points: &[(u32, f32)],
        mapped: &[(u32, f32)],
    ) -> (Accumulation, Vec<(u32, f32)>, Vec<usize>) {
        accumulate_full(
            g, routed, own, capacity, ice, data_lakes, false, budget, points, mapped,
        )
    }

    /// [`accumulate_with`] in present mode or not, as the pass runs it (no data flats at the
    /// present day; present mode implies data lakes).
    #[allow(clippy::too_many_arguments)]
    fn accumulate_full(
        g: &impl HydroGraph,
        routed: &mut Routed,
        own: impl Fn(u32) -> f32,
        capacity: impl Fn(u32) -> f64,
        ice: impl Fn(u32) -> bool,
        data_lakes: bool,
        present: bool,
        budget: u32,
        points: &[(u32, f32)],
        mapped: &[(u32, f32)],
    ) -> (Accumulation, Vec<(u32, f32)>, Vec<usize>) {
        accumulate_anchor(
            g, routed, own, capacity, ice, data_lakes, present, budget, points, mapped, None,
        )
    }

    /// Today's runoff and capacity per node, and the basins left unanchored.
    type Anchor<'a> = (&'a dyn Fn(u32) -> (f32, f64), &'a [u32]);

    /// [`accumulate_full`], anchored to today's map with `anchor` (a past era on today's
    /// terrain only, as the pass runs it).
    #[allow(clippy::too_many_arguments)]
    fn accumulate_anchor(
        g: &impl HydroGraph,
        routed: &mut Routed,
        own: impl Fn(u32) -> f32,
        capacity: impl Fn(u32) -> f64,
        ice: impl Fn(u32) -> bool,
        data_lakes: bool,
        present: bool,
        budget: u32,
        points: &[(u32, f32)],
        mapped: &[(u32, f32)],
        anchor: Option<Anchor>,
    ) -> (Accumulation, Vec<(u32, f32)>, Vec<usize>) {
        let data_lakes = data_lakes || present;
        let first_flat = if data_lakes && !present {
            let mut flats = Flats::new(g.len());
            while !flats.step(g, routed, &ice, budget).0 {}
            flats.register(g, routed)
        } else {
            routed.basins.len() as u32
        };
        let (placed, unplaced) = if data_lakes {
            place_levels(routed, first_flat, &ice, points)
        } else {
            (Vec::new(), Vec::new())
        };
        let mut acc = Accumulation::new(g.len(), first_flat);
        acc.set_levels(placed.clone());
        acc.set_present(present);
        // Set even without data lakes: the pass must then ignore them.
        acc.set_mapped(mapped_lakes(mapped));
        let today = anchor
            .filter(|_| data_lakes && !present)
            .map(|(today, unanchored)| {
                acc.set_anchored(unanchored.to_vec());
                acc.set_recorded_highs(HIGHS.with_borrow(Clone::clone));
                today
            });
        let today = |i: u32, _| today.map_or((0.0, 0.0), |t| t(i));
        while !acc
            .init_today_step(g, routed, |i, _| own(i), today, budget)
            .0
        {}
        while !acc
            .walk_step(
                g,
                routed,
                &ice,
                |i, _, _| capacity(i),
                &|_, _, _, _| 0.0,
                data_lakes,
                budget,
            )
            .0
        {}
        (acc, placed, unplaced)
    }

    thread_local! {
        /// The highs on record that [`accumulate_anchor`] sets.
        static HIGHS: std::cell::RefCell<Vec<(u32, f64)>> = const { std::cell::RefCell::new(Vec::new()) };
        /// Whether [`mapped_lakes`] marks its lakes as listed reservoirs.
        static RESERVOIRS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Mapped nodes `(node, surface)` as the pass holds them: one lake per distinct surface
    /// (ids in ascending surface order), sorted by node, the first entry for a node kept. Each
    /// is a listed reservoir while [`RESERVOIRS`] holds.
    fn mapped_lakes(mapped: &[(u32, f32)]) -> Vec<(u32, MappedLake)> {
        let mut surfaces: Vec<f32> = mapped.iter().map(|m| m.1).collect();
        surfaces.sort_by(f32::total_cmp);
        surfaces.dedup();
        let mut out: Vec<(u32, MappedLake)> = mapped
            .iter()
            .map(|&(v, s)| {
                let id = surfaces.iter().position(|&x| x == s).unwrap() as u16 + 1;
                (
                    v,
                    MappedLake {
                        id,
                        surface_m: s,
                        reservoir: RESERVOIRS.get(),
                    },
                )
            })
            .collect();
        out.sort_by_key(|&(n, _)| n);
        out.dedup_by_key(|m| m.0);
        out
    }

    /// A 60 × 60 grid: the sea along row 0, a rim around a bumpy bowl of 56 × 56 nodes that
    /// spills through a notch to the sea. The bowl is one basin of 3,136 nodes.
    fn big_bowl() -> (GridGraph, Vec<f32>) {
        let g = GridGraph {
            rows: 60,
            cols: 60,
            spacing_m: 1_000.0,
        };
        let elevation = (0..g.len())
            .map(|i| {
                let (r, c) = g.row_col(i);
                if r == 0 {
                    -10.0
                } else if r == 1 && c == 30 {
                    60.0
                } else if r == 1 || r == 59 || c == 0 || c == 59 {
                    100.0
                } else {
                    50.0 + ((r * 7 + c * 13) % 5) as f32
                }
            })
            .collect();
        (g, elevation)
    }

    /// Rivers and lakes Task 10, fix round 1: a basin larger than [`GATHER_AT_ONCE`] gathers
    /// its inputs over several walk steps, each within its budget, with the same result as at
    /// once. (Resolving a 13,459-node basin at once took 2.6 ms natively.)
    #[test]
    fn a_large_basin_is_gathered_within_each_walk_steps_budget() {
        let (g, elevation) = big_bowl();
        let at_once = {
            let mut r = route(&g, elevation.clone());
            let acc = accumulate(&g, &mut r, |_| 1.0, |_| 0.5, |_| false, false, u32::MAX);
            (acc.q, acc.area_km2, acc.lakes, acc.lake_nodes, r.receiver)
        };
        let mut r = route(&g, elevation);
        let largest = r.basins.iter().map(|b| b.nodes.len()).max().unwrap();
        assert!(
            largest > GATHER_AT_ONCE,
            "the fixture's largest basin: {largest}"
        );
        let mut acc = Accumulation::new(g.len(), r.basins.len() as u32);
        while !acc.init_step(&g, &r, |_, _| 1.0, u32::MAX).0 {}
        let budget = 64;
        let mut steps = 0;
        loop {
            let (done, used) = acc.walk_step(
                &g,
                &mut r,
                &|_| false,
                |_, _, _| 0.5,
                &|_, _, _, _| 0.0,
                false,
                budget,
            );
            assert!(
                used <= budget + GATHER_NODE_UNITS + 1,
                "a walk step used {used} units of {budget}"
            );
            steps += 1;
            if done {
                break;
            }
        }
        assert!(
            steps * budget as usize >= GATHER_NODE_UNITS as usize * largest,
            "{steps}"
        );
        assert_eq!(
            (acc.q, acc.area_km2, acc.lakes, acc.lake_nodes, r.receiver),
            at_once
        );
    }

    fn golden_grid(fx: &Value) -> (GridGraph, Vec<f32>) {
        let g = GridGraph {
            rows: fx["rows"].as_u64().unwrap() as u32,
            cols: fx["cols"].as_u64().unwrap() as u32,
            spacing_m: fx["spacing_m"].as_f64().unwrap(),
        };
        let elevation = fx["elevation_m"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|r| {
                r.as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap() as f32)
            })
            .collect();
        (g, elevation)
    }

    #[test]
    fn golden_lakes_match_the_fixture() {
        let fx: Value = serde_json::from_str(GOLDEN).unwrap();
        let (g, elevation) = golden_grid(&fx);
        let rim = g.node(1, 1);
        for (case, capacity, kind) in [
            ("A", 0.0, LakeKind::Open),
            ("B", 2.0, LakeKind::Open),
            ("C", 5.0, LakeKind::Terminal),
        ] {
            let c = &fx["q"][case];
            assert_eq!(
                c["capacity_m3s"].as_f64().unwrap_or(0.0),
                capacity,
                "{case}"
            );
            for budget in [1, 3, u32::MAX] {
                let mut r = route(&g, elevation.clone());
                let acc = accumulate(&g, &mut r, |_| 1.0, |_| capacity, |_| false, false, budget);
                let want: Vec<Option<f64>> = c["q"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .flat_map(|row| row.as_array().unwrap().iter().map(|v| v.as_f64()))
                    .collect();
                for i in 0..g.len() {
                    let got = (!r.ocean[i as usize]).then(|| f64::from(acc.q[i as usize]));
                    assert_eq!(got, want[i as usize], "{case}: q at {:?}", g.row_col(i));
                }
                assert_eq!(acc.lakes.len(), 1, "{case}");
                let lake = &acc.lakes[0];
                let l = &c["lake"];
                assert_eq!(lake.kind, kind, "{case}");
                assert_eq!(format!("{:?}", lake.kind), l["kind"].as_str().unwrap());
                let level = l["level_m"].as_f64().unwrap();
                assert!(
                    (f64::from(lake.level_m) - level).abs() < 1e-6,
                    "{case}: {lake:?}"
                );
                for (got, key) in [
                    (lake.inflow_m3s, "inflow_m3s"),
                    (lake.evaporation_m3s, "evaporation_m3s"),
                    (lake.outflow_m3s, "outflow_m3s"),
                ] {
                    assert_eq!(got, l[key].as_f64().unwrap(), "{case}: {key}");
                }
                assert_eq!(lake.spill_m, 3.0);
                assert_eq!(lake.exit, g.node(1, 2));
                assert_eq!(lake.area_km2, 4.0);
                // Every basin node is lake; the corners of the 2 x 2 lake are all on the shore.
                let nodes: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
                assert_eq!(nodes, r.basins[0].nodes);
                assert!(acc.lake_nodes.iter().all(|n| n.shore_steps == 1));
                if kind == LakeKind::Terminal {
                    // The rim gets nothing, and the lake's nodes keep their water.
                    assert_eq!(acc.q[rim as usize], 1.0);
                    for &v in &r.basins[0].nodes {
                        assert_eq!(receiver_of(&g, &r, v), None);
                    }
                }
            }
        }
        // The level the brief states for case C: 2 + 7/15 m.
        let lc = fx["q"]["C"]["lake"]["level_m"].as_f64().unwrap();
        assert!((lc - (2.0 + 7.0 / 15.0)).abs() < 1e-12);
    }

    /// Basin nodes as (elevation, capacity), a spill above them all, and an inflow.
    fn random_basin() -> impl Strategy<Value = (Vec<f32>, Vec<f64>, f32, f64)> {
        let node = (
            -50.0f32..400.0,
            0.0f32..3000.0,
            -25.0f32..32.0,
            50.0f64..2000.0,
        );
        (
            prop::collection::vec(node, 1..40),
            0.02f32..60.0,
            0.0f64..4.0,
            0.0f32..3000.0,
            -25.0f32..32.0,
        )
            .prop_map(|(nodes, headroom, catchment, p, t)| {
                let table = shipped_table();
                // Coarse elevations make groups of several nodes common.
                let e: Vec<f32> = nodes.iter().map(|n| (n.0 / 7.0).round() * 7.0).collect();
                let area: f64 = nodes.iter().map(|n| n.3 * 1e6).sum();
                let cap: Vec<f64> = nodes
                    .iter()
                    .map(|n| {
                        let c = Climate {
                            precip_mm: n.1,
                            temp_c: n.2,
                        };
                        f64::from(table.net_evaporation_mm(c)) * 1e-3 * n.3 * 1e6 / SECONDS_PER_YEAR
                    })
                    .collect();
                let top = e.iter().copied().fold(f32::MIN, f32::max);
                let runoff = table.runoff_mm(Climate {
                    precip_mm: p,
                    temp_c: t,
                });
                let q_in = f64::from(runoff) * 1e-3 * area * (1.0 + catchment) / SECONDS_PER_YEAR;
                (e, cap, top + headroom, q_in)
            })
    }

    /// `random_basin`'s headroom range, `0.02f32..60.0`, drew a value just below 0.02 from this
    /// seed, and proptest's own debug assertion panicked on it before clamping it (see the
    /// proptest entry in the workspace Cargo.toml). The draw now comes back clamped.
    #[test]
    fn a_draw_below_a_float_range_clamps_to_its_low_end() {
        use proptest::strategy::ValueTree;
        use proptest::test_runner::{RngAlgorithm, TestRng, TestRunner};
        let mut seed = [0u8; 32];
        seed[..8].copy_from_slice(&28_756_204u64.to_le_bytes());
        let rng = TestRng::from_seed(RngAlgorithm::ChaCha, &seed);
        let mut runner = TestRunner::new_with_rng(ProptestConfig::default(), rng);
        let headroom = (0.02f32..60.0).new_tree(&mut runner).unwrap().current();
        assert_eq!(headroom, 0.02);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(256)))]

        #[test]
        fn lakes_conserve_the_water_balance(
            (e, cap, spill, q_in) in random_basin(),
            more in 0.0f64..3.0,
        ) {
            let b = balance(&e, &cap, spill, q_in);
            let total = b.evaporation_m3s + b.outflow_m3s;
            prop_assert!((total - q_in).abs() <= 1e-6 * q_in.max(1e-9), "{:?} vs {}", b, q_in);
            prop_assert!(b.evaporation_m3s >= 0.0 && b.outflow_m3s >= 0.0);
            prop_assert_eq!(b.outflow_m3s > 0.0, b.kind == LakeKind::Open);
            if b.outflow_m3s > 0.0 {
                prop_assert_eq!(b.level_m, f64::from(spill));
            }
            if b.level_m < f64::from(spill) {
                prop_assert_eq!(b.outflow_m3s, 0.0);
            }
            let lowest = e.iter().copied().fold(f32::MAX, f32::min);
            prop_assert!(b.level_m >= f64::from(lowest) && b.level_m <= f64::from(spill));
            // The evaporating surface: a terminal lake's wet groups hold at least its inflow.
            if b.kind == LakeKind::Terminal {
                let wet: f64 = e.iter().zip(&cap).filter(|(x, _)| **x <= b.wet_through_m)
                    .map(|(_, c)| c).sum();
                let dry_below: f64 = e.iter().zip(&cap).filter(|(x, _)| **x < b.wet_through_m)
                    .map(|(_, c)| c).sum();
                let slack = 1e-12 * q_in.max(1.0);
                prop_assert!(wet >= q_in - slack && dry_below <= q_in + slack);
            }
            // More inflow never lowers the level.
            let b2 = balance(&e, &cap, spill, q_in * (1.0 + more) + more);
            prop_assert!(b2.level_m >= b.level_m, "{:?} then {:?}", b, b2);
        }

        #[test]
        fn water_is_conserved_through_the_basins(
            levels in prop::collection::vec(-3i32..12, 132),
            evap in prop::collection::vec(0.0f64..3.0, 132),
            ice in prop::collection::vec(0u8..10, 132),
            data_lakes in any::<bool>(),
            table in prop::collection::vec((0u32..132, -3i32..14), 0..4),
            mapped in prop::collection::vec((0u32..132, -3i32..14), 0..24),
            present in any::<bool>(),
            today in prop::collection::vec((0.0f32..4.0, 0.0f64..3.0), 132),
            anchor in any::<bool>(),
        ) {
            // An 11 x 12 grid at 10 km: flats, pits, ice and several outlets.
            let g = GridGraph { rows: 11, cols: 12, spacing_m: 10_000.0 };
            let elevation: Vec<f32> = levels.iter().map(|&l| l as f32 * 3.0).collect();
            let iced = |i: u32| ice[i as usize] == 0;
            let mut r = route(&g, elevation.clone());
            // Lake level table points, off the 3 m grid of elevations.
            let points: Vec<(u32, f32)> =
                table.iter().map(|&(n, l)| (n, l as f32 * 3.0 + 0.7)).collect();
            // Mapped lake surfaces, off the 3 m grid too.
            let mapped: Vec<(u32, f32)> =
                mapped.iter().map(|&(n, l)| (n, l as f32 * 3.0 + 0.4)).collect();
            // Anchored or not to a today with its own runoff and capacity (past eras only).
            let today = |i: u32| today[i as usize];
            let anchor = anchor.then_some((&today as &dyn Fn(u32) -> (f32, f64), &[][..]));
            let (acc, placed, _) = accumulate_anchor(&g, &mut r, |i| 1.0 + (i % 3) as f32,
                |i| evap[i as usize], iced, data_lakes, present, 5, &points, &mapped, anchor);
            let table_exits: Vec<u32> =
                placed.iter().map(|&(b, _)| r.basins[b as usize].exit).collect();
            let mut own = 0.0;
            let mut out = 0.0;
            let exit_in_lake = |l: &Lake| acc.lake_nodes.iter().any(|n| n.node == l.exit);
            for i in 0..g.len() {
                let iu = i as usize;
                if r.ocean[iu] {
                    continue;
                }
                own += 1.0 + f64::from(i % 3);
                let sink = r.basin_of[iu] != NO_BASIN && r.receiver[iu] == RECEIVER_NONE;
                // At the present day a lake's nodes gather at its exit, which passes only its
                // outflow (added below). In other eras, so does an exit inside its own lake: it
                // keeps the lake's inflow and passes the outflow on.
                let in_lake = if present {
                    acc.lake_nodes.iter().any(|n| n.node == i)
                } else {
                    acc.lakes.iter().any(|l| l.exit == i && exit_in_lake(l))
                };
                match receiver_of(&g, &r, i) {
                    _ if in_lake => {}
                    Some(j) if r.ocean[j as usize] => out += f64::from(acc.q[iu]),
                    None if !sink => out += f64::from(acc.q[iu]),
                    _ => {}
                }
                // Discharge never shrinks downstream, except out of a lake (its footprint or its
                // exit, which may be ice) or into a basin.
                let lake = |v: u32| {
                    acc.lake_nodes.iter().any(|n| n.node == v)
                        || acc.lakes.iter().any(|l| l.exit == v)
                };
                if let Some(j) = receiver_of(&g, &r, i).filter(|&j| !r.ocean[j as usize])
                    && !lake(i)
                    && !lake(j)
                    && r.basin_of[j as usize] == NO_BASIN
                {
                    prop_assert!(acc.q[j as usize] >= acc.q[iu], "{} -> {}", i, j);
                }
            }
            for l in acc.lakes.iter().filter(|l| present || exit_in_lake(l)) {
                let sink = r.basin_of[l.exit as usize] != NO_BASIN
                    && r.receiver[l.exit as usize] == RECEIVER_NONE;
                match receiver_of(&g, &r, l.exit) {
                    Some(j) if r.ocean[j as usize] => out += l.outflow_m3s,
                    None if !sink => out += l.outflow_m3s,
                    _ => {}
                }
            }
            let balance = out + acc.evaporated_m3s;
            prop_assert!((balance - own).abs() <= 1e-4 * own, "{} out + {} evaporated vs {}",
                out, acc.evaporated_m3s, own);
            for (k, lake) in acc.lakes.iter().enumerate() {
                let sum = lake.evaporation_m3s + lake.outflow_m3s;
                prop_assert!((sum - lake.inflow_m3s).abs() <= 1e-9 * lake.inflow_m3s.max(1.0));
                // A table lake keeps the table's level, which may stand above the spill. At the
                // present day the walk's lakes, the table's, come first, and one that bed
                // fragments joined has its exit at their outlet (Task 11f).
                let table = table_exits.contains(&lake.exit) || (present && k < placed.len());
                // So does a perched lake, at its mapped surface (module docs, Perched lakes).
                let perched = !present
                    && lake.kind == LakeKind::Data
                    && mapped.iter().any(|&(_, s)| s == lake.level_m);
                if !table && !perched {
                    prop_assert!(lake.level_m <= lake.spill_m);
                }
            }
            // Every node outside a lake drains to a neighbour.
            for i in 0..g.len() {
                let lake = acc.lake_nodes.iter().any(|n| n.node == i);
                if let Some(j) = receiver_of(&g, &r, i).filter(|_| !lake) {
                    prop_assert!(g.neighbours(i).contains(&Some(j)), "{} -> {}", i, j);
                }
            }
            // Footprints hold no ice, and their nodes are sorted.
            prop_assert!(acc.lake_nodes.iter().all(|n| !iced(n.node)));
            prop_assert!(acc.lake_nodes.windows(2).all(|w| w[0].node < w[1].node));
        }
    }

    /// A 9 x 14 grid at 10 km: ocean in column 0, a ramp rising east, a channel along row 4 to
    /// a shelf at exactly 50 m in rows 2..=6, columns 6..=9 (20 nodes; 19 without (2, 9)).
    fn shelf(nodes: u32) -> (GridGraph, Vec<f32>, Vec<u32>) {
        let g = GridGraph {
            rows: 9,
            cols: 14,
            spacing_m: 10_000.0,
        };
        let mut flat = Vec::new();
        let elevation = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (4, c @ 1..=5) => 8.0 * c as f32,
                (2, 9) if nodes == 19 => 93.0,
                (2..=6, 6..=9) => {
                    flat.push(i);
                    50.0
                }
                (_, c) => 10.0 * c as f32 + 3.0,
            })
            .collect();
        (g, elevation, flat)
    }

    #[test]
    fn a_flat_needs_twenty_nodes() {
        for (nodes, data_lakes, lake) in [(20, true, true), (19, true, false), (20, false, false)] {
            let (g, elevation, flat) = shelf(nodes);
            assert_eq!(flat.len() as u32, nodes);
            let mut r = route(&g, elevation);
            // The hazard: the shelf is no depression; it drains through the channel.
            assert!(r.basins.is_empty());
            // A lake on today's map.
            let mapped: Vec<(u32, f32)> = flat.iter().map(|&v| (v, 50.0)).collect();
            let (acc, _, _) = accumulate_with(
                &g,
                &mut r,
                |_| 1.0,
                |_| 0.1,
                |_| false,
                data_lakes,
                4,
                &[],
                &mapped,
            );
            let lakes = &acc.lakes;
            assert_eq!(
                lakes.len(),
                usize::from(lake),
                "{nodes} {data_lakes}: {lakes:?}"
            );
            if !lake {
                assert!(acc.lake_nodes.is_empty());
                continue;
            }
            let l = &lakes[0];
            assert_eq!((l.kind, l.level_m, l.spill_m), (LakeKind::Data, 50.0, 50.0));
            assert_eq!(l.exit, g.node(4, 6));
            assert_eq!(l.area_km2, 2000.0);
            assert!((l.evaporation_m3s - 2.0).abs() < 1e-9, "{l:?}");
            assert_eq!(l.outflow_m3s, l.inflow_m3s - l.evaporation_m3s);
            assert!(l.inflow_m3s > 20.0, "{l:?}");
            let nodes: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
            assert_eq!(nodes, flat);
            // The outflow leaves by the exit's receiver, the channel's head.
            let head = g.node(4, 5);
            assert_eq!(receiver_of(&g, &r, l.exit), Some(head));
            assert_eq!(acc.q[head as usize], 1.0 + l.outflow_m3s as f32);
            // Every shelf node drains inside the shelf, to the exit in the end.
            for &v in &flat {
                let mut at = v;
                while at != l.exit {
                    at = receiver_of(&g, &r, at).unwrap();
                    assert!(flat.contains(&at), "{v} leaves the shelf at {at}");
                }
            }
        }
    }

    /// A 9 x 11 grid at 10 km: ocean in column 0, 90 m walls with a 50 m gap at (4, 1), and a
    /// cone-shaped basin bed falling to 5 m at (4, 6).
    fn deep_bowl() -> (GridGraph, Vec<f32>) {
        let g = GridGraph {
            rows: 9,
            cols: 11,
            spacing_m: 10_000.0,
        };
        let elevation = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (4, 1) => 50.0,
                (r @ 1..=7, c @ 2..=9) => {
                    let (dr, dc) = (r as f32 - 4.0, c as f32 - 6.0);
                    5.0 + 4.0 * (dr * dr + dc * dc).sqrt()
                }
                _ => 90.0,
            })
            .collect();
        (g, elevation)
    }

    #[test]
    fn a_table_lake_drains_by_its_surplus() {
        let (g, elevation) = deep_bowl();
        let centre = g.node(4, 6);
        let (rim, sea) = (g.node(4, 1), g.node(4, 0));
        let run_mapped = |capacity: f64, points: &[(u32, f32)], mapped: &[(u32, f32)]| {
            let mut r = route(&g, elevation.clone());
            let (acc, _, unplaced) = accumulate_with(
                &g,
                &mut r,
                |_| 5.0,
                |_| capacity,
                |_| false,
                true,
                7,
                points,
                mapped,
            );
            (r, acc, unplaced)
        };
        let run = |capacity: f64, points: &[(u32, f32)]| run_mapped(capacity, points, &[]);
        // Humid: the balance alone fills the bowl to its 50 m spill (a lake the map holds at
        // that level; table lakes need no map).
        let (r, balance, _) = run_mapped(0.1, &[], &[(centre, 50.0)]);
        assert_eq!(r.basins.len(), 1);
        assert_eq!(r.basins[0].spill_m, 50.0);
        let open = &balance.lakes[0];
        assert_eq!((open.kind, open.level_m), (LakeKind::Open, 50.0));
        // The hazard: the table's level sits 1 m under the data's spill.
        for level in [49.0, 15.0, 52.0] {
            let (r, acc, unplaced) = run(0.1, &[(centre, level)]);
            assert!(unplaced.is_empty());
            let lake = &acc.lakes[0];
            // Open by its surplus, at the table's level, even above the spill.
            assert_eq!(
                (lake.kind, lake.level_m),
                (LakeKind::Open, level),
                "{lake:?}"
            );
            // Evaporation over the nodes below the level (the exit is the outlet, not surface).
            let wet = r.basins[0]
                .nodes
                .iter()
                .filter(|&&v| elevation[v as usize] < level)
                .count();
            let capacity = 0.1 * wet as f64;
            assert!((lake.evaporation_m3s - capacity).abs() < 1e-9, "{lake:?}");
            assert_eq!(lake.outflow_m3s, lake.inflow_m3s - lake.evaporation_m3s);
            // The outflow leaves over the rim and reaches the sea.
            assert_eq!(receiver_of(&g, &r, lake.exit), Some(rim));
            assert_eq!(receiver_of(&g, &r, rim), Some(sea));
            assert_eq!(acc.q[rim as usize], 5.0 + lake.outflow_m3s as f32);
            let below: Vec<u32> = r.basins[0]
                .nodes
                .iter()
                .copied()
                .filter(|&v| elevation[v as usize] < level || v == lake.exit)
                .collect();
            let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
            assert_eq!(footprint, below, "{level}");
        }
        // Arid (a Caspian): terminal at the table's level under the spill.
        let (_, acc, _) = run(1e3, &[(centre, 15.0)]);
        let lake = &acc.lakes[0];
        assert_eq!((lake.kind, lake.level_m), (LakeKind::Terminal, 15.0));
        assert_eq!(lake.outflow_m3s, 0.0);
        assert_eq!(lake.evaporation_m3s, lake.inflow_m3s);
        assert_eq!(acc.q[rim as usize], 5.0);
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        assert!(footprint.iter().all(|&v| elevation[v as usize] < 15.0));
    }

    /// Task 11d fix round 2 (ruling A): an endorheic table lake (the Caspian, its level 69 m
    /// under its Manych spill) is terminal whatever its balance, and its nodes below its level
    /// seed routing like the sea at that level, so the land around it drains to it by descent
    /// instead of filling to the spill. An unflagged lake at its level is unchanged.
    #[test]
    fn an_endorheic_table_lake_is_terminal_and_its_land_drains_by_descent() {
        let (g, elevation) = deep_bowl();
        let centre = g.node(4, 6);
        let rim = g.node(4, 1);
        // 17 m: above the lake's 15 m, under the bowl's 50 m spill.
        let slope = g.node(4, 3);
        let run = |endorheic: bool| {
            let mut routing = Routing::new(elevation.clone());
            if endorheic {
                routing = routing.with_sinks(vec![(centre, 15.0)]);
            }
            while !routing.step(&g, 7) {}
            let mut r = routing.finish();
            let first_flat = r.basins.len() as u32;
            let (placed, unplaced) = place_levels(&r, first_flat, &|_| false, &[(centre, 15.0)]);
            assert!(unplaced.is_empty(), "{endorheic}");
            let mut acc = Accumulation::new(g.len(), first_flat);
            acc.set_levels(placed.clone());
            if endorheic {
                acc.set_endorheic(placed.iter().map(|p| p.0).collect());
            }
            acc.set_mapped(Vec::new());
            while !acc.init_step(&g, &r, |_, _| 5.0, 7).0 {}
            while !acc
                .walk_step(
                    &g,
                    &mut r,
                    &|_| false,
                    |_, _, _| 0.1,
                    &|_, _, _, _| 0.0,
                    true,
                    7,
                )
                .0
            {}
            (r, acc)
        };
        // Unflagged: humid, so open over the rim, and the slope lies in the filled basin.
        let (r, acc) = run(false);
        let open = &acc.lakes[0];
        assert_eq!((open.kind, open.level_m), (LakeKind::Open, 15.0));
        assert!(open.outflow_m3s > 0.0 && acc.q[rim as usize] > 5.0);
        assert_eq!(open.surplus_m3s, 0.0);
        assert_ne!(r.basin_of[slope as usize], NO_BASIN);
        // Flagged: terminal at its level, the surplus reported, nothing over the rim.
        let (r, acc) = run(true);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!((lake.kind, lake.level_m), (LakeKind::Terminal, 15.0));
        assert_eq!(
            (lake.outflow_m3s, lake.evaporation_m3s),
            (0.0, lake.inflow_m3s)
        );
        let wet = (0..g.len())
            .filter(|&v| (0.0..15.0).contains(&elevation[v as usize]))
            .count();
        assert!(
            (lake.surplus_m3s - (lake.inflow_m3s - 0.1 * wet as f64)).abs() < 1e-9,
            "{lake:?}"
        );
        assert!(
            lake.surplus_m3s > 1.0,
            "the hazard: an open balance: {lake:?}"
        );
        assert_eq!(acc.q[rim as usize], 5.0);
        // The slope is in no basin: it drains to a lower neighbour, by descent.
        assert_eq!(r.basin_of[slope as usize], NO_BASIN);
        let down = receiver_of(&g, &r, slope).expect("the slope drains");
        assert!(elevation[down as usize] < elevation[slope as usize]);
        // Every node of the bowl reaches the lake.
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        assert!(footprint.contains(&centre));
        // At least the bowl's 7 x 8 nodes inside its rim.
        assert!(lake.inflow_m3s >= 5.0 * 56.0 - 1e-6, "{lake:?}");
    }

    #[test]
    fn conflicting_table_points_are_unplaced() {
        let (g, elevation) = deep_bowl();
        let (centre, near) = (g.node(4, 6), g.node(3, 6));
        let wall = g.node(0, 5);
        let mut r = route(&g, elevation);
        let points = [
            (centre, 15.0),
            // The same water body at the same level (Michigan and Huron): silent.
            (near, 15.3),
            // Another level for the same basin.
            (near, 30.0),
            // Below the whole bed (the bed's lowest node is 5 m).
            (centre, 2.0),
            (wall, 12.0),
        ];
        let (placed, unplaced) = place_levels(&r, r.basins.len() as u32, &|_| false, &points);
        assert_eq!(placed, vec![(0, 15.0)]);
        assert_eq!(unplaced, vec![2, 3, 4]);
        // A level whose basin's nodes below it are all ice is unplaced too.
        let iced = |v: u32| elevation_below(&g, v);
        let (placed, unplaced) = place_levels(&r, r.basins.len() as u32, &iced, &[(centre, 9.0)]);
        assert!(placed.is_empty());
        assert_eq!(unplaced, vec![0]);
        let _ = &mut r;
    }

    /// Ice on the deep bowl's nodes below 9 m.
    fn elevation_below(g: &GridGraph, v: u32) -> bool {
        let (_, elevation) = deep_bowl();
        let _ = g;
        elevation[v as usize] < 9.0
    }

    /// A 9 x 17 grid at 10 km, ocean all round, a 70 m plateau, and a shelf at exactly 50 m
    /// in rows 2..=6, columns 3..=13 (55 nodes) with two outlets at opposite corners: 40 m
    /// nodes at (1, 2) and (7, 14), each beside one shelf corner and the sea.
    fn two_outlet_shelf() -> (GridGraph, Vec<f32>, Vec<u32>) {
        let g = GridGraph {
            rows: 9,
            cols: 17,
            spacing_m: 10_000.0,
        };
        let mut flat = Vec::new();
        let elevation = (0..g.len())
            .map(|i| match g.row_col(i) {
                (0 | 8, _) | (_, 0 | 16) => -10.0,
                (1, 2) | (7, 14) => 40.0,
                (2..=6, 3..=13) => {
                    flat.push(i);
                    50.0
                }
                _ => 70.0,
            })
            .collect();
        (g, elevation, flat)
    }

    #[test]
    fn a_flat_drains_by_its_own_outlets() {
        let (g, elevation, flat) = two_outlet_shelf();
        let (west, east) = (g.node(1, 2), g.node(7, 14));
        for (capacity, lakes) in [(10.0, 0), (0.01, 2)] {
            let mut r = route(&g, elevation.clone());
            assert!(r.basins.is_empty());
            let mapped: Vec<(u32, f32)> = flat.iter().map(|&v| (v, 50.0)).collect();
            let (acc, _, _) = accumulate_with(
                &g,
                &mut r,
                |_| 1.0,
                |_| capacity,
                |_| false,
                true,
                3,
                &[],
                &mapped,
            );
            assert_eq!(acc.lakes.len(), lakes, "{:?}", acc.lakes);
            // The 70 m plateau is a flat too, but with a long downhill edge: never a lake.
            assert!(acc.lake_nodes.iter().all(|n| flat.contains(&n.node)));
            // Each half of the shelf leaves by its own outlet, and nothing jumps.
            let (qw, qe) = (
                f64::from(acc.q[west as usize]),
                f64::from(acc.q[east as usize]),
            );
            for i in 0..g.len() {
                let lake = acc.lake_nodes.iter().any(|n| n.node == i);
                if let Some(j) = receiver_of(&g, &r, i).filter(|_| !lake) {
                    assert!(g.neighbours(i).contains(&Some(j)), "{i} -> {j}");
                }
            }
            if lakes == 0 {
                // The hazard: both outlets carry a river's worth of the shelf's water.
                assert!(qw > 20.0 && qe > 20.0, "{qw} {qe}");
                let shelf_own = flat.len() as f64;
                let plateau_in: f64 = (qw - 1.0) + (qe - 1.0);
                assert!(plateau_in >= shelf_own, "{qw} + {qe} vs {shelf_own}");
            } else {
                let exits: Vec<u32> = acc.lakes.iter().map(|l| l.exit).collect();
                assert!(exits.contains(&g.node(2, 3)) && exits.contains(&g.node(6, 13)));
                assert!(
                    acc.lakes
                        .iter()
                        .all(|l| l.level_m == 50.0 && l.outflow_m3s > 0.0)
                );
            }
        }
    }

    #[test]
    fn a_dry_basin_routes_to_its_lake_by_bfs() {
        // A 1 km grid: ocean on the west column; a basin spilling at 50 m with a deep pit at
        // (3, 7) and a long dry shelf. With a small inflow and a large capacity the lake is
        // the pit; every other basin node routes toward it, one BFS step at a time.
        let g = GridGraph {
            rows: 7,
            cols: 11,
            spacing_m: 1_000.0,
        };
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (3, 7) => 2.0,
                (3, 1) => 50.0,
                (r, c) if (1..=5).contains(&r) && (2..=9).contains(&c) => {
                    10.0 + c as f32 + r as f32 * 0.5
                }
                _ => 90.0,
            })
            .collect();
        let mut r = route(&g, elevation.clone());
        assert_eq!(r.basins.len(), 1);
        let pit = g.node(3, 7);
        let acc = accumulate(&g, &mut r, |_| 30.0, |_| 1e6, |_| false, false, u32::MAX);
        assert_eq!(acc.lakes.len(), 1);
        let lake = &acc.lakes[0];
        assert_eq!(lake.kind, LakeKind::Terminal);
        assert_eq!(
            acc.lake_nodes.iter().map(|n| n.node).collect::<Vec<_>>(),
            vec![pit]
        );
        let basin = &r.basins[0];
        // The hazard: routing's tree drains the shelf to the exit, not the pit.
        assert_ne!(basin.exit, pit);
        for &v in &basin.nodes {
            let mut at = v;
            let mut steps = 0;
            while let Some(next) = receiver_of(&g, &r, at) {
                assert!(r.basin_of[next as usize] == 0, "{v} leaves the basin");
                at = next;
                steps += 1;
                assert!(steps < 50);
            }
            assert_eq!(at, pit, "{:?} ends at {:?}", g.row_col(v), g.row_col(at));
        }
        // Each dry node drains to its lowest neighbour one BFS step closer to the pit.
        let mut dist = std::collections::HashMap::from([(pit, 0u32)]);
        let mut queue = VecDeque::from([pit]);
        while let Some(v) = queue.pop_front() {
            for j in g.neighbours(v).into_iter().flatten() {
                if basin.nodes.contains(&j) && !dist.contains_key(&j) {
                    dist.insert(j, dist[&v] + 1);
                    queue.push_back(j);
                }
            }
        }
        let mut choices = 0;
        for &v in basin.nodes.iter().filter(|&&v| v != pit) {
            let closer: Vec<u32> = g
                .neighbours(v)
                .into_iter()
                .flatten()
                .filter(|j| dist.get(j).is_some_and(|&d| d < dist[&v]))
                .collect();
            let lowest = closer
                .iter()
                .copied()
                .min_by(|a, b| elevation[*a as usize].total_cmp(&elevation[*b as usize]))
                .unwrap();
            assert_eq!(receiver_of(&g, &r, v), Some(lowest), "{:?}", g.row_col(v));
            choices += u32::from(closer.len() > 1);
        }
        assert!(
            choices > 5,
            "the hazard: dry nodes choose among {choices} closer neighbours"
        );
        // The pit gathers the whole basin's water: its inflow is the lake's.
        assert_eq!(f64::from(acc.q[pit as usize]), lake.inflow_m3s);
    }

    /// Task 11g: a basin's rewrite takes no ridged step ([`Routed::blocked`]) where it has
    /// another way. On [`a_dry_basin_routes_to_its_lake_by_bfs`]'s basin, a dry node whose lowest
    /// closer neighbour lies across a ridged step takes its next lowest, and one whose every
    /// closer neighbour does goes round; every node still reaches the pit.
    #[test]
    fn a_basins_rewrite_takes_no_ridged_step() {
        let g = GridGraph {
            rows: 7,
            cols: 11,
            spacing_m: 1_000.0,
        };
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (3, 7) => 2.0,
                (3, 1) => 50.0,
                (r, c) if (1..=5).contains(&r) && (2..=9).contains(&c) => {
                    10.0 + c as f32 + r as f32 * 0.5
                }
                _ => 90.0,
            })
            .collect();
        let pit = g.node(3, 7);
        let mut plain = route(&g, elevation.clone());
        accumulate(
            &g,
            &mut plain,
            |_| 30.0,
            |_| 1e6,
            |_| false,
            false,
            u32::MAX,
        );
        let nodes = plain.basins[0].nodes.clone();
        let mut dist = std::collections::HashMap::from([(pit, 0u32)]);
        let mut queue = VecDeque::from([pit]);
        while let Some(v) = queue.pop_front() {
            for j in g.neighbours(v).into_iter().flatten() {
                if nodes.contains(&j) && !dist.contains_key(&j) {
                    dist.insert(j, dist[&v] + 1);
                    queue.push_back(j);
                }
            }
        }
        let closer = |v: u32| -> Vec<u32> {
            let mut c: Vec<u32> = g
                .neighbours(v)
                .into_iter()
                .flatten()
                .filter(|j| dist.get(j).is_some_and(|&d| d < dist[&v]))
                .collect();
            c.sort_by(|a, b| elevation[*a as usize].total_cmp(&elevation[*b as usize]));
            c
        };
        // A node with a choice, its lowest closer neighbour across a ridge; and a node whose
        // every closer neighbour is.
        let v = g.node(2, 4);
        let w = g.node(4, 5);
        let (cv, cw) = (closer(v), closer(w));
        assert!(cv.len() > 1 && !cw.is_empty(), "{cv:?} {cw:?}");
        assert_eq!(receiver_of(&g, &plain, v), Some(cv[0]));
        assert!(cw.contains(&receiver_of(&g, &plain, w).unwrap()));
        let mut blocked: Vec<(u32, u32)> = std::iter::once((v, cv[0]))
            .chain(cw.iter().map(|&j| (w, j)))
            .collect();
        blocked.sort_unstable();
        let mut r = route(&g, elevation);
        r.blocked = blocked.clone();
        let acc = accumulate(&g, &mut r, |_| 30.0, |_| 1e6, |_| false, false, u32::MAX);
        assert_eq!(acc.lakes.len(), 1);
        assert_eq!(receiver_of(&g, &r, v), Some(cv[1]));
        let to_w = receiver_of(&g, &r, w).unwrap();
        assert!(!cw.contains(&to_w), "{to_w}");
        for &u in &nodes {
            let mut at = u;
            let mut steps = 0;
            while let Some(next) = receiver_of(&g, &r, at) {
                assert!(
                    blocked.binary_search(&(at, next)).is_err(),
                    "{at} -> {next}"
                );
                at = next;
                steps += 1;
                assert!(steps < 50);
            }
            assert_eq!(at, pit, "{:?}", g.row_col(u));
        }
    }

    /// Task 11g fix round 1: a pocket of basin nodes walled off by ridged steps (every step from
    /// it to the rest of the basin is ridged) is still routed, across a ridged step where it must
    /// (the rewrite's fallback search), and reaches the pit. Without the fallback the pocket's
    /// middle node has no neighbour a step closer, and the rewrite panics.
    #[test]
    fn a_basin_pocket_walled_off_by_ridged_steps_still_drains() {
        let g = GridGraph {
            rows: 7,
            cols: 11,
            spacing_m: 1_000.0,
        };
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (3, 7) => 2.0,
                (3, 1) => 50.0,
                (r, c) if (1..=5).contains(&r) && (2..=9).contains(&c) => {
                    10.0 + c as f32 + r as f32 * 0.5
                }
                _ => 90.0,
            })
            .collect();
        let pit = g.node(3, 7);
        let mut r = route(&g, elevation);
        let nodes = r.basins[0].nodes.clone();
        // The pocket: rows 2-4, columns 3-5 around (3, 4).
        let pocket: Vec<u32> = (2..=4)
            .flat_map(|row| (3..=5).map(move |col| g.node(row, col)))
            .collect();
        assert!(pocket.iter().all(|v| nodes.contains(v)));
        let mut blocked: Vec<(u32, u32)> = pocket
            .iter()
            .flat_map(|&u| {
                g.neighbours(u)
                    .into_iter()
                    .flatten()
                    .filter(|j| nodes.contains(j) && !pocket.contains(j))
                    .map(move |j| (u, j))
            })
            .collect();
        blocked.sort_unstable();
        r.blocked = blocked.clone();
        accumulate(&g, &mut r, |_| 30.0, |_| 1e6, |_| false, false, u32::MAX);
        // The middle drains within the pocket; some node leaves it across a ridged step.
        let middle = g.node(3, 4);
        assert!(pocket.contains(&receiver_of(&g, &r, middle).unwrap()));
        let crossings = pocket
            .iter()
            .filter(|&&u| {
                blocked
                    .binary_search(&(u, receiver_of(&g, &r, u).unwrap()))
                    .is_ok()
            })
            .count();
        assert!(crossings > 0);
        for &u in &pocket {
            let mut at = u;
            let mut steps = 0;
            while let Some(next) = receiver_of(&g, &r, at) {
                at = next;
                steps += 1;
                assert!(steps < 50);
            }
            assert_eq!(at, pit, "{:?}", g.row_col(u));
        }
    }

    // ---- Lakes checked against today's map (Task 8b). ----

    /// The dam's column in [`dammed_valley`].
    const DAM: u32 = 8;

    /// A 7 x 34 grid at 10 km: ocean in column 0; a one-node-wide valley floor along row 3
    /// rising 10 m per column, its walls sloping down to it from both sides; and at column
    /// [`DAM`] a one-node rim 200 m above the floor. Upstream of the rim the floor is a
    /// depression of 19 nodes, columns `DAM + 1 ..= DAM + 19`, spilling at `10 DAM + 200` m.
    fn dammed_valley() -> (GridGraph, Vec<f32>) {
        let g = GridGraph {
            rows: 7,
            cols: 34,
            spacing_m: 10_000.0,
        };
        let elevation = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (3, DAM) => 10.0 * DAM as f32 + 200.0,
                (3, c) => 10.0 * c as f32,
                (r, c) => 10.0 * c as f32 + 300.0 + 200.0 * (r as f32 - 3.0).abs(),
            })
            .collect();
        (g, elevation)
    }

    const VALLEY_SPILL: f32 = 10.0 * DAM as f32 + 200.0;

    /// The valley's floor nodes below `level` m in the basin.
    fn floor_below(g: &GridGraph, level: f32) -> Vec<u32> {
        (DAM + 1..=DAM + 19)
            .map(|c| g.node(3, c))
            .filter(|&v| 10.0 * (g.row_col(v).1 as f32) < level)
            .collect()
    }

    /// The valley's pass with capacity `capacity` per node, data lakes on or off, and `mapped`
    /// nodes. Own runoff is 1 m3/s per node.
    fn valley(capacity: f64, data_lakes: bool, mapped: &[(u32, f32)]) -> (Routed, Accumulation) {
        let (g, elevation) = dammed_valley();
        let mut r = route(&g, elevation);
        assert_eq!(r.basins.len(), 1);
        assert_eq!(r.basins[0].spill_m, VALLEY_SPILL);
        assert_eq!(r.basins[0].nodes, floor_below(&g, f32::INFINITY));
        let (acc, _, _) = accumulate_with(
            &g,
            &mut r,
            |_| 1.0,
            |_| capacity,
            |_| false,
            data_lakes,
            4,
            &[],
            mapped,
        );
        (r, acc)
    }

    #[test]
    fn a_dammed_humid_valley_is_cut_through() {
        let (g, _) = dammed_valley();
        let rim = g.node(3, DAM);
        // The hazard: by the balance alone (a reference era) the valley fills to the rim.
        let (_, filled) = valley(0.01, false, &[]);
        let lake = &filled.lakes[0];
        assert_eq!((lake.kind, lake.level_m), (LakeKind::Open, VALLEY_SPILL));
        assert!(lake.inflow_m3s > 100.0, "{lake:?}");

        // Today's terrain, and no lake on the map: no lake.
        let (r, acc) = valley(0.01, true, &[]);
        assert!(acc.lakes.is_empty(), "{:?}", acc.lakes);
        assert!(acc.lake_nodes.is_empty());
        // A river chain along the floor from the valley head through the spill to the sea.
        let mut at = g.node(3, g.cols - 1);
        let mut chain = vec![at];
        while let Some(j) = receiver_of(&g, &r, at) {
            assert!(g.neighbours(at).contains(&Some(j)), "{at} -> {j} jumps");
            at = j;
            chain.push(j);
        }
        let floor: Vec<u32> = (0..g.cols).rev().map(|c| g.node(3, c)).collect();
        assert_eq!(chain, floor);
        for w in chain.windows(2).filter(|w| !r.ocean[w[1] as usize]) {
            assert!(acc.q[w[1] as usize] > acc.q[w[0] as usize], "{w:?}");
        }
        assert!(f64::from(acc.q[g.node(3, DAM + 1) as usize]) >= RIVER_MIN_DISCHARGE_M3S);
        // Below the rim: the whole inflow, nothing evaporated.
        let want = 1.0 + lake.inflow_m3s;
        let got = f64::from(acc.q[rim as usize]);
        assert!((got - want).abs() <= 1e-4 * want, "{got} vs {want}");
        assert_eq!(acc.evaporated_m3s, 0.0);
    }

    #[test]
    fn an_open_lake_above_its_mapped_surface_drops_to_it() {
        let (g, _) = dammed_valley();
        let rim = g.node(3, DAM);
        // The map's lake covers the floor up to 30 m under the spill; its surface 50 m under.
        let surface = VALLEY_SPILL - 50.0;
        let mapped: Vec<(u32, f32)> = floor_below(&g, VALLEY_SPILL - 30.0)
            .into_iter()
            .map(|v| (v, surface))
            .collect();
        let (_, open) = valley(0.01, false, &[]);
        let q_in = open.lakes[0].inflow_m3s;
        let (r, acc) = valley(0.01, true, &mapped);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!(lake.kind, LakeKind::Data);
        assert!((lake.level_m - surface).abs() <= 0.01, "{lake:?}");
        assert_eq!(lake.spill_m, VALLEY_SPILL);
        // The footprint: the mapped lake's own nodes (round 2), not every basin node below the
        // surface; some stand above it.
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        let own: Vec<u32> = mapped.iter().map(|m| m.0).collect();
        assert_eq!(footprint, own);
        assert!(floor_below(&g, surface).len() < own.len());
        // It passes its inflow less what the footprint evaporates over the rim.
        assert_eq!(lake.inflow_m3s, q_in);
        assert!((lake.evaporation_m3s - 0.01 * own.len() as f64).abs() < 1e-9);
        assert_eq!(lake.outflow_m3s, lake.inflow_m3s - lake.evaporation_m3s);
        assert_eq!(receiver_of(&g, &r, lake.exit), Some(rim));
        let got = f64::from(acc.q[rim as usize]);
        assert!(
            (got - (1.0 + lake.outflow_m3s)).abs() < 1e-3,
            "{got} {lake:?}"
        );
    }

    #[test]
    fn a_filled_reservoir_stands_at_its_surface_whatever_the_balance() {
        let (g, _) = dammed_valley();
        let rim = g.node(3, DAM);
        // The reservoir covers the floor up to 30 m under the spill; its surface 50 m under.
        let surface = VALLEY_SPILL - 50.0;
        let mapped: Vec<(u32, f32)> = floor_below(&g, VALLEY_SPILL - 30.0)
            .into_iter()
            .map(|v| (v, surface))
            .collect();
        let own: Vec<u32> = mapped.iter().map(|m| m.0).collect();
        for capacity in [0.01, 0.2, 20.0] {
            // As a natural lake, an arid valley's balance decides: a terminal lake.
            let (_, natural) = valley(capacity, true, &mapped);
            RESERVOIRS.set(true);
            let (r, acc) = valley(capacity, true, &mapped);
            RESERVOIRS.set(false);
            if capacity == 20.0 {
                assert_eq!(natural.lakes[0].kind, LakeKind::Terminal);
            }
            assert_eq!(acc.lakes.len(), 1, "{capacity}: {:?}", acc.lakes);
            let lake = &acc.lakes[0];
            assert_eq!(
                (lake.kind, lake.level_m),
                (LakeKind::Data, surface),
                "{capacity}"
            );
            assert_eq!(footprint(&acc), own, "{capacity}");
            // It passes what its footprint does not evaporate over the rim.
            let evaporation = (capacity * own.len() as f64).min(lake.inflow_m3s);
            assert!(
                (lake.evaporation_m3s - evaporation).abs() < 1e-6,
                "{lake:?}"
            );
            assert_eq!(lake.outflow_m3s, lake.inflow_m3s - lake.evaporation_m3s);
            assert_eq!(receiver_of(&g, &r, lake.exit), Some(rim));
        }
    }

    /// M6 Task 21: the lattice cannot see a dam, so a reservoir's surface drains down its
    /// valley and makes no basin (Lake Volta drew in no past era). A filled listed reservoir
    /// stands at its surface over its own nodes all the same, passing its inflow on at its
    /// outlet; a natural mapped lake on the same slope stays a river.
    #[test]
    fn a_filled_reservoir_with_no_basin_stands_at_its_surface() {
        let (g, mut elevation) = dammed_valley();
        elevation[g.node(3, DAM) as usize] = 10.0 * DAM as f32;
        let own: Vec<u32> = (DAM + 1..=DAM + 5).map(|c| g.node(3, c)).collect();
        let surface = 10.0 * (DAM + 6) as f32;
        let mapped: Vec<(u32, f32)> = own.iter().map(|&v| (v, surface)).collect();
        let run = |reservoir: bool| {
            let mut r = route(&g, elevation.clone());
            assert!(r.basins.is_empty(), "{:?}", r.basins.len());
            RESERVOIRS.set(reservoir);
            let (acc, _, _) = accumulate_with(
                &g,
                &mut r,
                |_| 1.0,
                |_| 0.01,
                |_| false,
                true,
                4,
                &[],
                &mapped,
            );
            RESERVOIRS.set(false);
            acc
        };
        assert!(run(false).lakes.is_empty());
        let acc = run(true);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!((lake.kind, lake.level_m), (LakeKind::Data, surface));
        assert_eq!(footprint(&acc), own);
        // Its outlet is the valley's lowest footprint node, which passes everything on.
        assert_eq!(lake.exit, g.node(3, DAM + 1));
        assert_eq!(lake.outflow_m3s, lake.inflow_m3s);
        assert!(lake.inflow_m3s >= own.len() as f64, "{lake:?}");
        assert!(acc.lake_nodes.iter().all(|n| n.shore_steps == 1));
    }

    #[test]
    fn a_mapped_open_lake_keeps_its_spill() {
        let (g, _) = dammed_valley();
        let (_, open) = valley(0.01, false, &[]);
        for surface in [VALLEY_SPILL - 9.5, VALLEY_SPILL, VALLEY_SPILL + 30.0] {
            let mapped: Vec<(u32, f32)> = floor_below(&g, 1e9)
                .into_iter()
                .map(|v| (v, surface))
                .collect();
            let (_, acc) = valley(0.01, true, &mapped);
            assert_eq!(acc.lakes, open.lakes, "{surface}");
            assert_eq!(acc.lake_nodes, open.lake_nodes);
        }
    }

    /// 2026-12-23 (Lake Tanganyika 100,000 years ago): the survey holds the lake's surface, not
    /// its bed, a flat rounded up and down round it. The basin's spill floods the low half by
    /// centimetres; the lake stands over all of its mapped nodes, with a bed to be dug. With its
    /// bed in the survey the same lake stays as the balance made it.
    #[test]
    fn an_open_lake_on_its_own_surface_takes_its_mapped_outline() {
        let (g, mut elevation) = dammed_valley();
        let own: Vec<u32> = (DAM + 1..=DAM + 10).map(|c| g.node(3, c)).collect();
        let surface = 100.5;
        elevation[g.node(3, DAM) as usize] = 100.0;
        let mapped: Vec<(u32, f32)> = own.iter().map(|&v| (v, surface)).collect();
        let run = |bed_m: f32| {
            let mut e = elevation.clone();
            for (k, &v) in own.iter().enumerate() {
                let up = if k < 5 { -0.8 } else { 0.4 };
                e[v as usize] = 100.0 + up - bed_m;
            }
            let mut r = route(&g, e);
            let (acc, _, _) = accumulate_with(
                &g,
                &mut r,
                |_| 1.0,
                |_| 0.01,
                |_| false,
                true,
                4,
                &[],
                &mapped,
            );
            acc
        };
        let acc = run(0.0);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!((lake.kind, lake.level_m), (LakeKind::Data, surface));
        // The hazard: the balance's lake covers the low half alone.
        assert_eq!(lake.spill_m, 100.0);
        assert_eq!(footprint(&acc), own);
        let area: f64 = own.iter().map(|&v| g.area_m2(v) * 1e-6).sum();
        assert!((lake.area_km2 - area).abs() < 1e-6, "{lake:?}");
        assert!(acc.lake_nodes.iter().all(|n| n.shore_steps == 1));
        // The survey holds this one's bed, 30 m down.
        let deep = run(30.0);
        assert_eq!(deep.lakes.len(), 1, "{:?}", deep.lakes);
        assert_eq!(
            (deep.lakes[0].kind, deep.lakes[0].level_m),
            (LakeKind::Open, 100.0)
        );
    }

    #[test]
    fn an_arid_closed_basin_still_fills_by_balance() {
        let (_, reference) = valley(20.0, false, &[]);
        assert_eq!(reference.lakes.len(), 1);
        assert_eq!(reference.lakes[0].kind, LakeKind::Terminal);
        // Unmapped on today's terrain: a terminal lake stays (Mega-Chad, Bonneville).
        let (_, acc) = valley(20.0, true, &[]);
        assert_eq!(acc.lakes, reference.lakes);
        assert_eq!(acc.lake_nodes, reference.lake_nodes);
    }

    /// The valley as a past era on today's terrain, anchored to a today with `runoff` per
    /// node and `today_cap` per node, the era's capacity `capacity` and runoff 1 m3/s per node;
    /// the `unanchored` basins keep the balance alone.
    fn anchored_valley(
        capacity: f64,
        runoff: f32,
        today_cap: f64,
        mapped: &[(u32, f32)],
        unanchored: &[u32],
    ) -> Accumulation {
        let (g, elevation) = dammed_valley();
        let mut r = route(&g, elevation);
        let today = |_| (runoff, today_cap);
        accumulate_anchor(
            &g,
            &mut r,
            |_| 1.0,
            |_| capacity,
            |_| false,
            true,
            false,
            4,
            &[],
            mapped,
            Some((&today, unanchored)),
        )
        .0
    }

    /// The lake's footprint, by node.
    fn footprint(acc: &Accumulation) -> Vec<u32> {
        acc.lake_nodes.iter().map(|n| n.node).collect()
    }

    /// The valley's mapped lake: its three lowest floor nodes, surface 115 m.
    fn small_mapped_lake(g: &GridGraph) -> Vec<(u32, f32)> {
        floor_below(g, 120.0)
            .into_iter()
            .map(|v| (v, 115.0))
            .collect()
    }

    #[test]
    fn an_anchored_basin_as_wet_as_today_keeps_its_mapped_lake() {
        let (g, _) = dammed_valley();
        let mapped = small_mapped_lake(&g);
        // The hazard: the balance alone fills the arid basin past the map (Konya at 1 ka).
        let (_, reference) = valley(20.0, true, &mapped);
        assert_eq!(reference.lakes[0].kind, LakeKind::Terminal);
        assert!(reference.lake_nodes.len() > 6, "{:?}", reference.lakes);
        // Anchored, with an era like today: the mapped lake's three nodes.
        let acc = anchored_valley(20.0, 1.0, 20.0, &mapped, &[]);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!(lake.kind, LakeKind::Terminal);
        let own: Vec<u32> = mapped.iter().map(|m| m.0).collect();
        assert_eq!(footprint(&acc), own);
        // It still evaporates the era's whole inflow.
        assert_eq!(lake.inflow_m3s, reference.lakes[0].inflow_m3s);
        assert_eq!(lake.evaporation_m3s, lake.inflow_m3s);
        assert_eq!(acc.evaporated_m3s, reference.evaporated_m3s);
    }

    #[test]
    fn an_unmapped_basin_no_wetter_than_today_dries() {
        let (_, reference) = valley(20.0, true, &[]);
        assert_eq!(reference.lakes.len(), 1);
        for runoff in [1.0, 1.5] {
            let acc = anchored_valley(20.0, runoff, 20.0, &[], &[]);
            assert!(acc.lakes.is_empty(), "{runoff}: {:?}", acc.lakes);
            assert!(acc.lake_nodes.is_empty());
            assert_eq!(acc.evaporated_m3s, reference.evaporated_m3s);
        }
    }

    #[test]
    fn a_wetter_era_grows_the_anchored_lake_past_the_map() {
        let (g, _) = dammed_valley();
        let mapped = small_mapped_lake(&g);
        let (_, reference) = valley(20.0, true, &mapped);
        // Today has half the era's runoff: the lake gains the era's extra inflow.
        let acc = anchored_valley(20.0, 0.5, 20.0, &mapped, &[]);
        let n = acc.lake_nodes.len();
        assert!(n > mapped.len() && n < reference.lake_nodes.len(), "{n}");
        let q_in = acc.lakes[0].inflow_m3s;
        let want = (q_in / 2.0 + 60.0) / 20.0;
        assert_eq!(n, want.ceil() as usize, "{q_in}");
        // An unmapped basin as wet grows a lake too (a pluvial Lahontan).
        let unmapped = anchored_valley(20.0, 0.5, 20.0, &[], &[]);
        assert_eq!(
            unmapped.lake_nodes.len(),
            (q_in / 2.0 / 20.0).ceil() as usize
        );
    }

    #[test]
    fn a_drier_era_keeps_a_scaled_lake() {
        let (g, _) = dammed_valley();
        let mapped = small_mapped_lake(&g);
        // Today has twice the era's runoff. The era's change alone would take the lake dry;
        // it keeps today's lake scaled by the era's share of today's inflow, half of 60 m3/s.
        let acc = anchored_valley(20.0, 2.0, 20.0, &mapped, &[]);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        assert_eq!(
            footprint(&acc),
            mapped[..2].iter().map(|m| m.0).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_past_lake_over_a_bed_the_lattice_draws_too_high_stands_at_its_surface() {
        // The Dead Sea in 640: the lattice wets today's three nodes only 100 m above the lake.
        let (g, _) = dammed_valley();
        let shallow = small_mapped_lake(&g);
        let deep: Vec<(u32, f32)> = shallow.iter().map(|&(v, s)| (v, s - 100.0)).collect();
        let level = |runoff: f32, mapped: &[(u32, f32)]| {
            let acc = anchored_valley(20.0, runoff, 20.0, mapped, &[]);
            assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
            (acc.lakes[0].level_m, footprint(&acc))
        };
        // As wet as today: today's surface, over the same nodes as before.
        let (today, own) = level(1.0, &deep);
        assert!((today - deep[0].1).abs() < 0.5, "{today}");
        assert_eq!(own, level(1.0, &shallow).1);
        // Wetter: over more nodes and higher, yet under the lattice's level.
        let (lattice_wet, grown) = level(0.5, &shallow);
        let (wet, same) = level(0.5, &deep);
        assert_eq!(same, grown);
        assert!(
            today < wet && wet < lattice_wet,
            "{today} {wet} {lattice_wet}"
        );
        // Drier: lower.
        assert!(level(2.0, &deep).0 < today);
    }

    #[test]
    fn a_past_lake_never_stands_above_its_highest_level_on_record() {
        let (g, _) = dammed_valley();
        let mapped = small_mapped_lake(&g);
        let free = anchored_valley(20.0, 0.5, 20.0, &mapped, &[]);
        let level = f64::from(free.lakes[0].level_m);
        let under = |high: f64| {
            HIGHS.set(vec![(0, high)]);
            let acc = anchored_valley(20.0, 0.5, 20.0, &mapped, &[]);
            HIGHS.set(Vec::new());
            f64::from(acc.lakes[0].level_m)
        };
        assert!((under(level - 5.0) - (level - 5.0)).abs() < 0.01);
        assert!((under(level + 5.0) - level).abs() < 0.01);
    }

    #[test]
    fn an_unanchored_basin_keeps_the_balance() {
        let (g, _) = dammed_valley();
        let mapped = small_mapped_lake(&g);
        let (_, reference) = valley(20.0, true, &mapped);
        let acc = anchored_valley(20.0, 1.0, 20.0, &mapped, &[0]);
        assert_eq!(acc.lakes, reference.lakes);
        assert_eq!(acc.lake_nodes, reference.lake_nodes);
    }

    #[test]
    fn an_unmapped_pit_of_one_node_dries_on_todays_terrain() {
        // A 5 x 8 slope to the sea at 10 km with one node at (2, 3) sunk 60 m below its lowest
        // neighbour: a ridge node or a gorge the lattice cannot see.
        let g = GridGraph {
            rows: 5,
            cols: 8,
            spacing_m: 10_000.0,
        };
        let pit = g.node(2, 3);
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (2, 3) => 10.0,
                (r, c) => 10.0 * c as f32 + 50.0 + 20.0 * (r as f32 - 2.0).abs(),
            })
            .collect();
        let pass = |data_lakes: bool| {
            let mut r = route(&g, elevation.clone());
            assert_eq!(r.basins.len(), 1);
            assert_eq!(r.basins[0].nodes, vec![pit]);
            let (acc, _, _) = accumulate_with(
                &g,
                &mut r,
                |_| 1.0,
                |_| 1000.0,
                |_| false,
                data_lakes,
                4,
                &[],
                &[],
            );
            (r, acc)
        };
        // By the balance alone (a reference era) it is a terminal lake.
        let (_, reference) = pass(false);
        assert_eq!(reference.lakes.len(), 1);
        assert_eq!(reference.lakes[0].kind, LakeKind::Terminal);
        // On today's terrain with no lake on the map: no lake, and the pit is a dry sink that
        // keeps its water.
        let (r, acc) = pass(true);
        assert!(acc.lakes.is_empty(), "{:?}", acc.lakes);
        assert!(acc.lake_nodes.is_empty());
        assert_eq!(receiver_of(&g, &r, pit), None);
        assert!(acc.q[pit as usize] > 1.0, "{}", acc.q[pit as usize]);
    }

    #[test]
    fn a_basin_on_a_reservoir_yet_to_fill_is_breached() {
        // A 6 x 8 slope to the sea at 10 km with a closed basin of 6 nodes, rows 2..=3 and
        // columns 3..=5, 5 m apart and sunk below its rim: a reservoir behind a dam in a gorge
        // the lattice cannot see. Runoff falls on the basin alone (25 m³/s a node, 150 in all)
        // and each node evaporates 40: terminal, wet through its 4 lowest nodes.
        let g = GridGraph {
            rows: 6,
            cols: 8,
            spacing_m: 10_000.0,
        };
        // Lowest first.
        let basin: Vec<u32> = (2..=3)
            .flat_map(|r| (3..=5).map(move |c| (r, c)))
            .map(|(r, c)| g.node(r, c))
            .collect();
        let elevation: Vec<f32> = (0..g.len())
            .map(
                |i| match (basin.iter().position(|&v| v == i), g.row_col(i)) {
                    (Some(k), _) => 30.0 + 5.0 * k as f32,
                    (None, (_, 0)) => -10.0,
                    (None, (r, c)) => 10.0 * c as f32 + 100.0 + 20.0 * (r as f32 - 2.5).abs(),
                },
            )
            .collect();
        let on_basin = |i: u32| basin.contains(&i);
        let pass = |dammed: &[u32]| {
            let mut r = route(&g, elevation.clone());
            assert_eq!(r.basins.len(), 1);
            let mut nodes = r.basins[0].nodes.clone();
            nodes.sort_unstable();
            let mut want = basin.clone();
            want.sort_unstable();
            assert_eq!(nodes, want);
            let mut flats = Flats::new(g.len());
            while !flats.step(&g, &r, &|_| false, 4).0 {}
            let first_flat = flats.register(&g, &mut r);
            let mut acc = Accumulation::new(g.len(), first_flat);
            let mut dammed = dammed.to_vec();
            dammed.sort_unstable();
            acc.set_dammed(dammed);
            while !acc
                .init_step(&g, &r, |i, _| if on_basin(i) { 25.0 } else { 0.0 }, 4)
                .0
            {}
            while !acc
                .walk_step(
                    &g,
                    &mut r,
                    &|_| false,
                    |i, _, _| if on_basin(i) { 40.0 } else { 0.0 },
                    &|_, _, _, _| 0.0,
                    true,
                    4,
                )
                .0
            {}
            (r, acc)
        };
        // Today's terrain with no reservoir: a terminal lake by the balance.
        let (_, open) = pass(&[]);
        assert_eq!(open.lakes.len(), 1, "{:?}", open.lakes);
        assert_eq!(open.lakes[0].kind, LakeKind::Terminal);
        // A reservoir yet to fill under half its wet nodes: no lake, and its water passes on
        // through the spill toward the sea.
        let (r, acc) = pass(&basin[..2]);
        assert!(acc.lakes.is_empty(), "{:?}", acc.lakes);
        assert!(acc.lake_nodes.is_empty());
        assert!(basin.iter().all(|&v| receiver_of(&g, &r, v).is_some()));
        // Under fewer than half, or only above the water: the lake stands.
        let (_, few) = pass(&basin[..1]);
        assert_eq!(few.lakes.len(), 1, "{:?}", few.lakes);
        let (_, few) = pass(&basin[4..]);
        assert_eq!(few.lakes.len(), 1, "{:?}", few.lakes);
    }

    /// A 6 x 24 grid at 10 km: ocean in column 0; a river along rows 2..=3 rising 8 m per column
    /// from the sea to a flat at exactly 50 m in columns 7..=16 (20 nodes, 2 x 10), rising 5 m
    /// per column above it; banks 150 m above the channel. The flat drains by its two
    /// downstream nodes, like a wide river's flats in F16 data.
    fn river_flat() -> (GridGraph, Vec<f32>, Vec<u32>) {
        let g = GridGraph {
            rows: 6,
            cols: 24,
            spacing_m: 10_000.0,
        };
        let mut flat = Vec::new();
        let elevation = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (2..=3, 7..=16) => {
                    flat.push(i);
                    50.0
                }
                (2..=3, c @ 1..=6) => 8.0 * c as f32,
                (2..=3, c) => 50.0 + 5.0 * (c as f32 - 16.0),
                (_, c) => 8.0 * c as f32 + 150.0,
            })
            .collect();
        (g, elevation, flat)
    }

    fn river_flat_lakes(mapped: &[(u32, f32)]) -> (Accumulation, Vec<u32>) {
        let (g, elevation, flat) = river_flat();
        let mut r = route(&g, elevation);
        assert!(r.basins.is_empty());
        let (acc, _, _) = accumulate_with(
            &g,
            &mut r,
            |_| 1.0,
            |_| 0.1,
            |_| false,
            true,
            6,
            &[],
            mapped,
        );
        (acc, flat)
    }

    #[test]
    fn an_unmapped_flat_is_not_a_lake() {
        let (g, _, flat) = river_flat();
        assert_eq!(flat.len(), 20);
        let (acc, _) = river_flat_lakes(&[]);
        assert!(acc.lakes.is_empty(), "{:?}", acc.lakes);
        // One mapped node (a small lake beside the river) is not enough.
        let (acc, _) = river_flat_lakes(&[(g.node(2, 12), 50.0)]);
        assert!(acc.lakes.is_empty(), "{:?}", acc.lakes);
    }

    #[test]
    fn a_mapped_flat_is_a_lake() {
        let (g, _, _) = river_flat();
        let mapped = [(g.node(2, 12), 50.0), (g.node(3, 13), 50.0)];
        let (acc, flat) = river_flat_lakes(&mapped);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!((lake.kind, lake.level_m), (LakeKind::Data, 50.0));
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        assert_eq!(footprint, flat);
        assert!(lake.outflow_m3s > 0.0);
    }

    #[test]
    fn a_depression_data_lake_needs_the_map() {
        // A 7 x 8 grid at 10 km: ocean in column 0, 90 m walls with a 50 m gap at (3, 1), a
        // 30 m basin bed and a 6-node floor at exactly 5 m: the data's lake surface, if the map
        // holds a lake there.
        let g = GridGraph {
            rows: 7,
            cols: 8,
            spacing_m: 10_000.0,
        };
        let mut floor = Vec::new();
        let elevation: Vec<f32> = (0..g.len())
            .map(|i| match g.row_col(i) {
                (_, 0) => -10.0,
                (3, 1) => 50.0,
                (2..=4, 3..=4) => {
                    floor.push(i);
                    5.0
                }
                (1..=5, 2..=6) => 30.0,
                _ => 90.0,
            })
            .collect();
        let lakes = |mapped: &[(u32, f32)]| {
            let mut r = route(&g, elevation.clone());
            assert_eq!(r.basins.len(), 1);
            let (acc, _, _) = accumulate_with(
                &g,
                &mut r,
                |_| 1.0,
                |_| 2.0,
                |_| false,
                true,
                5,
                &[],
                mapped,
            );
            acc.lakes
        };
        let data = |l: &Vec<Lake>| l.iter().any(|l| l.kind == LakeKind::Data);
        assert!(!data(&lakes(&[])), "{:?}", lakes(&[]));
        assert!(!data(&lakes(&[(floor[0], 5.0)])));
        let two = lakes(&[(floor[0], 5.0), (floor[5], 5.0)]);
        assert_eq!(two.len(), 1);
        assert_eq!(
            (two[0].kind, two[0].level_m),
            (LakeKind::Data, 5.0),
            "{two:?}"
        );
    }

    /// The dammed valley at the present day or not, with `capacity` per node and `mapped`
    /// nodes: `(routing, accumulation)`.
    fn valley_at(capacity: f64, present: bool, mapped: &[(u32, f32)]) -> (Routed, Accumulation) {
        let (g, elevation) = dammed_valley();
        let mut r = route(&g, elevation);
        let (acc, _, _) = accumulate_full(
            &g,
            &mut r,
            |_| 1.0,
            |_| capacity,
            |_| false,
            true,
            present,
            3,
            &[],
            mapped,
        );
        (r, acc)
    }

    /// Two mapped lakes on the valley floor: A over columns `DAM + 2 ..= DAM + 7` (6 nodes) at
    /// `spill − 60`, B over `DAM + 12 ..= DAM + 14` (3 nodes) at `spill − 40`; the floor between
    /// them is unmapped and below both surfaces.
    fn two_lakes(g: &GridGraph) -> (Vec<(u32, f32)>, Vec<u32>, Vec<u32>) {
        let a: Vec<u32> = (DAM + 2..=DAM + 7).map(|c| g.node(3, c)).collect();
        let b: Vec<u32> = (DAM + 12..=DAM + 14).map(|c| g.node(3, c)).collect();
        let mapped = a
            .iter()
            .map(|&v| (v, VALLEY_SPILL - 60.0))
            .chain(b.iter().map(|&v| (v, VALLEY_SPILL - 40.0)))
            .collect();
        (mapped, a, b)
    }

    #[test]
    fn two_mapped_lakes_in_one_basin_flood_nothing_between_them() {
        let (g, _) = dammed_valley();
        let (mapped, a, b) = two_lakes(&g);
        let between: Vec<u32> = (DAM + 8..=DAM + 11).map(|c| g.node(3, c)).collect();
        // The hazard: the floor between the lakes stands below both surfaces.
        assert!(
            between
                .iter()
                .all(|&v| 10.0 * (g.row_col(v).1 as f32) < VALLEY_SPILL - 60.0)
        );
        // A past era: the basin's lake is the mapped lake with the most basin nodes, over its own
        // nodes alone; the other stands perched over its own (module docs, Perched lakes).
        let (_, past) = valley_at(0.01, false, &mapped);
        assert_eq!(past.lakes.len(), 2, "{:?}", past.lakes);
        assert_eq!(past.lakes[0].level_m, VALLEY_SPILL - 60.0);
        assert_eq!(past.lakes[1].level_m, VALLEY_SPILL - 40.0);
        // Their own nodes alone, never the basin's exit (fix round 1).
        let footprint: Vec<u32> = past.lake_nodes.iter().map(|n| n.node).collect();
        let mut both = [a.clone(), b.clone()].concat();
        both.sort_unstable();
        assert_eq!(footprint, both);
        // The present day: each mapped lake over its own nodes, at its own surface.
        let (_, today) = valley_at(0.01, true, &mapped);
        assert_eq!(today.lakes.len(), 2, "{:?}", today.lakes);
        let mut levels: Vec<f32> = today.lakes.iter().map(|l| l.level_m).collect();
        levels.sort_by(f32::total_cmp);
        assert_eq!(levels, [VALLEY_SPILL - 60.0, VALLEY_SPILL - 40.0]);
        let footprint: Vec<u32> = today.lake_nodes.iter().map(|n| n.node).collect();
        let mut both = [a.clone(), b.clone()].concat();
        both.sort_unstable();
        assert_eq!(footprint, both);
        assert!(between.iter().all(|v| !footprint.contains(v)));
    }

    /// 2026-12-05 (the Sea of Galilee above the Dead Sea): in a past era, a closed basin keeps
    /// a mapped lake upstream of its sinks as a lake of its own, which passes on what it does
    /// not evaporate toward the basin's lake.
    #[test]
    fn a_closed_basin_keeps_its_perched_lake() {
        let (g, elevation) = dammed_valley();
        let (mapped, a, b) = two_lakes(&g);
        // Arid enough to close the basin, wet enough for the upper lake to overflow.
        let (r, acc) = valley_at(25.0, false, &mapped);
        let lake_on = |nodes: &[u32]| acc.lakes.iter().find(|l| nodes.contains(&l.exit));
        let upper = lake_on(&b).expect("the perched lake");
        assert_eq!(
            (upper.kind, upper.level_m),
            (LakeKind::Data, VALLEY_SPILL - 40.0)
        );
        assert!(
            (upper.evaporation_m3s - 25.0 * b.len() as f64).abs() < 1e-6,
            "{upper:?}"
        );
        assert!(upper.outflow_m3s > 0.0, "{upper:?}");
        let lower = acc
            .lakes
            .iter()
            .find(|l| l.kind == LakeKind::Terminal)
            .expect("the basin's lake");
        assert!(lower.inflow_m3s >= upper.outflow_m3s, "{lower:?} {upper:?}");
        assert!(lake_on(&a).is_none_or(|l| l.kind == LakeKind::Terminal));
        // No river leaves the basin: everything evaporates.
        let own: f64 = (0..g.len())
            .filter(|&v| elevation[v as usize] >= 0.0)
            .count() as f64;
        let exit = r.basins[0].exit;
        assert_eq!(receiver_of(&g, &r, exit), None);
        let sea: f64 = (0..g.len())
            .filter(|&v| !r.ocean[v as usize])
            .filter(|&v| receiver_of(&g, &r, v).is_some_and(|j| r.ocean[j as usize]))
            .map(|v| f64::from(acc.q[v as usize]))
            .sum();
        assert!(
            (sea + acc.evaporated_m3s - own).abs() < 1e-3 * own,
            "{sea} {}",
            acc.evaporated_m3s
        );
    }

    #[test]
    fn a_capped_lake_away_from_its_basins_exit_floods_only_its_map() {
        // A past era: the mapped lake lies 7 nodes upstream of the basin's exit (an Iron Gate far
        // from its Balaton). The lake is capped at its surface, 60 m under the spill.
        let (g, elevation) = dammed_valley();
        let lake: Vec<u32> = (DAM + 8..=DAM + 12).map(|c| g.node(3, c)).collect();
        let mapped: Vec<(u32, f32)> = lake.iter().map(|&v| (v, VALLEY_SPILL - 60.0)).collect();
        let (r, acc) = valley_at(0.01, false, &mapped);
        let exit = r.basins[0].exit;
        assert_eq!(exit, g.node(3, DAM + 1));
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let l = &acc.lakes[0];
        assert_eq!((l.kind, l.level_m), (LakeKind::Data, VALLEY_SPILL - 60.0));
        // No footprint node off the map: not the basin's exit, nothing between.
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        assert_eq!(footprint, lake);
        // The lake overflows from its mapped node nearest the exit; from there to the exit and
        // over the rim the discharge never shrinks, and it carries the lake's outflow.
        assert_eq!(l.exit, g.node(3, DAM + 8));
        assert!(
            (l.evaporation_m3s - 0.01 * lake.len() as f64).abs() < 1e-9,
            "{l:?}"
        );
        assert!((l.inflow_m3s - l.evaporation_m3s - l.outflow_m3s).abs() < 1e-9);
        let mut at = receiver_of(&g, &r, l.exit).expect("the outlet drains");
        assert!(f64::from(acc.q[at as usize]) >= l.outflow_m3s, "{l:?}");
        let mut last = acc.q[at as usize];
        while at != exit {
            assert!(!footprint.contains(&at), "{at} is the lake's");
            at = receiver_of(&g, &r, at).expect("drains to the exit");
            assert!(acc.q[at as usize] >= last, "shrinks at {at}");
            last = acc.q[at as usize];
        }
        let rim = g.node(3, DAM);
        assert_eq!(acc.q[rim as usize], 1.0 + acc.q[exit as usize]);
        // Conservation: own runoff = the sea's + the lake's evaporation.
        let own: f64 = (0..g.len())
            .filter(|&v| elevation[v as usize] >= 0.0)
            .count() as f64;
        let sea: f64 = (0..g.len())
            .filter(|&v| !r.ocean[v as usize])
            .filter(|&v| receiver_of(&g, &r, v).is_some_and(|j| r.ocean[j as usize]))
            .map(|v| f64::from(acc.q[v as usize]))
            .sum();
        assert!(
            (sea + acc.evaporated_m3s - own).abs() < 1e-3 * own,
            "{sea} {}",
            acc.evaporated_m3s
        );
    }

    #[test]
    fn at_the_present_day_the_map_decides_every_lake() {
        let (g, elevation) = dammed_valley();
        let (mapped, a, b) = two_lakes(&g);
        let sink = g.node(3, DAM + 1);
        let own_total = (0..g.len())
            .filter(|&v| elevation[v as usize] >= 0.0)
            .count() as f64;
        for (capacity, open) in [(0.01, true), (40.0, false)] {
            let (r, acc) = valley_at(capacity, true, &mapped);
            assert_eq!(acc.lakes.len(), 2, "{capacity}: {:?}", acc.lakes);
            let lake_of = |nodes: &[u32]| {
                acc.lakes
                    .iter()
                    .find(|l| nodes.contains(&l.exit))
                    .expect("a lake on these nodes")
            };
            let (la, lb) = (lake_of(&a), lake_of(&b));
            for l in [la, lb] {
                assert_eq!(l.kind, LakeKind::Data);
                assert!((l.inflow_m3s - l.evaporation_m3s - l.outflow_m3s).abs() < 1e-9);
            }
            // Each lake's evaporating surface is its own nodes.
            assert!((la.evaporation_m3s.min(capacity * 6.0) - la.evaporation_m3s).abs() < 1e-9);
            if open {
                // Humid: B overflows into A, A over the rim to the sea.
                assert!(
                    lb.outflow_m3s > 0.0 && la.outflow_m3s > 0.0,
                    "{lb:?} {la:?}"
                );
                assert!(la.inflow_m3s > lb.outflow_m3s, "{la:?} {lb:?}");
                assert!((lb.evaporation_m3s - 0.03).abs() < 1e-9, "{lb:?}");
            } else {
                // Arid: the basin is closed. B evaporates all it gets...
                assert_eq!(lb.outflow_m3s, 0.0, "{lb:?}");
                // ... and the basin ends in its lowest mapped lake, A, not at its lowest node,
                // which is unmapped: that node holds no lake and drains on into A, which keeps
                // everything it gets (2026-12-04: the Omo had ended dry beside Turkana).
                assert!(acc.lake_nodes.iter().all(|n| n.node != sink));
                assert!(receiver_of(&g, &r, sink).is_some());
                assert_eq!(la.outflow_m3s, 0.0, "{la:?}");
                assert!(acc.q[sink as usize] > 0.0);
                assert!(la.inflow_m3s >= f64::from(acc.q[sink as usize]), "{la:?}");
            }
            // Conservation: own runoff = what reaches the sea + what evaporates.
            let mut out = 0.0;
            for i in 0..g.len() {
                if r.ocean[i as usize] || acc.lake_nodes.iter().any(|n| n.node == i) {
                    continue;
                }
                if receiver_of(&g, &r, i).is_some_and(|j| r.ocean[j as usize]) {
                    out += f64::from(acc.q[i as usize]);
                }
            }
            for l in &acc.lakes {
                if receiver_of(&g, &r, l.exit).is_some_and(|j| r.ocean[j as usize]) {
                    out += l.outflow_m3s;
                }
            }
            let total = out + acc.evaporated_m3s;
            assert!(
                (total - own_total).abs() < 1e-3 * own_total,
                "{total} vs {own_total}"
            );
        }
        // No mapped lake: no lake at all, even in the closed basin.
        let (r, acc) = valley_at(20.0, true, &[]);
        assert!(acc.lakes.is_empty() && acc.lake_nodes.is_empty());
        assert_eq!(receiver_of(&g, &r, sink), None);
    }

    /// Task 11f: the map bakes Baikal and the Great Lakes at their bed, so its nodes outside a
    /// table lake's footprint were separate data lakes at the bed, taking the table lake's flow.
    /// A mapped lake below a table lake's level that lies in its basin or beside its footprint
    /// joins it: one lake at the table's level, no flow of its own.
    #[test]
    fn a_bed_fragment_joins_its_table_lake() {
        let (g, elevation) = dammed_valley();
        let floor = |cols: std::ops::RangeInclusive<u32>| -> Vec<u32> {
            cols.map(|c| g.node(3, c)).collect()
        };
        // The table lake at 150 m over the floor's columns 9..=14, the exit (column 9) among them.
        let level = 150.0;
        let point = g.node(3, DAM + 4);
        // In its basin above its level (columns 15..=17), baked at the bed (100 m).
        let in_basin = floor(DAM + 7..=DAM + 9);
        // Beside its footprint, off its basin: the rim and the node below it (the Angara's end of
        // Baikal), baked at the same surface as its surveyed parent.
        let beside = floor(DAM - 1..=DAM);
        // Not fragments: a lake above the table's level in its basin, and one below it far
        // downstream.
        let above = floor(DAM + 12..=DAM + 14);
        let far = floor(2..=3);
        let mapped: Vec<(u32, f32)> = [
            (&in_basin, 100.0),
            (&beside, level),
            (&above, 200.0),
            (&far, 10.0),
        ]
        .into_iter()
        .flat_map(|(nodes, s)| nodes.iter().map(move |&v| (v, s)))
        .collect();
        let capacity = 0.01;
        let mut r = route(&g, elevation.clone());
        let (acc, placed, unplaced) = accumulate_full(
            &g,
            &mut r,
            |_| 1.0,
            |_| capacity,
            |_| false,
            true,
            true,
            3,
            &[(point, level)],
            &mapped,
        );
        assert!(unplaced.is_empty() && placed.len() == 1);
        // The hazard: the fragments are off the walk's footprint, below the table's level.
        let own = floor(DAM + 1..=DAM + 6);
        assert!(in_basin.iter().all(|&v| r.basin_of[v as usize] == 0));
        assert!(beside.iter().all(|&v| r.basin_of[v as usize] == NO_BASIN));
        // One table lake and the two lakes that are not fragments, in map id order.
        let levels: Vec<(LakeKind, f32)> = acc.lakes.iter().map(|l| (l.kind, l.level_m)).collect();
        assert_eq!(
            levels,
            [
                (LakeKind::Open, level),
                (LakeKind::Data, 10.0),
                (LakeKind::Data, 200.0)
            ],
            "{:?}",
            acc.lakes
        );
        let footprint = |k: u16| -> Vec<u32> {
            acc.lake_nodes
                .iter()
                .filter(|n| n.lake == k)
                .map(|n| n.node)
                .collect()
        };
        let mut joined = [own.clone(), in_basin.clone(), beside.clone()].concat();
        joined.sort_unstable();
        assert_eq!(footprint(0), joined);
        assert_eq!(footprint(1), far);
        assert_eq!(footprint(2), above);
        assert!(acc.lake_nodes.iter().all(|n| n.shore_steps >= 1));
        // Its outlet is the downstream-most node, the rim's: the outflow leaves from there.
        let t = &acc.lakes[0];
        assert_eq!(t.exit, g.node(3, DAM - 1));
        assert!(
            (t.evaporation_m3s - capacity * joined.len() as f64).abs() < 1e-9,
            "{t:?}"
        );
        assert!((t.inflow_m3s - t.evaporation_m3s - t.outflow_m3s).abs() < 1e-9);
        let below = receiver_of(&g, &r, t.exit).expect("the outlet drains");
        assert_eq!(below, g.node(3, DAM - 2));
        assert!(f64::from(acc.q[below as usize]) >= t.outflow_m3s, "{t:?}");
        // Conservation: own runoff = what reaches the sea + what evaporates.
        let own_total = (0..g.len())
            .filter(|&v| elevation[v as usize] >= 0.0)
            .count() as f64;
        let sea: f64 = (0..g.len())
            .filter(|&v| !r.ocean[v as usize] && acc.lake_nodes.iter().all(|n| n.node != v))
            .filter(|&v| receiver_of(&g, &r, v).is_some_and(|j| r.ocean[j as usize]))
            .map(|v| f64::from(acc.q[v as usize]))
            .sum();
        assert!(
            (sea + acc.evaporated_m3s - own_total).abs() < 1e-3 * own_total,
            "{sea} {}",
            acc.evaporated_m3s
        );
        // Time-boxed or whole, the same result, bit for bit.
        for budget in [1, 2, u32::MAX] {
            let mut rb = route(&g, elevation.clone());
            let (b, _, _) = accumulate_full(
                &g,
                &mut rb,
                |_| 1.0,
                |_| capacity,
                |_| false,
                true,
                true,
                budget,
                &[(point, level)],
                &mapped,
            );
            assert_eq!(
                (&b.lakes, &b.lake_nodes, &b.q, &b.area_km2),
                (&acc.lakes, &acc.lake_nodes, &acc.q, &acc.area_km2),
                "{budget}"
            );
            assert_eq!(b.evaporated_m3s.to_bits(), acc.evaporated_m3s.to_bits());
            assert_eq!(rb, r, "{budget}");
        }
    }

    /// Task 11f: an endorheic table lake (the Caspian) takes a bed fragment beside it and stays
    /// terminal, its surplus over the joined surface (the Python mirror's test pins the same
    /// numbers).
    #[test]
    fn a_bed_fragment_joins_an_endorheic_lake_which_stays_terminal() {
        let (g, elevation) = deep_bowl();
        let centre = g.node(4, 6);
        // 17 m: above the lake's 15 m, beside its footprint, drained by descent.
        let slope = g.node(4, 3);
        let run = |mapped: &[(u32, f32)]| {
            let mut routing = Routing::new(elevation.clone()).with_sinks(vec![(centre, 15.0)]);
            while !routing.step(&g, 7) {}
            let mut r = routing.finish();
            let first_flat = r.basins.len() as u32;
            let (placed, unplaced) = place_levels(&r, first_flat, &|_| false, &[(centre, 15.0)]);
            assert!(unplaced.is_empty());
            let mut acc = Accumulation::new(g.len(), first_flat);
            acc.set_levels(placed.clone());
            acc.set_endorheic(placed.iter().map(|p| p.0).collect());
            acc.set_present(true);
            acc.set_mapped(mapped_lakes(mapped));
            while !acc.init_step(&g, &r, |_, _| 5.0, 7).0 {}
            while !acc
                .walk_step(
                    &g,
                    &mut r,
                    &|_| false,
                    |_, _, _| 0.1,
                    &|_, _, _, _| 0.0,
                    true,
                    7,
                )
                .0
            {}
            (r, acc)
        };
        let (_, plain) = run(&[]);
        assert_eq!(plain.lakes.len(), 1);
        let (r, acc) = run(&[(slope, 3.0)]);
        assert_eq!(r.basin_of[slope as usize], NO_BASIN);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let lake = &acc.lakes[0];
        assert_eq!(
            (lake.kind, lake.level_m, lake.outflow_m3s),
            (LakeKind::Terminal, 15.0, 0.0)
        );
        // Its exit is the basin's: a terminal lake has no outlet to move to.
        assert_eq!(lake.exit, plain.lakes[0].exit);
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        let mut want: Vec<u32> = plain.lake_nodes.iter().map(|n| n.node).collect();
        want.push(slope);
        want.sort_unstable();
        assert_eq!(footprint, want);
        // The same water (the slope drained to it by descent), one node more to evaporate it.
        let wet = want.len() as f64;
        assert!((lake.inflow_m3s - plain.lakes[0].inflow_m3s).abs() < 1e-6);
        assert_eq!(lake.evaporation_m3s, lake.inflow_m3s);
        assert!(
            (lake.surplus_m3s - (lake.inflow_m3s - 0.1 * wet)).abs() < 1e-9,
            "{lake:?}"
        );
        assert!((lake.area_km2 - plain.lakes[0].area_km2 - 100.0).abs() < 1e-6);
    }

    #[test]
    fn a_present_day_lake_needs_no_node_below_its_surface() {
        // The Dead Sea's case: the lattice's lowest node stands above the lake's fine surface.
        // And the Great Salt Lake's: an inflow far above what the flat evaporates (no veto).
        let (g, _) = dammed_valley();
        let nodes: Vec<u32> = (DAM + 1..=DAM + 3).map(|c| g.node(3, c)).collect();
        let surface = 10.0 * DAM as f32 - 50.0;
        let mapped: Vec<(u32, f32)> = nodes.iter().map(|&v| (v, surface)).collect();
        let (_, acc) = valley_at(0.01, true, &mapped);
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let l = &acc.lakes[0];
        assert_eq!((l.kind, l.level_m), (LakeKind::Data, surface));
        let footprint: Vec<u32> = acc.lake_nodes.iter().map(|n| n.node).collect();
        assert_eq!(footprint, nodes);
        assert!(l.inflow_m3s > DATA_LAKE_MAX_BALANCE * l.evaporation_m3s.max(1e-9));
    }

    #[test]
    fn a_present_day_lake_on_a_closed_basins_sink_evaporates_all_it_gets() {
        // The Great Salt Lake's case: the lake covers the basin's sink and gets more than its
        // surface evaporates, but the basin is closed (its other nodes evaporate the rest).
        let (g, elevation) = dammed_valley();
        let lake: Vec<u32> = (DAM + 1..=DAM + 3).map(|c| g.node(3, c)).collect();
        let mapped: Vec<(u32, f32)> = lake
            .iter()
            .map(|&v| (v, 10.0 * DAM as f32 + 40.0))
            .collect();
        let mut r = route(&g, elevation);
        let basin = r.basins[0].nodes.clone();
        let capacity = |v: u32| {
            if lake.contains(&v) {
                0.1
            } else if basin.contains(&v) {
                100.0
            } else {
                0.0
            }
        };
        let (acc, _, _) = accumulate_full(
            &g,
            &mut r,
            |_| 1.0,
            capacity,
            |_| false,
            true,
            true,
            3,
            &[],
            &mapped,
        );
        assert_eq!(acc.lakes.len(), 1, "{:?}", acc.lakes);
        let l = &acc.lakes[0];
        assert!(
            l.inflow_m3s > 0.3,
            "the hazard: more than the surface evaporates: {l:?}"
        );
        assert_eq!(
            receiver_of(&g, &r, l.exit),
            None,
            "the lake's outlet is the sink"
        );
        assert_eq!((l.outflow_m3s, l.evaporation_m3s), (0.0, l.inflow_m3s));
    }

    #[test]
    fn reference_eras_ignore_the_map_in_the_golden_cases() {
        // Golden cases A-C (data lakes off) with every node mapped far below its ground: the
        // map changes nothing.
        let fx: Value = serde_json::from_str(GOLDEN).unwrap();
        let (g, elevation) = golden_grid(&fx);
        let mapped: Vec<(u32, f32)> = (0..g.len()).map(|v| (v, -500.0)).collect();
        for capacity in [0.0, 2.0, 5.0] {
            let mut a = route(&g, elevation.clone());
            let plain = accumulate(&g, &mut a, |_| 1.0, |_| capacity, |_| false, false, 3);
            let mut b = route(&g, elevation.clone());
            let (with_map, _, _) = accumulate_with(
                &g,
                &mut b,
                |_| 1.0,
                |_| capacity,
                |_| false,
                false,
                3,
                &[],
                &mapped,
            );
            assert_eq!(plain.lakes, with_map.lakes);
            assert_eq!(plain.lake_nodes, with_map.lake_nodes);
            assert_eq!(plain.q, with_map.q);
            assert_eq!(a, b);
        }
    }
}
