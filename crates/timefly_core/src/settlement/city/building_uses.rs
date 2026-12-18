//! What a present-day surveyed building in a cemetery or a park is (Tony's bug shots of
//! 2026-12-18: Green-Wood Cemetery's mausoleums stood in Brooklyn as three-storey brick
//! walk-ups). The surveys carry no building use, and a footprint without a mapped height takes
//! its neighbourhood's GHS-BUILT-H mean, so a 7 by 5 m tomb drew as a block of flats. He chose
//! stone tombs in cemeteries and a plain pavilion look in parks.
//!
//! - **The data** (`data/buildings/modern/building_uses.bin`,
//!   `packaging/bake_metro_cemeteries.py`): every surveyed building (a pack row's centre, as the
//!   `modern-buildings` packs hold it) standing in a mapped cemetery (OpenStreetMap
//!   `landuse=cemetery`, `amenity=grave_yard`) or a park of 2 ha or more (`leisure=park`), via
//!   Overture's land use. A small one in a cemetery is a tomb; anything else there, or a
//!   footprint up to 2,000 m² in a park, a park building. © OpenStreetMap contributors
//!   (ODbL 1.0).

use std::io::Read;
use std::sync::OnceLock;

use crate::settlement::Building;
use crate::settlement::architecture::Design;
use crate::settlement::layout::MATERIAL_REED;

const MAGIC: &[u8; 4] = b"TBU1";
const ROW_BYTES: usize = 9;

/// What a surveyed building in a cemetery or a park is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BuildingUse {
    /// A mausoleum or a vault in a cemetery: drawn as a temple-front tomb of pale stone.
    Tomb = 1,
    /// A park's building, or a cemetery's chapel, gatehouse or shed: drawn as a plain pavilion.
    ParkHouse = 2,
}

impl BuildingUse {
    fn from_byte(b: u8) -> Option<BuildingUse> {
        match b {
            1 => Some(BuildingUse::Tomb),
            2 => Some(BuildingUse::ParkHouse),
            _ => None,
        }
    }

    /// The height (m) it is drawn at, from its surveyed height: a tomb within what Green-Wood's
    /// mausoleums stand at (2.5 to 6 m to the pediment's top), a pavilion one tall storey under
    /// its roof or two. Most of these have no mapped height and carry their neighbourhood's
    /// mean (Brooklyn's walk-ups: 8 to 14 m).
    pub fn height_m(self, surveyed_m: f32) -> f32 {
        match self {
            BuildingUse::Tomb => surveyed_m.clamp(2.5, 6.0),
            BuildingUse::ParkHouse => surveyed_m.clamp(4.0, 9.0),
        }
    }
}

/// Draws the surveyed building `b` as what it is: a tomb as a temple-front mausoleum, a park
/// building as a pavilion ([`Design::Mausoleum`], [`Design::ParkHouse`]; their finishes give
/// their stone and render), at the height [`BuildingUse::height_m`] gives. Their material is the
/// kits' shed material, whose present-day facade lays no rows of flats' windows on the far
/// block tier's box (the surveyed brick's and dressed stone's do).
pub fn restyle(b: &mut Building, kind: BuildingUse) {
    b.form = match kind {
        BuildingUse::Tomb => Design::Mausoleum,
        BuildingUse::ParkHouse => Design::ParkHouse,
    }
    .form();
    b.material = MATERIAL_REED;
    b.height_m = kind.height_m(b.height_m);
}

/// The uses in a `TBU1` table (module docs), keyed by the building's centre (1e-7 degree,
/// latitude then longitude), sorted.
pub fn parse(bytes: &[u8]) -> Result<Vec<([i32; 2], BuildingUse)>, String> {
    let bad = |why: &str| format!("building uses: {why}");
    if bytes.len() < 8 || &bytes[..4] != MAGIC {
        return Err(bad("not a TBU1 table"));
    }
    let count = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut raw = Vec::with_capacity(count * ROW_BYTES);
    ruzstd::decoding::StreamingDecoder::new(&bytes[8..])
        .map_err(|e| bad(&e.to_string()))?
        .read_to_end(&mut raw)
        .map_err(|e| bad(&e.to_string()))?;
    if raw.len() != count * ROW_BYTES {
        return Err(bad("row count disagrees with the body"));
    }
    let i32_at = |r: &[u8], k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    let rows = raw
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .map(|r| {
            let kind = BuildingUse::from_byte(r[8]).ok_or_else(|| bad("unknown use"))?;
            Ok(([i32_at(r, 0), i32_at(r, 4)], kind))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if !rows.is_sorted_by(|a, b| a.0 < b.0) {
        return Err(bad(
            "rows not sorted by latitude, then longitude, once each",
        ));
    }
    Ok(rows)
}

/// The shipped table (module docs).
pub fn shipped() -> &'static [([i32; 2], BuildingUse)] {
    static ROWS: OnceLock<Vec<([i32; 2], BuildingUse)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse(crate::packed::packed_bytes!(
            "buildings/modern/building_uses.bin"
        ))
        .expect("the shipped building uses parse")
    })
}

/// The use of the surveyed building centred at `lat_e7`, `lon_e7` (1e-7 degree, exactly as its
/// pack holds it) in `rows`, if it stands in a cemetery or a park.
pub fn use_at(rows: &[([i32; 2], BuildingUse)], lat_e7: i32, lon_e7: i32) -> Option<BuildingUse> {
    rows.binary_search_by(|(at, _)| at.cmp(&[lat_e7, lon_e7]))
        .ok()
        .map(|i| rows[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(rows: &[(i32, i32, u8)]) -> Vec<u8> {
        let mut body = Vec::new();
        for &(lat, lon, kind) in rows {
            body.extend(lat.to_le_bytes());
            body.extend(lon.to_le_bytes());
            body.push(kind);
        }
        let mut out = MAGIC.to_vec();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend(ruzstd::encoding::compress_to_vec(
            body.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        ));
        out
    }

    #[test]
    fn a_table_reads_back_and_finds_its_buildings_exactly() {
        let rows = parse(&table(&[(10, 5, 1), (10, 7, 2), (11, 0, 1)])).unwrap();
        assert_eq!(use_at(&rows, 10, 7), Some(BuildingUse::ParkHouse));
        assert_eq!(use_at(&rows, 11, 0), Some(BuildingUse::Tomb));
        assert_eq!(use_at(&rows, 10, 6), None);
    }

    #[test]
    fn a_bad_table_is_refused() {
        assert!(parse(b"TBU0\0\0\0\0").is_err());
        assert!(parse(&table(&[(1, 1, 3)])).is_err());
        assert!(parse(&table(&[(2, 1, 1), (1, 1, 1)])).is_err());
        assert!(parse(&table(&[(1, 1, 1), (1, 1, 2)])).is_err());
        let mut t = table(&[(1, 1, 1)]);
        t[4] = 2;
        assert!(parse(&t).is_err());
    }

    #[test]
    fn tombs_stand_lower_than_the_walk_ups_round_them() {
        assert_eq!(BuildingUse::Tomb.height_m(8.6), 6.0);
        assert_eq!(BuildingUse::Tomb.height_m(1.0), 2.5);
        assert_eq!(BuildingUse::ParkHouse.height_m(14.0), 9.0);
    }

    /// The shipped table holds Green-Wood Cemetery's mausoleums (Brooklyn; the 7.6 by 5.4 m
    /// tomb of Tony's first shot, `modern-buildings` pack 1054) and park buildings in Central
    /// Park and Prospect Park.
    #[test]
    fn the_shipped_table_has_green_woods_tombs() {
        let rows = shipped();
        assert!(rows.len() > 10_000, "{}", rows.len());
        let within = |s: f64, n: f64, w: f64, e: f64, kind: BuildingUse| {
            rows.iter()
                .filter(|([lat, lon], k)| {
                    let (lat, lon) = (f64::from(*lat) * 1e-7, f64::from(*lon) * 1e-7);
                    *k == kind && lat > s && lat < n && lon > w && lon < e
                })
                .count()
        };
        assert!(within(40.645, 40.660, -74.002, -73.982, BuildingUse::Tomb) > 40);
        assert!(within(40.764, 40.800, -73.982, -73.949, BuildingUse::ParkHouse) > 5);
        assert!(within(40.650, 40.673, -73.982, -73.959, BuildingUse::ParkHouse) > 3);
    }
}
