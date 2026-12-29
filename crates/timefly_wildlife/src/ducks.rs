//! The models of the ducks ([`timefly_core::fauna::ducks`]): a body afloat, the same body on its
//! feet, and a head on its neck, each one mesh with its colours in the vertices. A duck faces +X.
//! Afloat its origin is at the waterline, on the bank between its feet.
//!
//! The shapes are made at a mallard's size, 0.57 m, and scaled to each kind's. The plumages follow
//! the pages of `data/ecology/README.md`; nobody knows the early duck's colours, so it is plain.

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use timefly_core::fauna::ducks::{Duck, Role};
use timefly_geom::{Builder, oval, profile, shaded_mesh_in, taper};

mod paddles;
pub use paddles::{Stroke, paddling};

type Rgb = [u8; 3];

/// What a duck looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plumage {
    Drake(Duck),
    /// A hen, or either sex of a kind whose sexes look alike.
    Plain(Duck),
    /// A few days old, of any kind.
    Duckling,
}

impl Plumage {
    pub fn of(kind: Duck, role: Role) -> Self {
        match role {
            Role::Duckling => Self::Duckling,
            Role::Drake if kind.has_showy_drakes() => Self::Drake(kind),
            _ => Self::Plain(kind),
        }
    }

    pub fn all() -> impl Iterator<Item = Self> {
        let drakes = Duck::ALL.into_iter().filter(|d| d.has_showy_drakes());
        drakes
            .map(Self::Drake)
            .chain(Duck::ALL.map(Self::Plain))
            .chain([Self::Duckling])
    }

    /// From bill to tail (m).
    pub fn length_m(self) -> f32 {
        match self {
            Self::Drake(kind) | Self::Plain(kind) => kind.length_m(),
            Self::Duckling => 0.17,
        }
    }
}

pub struct Model {
    pub afloat: Mesh,
    pub ashore: Mesh,
    pub head: Mesh,
    /// Where the neck turns, afloat and ashore.
    pub necks: [Vec3; 2],
    /// The shank and the foot of one that swims ([`Stroke::place`]), and where its legs come out.
    pub paddles: [Mesh; 2],
    pub hips: [Vec3; 2],
    /// Its size beside a mallard's.
    pub size: f32,
}

/// The model's own length (m) before it is scaled.
const LONG_M: f32 = 0.57;
/// How high (m) the waterline is over the feet of one that stands.
const LEGS_M: f32 = 0.105;
/// The top of its head over the water (m).
const TALL_M: f32 = 0.27;
const EYE: Rgb = [18, 15, 14];

/// How the head is dressed.
#[derive(Clone, Copy, PartialEq)]
enum Crest {
    None,
    /// Swept back over the nape.
    Swept,
}

struct Paint {
    cap: Rgb,
    face: Rgb,
    neck: Rgb,
    /// A ring between the neck and the breast.
    ring: Option<Rgb>,
    breast: Rgb,
    flank: Rgb,
    back: Rgb,
    wing: Rgb,
    /// The bright patch on the wing and the bars that edge it.
    patch: Rgb,
    bars: Rgb,
    rump: Rgb,
    tail: Rgb,
    bill: Rgb,
    tip: Rgb,
    legs: Rgb,
    /// A stripe through the eye, or round it.
    stripe: Option<Rgb>,
    /// Feathers scalloped in this colour over the flank and the breast.
    scales: Option<Rgb>,
    crest: Crest,
    /// A mandarin's orange sails.
    sails: Option<Rgb>,
    /// How long its neck and legs are beside a mallard's.
    neck_long: f32,
    legs_long: f32,
}

/// A mallard hen's, which most of the others' are like.
const HEN: Paint = Paint {
    cap: [74, 56, 40],
    face: [176, 150, 112],
    neck: [150, 124, 90],
    ring: None,
    breast: [142, 108, 72],
    flank: [156, 122, 84],
    back: [98, 74, 52],
    wing: [116, 92, 66],
    patch: [52, 72, 158],
    bars: [232, 230, 224],
    rump: [120, 94, 66],
    tail: [176, 156, 124],
    bill: [196, 112, 42],
    tip: [96, 66, 38],
    legs: [222, 112, 36],
    stripe: Some([66, 50, 38]),
    scales: Some([80, 58, 40]),
    crest: Crest::None,
    sails: None,
    neck_long: 1.0,
    legs_long: 1.0,
};

fn drake(kind: Duck) -> Paint {
    match kind {
        Duck::Mandarin => Paint {
            cap: [150, 62, 34],
            face: [240, 232, 214],
            neck: [204, 104, 44],
            ring: Some([232, 228, 220]),
            breast: [92, 42, 96],
            flank: [206, 160, 98],
            back: [72, 78, 62],
            wing: [84, 90, 76],
            patch: [44, 96, 142],
            rump: [60, 66, 58],
            tail: [82, 76, 64],
            bill: [198, 48, 42],
            tip: [238, 214, 200],
            legs: [226, 154, 60],
            stripe: None,
            scales: None,
            crest: Crest::Swept,
            sails: Some([228, 124, 38]),
            ..HEN
        },
        Duck::WoodDuck => Paint {
            cap: [34, 88, 64],
            face: [50, 44, 92],
            neck: [236, 234, 228],
            ring: Some([40, 46, 60]),
            breast: [122, 46, 44],
            flank: [206, 176, 118],
            back: [46, 54, 52],
            wing: [58, 66, 78],
            patch: [48, 88, 150],
            rump: [92, 34, 54],
            tail: [36, 40, 42],
            bill: [204, 72, 48],
            tip: [30, 26, 26],
            legs: [204, 164, 70],
            stripe: Some([232, 230, 226]),
            scales: None,
            crest: Crest::Swept,
            ..HEN
        },
        // The mallard's.
        _ => Paint {
            cap: [22, 88, 58],
            face: [26, 100, 64],
            neck: [24, 92, 62],
            ring: Some([240, 238, 232]),
            breast: [104, 58, 40],
            flank: [190, 188, 182],
            back: [134, 124, 112],
            wing: [146, 136, 124],
            rump: [28, 28, 32],
            tail: [226, 224, 216],
            bill: [212, 188, 62],
            tip: [60, 56, 40],
            stripe: None,
            scales: None,
            ..HEN
        },
    }
}

fn plain(kind: Duck) -> Paint {
    match kind {
        Duck::Mallard => HEN,
        Duck::BlackDuck => Paint {
            cap: [58, 46, 38],
            face: [158, 138, 108],
            neck: [140, 120, 94],
            breast: [84, 65, 52],
            flank: [88, 69, 56],
            back: [70, 56, 48],
            wing: [80, 64, 54],
            patch: [84, 62, 148],
            bars: [30, 26, 28],
            rump: [70, 56, 48],
            tail: [82, 66, 56],
            bill: [182, 170, 70],
            scales: Some([128, 102, 80]),
            ..HEN
        },
        Duck::WoodDuck => Paint {
            cap: [92, 88, 88],
            face: [142, 134, 126],
            neck: [150, 140, 130],
            breast: [138, 120, 98],
            flank: [128, 112, 92],
            back: [88, 80, 72],
            wing: [84, 80, 82],
            tail: [84, 76, 70],
            bill: [96, 94, 98],
            tip: [52, 50, 52],
            legs: [172, 150, 82],
            stripe: Some([238, 236, 230]),
            scales: Some([196, 182, 156]),
            crest: Crest::Swept,
            ..HEN
        },
        Duck::Mandarin => Paint {
            cap: [120, 118, 118],
            face: [150, 148, 146],
            neck: [152, 148, 142],
            breast: [140, 130, 112],
            flank: [146, 134, 114],
            back: [104, 98, 88],
            wing: [106, 100, 92],
            tail: [100, 94, 86],
            bill: [128, 118, 114],
            tip: [212, 202, 194],
            legs: [160, 144, 90],
            stripe: Some([240, 238, 234]),
            scales: Some([212, 204, 184]),
            crest: Crest::Swept,
            ..HEN
        },
        Duck::SpotBilled => Paint {
            cap: [54, 46, 42],
            face: [212, 204, 186],
            neck: [198, 188, 168],
            breast: [172, 158, 138],
            flank: [140, 124, 106],
            back: [76, 66, 58],
            wing: [84, 74, 66],
            patch: [36, 116, 88],
            rump: [48, 42, 40],
            tail: [54, 48, 44],
            bill: [38, 36, 38],
            tip: [240, 194, 44],
            legs: [226, 92, 40],
            stripe: Some([46, 40, 38]),
            scales: Some([84, 72, 62]),
            ..HEN
        },
        Duck::PacificBlack => Paint {
            cap: [46, 38, 34],
            face: [224, 208, 172],
            neck: [168, 146, 112],
            breast: [98, 78, 60],
            flank: [92, 74, 58],
            back: [68, 56, 46],
            wing: [76, 62, 52],
            patch: [40, 122, 78],
            bars: [30, 28, 28],
            rump: [62, 52, 44],
            tail: [72, 60, 50],
            bill: [98, 106, 112],
            tip: [48, 48, 50],
            legs: [160, 134, 70],
            stripe: Some([44, 36, 32]),
            scales: Some([166, 142, 112]),
            ..HEN
        },
        Duck::YellowBilled => Paint {
            cap: [66, 58, 56],
            face: [96, 88, 82],
            neck: [100, 92, 86],
            breast: [120, 110, 102],
            flank: [128, 118, 108],
            back: [82, 74, 70],
            wing: [90, 82, 78],
            patch: [40, 118, 88],
            rump: [74, 66, 62],
            tail: [86, 78, 72],
            bill: [246, 206, 36],
            tip: [28, 26, 26],
            legs: [104, 78, 58],
            stripe: None,
            scales: Some([196, 188, 176]),
            ..HEN
        },
        Duck::Whistling => Paint {
            cap: [28, 24, 24],
            face: [236, 232, 224],
            neck: [30, 26, 26],
            ring: Some([126, 60, 36]),
            breast: [134, 66, 38],
            flank: [168, 150, 122],
            back: [104, 78, 54],
            wing: [92, 64, 48],
            patch: [40, 32, 32],
            bars: [48, 38, 36],
            rump: [34, 28, 28],
            tail: [34, 28, 28],
            bill: [62, 62, 68],
            tip: [104, 112, 122],
            legs: [100, 104, 114],
            stripe: None,
            scales: Some([56, 44, 38]),
            neck_long: 1.45,
            legs_long: 1.7,
            ..HEN
        },
        Duck::Muscovy => Paint {
            cap: [34, 30, 34],
            face: [58, 40, 40],
            neck: [36, 32, 36],
            breast: [40, 34, 36],
            flank: [40, 36, 38],
            back: [34, 48, 44],
            wing: [30, 58, 50],
            patch: [240, 238, 232],
            bars: [240, 238, 232],
            rump: [34, 36, 40],
            tail: [34, 44, 44],
            bill: [74, 60, 60],
            tip: [206, 158, 154],
            legs: [62, 56, 54],
            stripe: Some([162, 46, 40]),
            scales: None,
            crest: Crest::Swept,
            ..HEN
        },
        Duck::Pintail => Paint {
            cap: [134, 96, 62],
            face: [172, 138, 98],
            neck: [176, 146, 106],
            breast: [178, 150, 112],
            flank: [172, 144, 108],
            back: [110, 84, 60],
            wing: [124, 98, 72],
            patch: [52, 74, 56],
            bars: [214, 192, 152],
            rump: [150, 122, 90],
            tail: [120, 94, 68],
            bill: [238, 198, 48],
            tip: [36, 34, 38],
            legs: [112, 108, 100],
            stripe: None,
            scales: Some([82, 60, 44]),
            neck_long: 1.15,
            ..HEN
        },
        Duck::Early => Paint {
            cap: [92, 76, 62],
            face: [150, 132, 110],
            neck: [146, 128, 106],
            breast: [140, 120, 96],
            flank: [136, 118, 96],
            back: [100, 84, 70],
            wing: [108, 92, 76],
            patch: [80, 68, 58],
            bars: [168, 152, 128],
            rump: [112, 96, 80],
            tail: [104, 90, 74],
            bill: [92, 88, 84],
            tip: [60, 58, 56],
            legs: [128, 112, 86],
            stripe: None,
            scales: Some([106, 88, 70]),
            ..HEN
        },
    }
}

const DUCKLING: Paint = Paint {
    cap: [86, 68, 42],
    face: [236, 206, 98],
    neck: [234, 202, 96],
    breast: [236, 204, 98],
    flank: [222, 188, 88],
    back: [96, 76, 48],
    wing: [120, 96, 56],
    patch: [226, 192, 92],
    bars: [226, 192, 92],
    rump: [110, 88, 54],
    tail: [100, 80, 50],
    bill: [104, 94, 86],
    tip: [178, 136, 112],
    legs: [112, 98, 78],
    stripe: Some([82, 64, 42]),
    scales: None,
    neck_long: 0.5,
    ..HEN
};

/// Its body afloat: the hull from the breast to the tail, wider than it is high.
fn hull(layers: &mut Vec<(Builder, Rgb)>, paint: &Paint, chick: bool) {
    let part = Builder::default;
    let (mut flank, mut breast, mut back, mut rump) = (part(), part(), part(), part());
    profile(
        &mut flank,
        &[
            [-0.17, 0.034, 0.03, 0.05],
            [-0.12, 0.022, 0.055, 0.084],
            [-0.04, 0.012, 0.075, 0.104],
            [0.05, 0.012, 0.08, 0.104],
            [0.1, 0.018, 0.074, 0.092],
        ],
        0.,
    );
    profile(
        &mut breast,
        &[
            [0.045, 0.014, 0.0775, 0.101],
            [0.1, 0.022, 0.081, 0.097],
            [0.145, 0.036, 0.066, 0.076],
            [0.17, 0.05, 0.045, 0.05],
            [0.182, 0.06, 0.02, 0.022],
        ],
        0.,
    );
    profile(
        &mut back,
        &[
            [-0.19, 0.064, 0.012, 0.024],
            [-0.13, 0.07, 0.024, 0.05],
            [-0.04, 0.072, 0.036, 0.07],
            [0.06, 0.07, 0.036, 0.068],
            [0.12, 0.066, 0.026, 0.048],
        ],
        0.,
    );
    profile(
        &mut rump,
        &[
            [-0.232, 0.054, 0.01, 0.02],
            [-0.2, 0.046, 0.024, 0.04],
            [-0.15, 0.036, 0.0415, 0.066],
            [-0.122, 0.03, 0.05, 0.078],
        ],
        0.,
    );
    let mut tail = part();
    let long = if chick { 0.6 } else { 1.0 };
    profile(
        &mut tail,
        &[
            [-0.21 - 0.09 * long, 0.086, 0.003, 0.012],
            [-0.21 - 0.05 * long, 0.076, 0.006, 0.032],
            [-0.2, 0.062, 0.013, 0.036],
        ],
        0.,
    );
    layers.extend([
        (neck_foot(), paint.neck),
        (flank, paint.flank),
        (breast, paint.breast),
        (back, paint.back),
        (rump, paint.rump),
        (tail, paint.tail),
    ]);
    if let Some(colour) = paint.scales {
        layers.push((scales(), colour));
    }
    wings(layers, paint, chick);
}

/// Short dark or pale feather edges, laid in rows on the flank, the breast and the wings.
fn scales() -> Builder {
    let mut b = Builder::default();
    for side in [-1.0f32, 1.] {
        for row in 0..3 {
            for k in 0..9 {
                let x = -0.12 + 0.031 * k as f32 + 0.0155 * (row % 2) as f32;
                // On the ellipse of the hull there.
                let (y, high, wide) = if x > 0.07 {
                    let t = ((x - 0.07) / 0.1).min(1.);
                    (0.018 + 0.03 * t, 0.081 - 0.034 * t, 0.1 - 0.046 * t)
                } else if x < -0.05 {
                    let t = ((-0.05 - x) / 0.07).min(1.);
                    (0.013 + 0.009 * t, 0.075 - 0.02 * t, 0.104 - 0.02 * t)
                } else {
                    (0.012, 0.078, 0.104)
                };
                // The breast shows more of itself than the flank under the wing.
                let up = if x > 0.07 { 0.42 } else { 0.24 } * row as f32;
                feather_edge(&mut b, Vec3::new(x, y, 0.), (high, wide), side, up);
            }
            for k in 0..6 {
                let x = -0.14 + 0.036 * k as f32 + 0.018 * (row % 2) as f32;
                let [_, y, high, wide] = wing_at(x);
                let z = side * (WING_OUT_M + wing_closes(x));
                let up = 0.35 + 0.5 * row as f32;
                feather_edge(&mut b, Vec3::new(x, y, z), (high, wide), side, up);
            }
        }
    }
    b
}

/// A flat half moon, open to the front, on the ellipse `high` by `wide` round `middle`, `up`
/// radians over its `side`.
fn feather_edge(b: &mut Builder, middle: Vec3, (high, wide): (f32, f32), side: f32, up: f32) {
    let (s, c) = up.sin_cos();
    let at = middle + Vec3::new(0., high * s, side * wide * c);
    let out = Vec3::new(0., s / high, side * c / wide).normalize();
    let across = out.cross(Vec3::X);
    let on = |along: f32, aside: f32, lift: f32| at + Vec3::X * along + across * aside + out * lift;
    let corners = [
        on(-0.0105, 0., 0.0016),
        on(0.005, 0.0095, 0.0016),
        on(-0.002, 0., 0.0024),
        on(0.005, -0.0095, 0.0016),
    ];
    b.add(&corners, &[[0, 2, 1], [0, 3, 2]]);
}

/// A folded wing's sections, as [`profile`] takes them.
const WING: [[f32; 4]; 5] = [
    [-0.225, 0.082, 0.005, 0.005],
    [-0.15, 0.072, 0.02, 0.013],
    [-0.05, 0.066, 0.036, 0.019],
    [0.04, 0.064, 0.036, 0.019],
    [0.09, 0.062, 0.018, 0.011],
];
/// How far (m) from the back's middle a wing lies.
const WING_OUT_M: f32 = 0.083;

/// The wing's section at `x`.
fn wing_at(x: f32) -> [f32; 4] {
    let k = WING[1..4].iter().filter(|s| s[0] <= x).count();
    let (a, b) = (WING[k], WING[k + 1]);
    let t = ((x - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// How far (m) the wings have drawn together at `x`: their tips meet over the rump.
fn wing_closes(x: f32) -> f32 {
    0.3 * (x + 0.06).min(0.)
}

fn wings(layers: &mut Vec<(Builder, Rgb)>, paint: &Paint, chick: bool) {
    let part = Builder::default;
    let both = |b: &mut Builder, sections: &[[f32; 4]], out: f32| {
        let mut wing = part();
        profile(&mut wing, sections, 0.);
        for side in [-1.0f32, 1.] {
            b.append_with(&wing, |p| p + Vec3::Z * side * (out + wing_closes(p.x)));
        }
    };
    let (mut wing, mut patch, mut bars) = (part(), part(), part());
    if chick {
        let stub = [
            [-0.06, 0.05, 0.01, 0.006],
            [0.0, 0.055, 0.024, 0.012],
            [0.05, 0.055, 0.012, 0.006],
        ];
        both(&mut wing, &stub, 0.092);
        layers.push((wing, paint.wing));
        return;
    }
    both(&mut wing, &WING, WING_OUT_M);
    // Flush with the wing's lower edge, under the longer feathers.
    let band = |from: f32, to: f32| {
        [from, 0.5 * (from + to), to].map(|x| {
            let [x, y, high, wide] = wing_at(x);
            [x, y - 0.0045, high - 0.0032, wide + 0.0011]
        })
    };
    both(&mut patch, &band(-0.115, -0.065), WING_OUT_M);
    for (from, to) in [(-0.124, -0.1155), (-0.0645, -0.056)] {
        both(&mut bars, &band(from, to), WING_OUT_M);
    }
    layers.extend([(wing, paint.wing), (patch, paint.patch), (bars, paint.bars)]);
    if let Some(colour) = paint.sails {
        // Two fins that stand up from the back.
        let mut sails = part();
        for side in [-1.0f32, 1.] {
            // They lean outward.
            let at = |[x, y]: [f32; 2]| Vec3::new(x, y, side * (0.062 + 0.28 * (y - 0.085)));
            let outline = [
                [-0.03, 0.082],
                [-0.125, 0.078],
                [-0.142, 0.108],
                [-0.138, 0.14],
                [-0.115, 0.164],
                [-0.08, 0.17],
                [-0.05, 0.156],
                [-0.052, 0.12],
            ]
            .map(at);
            let n = outline.len();
            let thick = Vec3::Z * side * 0.002;
            let points: Vec<Vec3> = (outline.iter().map(|p| *p + thick))
                .chain(outline.iter().map(|p| *p - thick))
                .collect();
            let mut tris = Vec::new();
            // From the inner corner, which sees them all.
            for k in 0..n - 2 {
                let (a, b) = ((k + n) % n, (k + n + 1) % n);
                tris.extend([[n - 1, a, b], [2 * n - 1, n + b, n + a]]);
            }
            for k in 0..n {
                let j = (k + 1) % n;
                tris.extend([[k, k + n, j + n], [k, j + n, j]]);
            }
            // Drawn the other way round on the other side.
            if side > 0. {
                tris.iter_mut().for_each(|t| t.swap(1, 2));
            }
            sails.add(&points, &tris);
        }
        layers.push((sails, colour));
    }
}

/// The legs and the webbed feet of one that stands, its body [`LEGS_M`] `long` up.
fn legs(b: &mut Builder, long: f32) {
    let down = LEGS_M * long;
    for side in [-1.0f32, 1.] {
        let at = |x: f32, y: f32| Vec3::new(x, y, side * 0.045);
        let ankle = at(0.012, 0.012 - down);
        taper(b, at(0.0, -0.03), ankle, 0.013, 0.0075);
        let toe = |out: f32| ankle + Vec3::new(0.062 - 0.012 * out.abs(), -0.008, 0.03 * out);
        let up = Vec3::Y * 0.007;
        let points = [ankle + up, ankle - up, toe(-1.), toe(0.), toe(1.)];
        b.add(
            &points,
            &[
                [0, 3, 2],
                [0, 4, 3],
                [1, 2, 3],
                [1, 3, 4],
                [0, 2, 1],
                [0, 1, 4],
            ],
        );
    }
}

/// A bent limb in the plane of the body's middle, round at each place of `path`.
fn tube(b: &mut Builder, path: &[(Vec3, f32)]) {
    const ROUND: usize = 10;
    let ring = |k: usize| {
        let (before, after) = (
            path[k.saturating_sub(1)].0,
            path[(k + 1).min(path.len() - 1)].0,
        );
        let front = (after - before).normalize().cross(Vec3::Z);
        std::array::from_fn::<_, ROUND, _>(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / ROUND as f32).sin_cos();
            path[k].0 + path[k].1 * (front * c + Vec3::Z * s)
        })
    };
    for k in 1..path.len() {
        let (low, high) = (ring(k - 1), ring(k));
        for i in 0..ROUND {
            let j = (i + 1) % ROUND;
            b.add(&[low[i], low[j], high[j], high[i]], &[[0, 2, 1], [0, 3, 2]]);
        }
    }
    for (k, turned) in [(0, false), (path.len() - 1, true)] {
        let edge = ring(k);
        for i in 1..ROUND - 1 {
            let face = if turned { [0, 2, 1] } else { [0, 1, 2] };
            b.add(&[edge[0], edge[i], edge[i + 1]], &[face]);
        }
    }
}

/// The neck's joint, from where the head turns, and how thick (m) the neck is there: a ball, so that
/// it stays in the breast whichever way the head is laid.
const NECK: Vec3 = Vec3::new(0.134, 0.082, 0.);
const NECK_R_M: f32 = 0.044;

/// The head's turn with the bill tucked into the back.
pub fn tucked() -> Quat {
    Quat::from_rotation_z(0.72) * Quat::from_rotation_y(2.85)
}

/// The neck's foot on the breast, up to its joint.
fn neck_foot() -> Builder {
    let mut b = Builder::default();
    tube(
        &mut b,
        &[(Vec3::new(0.118, 0.046, 0.), 0.056), (NECK, NECK_R_M)],
    );
    b
}

fn head(paint: &Paint, chick: bool) -> Vec<(Builder, Rgb)> {
    let part = Builder::default;
    let up = 0.062 * (paint.neck_long - 1.0);
    let big = if chick { 1.3 } else { 1.0 };
    let skull = Vec3::new(0.172, 0.2 + up, 0.);
    let (mut neck, mut ring) = (part(), part());
    // Up from the breast, a little back, and on into the nape.
    let bend = [
        (NECK, NECK_R_M),
        (Vec3::new(0.137, 0.112 + 0.4 * up, 0.), 0.034),
        (Vec3::new(0.137, 0.142 + 0.7 * up, 0.), 0.0295),
        (Vec3::new(0.145, 0.17 + up, 0.), 0.029),
        (skull + Vec3::new(-0.008, 0., 0.), 0.031),
    ];
    tube(&mut neck, &bend);
    oval(&mut neck, NECK, Vec3::splat(NECK_R_M));
    if paint.ring.is_some() {
        let on = |t: f32| {
            let ((a, thick), (b, thin)) = (bend[1], bend[2]);
            (a.lerp(b, t), thick + (thin - thick) * t + 0.0022)
        };
        tube(&mut ring, &[on(0.0), on(0.42)]);
    }
    let round = |b: &mut Builder, at: Vec3, half: Vec3| oval(b, skull + at * big, half * big);
    let (mut face, mut cap, mut stripe) = (part(), part(), part());
    round(&mut face, Vec3::ZERO, Vec3::new(0.052, 0.041, 0.036));
    round(
        &mut cap,
        Vec3::new(-0.004, 0.0095, 0.),
        Vec3::new(0.0505, 0.0355, 0.0325),
    );
    if paint.stripe.is_some() {
        for side in [-1.0f32, 1.] {
            round(
                &mut stripe,
                Vec3::new(0.008, 0.005, side * 0.0275),
                Vec3::new(0.036, 0.0072, 0.0092),
            );
        }
    }
    if paint.crest == Crest::Swept {
        taper(
            &mut cap,
            skull + Vec3::new(-0.022, 0.012, 0.),
            skull + Vec3::new(-0.078, -0.03, 0.),
            0.03,
            0.008,
        );
    }
    let (mut bill, mut tip) = (part(), part());
    let beak = |x: f32, y: f32, h: f32, w: f32| {
        let at = skull + Vec3::new(x, y, 0.) * big;
        [at.x, at.y, h * big, w * big]
    };
    let short = if chick { 0.7 } else { 1.0 };
    profile(
        &mut bill,
        &[
            beak(0.034, -0.002, 0.024, 0.0185),
            beak(0.034 + 0.022 * short, -0.0105, 0.0165, 0.0165),
            beak(0.034 + 0.048 * short, -0.0185, 0.0108, 0.0185),
            beak(0.034 + 0.064 * short, -0.0205, 0.0085, 0.0195),
        ],
        0.,
    );
    profile(
        &mut tip,
        &[
            beak(0.034 + 0.0638 * short, -0.0205, 0.0087, 0.0197),
            beak(0.034 + 0.075 * short, -0.0225, 0.0068, 0.0165),
            beak(0.034 + 0.082 * short, -0.024, 0.003, 0.0085),
        ],
        0.,
    );
    let mut eyes = part();
    for side in [-1.0f32, 1.] {
        round(
            &mut eyes,
            Vec3::new(0.018, 0.009, side * 0.0322),
            Vec3::splat(0.0058),
        );
    }
    let mut layers = vec![
        (neck, paint.neck),
        (face, paint.face),
        (cap, paint.cap),
        (bill, paint.bill),
        (tip, paint.tip),
        (eyes, EYE),
    ];
    layers.extend(paint.ring.map(|colour| (ring, colour)));
    layers.extend(paint.stripe.map(|colour| (stripe, colour)));
    layers
}

pub fn model(plumage: Plumage) -> Model {
    let (paint, chick) = match plumage {
        Plumage::Drake(kind) => (drake(kind), false),
        Plumage::Plain(kind) => (plain(kind), false),
        Plumage::Duckling => (DUCKLING, true),
    };
    let size = plumage.length_m() / LONG_M;
    let stands = Vec3::Y * LEGS_M * paint.legs_long;
    let mesh = |layers: Vec<(Builder, Rgb)>, lift: Vec3| {
        let sized = layers.into_iter().map(|(b, colour)| {
            let mut out = Builder::default();
            out.append_with(&b, |p| (p + lift) * size);
            (out, colour)
        });
        shaded_mesh_in(&sized.collect::<Vec<_>>(), (TALL_M + lift.y) * size)
    };
    let mut body = Vec::new();
    hull(&mut body, &paint, chick);
    let mut standing = Vec::new();
    hull(&mut standing, &paint, chick);
    let [toes, web] = paddles::foot();
    let darker = paint.legs.map(|c| (f32::from(c) * 0.78) as u8);
    let mut under = Builder::default();
    legs(&mut under, paint.legs_long);
    standing.push((under, paint.legs));
    Model {
        afloat: mesh(body, Vec3::ZERO),
        ashore: mesh(standing, stands),
        head: mesh(head(&paint, chick), Vec3::ZERO),
        necks: [NECK * size, (NECK + stands) * size],
        paddles: [
            mesh(vec![(paddles::shank(), paint.legs)], Vec3::ZERO),
            mesh(vec![(toes, paint.legs), (web, darker)], Vec3::ZERO),
        ],
        hips: paddles::HIPS.map(|hip| hip * size),
        size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::bounds;
    use bevy_transform::components::Transform;

    #[test]
    fn each_duck_is_its_own_size_and_sits_in_the_water() {
        for plumage in Plumage::all() {
            let duck = model(plumage);
            let long = plumage.length_m();
            let ((lo, hi), (_, head_hi)) = (bounds(&duck.afloat), bounds(&duck.head));
            let ratio = (head_hi.x - lo.x) / long;
            assert!((0.8..1.15).contains(&ratio), "{plumage:?}: {ratio}");
            assert!((-0.2..-0.08).contains(&(lo.y / long)), "{plumage:?}: {lo}");
            assert!(head_hi.y > hi.y, "{plumage:?} holds its head up");
            // The neck is inside both, so that a turning head never comes away.
            assert!(duck.necks[0].cmpge(lo).all() && duck.necks[0].cmple(hi).all());
            assert!(duck.afloat.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
        }
    }

    #[test]
    fn one_on_the_bank_stands_on_its_feet() {
        for plumage in Plumage::all() {
            let duck = model(plumage);
            let long = plumage.length_m();
            let (lo, hi) = bounds(&duck.ashore);
            assert!((lo.y / long).abs() < 0.02, "{plumage:?}: {lo}");
            let (afloat_lo, afloat_hi) = bounds(&duck.afloat);
            assert!(hi.y - lo.y > afloat_hi.y - afloat_lo.y, "{plumage:?}");
        }
    }

    #[test]
    fn a_tucked_head_leaves_nothing_in_front_of_the_breast() {
        for plumage in Plumage::all() {
            let duck = model(plumage);
            let (lo, hi) = bounds(&duck.afloat);
            let neck = duck.necks[0];
            let head = duck.head.translated_by(-neck).rotated_by(tucked());
            let (head_lo, head_hi) = bounds(&head.translated_by(neck));
            let long = plumage.length_m();
            assert!(head_hi.x < hi.x + 0.005 * long, "{plumage:?}: {head_hi}");
            assert!(
                head_lo.y > lo.y && head_lo.x > lo.x,
                "{plumage:?}: {head_lo}"
            );
        }
    }

    #[test]
    fn its_feet_push_back_spread_and_come_forward_folded_under_the_water() {
        let duck = model(Plumage::Plain(Duck::Mallard));
        let toes = Vec3::NEG_Y * 0.06;
        let steps = 200;
        let at = |k: usize| Stroke::at(k as f32 / steps as f32, 1.0);
        let place = |k| at(k).place(Transform::IDENTITY, duck.hips[0], duck.size)[1];
        for k in 0..steps {
            let (now, next) = (place(k), place(k + 1));
            let (from, to) = (now.transform_point(toes), next.transform_point(toes));
            assert!(from.y < -0.06 && now.translation.y < -0.06, "{k}: {from}");
            assert!(from.distance(to) < 0.02, "{k}: it jumps");
            // Wide on the way back, and never wide halfway on the way forward.
            if to.x < from.x - 1e-3 && k < 85 {
                assert!(at(k).spread > 0.95, "{k}");
            }
        }
        let (forward, back) = (at(0), at(90));
        assert!(forward.shank > 0.5 && back.shank < -0.7);
        assert!(at(145).spread < 0.4, "folded");
        // Slack legs trail.
        assert_eq!(Stroke::at(0.1, 0.0), Stroke::at(0.8, 0.0));
        let ((lazy, _), (busy, _)) = (paddling(0.57, 0.0), paddling(0.57, 0.4));
        assert!(busy > 3.0 * lazy && paddling(0.17, 0.4).0 > 1.5 * busy);
    }

    #[test]
    fn drakes_that_look_like_hens_wear_their_plumage() {
        assert_eq!(
            Plumage::of(Duck::Mallard, Role::Drake),
            Plumage::Drake(Duck::Mallard)
        );
        assert_eq!(
            Plumage::of(Duck::BlackDuck, Role::Drake),
            Plumage::Plain(Duck::BlackDuck)
        );
        assert_eq!(
            Plumage::of(Duck::Mandarin, Role::Duckling),
            Plumage::Duckling
        );
    }
}
