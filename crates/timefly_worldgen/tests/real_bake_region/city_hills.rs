//! San Francisco's hills on the ground that regions draw: as high as the survey has them, dry, and
//! with the bay and the lakes where they were.

use bevy_math::DVec2;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::falls_ground::FallsGround;
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_height_m;
use timefly_core::terrain::drawn::drawn_wet;

/// The hills' tops, each the highest ground of the survey near it (m).
const HILLS: [(&str, f64, f64, f32); 43] = [
    ("Alamo Heights", 37.7750, -122.4339, 83.0),
    ("Anza Hill", 37.7792, -122.4504, 111.0),
    ("Bayview Hill", 37.7151, -122.3935, 138.0),
    ("Bernal Heights", 37.7432, -122.4152, 141.0),
    ("Buena Vista", 37.7677, -122.4415, 174.0),
    ("Castro Hill", 37.7582, -122.4394, 85.0),
    ("Cathedral Hill", 37.7853, -122.4249, 64.0),
    ("City College Hill", 37.7256, -122.4509, 111.0),
    ("College Hill", 37.7371, -122.4232, 73.0),
    ("Corona Heights", 37.7650, -122.4393, 148.0),
    ("Dolores Heights", 37.7560, -122.4313, 120.0),
    ("Edgehill Mountain", 37.7427, -122.4592, 221.0),
    ("Excelsior Heights", 37.7231, -122.4244, 154.0),
    ("Forest Hill", 37.7482, -122.4659, 225.0),
    ("Gold Mine Hill", 37.7414, -122.4379, 201.0),
    ("Grandview Hill", 37.7562, -122.4717, 202.0),
    ("Holly Hill", 37.7375, -122.4200, 92.0),
    ("Hunters Point Ridge", 37.7313, -122.3813, 62.0),
    ("Lafayette Heights", 37.7919, -122.4275, 115.0),
    ("Lincoln Heights", 37.7847, -122.5005, 116.0),
    ("Lone Mountain", 37.7792, -122.4522, 126.0),
    ("McLaren Ridge", 37.7199, -122.4203, 153.0),
    ("Merced Heights", 37.7181, -122.4625, 161.0),
    ("Mint Hill", 37.7709, -122.4274, 49.0),
    ("Mount Davidson", 37.7383, -122.4547, 282.0),
    ("Mount Olympus", 37.7633, -122.4455, 171.0),
    ("Mount St. Joseph", 37.7342, -122.3974, 72.0),
    ("Mount Sutro", 37.7582, -122.4572, 278.0),
    ("Nob Hill", 37.7936, -122.4151, 114.0),
    ("Pacific Heights", 37.7916, -122.4367, 83.0),
    ("Parnassus Heights", 37.7622, -122.4562, 150.0),
    ("Potrero Hill", 37.7569, -122.3994, 99.0),
    ("Presidio Heights", 37.7887, -122.4534, 93.0),
    ("Red Rock Hill", 37.7463, -122.4415, 199.0),
    ("Rincon Hill", 37.7856, -122.3923, 35.0),
    ("Russian Hill", 37.7997, -122.4182, 93.0),
    ("Strawberry Hill", 37.7686, -122.4756, 129.0),
    ("Sunset Heights", 37.7544, -122.4701, 209.0),
    ("Sutro Heights", 37.7779, -122.5119, 60.0),
    ("Telegraph Hill", 37.8024, -122.4058, 91.0),
    ("Twin Peaks", 37.7533, -122.4474, 276.0),
    ("University Mound", 37.7263, -122.4118, 56.0),
    ("Yerba Buena Island", 37.8099, -122.3660, 104.0),
];

/// Checks the hills in the region that `region` draws round `centre`.
pub fn check(centre: [f64; 2], region: impl Fn([f64; 3]) -> (RegionGrid, RegionFrame)) {
    let at = |[lat, lon]: [f64; 2]| geo_to_render(latlon_to_geo(lat, lon));
    let (grid, frame) = region(at(centre).0.to_array());
    let mut bare = grid.clone();
    bare.inner.set_falls(FallsGround::default());
    let local = |lat: f64, lon: f64| {
        let (x, z) = frame.dir_to_local(at([lat, lon])).expect("near");
        DVec2::new(x, z)
    };
    let mut low = Vec::new();
    for (name, lat, lon, top) in HILLS {
        let p = local(lat, lon);
        let [h, before] = [&grid, &bare].map(|g| blended_height_m(g, p.x, p.y));
        println!("{name}: {h:.0} m of {top:.0} ({before:.0} without the survey)");
        if (h - top).abs() > (0.06 * top).max(6.0) {
            low.push((name, h, top));
        }
    }
    // No water moves: a spot is wet with the survey where it was without.
    let (corner, mut drained, mut flooded) = (local(37.812, -122.515), Vec::new(), Vec::new());
    for (i, j) in (0..350).flat_map(|i| (0..290).map(move |j| (i, j))) {
        let p = corner + DVec2::new(f64::from(i), f64::from(j)) * 40.0;
        match [&grid, &bare].map(|g| drawn_wet(g, p.x, p.y)) {
            [true, false] => flooded.push(p.round()),
            [false, true] => drained.push(p.round()),
            _ => {}
        }
    }
    println!("{} spots flooded, {} drained", flooded.len(), drained.len());
    assert!(low.is_empty(), "{low:?}");
    assert!(flooded.is_empty(), "{flooded:?}");
    assert!(drained.len() < 10, "{drained:?}");
}
