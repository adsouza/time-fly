//! The Chauvet cave above the Ardèche: lions, rhinos and horses drawn in charcoal 36,000 years ago, in a
//! hall that a fall of rock shut for more than 20,000 years.
use super::cave::{Cave, FLOOR_M, Lining, Side, edges};
use super::cosquer::BISON;
use super::figures::{
    Figure, Ink, Pose, Wall, dab, draw, fill, line, pose, rounded, stencil, trace,
};
use super::rock::{Rock, boulder, chance, corner, ease, noise};
use super::*;

const LIMESTONE: [Colour; 3] = [[176, 168, 150], [198, 190, 170], [216, 208, 188]];
/// The plateau over it: cold steppe, and holm oak and box since.
const STEPPE: [Colour; 3] = [[142, 138, 104], [158, 152, 116], [176, 168, 134]];
const GARRIGUE: [Colour; 3] = [[90, 106, 66], [112, 124, 82], [150, 150, 112]];
const PALE: [Colour; 3] = [[218, 198, 160], [230, 212, 176], [240, 224, 192]];
const LINING: Lining = Lining {
    bench: [[158, 112, 78], [172, 126, 90], [184, 140, 104]],
    wall: PALE,
    roof: [[190, 158, 118], [206, 176, 136], [220, 194, 156]],
    floor: [[150, 116, 84], [162, 128, 95], [174, 142, 108]],
};
const DARK: Colour = [44, 40, 36];
const STEEL: Colour = [146, 152, 156];
const BONE: Colour = [226, 214, 188];

const BLACK: Colour = [46, 40, 38];
const RED: Colour = [170, 66, 42];

/// Where the cliff stands, and the mouth's half width and height (m).
const FACE_Z: f32 = 30.;
const MOUTH: Vec2 = Vec2::new(2.8, 4.8);
/// The cliff's half length across the way in, and its height (m).
const HILL: Vec2 = Vec2::new(44., 24.);
/// The ends (z) of the hall's flat walls, from the way in to the far end.
const HALL: [f32; 2] = [15., -12.];

const CAVE: Cave = Cave {
    front: FACE_Z,
    end: -15.5,
    half: &[[-15.5, 3.], [-12., 6.2], [15., 6.2], [19., 3.], [30., 3.5]],
    bench: &[[-15.5, 1.3], [-12., 1.5], [15., 1.5], [19., 1.3]],
    spring: &[[-15.5, 3.4], [-12., 5.6], [15., 5.6], [19., 3.6]],
    ceiling: &[[-15.5, 4.6], [-12., 8.2], [15., 8.2], [19., 5.6]],
    lining: LINING,
    seed: 401,
};

/// The mouth's height at `x`.
fn arch(x: f32) -> f32 {
    MOUTH.y * (1. - (x / MOUTH.x).powi(2)).max(0.).sqrt()
}

pub(super) fn chauvet(s: &mut Site) {
    let open = s.full();
    let section = |x: f32| {
        let out = ease((x.abs() - 3.4) / 3.);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.), seed);
        let foot = if open { arch(x) } else { 0. };
        let turn = FACE_Z - 0.011 * (x.abs() - 6.).max(0.).powi(2);
        let front = turn + (1.5 * wave(6., 403) + 0.8 * wave(2.3, 404)) * out;
        let share = (1. - (x / HILL.x).powi(2)).max(0.02).sqrt();
        let crest = (HILL.y + 1.2 * wave(9., 405)) * share;
        let brink = (16. + 1.6 * wave(7., 406)) * share.powf(1.6);
        let rise = |t: f32| brink + (crest - brink).max(0.) * t;
        let back = |z: f32| z * (1. - 0.45 * (x / HILL.x).powi(2));
        vec![
            corner(front, foot, 7, 0.8 * out, 0),
            corner(
                front - 0.7 * out,
                0.6 * brink.max(foot + 1.),
                5,
                0.9 * out,
                0,
            ),
            corner(front - 1.8 * out, brink, 3, 0.8, 0),
            corner(turn - 8., rise(0.5), 5, 0.8, 1),
            corner(turn - 19., rise(0.93), 6, 0.8, 1),
            corner(-4., crest, 6, 0.8, 1),
            corner(back(-18.), 0.88 * crest, 5, 0.8, 1),
            corner(back(-32.), 0.55 * crest, 4, 0.8, 1),
            corner(back(-43.), 0., 1, 0., 1),
        ]
    };
    let top = if s.phase == Some("painted") {
        STEPPE
    } else {
        GARRIGUE
    };
    let rock = Rock {
        half_m: HILL.x,
        ends_m: 15.,
        step_m: 1.,
        beds_m: Vec2::new(5., 2.1),
        palettes: &[LIMESTONE, top],
        seed: 407,
        section: &section,
    };
    rock.build_over(s, Some(CAVE.hollow()));
    CAVE.build(s, &rock);
    if !open {
        let edge: Vec<Vec3> = (0..=10)
            .map(|i| MOUTH.x * (i as f32 / 5. - 1.))
            .map(|x| Vec3::new(x, arch(x), FACE_Z + 0.15))
            .collect();
        face(s.m.part(DARK), &edge, Vec3::Z);
        return;
    }
    mouth(s);
    bears(s);
    let faded = match s.phase {
        Some("painted") => 0.,
        Some("sealed") => 0.05,
        _ => 0.09,
    };
    let ink = |c: Colour, layer: usize| Ink(blend(c, PALE[1], faded), layer);
    let [left, right] = [
        CAVE.wall(Side::Left, HALL[0]),
        CAVE.wall(Side::Right, HALL[1]),
    ];
    for (k, wall) in [&left, &right].into_iter().enumerate() {
        edges(
            s,
            &CAVE,
            wall,
            HALL[0] - HALL[1],
            CAVE.band(0.),
            411 + k as u32,
        );
    }
    horses(s, &left, &ink);
    lions(s, &right, &ink);
}

/// The ledge outside, the fallen rock, and today's steel.
fn mouth(s: &mut Site) {
    let (w, y) = (MOUTH.x + 0.4, FLOOR_M);
    let stone = s.m.part(LINING.floor[1]);
    let ramp = [
        Vec3::new(-w, y, FACE_Z - 0.4),
        Vec3::new(w, y, FACE_Z - 0.4),
        Vec3::new(w + 0.6, 0., FACE_Z + 3.2),
        Vec3::new(-w - 0.6, 0., FACE_Z + 3.2),
    ];
    face(stone, &ramp, Vec3::Y);
    for x in [-1., 1.] {
        let side = [
            Vec3::new(x * w, y, FACE_Z - 0.4),
            Vec3::new(x * (w + 0.6), 0., FACE_Z + 3.2),
            Vec3::new(x * w, 0., FACE_Z - 0.4),
        ];
        face(stone, &side, Vec3::X * x);
    }
    if s.phase == Some("painted") {
        return;
    }
    // Blocks as big as a room lie before the mouth, with a gap over them that a fly can pass.
    for (i, [x, y, z, r]) in [
        [-2.1, 0.5, 31.6, 1.5],
        [0.6, 0.4, 32., 1.6],
        [2.6, 0.4, 31.4, 1.4],
        [-4.6, 0., 33.6, 2.],
        [4.8, 0., 33.8, 1.9],
        [0.2, 0., 35.2, 1.4],
        [-7.6, 0., 32.8, 1.5],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            LIMESTONE,
            Vec3::new(x, y, z),
            Vec3::new(r, 0.85 * r, r),
            420 + i as u32,
        );
    }
    if s.phase == Some("found") {
        // A walk of steel over the floor, so that nobody treads on the prints of bears.
        s.block(STEEL, [0., 1.5, 1., 27.], FLOOR_M + 0.2, FLOOR_M + 0.28);
        for i in 0..10 {
            let z = -11. + 2.8 * i as f32;
            for x in [-0.5, 0.5] {
                s.rod(
                    STEEL,
                    Vec3::new(x, FLOOR_M, z),
                    Vec3::new(x, FLOOR_M + 1.2, z),
                    0.02,
                );
            }
        }
        for x in [-0.5, 0.5] {
            s.rod(
                STEEL,
                Vec3::new(x, FLOOR_M + 1.2, -12.),
                Vec3::new(x, FLOOR_M + 1.2, 15.),
                0.02,
            );
        }
    }
}

/// Bones of cave bears on the floor, and one skull set on a block of stone.
fn bears(s: &mut Site) {
    let at = Vec3::new(3.4, FLOOR_M, 4.);
    s.block(
        LINING.bench[2],
        [at.x, at.z, 1.1, 0.9],
        FLOOR_M - 0.1,
        FLOOR_M + 0.8,
    );
    let skull = |s: &mut Site, at: Vec3, r: f32| {
        boulder(s, [BONE; 3], at, Vec3::new(1.2, 0.8, 0.9) * r, 431);
        boulder(
            s,
            [BONE; 3],
            at + Vec3::new(-1.3 * r, -0.1 * r, 0.),
            Vec3::new(0.9, 0.45, 0.5) * r,
            432,
        );
    };
    skull(s, at + Vec3::Y * 0.8, 0.24);
    for k in 0..12_usize {
        let r = |salt: usize| chance(4 * k + salt, 433);
        let side = if k % 2 == 0 { -1. } else { 1. };
        let p = Vec3::new(side * (1.3 + 2.9 * r(0)), FLOOR_M + 0.06, -10. + 24. * r(1));
        if k % 4 == 0 {
            skull(s, p, 0.2);
        } else {
            let v = Vec2::from_angle(TAU * r(2)) * 0.28;
            s.rod(
                BONE,
                p - Vec3::new(v.x, 0., v.y),
                p + Vec3::new(v.x, 0., v.y),
                0.045,
            );
        }
    }
}

/// Charcoal: a beast shaded with a finger and drawn round in black.
fn charcoal(
    s: &mut Site,
    wall: &Wall,
    [figure, marks]: [&Figure; 2],
    at: Pose,
    ink: &dyn Fn(Colour, usize) -> Ink,
    layer: usize,
    shade: f32,
) {
    draw(
        s,
        wall,
        figure,
        at,
        [Some(ink(blend(BLACK, PALE[1], shade), layer)), None],
    );
    trace(s, wall, figure, at, ink(BLACK, layer + 1), 0.02);
    draw(
        s,
        wall,
        marks,
        at,
        [Some(ink(BLACK, layer + 1)), Some(ink(BLACK, layer + 1))],
    );
}

/// Four horses' heads one behind the other, two rhinos that fight under them, and red dots and hands
/// nearer to the daylight.
fn horses(s: &mut Site, wall: &Wall, ink: &dyn Fn(Colour, usize) -> Ink) {
    for (k, [x, y, size, shade]) in [
        [11.2, 2.5, 2.1, 0.62],
        [11.9, 1.95, 2.1, 0.5],
        [12.7, 1.4, 2.1, 0.42],
        [13.6, 0.9, 2.2, 0.3],
    ]
    .into_iter()
    .enumerate()
    {
        charcoal(
            s,
            wall,
            [&HORSE_HEAD, &HORSE_MARKS],
            pose(x, y, size),
            ink,
            3 * k + 1,
            shade,
        );
    }
    charcoal(
        s,
        wall,
        [&RHINO, &RHINO_MARKS],
        pose(10.5, 0.1, 2.1).facing_right(),
        ink,
        14,
        0.72,
    );
    charcoal(
        s,
        wall,
        [&RHINO, &RHINO_MARKS],
        pose(10.9, 0.05, 2.1),
        ink,
        17,
        0.6,
    );
    charcoal(
        s,
        wall,
        [&BISON, &NOTHING],
        pose(16.6, 0.5, 2.6),
        ink,
        1,
        0.55,
    );
    charcoal(
        s,
        wall,
        [&BISON, &NOTHING],
        pose(17.6, 2.5, 1.8).facing_right(),
        ink,
        4,
        0.68,
    );
    charcoal(
        s,
        wall,
        [&LION_HEAD, &LION_MARKS],
        pose(20.6, 1.6, 1.7),
        ink,
        1,
        0.7,
    );
    charcoal(
        s,
        wall,
        [&RHINO, &RHINO_MARKS],
        pose(22.4, 0.4, 2.9),
        ink,
        3,
        0.66,
    );
    let red = ink(RED, 1);
    // Prints of a whole palm make the shape of a beast.
    for k in 0..46_usize {
        let r = |salt: usize| chance(3 * k + salt, 441);
        let t = TAU * r(0);
        let p = Vec2::new(5.6, 1.9) + Vec2::new(1.5 * t.cos(), 0.8 * t.sin()) * r(1).sqrt();
        dab(s, wall, red, p, 0.085 + 0.02 * r(2), 450 + k as u32);
    }
    for (k, [x, y, turn]) in [
        [1.4, 1.5, 0.2],
        [2.4, 2.3, -0.3],
        [3., 0.8, 0.1],
        [8.4, 2.9, 0.4],
    ]
    .into_iter()
    .enumerate()
    {
        stencil(
            s,
            wall,
            [red.0, PALE[1]],
            pose(x, y, 0.46).turned(turn),
            500 + k as u32,
        );
    }
}

/// The lions: heads in a row, all looking one way, after a herd of bison that runs; and rhinos, horn over
/// horn.
fn lions(s: &mut Site, wall: &Wall, ink: &dyn Fn(Colour, usize) -> Ink) {
    // The wall was scraped white before they drew.
    let patch: Vec<Vec2> = (0..22)
        .map(|k| {
            let v = Vec2::from_angle(TAU * k as f32 / 22.);
            Vec2::new(13., 2.05) + v * Vec2::new(9.4, 1.75) * (0.86 + 0.14 * chance(k, 460))
        })
        .collect();
    fill(s, wall, ink([246, 236, 212], 0), &rounded(&patch, true, 2));
    for (k, [x, y, size]) in [
        [4.4, 2.1, 1.35],
        [5.4, 1.2, 1.5],
        [6.4, 2.4, 1.3],
        [7., 0.5, 1.6],
        [7.8, 1.6, 1.4],
        [8.9, 2.6, 1.2],
    ]
    .into_iter()
    .enumerate()
    {
        charcoal(
            s,
            wall,
            [&BISON, &NOTHING],
            pose(x, y, size),
            ink,
            3 * k + 1,
            0.4 + 0.05 * k as f32,
        );
    }
    for (k, [x, y, size]) in [
        [10.6, 2.5, 1.7],
        [11.7, 2., 1.8],
        [10.7, 1.1, 1.9],
        [13., 2.6, 1.7],
        [12.4, 1.2, 2.],
        [12., 0.15, 1.7],
        [14.3, 1.7, 2.],
        [15.4, 2.5, 1.6],
        [14.2, 0.4, 1.9],
        [16., 1.2, 1.8],
    ]
    .into_iter()
    .enumerate()
    {
        charcoal(
            s,
            wall,
            [&LION_HEAD, &LION_MARKS],
            pose(x, y, size),
            ink,
            3 * k + 1,
            0.74 - 0.03 * (k % 4) as f32,
        );
    }
    for k in 0..5 {
        let t = k as f32;
        charcoal(
            s,
            wall,
            [&RHINO, &RHINO_MARKS],
            pose(18.2 + 0.32 * t, 0.7 + 0.42 * t, 2.7 - 0.1 * t),
            ink,
            16 - 3 * k,
            0.6 + 0.05 * t,
        );
    }
    // A mammoth in a few strokes.
    let black = ink(BLACK, 3);
    let back = [
        [22.4, 1.],
        [22.3, 2.2],
        [22.8, 3.1],
        [23.4, 2.7],
        [24.2, 2.9],
        [25.2, 2.2],
        [25.5, 1.],
    ]
    .map(Vec2::from);
    line(s, wall, black, &rounded(&back, false, 4), 0.05);
    let belly = [
        [22.4, 1.],
        [22.8, 0.2],
        [23.3, 1.1],
        [24.4, 1.2],
        [24.9, 0.2],
        [25.5, 1.],
    ]
    .map(Vec2::from);
    line(s, wall, black, &rounded(&belly, false, 4), 0.04);
}

const NOTHING: Figure = Figure {
    fills: &[],
    lines: &[],
};

/// A lion's head and shoulders, with no mane, as the lions of the Ice Age had none.
const LION_HEAD: Figure = Figure {
    fills: &[&[
        [0., 0.34],
        [0.01, 0.42],
        [0.08, 0.50],
        [0.17, 0.60],
        [0.24, 0.66],
        [0.29, 0.73],
        [0.35, 0.72],
        [0.37, 0.65],
        [0.52, 0.62],
        [0.72, 0.60],
        [0.96, 0.54],
        [0.94, 0.30],
        [0.72, 0.18],
        [0.52, 0.12],
        [0.38, 0.17],
        [0.24, 0.22],
        [0.10, 0.23],
        [0.03, 0.27],
    ]],
    lines: &[],
};
const LION_MARKS: Figure = Figure {
    fills: &[
        &[[0., 0.36], [0.01, 0.42], [0.06, 0.45], [0.07, 0.38]],
        &[[0.17, 0.51], [0.20, 0.54], [0.24, 0.52], [0.20, 0.49]],
    ],
    lines: &[
        (0.016, &[[0.03, 0.33], [0.10, 0.31], [0.17, 0.34]]),
        (0.016, &[[0.20, 0.50], [0.13, 0.42], [0.10, 0.36]]),
        (0.018, &[[0.37, 0.60], [0.34, 0.44], [0.36, 0.28]]),
    ],
};

/// A horse's head and neck.
const HORSE_HEAD: Figure = Figure {
    fills: &[&[
        [0., 0.22],
        [0.02, 0.32],
        [0.10, 0.46],
        [0.20, 0.62],
        [0.27, 0.70],
        [0.31, 0.80],
        [0.36, 0.72],
        [0.50, 0.66],
        [0.68, 0.52],
        [0.84, 0.36],
        [0.80, 0.14],
        [0.62, 0.05],
        [0.46, 0.22],
        [0.36, 0.34],
        [0.24, 0.30],
        [0.14, 0.18],
        [0.05, 0.15],
    ]],
    lines: &[],
};
const HORSE_MARKS: Figure = Figure {
    fills: &[
        &[
            [0.29, 0.76],
            [0.33, 0.80],
            [0.40, 0.78],
            [0.56, 0.70],
            [0.74, 0.54],
            [0.86, 0.38],
            [0.76, 0.42],
            [0.58, 0.57],
            [0.44, 0.65],
            [0.34, 0.68],
        ],
        &[
            [0., 0.21],
            [0.02, 0.30],
            [0.07, 0.30],
            [0.09, 0.20],
            [0.05, 0.16],
        ],
        &[[0.19, 0.50], [0.22, 0.54], [0.25, 0.51], [0.22, 0.48]],
    ],
    lines: &[
        (0.016, &[[0.03, 0.22], [0.09, 0.24], [0.13, 0.23]]),
        (0.02, &[[0.36, 0.34], [0.33, 0.44], [0.29, 0.50]]),
    ],
};

/// A woolly rhinoceros; its horns are among the marks.
const RHINO: Figure = Figure {
    fills: &[&[
        [0.04, 0.24],
        [0.06, 0.34],
        [0.15, 0.42],
        [0.23, 0.50],
        [0.33, 0.61],
        [0.46, 0.57],
        [0.66, 0.58],
        [0.84, 0.54],
        [0.94, 0.42],
        [0.90, 0.26],
        [0.90, 0.10],
        [0.89, 0.],
        [0.80, 0.],
        [0.79, 0.14],
        [0.70, 0.19],
        [0.52, 0.16],
        [0.43, 0.17],
        [0.40, 0.],
        [0.31, 0.],
        [0.31, 0.16],
        [0.24, 0.24],
        [0.14, 0.22],
        [0.08, 0.18],
    ]],
    lines: &[],
};
const RHINO_MARKS: Figure = Figure {
    fills: &[
        &[
            [0.05, 0.30],
            [0.10, 0.37],
            [0.04, 0.46],
            [-0.03, 0.62],
            [-0.07, 0.74],
            [-0.07, 0.58],
            [-0.02, 0.42],
        ],
        &[
            [0.13, 0.40],
            [0.17, 0.44],
            [0.15, 0.52],
            [0.11, 0.58],
            [0.11, 0.48],
        ],
    ],
    lines: &[
        (0.022, &[[0.24, 0.50], [0.25, 0.57], [0.29, 0.56]]),
        (0.05, &[[0.42, 0.55], [0.46, 0.38], [0.45, 0.19]]),
        (0.05, &[[0.60, 0.56], [0.64, 0.38], [0.62, 0.19]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[
    &LION_HEAD,
    &LION_MARKS,
    &HORSE_HEAD,
    &HORSE_MARKS,
    &RHINO,
    &RHINO_MARKS,
];
