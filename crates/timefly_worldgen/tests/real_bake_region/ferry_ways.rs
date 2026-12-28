//! New York's ferries on the drawn water of the real bake.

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

fn ferries_float(at: [f64; 2], year: i32, count: [usize; 3]) {
    let table = shipped_ferries();
    let mut dry = Vec::new();
    let mut called = Vec::new();
    let (mut routes, mut barges, mut slips) = (0, 0, 0);
    drawn(at, year, |grid| {
        let basis = grid.spec.frame().basis();
        let local = |at| {
            let (x, z) = basis.dir_to_local(geo_to_render(at))?;
            (x.abs().max(z.abs()) < REGION_SIZE_M / 2.0).then_some(DVec2::new(x, z))
        };
        let deep_m = |p: DVec2| blended_water(grid, p.x, p.y).thickness_m;
        for route in &table.routes {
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
            routes += 1;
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
                slips += 1;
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
                barges += 1;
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
    });
    let shown = dry.iter().step_by((dry.len() / 60).max(1));
    assert!(
        dry.is_empty(),
        "{}",
        shown.cloned().collect::<Vec<_>>().join("\n")
    );
    assert_eq!([routes, barges, slips], count, "{year}");
}

/// Writes the drawn water that `tools/bakers/bake_double_enders.py` fits its slips to into the
/// folder `TIMEFLY_WATER`: for each date the depth (dm) every [`CELL_M`] metres, row by row north from
/// the corner [`CORNER`].
pub fn write_new_yorks_water() {
    const CORNER: [f64; 2] = [40.60, -74.10];
    const CELL_M: f64 = 8.0;
    const M_PER_DEG: f64 = 111_195.0;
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
