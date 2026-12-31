//! The monitor lizards that live by water and swim. The Asian water monitor (*Varanus salvator*)
//! keeps to the rivers, lakes and coasts of tropical Asia ([range and
//! heights](https://en.wikipedia.org/wiki/Asian_water_monitor)), and is commonest in Bangkok: along
//! the river and the city's canals, and above all round the lakes of Lumphini Park, where [hundreds
//! live](https://www.thestar.com.my/lifestyle/living/2026/03/31/monitor-lizards-the-giants-of-bangkok039s-urban-jungle).
//! The Nile monitor (*Varanus niloticus*) keeps to the rivers and lakes of Africa south of the
//! Sahara and to the Nile through Egypt ([range and
//! heights](https://animaldiversity.org/accounts/Varanus_niloticus/)).
//! They rest on the bank, walk down into the water, swim out and come back.
use super::crocodilians::{Habitat, suitable};
use super::*;
use crate::landmarks::pools::{self, CROWN_M, SURFACE_M};
use crate::shore_walk::{Spot, drawn_spot, seek};
use crate::terrain::{blended_height_m, drawn_ground_m};

/// How long ago (years) the game first has today's monitors.
const SINCE: YearsBp = YearsBp(21_000.);

/// South, north, west and east (degrees).
type Extent = [f64; 4];

const BANGKOK: Extent = [13.45, 14.05, 100.25, 100.85];

/// Where water monitors live. The Philippines' have counted as species of their own since 2007
/// ([Wikipedia](https://en.wikipedia.org/wiki/Yellow-headed_water_monitor)); they look much alike.
const ASIA: &[Extent] = &[
    // Sri Lanka.
    [5.9, 9.9, 79.6, 81.9],
    // Odisha, Bengal, Assam and Bangladesh.
    [19.5, 27., 85., 93.],
    // The Andamans and the Nicobars.
    [6.7, 13.7, 92.2, 94.],
    // Myanmar to Vietnam, and south China's Guangxi and Hainan.
    [8., 23., 92., 109.5],
    [18., 22.5, 105., 111.7],
    // The Malay Peninsula and Sumatra, Borneo, and Java to Wetar.
    [-6., 8., 95., 106.2],
    [-4.2, 7.2, 108.5, 119.3],
    [-9., -5.8, 105., 127.],
    // Sulawesi and the Philippines.
    [-6., 2., 118.7, 125.3],
    [5., 19., 117., 126.6],
];

/// Where Nile monitors live: not in the Sahara, the Horn or the Kalahari.
const AFRICA: &[Extent] = &[
    // Senegal to Lake Chad, the Congo's basin, and the lakes and rivers of the east.
    [4., 15., -17.5, 15.],
    [-12., 13., 8., 30.],
    [-27., 12., 28., 41.],
    // The Nile through Sudan and Egypt.
    [12., 31.5, 29.5, 34.5],
    // The Kunene and the Okavango, the Zambezi and the Limpopo, and the Cape's east.
    [-19., -12., 12., 41.],
    [-24., -12., 22., 41.],
    [-35., -24., 24., 41.],
    // The Orange.
    [-29.2, -28., 16.5, 24.],
];

/// How much ground (m²) there is to each: about Bangkok, and anywhere else.
const CITY_M2: f64 = 60_000.;
const WILD_M2: f64 = 120_000.;

/// A park's lakes have one about every so many metres of shore, this far (m) from the water.
const SHORE_EACH_M: f64 = 34.;
const FROM_WATER_M: [f64; 2] = [0.9, 1.7];

pub(super) const BODY: Carriage = Carriage {
    gait: WATER_MONITOR,
    belly_m: 0.085,
    lifted_m: 0.05,
};

/// The monitor that lives at a place, and how much ground (m²) there is to each.
fn at_home(age: YearsBp, lat: f64, lon: f64) -> Option<(Animal, f64)> {
    let within = |[south, north, west, east]: &Extent| {
        (*south..=*north).contains(&lat) && (*west..=*east).contains(&lon)
    };
    if age > SINCE {
        None
    } else if within(&BANGKOK) {
        Some((Animal::WaterMonitor, CITY_M2))
    } else if ASIA.iter().any(within) {
        Some((Animal::WaterMonitor, WILD_M2))
    } else if AFRICA.iter().any(within) {
        Some((Animal::NileMonitor, WILD_M2))
    } else {
        None
    }
}

/// The waters each keeps to, and how high over the sea (m) it lives.
fn haunts(animal: Animal) -> (Habitat, f32) {
    if animal == Animal::NileMonitor {
        (Habitat::Inland, 1_600.)
    } else {
        (Habitat::Both, 1_800.)
    }
}

/// The monitors whose centres `keep` takes in `tile`, the ranges gated at the tile's middle.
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
    let Some((animal, each_m2)) = at_home(grid.spec.snapshot, lat, lon) else {
        return;
    };
    let inner = |c: DVec2| c.x.abs().max(c.y.abs()) + 26. < grid.inner.size_m / 2.;
    out.extend(by_lakes(grid).filter(|e| keep(e.centre) && inner(e.centre)));
    const STEP: f64 = 120.;
    for cell in lattice_cells_salted(&basis, tile, STEP, SALT ^ 0x3a7a) {
        if seed_unit(cell.seed, 2) > cell.area_m2(STEP) / each_m2 {
            continue;
        }
        let Some(centre) = basis.dir_to_local(cell.dir).map(DVec2::from) else {
            continue;
        };
        if keep(centre) && inner(centre) && suitable(grid, centre, haunts(animal), ocean) {
            out.push(Encounter {
                member: 0,
                animal,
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
    fn each_kind_lives_by_its_own_waters() {
        use Animal::{NileMonitor, WaterMonitor};
        let at = |lat, lon| at_home(YearsBp(0.), lat, lon).map(|(animal, _)| animal);
        for (place, lat, lon, there) in [
            ("Lumphini", 13.7305, 100.5416, Some(WaterMonitor)),
            ("Chiang Mai", 18.8, 98.98, Some(WaterMonitor)),
            ("Tonlé Sap", 12.8, 104., Some(WaterMonitor)),
            ("Sundarbans", 21.9, 89., Some(WaterMonitor)),
            ("Kandy", 7.3, 80.6, Some(WaterMonitor)),
            ("Hainan", 19.2, 109.7, Some(WaterMonitor)),
            ("Tioman", 2.8, 104.2, Some(WaterMonitor)),
            ("Kinabatangan", 5.5, 118.3, Some(WaterMonitor)),
            ("Flores", -8.6, 121., Some(WaterMonitor)),
            ("Manila", 14.6, 121., Some(WaterMonitor)),
            ("Madras", 13.1, 80.3, None),
            ("Bombay", 19., 72.9, None),
            ("New Guinea", -5., 141., None),
            ("Darwin", -12.5, 130.8, None),
            ("Taiwan", 23.5, 121., None),
            ("Aswan", 24., 32.9, Some(NileMonitor)),
            ("Cairo", 30., 31.2, Some(NileMonitor)),
            ("Banjul", 13.4, -16.5, Some(NileMonitor)),
            ("Kisangani", 0.5, 25.2, Some(NileMonitor)),
            ("Lake Victoria", -1., 33., Some(NileMonitor)),
            ("Okavango", -18.9, 22.5, Some(NileMonitor)),
            ("Chobe", -17.8, 25., Some(NileMonitor)),
            ("Kruger", -24.5, 31.5, Some(NileMonitor)),
            ("Orange River", -28.6, 20., Some(NileMonitor)),
            ("Timbuktu", 16.8, -3., None),
            ("Tibesti", 21., 17.5, None),
            ("Kalahari", -25.5, 20.5, None),
            ("Cape Town", -33.9, 18.4, None),
            ("Mogadishu", 2., 45.3, None),
            ("Madagascar", -18., 47., None),
        ] {
            assert_eq!(at(lat, lon), there, "{place}");
            assert_eq!(at_home(YearsBp(21_001.), lat, lon), None, "{place}");
        }
        assert!(at_home(YearsBp(21_000.), 13.73, 100.54).is_some());
        // Bangkok has the most.
        let each = |lat, lon| at_home(YearsBp(0.), lat, lon).unwrap().1;
        assert!(each(13.73, 100.54) < each(18.8, 98.98));
    }

    /// A river 60 m wide through flat banks at `height` over the sea.
    fn river(lat: f64, lon: f64, height: f32) -> Vec<Encounter> {
        let n = 257usize;
        let across = |i: usize| (i % n) as f32 * 1_024. / 256. - 512.;
        let bank = |i| {
            if across(i).abs() < 30. {
                height - 1.2
            } else {
                height
            }
        };
        let mut field = Field::dry(
            n as u32,
            1_024.,
            (0..n * n).map(bank).collect(),
            vec![[0; 4]; n * n],
        );
        for i in 0..n * n {
            if across(i).abs() < 30. {
                field.water_level_m_mut()[i] = height - 0.4;
            }
        }
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let grid = RegionGrid {
            spec: RegionSpec::new(centre, YearsBp(0.), 0),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        };
        let tile = TileRect {
            min_m: [-512.; 2],
            size_m: 1_024.,
        };
        let mut out = Vec::new();
        scan(&grid, tile, &|_| false, &|_| true, &mut out);
        out
    }

    #[test]
    fn nile_monitors_live_high_up_and_the_rest_by_the_same_rules() {
        let found = river(-1., 33., 1_140.);
        assert!(!found.is_empty());
        assert!(found.iter().all(|e| e.animal == Animal::NileMonitor));
        assert!(river(-1., 33., 1_900.).is_empty());
        assert!(
            river(13., 105., 20.)
                .iter()
                .all(|e| e.animal == Animal::WaterMonitor)
        );
        assert!(river(-25.5, 20.5, 20.).is_empty());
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
