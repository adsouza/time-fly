//! How tall the trees stand: the canopy's top height on 120″ cells (3.7 km), from
//! `data/vegetation/tree_heights.bin` (`tools/bakers/bake_tree_heights.py`: Meta and the World
//! Resources Institute's global 1 m canopy-height map, Tolan et al. 2024, imagery mostly
//! 2018–2020).
//!
//! The bake keeps, per cell, the 90th percentile of the sampled 28 m pixels' own 95th-percentile
//! heights among those of 3 m or more: the height of the stand's taller trees, not the mean of
//! its gaps and saplings. The generator carries it into each Holocene texel's forest bytes
//! ([`forests::texel`](super::forests::texel)), and placement sizes the cell's trees round it
//! (`vegetation::place`), so Borneo's dipterocarps stand 40 m tall and a dry hill's pines 8 m.
//! A stand's height follows its climate and soil more than its clearing, so every Holocene stop
//! reads the one map, as the forests' kinds do.
//!
//! The map is CC BY 4.0: © Meta and World Resources Institute.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

/// The file's magic: "Time Fly tree heights", version 1.
const MAGIC: &[u8; 4] = b"TFH1";

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("vegetation/tree_heights.bin")
}

struct Tile {
    packed: &'static [u8],
    /// The cells, rows south to north, one byte each (whole metres, 0 where no trees stand):
    /// inflated at the tile's first lookup.
    cells: OnceLock<Vec<u8>>,
}

struct Map {
    /// Cells per degree.
    per_deg: usize,
    tiles: HashMap<(i16, i16), Tile>,
}

fn parse(bytes: &'static [u8]) -> Map {
    assert_eq!(&bytes[..4], MAGIC, "the tree height map's magic");
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let i16_at = |at: usize| i16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let cell_arcsec = u32_at(4);
    assert!(
        cell_arcsec > 0 && 3600 % cell_arcsec == 0,
        "tree height cell {cell_arcsec}″"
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
    assert_eq!(at, bytes.len(), "the tree height map's length");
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
    /// The height (m) of global cell `(i, j)`, 0 where no trees stand: `i` eastward from −180°,
    /// `j` northward from −90°.
    fn cell(&self, i: i64, j: i64) -> u8 {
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
                .expect("tree height zstd")
                .read_to_end(&mut out)
                .expect("tree height zstd");
            assert_eq!(
                out.len(),
                self.per_deg * self.per_deg,
                "tree height tile size"
            );
            out
        });
        cells[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize]
    }
}

/// The trees' height (m) at a latitude and longitude (degrees): bilinear between the four cells
/// round it that hold trees, so a stand keeps its height to its edge; `None` where none do.
pub fn at(lat: f64, lon: f64) -> Option<f32> {
    let m = map();
    let n = m.per_deg as f64;
    let x = (lon + 180.0) * n - 0.5;
    let y = (lat + 90.0) * n - 0.5;
    let (i, j) = (x.floor() as i64, y.floor() as i64);
    let (fx, fy) = (x - i as f64, y - j as f64);
    let (mut sum, mut weight) = (0.0, 0.0);
    for (di, dj, w) in [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ] {
        let h = m.cell(i + di, j + dj);
        if h > 0 {
            sum += w * f64::from(h);
            weight += w;
        }
    }
    (weight > 1e-6).then(|| (sum / weight) as f32)
}

#[cfg(test)]
mod tests;
