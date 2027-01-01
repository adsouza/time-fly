//! The lost ice shelves on the real ground (issue 1022).

use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionGrid;
use timefly_core::region::ice_shelves::TOP_M;

/// The height (m), the ice byte and whether water stands at a latitude and longitude.
fn ground(grid: &RegionGrid, frame: &RegionFrame, lat: f64, lon: f64) -> (f32, u8, bool) {
    let p = frame
        .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
        .unwrap();
    let f = &grid.inner;
    let n = f64::from(f.res() - 1);
    let at = |v: f64| ((v / f.size_m + 0.5) * n).round() as usize;
    let i = at(p.1) * f.res() as usize + at(p.0);
    let height = f.elevation_m()[i];
    (height, f.surface()[i][2], f.water_level_m()[i] > height)
}

pub fn check(region: impl Fn([f64; 3], f64) -> (RegionGrid, RegionFrame)) {
    let centre = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0.to_array();
    let larsen = centre(-65.1, -60.3);
    // Larsen A and Larsen B, and the sea off them.
    let shelves = [(-64.85, -60.4), (-65.5, -60.9), (-65.4, -61.8)];
    let sea = [(-64.6, -58.3), (-65.5, -58.6)];
    for years in [169.0, 35.0] {
        let (grid, frame) = region(larsen, years);
        for (lat, lon) in shelves {
            let found = ground(&grid, &frame, lat, lon);
            assert_eq!(found, (TOP_M as f32, 255, false), "{lat} {lon} {years}");
        }
        for (lat, lon) in sea {
            let (height, _, wet) = ground(&grid, &frame, lat, lon);
            assert!(wet && height < -100.0, "{lat} {lon} {years}");
        }
    }
    let (grid, frame) = region(larsen, 0.0);
    for (lat, lon) in shelves.into_iter().chain(sea) {
        let (height, _, wet) = ground(&grid, &frame, lat, lon);
        assert!(wet && height < -100.0, "{lat} {lon} today: {height}");
    }
}
