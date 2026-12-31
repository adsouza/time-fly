//! The Venus flytrap: its rosette of leaves, and one lobe of the traps that shut.

use crate::prelude::*;
use timefly_geom::{Builder, coloured_mesh, oval, taper};

/// Where the traps hinge, about the rosette's middle (m).
pub const HEADS: [Vec3; 3] = [
    Vec3::new(0., 0.236, -0.087),
    Vec3::new(-0.142, 0.132, 0.065),
    Vec3::new(0.137, 0.166, 0.073),
];

/// The leaves, and the stalks that hold the traps.
pub fn leaves() -> Mesh {
    let mut b = Builder::default();
    for i in 0..7 {
        let dir = Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 7.) * Vec3::X;
        let tip = dir * 0.137 + Vec3::Y * 0.042;
        taper(&mut b, Vec3::ZERO, tip, 0.009, 0.018);
        oval(&mut b, tip, Vec3::new(0.053, 0.014, 0.048));
    }
    for hinge in HEADS {
        let knee = hinge * Vec3::new(0.79, 0.36, 0.79);
        taper(&mut b, Vec3::ZERO, knee, 0.018, 0.014);
        taper(&mut b, knee, hinge, 0.014, 0.008);
        oval(&mut b, hinge, Vec3::new(0.014, 0.009, 0.014));
    }
    b.mesh()
}

/// Half an oval with a green lip, red inner face and interleaving marginal
/// spines. Bake colours into one mesh so each moving half needs one entity.
pub fn lobe() -> Mesh {
    let mut b = Builder::default();
    let rim = |t: f32| {
        let (s, c) = (std::f32::consts::PI * t).sin_cos();
        Vec3::new(0.073 * s, 0.009 * s, 0.088 * c)
    };
    let mut red = Builder::default();
    let mut teeth = Builder::default();
    for i in 0..16 {
        let a = rim(i as f32 / 16.);
        let z = rim((i + 1) as f32 / 16.);
        let inset = |p: Vec3| p * 0.86;
        b.add(&[a, z, inset(a), inset(z)], &[[0, 1, 2], [2, 1, 3]]);
        b.add(&[Vec3::new(0., -0.006, 0.), z, a], &[[0, 1, 2]]);
        red.add(&[Vec3::ZERO, inset(a), inset(z)], &[[0, 1, 2]]);
        if i % 2 == 0 {
            let p = rim((i as f32 + 0.5) / 16.);
            taper(
                &mut teeth,
                p,
                p + Vec3::new(0.014, 0.022, p.z * 0.12),
                0.0026,
                0.00045,
            );
        }
    }
    coloured_mesh([
        (b, [119, 182, 47]),
        (red, [202, 51, 54]),
        (teeth, [227, 226, 130]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coastal_range_and_coloured_lobes() {
        let mesh = lobe();
        assert!(mesh.count_vertices() > 200);
        assert_eq!(
            mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len(),
            mesh.count_vertices()
        );
    }
}
