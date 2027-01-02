//! The surveyed ground of hilly cities: the hills a region's own field, a height every 293 m, is too
//! coarse to hold.
//!
//! `data/terrain/city_ground.bin` (tools/bakers/bake_city_ground.py) holds one raster of bare-earth
//! heights per city. The generator lays it into the regions that hold the city
//! (`timefly_worldgen::generate::city_ground`) as a land patch of
//! [`crate::region::falls_ground`], which leaves the shore and the lakes to the fields.
//!
//! The file: `TFCG`, the length of a JSON header, the header ([`Table`]), then a zstd frame per
//! city: its heights' differences ([`crate::falls`]' packing).

use std::sync::OnceLock;

use serde::Deserialize;

use crate::falls::{Bytes, Patch, undo_planar};
use crate::region::falls_ground::FallsPatch;
use crate::region::frame::FrameBasis;
use crate::table_read::{Fault, ReadError, inflated};

fn city_ground_bin() -> &'static [u8] {
    crate::packed::packed_bytes!("terrain/city_ground.bin")
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    height_step_m: f32,
    cities: Vec<City>,
}

/// A city's survey.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct City {
    pub id: String,
    pub name: String,
    pub sources: String,
    pub patch: Patch,
    /// Its frame's place after the header and its length.
    frame: [usize; 2],
}

/// The table and where its frames start.
fn table() -> &'static (Table, usize) {
    static TABLE: OnceLock<(Table, usize)> = OnceLock::new();
    TABLE
        .get_or_init(|| parse(city_ground_bin()).unwrap_or_else(|e| panic!("city_ground.bin: {e}")))
}

/// Every city, in the table's order.
pub fn all() -> &'static [City] {
    &table().0.cities
}

fn parse(bytes: &[u8]) -> Result<(Table, usize), ReadError> {
    let (length, rest) = bytes
        .strip_prefix(b"TFCG")
        .and_then(|b| b.split_first_chunk::<4>())
        .ok_or(Fault::Header("TFCG"))?;
    let length = u32::from_le_bytes(*length) as usize;
    let start = 8 + length;
    let head = rest.get(..length).ok_or(Fault::Truncated { at: start })?;
    let table: Table = serde_json::from_slice(head)?;
    let end = table.cities.iter().map(|c| c.frame[0] + c.frame[1]).max();
    let expected = start + end.unwrap_or(0);
    if expected != bytes.len() {
        let found = bytes.len();
        return Err(Fault::Length { found, expected }.into());
    }
    if let Some(c) = (table.cities.iter()).find(|c| c.patch.columns < 2 || c.patch.rows < 2) {
        return Err(Fault::rule("a patch without nodes").at(&c.id));
    }
    Ok((table, start))
}

impl City {
    /// Its ground laid out in a region, every node taking the whole of the ground; `None` on the
    /// other side of the globe.
    pub fn ground(&self, basis: &FrameBasis) -> Option<FallsPatch> {
        let p = &self.patch;
        let (centre, yaw) = p.place(basis)?;
        let (table, start) = table();
        let [at, length] = self.frame;
        let raw = inflated(&city_ground_bin()[start + at..][..length])
            .unwrap_or_else(|e| panic!("city_ground.bin: {}: {e:?}", self.id));
        let mut heights = Bytes(&raw).differences(p.nodes());
        undo_planar(p.columns as usize)(&mut heights);
        let height_m = |h: u16| p.base_m + f32::from(h) * table.height_step_m;
        Some(FallsPatch {
            centre: centre.map(|m| m as f32),
            yaw_rad: yaw as f32,
            step_m: p.step_m,
            shoulder_m: p.shoulder_m,
            base_m: p.base_m,
            columns: p.columns,
            rows: p.rows,
            land: true,
            nodes: heights.into_iter().map(|h| [height_m(h), 1.0]).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::falls_ground::FallsGround;
    use crate::region::grid::RegionSpec;

    /// Surveyed summits and low streets of San Francisco (m). The hills' published heights differ
    /// from these by a few metres: they give the top of a crag, or of what is built on it.
    #[test]
    fn san_franciscos_hills_and_flats_stand_where_they_do() {
        let city = all().iter().find(|c| c.id == "san-francisco").unwrap();
        // A region with its middle across the bay.
        let centre = geo_to_render(latlon_to_geo(37.87, -122.20));
        let basis = RegionSpec::new(centre, YearsBp(0.0), 1).frame().basis();
        let ground = FallsGround::new(vec![city.ground(&basis).unwrap()]);
        for (name, lat, lon, height) in [
            ("Mount Davidson", 37.7383, -122.4546, 280.0),
            ("Telegraph Hill", 37.8024, -122.4058, 84.0),
            ("Nob Hill", 37.7931, -122.4161, 103.0),
            ("Bernal Heights", 37.7432, -122.4152, 141.0),
            ("the Embarcadero", 37.7955, -122.3945, 3.0),
            ("the Mission", 37.7600, -122.4170, 15.0),
        ] {
            let (x, z) = basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            let h = ground.fold(x as f32, z as f32, 0.0);
            assert!((h - height).abs() < 6.0, "{name}: {h} m, not {height}");
        }
    }

    #[test]
    fn seattles_hills_and_waterfront_stand_where_they_do() {
        let city = all().iter().find(|c| c.id == "seattle").unwrap();
        let centre = geo_to_render(latlon_to_geo(47.62, -122.34));
        let basis = RegionSpec::new(centre, YearsBp(0.0), 1).frame().basis();
        let ground = FallsGround::new(vec![city.ground(&basis).unwrap()]);
        let height_at = |lat: f64, lon: f64| {
            let (x, z) = basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            ground.fold(x as f32, z as f32, 0.0)
        };
        assert!(height_at(47.6323, -122.3571) > 110.0, "Queen Anne");
        assert!(height_at(47.6301, -122.3152) > 125.0, "Capitol Hill");
        assert!(height_at(47.6095, -122.3260) > 85.0, "First Hill");
        assert!(height_at(47.6060, -122.3400) < 12.0, "downtown waterfront");
        assert_eq!(height_at(47.75, -122.34), 0.0, "outside north edge");
    }

    #[test]
    fn a_table_cut_short_is_refused() {
        let bytes = city_ground_bin();
        assert!(parse(&bytes[..bytes.len() - 1]).is_err());
        assert!(parse(&bytes[1..]).is_err());
    }
}
