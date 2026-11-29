//! Cached lattice gradients for the coarse, region-local terrain paint octaves.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use timefly_core::worldgen::{APRON_SIZE_M, noise::hash3};

// The two 3 km climate warp octaves and the 2.5 km canopy/brush octave, in byte order.
// Each byte holds the two original gradient indices at Z = 0 and Z = 1, in that order.
const SEEDS: [u32; 3] = [101, 103, 5];
const CELL_RADIUS: i32 = (APRON_SIZE_M * 0.5 / 2500.0) as i32 + 1;
const CACHE_WIDTH: u32 = (2 * CELL_RADIUS + 1) as u32;

pub(super) const COARSE_PAINT_NOISE: Handle<ShaderBuffer> =
    uuid_handle!("e3a2d342-d91f-4a88-8dc9-fe7d005839af");

pub(super) fn gradient_cache() -> ShaderBuffer {
    fn gradient_byte(x: i32, z: i32, seed: u32) -> u8 {
        let gradient = |slice| ((hash3([x, z, slice], seed) >> 16) % 12) as u8;
        gradient(0) | (gradient(1) << 4)
    }

    let mut data = Vec::with_capacity((1 + CACHE_WIDTH * CACHE_WIDTH) as usize);
    data.push(CACHE_WIDTH);
    for z in -CELL_RADIUS..=CELL_RADIUS {
        for x in -CELL_RADIUS..=CELL_RADIUS {
            let [u, v, brush] = SEEDS.map(|seed| gradient_byte(x, z, seed));
            data.push(u32::from_le_bytes([u, v, brush, 0]));
        }
    }
    let mut cache = ShaderBuffer::new(data, RenderAssetUsages::RENDER_WORLD);
    cache.label = "coarse terrain paint gradients".into();
    cache
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_covers_the_terrain_and_packs_both_slices_for_each_seed() {
        let cache = gradient_cache();
        let (&width, cells) = cache.cast_slice::<u32>().unwrap().split_first().unwrap();
        let width = width as usize;
        let bias = (width / 2) as i32;
        assert_eq!(cells.len(), width * width);
        for scale in [2500.0, 3000.0] {
            let edge = APRON_SIZE_M / (2.0 * scale);
            assert!((-edge).floor() as i32 >= -bias);
            assert!((edge.floor() as i32) < bias);
        }
        for (x, z) in [(-bias, bias), (17, -23), (0, 0), (bias / 2, -bias / 2)] {
            let word = cells[(z + bias) as usize * width + (x + bias) as usize];
            for (byte, seed) in SEEDS.into_iter().enumerate() {
                for slice in 0..=1 {
                    let stored = (word >> (byte * 8 + slice * 4)) & 15;
                    let expected = (hash3([x, z, slice as i32], seed) >> 16) % 12;
                    assert_eq!(stored, expected, "({x}, {z}) seed {seed}, slice {slice}");
                }
            }
        }
    }
}
