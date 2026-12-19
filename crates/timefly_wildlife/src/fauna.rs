//! Smaller land animals, island endemics and basking turtles.
use super::*;
use Vec3 as V;
use modern::Animal::{self, *};
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    terrain::{blended_water, swash::swash_crest_m},
};
const DARK: [u8; 3] = [33, 29, 24];

fn layers<const N: usize>(parts: [(Builder, [u8; 3], Motion); N]) -> Model {
    parts
        .into_iter()
        .map(|(b, c, m)| (painted(b, c), m))
        .collect()
}

// Offset plates on the back of a domed shell. Leave the darker base
// visible between the plates and around the rim.
fn shell(b: &mut Builder, centre: V, r: V) {
    for row in 0..4 {
        let count = 4 + row * 3;
        for i in 0..count {
            let point = |u: f32, t: f32| {
                let a =
                    (i as f32 + u + 0.5 * (row % 2) as f32) * std::f32::consts::TAU / count as f32;
                let angle = (row as f32 + t) * 0.371;
                centre + r * V::new(a.cos() * angle.sin(), angle.cos(), a.sin() * angle.sin())
            };
            for j in 0..4 {
                let u = 0.035 + j as f32 * 0.232;
                b.add(
                    &[
                        point(u, 0.05),
                        point(u + 0.232, 0.05),
                        point(u + 0.232, 0.95),
                        point(u, 0.95),
                    ],
                    &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
                );
            }
        }
    }
}
pub fn turtle(giant: bool) -> Model {
    let (mut body, mut plates, mut feet, mut head, mut eyes, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let scale = if giant { 1. } else { 0.235 };
    let p = |x, y, z| V::new(x, y, z) * scale;
    let centre = p(-0.04, 0.39, 0.);
    let r = p(0.688, if giant { 0.56 } else { 0.315 }, 0.514);
    oval(&mut body, centre, r * V::new(1., 0.49, 1.));
    oval(
        &mut body,
        centre + V::Y * r.y * 0.4,
        r * V::new(0.88, 0.6, 0.88),
    );
    shell(&mut plates, centre, r * 1.045);
    let pivot = p(0.44, 0.397, 0.);
    let skull = if giant {
        p(0.983, 0.682, 0.)
    } else {
        p(0.904, 0.503, 0.)
    };
    let w = if giant { 0.118 } else { 0.093 };
    cenozoic::curve(
        &mut head,
        &[pivot, p(0.723, 0.396, 0.), skull],
        0.143 * scale,
        w * scale,
    );
    oval(&mut head, skull, p(0.184, 0.142, 0.13));
    oval(
        &mut jaw,
        skull + p(0.07, -0.101, 0.),
        p(0.112, 0.055, 0.098),
    );
    for d in [-1., 1.] {
        oval(
            &mut eyes,
            skull + p(0.079, 0.051, d * 0.109),
            V::splat(0.027 * scale),
        );
        for side in [-1., 1.] {
            let foot = p(side * 0.476, 0.084, d * 0.404);
            taper(
                &mut feet,
                p(side * 0.32, 0.386, d * 0.266),
                foot,
                0.155 * scale,
                w * scale,
            );
            oval(&mut feet, foot, p(0.141, 0.092, 0.119));
            for i in -1..=1 {
                let a = foot + p(0.104, -0.034, 0.052 * i as f32);
                taper(
                    &mut plates,
                    a,
                    a + p(0.056, -0.025, 0.),
                    0.025 * scale,
                    0.009 * scale,
                );
            }
        }
    }
    taper(
        &mut feet,
        p(-0.53, 0.32, 0.),
        p(-0.84, 0.16, 0.),
        0.059 * scale,
        0.009 * scale,
    );
    let skin = if giant {
        [114, 102, 84]
    } else {
        [118, 137, 65]
    };
    let look = Motion::Head(pivot, Style::Grazer);
    layers([
        (body, [53, 47, 38], Motion::Still),
        (
            plates,
            if giant { [94, 80, 60] } else { [79, 91, 43] },
            Motion::Still,
        ),
        (feet, skin, Motion::Still),
        (head, skin, look),
        (eyes, DARK, look),
        (jaw, skin, Motion::Chew(skull - p(0., 0.08, 0.))),
    ])
}

pub fn iguana(marine: bool) -> Model {
    let (mut body, mut crest, mut head, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = V::new;
    let coat = if marine { [60, 65, 62] } else { [190, 133, 44] };
    let trim = if marine {
        [111, 103, 94]
    } else {
        [238, 184, 59]
    };
    oval(&mut body, v(0., 0.124, 0.), v(0.32, 0.117, 0.13));
    cenozoic::curve(
        &mut body,
        &[
            v(-0.2, 0.121, 0.),
            v(-0.426, 0.07, 0.),
            v(-0.69, 0.032, 0.1),
            v(-0.97, 0.022, 0.075),
        ],
        0.097,
        0.008,
    );
    for i in 0..16 {
        let f = i as f32 / 15.;
        let a = v(
            0.287 - 0.64 * f,
            0.234 - 0.125 * (2. * f - 0.85).powi(2),
            0.,
        );
        taper(
            &mut crest,
            a,
            a + v(-0.034, 0.126 - 0.067 * f, 0.),
            0.026,
            0.002,
        );
    }
    let pivot = v(0.232, 0.17, 0.);
    oval(&mut head, v(0.354, 0.199, 0.), v(0.165, 0.119, 0.119));
    oval(
        &mut head,
        v(0.446, 0.177, 0.),
        v(if marine { 0.09 } else { 0.124 }, 0.075, 0.092),
    );
    for d in [-1., 1.] {
        oval(&mut eyes, v(0.42, 0.237, d * 0.098), V::splat(0.021));
        oval(
            &mut head,
            v(0.329, 0.151, d * 0.099),
            v(0.079, 0.077, 0.041),
        );
        for s in [-1., 1.] {
            let knee = v(0.126 * s, 0.118, d * 0.225);
            let foot = v(0.239 * s, 0.024, d * 0.248);
            taper(
                &mut body,
                v(s * 0.189, 0.128, d * 0.063),
                knee,
                0.066,
                0.042,
            );
            taper(&mut body, knee, foot, 0.041, 0.023);
            for i in -2..=2 {
                taper(
                    &mut crest,
                    foot,
                    foot + v(0.073, -0.021, i as f32 * 0.026),
                    0.011,
                    0.003,
                );
            }
        }
    }
    let look = Motion::Head(pivot, Style::Hunter);
    layers([
        (body, coat, Motion::Still),
        (crest, trim, Motion::Still),
        (head, coat, look),
        (eyes, DARK, look),
    ])
}

/// The pale piping and black shoulder sash follow the same rings as the flanks.
/// Angles run from the spine down to the belly on each side.
pub fn giant_anteater() -> Model {
    const GREY: [u8; 3] = [119, 111, 100];
    let v = V::new;
    let mut body = Builder::default();
    let mut cream = Builder::default();
    let mut black = Builder::default();
    let mut brush = Builder::default();
    let mut head = Builder::default();
    let mut face = Builder::default();

    // x, centre height, vertical and lateral radii, top and bottom of sash.
    let rings = [
        [-0.48, 0.53, 0.07, 0.07, 0.35, 0.4],
        [-0.36, 0.53, 0.21, 0.16, 0.35, 0.4],
        [-0.19, 0.54, 0.26, 0.19, 0.45, 0.48],
        [0.01, 0.52, 0.26, 0.18, 0.87, 1.39],
        [0.20, 0.49, 0.24, 0.17, 1.25, 2.30],
        [0.35, 0.49, 0.18, 0.14, 1.50, 2.96],
        [0.43, 0.49, 0.11, 0.10, 1.60, 3.00],
    ];
    for side in [-1., 1.] {
        let flank = |[x, y, h, w, top, bottom]: [f32; 6]| {
            [
                0.,
                top * 0.45,
                top - 0.13,
                top,
                (top + bottom) / 2.,
                bottom,
                bottom + 0.10,
                (std::f32::consts::PI + bottom + 0.10) / 2.,
                std::f32::consts::PI,
            ]
            .map(|a| v(x, y + h * a.cos(), side * w * a.sin()))
        };
        for (i, pair) in rings.windows(2).enumerate() {
            let (a, b) = (flank(pair[0]), flank(pair[1]));
            for j in 0..a.len() - 1 {
                let fur = match j {
                    2 | 5 if i >= 2 => &mut cream,
                    3 | 4 if i >= 2 => &mut black,
                    _ => &mut body,
                };
                let points = [a[j], a[j + 1], b[j + 1], b[j]];
                fur.add(
                    &points,
                    if side > 0. {
                        &[[0, 1, 2], [0, 2, 3]]
                    } else {
                        &[[0, 2, 1], [0, 3, 2]]
                    },
                );
            }
        }

        // Dark haunches and banded, knuckle-walking forelegs.
        let z = 0.117 * side;
        oval(&mut body, v(-0.30, 0.37, z), v(0.145, 0.23, 0.098));
        taper(
            &mut body,
            v(-0.34, 0.24, z),
            v(-0.32, 0.055, z),
            0.080,
            0.043,
        );
        oval(&mut body, v(-0.28, 0.044, z), v(0.093, 0.044, 0.055));
        oval(&mut cream, v(0.22, 0.30, z), v(0.097, 0.16, 0.077));
        taper(
            &mut cream,
            v(0.21, 0.30, z),
            v(0.30, 0.065, z),
            0.083,
            0.048,
        );
        taper(
            &mut black,
            v(0.255, 0.19, z),
            v(0.28, 0.13, z),
            0.075,
            0.068,
        );
        oval(&mut black, v(0.31, 0.054, z), v(0.073, 0.054, 0.058));
        for toe in -1..=1 {
            let t = z + toe as f32 * 0.024;
            taper(
                &mut cream,
                v(0.36, 0.055, t),
                v(0.39, 0.012, t),
                0.014,
                0.003,
            );
        }
        oval(
            &mut head,
            v(0.493, 0.56, 0.076 * side),
            v(0.041, 0.05, 0.023),
        );
        oval(
            &mut face,
            v(0.501, 0.56, 0.093 * side),
            v(0.023, 0.032, 0.009),
        );
        oval(&mut face, v(0.59, 0.477, 0.075 * side), V::splat(0.014));
    }
    // Round off the open ends under the two moving joints.
    oval(&mut body, v(-0.46, 0.53, 0.), v(0.055, 0.09, 0.09));
    oval(&mut body, v(0.41, 0.49, 0.), v(0.062, 0.12, 0.11));
    // Long trailing locks break up the lower edge of the plume.
    profile(
        &mut brush,
        &[
            [-1.31, 0.12, 0.05, 0.03],
            [-1.14, 0.23, 0.18, 0.09],
            [-0.92, 0.33, 0.25, 0.14],
            [-0.72, 0.41, 0.22, 0.135],
            [-0.55, 0.51, 0.14, 0.11],
            [-0.38, 0.55, 0.08, 0.09],
        ],
        0.,
    );
    // Start each lock inside the tapered brush so no flat ends show.
    for i in 0..7 {
        let t = i as f32 / 6.;
        let x = -0.63 - 0.48 * t;
        let y = 0.45 - 0.22 * t;
        profile(
            &mut brush,
            &[
                [x - 0.24, 0.04 + 0.017 * (i % 2) as f32, 0.009, 0.009],
                [x - 0.15, 0.05 + (y - 0.1) * 0.27, 0.056, 0.055],
                [x - 0.07, y * 0.77, 0.095, 0.082],
                [x, y, 0.055, 0.052],
            ],
            0.,
        );
    }
    profile(
        &mut head,
        &[
            [0.31, 0.49, 0.11, 0.102],
            [0.46, 0.495, 0.12, 0.105],
            [0.58, 0.46, 0.095, 0.081],
            [0.70, 0.395, 0.064, 0.053],
            [0.92, 0.30, 0.043, 0.036],
            [1.01, 0.25, 0.034, 0.031],
        ],
        0.,
    );
    oval(&mut face, v(1.012, 0.25, 0.), v(0.035, 0.034, 0.032));
    let sniff = Motion::Nod(v(0.38, 0.49, 0.), 0.28);
    layers([
        (body, GREY, Motion::Still),
        (cream, [231, 218, 193], Motion::Still),
        (black, [38, 34, 32], Motion::Still),
        (
            brush,
            [85, 76, 69],
            Motion::Swish(v(-0.42, 0.56, 0.), false),
        ),
        (head, GREY, sniff),
        (face, DARK, sniff),
    ])
}

pub fn armadillo() -> Model {
    let (mut armour, mut ridges, mut head, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = V::new;
    oval(&mut armour, v(0., 0.163, 0.), v(0.316, 0.174, 0.164));
    for i in -4..=4 {
        oval(
            &mut ridges,
            v(0.032 * i as f32, 0.163, 0.),
            v(0.014, 0.186, 0.177) * (1. - 0.005 * (i * i) as f32),
        );
    }
    cenozoic::curve(
        &mut armour,
        &[
            v(-0.244, 0.146, 0.),
            v(-0.366, 0.061, 0.),
            v(-0.556, 0.018, 0.05),
        ],
        0.047,
        0.007,
    );
    let pivot = v(0.234, 0.164, 0.);
    oval(&mut head, v(0.314, 0.168, 0.), v(0.107, 0.084, 0.084));
    taper(
        &mut head,
        v(0.356, 0.164, 0.),
        v(0.501, 0.072, 0.),
        0.07,
        0.024,
    );
    oval(&mut eyes, v(0.502, 0.069, 0.), V::splat(0.022));
    for d in [-1., 1.] {
        oval(&mut eyes, v(0.367, 0.193, 0.067 * d), V::splat(0.012));
        taper(
            &mut head,
            v(0.287, 0.21, 0.048 * d),
            v(0.248, 0.328, 0.082 * d),
            0.033,
            0.014,
        );
        for s in [-1., 1.] {
            let foot = v(0.193 * s, 0.026, 0.113 * d);
            taper(
                &mut armour,
                v(0.16 * s, 0.151, 0.091 * d),
                foot,
                0.051,
                0.031,
            );
            oval(&mut ridges, foot, v(0.065, 0.028, 0.034));
        }
    }
    let look = Motion::Head(pivot, Style::Grazer);
    layers([
        (armour, [104, 84, 70], Motion::Still),
        (ridges, [157, 131, 103], Motion::Still),
        (head, [134, 107, 87], look),
        (eyes, DARK, look),
    ])
}

pub fn ostrich() -> Model {
    let (mut feathers, mut white, mut legs, mut head, mut eyes, mut beak) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let v = V::new;
    oval(&mut feathers, v(0., 1.266, 0.), v(0.626, 0.463, 0.435));
    oval(&mut white, v(-0.557, 1.51, 0.), v(0.267, 0.166, 0.292));
    for d in [-1., 1.] {
        oval(
            &mut feathers,
            v(-0.02, 1.329, 0.325 * d),
            v(0.49, 0.265, 0.153),
        );
        oval(
            &mut white,
            v(-0.237, 1.163, 0.37 * d),
            v(0.273, 0.092, 0.086),
        );
        let foot = v(0., 0.058, d * 0.197);
        cenozoic::curve(
            &mut legs,
            &[
                v(0., 1.121, 0.19 * d),
                v(0.094, 0.913, 0.214 * d),
                v(-0.167, 0.566, 0.22 * d),
                foot,
            ],
            0.107,
            0.041,
        );
        for z in [0., 0.076] {
            taper(
                &mut legs,
                foot,
                foot + v(0.255 - z, -0.035, z * d),
                0.054,
                0.017,
            );
        }
    }
    let pivot = v(0.569, 2.398, 0.);
    cenozoic::curve(
        &mut legs,
        &[
            v(0.292, 1.447, 0.),
            v(0.526, 1.737, 0.),
            v(0.52, 2.129, 0.),
            pivot,
        ],
        0.145,
        0.072,
    );
    oval(
        &mut head,
        pivot + v(0.045, 0.065, 0.),
        v(0.155, 0.139, 0.124),
    );
    taper(
        &mut beak,
        pivot + v(0.126, 0.041, 0.),
        pivot + v(0.332, 0.016, 0.),
        0.08,
        0.019,
    );
    for d in [-1., 1.] {
        oval(
            &mut eyes,
            pivot + v(0.104, 0.098, d * 0.107),
            V::splat(0.034),
        );
    }
    let look = Motion::Head(pivot, Style::Bird);
    layers([
        (feathers, [39, 37, 35], Motion::Breathe),
        (white, [244, 233, 207], Motion::Breathe),
        (legs, [194, 145, 114], Motion::Still),
        (head, [201, 169, 138], look),
        (eyes, DARK, look),
        (beak, [224, 147, 91], look),
    ])
}

pub fn emu() -> Model {
    let [
        mut plumage,
        mut mantle,
        mut neck_skin,
        mut nape,
        mut thighs,
        mut legs,
        mut head_skin,
        mut crown,
        mut beak,
        mut eyes,
    ] = std::array::from_fn(|_| Builder::default());
    let v = V::new;
    oval(&mut plumage, v(-0.06, 0.98, 0.), v(0.48, 0.34, 0.33));
    oval(&mut plumage, v(0.22, 1.07, 0.), v(0.24, 0.23, 0.24));
    oval(&mut plumage, v(-0.38, 0.91, 0.), v(0.28, 0.28, 0.28));
    oval(&mut mantle, v(-0.14, 1.12, 0.), v(0.42, 0.22, 0.28));
    oval(&mut mantle, v(-0.46, 0.84, 0.), v(0.22, 0.24, 0.24));
    for i in -2..=2 {
        let fi = i as f32;
        let z = fi * 0.088;
        taper(
            &mut mantle,
            v(-0.44, 0.88, z),
            v(-0.62 + 0.03 * fi.abs(), 0.50 + 0.04 * fi.abs(), z * 1.1),
            0.095,
            0.018,
        );
    }
    cenozoic::curve(
        &mut mantle,
        &[v(0.24, 1.10, 0.), v(0.35, 1.24, 0.), v(0.39, 1.36, 0.)],
        0.15,
        0.086,
    );
    let pivot = v(0.45, 1.66, 0.);
    cenozoic::curve(
        &mut neck_skin,
        &[v(0.38, 1.32, 0.), v(0.43, 1.50, 0.), pivot],
        0.088,
        0.060,
    );
    cenozoic::curve(
        &mut nape,
        &[v(0.34, 1.32, 0.), v(0.39, 1.50, 0.), v(0.41, 1.65, 0.)],
        0.056,
        0.036,
    );
    for d in [-1., 1.] {
        taper(
            &mut thighs,
            v(-0.02, 0.86, 0.165 * d),
            v(0.04, 0.68, 0.17 * d),
            0.11,
            0.070,
        );
        let foot = v(0.0, 0.046, 0.165 * d);
        cenozoic::curve(
            &mut legs,
            &[v(0.04, 0.72, 0.17 * d), v(-0.11, 0.44, 0.175 * d), foot],
            0.066,
            0.034,
        );
        for (len, z_off) in [(0.19, 0.), (0.145, -0.068), (0.145, 0.068)] {
            taper(
                &mut legs,
                foot,
                foot + v(len, -0.028, z_off),
                0.036,
                0.012,
            );
        }
    }
    oval(
        &mut head_skin,
        pivot + v(0.04, 0.045, 0.),
        v(0.118, 0.088, 0.082),
    );
    oval(
        &mut crown,
        pivot + v(0.015, 0.092, 0.),
        v(0.108, 0.056, 0.076),
    );
    taper(
        &mut crown,
        pivot + v(-0.01, 0.11, 0.),
        pivot + v(-0.07, 0.125, 0.),
        0.042,
        0.016,
    );
    taper(
        &mut beak,
        pivot + v(0.115, 0.035, 0.),
        pivot + v(0.255, 0.012, 0.),
        0.052,
        0.014,
    );
    for d in [-1., 1.] {
        oval(
            &mut eyes,
            pivot + v(0.082, 0.066, d * 0.072),
            V::splat(0.024),
        );
    }
    let look = Motion::Head(pivot, Style::Bird);
    layers([
        (plumage, [92, 76, 60], Motion::Breathe),
        (mantle, [58, 47, 38], Motion::Breathe),
        (neck_skin, [124, 136, 152], Motion::Still),
        (nape, [44, 38, 34], Motion::Still),
        (thighs, [72, 59, 47], Motion::Still),
        (legs, [88, 82, 76], Motion::Still),
        (head_skin, [124, 136, 152], look),
        (crown, [44, 38, 34], look),
        (beak, [48, 46, 48], look),
        (eyes, DARK, look),
    ])
}

pub fn dodo() -> Model {
    let v = V::new;
    let [
        mut body,
        mut wings,
        mut curls,
        mut legs,
        mut head,
        mut dark,
        mut bill,
    ] = std::array::from_fn(|_| Builder::default());
    oval(&mut body, v(-0.035, 0.462, 0.), v(0.374, 0.294, 0.238));
    oval(&mut body, v(0.181, 0.581, 0.), v(0.178, 0.224, 0.174));
    let pivot = v(0.247, 0.765, 0.);
    taper(&mut body, v(0.159, 0.593, 0.), pivot, 0.16, 0.089);
    // Short, swept wings and the upturned fan of pale tail plumes.
    for d in [-1., 1.] {
        oval(
            &mut wings,
            v(0.01, 0.513, d * 0.216),
            v(0.148, 0.093, 0.057),
        );
        for i in 0..3 {
            let f = i as f32;
            taper(
                &mut curls,
                v(-0.066, 0.52 - f * 0.024, d * 0.243),
                v(-0.228 + 0.029 * f, 0.431 - 0.026 * f, d * 0.257),
                0.031,
                0.008,
            );
        }
        let ankle = v(-0.023, 0.048, 0.107 * d);
        let hock = v(-0.075, 0.174, 0.107 * d);
        taper(&mut legs, v(0.03, 0.327, 0.107 * d), hock, 0.062, 0.036);
        taper(&mut legs, hock, ankle, 0.036, 0.026);
        for z in [-0.071_f32, 0., 0.071] {
            taper(
                &mut legs,
                ankle,
                ankle + v(0.161 - z.abs() * 0.65, -0.034, z),
                0.025,
                0.012,
            );
        }
        taper(&mut legs, ankle, ankle + v(-0.075, -0.032, 0.), 0.023, 0.01);
    }
    for i in -2..=2 {
        let f = i as f32;
        let z = f * 0.047;
        let y = 0.788 - 0.033 * f.abs();
        cenozoic::curve(
            &mut curls,
            &[
                v(-0.284, 0.595, z),
                v(-0.432, y - 0.074, z),
                v(-0.421, y, z),
                v(-0.349, y + 0.012, z),
            ],
            0.054,
            0.012,
        );
    }
    oval(&mut head, v(0.304, 0.794, 0.), v(0.137, 0.128, 0.114));
    // The entire bill, including its contrasting hooked tip, tracks the fly.
    taper(
        &mut dark,
        v(0.377, 0.794, 0.),
        v(0.552, 0.771, 0.),
        0.079,
        0.054,
    );
    oval(&mut bill, v(0.556, 0.784, 0.), v(0.079, 0.067, 0.06));
    taper(
        &mut bill,
        v(0.598, 0.79, 0.),
        v(0.639, 0.711, 0.),
        0.044,
        0.022,
    );
    taper(
        &mut bill,
        v(0.639, 0.711, 0.),
        v(0.606, 0.68, 0.),
        0.022,
        0.004,
    );
    for d in [-1., 1.] {
        oval(&mut bill, v(0.366, 0.832, d * 0.095), V::splat(0.028));
        oval(&mut dark, v(0.371, 0.833, d * 0.109), V::splat(0.02));
    }
    let look = Motion::Head(pivot, Style::Bird);
    layers([
        (body, [129, 121, 111], Motion::Still),
        (wings, [90, 83, 79], Motion::Still),
        (curls, [241, 228, 197], Motion::Still),
        (legs, [200, 142, 61], Motion::Still),
        (head, [98, 94, 93], look),
        (dark, DARK, look),
        (bill, [226, 168, 84], look),
    ])
}

use timefly_core::fauna::{dodo_range, galapagos, galapagos_animal, turtle_nesting};

pub fn special(h: &herds::Habitat<'_>, seed: u32) -> Option<(Animal, DVec3, f32)> {
    let g = &h.view.grid;
    let c = h.centre;
    let id = herds::mix(seed ^ 0xc5a39a27);
    if id % 10 >= 3 {
        return None;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(g.spec.frame().local_to_dir(c.x, c.y)));
    let gal = galapagos(lat, lon);
    let dodo = dodo_range(g.spec.snapshot, lat, lon);
    if !dodo && (!g.spec.snapshot.is_recent() || (!gal && !turtle_nesting(lat, lon))) {
        return None;
    }
    let shore = Shore { h };
    let (kind, pos, yaw) = if dodo {
        if shore.ground(c) <= 0. {
            return None;
        }
        (Dodo, c, (id % 628) as f32 * 0.01)
    } else if gal {
        let kind = shore.galapagos(lat, lon, id)?;
        (kind, c, (id % 628) as f32 * 0.01)
    } else {
        let (pos, yaw) = shore.nesting_beach()?;
        (Turtle, pos, yaw)
    };
    shore.fits(kind, pos).then(|| {
        let y = shore.ground(pos);
        (kind, DVec3::new(pos.x, y as f64, pos.y), yaw)
    })
}

/// The ground and water round a habitat's centre, for its island and shore animals.
struct Shore<'a, 'b> {
    h: &'a herds::Habitat<'b>,
}

impl Shore<'_, '_> {
    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(self.h.view.grid, self.h.view.settings, p.x, p.y, 0)
    }

    /// Off the water and above the swash.
    fn dry(&self, p: DVec2) -> bool {
        let g = &self.h.view.grid;
        let w = blended_water(g, p.x, p.y);
        w.ribbon_m < 0. || (self.ground(p) > w.level_m && swash_crest_m(g, p.x, p.y) <= 0.)
    }

    /// Calm, shallow-banked standing or slow water a turtle comes ashore from.
    fn wet(&self, p: DVec2) -> bool {
        let w = blended_water(self.h.view.grid, p.x, p.y);
        w.level_m > 0.5
            && w.ribbon_m >= 0.
            && w.thickness_m > 0.
            && w.flow[0].hypot(w.flow[1]) < 1.5
    }

    /// The Galápagos animal at the centre: by its height and whether the sea lies within 65 m.
    fn galapagos(&self, lat: f64, lon: f64, id: u32) -> Option<Animal> {
        let c = self.h.centre;
        let y = self.ground(c);
        let coast = y < 14.
            && (0..8).any(|j| {
                let p = c + DVec2::from_angle(j as f64 * std::f64::consts::FRAC_PI_4) * 65.;
                let w = blended_water(self.h.view.grid, p.x, p.y);
                w.level_m.abs() < 0.05 && w.thickness_m > 0.
            });
        galapagos_animal(lat, lon, y, coast, id)
    }

    /// A nesting turtle's spot and heading: straddling the bank, then just far enough inland
    /// for the whole shell (standing water can wash up a gentle bank, so the head keeps above
    /// the crest too), facing the water, and near its level.
    fn nesting_beach(&self) -> Option<(DVec2, f32)> {
        let c = self.h.centre;
        let centre_wet = self.wet(c);
        let end = (0..8).find_map(|i| {
            let p = c + DVec2::from_angle(i as f64 * std::f64::consts::FRAC_PI_4) * 23.;
            (self.wet(p) != centre_wet).then_some(p)
        })?;
        let (mut a, mut b) = if centre_wet { (end, c) } else { (c, end) };
        let axis = (b - a).normalize();
        for _ in 0..10 {
            let mid = (a + b) * 0.5;
            if self.wet(mid) {
                b = mid;
            } else {
                a = mid;
            }
        }
        if !self.wet(b + axis * 0.25) {
            return None;
        }
        let pos = (0..=25)
            .map(|step| a - axis * (0.59 + f64::from(step)))
            .take_while(|p| (*p - c).abs().max_element() < 29.)
            .find(|&p| self.dry(p) && self.dry(p + axis * 0.23))?;
        let level = blended_water(self.h.view.grid, b.x, b.y).level_m;
        if (self.ground(pos) - level).abs() > 0.85 {
            return None;
        }
        Some((pos, (-axis.y).atan2(axis.x) as f32))
    }

    /// Whether `kind` fits at `pos`: dry, not cleared, clear of trunks, and level and dry
    /// across its body.
    fn fits(&self, kind: Animal, pos: DVec2) -> bool {
        if !self.dry(pos) || (self.h.cleared)(pos.x, pos.y) {
            return false;
        }
        let y = self.ground(pos);
        let (radius, tolerance) = match kind {
            Dodo => (0.46, 0.064),
            Tortoise => (0.62, 0.086),
            Turtle => (0.16, 0.023),
            _ => (0.31, 0.049),
        };
        if self
            .h
            .trees
            .iter()
            .any(|(t, r)| pos.distance(*t) < radius + r + 0.46)
        {
            return false;
        }
        [DVec2::X, -DVec2::X, DVec2::Y, -DVec2::Y]
            .into_iter()
            .all(|dir| {
                let p = pos + dir * radius;
                self.dry(p) && (self.ground(p) - y).abs() <= tolerance
            })
    }
}

#[cfg(test)]
pub fn sampled_animals() -> [Animal; 6] {
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    let encounter =
        |lat: f64, lon: f64, level: f32, slope: f32, x: f64, river: bool, expected: Animal| {
            let mut view = crate::test_support::bank(level, slope, river);
            let spec = &mut std::sync::Arc::get_mut(&mut view.grid).unwrap().spec;
            if expected == Dodo {
                spec.snapshot = timefly_core::deep_time::YearsBp::of_year(1699);
            }
            spec.center = geo_to_render(latlon_to_geo(lat, lon));
            let land = view.land();
            let habitat = herds::Habitat {
                view: &land,
                centre: DVec2::new(x, 0.),
                forest: &[],
                trees: &[],
                cleared: &|_, _| false,
            };
            let (s, p, _) = (0..300)
                .filter_map(|seed| special(&habitat, seed))
                .find(|(s, _, _)| *s == expected)
                .unwrap_or_else(|| panic!("missing {expected:?}"));
            assert!(p.y > level as f64);
            if expected == Turtle {
                assert!((-27.0..-0.5).contains(&p.x));
                assert!(swash_crest_m(&view.grid, p.x, p.z) <= 0.);
                if river {
                    assert!(p.x > -1.);
                }
            }
            s
        };
    [
        encounter(-20.24, 57.55, 0., 0.024, -1500., false, Dodo),
        encounter(-0.63, -90.35, 0., 0.024, -1500., false, Tortoise),
        encounter(-0.63, -90.35, 0., 0.024, -1500., false, LandIguana),
        encounter(-0.63, -90.35, 0., 0.024, -30., false, MarineIguana),
        encounter(32., -86., 125., 0.025, -4., false, Turtle),
        encounter(32., -86., 125., 0.025, -4., true, Turtle),
    ]
}
