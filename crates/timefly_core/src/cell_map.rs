//! Hash maps keyed by whole numbers: grid cells, map vertices and survey ids.
//!
//! Placing a dense city tile looks cells up tens of millions of times, and the standard
//! library's hasher, which guards against keys chosen by an attacker, took most of that time.
//! These keys come from the game's own data, so [`CellHasher`] only mixes their bits well.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

pub type CellMap<K, V> = HashMap<K, V, BuildHasherDefault<CellHasher>>;
pub type CellSet<K> = HashSet<K, BuildHasherDefault<CellHasher>>;

/// Mixes whole numbers by a multiplication each (2^64 over the golden ratio, odd).
#[derive(Clone, Copy, Debug, Default)]
pub struct CellHasher(u64);

const MIX: u64 = 0x9E37_79B9_7F4A_7C15;

impl CellHasher {
    fn add(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(23) ^ v).wrapping_mul(MIX);
    }
}

impl Hasher for CellHasher {
    fn finish(&self) -> u64 {
        // The table reads the low bits for the bucket (32 of them on the web), and a product's
        // low bits know nothing of its factors' high ones.
        self.0 ^ (self.0 >> 32)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(u64::from(b));
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.add(u64::from(v));
    }
    fn write_u32(&mut self, v: u32) {
        self.add(u64::from(v));
    }
    fn write_u64(&mut self, v: u64) {
        self.add(v);
    }
    fn write_usize(&mut self, v: usize) {
        self.add(v as u64);
    }
    fn write_i32(&mut self, v: i32) {
        self.add(u64::from(v.cast_unsigned()));
    }
    fn write_i64(&mut self, v: i64) {
        self.add(v.cast_unsigned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    fn hash(key: impl Hash) -> u64 {
        let mut h = CellHasher::default();
        key.hash(&mut h);
        h.finish()
    }

    #[test]
    fn neighbouring_cells_spread_over_a_tables_buckets() {
        for scale in [1, 64, 1_000] {
            let mut buckets = vec![0_u32; 1 << 16];
            for x in -128..128 {
                for z in -128..128 {
                    buckets[(hash((x * scale, z * scale)) & 0xffff) as usize] += 1;
                }
            }
            // As many cells as buckets: a random spread leaves about 37% empty and rarely puts
            // more than eight in one.
            let empty = buckets.iter().filter(|&&n| n == 0).count();
            assert!(empty < (1 << 16) * 45 / 100, "{scale}: {empty} empty");
            assert!(buckets.iter().all(|&n| n <= 16), "{scale}");
        }
    }

    #[test]
    fn the_top_bits_of_a_32_bit_hash_vary_too() {
        // The table compares the hash's top seven bits before the keys (of 32 on the web).
        let tags: HashSet<u64> = (0..64)
            .flat_map(|x| (0..64).map(move |z| (hash((x, z)) & 0xffff_ffff) >> 25))
            .collect();
        assert_eq!(tags.len(), 128);
    }
}
