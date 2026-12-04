//! Natural Earth 1:10m land at one arcminute. The run table stays in the compiled bytes.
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

pub(crate) fn land_at(lat: f64, lon: f64) -> bool {
    let y = ((90.0 - lat) * 60.0 - 0.5).clamp(0.0, (HEIGHT - 1) as f64);
    let row = y.floor() as usize;
    let x = ((lon + 180.0) * 60.0 * LON_UNITS).rem_euclid(WORLD);
    let a = edge_distance(row, x);
    let b = edge_distance((row + 1).min(HEIGHT - 1), x);
    a + (b - a) * y.fract() > 0.0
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

/// Reconcile a surveyed coastline with DEM sign. Preserve flooding where relative sea
/// level has risen and exposed shelves where it has fallen since the survey by more than
/// [`SURVEYED_WATER_DEPTH_M`].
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
        shift < 0.0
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
