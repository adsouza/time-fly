//! Boulder fields on rocky ground (M4 design §5.3, plan Task 10): which boulder lattice cells
//! hold a boulder, how big, and where it sits.
//!
//! - **Density.** `40 × roughness²` per hectare ([`boulder_per_ha`]), the roughness read
//!   bilinearly from the ecology field (byte 2: the biome's rock exposure and the texel's slope,
//!   Task 3), so scree slopes and outcrops get boulder fields and meadows few or none. Nothing on
//!   more ice than [`MAX_ICE`](crate::vegetation::params::MAX_ICE) (the boulders' ground rule).
//!   A rocky shore adds its own ([`shore_boulder_per_ha`]), so the sea's edge is strewn with them.
//! - **Sizes.** 70% small (0.3–0.8 m radius), 25% mid-size (0.8–1.6 m) and 5% large (1.6–2.5 m)
//!   ([`BOULDER_SMALL`], [`BOULDER_MID`], [`BOULDER_LARGE`]), the radius uniform in its class.
//!   Small and large boulders stand alone: a cell keeps one where its keep value is below 75% of
//!   its expected boulders.
//! - **Clusters.** Mid-size boulders come in clusters of 3–7 ([`BOULDER_CLUSTER_SIZE`]) around a
//!   seed cell: a cell is a seed with probability `0.25 × p / 5` (`p` its expected boulders, 5
//!   the mean cluster), and its cluster is itself and `k − 1` of its eight neighbours on the
//!   face lattice, ranked by hashes of its seed. A cell holds a mid-size boulder where any cell
//!   of its 3 × 3 block seeds a cluster that takes it ([`in_cluster`]). Everything comes from
//!   the lattice cells' seeds and the fields at their points, so a cluster across a tile's edge
//!   is the same from either tile. Neighbours across a cube face's edge are not looked at (a
//!   cluster there is cut short).
//! - **Water and rapids.** A boulder whose footprint (its centre and eight points round it at
//!   its radius) reaches drawn water is not placed, but for those off a rocky shore whose tops
//!   stand clear of the sea ([`clear_of_the_sea`]), nor one that would overlap a rapids rock
//!   (`RegionGrid::boulders`, whose look is unchanged): their centres must lie at least their
//!   radii apart ([`RapidsRock`]).
//! - **Seating, never floating.** A coarser terrain LOD drops relief octaves, so its ground can
//!   lie below LOD 0's (Task 5): a boulder seated on LOD 0 alone would float there. Each boulder
//!   is drawn only on the LODs whose worst drop is at most [`BOULDER_SEAT_SHARE`] of its radius
//!   ([`boulder_lod_ceiling`]: LOD 2 for every boulder, LOD 4 from 0.38 m, LOD 6 from 0.98 m), so
//!   only as far as the terrain's distance metric keeps the point on them ([`boulder_reach_m`]:
//!   66 m, 263 m and about 1 km less the radius; the shell fades it out there, and the class's
//!   400 m range ends it first), and is seated under all of them: its bottom lies
//!   [`BOULDER_FIELD_EMBED`] of its height below the lowest of those LODs' drawn ground over its
//!   footprint. So at every LOD that draws it, it is set into the ground, and at LOD 0 it sits at
//!   most a radius deeper than on LOD 0 alone.

use bevy_math::DVec3;

use super::{
    Decision, Plant, PlantField, STREAM_HEIGHT, STREAM_KEEP, STREAM_YAW, blended_byte, pick_texel,
};
use crate::cube::CubeFace;
use crate::geo::RenderDir;
use crate::hydrology::params::BOULDER_MAX_RADIUS_M;
use crate::region::biome::{BiomeClass, effective_biome, vegetation_era};
use crate::region::frame::EARTH_RADIUS_M;
use crate::region::grid::RegionGrid;
use crate::region::grid::{ECOLOGY_CONTINENT, ECOLOGY_ROUGHNESS};
use crate::region::noise::hash3;
use crate::spatial::shore_ground;
use crate::terrain::detail::{DETAIL_ROUGH_M, FINEST_QUAD_M, octave_weight};
use crate::terrain::{LodSettings, blended_height_m, blended_surface_m, drawn_ground_m};
use crate::vegetation::continent::Continent;
use crate::vegetation::kinds::{PlantKind, SizeClass};
use crate::vegetation::lattice::{
    LatticeCell, TileRect, cell_at, cells_per_face, lattice_salt, seed_unit,
};
use crate::vegetation::mix::{
    BOULDER_MOST_PER_HA, boulder_per_ha, ground_factor, shore_boulder_per_ha,
};
use crate::vegetation::params::{
    BOULDER_CELL_M, BOULDER_CLUSTER_SIZE, BOULDER_FIELD_EMBED, BOULDER_LARGE, BOULDER_MID,
    BOULDER_SAG_M, BOULDER_SEAT_SHARE, BOULDER_SMALL,
};

use super::DRAWN_WATER_M;

/// The seed streams of a boulder cell's own decisions, past placement's ([`seed_unit`])...
/// Which size class a lone boulder takes.
pub const STREAM_BOULDER_SIZE: u32 = 8;
/// ...whether the cell seeds a cluster...
pub const STREAM_CLUSTER: u32 = 9;
/// ...its cluster's size...
pub const STREAM_CLUSTER_SIZE: u32 = 10;
/// ...and its eight neighbours' ranks (streams `STREAM_CLUSTER_RANK + k`, `k` in `0..8`).
pub const STREAM_CLUSTER_RANK: u32 = 11;

/// The coarsest terrain LOD a field boulder is ever drawn on ([`boulder_lod_ceiling`]).
pub const BOULDER_MAX_LOD: u32 = 6;

/// The largest boulder radius (m).
pub const BOULDER_MAX_RADIUS: f32 = BOULDER_LARGE.0[1];

/// A boulder's size class.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BoulderSize {
    Small,
    /// In clusters.
    Mid,
    Large,
}

impl BoulderSize {
    /// Its radius range (m) and share of the boulders.
    pub fn class(self) -> ([f32; 2], f32) {
        match self {
            BoulderSize::Small => BOULDER_SMALL,
            BoulderSize::Mid => BOULDER_MID,
            BoulderSize::Large => BOULDER_LARGE,
        }
    }

    /// The class of a boulder of radius `radius_m`.
    pub fn of(radius_m: f32) -> BoulderSize {
        if radius_m < BOULDER_MID.0[0] {
            BoulderSize::Small
        } else if radius_m < BOULDER_LARGE.0[0] {
            BoulderSize::Mid
        } else {
            BoulderSize::Large
        }
    }
}

/// The mean cluster size.
fn mean_cluster() -> f64 {
    f64::from(BOULDER_CLUSTER_SIZE[0] + BOULDER_CLUSTER_SIZE[1]) / 2.0
}

/// How far (m) the ground LOD `lod` draws can lie below LOD 0's at worst: the relief octaves it
/// drops at full roughness ([`DETAIL_ROUGH_M`] times the weight each loses at its quad), plus
/// [`BOULDER_SAG_M`] for its larger triangles (none at LOD 0).
pub fn seat_tolerance_m(lod: u32) -> f32 {
    let quad = FINEST_QUAD_M * (1u32 << lod) as f32;
    let dropped: f32 = (0..DETAIL_ROUGH_M.len())
        .map(|k| DETAIL_ROUGH_M[k] * (octave_weight(k, FINEST_QUAD_M) - octave_weight(k, quad)))
        .sum();
    dropped + if lod > 0 { BOULDER_SAG_M } else { 0.0 }
}

/// The least radius (m) of a boulder drawn on LOD `lod`: the one whose [`BOULDER_SEAT_SHARE`]
/// is that LOD's [`seat_tolerance_m`]. The shell's shader compares radii against the same f32
/// values (`ScatterLook::reach_radius`), so it picks the same LOD.
pub fn boulder_lod_radius_m(lod: u32) -> f32 {
    seat_tolerance_m(lod) / BOULDER_SEAT_SHARE
}

/// The coarsest LOD a boulder of radius `radius_m` is drawn on: the coarsest (up to
/// [`BOULDER_MAX_LOD`]) whose [`boulder_lod_radius_m`] it reaches (the module docs). The
/// tolerances step only at LODs 1, 3 and 5, so it is 0, 2, 4 or 6.
pub fn boulder_lod_ceiling(radius_m: f32) -> u32 {
    (0..=BOULDER_MAX_LOD)
        .rev()
        .find(|&lod| radius_m >= boulder_lod_radius_m(lod))
        .unwrap_or(0)
}

/// How far from the camera (m, in the terrain's distance metric, `cdlod`'s `√(dx² + cy² + dz²)`)
/// a boulder of radius `radius_m` may draw: its ceiling LOD's morph start (nearer, no coarser LOD
/// draws the point, and the ceiling's own vertices are not yet morphing toward the next) less its
/// radius (its footprint's far edge). The horizontal distance is never more than the metric, so
/// this also bounds how far along the ground it shows.
pub fn boulder_reach_m(settings: &LodSettings, radius_m: f32) -> f32 {
    settings.morph_range_m(boulder_lod_ceiling(radius_m))[0] - radius_m
}

/// A rapids rock near a boulder tile: its region-local centre `(x, z)` and radius (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RapidsRock {
    pub x_m: f64,
    pub z_m: f64,
    pub radius_m: f64,
}

/// The rapids rocks (`RegionGrid::boulders`) that a boulder in `tile` could overlap: within the
/// largest boulder's and their own radius of it. Directions are compared first, so the region's
/// thousands of rocks cost a dot product each.
pub fn rapids_near(field: &PlantField, tile: TileRect) -> Vec<RapidsRock> {
    let rocks = &field.grid.boulders;
    if rocks.is_empty() {
        return Vec::new();
    }
    let [x0, z0] = tile.min_m;
    let s = tile.size_m;
    let margin = f64::from(BOULDER_MAX_RADIUS) + BOULDER_MAX_RADIUS_M;
    let centre = field.basis.local_to_dir(x0 + s / 2.0, z0 + s / 2.0).0;
    // Twice the reach in arc, so the gnomonic frame's stretch never drops a rock.
    let reach = 2.0 * (s * std::f64::consts::FRAC_1_SQRT_2 + margin) / EARTH_RADIUS_M;
    let min_dot = reach.cos();
    rocks
        .iter()
        .filter(|b| b.dir.dot(centre) >= min_dot)
        .filter_map(|b| {
            let (x, z) = field.basis.dir_to_local(RenderDir(b.dir))?;
            let r = f64::from(b.radius_m);
            let near = x > x0 - margin - r
                && x < x0 + s + margin + r
                && z > z0 - margin - r
                && z < z0 + s + margin + r;
            near.then_some(RapidsRock {
                x_m: x,
                z_m: z,
                radius_m: r,
            })
        })
        .collect()
}

/// A boulder's expected count at local `(x, z)` for a cell of `area_m2`: [`boulder_per_ha`] of
/// the roughness there and the shore's own, times the boulders' ground rule, over the cell's area. The rule reads
/// only the ice (boulders lie on any slope, at any height, in any biome), so the slope, height,
/// snowline, riparian and biome it is given are placeholders.
fn expected_at(field: &PlantField, x: f64, z: f64, area_m2: f64) -> f64 {
    let grid = field.grid;
    let roughness = blended_byte(grid, x, z, |f, i| f.ecology()[i][ECOLOGY_ROUGHNESS]);
    let ice = blended_byte(grid, x, z, |f, i| f.surface()[i][2]);
    let rule = ground_factor(
        SizeClass::Boulder,
        0.0,
        ice,
        0.0,
        0.0,
        0.0,
        BiomeClass::IceCap,
    );
    let shore = shore_ground(grid, x, z).rock;
    let shore = if shore > 0.0 {
        shore_boulder_per_ha(shore, blended_height_m(grid, x, z))
    } else {
        0.0
    };
    f64::from((boulder_per_ha(roughness) + shore) * rule) * area_m2 / 1e4
}

/// Whether the cluster seeded at the cell with seed `seed` takes the cell `offset` from it
/// (each of `-1..=1`): the seed always; a neighbour if it ranks among the first `k − 1` of the
/// eight by its hash.
fn takes(seed: u32, offset: [i64; 2]) -> bool {
    let index = |[di, dj]: [i64; 2]| ((dj + 1) * 3 + di + 1) as usize;
    let me = index(offset);
    if me == 4 {
        return true;
    }
    let [lo, hi] = BOULDER_CLUSTER_SIZE;
    let span = f64::from(hi - lo + 1);
    let k = lo + ((seed_unit(seed, STREAM_CLUSTER_SIZE) * span) as u32).min(hi - lo);
    // The eight neighbours' ranks: by hash, ties by index.
    let neighbour = |m: usize| if m < 4 { m } else { m - 1 };
    let h = |m: usize| seed_unit(seed, STREAM_CLUSTER_RANK + neighbour(m) as u32);
    let mine = h(me);
    let rank = (0..9)
        .filter(|&m| m != 4 && m != me)
        .filter(|&m| {
            let o = h(m);
            o < mine || (o == mine && m < me)
        })
        .count();
    (rank as u32) < k - 1
}

/// Whether `cell` holds a cluster's mid-size boulder (module docs): some cell of its 3 × 3 block
/// on its face seeds a cluster that takes it. The seed test is first made against the largest
/// probability any cell could have (a face centre's area at full roughness), so most blocks
/// cost nine hashes.
pub fn in_cluster(field: &PlantField, cell: &LatticeCell) -> bool {
    let n = cells_per_face(BOULDER_CELL_M);
    let salt = lattice_salt(BOULDER_CELL_M);
    let face = CubeFace::ALL[usize::from(cell.face)];
    let spacing = 2.0 * EARTH_RADIUS_M / n as f64;
    let share = f64::from(BOULDER_MID.1) / mean_cluster();
    let q_max = share * f64::from(BOULDER_MOST_PER_HA) * spacing * spacing / 1e4;
    for dj in -1..=1i64 {
        for di in -1..=1i64 {
            let ij = [cell.ij[0] + di, cell.ij[1] + dj];
            if !(0..n).contains(&ij[0]) || !(0..n).contains(&ij[1]) {
                continue;
            }
            let seed_cell = if (di, dj) == (0, 0) {
                *cell
            } else {
                // Its seed first: most cells are no seed, and need nothing more.
                let seed = hash3([face as i32, ij[0] as i32, ij[1] as i32], salt);
                if seed_unit(seed, STREAM_CLUSTER) >= q_max {
                    continue;
                }
                cell_at(face, ij, n, salt)
            };
            let u = seed_unit(seed_cell.seed, STREAM_CLUSTER);
            if u >= q_max || !takes(seed_cell.seed, [-di, -dj]) {
                continue;
            }
            let Some((x, z)) = field.basis.dir_to_local(seed_cell.dir) else {
                continue;
            };
            let p = expected_at(field, x, z, seed_cell.area_m2(BOULDER_CELL_M));
            if u < share * p {
                return true;
            }
        }
    }
    false
}

/// The footprint a boulder of radius `r` at `(x, z)` stands on: its centre and eight points
/// round it at its radius.
fn footprint(x: f64, z: f64, r: f64) -> [(f64, f64); 9] {
    std::array::from_fn(|k| {
        if k == 0 {
            (x, z)
        } else {
            let a = std::f64::consts::TAU * (k - 1) as f64 / 8.0;
            (x + r * a.cos(), z + r * a.sin())
        }
    })
}

/// Where a boulder of radius `radius_m` at local `(x, z)` has its centre (m): its bottom
/// [`BOULDER_FIELD_EMBED`] of its height below the lowest drawn ground, over its footprint, of
/// every LOD up to its [`boulder_lod_ceiling`] (module docs), plus its radius.
pub fn boulder_centre_m(
    grid: &RegionGrid,
    settings: &LodSettings,
    x: f64,
    z: f64,
    radius_m: f32,
) -> f32 {
    let ceiling = boulder_lod_ceiling(radius_m);
    let lowest = footprint(x, z, f64::from(radius_m))
        .iter()
        .flat_map(|&(px, pz)| (0..=ceiling).map(move |lod| (px, pz, lod)))
        .map(|(px, pz, lod)| drawn_ground_m(grid, settings, px, pz, lod))
        .fold(f32::INFINITY, f32::min);
    lowest - BOULDER_FIELD_EMBED * 2.0 * radius_m + radius_m
}

/// A boulder in the shallows off a rocky shore shows at least this much (m) above the sea.
const SHOWN_IN_SEA_M: f32 = 0.35;
/// The least share of rock on a shore that has boulders in its shallows.
const ROCKY_SHORE: f32 = 0.5;

/// Whether a boulder of radius `radius_m` at `(x, z)`, its centre at `centre_m`, stands in the
/// sea off a rocky shore with its top well out of the water.
fn clear_of_the_sea(grid: &RegionGrid, x: f64, z: f64, centre_m: f32, radius_m: f32) -> bool {
    let level = blended_surface_m(grid, x, z);
    level.abs() < 0.01
        && centre_m + radius_m >= level + SHOWN_IN_SEA_M
        && shore_ground(grid, x, z).rock >= ROCKY_SHORE
}

/// Decides one boulder cell (module docs), `rapids` the rapids rocks near it. `p` is the lone
/// boulders' keep probability (75% of the cell's expected boulders; its upper bound where the
/// keep value already exceeds that, unless `exact_p`).
pub(crate) fn decide_boulder(
    field: &PlantField,
    cell: &LatticeCell,
    rapids: &[RapidsRock],
    exact_p: bool,
) -> Decision {
    let grid = field.grid;
    let seed = cell.seed;
    let mut d = Decision::undecided(seed_unit(seed, STREAM_KEEP));
    let Some((x, z)) = field.basis.dir_to_local(cell.dir) else {
        return d;
    };
    let area = cell.area_m2(BOULDER_CELL_M);
    let alone = f64::from(BOULDER_SMALL.1 + BOULDER_LARGE.1);
    let member = in_cluster(field, cell);
    let bound = alone * f64::from(BOULDER_MOST_PER_HA) * area / 1e4;
    if !member && !exact_p && d.keep >= bound {
        d.p = bound;
        return d;
    }
    // The texel's categories: the colour's biome.
    let (f, i) = pick_texel(grid, x, z, seed);
    let era = vegetation_era(field.age);
    let Some(biome) = BiomeClass::from_u8(f.surface()[i][0]) else {
        return d;
    };
    let biome = effective_biome(era, biome);
    d.biome = biome;
    d.continent =
        Continent::of_ecology(f.ecology()[i][ECOLOGY_CONTINENT]).unwrap_or(Continent::Unknown);
    let expected = expected_at(field, x, z, area);
    d.p = alone * expected;
    let size = if member && expected > 0.0 {
        BoulderSize::Mid
    } else if d.keep < d.p {
        let small = f64::from(BOULDER_SMALL.1) / alone;
        if seed_unit(seed, STREAM_BOULDER_SIZE) < small {
            BoulderSize::Small
        } else {
            BoulderSize::Large
        }
    } else {
        return d;
    };
    d.kind = Some(PlantKind::Boulder);
    let ([lo, hi], _) = size.class();
    let radius = lo + (hi - lo) * seed_unit(seed, STREAM_HEIGHT) as f32;
    let r = f64::from(radius);
    let centre = boulder_centre_m(grid, &field.settings, x, z, radius);
    // Drawn water anywhere under it.
    if footprint(x, z, r).iter().any(|&(px, pz)| {
        blended_surface_m(grid, px, pz) > blended_height_m(grid, px, pz) + DRAWN_WATER_M
    }) && !clear_of_the_sea(grid, x, z, centre, radius)
    {
        d.in_water = true;
        return d;
    }
    // A rapids rock it would overlap.
    if rapids
        .iter()
        .any(|rock| (rock.x_m - x).hypot(rock.z_m - z) < r + rock.radius_m)
    {
        d.near_rapids = true;
        return d;
    }
    let yaw = (std::f64::consts::TAU * seed_unit(seed, STREAM_YAW)) as f32;
    d.plant = Some(Plant {
        kind: PlantKind::Boulder,
        local_m: DVec3::new(x, f64::from(centre), z),
        height_m: radius,
        yaw,
        seed,
        biome,
        era,
    });
    d
}

#[cfg(test)]
mod tests;
