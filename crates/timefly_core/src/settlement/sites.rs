//! Where sites stand (D7): documented sites first, then the lattice's candidates.

use bevy_math::{DVec2, DVec3};

use super::coverage::family_at;
use super::dispatch::layout;
use super::model::WET_M;
use super::model::{Building, Layout, Path};
use super::params::*;
use super::styles::{style_at, style_for_culture};
use super::{
    Climate, DocumentedSite, Setting, Site, SiteInputs, SiteOrigin, SiteTile, Style, Tier,
};
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_render, render_to_geo};
use crate::hydrology::hydraulic_geometry;
use crate::landuse::{LandUseSample, scarce};
use crate::region::biome::{BiomeClass, effective_biome, vegetation_era};
use crate::region::frame::{FrameBasis, RegionFrame};
use crate::region::grid::RegionGrid;
use crate::region::noise::hash3;
use crate::spatial::blended_byte;
use crate::spatial::{LatticeCell, lattice_cells_salted, lattice_salt, seed_unit};
use crate::terrain::blended_height_m;

/// The seed streams of a site's decisions ([`seed_unit`]; the jitter uses 0 and 1).
pub const STREAM_KEEP: u32 = 2;
pub const STREAM_BUILDINGS: u32 = 3;
pub const STREAM_LAYOUT: u32 = 4;
/// Probe rings (m) round a point for water and the coast, 16 directions each.
const PROBE_RINGS_M: [f64; 6] = [100.0, 250.0, 500.0, 1_000.0, 1_500.0, 2_000.0];
const PROBE_DIRECTIONS: usize = 16;
/// The slope is read over this baseline (m) either side.
const SLOPE_BASELINE_M: f64 = 20.0;

/// Why ground takes no site.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    Water,
    Ice,
    Steep,
    Flood,
}

/// The ground at a point, as eligibility reads it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ground {
    pub height_m: f32,
    pub slope: f32,
    pub ice: u8,
    /// A river's or lake's drawn water within [`WATER_REACH_M`].
    pub fresh_water: bool,
    /// The sea within [`WATER_REACH_M`].
    pub coast: bool,
    /// The flood margin (m): the highest fresh water within [`FLOOD_REACH_M`] plus its
    /// allowance; `None` with no fresh water that near.
    pub flood_margin_m: Option<f32>,
}

impl Ground {
    /// The first physical gate the ground fails; `flood` adds the flood margin's.
    pub fn refusal(&self, wet: bool, flood: bool) -> Option<Refusal> {
        if wet {
            Some(Refusal::Water)
        } else if self.ice > MAX_SITE_ICE {
            Some(Refusal::Ice)
        } else if self.slope > MAX_SITE_SLOPE {
            Some(Refusal::Steep)
        } else if flood && self.flood_margin_m.is_some_and(|m| self.height_m < m) {
            Some(Refusal::Flood)
        } else {
            None
        }
    }

    /// The top of the raised platform a site here builds (the flood margin), for farmers on
    /// ground under the margin by at most [`MAX_PLATFORM_M`]; `None` for anyone else or on ground
    /// above it.
    pub fn platform_top_m(&self, farming: bool) -> Option<f32> {
        let margin = self.flood_margin_m?;
        (farming && self.height_m < margin && margin - self.height_m <= MAX_PLATFORM_M)
            .then_some(margin)
    }
}

pub use super::model::drawn_water;

/// A building needs dry ground even at the top of the swash. Keep the resting level
/// for navigation, shore probes and landings. Outside a river ribbon the blended
/// level can extend well beyond the drawn bank.
pub fn washes_over(grid: &RegionGrid, x: f64, z: f64) -> bool {
    if crate::terrain::plainly_dry(grid, x, z, crate::terrain::swash::SWASH_MAX_AMPLITUDE_M) {
        return false;
    }
    let w = crate::terrain::blended_water(grid, x, z);
    if f64::from(w.ribbon_m) < crate::hydrology::params::RIBBON_NONE_M {
        return w.ribbon_m >= 0. && w.thickness_m > WET_M;
    }
    w.thickness_m > 0.
        || (w.thickness_m > -crate::terrain::swash::SWASH_MAX_AMPLITUDE_M
            && crate::terrain::swash::swash_crest_m(grid, x, z) > 0.)
}

/// Whether drawn water reaches into region-local `r`: at its centre, or anywhere along its edge
/// (probed every [`PATH_PROBE_M`]), which a river crossing it must cut twice.
pub fn water_crosses(grid: &RegionGrid, r: &super::OrientedRect) -> bool {
    let corners = r.corners();
    washes_over(grid, r.centre[0], r.centre[1])
        || (0..4).any(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) / PATH_PROBE_M)
                .ceil()
                .max(1.0) as usize;
            (0..steps).any(|k| {
                let t = k as f64 / steps as f64;
                washes_over(grid, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            })
        })
}

/// The climate of the site at region-local `(x, z)` at `age`: the biome of the texel the plants
/// would read there for `seed` ([`crate::spatial::pick_texel`]), as that era's
/// vegetation sees it.
pub fn climate_at(grid: &RegionGrid, age: YearsBp, x: f64, z: f64, seed: u32) -> Climate {
    Climate::of(biome_at(grid, age, x, z, seed))
}

/// The era's biome at region-local `(x, z)`, dithered by `seed` where texels of two meet.
pub fn biome_at(grid: &RegionGrid, age: YearsBp, x: f64, z: f64, seed: u32) -> Option<BiomeClass> {
    let (f, i) = crate::spatial::pick_texel(grid, x, z, seed);
    BiomeClass::from_u8(f.surface()[i][0]).map(|b| effective_biome(vegetation_era(age), b))
}

// Documented sites only need these local samples and drawn water at the point.
// Bankfull depth and the surrounding 96 water probes are for procedural placement.
fn slope_and_ice(grid: &RegionGrid, x: f64, z: f64) -> (f32, u8) {
    let e = SLOPE_BASELINE_M;
    let dx = blended_height_m(grid, x + e, z) - blended_height_m(grid, x - e, z);
    let dz = blended_height_m(grid, x, z + e) - blended_height_m(grid, x, z - e);
    let slope = dx.hypot(dz) / (2.0 * e as f32);
    let ice = (blended_byte(grid, x, z, |f, i| f.surface()[i][2]) * 255.0).round() as u8;
    (slope, ice)
}

/// The ground at region-local `(x, z)` (direction `dir`) and whether the point itself is wet.
pub fn ground_at(inputs: &SiteInputs, dir: RenderDir, x: f64, z: f64) -> (Ground, bool) {
    let grid = inputs.grid;
    let height_m = blended_height_m(grid, x, z);
    let (slope, ice) = slope_and_ice(grid, x, z);
    let (mut fresh_water, mut coast, mut fresh_level) = (false, false, None::<f32>);
    for r in PROBE_RINGS_M {
        for k in 0..PROBE_DIRECTIONS {
            let a = std::f64::consts::TAU * k as f64 / PROBE_DIRECTIONS as f64;
            let Some(level) = drawn_water(grid, x + r * a.cos(), z + r * a.sin()) else {
                continue;
            };
            if level.abs() <= SEA_LEVEL_TOLERANCE_M {
                coast = true;
            } else {
                fresh_water = true;
                if r <= FLOOD_REACH_M {
                    fresh_level = Some(fresh_level.map_or(level, |l: f32| l.max(level)));
                }
            }
        }
    }
    let depth = bankfull_depth_m(inputs, dir);
    let flood_margin_m = fresh_level.map(|l| l + FLOOD_EXTRA_M + (FLOOD_DEPTHS - 1.0) * depth);
    let wet = drawn_water(grid, x, z).is_some();
    (
        Ground {
            height_m,
            slope,
            ice,
            fresh_water,
            coast,
            flood_margin_m,
        },
        wet,
    )
}

/// The bankfull depth (m) of the largest river within [`FLOOD_REACH_M`] of `dir` in the era's
/// hydrology, or [`DEFAULT_BANKFULL_DEPTH_M`] without hydrology or a river.
fn bankfull_depth_m(inputs: &SiteInputs, dir: RenderDir) -> f32 {
    let Some(hydro) = inputs.hydro else {
        return DEFAULT_BANKFULL_DEPTH_M;
    };
    let mut near = Vec::new();
    hydro
        .rivers
        .near(&hydro.lattice, dir, FLOOD_REACH_M, &mut near);
    near.iter()
        .map(|&k| hydraulic_geometry(hydro.rivers.nodes()[k as usize].discharge_m3s).1)
        .fold(None, |m: Option<f32>, d| Some(m.map_or(d, |m| m.max(d))))
        .unwrap_or(DEFAULT_BANKFULL_DEPTH_M)
}

/// Whether people farm at a place at `age`: HYDE's cropland there, or (where HYDE says nothing
/// of cropland) an age at or after the region's first farming entry.
pub fn farming(lu: &LandUseSample, age: YearsBp, first_farming: Option<YearsBp>) -> bool {
    match lu.cropland {
        Some(c) if c > 0.0 => true,
        _ => first_farming.is_some_and(|f| age.0 <= f.0),
    }
}

/// The population density (per km²) a lattice site reads: HYDE's, or a stand-in where HYDE says
/// nothing (ruling R18). Where people farm, HYDE's density is floored at the farming stand-in
/// (ruling R22): HYDE spreads a prehistoric region's people evenly over its land (about 3 per km²
/// on the Indus plain in 2000 BCE), while farmers gathered in villages along the rivers. Land with
/// no fields and next to nobody keeps what it has ([`scarce`]).
pub fn density_per_km2(lu: &LandUseSample, farming: bool) -> f32 {
    let empty_land = lu.cropland == Some(0.0)
        && lu.pasture.unwrap_or(0.0) == 0.0
        && lu.built.unwrap_or(0.0) == 0.0;
    match (lu.density_per_km2, farming) {
        (Some(d), true) if d <= scarce::PER_KM2 && empty_land => d,
        (Some(d), true) => d.max(FALLBACK_FARMING_DENSITY),
        (Some(d), false) => d,
        (None, true) => FALLBACK_FARMING_DENSITY,
        (None, false) => FALLBACK_FORAGING_DENSITY,
    }
}

/// [`density_per_km2`] with biome-specific mobile forager densities from D-PLACE Binford v3.3
/// (`culture/forager_camps.json`) when land use gives no density and nobody farms.
pub fn density_for(lu: &LandUseSample, farming: bool, biome: Option<BiomeClass>) -> f32 {
    match (lu.density_per_km2, farming, biome) {
        (None, false, Some(b)) => super::foragers::profile(Some(b)).density_per_km2,
        _ => density_per_km2(lu, farming),
    }
}

/// A lattice site's tier from its density (D7's table): only camps before farming unless HYDE
/// reports built-up ground (`lu.built > 0`, e.g. modern Arctic or coastal towns); a hamlet
/// needs built-up ground, cropland or pasture, which farming land is taken to have where HYDE says
/// nothing; a market town needs water near.
pub fn lattice_tier(lu: &LandUseSample, density: f32, farming: bool, water_near: bool) -> Tier {
    let built = lu.built.is_some_and(|b| b > 0.0);
    if !farming && !built {
        return Tier::Camp;
    }
    let tended = built
        || match (lu.cropland, lu.pasture) {
            (None, None) => true,
            (c, p) => c.unwrap_or(0.0) + p.unwrap_or(0.0) > 0.0,
        };
    if density >= MARKET_TOWN_DENSITY && water_near && tended {
        Tier::MarketTown
    } else if density >= VILLAGE_DENSITY && tended {
        Tier::Village
    } else if density >= HAMLET_DENSITY && tended {
        Tier::Hamlet
    } else {
        Tier::Camp
    }
}

/// The chance a lattice cell of `area_km2` keeps a site of `tier` where `density_per_km2` people
/// live (at most [`MAX_SITE_P`]).
fn tier_chance(density_per_km2: f32, area_km2: f64, tier: Tier) -> f64 {
    tier_chance_for(density_per_km2, area_km2, tier, None)
}

fn tier_chance_for(
    density_per_km2: f32,
    area_km2: f64,
    tier: Tier,
    biome: Option<BiomeClass>,
) -> f64 {
    (f64::from(density_per_km2) * area_km2 / f64::from(people_for(tier, biome))).min(MAX_SITE_P)
}

/// The chance a farming cell of `area_km2` keeps an outlying hamlet: where the village score
/// leaves part of the population unplaced, farming households live in small outlying hamlets,
/// bounded by the cultivated area (one hamlet per square kilometre of cropland).
fn rural_chance(lu: &LandUseSample, farms: bool, area_km2: f64) -> f64 {
    if !farms {
        return 0.0;
    }
    let density = density_per_km2(lu, farms);
    tier_chance(density, area_km2, Tier::Hamlet)
        .min(area_km2 * f64::from(lu.cropland.unwrap_or_default().clamp(0., 1.)))
}

/// The most a lattice cell of `area_km2` with land use `lu` can keep a site with, read from the
/// land use alone, before its ground: either its usual settlement, near water or not, or an
/// agricultural hamlet. The land-use pass gathers the painted fields round the cells that pass
/// it (`timefly_worldgen::generate::landuse`), so the fields and the villages agree.
pub fn keep_bound(lu: &LandUseSample, farms: bool, area_km2: f64) -> f64 {
    let density = density_per_km2(lu, farms);
    let chance = |tier: Tier| tier_chance(density, area_km2, tier);
    chance(lattice_tier(lu, density, farms, true))
        .max(chance(lattice_tier(lu, density, farms, false)))
        .max(rural_chance(lu, farms, area_km2))
}

/// The people a lattice site of `tier` stands for.
fn people(tier: Tier) -> f32 {
    match tier {
        Tier::Camp => PEOPLE_PER_SITE[0],
        Tier::Hamlet => PEOPLE_PER_SITE[1],
        Tier::Village => PEOPLE_PER_SITE[2],
        Tier::MarketTown | Tier::Town => PEOPLE_PER_SITE[3],
    }
}

fn people_for(tier: Tier, biome: Option<BiomeClass>) -> f32 {
    match (tier, biome) {
        (Tier::Camp, Some(b)) => super::foragers::profile(Some(b)).camp_people,
        _ => people(tier),
    }
}

/// The building count range of a lattice tier (D7's table).
pub fn building_range(tier: Tier) -> (u32, u32) {
    match tier {
        Tier::Camp => (1, 6),
        Tier::Hamlet => (5, 20),
        Tier::Village => (20, 80),
        Tier::MarketTown => (80, 300),
        Tier::Town => (300, 1_500),
    }
}

/// [`building_range`] with biome-specific mobile forager shelter counts from D-PLACE Binford v3.3
/// (`culture/forager_camps.json`) for [`Tier::Camp`].
pub fn building_range_for(tier: Tier, biome: Option<BiomeClass>) -> (u32, u32) {
    match (tier, biome) {
        (Tier::Camp, Some(b)) => {
            let p = super::foragers::profile(Some(b));
            (p.shelters_min, p.shelters_max)
        }
        _ => building_range(tier),
    }
}

/// The settlement lattice's salt.
pub fn site_salt() -> u32 {
    hash3([0x5173, 0, 0], SETTLEMENT_SEED) ^ lattice_salt(SITE_CELL_M)
}

/// What a lattice cell's decision rests on (the tests explain differences between regions with
/// it).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CellDecision {
    pub keep: f64,
    /// The keep test's probability (its upper bound where decided before reading the ground).
    pub p: f64,
    /// Probability before adding outlying agricultural hamlets.
    #[cfg(test)]
    pub village_p: f64,
    pub inhabited: Option<bool>,
    pub ground: Option<Ground>,
    pub refusal: Option<Refusal>,
    /// Turned away for a documented site's clearance.
    pub near_documented: bool,
    pub site: Option<Site>,
}

/// Reads the biome for forager camp scaling only when a cell can plausibly become a camp
/// (non-farming, or HYDE density below [`HAMLET_DENSITY`]), keeping farming sites independent of
/// the grid's biome bytes.
fn forager_biome(
    inputs: &SiteInputs,
    lu: &LandUseSample,
    farms: bool,
    age: YearsBp,
    x: f64,
    z: f64,
    seed: u32,
) -> Option<BiomeClass> {
    if !farms || lu.density_per_km2.is_none_or(|d| d < HAMLET_DENSITY) {
        biome_at(inputs.grid, age, x, z, seed)
    } else {
        None
    }
}

/// Decides one lattice cell. `placed` lists the documented sites near enough to matter, as
/// `(centre, radius m)`.
pub fn decide_cell(
    inputs: &SiteInputs,
    basis: &FrameBasis,
    cell: &LatticeCell,
    placed: &[(DVec3, f64)],
) -> CellDecision {
    let mut d = CellDecision {
        keep: seed_unit(cell.seed, STREAM_KEEP),
        p: 0.0,
        #[cfg(test)]
        village_p: 0.0,
        inhabited: None,
        ground: None,
        refusal: None,
        near_documented: false,
        site: None,
    };
    let Some((x, z)) = basis.dir_to_local(cell.dir) else {
        return d;
    };
    if inputs.grid.volcanic_at(x, z).excluded()
        || inputs
            .grid
            .surveyed_land()
            .at(x, z)
            .is_some_and(|c| c != crate::region::land_cover::Cover::Urban)
    {
        return d;
    }
    // A chosen skyline draws its own ground, and a recorded city its own houses over its
    // footprint.
    if super::city::claims(inputs.grid, cell.dir, inputs.age())
        || super::city::encloses(inputs.grid, cell.dir)
    {
        return d;
    }
    let lu = (inputs.landuse)(render_to_geo(cell.dir));
    d.inhabited = lu.inhabited;
    if lu.inhabited != Some(true) {
        return d;
    }
    let age = inputs.age();
    let farms = farming(&lu, age, inputs.first_farming);
    let biome = forager_biome(inputs, &lu, farms, age, x, z, cell.seed);
    let density = density_for(&lu, farms, biome);
    let area_km2 = cell.area_m2(SITE_CELL_M) / 1e6;
    let chance = |tier: Tier| tier_chance_for(density, area_km2, tier, biome);
    let rural = rural_chance(&lu, farms, area_km2);
    let upper = chance(lattice_tier(&lu, density, farms, true))
        .max(chance(lattice_tier(&lu, density, farms, false)))
        .max(rural);
    if d.keep >= upper {
        d.p = upper;
        return d;
    }
    let (ground, wet) = ground_at(inputs, cell.dir, x, z);
    d.ground = Some(ground);
    d.refusal = ground.refusal(wet, true);
    let platform_top_m = ground.platform_top_m(farms);
    if d.refusal == Some(Refusal::Flood) && platform_top_m.is_some() {
        d.refusal = None;
    }
    if d.refusal.is_some() {
        return d;
    }
    let water_near = ground.fresh_water || ground.coast;
    let tier = lattice_tier(&lu, density, farms, water_near);
    let flat_score = if water_near { 1.0 } else { 0.4 }
        * if farms {
            0.6 + 0.4 * f64::from(lu.cropland.unwrap_or(0.5).clamp(0.0, 1.0))
        } else {
            1.0
        };
    let score = flat_score * (1.0 - 0.5 * f64::from(ground.slope / MAX_SITE_SLOPE));
    let village = chance(tier) * score;
    #[cfg(test)]
    {
        d.village_p = village;
    }
    d.p = village + rural * (1. - score);
    if d.keep >= d.p {
        return d;
    }
    // Overlapping grids sample slightly different slopes. Let that affect whether
    // a site survives, but use the flat-ground cutoff to size a shared site.
    let tier = if d.keep < chance(tier) * flat_score {
        tier
    } else {
        Tier::Hamlet
    };
    let here = cell.dir.0.normalize();
    if placed
        .iter()
        .any(|&(c, r)| angle_m(here, c) < r + DOCUMENTED_CLEARANCE_M)
    {
        d.near_documented = true;
        return d;
    }
    // A camp keeps its own shapes whatever the culture.
    let style = if tier == Tier::Camp {
        Style::Grid
    } else {
        let geo = render_to_geo(cell.dir);
        if super::frontier_town::holds(geo, age, tier) {
            Style::Frontier
        } else {
            style_at(geo, age, tier)
        }
    };
    // A coarse population cell can span a bay. Don't infer a downtown and its farms
    // on a narrow spit with sea on opposite sides (Sandy Hook). Surveyed buildings,
    // recorded cities and smaller settlements are placed independently.
    if style == Style::Metro
        && tier == Tier::MarketTown
        && ground.coast
        && inputs.grid.surveyed_land().at(x, z).is_none()
        && sea_on_both_sides(inputs.grid, x, z)
    {
        return d;
    }
    let (lo, hi) = building_range_for(tier, biome);
    let buildings = lo
        + ((f64::from(hi - lo + 1) * seed_unit(cell.seed, STREAM_BUILDINGS)) as u32).min(hi - lo);
    d.site = Some(Site {
        origin: SiteOrigin::Lattice(*cell),
        tier,
        kit: inputs
            .kits
            .for_family(family_at(render_to_geo(cell.dir), age, tier, style)),
        centre: RenderDir(here),
        seed: hash3([cell.seed as i32, STREAM_LAYOUT as i32, 0], SETTLEMENT_SEED),
        buildings,
        city: false,
        farming: farms,
        platform_top_m,
        setting: setting_at(inputs, RenderDir(here), tier),
        style,
        // Found by the scan, from its neighbours (SiteScan::step).
        room_m: None,
    });
    d
}

/// A shore site may sit well off the middle of a spit. Check the near bank
/// within 500 m and the opposite one out to the site's water-search limit.
pub(super) fn sea_on_both_sides(grid: &RegionGrid, x: f64, z: f64) -> bool {
    (0..PROBE_DIRECTIONS).any(|k| {
        let a = std::f64::consts::TAU * k as f64 / PROBE_DIRECTIONS as f64;
        let (dz, dx) = a.sin_cos();
        let sea = |r: f64| {
            drawn_water(grid, x + r * dx, z + r * dz)
                .is_some_and(|h| h.abs() <= SEA_LEVEL_TOLERANCE_M)
        };
        sea(500.) && PROBE_RINGS_M.iter().rev().any(|r| sea(-r))
    })
}

pub use super::model::angle_m;

/// A stable seed from a documented site's name (FNV-1a).
fn name_seed(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// Where documented site `site` stands in the region: its coordinates, or the nearest eligible
/// ground (water, ice and slope; not the flood margin) within [`DOCUMENTED_SHIFT_M`], searched in
/// rings; `None` when none is. Outside the region's grid it stands at its coordinates.
pub fn place_documented(
    inputs: &SiteInputs,
    basis: &FrameBasis,
    site: &DocumentedSite,
) -> Option<RenderDir> {
    let dir = geo_to_render(site.centre);
    let half = inputs.grid.apron.size_m / 2.0 - DOCUMENTED_SHIFT_M;
    let Some((x, z)) = basis
        .dir_to_local(dir)
        .filter(|(x, z)| x.abs() < half && z.abs() < half)
    else {
        return Some(dir);
    };
    if inputs.grid.volcanic_at(x, z).excluded() {
        return None;
    }
    let ok = |px: f64, pz: f64, ice_free: bool| {
        if inputs.grid.volcanic_at(px, pz).excluded() {
            return None;
        }
        let d = basis.local_to_dir(px, pz);
        let (slope, ice) = slope_and_ice(inputs.grid, px, pz);
        (slope <= MAX_SITE_SLOPE
            && (ice <= MAX_SITE_ICE || ice_free)
            && drawn_water(inputs.grid, px, pz).is_none())
        .then_some(d)
    };
    // The coarse ice fraction describes a whole cell. A surveyed dwelling locates its
    // ice-free ground more precisely, only at the attested centre during occupation.
    if let Some(d) = ok(x, z, site.ice_free_centre && site.occupied(inputs.age())) {
        return Some(if site.gazetteer() { dir } else { d });
    }
    let local = RegionFrame { center: dir }.basis();
    let rings = (DOCUMENTED_SHIFT_M / SHIFT_RING_M) as usize;
    (1..=rings).find_map(|ring| {
        let r = SHIFT_RING_M * ring as f64;
        (0..SHIFT_PROBES).find_map(|k| {
            let a = std::f64::consts::TAU * k as f64 / SHIFT_PROBES as f64;
            if site.gazetteer() {
                let probe = local.local_to_dir(r * a.cos(), r * a.sin());
                let (px, pz) = basis.dir_to_local(probe)?;
                ok(px, pz, false).map(|_| probe)
            } else {
                ok(x + r * a.cos(), z + r * a.sin(), false)
            }
        })
    })
}

/// A documented site as placed: its [`Site`].
fn documented_site(inputs: &SiteInputs, index: usize, centre: RenderDir) -> Site {
    let s = &inputs.documented[index];
    let tier = s.tier();
    // A site whose people's area still builds their own way (the contact table: the Lenape
    // villages' longhouses) takes the area's style, else its culture's.
    let age = inputs.age();
    // A site without an explicit culture takes the regional style and kit for this year.
    let (style, kit) = if s.culture.is_empty() {
        let style = style_at(s.centre, age, tier);
        (
            style,
            inputs
                .kits
                .for_family(family_at(s.centre, age, tier, style)),
        )
    } else if s.culture == super::frontier_town::CULTURE {
        (
            Style::Frontier,
            inputs.kits.for_family(super::frontier_town::FAMILY),
        )
    } else {
        let style = super::contact::native_area(s.centre, age)
            .and_then(|a| a.style)
            .or_else(|| style_for_culture(&s.culture))
            .unwrap_or(Style::Plain);
        (style, inputs.kits.for_culture(Some(&s.culture)))
    };
    // Longhouses hold many families each: a few to the hectare, not a village's thirty houses
    // (Garoga's nine or more in 1.8 ha).
    let (per_ha, least) = match style {
        Style::Longhouses | Style::Stockade => (DOCUMENTED_LONGHOUSES_PER_HA, 6),
        _ => (DOCUMENTED_BUILDINGS_PER_HA, 20),
    };
    let buildings = ((s.layout_area_ha() * per_ha).round() as u32).max(least);
    Site {
        origin: SiteOrigin::Documented(index),
        tier,
        kit,
        centre: RenderDir(centre.0.normalize()),
        seed: s.ohm_id.map_or_else(
            || s.pleiades_id.unwrap_or_else(|| name_seed(&s.name)),
            super::ohm::seed,
        ),
        buildings,
        city: s.city(),
        farming: !s.gazetteer()
            || farming(
                &(inputs.landuse)(s.centre),
                age,
                super::first_farming(
                    crate::culture::Chronology::shipped(),
                    crate::culture::Regions::shipped(),
                    s.centre,
                ),
            ),
        // The record places it; generated villages alone raise platforms (owner ruling).
        platform_top_m: None,
        // Its plan is the record's (the Harappan towns' grids run near the cardinal directions),
        // but for a frontier town's, whose main street followed its gulch or its river.
        setting: if style == Style::Frontier {
            setting_at(inputs, centre, tier)
        } else {
            Setting::OPEN
        },
        style,
        room_m: None,
    }
}

/// The documented sites occupied at the age whose placed centre lies within `reach_m` of the
/// tile (region-local), with their centres.
fn documented_near(
    inputs: &SiteInputs,
    basis: &FrameBasis,
    tile: SiteTile,
    reach_m: f64,
) -> Vec<(usize, RenderDir)> {
    let age = inputs.age();
    let [x0, z0] = tile.min_m;
    let mid = tile.size_m / 2.;
    let centre = basis.local_to_dir(x0 + mid, z0 + mid);
    // The projection preserves radial distance and contracts transverse distances
    // on the sphere. The latitude query also includes the largest layout radius.
    let reach = (mid + reach_m + DOCUMENTED_SHIFT_M) * std::f64::consts::SQRT_2;
    super::documented::nearby_indices(inputs.documented, render_to_geo(centre), reach)
        .map(|i| (i, &inputs.documented[i]))
        .filter(|(_, s)| s.occupied(age))
        .filter(|(_, s)| {
            basis
                .dir_to_local(geo_to_render(s.centre))
                .is_some_and(|(x, z)| {
                    let r = reach_m + s.radius_m() + DOCUMENTED_SHIFT_M;
                    x >= x0 - r
                        && x < x0 + tile.size_m + r
                        && z >= z0 - r
                        && z < z0 + tile.size_m + r
                })
        })
        .filter_map(|(i, s)| {
            let placed = place_documented(inputs, basis, s)?;
            if s.gazetteer() && super::city::claims(inputs.grid, placed, age) {
                return None;
            }
            Some((i, placed))
        })
        .collect()
}

/// The sites whose centres fall in the region-local `tile`: documented ones first, in the
/// table's order, then the lattice's, in lattice order.
pub fn sites_in(inputs: &SiteInputs, tile: SiteTile) -> Vec<Site> {
    let mut scan = SiteScan::new(inputs, tile);
    while !scan.step(inputs) {}
    scan.into_sites()
}

/// [`sites_in`] a step at a time, for the web's time-boxed placement (M5 Task 18): each
/// [`SiteScan::step`] decides one lattice cell of the tile, or one neighbouring cell a kept site
/// may give way to. Each cell's decision is kept, so a neighbour shared by several sites is
/// decided once.
///
/// **Crowding.** A lattice site stands down when a neighbouring lattice cell's site that it gives
/// way to stands too close: their layouts' radii plus [`SITE_GAP_M`] apart or nearer. Each
/// neighbour is decided as it would be on its own, crowding aside, so the answer depends only on
/// the two cells and overlapping regions agree; a site that gives way to one that itself gives
/// way still stands down, which only ever leaves a little more room.
#[derive(Clone)]
pub struct SiteScan {
    basis: FrameBasis,
    placed: Vec<(DVec3, f64)>,
    /// The region's busy airports' grounds, which no lattice site comes onto
    /// ([`crate::works::airport_grounds`]).
    grounds: Vec<crate::works::AirportGrounds>,
    cells: Vec<LatticeCell>,
    next: usize,
    /// The kept lattice site being tested against its neighbours.
    checking: Option<CrowdCheck>,
    decided: std::collections::HashMap<(u8, [i64; 2]), Decided>,
    out: Vec<Site>,
}

/// A decided cell's site, and its layout's radius once read.
type Decided = (Option<Site>, Option<f64>);

/// A kept lattice site, its layout's radius, and the neighbouring cells within its reach left
/// to test; for a site that lays field tracks, the cells out to [`ROOM_REACH_M`] too, and the
/// nearest neighbour found so far (m).
#[derive(Clone)]
struct CrowdCheck {
    site: Site,
    radius: f64,
    neighbours: Vec<LatticeCell>,
    next: usize,
    nearest_m: Option<f64>,
}

impl SiteScan {
    /// The scan of `tile`: its documented sites (placed now) and its lattice cells.
    pub fn new(inputs: &SiteInputs, tile: SiteTile) -> SiteScan {
        let basis = inputs.grid.spec.frame().basis();
        let documented = documented_near(inputs, &basis, tile, DOCUMENTED_CLEARANCE_M);
        let out: Vec<Site> = documented
            .iter()
            .filter_map(|&(i, c)| {
                let (x, z) = basis.dir_to_local(c)?;
                tile.contains(x, z).then(|| documented_site(inputs, i, c))
            })
            .chain(super::city::sites_in(inputs, &basis, tile))
            .collect();
        let placed: Vec<(DVec3, f64)> = documented
            .iter()
            .map(|&(i, c)| (c.0.normalize(), inputs.documented[i].radius_m()))
            .collect();
        let cells = lattice_cells_salted(&basis, tile, SITE_CELL_M, site_salt()).collect();
        SiteScan {
            grounds: crate::works::airport_grounds(&inputs.grid.spec),
            basis,
            placed,
            cells,
            next: 0,
            checking: None,
            decided: Default::default(),
            out,
        }
    }

    /// Cell `cell`'s site, crowding aside ([`decide_cell`]), decided once.
    fn site_of(&mut self, inputs: &SiteInputs, cell: &LatticeCell) -> Option<Site> {
        let (basis, placed, grounds) = (&self.basis, &self.placed, &self.grounds);
        let on_grounds = |site: &Site| {
            basis.dir_to_local(site.centre).is_some_and(|(x, z)| {
                grounds
                    .iter()
                    .any(|g| g.contains(DVec2::new(x, z), GROUNDS_CLEARANCE_M))
            })
        };
        self.decided
            .entry((cell.face, cell.ij))
            .or_insert_with(|| {
                let site = decide_cell(inputs, basis, cell, placed).site;
                (site.filter(|s| !on_grounds(s)), None)
            })
            .0
    }

    /// The radius of cell `cell`'s site's layout, read once.
    fn radius_of(&mut self, cell: &LatticeCell, site: &Site) -> f64 {
        let entry = self
            .decided
            .get_mut(&(cell.face, cell.ij))
            .expect("decided before its radius");
        *entry
            .1
            .get_or_insert_with(|| layout_radius_m(&layout(site)))
    }

    /// One step; `true` once the scan is done ([`SiteScan::into_sites`]).
    pub fn step(&mut self, inputs: &SiteInputs) -> bool {
        if let Some(mut check) = self.checking.take() {
            let Some(cell) = check.neighbours.get(check.next).copied() else {
                // No neighbour it gives way to stands near enough: it stays, with half the way
                // to its nearest neighbour for its tracks.
                let mut site = check.site;
                site.room_m = check.nearest_m.map(|d| 0.5 * d);
                self.out.push(site);
                return false;
            };
            check.next += 1;
            let here = check.site.centre.0;
            if let Some(other) = self.site_of(inputs, &cell) {
                let d = angle_m(here, other.centre.0);
                if let Some(nearest) = check.nearest_m.as_mut() {
                    *nearest = nearest.min(d);
                }
                // Crowding reads only the cells within its own reach, as without tracks.
                if angle_m(here, cell.dir.0) < check.radius + MAX_LATTICE_RADIUS_M + SITE_GAP_M
                    && gives_way(&check.site, &other)
                    && d < check.radius + self.radius_of(&cell, &other) + SITE_GAP_M
                {
                    // Crowded: it stands down.
                    return false;
                }
            }
            self.checking = Some(check);
            return false;
        }
        let Some(cell) = self.cells.get(self.next).copied() else {
            return true;
        };
        self.next += 1;
        let Some(site) = self.site_of(inputs, &cell) else {
            return false;
        };
        // Only a lattice site with a place in the region can be crowded.
        let (SiteOrigin::Lattice(own), Some((x, z))) =
            (site.origin, self.basis.dir_to_local(site.centre))
        else {
            self.out.push(site);
            return false;
        };
        let radius = self.radius_of(&cell, &site);
        let crowd = radius + MAX_LATTICE_RADIUS_M + SITE_GAP_M;
        // A farming site that lays tracks also finds its nearest neighbour within
        // ROOM_REACH_M (each decided crowding aside, as for crowding, so two neighbours agree
        // and their tracks keep to their own halves), and never nearer than a documented
        // site's edge.
        let tracks =
            site.farming && site.tier != Tier::Camp && inputs.age().date() < TRACKS_UNTIL_CE;
        let nearest_m = tracks.then(|| {
            self.placed
                .iter()
                .map(|&(c, r)| 2.0 * (angle_m(site.centre.0, c) - r).max(0.0))
                .fold(ROOM_REACH_M, f64::min)
        });
        let reach = if tracks {
            crowd.max(ROOM_REACH_M)
        } else {
            crowd
        };
        let around = SiteTile {
            min_m: [x - reach, z - reach],
            size_m: 2.0 * reach,
        };
        let here = site.centre.0;
        let neighbours = lattice_cells_salted(&self.basis, around, SITE_CELL_M, site_salt())
            .filter(|c| (c.face, c.ij) != (own.face, own.ij) && angle_m(here, c.dir.0) < reach)
            .collect();
        self.checking = Some(CrowdCheck {
            site,
            radius,
            neighbours,
            next: 0,
            nearest_m,
        });
        false
    }

    /// The sites found ([`sites_in`]'s, once [`SiteScan::step`] says the scan is done).
    pub fn into_sites(self) -> Vec<Site> {
        self.out
    }
}

/// The setting of a lattice site of `tier` at `centre` ([`Setting`]), from the drawn ground
/// probed in the site's own tangent frame (directions, so every region reads the same places):
///
/// - **Water** on the [`SETTING_WATER_RINGS_M`] (nearer probes weighing more) lines it up along
///   the shore or bank, stretched fully, when the water lies mostly to one side.
/// - Otherwise a **slope** (on the [`SETTING_RING_M`] ring) of at least [`CONTOUR_SLOPE`]'s
///   first value lines it up along the contour, stretched more the steeper.
/// - Otherwise **relief** across one way and not the other (a valley floor, a spur or ridge)
///   of at least [`VALLEY_RELIEF_M`]'s first value lines it up the level way.
/// - Otherwise it is [`Setting::OPEN`].
pub fn setting_at(inputs: &SiteInputs, centre: RenderDir, tier: Tier) -> Setting {
    let max_stretch = MAX_STRETCH[tier as usize];
    if max_stretch <= 1.0 {
        return Setting::OPEN;
    }
    let grid = inputs.grid;
    let basis = grid.spec.frame().basis();
    let local = RegionFrame { center: centre }.basis();
    let at = |u: f64, v: f64| basis.dir_to_local(local.local_to_dir(u, v));
    let n = SETTING_DIRECTIONS;
    let angle = |k: usize| std::f64::consts::TAU * k as f64 / n as f64;
    // The axis yaw along direction `a` (radians from +u towards +v), folded to one half turn.
    let along = |a: f64| (-a).rem_euclid(std::f64::consts::PI);
    let (mut wu, mut wv, mut weight) = (0.0, 0.0, 0.0);
    for r in SETTING_WATER_RINGS_M {
        for k in 0..n {
            let a = angle(k);
            if at(r * a.cos(), r * a.sin()).is_some_and(|(x, z)| drawn_water(grid, x, z).is_some())
            {
                wu += a.cos() / r;
                wv += a.sin() / r;
                weight += 1.0 / r;
            }
        }
    }
    if weight > 0.0 && wu.hypot(wv) > 0.3 * weight {
        return Setting {
            axis_yaw: Some(along(wv.atan2(wu) + std::f64::consts::FRAC_PI_2)),
            stretch: max_stretch,
        };
    }
    let Some(h0) = at(0.0, 0.0).map(|(x, z)| f64::from(blended_height_m(grid, x, z))) else {
        return Setting::OPEN;
    };
    let r = SETTING_RING_M;
    let h: Vec<f64> = (0..n)
        .map(|k| {
            let a = angle(k);
            at(r * a.cos(), r * a.sin())
                .map_or(h0, |(x, z)| f64::from(blended_height_m(grid, x, z)))
        })
        .collect();
    let (mut gu, mut gv) = (0.0, 0.0);
    for (k, hk) in h.iter().enumerate() {
        gu += (hk - h0) * angle(k).cos();
        gv += (hk - h0) * angle(k).sin();
    }
    let (gu, gv) = (2.0 * gu / (n as f64 * r), 2.0 * gv / (n as f64 * r));
    let slope = gu.hypot(gv);
    let ramp = |x: f64, [lo, hi]: [f64; 2]| ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    if slope >= CONTOUR_SLOPE[0] {
        return Setting {
            axis_yaw: Some(along(gv.atan2(gu) + std::f64::consts::FRAC_PI_2)),
            stretch: 1.0 + (max_stretch - 1.0) * ramp(slope, CONTOUR_SLOPE),
        };
    }
    // The relief across each of the half turn's directions: the mean rise to either side.
    let relief: Vec<f64> = (0..n / 2)
        .map(|k| ((h[k] + h[k + n / 2]) / 2.0 - h0).abs())
        .collect();
    let (level, low) = relief
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1).then(a.0.cmp(&b.0)))
        .map(|(k, &v)| (k, v))
        .unwrap_or((0, 0.0));
    let high = relief.iter().copied().fold(0.0, f64::max);
    if high - low >= VALLEY_RELIEF_M[0] {
        return Setting {
            axis_yaw: Some(along(angle(level))),
            stretch: 1.0 + (max_stretch - 1.0) * ramp(high - low, VALLEY_RELIEF_M),
        };
    }
    Setting::OPEN
}

/// The farthest a layout's buildings reach from the site's centre (m): its farthest corner.
pub fn layout_radius_m(layout: &Layout) -> f64 {
    layout
        .buildings
        .iter()
        .flat_map(|b| b.footprint.corners())
        .map(|[x, z]| x.hypot(z))
        .fold(0.0, f64::max)
}

/// Whether lattice site `a` gives way to `b` where their layouts would meet: the larger tier
/// wins, then the more buildings, then the larger seed (any fixed order does).
fn gives_way(a: &Site, b: &Site) -> bool {
    (a.tier, a.buildings, a.seed) < (b.tier, b.buildings, b.seed)
}

/// Fits the layout to drawn water. A lattice site is dropped when more than [`MAX_WET_SHARE`]
/// of its buildings stand in water. Documented sites retain their dry buildings. All layouts omit buildings touching water
/// (centre or a corner), the path stretches crossing it (probed every [`PATH_PROBE_M`]) and the
/// fields reaching it. Water is read as eligibility reads it, so overlapping regions agree to
/// their interpolation.
pub fn fit_to_water(inputs: &SiteInputs, site: &Site, layout: Layout) -> Option<Layout> {
    let mut fit = WaterFit::new(site, layout);
    loop {
        if let Some(fitted) = fit.step(inputs, usize::MAX) {
            return fitted;
        }
    }
}

/// [`fit_to_water`] a piece at a time, for the web's time-boxed placement (M5 Task 18): each
/// [`WaterFit::step`] tests up to so many buildings, probes along a path, or fields.
#[derive(Clone)]
pub struct WaterFit {
    local: FrameBasis,
    /// How many wet buildings this layout can lose before the site is discarded.
    max_wet: usize,
    buildings: std::vec::IntoIter<Building>,
    kept: Vec<Building>,
    /// [`Layout::wholes`] of `buildings`, and of `kept`.
    wholes: std::vec::IntoIter<[f64; 2]>,
    kept_wholes: Vec<[f64; 2]>,
    wet: usize,
    paths: std::vec::IntoIter<Path>,
    /// The path being probed: its next segment and the dry run so far.
    path: Option<(Path, usize, Vec<[f64; 2]>)>,
    kept_paths: Vec<Path>,
    fields: std::vec::IntoIter<super::FieldPatch>,
    kept_fields: Vec<super::FieldPatch>,
    masses: Vec<Building>,
    playgrounds: Vec<super::city::Playground>,
    grounds: Vec<super::city::CivicGround>,
    hard_standing: Vec<super::HardStanding>,
    street_blocks: Vec<super::city::StreetBlock>,
}

impl WaterFit {
    /// The fit of `site`'s `layout`.
    pub fn new(site: &Site, layout: Layout) -> WaterFit {
        let count = layout.buildings.len();
        let max_wet = match site.origin {
            SiteOrigin::Lattice(_) => (MAX_WET_SHARE * count as f64) as usize,
            SiteOrigin::Documented(_) => count.saturating_sub(1),
            SiteOrigin::Skyline(_) | SiteOrigin::Fabric(_) => count,
        };
        WaterFit {
            local: RegionFrame {
                center: site.centre,
            }
            .basis(),
            max_wet,
            buildings: layout.buildings.into_iter(),
            kept: Vec::new(),
            wholes: layout.wholes.into_iter(),
            kept_wholes: Vec::new(),
            wet: 0,
            paths: layout.paths.into_iter(),
            path: None,
            kept_paths: Vec::new(),
            fields: layout.fields.into_iter(),
            kept_fields: Vec::new(),
            masses: layout.masses,
            playgrounds: layout.playgrounds,
            grounds: layout.grounds,
            hard_standing: layout.hard_standing,
            street_blocks: layout.street_blocks,
        }
    }

    /// Tests up to `n` buildings, or up to `n` probes along a path, or up to `n` fields: `Some` once done, holding
    /// [`fit_to_water`]'s answer.
    pub fn step(&mut self, inputs: &SiteInputs, n: usize) -> Option<Option<Layout>> {
        let grid = inputs.grid;
        let basis = grid.spec.frame().basis();
        let local = &self.local;
        let wet = |p: [f64; 2]| {
            basis
                .dir_to_local(local.local_to_dir(p[0], p[1]))
                .is_some_and(|(x, z)| washes_over(grid, x, z))
        };
        let wet_rect = |r: &super::OrientedRect| wet(r.centre) || r.corners().into_iter().any(wet);
        if self.buildings.len() > 0 {
            for b in self.buildings.by_ref().take(n) {
                let whole = self.wholes.next();
                if wet_rect(&b.footprint) {
                    self.wet += 1;
                } else {
                    self.kept.push(b);
                    self.kept_wholes.extend(whole);
                }
            }
            // Past the share it can only stay past it.
            return (self.wet > self.max_wet).then_some(None);
        }
        // A path's stretches, up to `n` probes' worth a step.
        if self.path.is_none() {
            self.path = self.paths.next().map(|p| (p, 0, Vec::new()));
        }
        if let Some((p, mut i, mut run)) = self.path.take() {
            let mut probes = 0;
            while i + 1 < p.points.len() && probes < n {
                let (a, b) = (p.points[i], p.points[i + 1]);
                i += 1;
                let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) / PATH_PROBE_M)
                    .ceil()
                    .max(1.0) as usize;
                probes += steps + 1;
                let dry = (0..=steps).all(|k| {
                    let t = k as f64 / steps as f64;
                    !wet([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
                });
                if dry {
                    if run.is_empty() {
                        run.push(a);
                    }
                    run.push(b);
                } else if run.len() >= 2 {
                    self.kept_paths.push(Path {
                        points: std::mem::take(&mut run),
                        width_m: p.width_m,
                    });
                } else {
                    run.clear();
                }
            }
            if i + 1 < p.points.len() {
                self.path = Some((p, i, run));
            } else if run.len() >= 2 {
                self.kept_paths.push(Path {
                    points: run,
                    width_m: p.width_m,
                });
            }
            return None;
        }
        if self.fields.len() > 0 {
            for f in self.fields.by_ref().take(n) {
                if !wet_rect(&f.area) {
                    self.kept_fields.push(f);
                }
            }
            if self.fields.len() > 0 {
                return None;
            }
        }
        // A park with water in it is left out whole.
        let mut playgrounds = std::mem::take(&mut self.playgrounds);
        playgrounds.retain(|p| !wet_rect(&p.park));
        let mut grounds = std::mem::take(&mut self.grounds);
        grounds.retain(|g| !wet_rect(&g.rect));
        // A block with water in it lays no pavements.
        let mut street_blocks = std::mem::take(&mut self.street_blocks);
        street_blocks.retain(|b| !wet_rect(&b.rect));
        Some(Some(Layout {
            buildings: std::mem::take(&mut self.kept),
            wholes: std::mem::take(&mut self.kept_wholes),
            paths: std::mem::take(&mut self.kept_paths),
            fields: std::mem::take(&mut self.kept_fields),
            landing: None,
            // A district's block boxes stay, wet or not: the dry houses of one that water
            // crosses stand in for it ([`water_crosses`]).
            masses: std::mem::take(&mut self.masses),
            playgrounds,
            grounds,
            hard_standing: std::mem::take(&mut self.hard_standing),
            street_blocks,
        }))
    }
}

/// A landing's path is this wide (m); its apron along the shore this wide and long (m), set this
/// far back from the water's edge (m).
pub const LANDING_PATH_M: f64 = 2.5;
pub const LANDING_APRON_M: [f64; 2] = [8.0, 30.0];
pub const LANDING_SETBACK_M: f64 = 6.0;
/// A landing path is probed for water this often (m).
const LANDING_PROBE_M: f64 = 10.0;

/// Gives a village or town at water its landing (M5 plan Task 20; owner, 2026-12-05: "stretch
/// the reach to 2 km and draw a path down to a landing"): the shore its boats moor at
/// ([`harbours::shore`], out to [`harbours::SHORE_REACH_M`] past its layout), a path from its
/// own paths' point nearest the shore (else its centre) down to it, and an apron along the shore
/// there, so the plants keep off both. A camp or hamlet, or a site with no shore that near, gets
/// none. The path ends just short of the water's edge, back from where a boat can lie towards
/// the centre, and keeps to dry ground; where the straight way from the
/// nearest path point crosses water, it runs from the centre, along the ray the shore was found
/// on, instead.
///
/// [`harbours::shore`]: crate::maritime::harbours::shore
/// [`harbours::SHORE_REACH_M`]: crate::maritime::harbours::SHORE_REACH_M
pub fn add_landing(inputs: &SiteInputs, site: &Site, layout: &mut Layout) {
    use super::berths_for;
    use crate::maritime::drawn::DrawnWater;
    use crate::maritime::harbours::{drawn_water_depth, shore};
    if berths_for(site.tier) == 0
        || matches!(site.origin, SiteOrigin::Skyline(_))
        || matches!(site.origin, SiteOrigin::Fabric(d) if !d.port)
    {
        return;
    }
    let grid = inputs.grid;
    let region = grid.spec.frame().basis();
    let local = RegionFrame {
        center: site.centre,
    }
    .basis();
    let Some((cx, cz)) = region.dir_to_local(site.centre) else {
        return;
    };
    let water = |p: DVec2| drawn_water_depth(grid, p);
    let centre = DVec2::new(cx, cz);
    let Some(found) = shore(&water, centre, layout_radius_m(layout)) else {
        return;
    };
    // Region-local to site-local and back.
    let to_local = |p: DVec2| {
        local
            .dir_to_local(region.local_to_dir(p.x, p.y))
            .map(|(x, z)| DVec2::new(x, z))
    };
    let to_region = |p: DVec2| {
        region
            .dir_to_local(local.local_to_dir(p.x, p.y))
            .map(|(x, z)| DVec2::new(x, z))
    };
    let (Some(at), Some(ahead)) = (
        to_local(found.at_m),
        to_local(found.at_m + found.out * 10.0),
    ) else {
        return;
    };
    let out = (ahead - at).normalize_or(found.out);
    let is_dry = |p: DVec2| to_region(p).is_some_and(|p| matches!(water(p).0, DrawnWater::Dry));
    // The water's edge: back from the mooring point towards the centre to the first dry ground.
    let back = (at.length() / LANDING_PROBE_M).ceil() as usize;
    let Some(edge) = (0..=back)
        .map(|k| at - out * (k as f64 * LANDING_PROBE_M))
        .find(|&p| is_dry(p))
    else {
        return;
    };
    let foot = edge - out * LANDING_SETBACK_M;
    let dry_to_foot = |from: DVec2| {
        let n = (from.distance(foot) / LANDING_PROBE_M).ceil().max(1.0) as usize;
        (0..=n).all(|k| is_dry(from.lerp(foot, k as f64 / n as f64)))
    };
    let nearest = layout
        .paths
        .iter()
        .flat_map(|p| p.points.iter())
        .map(|&[x, z]| DVec2::new(x, z))
        .min_by(|a, b| a.distance(foot).total_cmp(&b.distance(foot)));
    let start = nearest.filter(|&p| dry_to_foot(p)).unwrap_or(DVec2::ZERO);
    if start.distance(foot) > 1.0 {
        layout.paths.push(Path {
            points: vec![start.to_array(), foot.to_array()],
            width_m: LANDING_PATH_M,
        });
    }
    let along = out.perp() * (LANDING_APRON_M[1] / 2.0);
    layout.paths.push(Path {
        points: vec![(foot - along).to_array(), (foot + along).to_array()],
        width_m: LANDING_APRON_M[0],
    });
    layout.landing = Some(super::layout::Landing {
        at: at.to_array(),
        out: out.to_array(),
        standing: found.standing,
    });
}

/// The documented sites occupied at the age, in the region's inner field, that no eligible
/// ground within [`DOCUMENTED_SHIFT_M`] can take: reported by name, never dropped silently.
pub fn covered_documented(inputs: &SiteInputs) -> Vec<String> {
    let basis = inputs.grid.spec.frame().basis();
    let half = inputs.grid.inner.size_m / 2.0;
    let age = inputs.age();
    inputs
        .documented
        .iter()
        .filter(|s| s.occupied(age))
        .filter(|s| {
            basis
                .dir_to_local(geo_to_render(s.centre))
                .is_some_and(|(x, z)| x.abs() < half && z.abs() < half)
        })
        .filter(|s| place_documented(inputs, &basis, s).is_none())
        .map(|s| s.name_at(age).to_owned())
        .collect()
}

pub use super::model::seed_unit_at;
