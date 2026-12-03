//! The field parcels the terrain paint lays out (M5 plan, Task 9), written twice: here and in
//! `assets/shaders/terrain.wesl` (`fields_at`), so the trees can stay off the farmed ones.
//!
//! - **Blocks.** The ground is cut into blocks about [`PARCEL_BLOCK_M`] across, their edges
//!   bent by low gradient noise ([`BLOCK_WARP_M`] over [`BLOCK_WARP_SCALE_M`]) so they wander as
//!   lanes do rather than running dead straight across the region.
//! - **Parcels.** Each block turns its own way and cuts strips about [`PARCEL_M`] long and wide,
//!   scaled 0.75 to 1.25 by the block's hash.
//! - **Which are farmed.** A parcel's own hash `h` in [0, 1): crop below the cropland share,
//!   pasture below cropland plus pasture, left wild above.
//!
//! Both copies use only `f32` arithmetic and [`hash3`]/[`gradient_noise3`], so they agree but
//! for points within float rounding of a parcel or block edge (the GPU's sine and cosine differ
//! from Rust's in the last bits).

use crate::worldgen::noise::{gradient_noise3, hash3};

/// A parcel's nominal length and width (m).
pub const PARCEL_M: [f32; 2] = [150.0, 55.0];
/// A block of parcels sharing one orientation (m).
pub const PARCEL_BLOCK_M: f32 = 700.0;
/// How far the block edges wander (m).
pub const BLOCK_WARP_M: f32 = 110.0;
/// The scale of the block edges' wander (m).
pub const BLOCK_WARP_SCALE_M: f32 = 1_900.0;
/// The share of crop and pasture together below which nothing is farmed.
pub const MIN_FARMED: f32 = 0.002;

/// The hash seeds, as the shader has them.
pub const SEED_WARP: [u32; 2] = [0x51a7e1, 0x51a7e2];
pub const SEED_ANGLE: u32 = 0x51a7e3;
pub const SEED_SIZE: u32 = 0x51a7e5;
pub const SEED_FARMED: u32 = 0x51a7e7;

/// A unit hash of a block or parcel, in [0, 1): `terrain.wesl`'s `unit_hash`.
pub fn unit_hash(cell: [i32; 2], seed: u32) -> f32 {
    (hash3([cell[0], cell[1], 0], seed) >> 8) as f32 / 16_777_216.0
}

/// Gradient noise at region-local `xz` on a `scale_m` lattice: `terrain.wesl`'s `brush`.
pub fn brush(xz: [f32; 2], scale_m: f32, seed: u32) -> f32 {
    let q = [xz[0] / scale_m, xz[1] / scale_m];
    let c = [q[0].floor(), q[1].floor()];
    gradient_noise3(
        [c[0] as i32, c[1] as i32, 0],
        [q[0] - c[0], q[1] - c[1], 0.37],
        seed,
    )
}

/// The block's coordinates: where `xz` falls on the warped block lattice, in blocks.
pub fn block_coords(xz: [f32; 2]) -> [f32; 2] {
    let w = [
        BLOCK_WARP_M * brush(xz, BLOCK_WARP_SCALE_M, SEED_WARP[0]),
        BLOCK_WARP_M * brush(xz, BLOCK_WARP_SCALE_M, SEED_WARP[1]),
    ];
    [
        (xz[0] + w[0]) / PARCEL_BLOCK_M,
        (xz[1] + w[1]) / PARCEL_BLOCK_M,
    ]
}

/// The parcel under region-local `xz` (m): its block, its cell in the block's turned frame and
/// its hash.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Parcel {
    pub block: [i32; 2],
    pub cell: [i32; 2],
    /// The parcel's hash, in [0, 1), against the crop and pasture shares.
    pub h: f32,
}

/// The parcel under region-local `xz` (m).
pub fn parcel_at(xz: [f32; 2]) -> Parcel {
    let b = block_coords(xz);
    let block = [b[0].floor() as i32, b[1].floor() as i32];
    let angle = unit_hash(block, SEED_ANGLE) * std::f32::consts::PI;
    let axis = [angle.cos(), angle.sin()];
    let q = [
        xz[0] * axis[0] + xz[1] * axis[1],
        xz[0] * -axis[1] + xz[1] * axis[0],
    ];
    let scale = 0.75 + 0.5 * unit_hash(block, SEED_SIZE);
    let size = [PARCEL_M[0] * scale, PARCEL_M[1] * scale];
    let cell = [
        (q[0] / size[0]).floor() as i32,
        (q[1] / size[1]).floor() as i32,
    ];
    let keyed = [
        cell[0].wrapping_add(block[0].wrapping_mul(4096)),
        cell[1].wrapping_add(block[1].wrapping_mul(4096)),
    ];
    Parcel {
        block,
        cell,
        h: unit_hash(keyed, SEED_FARMED),
    }
}

/// Whether the parcel under region-local `xz` (m) is farmed (crop or pasture) where the land-use
/// shares are `crop` and `pasture`.
pub fn farmed(xz: [f32; 2], crop: f32, pasture: f32) -> bool {
    crop + pasture > MIN_FARMED && parcel_at(xz).h < crop + pasture
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over many parcels, the farmed share follows crop plus pasture.
    #[test]
    fn the_farmed_share_follows_the_land_use() {
        for share in [0.0, 0.1, 0.5, 0.9, 1.0] {
            let n = 200;
            let mut hits = 0;
            for i in 0..n {
                for j in 0..n {
                    let xz = [i as f32 * 97.0 - 9_000.0, j as f32 * 89.0 - 9_000.0];
                    hits += usize::from(farmed(xz, share * 0.6, share * 0.4));
                }
            }
            let got = hits as f32 / (n * n) as f32;
            assert!((got - share).abs() < 0.04, "{share}: {got}");
        }
    }

    /// Block edges wander: along a straight line across the region, the block index changes at
    /// points that are not all on the unwarped lattice.
    #[test]
    fn block_edges_wander() {
        let mut offsets = Vec::new();
        for k in 0..40 {
            let z = k as f32 * 450.0 - 9_000.0;
            let mut last = parcel_at([-350.0, z]).block[0];
            for step in 1..700 {
                let x = -350.0 + step as f32;
                let b = parcel_at([x, z]).block[0];
                if b != last {
                    offsets.push(x);
                    break;
                }
                last = b;
            }
        }
        let spread = offsets.iter().cloned().fold(f32::MIN, f32::max)
            - offsets.iter().cloned().fold(f32::MAX, f32::min);
        assert!(offsets.len() == 40 && spread > 60.0, "{offsets:?}");
    }

    /// The shader's copy has the same constants and seeds.
    #[test]
    fn the_shader_lays_out_the_same_parcels() {
        let wesl = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        let has = |s: String| assert!(wesl.contains(&s), "terrain.wesl lacks `{s}`");
        has(format!(
            "const PARCEL_M = vec2<f32>({:.1}, {:.1});",
            PARCEL_M[0], PARCEL_M[1]
        ));
        has(format!("const PARCEL_BLOCK_M: f32 = {PARCEL_BLOCK_M:.1};"));
        has(format!("const BLOCK_WARP_M: f32 = {BLOCK_WARP_M:.1};"));
        has(format!(
            "const BLOCK_WARP_SCALE_M: f32 = {BLOCK_WARP_SCALE_M:.1};"
        ));
        has(format!("lu.x + lu.y > {MIN_FARMED}"));
        has(format!("crop + pasture <= {MIN_FARMED}"));
        for (seed, what) in [
            (SEED_WARP[0], "BLOCK_WARP_SCALE_M"),
            (SEED_WARP[1], "BLOCK_WARP_SCALE_M"),
            (SEED_ANGLE, "unit_hash(block"),
            (SEED_SIZE, "unit_hash(block"),
            (SEED_FARMED, "unit_hash(parcel + block * 4096"),
        ] {
            has(format!("{what}, {seed:#x}u)"));
        }
    }

    /// The unit hash stays in [0, 1).
    #[test]
    fn unit_hash_is_a_unit() {
        for i in -50..50 {
            let h = unit_hash([i * 7919, -i * 104_729], SEED_FARMED);
            assert!((0.0..1.0).contains(&h));
        }
    }
}
