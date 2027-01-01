//! Settlement constants (M5 plan D7; the tiers' numbers are calls, tuned in Tasks 10 and 17).

/// The settlement lattice's salt seed ([`hash3`](crate::region::noise::hash3)), apart from the
/// plants' (`VEGETATION_SEED`).
pub use super::model::SETTLEMENT_SEED;
use crate::deep_time::YearCe;
/// The candidate-site lattice's cell (m at a cube face's centre): one candidate per 0.36 km².
pub const SITE_CELL_M: f64 = 600.0;

/// No site on ground steeper than this (rise over run).
pub const MAX_SITE_SLOPE: f32 = 0.25;
/// No site where the ice byte (ice × 255) exceeds this.
pub const MAX_SITE_ICE: u8 = 25;
/// Fresh water or the coast within this distance (m) counts as near.
pub const WATER_REACH_M: f64 = 2_000.0;
/// Drawn water within this distance (m) sets the flood margin.
pub const FLOOD_REACH_M: f64 = 1_000.0;
/// The flood margin above a river's bed: this many bankfull depths...
pub const FLOOD_DEPTHS: f32 = 1.5;
/// ...plus this (m).
pub const FLOOD_EXTRA_M: f32 = 2.0;
/// The highest raised platform (m) a farming site within the flood reach builds to stand above
/// the flood margin (owner ruling, 2026-12-03: villages in flood reach stand on raised mud-brick
/// platforms, as Harappan houses and towns did, instead of being refused). Ground further below
/// the margin is still refused.
pub const MAX_PLATFORM_M: f32 = 4.0;
/// The bankfull depth (m) taken where no hydrology says otherwise.
pub const DEFAULT_BANKFULL_DEPTH_M: f32 = 2.0;
/// Water whose drawn level is within this of 0 m is the sea, not fresh water (the generator's
/// sea level is 0).
pub const SEA_LEVEL_TOLERANCE_M: f32 = 0.01;

/// Population density thresholds (people per km²) for the lattice tiers.
pub const HAMLET_DENSITY: f32 = 2.0;
pub const VILLAGE_DENSITY: f32 = 10.0;
pub const MARKET_TOWN_DENSITY: f32 = 40.0;
/// The density taken where HYDE gives none (ruling R18): farming land...
pub const FALLBACK_FARMING_DENSITY: f32 = 12.0;
/// ...and land before farming.
pub const FALLBACK_FORAGING_DENSITY: f32 = 0.05;
/// The people a site of each lattice tier stands for (camp, hamlet, village, market town): a
/// cell keeps a site with probability `density × area / people`, at most [`MAX_SITE_P`].
pub const PEOPLE_PER_SITE: [f32; 4] = [25.0, 60.0, 250.0, 1_000.0];
pub const MAX_SITE_P: f64 = 0.8;

/// Documented sites: area thresholds (ha) for a market town, a town and a chosen city.
pub const MARKET_TOWN_HA: f32 = 3.0;
pub const TOWN_HA: f32 = 10.0;
pub const CITY_HA: f32 = 50.0;
/// Minimum population for recorded city fabric from 1000 CE onward.
pub const CITY_FABRIC_MIN_PEOPLE: f64 = 20_000.0;

/// Minimum population for a recorded city to generate districts in the absence of a
/// documented occupation. The first millennium and earlier include smaller urban centres.
pub fn city_fabric_min_people(year_ce: crate::deep_time::YearCe) -> f64 {
    if year_ce < YearCe(1000.0) {
        5_000.0
    } else {
        CITY_FABRIC_MIN_PEOPLE
    }
}
/// Buildings per hectare of a documented site (Harappan towns housed about 200–400 people a
/// hectare).
pub const DOCUMENTED_BUILDINGS_PER_HA: f32 = 30.0;
/// ... and of longhouses, which held several families each.
pub const DOCUMENTED_LONGHOUSES_PER_HA: f32 = 6.0;
/// Lattice sites keep this far (m) beyond a documented site's own radius.
pub const DOCUMENTED_CLEARANCE_M: f64 = 2_000.0;
/// Lattice sites' centres keep this far (m) off a busy airport's grounds
/// ([`crate::works::airport_grounds`]), so a hamlet's houses and fields stay off them.
pub const GROUNDS_CLEARANCE_M: f64 = 200.0;
/// A documented site the era's water or a slope covers moves at most this far (m).
pub const DOCUMENTED_SHIFT_M: f64 = 1_000.0;
/// The search for that ground steps out in rings this far apart (m)...
pub const SHIFT_RING_M: f64 = 100.0;
/// ...each probed in this many directions.
pub const SHIFT_PROBES: usize = 24;

/// Plants keep this far (m) outside a footprint or a path's edge.
pub const RESERVE_MARGIN_M: f64 = 1.0;
/// A town's or a city's built-up ground, which field boulders keep off, reaches this far (m)
/// beyond its outermost buildings.
pub const URBAN_MARGIN_M: f64 = 10.0;
/// Every site's clearing, which trees keep off, reaches this far (m) beyond its outermost
/// buildings: no trees stand between the houses or right behind them (a camp, a village and a
/// town alike), and the woods begin a few metres out.
pub const CLEARING_MARGIN_M: f64 = 8.0;
/// Trees stand this far (m) beyond a site's clearing, so their crowns (a broadleaf's reaches
/// about half its height round its trunk) stay off its houses: the distant crowns of the bug
/// shot of 2026-12-05 stood just outside a ring village's clearing and leaned over its houses.
pub const CROWN_CLEARANCE_M: f64 = 10.0;
/// A wild field parcel (one the land use leaves as it was) within this far (m) of a village's
/// or town's outline is grazed: its people's stock keep the ground round it short, so no block
/// of wood or scrub reaches in among its houses (the Malagasy town's dark green corner,
/// 2026-12-16). The terrain shader's `TOWN_PARCEL_MARGIN_M`.
pub const TOWN_PARCEL_MARGIN_M: f64 = 30.0;

/// How far a track runs out from the village into its fields (m), before the
/// seeded spread and the hamlet scale: the painted fields gather within a
/// kilometre or two (`timefly_worldgen::generate::landuse::GATHER_REACH_M`).
pub const TRACK_LENGTH_M: [f64; 2] = [900., 1600.];

/// The farthest (m) a lattice site looks for its nearest neighbour ([`Site::room_m`]): twice
/// the longest field track ([`TRACK_LENGTH_M`]) plus a market town's reach. A site with none
/// nearer has room for its longest tracks.
///
/// [`Site::room_m`]: super::Site::room_m
pub const ROOM_REACH_M: f64 = 2.0 * (TRACK_LENGTH_M[1] + MAX_LATTICE_RADIUS_M);

/// Farms lay field tracks before this year (CE); from it on a farm is reached by the roads,
/// which the game does not draw (the owner's Sydney 1991 view: tracks from every suburban
/// hamlet crossing each other).
pub const TRACKS_UNTIL_CE: YearCe = YearCe(1900.0);

/// Lattice sites keep this far (m) apart beyond their layouts' radii
/// ([`layout_radius_m`](crate::settlement::sites::layout_radius_m)).
pub const SITE_GAP_M: f64 = 40.0;
/// The farthest any lattice site's buildings reach from its centre (m): a market town at its
/// most buildings, stretched its most (283 m measured; `lattice_layouts_stay_within_the_max_radius`
/// holds it).
pub const MAX_LATTICE_RADIUS_M: f64 = 300.0;
/// A site whose layout has more than this share of its buildings in drawn water is dropped;
/// below it, the wet buildings, path stretches and fields are left out.
pub const MAX_WET_SHARE: f64 = 0.25;
/// Paths are probed for water this often (m) along their length.
pub const PATH_PROBE_M: f64 = 8.0;

/// A site's setting ([`super::Setting`]): the rings (m) on which it looks for drawn water, along
/// whose shore or bank it lines up.
pub const SETTING_WATER_RINGS_M: [f64; 4] = [40.0, 90.0, 150.0, 230.0];
/// The ring (m) on which it reads the ground's slope and relief.
pub const SETTING_RING_M: f64 = 100.0;
/// The probe directions on each ring.
pub const SETTING_DIRECTIONS: usize = 16;
/// The slope at which a site starts to follow the contour, and at which it is fully stretched.
pub const CONTOUR_SLOPE: [f64; 2] = [0.03, 0.12];
/// The relief (m, across minus along, over [`SETTING_RING_M`]) at which a site on level ground
/// starts to line up along a valley or spur, and at which it is fully stretched.
pub const VALLEY_RELIEF_M: [f64; 2] = [2.0, 10.0];
/// The most a lattice site of each tier stretches (camp, hamlet, village, market town, town).
pub const MAX_STRETCH: [f64; 5] = [1.0, 2.0, 2.5, 1.5, 1.5];
