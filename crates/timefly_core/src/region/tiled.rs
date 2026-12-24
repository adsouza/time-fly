//! The shared file layout of the maps of today's ground: a byte per cell in one-degree tiles, each
//! a zstd frame inflated at its first lookup. What a cell's byte means is the map's own
//! ([`shore`](super::shore), and the vegetation's
//! [`forests`](crate::vegetation::forests), [`mangroves`](crate::vegetation::mangroves) and
//! [`tree_heights`](crate::vegetation::tree_heights)).
//!
//! The bytes are the shipped tables', checked against the manifest's digests before they get
//! here, so a malformed one is a bug and panics.

use std::collections::HashMap;
use std::sync::OnceLock;

struct Tile {
    packed: &'static [u8],
    /// Each layer's cells in turn, rows south to north.
    cells: OnceLock<Vec<u8>>,
}

/// A world map of byte cells.
pub(crate) struct TiledMap {
    /// What the map holds, for a panic's message.
    what: &'static str,
    /// Cells per degree.
    pub per_deg: usize,
    layers: usize,
    /// By south-west corner (whole degrees latitude, longitude).
    tiles: HashMap<(i16, i16), Tile>,
}

/// The little-endian u32 at byte `at`.
pub(crate) fn u32_at(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

impl TiledMap {
    /// Reads a file: its `magic`, the cell's size (u32, arcseconds), whatever header of its own
    /// the map keeps up to byte `tiles_at`, then the tile count (u32) and, per tile, its south
    /// and west edges (i16, degrees), its frame's length (u32) and the frame of `layers` layers.
    pub fn read(
        what: &'static str,
        bytes: &'static [u8],
        magic: &[u8; 4],
        tiles_at: usize,
        layers: usize,
    ) -> TiledMap {
        assert_eq!(&bytes[..4], magic, "the {what} map's magic");
        let i16_at = |at: usize| i16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
        let cell_arcsec = u32_at(bytes, 4);
        assert!(
            cell_arcsec > 0 && 3600 % cell_arcsec == 0,
            "{what} cell {cell_arcsec}″"
        );
        let count = u32_at(bytes, tiles_at);
        let mut at = tiles_at + 4;
        let mut tiles = HashMap::with_capacity(count);
        for _ in 0..count {
            let (south, west, len) = (i16_at(at), i16_at(at + 2), u32_at(bytes, at + 4));
            at += 8;
            let tile = Tile {
                packed: &bytes[at..at + len],
                cells: OnceLock::new(),
            };
            tiles.insert((south, west), tile);
            at += len;
        }
        assert_eq!(at, bytes.len(), "the {what} map's length");
        TiledMap {
            what,
            per_deg: 3600 / cell_arcsec,
            layers,
            tiles,
        }
    }

    /// The byte of global cell `(i, j)` in `layer`: `i` eastward from −180° (wrapping), `j`
    /// northward from −90°; 0 where the map has no tile.
    pub fn byte(&self, layer: usize, i: i64, j: i64) -> u8 {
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
        let per_layer = self.per_deg * self.per_deg;
        let cells = tile.cells.get_or_init(|| {
            let out = crate::table_read::inflated(tile.packed)
                .unwrap_or_else(|e| panic!("{} tile {key:?}: {e}", self.what));
            assert_eq!(
                out.len(),
                per_layer * self.layers,
                "{} tile {key:?}'s size",
                self.what
            );
            out
        });
        cells[layer * per_layer + (j.rem_euclid(n) * n + i.rem_euclid(n)) as usize]
    }

    /// The four cells round a latitude and longitude (degrees), each with its bilinear weight.
    pub fn round(&self, lat: f64, lon: f64) -> [(i64, i64, f64); 4] {
        let n = self.per_deg as f64;
        let x = (lon + 180.0) * n - 0.5;
        let y = (lat + 90.0) * n - 0.5;
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - i as f64, y - j as f64);
        [
            (i, j, (1.0 - fx) * (1.0 - fy)),
            (i + 1, j, fx * (1.0 - fy)),
            (i, j + 1, (1.0 - fx) * fy),
            (i + 1, j + 1, fx * fy),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-layer map of one tile at 10°N 20°E, 1,800″ cells: layer 0 counts 1 to 4, layer 1
    /// 11 to 14.
    fn small() -> TiledMap {
        let frame = zstd_raw(&[1, 2, 3, 4, 11, 12, 13, 14]);
        let mut bytes = b"TEST".to_vec();
        bytes.extend(1800u32.to_le_bytes());
        bytes.extend([9; 3]);
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(10i16.to_le_bytes());
        bytes.extend(20i16.to_le_bytes());
        bytes.extend((frame.len() as u32).to_le_bytes());
        bytes.extend(&frame);
        TiledMap::read("test", bytes.leak(), b"TEST", 11, 2)
    }

    /// `data` (under 256 bytes) as a zstd frame of one raw block.
    fn zstd_raw(data: &[u8]) -> Vec<u8> {
        let mut out = vec![0x28, 0xB5, 0x2F, 0xFD, 0x20, data.len() as u8];
        let block = ((data.len() as u32) << 3) | 1;
        out.extend(&block.to_le_bytes()[..3]);
        out.extend(data);
        out
    }

    #[test]
    fn a_cell_is_found_by_layer_row_and_column() {
        let m = small();
        let (i, j) = (200 * 2, 100 * 2);
        assert_eq!((m.byte(0, i, j), m.byte(0, i + 1, j)), (1, 2));
        assert_eq!((m.byte(0, i, j + 1), m.byte(1, i + 1, j + 1)), (3, 14));
        // Outside the one tile, past the poles, and once round the world.
        assert_eq!((m.byte(0, i - 1, j), m.byte(0, i, -1)), (0, 0));
        assert_eq!(m.byte(0, i, 360), 0);
        assert_eq!(m.byte(0, i - 720, j), 1);
    }

    #[test]
    fn the_cells_round_a_point_share_its_weight() {
        let round = small().round(10.4, 20.3);
        assert!((round.iter().map(|c| c.2).sum::<f64>() - 1.0).abs() < 1e-12);
        let nearest = round.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
        assert_eq!((nearest.0, nearest.1), (400, 200));
        // At a cell's centre it alone counts.
        let centre = small().round(10.25, 20.75);
        assert_eq!(centre[0], (401, 200, 1.0));
    }
}
