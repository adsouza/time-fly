//! The fruit that grows low down in clearings and fields: pineapples, bananas, squash and melons.
//! The trees' fruit is the trees' own ([`crate::meshes`]).
mod pumpkin;
mod watermelon;

use crate::prelude::*;
use std::f32::consts::{PI, TAU};
use timefly_geom::{Builder, coloured_mesh, oval, taper};

pub use pumpkin::mesh as pumpkin;
pub use watermelon::mesh as watermelon;

fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

// A folded blade with a raised midrib, arching from the stem to a pointed tip.
fn blade(b: &mut Builder, base: Vec3, dir: Vec3, reach: f32, rise: f32, droop: f32, width: f32) {
    let side = dir.cross(Vec3::Y);
    let section = |i: usize| {
        let t = i as f32 / 6.;
        let mid = base + dir * (reach * t) + Vec3::Y * (rise * t - droop * t * t);
        let w = width * (0.08 + 0.92 * (PI * t).sin());
        let edge = mid - Vec3::Y * w * 0.34;
        [edge - side * w, mid, edge + side * w]
    };
    let mut prev = section(0);
    for i in 1..=6 {
        let next = section(i);
        b.add(
            &[prev[0], prev[1], prev[2], next[0], next[1], next[2]],
            &[[0, 1, 3], [1, 4, 3], [1, 2, 4], [2, 5, 4]],
        );
        prev = next;
    }
}

pub fn pineapple() -> Mesh {
    let [mut leaves, mut lime, mut gold, mut rind] = std::array::from_fn(|_| Builder::default());
    taper(&mut leaves, Vec3::ZERO, Vec3::Y * 0.57, 0.048, 0.025);
    for i in 0..24 {
        let f = i as f32 / 24.;
        blade(
            if i % 3 == 0 { &mut lime } else { &mut leaves },
            Vec3::Y * 0.03,
            radial(i as f32 * 2.4),
            0.68 - 0.49 * f,
            0.73 + 0.11 * f,
            0.63 - 0.42 * f,
            0.049,
        );
    }
    let centre = Vec3::Y * 0.696;
    oval(&mut rind, centre, Vec3::new(0.121, 0.182, 0.121));
    // Offset rows of raised golden diamonds around the amber fruit.
    for row in 0..7 {
        let y = (row as f32 - 3.) * 0.044;
        let r = 0.12 * (1. - (y / 0.19).powi(2)).sqrt();
        for i in 0..12 {
            let dir = radial((i as f32 + 0.5 * (row % 2) as f32) * TAU / 12.);
            let c = centre + dir * r + Vec3::Y * y;
            let side = dir.cross(Vec3::Y) * r * 0.255;
            let up = Vec3::Y * 0.039;
            gold.add(
                &[c + dir * 0.015, c + side, c + up, c - side, c - up],
                &[[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1]],
            );
        }
    }
    for i in 0..13 {
        let f = i as f32 / 13.;
        blade(
            &mut lime,
            Vec3::Y * 0.835,
            radial(i as f32 * 2.4),
            0.145 - 0.12 * f,
            0.19 + 0.17 * f,
            0.085,
            0.027,
        );
    }
    coloured_mesh([
        (leaves, [43, 110, 70]),
        (lime, [123, 169, 48]),
        (gold, [255, 186, 33]),
        (rind, [175, 85, 15]),
    ])
}

pub fn banana() -> Mesh {
    let [mut leaves, mut lime, mut stem, mut fruit, mut flower] =
        std::array::from_fn(|_| Builder::default());
    let top = Vec3::Y * 1.83;
    taper(&mut stem, Vec3::ZERO, top, 0.135, 0.072);
    for i in 0..9 {
        let dir = radial(i as f32 * 2.4);
        let f = i as f32 / 9.;
        let joint = top + dir * 0.29 + Vec3::Y * (0.06 + f * 0.27);
        taper(&mut lime, top - Vec3::Y * 0.08, joint, 0.037, 0.019);
        blade(
            if i % 3 == 0 { &mut lime } else { &mut leaves },
            joint,
            dir,
            1.38 - 0.91 * f,
            0.92 + f * 0.8,
            1.72 - 1.36 * f,
            0.225,
        );
    }
    let hook = Vec3::new(0.44, 1.91, 0.);
    taper(&mut stem, top, hook, 0.047, 0.029);
    taper(&mut stem, hook, hook - Vec3::Y * 0.87, 0.029, 0.016);
    for row in 0..4 {
        let root = hook - Vec3::Y * (0.26 + row as f32 * 0.126);
        for j in 0..8 {
            let dir = radial(j as f32 * TAU / 8. + row as f32 * 0.38);
            let bend = root + dir * 0.135 - Vec3::Y * 0.029;
            let tip = root + dir * 0.219 + Vec3::Y * 0.072;
            taper(&mut fruit, root + dir * 0.035, bend, 0.022, 0.039);
            taper(&mut fruit, bend, tip, 0.039, 0.016);
            taper(&mut stem, tip, tip + Vec3::Y * 0.017, 0.015, 0.008);
        }
    }
    let bud = hook - Vec3::Y * 0.88;
    oval(&mut flower, bud, Vec3::new(0.077, 0.104, 0.077));
    taper(&mut flower, bud, bud - Vec3::Y * 0.198, 0.077, 0.006);
    coloured_mesh([
        (leaves, [42, 134, 56]),
        (lime, [132, 183, 58]),
        (stem, [113, 117, 41]),
        (fruit, [255, 208, 39]),
        (flower, [160, 39, 80]),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fruit_meshes_have_colours_and_finite_geometry() {
        for mesh in [pineapple(), banana()] {
            assert_eq!(
                mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len(),
                mesh.count_vertices()
            );
            let p = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            assert!(p.iter().flatten().all(|c| c.is_finite()));
            assert!(p.iter().any(|v| v[1] > 1.) && p.iter().any(|v| v[1] <= 0.));
        }
    }
}
