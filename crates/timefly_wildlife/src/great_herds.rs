//! A great herd seen from afar ([`timefly_core::fauna::great_herds`]): bison of a few dozen
//! triangles, many of them in one mesh. Near by the full models stand in the same places.

use bevy_math::prelude::*;
use bevy_math::{DVec2, DVec3};
use bevy_mesh::{Indices, Mesh, VertexAttributeValues};
use timefly_core::fauna::paddocks::Penned;
use timefly_geom::{Builder, coloured_mesh};

/// The hindquarters' short coat, the shaggy forequarters and head, and the horns.
pub const COAT: [u8; 3] = [81, 57, 38];
const WOOL: [u8; 3] = [50, 36, 26];
const HORN: [u8; 3] = [92, 84, 72];

/// How simply an animal is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// A body with a hump, a hanging head with its horns, and four legs.
    Shape,
    /// The outline alone: hump, head and the legs' two pairs.
    Outline,
    /// A hump on the grass, half as large again and for every second animal, so that the herd
    /// keeps its weight where one of them is less than a pixel.
    Speck,
}

/// A tube round the sections `[x, middle height, half height, half width]`, closed at both ends.
fn hull(b: &mut Builder, sections: &[[f32; 4]], sides: usize) {
    let ring = |[x, y, up, wide]: [f32; 4]| {
        (0..sides).map(move |k| {
            let turn = std::f32::consts::TAU * (k as f32 + 0.5) / sides as f32;
            Vec3::new(x, y + up * turn.cos(), wide * turn.sin())
        })
    };
    let points: Vec<Vec3> = sections.iter().flat_map(|s| ring(*s)).collect();
    let mut faces = Vec::new();
    for s in 0..sections.len() - 1 {
        for k in 0..sides {
            let next = (k + 1) % sides;
            let [a, d] = [s * sides + k, s * sides + next];
            let [e, f] = [a + sides, d + sides];
            faces.extend([[a, d, e], [d, f, e]]);
        }
    }
    let last = (sections.len() - 1) * sides;
    for k in 1..sides - 1 {
        faces.push([0, k + 1, k]);
        faces.push([last, last + k, last + k + 1]);
    }
    b.add(&points, &faces);
}

/// A bison facing +x with its feet on y = 0, of the full model's size.
pub fn bison(detail: Detail) -> Mesh {
    let (mut coat, mut wool, mut horn) =
        (Builder::default(), Builder::default(), Builder::default());
    match detail {
        Detail::Shape => {
            hull(
                &mut coat,
                &[
                    [-1.52, 1.34, 0.3, 0.26],
                    [-0.95, 1.36, 0.63, 0.56],
                    [0.1, 1.4, 0.74, 0.62],
                ],
                6,
            );
            hull(
                &mut wool,
                &[
                    [-0.1, 1.42, 0.78, 0.66],
                    [0.55, 1.52, 0.93, 0.74],
                    [1.25, 1.3, 0.6, 0.5],
                ],
                6,
            );
            hull(
                &mut wool,
                &[[1.1, 1.16, 0.46, 0.38], [2.15, 0.72, 0.22, 0.2]],
                5,
            );
            for (x, builder) in [(-0.91, &mut coat), (0.79, &mut wool)] {
                for z in [-0.38, 0.38] {
                    let leg = Vec3::new(0.24, 1.1, 0.2);
                    builder.cuboid(Vec3::new(x, 0.45, z), leg, Quat::IDENTITY);
                }
            }
            for side in [-1.0, 1.0] {
                horn.prism(
                    Vec3::new(1.52, 1.3, 0.36 * side),
                    Vec3::new(1.82, 1.72, 0.55 * side),
                    0.05,
                );
            }
        }
        Detail::Speck => hull(
            &mut wool,
            &[[-1.4, 0.75, 1.2, 0.75], [1.4, 0.8, 1.7, 0.8]],
            3,
        ),
        Detail::Outline => {
            hull(
                &mut coat,
                &[[-1.5, 1.3, 0.5, 0.45], [0.1, 1.4, 0.72, 0.62]],
                4,
            );
            hull(
                &mut wool,
                &[[0.1, 1.5, 0.92, 0.72], [2.05, 0.82, 0.3, 0.26]],
                4,
            );
            // The legs run on into the ground, which is drawn more simply too from afar.
            for (x, builder) in [(-0.91, &mut coat), (0.79, &mut wool)] {
                let legs = Vec3::new(0.3, 1.5, 0.8);
                builder.cuboid(Vec3::new(x, 0.15, 0.0), legs, Quat::IDENTITY);
            }
        }
    }
    if horn.is_empty() {
        coloured_mesh([(coat, COAT), (wool, WOOL)])
    } else {
        coloured_mesh([(coat, COAT), (wool, WOOL), (horn, HORN)])
    }
}

/// The corners of [`bison`], ready to be set down many times.
#[derive(Clone, Debug)]
pub struct Stamp {
    detail: Detail,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    colours: Vec<[f32; 4]>,
}

impl Stamp {
    pub fn new(detail: Detail) -> Stamp {
        let mut mesh = bison(detail);
        if mesh.indices().is_some() {
            mesh.duplicate_vertices();
        }
        let three = |a| match mesh.attribute(a) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|&p| Vec3::from(p)).collect(),
            _ => Vec::new(),
        };
        let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(v)) => v.clone(),
            _ => Vec::new(),
        };
        Stamp {
            detail,
            positions: three(Mesh::ATTRIBUTE_POSITION),
            normals: three(Mesh::ATTRIBUTE_NORMAL),
            colours,
        }
    }

    /// The triangles of one animal.
    pub fn triangles(&self) -> usize {
        self.positions.len() / 3
    }

    /// The `animals` in one mesh about `origin` (region-local m), or `None` without any.
    pub fn herd(&self, animals: &[Penned], origin: DVec3) -> Option<Mesh> {
        let (step, scale) = match self.detail {
            Detail::Speck => (2, 1.5),
            _ => (1, 1.0),
        };
        let shown = animals.iter().step_by(step);
        let corners = shown.len() * self.positions.len();
        if corners == 0 {
            return None;
        }
        let mut positions: Vec<[f32; 3]> = Vec::with_capacity(corners);
        let mut normals: Vec<[f32; 3]> = Vec::with_capacity(corners);
        let mut colours: Vec<[f32; 4]> = Vec::with_capacity(corners);
        for animal in shown {
            let at = (animal.at - origin).as_vec3();
            let turn = Quat::from_rotation_y(animal.yaw);
            // Some darker, some paler.
            let shade = 0.85 + 0.3 * (animal.seed % 64) as f32 / 63.0;
            positions.extend((self.positions.iter()).map(|p| (at + turn * *p * scale).to_array()));
            normals.extend(self.normals.iter().map(|n| (turn * *n).to_array()));
            colours.extend(
                (self.colours.iter()).map(|c| [c[0] * shade, c[1] * shade, c[2] * shade, 1.0]),
            );
        }
        let mut mesh = timefly_geom::painted_mesh(positions, normals, colours);
        mesh.insert_indices(Indices::U32((0..corners as u32).collect()));
        Some(mesh)
    }
}

/// The side (m) of the squares a band is split into close by, so that each gives way to the full
/// models about when its own animals do.
pub const PIECE_M: f64 = 40.0;

/// The `animals` by the square they stand in, with each square's middle on their ground.
pub fn pieces(animals: &[Penned]) -> Vec<(DVec3, Vec<Penned>)> {
    let mut squares: std::collections::BTreeMap<[i64; 2], Vec<Penned>> = Default::default();
    for a in animals {
        let square = [a.at.x, a.at.z].map(|v| (v / PIECE_M).floor() as i64);
        squares.entry(square).or_default().push(*a);
    }
    squares
        .into_iter()
        .map(|([i, j], held)| {
            let middle = (DVec2::new(i as f64, j as f64) + 0.5) * PIECE_M;
            let height = held.iter().map(|a| a.at.y).sum::<f64>() / held.len() as f64;
            (DVec3::new(middle.x, height, middle.y), held)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cenozoic;
    use timefly_core::fauna::cenozoic::Species;

    fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no corners");
        };
        p.iter()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), &p| {
                (lo.min(p.into()), hi.max(p.into()))
            })
    }

    fn animal(x: f64, z: f64, yaw: f32, seed: u32) -> Penned {
        Penned {
            animal: Species::Bison,
            at: DVec3::new(x, 500.0, z),
            yaw,
            seed,
        }
    }

    #[test]
    fn the_simple_bison_fill_the_full_models_outline() {
        let full = cenozoic::model(Species::Bison);
        let (lo, hi) = (full.iter())
            .map(|(p, _)| bounds(&p.0))
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), (a, b)| {
                (lo.min(a), hi.max(b))
            });
        for (detail, most) in [(Detail::Shape, 180), (Detail::Outline, 56)] {
            let stamp = Stamp::new(detail);
            assert!(
                stamp.triangles() <= most,
                "{detail:?} {}",
                stamp.triangles()
            );
            let (a, b) = bounds(&bison(detail));
            assert!((hi.y - b.y).abs() < 0.35, "{detail:?} {} {}", hi.y, b.y);
            assert!((b.x - hi.x).abs() < 0.35 && (a.x - lo.x).abs() < 0.35);
            assert!(b.z - a.z <= hi.z - lo.z + 0.1);
        }
    }

    #[test]
    fn every_face_of_the_simple_bison_looks_out() {
        for detail in [Detail::Shape, Detail::Outline] {
            // A closed skin wound outward holds a positive volume.
            let s = Stamp::new(detail);
            let volume: f32 = (s.positions.chunks(3))
                .map(|t| t[0].dot(t[1].cross(t[2])) / 6.0)
                .sum();
            assert!((1.5..6.0).contains(&volume), "{detail:?} {volume}");
        }
    }

    #[test]
    fn a_herds_mesh_stands_each_animal_in_its_place() {
        let stamp = Stamp::new(Detail::Shape);
        let origin = DVec3::new(100.0, 498.0, 0.0);
        assert!(stamp.herd(&[], origin).is_none());
        let two = [animal(90.0, 5.0, 0.0, 1), animal(120.0, -8.0, 1.6, 2)];
        let mesh = stamp.herd(&two, origin).unwrap();
        assert_eq!(mesh.count_vertices(), 2 * 3 * stamp.triangles());
        let (lo, hi) = bounds(&mesh);
        assert!((-12.0..-11.0).contains(&lo.x) && (20.0..22.0).contains(&hi.x));
        assert!((1.8..2.2).contains(&lo.y), "{lo}");
        // From far off every second one is left out, and the rest are larger.
        let speck = Stamp::new(Detail::Speck);
        let far = speck.herd(&two, origin).unwrap();
        assert_eq!(far.count_vertices(), 3 * speck.triangles());
    }

    #[test]
    fn a_band_falls_into_squares_that_hold_it_all() {
        let all: Vec<_> = (0..100)
            .map(|i| animal(f64::from(i) * 3.7 - 90.0, f64::from(i % 9) * 11.0, 0.0, i))
            .collect();
        let pieces = pieces(&all);
        assert_eq!(pieces.iter().map(|(_, a)| a.len()).sum::<usize>(), 100);
        for (middle, held) in &pieces {
            for a in held {
                let off = (a.at - *middle).abs();
                assert!(off.x <= PIECE_M / 2.0 && off.z <= PIECE_M / 2.0);
            }
        }
    }
}
