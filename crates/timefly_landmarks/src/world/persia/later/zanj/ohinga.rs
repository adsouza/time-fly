//! Thimlich Ohinga, "the thick wood's fort": walls of loose stone, as high as two men and as thick as
//! one is long, with no mortar at all. The outline is the real one.
//!
//! `+x` is east, `+z` south.
use super::*;

const STONE: Colour = [128, 118, 104];
const LIGHTER: Colour = [146, 136, 120];

/// The outer wall, in two lengths, so that its two gates stay open.
const WALLS: [&[[f32; 2]]; 2] = [
    &[
        [-46., 65.],
        [-36., 69.],
        [-23., 67.],
        [-10., 61.],
        [1., 51.],
        [11., 39.],
        [19., 25.],
        [21., 2.],
        [48., -5.],
        [58., -12.],
        [64., -27.],
        [59., -44.],
        [51., -56.],
        [36., -65.],
        [16., -68.],
        [2., -64.],
        [-2., -58.],
        [-19., -66.],
        [-37., -67.],
        [-54., -58.],
        [-66., -45.],
        [-70., -31.],
    ],
    &[
        [-71., -28.],
        [-76., -7.],
        [-77., 16.],
        [-68., 40.],
        [-48., 62.],
    ],
];
/// Rings inside: `[x, z, radius, high]`.
const RINGS: [[f32; 4]; 5] = [
    [-46., -36., 15., 1.7],
    [-12., -38., 13., 1.5],
    [30., -36., 17., 1.9],
    [-48., 12., 17., 1.6],
    [-12., 28., 14., 1.5],
];
/// Houses: `[x, z, radius]`.
const HOUSES: [[f32; 3]; 13] = [
    [-50., -42., 3.4],
    [-41., -31., 3.],
    [-13., -43., 3.2],
    [-9., -33., 2.7],
    [25., -44., 3.4],
    [37., -39., 3.],
    [30., -27., 2.8],
    [-55., 5., 3.3],
    [-43., 7., 3.],
    [-50., 22., 2.8],
    [-14., 33., 3.],
    [-8., 23., 2.7],
    [4., -12., 3.4],
];

pub(super) fn fort(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let live = stage != "now";
    s.with_finish(Finish::Stone, |s| {
        for line in WALLS {
            dry(s, line, 3.1);
        }
        // Lintels over the gates, a little lower than the wall.
        for (a, b) in [([-70., -31.], [-71., -28.]), ([-48., 62.], [-46., 65.])] {
            segment(
                &mut s.m,
                LIGHTER,
                Vec2::from(a),
                Vec2::from(b),
                1.7,
                2.9,
                2.,
            );
        }
        for (i, [x, z, r, h]) in RINGS.into_iter().enumerate() {
            let n = 14;
            let line: Vec<[f32; 2]> = (1..=n)
                .map(|k| (Vec2::new(x, z) + radial(k + 3 * i, n + 1) * r).to_array())
                .collect();
            dry(s, &line, h);
        }
        // The heap a watcher stood on, by the west gate.
        s.post(
            STONE,
            Vec2::new(-63., -34.),
            &[(3.2, 0.), (2.4, 1.6), (1.6, 2.4), (0., 2.6)],
            s.steps(10, 7, 5),
        );
        if !live {
            for [x, z, r] in HOUSES {
                pit(s, Vec2::new(x, z), r);
            }
        }
    });
    if live {
        for (i, [x, z, r]) in HOUSES.into_iter().enumerate() {
            if stage == "built" && i % 3 == 2 {
                continue;
            }
            hut(
                s,
                [
                    MUD,
                    if i.is_multiple_of(2) {
                        STRAW
                    } else {
                        OLD_STRAW
                    },
                ],
                Vec2::new(x, z),
                0.,
                [r, 1.9, 4.8],
            );
        }
        pen(s, Vec2::new(-22., -8.), 9.);
    }
    for i in 0..24 {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::new(66., 60.) * (0.3 + 0.7 * spread(i * 5));
        let clear = HOUSES
            .iter()
            .all(|h| p.distance(Vec2::new(h[0], h[1])) > 6.)
            && p.distance(Vec2::new(-22., -8.)) > 11.;
        if clear && (!live || i % 4 == 0) {
            euphorbia(s, p, 6. + 4. * spread(i));
        }
    }
}

/// A wall of stones laid dry: short lengths whose tops don't quite agree.
fn dry(s: &mut Site, line: &[[f32; 2]], h: f32) {
    for (i, w) in line.windows(2).enumerate() {
        let (a, b): (Vec2, Vec2) = (w[0].into(), w[1].into());
        let n = s.steps((a.distance(b) / 3.) as usize + 1, 2, 1);
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            let (p, q) = (at(k), at(k + 1));
            let top = h + if s.near() {
                0.5 * spread(i * 7 + k * 3)
            } else {
                0.3
            };
            let c = if (i + k).is_multiple_of(3) {
                LIGHTER
            } else {
                STONE
            };
            if h > 2. && s.near() {
                segment(&mut s.m, c, p, q, 0., 1.2, 1.9);
                segment(&mut s.m, STONE, p, q, 1.2, top, 1.4);
            } else {
                segment(&mut s.m, c, p, q, 0., top, 1.5);
            }
        }
    }
}

/// A ring of low stones where a house stood.
fn pit(s: &mut Site, p: Vec2, r: f32) {
    let n = s.steps(11, 8, 5);
    for i in 0..n {
        s.boulder(LIGHTER, p + radial(i, n) * r, 0., 0.5);
    }
}

/// A pen of thorn for the cattle.
fn pen(s: &mut Site, p: Vec2, r: f32) {
    let n = s.steps(26, 16, 9);
    for i in 0..n - 1 {
        let (a, b) = (p + radial(i, n) * r, p + radial(i + 1, n) * r);
        segment(&mut s.m, POLE, a, b, 0., 1.3 + 0.3 * spread(i), 0.8);
    }
}

/// A tree like a candlestick, which grows on these walls.
fn euphorbia(s: &mut Site, p: Vec2, h: f32) {
    s.rod([120, 112, 88], point(p, 0.), point(p, 0.42 * h), 0.24);
    let n = s.steps(9, 6, 4);
    for i in 0..n {
        let way = radial(i, n) * (0.1 + 0.05 * (i % 3) as f32) * h;
        let mid = point(p + way, 0.52 * h);
        s.rod([88, 122, 76], point(p, 0.4 * h), mid, 0.16);
        s.rod(
            [88, 122, 76],
            mid,
            point(p + way * 1.15, h * (0.86 + 0.14 * spread(i))),
            0.15,
        );
    }
}
