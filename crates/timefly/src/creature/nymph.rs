//! The nymph's mesh (nymph mode): what the dragonfly is under the water. It shares the
//! dragonfly's axes, length and vertex layout (`super::mesh`), so the same pose and shader draw
//! it, and has none of its wings: a broad head between two bulging eyes, a stout thorax with the
//! short pads the wings will grow from lying back over it, a wide flattened abdomen that tapers
//! to five spines, and six sprawling legs.

use bevy::prelude::*;

use super::mesh::{Part, limb};

/// The abdomen's segments.
pub const NYMPH_SEGMENTS: usize = 10;
/// Where the abdomen begins (model `z`) and where its last segment ends, before the spines.
const ABDOMEN_Z: [f32; 2] = [-0.15, 0.41];
/// The spines reach the tail's tip here.
const TAIL_Z: f32 = 0.5;
/// Sides of each trunk ring.
const SIDES: u32 = 12;
/// The head and thorax, front to back: `(z, half its width, half its height)`.
const FRONT: [(f32, f32, f32); 11] = [
    (-0.500, 0.020, 0.010),
    (-0.490, 0.045, 0.026),
    (-0.455, 0.066, 0.038),
    (-0.415, 0.064, 0.040),
    (-0.390, 0.042, 0.032),
    (-0.375, 0.046, 0.036),
    (-0.350, 0.060, 0.046),
    (-0.325, 0.056, 0.046),
    (-0.290, 0.078, 0.062),
    (-0.220, 0.082, 0.066),
    (-0.165, 0.074, 0.056),
];
/// The eyes: the right one's centre (the left mirrors it) and radii.
const EYE: (Vec3, Vec3) = (
    Vec3::new(0.062, 0.012, -0.452),
    Vec3::new(0.026, 0.030, 0.036),
);
/// The wing pads, inner and outer (the right ones): their centre and radii, thin leaves lying
/// back over the abdomen's start.
const PADS: [(Vec3, Vec3); 2] = [
    (
        Vec3::new(0.026, 0.056, -0.130),
        Vec3::new(0.024, 0.010, 0.120),
    ),
    (
        Vec3::new(0.062, 0.044, -0.115),
        Vec3::new(0.022, 0.010, 0.115),
    ),
];
/// The legs (the right ones), front to back: hip, knee and foot, held out to the sides.
const LEGS: [[Vec3; 3]; 3] = [
    [
        Vec3::new(0.045, -0.030, -0.345),
        Vec3::new(0.150, 0.010, -0.420),
        Vec3::new(0.215, -0.090, -0.505),
    ],
    [
        Vec3::new(0.060, -0.040, -0.280),
        Vec3::new(0.190, 0.015, -0.270),
        Vec3::new(0.290, -0.100, -0.285),
    ],
    [
        Vec3::new(0.060, -0.040, -0.215),
        Vec3::new(0.200, 0.020, -0.120),
        Vec3::new(0.300, -0.100, 0.000),
    ],
];
const LEG_RADII: [f32; 3] = [0.013, 0.009, 0.004];
/// The spines at the tail (the right half): where each ends across and up. The middle one stands
/// alone.
const SPINES: [Vec2; 3] = [
    Vec2::new(0.0, 0.016),
    Vec2::new(0.020, 0.004),
    Vec2::new(0.012, -0.012),
];

/// Linear RGB: the mottled olive and brown of a pond's bottom.
const OLIVE: Vec3 = Vec3::new(0.115, 0.105, 0.035);
const BROWN: Vec3 = Vec3::new(0.055, 0.036, 0.014);
const EYE_COLOUR: Vec3 = Vec3::new(0.030, 0.022, 0.012);

/// Half the abdomen's width and height at `t` along it (0 to 1): widest past the middle.
fn abdomen_at(t: f32) -> Vec2 {
    let swell = (std::f32::consts::PI * (0.22 + 0.70 * t)).sin();
    Vec2::new(0.112 * swell, 0.058 * swell)
}

/// The trunk's rings, head to tail: `(z, half width, half height, colour)`.
fn rings() -> Vec<(f32, Vec2, Vec3)> {
    let mut rings: Vec<(f32, Vec2, Vec3)> = FRONT
        .iter()
        .enumerate()
        .map(|(i, &(z, w, h))| {
            let colour = if i % 3 == 1 { BROWN } else { OLIVE };
            (z, Vec2::new(w, h), colour)
        })
        .collect();
    let [from, to] = ABDOMEN_Z;
    let len = (to - from) / NYMPH_SEGMENTS as f32;
    for i in 0..NYMPH_SEGMENTS {
        let at = |share: f32| (i as f32 + share) / NYMPH_SEGMENTS as f32;
        let z = |share: f32| from + (i as f32 + share) * len;
        // A dark seam, the segment, and its hind edge a little proud of the next seam.
        rings.push((z(0.0), 0.93 * abdomen_at(at(0.0)), BROWN * 0.5));
        rings.push((z(0.2), abdomen_at(at(0.2)), OLIVE));
        rings.push((z(0.9), 1.02 * abdomen_at(at(0.9)), OLIVE.lerp(BROWN, 0.7)));
    }
    rings.push((to, 0.8 * abdomen_at(1.0), BROWN * 0.5));
    rings
}

fn trunk(part: &mut Part) {
    let rings = rings();
    let first = part.len();
    for &(z, half, colour) in &rings {
        for k in 0..SIDES {
            let (s, c) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            // Paler below, a dark line along the back and blotches down its sides.
            let shade = if s > 0.95 {
                0.55
            } else if s < -0.4 {
                1.35
            } else if (k + (z * 40.0).floor().rem_euclid(5.0) as u32).is_multiple_of(5) {
                0.7
            } else {
                1.0
            };
            part.body_vertex(
                Vec3::new(half.x * c, half.y * s, z),
                Vec3::new(c / half.x, s / half.y, 0.0),
                colour * shade,
            );
        }
    }
    part.closed_tube(first, rings.len() as u32, SIDES);
}

/// The nymph, whole.
pub fn nymph_mesh() -> Mesh {
    let mut part = Part::default();
    trunk(&mut part);
    let tail = |x: f32| Vec3::new(x, 0.0, ABDOMEN_Z[1] - 0.01);
    let spine = |part: &mut Part, end: Vec2| {
        let tip = end.extend(TAIL_Z);
        let root = tail(0.6 * end.x);
        let points = [root, root.lerp(tip, 0.5), tip];
        limb(part, points, [0.010, 0.007, 0.001], BROWN);
    };
    spine(&mut part, SPINES[0]);
    for side in [1.0f32, -1.0] {
        let mirror = Vec3::new(side, 1.0, 1.0);
        let (centre, radii) = EYE;
        part.ellipsoid(centre * mirror, radii, |n| EYE_COLOUR * (1.0 + 0.5 * n.y));
        for (centre, radii) in PADS {
            part.ellipsoid(centre * mirror, radii, |n| {
                OLIVE.lerp(BROWN, 0.5 + 0.5 * n.z) * 0.8
            });
        }
        for points in LEGS {
            limb(&mut part, points.map(|p| p * mirror), LEG_RADII, BROWN);
        }
        for end in &SPINES[1..] {
            spine(&mut part, *end * Vec2::new(side, 1.0));
        }
    }
    part.mesh()
}

#[cfg(test)]
mod tests {
    use bevy::mesh::{Indices, VertexAttributeValues};

    use super::super::mesh::{ATTRIBUTE_WING, dragonfly_body_mesh};
    use super::*;

    fn floats3(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(v)) => {
                v.iter().map(|p| Vec3::from_array(*p)).collect()
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_nymph_is_as_long_as_the_dragonfly_and_has_no_wings() {
        let mesh = nymph_mesh();
        let points = floats3(&mesh, Mesh::ATTRIBUTE_POSITION);
        let (lo, hi) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
        assert!(
            (lo.z + 0.5).abs() < 0.02 && (hi.z - 0.5).abs() < 0.02,
            "{lo} {hi}"
        );
        // Wide and low, the legs its widest reach.
        assert!(hi.x < 0.35 && hi.y < 0.12, "{lo} {hi}");
        let Some(VertexAttributeValues::Float32(wing)) = mesh.attribute(ATTRIBUTE_WING) else {
            panic!("no wing attribute");
        };
        assert!(wing.iter().all(|w| *w == 0.0));
        // One pipeline draws both bodies: the layouts are the same.
        let layout = |m: &Mesh| m.attributes().map(|(a, _)| a.id).collect::<Vec<_>>();
        assert_eq!(layout(&mesh), layout(&dragonfly_body_mesh()));
    }

    #[test]
    fn every_face_of_the_nymph_looks_out() {
        let mesh = nymph_mesh();
        let points = floats3(&mesh, Mesh::ATTRIBUTE_POSITION);
        let normals = floats3(&mesh, Mesh::ATTRIBUTE_NORMAL);
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("no indices");
        };
        for t in indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| points[i as usize]);
            let face = (b - a).cross(c - a);
            if face.length() < 1e-7 {
                continue;
            }
            let n: Vec3 = t.iter().map(|&i| normals[i as usize]).sum();
            // The caps' rings have sideways normals: only the walls are held to them.
            if n.normalize_or_zero().cross(face.normalize()).length() < 0.9 {
                assert!(face.dot(n) > 0.0, "{a} {b} {c}: {face} against {n}");
            }
        }
    }

    #[test]
    fn the_abdomen_is_broad_flat_and_ringed() {
        let widest = (0..=20)
            .map(|k| abdomen_at(k as f32 / 20.0).x)
            .fold(0.0, f32::max);
        assert!(widest > 0.10);
        assert!(abdomen_at(1.0).x < 0.5 * widest);
        assert!(abdomen_at(0.5).y < 0.6 * abdomen_at(0.5).x);
        assert_eq!(rings().len(), FRONT.len() + 3 * NYMPH_SEGMENTS + 1);
        assert!(rings().windows(2).all(|w| w[0].0 < w[1].0));
    }
}
