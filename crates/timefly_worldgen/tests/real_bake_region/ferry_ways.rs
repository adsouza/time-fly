//! New York's ferries on the drawn water of the real bake.

use super::*;
use bevy_math::DVec2;
use timefly_core::landmarks::canals;
use timefly_core::maritime::ferries::{aligned, round, shipped_ferries};
use timefly_core::maritime::{Water, shipped_vessels};
use timefly_core::region::REGION_SIZE_M;
use timefly_core::terrain::blended_water;
use timefly_worldgen::generate::{RegionPrep, finalize_grid};

/// Water deeper than this (m) is drawn all along a ferry's way.
const AFLOAT_M: f32 = 0.0;
/// Ground stands no higher (m) out of the water under a landing's barge: well below its deck.
const UNDER_DECK_M: f32 = 0.8;

/// Every route stays on drawn water, hull and all, and every landing stands in it.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn new_yorks_ferries_sail_on_drawn_water() {
    // Lower Manhattan, and Gantry Plaza State Park.
    for (lat, lon) in [(40.7080, -74.0100), (40.7447, -73.9585)] {
        ferries_float(lat, lon);
    }
}

fn ferries_float(lat: f64, lon: f64) {
    let table = shipped_ferries();
    let mut dry = Vec::new();
    let (mut routes, mut landings) = (0, 0);
    with_real_region(lat, lon, 0.0, |hydro, field, spec| {
        let mut grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        finalize_grid(&mut grid, Some(canals::shipped_courses()));
        let basis = grid.spec.frame().basis();
        let local = |at| {
            let (x, z) = basis.dir_to_local(geo_to_render(at))?;
            (x.abs().max(z.abs()) < REGION_SIZE_M / 2.0).then_some(DVec2::new(x, z))
        };
        let deep_m = |p: DVec2| blended_water(&grid, p.x, p.y).thickness_m;
        for route in &table.routes {
            let sails = |v: &&timefly_core::maritime::Vessel| matches!(&v.water, Water::Ferries { network } if *network == route.network);
            let vessel = shipped_vessels().iter().find(sails).unwrap();
            let (hull, speed) = (&vessel.hull, vessel.speed_mps);
            let mut unpaced = ();
            let way = round(table, route, hull, speed, local, &mut unpaced);
            let Some(way) = futures_lite::future::block_on(way) else {
                println!("{}: not in this region", route.id);
                continue;
            };
            routes += 1;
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
            for barge in &landing.barges {
                let Some((at, along)) = aligned(&local, barge.at, barge.heading_deg) else {
                    continue;
                };
                landings += 1;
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
    assert!(
        routes == 14 && landings == 35,
        "{routes} routes, {landings} barges"
    );
}
