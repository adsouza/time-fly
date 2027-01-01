//! Lines people ride: railways, streetcars, cable railways, aerial ropeways, buses and outdoor
//! escalators. When a line runs at a date, what runs on it, and the tables that say so. How a
//! line is drawn (its bed, supports and the poses of its cars) stays with the shell.
pub mod aerial;
pub mod arrivals;
pub mod bikes;
pub mod buses;
pub mod cable;
pub mod elevated;
pub mod escalator;
pub mod historical;
pub mod routes;
pub mod scooters;
pub mod skateboards;
pub mod stock;
pub mod subway;
pub mod tanks;
pub mod trucks;

// No line, but where the trucks' containers come ashore.
pub mod docks;
// Nor here, but where the cruise ships lie.
pub mod cruise_berths;

use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::{frame::FrameBasis, grid::RegionSpec},
};
use bevy_math::DVec2;

/// No railway in the tables ran passengers before this year, so earlier regions run no trains.
pub const FIRST_TRAINS: CalendarYear = CalendarYear(1825);
/// Streetcar tracks are drawn from this year (the first electric lines).
pub const FIRST_STREETCARS: CalendarYear = CalendarYear(1885);

/// The streetcar cells (`data/streetcars/lines.bin`, `tools/bakers/bake_streetcars.py`): 3.5 MB,
/// so the game fetches them with its other large tables.
pub fn streetcar_lines() -> &'static [u8] {
    crate::packed::packed_bytes!("streetcars/lines.bin")
}

/// Whether the streetcar tracks of the landmark bridge `bridge` (a landmark id) cross it in
/// `year`: Erasmus always, Dom Luís I from 1908 until 1959, Sydney Harbour until 1958.
/// Other bridges carry no streetcars.
pub fn bridge_carries_streetcars(bridge: &str, year: CalendarYear) -> bool {
    match bridge {
        "crossing-erasmus" => true,
        "crossing-dom-luis" => (CalendarYear(1908)..CalendarYear(1959)).contains(&year),
        "sydney-harbour-bridge" => year < CalendarYear(1958),
        _ => false,
    }
}

/// A rail tile's header: its 2,500 cells' edge offsets and the end, four bytes each.
pub const TILE_HEADER: usize = 2501 * 4;
/// The most a rail tile (or its classes) may decompress to.
pub const MAX_TILE_BYTES: u64 = 4 * 1024 * 1024;

/// Whether a mapped rail or streetcar edge runs in `year`, from its table's `start` and `end`
/// years. The one rule for the Present: today's map (start 0) shows exactly the edges that run
/// now, so it alone runs at the Present, and a dated edge (start at most `year`, end after it)
/// runs only before the Present.
pub fn runs(start: u16, end: u16, year: CalendarYear) -> bool {
    if year == CalendarYear::PRESENT {
        start == 0
    } else {
        start != 0 && CalendarYear(i32::from(start)) <= year && year < CalendarYear(i32::from(end))
    }
}

/// Whether a cable railway or ropeway opened in `opened` runs in `year`. Every line in the
/// table runs at the Present; one with no recorded opening (0) runs only then.
pub fn open(opened: u16, year: CalendarYear) -> bool {
    year == CalendarYear::PRESENT || (opened != 0 && year >= CalendarYear(i32::from(opened)))
}

/// The ground the ropeways' stations and towers and the outdoor escalators take in a region.
pub fn supports(
    spec: &RegionSpec,
    surveyed: escalator::Surveyed,
) -> impl Iterator<Item = aerial::Footprint> {
    aerial::supports(spec)
        .into_iter()
        .chain(escalator::supports(spec, surveyed))
}

/// A line table's point (latitude and longitude in 1e-7 degrees, then any bytes of the table's
/// own) in the region's local frame, if it lies on the region's side of the globe.
pub fn local(basis: &FrameBasis, point: &[u8]) -> Option<DVec2> {
    let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
    let dir = geo_to_render(latlon_to_geo(degrees(&point[..4]), degrees(&point[4..8])));
    basis.dir_to_local(dir).map(|(x, z)| DVec2::new(x, z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dated_edges_run_in_their_years_and_todays_map_only_at_the_present() {
        assert!(!runs(1880, 1962, CalendarYear(1879)));
        assert!(runs(1880, 1962, CalendarYear(1880)));
        assert!(runs(1880, 1962, CalendarYear(1961)));
        assert!(!runs(1880, 1962, CalendarYear(1962)));
        assert!(!runs(0, 0, CalendarYear(1900)));
        assert!(runs(0, 0, CalendarYear::PRESENT));
        assert!(!runs(1880, 9999, CalendarYear::PRESENT));
    }

    #[test]
    fn bridges_carry_streetcars_only_in_their_years() {
        assert!(bridge_carries_streetcars(
            "crossing-erasmus",
            CalendarYear::PRESENT
        ));
        assert!(!bridge_carries_streetcars(
            "crossing-dom-luis",
            CalendarYear(1907)
        ));
        assert!(bridge_carries_streetcars(
            "crossing-dom-luis",
            CalendarYear(1958)
        ));
        assert!(!bridge_carries_streetcars(
            "crossing-dom-luis",
            CalendarYear(1959)
        ));
        assert!(bridge_carries_streetcars(
            "sydney-harbour-bridge",
            CalendarYear(1957)
        ));
        assert!(!bridge_carries_streetcars(
            "sydney-harbour-bridge",
            CalendarYear(1958)
        ));
        assert!(!bridge_carries_streetcars(
            "tower-bridge",
            CalendarYear(1900)
        ));
    }

    #[test]
    fn lines_run_from_their_opening_and_all_at_the_present() {
        assert!(!open(1912, CalendarYear(1911)));
        assert!(open(1912, CalendarYear(1912)));
        assert!(!open(0, CalendarYear(2000)));
        assert!(open(0, CalendarYear::PRESENT));
    }
}
