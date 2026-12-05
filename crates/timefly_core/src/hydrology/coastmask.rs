//! Natural Earth 1:10m land at one arcminute. The run table stays in the compiled bytes.
use bevy_math::{DVec2, DVec3};

use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};

const MASK: &[u8] = include_bytes!("../../../../data/hydrology/coast_mask.bin");
const WIDTH: usize = 21600;
const HEIGHT: usize = 10800;

fn offset(row: usize) -> usize {
    let pos = 8 + 4 * row;
    u32::from_le_bytes(MASK[pos..pos + 4].try_into().unwrap()) as usize
}

const LON_UNITS: f64 = 3.0;
const WORLD: f64 = WIDTH as f64 * LON_UNITS;

/// Signed east-west distance to the nearest crossing. Limit the interpolation
/// to a few cells where a ring ends between two scanlines.
fn edge_distance(row: usize, x: f64) -> f64 {
    const LIMIT: f64 = 4.0 * LON_UNITS;
    let (first, stop) = (offset(row), offset(row + 1));
    if first == stop {
        return -LIMIT;
    }
    let run = |i: usize| {
        let p = 8 + 4 * (HEIGHT + 1 + i);
        let u16_at = |k| f64::from(u16::from_le_bytes([MASK[k], MASK[k + 1]]));
        (u16_at(p), u16_at(p + 2))
    };
    let mut lo = first;
    let mut hi = stop;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if run(mid).1 <= x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let (start, end) = if lo == stop {
        let (a, b) = run(first);
        (a + WORLD, b + WORLD)
    } else {
        run(lo)
    };
    if x < start {
        let prev = if lo == first {
            run(stop - 1).1 - WORLD
        } else {
            run(lo - 1).1
        };
        return -((x - prev).min(start - x)).min(LIMIT);
    }
    let mut left = x - start;
    let mut right = end - x;
    if start == 0.0 && run(stop - 1).1 == WORLD {
        left += WORLD - run(stop - 1).0;
    }
    if end == WORLD && run(first).0 == 0.0 {
        right += run(first).1;
    }
    left.min(right).min(LIMIT)
}

/// The survey's signed land function at a point, in [`LON_UNITS`] of longitude: positive on
/// land, negative in water, zero on the coastline; continuous, and clamped to four units.
fn land_units(lat: f64, lon: f64) -> f64 {
    let y = ((90.0 - lat) * 60.0 - 0.5).clamp(0.0, (HEIGHT - 1) as f64);
    let row = y.floor() as usize;
    let x = ((lon + 180.0) * 60.0 * LON_UNITS).rem_euclid(WORLD);
    let a = edge_distance(row, x);
    let b = edge_distance((row + 1).min(HEIGHT - 1), x);
    a + (b - a) * y.fract()
}

pub(crate) fn land_at(lat: f64, lon: f64) -> bool {
    land_units(lat, lon) > 0.0
}

/// The survey's land function at `dir` in metres of longitude (east-west), positive on land.
fn land_m(dir: DVec3) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(dir)));
    land_units(lat, lon) * (1852.0 / LON_UNITS) * lat.to_radians().cos().max(0.01)
}

/// The surveyed coastline near a point ([`surveyed_coast`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct SurveyedCoast {
    /// About the distance (m) to the surveyed coastline: positive on land, negative in water.
    pub margin_m: f64,
    /// The unit tangent toward the surveyed water.
    pub seaward: DVec3,
}

/// The step (m) of [`surveyed_coast`]'s gradient.
const MARGIN_STEP_M: f64 = 50.0;

/// The surveyed coastline near `dir`, where it lies within about `reach_m`: the survey's land
/// function divided by its gradient, so a distance to the line wherever the line is straight
/// over a step, whichever way it runs (the function itself measures east-west, and between
/// scanlines a coast running east-west reads a few times its distance). `None` farther off.
pub(crate) fn surveyed_coast(dir: RenderDir, reach_m: f64) -> Option<SurveyedCoast> {
    let p = dir.0.normalize();
    let f = land_m(p);
    // The function rises at most about five times faster than the distance (a coast running
    // east-west between scanlines a minute apart, its crossings clamped to four units).
    if f.abs() > 6.0 * reach_m {
        return None;
    }
    let (north, east) = crate::worldgen::frame::RegionFrame { center: dir }.north_east();
    let step = MARGIN_STEP_M / crate::worldgen::frame::EARTH_RADIUS_M;
    let at = |t: DVec3| land_m((p + t * step).normalize());
    let gradient = DVec2::new(at(east) - f, at(north) - f) / MARGIN_STEP_M;
    let g = gradient.length();
    if g < 1e-3 {
        return None;
    }
    let margin_m = f / g;
    if margin_m.abs() > reach_m {
        return None;
    }
    let down = -gradient / g;
    Some(SurveyedCoast {
        margin_m,
        seaward: (east * down.x + north * down.y).normalize(),
    })
}

/// Whether the survey (Natural Earth's land) holds water at `dir`.
pub(crate) fn surveyed_water(dir: RenderDir) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    !land_at(lat, lon)
}

/// How deep surveyed water stands where the one-arcminute DEM reads it as ground. A channel
/// a cell or two wide (the Hudson and East River at New York, Newark Bay, the Arthur Kill) is
/// averaged with its banks into a cell at about 0 m, though it is 10 to 20 m deep. Sea level
/// must fall further than this before the survey's water becomes dry ground; a few metres of
/// fall (New York's 3 m at 1.8 ka) no longer drains every estuary.
pub(crate) const SURVEYED_WATER_DEPTH_M: f64 = 10.0;

/// The highest ground a region still floods where the survey holds water: a channel a cell or
/// two wide reads up to about this beside its bluffs (the Hudson under the Palisades, 10 to
/// 20 m). Higher ground is a hill the survey and the DEM disagree about, and stays dry.
pub(crate) const SURVEYED_CHANNEL_GROUND_M: f64 = 25.0;

/// How far the sea must stand above today's before surveyed land the DEM reads as sea floor
/// floods. Tidal flats and polders (the Indus delta, the Fens) sit a metre or two below the
/// sea on the one-arcminute DEM; when any rise at all flooded them, a 6 mm rise at 100 years
/// ago gave the Indus mouth square pools of the DEM's cells, with no surf on their straight
/// edges, beside the survey's curved coast (2026-12-04). It matches the coastline clamp's 1 m.
pub(crate) const SURVEYED_LAND_RISE_M: f64 = 1.0;

/// Reconcile a surveyed coastline with DEM sign. Preserve flooding where relative sea
/// level has risen by more than [`SURVEYED_LAND_RISE_M`], and exposed shelves where it has
/// fallen since the survey by more than [`SURVEYED_WATER_DEPTH_M`].
pub(crate) fn water(
    dir: RenderDir,
    below: bool,
    shift: impl FnOnce() -> Option<f64>,
) -> Option<bool> {
    let surveyed = surveyed_water(dir);
    if surveyed == below {
        return None;
    }
    let shift = shift()?;
    let water = if surveyed {
        shift <= SURVEYED_WATER_DEPTH_M
    } else {
        shift < -SURVEYED_LAND_RISE_M
    };
    (water != below).then_some(water)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    #[test]
    fn survey_distinguishes_polders_and_water_and_respects_sea_level_changes() {
        assert_eq!(&MASK[..4], b"TFC2");
        assert_eq!(MASK.len(), 8 + 4 * (HEIGHT + 1 + offset(HEIGHT)));
        // Lelystad in reclaimed Flevoland and open water off Louisiana.
        assert!(land_at(52.50, 5.48));
        // The sloping Kujukuri coast crosses the interior of one arcminute cell.
        assert!(!land_at(35.434, 140.405));
        assert!(land_at(35.448, 140.405));
        let sea = geo_to_render(latlon_to_geo(29.0, -89.0));
        let polder = geo_to_render(latlon_to_geo(52.50, 5.48));
        assert_eq!(water(polder, true, || Some(0.0)), Some(false));
        assert_eq!(water(polder, true, || Some(-10.0)), None);
        // A rise of millimetres (the Indus delta at 100 years ago) keeps the survey's land.
        assert_eq!(water(polder, true, || Some(-0.006)), Some(false));
        assert_eq!(
            water(polder, true, || Some(-SURVEYED_LAND_RISE_M)),
            Some(false)
        );
        assert_eq!(
            water(polder, true, || Some(-SURVEYED_LAND_RISE_M - 0.1)),
            None
        );
        assert_eq!(water(sea, false, || Some(0.0)), Some(true));
        // A few metres of fall keep a channel the DEM averaged away; a shelf-scale fall
        // exposes it.
        assert_eq!(water(sea, false, || Some(3.0)), Some(true));
        assert_eq!(
            water(sea, false, || Some(SURVEYED_WATER_DEPTH_M)),
            Some(true)
        );
        assert_eq!(
            water(sea, false, || Some(SURVEYED_WATER_DEPTH_M + 0.5)),
            None
        );
        assert_eq!(water(sea, false, || Some(120.0)), None);
        // The Hudson beside Manhattan, which the DEM reads as ground.
        let hudson = geo_to_render(latlon_to_geo(40.75, -74.015));
        assert_eq!(water(hudson, false, || Some(3.0)), Some(true));
        assert_eq!(land_at(-16.4, 179.3), land_at(-16.4, -180.7));
    }
}

#[cfg(test)]
mod coast_tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    /// Across the Strait of Gibraltar's north shore (the 500-year bench shot), the margin keeps
    /// the survey's sign, changes smoothly (no texel-sized steps) and points the seaward tangent
    /// down the land function.
    #[test]
    fn the_surveyed_margin_is_a_smooth_signed_distance() {
        let lon = -5.50;
        let mut last: Option<f64> = None;
        let mut crossed = false;
        for i in 0..400 {
            let lat = 36.06 - f64::from(i) * 0.0001;
            let dir = geo_to_render(latlon_to_geo(lat, lon));
            let Some(coast) = surveyed_coast(dir, 600.0) else {
                last = None;
                continue;
            };
            let land = land_at(lat, lon);
            if coast.margin_m.abs() > 20.0 {
                assert_eq!(
                    coast.margin_m > 0.0,
                    land,
                    "margin {} at {lat}",
                    coast.margin_m
                );
            }
            if let Some(prev) = last {
                // 11 m apart: a distance may change by about that much, never by a texel.
                assert!(
                    (coast.margin_m - prev).abs() < 40.0,
                    "margin jumps {prev} -> {} at {lat}",
                    coast.margin_m
                );
                crossed |= (prev > 0.0) != (coast.margin_m > 0.0);
            }
            let ahead = (dir.0.normalize() + coast.seaward * (30.0 / 6_371_000.0)).normalize();
            assert!(
                land_m(ahead) < land_m(dir.0.normalize()),
                "seaward climbs at {lat}"
            );
            last = Some(coast.margin_m);
        }
        assert!(crossed, "the line never crossed the coast");
        let inland = geo_to_render(latlon_to_geo(37.5, -4.0));
        assert_eq!(surveyed_coast(inland, 600.0), None);
    }
}
