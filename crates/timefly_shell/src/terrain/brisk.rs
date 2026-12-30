//! Where the region's rivers run briskly, kept when the rest of their flow is freed with the
//! river texels after the upload: [`crate::water::stream`] asks before it draws a river's
//! splashes.

use timefly_core::region::grid::{Field, decode_river};
use timefly_core::terrain::taps;

/// A river texel flowing faster than this (m/s) is brisk.
pub const BRISK_FLOW_MPS: f32 = 0.35;

/// The inner field's brisk texels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BriskRivers {
    /// One bit per texel, set where a river runs faster than [`BRISK_FLOW_MPS`] (128 KiB at full
    /// size).
    bits: Vec<u64>,
    /// Those texels in order, and how each flows: toward region +x and +z (cm/s).
    flows: Vec<(u32, [i16; 2])>,
}

impl BriskRivers {
    /// Reads `field`'s river texels, so call it before they are freed.
    pub fn of(field: &Field) -> Self {
        let river = field.river();
        let mut bits = vec![0; river.len().div_ceil(64)];
        let mut flows = Vec::new();
        for (i, &texel) in river.iter().enumerate() {
            let [_, east, north, _] = decode_river(texel);
            if east.hypot(north) > BRISK_FLOW_MPS {
                bits[i / 64] |= 1 << (i % 64);
                // Region +z is south.
                flows.push((i as u32, [east, -north].map(|v| (100.0 * v) as i16)));
            }
        }
        flows.shrink_to_fit();
        Self { bits, flows }
    }

    /// Whether any texel that the water at local `(x, z)` is drawn from is brisk. `field` is the
    /// one this was read from.
    pub fn at(&self, field: &Field, x_m: f64, z_m: f64) -> bool {
        taps(field, x_m, z_m).0.iter().any(|&i| {
            self.bits
                .get(i / 64)
                .is_some_and(|word| word >> (i % 64) & 1 == 1)
        })
    }

    /// How the brisk texels round local `(x, z)` flow on the whole, toward region +x and +z (m/s);
    /// `None` where [`Self::at`] finds none. `field` is the one this was read from.
    pub fn flow_mps(&self, field: &Field, x_m: f64, z_m: f64) -> Option<[f32; 2]> {
        let near = taps(field, x_m, z_m).0;
        let flows = near.iter().filter_map(|&i| {
            let k = self.flows.binary_search_by_key(&(i as u32), |f| f.0).ok()?;
            Some(self.flows[k].1)
        });
        let (sum, n) = flows.fold(([0.0; 2], 0.0), |([x, z], n), [fx, fz]| {
            ([x + f32::from(fx), z + f32::from(fz)], n + 1.0)
        });
        (n > 0.0).then(|| sum.map(|v| v / (100.0 * n)))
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
        // Its flow too, north turned to region -z.
        let [x, z] = brisk.flow_mps(&field, 30.0, 30.0).unwrap();
        assert!((x - 0.9).abs() < 0.02 && (z - 1.2).abs() < 0.02, "{x} {z}");
        assert_eq!(brisk.flow_mps(&field, 0.0, 0.0), None);
        // A slow river is not brisk, and nor is dry land.
        assert!(!brisk.at(&field, -30.0, -30.0));
        assert!(!brisk.at(&field, 0.0, 0.0));
        // Read too late, or from no field, it holds nothing.
        assert!(!BriskRivers::of(&field).at(&field, 30.0, 30.0));
    }
}
