//! Fine shores for the coastal cities (`data/hydrology/city_shores.bin`, baked from OpenStreetMap
//! by `tools/bakers/bake_city_shores.py`; ODbL 1.0, a separate database, see data/README.md "City
//! shores"), in the harbours' layout. The coast mask lies up to a kilometre off a city's quays,
//! and the tide ran over what is built there: 2,700 km² of the 640 coastal cities' built-up cells
//! lay in its water outside the harbour boxes (the owner's bug shots of New York and San
//! Francisco, 2026-12-27).
//!
//! A city box moves the shore, and a region's rivers end in its water ([`super::city_water`]). It
//! joins no water across a texel's corner, as a harbour box does, and the continental pass
//! doesn't read it ([`super::surveyed_node_water`]); the island and harbour
//! boxes lie over it.

use super::harbours::parse_boxes;
use super::indexed_boxes::IndexedBoxes;
use std::sync::OnceLock;

/// The file's magic: "Time Fly cities", version 1.
const MAGIC: &[u8; 4] = b"TFC1";

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("hydrology/city_shores.bin")
}

/// The baked boxes, read on first use (each grid inflates at its first lookup).
pub(super) fn table() -> &'static IndexedBoxes {
    static TABLE: OnceLock<IndexedBoxes> = OnceLock::new();
    TABLE.get_or_init(|| IndexedBoxes::new(parse_boxes(bytes(), MAGIC)))
}

/// `[west, south, east, north]` (degrees) of every city box.
pub(super) fn bboxes() -> impl Iterator<Item = [f64; 4]> {
    table().all().iter().map(|(_, h)| h.bbox())
}

/// The distance (m, positive on land) to OpenStreetMap's shore at a point a city box holds, with
/// the box's weight ([`IndexedBoxes::shore_m`]).
pub(super) fn shore_m(lat: f64, lon: f64) -> Option<(f64, f64)> {
    table().shore_m(lat, lon)
}

#[cfg(test)]
mod tests {
    use super::super::{Boxes, TODAY_CE, land_metres, land_metres_searching};
    use crate::settlement::city::ghsl;

    /// The built-up cells (GHSL, 2020) of the worst cities stood in the coast mask's water by the
    /// square kilometre, and stand on land in the city boxes, but for the 100 m cells that straddle
    /// a quay (and Makoko in Lagos, which stands on stilts in the lagoon).
    #[test]
    fn built_up_cells_stand_on_land() {
        let epoch = ghsl::epoch_for(TODAY_CE.into()).unwrap();
        for (name, coarse_km2) in [
            ("Mombasa", 20.0),
            ("Auckland", 50.0),
            ("Qingdao", 30.0),
            ("Lagos", 20.0),
            ("Tromsø", 5.0),
        ] {
            let c = epoch.cities.iter().find(|c| c.name == name).unwrap();
            let c = c.unpack();
            let (half, cell) = (c.half as usize, c.cell_m / 111_195.0);
            let (mut coarse, mut fine) = (0, 0);
            for (k, _) in c.cells.iter().enumerate().filter(|(_, v)| **v > 0) {
                let off = |n: usize| (n as f64 + 0.5 - half as f64) * cell;
                let lat = c.at[0] - off(k / (2 * half));
                let lon = c.at[1] + off(k % (2 * half)) / c.at[0].to_radians().cos();
                let bare = Boxes {
                    cities: false,
                    ..Boxes::ALL
                };
                coarse += u32::from(land_metres_searching(lat, lon, TODAY_CE, bare) <= 0.0);
                fine += u32::from(land_metres(lat, lon, TODAY_CE) <= 0.0);
            }
            let km2 = |n: u32| f64::from(n) * c.cell_m * c.cell_m / 1e6;
            let (coarse, fine) = (km2(coarse), km2(fine));
            assert!(
                coarse > coarse_km2 && fine < 0.2 * coarse,
                "{name}: {coarse:.1} km2 in the mask's water, {fine:.1} km2 in the city box's"
            );
        }
    }

    /// The hydrology's nodes read the shore without the city boxes, so no river's course hangs
    /// on them: Auckland's Devonport is land in its box, and water to a node.
    #[test]
    fn the_continental_pass_does_not_read_them() {
        use super::super::{surveyed_node_water, surveyed_water};
        use crate::geo::{geo_to_render, latlon_to_geo};
        let differ = (0..400).filter(|k| {
            let at = (
                -36.9 + f64::from(k / 20) * 0.01,
                174.65 + f64::from(k % 20) * 0.015,
            );
            let dir = geo_to_render(latlon_to_geo(at.0, at.1));
            surveyed_node_water(dir, TODAY_CE) != surveyed_water(dir, TODAY_CE)
        });
        assert!(differ.count() > 20);
    }
}
