//! Gorges cut at dams (landmark plan, Hoover Dam, 2026-12-11): the canyons the terrain's texels
//! are too coarse to hold, cut into the drawn ground along a surveyed line, with the water that
//! stands or runs in them at each date.
//!
//! **Why.** The region's land comes from a 1′ grid (about 1.85 km) carried on 293 m texels, so a
//! canyon a few hundred metres wide is smoothed away: past the Hoover Dam the game drew the
//! Colorado's Black Canyon as rolling ground 135 to 165 m above its real floor, with no river,
//! and Lake Mead and Lake Mohave stopped short of the dam (2026-12-11 probe).
//!
//! **The rule.** `data/hydrology/gorges.json` holds, per gorge, a surveyed line (`[lat, lon,
//! floor_m, floor_half_m]` per point, upstream first) and its waters, each a run of the line's
//! points (`first` to `last`) dated `from` (inclusive) `until` (exclusive) calendar years: a
//! lake's `level_m`, or a river `depth_m` over the floor. Each piece of the line between two
//! points is one gorge record ([`GroundFeature::gorge`]: the floor linear between the points' floors,
//! [`floor_half_m`](Point) either side, walls at
//! [`GORGE_WALL_SLOPE`](crate::region::ground_feature::GORGE_WALL_SLOPE)) and one water record
//! ([`GroundFeature::gorge_water`]) whose band reaches the walls' top, so the gorge's water, not the
//! fields' (drawn over the land before the cut), stands in it. Close to where a river leaves the
//! gorge the band is the channel alone, and the region's river goes on from it. A gorge is cut from its `from`
//! year on (its canyon's age, long before any stop the game draws it at).
//!
//! A water that keeps to its mapped banks along a surveyed river reach is the river itself, and
//! the region draws none of its own there (`timefly_worldgen::generate::rivers`' mapped channels).
//!
//! The survey is a separate database (OpenStreetMap, ODbL; Copernicus GLO-30), joined to the
//! region only here.

use bevy_math::DVec2;

use crate::geo::{geo_to_render, latlon_to_geo};
pub use crate::hydrology::gorges::{GORGES_JSON, Gorge, Point, Water, parse, shipped};
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use crate::region::ground_feature::{GORGE_RELIEF_M, GORGE_WALL_SLOPE, GroundFeature};

/// A gorge's pieces are kept while either end lies within this (m) of the region's inner
/// field.
const REGION_MARGIN_M: f64 = 2_000.0;

/// How far from its end, in widths of a gorge's wall, a river leaving the gorge keeps to its own
/// channel.
const LEAVING_BANDS: f64 = 1.5;

/// The gorge and gorge-water records of `gorges` in `spec`'s region at its date, in the region
/// frame: one pair per piece of a cut gorge's line within reach of the inner field.
pub fn records_in(gorges: &[Gorge], spec: &RegionSpec) -> Vec<GroundFeature> {
    let basis = spec.frame().basis();
    let year = spec.snapshot.date();
    let reach = REGION_SIZE_M / 2.0 + REGION_MARGIN_M;
    let local = |p: &Point| {
        basis
            .dir_to_local(geo_to_render(latlon_to_geo(p.lat(), p.lon())))
            .map(|(x, z)| DVec2::new(x, z))
            .filter(|v| v.abs().max_element() <= reach)
    };
    let band = f64::from(GORGE_RELIEF_M / GORGE_WALL_SLOPE);
    let mut out = Vec::new();
    for g in gorges.iter().filter(|g| year >= f64::from(g.from)) {
        let at: Vec<Option<DVec2>> = g.points.iter().map(local).collect();
        for (i, w) in g.points.windows(2).enumerate() {
            let (Some(a), Some(b)) = (at[i], at[i + 1]) else {
                continue;
            };
            let (pa, pb) = ([a.x as f32, a.y as f32], [b.x as f32, b.y as f32]);
            let half = 0.5 * (w[0].floor_half_m() + w[1].floor_half_m());
            out.push(GroundFeature::gorge(
                pa,
                pb,
                [w[0].floor_m() as f32, w[1].floor_m() as f32],
                half as f32,
            ));
            if let Some(water) = g
                .waters
                .iter()
                .find(|x| x.stands_at(year) && x.first <= i && i < x.last)
            {
                let level = |p: &Point| water.level_at(p.floor_m()) as f32;
                // Where a river leaves the gorge the region's goes on from it, in a bed wider
                // than the channel: a band to the walls' top flooded that bed for 600 m round
                // the end.
                let to_end = &at[i + 1..=water.last];
                let leaves = water.depth_m.is_some()
                    && to_end
                        .iter()
                        .all(|p| p.is_some_and(|p| p.distance(b) < LEAVING_BANDS * band));
                let past_floor = match water.depth_m {
                    _ if water.mapped_banks => 0.0,
                    Some(depth_m) if leaves => depth_m / f64::from(GORGE_WALL_SLOPE),
                    _ => band,
                };
                out.push(GroundFeature::gorge_water(
                    pa,
                    pb,
                    [level(&w[0]), level(&w[1])],
                    (half + past_floor) as f32,
                ));
            }
        }
    }
    out
}

/// [`records_in`] over the shipped gorges.
pub fn records(spec: &RegionSpec) -> Vec<GroundFeature> {
    records_in(shipped(), spec)
}

#[cfg(test)]
#[path = "gorges_tests.rs"]
mod tests;
