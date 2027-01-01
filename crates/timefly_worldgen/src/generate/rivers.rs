//! Rivers refined on a region's own terrain (rivers and lakes design §4.2): the era's
//! continental river graph ([`RiverGraph`](timefly_core::hydrology::RiverGraph)) relaxed onto the
//! valley floors, given meanders, an incised bed, hydraulic geometry and a speed, then carved
//! into the region's heights texel by texel ([`RegionRivers::texel`]).
//!
//! **Agreement across regions (design §4.3).** Every output is a pure function of the
//! direction, the era's [`EraHydrology`], the field's terrain (`floor_at`, the coarse lattice
//! at the field's source level) and its detail keys (`key_at`). The region frame only decides
//! *which* segments are refined: the gather below takes every segment that can touch the
//! region together with everything those segments' outputs read, and each output is computed
//! from global quantities (lattice directions, coarse path lengths measured from the river's
//! mouth, pass beds), never from the frame. Two regions therefore agree bit for bit wherever
//! both refine a segment.
//!
//! The rules, which the tests pin (`C` = [`CORRIDOR_FRACTION`] × the lattice's mean spacing,
//! `L` = [`INCISION_WINDOW_M`], `w` and `d` from [`hydraulic_geometry`]):
//!
//! ```text
//! A segment is a river node and its down link (a lattice step, Task 3). Rivers with discharge
//!   below min_q are not refined; a segment whose down node is not refined is terminal.
//! m: a point's coarse path distance to its river's end (great-circle node-to-node lengths,
//!   summed from the mouth up). Sub-point k of K = ceil(len / subpoint) sits at t = k / K,
//!   m = m_down + (1 − t)·len.
//! Gather: R = refined segments whose coarse arc comes within
//!   half_size + V(w, 2·subpoint) + 1.5·max(w, w_down) + relax + 2·subpoint (relax below)
//!   of the region's square; D = the refined segments up to H(w) downstream of R (H the speed's
//!   half baseline below, w its node's width); then every refined segment upstream of R ∪ D
//!   whose end lies within L + H(w) of path above the start of an R or D segment.
//! Relax (interior minima only, Task 6 fix round 1): a river node → the lowest interior local
//!   minimum of floor_at on a 7 × 7 grid over ±C in its own north/east: a grid point with
//!   |i|, |j| ≤ 2 (off the border) strictly lower than both row neighbours (i ± 1) or both
//!   column neighbours (j ± 1) (ties: smaller i² + j², then grid index (j + 3)·7 + (i + 3),
//!   i east, j north); none: the node stays put. Ocean, lake and ice end nodes stay put.
//!   A node on one of today's burnt courses relaxes to its anchor instead
//!   ([`EraHydrology::anchor`], Task 11b fix round 2): the nearest point on its course, within
//!   [`TODAY_RIVER_ANCHOR_MAX_SPACINGS`] spacings, so a canyon narrower than the lattice keeps
//!   its river. The gather's relaxation reach is max(C√2, that bound) + max(C, H), H the
//!   joining paths' half-width.
//! Joining segment (Task 11e): a segment whose down node is a river node on one of today's
//!   courses (anchored) and whose own node is not follows the least-cost path over floor_at
//!   from its relaxed start to that anchor ([`super::join`]) in place of the corridor below;
//!   K counts the path's length, and m, B, τ and the rest follow as for any segment.
//!   Sub-point k (0 < k < K): the 13 samples at offsets ±C across the great circle between the
//!   relaxed ends. Follow the interior minimum nearest the last raw offset (|j| ≤ 5, strictly
//!   lower than samples j ± 1). Ties prefer the lower floor, then the right bank (negative).
//!   Start on the chord; where no interior minimum exists, hold the previous raw offset
//!   (2026-12-03: returning to the chord there jumped the course sideways and back).
//! Course line (2026-12-04): a segment whose node and down node (a river node, relaxed) both
//!   have anchors, where one of the era's mapped courses (today's and its past ones) runs from
//!   the first anchor to the second ([`timefly_core::hydrology::course_lines`]) and stays within
//!   H − COURSE_CORRIDOR_M of the great
//!   circle between them, follows that line instead of the corridor: K = ceil(line length /
//!   subpoint) points at equal steps along it, each moved across the line (its polyline
//!   segment's plane) onto the interior minimum nearest the last within ±COURSE_CORRIDOR_M
//!   (13 samples, the corridor's rule) where the floor's spacing is at most COURSE_CORRIDOR_M,
//!   except near a surveyed reach's centreline ([`timefly_core::hydrology::surveyed_reaches`]), where the
//!   point stays on the line (2026-12-09: the Seine moved onto the coarse valley floor ran
//!   south-east of the Eiffel Tower); then tapered at both ends, limited and smoothed as below. K counts the line's length, and
//!   m, B, τ and the rest follow as for any segment. Between anchors 10 km apart the corridor
//!   (±C about the chord) could not hold a meandering valley, so the river crossed the hills
//!   beside it: the Ohio below Portsmouth (38.67 N, 83.56 W) ran 3.7 km off its course, on
//!   ground 80 m over its level, once the pass seated it on the valley floor
//!   ([`timefly_core::hydrology::course_floor`]).
//!   Necks and crossings (2026-12-08): before the steps, a loop of the line whose neck is
//!   narrower than COURSE_CORRIDOR_M is cut at the neck: from each point kept, the farthest
//!   later point within COURSE_CORRIDOR_M whose path from it is longer than both 3 × that
//!   distance and 2 × COURSE_CORRIDOR_M. After the moves, a course that crosses itself has
//!   each loop cut out at its crossing (first crossings first), and the K + 1 points are laid
//!   again at equal steps along what is left. Both legs of a narrow loop fall in one search,
//!   and moves across a sharply turning line overtake each other, so the channel folded back
//!   over itself: a knot of loops, a parallel strand and blunt stubs in the Niger delta at
//!   100 years ago (4.59 N, 7.91 E), where the mapped line makes a 4 km out-and-back spur.
//!   Into a lake (2026-12-29): a last segment that starts on a surveyed reach follows the rest of
//!   its course ([`into_lake`]) in place of the chord to the lake's node.
//! Mapped channel (2026-12-23): a course line that runs into a channel drawn from its mapped
//!   banks ([`channels`]) takes steps of at most CHANNEL_SUBPOINT_M, its
//!   levels ease to the channel's at the ends, and between them the inner field keeps its bed
//!   and valley but draws none of its water.
//! Wobble (a plain, 2026-11-29): a segment that may reroute (below; so neither end is on one of
//!   today's courses) whose corridor holds no interior minimum at any sub-point takes the raw
//!   offsets a·sin(πt)·Σ w_i sin(2π·len·t / λ_i + φ_i) / Σ w_i instead, a =
//!   WOBBLE_AMPLITUDE_FRACTION × its node-to-node length, λ_i and w_i WOBBLE_WAVELENGTHS_M and
//!   WOBBLE_WEIGHTS, φ_i from a hash of its node; 0 at both ends. Without it, a river on a plain
//!   ran ruler-straight along its lattice link (the Panama shots, where two such links in one
//!   lattice column read as a channel across the isthmus). Next to an end whose node did not move (relaxed point ==
//!   lattice direction, or an unrelaxed ocean, lake or ice end), the raw offsets taper linearly
//!   to 0: sub-point k of the 3 nearest is scaled by k / 4 ((K − k) / 4 at the far end; the
//!   smaller weight where both apply). Offsets are then smoothed [1, 2, 1] / 4 with the end
//!   offsets 0.
//!   On a plain or a slope the minimum lies at the search's edge, and taking it sent each
//!   segment sideways out of its pinned node and back (hairpins); a real valley is an
//!   interior minimum.
//! Unresolved floor (2026-12-03): where the lattice behind floor_at is coarser than C (a deep
//!   era read from the PaleoDEM: about 28 km between nodes, C about 20 km on the 51 km lattice),
//!   floor_at is bilinear across the corridor and its interior minima are creases between cells.
//!   The corridor is not searched: every segment takes 0 offsets, so one that may reroute
//!   wobbles (above) instead of running ruler-straight with a kink at each crease (the owner's
//!   Arctic shots at 66 Ma). The caller passes the floor's spacing
//!   ([`RiverBuilder::with_floor_spacing_m`]); [`relaxed_centreline`] assumes a resolved floor.
//! Sidestep (2026-12-03): after the wobble and the taper, the raw offsets (ends 0) are limited
//!   so neighbouring sub-points differ by at most MAX_SIDESTEP_PER_M × the chord step: forward
//!   from the start, then backward from the end. A course never runs more across its chord
//!   than along it. On a plain whose interior minima are a fraction of a metre deep they come
//!   and go along the chord, and the course jumped up to 2C sideways within one sub-point and
//!   back: square loops, parallel channels and right-angled notches (the Gulf of Tonkin shots
//!   at 1 Ma, C = 20 km on the 51 km lattice).
//! Reroute (a deep cut): a segment that is not joining and has neither end on one of today's
//!   courses, whose corridor course (above) stands more than REROUTE_CUT_M over its pass bed B
//!   (lerped between its ends' beds by the sub-point's t) at some interior sub-point, searches
//!   the joining lattice between its relaxed ends with the climb measured from that lerped bed
//!   instead of the ends' floors, its centreline smoothed four times; the path replaces the
//!   corridor only where its own deepest cut is smaller. K counts the path's length.
//! Meander (R only): node values A = 1.5·w·(1 − smoothstep(MEANDER_FLAT_SLOPE, pass slope)),
//!   λ = 11·w, A = 0 if λ < 2 km; the pass slope is (bed − down bed) / len. A node's normal is
//!   left of the bisector of its outgoing chord and its main incoming one (largest discharge,
//!   ties lowest river index), between relaxed nodes. A terminal end takes its segment's start
//!   values and the normal left of its own chord. A, λ and the normal interpolate in t (node
//!   values exactly at t = 0 and 1); offset = A × fbm(key_at(p), λ, 2 octaves) along the
//!   normal at the relaxed point p. A surveyed reach keeps its own bends: A falls to 0 along it
//!   (2026-12-30: the Mississippi ran up to 250 m beside its mapped banks at New Orleans).
//! Head taper (2026-11-29): a segment's discharge at sub-point k is q_head + (q − q_head)·t,
//!   q its node's discharge and q_head what arrives at its head: q where a refined river
//!   flows in, else the sum of its unrefined upstream nodes' discharges (0 for a true source),
//!   capped at q; all of q for a lake's outflow (a node with no river upstream at or beside a
//!   lake's exit, [`leaves_lake`]), which leaves the lake at full width. A river therefore
//!   starts as a trickle rather than at its full width; w, d, the level and the speed below
//!   read that discharge. A segment's start uses q_head for its meander values, a terminal
//!   segment's end uses q.
//! Spring (2026-12-16): on a source's segment (no river node upstream, and not a lake's
//!   outflow: that water is the lake's, which stands no spring under the ground), the bed below
//!   (with or without the fine floor) is lifted by lift·u², u = (m − m_down) / len (1 at the
//!   head, 0 at the node), lift = max(0, floor_at(head) − SPRING_DEPTH_M − bed(head)), and
//!   capped at SPRING_DEPTH_M under the lowest floor of the segment's sub-points at or above
//!   m (never below the bed itself), so the water rises SPRING_DEPTH_M under the coarse floor
//!   at its head, never stands over the ground it has passed, and reaches the pass bed by the
//!   node. Still non-increasing downstream, and unchanged at the node, where the segment
//!   below takes over.
//! Headwaters (2026-12-16, with the fine floor only): a source (no river node upstream at all,
//!   and not a lake's outflow) draws a stream above its head, as the graph holds no node under 20 m³/s and the river
//!   otherwise began at full width mid-slope. Its length is at most Hack's L = 1.27·A^0.6 km (A
//!   the node's catchment, km²), capped at HEADWATER_MAX_M; the gather's reach and the head's
//!   fine floor term grow by it, and the source's segment carries its full discharge (q_head =
//!   q). It follows the valley that drains to the head, on the fine ground (the floor where
//!   unknown) sampled on a grid of subpoint_m/2 cells laid along the way up (away from the
//!   source's next sub-point), from HEADWATER_BACK_M below the head to L above it and
//!   max(L/3, HEADWATER_SIDE_MIN_M) to either side, its ground raised by
//!   HEADWATER_ROUGH_M·fbm(key_at, HEADWATER_ROUGH_WAVELENGTH_M) so flats do not drain in
//!   straight grid lines: each cell drains to the neighbour a
//!   priority flood from the grid's rim first reaches it from (pits and flats drain too), and
//!   counts the cells draining through it. The course starts at the cell within
//!   HEADWATER_START_M of the head, not below it, that most drains through, and climbs to the
//!   inflowing neighbour that most drains through while that drains at least
//!   HEADWATER_CHANNEL_AREA_M2 (its channel head). It ends there, at L, or on a lattice node of
//!   a lake or the sea; a head on one draws none. Greedy climbing (2026-12-16, first try)
//!   wandered up side slopes and over divides on noisy fine ground; the drainage lines follow
//!   the valleys.
//!   Its corners are then cut twice (Chaikin), it is resampled every subpoint_m/2 and wanders
//!   across itself by HEADWATER_BEND_M·fbm(key_at, HEADWATER_BEND_WAVELENGTH_M), eased in over
//!   HEADWATER_BEND_EASE_M above the head, and its ground is read again at the new points.
//!   Discharge falls by Hack's law, Q(ℓ) = q·((T − ℓ + c)/(T + c))^(1/0.6) for the traced
//!   length T, c = min(CHANNEL_HEAD_M, T/20); level = max(the least-squares fit to ground −
//!   SPRING_DEPTH_M that never rises downstream (pool adjacent violators), the head's level)
//!   (the running lowest ground carved trenches 5–27 m deep through every bump); bed = level +
//!   LEVEL_BELOW_BED·d, no lower than the bed below.
//!   Then, top first, it is cut below its lowest point within HEADWATER_CLEAR_M (plus the
//!   river's half-width) of another river's sub-point or of its own past HEADWATER_OWN_SKIP,
//!   then of the so-cut headwater of a larger source (more q, ties lower river index). It is a
//!   segment of its own just before its source's, with the head as its next point. Every input
//!   is a pure function of the era's data, so regions agree.
//! Bed: B(m) = the pass bed lerped along the segment (down bed + (bed − down bed) × clamped
//!   fraction), non-increasing downstream; s ⊕ L walks the global graph.
//!   τ(s') = max(floor_at(s'), B(s' ⊕ L)) at the relaxed sub-point.
//!   bed(x) = min(B(x), min τ(s') over sub-points s' upstream of or at x, on every branch,
//!            with m(x) ≥ m(s') − L).
//!   A segment ending in the ocean also falls to zero at its first submerged coarse sub-point.
//! Fine floor (water-fit Task 4, the inner field only): F = FINE_FLOOR_WINDOW_M. At each relaxed
//!   sub-point s', low(s') = the lowest fine ground (h0 on the 300 m grid) at s' and at
//!   ±max(w/2 + MEANDER_AMPLITUDE_PER_WIDTH·w, the channel's least drawn half-width) across its
//!   course (unknown anywhere: no term), and φ(s') = max(low(s'), B(s' ⊕ F)).
//!   bed(x) = min(the bed above, min φ(s') over sub-points s' upstream of or at x, on every
//!            branch, with m(x) ≥ m(s') − F); the window gathers F upstream.
//!   Only the terms in some window of a sub-point that can shape the region's texels (within
//!   fine_near_m of its square) are read; the rest stand at +∞, so far reaches of long segments
//!   (hundreds of km between nodes on small lattices) read no fine ground.
//!   The coarse plan's pass bed runs flat over lattice depressions a narrow valley cuts through,
//!   and its floor misses valleys the fine ground holds: without this the water stood up to tens
//!   of metres above both banks (the Ohio near Madison at 2,000 years ago, 40 m). A flat longer
//!   than F the window cannot see past; the river graph grades those (water-fit Task 9).
//! Fitted lakes (water-fit Task 4): a river ending in a lake the fine check lowered
//!   ([`super::lakefit`]) ends at its new level, and its down bed falls to it; one ending in a
//!   dropped lake ends at the height the basin drains to, with no receiving water (−∞).
//! Sea floor (2026-12-08): end is the level of the water the river ends in (0 for the ocean, a
//!   lake's fitted level, −∞ for a dropped lake's basin), so no level stands below it; the bed
//!   (and so the slope) is left as it is. The fine floor finds a delta's
//!   channel below the sea in the ground (the Mississippi at New Orleans), and the river stood
//!   8 m below the sea in a trench through the banks. Where the level is held so, the surface
//!   is flat (the backwater of the sea or lake): the speed reads a slope of 0, the slowest
//!   lowland speed, so the reach is silty. The bed's local steps had made the lower Mississippi
//!   run at 3 m/s, clear and deep, drawn near black.
//!   level = max(bed − LEVEL_BELOW_BED × d(Q at the sub-point, Head taper), end).
//!   slope(h) = (bed(x ⊖ h) − bed(x ⊕ h)) / span of the bed without the fine floor (the
//!   valley's gradient, not the steps the fine ground's pits leave), along the main branch
//!   upstream, clamped at a source or a terminal end.
//! Ledges (2026-12-31): the pass knows a river's bed only at its nodes, about 10 km apart, and
//!   lerps between them, so a river ran in a trench as deep as its falls for kilometres above them.
//!   At a listed falls ([`timefly_core::falls::made`]) on a segment's course the level stands
//!   no lower than the lip upstream and no higher than the foot downstream ([`ledges`]), within
//!   a few segments along the graph, comes down evenly to the lip from the node over it, and runs
//!   on from the foot no steeper than a rapid. Neither
//!   bound rises downstream, so the river still never does.
//! Speed (2026-12-21): rapid = smoothstep(RAPID_SLOPE, slope(500 m)); where it is 0 the speed is
//!   Manning's on slope(H), H = clamp(SPEED_SLOPE_HALF_PER_WIDTH·w, 500 m,
//!   SPEED_SLOPE_HALF_MAX_M) for the sub-point's width w (river_speed_on). The bed without the
//!   fine floor is the running lowest coarse floor upstream, a staircase: on a plain it runs
//!   flat, then drops a few metres where the course crosses lower ground. Over ±500 m one such
//!   step ran the Yellow River's old course past Xuzhou (1128–1855) at 3 m/s, clear water drawn
//!   near black in a silty river; over ±10 km it flows under 1.5 m/s.
//! Tangent (unit flow direction at a sub-point): a central difference of the meandered
//!   centreline between nodes; at a node, the node's own meander (its A, λ and normal held)
//!   evaluated one sub-point spacing either side along its travel bisector, so every segment
//!   meeting there gives the same bits; one-sided at a terminal end.
//! Early join (2026-12-05): a segment draws its sub-segments only up to where its course
//!   (the pre-meander points) first comes within ½·subpoint + MEANDER_AMPLITUDE_PER_WIDTH·w_o
//!   + ½·w of the course of a larger sibling o (same down segment; more discharge, ties lower
//!   river index), measured at each point and each sub-segment's midpoint: it stops at
//!   whichever end of that sub-segment lies nearer the sibling. Its level, bed and the rest
//!   are unchanged; only which sub-segments reach the texel test. Two streams meeting at one
//!   lattice node often run side by side for kilometres before it, and drew two channels and
//!   a loop where they crossed (the Fens near King's Lynn, 2026-12-04).
//! Loops (2027-01-01): the pass joins rivers at a lattice node, up to some kilometres from where
//!   they meet, and a river ran over the one it joins and on beside it to reach that node (the
//!   Allegheny past Pittsburgh's Point, 1.5 km up the Monongahela). It ends where it first
//!   crosses that river, which starts there if nothing else comes to it above
//!   ([`joins::cut_loops`]).
//! Meetings (2027-01-01): a texel shows one river alone, so where two meet the cells list both
//!   courses, and a tributary that stops early is led on to its river ([`joins`]).
//! Texel: candidates are the sub-segments within their valley half-width V = max(4w,
//!   w_eff/2 + 3·texel), w_eff = max(w, CHANNEL_MIN_TEXELS × texel), at great-circle distance
//!   d; level and speed lerp along the sub-segment, w and depth are its start's.
//!   flow = speed × the ends' tangents lerped along the sub-segment, projected at the texel
//!   and normalised: continuous along a river, across the switch between sub-segments and
//!   through nodes (the shader can flow-map it without tearing).
//!   The carve uses its own width c = max(w, CHANNEL_MIN_TEXELS × texel ×
//!   smoothstep(PAINTED_STREAM_W_M, w)) in place of w_eff below (a headwater's creek is
//!   painted by the terrain shader, not carved).
//!   cut(d) = level − depth·(1 − (2d / w_eff)²) in the channel (d ≤ w_eff / 2), else
//!     bank = level + BANK_FREEBOARD_M + VALLEY_WALL_SLOPE·(d − w_eff / 2), blended to h by
//!     smoothstep(V / 2, V, d); fade = 1 − that blend.
//!     In a canyon the ground holds already ([`surveyed_reaches::in_canyon`]) the bed is as wide,
//!     but V = w_eff/2 + CANYON_TEXELS·texel and the bank rises by CANYON_WALL_SLOPE: the walls
//!     stay the survey's, whatever the river carries.
//!   h' = min(h, min cut). The hit is the candidate with the largest ribbon w/2 − d (ties:
//!   lower river, then lower k). Outside every channel, where h' is above the receiving water,
//!   add max(0, hit.level + freeboard − h') × fade. In a channel on land above the receiving
//!   water, use the deepest intersecting channel bed even where the input terrain dips below it.
//! ```
//!
//! Why the level never rises downstream: B is non-increasing, and a term τ(s') leaves the
//! window only once m(x) < m(s') − L, where B(s' ⊕ L) ≥ B(x) already bounds it (φ(s') likewise
//! with F). The window and the walk compare the same `m` values, so this holds exactly in
//! floating point.

use std::collections::HashMap;
use std::f64::consts::SQRT_2;

use bevy_math::DVec3;

use super::detail::smoothstep;
use super::join::JoinGrid;
use super::lakefit::LakeFit;
use timefly_core::geo::RenderDir;
use timefly_core::hydrology::course_lines::course_lines_at;
use timefly_core::hydrology::params::{
    BANK_FREEBOARD_M, CHANNEL_MIN_TEXELS, CORRIDOR_FRACTION, CORRIDOR_SAMPLES, COURSE_CORRIDOR_M,
    FINE_FLOOR_WINDOW_M, INCISION_WINDOW_M, JOIN_PATH_HALF_WIDTH_FRACTION, LEVEL_BELOW_BED,
    LOWLAND_SPEED_MS, MANNING_N, MEANDER_AMPLITUDE_PER_WIDTH, MEANDER_FLAT_SLOPE,
    MEANDER_MIN_WAVELENGTH_M, MEANDER_WAVELENGTH_PER_WIDTH, NODE_SEARCH_GRID, RAPID_SLOPE,
    RAPID_SPEED_BASE_MS, RAPID_SPEED_GAIN_MS, REROUTE_CUT_M, TODAY_RIVER_ANCHOR_MAX_SPACINGS,
    VALLEY_HALF_WIDTH_PER_WIDTH, VALLEY_WALL_SLOPE, WOBBLE_AMPLITUDE_FRACTION,
    WOBBLE_WAVELENGTHS_M, WOBBLE_WEIGHTS,
};
use timefly_core::hydrology::surveyed_reaches;
use timefly_core::hydrology::{CubeLattice, Down, EraHydrology, HydroGraph, RiverNode};
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis, RegionFrame};
use timefly_core::region::noise::fbm;

use self::ledges::Ledges;

mod channels;
mod joins;
mod ledges;

/// Half the slope's baseline along the coarse path (m): the local slope, which decides a
/// rapid.
pub const SLOPE_HALF_M: f64 = 500.0;
/// Half the baseline (m) of the slope a lowland river's speed reads, per metre of its width
/// ([`speed_slope_half_m`]).
pub const SPEED_SLOPE_HALF_PER_WIDTH: f64 = 60.0;
/// The longest half baseline (m) of the slope a lowland river's speed reads: a river of about
/// 1,100 m³/s and more.
pub const SPEED_SLOPE_HALF_MAX_M: f64 = 10_000.0;

/// Half the baseline (m) of the slope a lowland river `w_m` wide flows by:
/// [`SPEED_SLOPE_HALF_PER_WIDTH`] × w, from [`SLOPE_HALF_M`] to [`SPEED_SLOPE_HALF_MAX_M`]. A
/// river's surface smooths its bed's steps over a backwater length that grows with its size,
/// so a big river reads the valley's fall over kilometres: over ±500 m, a 2 m step in the bed
/// along the Yellow River's old course past Xuzhou ran it at 3 m/s, clear and near black
/// (module docs, Speed).
pub fn speed_slope_half_m(w_m: f64) -> f64 {
    (SPEED_SLOPE_HALF_PER_WIDTH * w_m).clamp(SLOPE_HALF_M, SPEED_SLOPE_HALF_MAX_M)
}
/// A valley reaches this many texels past the channel's edge.
const VALLEY_TEXELS: f64 = 3.0;
/// How far below the coarse floor at its head a river's water rises (m): a source is a spring
/// in a shallow hollow. Its bed comes from the pass, the lowest ground in its 10 km lattice cell
/// (40–60 m below the ground at the head in the Cameroon and Morocco shots, 2026-12-16), so
/// without a lift the river began in a flat-floored slot 600 m wide with a wall at its end.
const SPRING_DEPTH_M: f64 = 2.0;
/// The longest headwater traced above a river's source (m; module docs, Headwaters). Its reads
/// lie within twice this of a gathered head, inside [`river_read_reach_m`]'s fine window.
const HEADWATER_MAX_M: f64 = 40_000.0;
/// Hack's law, L = HACK_KM · A^HACK_EXPONENT (km, km²; 1.4 mi per mi^1.2 in Hack's 1957 units):
/// a headwater's length from its catchment, and the area draining past a point along it.
const HACK_KM: f64 = 1.27;
const HACK_EXPONENT: f64 = 0.6;
/// How far above a headwater's top its channel head lies (m), at most a twentieth of the
/// headwater: the top still drains this much.
const CHANNEL_HEAD_M: f64 = 1_000.0;
/// A headwater's grid (module docs, Headwaters) reaches this far (m) below its head, and at
/// least HEADWATER_SIDE_MIN_M to either side.
const HEADWATER_BACK_M: f64 = 1_000.0;
const HEADWATER_SIDE_MIN_M: f64 = 2_000.0;
/// A headwater starts at the cell within this (m) of its head that most drains through: the
/// head often sits on the valley's bank, above its floor.
const HEADWATER_START_M: f64 = 750.0;
/// A headwater climbs while the cell above drains at least this (m²): its channel head.
const HEADWATER_CHANNEL_AREA_M2: f64 = 1.0e6;
/// A headwater's grid ground is raised by up to this (m) of noise on this wavelength (m):
/// enough to wind its course over flats, where the priority flood drains in straight grid
/// lines (the Morocco valley render, 2026-12-16), too little to move it out of a valley.
const HEADWATER_ROUGH_M: f64 = 3.0;
const HEADWATER_ROUGH_WAVELENGTH_M: f64 = 1_500.0;
const HEADWATER_ROUGH_SALT: u32 = 0x6C8E_9CF5;
/// The priority flood lifts each filled cell this far (m) over the one it drains to.
const HEADWATER_FILL_M: f64 = 1e-3;
/// A headwater's bends: its traced legs' corners are cut twice (Chaikin), it is resampled at
/// half the sub-point spacing, and it wanders across its course by up to this (m) on noise of
/// HEADWATER_BEND_WAVELENGTH_M, eased in over HEADWATER_BEND_EASE_M above the head. Without
/// them it ran in straight 500 m legs with sharp corners (the Morocco render, 2026-12-16).
const HEADWATER_BEND_M: f64 = 100.0;
const HEADWATER_BEND_WAVELENGTH_M: f64 = 1_200.0;
const HEADWATER_BEND_EASE_M: f64 = 1_000.0;
/// Creeks narrower than the first width (m) are painted, not carved; the trough reaches its
/// full CHANNEL_MIN_TEXELS by the second, a little under the narrowest river's (5·√20 ≈ 22 m).
/// A two-texel trough (586 m) under a 2 m headwater flattened its valley floor and walls into a
/// dark band many times wider than the water (the Morocco renders, 2026-12-16).
const PAINTED_STREAM_W_M: (f64, f64) = (8.0, 20.0);
/// A headwater stops short of other rivers by this (m) beyond their half-width.
const HEADWATER_CLEAR_M: f64 = 1_000.0;
/// A headwater stops short of its own river past this many of its first sub-points too.
const HEADWATER_OWN_SKIP: usize = 5;
/// The longest lattice step, in mean spacings: a diagonal at a face centre is 1.95.
const MAX_STEP_SPACINGS: f64 = 2.0;
/// The gather samples each coarse arc this often (m).
const GATHER_SAMPLE_M: f64 = 1000.0;
/// Distances measured in a region's local plane (azimuthal equidistant) exceed great-circle
/// ones by at most ρ / sin ρ: 1.3% at the apron's corners. Every frame-space test is widened by
/// this factor.
const LOCAL_SLACK: f64 = 1.02;
/// Units a node's relaxation costs (49 reads, about four sub-points' 13).
const NODE_UNITS: u32 = 4;
/// A joining path's search costs a unit per this many lattice points, beyond the unit per
/// column its floors take.
const JOIN_SEARCH_POINTS_PER_UNIT: usize = 16;
const MEANDER_SALT: u32 = 0x27D4_EB2F;

pub use timefly_core::hydrology::hydraulic_geometry;

/// `(speed, rapid)` for a channel `depth_m` deep on a bed `slope`. `rapid` is the smoothstep of
/// the slope over [`RAPID_SLOPE`]; where it is 0 the speed is Manning's
/// `depth^(2/3)·√slope / MANNING_N` clamped to the lowland range, elsewhere `3 + 3·rapid`.
pub fn river_speed_mps(depth_m: f32, slope: f32) -> (f32, f32) {
    river_speed_on(depth_m, slope, slope)
}

/// [`river_speed_mps`] with the rapid read from the `local` slope and a lowland speed from the
/// `reach`'s ([`speed_slope_half_m`]).
pub fn river_speed_on(depth_m: f32, local: f32, reach: f32) -> (f32, f32) {
    let rapid = smoothstep(RAPID_SLOPE[0], RAPID_SLOPE[1], f64::from(local).max(0.0));
    if rapid == 0.0 {
        let s = f64::from(reach).max(0.0);
        let v = f64::from(depth_m).max(0.0).powf(2.0 / 3.0) * s.sqrt() / MANNING_N;
        (
            v.clamp(LOWLAND_SPEED_MS[0], LOWLAND_SPEED_MS[1]) as f32,
            0.0,
        )
    } else {
        (
            (RAPID_SPEED_BASE_MS + RAPID_SPEED_GAIN_MS * rapid) as f32,
            rapid as f32,
        )
    }
}

/// The rapid weight a speed implies: `clamp((speed − 3) / 3, 0, 1)`, the inverse of
/// [`river_speed_mps`] in rapids. Mirrored by the water shader.
pub fn rapid_from_speed(speed_mps: f32) -> f32 {
    ((speed_mps - RAPID_SPEED_BASE_MS as f32) / RAPID_SPEED_GAIN_MS as f32).clamp(0.0, 1.0)
}

fn width_m(q_m3s: f32) -> f64 {
    f64::from(hydraulic_geometry(q_m3s).0)
}

/// A channel's valley half-width `V` at a texel size.
fn valley_half_width_m(w: f64, texel_m: f64) -> f64 {
    let w_eff = w.max(CHANNEL_MIN_TEXELS * texel_m);
    (VALLEY_HALF_WIDTH_PER_WIDTH * w).max(w_eff / 2.0 + VALLEY_TEXELS * texel_m)
}

/// How far (texels) past the channel's edge a river in a surveyed canyon cuts into its walls, and
/// how steeply they rise from it. By the plain rule the Churchill cut Bowdoin Canyon twice as wide
/// as it is, and filled out again in the year a power station took its water (2026-12-31).
const CANYON_TEXELS: f64 = 1.0;
const CANYON_WALL_SLOPE: f64 = 1.5;

/// A channel's valley half-width at a texel size, and how steeply its banks rise.
fn valley(w: f64, texel_m: f64, canyon: bool) -> (f64, f64) {
    if canyon {
        let w_eff = w.max(CHANNEL_MIN_TEXELS * texel_m);
        (w_eff / 2.0 + CANYON_TEXELS * texel_m, CANYON_WALL_SLOPE)
    } else {
        (valley_half_width_m(w, texel_m), VALLEY_WALL_SLOPE)
    }
}

/// The width a channel is carved into the texels (m): at least CHANNEL_MIN_TEXELS texels, so
/// the bilinear ground dips under the water, for a river; for a headwater's creek narrower
/// than [`PAINTED_STREAM_W_M`] the trough eases down to its own width, the ground is left as it
/// is and the terrain paints the stream (module docs, Texel).
fn channel_carve_width_m(w: f64, texel_m: f64) -> f64 {
    let trough = smoothstep(PAINTED_STREAM_W_M.0, PAINTED_STREAM_W_M.1, w);
    w.max(CHANNEL_MIN_TEXELS * texel_m * trough)
}

/// The relaxation corridor's half-width `C` on a lattice.
fn corridor_m(lattice: &CubeLattice) -> f64 {
    CORRIDOR_FRACTION * lattice.mean_spacing_m()
}

/// Whether a floor whose lattice nodes lie `floor_spacing_m` apart resolves valleys within the
/// corridor: its spacing is at most `C`. A coarser floor (a deep era's PaleoDEM, about 28 km
/// between nodes against a 20 km corridor) is bilinear across the corridor, so its only
/// interior minima are the creases between its cells and rounding.
pub fn floor_resolves_corridor(lattice: &CubeLattice, floor_spacing_m: f64) -> bool {
    floor_spacing_m <= corridor_m(lattice)
}

/// How far a segment's centreline and valley can reach from its coarse arc: the valley (texels
/// up to `2·subpoint`), the meanders, the relaxation and the sub-segment slack.
fn gather_reach_m(w: f64, w_down: f64, relax_m: f64, subpoint_m: f64) -> f64 {
    valley_half_width_m(w, 2.0 * subpoint_m)
        + MEANDER_AMPLITUDE_PER_WIDTH * w.max(w_down)
        + relax_m
        + 2.0 * subpoint_m
}

/// The farthest a [`RiverBuilder`] reads `floor_at` beyond its region's square (m, in the
/// frame's local metres): a segment gathered at the edge of its reach, its start node a lattice
/// step further, the incision window and the slope baseline above it, one more step for the
/// segment that straddles the window's end, and the relaxation around that segment. Rivers are
/// widest at [`MAX_CHANNEL_DISCHARGE_M3S`](timefly_core::hydrology::params::MAX_CHANNEL_DISCHARGE_M3S). About 239 km on the recent lattice at
/// [`SUBPOINT_M`](timefly_core::hydrology::params::SUBPOINT_M).
pub fn river_read_reach_m(lattice: &CubeLattice, subpoint_m: f64) -> f64 {
    let relax = relax_reach_m(lattice);
    let w = width_m(f32::MAX);
    let gather =
        gather_reach_m(w, w, relax, subpoint_m) * LOCAL_SLACK + 0.5 * GATHER_SAMPLE_M + 1.0;
    let step = MAX_STEP_SPACINGS * lattice.mean_spacing_m();
    LOCAL_SLACK * (gather + 2.0 * step + FINE_FLOOR_WINDOW_M + 2.0 * SPEED_SLOPE_HALF_MAX_M + relax)
}

/// How far beyond a region's inner field its river refinement reads the terrain (m), for
/// [`CoarseField::tiles_needed_with_margin`](timefly_core::region::coarse::CoarseField::tiles_needed_with_margin):
/// the farthest read ([`river_read_reach_m`] at
/// [`SUBPOINT_M`](timefly_core::hydrology::params::SUBPOINT_M)) plus
/// [`TILE_MARGIN_M`](timefly_core::region::tiles::TILE_MARGIN_M) for the coarse lattice's taps around
/// it. About 244 km on the recent lattice. Generation owns it: the reach is its rivers'.
pub fn river_tile_margin_m(lattice: &CubeLattice) -> f64 {
    timefly_core::region::tiles::TILE_MARGIN_M
        + river_read_reach_m(lattice, timefly_core::hydrology::params::SUBPOINT_M)
}

/// How far beyond its region's square (m, local) a relaxed sub-point can lie and still shape
/// one of its texels: the widest valley and its meanders, and the sub-segment it starts. Only
/// the windows of such sub-points need fine floor terms ([`RiverBuilder::fit_floors`]).
fn fine_near_m(subpoint_m: f64) -> f64 {
    let w = width_m(f32::MAX);
    LOCAL_SLACK * (gather_reach_m(w, w, 0.0, subpoint_m) + subpoint_m)
}

/// How far beyond its region's square the end of a river segment the region refines (or
/// reads past, for its speed's slope) can lie: the gather's reach for the widest river, the
/// segment's own length and the widest river's speed baseline. A lake that such a river ends in has a
/// footprint node this close ([`super::lakefit::lakes_near`]).
pub fn river_end_reach_m(lattice: &CubeLattice, subpoint_m: f64) -> f64 {
    let relax = relax_reach_m(lattice);
    let w = width_m(f32::MAX);
    LOCAL_SLACK
        * (LOCAL_SLACK * gather_reach_m(w, w, relax, subpoint_m)
            + MAX_STEP_SPACINGS * lattice.mean_spacing_m()
            + SPEED_SLOPE_HALF_MAX_M
            + GATHER_SAMPLE_M)
}

/// How far a relaxed point can lie from its coarse chord: a node moves at most `C√2` (the
/// search grid's corner) or, on one of today's burnt courses, to its anchor (at most
/// [`TODAY_RIVER_ANCHOR_MAX_SPACINGS`] spacings), and a sub-point's offset adds up to `C`, or
/// on a joining segment ([`super::join`]) up to the path's half-width `H`.
fn relax_reach_m(lattice: &CubeLattice) -> f64 {
    let corridor = corridor_m(lattice);
    let node = (corridor * SQRT_2).max(TODAY_RIVER_ANCHOR_MAX_SPACINGS * lattice.mean_spacing_m());
    node + corridor.max(join_half_m(lattice))
}

/// A joining path's half-width `H` on a lattice.
fn join_half_m(lattice: &CubeLattice) -> f64 {
    JOIN_PATH_HALF_WIDTH_FRACTION * lattice.mean_spacing_m()
}

/// Whether river node `n`'s segment joins a burnt course: its down node is a river node on one
/// of today's courses (anchored) and its own node is not (Task 11e).
fn is_joining(hydro: &EraHydrology, n: &RiverNode) -> bool {
    match n.down {
        Down::River(j) => {
            hydro
                .anchor(hydro.rivers.nodes()[j as usize].node)
                .is_some()
                && hydro.anchor(n.node).is_none()
        }
        _ => false,
    }
}

/// Whether segment `n` is rerouted when its corridor cuts deep ([`REROUTE_CUT_M`]): it is no
/// joining segment and neither end is on one of today's burnt courses (they keep their anchors).
fn may_reroute(hydro: &EraHydrology, n: &RiverNode) -> bool {
    if is_joining(hydro, n) || hydro.anchor(n.node).is_some() {
        return false;
    }
    match n.down {
        Down::River(j) => hydro
            .anchor(hydro.rivers.nodes()[j as usize].node)
            .is_none(),
        _ => true,
    }
}

/// Segment `river`'s pass beds `[at its node, at its down node]`: `B` at `t = 0` and `t = 1`.
fn end_beds(hydro: &EraHydrology, river: u32) -> [f64; 2] {
    [
        f64::from(hydro.rivers.nodes()[river as usize].bed_m),
        f64::from(hydro.rivers.down_bed_m(river)),
    ]
}

/// The deepest cut of a course of `K + 1` points: the most any interior point's floor (finite)
/// stands over the pass bed lerped between `beds` at its `t`, or −∞.
fn max_cut(floors: &[f64], k_max: u32, beds: [f64; 2]) -> f64 {
    (1..k_max)
        .filter_map(|k| {
            let f = floors[k as usize];
            let bed = beds[0] + (beds[1] - beds[0]) * t_of(k, k_max);
            f.is_finite().then_some(f - bed)
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

/// A river node relaxed for the refinement: to its anchor on one of today's burnt courses
/// ([`EraHydrology::anchor`]), otherwise onto the valley floor ([`relax_node`]).
fn relax_river_node(
    hydro: &EraHydrology,
    node: u32,
    floor_at: &impl Fn(RenderDir) -> f64,
) -> DVec3 {
    match hydro.anchor(node) {
        Some(a) => a,
        None => relax_node(&hydro.lattice, node, floor_at),
    }
}

fn angle(a: DVec3, b: DVec3) -> f64 {
    a.cross(b).length().atan2(a.dot(b))
}

/// `p` moved `dist_m` along the unit tangent `dir`, on the sphere. Exactly `p` for 0.
pub(super) fn offset_point(p: DVec3, dir: DVec3, dist_m: f64) -> DVec3 {
    if dist_m == 0.0 {
        return p;
    }
    let a = dist_m / EARTH_RADIUS_M;
    (p * a.cos() + dir * a.sin()).normalize()
}

/// The unit tangent at `p` toward `q`, if they differ.
fn tangent_toward(p: DVec3, q: DVec3) -> Option<DVec3> {
    let t = q - p * p.dot(q);
    let l = t.length();
    (l > 1e-15).then(|| t / l)
}

/// NaN never wins a lowest-floor search.
fn clean(f: f64) -> f64 {
    if f.is_nan() { f64::INFINITY } else { f }
}

/// What arrives at river node `i`'s head (module docs, Head taper): all of its discharge where
/// a river refined at `min_q` flows in, it draws a headwater (module docs, Headwaters) or it is
/// a lake's outflow (`exits`, [`head_kind`]), else its unrefined upstream nodes' sum, capped
/// at its discharge.
fn head_discharge(hydro: &EraHydrology, i: u32, min_q: f32, exits: &[u32], headwater: bool) -> f32 {
    let nodes = hydro.rivers.nodes();
    let n = &nodes[i as usize];
    let ups = hydro.rivers.upstream(i);
    let full = headwater
        || head_kind(hydro, exits, i) == Some(true)
        || ups
            .iter()
            .any(|&u| nodes[u as usize].discharge_m3s >= min_q || nodes[u as usize].node == n.node);
    if full {
        n.discharge_m3s
    } else {
        ups.iter()
            .map(|&u| nodes[u as usize].discharge_m3s)
            .sum::<f32>()
            .min(n.discharge_m3s)
    }
}

/// The lattice nodes where a lake's outflow leaves it ([`Lake::exit`](timefly_core::hydrology::Lake)),
/// of every lake with an outflow, sorted.
fn lake_exits(hydro: &EraHydrology) -> Vec<u32> {
    let mut exits: Vec<u32> = (hydro.lakes.iter())
        .filter(|l| l.outflow_m3s > 0.0)
        .map(|l| l.exit)
        .collect();
    exits.sort_unstable();
    exits.dedup();
    exits
}

/// Whether river node `i`, with no river node upstream, is a lake's outflow rather than a
/// source: it stands at or beside a lake's exit (`exits`, [`lake_exits`]), the rule the globe's
/// chains start a lake's outflow on its shore by. Its water is the lake's, so it rises as no
/// spring and draws no headwater (module docs, Spring and Headwaters). The Uruguay below Salto
/// Grande's lattice outlet (2026-12-16 bug shot) climbed 650 m onto the bank as a headwater
/// and stood 0.7 m over the reservoir, a raised slab ringed by its gallery.
fn leaves_lake(hydro: &EraHydrology, exits: &[u32], i: u32) -> bool {
    let v = hydro.rivers.nodes()[i as usize].node;
    std::iter::once(Some(v))
        .chain(hydro.lattice.neighbours(v))
        .flatten()
        .any(|u| exits.binary_search(&u).is_ok())
}

/// Whether river node `i` has no river node upstream: a source, or a lake's outflow
/// ([`leaves_lake`]); `Some(true)` for the outflow, `Some(false)` for a source.
fn head_kind(hydro: &EraHydrology, exits: &[u32], i: u32) -> Option<bool> {
    hydro
        .rivers
        .upstream(i)
        .is_empty()
        .then(|| leaves_lake(hydro, exits, i))
}

/// The length of the headwater river node `i` draws (m; module docs, Headwaters): a source's,
/// with the fine floor (`fine`) only; 0 for every other node.
fn headwater_of(hydro: &EraHydrology, exits: &[u32], fine: bool, i: u32) -> f64 {
    if fine && head_kind(hydro, exits, i) == Some(false) {
        headwater_len_m(hydro.rivers.nodes()[i as usize].area_km2)
    } else {
        0.0
    }
}

/// The length of the headwater above a source draining `area_km2` (m): Hack's law, at most
/// [`HEADWATER_MAX_M`] (module docs, Headwaters).
fn headwater_len_m(area_km2: f32) -> f64 {
    (HACK_KM * 1_000.0 * f64::from(area_km2).max(0.0).powf(HACK_EXPONENT)).min(HEADWATER_MAX_M)
}

/// A headwater being traced up the valley that drains to `head` (module docs, Headwaters), on a
/// grid of `cell_m` squares laid along `up` (unit, tangent at `head`): from
/// [`HEADWATER_BACK_M`] below the head to `max_m` plus that above it, and
/// max(`max_m`/3, [`HEADWATER_SIDE_MIN_M`]) to either side, its ground raised by a roughness (so
/// flats do not drain in straight grid lines). Each cell drains to the neighbour
/// a priority flood from the grid's rim first reaches it from (so pits and flats drain too),
/// and counts the cells draining through it. The course ([`Self::course`]) starts at the cell
/// within [`HEADWATER_START_M`] of the head, not below it, that most drains through, then climbs
/// to the neighbour draining into it that most drains through (ties: the lower cell index) while
/// that drains at least [`HEADWATER_CHANNEL_AREA_M2`], for at most `max_m`.
///
/// A long one has 18,000 cells, so [`Self::step`] reads and floods them a few at a time.
#[derive(Clone)]
struct HeadwaterGrid {
    head: DVec3,
    up: DVec3,
    side: DVec3,
    cell_m: f64,
    max_m: f64,
    /// Rows below the head, and columns to either side of it.
    back: usize,
    half: usize,
    rows: usize,
    cols: usize,
    height: Vec<f64>,
    down: Vec<u32>,
    seen: Vec<bool>,
    order: Vec<u32>,
    queue: std::collections::BinaryHeap<Lowest>,
}

impl HeadwaterGrid {
    /// The rows and columns of the grid of a headwater of at most `max_m`.
    fn size(cell_m: f64, max_m: f64) -> (usize, usize) {
        let back = (HEADWATER_BACK_M / cell_m).ceil() as usize;
        let half = ((max_m / 3.0).max(HEADWATER_SIDE_MIN_M) / cell_m).ceil() as usize;
        (
            back + (max_m / cell_m).ceil() as usize + back + 1,
            2 * half + 1,
        )
    }

    fn new(head: DVec3, up: DVec3, cell_m: f64, max_m: f64) -> Self {
        let back = (HEADWATER_BACK_M / cell_m).ceil() as usize;
        let (rows, cols) = Self::size(cell_m, max_m);
        let half = cols / 2;
        let n = rows * cols;
        HeadwaterGrid {
            head,
            up,
            side: head.cross(up).normalize_or_zero(),
            cell_m,
            max_m,
            back,
            half,
            rows,
            cols,
            height: Vec::with_capacity(n),
            down: vec![u32::MAX; n],
            seen: vec![false; n],
            order: Vec::with_capacity(n),
            queue: std::collections::BinaryHeap::new(),
        }
    }

    /// The centres of the cells on its rim.
    fn rim(&self) -> Vec<RenderDir> {
        let (rows, cols) = (self.rows, self.cols);
        let across = (0..cols).flat_map(|c| [c, (rows - 1) * cols + c]);
        let along = (0..rows).flat_map(|r| [r * cols, r * cols + cols - 1]);
        across.chain(along).map(|k| RenderDir(self.at(k))).collect()
    }

    /// Units of work done on it: a read and a flood for each cell.
    fn units(&self) -> usize {
        self.height.len() + self.order.len()
    }

    /// The centre of cell `k`.
    fn at(&self, k: usize) -> DVec3 {
        let a = (k / self.cols) as f64 - self.back as f64;
        let s = (k % self.cols) as f64 - self.half as f64;
        (self.head + (self.up * a + self.side * s) * (self.cell_m / EARTH_RADIUS_M)).normalize()
    }

    fn neighbours(&self, k: usize) -> impl Iterator<Item = usize> + use<> {
        let (rows, cols) = (self.rows, self.cols);
        let (r, c) = ((k / cols) as isize, (k % cols) as isize);
        (-1isize..=1)
            .flat_map(move |dr| (-1isize..=1).map(move |dc| (r + dr, c + dc)))
            .filter(move |&(y, x)| {
                (y, x) != (r, c) && y >= 0 && x >= 0 && (y as usize) < rows && (x as usize) < cols
            })
            .map(move |(y, x)| y as usize * cols + x as usize)
    }

    /// Reads or floods at most `budget` cells, one unit each, taken from it; true once every
    /// cell is drained.
    fn step(
        &mut self,
        ground: &mut impl FnMut(DVec3) -> f64,
        rough: &impl Fn(DVec3) -> f64,
        budget: &mut u32,
    ) -> bool {
        let (rows, cols) = (self.rows, self.cols);
        let n = rows * cols;
        while *budget > 0 && self.height.len() < n {
            let k = self.height.len();
            let p = self.at(k);
            self.height.push(clean(ground(p)) + rough(p));
            let (r, c) = (k / cols, k % cols);
            if r == 0 || c == 0 || r + 1 == rows || c + 1 == cols {
                self.seen[k] = true;
                self.queue.push(Lowest(self.height[k], k as u32));
            }
            *budget -= 1;
        }
        if self.height.len() < n {
            return false;
        }
        // Priority flood from the rim, lowest first: each cell drains to the one it is reached
        // from.
        while *budget > 0 {
            let Some(Lowest(h, k)) = self.queue.pop() else {
                break;
            };
            self.order.push(k);
            for j in self.neighbours(k as usize) {
                if !self.seen[j] {
                    self.seen[j] = true;
                    self.down[j] = k;
                    let water = self.height[j].max(h + HEADWATER_FILL_M);
                    self.queue.push(Lowest(water, j as u32));
                }
            }
            *budget -= 1;
        }
        self.queue.is_empty()
    }

    /// The course of a drained grid, ending on the first point `stop` holds (a lake or the
    /// sea): cell centres above the head, from the head up; empty where nothing drains there.
    fn course(&self, stop: &impl Fn(DVec3) -> bool) -> Vec<DVec3> {
        let (cell_m, back, half, cols) = (self.cell_m, self.back, self.half, self.cols);
        let n = self.rows * cols;
        let mut drains = vec![1u32; n];
        for &k in self.order.iter().rev() {
            if let Some(&d) = self.down.get(k as usize).filter(|&&d| d != u32::MAX) {
                drains[d as usize] += drains[k as usize];
            }
        }
        // Each cell's largest inflow.
        let mut inflow = vec![u32::MAX; n];
        for (k, &d) in self.down.iter().enumerate() {
            if d == u32::MAX {
                continue;
            }
            let best = &mut inflow[d as usize];
            if *best == u32::MAX || drains[k] > drains[*best as usize] {
                *best = k as u32;
            }
        }
        let channel = (HEADWATER_CHANNEL_AREA_M2 / (cell_m * cell_m)).ceil() as u32;
        let head_k = back * cols + half;
        let reach = (HEADWATER_START_M / cell_m).floor() as usize;
        let Some(start) = (back..=(back + reach).min(self.rows - 1))
            .flat_map(|r| {
                (half.saturating_sub(reach)..=(half + reach).min(cols - 1))
                    .map(move |c| r * cols + c)
            })
            .filter(|&k| self.at(k).distance(self.head) * EARTH_RADIUS_M <= HEADWATER_START_M)
            .max_by(|&a, &b| drains[a].cmp(&drains[b]).then(b.cmp(&a)))
        else {
            return Vec::new();
        };
        let mut course = Vec::new();
        let (mut k, mut length) = (start, 0.0);
        let mut last = self.head;
        loop {
            if k != head_k {
                let p = self.at(k);
                length += last.distance(p) * EARTH_RADIUS_M;
                if length > self.max_m * (1.0 + 1e-9) {
                    break;
                }
                course.push(p);
                last = p;
                if stop(p) {
                    break;
                }
            }
            let next = inflow[k];
            if next == u32::MAX || drains[next as usize] < channel {
                break;
            }
            k = next as usize;
        }
        course
    }
}

/// A grid cell in a priority flood: the lowest height pops first, then the lower index.
#[derive(Clone, PartialEq)]
struct Lowest(f64, u32);

impl Eq for Lowest {}

impl PartialOrd for Lowest {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Lowest {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

/// `course` (points above `head`, the first a step above it) with its corners cut twice, resampled
/// every `spacing_m` from the head and wandering across itself (module docs, Headwaters;
/// [`HEADWATER_BEND_M`]): the points above the head, the first `spacing_m` along.
fn bend_course(
    head: DVec3,
    course: &[DVec3],
    spacing_m: f64,
    key_at: &impl Fn(RenderDir) -> (DVec3, u32),
) -> Vec<DVec3> {
    let mut line: Vec<DVec3> = std::iter::once(head)
        .chain(course.iter().copied())
        .collect();
    for _ in 0..2 {
        if line.len() < 3 {
            break;
        }
        // Each inner corner gives way to points a quarter along its legs; the ends stay.
        let n = line.len();
        let mut cut = vec![line[0]];
        for (i, pair) in line.windows(2).enumerate() {
            if i > 0 {
                cut.push((pair[0] * 0.75 + pair[1] * 0.25).normalize());
            }
            if i + 2 < n {
                cut.push((pair[0] * 0.25 + pair[1] * 0.75).normalize());
            }
        }
        cut.push(line[n - 1]);
        line = cut;
    }
    // Resample by arc length from the head.
    let mut even: Vec<DVec3> = Vec::new();
    let mut want = spacing_m;
    let mut walked = 0.0;
    for pair in line.windows(2) {
        let len = pair[0].angle_between(pair[1]) * EARTH_RADIUS_M;
        while len > 0.0 && want <= walked + len {
            even.push(chord_point(pair[0], pair[1], (want - walked) / len));
            want += spacing_m;
        }
        walked += len;
    }
    let end = *line.last().expect("a course");
    if even
        .last()
        .is_none_or(|&p| p.angle_between(end) * EARTH_RADIUS_M > 0.25 * spacing_m)
    {
        even.push(end);
    }
    let dirs: Vec<DVec3> = std::iter::once(head).chain(even.iter().copied()).collect();
    (1..dirs.len())
        .map(|k| {
            let p = dirs[k];
            let t = dirs[(k + 1).min(dirs.len() - 1)] - dirs[k - 1];
            let ease = smoothstep(0.0, HEADWATER_BEND_EASE_M, k as f64 * spacing_m);
            meander_point(
                p,
                HEADWATER_BEND_M * ease,
                HEADWATER_BEND_WAVELENGTH_M,
                p.cross(t),
                key_at,
            )
        })
        .collect()
}

/// A headwater's sub-points, top first, from its `course` above `head` (each point with its
/// ground, the first a step above the head) (module docs, Headwaters): discharge `q` at the
/// head falling by Hack's law to the channel head ([`CHANNEL_HEAD_M`]) above the top; the level
/// [`SPRING_DEPTH_M`] under the ground's least-squares fit that never rises downstream, never
/// below the head's; the bed no lower than the head's.
fn headwater_points(
    course: &[(DVec3, f64)],
    head: &SubPoint,
    q: f32,
    step_m: f64,
    floor_at: &impl Fn(RenderDir) -> f64,
) -> Vec<SubPoint> {
    let n = course.len();
    let total = n as f64 * step_m;
    let h0 = f64::from(head.level_m);
    // A short headwater still narrows to a creek at its top.
    let channel_head = CHANNEL_HEAD_M.min(total / 20.0);
    // The ground's closest fit that never rises downstream: neither a trench through every bump
    // nor a pit's floor held all the way down (pits and bumps of the fine ground split evenly).
    let levels: Vec<f64> = rising_fit(course.iter().map(|c| c.1 - SPRING_DEPTH_M))
        .into_iter()
        .map(|l| l.max(h0))
        .collect();
    let level = |j: isize| -> f64 {
        if j < 0 {
            h0
        } else {
            levels[(j as usize).min(n - 1)]
        }
    };
    let mut bed = f64::from(head.bed_m);
    let mut points: Vec<SubPoint> = Vec::with_capacity(n);
    for j in 0..n {
        let from_head = (j + 1) as f64 * step_m;
        let share = (total - from_head + channel_head) / (total + channel_head);
        let (w, d) = hydraulic_geometry((f64::from(q) * share.powf(1.0 / HACK_EXPONENT)) as f32);
        bed = bed.max(levels[j] + LEVEL_BELOW_BED * f64::from(d));
        let (above, below) = ((j + 1).min(n - 1) as isize, j as isize - 1);
        let slope = (level(above) - level(below)) / ((above - below) as f64 * step_m);
        let (speed, rapid) = river_speed_mps(d, slope as f32);
        let dir = course[j].0;
        points.push(SubPoint {
            dir,
            coarse_m: floor_at(RenderDir(dir)),
            bed_m: bed as f32,
            level_m: levels[j] as f32,
            half_width_m: w / 2.0,
            depth_m: d,
            speed_mps: speed,
            rapid,
            tangent: DVec3::ZERO,
            river: head.river,
            k: 0,
        });
    }
    points.reverse();
    // Flow runs down the course: central differences, one-sided at the top, toward the head
    // at the last.
    let dirs: Vec<DVec3> = points.iter().map(|p| p.dir).chain([head.dir]).collect();
    for k in 0..n {
        let t = dirs[k + 1] - dirs[k.saturating_sub(1)];
        let p = dirs[k];
        points[k].tangent = (t - p * p.dot(t)).normalize_or_zero();
    }
    points
}

/// The least-squares fit to `values` that never falls from one to the next (pool adjacent
/// violators): runs that fall are replaced by their mean.
fn rising_fit(values: impl Iterator<Item = f64>) -> Vec<f64> {
    // (mean, count) per pooled run.
    let mut runs: Vec<(f64, usize)> = Vec::new();
    for v in values {
        let (mut mean, mut count) = (v, 1usize);
        while let Some(&(m, c)) = runs.last() {
            if m <= mean {
                break;
            }
            runs.pop();
            mean = (m * c as f64 + mean * count as f64) / (c + count) as f64;
            count += c;
        }
        runs.push((mean, count));
    }
    runs.into_iter()
        .flat_map(|(m, c)| std::iter::repeat_n(m, c))
        .collect()
}

fn t_of(k: u32, k_max: u32) -> f64 {
    f64::from(k) / f64::from(k_max)
}

fn sub_count(len_m: f64, subpoint_m: f64) -> u32 {
    (len_m / subpoint_m).ceil().max(1.0) as u32
}

/// The point at `t` on the great circle from `p0` to `p1` (the ends exactly).
pub(super) fn chord_point(p0: DVec3, p1: DVec3, t: f64) -> DVec3 {
    if t == 0.0 {
        p0
    } else if t == 1.0 {
        p1
    } else {
        (p0 * (1.0 - t) + p1 * t).normalize()
    }
}

/// The unit normal of the chord's plane (left of travel); the coarse chord's if the relaxed
/// ends coincide.
fn chord_normal(p0: DVec3, p1: DVec3, c0: DVec3, c1: DVec3) -> DVec3 {
    let n = p0.cross(p1);
    if n.length() > 1e-12 {
        n.normalize()
    } else {
        c0.cross(c1).normalize()
    }
}

/// The unit tangent at `c` across the chord, toward its left bank.
pub(super) fn across(c: DVec3, normal: DVec3) -> DVec3 {
    (normal - c * c.dot(normal)).normalize()
}

fn end_node(n: &RiverNode, nodes: &[RiverNode]) -> u32 {
    match n.down {
        Down::River(j) => nodes[j as usize].node,
        Down::Ocean(v) | Down::Lake(_, v) | Down::Ice(v) | Down::Sink(v) => v,
    }
}

/// A river node relaxed onto the valley floor: the lowest interior local minimum of
/// `floor_at` on a 7 × 7 grid over `±C` in the node's own north and east (ties: smaller
/// offset, then grid index). A grid point is one when it is off the grid's border and strictly
/// lower than both its neighbours along its row (east-west) or along its column (north-south):
/// a valley floor falls downstream, so it is never lower than all eight neighbours, but it is
/// lower than both of its neighbours across the valley. With none (a plain, a slope), the node
/// stays put.
pub fn relax_node(lattice: &CubeLattice, node: u32, floor_at: &impl Fn(RenderDir) -> f64) -> DVec3 {
    let p = lattice.dir(node).0;
    let basis = RegionFrame {
        center: RenderDir(p),
    }
    .basis();
    let half = (NODE_SEARCH_GRID / 2) as i32;
    let side = NODE_SEARCH_GRID as i32;
    let step = corridor_m(lattice) / f64::from(half);
    let grid: Vec<(f64, DVec3)> = (-half..=half)
        .flat_map(|j| (-half..=half).map(move |i| (i, j)))
        .map(|(i, j)| {
            let d = basis
                .local_to_dir(f64::from(i) * step, -f64::from(j) * step)
                .0;
            (clean(floor_at(RenderDir(d))), d)
        })
        .collect();
    let at = |i: i32, j: i32| grid[((j + half) * side + (i + half)) as usize].0;
    let mut best = (f64::INFINITY, i32::MAX, i32::MAX, p);
    for j in 1 - half..half {
        for i in 1 - half..half {
            let f = at(i, j);
            let minimum =
                (f < at(i - 1, j) && f < at(i + 1, j)) || (f < at(i, j - 1) && f < at(i, j + 1));
            let index = (j + half) * side + (i + half);
            let r2 = i * i + j * j;
            if minimum && (f, r2, index) < (best.0, best.1, best.2) {
                best = (f, r2, index, grid[index as usize].1);
            }
        }
    }
    best.3
}

/// The raw corridor offset at chord point `c`: the interior minimum nearest the previous
/// offset. Ties prefer the lower floor, then the negative side. A minimum must lie
/// strictly below both neighbours. Returns its offset or `None` when there is none (the course
/// holds its previous offset there; a segment with none at any sub-point lies on a plain and
/// wobbles, [`wobble_offsets`]).
fn raw_offset(
    c: DVec3,
    normal: DVec3,
    corridor: f64,
    previous: f64,
    floor_at: &impl Fn(RenderDir) -> f64,
) -> Option<f64> {
    let dir = across(c, normal);
    let half = (CORRIDOR_SAMPLES / 2) as i32;
    let offset = |j: i32| f64::from(j) * corridor / f64::from(half);
    let f: Vec<f64> = (-half..=half)
        .map(|j| clean(floor_at(RenderDir(offset_point(c, dir, offset(j))))))
        .collect();
    let at = |j: i32| f[(j + half) as usize];
    let mut best: Option<(f64, f64, f64)> = None;
    for j in 1 - half..half {
        let key = ((offset(j) - previous).abs(), at(j), offset(j));
        let better = best.is_none_or(|b| key < b);
        if at(j) < at(j - 1) && at(j) < at(j + 1) && better {
            best = Some(key);
        }
    }
    best.map(|b| b.2)
}

/// SplitMix64: a well-mixed 64-bit hash of `x`.
fn split_mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The raw offsets `0..=K` of a segment on a plain (module docs, Wobble): from node `start`
/// along a chord `len_m` long, `a · sin(πt) · Σ w_i sin(2π len t / λ_i + φ_i) / Σ w_i` with
/// `a` = [`WOBBLE_AMPLITUDE_FRACTION`] × `len_m` and phases from a hash of `start`, so every
/// region gets the same course. Both ends are exactly 0.
fn wobble_offsets(start: u32, len_m: f64, k_max: u32) -> Vec<f64> {
    use std::f64::consts::{PI, TAU};
    let amplitude = WOBBLE_AMPLITUDE_FRACTION * len_m;
    let total: f64 = WOBBLE_WEIGHTS.iter().sum();
    let phase = |i: u64| {
        let h = split_mix((u64::from(start) << 8) | i);
        (h >> 11) as f64 / (1u64 << 53) as f64 * TAU
    };
    (0..=k_max)
        .map(|k| {
            if k == 0 || k == k_max {
                return 0.0;
            }
            let t = t_of(k, k_max);
            let sum: f64 = WOBBLE_WAVELENGTHS_M
                .iter()
                .zip(WOBBLE_WEIGHTS)
                .enumerate()
                .map(|(i, (&l, w))| w * (TAU * len_m * t / l + phase(i as u64)).sin())
                .sum();
            amplitude * (PI * t).sin() * sum / total
        })
        .collect()
}

/// Sub-points next to an end whose node did not move over which the raw offsets taper to 0.
const TAPER_SUBPOINTS: u32 = 3;

/// Tapers the raw offsets `0..=K` linearly to 0 over the [`TAPER_SUBPOINTS`] sub-points next
/// to each pinned end (a node that did not move): sub-point `k` of the first `TAPER_SUBPOINTS`
/// is scaled by `k / (TAPER_SUBPOINTS + 1)`, likewise `K − k` at the far end, the smaller weight
/// where both apply. A valley beside a pinned node is then entered gradually instead of in one
/// smoothed sideways leg (Task 6 fix round 2).
fn taper(raw: &mut [f64], start_pinned: bool, end_pinned: bool) {
    let k_max = raw.len() - 1;
    let span = f64::from(TAPER_SUBPOINTS + 1);
    for (k, r) in raw.iter_mut().enumerate() {
        let mut w: f64 = 1.0;
        if start_pinned {
            w = w.min(k as f64 / span);
        }
        if end_pinned {
            w = w.min((k_max - k) as f64 / span);
        }
        if w < 1.0 {
            *r *= w;
        }
    }
}

/// The most a course's raw offset may change between neighbouring sub-points, per metre of
/// chord between them (module docs, Sidestep): 1, so a course never runs more across its chord
/// than along it.
const MAX_SIDESTEP_PER_M: f64 = 1.0;

/// Limits the raw offsets `0..=K` (ends 0) so neighbours differ by at most `max_step` (module
/// docs, Sidestep): forward from the start, each offset is held within `max_step` of the one
/// before, then backward from the end within `max_step` of the one after. The backward pass
/// keeps every forward bound, so no step exceeds `max_step` (up to rounding) and the ends stay 0.
fn limit_sidesteps(raw: &mut [f64], max_step: f64) {
    limit_sidesteps_held(raw, max_step, &[]);
}

/// [`limit_sidesteps`] with the sub-points `held` (by index; missing ones are not) kept at 0
/// (a surveyed reach): the offsets beside them step down to meet them.
fn limit_sidesteps_held(raw: &mut [f64], max_step: f64, held: &[bool]) {
    let k_max = raw.len() - 1;
    let held = |k: usize| held.get(k).copied().unwrap_or(false);
    for k in 1..=k_max {
        let previous = raw[k - 1];
        raw[k] = if held(k) {
            0.0
        } else {
            raw[k].clamp(previous - max_step, previous + max_step)
        };
    }
    raw[k_max] = 0.0;
    for k in (1..k_max).rev() {
        let next = raw[k + 1];
        raw[k] = if held(k) {
            0.0
        } else {
            raw[k].clamp(next - max_step, next + max_step)
        };
    }
}

/// The largest raw offset change between neighbouring sub-points of a chord from `p0` to `p1`
/// split in `k_max` steps ([`MAX_SIDESTEP_PER_M`]).
fn max_sidestep_m(p0: DVec3, p1: DVec3, k_max: u32) -> f64 {
    MAX_SIDESTEP_PER_M * angle(p0, p1) * EARTH_RADIUS_M / f64::from(k_max.max(1))
}

/// The relaxed points `0..=K` from the raw offsets (ends 0): smoothed [1, 2, 1] / 4.
fn smoothed_points(p0: DVec3, p1: DVec3, normal: DVec3, raw: &[f64]) -> Vec<DVec3> {
    let k_max = (raw.len() - 1) as u32;
    (0..=k_max)
        .map(|k| {
            if k == 0 {
                return p0;
            }
            if k == k_max {
                return p1;
            }
            let i = k as usize;
            let s = (raw[i - 1] + 2.0 * raw[i] + raw[i + 1]) * 0.25;
            let c = chord_point(p0, p1, t_of(k, k_max));
            offset_point(c, across(c, normal), s)
        })
        .collect()
}

/// The relaxed, pre-meander centreline of river segment `river` (river node `river` to its down
/// node): `K + 1` points for `K = ceil(length / subpoint_m)`, both ends included. The start is
/// [`relax_node`]; the end too when it is a river node (an ocean, lake or ice node stays put).
/// A joining segment follows its least-cost path instead ([`super::join`]; `K` then counts the
/// path's length).
/// A pure function of the graph and `floor_at`: what [`RiverBuilder`] refines, before
/// meanders, for any caller with its own terrain (Task 11's reality check).
pub fn relaxed_centreline(
    hydro: &EraHydrology,
    river: u32,
    subpoint_m: f64,
    floor_at: &impl Fn(RenderDir) -> f64,
) -> Vec<DVec3> {
    let lattice = hydro.lattice;
    let nodes = hydro.rivers.nodes();
    let n = &nodes[river as usize];
    let end = end_node(n, nodes);
    let (c0, c1) = (lattice.dir(n.node).0, lattice.dir(end).0);
    let p0 = relax_river_node(hydro, n.node, floor_at);
    let p1 = if matches!(n.down, Down::River(_)) {
        relax_river_node(hydro, end, floor_at)
    } else {
        c1
    };
    let normal = chord_normal(p0, p1, c0, c1);
    if is_joining(hydro, n) {
        let grid = JoinGrid::new(p0, p1, normal, subpoint_m, join_half_m(&lattice), None);
        return grid.centreline(&grid.read_all(floor_at), subpoint_m);
    }
    if let Some(path) = course_line(hydro, n) {
        let step_m = channels::course_step_m(&path, subpoint_m, hydro.age);
        return course_points(&path, step_m, true, floor_at, &surveyed_reaches::holds);
    }
    let points = corridor_points(hydro, river, (p0, p1, normal), subpoint_m, floor_at);
    if may_reroute(hydro, n) {
        let k_max = (points.len() - 1) as u32;
        let floors: Vec<f64> = points
            .iter()
            .map(|&p| clean(floor_at(RenderDir(p))))
            .collect();
        let beds = end_beds(hydro, river);
        let cut = max_cut(&floors, k_max, beds);
        if cut > REROUTE_CUT_M {
            let half = join_half_m(&lattice);
            let grid = JoinGrid::new(p0, p1, normal, subpoint_m, half, Some(beds));
            let path = grid.centreline(&grid.read_all(floor_at), subpoint_m);
            let floors: Vec<f64> = path
                .iter()
                .map(|&p| clean(floor_at(RenderDir(p))))
                .collect();
            if max_cut(&floors, (path.len() - 1) as u32, beds) < cut {
                return path;
            }
        }
    }
    points
}

/// The corridor course of non-joining segment `river` between its relaxed ends `p0`, `p1`
/// (chord `normal`): the raw offsets tapered and smoothed, `K + 1` points.
fn corridor_points(
    hydro: &EraHydrology,
    river: u32,
    (p0, p1, normal): (DVec3, DVec3, DVec3),
    subpoint_m: f64,
    floor_at: &impl Fn(RenderDir) -> f64,
) -> Vec<DVec3> {
    let lattice = hydro.lattice;
    let nodes = hydro.rivers.nodes();
    let n = &nodes[river as usize];
    let end = end_node(n, nodes);
    let (c0, c1) = (lattice.dir(n.node).0, lattice.dir(end).0);
    let len = lattice.distance_m(n.node, end);
    let k_max = sub_count(len, subpoint_m);
    let corridor = corridor_m(&lattice);
    let mut raw = vec![0.0; k_max as usize + 1];
    let mut has_valley = false;
    for k in 1..k_max as usize {
        let c = chord_point(p0, p1, t_of(k as u32, k_max));
        let found = raw_offset(c, normal, corridor, raw[k - 1], floor_at);
        has_valley |= found.is_some();
        raw[k] = found.unwrap_or(raw[k - 1]);
    }
    if !has_valley && may_reroute(hydro, n) {
        raw = wobble_offsets(n.node, len, k_max);
    }
    taper(&mut raw, p0 == c0, p1 == c1);
    limit_sidesteps(&mut raw, max_sidestep_m(p0, p1, k_max));
    smoothed_points(p0, p1, normal, &raw)
}

/// The mapped course line of river node `n`'s segment (module docs, Course line): where its
/// node and its down node, a river node, both have anchors on one of today's courses and the
/// course runs from the one to the other ([`course_lines_at`] the era), staying within
/// `H − COURSE_CORRIDOR_M` of the great circle between them so the gather's reach holds it.
///
/// Or, where it runs into a lake from a surveyed reach, the rest of its course ([`into_lake`]).
fn course_line(hydro: &EraHydrology, n: &RiverNode) -> Option<Vec<DVec3>> {
    let j = match n.down {
        Down::River(j) => j,
        Down::Lake(_, v) => return into_lake(hydro, n.node, v),
        _ => return None,
    };
    let down = hydro.rivers.nodes()[j as usize].node;
    let (a, b) = (hydro.anchor(n.node)?, hydro.anchor(down)?);
    let off_m = [(n.node, a), (down, b)].map(|(v, at)| hydro.anchor_off_course_m(v, at));
    let line = course_lines_at(hydro.age).between_within(a, b, off_m)?;
    let stray_m = join_half_m(&hydro.lattice) - COURSE_CORRIDOR_M;
    line.iter()
        .all(|&p| arc_distance(p, a, b).0 <= stray_m)
        .then_some(line)
}

/// A river's way into a lake from a surveyed reach: its course from node `node` on, as far as the
/// gather's reach holds it (`H` from the chord to the lake's node `lake`). The lattice's lake may
/// begin a node short of the shore the region draws: the Niagara ended in a field 7 km from Lake
/// Ontario (the owner's great waterfalls, 2026-12-29).
fn into_lake(hydro: &EraHydrology, node: u32, lake: u32) -> Option<Vec<DVec3>> {
    let a = hydro.anchor(node)?;
    if !surveyed_reaches::holds(a) {
        return None;
    }
    let mut line = course_lines_at(hydro.age).onward(a, hydro.anchor_off_course_m(node, a))?;
    let (b, reach_m) = (hydro.lattice.dir(lake).0, join_half_m(&hydro.lattice));
    let held = line
        .iter()
        .take_while(|&&p| arc_distance(p, a, b).0 <= reach_m)
        .count();
    line.truncate(held);
    (held > 1).then_some(line)
}

/// The centreline along a course line `path` (module docs, Course line): `K + 1` points at
/// equal steps along it, `K = ceil(length / subpoint_m)`, each moved across the line onto the
/// interior minimum of `floor_at` nearest the last within [`COURSE_CORRIDOR_M`] where `search`,
/// the offsets tapered at both (anchored) ends, limited and smoothed like a corridor's.
fn course_points(
    path: &[DVec3],
    subpoint_m: f64,
    search: bool,
    floor_at: &impl Fn(RenderDir) -> f64,
    held: &impl Fn(DVec3) -> bool,
) -> Vec<DVec3> {
    let path = &cut_necks(path);
    let points = moved_course_points(path, subpoint_m, search, floor_at, held);
    match cut_crossings(&points) {
        Some(cut) => even_points(&cut, subpoint_m),
        None => points,
    }
}

fn moved_course_points(
    path: &[DVec3],
    subpoint_m: f64,
    search: bool,
    floor_at: &impl Fn(RenderDir) -> f64,
    held: &impl Fn(DVec3) -> bool,
) -> Vec<DVec3> {
    let lens: Vec<f64> = path
        .windows(2)
        .map(|w| angle(w[0], w[1]) * EARTH_RADIUS_M)
        .collect();
    let total: f64 = lens.iter().sum();
    let k_max = sub_count(total, subpoint_m);
    // Each step's point on the line and its plane's normal.
    let mut base = Vec::with_capacity(k_max as usize + 1);
    let (mut seg, mut before) = (0usize, 0.0);
    for k in 0..=k_max {
        let m = total * t_of(k, k_max);
        while seg + 1 < lens.len() && before + lens[seg] < m {
            before += lens[seg];
            seg += 1;
        }
        let (a, b) = (path[seg], path[seg + 1]);
        let p = if k == 0 {
            path[0]
        } else if k == k_max {
            path[path.len() - 1]
        } else {
            let t = ((m - before) / lens[seg]).clamp(0.0, 1.0);
            chord_point(a, b, t)
        };
        base.push((p, a.cross(b).normalize()));
    }
    let mut raw = vec![0.0; k_max as usize + 1];
    // A surveyed reach stays where the survey puts it.
    let kept: Vec<bool> = base.iter().map(|&(c, _)| held(c)).collect();
    if search {
        for k in 1..k_max as usize {
            let (c, normal) = base[k];
            raw[k] = if kept[k] {
                0.0
            } else {
                raw_offset(c, normal, COURSE_CORRIDOR_M, raw[k - 1], floor_at).unwrap_or(raw[k - 1])
            };
        }
    }
    taper(&mut raw, true, true);
    limit_sidesteps_held(
        &mut raw,
        MAX_SIDESTEP_PER_M * total / f64::from(k_max),
        &kept,
    );
    (0..=k_max as usize)
        .map(|k| {
            let (c, normal) = base[k];
            if k == 0 || k == k_max as usize || kept[k] {
                return c;
            }
            let s = (raw[k - 1] + 2.0 * raw[k] + raw[k + 1]) * 0.25;
            if s == 0.0 {
                c
            } else {
                offset_point(c, across(c, normal), s)
            }
        })
        .collect()
}

/// The course line with its narrow loops cut at the neck (module docs, Course line): from each
/// point kept, the farthest later point of the line within [`COURSE_CORRIDOR_M`] whose path
/// from it is longer than both 3 × that distance and 2 × [`COURSE_CORRIDOR_M`] replaces the
/// loop between them. The same line where it has none.
fn cut_necks(path: &[DVec3]) -> Vec<DVec3> {
    let mut out = vec![path[0]];
    // The last point kept, and the index of the next vertex after it.
    let (mut p, mut next) = (path[0], 1usize);
    while next < path.len() {
        let mut hit: Option<(usize, f64)> = None;
        let (mut from, mut walked) = (p, 0.0);
        for (m, &b) in path.iter().enumerate().skip(next) {
            let len = angle(from, b) * EARTH_RADIUS_M;
            let (d, u, _) = arc_distance(p, from, b);
            let along = walked + u * len;
            if d < COURSE_CORRIDOR_M && along > (3.0 * d).max(2.0 * COURSE_CORRIDOR_M) {
                hit = Some((m, u));
            }
            walked += len;
            from = b;
        }
        match hit {
            Some((m, u)) if u < 1.0 => {
                let a = if m == next { p } else { path[m - 1] };
                let q = chord_point(a, path[m], u);
                if q != p {
                    out.push(q);
                }
                p = q;
                next = m;
            }
            Some((m, _)) => {
                out.push(path[m]);
                p = path[m];
                next = m + 1;
            }
            None => {
                out.push(path[next]);
                p = path[next];
                next += 1;
            }
        }
    }
    out
}

/// `points` with each loop where the line crosses itself cut out at the crossing, first
/// crossings first; `None` where it never crosses. The ends are kept.
fn cut_crossings(points: &[DVec3]) -> Option<Vec<DVec3>> {
    if points.len() < 4 {
        return None;
    }
    let o = points[0];
    let east = DVec3::Z.cross(o);
    let east = if east.length() > 1e-9 {
        east.normalize()
    } else {
        DVec3::X
    };
    let north = o.cross(east);
    let flat = |p: DVec3| [p.dot(east), p.dot(north)];
    let mut pts = points.to_vec();
    let mut cut = false;
    let mut a = 0;
    while a + 3 < pts.len() {
        let (p0, p1) = (flat(pts[a]), flat(pts[a + 1]));
        let crossing = (a + 2..pts.len() - 1)
            .rev()
            .find_map(|b| crossing_at(p0, p1, flat(pts[b]), flat(pts[b + 1])).map(|t| (b, t)));
        match crossing {
            Some((b, t)) => {
                let x = chord_point(pts[a], pts[a + 1], t);
                pts.splice(a + 1..=b, [x]);
                cut = true;
            }
            None => a += 1,
        }
    }
    cut.then_some(pts)
}

/// Where the plane segments `a0`–`a1` and `b0`–`b1` cross, as the fraction along the first;
/// `None` if they do not (parallel or touching at an end counts as not).
fn crossing_at(a0: [f64; 2], a1: [f64; 2], b0: [f64; 2], b1: [f64; 2]) -> Option<f64> {
    let r = [a1[0] - a0[0], a1[1] - a0[1]];
    let s = [b1[0] - b0[0], b1[1] - b0[1]];
    let den = r[0] * s[1] - r[1] * s[0];
    if den == 0.0 {
        return None;
    }
    let q = [b0[0] - a0[0], b0[1] - a0[1]];
    let t = (q[0] * s[1] - q[1] * s[0]) / den;
    let u = (q[0] * r[1] - q[1] * r[0]) / den;
    (t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0).then_some(t)
}

/// `K + 1` points at equal steps along the polyline `line`, `K = ceil(length / subpoint_m)`,
/// its ends exactly.
fn even_points(line: &[DVec3], subpoint_m: f64) -> Vec<DVec3> {
    let lens: Vec<f64> = line
        .windows(2)
        .map(|w| angle(w[0], w[1]) * EARTH_RADIUS_M)
        .collect();
    let total: f64 = lens.iter().sum();
    let k_max = sub_count(total, subpoint_m);
    let (mut seg, mut before) = (0usize, 0.0);
    (0..=k_max)
        .map(|k| {
            if k == 0 {
                return line[0];
            }
            if k == k_max {
                return line[line.len() - 1];
            }
            let m = total * t_of(k, k_max);
            while seg + 1 < lens.len() && before + lens[seg] < m {
                before += lens[seg];
                seg += 1;
            }
            let t = if lens[seg] > 0.0 {
                ((m - before) / lens[seg]).clamp(0.0, 1.0)
            } else {
                0.0
            };
            chord_point(line[seg], line[seg + 1], t)
        })
        .collect()
}

/// Path lengths and pass beds along the global graph, memoised.
struct PassPath<'a> {
    hydro: &'a EraHydrology,
    /// River index → (`m` at the node: its path length to the river's end; the segment's
    /// length; the level of the water its river ends in, −∞ at ice; the lake it ends in).
    memo: HashMap<u32, (f64, f64, f32, Option<u16>)>,
    /// The region's lakes after the fine check ([`super::lakefit`]), by lake: a river ending in
    /// a lowered lake ends at its new level, one ending in a dropped lake at the height its
    /// basin drains to, with no water there.
    lake_fits: Vec<(u16, LakeFit)>,
}

impl<'a> PassPath<'a> {
    fn new(hydro: &'a EraHydrology) -> Self {
        Self {
            hydro,
            memo: HashMap::new(),
            lake_fits: Vec::new(),
        }
    }

    fn lake_fit(&self, lake: u16) -> Option<LakeFit> {
        self.lake_fits
            .binary_search_by_key(&lake, |f| f.0)
            .ok()
            .map(|k| self.lake_fits[k].1)
    }

    fn node(&self, i: u32) -> &RiverNode {
        &self.hydro.rivers.nodes()[i as usize]
    }

    /// Fills the memo for `i` and everything downstream of it, summing from the mouth up.
    fn ensure(&mut self, i: u32) {
        let mut chain = Vec::new();
        let mut j = i;
        while !self.memo.contains_key(&j) {
            chain.push(j);
            match self.node(j).down {
                Down::River(k) => j = k,
                _ => break,
            }
        }
        let nodes = self.hydro.rivers.nodes();
        for &j in chain.iter().rev() {
            let n = &nodes[j as usize];
            let len = self.hydro.lattice.distance_m(n.node, end_node(n, nodes));
            let (below, level, lake) = match n.down {
                Down::River(k) => {
                    let m = self.memo[&k];
                    (m.0, m.2, m.3)
                }
                Down::Ocean(_) => (0.0, 0.0, None),
                Down::Lake(l, _) => (0.0, self.hydro.lakes[l as usize].level_m, Some(l)),
                Down::Ice(_) | Down::Sink(_) => (0.0, f32::NEG_INFINITY, None),
            };
            self.memo.insert(j, (below + len, len, level, lake));
        }
    }

    fn m_start(&self, i: u32) -> f64 {
        self.memo[&i].0
    }

    fn len(&self, i: u32) -> f64 {
        self.memo[&i].1
    }

    /// Whether river `i` ends in a lake that holds water (not the sea, a sink or a dropped
    /// lake's basin).
    fn ends_in_lake(&self, i: u32) -> bool {
        let (_, _, _, lake) = self.memo[&i];
        lake.is_some_and(|l| !matches!(self.lake_fit(l), Some(LakeFit::Dry(_))))
    }

    fn end_level(&self, i: u32) -> f32 {
        let (_, _, level, lake) = self.memo[&i];
        match lake.and_then(|l| self.lake_fit(l)) {
            Some(LakeFit::Lowered(l)) => l,
            Some(LakeFit::Dry(_)) => f32::NEG_INFINITY,
            _ => level,
        }
    }

    /// River `i`'s down bed: the graph's, or below it the level of the fitted lake it runs
    /// into ([`LakeFit::Lowered`]) or the height a dropped lake's basin drains to.
    fn down_bed(&self, i: u32) -> f64 {
        let below = f64::from(self.hydro.rivers.down_bed_m(i));
        let Down::Lake(l, _) = self.node(i).down else {
            return below;
        };
        match self.lake_fit(l) {
            Some(LakeFit::Lowered(h) | LakeFit::Dry(h)) => below.min(f64::from(h)),
            _ => below,
        }
    }

    fn m_down(&self, i: u32) -> f64 {
        match self.node(i).down {
            Down::River(k) => self.memo[&k].0,
            _ => 0.0,
        }
    }

    /// `B` at `m` on segment `i`: its pass bed lerped toward its down bed, the fraction clamped.
    fn seg_bed(&self, i: u32, m: f64) -> f64 {
        let n = self.node(i);
        let bed = f64::from(n.bed_m);
        let below = self.down_bed(i);
        let frac = ((m - self.m_down(i)) / self.len(i)).clamp(0.0, 1.0);
        below + (bed - below) * frac
    }

    /// `B` at `m` on the path down from segment `i`: past the end, the end's bed.
    fn pass_bed(&self, i: u32, m: f64) -> f64 {
        let mut j = i;
        loop {
            if self.m_down(j) <= m {
                return self.seg_bed(j, m);
            }
            match self.node(j).down {
                Down::River(k) => j = k,
                _ => return self.seg_bed(j, m),
            }
        }
    }
}

/// One refined point of a river.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SubPoint {
    /// The centreline, meanders included (unit, era frame).
    pub dir: DVec3,
    /// `floor_at` at the relaxed (pre-meander) point.
    pub coarse_m: f64,
    /// The incised bed: the valley floor the channel runs in.
    pub bed_m: f32,
    /// The water surface.
    pub level_m: f32,
    pub half_width_m: f32,
    pub depth_m: f32,
    pub speed_mps: f32,
    pub rapid: f32,
    /// The unit flow direction, tangent at `dir` (see the module's tangent rule). Texel flow
    /// lerps it along each sub-segment.
    pub tangent: DVec3,
    /// The river node whose segment this is (a headwater's: its source's).
    pub river: u32,
    /// The index along the segment (0 along a headwater, module docs, Headwaters).
    pub k: u32,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Role {
    /// Can touch the region: refined in full.
    Reach,
    /// Within the speed's half baseline downstream of a reach segment: the slope's far end.
    Down,
    /// Upstream within the incision window: relaxed for its floor only.
    Window,
}

/// A gathered segment and its relaxation.
#[derive(Clone, Debug)]
struct Seg {
    river: u32,
    start: u32,
    end: u32,
    /// The end is a river node, relaxed like any other.
    end_relaxed: bool,
    /// The refined river downstream, if any (none: terminal).
    down: Option<u32>,
    down_seg: Option<usize>,
    /// Gathered refined upstream segments.
    ups: Vec<usize>,
    main_up: Option<usize>,
    role: Role,
    /// No river node flows in and no lake's outflow feeds it ([`leaves_lake`]): the segment
    /// starts the river (its head rises as a spring, [`SPRING_DEPTH_M`]).
    source: bool,
    /// The node's discharge, and the segment's at its head: what refined rivers bring (all
    /// of `q` where one does; for a source, its unrefined tributaries' sum). Sub-point `k`
    /// carries `q_head + (q − q_head)·t`.
    q: f32,
    q_head: f32,
    len: f64,
    m_down: f64,
    /// Distance from the ocean node back to the first submerged coarse sub-point.
    coast_m: f64,
    m_start: f64,
    k_max: u32,
    /// The segment joins a burnt course: it follows its least-cost path ([`super::join`]); its
    /// lattice once the ends are relaxed, and its floors read so far.
    join: bool,
    /// Whether a deep corridor cut reroutes the segment ([`may_reroute`]), and once it does,
    /// the pass beds its path search climbs from ([`REROUTE_CUT_M`]).
    may_reroute: bool,
    reroute: Option<[f64; 2]>,
    /// A rerouted segment's corridor course: its points, its `K` and its deepest cut, kept
    /// where the path does not cut less.
    corridor_course: Option<(Vec<DVec3>, u32, f64)>,
    grid: Option<JoinGrid>,
    join_floors: Vec<f64>,
    raw: Vec<f64>,
    /// Whether the corridor found a valley at some sub-point (no wobble).
    valley: bool,
    points: Vec<DVec3>,
    floor: Vec<f64>,
    tau: Vec<f64>,
    /// Each point's fine floor term (module docs, Fine floor), once read; empty without a
    /// fine reader.
    fine_tau: Vec<f64>,
}

impl Seg {
    fn last_k(&self) -> u32 {
        if self.down.is_none() {
            self.k_max
        } else {
            self.k_max - 1
        }
    }

    fn m_at(&self, k: u32) -> f64 {
        self.m_down + (1.0 - t_of(k, self.k_max)) * self.len
    }
}

/// What follows a unit of a segment's corridor ([`RiverBuilder::corridor_step`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum CorridorNext {
    /// Its next unit.
    More,
    /// Its corridor cut deep: it starts over as a path search from column 0.
    Restart,
    /// It is complete.
    Done,
}

/// Where a [`RiverBuilder`] is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Phase {
    Relax(usize),
    Corridor(usize, u32),
    Bends(usize),
    /// Lowering segment `s`'s floors onto the fine ground (when the builder has a fine reader).
    Fine(usize),
    Points(usize, u32),
    /// Tracing the headwater of `heads[i]`.
    Headwaters(usize),
    Done,
}

/// A region's refined river segment.
#[derive(Clone, Debug)]
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "`river` and `end_dir` are read by the shared-node test"
    )
)]
struct RiverSeg {
    river: u32,
    /// Its sub-points: `subpoints[first..first + count]`.
    first: u32,
    count: u32,
    /// The receiving channel sample that closes the last sub-segment.
    next: Option<SubPoint>,
    /// How many of its sub-segments are drawn (module docs, Early join): all of them unless it
    /// meets a larger sibling's course first.
    drawn: u32,
    /// The first of its sub-segments that is drawn: past the loop its tributaries cut off
    /// ([`joins::cut_loops`]).
    from: u32,
    /// It stops being drawn short of a larger sibling ([`joins`] leads it there).
    early: bool,
    /// The closing pair reaches one of the mouths of a multi-way junction.
    multi_join: bool,
    /// The sub-segments a mapped channel draws instead ([`channels`]).
    channel: std::ops::Range<u32>,
    /// Meandered endpoint, including any stagger at a multi-way junction.
    end_dir: DVec3,
    end_level_m: f32,
    /// The water it ends in is a lake's ([`PassPath::ends_in_lake`]).
    end_lake: bool,
}

impl RiverSeg {
    /// Its sub-segments that draw water, by their first sub-point.
    fn drawn_pairs(&self) -> impl Iterator<Item = u32> + use<> {
        let channel = self.channel.clone();
        (self.from..self.drawn).filter(move |j| !channel.contains(j))
    }
}

/// Refines the rivers that can touch a region, resumably ([`step`](Self::step)). One unit of
/// work is a sub-point (a node's relaxation counts four).
pub struct RiverBuilder<'a> {
    hydro: &'a EraHydrology,
    path: PassPath<'a>,
    ledges: Ledges,
    basis: FrameBasis,
    subpoint_m: f64,
    corridor: f64,
    /// Whether `floor_at` resolves valleys within the corridor ([`floor_resolves_corridor`]);
    /// where it does not, no segment searches its corridor (module docs, Unresolved floor).
    search_corridor: bool,
    /// Whether `floor_at` resolves valleys across a course line's corridor: its spacing is at
    /// most [`COURSE_CORRIDOR_M`] (module docs, Course line).
    search_course: bool,
    /// The least half-width (m) across which the fine ground is read beside a channel, once
    /// the builder lowers its beds onto the fine ground ([`new_fine`](Self::new_fine)).
    fine_bank_m: Option<f64>,
    /// How far upstream a bed's terms reach: [`INCISION_WINDOW_M`], or with the fine floor
    /// [`FINE_FLOOR_WINDOW_M`].
    window_m: f64,
    /// The half side (m, local) of the square around the region whose sub-points can shape
    /// its texels ([`fine_near_m`]): only their windows need fine floor terms.
    fine_near_m: f64,
    /// Per segment, the `m` of the first sub-point at or below its head, on its way down, that
    /// lies within [`fine_near_m`](Self::fine_near_m) (−∞ where none does); filled when the
    /// fine floor starts ([`mark_fine_needs`](Self::mark_fine_needs)).
    near_head_m: Vec<f64>,
    segs: Vec<Seg>,
    /// Lattice nodes to relax, ascending, with their relaxed directions once done.
    relaxed: Vec<(u32, DVec3)>,
    /// Reach segments, ascending river.
    reach: Vec<usize>,
    phase: Phase,
    subpoints: Vec<SubPoint>,
    out: Vec<RiverSeg>,
    /// Closed source segments that draw a headwater: their index in `out` and their segment
    /// (module docs, Headwaters).
    heads: Vec<(usize, usize)>,
    /// Each of `heads`' headwater sub-points, top first, once traced.
    headwaters: Vec<Vec<SubPoint>>,
    /// The one being traced.
    tracing: Option<HeadwaterGrid>,
    /// The rim of its ground, until [`opened`](Self::opened) hands it over.
    opened: Option<Vec<RenderDir>>,
    /// Work units done so far.
    units: u64,
}

impl<'a> RiverBuilder<'a> {
    /// Gathers the segments the region needs (no terrain reads). `half_size_m` is the region's
    /// half side, `subpoint_m` the sub-point spacing (texel queries must use texels no larger
    /// than twice it), `min_q` the smallest discharge refined.
    pub fn new(
        hydro: &'a EraHydrology,
        frame: &RegionFrame,
        half_size_m: f64,
        subpoint_m: f64,
        min_q: f32,
    ) -> Self {
        Self::gather(hydro, frame, half_size_m, subpoint_m, min_q, None)
    }

    /// [`new`](Self::new) for beds lowered onto the fine ground that
    /// [`step_fine`](Self::step_fine) reads (module docs, Fine floor), read at least
    /// `min_bank_m` to either side of a channel (half its drawn width at the region's texels).
    /// The window gathers [`FINE_FLOOR_WINDOW_M`] upstream. Every region of an era passes the
    /// same values, so they agree.
    pub fn new_fine(
        hydro: &'a EraHydrology,
        frame: &RegionFrame,
        half_size_m: f64,
        subpoint_m: f64,
        min_q: f32,
        min_bank_m: f64,
    ) -> Self {
        Self::gather(
            hydro,
            frame,
            half_size_m,
            subpoint_m,
            min_q,
            Some(min_bank_m),
        )
    }

    fn gather(
        hydro: &'a EraHydrology,
        frame: &RegionFrame,
        half_size_m: f64,
        subpoint_m: f64,
        min_q: f32,
        fine_bank_m: Option<f64>,
    ) -> Self {
        let window_m = if fine_bank_m.is_some() {
            FINE_FLOOR_WINDOW_M
        } else {
            INCISION_WINDOW_M
        };
        let lattice = hydro.lattice;
        let graph = &hydro.rivers;
        let nodes = graph.nodes();
        let basis = frame.basis();
        let corridor = corridor_m(&lattice);
        let relax = relax_reach_m(&lattice);
        let step = MAX_STEP_SPACINGS * lattice.mean_spacing_m();
        let refined = |i: u32| nodes[i as usize].discharge_m3s >= min_q;
        let refined_down = |i: u32| match nodes[i as usize].down {
            Down::River(j) if refined(j) => Some(j),
            _ => None,
        };
        let mut path = PassPath::new(hydro);

        // R: segments within reach of the square.
        let cap = width_m(f32::MAX);
        // A river with no river node upstream is a source unless a lake's outflow feeds it.
        // With the fine floor a source draws its headwater (module docs, Headwaters); a lake's
        // outflow is no source.
        let exits = lake_exits(hydro);
        let headwater = |i: u32| headwater_of(hydro, &exits, fine_bank_m.is_some(), i);
        let radius = LOCAL_SLACK
            * (half_size_m * SQRT_2 + gather_reach_m(cap, cap, relax, subpoint_m))
            + step
            + GATHER_SAMPLE_M
            + if fine_bank_m.is_some() {
                HEADWATER_MAX_M
            } else {
                0.0
            };
        let mut near = Vec::new();
        graph.near(&lattice, frame.center, radius, &mut near);
        let mut reach: Vec<u32> = Vec::new();
        for &i in &near {
            if !refined(i) {
                continue;
            }
            let n = &nodes[i as usize];
            let w = width_m(n.discharge_m3s);
            let w_down = match n.down {
                Down::River(j) => width_m(nodes[j as usize].discharge_m3s),
                _ => w,
            };
            let r = LOCAL_SLACK * gather_reach_m(w, w_down, relax, subpoint_m) + headwater(i);
            let (a, b) = (lattice.dir(n.node).0, lattice.dir(end_node(n, nodes)).0);
            if arc_near_square(&basis, a, b, half_size_m, r) {
                reach.push(i);
            }
        }
        // D: up to the speed's half baseline downstream of R.
        let mut downs: Vec<u32> = Vec::new();
        for &i in &reach {
            let mut left = speed_slope_half_m(width_m(nodes[i as usize].discharge_m3s));
            let mut next = refined_down(i);
            while let Some(j) = next {
                downs.push(j);
                path.ensure(j);
                let len = path.len(j);
                if len >= left {
                    break;
                }
                left -= len;
                next = refined_down(j);
            }
        }
        // The window: upstream of R ∪ D, by an absolute threshold on m.
        let mut threshold: HashMap<u32, f64> = HashMap::new();
        let mut work: Vec<u32> = Vec::new();
        for &j in reach.iter().chain(&downs) {
            path.ensure(j);
            let half = speed_slope_half_m(width_m(nodes[j as usize].discharge_m3s));
            let t = path.m_start(j) + half + window_m;
            let e = threshold.entry(j).or_insert(f64::NEG_INFINITY);
            if t > *e {
                *e = t;
                work.push(j);
            }
        }
        while let Some(j) = work.pop() {
            let t = threshold[&j];
            path.ensure(j);
            if path.m_start(j) > t {
                continue;
            }
            for &u in graph.upstream(j) {
                if !refined(u) {
                    continue;
                }
                let e = threshold.entry(u).or_insert(f64::NEG_INFINITY);
                if t > *e {
                    *e = t;
                    work.push(u);
                }
            }
        }
        let mut gathered: Vec<u32> = threshold.keys().copied().collect();
        gathered.sort_unstable();
        reach.sort_unstable();
        downs.sort_unstable();
        downs.dedup();

        let mut segs: Vec<Seg> = gathered
            .iter()
            .map(|&i| {
                path.ensure(i);
                let n = &nodes[i as usize];
                let len = path.len(i);
                let role = if reach.binary_search(&i).is_ok() {
                    Role::Reach
                } else if downs.binary_search(&i).is_ok() {
                    Role::Down
                } else {
                    Role::Window
                };
                Seg {
                    river: i,
                    start: n.node,
                    end: end_node(n, nodes),
                    end_relaxed: matches!(n.down, Down::River(_)),
                    down: refined_down(i),
                    down_seg: None,
                    ups: Vec::new(),
                    main_up: None,
                    role,
                    source: head_kind(hydro, &exits, i) == Some(false),
                    q: n.discharge_m3s,
                    // A lake's outflow leaves it at full width, as a source with a headwater
                    // carries its full discharge from its head.
                    q_head: head_discharge(hydro, i, min_q, &exits, headwater(i) > 0.0),
                    len,
                    m_down: path.m_down(i),
                    coast_m: 0.0,
                    m_start: path.m_start(i),
                    k_max: sub_count(len, subpoint_m),
                    join: is_joining(hydro, n),
                    may_reroute: may_reroute(hydro, n),
                    reroute: None,
                    corridor_course: None,
                    grid: None,
                    join_floors: Vec::new(),
                    raw: Vec::new(),
                    valley: false,
                    points: Vec::new(),
                    floor: Vec::new(),
                    tau: Vec::new(),
                    fine_tau: Vec::new(),
                }
            })
            .collect();
        let index = |i: u32| gathered.binary_search(&i).ok();
        for seg in &mut segs {
            seg.down_seg = seg.down.and_then(index);
            let ups: Vec<u32> = graph
                .upstream(seg.river)
                .iter()
                .copied()
                .filter(|&u| refined(u) && nodes[u as usize].node != seg.start)
                .collect();
            seg.ups = ups.iter().filter_map(|&u| index(u)).collect();
            // Largest discharge, ties lowest river index (the list is ascending).
            let main = ups.iter().copied().fold(None::<u32>, |best, u| match best {
                Some(b) if nodes[b as usize].discharge_m3s >= nodes[u as usize].discharge_m3s => {
                    Some(b)
                }
                _ => Some(u),
            });
            seg.main_up = main.and_then(index);
            debug_assert!(
                seg.role == Role::Window || main.is_none() || seg.main_up.is_some(),
                "a reach segment's main branch is gathered"
            );
        }
        let mut relaxed: Vec<(u32, DVec3)> = segs
            .iter()
            .flat_map(|s| std::iter::once(s.start).chain(s.end_relaxed.then_some(s.end)))
            .map(|v| (v, DVec3::ZERO))
            .collect();
        relaxed.sort_unstable_by_key(|r| r.0);
        relaxed.dedup_by_key(|r| r.0);
        let reach_segs = (0..segs.len())
            .filter(|&s| segs[s].role == Role::Reach)
            .collect();
        RiverBuilder {
            hydro,
            path,
            ledges: Ledges::default(),
            fine_bank_m,
            window_m,
            fine_near_m: half_size_m + fine_near_m(subpoint_m),
            near_head_m: Vec::new(),
            basis,
            subpoint_m,
            corridor,
            search_corridor: true,
            search_course: true,
            segs,
            relaxed,
            reach: reach_segs,
            phase: Phase::Relax(0),
            subpoints: Vec::new(),
            out: Vec::new(),
            heads: Vec::new(),
            headwaters: Vec::new(),
            tracing: None,
            opened: None,
            units: 0,
        }
    }

    /// Tells the builder how far apart the nodes of the lattice behind `floor_at` lie
    /// (`floor_spacing_m`, metres; without it the floor resolves every valley). On a floor
    /// coarser than the corridor ([`floor_resolves_corridor`]) no segment searches its corridor:
    /// every one takes the plain rule (module docs, Unresolved floor). Every region of an era
    /// passes the same spacing, so they agree.
    pub fn with_floor_spacing_m(mut self, floor_spacing_m: f64) -> Self {
        self.search_corridor = floor_resolves_corridor(&self.hydro.lattice, floor_spacing_m);
        self.search_course = floor_spacing_m <= COURSE_CORRIDOR_M;
        self
    }

    /// The region's lakes after the fine check, by lake ([`super::lakefit`]): rivers that end
    /// in them end at their fitted levels. Lakes not listed stay as planned.
    pub fn with_lake_fits(mut self, fits: &[(u16, LakeFit)]) -> Self {
        self.path.lake_fits = fits.to_vec();
        self
    }

    /// Work units done so far by [`step`](Self::step): a progress measure, and what a caller
    /// time-boxing the steps charges for them.
    pub fn units_done(&self) -> u64 {
        self.units
    }

    /// The rim of the ground a headwater's trace has begun to read since the last call, if one
    /// has: a caller whose `floor_at` samples its field there may keep what it reads
    /// (a trace reads about 18,000 cells, a few hundred metres apart).
    pub fn opened(&mut self) -> Option<Vec<RenderDir>> {
        self.opened.take()
    }

    /// How much of the headwaters is traced, of how much, once that has begun: nearly all the
    /// work there is.
    pub fn traced(&self) -> Option<(u64, u64)> {
        let units = |heads: &[(usize, usize)]| -> u64 {
            let cells = heads.iter().map(|&(_, s)| {
                let (rows, cols) =
                    HeadwaterGrid::size(self.headwater_cell_m(), self.headwater_m(s));
                rows * cols
            });
            2 * cells.sum::<usize>() as u64
        };
        let Phase::Headwaters(i) = self.phase else {
            return None;
        };
        let here = self.tracing.as_ref().map_or(0, HeadwaterGrid::units) as u64;
        Some((units(&self.heads[..i]) + here, units(&self.heads)))
    }

    /// Does about `budget` units of work (at least one; fewer than asked where a headwater's
    /// trace begins, [`opened`](Self::opened)) and returns `true` once the rivers are complete.
    /// `floor_at` is the field lattice's coarse elevation at the field's level and `key_at` the
    /// detail noise input of a direction's lattice key; both must be the same on every call. The
    /// result is the same for any budgets.
    pub fn step(
        &mut self,
        floor_at: &impl Fn(RenderDir) -> f64,
        key_at: &impl Fn(RenderDir) -> (DVec3, u32),
        budget: u32,
    ) -> bool {
        self.step_fine(floor_at, key_at, &mut |_| None, budget)
    }

    /// [`step`](Self::step) with the fine ground: `fine_at` is the ground (h0) at a direction,
    /// `None` where unknown, the same on every call. A builder made by
    /// [`new_fine`](Self::new_fine) lowers its beds onto it (module docs, Fine floor).
    pub fn step_fine(
        &mut self,
        floor_at: &impl Fn(RenderDir) -> f64,
        key_at: &impl Fn(RenderDir) -> (DVec3, u32),
        fine_at: &mut impl FnMut(RenderDir) -> Option<f64>,
        budget: u32,
    ) -> bool {
        let budget = budget.max(1);
        let mut used = 0u32;
        while used < budget {
            match self.phase {
                Phase::Relax(i) => {
                    if i == self.relaxed.len() {
                        self.phase = Phase::Corridor(0, 0);
                        continue;
                    }
                    let node = self.relaxed[i].0;
                    self.relaxed[i].1 = relax_river_node(self.hydro, node, floor_at);
                    used = used.saturating_add(NODE_UNITS);
                    self.phase = Phase::Relax(i + 1);
                }
                Phase::Corridor(s, k) => {
                    if s == self.segs.len() {
                        self.phase = Phase::Bends(0);
                        continue;
                    }
                    let (next, extra) = self.corridor_step(s, k, floor_at);
                    used = used.saturating_add(1 + extra);
                    self.phase = match next {
                        CorridorNext::More => Phase::Corridor(s, k + 1),
                        CorridorNext::Restart => Phase::Corridor(s, 0),
                        CorridorNext::Done => Phase::Corridor(s + 1, 0),
                    };
                }
                Phase::Bends(s) => {
                    if s == self.segs.len() {
                        let courses: Vec<(u32, &[DVec3])> = (self.segs.iter())
                            .map(|seg| (seg.river, seg.points.as_slice()))
                            .collect();
                        self.ledges = Ledges::over(&self.path, &courses);
                        self.phase = if self.fine_bank_m.is_some() {
                            self.mark_fine_needs();
                            Phase::Fine(0)
                        } else {
                            Phase::Points(0, 0)
                        };
                        continue;
                    }
                    used = used.saturating_add(self.round_bends(s, floor_at));
                    self.phase = Phase::Bends(s + 1);
                }
                Phase::Fine(s) => {
                    if s == self.segs.len() {
                        self.phase = Phase::Points(0, 0);
                        continue;
                    }
                    used = used.saturating_add(self.fit_floors(s, fine_at));
                    self.phase = Phase::Fine(s + 1);
                }
                Phase::Points(r, k) => {
                    if r == self.reach.len() {
                        self.phase = Phase::Headwaters(0);
                        continue;
                    }
                    used += 1;
                    let s = self.reach[r];
                    let sp = self.sub_point(s, k, key_at);
                    self.subpoints.push(sp);
                    self.phase = if k == self.segs[s].last_k() {
                        self.close_segment(s, key_at);
                        if self.headwater_m(s) > 0.0 {
                            self.heads.push((self.out.len() - 1, s));
                        }
                        Phase::Points(r + 1, 0)
                    } else {
                        Phase::Points(r, k + 1)
                    };
                }
                Phase::Headwaters(i) => {
                    if i == self.heads.len() {
                        self.place_headwaters();
                        self.phase = Phase::Done;
                        continue;
                    }
                    let Some(grid) = self.tracing.take() else {
                        used = used.saturating_add(1);
                        if let Some(grid) = self.open_head(i) {
                            self.opened = Some(grid.rim());
                            self.tracing = Some(grid);
                            break;
                        }
                        self.headwaters.push(Vec::new());
                        self.phase = Phase::Headwaters(i + 1);
                        continue;
                    };
                    let left = budget.saturating_sub(used).max(1);
                    let (units, done) = self.trace_head(i, grid, floor_at, key_at, fine_at, left);
                    used = used.saturating_add(units);
                    if done {
                        self.phase = Phase::Headwaters(i + 1);
                    }
                }
                Phase::Done => {
                    self.units += u64::from(used);
                    return true;
                }
            }
        }
        self.units += u64::from(used);
        self.phase == Phase::Done
    }

    fn relaxed_dir(&self, node: u32) -> DVec3 {
        let k = self
            .relaxed
            .binary_search_by_key(&node, |r| r.0)
            .expect("a gathered node");
        self.relaxed[k].1
    }

    /// The relaxed ends and chord normal of segment `s`.
    fn ends(&self, s: usize) -> (DVec3, DVec3, DVec3) {
        let seg = &self.segs[s];
        let lattice = &self.hydro.lattice;
        let (c0, c1) = (lattice.dir(seg.start).0, lattice.dir(seg.end).0);
        let p0 = self.relaxed_dir(seg.start);
        let p1 = if seg.end_relaxed {
            self.relaxed_dir(seg.end)
        } else {
            c1
        };
        (p0, p1, chord_normal(p0, p1, c0, c1))
    }

    /// One unit of segment `s`'s corridor: raw offset `k` (the ends are 0), or on a joining or
    /// rerouted segment its lattice's column `k`. Returns what follows (a corridor that cuts
    /// deep, [`cuts_deep`], starts over as a path search), and the units beyond this one it took
    /// (a path search: one per [`JOIN_SEARCH_POINTS_PER_UNIT`] lattice points).
    fn corridor_step(
        &mut self,
        s: usize,
        k: u32,
        floor_at: &impl Fn(RenderDir) -> f64,
    ) -> (CorridorNext, u32) {
        let (p0, p1, normal) = self.ends(s);
        let (points, extra) = if self.segs[s].join {
            let lattice = &self.hydro.lattice;
            let seg = &mut self.segs[s];
            let reference = seg.reroute;
            let grid = seg.grid.get_or_insert_with(|| {
                JoinGrid::new(
                    p0,
                    p1,
                    normal,
                    self.subpoint_m,
                    join_half_m(lattice),
                    reference,
                )
            });
            grid.read_column(k, floor_at, &mut seg.join_floors);
            if k + 1 < grid.columns() {
                return (CorridorNext::More, 0);
            }
            let grid = seg.grid.take().expect("a joining segment's lattice");
            let floors = std::mem::take(&mut seg.join_floors);
            let points = grid.centreline(&floors, self.subpoint_m);
            seg.k_max = (points.len() - 1) as u32;
            let extra = u32::try_from(grid.len() / JOIN_SEARCH_POINTS_PER_UNIT).unwrap_or(u32::MAX);
            (points, extra)
        } else if let Some(path) = (k == 0)
            .then(|| {
                let n = &self.hydro.rivers.nodes()[self.segs[s].river as usize];
                course_line(self.hydro, n)
            })
            .flatten()
        {
            let points = course_points(
                &path,
                channels::course_step_m(&path, self.subpoint_m, self.hydro.age),
                self.search_course,
                floor_at,
                &surveyed_reaches::holds,
            );
            let k_max = (points.len() - 1) as u32;
            self.segs[s].k_max = k_max;
            // One unit per sub-point, as the corridor takes.
            (points, k_max.saturating_sub(1))
        } else {
            let k_max = self.segs[s].k_max;
            if k == 0 {
                self.segs[s].raw = vec![0.0; k_max as usize + 1];
                self.segs[s].valley = false;
            } else if k < k_max && self.search_corridor {
                let c = chord_point(p0, p1, t_of(k, k_max));
                let previous = self.segs[s].raw[k as usize - 1];
                let found = raw_offset(c, normal, self.corridor, previous, floor_at);
                self.segs[s].valley |= found.is_some();
                self.segs[s].raw[k as usize] = found.unwrap_or(previous);
            }
            if k + 1 < k_max {
                return (CorridorNext::More, 0);
            }
            let lattice = &self.hydro.lattice;
            let seg = &self.segs[s];
            let (c0, c1) = (lattice.dir(seg.start).0, lattice.dir(seg.end).0);
            if !seg.valley && seg.may_reroute {
                let len = lattice.distance_m(seg.start, seg.end);
                self.segs[s].raw = wobble_offsets(seg.start, len, k_max);
            }
            taper(&mut self.segs[s].raw, p0 == c0, p1 == c1);
            limit_sidesteps(&mut self.segs[s].raw, max_sidestep_m(p0, p1, k_max));
            (smoothed_points(p0, p1, normal, &self.segs[s].raw), 0)
        };
        let mut points = points;
        let seg = &self.segs[s];
        // Every point, the end included: the deepest cut compares whole courses.
        let mut floor: Vec<f64> = points
            .iter()
            .map(|&p| clean(floor_at(RenderDir(p))))
            .collect();
        if !seg.join && seg.may_reroute {
            let beds = end_beds(self.hydro, seg.river);
            let cut = max_cut(&floor, seg.k_max, beds);
            if cut > REROUTE_CUT_M {
                let seg = &mut self.segs[s];
                seg.join = true;
                seg.reroute = Some(beds);
                seg.corridor_course = Some((points, seg.k_max, cut));
                seg.raw = Vec::new();
                return (CorridorNext::Restart, 0);
            }
        }
        if let (Some(beds), Some((corridor, k_corridor, cut))) =
            (seg.reroute, seg.corridor_course.as_ref())
        {
            if max_cut(&floor, seg.k_max, beds) >= *cut {
                // The path cuts no less: the corridor stays.
                points = corridor.clone();
                let k = *k_corridor;
                floor = points
                    .iter()
                    .map(|&p| clean(floor_at(RenderDir(p))))
                    .collect();
                self.segs[s].k_max = k;
            }
            self.segs[s].corridor_course = None;
        }
        let seg = &self.segs[s];
        floor.truncate(seg.last_k() as usize + 1);
        let tau = (0..=seg.last_k())
            .map(|k| {
                let after = self
                    .path
                    .pass_bed(seg.river, seg.m_at(k) - INCISION_WINDOW_M);
                floor[k as usize].max(after)
            })
            .collect();
        let seg = &mut self.segs[s];
        if matches!(
            self.hydro.rivers.nodes()[seg.river as usize].down,
            Down::Ocean(_)
        ) && let Some(k) = floor.iter().position(|&h| h < 0.0)
        {
            // Preserve the join at the upstream node even if its coarse floor is submerged.
            seg.coast_m = seg.m_at(k.max(1) as u32);
        }
        seg.points = points;
        seg.floor = floor;
        seg.tau = tau;
        seg.raw = Vec::new();
        (CorridorNext::Done, extra)
    }

    /// Round angular turns before carving. Leave the common node and the
    /// first downstream sample fixed so every tributary meets the same bank.
    fn round_bends(&mut self, s: usize, floor_at: &impl Fn(RenderDir) -> f64) -> u32 {
        let seg = &self.segs[s];
        let end = seg.k_max as usize;
        if end < 5 {
            return 1;
        }
        let exit = seg.points[end];
        let outgoing = seg
            .down_seg
            .and_then(|d| tangent_toward(exit, self.segs[d].points[1]));
        let previous = seg.points.clone();
        let seg = &mut self.segs[s];
        let chord = |a: DVec3, b: DVec3| (a - b).length();
        for k in 2..end {
            let p = previous[k];
            let from = previous[k - 1];
            let to = previous[k + 1];
            let incoming = (p - from).normalize_or_zero();
            let onward = (to - p).normalize_or_zero();
            let mut candidate = p;
            if incoming.dot(onward) < 0.82 {
                // Trim both legs equally when the adjacent samples are uneven.
                candidate += (onward - incoming) * 0.22 * chord(p, from).min(chord(p, to));
            }
            if k + 3 >= end
                && let Some(direction) = outgoing
            {
                let last = (exit - previous[end - 1]).normalize_or_zero();
                let alignment = last.dot(direction);
                if (-0.8..0.94).contains(&alignment) {
                    let t = 1.0 - (end - k) as f64 / 4.0;
                    candidate -=
                        (direction - last) * chord(exit, previous[end - 4]) * t * t * (1.0 - t);
                }
            }
            if candidate == p {
                continue;
            }
            candidate = candidate.normalize();
            let z = clean(floor_at(RenderDir(candidate)));
            // A rounded bank must still run in the measured valley. Avoid
            // undoing the least-cost reroute by cutting across a higher ridge.
            if z <= seg.floor[k] + 2.0 {
                seg.points[k] = candidate;
                seg.floor[k] = z;
                seg.tau[k] = z.max(
                    self.path
                        .pass_bed(seg.river, seg.m_at(k as u32) - INCISION_WINDOW_M),
                );
            }
        }
        seg.k_max
    }

    /// Whether segment `s`'s point `k` lies where its sub-point can shape the region's texels:
    /// within [`fine_near_m`](Self::fine_near_m) of its centre, in local metres.
    fn near_region(&self, s: usize, k: usize) -> bool {
        // A source's head sets its headwater's level (module docs, Headwaters).
        let near = self.fine_near_m + if k == 0 { self.headwater_m(s) } else { 0.0 };
        self.basis
            .dir_to_local(RenderDir(self.segs[s].points[k]))
            .is_some_and(|(x, z)| x.abs() <= near && z.abs() <= near)
    }

    /// Fills [`near_head_m`](Self::near_head_m): downstream segments first (a smaller `m` at
    /// their ends), so each segment's own value can fall back on its down segment's.
    fn mark_fine_needs(&mut self) {
        let mut order: Vec<usize> = (0..self.segs.len()).collect();
        order.sort_by(|&a, &b| self.segs[a].m_down.total_cmp(&self.segs[b].m_down));
        self.near_head_m = vec![f64::NEG_INFINITY; self.segs.len()];
        for s in order {
            let seg = &self.segs[s];
            let below = seg
                .down_seg
                .map_or(f64::NEG_INFINITY, |d| self.near_head_m[d]);
            let first = (0..=seg.last_k()).find(|&k| self.near_region(s, k as usize));
            self.near_head_m[s] = first.map_or(below, |k| seg.m_at(k));
        }
    }

    /// Segment `s`'s fine floor terms (module docs, Fine floor): at each point, the lowest of
    /// the fine ground at the point and to either side across its course, as wide as the
    /// channel and its meanders could stray, held up by the pass bed [`FINE_FLOOR_WINDOW_M`]
    /// downstream. A point whose fine ground is unknown has none (+∞), and so does one in no
    /// window of a sub-point near the region (module docs, Fine floor), unread. One unit per
    /// point read, at least one.
    fn fit_floors(&mut self, s: usize, fine_at: &mut impl FnMut(RenderDir) -> Option<f64>) -> u32 {
        let min_bank = self.fine_bank_m.unwrap_or(0.0);
        let last = self.segs[s].last_k() as usize;
        // The `m` of the first near sub-point at or below each point, on its way down.
        let mut next = self.segs[s]
            .down_seg
            .map_or(f64::NEG_INFINITY, |d| self.near_head_m[d]);
        let mut needed = vec![false; last + 1];
        for k in (0..=last).rev() {
            if self.near_region(s, k) {
                next = self.segs[s].m_at(k as u32);
            }
            needed[k] = self.segs[s].m_at(k as u32) - FINE_FLOOR_WINDOW_M <= next;
        }
        let seg = &self.segs[s];
        let k_max = seg.k_max as usize;
        let mut lowered = Vec::with_capacity(last + 1);
        let mut reads = 0;
        for k in 0..=last {
            if !needed[k] {
                lowered.push(f64::INFINITY);
                continue;
            }
            reads += 1;
            let p = seg.points[k];
            let t = seg.points[(k + 1).min(k_max)] - seg.points[k.saturating_sub(1)];
            let across = p.cross(t).normalize_or_zero();
            let tk = t_of(k as u32, seg.k_max) as f32;
            let w = f64::from(hydraulic_geometry(seg.q_head + (seg.q - seg.q_head) * tk).0);
            let bank = (w / 2.0 + MEANDER_AMPLITUDE_PER_WIDTH * w).max(min_bank);
            let mut low = Some(f64::INFINITY);
            let mut read = |d: DVec3| {
                low = match (low, fine_at(RenderDir(d))) {
                    (Some(a), Some(h)) => Some(a.min(clean(h))),
                    _ => None,
                };
            };
            read(p);
            if across != DVec3::ZERO {
                read(offset_point(p, across, bank));
                read(offset_point(p, across, -bank));
            }
            let term = match low {
                Some(low) => {
                    let after = self
                        .path
                        .pass_bed(seg.river, seg.m_at(k as u32) - FINE_FLOOR_WINDOW_M);
                    low.max(after)
                }
                None => f64::INFINITY,
            };
            lowered.push(term);
        }
        self.segs[s].fine_tau = lowered;
        reads.max(1)
    }

    /// The smallest term over the sub-points in the window of the point at `m_x` on segment
    /// `s`: τ within [`INCISION_WINDOW_M`], and with `fine` the fine floor term within
    /// [`FINE_FLOOR_WINDOW_M`].
    fn window_into(&self, s: usize, m_x: f64, fine: bool, best: &mut f64) {
        let seg = &self.segs[s];
        // Without the fine terms only τ counts, within its own (shorter) window.
        let window_m = if fine {
            self.window_m
        } else {
            INCISION_WINDOW_M
        };
        for k in (0..=seg.last_k()).rev() {
            let m = seg.m_at(k);
            if m < m_x {
                continue;
            }
            if m - window_m > m_x {
                return;
            }
            if m - INCISION_WINDOW_M <= m_x {
                *best = best.min(seg.tau[k as usize]);
            }
            if fine && let Some(&f) = seg.fine_tau.get(k as usize) {
                *best = best.min(f);
            }
        }
        for &u in &seg.ups {
            self.window_into(u, m_x, fine, best);
        }
    }

    /// The incised bed at `m` on segment `s`, with the fine floor terms or (`fine` false)
    /// without them.
    fn bed_at(&self, s: usize, m: f64, fine: bool) -> f64 {
        let bed = self.incised_bed_at(s, m, fine);
        let seg = &self.segs[s];
        if !seg.source || seg.floor.is_empty() || seg.len <= 0.0 {
            return bed;
        }
        let lift =
            (seg.floor[0] - SPRING_DEPTH_M - self.incised_bed_at(s, seg.m_at(0), fine)).max(0.0);
        let u = ((m - seg.m_down) / seg.len).clamp(0.0, 1.0);
        // Never over the ground the water has passed: where the floor falls faster than the
        // lift, the spring's stream keeps SPRING_DEPTH_M under its lowest floor so far.
        let below_floor = (0..=seg.k_max)
            .take_while(|&k| seg.m_at(k) >= m)
            .filter_map(|k| seg.floor.get(k as usize))
            .fold(f64::INFINITY, |low, &f| low.min(f - SPRING_DEPTH_M));
        bed.max((bed + lift * u * u).min(below_floor))
    }

    /// [`bed_at`](Self::bed_at) before a source's spring lift.
    fn incised_bed_at(&self, s: usize, m: f64, fine: bool) -> f64 {
        let mut best = f64::INFINITY;
        self.window_into(s, m, fine, &mut best);
        let seg = &self.segs[s];
        if seg.coast_m > 0.0 {
            let head = f64::from(self.path.node(seg.river).bed_m);
            let fraction = ((m - seg.coast_m) / (seg.m_start - seg.coast_m)).clamp(0.0, 1.0);
            best = best.min(head.max(0.0) * fraction);
        }
        self.path.seg_bed(seg.river, m).min(best)
    }

    /// The point `half` up the main branch from `m` on `s`, clamped at a source.
    fn up_point(&self, mut s: usize, m: f64, half: f64) -> (usize, f64) {
        let target = m + half;
        loop {
            if target <= self.segs[s].m_start {
                return (s, target);
            }
            match self.segs[s].main_up {
                Some(u) => s = u,
                None => return (s, self.segs[s].m_start),
            }
        }
    }

    /// The point `half` downstream from `m` on `s`, clamped at the refined river's end.
    fn down_point(&self, mut s: usize, m: f64, half: f64) -> (usize, f64) {
        let target = m - half;
        loop {
            if target >= self.segs[s].m_down {
                return (s, target);
            }
            match self.segs[s].down_seg {
                Some(d) => s = d,
                None => return (s, self.segs[s].m_down),
            }
        }
    }

    /// The bed's fall over `half` either side of `m` on `s` (module docs, Bed and Speed).
    fn slope_at(&self, s: usize, m: f64, half: f64) -> f64 {
        let (su, mu) = self.up_point(s, m, half);
        let (sd, md) = self.down_point(s, m, half);
        let span = mu - md;
        if span > 0.0 {
            ((self.bed_at(su, mu, false) - self.bed_at(sd, md, false)) / span).max(0.0)
        } else {
            0.0
        }
    }

    /// A river node's meander amplitude and wavelength.
    fn node_values(&self, river: u32, q: f32) -> (f64, f64) {
        let n = self.path.node(river);
        let w = width_m(q);
        let lambda = MEANDER_WAVELENGTH_PER_WIDTH * w;
        if lambda < MEANDER_MIN_WAVELENGTH_M {
            return (0.0, lambda);
        }
        let slope = (f64::from(n.bed_m) - f64::from(self.hydro.rivers.down_bed_m(river)))
            / self.path.len(river);
        let flat = 1.0 - smoothstep(MEANDER_FLAT_SLOPE[0], MEANDER_FLAT_SLOPE[1], slope);
        (MEANDER_AMPLITUDE_PER_WIDTH * w * flat, lambda)
    }

    /// The travel direction at segment `s`'s start node, before meanders: the bisector of its
    /// outgoing chord and its main incoming one (unit, tangent at the relaxed node).
    fn node_travel(&self, s: usize) -> DVec3 {
        let seg = &self.segs[s];
        let p = seg.points[0];
        let k_max = seg.k_max as usize;
        let out = tangent_toward(p, seg.points[k_max]).unwrap_or(DVec3::ZERO);
        let into = seg
            .main_up
            .and_then(|u| tangent_toward(p, self.segs[u].points[0]))
            .map_or(DVec3::ZERO, |t| -t);
        let b = out + into;
        if b.length() > 1e-9 {
            b.normalize()
        } else {
            out
        }
    }

    /// The meander normal at segment `s`'s start node: left of its travel direction.
    fn node_normal(&self, s: usize) -> DVec3 {
        let p = self.segs[s].points[0];
        p.cross(self.node_travel(s)).normalize()
    }

    /// The flow direction at segment `s`'s start node, after meanders: the node's own meander
    /// (its amplitude, wavelength and normal held) evaluated one sub-point spacing either side
    /// of the node along its travel direction, as a central difference. It depends only on the
    /// node, so every segment meeting there gives the same bits.
    fn node_tangent(&self, s: usize, key_at: &impl Fn(RenderDir) -> (DVec3, u32)) -> DVec3 {
        let seg = &self.segs[s];
        let p = seg.points[0];
        let travel = self.node_travel(s);
        let (a, lambda) = self.node_values(seg.river, seg.q_head);
        let normal = self.node_normal(s);
        let here = meander_point(p, a, lambda, normal, key_at);
        let h = seg.len / f64::from(seg.k_max);
        let side =
            |sign: f64| meander_point(offset_point(p, travel, sign * h), a, lambda, normal, key_at);
        let t = side(1.0) - side(-1.0);
        let t = t - here * here.dot(t);
        if t.length() > 1e-15 {
            t.normalize()
        } else {
            travel
        }
    }

    /// The meander normal at a terminal segment's end: left of its own chord.
    fn terminal_normal(&self, s: usize) -> DVec3 {
        let seg = &self.segs[s];
        let p = seg.points[seg.k_max as usize];
        let into = tangent_toward(p, seg.points[0]).map_or(DVec3::ZERO, |t| -t);
        p.cross(into).normalize()
    }

    /// Segment `s`'s meandered point `k`.
    fn meander(&self, s: usize, k: u32, key_at: &impl Fn(RenderDir) -> (DVec3, u32)) -> DVec3 {
        let seg = &self.segs[s];
        let p = seg.points[k as usize];
        let t = t_of(k, seg.k_max);
        let start = || (self.node_values(seg.river, seg.q_head), self.node_normal(s));
        let end = || match seg.down_seg {
            Some(v) => {
                let down = &self.segs[v];
                (
                    self.node_values(down.river, down.q_head),
                    self.node_normal(v),
                )
            }
            None => (self.node_values(seg.river, seg.q), self.terminal_normal(s)),
        };
        let ((a, lambda), n) = if t == 0.0 {
            start()
        } else if t == 1.0 {
            end()
        } else {
            let ((a0, l0), n0) = start();
            let ((a1, l1), n1) = end();
            (
                ((1.0 - t) * a0 + t * a1, (1.0 - t) * l0 + t * l1),
                n0 * (1.0 - t) + n1 * t,
            )
        };
        meander_point(p, a, lambda, n, key_at)
    }

    /// Whether a segment follows its surveyed reach into a lake ([`into_lake`]).
    fn runs_into_lake(&self, seg: &Seg) -> bool {
        self.path.ends_in_lake(seg.river)
            && self
                .hydro
                .anchor(self.path.node(seg.river).node)
                .is_some_and(surveyed_reaches::holds)
    }

    /// Sub-point `k` of segment `s`, its tangent left for [`close_segment`](Self::close_segment).
    /// Only reach segments meander past their start.
    fn sub_point(&self, s: usize, k: u32, key_at: &impl Fn(RenderDir) -> (DVec3, u32)) -> SubPoint {
        let seg = &self.segs[s];
        let m = seg.m_at(k);
        let t = t_of(k, seg.k_max) as f32;
        let (w, d) = hydraulic_geometry(seg.q_head + (seg.q - seg.q_head) * t);
        let bed = self.bed_at(s, m, true);
        // The water never stands below the water it ends in (module docs, Sea floor).
        let end = f64::from(self.path.end_level(seg.river));
        let bed = self.ledges.hold(
            &self.path,
            seg.river,
            m,
            bed,
            LEVEL_BELOW_BED * f64::from(d),
        );
        let level = (bed - LEVEL_BELOW_BED * f64::from(d)).max(end);
        // Held at the water it ends in, the river is in that water's backwater: its surface is
        // flat, so it flows slowly whatever the bed's steps (module docs, Sea floor). A surveyed
        // river runs on into its lake as fast as before ([`into_lake`]): slowed, the clear Niagara
        // turned brown for its last few hundred metres.
        let held = level > bed - LEVEL_BELOW_BED * f64::from(d);
        let (speed, rapid) = if held && !self.runs_into_lake(seg) {
            river_speed_mps(d, 0.0)
        } else {
            let local = self.slope_at(s, m, SLOPE_HALF_M);
            let half = speed_slope_half_m(f64::from(w));
            let reach = if half > SLOPE_HALF_M {
                self.slope_at(s, m, half)
            } else {
                local
            };
            river_speed_on(d, local as f32, reach as f32)
        };
        let dir = if seg.role == Role::Reach || k == 0 {
            self.meander(s, k, key_at)
        } else {
            seg.points[k as usize]
        };
        SubPoint {
            dir,
            coarse_m: seg.floor[k as usize],
            bed_m: bed as f32,
            level_m: level as f32,
            half_width_m: w / 2.0,
            depth_m: d,
            speed_mps: speed,
            rapid,
            tangent: DVec3::ZERO,
            river: seg.river,
            k,
        }
    }

    /// Leave the main stem and one tributary at the node. Move the other mouths
    /// downstream, nearest approach first, so opposing tributaries form separate Ys.
    fn mouth_k(&self, s: usize, d: usize) -> u32 {
        let down = &self.segs[d];
        if down.ups.len() < 3
            || down.main_up == Some(s)
            || down.k_max < 6
            || self.segs[s].k_max < 12
        {
            return 0;
        }
        // Measure from outside the bend we will replace. Break ties by river id.
        let distance = |i: usize| {
            let branch = &self.segs[i];
            let approach = branch.points[branch.k_max.saturating_sub(6) as usize];
            approach.distance_squared(down.points[2])
        };
        let mut branches: Vec<_> = down
            .ups
            .iter()
            .copied()
            .filter(|&i| Some(i) != down.main_up)
            .collect();
        branches.sort_by(|&a, &b| {
            distance(a)
                .total_cmp(&distance(b))
                .then_with(|| self.segs[a].river.cmp(&self.segs[b].river))
        });
        let Some(rank) = branches.iter().position(|&i| i == s) else {
            return 0;
        };
        let k = 2 * (branches.len() - 1 - rank) as u32;
        if k > 0 && k <= down.k_max / 2 && k <= self.segs[s].k_max / 4 {
            k
        } else {
            0
        }
    }

    /// The length of segment `s`'s headwater (m; module docs, Headwaters): 0 unless it is a
    /// source and the builder fits the fine ground.
    fn headwater_m(&self, s: usize) -> f64 {
        let seg = &self.segs[s];
        if self.fine_bank_m.is_none() || !seg.source {
            return 0.0;
        }
        headwater_len_m(self.hydro.rivers.nodes()[seg.river as usize].area_km2)
    }

    /// The side of a headwater grid's cells (m).
    fn headwater_cell_m(&self) -> f64 {
        0.5 * self.subpoint_m
    }

    /// Whether a headwater ends at `p`: in a lake or the sea.
    fn drowned(&self, p: DVec3) -> bool {
        let n = self.hydro.lattice.nearest(RenderDir(p));
        self.hydro.is_ocean(n) || self.hydro.lake_of(n).is_some()
    }

    /// The grid of the headwater above `heads[i]`'s head, nothing of it read yet; `None` where
    /// the river leaves a lake or the sea.
    fn open_head(&self, i: usize) -> Option<HeadwaterGrid> {
        let (o, s) = self.heads[i];
        let own = &self.out[o];
        let head = self.subpoints[own.first as usize].dir;
        // Up the valley: away from the river's course below its head. A river leaving a lake
        // starts at its shore, full width.
        let below = (own.count > 1).then(|| self.subpoints[own.first as usize + 1].dir)?;
        let up = -tangent_toward(head, below)?;
        (!self.drowned(head))
            .then(|| HeadwaterGrid::new(head, up, self.headwater_cell_m(), self.headwater_m(s)))
    }

    /// Traces the headwater above `heads[i]`'s head (module docs, Headwaters) on its `grid`
    /// into `headwaters[i]`. One unit per ground read or cell flooded, at least one: about
    /// `budget` of them, going on from there at the next call. The units used, and whether it is
    /// done.
    fn trace_head(
        &mut self,
        i: usize,
        mut grid: HeadwaterGrid,
        floor_at: &impl Fn(RenderDir) -> f64,
        key_at: &impl Fn(RenderDir) -> (DVec3, u32),
        fine_at: &mut impl FnMut(RenderDir) -> Option<f64>,
        mut budget: u32,
    ) -> (u32, bool) {
        let (o, s) = self.heads[i];
        let head = self.subpoints[self.out[o].first as usize];
        let given = budget;
        let mut ground =
            |d: DVec3| clean(fine_at(RenderDir(d)).unwrap_or_else(|| floor_at(RenderDir(d))));
        let spacing = self.headwater_cell_m();
        let rough = |p: DVec3| {
            let (pos, seed) = key_at(RenderDir(p));
            HEADWATER_ROUGH_M
                * f64::from(fbm(
                    pos,
                    HEADWATER_ROUGH_WAVELENGTH_M,
                    2,
                    2.0,
                    0.5,
                    seed ^ HEADWATER_ROUGH_SALT,
                ))
        };
        if !grid.step(&mut ground, &rough, &mut budget) {
            self.tracing = Some(grid);
            return (given - budget, false);
        }
        let course = grid.course(&|p| self.drowned(p));
        let bent: Vec<(DVec3, f64)> = bend_course(head.dir, &course, spacing, key_at)
            .into_iter()
            .map(|d| (d, ground(d)))
            .collect();
        let used = given - budget + bent.len() as u32;
        let points = headwater_points(&bent, &head, self.segs[s].q, spacing, floor_at);
        self.headwaters.push(points);
        (used.max(1), true)
    }

    /// Cuts each headwater below its first point, from its head up, within
    /// [`HEADWATER_CLEAR_M`] (plus that river's half-width) of another river's sub-point (or of
    /// its own past [`HEADWATER_OWN_SKIP`]), then
    /// of a headwater above a larger source (more discharge, ties lower river index) cut so,
    /// and puts each just before its source's segment, so every river's sub-points stay in flow
    /// order (module docs, Headwaters).
    fn place_headwaters(&mut self) {
        if self.heads.is_empty() {
            return;
        }
        let cell = HEADWATER_CLEAR_M / EARTH_RADIUS_M;
        let key = |d: DVec3| (d / cell).floor().as_ivec3().to_array();
        // Each river sub-point's segment in `out`.
        let mut owner = vec![usize::MAX; self.subpoints.len()];
        for (o, seg) in self.out.iter().enumerate() {
            for j in seg.first..seg.first + seg.count {
                owner[j as usize] = o;
            }
        }
        let index = |points: &[SubPoint]| {
            let mut cells: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
            for (j, sp) in points.iter().enumerate() {
                cells.entry(key(sp.dir)).or_default().push(j as u32);
            }
            cells
        };
        let widest = self
            .subpoints
            .iter()
            .fold(0.0f64, |w, sp| w.max(f64::from(sp.half_width_m)));
        // Whether `p` lies within the clearance of a point of `points` that `rival` accepts.
        let clashes = |p: DVec3,
                       points: &[SubPoint],
                       cells: &HashMap<[i32; 3], Vec<u32>>,
                       rival: &dyn Fn(usize) -> bool| {
            let reach = 1 + (widest / HEADWATER_CLEAR_M).ceil() as i32;
            let [x, y, z] = key(p);
            (-reach..=reach).any(|dx| {
                (-reach..=reach).any(|dy| {
                    (-reach..=reach).any(|dz| {
                        cells.get(&[x + dx, y + dy, z + dz]).is_some_and(|js| {
                            js.iter().any(|&j| {
                                let other = &points[j as usize];
                                rival(j as usize)
                                    && p.distance(other.dir) * EARTH_RADIUS_M
                                        < HEADWATER_CLEAR_M + f64::from(other.half_width_m)
                            })
                        })
                    })
                })
            })
        };
        // Top first: keep the points below the lowest clash.
        let cut = |points: &mut Vec<SubPoint>, clash: &dyn Fn(DVec3) -> bool| {
            if let Some(c) = points.iter().rposition(|p| clash(p.dir)) {
                points.drain(..=c);
            }
        };
        let rivers = index(&self.subpoints);
        let mut heads: Vec<Vec<SubPoint>> = std::mem::take(&mut self.headwaters);
        for (h, points) in heads.iter_mut().enumerate() {
            let o = self.heads[h].0;
            // Its own segment's first sub-points lie beside its head.
            let own = self.out[o].first as usize + HEADWATER_OWN_SKIP;
            cut(points, &|p| {
                clashes(p, &self.subpoints, &rivers, &|j| owner[j] != o || j >= own)
            });
        }
        let all: Vec<SubPoint> = heads.iter().flatten().copied().collect();
        let mut of: Vec<usize> = Vec::with_capacity(all.len());
        for (h, points) in heads.iter().enumerate() {
            of.extend(std::iter::repeat_n(h, points.len()));
        }
        let cells = index(&all);
        let rank = |h: usize| {
            let seg = &self.segs[self.heads[h].1];
            (seg.q, std::cmp::Reverse(seg.river))
        };
        let mut by_out: Vec<Option<Vec<SubPoint>>> = vec![None; self.out.len()];
        for (h, points) in heads.iter_mut().enumerate() {
            cut(points, &|p| {
                clashes(p, &all, &cells, &|j| {
                    of[j] != h
                        && rank(of[j]).partial_cmp(&rank(h)) == Some(std::cmp::Ordering::Greater)
                })
            });
            if !points.is_empty() {
                by_out[self.heads[h].0] = Some(std::mem::take(points));
            }
        }
        let old = std::mem::take(&mut self.subpoints);
        let segs = std::mem::take(&mut self.out);
        for (o, mut seg) in segs.into_iter().enumerate() {
            if let Some(points) = by_out[o].take() {
                let head = old[seg.first as usize];
                let (first, count) = (self.subpoints.len() as u32, points.len() as u32);
                self.subpoints.extend(points);
                self.out.push(RiverSeg {
                    river: head.river,
                    first,
                    count,
                    next: Some(head),
                    drawn: count,
                    from: 0,
                    channel: 0..0,
                    early: false,
                    multi_join: false,
                    end_dir: head.dir,
                    end_level_m: seg.end_level_m,
                    end_lake: seg.end_lake,
                });
            }
            let first = self.subpoints.len() as u32;
            self.subpoints
                .extend_from_slice(&old[seg.first as usize..(seg.first + seg.count) as usize]);
            seg.first = first;
            self.out.push(seg);
        }
    }

    /// Finishes reach segment `s` once its sub-points are out: its end point, the next
    /// segment's start, and the tangents.
    fn close_segment(&mut self, s: usize, key_at: &impl Fn(RenderDir) -> (DVec3, u32)) {
        let seg = &self.segs[s];
        let count = seg.last_k() + 1;
        let first = self.subpoints.len() as u32 - count;
        let mut drawn = self.drawn_pairs(s);
        // Keep earlier merges unless the last bend can safely reach a new mouth.
        let junction = seg
            .down_seg
            .filter(|&d| self.segs[d].ups.len() >= 3 && drawn + 2 >= count);
        let mut mouth = junction.map_or(0, |d| self.mouth_k(s, d));
        let early_end = drawn;
        if junction.is_some() {
            drawn = count;
        }
        let mut next = seg.down_seg.map(|d| self.sub_point(d, mouth, key_at));
        let mut end_dir = self.meander(s, seg.k_max, key_at);
        if mouth > 0 {
            let d = seg.down_seg.unwrap();
            let target = next.as_mut().unwrap();
            target.dir = self.meander(d, mouth, key_at);
            end_dir = target.dir;
            // Ease the approach onto the receiving channel over the final bend.
            let span = (mouth * 2).max(6).min(count - 1);
            let start = (first + count - span) as usize;
            let anchor = self.subpoints[start].dir;
            let original = self.subpoints[start..].to_vec();
            for (i, point) in self.subpoints[start..].iter_mut().enumerate().skip(1) {
                let t = i as f64 / f64::from(span);
                point.dir = chord_point(point.dir, chord_point(anchor, end_dir, t), t * (2.0 - t));
                // Spread the drop to the receiving water over the bend. A step
                // in the last interval can leave a dry bank across the mouth.
                let weight = (t * (2.0 - t)) as f32;
                point.level_m += weight * (target.level_m - point.level_m).min(0.0);
                point.bed_m += weight * (target.bed_m - point.bed_m).min(0.0);
            }
            // A shortcut across another incoming branch would reintroduce a
            // crossing. Keep the original early join in that case.
            let crosses = self.segs[d].ups.iter().any(|&other| {
                other != s
                    && self.subpoints[start..].iter().rev().skip(1).any(|point| {
                        self.segs[other].points.windows(2).any(|pair| {
                            arc_distance(point.dir, pair[0], pair[1]).0 < 0.4 * self.subpoint_m
                        })
                    })
            });
            if crosses {
                self.subpoints[start..].copy_from_slice(&original);
                drawn = early_end;
                mouth = 0;
                end_dir = self.meander(s, seg.k_max, key_at);
                next = Some(self.sub_point(d, 0, key_at));
            }
        }
        let mut dirs: Vec<DVec3> = self.subpoints[first as usize..]
            .iter()
            .map(|p| p.dir)
            .collect();
        if let Some(n) = &next {
            dirs.push(n.dir);
        }
        let fallback =
            tangent_toward(seg.points[0], seg.points[seg.k_max as usize]).unwrap_or(DVec3::ZERO);
        // Central differences between nodes; at a node, the node's own rule (shared by every
        // segment meeting there); one-sided at a terminal end.
        let tangent = |k: usize| {
            let prev = dirs[k.saturating_sub(1)];
            let after = dirs[(k + 1).min(dirs.len() - 1)];
            let p = dirs[k];
            let t = after - prev;
            let t = t - p * p.dot(t);
            if t.length() > 1e-15 {
                t.normalize()
            } else {
                fallback
            }
        };
        let start = self.node_tangent(s, key_at);
        for k in 0..count as usize {
            self.subpoints[first as usize + k].tangent = if k == 0 { start } else { tangent(k) };
        }
        if let Some(n) = &mut next {
            let d = seg.down_seg.expect("next has a segment");
            n.tangent = if mouth == 0 {
                self.node_tangent(d, key_at)
            } else {
                let delta = self.meander(d, mouth + 1, key_at) - self.meander(d, mouth - 1, key_at);
                (delta - n.dir * n.dir.dot(delta)).normalize_or_zero()
            };
        }
        let seg = &self.segs[s];
        self.out.push(RiverSeg {
            river: seg.river,
            first,
            count,
            next,
            drawn,
            from: 0,
            early: drawn + u32::from(seg.down_seg.is_none()) < count,
            multi_join: junction.is_some() && drawn == count,
            channel: 0..0,
            end_dir,
            end_level_m: self.path.end_level(seg.river),
            end_lake: self.path.ends_in_lake(seg.river),
        });
    }

    /// How many of reach segment `s`'s sub-segments are drawn (module docs, Early join): up to
    /// its first sub-point within reach of a larger sibling's course, else all of them.
    fn drawn_pairs(&self, s: usize) -> u32 {
        let seg = &self.segs[s];
        let pairs = seg.last_k() + u32::from(seg.down_seg.is_some());
        let Some(d) = seg.down_seg else {
            return pairs;
        };
        let w = width_m(seg.q);
        let mut end = pairs as usize;
        for &b in &self.segs[d].ups {
            let o = &self.segs[b];
            if b == s || !(o.q > seg.q || (o.q == seg.q && o.river < seg.river)) {
                continue;
            }
            let reach =
                0.5 * self.subpoint_m + MEANDER_AMPLITUDE_PER_WIDTH * width_m(o.q) + 0.5 * w;
            let dist = |p: DVec3| {
                o.points
                    .windows(2)
                    .map(|ab| arc_distance(p, ab[0], ab[1]).0)
                    .fold(f64::INFINITY, f64::min)
            };
            let mut d_k = dist(seg.points[0]);
            for k in 0..end {
                let d_next = dist(seg.points[k + 1]);
                let mid = dist(chord_point(seg.points[k], seg.points[k + 1], 0.5));
                if d_k.min(mid).min(d_next) <= reach {
                    end = if d_k <= d_next { k } else { k + 1 };
                    break;
                }
                d_k = d_next;
            }
        }
        end as u32
    }

    /// The refined rivers. Debug builds check that [`step`](Self::step) returned `true`.
    /// Ends every river at its first sub-point in a harbour's tidal water (`water`: inside a
    /// harbour box, OpenStreetMap's shore holds water there this era; the coast mask's
    /// `harbour_water`, and a delta's island box's `delta_water`), and draws nothing of the rivers downstream of it. That
    /// water is the river's own estuary, drawn by the survey to within tens of metres; the
    /// pass's course runs on beside it, from lattice nodes 10 km apart, and drew a second
    /// Thames through London, 120 m off Tower Bridge and 2 km off Westminster (2026-12-09).
    /// Call once the rivers are done; a pure function of the era's rivers and `water`, so every
    /// region of an era agrees.
    pub fn end_in_harbours(&mut self, water: impl Fn(RenderDir) -> bool) {
        debug_assert!(self.phase == Phase::Done, "the rivers are not finished");
        let nodes = self.hydro.rivers.nodes();
        let mut ended: Vec<u32> = Vec::new();
        for seg in &mut self.out {
            let first = seg.first as usize;
            let wet =
                (0..seg.count as usize).find(|&j| water(RenderDir(self.subpoints[first + j].dir)));
            if let Some(j) = wet {
                seg.drawn = seg.drawn.min(j as u32);
                seg.early = false;
                seg.multi_join = false;
                ended.push(seg.river);
            }
        }
        if ended.is_empty() {
            return;
        }
        // Every river below an ended one: its water is the harbour's already.
        let mut below: Vec<u32> = Vec::new();
        for &r in &ended {
            let mut at = r;
            while let Down::River(d) = nodes[at as usize].down {
                if below.contains(&d) {
                    break;
                }
                below.push(d);
                at = d;
            }
        }
        for seg in &mut self.out {
            if below.contains(&seg.river) {
                seg.drawn = 0;
                seg.early = false;
                seg.multi_join = false;
            }
        }
    }

    pub fn finish(self) -> RegionRivers {
        debug_assert!(self.phase == Phase::Done, "the rivers are not finished");
        RegionRivers::new(self.basis, self.subpoint_m, self.subpoints, self.out)
    }
}

/// `p` meandered by amplitude `a` and wavelength `lambda` along `normal` (projected at `p`):
/// `a × fbm(key_at(p), λ, 2 octaves)`, less of it near a surveyed reach and none along one
/// ([`surveyed_reaches::winding`]). Exactly `p` when `a` is 0.
fn meander_point(
    p: DVec3,
    a: f64,
    lambda: f64,
    normal: DVec3,
    key_at: &impl Fn(RenderDir) -> (DVec3, u32),
) -> DVec3 {
    if a == 0.0 {
        return p;
    }
    let a = a * surveyed_reaches::winding(p);
    let n = normal - p * p.dot(normal);
    let l = n.length();
    if !l.is_finite() || l <= 1e-12 {
        return p;
    }
    let (pos, seed) = key_at(RenderDir(p));
    let f = f64::from(fbm(pos, lambda, 2, 2.0, 0.5, seed ^ MEANDER_SALT));
    offset_point(p, n.normalize(), a * f)
}

/// The flow direction at texel `p` on a sub-segment: its ends' tangents lerped by `u`,
/// projected onto the tangent plane at `p`; the chord's direction if that vanishes.
fn flow_tangent(p: DVec3, ta: DVec3, tb: DVec3, u: f64, chord: Option<DVec3>) -> DVec3 {
    let t = ta * (1.0 - u) + tb * u;
    let t = t - p * p.dot(t);
    if t.length() > 1e-12 {
        t.normalize()
    } else {
        chord.unwrap_or(ta)
    }
}

/// Whether the arc from `a` to `b` comes within `r` of the square `|x|, |z| ≤ half` (local m).
fn arc_near_square(basis: &FrameBasis, a: DVec3, b: DVec3, half: f64, r: f64) -> bool {
    let len = angle(a, b) * EARTH_RADIUS_M;
    let n = (len / GATHER_SAMPLE_M).ceil().max(1.0) as u32;
    let slack = 0.5 * len / f64::from(n) + 1.0;
    (0..=n).any(|j| {
        basis
            .dir_to_local(RenderDir(chord_point(a, b, t_of(j, n))))
            .is_some_and(|(x, z)| {
                (x.abs() - half).max(0.0).hypot((z.abs() - half).max(0.0)) <= r + slack
            })
    })
}

/// A texel's carved height and the river it shows, if any.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RiverTexel {
    pub h_m: f64,
    pub hit: Option<RiverHit>,
    /// Whether it lies between the banks of a mapped channel ([`channels`]), whose bed is carved
    /// though its water is drawn apart, so there is no hit.
    pub channel: bool,
}

/// The river at a texel. Flow is in the texel's own east and north
/// (`RegionFrame { center: dir }.north_east()`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RiverHit {
    pub level_m: f32,
    /// `w/2 − d`: positive inside the water, a distance to the centreline field below a texel.
    pub ribbon_m: f32,
    pub flow_east_mps: f32,
    pub flow_north_mps: f32,
    /// 1 in the inner half of the valley, falling to 0 at its edge.
    pub fade: f32,
    /// The channel's half-width `w/2` (Task 6).
    pub half_width_m: f32,
    /// The signed distance to the centreline: positive on the left bank (looking downstream).
    /// `half_width_m − |offset_m| = ribbon_m`. Unlike the ribbon it is linear across the
    /// centreline, so it interpolates between texels on either side of a sub-texel river
    /// (Task 6).
    pub offset_m: f32,
    /// Its level is held at the surface of the lake it runs into (module docs, Sea floor): the
    /// lake's backwater up its valley, not a current of its own.
    pub backwater: bool,
}

/// How close to its lake's surface (m) a river's level counts as held there ([`RiverHit::backwater`]).
const BACKWATER_EPS_M: f64 = 0.01;

/// A sub-segment in the index: its segment, its start's index along it, its reach and its
/// local ends.
#[derive(Copy, Clone, Debug)]
struct SubSeg {
    seg: u32,
    j: u32,
    reach_m: f64,
    a: [f64; 2],
    b: [f64; 2],
    /// A mapped channel draws its water ([`channels`]): it shapes the ground alone.
    channel: bool,
    /// It runs in a canyon the ground holds ([`surveyed_reaches::in_canyon`]).
    canyon: bool,
}

/// The ends of sub-segment `j` of `seg`, whose sub-points lie in `subpoints`.
fn ends<'a>(subpoints: &'a [SubPoint], seg: &'a RiverSeg, j: u32) -> (&'a SubPoint, &'a SubPoint) {
    let a = &subpoints[(seg.first + j) as usize];
    let b = if j + 1 < seg.count {
        &subpoints[(seg.first + j + 1) as usize]
    } else {
        seg.next
            .as_ref()
            .expect("a closing sub-segment has a next point")
    };
    (a, b)
}

/// A region's refined rivers, queried texel by texel.
#[derive(Clone, Debug)]
pub struct RegionRivers {
    basis: FrameBasis,
    subpoint_m: f64,
    subpoints: Vec<SubPoint>,
    /// How many of them are the segments' own; the rest start the leads ([`joins::lead_on`]).
    own_points: usize,
    segs: Vec<RiverSeg>,
    subsegs: Vec<SubSeg>,
    /// A uniform grid over the sub-segments' reach, in local metres: cell `(cx, cz)` lists
    /// `items[start[c]..start[c + 1]]`, `c = cz·nx + cx`.
    origin: [f64; 2],
    cell_m: f64,
    nx: u32,
    nz: u32,
    start: Vec<u32>,
    items: Vec<u32>,
}

/// Distance in the plane from `p` to the segment `a`–`b`.
fn plane_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    let u = if l2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - u * dx).hypot(p[1] - a[1] - u * dz)
}

/// Great-circle distance (m) from `p` to the arc `a`–`b`, the fraction along it of the nearest
/// point, and the arc's travel direction at `p` (none for a degenerate arc).
fn arc_distance(p: DVec3, a: DVec3, b: DVec3) -> (f64, f64, Option<DVec3>) {
    let n = a.cross(b);
    let nl = n.length();
    if nl < 1e-15 {
        return (angle(p, a) * EARTH_RADIUS_M, 0.0, None);
    }
    let n = n / nl;
    let travel = n.cross(p);
    let travel = (travel.length() > 1e-15).then(|| travel.normalize());
    let s = p.dot(n);
    let q = p - n * s;
    if q.length() > 1e-15 {
        let q = q.normalize();
        if a.cross(q).dot(n) >= 0.0 && q.cross(b).dot(n) >= 0.0 {
            let u = (angle(a, q) / angle(a, b)).clamp(0.0, 1.0);
            return (s.clamp(-1.0, 1.0).asin().abs() * EARTH_RADIUS_M, u, travel);
        }
    }
    let (da, db) = (angle(p, a), angle(p, b));
    if da <= db {
        (da * EARTH_RADIUS_M, 0.0, travel)
    } else {
        (db * EARTH_RADIUS_M, 1.0, travel)
    }
}

impl RegionRivers {
    fn new(
        basis: FrameBasis,
        subpoint_m: f64,
        mut subpoints: Vec<SubPoint>,
        mut segs: Vec<RiverSeg>,
    ) -> RegionRivers {
        joins::cut_loops(&mut subpoints, &mut segs);
        let own_points = subpoints.len();
        joins::lead_on(&mut subpoints, &mut segs, subpoint_m);
        let mut rivers = RegionRivers {
            basis,
            subpoint_m,
            subpoints,
            own_points,
            segs,
            subsegs: Vec::new(),
            origin: [0.0; 2],
            cell_m: 1.0,
            nx: 0,
            nz: 0,
            start: vec![0],
            items: Vec::new(),
        };
        let texel_bound = 2.0 * subpoint_m;
        for (si, seg) in rivers.segs.iter().enumerate() {
            for j in seg.from..seg.drawn {
                let (a, b) = rivers.pair(si, j);
                let (Some(la), Some(lb)) = (
                    basis.dir_to_local(RenderDir(a.dir)),
                    basis.dir_to_local(RenderDir(b.dir)),
                ) else {
                    continue;
                };
                let w = 2.0 * f64::from(a.half_width_m);
                rivers.subsegs.push(SubSeg {
                    seg: si as u32,
                    j,
                    reach_m: LOCAL_SLACK * valley_half_width_m(w, texel_bound) + 10.0,
                    a: [la.0, la.1],
                    b: [lb.0, lb.1],
                    channel: seg.channel.contains(&j),
                    canyon: surveyed_reaches::in_canyon(a.dir),
                });
            }
        }
        rivers.subpoints.shrink_to_fit();
        rivers.segs.shrink_to_fit();
        rivers.subsegs.shrink_to_fit();
        if rivers.subsegs.is_empty() {
            return rivers;
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for ss in &rivers.subsegs {
            for axis in 0..2 {
                lo[axis] = lo[axis].min(ss.a[axis].min(ss.b[axis]) - ss.reach_m);
                hi[axis] = hi[axis].max(ss.a[axis].max(ss.b[axis]) + ss.reach_m);
            }
        }
        let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]);
        // About a valley half-width: each sub-segment lands in about 25 cells.
        let cell_m = (4.0 * subpoint_m).max(extent / 2048.0);
        let nx = ((hi[0] - lo[0]) / cell_m).ceil().max(1.0) as u32;
        let nz = ((hi[1] - lo[1]) / cell_m).ceil().max(1.0) as u32;
        let range = |ss: &SubSeg| {
            let cell = |v: f64, axis: usize, n: u32| {
                (((v - lo[axis]) / cell_m).floor().max(0.0) as u32).min(n - 1)
            };
            (
                cell(ss.a[0].min(ss.b[0]) - ss.reach_m, 0, nx),
                cell(ss.a[0].max(ss.b[0]) + ss.reach_m, 0, nx),
                cell(ss.a[1].min(ss.b[1]) - ss.reach_m, 1, nz),
                cell(ss.a[1].max(ss.b[1]) + ss.reach_m, 1, nz),
            )
        };
        let mut start = vec![0u32; (nx * nz) as usize + 1];
        for ss in &rivers.subsegs {
            let (x0, x1, z0, z1) = range(ss);
            for cz in z0..=z1 {
                for cx in x0..=x1 {
                    start[(cz * nx + cx) as usize + 1] += 1;
                }
            }
        }
        for c in 0..(nx * nz) as usize {
            start[c + 1] += start[c];
        }
        let mut fill = start.clone();
        let mut items = vec![0u32; start[(nx * nz) as usize] as usize];
        for (id, ss) in rivers.subsegs.iter().enumerate() {
            let (x0, x1, z0, z1) = range(ss);
            for cz in z0..=z1 {
                for cx in x0..=x1 {
                    let c = (cz * nx + cx) as usize;
                    items[fill[c] as usize] = id as u32;
                    fill[c] += 1;
                }
            }
        }
        rivers.origin = lo;
        rivers.cell_m = cell_m;
        rivers.nx = nx;
        rivers.nz = nz;
        rivers.start = start;
        rivers.items = items;
        rivers
    }

    /// The sub-points of every segment that can touch the region, by river then `k`.
    pub fn subpoints(&self) -> &[SubPoint] {
        &self.subpoints[..self.own_points]
    }

    /// The bytes the rivers hold, by capacity.
    pub fn bytes(&self) -> usize {
        self.subpoints.capacity() * std::mem::size_of::<SubPoint>()
            + self.segs.capacity() * std::mem::size_of::<RiverSeg>()
            + self.subsegs.capacity() * std::mem::size_of::<SubSeg>()
            + 4 * (self.start.capacity() + self.items.capacity())
    }

    /// Every drawn sub-segment's ends, by segment then `k`: consecutive sub-points, and each
    /// non-terminal segment's last sub-point with its receiving channel sample.
    pub fn sub_segments(&self) -> impl Iterator<Item = (&SubPoint, &SubPoint)> + '_ {
        self.segs
            .iter()
            .enumerate()
            .flat_map(move |(si, seg)| seg.drawn_pairs().map(move |j| self.pair(si, j)))
    }

    /// The ends of sub-segment `j` of segment `seg`.
    fn pair(&self, seg: usize, j: u32) -> (&SubPoint, &SubPoint) {
        ends(&self.subpoints, &self.segs[seg], j)
    }

    /// The carved height and the river at a texel at `dir` whose height is `h_m`, for texels
    /// `texel_m` wide. A pure function of `dir`, `h_m`, `texel_m` and the era's rivers inside
    /// the region's square. Flow follows the sub-points' tangents, lerped.
    ///
    /// Panics if `texel_m` exceeds twice the sub-point spacing: the gather and the index bound
    /// valleys by that texel, and a coarser one would silently drop candidates near the reach.
    pub fn texel(&self, dir: RenderDir, h_m: f64, texel_m: f64) -> RiverTexel {
        assert!(
            texel_m <= 2.0 * self.subpoint_m * (1.0 + 1e-9),
            "texel {texel_m} m is coarser than twice the sub-point spacing ({} m, so at most {} m): \
             the gather and the index would drop candidates near their reach",
            self.subpoint_m,
            2.0 * self.subpoint_m
        );
        let mut out = RiverTexel {
            h_m,
            hit: None,
            channel: false,
        };
        if self.subsegs.is_empty() {
            return out;
        }
        let p = dir.0.normalize();
        let Some((x, z)) = self.basis.dir_to_local(RenderDir(p)) else {
            return out;
        };
        let cx = ((x - self.origin[0]) / self.cell_m).floor();
        let cz = ((z - self.origin[1]) / self.cell_m).floor();
        if !(cx >= 0.0 && cz >= 0.0 && cx < f64::from(self.nx) && cz < f64::from(self.nz)) {
            return out;
        }
        let c = (cz as u32 * self.nx + cx as u32) as usize;
        struct Best {
            ribbon: f64,
            river: u32,
            k: u32,
            level: f64,
            fade: f64,
            speed: f64,
            tangent: DVec3,
            end_level: f32,
            end_lake: bool,
            half_width: f64,
            offset: f64,
        }
        let mut carved = h_m;
        let mut channel_bed = f64::INFINITY;
        let mut best: Option<Best> = None;
        let mut mouth_width = 0.0_f64;
        for &id in &self.items[self.start[c] as usize..self.start[c + 1] as usize] {
            let ss = &self.subsegs[id as usize];
            if plane_distance([x, z], ss.a, ss.b) > ss.reach_m {
                continue;
            }
            let (a, b) = self.pair(ss.seg as usize, ss.j);
            let (d, u, travel) = arc_distance(p, a.dir, b.dir);
            let w = 2.0 * f64::from(a.half_width_m);
            let (v, wall_slope) = valley(w, texel_m, ss.canyon);
            if d > v {
                continue;
            }
            let w_eff = channel_carve_width_m(w, texel_m);
            let (la, lb) = (f64::from(a.level_m), f64::from(b.level_m));
            let level = la + (lb - la) * u;
            let blend = smoothstep(v / 2.0, v, d);
            let cut = if d <= w_eff / 2.0 {
                let r = 2.0 * d / w_eff;
                let bed = level - f64::from(a.depth_m) * (1.0 - r * r);
                channel_bed = channel_bed.min(bed);
                bed
            } else {
                let bank = level + BANK_FREEBOARD_M + wall_slope * (d - w_eff / 2.0);
                bank + (h_m - bank) * blend
            };
            carved = carved.min(cut);
            // At a confluence the signed offsets of different branches can
            // cancel or reinforce each other across a texel. Give the mouth
            // a continuous patch inside the already carved channel, tapering
            // back to its physical width along the approach.
            let segment = &self.segs[ss.seg as usize];
            let half_width = w / 2.0;
            if segment.multi_join && ss.j + 1 == segment.count {
                let mouth = segment
                    .next
                    .as_ref()
                    .expect("a junction has a downstream sample");
                let radius = p.distance(mouth.dir) * EARTH_RADIUS_M;
                let coverage = 1.0 - smoothstep(texel_m, 3.0 * texel_m, radius);
                mouth_width = mouth_width.max(0.44 * texel_m * coverage);
            }
            if ss.channel {
                out.channel |= d <= w_eff / 2.0;
                continue;
            }
            let ribbon = half_width - d;
            let left = a.dir.cross(b.dir).dot(p) >= 0.0;
            let better = best.as_ref().is_none_or(|b| {
                ribbon > b.ribbon || (ribbon == b.ribbon && (a.river, a.k) < (b.river, b.k))
            });
            if better {
                let (sa, sb) = (f64::from(a.speed_mps), f64::from(b.speed_mps));
                best = Some(Best {
                    ribbon,
                    river: a.river,
                    k: a.k,
                    level,
                    fade: 1.0 - blend,
                    speed: sa + (sb - sa) * u,
                    tangent: flow_tangent(p, a.tangent, b.tangent, u, travel),
                    end_level: self.segs[ss.seg as usize].end_level_m,
                    end_lake: self.segs[ss.seg as usize].end_lake,
                    half_width,
                    offset: if left { d } else { -d },
                });
            }
        }
        if let Some(mut b) = best {
            // Both banks must use the same taper whichever branch wins.
            if mouth_width > b.half_width {
                b.half_width = mouth_width;
                b.ribbon = mouth_width - b.offset.abs();
            }
            let fade = b.fade as f32;
            if channel_bed.is_finite() && h_m >= f64::from(b.end_level) {
                // Seat the channel on its modeled bed even where fine terrain dips
                // below it. At a join keep the deepest bed of the meeting channels.
                carved = channel_bed;
            } else if !channel_bed.is_finite() && carved >= f64::from(b.end_level) {
                // The inner bank must clear its river. Let its lift fade to the surrounding
                // ground across the outer valley, otherwise the edge is a vertical step.
                let lift = (b.level + BANK_FREEBOARD_M - carved).max(0.0);
                carved += lift * f64::from(fade);
            }
            let (north, east) = RegionFrame {
                center: RenderDir(p),
            }
            .north_east();
            out.hit = Some(RiverHit {
                level_m: b.level as f32,
                ribbon_m: b.ribbon as f32,
                flow_east_mps: (b.speed * b.tangent.dot(east)) as f32,
                flow_north_mps: (b.speed * b.tangent.dot(north)) as f32,
                fade,
                half_width_m: b.half_width as f32,
                offset_m: b.offset as f32,
                backwater: b.end_lake && b.level <= f64::from(b.end_level) + BACKWATER_EPS_M,
            });
        }
        out.h_m = carved;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::BTreeMap;
    use timefly_core::cube::CubeFace;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::params::{RIVER_MIN_DISCHARGE_M3S, SUBPOINT_M};
    use timefly_core::hydrology::{HydroPrep, NodeSample, NodeSource};
    use timefly_core::region::REGION_SIZE_M;
    use timefly_core::testkit::shipped_table;
    use timefly_core::testkit::{RiverChain, lattice_walk, river_hydro};

    /// Odd and non-dyadic: the PosX face's middle row is exactly the equator, and its mean
    /// spacing (11.26 km) puts the node grid's second step at 3.0 km.
    const N: u32 = 819;
    const ROW: u32 = 409;
    const LAT: CubeLattice = CubeLattice { n: N };
    const HALF: f64 = REGION_SIZE_M / 2.0;
    const MIN_Q: f32 = RIVER_MIN_DISCHARGE_M3S as f32;
    const INNER_TEXEL_M: f64 = REGION_SIZE_M / 1024.0;

    fn eq(col: u32) -> u32 {
        LAT.node(CubeFace::PosX, col, ROW)
    }

    /// Metres east along the equator from the PosX face centre (east is render -Z there).
    fn along_m(d: DVec3) -> f64 {
        (-d.z).atan2(d.x) * EARTH_RADIUS_M
    }

    fn north_m(d: DVec3) -> f64 {
        d.y.clamp(-1.0, 1.0).asin() * EARTH_RADIUS_M
    }

    /// The point `east_m` east and `north_m` north of the PosX face centre (on the equator).
    fn at_m(east_m: f64, north_m: f64) -> DVec3 {
        let (lon, lat) = (east_m / EARTH_RADIUS_M, north_m / EARTH_RADIUS_M);
        DVec3::new(lat.cos() * lon.cos(), lat.sin(), -lat.cos() * lon.sin())
    }

    /// Whether the plane polyline of `points` (east, north in metres) crosses itself.
    fn crosses_itself(points: &[DVec3]) -> bool {
        let flat: Vec<[f64; 2]> = points.iter().map(|&p| [along_m(p), north_m(p)]).collect();
        (0..flat.len() - 1).any(|a| {
            (a + 2..flat.len() - 1)
                .any(|b| crossing_at(flat[a], flat[a + 1], flat[b], flat[b + 1]).is_some())
        })
    }

    /// In a surveyed canyon a river is as wide as anywhere, but digs less far into the walls,
    /// whatever it carries: three texels across instead of eight.
    #[test]
    fn a_river_keeps_a_surveyed_canyons_walls() {
        let texel_m = 293.0;
        for w in [20.0, 150.0, 400.0] {
            let ((plain, bank), (canyon, wall)) =
                (valley(w, texel_m, false), valley(w, texel_m, true));
            assert_eq!(plain, valley_half_width_m(w, texel_m));
            assert!(
                canyon <= 0.51 * plain && wall > 3.0 * bank,
                "{w}: {canyon} {plain}"
            );
            // Its bed still spans two texels, so that the water shows.
            assert!(
                canyon >= w.max(2.0 * texel_m) / 2.0 + texel_m,
                "{w}: {canyon}"
            );
        }
    }

    #[test]
    fn a_course_line_never_folds_back_over_itself() {
        // The Niger delta's spur (2026-12-08): south 6 km, then 4 km west and back 1 km
        // further south, then on south. The loop is cut at its 1 km neck.
        let path = [
            at_m(0.0, 0.0),
            at_m(0.0, -6_000.0),
            at_m(-4_000.0, -6_000.0),
            at_m(-4_000.0, -7_000.0),
            at_m(0.0, -7_000.0),
            at_m(0.0, -13_000.0),
        ];
        let flat = |_: RenderDir| 100.0;
        let points = course_points(&path, 250.0, true, &flat, &|_| false);
        let k_max = points.len() - 1;
        assert_eq!((points[0], points[k_max]), (path[0], path[5]));
        assert!(
            points.iter().all(|&p| along_m(p) > -1.0),
            "the spur is gone: {:?}",
            points.iter().map(|&p| along_m(p)).fold(0.0, f64::min)
        );
        assert!(points.len() < 60, "{} points for about 13 km", points.len());
        // A wide bend (neck wider than the corridor) is kept.
        let path = [
            at_m(0.0, 0.0),
            at_m(0.0, -6_000.0),
            at_m(-4_000.0, -6_000.0),
            at_m(-4_000.0, -9_000.0),
            at_m(0.0, -9_000.0),
        ];
        let points = course_points(&path, 250.0, true, &flat, &|_| false);
        assert!(points.iter().any(|&p| along_m(p) < -3_999.0));
        // Valleys that pull the moved points across each other on a zigzag line: the course
        // is cut where it crosses itself and laid again at even steps.
        let path = [
            at_m(0.0, 0.0),
            at_m(1_500.0, -1_500.0),
            at_m(0.0, -3_000.0),
            at_m(1_500.0, -4_500.0),
            at_m(0.0, -6_000.0),
        ];
        let ridge = |d: RenderDir| (along_m(d.0) - 2_500.0).abs().max(0.0);
        let raw = moved_course_points(&path, 250.0, true, &ridge, &|_| false);
        let points = course_points(&path, 250.0, true, &ridge, &|_| false);
        assert_eq!(points[0], path[0]);
        assert_eq!(points[points.len() - 1], path[4]);
        assert!(!crosses_itself(&points), "the course crosses itself");
        assert!(crosses_itself(&raw), "the valleys fold the moved points");
        // Equal steps along the cut line: no chord between neighbours is longer than a step.
        assert!(
            points
                .windows(2)
                .all(|w| (100.0..=250.0).contains(&metres_between(w[0], w[1])))
        );
        // A line that does not fold keeps its points exactly.
        let path = [at_m(0.0, 0.0), at_m(6_000.0, 0.0), at_m(9_000.0, 4_000.0)];
        assert_eq!(
            course_points(&path, 250.0, true, &flat, &|_| false),
            moved_course_points(&path, 250.0, true, &flat, &|_| false)
        );
    }

    #[test]
    fn a_course_line_is_followed_round_its_bends_and_onto_its_valley() {
        // On a plain: the line itself, its bend kept, at equal steps.
        let path = [at_m(0.0, 0.0), at_m(6_000.0, 0.0), at_m(9_000.0, 4_000.0)];
        let flat = |_: RenderDir| 100.0;
        let points = course_points(&path, 250.0, true, &flat, &|_| false);
        assert_eq!(points.len(), 45, "11 km at 250 m");
        assert_eq!((points[0], points[44]), (path[0], path[2]));
        for &p in &points {
            let off = arc_distance(p, path[0], path[1])
                .0
                .min(arc_distance(p, path[1], path[2]).0);
            assert!(off < 0.01, "{off} m off the line");
        }
        assert!(points.iter().any(|&p| metres_between(p, path[1]) < 1.0));
        // A valley 1 km left of a straight line: the course moves onto it between the
        // anchored ends, and only where the floor resolves the corridor.
        let path = [at_m(0.0, 0.0), at_m(10_000.0, 0.0)];
        let valley = |d: RenderDir| (north_m(d.0) - 1_000.0).abs();
        let points = course_points(&path, 250.0, true, &valley, &|_| false);
        let k_max = points.len() - 1;
        assert_eq!((points[0], points[k_max]), (path[0], path[1]));
        for &p in &points[8..k_max - 8] {
            assert!((north_m(p) - 1_000.0).abs() < 1.0, "{} m north", north_m(p));
        }
        assert!(
            points
                .windows(2)
                .all(|w| metres_between(w[0], w[1]) < 400.0)
        );
        let blind = course_points(&path, 250.0, false, &valley, &|_| false);
        assert!(blind.iter().all(|&p| north_m(p).abs() < 0.01));
        // Through a surveyed reach (the middle 4 km here) the course stays on its line,
        // whatever the floor: the Seine past the Eiffel Tower (2026-12-09).
        let held = |d: DVec3| (3_000.0..7_000.0).contains(&along_m(d));
        let kept = course_points(&path, 250.0, true, &valley, &held);
        for &p in &kept {
            let along = along_m(p);
            if (3_000.0..7_000.0).contains(&along) {
                assert!(north_m(p).abs() < 0.01, "{} m north at {along}", north_m(p));
            }
            if (500.0..1_500.0).contains(&along) || (8_500.0..9_500.0).contains(&along) {
                assert!(north_m(p) > 500.0, "{} m north at {along}", north_m(p));
            }
        }
    }

    fn col_along(col: u32) -> f64 {
        along_m(LAT.dir(eq(col)).0)
    }

    fn centre() -> RenderDir {
        LAT.dir(eq(ROW))
    }

    /// The main river: east along the equator row from column 380 to 440, then the ocean.
    fn main_chain(q: impl Fn(u32) -> f32, bed: impl Fn(f64) -> f64) -> RiverChain {
        let cols: Vec<u32> = (380..=440).collect();
        RiverChain {
            nodes: cols.iter().map(|&c| eq(c)).collect(),
            q: cols.iter().map(|&c| q(c)).collect(),
            bed: cols.iter().map(|&c| bed(col_along(c)) as f32).collect(),
            end: Down::Ocean(eq(441)),
        }
    }

    fn key(d: RenderDir) -> (DVec3, u32) {
        (d.0 * EARTH_RADIUS_M, 11)
    }

    fn build_at(
        hydro: &EraHydrology,
        centre: RenderDir,
        floor: &impl Fn(RenderDir) -> f64,
        budget: u32,
    ) -> RegionRivers {
        let mut b = RiverBuilder::new(
            hydro,
            &RegionFrame { center: centre },
            HALF,
            SUBPOINT_M,
            MIN_Q,
        );
        while !b.step(floor, &key, budget) {}
        b.finish()
    }

    fn build(hydro: &EraHydrology, floor: &impl Fn(RenderDir) -> f64) -> RegionRivers {
        build_at(hydro, centre(), floor, 997)
    }

    fn metres_between(a: DVec3, b: DVec3) -> f64 {
        a.cross(b).length().atan2(a.dot(b)) * EARTH_RADIUS_M
    }

    /// Sub-points by river.
    fn by_river(rr: &RegionRivers) -> BTreeMap<u32, Vec<SubPoint>> {
        let mut out: BTreeMap<u32, Vec<SubPoint>> = BTreeMap::new();
        for sp in rr.subpoints() {
            out.entry(sp.river).or_default().push(*sp);
        }
        out
    }

    /// The main chain over a flat plain at 100 m with a bed falling gently toward the sea,
    /// 200 m³/s throughout; the region centred on column `centre_col`.
    fn plain_rivers(centre_col: u32) -> (EraHydrology, RegionRivers) {
        let hydro = river_hydro(
            LAT,
            &[main_chain(|_| 200.0, |x| 60.0 - x * 1e-4)],
            Vec::new(),
        );
        let floor = |_: RenderDir| 100.0;
        let rivers = build_at(&hydro, LAT.dir(eq(centre_col)), &floor, 997);
        (hydro, rivers)
    }

    /// The Panama shots (2026-11-29): a river with no refined river upstream starts as a
    /// trickle, not at its full width. Its discharge grows along its first segment from what
    /// its unrefined tributaries bring (none here) to the node's own, so its width rises from 0
    /// at its head; segments below it keep their node's width throughout.
    #[test]
    fn a_source_grows_from_a_trickle_along_its_first_segment() {
        let (hydro, rivers) = plain_rivers(383);
        let source = hydro.rivers.index_of(eq(380)).expect("the source");
        let next = hydro.rivers.index_of(eq(381)).expect("the next node");
        let by = by_river(&rivers);
        let full = hydraulic_geometry(200.0).0 / 2.0;
        let head = &by[&source];
        assert!(head.len() > 5, "{} sub-points", head.len());
        assert!(
            head[0].half_width_m < 0.05 * full,
            "the head is {} m wide of {full}",
            head[0].half_width_m
        );
        assert!(
            head.windows(2)
                .all(|p| p[1].half_width_m >= p[0].half_width_m)
        );
        let last = head.last().unwrap();
        assert!(
            last.half_width_m > 0.8 * full,
            "the end {} of {full}",
            last.half_width_m
        );
        assert!(
            head.windows(2).all(|p| p[1].level_m <= p[0].level_m),
            "the level falls"
        );
        assert!(
            by[&next].iter().all(|p| p.half_width_m == full),
            "below the source"
        );
    }

    /// The Cameroon and Morocco shots (2026-12-16): a river's head rises as a spring just
    /// under the floor at its head, not in a slot cut down to the pass bed (40 m below the
    /// floor here), and falls to the pass bed by its first node, where the segment below takes
    /// over unchanged.
    #[test]
    fn a_source_rises_as_a_spring_under_the_floor() {
        // The plain stands 40 m over the pass bed (about 100 m at the source).
        let hydro = river_hydro(
            LAT,
            &[main_chain(|_| 200.0, |x| 60.0 - x * 1e-4)],
            Vec::new(),
        );
        let rivers = build_at(&hydro, LAT.dir(eq(383)), &|_: RenderDir| 140.0, 997);
        let source = hydro.rivers.index_of(eq(380)).expect("the source");
        let next = hydro.rivers.index_of(eq(381)).expect("the next node");
        let by = by_river(&rivers);
        let head = &by[&source];
        let top = f64::from(head[0].level_m);
        assert!(
            (top - (140.0 - SPRING_DEPTH_M)).abs() < 0.5,
            "the head's water stands at {top} m under a 140 m floor"
        );
        assert!(
            head.windows(2).all(|p| p[1].level_m <= p[0].level_m),
            "the level falls"
        );
        let below = f64::from(by[&next][0].level_m);
        assert!(
            below < 110.0,
            "the node below stands at {below} m, near its pass bed"
        );
        let end = f64::from(head.last().unwrap().level_m);
        assert!(
            end >= below && end - below < 3.0,
            "the head's last sub-point {end} m, the node {below} m"
        );
    }

    /// Headwaters (2026-12-16, the Cameroon and Morocco shots): with the fine floor, a source
    /// draws a thin stream up the valley above it, 2 m under the valley floor, narrowing from
    /// the source's width to a creek at the top, flowing down into the head.
    #[test]
    fn a_source_draws_a_headwater_up_its_valley() {
        let hydro = river_hydro(
            LAT,
            &[main_chain(|_| 20.0, |x| 60.0 - x * 1e-4)],
            Vec::new(),
        );
        let x0 = col_along(380);
        // West of the source the valley floor climbs 1 %; its sides climb 5 % across.
        let ground = move |d: RenderDir| {
            140.0 + 0.01 * (x0 - along_m(d.0)).max(0.0) + 0.05 * north_m(d.0).abs()
        };
        let mut b = RiverBuilder::new_fine(
            &hydro,
            &RegionFrame {
                center: LAT.dir(eq(383)),
            },
            HALF,
            SUBPOINT_M,
            MIN_Q,
            INNER_TEXEL_M,
        );
        while !b.step_fine(&ground, &key, &mut |d| Some(ground(d)), 4093) {}
        let source = hydro.rivers.index_of(eq(380)).expect("the source");
        let heads: Vec<&RiverSeg> = b
            .out
            .iter()
            .filter(|o| o.next.is_some_and(|n| n.river == source && n.k == 0) && o.river == source)
            .collect();
        assert_eq!(heads.len(), 1, "one headwater");
        let hw = heads[0];
        let head = hw.next.unwrap();
        let points = &b.subpoints[hw.first as usize..(hw.first + hw.count) as usize];
        assert_eq!(hw.drawn, hw.count);
        let length = f64::from(hw.count) * 0.5 * SUBPOINT_M;
        assert!(
            (38_000.0..=HEADWATER_MAX_M + SUBPOINT_M).contains(&length),
            "{length} m: the catchment's Hack length, capped"
        );
        for p in points {
            assert!(along_m(p.dir) < x0, "above the source");
            assert!(
                north_m(p.dir).abs() < 300.0,
                "on the valley floor: {}",
                north_m(p.dir)
            );
            // Its bends stray up to HEADWATER_BEND_M up the valley's 5 % sides.
            let under = ground(RenderDir(p.dir)) - f64::from(p.level_m);
            let most = SPRING_DEPTH_M + 0.05 * HEADWATER_BEND_M + 0.5;
            assert!(
                (SPRING_DEPTH_M - 0.5..most).contains(&under),
                "{under} m under the ground"
            );
        }
        let chain: Vec<SubPoint> = points.iter().copied().chain([head]).collect();
        for w in chain.windows(2) {
            assert!(w[1].level_m <= w[0].level_m, "{:?} -> {:?}", w[0], w[1]);
            assert!(w[1].bed_m <= w[0].bed_m);
            assert!(w[1].half_width_m >= w[0].half_width_m);
            assert!(w[0].tangent.dot(w[1].dir - w[0].dir) > 0.0, "flows down");
        }
        assert!(
            2.0 * points[0].half_width_m < 2.0,
            "a creek at the top: {} m",
            2.0 * points[0].half_width_m
        );
        let (w20, _) = hydraulic_geometry(20.0);
        assert_eq!(
            head.half_width_m,
            w20 / 2.0,
            "the source starts at its full width"
        );
    }

    /// The Salto Grande shot (2026-12-16): a river whose only water is a lake's outflow (its
    /// node beside the lake's exit, no river upstream) is no source. It rises as no spring and
    /// climbs no valley as a headwater: it leaves the lake at its pass bed and full width. Taken
    /// for a source, the Uruguay below the reservoir's lattice outlet stood 0.7 m over the
    /// reservoir on a headwater 650 m up the bank.
    #[test]
    fn a_lakes_outflow_rises_as_no_spring_and_draws_no_headwater() {
        use timefly_core::hydrology::{Lake, LakeKind};
        let lake = Lake {
            level_m: 70.0,
            spill_m: 70.0,
            kind: LakeKind::Open,
            inflow_m3s: 210.0,
            evaporation_m3s: 10.0,
            outflow_m3s: 200.0,
            area_km2: 100.0,
            exit: eq(379),
            surplus_m3s: 0.0,
        };
        let bed = |x: f64| 60.0 - x * 1e-4;
        let hydro = river_hydro(LAT, &[main_chain(|_| 200.0, bed)], vec![lake]);
        let x0 = col_along(380);
        // The same valley as a source's headwater climbs (above), about 35 m over the pass bed.
        let ground = move |d: RenderDir| {
            140.0 + 0.01 * (x0 - along_m(d.0)).max(0.0) + 0.05 * north_m(d.0).abs()
        };
        let mut b = RiverBuilder::new_fine(
            &hydro,
            &RegionFrame {
                center: LAT.dir(eq(383)),
            },
            HALF,
            SUBPOINT_M,
            MIN_Q,
            INNER_TEXEL_M,
        );
        while !b.step_fine(&ground, &key, &mut |d| Some(ground(d)), 4093) {}
        let outflow = hydro.rivers.index_of(eq(380)).expect("the outflow");
        let headwaters = b
            .out
            .iter()
            .filter(|o| o.river == outflow && o.next.is_some_and(|n| n.river == outflow))
            .count();
        assert_eq!(headwaters, 0, "a lake's outflow draws no headwater");
        let head = b
            .subpoints
            .iter()
            .find(|p| p.river == outflow)
            .expect("the outflow's head");
        let pass = bed(x0);
        assert!(
            (f64::from(head.level_m) - pass).abs() < 3.0,
            "the head's water stands at {} m: at its {pass} m pass bed, not under the 140 m floor",
            head.level_m
        );
        assert_eq!(
            head.half_width_m,
            hydraulic_geometry(200.0).0 / 2.0,
            "the outflow leaves the lake at its full width"
        );
    }

    /// A whole headwater, traced a few cells at a time as the page takes it.
    fn trace_headwater(
        head: DVec3,
        up: DVec3,
        cell_m: f64,
        max_m: f64,
        ground: &mut impl FnMut(DVec3) -> f64,
        rough: &impl Fn(DVec3) -> f64,
        stop: &impl Fn(DVec3) -> bool,
    ) -> Vec<DVec3> {
        let mut grid = HeadwaterGrid::new(head, up, cell_m, max_m);
        let whole = {
            let mut grid = grid.clone();
            assert!(grid.step(ground, rough, &mut u32::MAX.clone()));
            grid.course(stop)
        };
        let mut steps = 0;
        loop {
            let mut budget = 256;
            let done = grid.step(ground, rough, &mut budget);
            steps += 1;
            assert!(done || budget == 0, "a slice stops only when spent");
            if done {
                break;
            }
        }
        // Every cell is read once and flooded once.
        assert_eq!(steps, (2 * grid.rows * grid.cols).div_ceil(256));
        assert_eq!(grid.course(stop), whole);
        whole
    }

    /// A headwater ends at its divide: past a crest the ground falls away.
    #[test]
    fn a_headwater_ends_at_its_divide() {
        let x0 = 0.0;
        let crest = 10_000.0;
        let cell = 0.5 * SUBPOINT_M;
        let mut ground = |d: DVec3| {
            let up = x0 - along_m(d);
            100.0 + 0.01 * up.min(2.0 * crest - up) + 0.05 * north_m(d).abs()
        };
        let up = (at_m(-1.0, 0.0) - at_m(0.0, 0.0)).normalize();
        let course = trace_headwater(
            at_m(x0, 0.0),
            up,
            cell,
            HEADWATER_MAX_M,
            &mut ground,
            &|_| 0.0,
            &|_| false,
        );
        let top = course.last().copied().expect("a headwater");
        // Its channel head: the cells above drain under a square kilometre.
        assert!(
            (crest - 1_000.0..=crest).contains(&-along_m(top)),
            "ends {} m up for a crest {crest} m up",
            -along_m(top)
        );
        assert!(
            course.iter().all(|&p| north_m(p).abs() < 1.0),
            "up the valley's floor"
        );
        // A lake ends it where it reaches it.
        let course = trace_headwater(
            at_m(x0, 0.0),
            up,
            cell,
            HEADWATER_MAX_M,
            &mut ground,
            &|_| 0.0,
            &|d| along_m(d) < -3_200.0,
        );
        assert!((-3_500.0..-3_200.0).contains(&along_m(*course.last().unwrap())));
    }

    /// A headwater's level follows its ground's bumps and pits halfway, never rising downstream.
    #[test]
    fn a_headwater_level_splits_bumps_and_pits() {
        let fit = rising_fit([1.0, 3.0, 2.0, 4.0, 0.0, 6.0].into_iter());
        assert_eq!(fit, vec![1.0, 2.25, 2.25, 2.25, 2.25, 6.0]);
    }

    /// The largest distance of `points` from the great circle through `a` and `b` (m).
    fn off_chord_m(points: &[DVec3], a: DVec3, b: DVec3) -> f64 {
        let n = a.cross(b).normalize();
        points
            .iter()
            .map(|p| p.dot(n).abs().asin() * EARTH_RADIUS_M)
            .fold(0.0, f64::max)
    }

    /// The Panama shots: a segment on a plain, where the corridor finds no valley, wanders off
    /// its chord by up to a small fraction of its length instead of running ruler-straight, and
    /// still starts and ends on its nodes. Two regions refine it bit for bit the same.
    #[test]
    fn a_river_on_a_plain_wanders_off_its_chord() {
        let hydro = river_hydro(
            LAT,
            &[main_chain(|_| 200.0, |x| 60.0 - x * 1e-4)],
            Vec::new(),
        );
        let floor = |_: RenderDir| 100.0;
        let river = hydro.rivers.index_of(eq(405)).expect("a plain segment");
        let line = relaxed_centreline(&hydro, river, SUBPOINT_M, &floor);
        let (a, b) = (*line.first().unwrap(), *line.last().unwrap());
        assert_eq!(
            (a, b),
            (LAT.dir(eq(405)).0, LAT.dir(eq(406)).0),
            "on its nodes"
        );
        let len = LAT.distance_m(eq(405), eq(406));
        let off = off_chord_m(&line, a, b);
        assert!(
            off > 0.005 * len && off <= WOBBLE_AMPLITUDE_FRACTION * len * 1.001,
            "{off} m off a {len} m chord"
        );
        // The region's refinement follows the same course, from two regions.
        let here = by_river(&build_at(&hydro, LAT.dir(eq(405)), &floor, 997));
        let there = by_river(&build_at(&hydro, LAT.dir(eq(412)), &floor, 13));
        let course = |by: &BTreeMap<u32, Vec<SubPoint>>| -> Vec<[u64; 3]> {
            by[&river]
                .iter()
                .map(|p| p.dir.to_array().map(f64::to_bits))
                .collect()
        };
        assert_eq!(course(&here), course(&there), "two regions agree");
        // Too narrow to meander (λ = 11 w < 2 km): the refinement is the relaxed centreline,
        // so the builder and `relaxed_centreline` (the reality check's) wobble alike.
        let want: Vec<[u64; 3]> = line[..here[&river].len()]
            .iter()
            .map(|p| p.to_array().map(f64::to_bits))
            .collect();
        assert_eq!(
            course(&here),
            want,
            "the builder follows relaxed_centreline"
        );
        assert!(
            off_chord_m(
                &here[&river].iter().map(|p| p.dir).collect::<Vec<_>>(),
                a,
                b
            ) > 0.005 * len
        );
    }

    /// No wobble where the corridor holds a valley (a V along the chord: its floor is an
    /// interior minimum at offset 0) or on one of today's courses (both ends anchored).
    #[test]
    fn valleys_and_todays_courses_do_not_wobble() {
        let chain = main_chain(|_| 200.0, |x| 60.0 - x * 1e-4);
        let river_of = |h: &EraHydrology| h.rivers.index_of(eq(405)).unwrap();
        let (a, b) = (LAT.dir(eq(405)).0, LAT.dir(eq(406)).0);
        let valley = |d: RenderDir| 100.0 + north_m(d.0).abs() * 0.05;
        let hydro = river_hydro(LAT, std::slice::from_ref(&chain), Vec::new());
        let line = relaxed_centreline(&hydro, river_of(&hydro), SUBPOINT_M, &valley);
        assert!(
            off_chord_m(&line, a, b) < 1.0,
            "in a valley: {}",
            off_chord_m(&line, a, b)
        );
        let anchored =
            river_hydro(LAT, &[chain], Vec::new()).with_anchors(&[(eq(405), a), (eq(406), b)]);
        let flat = |_: RenderDir| 100.0;
        let line = relaxed_centreline(&anchored, river_of(&anchored), SUBPOINT_M, &flat);
        assert!(
            off_chord_m(&line, a, b) < 1.0,
            "on today's course: {}",
            off_chord_m(&line, a, b)
        );
    }

    /// The Niagara runs on along its surveyed reach to Lake Ontario's shore at Fort Niagara
    /// (43.262 N), past the lake's first node in the lattice; a river of no survey keeps the
    /// corridor.
    #[test]
    fn a_surveyed_river_runs_on_to_its_lakes_shore() {
        use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
        let lat = CubeLattice { n: 900 };
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let queenston = at(43.16206, -79.04665);
        let node = lat.nearest(queenston);
        let shore = (0..8)
            .filter_map(|s| lat.neighbours(node)[s])
            .max_by(|&a, &b| lat.dir(a).0.y.total_cmp(&lat.dir(b).0.y))
            .expect("a step north");
        let chain = RiverChain {
            nodes: vec![node],
            q: vec![5_800.0],
            bed: vec![80.0],
            end: Down::Lake(0, shore),
        };
        let lake = timefly_core::hydrology::Lake {
            level_m: 74.0,
            spill_m: 74.0,
            kind: timefly_core::hydrology::LakeKind::Open,
            inflow_m3s: 7_000.0,
            evaporation_m3s: 0.0,
            outflow_m3s: 7_000.0,
            area_km2: 18_960.0,
            exit: shore,
            surplus_m3s: 0.0,
        };
        let hydro = river_hydro(lat, &[chain], vec![lake]);
        let ends_at = |anchor: RenderDir| {
            let hydro = hydro.clone().with_anchors(&[(node, anchor.0)]);
            let line = into_lake(&hydro, node, shore)?;
            Some(geo_to_latlon(render_to_geo(RenderDir(*line.last()?))))
        };
        let (north, _) = ends_at(queenston).expect("the Niagara's own course");
        assert!(north > 43.255, "it ends at {north} N");
        assert_eq!(ends_at(at(43.16, -79.15)), None);
    }

    #[test]
    fn width_depth_and_speed_follow_hydraulic_geometry() {
        let (w, d) = hydraulic_geometry(200_000.0);
        assert!((w - 2236.0).abs() < 1.0, "{w}");
        assert!((d - 31.6).abs() < 0.2, "{d}");
        let (w20, d20) = hydraulic_geometry(20.0);
        assert!(
            (w20 - 5.0 * 20f32.sqrt()).abs() < 1e-3 && (d20 - 0.27 * 20f32.powf(0.39)).abs() < 1e-4
        );

        let (_, d100) = hydraulic_geometry(100.0);
        let (s, r) = river_speed_mps(d100, 0.02);
        assert!(r > 0.0 && (3.0..=6.0).contains(&s), "{s} {r}");
        assert!((s - (3.0 + 3.0 * r)).abs() < 1e-5);
        assert!(
            (rapid_from_speed(s) - r).abs() < 1e-5,
            "the shader's inverse"
        );

        let (_, d5k) = hydraulic_geometry(5000.0);
        let (s, r) = river_speed_mps(d5k, 1e-4);
        assert_eq!(r, 0.0);
        assert!((0.3..=3.0).contains(&s), "{s}");
        let manning = d5k.powf(2.0 / 3.0) * 1e-4f32.sqrt() / MANNING_N as f32;
        assert!((s - manning).abs() < 1e-5, "{s} vs {manning}");
        assert_eq!(rapid_from_speed(s), 0.0);

        // Lowland speeds clamp to [0.3, 3]; the rapids saturate at 6.
        assert_eq!(river_speed_mps(0.5, 1e-7).0, 0.3);
        assert_eq!(river_speed_mps(40.0, 0.0079).0, 3.0);
        assert_eq!(river_speed_mps(1.0, 0.2), (6.0, 1.0));
        assert_eq!(rapid_from_speed(7.0), 1.0);
    }

    // ---- A tilted plain (fix round 1 of Task 6). ----

    /// Task 5's first relaxation, kept to show the hazard: the lowest of all 49 grid points
    /// and of all 13 corridor offsets, edges included.
    fn legacy_centreline(
        hydro: &EraHydrology,
        river: u32,
        floor_at: &impl Fn(RenderDir) -> f64,
    ) -> Vec<DVec3> {
        let lattice = hydro.lattice;
        let corridor = corridor_m(&lattice);
        let relax = |node: u32| {
            let p = lattice.dir(node).0;
            let basis = RegionFrame {
                center: RenderDir(p),
            }
            .basis();
            let half = (NODE_SEARCH_GRID / 2) as i32;
            let step = corridor / f64::from(half);
            let mut best = (f64::INFINITY, i32::MAX, i32::MAX, p);
            for j in -half..=half {
                for i in -half..=half {
                    let index = (j + half) * NODE_SEARCH_GRID as i32 + (i + half);
                    let d = basis
                        .local_to_dir(f64::from(i) * step, -f64::from(j) * step)
                        .0;
                    let f = clean(floor_at(RenderDir(d)));
                    if (f, i * i + j * j, index) < (best.0, best.1, best.2) {
                        best = (f, i * i + j * j, index, d);
                    }
                }
            }
            best.3
        };
        let nodes = hydro.rivers.nodes();
        let n = &nodes[river as usize];
        let end = end_node(n, nodes);
        let (c0, c1) = (lattice.dir(n.node).0, lattice.dir(end).0);
        let p0 = relax(n.node);
        let p1 = if matches!(n.down, Down::River(_)) {
            relax(end)
        } else {
            c1
        };
        let k_max = sub_count(lattice.distance_m(n.node, end), SUBPOINT_M);
        let normal = chord_normal(p0, p1, c0, c1);
        let raw: Vec<f64> = (0..=k_max)
            .map(|k| {
                if k == 0 || k == k_max {
                    return 0.0;
                }
                let c = chord_point(p0, p1, t_of(k, k_max));
                let dir = across(c, normal);
                let half = (CORRIDOR_SAMPLES / 2) as i32;
                let mut best = (f64::INFINITY, i32::MAX, true, 0.0);
                for j in -half..=half {
                    let o = f64::from(j) * corridor / f64::from(half);
                    let f = clean(floor_at(RenderDir(offset_point(c, dir, o))));
                    if (f, j.abs(), j > 0) < (best.0, best.1, best.2) {
                        best = (f, j.abs(), j > 0, o);
                    }
                }
                best.3
            })
            .collect();
        smoothed_points(p0, p1, normal, &raw)
    }

    /// The tilted-plain fixture: a 50 m river (no meanders) along row 450 of the recent lattice
    /// (n = 900), on a plain falling 1e-3 along the river and 3e-3 across it.
    fn tilted_plain() -> (EraHydrology, impl Fn(RenderDir) -> f64, RenderDir) {
        let lat = CubeLattice { n: 900 };
        let at = |col: u32| lat.node(CubeFace::PosX, col, 450);
        let cols: Vec<u32> = (420..=480).collect();
        let hydro = river_hydro(
            lat,
            &[RiverChain {
                nodes: cols.iter().map(|&c| at(c)).collect(),
                q: vec![100.0; cols.len()],
                bed: cols
                    .iter()
                    .map(|&c| (500.0 - 1e-3 * along_m(lat.dir(at(c)).0)) as f32)
                    .collect(),
                end: Down::Ocean(at(481)),
            }],
            vec![],
        );
        let floor = |d: RenderDir| 400.0 - 1e-3 * along_m(d.0) + 3e-3 * north_m(d.0);
        (hydro, floor, lat.dir(at(450)))
    }

    /// Fix round 1's ruling: on a tilted plain, the corridor's lowest sample is at its edge, so
    /// relaxing to it sends every segment out sideways from its pinned node and back in (the
    /// hairpins). Only interior minima count now, so the river keeps to its coarse line: its
    /// nodes stay on it, and since 2026-11-29 a plain's sub-points wobble off it by at most
    /// [`WOBBLE_AMPLITUDE_FRACTION`] of the segment, with no leg longer than 1.5 sub-points.
    #[test]
    fn a_tilted_plain_leaves_the_river_on_its_line() {
        let (hydro, floor, centre) = tilted_plain();
        let rr = build_at(&hydro, centre, &floor, 997);
        let lat = hydro.lattice;
        let nodes = hydro.rivers.nodes();
        // The signed distance of a point from its segment's coarse line.
        let offset = |river: u32, p: DVec3| {
            let n = &nodes[river as usize];
            let (c0, c1) = (lat.dir(n.node).0, lat.dir(end_node(n, nodes)).0);
            p.dot(c0.cross(c1).normalize()).asin() * EARTH_RADIUS_M
        };
        let (mut subsegs, mut longest, mut wandered) = (0, 0.0f64, 0.0f64);
        for (a, b) in rr.sub_segments() {
            longest = longest.max(metres_between(a.dir, b.dir));
            subsegs += 1;
            let n = &nodes[a.river as usize];
            let len = lat.distance_m(n.node, end_node(n, nodes));
            let o = offset(a.river, a.dir);
            if a.k == 0 {
                assert!(o.abs() < 1.0, "node {} is {o:.1} m off its line", n.node);
            }
            assert!(
                o.abs() <= WOBBLE_AMPLITUDE_FRACTION * len + 1.0,
                "{o:.0} m off a {len:.0} m line"
            );
            wandered = wandered.max(o.abs());
        }
        assert!(subsegs > 500, "{subsegs} sub-segments");
        assert!(
            longest <= 1.5 * SUBPOINT_M,
            "a sub-segment of {longest:.0} m"
        );
        assert!(wandered > 10.0, "a plain wobbles: {wandered:.1} m at most");
        // The hazard: the old rule's centrelines on the same plain.
        let mut old_longest = 0.0f64;
        for river in by_river(&rr).keys() {
            let pts = legacy_centreline(&hydro, *river, &floor);
            for w in pts.windows(2) {
                old_longest = old_longest.max(metres_between(w[0], w[1]));
            }
        }
        assert!(
            old_longest > 3.0 * SUBPOINT_M,
            "the old rule's longest leg {old_longest:.0} m"
        );
    }

    /// Fix round 2: a valley 3.6 km beside the coarse line, where sub-points find an interior
    /// minimum (corridor reach 5C/6 = 3.4 km) but the nodes do not (2C/3 = 2.7 km, the border
    /// sample at 4.1 km is lower). Without a taper the smoothed k = 1 point jumps 2.6 km out of
    /// the pinned node; tapered over 3 sub-points, the river bends into the valley gradually.
    #[test]
    fn a_valley_beside_a_pinned_node_is_entered_gradually() {
        let lat = CubeLattice { n: 900 };
        let at = |col: u32| lat.node(CubeFace::PosX, col, 450);
        let row_north = north_m(lat.dir(at(450)).0);
        let cols: Vec<u32> = (420..=480).collect();
        let hydro = river_hydro(
            lat,
            &[RiverChain {
                nodes: cols.iter().map(|&c| at(c)).collect(),
                q: vec![100.0; cols.len()],
                bed: cols
                    .iter()
                    .map(|&c| (500.0 - 1e-3 * along_m(lat.dir(at(c)).0)) as f32)
                    .collect(),
                end: Down::Ocean(at(481)),
            }],
            vec![],
        );
        let axis = row_north + 3600.0;
        let floor =
            move |d: RenderDir| 400.0 - 1e-3 * along_m(d.0) + 0.05 * (north_m(d.0) - axis).abs();
        // The hazard: the nodes stay put, and the untapered smoothing leaves them sideways.
        for &c in &cols[..cols.len() - 1] {
            assert_eq!(
                relax_node(&lat, at(c), &floor),
                lat.dir(at(c)).0,
                "node {c} moved"
            );
        }
        let rr = build_at(&hydro, lat.dir(at(450)), &floor, 997);
        let rivers = by_river(&rr);
        let (mut longest, mut old_longest, mut in_valley) = (0.0f64, 0.0f64, 0);
        let mut same = 0;
        for (&river, sps) in &rivers {
            let pts = relaxed_centreline(&hydro, river, SUBPOINT_M, &floor);
            // The builder's centreline is the published one, bit for bit (no meanders at 50 m).
            for sp in sps {
                assert_eq!(
                    sp.dir.to_array().map(f64::to_bits),
                    pts[sp.k as usize].to_array().map(f64::to_bits)
                );
                same += 1;
            }
            for w in pts.windows(2) {
                longest = longest.max(metres_between(w[0], w[1]));
            }
            in_valley += pts
                .iter()
                .filter(|p| (north_m(**p) - axis).abs() < 300.0)
                .count();
            // The same corridor without the taper.
            let n = &hydro.rivers.nodes()[river as usize];
            let (c0, c1) = (
                lat.dir(n.node).0,
                lat.dir(end_node(n, hydro.rivers.nodes())).0,
            );
            let k_max = (pts.len() - 1) as u32;
            let normal = chord_normal(c0, c1, c0, c1);
            let raw: Vec<f64> = (0..=k_max)
                .map(|k| {
                    if k == 0 || k == k_max {
                        0.0
                    } else {
                        raw_offset(
                            chord_point(c0, c1, t_of(k, k_max)),
                            normal,
                            corridor_m(&lat),
                            0.0,
                            &floor,
                        )
                        .unwrap_or(0.0)
                    }
                })
                .collect();
            for w in smoothed_points(c0, c1, normal, &raw).windows(2) {
                old_longest = old_longest.max(metres_between(w[0], w[1]));
            }
        }
        assert!(
            old_longest > 4.0 * SUBPOINT_M,
            "untapered leg {old_longest:.0} m"
        );
        assert!(longest < 2.2 * SUBPOINT_M, "tapered leg {longest:.0} m");
        assert!(in_valley > 300, "{in_valley} points on the valley axis");
        assert!(same > 300, "{same} sub-points compared");
    }

    /// 2026-12-03 (the Gulf of Tonkin shots at 1 Ma): a valley 3 km beside a segment's chord
    /// that has an interior minimum only on alternate 1.5 km stretches, with ground level across
    /// the corridor between them (no minimum). Returning to the chord wherever the minimum
    /// vanished jumped the course 3 km sideways and back every stretch (square loops). Held,
    /// and limited to a metre across per metre along, the course enters the valley at 45° and
    /// stays in it.
    #[test]
    fn a_valley_that_comes_and_goes_keeps_the_course() {
        let lat = CubeLattice { n: 900 };
        let at = |col: u32| lat.node(CubeFace::PosX, col, 450);
        let row_north = north_m(lat.dir(at(450)).0);
        let cols: Vec<u32> = (440..=460).collect();
        let hydro = river_hydro(
            lat,
            &[RiverChain {
                nodes: cols.iter().map(|&c| at(c)).collect(),
                q: vec![100.0; cols.len()],
                bed: cols
                    .iter()
                    .map(|&c| (500.0 - 1e-3 * along_m(lat.dir(at(c)).0)) as f32)
                    .collect(),
                end: Down::Ocean(at(461)),
            }],
            vec![],
        );
        let axis = row_north + 3000.0;
        let floor = move |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0) - axis);
            let across = if a.rem_euclid(3000.0) < 1500.0 {
                0.05 * n.abs()
            } else {
                100.0
            };
            400.0 - 1e-3 * a + across
        };
        let (mut longest, mut old_longest, mut in_valley, mut points) = (0.0f64, 0.0f64, 0, 0);
        for (river, n) in hydro.rivers.nodes().iter().enumerate() {
            let (c0, c1) = (
                lat.dir(n.node).0,
                lat.dir(end_node(n, hydro.rivers.nodes())).0,
            );
            let normal = chord_normal(c0, c1, c0, c1);
            let pts = corridor_points(&hydro, river as u32, (c0, c1, normal), SUBPOINT_M, &floor);
            for w in pts.windows(2) {
                longest = longest.max(metres_between(w[0], w[1]));
            }
            // Away from the pinned ends, the course runs in the valley.
            let inner = &pts[pts.len() / 3..pts.len() * 2 / 3];
            points += inner.len();
            in_valley += inner
                .iter()
                .filter(|p| (north_m(**p) - axis).abs() < 300.0)
                .count();
            // The old rule: the nearest minimum, else back to the chord, unlimited.
            let k_max = (pts.len() - 1) as u32;
            let mut raw = vec![0.0; k_max as usize + 1];
            for k in 1..k_max as usize {
                let c = chord_point(c0, c1, t_of(k as u32, k_max));
                raw[k] = raw_offset(c, normal, corridor_m(&lat), raw[k - 1], &floor).unwrap_or(0.0);
            }
            taper(&mut raw, true, true);
            for w in smoothed_points(c0, c1, normal, &raw).windows(2) {
                old_longest = old_longest.max(metres_between(w[0], w[1]));
            }
        }
        assert!(
            old_longest > 2.5 * SUBPOINT_M,
            "the old rule's longest leg {old_longest:.0} m"
        );
        assert!(longest < 1.5 * SUBPOINT_M, "longest leg {longest:.0} m");
        assert!(
            in_valley * 10 > points * 9,
            "{in_valley} of {points} middle points in the valley"
        );
    }

    #[test]
    fn sidesteps_are_limited_both_ways_and_keep_the_ends() {
        let mut raw = vec![0.0, 900.0, 3000.0, 3000.0, -2000.0, -2000.0, 0.0];
        limit_sidesteps(&mut raw, 1000.0);
        assert_eq!(raw, vec![0.0, 900.0, 1900.0, 2900.0, 1900.0, 900.0, 0.0]);
        let mut raw = vec![0.0, 0.0, 0.0, 0.0, 5000.0, 0.0];
        limit_sidesteps(&mut raw, 1000.0);
        assert_eq!(raw, vec![0.0, 0.0, 0.0, 0.0, 1000.0, 0.0]);
        // Within the bound nothing moves.
        let mut raw = vec![0.0, 500.0, 900.0, 400.0, 0.0];
        limit_sidesteps(&mut raw, 500.0);
        assert_eq!(raw, vec![0.0, 500.0, 900.0, 400.0, 0.0]);
    }

    proptest! {
        #[test]
        fn limited_sidesteps_never_exceed_the_bound(
            mut raw in prop::collection::vec(-20_000.0f64..20_000.0, 2..80),
            step in 1.0f64..2_000.0,
        ) {
            let last = raw.len() - 1;
            raw[0] = 0.0;
            raw[last] = 0.0;
            limit_sidesteps(&mut raw, step);
            prop_assert_eq!(raw[0], 0.0);
            prop_assert_eq!(raw[last], 0.0);
            for w in raw.windows(2) {
                prop_assert!((w[1] - w[0]).abs() <= step * (1.0 + 1e-9));
            }
        }
    }

    #[test]
    fn alternating_floor_depths_keep_the_previous_channel() {
        let c = DVec3::X;
        let normal = DVec3::Z;
        let dir = across(c, normal);
        let sample = |deeper_right, previous| {
            raw_offset(c, normal, 600.0, previous, &|d| {
                let metres = d.0.dot(dir).asin() * EARTH_RADIUS_M;
                let left = (metres + 200.0).abs();
                let right = (metres - 200.0).abs() + if deeper_right { -4.0 } else { 4.0 };
                left.min(right)
            })
            .unwrap()
        };
        let first = sample(false, 0.0);
        assert_eq!(first, -200.0);
        assert_eq!(sample(true, 0.0), 200.0);
        assert_eq!(sample(true, first), first);
    }

    #[test]
    fn the_relaxed_river_lies_in_the_valley_floor() {
        // A 50 m river (no meanders) on the equator row; the valley's axis runs 3 km north.
        let hydro = river_hydro(LAT, &[main_chain(|_| 100.0, |a| 500.0 - 1e-3 * a)], vec![]);
        let floor =
            |d: RenderDir| 400.0 - 1e-3 * along_m(d.0) + 0.05 * (north_m(d.0) - 3000.0).abs();
        let rr = build(&hydro, &floor);
        let rivers = by_river(&rr);
        assert!(rivers.len() >= 15, "{} segments in reach", rivers.len());
        let mut checked = 0;
        for (&river, sps) in &rivers {
            // The hazard: the coarse line is the equator, 3 km off the axis.
            let coarse = LAT.dir(hydro.rivers.nodes()[river as usize].node).0;
            assert!(north_m(coarse).abs() < 1e-6);
            let relaxed = relaxed_centreline(&hydro, river, SUBPOINT_M, &floor);
            for sp in sps {
                let p = relaxed[sp.k as usize];
                assert!(
                    (north_m(p) - 3000.0).abs() < 300.0,
                    "{river}/{}: {}",
                    sp.k,
                    north_m(p)
                );
                // The builder's centreline is the published relaxation (no meanders at 50 m).
                assert_eq!(
                    sp.dir.to_array().map(f64::to_bits),
                    p.to_array().map(f64::to_bits)
                );
                checked += 1;
            }
        }
        assert!(checked > 300, "{checked}");
    }

    /// Pass beds falling 2% eastward from 3000 m at column 380.
    fn steep_bed(a: f64) -> f64 {
        3000.0 - 0.02 * (a - col_along(380))
    }

    #[test]
    fn incision_follows_a_gorge_below_the_pass_bed() {
        let hydro = river_hydro(LAT, &[main_chain(|_| 100.0, steep_bed)], vec![]);
        let g0 = col_along(405) + 3000.0;
        let gorge = |a: f64| (g0..=g0 + 10_000.0).contains(&a);
        let floor = |d: RenderDir| {
            let a = along_m(d.0);
            steep_bed(a) + 0.05 * north_m(d.0).abs() - if gorge(a) { 800.0 } else { 0.0 }
        };
        let rr = build(&hydro, &floor);
        let mut inside = 0;
        for sp in rr.subpoints() {
            let a = along_m(sp.dir);
            if !gorge(a) {
                continue;
            }
            inside += 1;
            // The hazard: the floor is 800 m under the pass bed here.
            assert!(
                sp.coarse_m < steep_bed(a) - 799.0,
                "{} vs {}",
                sp.coarse_m,
                steep_bed(a)
            );
            assert!(
                (f64::from(sp.bed_m) - sp.coarse_m).abs() < 1.0,
                "bed {} floor {}",
                sp.bed_m,
                sp.coarse_m
            );
        }
        assert!(inside >= 15, "{inside} sub-points in the gorge");
    }

    // ---- Random valleys over a tree with two confluences. ----

    /// Main river on the equator row (columns 380..=440); tributary A down column 400 from row
    /// 395, joining at (400, 409); tributary B up column 420 from row 424, joining at (420, 409).
    fn tree(main_slope: f64) -> EraHydrology {
        let bed = |a: f64| 2000.0 - main_slope * (a - col_along(380));
        // λ = 11·w ≥ 2.4 km on the main river: it meanders on flat ground.
        let main = main_chain(
            |c| 2000.0 + if c >= 400 { 900.0 } else { 0.0 } + if c >= 420 { 400.0 } else { 0.0 },
            bed,
        );
        let trib = |col: u32, from_row: u32, step: usize, count: u32, q: f32| {
            let start = LAT.node(CubeFace::PosX, col, from_row);
            let nodes = lattice_walk(&LAT, start, step, count);
            let at_junction = bed(col_along(col));
            let len = nodes.len();
            RiverChain {
                q: vec![q; len],
                bed: (0..len)
                    .map(|k| (at_junction + 40.0 * (len - k) as f64) as f32)
                    .collect(),
                nodes,
                end: Down::River(eq(col)),
            }
        };
        river_hydro(
            LAT,
            &[
                main,
                trib(400, 395, 6, 13, 900.0),
                trib(420, 424, 2, 14, 400.0),
            ],
            vec![],
        )
    }

    #[test]
    fn opposing_tributaries_meet_the_main_stem_at_distinct_samples() {
        let main = main_chain(|_| 2000.0, |_| 100.0);
        let tributary = |row, step| RiverChain {
            nodes: lattice_walk(&LAT, LAT.node(CubeFace::PosX, 400, row), step, 9),
            q: vec![400.0; 10],
            bed: vec![110.0; 10],
            end: Down::River(eq(400)),
        };
        let hydro = river_hydro(LAT, &[main, tributary(399, 6), tributary(419, 2)], vec![]);
        let rivers = build(&hydro, &|_| 100.0);
        let nodes = hydro.rivers.nodes();
        let mut joins = Vec::new();
        for (a, b) in rivers.sub_segments() {
            if a.river != b.river && nodes[b.river as usize].node == eq(400) {
                let sample = rivers
                    .subpoints()
                    .iter()
                    .find(|p| p.river == b.river && p.k == b.k)
                    .unwrap();
                assert_eq!(sample.dir, b.dir);
                assert_eq!(sample.level_m, b.level_m);
                joins.push(b.k);
            }
        }
        joins.sort_unstable();
        assert_eq!(joins, [0, 0, 2]);
    }

    /// A rolling valley field: a plane falling east, walls, and random pits and humps.
    fn valley_field(
        bumps: Vec<(f64, f64, f64, f64)>,
        gorge: (f64, f64),
    ) -> impl Fn(RenderDir) -> f64 {
        move |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0));
            let mut f = 2000.0 - 2e-3 * (a - col_along(380)) + 0.02 * n.abs();
            for &(ba, bn, amp, r) in &bumps {
                let q = ((a - ba).powi(2) + (n - bn).powi(2)) / (r * r);
                f += amp * (-q).exp();
            }
            if (gorge.0..=gorge.0 + 8000.0).contains(&a) {
                f -= gorge.1;
            }
            f
        }
    }

    fn bump_strategy() -> impl Strategy<Value = Vec<(f64, f64, f64, f64)>> {
        let span = col_along(440) - col_along(380);
        prop::collection::vec(
            (
                col_along(380)..col_along(380) + span,
                -60_000.0f64..60_000.0,
                -300.0f64..300.0,
                2_000.0f64..20_000.0,
            ),
            0..12,
        )
    }

    /// Every sub-point of every gathered segment, through the builder's internals, so
    /// confluences and the steps between segments are covered.
    fn all_points(b: &RiverBuilder) -> Vec<(usize, Vec<SubPoint>)> {
        (0..b.segs.len())
            .filter(|&s| b.segs[s].role != Role::Window)
            .map(|s| {
                (
                    s,
                    (0..=b.segs[s].last_k())
                        .map(|k| b.sub_point(s, k, &key))
                        .collect(),
                )
            })
            .collect()
    }

    fn built<'h>(hydro: &'h EraHydrology, floor: &impl Fn(RenderDir) -> f64) -> RiverBuilder<'h> {
        let mut b = RiverBuilder::new(
            hydro,
            &RegionFrame { center: centre() },
            HALF,
            SUBPOINT_M,
            MIN_Q,
        );
        while !b.step(floor, &key, 4093) {}
        b
    }

    /// [`built`] with the fine floor (water-fit Task 4), reading the fine ground from `fine`.
    fn built_fine<'h>(
        hydro: &'h EraHydrology,
        floor: &impl Fn(RenderDir) -> f64,
        fine: &impl Fn(RenderDir) -> f64,
    ) -> RiverBuilder<'h> {
        let mut b = RiverBuilder::new_fine(
            hydro,
            &RegionFrame { center: centre() },
            HALF,
            SUBPOINT_M,
            MIN_Q,
            INNER_TEXEL_M,
        );
        while !b.step_fine(floor, &key, &mut |d| Some(fine(d)), 4093) {}
        b
    }

    /// Water-fit Task 4: a pass bed that runs flat 40 m over its valley floor for 100 km (a
    /// lattice depression the coarse plan filled; too short for the graph to grade it, Task 9),
    /// falling away 85–110 km downstream of the region's square. The coarse window (60 km)
    /// cannot see the fall, so the coarse rule leaves the river standing on its pass bed above
    /// both banks in the square's last 20 km; the fine floor's window (120 km) lowers it into
    /// the valley.
    #[test]
    fn a_flat_pass_bed_over_a_lower_valley_is_lowered_onto_it() {
        let drop = col_along(423);
        let bed = move |a: f64| {
            if a <= drop - 100_000.0 {
                2000.0 + 1e-4 * (drop - 100_000.0 - a)
            } else if a <= drop {
                2000.0
            } else {
                (2000.0 - 100.0 * (a - drop) / 24_000.0).max(1900.0)
            }
        };
        let hydro = river_hydro(LAT, &[main_chain(|_| 300.0, bed)], vec![]);
        let floor = |d: RenderDir| 1960.0 + 0.02 * north_m(d.0).abs();
        // In the region's square (the sub-points it draws), 65–110 km above the fall.
        let basis = RegionFrame { center: centre() }.basis();
        let inside = |sp: &SubPoint| {
            basis
                .dir_to_local(RenderDir(sp.dir))
                .is_some_and(|(x, z)| x.abs() <= HALF && z.abs() <= HALF)
        };
        let near = |sp: &SubPoint| {
            inside(sp) && (drop - 110_000.0..=drop - 65_000.0).contains(&along_m(sp.dir))
        };
        let coarse = built(&hydro, &floor).finish();
        let floating = coarse
            .subpoints()
            .iter()
            .filter(|sp| near(sp) && f64::from(sp.level_m) > floor(RenderDir(sp.dir)) + 30.0)
            .count();
        assert!(floating > 10, "the coarse rule floats: {floating}");
        let fine = built_fine(&hydro, &floor, &floor).finish();
        let mut checked = 0;
        for sp in fine.subpoints().iter().filter(|sp| near(sp)) {
            checked += 1;
            let ground = floor(RenderDir(sp.dir));
            assert!(
                f64::from(sp.level_m) <= ground + 1e-3,
                "level {} over ground {ground}: {sp:?}",
                sp.level_m
            );
        }
        assert!(checked > 10, "{checked} sub-points checked");
    }

    /// Water-fit Task 4: a river ending in a lake the fine check lowered ends at the lake's new
    /// level, its bed falling to it; one ending in a dropped lake ends at the height its basin
    /// drains to, with no receiving water.
    #[test]
    fn a_river_ends_at_its_lakes_fitted_level() {
        use timefly_core::hydrology::{Lake, LakeKind};
        let bed = |a: f64| 2000.0 - 1e-3 * (a - col_along(380));
        let level = bed(col_along(440)) as f32 - 1.0;
        let mut chain = main_chain(|_| 300.0, bed);
        chain.end = Down::Lake(0, eq(441));
        let lake = Lake {
            level_m: level,
            spill_m: level,
            kind: LakeKind::Open,
            inflow_m3s: 300.0,
            evaporation_m3s: 10.0,
            outflow_m3s: 290.0,
            area_km2: 100.0,
            exit: eq(441),
            surplus_m3s: 0.0,
        };
        let hydro = river_hydro(LAT, &[chain], vec![lake]);
        let floor = move |d: RenderDir| bed(along_m(d.0)) - 5.0 + 0.02 * north_m(d.0).abs();
        let last = hydro
            .rivers
            .nodes()
            .iter()
            .position(|n| matches!(n.down, Down::Lake(..)))
            .unwrap() as u32;
        for (fit, end_level, end_bed) in [
            (None, level, f64::from(level)),
            (
                Some(LakeFit::Lowered(level - 60.0)),
                level - 60.0,
                f64::from(level - 60.0),
            ),
            (
                Some(LakeFit::Dry(level - 80.0)),
                f32::NEG_INFINITY,
                f64::from(level - 80.0),
            ),
        ] {
            let fits: Vec<(u16, LakeFit)> = fit.map(|f| (0, f)).into_iter().collect();
            let mut b = RiverBuilder::new(
                &hydro,
                &RegionFrame {
                    center: LAT.dir(eq(434)),
                },
                HALF,
                SUBPOINT_M,
                MIN_Q,
            )
            .with_lake_fits(&fits);
            while !b.step(&floor, &key, 4093) {}
            assert_eq!(b.path.end_level(last), end_level, "{fit:?}");
            let s = b.segs.iter().position(|g| g.river == last).unwrap();
            let end = b.sub_point(s, b.segs[s].k_max, &key);
            assert!(f64::from(end.bed_m) <= end_bed + 1e-3, "{fit:?}: {end:?}");
            // The bed still never rises downstream along the terminal segment.
            let beds: Vec<f32> = (0..=b.segs[s].k_max)
                .map(|k| b.sub_point(s, k, &key).bed_m)
                .collect();
            assert!(beds.windows(2).all(|w| w[1] <= w[0]), "{fit:?}: {beds:?}");
        }
    }

    /// The New Orleans shot (2026-12-08): the fine floor finds a delta's channel below the sea
    /// in the ground and lowers the bed under it, but the water never stands below the sea the
    /// river ends in; the level holds at 0 where the bed would put it lower.
    #[test]
    fn a_river_never_stands_below_the_sea_it_ends_in() {
        let hydro = river_hydro(
            LAT,
            &[main_chain(
                |_| 3000.0,
                |x| 4.0 - (x - col_along(380)) * 1e-5,
            )],
            vec![],
        );
        let floor = |_: RenderDir| 3.0;
        // A dredged channel 12 m below the sea along the river's course.
        let fine = |d: RenderDir| {
            if north_m(d.0).abs() < 600.0 {
                -12.0
            } else {
                3.0
            }
        };
        let mut b = RiverBuilder::new_fine(
            &hydro,
            &RegionFrame {
                center: LAT.dir(eq(436)),
            },
            HALF,
            SUBPOINT_M,
            MIN_Q,
            INNER_TEXEL_M,
        );
        while !b.step_fine(&floor, &key, &mut |d| Some(fine(d)), 4093) {}
        let points: Vec<SubPoint> = all_points(&b).into_iter().flat_map(|(_, p)| p).collect();
        let below = points
            .iter()
            .filter(|sp| f64::from(sp.bed_m) - LEVEL_BELOW_BED * f64::from(sp.depth_m) < -1.0)
            .count();
        assert!(
            below > 10,
            "the bed falls below the sea at {below} sub-points"
        );
        for sp in &points {
            assert!(sp.level_m >= 0.0, "{sp:?}");
            // Held at the sea, it flows at the slowest lowland speed (silty, not clear).
            if f64::from(sp.bed_m) - LEVEL_BELOW_BED * f64::from(sp.depth_m) < -1e-3 {
                assert_eq!(sp.speed_mps, LOWLAND_SPEED_MS[0] as f32, "{sp:?}");
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: timefly_core::testkit::proptest_cases(16), ..ProptestConfig::default() })]

        /// The fine floor keeps the level and the bed from rising downstream, through
        /// confluences, over fine ground with pits the coarse floor does not see.
        #[test]
        fn the_fine_level_never_rises_downstream(
            bumps in bump_strategy(),
            main_slope in prop_oneof![Just(1e-4), 1e-4f64..2e-2],
            pit_m in 0.0f64..60.0,
        ) {
            let hydro = tree(main_slope);
            let floor = valley_field(bumps, (0.0, 0.0));
            let fine = |d: RenderDir| floor(d) - pit_m * (along_m(d.0) / 3_000.0).sin().abs();
            let b = built_fine(&hydro, &floor, &fine);
            let points = all_points(&b);
            let first: BTreeMap<u32, SubPoint> =
                points.iter().map(|(s, p)| (b.segs[*s].river, p[0])).collect();
            let mut steps = 0;
            for (s, p) in &points {
                for w in p.windows(2) {
                    prop_assert!(w[1].level_m <= w[0].level_m, "{:?} -> {:?}", w[0], w[1]);
                    prop_assert!(w[1].bed_m <= w[0].bed_m);
                    steps += 1;
                }
                if let Some(down) = b.segs[*s].down
                    && let Some(next) = first.get(&down)
                {
                    let last = p.last().unwrap();
                    prop_assert!(next.level_m <= last.level_m, "{last:?} -> {next:?}");
                    steps += 1;
                }
            }
            prop_assert!(steps > 500, "{steps}");
        }

        #[test]
        fn the_level_never_rises_downstream(
            bumps in bump_strategy(),
            gorge_at in 0.0f64..1.0,
            gorge_m in 0.0f64..500.0,
            main_slope in prop_oneof![Just(1e-4), 1e-4f64..2e-2],
        ) {
            let hydro = tree(main_slope);
            let g = col_along(380) + gorge_at * (col_along(440) - col_along(380));
            let floor = valley_field(bumps, (g, gorge_m));
            let b = built(&hydro, &floor);
            let points = all_points(&b);
            let first: BTreeMap<u32, SubPoint> =
                points.iter().map(|(s, p)| (b.segs[*s].river, p[0])).collect();
            let mut steps = 0;
            let mut confluences = 0;
            for (s, p) in &points {
                for w in p.windows(2) {
                    prop_assert!(w[1].level_m <= w[0].level_m, "{:?} -> {:?}", w[0], w[1]);
                    prop_assert!(w[1].bed_m <= w[0].bed_m);
                    steps += 1;
                }
                if let Some(down) = b.segs[*s].down
                    && let Some(next) = first.get(&down)
                {
                    let last = p.last().unwrap();
                    prop_assert!(next.level_m <= last.level_m, "{last:?} -> {next:?}");
                    confluences += u32::from(hydro.rivers.upstream(down).len() > 1);
                    steps += 1;
                }
            }
            prop_assert!(steps > 500, "{steps}");
            prop_assert!(confluences >= 2, "both confluences are checked: {confluences}");
        }

        #[test]
        fn incision_never_cuts_below_the_window_rule(
            bumps in bump_strategy(),
            gorge_at in 0.0f64..1.0,
            gorge_m in 100.0f64..500.0,
        ) {
            let hydro = tree(2e-3);
            // The gorge inside the region's reach (columns 397-421; the square spans 396-422).
            let g = col_along(397) + gorge_at * (col_along(421) - col_along(397) - 8000.0);
            let floor = valley_field(bumps, (g, gorge_m));
            let b = built(&hydro, &floor);
            let mut incised = 0;
            for (s, p) in all_points(&b) {
                let seg = &b.segs[s];
                for sp in p {
                    let m = seg.m_at(sp.k);
                    let pass = b.path.pass_bed(seg.river, m);
                    let after = b.path.pass_bed(seg.river, m - INCISION_WINDOW_M);
                    let rule = pass.min(sp.coarse_m).min(after);
                    // f32 storage rounds the f64 bed by at most half an ulp (1.2e-4 m here).
                    prop_assert!(f64::from(sp.bed_m) >= rule - 1e-3,
                        "bed {} rule {rule} (pass {pass}, floor {}, after {after})", sp.bed_m, sp.coarse_m);
                    if f64::from(sp.bed_m) < pass - 1.0 {
                        incised += 1;
                    }
                }
            }
            prop_assert!(incised > 0, "the gorge cuts below the pass bed");
        }
    }

    /// Flat ground (pass slope 1e-4) or steep (1e-2), with a 200 m river.
    fn meander_case(q: f32, slope: f64) -> (EraHydrology, impl Fn(RenderDir) -> f64) {
        let bed = move |a: f64| 1000.0 - slope * (a - col_along(380));
        let hydro = river_hydro(LAT, &[main_chain(|_| q, bed)], vec![]);
        let floor = move |d: RenderDir| bed(along_m(d.0)) - 2.0 + 0.05 * north_m(d.0).abs();
        (hydro, floor)
    }

    /// Each sub-point's distance from its relaxed (pre-meander) position, by river.
    fn meander_offsets(hydro: &EraHydrology, floor: &impl Fn(RenderDir) -> f64) -> Vec<f64> {
        let rr = build(hydro, floor);
        let mut out = Vec::new();
        for (river, sps) in by_river(&rr) {
            let relaxed = relaxed_centreline(hydro, river, SUBPOINT_M, floor);
            for sp in sps {
                out.push(metres_between(sp.dir, relaxed[sp.k as usize]));
            }
        }
        assert!(out.len() > 300);
        out
    }

    #[test]
    fn meanders_grow_on_flat_ground_and_vanish_in_steep_valleys() {
        let (w, _) = hydraulic_geometry(1600.0);
        assert!((w - 200.0).abs() < 1e-3, "{w}");
        let amplitude = MEANDER_AMPLITUDE_PER_WIDTH * f64::from(w);
        let (flat, flat_floor) = meander_case(1600.0, 1e-4);
        let offsets = meander_offsets(&flat, &flat_floor);
        let max = offsets.iter().copied().fold(0.0, f64::max);
        assert!(max > 0.3 * amplitude, "flat: {max} of {amplitude}");
        assert!(max <= amplitude, "flat: {max} of {amplitude}");
        let moved = offsets.iter().filter(|&&o| o > 1.0).count();
        assert!(
            moved * 2 > offsets.len(),
            "most sub-points move: {moved}/{}",
            offsets.len()
        );

        let (steep, steep_floor) = meander_case(1600.0, 1e-2);
        assert!(
            meander_offsets(&steep, &steep_floor)
                .iter()
                .all(|&o| o == 0.0),
            "no meanders in a steep valley"
        );
    }

    #[test]
    fn small_rivers_do_not_meander() {
        let (w, _) = hydraulic_geometry(100.0);
        assert!((w - 50.0).abs() < 1e-3, "{w}");
        // On this flat ground a wider river meanders at full amplitude (the slope term is 1)...
        let flat = 1.0 - smoothstep(MEANDER_FLAT_SLOPE[0], MEANDER_FLAT_SLOPE[1], 1e-4);
        assert_eq!(flat, 1.0);
        // ...but λ = 550 m is under the 2 km floor.
        let (small, floor) = meander_case(100.0, 1e-4);
        assert!(meander_offsets(&small, &floor).iter().all(|&o| o == 0.0));
    }

    /// The main branch into river node `v`: the largest discharge.
    fn main_up(hydro: &EraHydrology, v: u32) -> u32 {
        let nodes = hydro.rivers.nodes();
        *hydro
            .rivers
            .upstream(v)
            .iter()
            .max_by(|&&a, &&b| {
                nodes[a as usize]
                    .discharge_m3s
                    .total_cmp(&nodes[b as usize].discharge_m3s)
            })
            .unwrap()
    }

    #[test]
    fn meanders_meet_at_shared_nodes() {
        let hydro = tree(1e-4);
        let floor = valley_field(vec![(col_along(400), 2000.0, -30.0, 6000.0)], (0.0, 0.0));
        let rr = build(&hydro, &floor);
        let first: BTreeMap<u32, SubPoint> = by_river(&rr)
            .into_iter()
            .map(|(r, sps)| (r, sps[0]))
            .collect();
        let bits = |v: DVec3| v.to_array().map(f64::to_bits);
        let (mut shared, mut swung, mut confluences) = (0, 0, 0);
        // Not where a tributary is led on into a river's side.
        for seg in rr.segs.iter().filter(|s| !s.early) {
            let Some(next) = seg.next else { continue };
            // The incoming segment's own t = 1 point is the outgoing one's start.
            assert_eq!(bits(seg.end_dir), bits(next.dir), "river {}", seg.river);
            let down = hydro.rivers.nodes()[seg.river as usize].down;
            let Down::River(v) = down else { panic!() };
            if let Some(start) = first.get(&v) {
                assert_eq!(bits(seg.end_dir), bits(start.dir));
                shared += 1;
                let relaxed = relaxed_centreline(&hydro, v, SUBPOINT_M, &floor)[0];
                let swing = metres_between(start.dir, relaxed);
                swung += u32::from(swing > 1.0);
                if hydro.rivers.upstream(v).len() > 1 && seg.river == main_up(&hydro, v) {
                    // At a confluence the normal follows the main stem (east-flowing), not the
                    // tributary: the swing is north-south.
                    confluences += 1;
                    let east = along_m(start.dir) - along_m(relaxed);
                    assert!(swing > 1.0 && east.abs() < 0.2 * swing, "{east} of {swing}");
                }
            }
        }
        assert!(shared > 20, "{shared}");
        // The confluences at columns 400 and 420 (Task 11e: the relaxation reach widened for the
        // joining paths takes in 420's, which lay just past it).
        assert_eq!(confluences, 2);
        assert!(swung > 10, "the shared nodes meander: {swung}");
    }

    #[test]
    fn a_texel_on_the_centreline_is_below_the_level() {
        let (hydro, floor) = meander_case(1600.0, 1e-4);
        let rr = build(&hydro, &floor);
        let mut n = 0;
        for sp in rr.subpoints() {
            let t = rr.texel(RenderDir(sp.dir), sp.coarse_m + 50.0, INNER_TEXEL_M);
            let hit = t.hit.expect("the centreline is in the river");
            assert!(t.h_m < f64::from(sp.level_m), "{} vs {}", t.h_m, sp.level_m);
            assert!(
                (t.h_m - f64::from(sp.level_m - sp.depth_m)).abs() < 0.05,
                "{}",
                t.h_m
            );
            assert!(
                (hit.ribbon_m - sp.half_width_m).abs() < 0.5,
                "{}",
                hit.ribbon_m
            );
            assert!((hit.level_m - sp.level_m).abs() < 0.05);
            assert_eq!(hit.fade, 1.0);
            let speed = hit.flow_east_mps.hypot(hit.flow_north_mps);
            assert!(
                (speed - sp.speed_mps).abs() < 0.05,
                "{speed} vs {}",
                sp.speed_mps
            );
            // Eastward flow on an eastward river.
            assert!(hit.flow_east_mps > 0.5 * speed);
            n += 1;
        }
        assert!(n > 300);
    }

    #[test]
    fn fine_terrain_dips_cannot_suspend_the_river_above_its_bed() {
        let (hydro, floor) = meander_case(1600.0, 1e-4);
        let rr = build(&hydro, &floor);
        let sp = rr.subpoints()[rr.subpoints().len() / 2];
        let dir = RenderDir(sp.dir);
        let low = rr.texel(dir, f64::from(sp.level_m) - 65.0, INNER_TEXEL_M);
        let high = rr.texel(dir, f64::from(sp.level_m) + 10.0, INNER_TEXEL_M);
        let level = low.hit.unwrap().level_m;
        assert_eq!(level, high.hit.unwrap().level_m);
        assert_eq!(low.h_m, high.h_m);
        assert!((f64::from(level) - low.h_m - f64::from(sp.depth_m)).abs() < 0.05);
    }

    /// The texel's flow as a vector in the era frame.
    fn flow_vector(d: DVec3, hit: &RiverHit) -> DVec3 {
        let (north, east) = RegionFrame {
            center: RenderDir(d),
        }
        .north_east();
        east * f64::from(hit.flow_east_mps) + north * f64::from(hit.flow_north_mps)
    }

    #[test]
    fn flow_turns_smoothly_along_a_meandering_river() {
        // w = 200 m on flat ground: λ = 2.2 km, A = 300 m, a bend every few sub-points.
        let (hydro, floor) = meander_case(1600.0, 1e-4);
        let rr = build(&hydro, &floor);
        // The centreline in flow order (one river: rivers ascend along the row), each
        // segment's start shared with the previous one's closing point.
        let line: Vec<DVec3> = by_river(&rr).values().flatten().map(|s| s.dir).collect();
        // Its sharpest discrete curvature: the turn at a vertex over the mean of its chords.
        let mut kappa = 0.0f64;
        for w in line.windows(3) {
            let (c0, c1) = (w[1] - w[0], w[2] - w[1]);
            let turn = c0.cross(c1).length().atan2(c0.dot(c1));
            let mean = 0.5 * (metres_between(w[0], w[1]) + metres_between(w[1], w[2]));
            kappa = kappa.max(turn / mean);
        }
        let step = INNER_TEXEL_M;
        let bound = 1.3 * kappa * step + 0.002;
        // The hazard: a chord switch turns by a whole vertex angle, about κ × 500 m.
        assert!(kappa * SUBPOINT_M > bound, "{kappa}");
        assert!(
            kappa * step > 5f64.to_radians(),
            "a meandering river: {kappa}"
        );
        // Texels every `step` metres of arc along the centreline.
        let (mut prev, mut worst, mut samples) = (None::<DVec3>, 0.0f64, 0);
        let mut carry = 0.0;
        for w in line.windows(2) {
            let len = metres_between(w[0], w[1]);
            let mut s = carry;
            while s < len {
                let d = chord_point(w[0], w[1], s / len);
                let hit = rr
                    .texel(RenderDir(d), 1000.0, step)
                    .hit
                    .expect("on the river");
                let f = flow_vector(d, &hit);
                if let Some(p) = prev {
                    let turn = p.cross(f).length().atan2(p.dot(f));
                    worst = worst.max(turn);
                    assert!(
                        turn <= bound,
                        "{}° > {}°",
                        turn.to_degrees(),
                        bound.to_degrees()
                    );
                }
                prev = Some(f);
                samples += 1;
                s += step;
            }
            carry = s - len;
        }
        assert!(samples > 500, "{samples}");
        println!(
            "worst turn {:.2}° per texel; bound {:.2}°; κ max {kappa:.2e} /m",
            worst.to_degrees(),
            bound.to_degrees()
        );
    }

    #[test]
    fn flow_is_continuous_at_nodes() {
        // Joins along the main river and at a confluence, on meandering flat ground.
        let hydro = tree(1e-4);
        let floor = valley_field(vec![(col_along(400), 2000.0, -30.0, 6000.0)], (0.0, 0.0));
        let rr = build(&hydro, &floor);
        let first: BTreeMap<u32, SubPoint> = by_river(&rr)
            .into_iter()
            .map(|(r, sps)| (r, sps[0]))
            .collect();
        let bits = |v: DVec3| v.to_array().map(f64::to_bits);
        let (mut joins, mut confluences) = (0, 0);
        // Not where a tributary is led on into a river's side.
        for seg in rr.segs.iter().filter(|s| !s.early) {
            let Some(next) = seg.next else { continue };
            let Down::River(v) = hydro.rivers.nodes()[seg.river as usize].down else {
                panic!()
            };
            let Some(start) = first.get(&v) else { continue };
            // Both sides of the node give its tangent.
            assert_eq!(
                bits(next.tangent),
                bits(start.tangent),
                "river {} -> {v}",
                seg.river
            );
            let hit = rr
                .texel(RenderDir(start.dir), 1000.0, INNER_TEXEL_M)
                .hit
                .unwrap();
            let f = flow_vector(start.dir, &hit).normalize();
            assert!(
                f.dot(start.tangent) > 1.0 - 1e-9,
                "the node's flow is its tangent"
            );
            joins += 1;
            confluences += u32::from(hydro.rivers.upstream(v).len() > 1);
        }
        assert!(joins > 20 && confluences >= 2, "{joins} {confluences}");
    }

    #[test]
    #[should_panic(expected = "twice the sub-point spacing")]
    fn a_texel_coarser_than_twice_the_subpoint_panics() {
        let (hydro, floor) = meander_case(1600.0, 1e-4);
        let rr = build(&hydro, &floor);
        rr.texel(centre(), 1000.0, 2.0 * SUBPOINT_M * 1.01);
    }

    #[test]
    fn banks_hold_the_river() {
        let (hydro, floor) = meander_case(1600.0, 1e-4);
        let rr = build(&hydro, &floor);
        let frame = RegionFrame { center: centre() };
        let (w, _) = hydraulic_geometry(1600.0);
        let w_eff = f64::from(w).max(CHANNEL_MIN_TEXELS * INNER_TEXEL_M);
        let (mut banks, mut raised, mut channel) = (0, 0, 0);
        let mut shoulders = 0;
        let step = INNER_TEXEL_M;
        // Every 500 m along 200 km of river, 37.5 m apart across its 1.2 km valley half-width.
        for row in 0..400 {
            for col in 0..81 {
                let x = -100_000.0 + 500.0 * f64::from(row) + 0.37 * step;
                let z = -1_500.0 + 37.5 * f64::from(col) + 0.11;
                let d = frame.local_to_dir(x, z);
                // A plain beside the channel, its detail dipping up to 7 m under the pass bed.
                let h = 1000.0 - 1e-4 * (along_m(d.0) - col_along(380)) - 4.0
                    + 3.0 * (x / 700.0).sin() * (z / 450.0).cos();
                let t = rr.texel(d, h, INNER_TEXEL_M);
                let Some(hit) = t.hit else { continue };
                let outside = f64::from(hit.ribbon_m) < (f64::from(w) - w_eff) / 2.0;
                if !outside {
                    channel += 1;
                    continue;
                }
                if hit.fade < 1.0 {
                    if (0.15..0.85).contains(&hit.fade) {
                        let hold = f64::from(hit.level_m) + BANK_FREEBOARD_M;
                        let low = hold - 40.0;
                        let shoulder = rr.texel(d, low, INNER_TEXEL_M);
                        assert!((shoulder.h_m - (low + 40.0 * f64::from(hit.fade))).abs() < 1e-3);
                        shoulders += 1;
                    }
                    continue;
                }
                banks += 1;
                let hold = f64::from(hit.level_m) + BANK_FREEBOARD_M;
                raised += u32::from(h < hold);
                assert!(t.h_m >= hold - 1e-3, "{} vs {hold} at ({x}, {z})", t.h_m);
            }
        }
        assert!(channel > 100 && banks > 1000, "{channel} {banks}");
        assert!(raised > 100, "the dips would flood the banks: {raised}");
        assert!(shoulders > 100, "{shoulders} graded outer-bank samples");
    }

    #[test]
    fn banks_do_not_rise_out_of_the_sea() {
        // A lowland river reaching the ocean at column 441; the region sits on its mouth.
        let mouth = col_along(441);
        let hydro = river_hydro(
            LAT,
            &[main_chain(|_| 1600.0, |a| 1e-4 * (mouth - a))],
            vec![],
        );
        let floor = |d: RenderDir| 1e-4 * (mouth - along_m(d.0)) - 1.0 + 0.05 * north_m(d.0).abs();
        let (w, _) = hydraulic_geometry(1600.0);
        let w_eff = f64::from(w).max(CHANNEL_MIN_TEXELS * INNER_TEXEL_M);
        let rr = build_at(&hydro, LAT.dir(eq(438)), &floor, 997);
        let last = rr
            .subpoints()
            .iter()
            .max_by(|a, b| along_m(a.dir).total_cmp(&along_m(b.dir)))
            .unwrap();
        let (mut sea, mut land) = (0, 0);
        for step in 0..40 {
            // Beside the last sub-points, 400 m north of the channel, in the inner half-valley.
            let d = RegionFrame {
                center: RenderDir(last.dir),
            }
            .local_to_dir(-150.0 * f64::from(step), -400.0);
            for h in [-30.0, 0.2] {
                let t = rr.texel(d, h, INNER_TEXEL_M);
                let Some(hit) = t.hit else { continue };
                if hit.fade < 1.0 || f64::from(hit.ribbon_m) >= (f64::from(w) - w_eff) / 2.0 {
                    continue;
                }
                if h < 0.0 {
                    // Under the sea the river ends in: no levee.
                    assert_eq!(t.h_m, h);
                    sea += 1;
                } else {
                    assert!(t.h_m >= f64::from(hit.level_m) + BANK_FREEBOARD_M - 1e-3);
                    land += 1;
                }
            }
        }
        assert!(sea > 10 && land > 10, "{sea} {land}");
    }

    // ---- A real pass over a synthetic continent. ----

    /// A continent around the PosX face centre with radial ridges and valleys, ocean beyond.
    fn continent(d: RenderDir) -> f64 {
        let p = d.0.normalize();
        let r = p.x.clamp(-1.0, 1.0).acos();
        let theta = p.z.atan2(p.y);
        1800.0 * (1.0 - r / 0.45)
            + 250.0 * (7.0 * theta).sin() * (r * 30.0).cos()
            + 120.0 * (p.y * 40.0).sin()
    }

    struct Terrain;

    impl NodeSource for Terrain {
        fn node(&self, dir: RenderDir) -> NodeSample {
            NodeSample {
                elevation_m: continent(dir) as f32,
                ice: 0.0,
            }
        }

        fn data_lakes(&self) -> bool {
            false
        }
    }

    fn pass(n: u32) -> EraHydrology {
        let table = shipped_table();
        let climate = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        let mut prep = HydroPrep::with_lake_levels(CubeLattice { n }, YearsBp(0.0), &[]);
        while !prep.step(&Terrain, &climate, &table, 50_000) {}
        prep.finish()
    }

    /// Brute force over the global graph: every refined segment with a sub-point inside the
    /// window of a point a reach or down segment needs (its own sub-points, and the speed's
    /// slope point its half baseline up), and every segment within that baseline downstream of a
    /// reach segment, is gathered.
    fn assert_gather_is_complete(hydro: &EraHydrology, centre: RenderDir) -> usize {
        let mut b = RiverBuilder::new(
            hydro,
            &RegionFrame { center: centre },
            HALF,
            SUBPOINT_M,
            MIN_Q,
        );
        let gathered: std::collections::BTreeSet<u32> = b.segs.iter().map(|s| s.river).collect();
        let nodes = hydro.rivers.nodes();
        let refined = |i: u32| nodes[i as usize].discharge_m3s >= MIN_Q;
        let needs: Vec<(u32, f64, Role)> = b
            .segs
            .iter()
            .filter(|s| s.role != Role::Window)
            .map(|s| {
                let half = speed_slope_half_m(width_m(nodes[s.river as usize].discharge_m3s));
                (s.river, s.m_start + half, s.role)
            })
            .collect();
        let mut checked = 0;
        for (river, top, role) in needs {
            let mut stack: Vec<u32> = hydro.rivers.upstream(river).to_vec();
            while let Some(u) = stack.pop() {
                if !refined(u) {
                    continue;
                }
                b.path.ensure(u);
                let (m_down, len) = (b.path.m_down(u), b.path.len(u));
                let k_max = sub_count(len, SUBPOINT_M);
                let inside = (0..k_max)
                    .any(|k| m_down + (1.0 - t_of(k, k_max)) * len - INCISION_WINDOW_M <= top);
                if inside {
                    assert!(gathered.contains(&u), "{u} is in the window above {river}");
                    checked += 1;
                    stack.extend_from_slice(hydro.rivers.upstream(u));
                }
            }
            if role == Role::Reach {
                let mut left = speed_slope_half_m(width_m(nodes[river as usize].discharge_m3s));
                let mut j = river;
                while let Down::River(d) = nodes[j as usize].down {
                    if !refined(d) || left <= 0.0 {
                        break;
                    }
                    assert!(
                        gathered.contains(&d),
                        "{d} is within the speed baseline below {river}"
                    );
                    b.path.ensure(d);
                    left -= b.path.len(d);
                    j = d;
                }
            }
        }
        checked
    }

    #[test]
    fn the_gather_holds_every_window() {
        let east = RegionFrame { center: centre() }.local_to_dir(100_000.0, 0.0);
        assert!(assert_gather_is_complete(&tree(3e-4), centre()) > 20);
        assert!(assert_gather_is_complete(&tree(3e-4), east) > 20);
        // A finer pass whose straight steps near the face centre (30.4 km) end just inside the
        // window plus the slope baseline (30.5 km), where a short gather would stop.
        let hydro = pass(419);
        let count = hydro.rivers.nodes().len() as u32;
        let mut checked = 0;
        for i in (0..count).step_by((count / 150).max(1) as usize) {
            checked += assert_gather_is_complete(
                &hydro,
                hydro.lattice.dir(hydro.rivers.nodes()[i as usize].node),
            );
        }
        assert!(checked > 20, "{checked}");
    }

    /// Every field of a sub-point, as bits.
    type Bits = (u32, [u64; 3], u64, u32, u32, u32, u32, u32, u32, [u64; 3]);

    fn bits(sps: &[SubPoint]) -> Vec<Bits> {
        sps.iter()
            .map(|s| {
                (
                    s.k,
                    s.dir.to_array().map(f64::to_bits),
                    s.coarse_m.to_bits(),
                    s.bed_m.to_bits(),
                    s.level_m.to_bits(),
                    s.half_width_m.to_bits(),
                    s.depth_m.to_bits(),
                    s.speed_mps.to_bits(),
                    s.rapid.to_bits(),
                    s.tangent.to_array().map(f64::to_bits),
                )
            })
            .collect()
    }

    /// Asserts two regions agree on every segment both refine; returns (shared, in one only).
    fn agree(a: &BTreeMap<u32, Vec<SubPoint>>, b: &BTreeMap<u32, Vec<SubPoint>>) -> (usize, usize) {
        let mut shared = 0;
        for (river, sa) in a {
            if let Some(sb) = b.get(river) {
                assert_eq!(bits(sa), bits(sb), "river {river}");
                shared += 1;
            }
        }
        let only_one = a.keys().filter(|r| !b.contains_key(r)).count()
            + b.keys().filter(|r| !a.contains_key(r)).count();
        (shared, only_one)
    }

    /// Task 11b, fix round 2: a node on one of today's burnt courses relaxes to its anchor, as
    /// far as the anchor bound from its node, and regions 100 km apart along the river still
    /// agree on every segment they share. (The gather's widening for the anchors is pinned by
    /// [`the_gather_reaches_a_course_relaxed_to_its_anchors`].)
    #[test]
    fn anchored_nodes_relax_to_their_anchors_from_any_region() {
        let base = tree(3e-4);
        let spacing = LAT.mean_spacing_m();
        let north = |v: u32, frac: f64| {
            let c = LAT.dir(v).0;
            offset_point(c, DVec3::Y - c * c.y, frac * spacing)
        };
        let anchors: Vec<(u32, DVec3)> = (395..=425)
            .map(|c| (eq(c), north(eq(c), TODAY_RIVER_ANCHOR_MAX_SPACINGS)))
            .collect();
        let hydro = base.clone().with_anchors(&anchors);
        let floor = |d: RenderDir| {
            2030.0 - 3e-4 * (along_m(d.0) - col_along(380)) + 0.02 * north_m(d.0).abs()
        };
        let k = hydro.rivers.index_of(eq(410)).unwrap();
        let line = relaxed_centreline(&hydro, k, SUBPOINT_M, &floor);
        assert_eq!(line[0], anchors[15].1);
        assert!(
            (metres_between(line[0], LAT.dir(eq(410)).0) / spacing
                - TODAY_RIVER_ANCHOR_MAX_SPACINGS)
                .abs()
                < 1e-6
        );
        // Unanchored, the same node stays near its lattice point on this valley-less floor.
        let plain = relaxed_centreline(&base, k, SUBPOINT_M, &floor);
        assert!(metres_between(plain[0], LAT.dir(eq(410)).0) < 0.5 * spacing);
        let east = RegionFrame { center: centre() }.local_to_dir(100_000.0, 0.0);
        let a = by_river(&build_at(&hydro, centre(), &floor, 997));
        let b = by_river(&build_at(&hydro, east, &floor, u32::MAX));
        let (shared, only_one) = agree(&a, &b);
        assert!(shared >= 15 && only_one > 0, "{shared} {only_one}");
    }

    /// Task 11b, fix round 3: a region whose edge lies just past the old relaxation reach,
    /// C(1 + √2), from an anchored course, on its anchors' side, still gathers it, so the river
    /// its neighbour carves into it is carved there too. On a coarse lattice (46 km spacing) the
    /// anchors (0.75 spacings) plus a valley at the corridor's far interior sample (5C/6) put the
    /// channel's valley about 2.7 km past the old reach.
    #[test]
    fn the_gather_reaches_a_course_relaxed_to_its_anchors() {
        let lat = CubeLattice { n: 200 };
        let row = 100;
        let at = |c: u32| lat.node(CubeFace::PosX, c, row);
        let spacing = lat.mean_spacing_m();
        let corridor = corridor_m(&lat);
        let cols: Vec<u32> = (80..=120).collect();
        let chain = RiverChain {
            nodes: cols.iter().map(|&c| at(c)).collect(),
            q: vec![500.0; cols.len()],
            bed: cols
                .iter()
                .map(|&c| 900.0 - 5.0 * f64::from(c - 80) as f32 as f64)
                .map(|b| b as f32)
                .collect(),
            end: Down::Ocean(at(121)),
        };
        let north_of = |c: DVec3, m: f64| {
            let t = (DVec3::Y - c * c.y).normalize();
            offset_point(c, t, m)
        };
        let reach = TODAY_RIVER_ANCHOR_MAX_SPACINGS * spacing;
        let anchors: Vec<(u32, DVec3)> = (90..=110)
            .map(|c| (at(c), north_of(lat.dir(at(c)).0, reach)))
            .collect();
        let hydro = river_hydro(lat, &[chain], Vec::new()).with_anchors(&anchors);
        // A valley `reach + 5C/6` north of the row: the corridor's far interior sample.
        let row_north = north_m(lat.dir(at(100)).0);
        let valley = reach + 5.0 * corridor / 6.0;
        let floor = |d: RenderDir| {
            let y = north_m(d.0) - row_north;
            1000.0 - 1e-4 * along_m(d.0) + 0.05 * (y - valley).abs()
        };
        let build = |centre: RenderDir| {
            let mut b = RiverBuilder::new(
                &hydro,
                &RegionFrame { center: centre },
                HALF,
                SUBPOINT_M,
                MIN_Q,
            );
            while !b.step(&floor, &key, 997) {}
            b.finish()
        };
        let texel = 2.0 * SUBPOINT_M;
        let w = f64::from(hydraulic_geometry(500.0).0);
        let old = LOCAL_SLACK * gather_reach_m(w, w, corridor * (1.0 + SQRT_2), SUBPOINT_M);
        // The widened reach, stated here rather than read from `relax_reach_m`, which the test
        // covers.
        let widened = (corridor * SQRT_2).max(reach) + corridor;
        let new = LOCAL_SLACK * gather_reach_m(w, w, widened, SUBPOINT_M);
        // A's south edge: past the old reach (plus the gather's sampling slack), inside the new.
        let edge = old + 0.5 * spacing / (spacing / GATHER_SAMPLE_M).ceil() + 800.0;
        assert!(edge < new, "{edge} {new}");
        let middle = lat.dir(at(100));
        let a_frame = RegionFrame { center: middle }.local_to_dir(0.0, -(edge + HALF));
        let a = build(a_frame);
        let b = build(middle);
        // The hazard: B's channel valley reaches into A. Its northernmost anchored sub-point,
        // moved north by three quarters of its valley's half-width, lies inside A.
        let v = valley_half_width_m(w, texel);
        let anchored = |sp: &SubPoint| {
            let n = &hydro.rivers.nodes()[sp.river as usize];
            hydro.anchor(n.node).is_some()
                && hydro.anchor(end_node(n, hydro.rivers.nodes())).is_some()
        };
        let a_east = |d: DVec3| RegionFrame { center: a_frame }.dir_to_local(RenderDir(d));
        let top = b
            .subpoints()
            .iter()
            .filter(|sp| anchored(sp) && a_east(sp.dir).is_some_and(|(x, _)| x.abs() < 0.5 * HALF))
            .max_by(|x, y| north_m(x.dir).total_cmp(&north_m(y.dir)))
            .expect("anchored sub-points");
        let p = RenderDir(north_of(top.dir, 0.75 * v));
        let (x, z) = RegionFrame { center: a_frame }.dir_to_local(p).unwrap();
        assert!(
            x.abs() <= HALF && z.abs() <= HALF,
            "the probe lies outside A: ({x}, {z})"
        );
        let tb = b.texel(p, floor(p), texel);
        assert!(tb.hit.is_some(), "B's valley does not reach the probe");
        // The two regions agree there.
        assert_eq!(a.texel(p, floor(p), texel), tb);
    }

    #[test]
    fn refined_rivers_are_the_same_from_any_region() {
        // Hand-built: a meandering river with two confluences, regions 100 km apart along it,
        // so one region's downstream edge falls between a segment and its down segment.
        let hydro = tree(3e-4);
        // The floor stands 30 m over the pass bed, with a 1 km notch 100 m deep every 35 km:
        // after each notch the bed holds for a window's length at B(notch ⊕ L), so the far end
        // of every window decides beds, and a region that gathered too short a window differs.
        let floor = |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0));
            let notch = if (a - col_along(380)).rem_euclid(35_000.0) < 1000.0 {
                100.0
            } else {
                0.0
            };
            2030.0 - 3e-4 * (a - col_along(380)) + 0.02 * n.abs() - notch
        };
        let east = RegionFrame { center: centre() }.local_to_dir(100_000.0, 0.0);
        let a = by_river(&build_at(&hydro, centre(), &floor, 997));
        let b = by_river(&build_at(&hydro, east, &floor, u32::MAX));
        let (shared, only_one) = agree(&a, &b);
        assert!(shared >= 15 && only_one > 0, "{shared} {only_one}");
        let moving = a
            .values()
            .flatten()
            .filter(|s| s.speed_mps > 0.3 && s.rapid == 0.0)
            .count();
        assert!(moving > 100, "Manning speeds, not a clamp: {moving}");

        // A real pass over a synthetic continent.
        let hydro = pass(75);
        let floor =
            |d: RenderDir| continent(d) + 40.0 * (d.0.y * 3000.0).sin() * (d.0.z * 2100.0).cos();
        // Centre on the largest river within the continent's middle.
        let big = hydro
            .rivers
            .nodes()
            .iter()
            .filter(|n| hydro.lattice.dir(n.node).0.x > 0.995)
            .max_by(|a, b| a.discharge_m3s.total_cmp(&b.discharge_m3s))
            .expect("rivers on the continent");
        let a_centre = hydro.lattice.dir(big.node);
        let b_centre = RegionFrame { center: a_centre }.local_to_dir(100_000.0, 30_000.0);
        let a = by_river(&build_at(&hydro, a_centre, &floor, 997));
        let b = by_river(&build_at(&hydro, b_centre, &floor, u32::MAX));
        let (shared, only_one) = agree(&a, &b);
        assert!(shared >= 4, "{shared} shared segments");
        assert!(only_one > 0, "the two regions gather different sets");
        // The step budget changes nothing.
        let again = by_river(&build_at(&hydro, a_centre, &floor, 1));
        assert_eq!(
            a.values().map(|s| bits(s)).collect::<Vec<_>>(),
            again.values().map(|s| bits(s)).collect::<Vec<_>>()
        );
    }

    // ---- Joining paths (Task 11e). ----

    /// A burnt canyon along the equator row (the main chain, every node anchored at its own
    /// centre, the canyon floor 600 m and falling gently east) under a 1,500 m plateau, and a
    /// tributary T2 → T1 → the canyon node at column 410, T1 one row north. A 3,000 m ridge runs
    /// east–west between T1 and the canyon (4–7 km north), from 30 km west of column 410 to 3 km
    /// east of it. A side valley leaves T1 east for 6 km, then turns south into the canyon, its
    /// floor falling evenly from 1,000 m to the canyon's 600 m. Returns the pass, the floor, T1's
    /// river index and the canyon node.
    fn side_valley() -> (EraHydrology, impl Fn(RenderDir) -> f64, u32, u32) {
        let a410 = col_along(410);
        let s = north_m(LAT.dir(LAT.node(CubeFace::PosX, 410, ROW - 1)).0);
        let main = main_chain(|_| 3000.0, |a| 600.0 - 1e-4 * (a - a410));
        let t2 = LAT.node(CubeFace::PosX, 410, ROW - 2);
        let t1 = LAT.node(CubeFace::PosX, 410, ROW - 1);
        let trib = RiverChain {
            nodes: vec![t2, t1],
            q: vec![100.0, 100.0],
            bed: vec![950.0, 900.0],
            end: Down::River(eq(410)),
        };
        let anchors: Vec<(u32, DVec3)> = main.nodes.iter().map(|&v| (v, LAT.dir(v).0)).collect();
        let hydro = river_hydro(LAT, &[main, trib], vec![]).with_anchors(&anchors);
        let valley_len = 6000.0 + s;
        let floor = move |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0));
            let canyon = 600.0 - 1e-4 * (a - a410);
            if n.abs() < 1000.0 {
                return canyon;
            }
            // The valley: east along n = s, then south along a = a410 + 6 km.
            let east = (a - a410).clamp(0.0, 6000.0);
            let leg1 = ((a - (a410 + east)).powi(2) + (n - s).powi(2)).sqrt();
            let south = n.clamp(0.0, s);
            let leg2 = ((a - (a410 + 6000.0)).powi(2) + (n - south).powi(2)).sqrt();
            let along_valley = if leg1 <= leg2 {
                east
            } else {
                6000.0 + (s - south)
            };
            if leg1.min(leg2) < 800.0 {
                return 1000.0 - 400.0 * along_valley / valley_len;
            }
            if (4000.0..7000.0).contains(&n) && (a410 - 30_000.0..a410 + 3000.0).contains(&a) {
                return 3000.0;
            }
            1500.0
        };
        let river = hydro.rivers.index_of(t1).expect("T1 is a river node");
        (hydro, floor, river, eq(410))
    }

    /// Task 11e: the tributary behind the ridge is refined down its side valley, never more than
    /// 50 m above its water, and ends at the canyon. Its chord would cross the ridge.
    #[test]
    fn a_tributary_joins_down_its_side_valley() {
        let (hydro, floor, river, canyon) = side_valley();
        let rr = build_at(&hydro, LAT.dir(canyon), &floor, 997);
        let points = &by_river(&rr)[&river];
        let p0 = points[0].dir;
        let p1 = hydro.anchor(canyon).expect("the canyon is burnt");
        // The hazard: the chord between the relaxed ends crosses the ridge.
        let chord_top = (0..=100)
            .map(|k| floor(RenderDir(chord_point(p0, p1, f64::from(k) / 100.0))))
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(chord_top > 2500.0, "{chord_top}");
        let above = points
            .iter()
            .map(|sp| floor(RenderDir(sp.dir)) - f64::from(sp.level_m))
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(above < 50.0, "the path stands {above:.0} m above its water");
        // It ends a sub-point spacing (and a smoothing's stretch) short of the canyon node's
        // anchor, where its down segment starts.
        let last = points.last().unwrap().dir;
        assert!(metres_between(last, p1) <= 1.5 * SUBPOINT_M);
    }

    /// The corridor course of non-joining segment `river`, as `relaxed_centreline` built it
    /// before deep cuts were rerouted.
    fn relaxed_corridor(
        hydro: &EraHydrology,
        river: u32,
        subpoint_m: f64,
        floor_at: &impl Fn(RenderDir) -> f64,
    ) -> Vec<DVec3> {
        let nodes = hydro.rivers.nodes();
        let n = &nodes[river as usize];
        let end = end_node(n, nodes);
        let (c0, c1) = (hydro.lattice.dir(n.node).0, hydro.lattice.dir(end).0);
        let p0 = relax_river_node(hydro, n.node, floor_at);
        let p1 = relax_river_node(hydro, end, floor_at);
        let ends = (p0, p1, chord_normal(p0, p1, c0, c1));
        corridor_points(hydro, river, ends, subpoint_m, floor_at)
    }

    /// A winding valley the lattice's straight links cannot follow (the Verde north of Phoenix,
    /// bug shot 2026-11-27 16:28:29): the main river's valley meets the equator at every node and
    /// swings 6 km north between them, beyond the corridor's reach, cut into a plateau 400 m
    /// over the bed with walls of slope 0.25 (1.6 km wide each side, as the Verde's slot was). Its floor runs 5 m under the pass bed, so the river belongs in
    /// it. A river of 300 m³/s, too narrow to meander.
    fn winding_valley() -> (EraHydrology, impl Fn(RenderDir) -> f64) {
        let a380 = col_along(380);
        let bed = move |a: f64| 900.0 - 1e-4 * (a - a380);
        let hydro = river_hydro(LAT, &[main_chain(|_| 300.0, bed)], vec![]);
        // The nodes' own positions: the lattice's spacing varies across the face.
        let nodes: Vec<f64> = (380..=441).map(col_along).collect();
        let floor = move |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0));
            let i = nodes.partition_point(|&x| x <= a).clamp(1, nodes.len() - 1);
            let frac = ((a - nodes[i - 1]) / (nodes[i] - nodes[i - 1])).clamp(0.0, 1.0);
            let valley = 6000.0 * (std::f64::consts::PI * frac).sin();
            (bed(a) - 5.0 + 0.25 * (n - valley).abs()).min(bed(a) + 400.0)
        };
        (hydro, floor)
    }

    /// More sub-points than a corridor course of one lattice step takes (about 23 at 500 m):
    /// the segment took its longer path.
    const K_REROUTED_MIN: usize = 30;

    /// A segment whose corridor course would cut far below the fine floor is refined along the
    /// least-cost path to the pass bed instead, so the river runs in its valley, never more than
    /// 50 m below the floor under it, and carves no slot through the plateau.
    #[test]
    fn a_river_follows_its_valley_where_the_corridor_misses_it() {
        let (hydro, floor) = winding_valley();
        // The hazard: the corridor misses the valley between the nodes, where the plateau
        // stands 500 m over the bed.
        let river = hydro.rivers.index_of(eq(405)).expect("a main river node");
        let corridor_top = relaxed_corridor(&hydro, river, SUBPOINT_M, &floor)
            .iter()
            .map(|&p| floor(RenderDir(p)))
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(corridor_top > 1200.0, "{corridor_top}");
        let rr = build(&hydro, &floor);
        for (r, points) in by_river(&rr) {
            let bad: Vec<String> = points
                .iter()
                .filter(|sp| floor(RenderDir(sp.dir)) - f64::from(sp.level_m) >= 50.0)
                .map(|sp| {
                    format!(
                        "({:.0} km, {:.1} km)",
                        (along_m(sp.dir) - col_along(380)) / 1000.0,
                        north_m(sp.dir) / 1000.0
                    )
                })
                .collect();
            eprintln!(
                "DEBUG river {r} node col {:?}: {} pts, {} bad {:?}",
                (380..=440).find(|&c| hydro.rivers.index_of(eq(c)) == Some(r)),
                points.len(),
                bad.len(),
                &bad[..bad.len().min(6)]
            );
        }
        let mut checked = 0;
        for (r, points) in by_river(&rr) {
            for sp in &points {
                let cut = floor(RenderDir(sp.dir)) - f64::from(sp.level_m);
                assert!(
                    cut < 50.0,
                    "river {r}: {cut:.0} m under the floor at {:?}",
                    sp.dir
                );
                checked += 1;
            }
        }
        assert!(checked > 100, "{checked} sub-points");
        // A segment starts over as a path search mid-build: the result is the same for any
        // budget, one unit a step included.
        let one = build_at(&hydro, centre(), &floor, 1);
        assert_eq!(bits(rr.subpoints()), bits(one.subpoints()));
        // Another region 67 km east refines the same rerouted segment bit for bit.
        let other = build_at(&hydro, LAT.dir(eq(415)), &floor, 997);
        let here = by_river(&rr);
        let there = by_river(&other);
        let shared = hydro.rivers.index_of(eq(410)).expect("a main river node");
        assert!(
            here[&shared].len() > K_REROUTED_MIN,
            "{} sub-points",
            here[&shared].len()
        );
        assert_eq!(bits(&here[&shared]), bits(&there[&shared]));
        // The reality check's centreline takes the same path.
        let line = relaxed_centreline(&hydro, river, SUBPOINT_M, &floor);
        let top = line
            .iter()
            .map(|&p| floor(RenderDir(p)))
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(top < 1000.0, "the centreline crosses {top:.0} m");
    }

    /// Task 11e: two regions whose edges cut the joining corridor differently refine the joining
    /// path bit for bit the same, and the path leaves its chord by more than a texel inside both.
    #[test]
    fn joining_paths_agree_bit_for_bit_across_regions() {
        let (hydro, floor, river, canyon) = side_valley();
        let a_centre = LAT.dir(canyon);
        // B's south edge runs 5 km north of the canyon, through the corridor and the valley.
        let b_centre = RegionFrame { center: a_centre }.local_to_dir(2_000.0, -(HALF + 5_000.0));
        let a = by_river(&build_at(&hydro, a_centre, &floor, 997));
        let b = by_river(&build_at(&hydro, b_centre, &floor, u32::MAX));
        let (pa, pb) = (&a[&river], &b[&river]);
        assert_eq!(bits(pa), bits(pb));
        // The hazard: a sub-point more than a texel off the chord lies inside both squares.
        let (p0, p1) = (pa[0].dir, hydro.anchor(canyon).unwrap());
        let inside = |c: RenderDir, d: DVec3| {
            RegionFrame { center: c }
                .dir_to_local(RenderDir(d))
                .is_some_and(|(x, z)| x.abs() <= HALF && z.abs() <= HALF)
        };
        let off_chord = |d: DVec3| {
            let n = p0.cross(p1).normalize();
            d.dot(n).abs().asin() * EARTH_RADIUS_M
        };
        let far = pa
            .iter()
            .filter(|sp| inside(a_centre, sp.dir) && inside(b_centre, sp.dir))
            .map(|sp| off_chord(sp.dir))
            .fold(0.0f64, f64::max);
        assert!(far > INNER_TEXEL_M, "{far:.0} m");
        // And inside both it runs round the ridge's east end, down the valley's southward leg.
        let a410 = col_along(410);
        assert!(pa.iter().any(|sp| {
            let (along, north) = (along_m(sp.dir), north_m(sp.dir));
            inside(a_centre, sp.dir)
                && inside(b_centre, sp.dir)
                && (along - (a410 + 6000.0)).abs() < 800.0
                && (4000.0..7000.0).contains(&north)
        }));
    }

    /// How many of the network's refined segments take a rerouted path: their centreline is not
    /// their corridor.
    fn rerouted(hydro: &EraHydrology, floor: &impl Fn(RenderDir) -> f64) -> usize {
        let nodes = hydro.rivers.nodes();
        (0..nodes.len() as u32)
            .filter(|&r| {
                let n = &nodes[r as usize];
                n.discharge_m3s >= MIN_Q
                    && matches!(n.down, Down::River(_))
                    && may_reroute(hydro, n)
                    && relaxed_centreline(hydro, r, SUBPOINT_M, floor)
                        != relaxed_corridor(hydro, r, SUBPOINT_M, floor)
            })
            .count()
    }

    /// FNV-1a over every bit of every sub-point of a region's rivers inside its square (centred
    /// on `centre`): a set the gather's reach does not change.
    fn rivers_hash(rr: &RegionRivers, centre: RenderDir) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |x: u64| {
            for b in x.to_le_bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        let inside: Vec<SubPoint> = rr
            .subpoints()
            .iter()
            .filter(|sp| {
                RegionFrame { center: centre }
                    .dir_to_local(RenderDir(sp.dir))
                    .is_some_and(|(x, z)| x.abs() <= HALF && z.abs() <= HALF)
            })
            .copied()
            .collect();
        for (k, dir, coarse, bed, level, hw, depth, speed, rapid, tangent) in bits(&inside) {
            eat(u64::from(k));
            dir.iter().for_each(|&d| eat(d));
            eat(coarse);
            for v in [bed, level, hw, depth, speed, rapid] {
                eat(u64::from(v));
            }
            tangent.iter().for_each(|&t| eat(t));
        }
        h
    }

    /// Task 11e: a network with no burnt course (so no joining segment) refines exactly as it
    /// did before the joining paths, over the sub-points inside the region's square (the gather's
    /// widened reach adds segments outside it). The hand-built tree with its notched floor, and a
    /// real pass over the synthetic continent. The hashes were 8a8a2be's until deep cuts were
    /// rerouted ([`REROUTE_CUT_M`]): both fixtures hold corridors cutting deeper than that (the
    /// tree's floor rises 20 m per km north of the main river while its tributaries' beds rise
    /// 40 m a node; the continent's 250 m waves), where the path cuts less, so the hashes are
    /// re-pinned at that change and each fixture is checked to hold a rerouted segment. Re-pinned
    /// again on 2026-11-29: sources grow from their head discharge and plain courses wobble.
    /// Re-pinned on 2026-12-03: a corridor course holds its offset where the valley's minimum
    /// vanishes and limits its sidesteps (Sidestep).
    ///
    /// The hashes are bit-exact, and the floor, the pass and the refinement all call `libm`'s
    /// transcendentals (`sin`, `cos`, `asin`, `atan2`), whose last bits differ between macOS and
    /// glibc. So the comparison with the pinned hashes runs on macOS only, where they were taken;
    /// elsewhere (CI's Linux) the test checks that the refinement is deterministic.
    #[test]
    fn links_that_do_not_join_a_course_are_unchanged() {
        let hydro = tree(3e-4);
        let floor = |d: RenderDir| {
            let (a, n) = (along_m(d.0), north_m(d.0));
            let notch = if (a - col_along(380)).rem_euclid(35_000.0) < 1000.0 {
                100.0
            } else {
                0.0
            };
            2030.0 - 3e-4 * (a - col_along(380)) + 0.02 * n.abs() - notch
        };
        let tree_hash = rivers_hash(&build_at(&hydro, centre(), &floor, 997), centre());
        assert!(
            rerouted(&hydro, &floor) > 0,
            "the tree holds a rerouted segment"
        );
        let hydro = pass(75);
        let floor =
            |d: RenderDir| continent(d) + 40.0 * (d.0.y * 3000.0).sin() * (d.0.z * 2100.0).cos();
        let big = hydro
            .rivers
            .nodes()
            .iter()
            .filter(|n| hydro.lattice.dir(n.node).0.x > 0.995)
            .max_by(|a, b| a.discharge_m3s.total_cmp(&b.discharge_m3s))
            .expect("rivers on the continent");
        let at = hydro.lattice.dir(big.node);
        // The rippled continent follows the previous corridor minimum at each sub-point.
        let pass_hash = rivers_hash(&build_at(&hydro, at, &floor, 997), at);
        assert!(
            rerouted(&hydro, &floor) > 0,
            "the continent holds a rerouted segment"
        );
        println!("hashes: tree {tree_hash:#018x}, pass {pass_hash:#018x}");
        if cfg!(target_os = "macos") {
            assert_eq!(
                (tree_hash, pass_hash),
                (0x7036_e488_d122_7ea8, 0x2be2_e739_7964_8fac)
            );
        } else {
            assert_eq!(
                pass_hash,
                rivers_hash(&build_at(&hydro, at, &floor, 997), at),
                "the refinement is deterministic"
            );
        }
    }

    /// Times a river-dense region: the recent lattice (6 × 900²) over the wet synthetic
    /// continent, centred on its biggest river. Not a gate: `cargo test --release -p
    /// timefly_core --lib -- --ignored --nocapture time_a_river_dense_region`.
    #[test]
    #[ignore = "timing; run in release"]
    fn time_a_river_dense_region() {
        use std::cell::Cell;
        use std::time::Instant;
        let t = Instant::now();
        let hydro = pass(timefly_core::hydrology::params::HYDRO_RECENT_N);
        println!(
            "pass {:.2} s, {} river nodes",
            t.elapsed().as_secs_f64(),
            hydro.rivers.nodes().len()
        );
        let reads = Cell::new(0u64);
        let floor = |d: RenderDir| {
            reads.set(reads.get() + 1);
            continent(d) + 40.0 * (d.0.y * 3000.0).sin() * (d.0.z * 2100.0).cos()
        };
        // The densest 300 km square: the most refined river nodes within 150 km.
        let mut near = Vec::new();
        let best = hydro
            .rivers
            .nodes()
            .iter()
            .step_by(37)
            .filter(|n| n.discharge_m3s >= MIN_Q)
            .map(|n| {
                hydro
                    .rivers
                    .near(&hydro.lattice, hydro.lattice.dir(n.node), HALF, &mut near);
                let refined = near
                    .iter()
                    .filter(|&&i| hydro.rivers.nodes()[i as usize].discharge_m3s >= MIN_Q)
                    .count();
                (refined, n.node)
            })
            .max()
            .expect("rivers");
        let centre = hydro.lattice.dir(best.1);
        for run in 0..3 {
            reads.set(0);
            let t = Instant::now();
            let mut b = RiverBuilder::new(
                &hydro,
                &RegionFrame { center: centre },
                HALF,
                SUBPOINT_M,
                MIN_Q,
            );
            let gather = t.elapsed().as_secs_f64();
            let (segs, reach) = (b.segs.len(), b.reach.len());
            while !b.step(&floor, &key, u32::MAX) {}
            let rr = b.finish();
            let build = t.elapsed().as_secs_f64();
            let basis = RegionFrame { center: centre }.basis();
            let t = Instant::now();
            let (mut hits, mut sum) = (0u32, 0.0);
            for row in 0..1025u32 {
                for col in 0..1025u32 {
                    let x = -HALF + f64::from(col) * INNER_TEXEL_M;
                    let z = -HALF + f64::from(row) * INNER_TEXEL_M;
                    let d = basis.local_to_dir(x, z);
                    let out = rr.texel(d, 500.0, INNER_TEXEL_M);
                    hits += u32::from(out.hit.is_some());
                    sum += out.h_m;
                }
            }
            let texels = t.elapsed().as_secs_f64();
            println!(
                "run {run}: {} refined river nodes within 150 km; gathered {segs} segments ({reach} in \
                 reach), {} sub-points, {} floor reads; RiverBuilder new {:.1} ms, new..finish \
                 {:.1} ms; texels 1025² {:.1} ms ({hits} hits, {:.1} KiB, checksum {sum:.0})",
                best.0,
                rr.subpoints().len(),
                reads.get(),
                gather * 1e3,
                build * 1e3,
                texels * 1e3,
                rr.bytes() as f64 / 1024.0,
            );
        }
    }
}
