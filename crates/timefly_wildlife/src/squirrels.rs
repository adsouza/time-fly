//! The models of the squirrels in the cities' trees
//! ([`timefly_core::settlement::city::squirrels`]): a body gathered up and one stretched out, a
//! tail over the back and one streaming behind, and a head that turns, each one mesh with its
//! colours in the vertices. A squirrel faces +X with its feet at the origin. How one runs and
//! leaps is in [`route`].
//!
//! Sizes (head and body, tail) are general knowledge: 25 and 22 cm for a grey squirrel, 30 and 27
//! for a fox squirrel, 21 and 18 for a red one, 15 and 15 for a palm squirrel.

pub mod route;

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use timefly_core::settlement::city::Squirrel;
use timefly_geom::{Builder, oval, profile, shaded_mesh_in, taper};

use crate::sweep::sweep;

type Rgb = [u8; 3];

/// What a squirrel's fur looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coat {
    Usual(Squirrel),
    /// A grey squirrel that is black.
    Black,
}

impl Coat {
    pub fn all() -> impl Iterator<Item = Self> {
        Squirrel::ALL
            .into_iter()
            .map(Self::Usual)
            .chain([Self::Black])
    }
}

/// A squirrel's meshes. The bodies and tails come in two poses: 0 gathered up, its tail over its
/// back, and 1 stretched out, its tail behind it.
pub struct Model {
    pub bodies: [Mesh; 2],
    /// About where it turns on the neck.
    pub head: Mesh,
    /// About its root.
    pub tails: [Mesh; 2],
    /// Where the head turns on each body, and where its tail begins.
    pub necks: [Vec3; 2],
    pub rumps: [Vec3; 2],
    /// Its length with its tail (m).
    pub length_m: f32,
}

struct Paint {
    back: Rgb,
    flank: Rgb,
    belly: Rgb,
    tail: Rgb,
    tail_edge: Rgb,
    feet: Rgb,
    eye_ring: Rgb,
    /// A palm squirrel's pale stripes along the back, or a plantain squirrel's along the flank.
    stripes: Option<Rgb>,
    /// Beside a grey squirrel's.
    size: f32,
    /// How thick the tail is, beside a grey squirrel's.
    bush: f32,
    tufts: bool,
}

fn paint(coat: Coat) -> Paint {
    let grey = Paint {
        back: [118, 114, 108],
        flank: [136, 122, 104],
        belly: [226, 222, 212],
        tail: [112, 106, 100],
        tail_edge: [206, 202, 194],
        feet: [138, 118, 94],
        eye_ring: [214, 204, 186],
        stripes: None,
        size: 1.,
        bush: 1.,
        tufts: false,
    };
    let kind = match coat {
        Coat::Usual(kind) => kind,
        Coat::Black => {
            const FUR: Rgb = [40, 34, 32];
            return Paint {
                back: FUR,
                flank: FUR,
                belly: [58, 46, 40],
                tail: [36, 31, 30],
                tail_edge: [58, 48, 42],
                feet: FUR,
                eye_ring: [66, 54, 46],
                ..grey
            };
        }
    };
    match kind {
        Squirrel::Grey => grey,
        Squirrel::Fox => Paint {
            back: [122, 98, 74],
            flank: [160, 112, 70],
            belly: [208, 136, 76],
            tail: [112, 82, 58],
            tail_edge: [212, 134, 70],
            feet: [200, 128, 72],
            eye_ring: [214, 156, 100],
            size: 1.18,
            bush: 1.1,
            ..grey
        },
        Squirrel::Red => Paint {
            back: [150, 74, 42],
            flank: [168, 84, 46],
            belly: [238, 232, 218],
            tail: [150, 70, 40],
            tail_edge: [176, 92, 52],
            feet: [158, 78, 44],
            eye_ring: [184, 110, 72],
            size: 0.84,
            tufts: true,
            ..grey
        },
        Squirrel::Mexican => Paint {
            back: [116, 108, 100],
            flank: [128, 108, 92],
            belly: [172, 88, 50],
            tail: [84, 78, 74],
            tail_edge: [218, 214, 206],
            feet: [120, 104, 90],
            size: 1.04,
            ..grey
        },
        Squirrel::Palm => Paint {
            back: [104, 90, 72],
            flank: [138, 124, 102],
            belly: [230, 224, 208],
            tail: [116, 104, 88],
            tail_edge: [182, 172, 152],
            feet: [142, 126, 104],
            stripes: Some([226, 216, 190]),
            size: 0.62,
            bush: 0.8,
            ..grey
        },
        Squirrel::Plantain => Paint {
            back: [108, 98, 66],
            flank: [112, 102, 70],
            belly: [170, 82, 42],
            tail: [104, 94, 68],
            tail_edge: [136, 122, 86],
            feet: [104, 94, 68],
            eye_ring: [168, 150, 108],
            stripes: Some([222, 208, 172]),
            size: 0.8,
            bush: 0.66,
            ..grey
        },
        Squirrel::Finlaysons => Paint {
            back: [218, 206, 180],
            flank: [222, 210, 186],
            belly: [238, 230, 212],
            tail: [212, 196, 164],
            tail_edge: [232, 222, 198],
            feet: [214, 200, 172],
            eye_ring: [240, 232, 214],
            size: 0.86,
            bush: 0.9,
            ..grey
        },
    }
}

/// The back's line in each pose, from the rump on: x, height, vertical radius and half-width.
const BACKS: [&[[f32; 4]]; 2] = [
    &[
        [-0.092, 0.046, 0.016, 0.018],
        [-0.07, 0.055, 0.04, 0.036],
        [-0.03, 0.064, 0.05, 0.043],
        [0.015, 0.064, 0.046, 0.038],
        [0.052, 0.062, 0.034, 0.029],
        [0.078, 0.066, 0.022, 0.022],
    ],
    &[
        [-0.13, 0.044, 0.014, 0.016],
        [-0.1, 0.048, 0.032, 0.031],
        [-0.045, 0.052, 0.038, 0.034],
        [0.02, 0.052, 0.033, 0.029],
        [0.07, 0.053, 0.027, 0.025],
        [0.108, 0.058, 0.02, 0.02],
    ],
];
const NECKS: [Vec3; 2] = [Vec3::new(0.07, 0.072, 0.), Vec3::new(0.1, 0.062, 0.)];
const RUMPS: [Vec3; 2] = [Vec3::new(-0.084, 0.05, 0.), Vec3::new(-0.122, 0.046, 0.)];
const TALL_M: f32 = 0.12;

/// The tail's line from its root in each pose: x, y and its half-width.
const TAILS: [&[[f32; 3]]; 2] = [
    &[
        [0.008, -0.004, 0.012],
        [-0.022, 0.012, 0.022],
        [-0.036, 0.052, 0.032],
        [-0.034, 0.1, 0.037],
        [-0.042, 0.142, 0.037],
        [-0.068, 0.172, 0.031],
        [-0.098, 0.178, 0.02],
        [-0.116, 0.168, 0.006],
    ],
    &[
        [0.01, 0., 0.012],
        [-0.03, 0.004, 0.022],
        [-0.075, 0.006, 0.032],
        [-0.125, 0.004, 0.036],
        [-0.17, -0.001, 0.033],
        [-0.21, -0.004, 0.022],
        [-0.235, -0.004, 0.005],
    ],
];

pub fn model(coat: Coat) -> Model {
    let paint = paint(coat);
    let sized = |v: [Vec3; 2]| v.map(|p| p * paint.size);
    Model {
        bodies: [0, 1].map(|pose| body(&paint, pose)),
        head: head(&paint),
        tails: TAILS.map(|line| tail(&paint, line)),
        necks: sized(NECKS),
        rumps: sized(RUMPS),
        length_m: 0.47 * paint.size,
    }
}

fn mesh(paint: &Paint, layers: Vec<(Builder, Rgb)>) -> Mesh {
    let sized = |b: Builder| {
        let mut out = Builder::default();
        out.append_with(&b, |p| p * paint.size);
        out
    };
    let layers: Vec<_> = layers.into_iter().map(|(b, c)| (sized(b), c)).collect();
    shaded_mesh_in(&layers, TALL_M * paint.size)
}

fn body(paint: &Paint, pose: usize) -> Mesh {
    let part = Builder::default;
    let (mut back, mut flank, mut belly, mut feet) = (part(), part(), part(), part());
    let mut stripes = part();
    let line = BACKS[pose];
    profile(&mut flank, line, 0.);
    let over: Vec<_> = (line.iter())
        .map(|&[x, y, r, w]| [x, y + r * 0.24, r * 0.82, w * 0.86])
        .collect();
    profile(&mut back, &over, 0.);
    let under: Vec<_> = (line[1..].iter())
        .map(|&[x, y, r, w]| [x, y - r * 0.27, r * 0.8, w * 0.92])
        .collect();
    profile(&mut belly, &under, 0.);
    if paint.stripes.is_some() {
        // Down the back on a palm squirrel, low on the flank on a plantain squirrel.
        let (up, asides): (f32, &[f32]) = if paint.size < 0.7 {
            (0.8, &[-0.5, 0., 0.5])
        } else {
            (0.1, &[-0.93, 0.93])
        };
        for aside in asides {
            let along = |k: usize| {
                let [x, y, r, w] = line[k];
                let top = y + r * 0.24 + r * 0.82 * up * (1. - 0.35 * aside * aside * up);
                Vec3::new(x, top, w * aside * 0.92)
            };
            for k in 1..line.len() - 1 {
                taper(&mut stripes, along(k), along(k + 1), 0.0058, 0.0058);
            }
        }
    }
    for side in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
        if pose == 0 {
            // Haunches folded, forefeet close before them.
            oval(
                &mut flank,
                at(-0.045, 0.043, 0.028),
                Vec3::new(0.041, 0.036, 0.019),
            );
            taper(
                &mut feet,
                at(-0.05, 0.009, 0.037),
                at(0.018, 0.006, 0.041),
                0.009,
                0.006,
            );
            taper(
                &mut flank,
                at(0.05, 0.05, 0.02),
                at(0.058, 0.014, 0.024),
                0.014,
                0.007,
            );
            taper(
                &mut feet,
                at(0.056, 0.011, 0.024),
                at(0.079, 0.005, 0.026),
                0.007,
                0.005,
            );
        } else {
            // Hind feet trailing, forefeet reaching.
            oval(
                &mut flank,
                at(-0.09, 0.038, 0.024),
                Vec3::new(0.04, 0.025, 0.016),
            );
            taper(
                &mut flank,
                at(-0.1, 0.034, 0.028),
                at(-0.158, 0.02, 0.034),
                0.016,
                0.008,
            );
            taper(
                &mut feet,
                at(-0.155, 0.021, 0.034),
                at(-0.2, 0.012, 0.036),
                0.008,
                0.005,
            );
            taper(
                &mut flank,
                at(0.075, 0.045, 0.018),
                at(0.128, 0.028, 0.027),
                0.014,
                0.007,
            );
            taper(
                &mut feet,
                at(0.126, 0.029, 0.027),
                at(0.156, 0.024, 0.03),
                0.007,
                0.0045,
            );
        }
    }
    let mut layers = vec![
        (flank, paint.flank),
        (back, paint.back),
        (belly, paint.belly),
        (feet, paint.feet),
    ];
    layers.extend(paint.stripes.map(|colour| (stripes, colour)));
    mesh(paint, layers)
}

/// A flat bushy tail along `line`, its hairs' pale ends showing round it.
fn tail(paint: &Paint, line: &[[f32; 3]]) -> Mesh {
    let (mut core, mut edge) = (Builder::default(), Builder::default());
    let along = |across: f32, wide: f32| -> Vec<[f32; 4]> {
        let section = |&[x, y, w]: &[f32; 3]| {
            let w = w * paint.bush;
            [x, y, w * across, w * wide]
        };
        line.iter().map(section).collect()
    };
    sweep(&mut edge, &along(0.66, 1.), 0.);
    sweep(&mut core, &along(0.78, 0.8), 0.);
    mesh(paint, vec![(edge, paint.tail_edge), (core, paint.tail)])
}

fn head(paint: &Paint) -> Mesh {
    let part = Builder::default;
    let (mut fur, mut chin, mut nose) = (part(), part(), part());
    let (mut ring, mut eye, mut glint) = (part(), part(), part());
    let mid = |x: f32, y: f32| Vec3::new(x, y, 0.);
    taper(
        &mut fur,
        mid(-0.012, -0.008),
        mid(0.022, 0.012),
        0.022,
        0.021,
    );
    oval(
        &mut fur,
        mid(0.032, 0.015),
        Vec3::new(0.031, 0.0235, 0.0215),
    );
    taper(
        &mut fur,
        mid(0.046, 0.014),
        mid(0.071, 0.004),
        0.017,
        0.0075,
    );
    taper(
        &mut chin,
        mid(0.012, -0.002),
        mid(0.064, -0.001),
        0.0175,
        0.0075,
    );
    oval(
        &mut nose,
        mid(0.0725, 0.0055),
        Vec3::new(0.0035, 0.003, 0.004),
    );
    for side in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
        oval(
            &mut fur,
            at(0.013, 0.043, 0.0145),
            Vec3::new(0.0055, 0.0145, 0.0085),
        );
        if paint.tufts {
            taper(
                &mut fur,
                at(0.013, 0.05, 0.0145),
                at(0.004, 0.078, 0.017),
                0.006,
                0.001,
            );
        }
        oval(
            &mut ring,
            at(0.041, 0.0195, 0.0165),
            Vec3::new(0.0095, 0.0085, 0.0045),
        );
        oval(
            &mut eye,
            at(0.0415, 0.0195, 0.0185),
            Vec3::new(0.0066, 0.0066, 0.0045),
        );
        oval(&mut glint, at(0.0435, 0.0225, 0.0222), Vec3::splat(0.0014));
    }
    mesh(
        paint,
        vec![
            (fur, paint.back),
            (chin, paint.belly),
            (nose, [46, 34, 34]),
            (ring, paint.eye_ring),
            (eye, [18, 14, 13]),
            (glint, [242, 242, 238]),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::bounds;

    #[test]
    fn each_squirrel_is_its_size_with_its_head_and_tail_on() {
        for coat in Coat::all() {
            let squirrel = model(coat);
            for pose in 0..2 {
                let (lo, hi) = bounds(&squirrel.bodies[pose]);
                assert!(lo.y.abs() < 0.012, "{coat:?} stands on {}", lo.y);
                for joint in [squirrel.necks[pose], squirrel.rumps[pose]] {
                    assert!(joint.cmpge(lo).all() && joint.cmple(hi).all(), "{coat:?}");
                }
            }
            let nose = squirrel.necks[1].x + bounds(&squirrel.head).1.x;
            let tip = squirrel.rumps[1].x + bounds(&squirrel.tails[1]).0.x;
            let ratio = (nose - tip) / squirrel.length_m;
            assert!((0.95..1.25).contains(&ratio), "{coat:?}: {ratio}");
            // Sitting, its tail stands higher than its head.
            let head = squirrel.necks[0].y + bounds(&squirrel.head).1.y;
            assert!(squirrel.rumps[0].y + bounds(&squirrel.tails[0]).1.y > head);
        }
        let long = |coat| model(coat).length_m;
        let usual = |kind| long(Coat::Usual(kind));
        assert!(usual(Squirrel::Fox) > usual(Squirrel::Grey));
        assert!(usual(Squirrel::Palm) < usual(Squirrel::Red));
    }
}
