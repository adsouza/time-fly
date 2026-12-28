//! Bangkok's water monitors (*Varanus salvator*): along the river and the city's canals, and above
//! all round the lakes of Lumphini Park, where [hundreds
//! live](https://www.thestar.com.my/lifestyle/living/2026/03/31/monitor-lizards-the-giants-of-bangkok039s-urban-jungle).
//! They rest on the bank, walk down into the water, swim out and come back.
use super::crocodilians::{Habitat, suitable};
use super::*;
use crate::landmarks::pools::{self, CROWN_M, SURFACE_M};
use crate::shore_walk::{Spot, drawn_spot, seek};
use crate::terrain::{blended_height_m, drawn_ground_m};

/// Greater Bangkok (degrees), and how long ago (years) the river's plain first had today's animals
/// in the game.
const LAT: std::ops::RangeInclusive<f64> = 13.45..=14.05;
const LON: std::ops::RangeInclusive<f64> = 100.25..=100.85;
const SINCE: f64 = 21_000.;

/// A park's lakes have one about every so many metres of shore, this far (m) from the water.
const SHORE_EACH_M: f64 = 34.;
const FROM_WATER_M: [f64; 2] = [0.9, 1.7];

pub(super) const BODY: Carriage = Carriage {
    gait: WATER_MONITOR,
    belly_m: 0.085,
    lifted_m: 0.05,
};

fn range(YearsBp(age): YearsBp, lat: f64, lon: f64) -> bool {
    age <= SINCE && LAT.contains(&lat) && LON.contains(&lon)
}

/// The water monitors whose centres `keep` takes in `tile`, the range gated at the tile's middle.
pub(super) fn scan(
    grid: &RegionGrid,
    tile: TileRect,
    ocean: &impl Fn(crate::geo::RenderDir) -> bool,
    keep: &impl Fn(DVec2) -> bool,
    out: &mut Vec<Encounter>,
) {
    let basis = grid.spec.frame().basis();
    let mid = DVec2::from(tile.min_m) + tile.size_m / 2.;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(mid.x, mid.y)));
    if !range(grid.spec.snapshot, lat, lon) {
        return;
    }
    let inner = |c: DVec2| c.x.abs().max(c.y.abs()) + 26. < grid.inner.size_m / 2.;
    out.extend(by_lakes(grid).filter(|e| keep(e.centre) && inner(e.centre)));
    const STEP: f64 = 120.;
    for cell in lattice_cells_salted(&basis, tile, STEP, SALT ^ 0x3a7a) {
        if seed_unit(cell.seed, 2) > cell.area_m2(STEP) / 60_000. {
            continue;
        }
        let Some(centre) = basis.dir_to_local(cell.dir).map(DVec2::from) else {
            continue;
        };
        if keep(centre) && inner(centre) && suitable(grid, centre, Habitat::Both, ocean) {
            out.push(Encounter {
                member: 0,
                animal: Animal::WaterMonitor,
                centre,
                seed: cell.seed,
                raised_m: 0.,
            });
        }
    }
}

/// Those round the lakes of the region's parks.
fn by_lakes(grid: &RegionGrid) -> impl Iterator<Item = Encounter> + '_ {
    let lakes = pools::for_region(&grid.spec);
    let lakes = lakes.into_iter().filter(pools::Pool::has_earth_banks);
    lakes.enumerate().flat_map(|(k, lake)| {
        let shore = lake.shore(SHORE_EACH_M);
        let homes = shore
            .into_iter()
            .enumerate()
            .filter_map(move |(i, (at, onto))| {
                let seed =
                    (i as u32 + 1).wrapping_mul(0x9e37_79b9) ^ (k as u32).wrapping_mul(0x85eb_ca6b);
                let [near, far] = FROM_WATER_M;
                let centre = at + onto * (near + (far - near) * seed_unit(seed, 0));
                // Not where another water is as near.
                lake.inside_m(centre, far + 0.1)
                    .is_some_and(|m| (-far..=-0.8 * near).contains(&m))
                    .then_some(Encounter {
                        member: 0,
                        animal: Animal::WaterMonitor,
                        centre,
                        seed,
                        raised_m: SURFACE_M + CROWN_M,
                    })
            });
        homes.collect::<Vec<_>>()
    })
}

/// The way between the bank and the water ([`Encounter::walk`]).
pub(super) fn walk(
    e: Encounter,
    grid: &RegionGrid,
    settings: &LodSettings,
    clear: impl Fn(DVec2) -> bool,
) -> Option<ShoreWalk> {
    if e.raised_m == 0. {
        return seek(e.centre, &WATER_MONITOR, |p| {
            clear(p).then(|| drawn_spot(grid, settings, p))
        });
    }
    let lake = pools::for_region(&grid.spec)
        .into_iter()
        .find(|lake| lake.inside_m(e.centre, FROM_WATER_M[1] + 0.1).is_some())?;
    let pad_m = f64::from(drawn_ground_m(grid, settings, e.centre.x, e.centre.y, 0));
    seek(e.centre, &WATER_MONITOR, |p| {
        let (ground_m, level_m) = lake.ground_and_water(p, pad_m);
        clear(p).then_some(Spot { ground_m, level_m })
    })
}

/// At rest on the bank it lives on.
pub(super) fn place(e: Encounter, grid: &RegionGrid, pose: &mut Pose) {
    let ground = blended_height_m(grid, e.centre.x, e.centre.y);
    pose.surface = f64::from(ground) + e.raised_m;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::grid::{Field, RegionSpec};

    /// The park's flat ground, 1.5 m over the sea.
    fn lumphini(age: f64) -> RegionGrid {
        let centre = geo_to_render(latlon_to_geo(13.7309, 100.5414));
        let field = Field::dry(4, 1_000., vec![1.5; 16], vec![[0; 4]; 16]);
        RegionGrid {
            spec: RegionSpec::new(centre, YearsBp(age), 0),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        }
    }

    #[test]
    fn they_live_in_bangkok_and_nowhere_else() {
        for (place, lat, lon, there) in [
            ("Lumphini", 13.7305, 100.5416, true),
            ("Thonburi", 13.73, 100.48, true),
            ("Chiang Mai", 18.8, 98.98, false),
            ("Phnom Penh", 11.56, 104.92, false),
            ("Madras", 13.7, 80.2, false),
        ] {
            assert_eq!(range(YearsBp(0.), lat, lon), there, "{place}");
            assert!(!range(YearsBp(21_001.), lat, lon), "{place}");
        }
        assert!(range(YearsBp(21_000.), 13.73, 100.54));
    }

    #[test]
    fn lumphinis_lakes_have_scores_of_them_that_go_for_a_swim() {
        let grid = lumphini(0.);
        let homes: Vec<_> = by_lakes(&grid).collect();
        assert!((120..260).contains(&homes.len()), "{}", homes.len());
        assert_eq!(by_lakes(&lumphini(200.)).count(), 0);
        let settings = LodSettings::region();
        let mut swims = 0;
        for e in homes.iter().step_by(7) {
            let resting = e.placed_pose(&grid, 3.);
            assert!((resting.surface - 1.95).abs() < 1e-6, "{resting:?}");
            let Some(walk) = e.walk(&grid, &settings, |_| true) else {
                continue;
            };
            let poses = (0..240).map(|t| e.walking_pose(&walk, f64::from(t) * 0.5));
            let poses: Vec<_> = poses.collect();
            let afloat = |p: &Pose| p.walk.unwrap().afloat;
            swims += usize::from(poses.iter().any(|p| afloat(p) == 1.));
            for p in &poses {
                // Its back is out of the water as it swims; ashore it is on the bank or the lawn.
                let middle = p.surface + p.height;
                if afloat(p) == 1. {
                    assert!((middle - 1.80).abs() < 0.02, "{p:?}");
                } else {
                    assert!((1.2..2.1).contains(&middle), "{p:?}");
                }
            }
        }
        assert!(
            swims * 7 > homes.len() * 3 / 4,
            "{swims} of {}",
            homes.len()
        );
    }

    #[test]
    fn a_tile_has_its_own_and_no_others() {
        let grid = lumphini(0.);
        let all: Vec<_> = by_lakes(&grid).collect();
        let half = |x: f64| {
            let mut out = Vec::new();
            let tile = TileRect {
                min_m: [x, -450.],
                size_m: 900.,
            };
            let keep = |c: DVec2| (x..x + 450.).contains(&c.x);
            scan(&grid, tile, &|_| false, &keep, &mut out);
            out
        };
        assert_eq!(half(-450.).len() + half(0.).len(), all.len());
    }
}
