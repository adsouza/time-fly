//! Ferries on the drawn water of the real bake.

use super::*;
use bevy_math::DVec2;
use timefly_core::landmarks::canals;
use timefly_core::maritime::ferries::{aligned, round, shipped_ferries};
use timefly_core::maritime::shipped_vessels;
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_water;
use timefly_worldgen::generate::{RegionPrep, finalize_grid};

/// Water deeper than this (m) is drawn all along a ferry's way.
const AFLOAT_M: f32 = 0.0;
/// Ground stands no higher (m) out of the water under a landing's barge: well below its deck.
const UNDER_DECK_M: f32 = 0.8;
/// A slip's bridge ends in water no deeper than this (m), at the drawn shore.
const BRIDGE_END_M: f32 = 3.0;
/// This one ends at the row of mapped piers and blocks that stand off the drawn shore in 1820.
const ENDS_AT_A_PIER: &str = "cortlandt-1820";

const LOWER_MANHATTAN: [f64; 2] = [40.7080, -74.0100];
const GANTRY_PARK: [f64; 2] = [40.7447, -73.9585];

/// Every route of today stays on drawn water, hull and all, and every landing stands in it.
pub fn new_yorks_ferries_float() {
    for at in [LOWER_MANHATTAN, GANTRY_PARK] {
        ferries_float(at, 2026, [15, 35, 2]);
    }
}

/// So does every route of the older dates.
pub fn new_yorks_older_ferries_float() {
    std::thread::scope(|scope| {
        for (year, routes, slips) in [
            (1820, 2, 4),
            (1857, 17, 36),
            (1900, 29, 58),
            (1950, 8, 16),
            (1974, 1, 2),
            (1991, 1, 2),
        ] {
            scope.spawn(move || ferries_float(LOWER_MANHATTAN, year, [routes, 0, slips]));
        }
    });
}

/// Runs `f` on the region round `at` as `year` draws it.
fn drawn([lat, lon]: [f64; 2], year: i32, f: impl FnOnce(&RegionGrid)) {
    let age_myr = YearsBp::of_year(year).0 / 1e6;
    with_real_region(lat, lon, age_myr, |hydro, field, spec| {
        let mut grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        finalize_grid(&mut grid, Some(canals::shipped_courses()));
        f(&grid);
    });
}

/// What sails and lies on the drawn water of a region, and where it touches the ground.
#[derive(Default)]
struct Afloat {
    dry: Vec<String>,
    routes: usize,
    barges: usize,
    slips: usize,
}

fn ferries_float(at: [f64; 2], year: i32, count: [usize; 3]) {
    let mut found = Afloat::default();
    // Philadelphia's lie in the same region.
    let ours = |route: &str| !route.starts_with("philadelphia-");
    drawn(at, year, |grid| found.add(grid, ours));
    found.check();
    assert_eq!([found.routes, found.barges, found.slips], count, "{year}");
}

/// The Natchez lies in the river at the Toulouse Street wharf, and sails in it to Chalmette and back.
pub fn the_natchez_floats() {
    const FRENCH_QUARTER: [f64; 2] = [29.9552, -90.0622];
    for year in [1991, 2026] {
        ferries_float(FRENCH_QUARTER, year, [1, 0, 0]);
    }
}

/// The harbours whose ferries are checked where none are named, by the year they are checked at.
const CHECKED: [(&str, i32); 5] = [
    ("baltimore", 2026),
    ("san-francisco-bay", 2026),
    ("gulf-of-finland", 2026),
    ("rio-de-la-plata", 2026),
    ("toronto", 1900),
];

/// The ferries of the world's other harbours float too: of five of them, or with
/// `TIMEFLY_HARBOURS` of those that it names (`all` for every one), at each of their stops.
pub fn the_worlds_ferries_float() {
    let mut harbours = harbours();
    if std::env::var("TIMEFLY_HARBOURS").is_err() {
        harbours.retain_mut(|h| {
            h.stops.retain(|s| CHECKED.contains(&(h.id.as_str(), *s)));
            !h.stops.is_empty()
        });
        assert_eq!(harbours.len(), CHECKED.len());
    }
    let all = std::sync::Mutex::new(Afloat::default());
    each_stop(&harbours, |year, here| {
        drawn_at(&here, year, |k, grid| {
            let mut found = Afloat::default();
            let id = format!("{}-", here[k].id);
            found.add(grid, |route| route.starts_with(&id));
            assert!(found.routes > 0, "{id}{year}");
            all.lock().unwrap().dry.extend(found.dry);
        });
    });
    all.into_inner().unwrap().check();
}

impl Afloat {
    fn check(&self) {
        let shown = self.dry.iter().step_by((self.dry.len() / 60).max(1));
        let shown: Vec<_> = shown.cloned().collect();
        assert!(shown.is_empty(), "{}", shown.join("\n"));
    }

    /// Adds the routes of a region whose ids are `wanted`, and their landings.
    fn add(&mut self, grid: &RegionGrid, wanted: impl Fn(&str) -> bool) {
        let Self {
            dry,
            routes,
            barges,
            slips,
        } = self;
        let table = shipped_ferries();
        let mut called = Vec::new();
        let basis = grid.spec.frame().basis();
        let local = |at| {
            let (x, z) = basis.dir_to_local(geo_to_render(at))?;
            (x.abs().max(z.abs()) < REGION_SIZE_M / 2.0).then_some(DVec2::new(x, z))
        };
        let deep_m = |p: DVec2| blended_water(grid, p.x, p.y).thickness_m;
        for route in table.routes.iter().filter(|r| wanted(&r.id)) {
            let Some(vessel) = route.vessel(grid.spec.snapshot) else {
                continue;
            };
            let vessel = &shipped_vessels()[vessel];
            let (hull, speed) = (&vessel.hull, vessel.speed_mps);
            let mut unpaced = ();
            let way = round(table, route, hull, speed, local, &mut unpaced);
            let Some(way) = futures_lite::future::block_on(way) else {
                println!("{}: not in this region", route.id);
                continue;
            };
            *routes += 1;
            called.extend(route.calls.iter().map(|c| c.landing.as_str()));
            let mut least = (f32::INFINITY, DVec2::ZERO, 0.0);
            for s in 0..way.lap_s as usize {
                let (at, _) = way.travel(0, route.headway_s(), s as f64);
                let pose = way.pose(at, hull.length_m);
                let (ahead, side) = (pose.heading, pose.heading.perp());
                for (a, b) in [
                    (0.5, 0.0),
                    (0.0, 0.5),
                    (0.0, -0.5),
                    (-0.5, 0.5),
                    (-0.5, -0.5),
                ] {
                    let p = pose.at_m + ahead * a * hull.length_m + side * b * hull.beam_m;
                    if deep_m(p) < least.0 {
                        least = (deep_m(p), p, s as f64);
                    }
                    if deep_m(p) <= AFLOAT_M {
                        dry.push(format!("{} at {p:.0}, {s} s: {:.2} m", route.id, deep_m(p)));
                    }
                }
            }
            println!(
                "{}: at least {:.2} m at {:.0}, {} s",
                route.id, least.0, least.1, least.2
            );
        }
        for landing in &table.landings {
            if !called.contains(&landing.id.as_str()) {
                continue;
            }
            for berth in &landing.berths {
                // Its bridge reaches the shore.
                let (Some(slip), Some((bow, heading))) =
                    (berth.slip, aligned(&local, berth.bow, berth.heading_deg))
                else {
                    continue;
                };
                *slips += 1;
                let end = bow + heading * slip.bridge_m;
                if deep_m(end) > BRIDGE_END_M && landing.id != ENDS_AT_A_PIER {
                    let id = (&landing.id, &berth.id);
                    dry.push(format!("{id:?}: the bridge ends in {} m", deep_m(end)));
                }
            }
            for barge in &landing.barges {
                let Some((at, along)) = aligned(&local, barge.at, barge.heading_deg) else {
                    continue;
                };
                *barges += 1;
                let [l, w] = barge.size_m.map(|m| m / 2.0);
                let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                    .map(|(a, b)| deep_m(at + along * a * l + along.perp() * b * w));
                let ends: Vec<_> = landing
                    .gangways
                    .iter()
                    .filter_map(|g| Some(deep_m(local(g.to)?)))
                    .collect();
                println!(
                    "{}: {corners:.1?} m; its gangways' shore ends {ends:.1?}",
                    landing.id
                );
                if corners.iter().any(|d| *d < -UNDER_DECK_M) {
                    dry.push(format!("{}'s barge: {corners:.1?}", landing.id));
                }
            }
        }
    }
}

/// A harbour of `data/ports/ferry_harbours.json`: the box its lines sail in (south, west, north,
/// east), the spacing (m) of its water's grid and the stops that it has ferries at.
struct Harbour {
    id: String,
    box_deg: [f64; 4],
    cell_m: f64,
    stops: Vec<i32>,
}

impl Harbour {
    fn middle(&self) -> [f64; 2] {
        let [south, west, north, east] = self.box_deg;
        [(south + north) / 2.0, (west + east) / 2.0]
    }
}

/// The harbours, or those that `TIMEFLY_HARBOURS` names.
fn harbours() -> Vec<Harbour> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/ports/ferry_harbours.json"
    ));
    let table: serde_json::Value = serde_json::from_str(&text.unwrap()).unwrap();
    let only = std::env::var("TIMEFLY_HARBOURS").unwrap_or_default();
    let all = table["harbours"].as_array().unwrap().iter().map(|h| {
        let lines = h["lines"].as_array().unwrap();
        let stops = lines.iter().flat_map(|l| l["stops"].as_array().unwrap());
        let stops: std::collections::BTreeSet<i32> =
            stops.map(|s| s.as_i64().unwrap() as i32).collect();
        Harbour {
            id: h["id"].as_str().unwrap().to_string(),
            box_deg: serde_json::from_value(h["box"].clone()).unwrap(),
            cell_m: h["cell_m"].as_f64().unwrap(),
            stops: stops.into_iter().collect(),
        }
    });
    all.filter(|h| ["", "all"].contains(&&*only) || only.split(',').any(|id| id == h.id))
        .collect()
}

/// The harbours of `all` with ferries at each stop, a few stops at once.
fn each_stop(all: &[Harbour], f: impl Fn(i32, Vec<&Harbour>) + Sync) {
    let stops: std::collections::BTreeSet<i32> =
        all.iter().flat_map(|h| h.stops.iter().copied()).collect();
    let left = std::sync::Mutex::new(stops.into_iter());
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                loop {
                    let Some(stop) = left.lock().unwrap().next_back() else {
                        return;
                    };
                    f(
                        stop,
                        all.iter().filter(|h| h.stops.contains(&stop)).collect(),
                    );
                }
            });
        }
    });
}

/// Runs `f` with each harbour's index on its region as `year` draws it.
fn drawn_at(harbours: &[&Harbour], year: i32, mut f: impl FnMut(usize, &RegionGrid)) {
    let centres: Vec<[f64; 2]> = harbours.iter().map(|h| h.middle()).collect();
    let age_myr = YearsBp::of_year(year).0 / 1e6;
    with_real_regions(&centres, age_myr, |k, hydro, field, spec| {
        let mut grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        finalize_grid(&mut grid, Some(canals::shipped_courses()));
        f(k, &grid);
    });
}

const M_PER_DEG: f64 = 111_195.0;

/// Writes into the folder `TIMEFLY_WATER` the drawn water that
/// `tools/bakers/bake_world_ferries.py` fits its landings to: for each harbour and stop the depth
/// (dm) at each cell of its grid, row by row north from its box's south-west corner.
pub fn write_the_harbours_water() {
    let folder = std::env::var("TIMEFLY_WATER").expect("a folder to write to");
    let folder = std::path::Path::new(&folder);
    each_stop(&harbours(), |year, here| {
        drawn_at(&here, year, |k, grid| {
            let Harbour {
                id,
                box_deg: [south, west, north, east],
                cell_m,
                ..
            } = here[k];
            let basis = grid.spec.frame().basis();
            let per_lon = M_PER_DEG * ((south + north) / 2.0).to_radians().cos();
            let rows = ((north - south) * M_PER_DEG / cell_m) as usize;
            let cols = ((east - west) * per_lon / cell_m) as usize;
            let depth_dm = |k: usize| {
                let (row, col) = ((k / cols) as f64, (k % cols) as f64);
                let at = latlon_to_geo(
                    south + row * cell_m / M_PER_DEG,
                    west + col * cell_m / per_lon,
                );
                let (x, z) = basis.dir_to_local(geo_to_render(at)).unwrap();
                let deep_m = blended_water(grid, x, z).thickness_m;
                (deep_m * 10.0).clamp(-100.0, 100.0) as i8 as u8
            };
            let all: Vec<u8> = (0..rows * cols).map(depth_dm).collect();
            std::fs::write(folder.join(format!("{id}-{year}.bin")), all).unwrap();
            println!("{id} {year}: {rows} by {cols}");
        });
    });
}

/// Writes the drawn water that `tools/bakers/bake_double_enders.py` fits its slips to into the
/// folder `TIMEFLY_WATER`: for each date the depth (dm) every [`CELL_M`] metres, row by row north from
/// the corner [`CORNER`].
pub fn write_new_yorks_water() {
    const CORNER: [f64; 2] = [40.60, -74.10];
    const CELL_M: f64 = 8.0;
    let folder = std::env::var("TIMEFLY_WATER").expect("a folder to write to");
    let folder = std::path::Path::new(&folder);
    std::thread::scope(|scope| {
        for year in [1820, 1857, 1900, 1950, 1991, 2026] {
            scope.spawn(move || {
                drawn(LOWER_MANHATTAN, year, |grid| {
                    let basis = grid.spec.frame().basis();
                    let per_lon = M_PER_DEG * 40.7f64.to_radians().cos();
                    let depth_dm = |k: usize| {
                        let (row, col) = ((k / 1900) as f64, (k % 1900) as f64);
                        let at = latlon_to_geo(
                            CORNER[0] + row * CELL_M / M_PER_DEG,
                            CORNER[1] + col * CELL_M / per_lon,
                        );
                        let (x, z) = basis.dir_to_local(geo_to_render(at)).unwrap();
                        let deep_m = blended_water(grid, x, z).thickness_m;
                        (deep_m * 10.0).clamp(-100.0, 100.0) as i8 as u8
                    };
                    let all: Vec<u8> = (0..3200 * 1900).map(depth_dm).collect();
                    std::fs::write(folder.join(format!("{year}.bin")), all).unwrap();
                });
            });
        }
    });
}
