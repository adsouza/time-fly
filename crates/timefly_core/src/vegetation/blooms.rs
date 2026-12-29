//! Flowers that stand thickly enough to colour the land for a fly high above it, where no plant is
//! drawn any more: so far the crowns of the planted groves of cherries ([`super::cherries`]). The
//! ground's paint shows them (`bloom_over` in `terrain.wesl`) where the plants would stand.

use super::cherries;
use crate::deep_time::YearsBp;
use crate::landuse::crops::box_near;
use crate::ranges::Area;
use crate::region::frame::RegionFrame;

/// What a grove's crowns look like from above (linear), with the shade between them.
const CROWNS: [f32; 3] = [0.74, 0.41, 0.51];
/// How much of a grove's canopy its cherries' colour hides, were all its trees cherries.
const CROWNS_STRENGTH: f32 = 0.85;

/// A stretch of land in bloom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bloom {
    pub area: &'static Area,
    /// Its colour from above (linear).
    pub colour: [f32; 3],
    /// How much of what it covers it hides, 0 to 1.
    pub strength: f32,
}

/// The land in bloom at `age`.
fn blooms(age: YearsBp) -> impl Iterator<Item = Bloom> {
    cherries::from_above(age).map(|g| Bloom {
        area: &g.area,
        colour: CROWNS,
        strength: CROWNS_STRENGTH * g.share,
    })
}

/// The land in bloom in the region round `frame`'s centre at `age`, the nearest first, for the
/// ground's paint: each with its box in local metres, `[west, north, east, south]`.
pub fn painted(frame: &RegionFrame, age: YearsBp) -> Vec<([f64; 4], Bloom)> {
    let mut out: Vec<_> = blooms(age)
        .filter_map(|b| box_near(frame, b.area).map(|(local_m, away)| (away, (local_m, b))))
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|(_, bloom)| bloom).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    fn over(year: i32, lat: f64, lon: f64) -> Vec<([f64; 4], Bloom)> {
        let frame = RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        };
        painted(&frame, YearsBp::of_year(year))
    }

    #[test]
    fn a_grove_colours_its_hill() {
        let yoshino = over(1991, 34.355, 135.862);
        let ([w, n, e, s], bloom) = yoshino[0];
        assert!(w < 0.0 && n < 0.0 && e > 0.0 && s > 0.0);
        // It is some 2.5 km across, and pink.
        assert!((2_000.0..3_500.0).contains(&(e - w)));
        assert!(bloom.colour[0] > 1.4 * bloom.colour[1] && bloom.strength > 0.5);
        assert!(over(500, 34.355, 135.862).is_empty());
        assert!(over(1991, 51.5, 0.0).is_empty());
    }
}
