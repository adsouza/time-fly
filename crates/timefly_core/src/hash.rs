//! Deterministic hashes that place and vary things. What each returns decides where things stand,
//! so changing one moves them.

/// A well-spread number from `n`.
pub fn mix(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
    n ^ (n >> 16)
}

/// The `k`th number from 0 to 1 of `seed`.
pub fn unit(seed: u32, k: u32) -> f64 {
    let mut h = seed.wrapping_add(k.wrapping_add(1).wrapping_mul(0x9e37_79b9));
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    f64::from(h ^ (h >> 16)) / f64::from(u32::MAX)
}

/// The `k`th number from 0 to 1 of `seed`, in single precision. Not [`unit`]'s number.
pub fn unit_f32(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9e37_79b9);
    for m in [0x2c1b_3c6d_u32, 0x297a_2d39] {
        h ^= h >> 15;
        h = h.wrapping_mul(m);
    }
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}
