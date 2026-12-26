//! Kunta Kinteh Island, once James Island, a scrap of rock in the Gambia: a fort held people here
//! before the ships came for them. The river has eaten most of the island since.
//!
//! `+x` is east, `+z` south. The island is part of the model, on the river's own level.
use super::*;

const LATERITE: Colour = [150, 98, 72];
const LIGHTER: Colour = [176, 128, 98];
const SAND: Colour = [190, 162, 122];
const SCRUB: Colour = [122, 126, 74];

/// The shore and the fort's walls, in tenths of a metre, from OpenStreetMap by way of the Overture
/// Maps Foundation (ODbL).
const SHORE: [[i16; 2]; 28] = [
    [-424, -573],
    [-339, -512],
    [-277, -429],
    [-268, -374],
    [-259, -313],
    [-242, -165],
    [-303, -20],
    [-342, 58],
    [-335, 93],
    [-250, 175],
    [-161, 245],
    [-45, 303],
    [96, 373],
    [148, 429],
    [210, 482],
    [246, 533],
    [280, 575],
    [324, 569],
    [397, 495],
    [424, 309],
    [396, 236],
    [399, 153],
    [382, 38],
    [267, -119],
    [98, -272],
    [15, -299],
    [-66, -425],
    [-117, -504],
];
const FORT: [[i16; 2]; 26] = [
    [113, -202],
    [66, -213],
    [23, -175],
    [-18, -119],
    [-30, -75],
    [-62, -44],
    [-201, -16],
    [-231, 37],
    [-154, 82],
    [-84, 84],
    [-22, 152],
    [-23, 227],
    [2, 242],
    [19, 303],
    [56, 282],
    [127, 203],
    [109, 145],
    [183, 100],
    [255, 108],
    [309, 83],
    [315, 50],
    [270, 9],
    [184, -10],
    [155, -48],
    [134, -79],
    [146, -155],
];

pub(super) fn island(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let now = stage == "now";
    // The shore stood further out then.
    let grown = if now { 1. } else { 1.3 };
    let shore: Vec<_> = metres(&SHORE).into_iter().map(|p| p * grown).collect();
    let fort = metres(&FORT);
    s.with_finish(Finish::Plaster, |s| {
        let half = Vec2::new(43., 58.) * grown;
        let height = |p: Vec2| (0.42 * inside(&shore, p)).clamp(-0.6, 2.2);
        hillside(s, [SCRUB, SAND], half, 3.6 * grown, &height);
    });
    s.with_finish(Finish::Stone, |s| {
        walls(s, &fort, stage);
        if stage == "ruin" || now {
            ruins(s);
        } else {
            keep(s, stage == "company");
        }
    });
    if now {
        // The jetty, and what the salt has left of the baobabs.
        s.with_finish(Finish::Timber, |s| {
            for i in 0..s.steps(12, 8, 5) {
                let t = i as f32 / 11.;
                let p = Vec2::new(-9., -46.).lerp(Vec2::new(26., -54.), t);
                s.block(WOOD, [p.x, p.y, 0.3, 0.3], -2., 1.7);
            }
            segment(
                &mut s.m,
                WOOD,
                Vec2::new(-14., -45.),
                Vec2::new(27., -54.3),
                1.7,
                1.95,
                2.2,
            );
        });
    }
    let trees = [
        [-20., 28.],
        [18., 34.],
        [-14., -26.],
        [24., 24.],
        [-24., -40.],
        [30., 40.],
    ];
    for (i, [x, z]) in trees.into_iter().enumerate() {
        baobab(
            s,
            Vec3::new(x, 1.9, z),
            9. + 3. * spread(i * 3),
            1. + 0.4 * spread(i),
            !now && i < 4,
        );
    }
}

/// The curtain and its bastions, whole or fallen.
fn walls(s: &mut Site, line: &[Vec2], stage: &str) {
    let whole = stage != "ruin" && stage != "now";
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let n = if whole { 1 } else { s.steps(4, 2, 1) };
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            let seed = i * 7 + k * 3;
            let high = if whole {
                4.6
            } else {
                0.7 + 3. * spread(seed) * spread(seed + 50)
            };
            let c = if seed % 3 == 0 { LIGHTER } else { LATERITE };
            mudwall(s, c, [at(k), at(k + 1)], 1.3, [1., 2.1 + high]);
        }
        if whole && s.near() {
            let way = (b - a).normalize_or_zero();
            for k in 0..(a.distance(b) / 2.2) as usize {
                let p = a + way * (1.1 + 2.2 * k as f32);
                s.block(LIGHTER, [p.x, p.y, 1., 1.], 6.6, 7.3);
            }
        }
    }
}

/// The house in the middle of the fort with its flagstaff, and the guns.
fn keep(s: &mut Site, large: bool) {
    let (l, w, h) = if large {
        (17., 13., 8.6)
    } else {
        (11., 9., 5.2)
    };
    let mid = Vec2::new(4., 3.);
    s.placed(mid, 0.72, |s| {
        s.block(LIGHTER, [0., 0., l, w], 1.5, 2. + h);
        hip(
            s,
            if large { ROOFTILE } else { STRAW_DARK },
            [0., 0., l, w],
            2. + h,
            3.2,
        );
        for (i, out) in WAYS.into_iter().enumerate() {
            let long = if i % 2 == 0 { w } else { l };
            let deep = 0.5 * if i % 2 == 0 { l } else { w };
            for k in [-1., 0., 1.] {
                for floor in 0..if large { 2 } else { 1 } {
                    let p = out * deep + out.perp() * k * 0.3 * long;
                    s.panel(SHADE, p, out, [1., 1.7], 3.2 + 3.6 * floor as f32);
                }
            }
        }
    });
    s.rod(
        WOOD,
        Vec3::new(-6., 2., -4.),
        Vec3::new(-6., 17., -4.),
        0.12,
    );
    for i in 0..s.steps(8, 6, 0) {
        let p = Vec2::new(4., 4.) + radial(i, 8) * Vec2::new(12., 11.);
        let way = radial(i, 8);
        s.rod(SHADE, point(p - way, 2.9), point(p + way * 1.4, 3.1), 0.24);
    }
}

/// What still stands of the house: corners and gaps.
fn ruins(s: &mut Site) {
    s.placed(Vec2::new(4., 3.), 0.72, |s| {
        let runs = [
            [-8.5, -6.5, -2., -6.5],
            [2., -6.5, 8.5, -6.5],
            [8.5, -6.5, 8.5, 1.],
            [-8.5, -6.5, -8.5, 6.5],
            [-8.5, 6.5, 4., 6.5],
            [-1., -6.5, -1., 3.],
        ];
        for (i, [a, b, c, d]) in runs.into_iter().enumerate() {
            let (p, q) = (Vec2::new(a, b), Vec2::new(c, d));
            let n = s.steps(5, 3, 2);
            for k in 0..n {
                let at = |k: usize| p.lerp(q, k as f32 / n as f32);
                let high = 1.6 + 4. * spread(i * 9 + k * 5);
                mudwall(s, LATERITE, [at(k), at(k + 1)], 0.8, [1.5, 2. + high]);
            }
        }
    });
    for i in 0..s.steps(26, 16, 8) {
        let p = Vec2::new(4., 4.) + radial(i * 7, 26) * (6. + 16. * spread(i * 3));
        let r = 0.5 + 0.7 * spread(i);
        s.post(
            LATERITE,
            p,
            &[(r, 1.8), (0.6 * r, 2.3 + 0.4 * r), (0., 2.4 + 0.6 * r)],
            s.steps(6, 5, 4),
        );
    }
}
