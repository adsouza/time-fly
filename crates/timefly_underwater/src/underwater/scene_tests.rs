//! Shared test region builder for underwater unit tests.
use std::sync::Arc;

use timefly_core::{
    deep_time::YearsBp,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{Field, RegionGrid, RegionSpec},
    region::{APRON_SIZE_M, REGION_SIZE_M},
};

/// A dry region at (`lat`, `lon`) in `year`, with ground `height(x, z)` (m, region-local).
pub(crate) fn region(
    lat: f64,
    lon: f64,
    year: i32,
    height: impl Fn(f64, f64) -> f32,
) -> Arc<RegionGrid> {
    let field = |res: u32, size_m: f64| {
        let n = res as usize;
        let cell = size_m / f64::from(res - 1);
        let elevation = (0..n * n)
            .map(|k| {
                let (r, c) = ((k / n) as f64, (k % n) as f64);
                height(c * cell - size_m / 2., r * cell - size_m / 2.)
            })
            .collect();
        Field::dry(res, size_m, elevation, vec![[0, 0, 0, 255]; n * n])
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(year),
                1,
            )
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}
