//! Where mangrove forests stand today: the share of the ground under mangroves, from
//! `data/vegetation/mangroves.bin` (`tools/bakers/bake_mangroves.py`: ESA WorldCover's mangrove
//! class, through Overture Maps' land cover, on 15″ cells in [`LEVELS`] steps).
//!
//! The generator reads [`cover`] at each texel of a Holocene region ([`texel_level`]) and keeps
//! it in the ecology field's byte 1 beside the continent
//! ([`ecology_mangrove`](crate::region::grid::ecology_mangrove)). From there the terrain paints a
//! closed, dark canopy over tidal mud and plant placement stands mangrove trees, so a delta's
//! forest reads from altitude as from the ground. The map is today's: the tidal coast has stood
//! where it is through the late Holocene, and mangroves cleared for shrimp ponds and rice in the
//! last decades are not drawn back for earlier stops.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use crate::deep_time::YearsBp;

/// The file's magic: "Time Fly mangroves", version 1.
const MAGIC: &[u8; 4] = b"TFM1";
/// A full cell's level (the bake's `LEVELS`).
pub const LEVELS: u8 = 15;
/// Mangroves are drawn from today's map back to this age (years): the Holocene, when the sea
/// rose to about today's level and the tidal coasts took their present places.
pub const MANGROVE_MAX_AGE_Y: f64 = 11_700.0;
/// The texel heights (m above the era's sea) mangroves stand on: tidal mud from a little under
/// the sea's level (a creek bank the drawn water may cover) to the highest spring tides with
/// the coarse relief's error, fading out over the top metres.
pub const MANGROVE_HEIGHT_M: (f64, f64, f64) = (-3.0, 6.0, 12.0);
/// The map's cover at which a stand starts and at which it closes ([`stand`]). A 15″ cell
/// averages forest with the creeks, flats and salt pans between its stands, so a half-covered
/// cell is closed forest cut by channels, not a thin wood; `terrain.wesl`'s MANGROVE_STAND
/// paints by the same curve.
pub const MANGROVE_STAND: (f32, f32) = (0.1, 0.5);

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("vegetation/mangroves.bin")
}

struct Tile {
    packed: &'static [u8],
    /// The cells, rows south to north: inflated at the tile's first lookup.
    cells: OnceLock<Vec<u8>>,
}

struct Map {
    /// Cells per degree.
    per_deg: usize,
    tiles: HashMap<(i16, i16), Tile>,
}

fn parse(bytes: &'static [u8]) -> Map {
    assert_eq!(&bytes[..4], MAGIC, "the mangrove map's magic");
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let i16_at = |at: usize| i16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let cell_arcsec = u32_at(4);
    assert!(
        cell_arcsec > 0 && 3600 % cell_arcsec == 0,
        "mangrove cell {cell_arcsec}″"
    );
    let count = u32_at(8);
    let mut at = 12;
    let mut tiles = HashMap::with_capacity(count);
    for _ in 0..count {
        let (south, west, len) = (i16_at(at), i16_at(at + 2), u32_at(at + 4));
        at += 8;
        tiles.insert(
            (south, west),
            Tile {
                packed: &bytes[at..at + len],
                cells: OnceLock::new(),
            },
        );
        at += len;
    }
    assert_eq!(at, bytes.len(), "the mangrove map's length");
    Map {
        per_deg: 3600 / cell_arcsec,
        tiles,
    }
}

fn map() -> &'static Map {
    static MAP: OnceLock<Map> = OnceLock::new();
    MAP.get_or_init(|| parse(bytes()))
}

impl Map {
    /// The level of global cell `(i, j)`: `i` eastward from −180°, `j` northward from −90°.
    fn level(&self, i: i64, j: i64) -> u8 {
        let n = self.per_deg as i64;
        let i = i.rem_euclid(360 * n);
        if !(0..180 * n).contains(&j) {
            return 0;
        }
        let key = (
            (j.div_euclid(n) - 90) as i16,
            (i.div_euclid(n) - 180) as i16,
        );
        let Some(tile) = self.tiles.get(&key) else {
            return 0;
        };
        let cells = tile.cells.get_or_init(|| {
            let mut out = Vec::with_capacity(self.per_deg * self.per_deg);
            ruzstd::decoding::StreamingDecoder::new(tile.packed)
                .expect("mangrove zstd")
                .read_to_end(&mut out)
                .expect("mangrove zstd");
            assert_eq!(out.len(), self.per_deg * self.per_deg, "mangrove tile size");
            out
        });
        cells[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize]
    }

    /// The bilinear cover (0..1) at a point between the four cells round it.
    fn cover(&self, lat: f64, lon: f64) -> f64 {
        let n = self.per_deg as f64;
        let x = (lon + 180.0) * n - 0.5;
        let y = (lat + 90.0) * n - 0.5;
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let v = |i: i64, j: i64| f64::from(self.level(i, j));
        let south = v(i, j) + (v(i + 1, j) - v(i, j)) * fx;
        let north = v(i, j + 1) + (v(i + 1, j + 1) - v(i, j + 1)) * fx;
        (south + (north - south) * fy) / f64::from(LEVELS)
    }
}

/// The share of the ground under mangroves today (0..1) at a latitude and longitude (degrees).
pub fn cover(lat: f64, lon: f64) -> f64 {
    map().cover(lat, lon)
}

/// The mangrove level (0..=[`LEVELS`]) a texel stores: today's [`cover`] at its present-day
/// position, on Holocene ground ([`MANGROVE_MAX_AGE_Y`]) of height `h_m` within
/// [`MANGROVE_HEIGHT_M`], 0 elsewhere.
pub fn texel_level(age: YearsBp, lat: f64, lon: f64, h_m: f64) -> u8 {
    let (low, full, high) = MANGROVE_HEIGHT_M;
    if age.0 > MANGROVE_MAX_AGE_Y || !(low..high).contains(&h_m) || lat.abs() > 40.0 {
        return 0;
    }
    let t = ((h_m - full) / (high - full)).clamp(0.0, 1.0);
    let fade = 1.0 - t * t * (3.0 - 2.0 * t);
    (cover(lat, lon) * fade * f64::from(LEVELS)).round() as u8
}

/// How closed the forest stands (0..1) where the map's cover is `share`: none below
/// [`MANGROVE_STAND`]'s first value, closed from its second, smooth between.
pub fn stand(share: f32) -> f32 {
    let (open, closed) = MANGROVE_STAND;
    let t = ((share - open) / (closed - open)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Places the world map shows under mangroves, and coasts and inland places it does not.
    #[test]
    fn the_map_holds_the_great_mangrove_forests() {
        // Points inside each forest (a creek between two islands holds none).
        for (place, lat, lon) in [
            ("the Sundarbans near Kotka", 21.852, 89.785),
            ("the Indus delta's north-west creeks", 24.615, 67.269),
            ("the Indus delta's south-east creeks", 23.927, 67.573),
            ("Florida's Ten Thousand Islands", 25.910, -81.569),
            ("the Niger delta near Bonny", 4.473, 7.140),
            ("Ca Mau", 8.731, 104.952),
        ] {
            assert!(cover(lat, lon) > 0.9, "{place}: {}", cover(lat, lon));
        }
        for (place, lat, lon) in [
            ("Karachi's city centre", 24.86, 67.01),
            ("the Thar desert", 26.0, 70.5),
            ("the Bay of Bengal", 18.0, 89.0),
            ("the Netherlands' Wadden coast", 53.3, 5.5),
        ] {
            assert_eq!(cover(lat, lon), 0.0, "{place}");
        }
    }

    /// Partial cover stands as closed forest; a trace of it grows none.
    #[test]
    fn half_covered_ground_stands_closed() {
        assert_eq!(stand(0.0), 0.0);
        assert_eq!(stand(MANGROVE_STAND.0), 0.0);
        assert_eq!(stand(MANGROVE_STAND.1), 1.0);
        assert_eq!(stand(1.0), 1.0);
        assert!(stand(0.3) > 0.4 && stand(0.3) < 0.6, "{}", stand(0.3));
        assert!(stand(0.2) < stand(0.25));
    }

    #[test]
    fn texels_take_mangroves_on_holocene_tidal_ground_only() {
        let (lat, lon) = (21.852, 89.785);
        assert_eq!(texel_level(YearsBp(0.0), lat, lon, 1.0), LEVELS);
        assert_eq!(texel_level(YearsBp(424.0), lat, lon, 1.0), LEVELS);
        assert_eq!(texel_level(YearsBp(20_000.0), lat, lon, 1.0), 0);
        assert_eq!(texel_level(YearsBp(0.0), lat, lon, 40.0), 0);
        assert_eq!(texel_level(YearsBp(0.0), lat, lon, -10.0), 0);
        assert!(
            texel_level(YearsBp(0.0), lat, lon, 9.0) < texel_level(YearsBp(0.0), lat, lon, 1.0)
        );
    }

    #[test]
    fn cells_read_across_tile_edges_and_the_antimeridian() {
        let m = map();
        // Every lookup off the map is 0, and longitudes wrap.
        assert_eq!(m.level(0, -1), 0);
        assert_eq!(m.level(0, 180 * m.per_deg as i64), 0);
        let n = m.per_deg as i64;
        assert_eq!(m.level(-1, 90 * n), m.level(360 * n - 1, 90 * n));
    }
}
