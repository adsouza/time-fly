//! Where the region's rivers run briskly, kept when the rest of their flow is freed with the
//! river texels after the upload: [`crate::water::stream`] asks before it draws a river's
//! splashes.

use timefly_core::region::grid::{Field, decode_river};
use timefly_core::terrain::taps;

/// A river texel flowing faster than this (m/s) is brisk.
pub const BRISK_FLOW_MPS: f32 = 0.35;

/// One bit per texel of the inner field, set where a river runs faster than [`BRISK_FLOW_MPS`]
/// (128 KiB at full size).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BriskRivers(Vec<u64>);

impl BriskRivers {
    /// Reads `field`'s river texels, so call it before they are freed.
    pub fn of(field: &Field) -> Self {
        Self(
            field
                .river()
                .chunks(64)
                .map(|texels| {
                    texels.iter().enumerate().fold(0, |word, (bit, &texel)| {
                        let [_, east, north, _] = decode_river(texel);
                        word | u64::from(east.hypot(north) > BRISK_FLOW_MPS) << bit
                    })
                })
                .collect(),
        )
    }

    /// Whether any texel that the water at local `(x, z)` is drawn from is brisk. `field` is the
    /// one this was read from.
    pub fn at(&self, field: &Field, x_m: f64, z_m: f64) -> bool {
        taps(field, x_m, z_m).0.iter().any(|&i| {
            self.0
                .get(i / 64)
                .is_some_and(|word| word >> (i % 64) & 1 == 1)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::grid::encode_river;

    #[test]
    fn brisk_water_is_remembered_after_the_rivers_are_freed() {
        let mut field = Field::dry(9, 80.0, vec![4.0; 81], vec![[0; 4]; 81]);
        // Texel 70 is (row 7, column 7), at (30, 30) m; texel 10 is (1, 1), at (−30, −30) m.
        field.river_mut()[70] = encode_river(3.0, 0.9, -1.2, 0.0);
        field.river_mut()[10] = encode_river(3.0, 0.2, 0.2, 0.0);
        let brisk = BriskRivers::of(&field);
        field.free_rivers();
        assert!(brisk.at(&field, 30.0, 30.0));
        // Anywhere in the cells around it, as the water is interpolated, and no further.
        assert!(brisk.at(&field, 21.0, 38.0));
        assert!(!brisk.at(&field, 19.0, 30.0));
        // A slow river is not brisk, and nor is dry land.
        assert!(!brisk.at(&field, -30.0, -30.0));
        assert!(!brisk.at(&field, 0.0, 0.0));
        // Read too late, or from no field, it holds nothing.
        assert!(!BriskRivers::of(&field).at(&field, 30.0, 30.0));
    }
}
