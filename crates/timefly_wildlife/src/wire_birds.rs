//! The models of the pigeons and crows on the telephone wires
//! ([`timefly_core::settlement::city::wire_birds`]): a body and a head that turns, each one mesh with its
//! colours in the vertices. A bird faces +X with its toes at the origin, on top of the wire.
//!
//! Sizes: a pigeon is about 0.33 m long, a carrion or hooded crow 0.5 m and a house crow 0.4 m
//! (Wikipedia, on each). Flocks of feral pigeons mix their plumages ([`Plumage`]); how many
//! birds have each is an estimate.

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use timefly_core::settlement::city::wire_birds::WireBird;
use timefly_geom::{Builder, oval, profile, shaded_mesh_in, taper};

type Rgb = [u8; 3];

/// What a bird's feathers look like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Plumage {
    /// The wild rock dove's: pale grey with two black bars on the wing.
    Blue,
    /// Grey, the wings chequered dark.
    Chequered,
    /// Nearly black all over.
    Sooty,
    /// Rusty red and cream.
    Red,
    /// White with grey wings.
    Pied,
    Crow(WireBird),
}

/// A pigeon's plumages, and how many (0 to 1) of them have it or one before it.
const PIGEONS: [(Plumage, f32); 5] = [
    (Plumage::Blue, 0.46),
    (Plumage::Chequered, 0.76),
    (Plumage::Sooty, 0.87),
    (Plumage::Red, 0.94),
    (Plumage::Pied, 1.0),
];

impl Plumage {
    pub const ALL: [Self; 9] = [
        Self::Blue,
        Self::Chequered,
        Self::Sooty,
        Self::Red,
        Self::Pied,
        Self::Crow(WireBird::Crow),
        Self::Crow(WireBird::HoodedCrow),
        Self::Crow(WireBird::HouseCrow),
        Self::Crow(WireBird::PiedCrow),
    ];

    /// The plumage of a `bird` whose own number (0 to 1) is `own`.
    pub fn of(bird: WireBird, own: f32) -> Self {
        if bird != WireBird::Pigeon {
            return Self::Crow(bird);
        }
        let found = PIGEONS.iter().find(|(_, up_to)| own < *up_to);
        found.map_or(Self::Blue, |(plumage, _)| *plumage)
    }
}

/// A bird's two meshes, both about its toes.
pub struct Model {
    pub body: Mesh,
    pub head: Mesh,
    /// Where the head turns on the neck.
    pub neck: Vec3,
    /// How long it is (m).
    pub length_m: f32,
}

const BLACK: Rgb = [27, 27, 31];
const EYE: Rgb = [16, 14, 14];

pub fn model(plumage: Plumage) -> Model {
    match plumage {
        Plumage::Crow(bird) => crow(bird),
        _ => pigeon(plumage),
    }
}

struct PigeonPaint {
    head: Rgb,
    back: Rgb,
    wing: Rgb,
    bars: Rgb,
    tail: Rgb,
    tail_end: Rgb,
}

fn pigeon_paint(plumage: Plumage) -> PigeonPaint {
    const SLATE: Rgb = [86, 94, 110];
    const DARK: Rgb = [44, 46, 54];
    let blue = PigeonPaint {
        head: SLATE,
        back: [132, 140, 154],
        wing: [160, 167, 178],
        bars: DARK,
        tail: [120, 128, 142],
        tail_end: DARK,
    };
    match plumage {
        Plumage::Chequered => PigeonPaint {
            back: [104, 111, 126],
            wing: [84, 90, 104],
            ..blue
        },
        Plumage::Sooty => PigeonPaint {
            head: [50, 52, 60],
            back: [62, 64, 73],
            wing: [54, 56, 64],
            tail: [58, 60, 68],
            ..blue
        },
        Plumage::Red => PigeonPaint {
            head: [134, 74, 56],
            back: [186, 158, 142],
            wing: [168, 108, 84],
            bars: [122, 62, 44],
            tail: [198, 184, 174],
            tail_end: [198, 184, 174],
        },
        Plumage::Pied => PigeonPaint {
            head: [226, 226, 224],
            back: [232, 232, 228],
            wing: [170, 174, 184],
            tail: [226, 226, 224],
            ..blue
        },
        _ => blue,
    }
}

/// A closed wing's sections along each side of the bird ([`profile`]), `out_m` from its middle at
/// a given x: the wings' tips meet over the tail.
fn wings_along(b: &mut Builder, sections: &[[f32; 4]], out_m: impl Fn(f32) -> f32) {
    let mut wing = Builder::default();
    profile(&mut wing, sections, 0.);
    for side in [-1., 1.] {
        b.append_with(&wing, |p| p + Vec3::Z * side * out_m(p.x));
    }
}

/// The legs, and the toes that close over the wire.
fn feet(b: &mut Builder, hip: Vec3, thick_m: f32) {
    for side in [-1., 1.] {
        let at = |x: f32, y: f32| Vec3::new(x, y, side * hip.z);
        let ankle = at(-0.1 * hip.y, 0.012);
        taper(b, at(hip.x, hip.y), ankle, thick_m * 1.4, thick_m);
        let reach = 0.36 * hip.y;
        for toe in [-0.5, 0., 0.5] {
            let tip = at(reach * 0.8, -0.35 * reach) + Vec3::Z * toe * reach;
            taper(b, ankle, tip, thick_m, thick_m * 0.6);
        }
        taper(b, ankle, at(-reach, -0.4 * reach), thick_m, thick_m * 0.6);
    }
}

fn eyes(ring: &mut Builder, pupil: &mut Builder, at: Vec3, radius_m: f32) {
    for side in [-1., 1.] {
        let eye = Vec3::new(at.x, at.y, side * at.z);
        oval(ring, eye, Vec3::splat(radius_m));
        let out = Vec3::Z * side * radius_m * 0.55;
        oval(pupil, eye + out, Vec3::splat(radius_m * 0.68));
    }
}

fn pigeon(plumage: Plumage) -> Model {
    const NECK: Vec3 = Vec3::new(0.066, 0.186, 0.);
    const TALL_M: f32 = 0.25;
    let paint = pigeon_paint(plumage);
    let part = Builder::default;
    let (mut breast, mut green, mut violet) = (part(), part(), part());
    profile(
        &mut breast,
        &[
            [-0.135, 0.048, 0.012, 0.018],
            [-0.09, 0.07, 0.034, 0.036],
            [-0.03, 0.098, 0.054, 0.052],
            [0.02, 0.125, 0.06, 0.056],
            [0.052, 0.146, 0.044, 0.044],
            [0.066, 0.158, 0.03, 0.032],
        ],
        0.,
    );
    // The neck's two sheens, violet below and green above.
    profile(
        &mut violet,
        &[
            [0.03, 0.146, 0.049, 0.049],
            [0.056, 0.158, 0.04, 0.041],
            [0.072, 0.17, 0.026, 0.03],
        ],
        0.,
    );
    oval(
        &mut green,
        Vec3::new(0.058, 0.183, 0.),
        Vec3::new(0.029, 0.03, 0.029),
    );
    let (mut wings, mut bars) = (part(), part());
    let out_m = |x: f32| 0.043 + 0.17 * (x + 0.05).min(0.);
    wings_along(
        &mut wings,
        &[
            [-0.19, 0.022, 0.006, 0.004],
            [-0.135, 0.054, 0.02, 0.009],
            [-0.06, 0.094, 0.037, 0.017],
            [0.0, 0.124, 0.043, 0.019],
            [0.034, 0.144, 0.026, 0.012],
        ],
        out_m,
    );
    for bar in [
        [[-0.108, 0.069, 0.03, 0.0145], [-0.094, 0.077, 0.034, 0.016]],
        [[-0.07, 0.089, 0.038, 0.018], [-0.056, 0.097, 0.04, 0.019]],
    ] {
        wings_along(&mut bars, &bar, |x| out_m(x) + 0.0005);
    }
    let (mut tail, mut tail_end) = (part(), part());
    profile(
        &mut tail,
        &[[-0.2, -0.002, 0.006, 0.031], [-0.1, 0.062, 0.018, 0.027]],
        0.,
    );
    profile(
        &mut tail_end,
        &[
            [-0.228, -0.02, 0.005, 0.033],
            [-0.199, -0.0015, 0.0065, 0.032],
        ],
        0.,
    );
    let mut legs = part();
    feet(&mut legs, Vec3::new(0.004, 0.076, 0.022), 0.0042);
    let body = shaded_mesh_in(
        &[
            (breast, paint.back),
            (violet, blend([112, 78, 118], paint.head)),
            (green, blend([64, 112, 92], paint.head)),
            (wings, paint.wing),
            (bars, paint.bars),
            (tail, paint.tail),
            (tail_end, paint.tail_end),
            (legs, [186, 78, 74]),
        ],
        TALL_M,
    );

    let (mut skull, mut bill, mut cere) = (part(), part(), part());
    let (mut ring, mut pupil) = (part(), part());
    oval(
        &mut skull,
        Vec3::new(0.078, 0.218, 0.),
        Vec3::new(0.029, 0.0235, 0.0215),
    );
    taper(
        &mut skull,
        Vec3::new(0.06, 0.18, 0.),
        Vec3::new(0.073, 0.214, 0.),
        0.025,
        0.02,
    );
    taper(
        &mut bill,
        Vec3::new(0.1, 0.214, 0.),
        Vec3::new(0.129, 0.204, 0.),
        0.0085,
        0.003,
    );
    oval(
        &mut cere,
        Vec3::new(0.107, 0.2195, 0.),
        Vec3::new(0.0075, 0.005, 0.007),
    );
    eyes(
        &mut ring,
        &mut pupil,
        Vec3::new(0.087, 0.223, 0.0175),
        0.0058,
    );
    let head = shaded_mesh_in(
        &[
            (skull, paint.head),
            (bill, [52, 48, 50]),
            (cere, [226, 222, 216]),
            (ring, [224, 112, 44]),
            (pupil, EYE),
        ],
        TALL_M,
    );
    Model {
        body,
        head,
        neck: NECK,
        length_m: 0.33,
    }
}

/// Halfway from a sheen to the colour of the feathers under it.
fn blend(sheen: Rgb, under: Rgb) -> Rgb {
    std::array::from_fn(|i| sheen[i].midpoint(under[i]))
}

/// A crow's colours, front to back, and its size beside a carrion crow's.
struct CrowPaint {
    head: Rgb,
    neck: Rgb,
    breast: Rgb,
    back: Rgb,
    size: f32,
}

fn crow_paint(bird: WireBird) -> CrowPaint {
    const GREY: Rgb = [150, 148, 146];
    const WHITE: Rgb = [232, 230, 224];
    let black = CrowPaint {
        head: BLACK,
        neck: BLACK,
        breast: BLACK,
        back: BLACK,
        size: 1.0,
    };
    match bird {
        WireBird::HoodedCrow => CrowPaint {
            neck: GREY,
            breast: GREY,
            back: GREY,
            ..black
        },
        WireBird::HouseCrow => CrowPaint {
            neck: [126, 120, 116],
            breast: [70, 67, 68],
            size: 0.82,
            ..black
        },
        WireBird::PiedCrow => CrowPaint {
            neck: WHITE,
            breast: WHITE,
            ..black
        },
        WireBird::Pigeon | WireBird::Crow => black,
    }
}

fn crow(bird: WireBird) -> Model {
    const NECK: Vec3 = Vec3::new(0.112, 0.272, 0.);
    const TALL_M: f32 = 0.36;
    let paint = crow_paint(bird);
    let part = Builder::default;
    let (mut breast, mut back, mut neck) = (part(), part(), part());
    // The front and the back overlap, so that a pied crow's white stops behind its legs.
    profile(
        &mut back,
        &[
            [-0.19, 0.082, 0.018, 0.026],
            [-0.13, 0.112, 0.048, 0.048],
            [-0.05, 0.155, 0.072, 0.066],
            [0.03, 0.2, 0.066, 0.062],
            [0.075, 0.23, 0.044, 0.046],
        ],
        0.,
    );
    profile(
        &mut breast,
        &[
            [-0.09, 0.122, 0.052, 0.052],
            [-0.04, 0.15, 0.072, 0.068],
            [0.03, 0.186, 0.076, 0.07],
            [0.08, 0.216, 0.056, 0.054],
            [0.106, 0.238, 0.034, 0.038],
        ],
        0.,
    );
    oval(
        &mut neck,
        Vec3::new(0.092, 0.252, 0.),
        Vec3::new(0.052, 0.049, 0.05),
    );
    let mut wings = part();
    wings_along(
        &mut wings,
        &[
            [-0.31, 0.012, 0.007, 0.005],
            [-0.22, 0.068, 0.026, 0.012],
            [-0.1, 0.14, 0.05, 0.022],
            [0.0, 0.192, 0.058, 0.025],
            [0.052, 0.222, 0.034, 0.015],
        ],
        |x| 0.054 + 0.17 * (x + 0.08).min(0.),
    );
    let mut tail = part();
    profile(
        &mut tail,
        &[
            [-0.335, -0.02, 0.006, 0.036],
            [-0.24, 0.044, 0.012, 0.036],
            [-0.14, 0.106, 0.026, 0.032],
        ],
        0.,
    );
    let mut legs = part();
    feet(&mut legs, Vec3::new(0.008, 0.125, 0.032), 0.0062);

    let (mut skull, mut bill) = (part(), part());
    let (mut ring, mut pupil) = (part(), part());
    oval(
        &mut skull,
        Vec3::new(0.13, 0.309, 0.),
        Vec3::new(0.047, 0.038, 0.036),
    );
    taper(
        &mut skull,
        Vec3::new(0.106, 0.262, 0.),
        Vec3::new(0.122, 0.302, 0.),
        0.042,
        0.035,
    );
    // A stout bill, its top curved down to the tip.
    profile(
        &mut bill,
        &[
            [0.16, 0.306, 0.017, 0.014],
            [0.192, 0.304, 0.0145, 0.011],
            [0.219, 0.297, 0.009, 0.006],
            [0.232, 0.289, 0.003, 0.002],
        ],
        0.,
    );
    eyes(
        &mut ring,
        &mut pupil,
        Vec3::new(0.148, 0.317, 0.0285),
        0.0072,
    );

    let sized = |b: Builder| {
        let mut out = part();
        out.append_with(&b, |p| p * paint.size);
        out
    };
    let mesh = |layers: Vec<(Builder, Rgb)>| {
        let layers: Vec<_> = layers.into_iter().map(|(b, c)| (sized(b), c)).collect();
        shaded_mesh_in(&layers, TALL_M * paint.size)
    };
    Model {
        body: mesh(vec![
            (breast, paint.breast),
            (back, paint.back),
            (neck, paint.neck),
            (wings, BLACK),
            (tail, BLACK),
            (legs, BLACK),
        ]),
        head: mesh(vec![
            (skull, paint.head),
            (bill, [38, 37, 40]),
            (ring, [58, 48, 44]),
            (pupil, EYE),
        ]),
        neck: NECK * paint.size,
        length_m: 0.5 * paint.size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap();
        points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| {
            (lo.min(p.into()), hi.max(p.into()))
        })
    }

    #[test]
    fn each_bird_is_its_own_size_with_its_head_on_its_neck() {
        for plumage in Plumage::ALL {
            let bird = model(plumage);
            let ((lo, hi), (head_lo, head_hi)) = (bounds(&bird.body), bounds(&bird.head));
            let long = Vec2::new(head_hi.x - lo.x, head_hi.y - lo.y).length();
            let ratio = long / bird.length_m;
            assert!((0.9..1.45).contains(&ratio), "{plumage:?}: {long} m");
            // The neck is inside both, so that a turning head never comes away.
            for (lo, hi) in [(lo, hi), (head_lo, head_hi)] {
                assert!(bird.neck.cmpge(lo).all(), "{plumage:?}");
                assert!(bird.neck.cmple(hi).all(), "{plumage:?}");
            }
            // Narrow enough for the closest a flock sits (0.17 m).
            assert!(hi.z - lo.z < if long < 0.45 { 0.165 } else { 0.2 });
            assert!(bird.body.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
        }
    }

    #[test]
    fn a_flock_of_pigeons_mixes_its_plumages_and_a_crow_is_a_crow() {
        let mut seen = std::collections::BTreeMap::new();
        for i in 0..1000 {
            let plumage = Plumage::of(WireBird::Pigeon, i as f32 / 1000.);
            *seen.entry(plumage).or_insert(0) += 1;
        }
        assert_eq!(seen.len(), PIGEONS.len());
        assert!(seen[&Plumage::Blue] > seen[&Plumage::Pied] * 4);
        let crow = Plumage::of(WireBird::PiedCrow, 0.3);
        assert_eq!(crow, Plumage::Crow(WireBird::PiedCrow));
    }
}
