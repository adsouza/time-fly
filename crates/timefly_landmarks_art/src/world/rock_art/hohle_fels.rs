//! The Hohle Fels in the Swabian Jura: a tunnel into a hall as high as a church, where people of the last
//! ice age left the oldest carved figure of a human being and a flute made of a vulture's bone. Diggers
//! still go down through the floor each summer.
use super::cave::{Cave, FLOOR_M, Lining};
use super::rock::{Rock, boulder, corner, ease, noise};
use super::*;

const JURA: [Colour; 3] = [[166, 160, 146], [188, 182, 166], [206, 200, 184]];
const WOOD: [Colour; 3] = [[70, 92, 56], [86, 110, 64], [106, 128, 76]];
const LINING: Lining = Lining {
    bench: [[126, 110, 90], [140, 124, 102], [154, 138, 114]],
    wall: [[158, 146, 124], [172, 160, 138], [186, 174, 150]],
    roof: [[128, 120, 106], [144, 136, 120], [160, 150, 132]],
    floor: [[112, 94, 74], [126, 106, 84], [138, 118, 94]],
};
const DARK: Colour = [40, 38, 36];
const PLANK: Colour = [168, 134, 92];
const BAG: Colour = [204, 196, 172];
const IVORY: Colour = [226, 206, 164];

/// Where the cliff stands, and the mouth's half width and height (m).
const FACE_Z: f32 = 32.;
const MOUTH: Vec2 = Vec2::new(3.4, 5.2);
const HILL: Vec2 = Vec2::new(50., 34.);

/// A tunnel of some 25 m, and then the hall.
const CAVE: Cave = Cave {
    front: FACE_Z,
    end: -22.,
    half: &[
        [-22., 5.],
        [-16., 11.],
        [-2., 12.],
        [6., 5.],
        [12., 3.2],
        [32., 4.],
    ],
    bench: &[[-22., 1.6], [-2., 2.], [12., 1.4]],
    spring: &[[-22., 6.], [-14., 13.], [-3., 13.], [6., 5.6], [12., 3.4]],
    ceiling: &[[-22., 9.], [-14., 22.], [-4., 22.], [6., 9.], [12., 5.8]],
    lining: LINING,
    seed: 461,
};

fn arch(x: f32) -> f32 {
    MOUTH.y * (1. - (x / MOUTH.x).powi(2)).max(0.).sqrt()
}

pub(super) fn hohle_fels(s: &mut Site) {
    let open = s.full();
    let section = |x: f32| {
        let out = ease((x.abs() - 4.) / 3.);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.), seed);
        let foot = if open { arch(x) } else { 0. };
        let turn = FACE_Z - 0.012 * (x.abs() - 6.).max(0.).powi(2);
        let front = turn + (1.6 * wave(7., 463) + 0.8 * wave(2.5, 464)) * out;
        let share = (1. - (x / HILL.x).powi(2)).max(0.02).sqrt();
        let crest = (HILL.y + 1.6 * wave(10., 465)) * share;
        let brink = (22. + 2. * wave(8., 466)) * share.powf(1.5);
        let rise = |t: f32| brink + (crest - brink).max(0.) * t;
        let back = |z: f32| z * (1. - 0.4 * (x / HILL.x).powi(2));
        vec![
            corner(front, foot, 7, 0.8 * out, 0),
            corner(
                front - 0.6 * out,
                0.6 * brink.max(foot + 1.),
                6,
                0.9 * out,
                0,
            ),
            corner(front - 1.8 * out, brink, 3, 0.8, 0),
            corner(turn - 9., rise(0.5), 5, 0.8, 1),
            corner(turn - 21., rise(0.93), 6, 0.8, 1),
            corner(-6., crest, 6, 0.8, 1),
            corner(back(-26.), 0.88 * crest, 6, 0.8, 1),
            corner(back(-42.), 0.5 * crest, 5, 0.8, 1),
            corner(back(-54.), 0., 1, 0., 1),
        ]
    };
    let rock = Rock {
        half_m: HILL.x,
        ends_m: 17.,
        step_m: 1.,
        beds_m: Vec2::new(6., 2.6),
        palettes: &[JURA, WOOD],
        seed: 467,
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
    match s.phase {
        Some("dig") => dig(s),
        _ => hearth(s),
    }
}

/// The step down outside, and stones that fell from the cliff.
fn mouth(s: &mut Site) {
    let (w, y) = (MOUTH.x + 0.4, FLOOR_M);
    let stone = s.m.part(LINING.floor[1]);
    let ramp = [
        Vec3::new(-w, y, FACE_Z - 0.4),
        Vec3::new(w, y, FACE_Z - 0.4),
        Vec3::new(w + 0.6, 0., FACE_Z + 3.4),
        Vec3::new(-w - 0.6, 0., FACE_Z + 3.4),
    ];
    face(stone, &ramp, Vec3::Y);
    for x in [-1., 1.] {
        let side = [
            Vec3::new(x * w, y, FACE_Z - 0.4),
            Vec3::new(x * (w + 0.6), 0., FACE_Z + 3.4),
            Vec3::new(x * w, 0., FACE_Z - 0.4),
        ];
        face(stone, &side, Vec3::X * x);
    }
    for (i, [x, z, r]) in [
        [-7., 34., 1.8],
        [7.4, 34.4, 1.5],
        [-10.6, 34., 1.2],
        [11., 33.6, 1.9],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0., z);
        boulder(s, JURA, at, Vec3::new(r, 0.8 * r, r), 470 + i as u32);
    }
    // The great heap of rubble at the back of the hall.
    for (i, [x, y, z, r]) in [
        [-5., 0.4, -15., 2.6],
        [-1., 0.4, -17., 3.],
        [3.6, 0.4, -15.6, 2.4],
        [-2.6, 2.4, -17.6, 2.2],
        [7., 0.4, -11., 1.7],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, y, z);
        boulder(s, LINING.wall, at, Vec3::new(r, 0.8 * r, r), 480 + i as u32);
    }
}

/// Herders and hunters still sheltered here: a ring of stones with ash in it.
fn hearth(s: &mut Site) {
    for i in 0..9 {
        let v = Vec2::from_angle(0.7 * i as f32) * 0.9;
        let at = Vec3::new(v.x - 0.4, FLOOR_M, v.y + 21.);
        boulder(s, JURA, at, Vec3::splat(0.26), 490 + i);
    }
    s.block([70, 64, 60], [-0.4, 21., 1.3, 1.3], FLOOR_M, FLOOR_M + 0.06);
}

/// The dig in the tunnel: planks round a square hole whose sides show the layers, bags of sand, strings
/// that mark out squares, and the figure of ivory, larger than it is.
fn dig(s: &mut Site) {
    let y = FLOOR_M;
    let c = Vec2::new(-0.9, 17.);
    // The hole is drawn as a dark square with the layers laid round its rim.
    s.block([54, 44, 36], [c.x, c.y, 3., 5.], y, y + 0.03);
    for (i, tone) in [[172, 142, 104], [116, 84, 62], [84, 66, 54], [146, 118, 84]]
        .into_iter()
        .enumerate()
    {
        let t = 0.12 * i as f32;
        s.block(
            tone,
            [c.x, c.y - 2.4 + t, 3., 0.12],
            y,
            y + 0.7 - 0.15 * i as f32,
        );
        s.block(
            tone,
            [c.x - 1.44 + t, c.y, 0.12, 5.],
            y,
            y + 0.7 - 0.15 * i as f32,
        );
    }
    s.block(PLANK, [c.x + 1.9, c.y, 0.8, 5.6], y, y + 0.16);
    s.block(PLANK, [c.x, c.y + 2.9, 3.4, 0.7], y, y + 0.16);
    for i in 0..7 {
        for k in 0..2 {
            let at = [c.x - 1.9, c.y - 2.2 + 0.72 * i as f32, 0.46, 0.66];
            s.block(BAG, at, y + 0.24 * k as f32, y + 0.22 + 0.24 * k as f32);
        }
    }
    for i in 0..=5 {
        let z = c.y - 2.5 + i as f32;
        let at = |x: f32| Vec3::new(x, y + 0.34, z);
        s.rod([236, 232, 220], at(c.x - 1.4), at(c.x + 1.5), 0.01);
    }
    // Lamps on stands.
    for (x, z) in [(1.9, 13.6), (-5., -4.), (6., -5.)] {
        let foot = Vec3::new(x, y, z);
        s.rod(DARK, foot, foot + Vec3::Y * 2.2, 0.03);
        s.block([252, 240, 200], [x, z, 0.4, 0.3], y + 2.1, y + 2.4);
    }
    venus(s, Vec3::new(c.x + 1.9, y + 0.16, c.y - 1.4));
    // The flute lies beside her: a hollow bone with five holes.
    let a = Vec3::new(c.x + 1.75, y + 0.24, c.y + 0.4);
    let b = a + Vec3::new(0.2, 0., 1.3);
    s.rod(IVORY, a, b, 0.05);
    for i in 0..5 {
        let p = a.lerp(b, 0.2 + 0.15 * i as f32) + Vec3::Y * 0.05;
        s.block(DARK, [p.x, p.z, 0.04, 0.05], p.y - 0.01, p.y + 0.01);
    }
}

/// A small stout woman with a ring where her head would be, so that she could hang on a string.
fn venus(s: &mut Site, at: Vec3) {
    let p = at.xz();
    let y = at.y;
    s.block(PLANK, [p.x, p.y, 0.5, 0.5], y, y + 0.5);
    let y = y + 0.5;
    s.post(
        IVORY,
        p,
        &[
            (0.08, y),
            (0.17, y + 0.12),
            (0.2, y + 0.3),
            (0.17, y + 0.46),
            (0.2, y + 0.6),
            (0.04, y + 0.7),
        ],
        10,
    );
    for x in [-1., 1.] {
        let q = p + Vec2::new(0.09 * x, 0.12);
        s.post(
            IVORY,
            q,
            &[
                (0., y + 0.4),
                (0.1, y + 0.48),
                (0.06, y + 0.6),
                (0., y + 0.62),
            ],
            8,
        );
        s.rod(
            IVORY,
            Vec3::new(p.x + 0.19 * x, y + 0.58, p.y),
            Vec3::new(p.x + 0.12 * x, y + 0.34, p.y + 0.18),
            0.035,
        );
    }
    let ring = |k: usize| {
        let v = radial(k, 8) * 0.05;
        Vec3::new(p.x + v.x, y + 0.75 + v.y, p.y)
    };
    for k in 0..8 {
        s.rod(IVORY, ring(k), ring(k + 1), 0.016);
    }
}
