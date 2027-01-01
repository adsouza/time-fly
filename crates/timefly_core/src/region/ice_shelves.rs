//! The Antarctic Peninsula's ice shelves that have broken up since they were first surveyed, from
//! `data/terrain/ice_shelves.bin` (`tools/bakers/bake_ice_shelves.py`: the fronts Cook, Fox and
//! Thomson drew from maps, air photographs and satellite images of 1843 to 2008).
//!
//! Today's shelves are land on the DEM already. Larsen A and the shelf of Prince Gustav Channel
//! (gone in 1995), Larsen B (2002), Wordie (by the 1990s) and the lost parts of Wilkins, Bach and
//! George VI are open sea there, and this map puts them back until their year. Each cell holds
//! the year its ice went, which runs on smoothly from front to front, so that cutting it at a
//! year draws that year's front.

use std::sync::OnceLock;

use super::tiled::TiledMap;
use crate::deep_time::YearsBp;

const MAGIC: &[u8; 4] = b"TFS2";
/// What a cell's byte means (the bake's `FIRST_YEAR`, `YEAR_STEP` and `BEFORE`): a byte `b` the
/// year `FIRST_YEAR + (b - 1) YEAR_STEP`, and the first surveys' fronts that of `SURVEYED`.
const FIRST_YEAR: f64 = 1930.0;
const YEAR_STEP: f64 = 0.32;
const SURVEYED: f64 = 1940.0;
/// How high (m) a shelf's top stands over the sea: about a tenth of ice 300 m thick, as Larsen C's
/// does near its front.
pub const TOP_M: f64 = 32.0;
/// Farther back than this the ice sheets' own map has ice grounded on these sea floors.
const MAX_AGE_Y: f64 = 11_700.0;
/// Between these ages (years before present) the northernmost two shelves, Prince Gustav's
/// (Pudsey & Evans 2001) and Larsen A (Brachfeld et al. 2003), were gone as they are now; Larsen
/// B stood throughout (Domack et al. 2005). Dates as in Smith et al. (2021,
/// doi:10.1130/G48503.1).
const NORTH_OPEN_Y: [f64; 2] = [2_000.0, 6_000.0];
/// The latitude between Larsen A and Larsen B: the Seal Nunataks.
const LARSEN_A_SOUTH: f64 = -65.1;
/// The lost shelves' bounds: south, west, north, east.
const BOUNDS: [f64; 4] = [-75.0, -80.0, -63.0, -56.0];

fn map() -> &'static TiledMap {
    static MAP: OnceLock<TiledMap> = OnceLock::new();
    MAP.get_or_init(|| {
        let bytes = crate::packed::packed_bytes!("terrain/ice_shelves.bin");
        TiledMap::read("ice shelf", bytes, MAGIC, 8, 1)
    })
}

/// Whether a shelf since lost covered a present-day latitude and longitude (degrees) at `age`.
pub fn stood(age: YearsBp, lat: f64, lon: f64) -> bool {
    let [south, west, north, east] = BOUNDS;
    if !(south..north).contains(&lat) || !(west..east).contains(&lon) || age.0 > MAX_AGE_Y {
        return false;
    }
    let [from, to] = NORTH_OPEN_Y;
    if lat > LARSEN_A_SOUTH && (from..to).contains(&age.0) {
        return false;
    }
    let map = map();
    let level: f64 = map
        .round(lat, lon)
        .into_iter()
        .map(|(i, j, w)| w * f64::from(map.byte(0, i, j)))
        .sum();
    FIRST_YEAR + (level - 1.0) * YEAR_STEP > age.date().0.max(SURVEYED)
}

#[cfg(test)]
mod tests;
