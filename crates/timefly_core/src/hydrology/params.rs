//! The water pass's constants (rivers and lakes plan, Global Constraints). Lengths are metres,
//! discharge m³/s, speeds m/s, and times seconds unless a name says otherwise.

// Lattice.

/// Cube-face size of the lattice for recent and bridge eras: a 10.2 km mean spacing.
pub const HYDRO_RECENT_N: u32 = 900;
/// Cube-face size of the lattice for deep eras: a 51 km mean spacing.
pub const HYDRO_DEEP_N: u32 = 180;
/// Eras younger than this (Myr) route in the present-day frame (owned by the coarse field).
pub use crate::region::coarse::PRESENT_FRAME_MAX_MYR;

// Routing.

/// Below-sea-level water within this distance of the ocean counts as ocean (a strait).
pub const OCEAN_STRAIT_M: f64 = 25_000.0;

/// How far up surveyed water (Natural Earth's land polygons leave a hole there) a region's
/// sea reaches from the pass's nearest ocean node: the Hudson's tidal estuary runs about 65 km
/// above New York's Upper Bay, past [`OCEAN_STRAIT_M`], in channels no lattice node lands in.
/// The only inland hole, the Caspian, lies hundreds of kilometres from the ocean.
pub const SURVEYED_SEA_REACH_M: f64 = 80_000.0;
/// A node is in a depression when the filled surface stands more than this above it.
pub const DEPRESSION_EPS_M: f64 = 0.01;
/// A burnt course's corridor (Task 11d fix round 3) ends at its first interior node that the
/// ocean rule makes sea and that samples below this (m): open sea, not the channel and lagoon
/// floors (−0.2 to −7 m) ETOPO stores up estuaries. Natural Earth's lines sometimes run past the
/// coast; that node then serves as the course's end, and the sea beyond stays sea.
pub const OPEN_SEA_M: f32 = -10.0;
/// A node at or above this ice fraction carries no flow.
pub const ICE_NODE_FRACTION: f64 = 0.5;
/// Where the terrain is today's, the pass routes along today's major river courses
/// ([`today_rivers`](super::today_rivers), Task 11b) this far below the running minimum of the
/// era's node elevations along each course. Routing only: the river graph's bed there is the
/// running minimum itself.
pub const TODAY_RIVER_BURN_M: f64 = 10.0;
/// A burnt course's river node is relaxed by the regions to its anchor, the nearest point on
/// its course (Task 11b, fix round 2). The pass clamps each anchor to at most this many mean
/// lattice spacings from the node's centre, and the regions' gather and read reach allow for
/// it.
pub const TODAY_RIVER_ANCHOR_MAX_SPACINGS: f64 = 0.75;
/// A node off today's courses may not drain into a course node across a step whose 60″ terrain
/// climbs more than this above the higher of the two nodes' unburnt elevations
/// ([`ridged`](super::ridged), Task 11g). Chosen from the 0 ka census of the 4,645 joining links
/// (the 11g probe): at 100 m the rule stops 76 of the 81 links whose region chord cut more than
/// 500 m (Hells Canyon's Salmon among them, 726 m) and 241 of the 739 over 50 m, while it stops
/// 36 of the 3,906 joins that cut 50 m or less; re-routed, the joins over 500 m fall to 24, every
/// outlet bar still passes and no lake changes. At 300 m it stops only 48 of the 81; at 500 m, 16.
pub const JOIN_RIDGE_M: f64 = 100.0;

// Data lakes.

pub const DATA_LAKE_FLAT_TOL_M: f64 = 0.5;
pub const DATA_LAKE_MIN_NODES: u32 = 2;
pub const DATA_LAKE_MIN_BALANCE: f64 = 0.25;
/// A depression's data lake also needs `Q_in ≤ DATA_LAKE_MAX_BALANCE × capacity` of its flat:
/// far more water than the flat evaporates means the data's flat is a pit, not a lake surface,
/// and the water balance decides (fix round 1).
pub const DATA_LAKE_MAX_BALANCE: f64 = 10.0;
/// A flat outside every depression is a data lake (one that drains, like Victoria) when it has
/// at least this many connected nodes within [`DATA_LAKE_FLAT_TOL_M`] of its lowest.
pub const DATA_LAKE_FLAT_MIN_NODES: u32 = 20;
/// ... and when at most this many of its nodes have a strictly lower neighbour off the flat: a
/// lake drains through a narrow outlet, while a stair of F16 quantisation on a plateau or a
/// sloping delta has a long lower edge (fix round 2).
pub const DATA_LAKE_FLAT_MAX_OUTLETS: u32 = 3;
pub const DATA_LAKE_MAX_DEPTH_M: f64 = 50.0;
pub const DATA_LAKE_DEPTH_RAMP_NODES: f64 = 2.0;
/// A lake by the water balance must stand at least this deep over its basin's lowest node *(Task
/// 3's call)*. Shallower water over a 10 km node is noise in the data: an open basin passes its
/// inflow through, and a terminal one is a dry playa unless a river reaches it
/// ([`RIVER_MIN_DISCHARGE_M3S`]).
pub const MIN_LAKE_DEPTH_M: f64 = DATA_LAKE_FLAT_TOL_M;
/// Where the terrain is today's, a terminal lake by the water balance that overlaps no
/// present-day mapped lake needs at least this many footprint nodes; a smaller one is a pit in
/// the lattice, a node on a ridge or a gorge the 10 km lattice cannot see, and its basin ends at
/// its lowest node, a dry sink, as at the present. Large closed basins (Bonneville, Lahontan,
/// Mega-Chad) still fill. At 6,895 years ago it dries 1,864 of 2,419 terminal lakes; one stood at
/// 1,569 m over the Panj gorge (the floor about 910 m), a sheet of water in the sky.
pub const UNMAPPED_LAKE_MIN_NODES: usize = 4;
/// Closed basins that past eras leave to the water balance alone, though they anchor every other
/// closed basin to today's lake map (`lakes.rs`'s anchor): lakes the map holds only as a modern
/// remnant. Name, latitude, longitude of a point in the basin. The Aral Sea covered about
/// 67,000 km² until irrigation took the Amu Darya and Syr Darya from 1960; the map's 10 m
/// outline holds about 8,000 km² of it (Micklin 2007, *Annu. Rev. Earth Planet. Sci.* 35).
pub const UNANCHORED_LAKES: [(&str, f64, f64); 1] = [("Aral Sea", 45.0, 59.5)];
/// Closed lakes whose past high stands are on record, where the balance raises them higher: name,
/// latitude, longitude of a point in the basin, the year the record starts, and the highest
/// surface since (m). The Dead Sea stood between 390 and 415 m below the sea throughout the late
/// Holocene (Bookman et al. 2004, *GSA Bulletin* 116); the balance drew it at -371 m in 640,
/// over the Baptism Site.
pub const RECORDED_HIGHS: [(&str, f64, f64, i32, f64); 1] =
    [("Dead Sea", 31.5, 35.5, -1500, -390.0)];
/// Where the terrain is today's, an open lake whose level stands more than this above the
/// surface of the present-day mapped lake it overlaps drops to that surface (Task 8b): the
/// lattice dammed it above the real lake.
pub const OPEN_LAKE_MAP_TOL_M: f64 = 10.0;
/// Terrain at most this far under a mapped lake's surface is that surface, not the lake's bed:
/// the survey never sounded the lake (Tanganyika's is one flat sheet at 770 m).
pub const LAKE_SURFACE_TOL_M: f64 = 2.0;

// Rivers.

pub const RIVER_MIN_DISCHARGE_M3S: f64 = 20.0;
pub const APRON_RIVER_MIN_DISCHARGE_M3S: f64 = 50.0;
/// The oldest age (ka) the Beyer et al. 2020 climate covers.
pub const CLIMATE_MAX_KA: f64 = 120.0;
pub const LARGE_LAKE_KM2: f64 = 1_000.0;

// Hydraulic geometry: width `w = WIDTH_COEFF · Q^WIDTH_EXP`, depth `d = DEPTH_COEFF · Q^DEPTH_EXP`.

pub const WIDTH_COEFF: f64 = 5.0;
pub const WIDTH_EXP: f64 = 0.5;
pub const DEPTH_COEFF: f64 = 0.27;
pub const DEPTH_EXP: f64 = 0.39;
pub const MANNING_N: f64 = 0.035;
/// Hydraulic geometry reads discharge clamped to this *(Task 5's call)*: above the Amazon's
/// wet-season flow, so no real river is touched, and it bounds a channel's reach (its valley
/// and meanders), which the region's tile margin must cover ([`river_tile_margin_m`]).
///
/// [`river_tile_margin_m`]: super::river_tile_margin_m
pub const MAX_CHANNEL_DISCHARGE_M3S: f64 = 300_000.0;

// Speeds: lowland speeds lie in `LOWLAND_SPEED_MS`; rapids run at
// `RAPID_SPEED_BASE_MS + RAPID_SPEED_GAIN_MS · rapid`, where `rapid` is the smoothstep of the
// slope over `RAPID_SLOPE`.

pub const LOWLAND_SPEED_MS: [f64; 2] = [0.3, 3.0];
pub const RAPID_SPEED_BASE_MS: f64 = 3.0;
pub const RAPID_SPEED_GAIN_MS: f64 = 3.0;
pub const RAPID_SLOPE: [f64; 2] = [0.008, 0.03];

// Relaxation.

/// The corridor's half-width as a fraction of the lattice's mean spacing.
pub const CORRIDOR_FRACTION: f64 = 0.4;
pub const CORRIDOR_SAMPLES: u32 = 13;
/// The corridor's half-width (m) across one of today's mapped course lines between two
/// anchored nodes ([`crate::hydrology::course_lines`]): wide enough for the bends a polyline
/// with vertices about 4 km apart cuts (Natural Earth's 10 m rivers), narrow enough to keep a
/// side valley from taking the river.
pub const COURSE_CORRIDOR_M: f64 = 2_000.0;
/// The search grid around a node is `NODE_SEARCH_GRID x NODE_SEARCH_GRID`.
pub const NODE_SEARCH_GRID: u32 = 7;

/// A joining segment (a node off today's burnt courses into a burnt course node) is refined
/// along the least-cost path over the field's terrain, searched this many mean lattice spacings
/// either side of the chord between its relaxed ends (rivers Task 11e). Chosen from the 0 ka
/// census of the 687 joining links whose region chord cut more than 50 m after Task 11g: a path
/// within 0.5 spacings brings 420 of them under 50 m, 0.75 spacings 442, 1 spacing 457 and 1.5
/// spacings 465 (at [`JOIN_PATH_CLIMB_WEIGHT`] = 0.1). Past 1 spacing the gain is small while the
/// regions' relaxation reach, gather and tile margin keep growing with it.
pub const JOIN_PATH_HALF_WIDTH_FRACTION: f64 = 1.0;
/// A joining path's step costs its length × (1 + this × how far (m) the step stands above the
/// straight line between its ends' floors) (Task 11e). From the same census, at 1 spacing: 0.01
/// brings 311 of the 687 under 50 m, 0.03 428, 0.1 457 and 0.3 464; the median path is 1.09,
/// 1.17, 1.23 and 1.26 times its chord (p90 1.23, 1.46, 1.64, 1.72). 0.1 takes nearly all the
/// gain without the longest detours.
pub const JOIN_PATH_CLIMB_WEIGHT: f64 = 0.1;
/// A river segment whose corridor course stands more than this many metres over its pass bed at
/// some interior sub-point is refined along the least-cost path to that bed instead (the join
/// search, [`JOIN_PATH_HALF_WIDTH_FRACTION`] spacings either side), so a valley the corridor
/// misses carries its river rather than a slot carved through the ground beside it (the Verde
/// north of Phoenix: its valley 3–6 km off the corridor, a 150–400 m slot; bug shot
/// 2026-11-27). Segments on today's burnt courses keep their anchors.
pub const REROUTE_CUT_M: f64 = 150.0;

// Sampling. The apron uses `max(SUBPOINT_M, apron texel / 2)`.

pub const SUBPOINT_M: f64 = 500.0;

// Incision.

/// At the Andes reference reach a 30 km downstream pass bed still stands 160 m above
/// the local floor. Two such windows let the bed reach the measured valley while retaining
/// a finite upstream dependency and a non-increasing surface across confluences.
pub const INCISION_WINDOW_M: f64 = 60_000.0;

/// How far downstream a dip in the fine ground can lower a river's bed (water-fit Task 4): the
/// fine floor's own incision window. Longer than [`INCISION_WINDOW_M`] because the coarse pass
/// bed runs flat for that long over a lattice depression a narrow valley cuts through (the Ohio
/// near Madison, Indiana, at 2,000 years ago: 65 km at 191.9 m over a valley floor at 151 m).
pub const FINE_FLOOR_WINDOW_M: f64 = 120_000.0;
/// How far below a flat in the pass bed longer than [`FINE_FLOOR_WINDOW_M`] its grade may reach
/// for the foot of the drop that ends it (water-fit Task 9): the Ohio's flat above Madison ends
/// in a lattice drop of 48 m over 32 km to the Falls at Louisville.
pub const FLAT_DROP_MAX_M: f64 = 40_000.0;
/// The water level below the bank, as a fraction of the channel depth.
pub const LEVEL_BELOW_BED: f64 = 0.2;

// Meanders.

pub const MEANDER_WAVELENGTH_PER_WIDTH: f64 = 11.0;
pub const MEANDER_AMPLITUDE_PER_WIDTH: f64 = 1.5;
pub const MEANDER_FLAT_SLOPE: [f64; 2] = [5.0e-4, 5.0e-3];
pub const MEANDER_MIN_WAVELENGTH_M: f64 = 2_000.0;

// Wobble: a course on a plain, where the corridor finds no valley, wanders off its chord
// (`rivers` module docs). Its largest offset is this fraction of the segment's length, from two
// sine components of these wavelengths and weights under a sin(πt) envelope.
pub const WOBBLE_AMPLITUDE_FRACTION: f64 = 0.025;
pub const WOBBLE_WAVELENGTHS_M: [f64; 2] = [18_000.0, 7_000.0];
pub const WOBBLE_WEIGHTS: [f64; 2] = [1.0, 0.4];

// Valley.

pub const VALLEY_HALF_WIDTH_PER_WIDTH: f64 = 4.0;
pub const VALLEY_WALL_SLOPE: f64 = 0.3;
pub const BANK_FREEBOARD_M: f64 = 0.5;
pub const CHANNEL_MIN_TEXELS: f64 = 2.0;

// Encoding.

// The grid's own encoding constants, owned by the shared kernel.
pub use crate::region::grid::{NO_WATER_DROP_M, RIBBON_NONE_M};

// Boulders.

/// At `rapid` = 1 a sub-segment holds one boulder cluster per this much channel (m², its length
/// times its width): `floor(rapid × length × width / this + h0)` clusters, at most
/// [`BOULDER_CLUSTERS_PER_SUBPOINT_MAX`] (Task 11c fix round 4, the owner's "rework the look":
/// a cluster every 30–60 m along a 100–150 m river; was 24 boulders a sub-segment in clusters
/// of 6, whatever its width).
pub const BOULDER_CLUSTER_AREA_M2: f64 = 3_400.0;
/// The most clusters one sub-segment holds.
pub const BOULDER_CLUSTERS_PER_SUBPOINT_MAX: u32 = 20;
/// A cluster at `rapid` = 1 holds a hashed count of boulders in this range (fewer at lesser
/// rapids: the count times `rapid`, at least 1).
pub const BOULDER_CLUSTER_MEMBERS: [u32; 2] = [2, 5];
/// A cluster's boulders never number more than this.
pub const BOULDER_CLUSTER_MAX: u32 = 6;
/// A cluster's first `ceil(n × rapid × this)` members are breakers (fix round 4: was a third,
/// so that after the drawn-water fitting at least a third of the shipped rocks still break).
pub const BOULDER_BREAK_SHARE: f64 = 0.6;
/// A cluster's members lie within this many cluster radii (its centre boulder's) of its centre.
pub const BOULDER_CLUSTER_REACH: f64 = 3.0;
/// A cluster member's radius before the rule that it breaks the surface, as a share of its
/// centre's hashed radius.
pub const BOULDER_MEMBER_SHARE: [f64; 2] = [0.4, 0.85];
/// The hashed radius range of a cluster's centre boulder (fix round 1, the owner's "bigger
/// rocks": about 1.7 times Task 6's `[0.4, 3.0]`).
pub const BOULDER_RADIUS_M: [f64; 2] = [0.7, 5.0];
/// A boulder that breaks the surface (a cluster's first `ceil(n × rapid ×`
/// [`BOULDER_BREAK_SHARE`]`)` members, its centre first) has its top this far above the water
/// (m) over the cluster's deepest member bed: its centre the most, the others hashed within the
/// range.
pub const BOULDER_BREAK_M: [f64; 2] = [0.2, 0.8];
/// No boulder's radius exceeds this (m), nor half the channel's half-width, so in a river
/// deeper than about 15 m even the breakers stay under (fix round 1: was 5).
pub const BOULDER_MAX_RADIUS_M: f64 = 8.0;
/// A boulder in the water whose top is less than this far (m) under the level, or above it,
/// marks a foam site (Task 11c's collars). Owned by the grid that encodes foam sites.
pub use crate::region::grid::FOAM_SITE_DEPTH_M;
/// Rapids keep a cluster of boulders only where a hash of its `(river, k, c)` falls under this
/// share (Task 11c fix round 1): a function of direction, so overlapping regions keep the same
/// clusters, whole. Chosen so no bench region holds more than 75% of [`MAX_BOULDERS`] (fix
/// round 4's counts are in the Task 11c report).
pub const BOULDER_KEEP_FRACTION: f64 = 0.6;
/// A guard, never reached on the bench regions: past it a region keeps its first boulders in
/// sub-segment order and the shell warns. Overlapping regions then disagree, so the keep
/// fraction, not this, is what bounds the boulders.
pub const MAX_BOULDERS: u32 = 16_384;

// Shell.

/// Finished continental passes the shell keeps (about 10 MB each, plus up to 16 MB of fine
/// heights its regions cached), so stepping back to a recent era needs no new pass.
pub const HYDRO_CACHE_ERAS: usize = 8;
/// [`HYDRO_CACHE_ERAS`] on the web, where memory is tighter and the pass is time-boxed anyway.
pub const HYDRO_CACHE_ERAS_WEB: usize = 3;
pub const HYDRO_SETTLE_S: f64 = 0.5;

/// Annual rainfall (mm) at which broad floodplain inundation starts and saturates.
pub const FLOODPLAIN_RAIN_MM: [f64; 2] = [400.0, 1000.0];
/// A one-metre drop per two kilometres leaves little sustained floodplain storage.
pub const FLOODPLAIN_MAX_SLOPE: f64 = 0.0005;

/// Maximum aridity increase in gross evaporation on channels and their floodplains.
pub const CHANNEL_ARIDITY_GAIN: f64 = 0.25;

/// Whether `age` is the present-day snapshot, where the present-only rules apply: the lake map
/// decides every lake, today's courses burn at their present levels, and the regulated offtakes
/// (Farakka) divert. Every other era, however recent, is past (M5 Task 5).
pub(crate) fn is_present_day(age: crate::deep_time::YearsBp) -> bool {
    age.0 <= 0.0
}
