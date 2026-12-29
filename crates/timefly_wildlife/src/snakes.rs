//! The python and the boa: a head and a long, tapering body that bends. The model lies out
//! straight behind its neck; [`Slither`](crate::roam::Slither) says where each of the body's
//! joints is, and the skin follows the two joints nearest to it ([`Snake::rig`]). The markings
//! are painted on the skin (`coat.wesl`), so they bend with it.
use super::coat::{Coat, Pattern, Skin};
use super::*;
use Vec3 as V;
use bevy_mesh::VertexAttributeValues;
use std::f32::consts::TAU;

/// How many joints a body bends at, from the neck to the tip of the tail.
pub const JOINTS: usize = 40;
/// Rings of the skin from one joint to the next, and corners round each.
const RINGS: usize = 3;
const SIDES: usize = 14;
/// The thickness of the neck, over that of the body.
const NECK: f32 = 0.53;
/// The body is a little wider than it is tall, and flat beneath.
const BACK: f32 = 0.96;
const BELLY: f32 = 0.82;

/// The build of a kind of snake, in model metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snake {
    /// From the neck to the tip of the tail.
    pub length_m: f32,
    /// Half its width where it is thickest.
    pub girth_m: f32,
    /// The size of its head, over the python's.
    head: f32,
    pattern: Pattern,
    coat: [u8; 3],
}

/// A big python: the Burmese, the reticulated and the African rock python all pass 5 m.
pub const PYTHON: Snake = Snake {
    length_m: 4.9,
    girth_m: 0.088,
    head: 1.,
    pattern: Pattern::Python,
    coat: [193, 158, 98],
};
/// A big female boa constrictor, about 3 m.
pub const BOA: Snake = Snake {
    length_m: 3.1,
    girth_m: 0.062,
    head: 0.7,
    pattern: Pattern::Boa,
    coat: [188, 160, 126],
};

/// The snake that the model `kind` is.
pub fn of(kind: usize) -> Option<Snake> {
    use modern::Animal::{Boa, Python};
    match kind.checked_sub(modern::BASE).map(|i| modern::ALL.get(i)) {
        Some(Some(Python)) => Some(PYTHON),
        Some(Some(Boa)) => Some(BOA),
        _ => None,
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Snake {
    /// From one joint to the next (m).
    pub fn spacing_m(&self) -> f32 {
        self.length_m / (JOINTS - 1) as f32
    }

    /// Half the body's width `along_m` from the neck.
    pub fn radius_m(&self, along_m: f32) -> f32 {
        let t = along_m / self.length_m;
        let neck = NECK + (1. - NECK) * ease(t / 0.3);
        let tail = 1. - 0.95 * ease((t - 0.6) / 0.4).powf(0.8);
        self.girth_m * neck * tail
    }

    /// How high the middle of the body is over the ground it lies on, there.
    pub fn lies_m(&self, along_m: f32) -> f32 {
        BELLY * self.radius_m(along_m)
    }

    /// The neck's joint, which the head turns about.
    pub fn pivot(&self) -> V {
        V::Y * self.girth_m
    }

    /// From the middle of each joint at rest to the model's origin.
    pub fn inverse_binds(&self) -> Vec<Mat4> {
        (0..JOINTS)
            .map(|i| {
                let joint = self.pivot() - V::X * self.spacing_m() * i as f32;
                Mat4::from_translation(-joint)
            })
            .collect()
    }

    /// The two joints the skin at `x` follows, and how much it follows each.
    fn hold(&self, x: f32) -> ([u16; 4], [f32; 4]) {
        let along = (-x / self.spacing_m()).clamp(0., (JOINTS - 1) as f32);
        let first = (along as usize).min(JOINTS - 2);
        let on = along - first as f32;
        (
            [first as u16, first as u16 + 1, 0, 0],
            [1. - on, on, 0., 0.],
        )
    }

    /// The body's `mesh` bound to its joints. It must only be drawn with them.
    pub fn rig(&self, mesh: Mesh) -> Mesh {
        let (joints, weights) = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .unwrap_or_default()
            .iter()
            .map(|p| self.hold(p[0]))
            .unzip();
        mesh.with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_WEIGHT,
            VertexAttributeValues::Float32x4(weights),
        )
    }

    /// The skin round the body `along_m` from the neck.
    fn ring(&self, along_m: f32) -> [V; SIDES] {
        let centre = self.pivot() - V::X * along_m;
        let radius = self.radius_m(along_m);
        std::array::from_fn(|j| {
            let (s, c) = (TAU * j as f32 / SIDES as f32).sin_cos();
            let tall = if c > 0. { BACK } else { BELLY };
            centre + V::new(0., c * tall, s) * radius
        })
    }

    fn body(&self) -> Builder {
        let mut b = Builder::default();
        let count = (JOINTS - 1) * RINGS;
        let ring = |i: usize| self.ring(self.length_m * i as f32 / count as f32);
        let mut a = ring(0);
        for i in 0..count {
            let c = ring(i + 1);
            for j in 0..SIDES {
                let k = (j + 1) % SIDES;
                b.add(&[a[j], a[k], c[k], c[j]], &[[0, 2, 1], [0, 3, 2]]);
            }
            a = c;
        }
        b
    }
}

pub fn model(boa: bool) -> Model {
    let snake = if boa { BOA } else { PYTHON };
    let [mut head, mut ink, mut iris, mut tongue] = std::array::from_fn(|_| Builder::default());
    let (pivot, k) = (snake.pivot(), snake.head);
    let p = |x, y, z| pivot + V::new(x, y, z) * k;
    let r = |r: f32| r * k;
    oval(&mut head, pivot, V::splat(snake.radius_m(0.) * 1.02));
    let sections = [
        (-0.02, 0.041, 0.045),
        (0.055, 0.056, 0.082),
        (0.127, 0.049, 0.066),
        (0.199, 0.033, 0.046),
        (0.211, 0.021, 0.034),
    ];
    let rings = sections.map(|(x, h, w)| [pivot.x + x * k, pivot.y, h * k, w * k]);
    profile(&mut head, &rings, pivot.z);
    for d in [-1., 1.] {
        taper(
            &mut ink,
            p(0.034, 0.012, 0.073 * d),
            p(0.139, 0.014, 0.058 * d),
            r(0.011),
            r(0.008),
        );
        oval(&mut iris, p(0.129, 0.026, 0.056 * d), V::splat(r(0.015)));
        oval(
            &mut ink,
            p(0.134, 0.027, 0.068 * d),
            V::new(0.004, 0.012, 0.005) * k,
        );
        oval(&mut ink, p(0.196, 0.024, 0.024 * d), V::splat(r(0.005)));
        taper(
            &mut tongue,
            p(0.161, -0.009, 0.),
            p(0.206, -0.013, d * 0.019),
            r(0.004),
            r(0.001),
        );
    }
    // The fork rests inside the snout and slides forward with the turned head.
    taper(
        &mut tongue,
        p(0.03, -0.009, 0.),
        p(0.163, -0.009, 0.),
        r(0.005),
        r(0.004),
    );
    let look = Motion::Head(pivot, Style::Snake);
    let marked = |b, motion| {
        let Painted(mesh, colour, _) = painted(b, snake.coat);
        // The markings are placed round the middle of the body.
        let coat = Coat::new(snake.pattern, pivot.y).with_skin(Skin::Scales);
        (Painted(mesh, colour, coat), motion)
    };
    vec![
        marked(snake.body(), Motion::Spine(snake)),
        marked(head, look),
        (painted(ink, [30, 22, 18]), look),
        (painted(iris, [226, 160, 62]), look),
        (painted(tongue, [66, 28, 40]), Motion::Tongue),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use modern::Animal::{Boa, Python};
    use timefly_core::{region::biome::BiomeClass::*, vegetation::continent::Continent::*};
    #[test]
    fn tropical_constrictor_ranges() {
        let find = |age, c, lat, lon, b, h| {
            (0..120)
                .filter_map(|seed| modern::years::choose(age, c, lat, lon, b, h, seed))
                .find(|s| matches!(s, Boa | Python))
        };
        for (c, lat, lon, s) in [
            (Americas, -4., -62., Boa),
            (Americas, 10., -84., Boa),
            (Africa, 1., 23., Python),
            (Eurasia, 16., 99., Python),
            (Australia, -13., 132., Python),
        ] {
            for age in [0., 5000., 21000.] {
                assert_eq!(find(age, c, lat, lon, TropicalRainforest, 120.), Some(s));
                assert_eq!(find(age, c, lat, lon, MonsoonSavanna, 380.), Some(s));
            }
            assert_eq!(find(50000., c, lat, lon, TropicalRainforest, 150.), None);
            assert_eq!(find(0., c, lat, lon, Alpine, 3200.), None);
            assert_eq!(find(0., c, lat, lon, TropicalRainforest, 2400.), None);
            assert_eq!(find(0., c, lat, lon, Steppe, 120.), None);
        }
        assert_eq!(find(0., Americas, 26., -81., MonsoonSavanna, 5.), None);
        assert_eq!(find(0., Africa, -20., 57.5, TropicalRainforest, 200.), None);
    }
    #[test]
    fn the_skin_follows_the_joints_next_to_it() {
        for snake in [PYTHON, BOA] {
            let mesh = snake.body().smooth_mesh();
            let skin = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let skin = skin.as_float3().unwrap();
            let binds = snake.inverse_binds();
            assert_eq!(binds.len(), JOINTS);
            for p in skin {
                assert!(p[1] >= 0. && p[0] <= 0.001 && p[0] >= -snake.length_m - 0.001);
                let ([a, b, ..], [on_a, on_b, ..]) = snake.hold(p[0]);
                assert!((on_a + on_b - 1.).abs() < 1e-5 && on_a >= 0. && on_b >= 0.);
                assert!(usize::from(b) < JOINTS);
                // The point as either joint has it, on either side of it.
                let [from_a, from_b] =
                    [a, b].map(|i| binds[usize::from(i)].transform_point3(V::from(*p)).x);
                assert!(from_a <= 0.001 && from_b >= -0.001, "{p:?}");
            }
            let rigged = snake.rig(mesh);
            for held in [Mesh::ATTRIBUTE_JOINT_INDEX, Mesh::ATTRIBUTE_JOINT_WEIGHT] {
                assert_eq!(
                    rigged.attribute(held).unwrap().len(),
                    rigged.count_vertices()
                );
            }
        }
    }
    #[test]
    fn bodies_taper_and_their_skin_faces_outward() {
        for snake in [PYTHON, BOA] {
            let girth = snake.radius_m(0.45 * snake.length_m);
            assert!((girth - snake.girth_m).abs() < 1e-4);
            assert!(snake.radius_m(0.) < 0.6 * girth);
            assert!(snake.radius_m(snake.length_m) < 0.1 * girth);
            for [a, b, c] in snake.body().faces() {
                let normal = (b - a).cross(c - a);
                let out = (a + b + c) / 3. - snake.pivot();
                assert!(normal.dot(V::new(0., out.y, out.z)) >= 0.);
            }
        }
        assert_eq!(of(modern::BASE + Python as usize), Some(PYTHON));
        assert_eq!(of(modern::BASE + Boa as usize), Some(BOA));
        assert_eq!(of(modern::BASE + modern::Animal::Dragon as usize), None);
        assert_eq!(of(0), None);
    }
}
