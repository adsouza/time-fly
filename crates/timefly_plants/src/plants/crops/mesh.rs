//! Six shared meshes. Crossed ribbons give thin stems a silhouette from any
//! direction, with no textures or individual stalk transforms.
use super::{
    Crop::{self, *},
    LENGTH,
};
use crate::plants::{PlantPart, material::plant_vertex_colour};
use bevy::prelude::*;
use timefly_landmarks::geometry::Builder;

fn stem(b: &mut Builder, a: Vec3, end: Vec3, w: f32) {
    for d in [Vec3::X * w, Vec3::Z * w] {
        b.add(&[a - d, a + d, end + d, end - d], &[[0, 1, 2], [0, 2, 3]]);
    }
}

fn blade(b: &mut Builder, a: Vec3, dir: Vec3, reach: f32, rise: f32, width: f32) {
    let mid = a + dir * reach * 0.53 + Vec3::Y * rise;
    let tip = a + dir * reach + Vec3::Y * (rise - reach * 0.48);
    let w = dir.cross(Vec3::Y) * width;
    b.add(&[a, mid - w, mid + w, tip], &[[0, 1, 2], [1, 3, 2]]);
}

// Pointed grain heads and ears with four contrasting facets.
fn ear(b: &mut Builder, a: Vec3, end: Vec3, r: f32) {
    let m = a.lerp(end, 0.45);
    let x = Vec3::X * r;
    let z = (end - a).normalize().cross(Vec3::X) * r;
    b.add(
        &[a, m + x, m + z, m - x, m - z, end],
        &[
            [0, 1, 2],
            [0, 2, 3],
            [0, 3, 4],
            [0, 4, 1],
            [5, 2, 1],
            [5, 3, 2],
            [5, 4, 3],
            [5, 1, 4],
        ],
    );
}

// Raised bands of kernels taper to a blunt tip above the open husk.
fn cob(b: &mut Builder, base: Vec3, tip: Vec3) {
    let axis = (tip - base).normalize();
    let u = axis.cross(Vec3::X).normalize();
    let v = axis.cross(u);
    let ring = |t: f32, r: f32| {
        std::array::from_fn::<_, 6, _>(|i| {
            let a = i as f32 * std::f32::consts::TAU / 6.;
            base.lerp(tip, t) + (u * a.cos() + v * a.sin()) * r
        })
    };
    let mut last = ring(0., 0.047);
    for i in 1..=10 {
        let t = i as f32 / 10.;
        let next = ring(
            t,
            (0.062 - 0.029 * t * t) * if i % 2 == 0 { 0.88 } else { 1. },
        );
        for j in 0..6 {
            let k = (j + 1) % 6;
            b.add(
                &[last[j], last[k], next[k], next[j]],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
        last = next;
    }
    for j in 0..6 {
        b.add(
            &[last[j], last[(j + 1) % 6], tip + axis * 0.012],
            &[[0, 1, 2]],
        );
    }
}

pub(super) fn row(crop: Crop, ripe: bool) -> Mesh {
    let [mut stalk, mut leaf, mut grain] = std::array::from_fn(|_| Builder::default());
    let (count, height, width) = match crop {
        Corn => (9, 1.92, 0.021),
        Wheat => (32, 0.89, 0.007),
        Rice => (22, 0.84, 0.008),
    };
    for i in 0..count {
        let t = i as f32;
        let root = Vec3::new(
            ((t + 0.5) / count as f32 - 0.5) * LENGTH,
            0.,
            (t * 2.78).sin() * 0.1,
        );
        let h = height * (0.95 + 0.09 * (t * 3.81).cos()) * if ripe { 1. } else { 0.65 };
        let dir = Vec3::new((t * 2.4).cos(), 0., (t * 2.4).sin());
        let top = root + Vec3::Y * h + dir * 0.065;
        stem(&mut stalk, root, top, width);
        match crop {
            Corn => {
                for j in 0..8 {
                    let a = t * 2.4 + j as f32 * 3.4;
                    blade(
                        &mut leaf,
                        root.lerp(top, 0.12 + j as f32 * 0.1),
                        Vec3::new(a.cos(), 0., a.sin()),
                        0.53,
                        0.31,
                        0.079,
                    );
                }
                let base = root.lerp(top, 0.51);
                let end = base + dir * 0.13 + Vec3::Y * 0.3;
                ear(
                    &mut leaf,
                    base,
                    base.lerp(end, if ripe { 0.7 } else { 1. }),
                    0.079,
                );
                if ripe {
                    cob(
                        &mut grain,
                        base.lerp(end, 0.36),
                        end + dir * 0.026 + Vec3::Y * 0.054,
                    );
                    for sign in [-1., 1.] {
                        blade(
                            &mut leaf,
                            base,
                            dir.cross(Vec3::Y) * sign + dir * 0.5,
                            0.125,
                            0.21,
                            0.041,
                        );
                    }
                }
                for j in -2..=2 {
                    stem(
                        &mut grain,
                        top,
                        top + dir * (j as f32 * 0.059) + Vec3::Y * (0.24 - 0.04 * (j as f32).abs()),
                        0.008,
                    );
                }
            }
            Wheat => {
                for j in 0..3 {
                    blade(
                        &mut leaf,
                        root.lerp(top, 0.2 + j as f32 * 0.22),
                        if j == 1 { dir } else { -dir },
                        0.21,
                        0.21,
                        0.022,
                    );
                }
                let end = top + Vec3::Y * 0.17 + dir * 0.036;
                ear(&mut grain, top, end, 0.032);
                for s in [-1., 1.] {
                    let start = top.lerp(end, 0.45);
                    grain.add(
                        &[
                            start,
                            start + dir * s * 0.026,
                            end + dir * s * 0.044 + Vec3::Y * 0.055,
                        ],
                        &[[0, 1, 2]],
                    );
                }
            }
            Rice => {
                for j in 0..5 {
                    let a = t + j as f32 * 2.4;
                    blade(
                        &mut leaf,
                        root,
                        Vec3::new(a.cos(), 0., a.sin()),
                        0.34,
                        h * (0.53 + j as f32 * 0.088),
                        0.027,
                    );
                }
                let bend = top + dir * 0.12 + Vec3::Y * 0.065;
                stem(&mut stalk, top, bend, 0.006);
                for j in -1..=1 {
                    let tip = bend + dir * 0.14 + dir.cross(Vec3::Y) * (j as f32 * 0.06)
                        - Vec3::Y * (0.12 + 0.045 * j as f32);
                    ear(&mut grain, bend, tip, 0.019);
                }
            }
        }
    }
    let colours = match (crop, ripe) {
        (_, false) => [[87, 147, 44], [109, 171, 52], [151, 190, 65]],
        (Corn, true) => [[112, 141, 47], [67, 131, 39], [255, 193, 46]],
        (Wheat, true) => [[198, 144, 54], [210, 171, 72], [255, 210, 105]],
        (Rice, true) => [[115, 151, 42], [78, 143, 43], [231, 190, 87]],
    };
    let mut parts = [stalk, leaf, grain]
        .into_iter()
        .zip(colours)
        .map(|(b, [r, g, blue])| {
            let mut m = b.mesh();
            let c = Color::srgb_u8(r, g, blue).to_linear();
            let positions = m
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let data: Vec<_> = positions
                .iter()
                .map(|p| {
                    let mut attr =
                        plant_vertex_colour(PlantPart::Crop, p[1] / height.sqrt(), false);
                    attr[3] = c.blue;
                    attr
                })
                .collect();
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
            m.insert_attribute(
                Mesh::ATTRIBUTE_UV_0,
                vec![[c.red, c.green]; m.count_vertices()],
            );
            m
        });
    let mut mesh = parts.next().unwrap();
    for part in parts {
        mesh.merge(&part).unwrap();
    }
    mesh
}
