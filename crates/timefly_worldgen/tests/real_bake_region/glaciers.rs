//! Mapped glaciers on the real ground (issue 1022).

use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::glaciers::BARE_ICE;
use timefly_core::region::grid::RegionGrid;

/// The deposit and ice bytes at a latitude and longitude.
fn bytes(grid: &RegionGrid, frame: &RegionFrame, lat: f64, lon: f64) -> (u8, u8) {
    let dir = geo_to_render(latlon_to_geo(lat, lon));
    let p = frame.dir_to_local(dir).unwrap();
    let f = &grid.inner;
    let n = f64::from(f.res() - 1);
    let at = |v: f64| ((v / f.size_m + 0.5) * n).round() as usize;
    let i = at(p.1) * f.res() as usize + at(p.0);
    (f.volcanic()[i].0, f.surface()[i][2])
}

/// The texels glaciers cover, and the share of the others under snow or coarse ice.
fn cover(grid: &RegionGrid) -> (usize, f64) {
    let f = &grid.inner;
    let texels = || f.surface().iter().zip(f.volcanic());
    let iced = texels()
        .filter(|(_, v)| v.0 & 7 == 7 && v.excluded())
        .count();
    let white = texels()
        .filter(|(s, v)| !v.excluded() && s[2] > BARE_ICE)
        .count();
    (iced, white as f64 / (f.surface().len() - iced) as f64)
}

pub fn check(region: impl Fn([f64; 3], f64) -> (RegionGrid, RegionFrame)) {
    let centre = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0.to_array();
    // The Great Aletsch, today and in 1857: its tongue bare, its feeders under old snow.
    let alps = [0.0, 169.0].map(|years| {
        let (grid, frame) = region(centre(46.45, 8.05), years);
        let (deposit, ice) = bytes(&grid, &frame, 46.425, 8.062);
        assert_eq!((deposit & 7, ice), (7, BARE_ICE), "{years}");
        let (deposit, ice) = bytes(&grid, &frame, 46.54, 8.02);
        assert_eq!((deposit & 7, ice), (7, 255), "{years}");
        cover(&grid).0
    });
    let grown = alps[1] as f64 / alps[0] as f64;
    assert!((1.7..2.6).contains(&grown), "{grown}");
    // ICE-6G's one-degree ice no longer whitens a fifth of the land and sea round the Malaspina.
    let (iced, white) = cover(&region(centre(59.9, -140.5), 0.0).0);
    println!("Alps {alps:?}, Malaspina {iced} and {white:.3} white beside them");
    assert!(iced > 250_000 && white < 0.05, "{iced} {white}");
}
