//! Whales and dolphins that come up a tidal river from the sea after its fish, now and then, as
//! humpbacks and bottlenose dolphins do in the Hudson beside Manhattan.
use super::*;
use crate::region::tidal_rivers;

const RIVER_CELL: f64 = 420.;
/// The share of the river's deep reaches that have some...
const VISITED: f64 = 0.07;
/// ...and, of those, that have a whale. The rest have dolphins.
const WHALES: f64 = 0.35;
/// A whale swims where the river is at least this deep (m), a dolphin where it is this deep.
const WHALE_DEPTH: f64 = 11.;
const DOLPHIN_DEPTH: f64 = 8.;

/// The least water (m) under an animal's whole loop about `centre`, all of it at the sea's level.
fn depth_round(grid: &RegionGrid, centre: DVec2) -> f64 {
    let depth = |p: DVec2| {
        let w = blended_water(grid, p.x, p.y);
        let iced = blended_byte(grid, p.x, p.y, |f, i| f.surface()[i][2]) > 0.01;
        if w.level_m.abs() > 0.01 || iced {
            return 0.;
        }
        f64::from(w.thickness_m)
    };
    (0..8)
        .map(|k| centre + CLEARANCE * DVec2::from_angle(TAU * f64::from(k) / 8.))
        .map(depth)
        .fold(depth(centre), f64::min)
}

/// The animals of a tidal river whose centres `keep` takes in `tile`, away from the open `ocean`,
/// which has its own.
pub(super) fn scan(
    grid: &RegionGrid,
    tile: TileRect,
    ocean: &impl Fn(crate::geo::RenderDir) -> bool,
    keep: &impl Fn(DVec2) -> bool,
    found: &mut Vec<Encounter>,
) {
    let basis = grid.spec.frame().basis();
    for cell in lattice_cells_salted(&basis, tile, RIVER_CELL, SALT ^ 0x7d1e) {
        if seed_unit(cell.seed, 2) > VISITED * cell.area_m2(RIVER_CELL) / RIVER_CELL.powi(2) {
            continue;
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(cell.dir));
        if !tidal_rivers::holds(grid.spec.snapshot, lat, lon) || ocean(cell.dir) {
            continue;
        }
        let Some((x, z)) = basis.dir_to_local(cell.dir) else {
            continue;
        };
        let centre = DVec2::new(x, z);
        if !keep(centre) || x.abs().max(z.abs()) + CLEARANCE > grid.inner.size_m / 2. {
            continue;
        }
        let depth = depth_round(grid, centre);
        let animal = if depth >= WHALE_DEPTH && seed_unit(cell.seed, 3) < WHALES {
            Animal::Whale
        } else if depth >= DOLPHIN_DEPTH {
            Animal::Dolphin
        } else {
            continue;
        };
        found.push(Encounter {
            member: 0,
            animal,
            centre,
            seed: cell.seed,
            raised_m: 0.,
        });
    }
}
