//! What lies on a beach: shells and pebbles here, [`castles`] of sand, and the [`things`] that
//! those who bathe there bring along.

pub mod castles;
pub mod things;
pub mod volleyball;

use crate::prelude::*;
use timefly_geom::{Builder, oval, taper};

/// The pebbles in a patch, and its half-width (m): a little over half a cell, so patches meet.
const PEBBLE_COUNT: i32 = 110;
const PEBBLE_REACH_M: f32 = 1.7;

/// A shell: a ribbed fan, with the narrow hinge just buried in the sand.
pub fn shell() -> Builder {
    let mut b = Builder::default();
    oval(
        &mut b,
        Vec3::new(0., 0.005, 0.01),
        Vec3::new(0.064, 0.023, 0.052),
    );
    for i in -5..=5 {
        let a = i as f32 * 0.19;
        taper(
            &mut b,
            Vec3::new(0., 0.012, -0.044),
            Vec3::new(a.sin() * 0.088, 0.018, a.cos() * 0.105 - 0.044),
            0.005,
            0.011,
        );
    }
    b
}

/// One tone's share of a patch of pebbles: rounded, flattened stones 6 to 26 cm long, small ones
/// the most, bedded shallowly enough to show over the ground's own unevenness.
pub fn pebbles(tone: i32) -> Builder {
    let mut b = Builder::default();
    for i in (tone..PEBBLE_COUNT).step_by(3) {
        let mut random = cell_random(IVec2::new(i, 0x5b1e));
        let mut unit = || random() as f32;
        let half = 0.03 + 0.1 * unit() * unit();
        let at = |u: f32| (2.0 * u - 1.0) * PEBBLE_REACH_M;
        let radii = Vec3::new(
            half,
            half * (0.45 + 0.25 * unit()),
            half * (0.6 + 0.4 * unit()),
        );
        let centre = Vec3::new(at(unit()), radii.y * 0.6, at(unit()));
        oval(&mut b, centre, radii);
    }
    b
}

/// Cell `c`'s stream of uniform numbers in 0..1.
pub fn cell_random(c: IVec2) -> impl FnMut() -> f64 {
    let mut seed = (c.x as u32).wrapping_mul(0x9e3779b9) ^ (c.y as u32).wrapping_mul(0x85ebca6b);
    move || {
        seed = seed.wrapping_add(0x9e3779b9);
        let mut n = seed;
        n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
        n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
        f64::from(n ^ (n >> 16)) / 4294967296.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_of_pebbles_lies_low_and_within_its_reach() {
        let patches = [0, 1, 2].map(pebbles);
        for p in patches.iter().flat_map(|b| b.positions()) {
            assert!(p.x.abs() < PEBBLE_REACH_M + 0.14 && p.z.abs() < PEBBLE_REACH_M + 0.14);
            assert!((-0.05..0.16).contains(&p.y), "{p}");
        }
    }
}
