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

use std::sync::OnceLock;

use crate::region::tiled::TiledMap;

/// The file's magic: "Time Fly tree heights", version 1.
const MAGIC: &[u8; 4] = b"TFH1";

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("vegetation/tree_heights.bin")
}

/// The heights: whole metres, 0 where no trees stand.
fn map() -> &'static TiledMap {
    static MAP: OnceLock<TiledMap> = OnceLock::new();
    MAP.get_or_init(|| TiledMap::read("tree height", bytes(), MAGIC, 8, 1))
}

/// The trees' height (m) at a latitude and longitude (degrees): bilinear between the four cells
/// round it that hold trees, so a stand keeps its height to its edge; `None` where none do.
pub fn at(lat: f64, lon: f64) -> Option<f32> {
    let m = map();
    let (mut sum, mut weight) = (0.0, 0.0);
    for (i, j, w) in m.round(lat, lon) {
        let h = m.byte(0, i, j);
        if h > 0 {
            sum += w * f64::from(h);
            weight += w;
        }
    }
    (weight > 1e-6).then(|| (sum / weight) as f32)
}

#[cfg(test)]
mod tests;
