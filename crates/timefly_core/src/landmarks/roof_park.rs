//! Riverbank State Park in Harlem, on the roof of the North River sewage plant, which stands in the
//! Hudson: how high the roof is and where it lies, which the plant's model draws and the park's two
//! bridges come in on.
//!
//! In the landmark's own frame, in metres: `+x` uptown along the river, `+z` toward Riverside
//! Drive. Heights are over the water, from the lasers' survey of the city (USGS, 2013 to 2014).

use super::table::State;
use super::{Area, Placed};
use bevy_math::DVec2;

/// The landmark's id.
pub const PARK: &str = "newyorkcity-riverbank-state-park";

/// The lawns and the track, and the ball field and courts at the south end.
pub const LAWN_M: f32 = 19.1;
pub const COURTS_M: f32 = 22.4;

/// The south end, over the plant's three great arches.
pub const SOUTH: [[f32; 2]; 4] = [[-311., -107.], [-208., -107.], [-208., 85.4], [-311., 79.6]];
/// The rest of the roof, from the south end round by the river.
pub const NORTH: [[f32; 2]; 15] = [
    [-208., -104.4],
    [16., -104.4],
    [16., -68.],
    [112., -68.],
    [112., -78.],
    [235., -78.],
    [235., 44.],
    [295.5, 44.],
    [295.5, 131.],
    [201., 127.],
    [190., 122.],
    [147., 115.],
    [54., 111.2],
    [18.5, 97.9],
    [-208., 85.4],
];

/// The rectangles that hold the ways mapped on the roof, `[x0, x1, z0, z1]`, with their height. The
/// bridges' ways cross their edges a metre or two inside the roof's own.
const DECKS: [([f64; 4], f32); 5] = [
    ([-312., -208., -108., 81.], COURTS_M),
    ([-208., 17., -110., 87.], LAWN_M),
    ([17., 113., -110., 110.], LAWN_M),
    ([113., 200., -79., 114.], LAWN_M),
    ([200., 296., -79., 127.], LAWN_M),
];
/// How near (m) an edge of the roof a way ends that comes in on it.
const EDGE_M: f64 = 0.5;

/// The roof's rectangles, if `site` is the plant.
pub fn decks(site: &Placed) -> Vec<Area> {
    if site.entry.id != PARK {
        return Vec::new();
    }
    DECKS
        .iter()
        .map(|&([x0, x1, z0, z1], _)| Area {
            centre: site.point((x0 + x1) / 2., (z0 + z1) / 2.),
            axis: site.axis,
            half: DVec2::new(x1 - x0, z1 - z0) / 2.,
        })
        .collect()
}

/// How high over the water the roof is at region-local `p`, if `site` is the plant, finished, and
/// has one there.
pub fn roof_m(site: &Placed, p: DVec2) -> Option<f32> {
    if site.entry.id != PARK || site.stage.state == State::Begun {
        return None;
    }
    let d = p - site.centre;
    let (x, z) = (d.dot(site.axis), d.dot(site.axis.perp()));
    let over = |&&([x0, x1, z0, z1], _): &&([f64; 4], f32)| {
        (x0 - EDGE_M..=x1 + EDGE_M).contains(&x) && (z0 - EDGE_M..=z1 + EDGE_M).contains(&z)
    };
    DECKS.iter().find(over).map(|(_, y)| *y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::landmarks::{for_region_in, table::shipped};
    use crate::region::grid::RegionSpec;

    #[test]
    fn the_park_s_bridges_come_in_on_its_roof() {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(40.8257, -73.9567)),
            YearsBp::of_year(2026),
            1,
        );
        let standing = for_region_in(shipped(), &spec);
        let park = standing.iter().find(|l| l.entry.id == PARK).unwrap();
        let roof = |x, z| roof_m(park, park.point(x, z));
        // 138th Street's comes in by the courts, and 145th Street's at the north end.
        assert_eq!(roof(-266., 81.), Some(COURTS_M));
        assert_eq!(roof(-262., 97.), None);
        assert_eq!(roof(259., 126.), Some(LAWN_M));
        assert_eq!(roof(266., 136.), None);
        assert_eq!(decks(park).len(), DECKS.len());
        let other = standing.iter().find(|l| l.entry.id != PARK).unwrap();
        assert!(decks(other).is_empty() && roof_m(other, other.centre).is_none());
    }
}
