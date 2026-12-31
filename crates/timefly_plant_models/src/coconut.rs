//! A coconut in its husk.

use crate::prelude::*;
use timefly_geom::{Builder, oval};

/// Half its height (m).
pub const RADIUS_M: f32 = 0.143;

/// The husk, about its middle.
pub fn mesh() -> Mesh {
    let mut b = Builder::default();
    oval(&mut b, Vec3::ZERO, Vec3::new(0.148, RADIUS_M, 0.144));
    for i in 0..6 {
        let radial = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_3) * Vec3::X;
        oval(&mut b, radial * 0.097, Vec3::new(0.057, 0.122, 0.057));
    }
    b.mesh()
}
