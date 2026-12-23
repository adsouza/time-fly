//! Shore animals' ground and the penguin colonies.
//!
//! A shore animal (penguin, walrus, polar bear) stands on dry, level ground a little above the
//! water with open sea close by ([`shore_ground`]). Wildlife only exists near the camera, and a
//! random shore spot is hard to find from the air, so penguins also gather at real breeding
//! colonies (`data/ecology/animals.json`'s `penguin_colonies`): each colony takes the nearest
//! shore ground that suits them ([`colony_spot`]), where the game always puts a large group and
//! marks it with dots that show from altitude.

use bevy_math::{DVec2, DVec3};
use serde::Deserialize;

use super::ranges::RANGES;
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionGrid;
use crate::terrain::LodSettings;
use crate::terrain::{blended_water, drawn_ground_m};

/// The lowest a shore animal stands above the water (m).
pub const SHORE_LOW_M: f32 = 0.03;
/// How far from a shore animal its ground must stay level (m), and by how much (m).
const LEVEL_REACH_M: f64 = 1.65;
const LEVEL_WITHIN_M: f32 = 0.12;
/// How far a colony's ground may rise or fall across [`LEVEL_REACH_M`]: about 14°, the sloping
/// beaches and rocky capes colonies crowd onto, which the real terrain draws steeper than the
/// gentlest shore.
const COLONY_LEVEL_WITHIN_M: f32 = 0.4;
/// How far off open sea may lie (m).
const SEA_REACH_M: f64 = 160.0;
/// The highest a beach lies above the water, and the farthest the sea lies from it (m).
pub const BEACH_TOP_M: f32 = 4.0;
const BEACH_SEA_M: f64 = 40.0;
/// How far from a colony's charted place its penguins may gather (m), and the search's step.
pub const COLONY_SEARCH_M: f64 = 8_000.0;
const COLONY_STEP_M: f64 = 40.0;
const COLONY_FINE_M: f64 = 2_000.0;

/// A penguin breeding colony: its name and charted place (present-day degrees).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Colony {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// Free text for reviewers: which penguins breed there.
    #[serde(default)]
    pub note: Option<String>,
}

/// Only the colonies inside a penguin range active at this stop.
pub fn penguin_colonies(age: YearsBp) -> Vec<&'static Colony> {
    RANGES
        .penguin_colonies
        .iter()
        .filter(|c| crate::ranges::any(&RANGES.penguin, age, c.lat, c.lon))
        .collect()
}

/// The ground height (region-local m) where a shore animal can stand at `(x, z)`, if it can: dry
/// ground [`SHORE_LOW_M`] to `top_m` above the water, level within [`LEVEL_WITHIN_M`] for
/// [`LEVEL_REACH_M`] all round, and open sea within [`SEA_REACH_M`] in one of eight directions.
pub fn shore_ground(
    grid: &RegionGrid,
    settings: &LodSettings,
    x: f64,
    z: f64,
    top_m: f32,
) -> Option<f32> {
    shore_within(grid, settings, x, z, top_m, LEVEL_WITHIN_M, SEA_REACH_M)
}

/// [`shore_ground`] for a colony: the ground may slope up to [`COLONY_LEVEL_WITHIN_M`].
pub fn colony_ground(
    grid: &RegionGrid,
    settings: &LodSettings,
    x: f64,
    z: f64,
    top_m: f32,
) -> Option<f32> {
    shore_within(
        grid,
        settings,
        x,
        z,
        top_m,
        COLONY_LEVEL_WITHIN_M,
        SEA_REACH_M,
    )
}

/// [`colony_ground`] on the beach itself: no higher than [`BEACH_TOP_M`], with the sea within
/// [`BEACH_SEA_M`].
pub fn beach_ground(grid: &RegionGrid, settings: &LodSettings, x: f64, z: f64) -> Option<f32> {
    shore_within(
        grid,
        settings,
        x,
        z,
        BEACH_TOP_M,
        COLONY_LEVEL_WITHIN_M,
        BEACH_SEA_M,
    )
}

fn shore_within(
    grid: &RegionGrid,
    settings: &LodSettings,
    x: f64,
    z: f64,
    top_m: f32,
    level_m: f32,
    sea_m: f64,
) -> Option<f32> {
    let centre = DVec2::new(x, z);
    let ground = |p: DVec2| drawn_ground_m(grid, settings, p.x, p.y, 0);
    let h = ground(centre);
    if !(SHORE_LOW_M..top_m).contains(&h) || blended_water(grid, x, z).level_m >= h {
        return None;
    }
    let mut sea = false;
    for i in 0..8 {
        let dir = DVec2::from_angle(f64::from(i) * std::f64::consts::FRAC_PI_4);
        if (ground(centre + dir * LEVEL_REACH_M) - h).abs() > level_m {
            return None;
        }
        let p = centre + dir * sea_m;
        let w = blended_water(grid, p.x, p.y);
        sea |= w.level_m.abs() < 0.01 && w.thickness_m > 0.1;
    }
    sea.then_some(h)
}

/// Where `colony`'s penguins gather in the region of `grid` (region-local m): the shore ground
/// nearest its charted place, within [`COLONY_SEARCH_M`], no higher than `top_m`. `None` when the
/// colony is outside the region or no shore that suits them lies near enough.
pub fn colony_spot(
    grid: &RegionGrid,
    settings: &LodSettings,
    colony: &Colony,
    top_m: f32,
) -> Option<DVec3> {
    // The guaranteed groups obey the same dated coastal range as random penguins.
    if !crate::ranges::any(&RANGES.penguin, grid.spec.snapshot, colony.lat, colony.lon) {
        return None;
    }
    nearest_ground(
        grid,
        settings,
        (colony.lat, colony.lon),
        COLONY_SEARCH_M,
        top_m,
    )
}

/// The charted place at `(lat, lon)` in the region of `grid` (region-local m), if everything
/// within `search_m` of it lies inside.
pub(super) fn searchable(
    grid: &RegionGrid,
    (lat, lon): (f64, f64),
    search_m: f64,
) -> Option<DVec2> {
    let dir = geo_to_render(latlon_to_geo(lat, lon));
    let (x, z) = grid.spec.frame().dir_to_local(dir)?;
    let inside = REGION_SIZE_M / 2.0 - search_m;
    (x.abs() <= inside && z.abs() <= inside).then(|| DVec2::new(x, z))
}

/// The colony ground nearest the charted place at `(lat, lon)` in the region of `grid`
/// (region-local m), within `search_m` and no higher than `top_m`. `None` when the place
/// is outside the region (or its search would leave it), or no such ground lies near enough.
pub(super) fn nearest_ground(
    grid: &RegionGrid,
    settings: &LodSettings,
    (lat, lon): (f64, f64),
    search_m: f64,
    top_m: f32,
) -> Option<DVec3> {
    let charted = searchable(grid, (lat, lon), search_m)?;
    // The step doubles past [`COLONY_FINE_M`], where most of the search area lies.
    let step = |r| {
        if r < COLONY_FINE_M {
            COLONY_STEP_M
        } else {
            2.0 * COLONY_STEP_M
        }
    };
    first_outward(charted, search_m, step, |p| {
        colony_ground(grid, settings, p.x, p.y, top_m)
    })
}

/// The first place within `reach_m` of `from` that `ground` gives a height for, looking ring by
/// ring outward, `step(r)` metres apart at `r`: the nearest, to a step.
pub(super) fn first_outward(
    from: DVec2,
    reach_m: f64,
    step: impl Fn(f64) -> f64,
    ground: impl Fn(DVec2) -> Option<f32>,
) -> Option<DVec3> {
    let mut r = 0.0;
    while r <= reach_m {
        let step = step(r);
        let n = ((std::f64::consts::TAU * r / step).ceil() as u32).max(1);
        for k in 0..n {
            let turn = f64::from(k) / f64::from(n) * std::f64::consts::TAU;
            let p = from + DVec2::from_angle(turn) * r;
            if let Some(h) = ground(p) {
                return Some(DVec3::new(p.x, f64::from(h), p.y));
            }
        }
        r += step;
    }
    None
}

/// Every colony of `age` that has a spot in the region of `grid`, with its spot.
pub fn colony_spots<'a>(
    grid: &'a RegionGrid,
    settings: &'a LodSettings,
    top_m: f32,
) -> impl Iterator<Item = (&'static Colony, DVec3)> + 'a {
    RANGES
        .penguin_colonies
        .iter()
        .filter_map(move |c| colony_spot(grid, settings, c, top_m).map(|p| (c, p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colonies_are_charted_and_recent() {
        let all = penguin_colonies(YearsBp(0.));
        assert!(all.len() >= 20);
        for c in all {
            assert!((-80. ..=-45.).contains(&c.lat), "{}: {}", c.name, c.lat);
            assert!((-180. ..=180.).contains(&c.lon), "{}: {}", c.name, c.lon);
            // Every colony lies inside the penguins' range.
            assert!(
                crate::ranges::any(&RANGES.penguin, YearsBp(0.), c.lat, c.lon),
                "{} is outside the penguin range",
                c.name
            );
        }
        assert!(penguin_colonies(YearsBp(30_000.)).is_empty());
    }
}
