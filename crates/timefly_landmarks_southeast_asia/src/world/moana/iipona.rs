//! The me'ae Iipona at Puamau, on Hiva Oa: two terraces of black stone, and five big stone people. `-x` is
//! downhill.
use super::*;

const STONE: Colour = [116, 108, 100];
const TUFF: Colour = [168, 116, 96];

pub(super) fn terraces(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let wild = phase == "forest";
    for (x, l, w, y) in [
        (-9., 34., 46., 1.1),
        (0., 26., 38., 2.3),
        (7., 14., 28., 3.5),
    ] {
        terrace(s, [x + 4., 0., l, w], y, wild);
    }
    for (x, lo, hi) in [(-22.9, 0., 1.1), (-9.9, 1.1, 2.3), (3.1, 2.3, 3.5)] {
        for i in 0..3 {
            let [near, up] = [0.6 * i as f32, (i + 1) as f32 / 3.];
            s.block(
                tone(STONE, 24),
                [x - 0.6 + near, 9., 0.6, 3.],
                lo,
                lo + up * (hi - lo),
            );
        }
    }
    // Takaii. He was a chief, and he was this strong.
    tiki(s, Vec2::new(8., -5.), 3.5, 2.67);
    tiki(s, Vec2::new(9.4, 5.6), 3.5, 1.8);
    tiki(s, Vec2::new(0.4, -9.), 2.3, 2.1);
    tiki(s, Vec2::new(-0.6, 13.4), 2.3, 1.5);
    lying(s, Vec2::new(0.4, 1.4), 2.3);
    match phase {
        "chiefs" => {
            for (x, z, l) in [(12., -9.5, 6.), (12.4, 0.5, 7.)] {
                s.placed(Vec2::new(x, z), -0.5 * PI, |s| tall_house(s, l));
            }
            for z in [-15., -7., 15.] {
                s.block([164, 120, 78], [-4.6, z, 0.3, 0.8], 2.2, 7.);
                s.block(CORAL, [-4.6, z, 0.34, 1.4], 6., 6.4);
            }
            folk(
                s,
                &[
                    (-10., -4.),
                    (-9., -2.),
                    (-10., 6.),
                    (-2., -4.),
                    (3., 8.),
                    (3., -13.),
                    (5., 0.),
                ],
                2.3,
            );
        }
        "forest" => {
            for i in 0..20 {
                let p = Vec2::new(-18. + 36. * odd(i), -21. + 42. * odd(i + 31));
                s.boulder(LEAF, p, 1.2, 1. + 1.1 * odd(i + 2));
            }
        }
        _ => {
            // A roof on four sticks for each of the two that the rain likes best.
            for (x, z) in [(8., -5.), (0.4, 1.4)] {
                let lo = if x > 5. { 3.5 } else { 2.3 };
                for (a, b) in [(-1.7, -1.7), (1.7, -1.7), (1.7, 1.7), (-1.7, 1.7)] {
                    s.rod(
                        OAK,
                        Vec3::new(x + a, lo - 0.1, z + b),
                        Vec3::new(x + a, lo + 3.5, z + b),
                        0.09,
                    );
                }
                s.taper(THATCH, [x, z, 4.6, 4.6], lo + 3.4, lo + 4.9, [1.6, 0.2]);
            }
            folk(s, &[(-19., 4.), (-20., 6.), (-19., 7.)], 0.);
        }
    }
    for (i, (x, z)) in [
        (-20., -26.),
        (-6., -28.),
        (12., -26.),
        (24., -14.),
        (25., 4.),
        (22., 20.),
        (6., 28.),
        (-12., 28.),
    ]
    .into_iter()
    .enumerate()
    {
        if i % 2 == 0 {
            s.tree(Vec2::new(x, z), 0., 13.);
        } else {
            palm(s, Vec2::new(x, z), 0., 13.);
        }
    }
}

/// A floor held up by a wall of round stones, bigger ones low down.
fn terrace(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, wild: bool) {
    s.block(
        if wild {
            [104, 124, 78]
        } else {
            [142, 134, 122]
        },
        [x, z, l - 0.8, w - 0.8],
        0.,
        y,
    );
    let edges = [
        [Vec2::new(-0.5 * l, -0.5 * w), Vec2::new(-0.5 * l, 0.5 * w)],
        [Vec2::new(0.5 * l, -0.5 * w), Vec2::new(-0.5 * l, -0.5 * w)],
        [Vec2::new(-0.5 * l, 0.5 * w), Vec2::new(0.5 * l, 0.5 * w)],
    ];
    for (k, [a, b]) in edges.into_iter().enumerate() {
        let n = (a.distance(b) / if s.near() { 1.1 } else { 2.4 }) as usize;
        for i in 0..n {
            if wild && (i * 7 + k) % 6 == 0 {
                continue;
            }
            let p = Vec2::new(x, z) + a.lerp(b, (i as f32 + 0.5) / n as f32);
            let c = tone(STONE, 14 * (i as i32 % 3) - 16);
            let big = 1.05 * a.distance(b) / n as f32;
            s.taper(
                c,
                [p.x, p.y, big, big],
                (y - 1.3).max(0.),
                y + 0.06,
                [0.8 * big, 0.8 * big],
            );
        }
    }
}

/// A stone person: big eyes, big mouth, hands on his stomach. He's had a good dinner.
fn tiki(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let at = |f: f32| lo + f * h;
    let n = s.steps(12, 9, 6);
    s.block(STONE, [p.x, p.y, 0.6 * h, 0.7 * h], lo - 0.1, at(0.06));
    for z in [-0.14, 0.14] {
        s.post(
            TUFF,
            p + Vec2::Y * z * h,
            &[(0.13 * h, at(0.04)), (0.15 * h, at(0.3))],
            n,
        );
    }
    s.post(
        TUFF,
        p,
        &[
            (0.27 * h, at(0.27)),
            (0.3 * h, at(0.42)),
            (0.27 * h, at(0.6)),
            (0.16 * h, at(0.66)),
        ],
        n,
    );
    s.post(
        TUFF,
        p,
        &[
            (0.23 * h, at(0.63)),
            (0.27 * h, at(0.78)),
            (0.24 * h, at(0.94)),
            (0., at(1.)),
        ],
        n,
    );
    for z in [-1., 1.] {
        let side = |x: f32, y: f32, q: f32| Vec3::new(p.x + x * h, at(y), p.y + z * q * h);
        s.beam(TUFF, side(0., 0.6, 0.3), side(-0.05, 0.4, 0.34), 0.13 * h);
        s.beam(
            TUFF,
            side(-0.05, 0.42, 0.33),
            side(-0.28, 0.42, 0.09),
            0.11 * h,
        );
        s.medal(
            tone(TUFF, -52),
            side(-0.272, 0.82, 0.1),
            Vec2::NEG_X,
            0.075 * h,
        );
        s.medal(
            tone(TUFF, 24),
            side(-0.29, 0.82, 0.1),
            Vec2::NEG_X,
            0.045 * h,
        );
    }
    s.block(
        tone(TUFF, -52),
        [p.x - 0.24 * h, p.y, 0.08 * h, 0.28 * h],
        at(0.69),
        at(0.735),
    );
}

/// The one that's lying down. People think she's having a baby.
fn lying(s: &mut Site, p: Vec2, lo: f32) {
    s.block(STONE, [p.x, p.y, 0.9, 1.1], lo - 0.1, lo + 0.62);
    let c = TUFF;
    s.beam(
        c,
        Vec3::new(p.x - 0.7, lo + 0.9, p.y),
        Vec3::new(p.x + 0.55, lo + 0.9, p.y),
        0.6,
    );
    s.boulder(c, p + Vec2::new(-1., 0.), lo + 0.8, 0.42);
    for z in [-0.4, 0.4] {
        s.beam(
            c,
            Vec3::new(p.x - 0.5, lo + 1., p.y + z),
            Vec3::new(p.x - 0.75, lo + 1.45, p.y + z),
            0.16,
        );
        s.beam(
            c,
            Vec3::new(p.x + 0.5, lo + 0.9, p.y + 0.6 * z),
            Vec3::new(p.x + 0.8, lo + 0.6, p.y + z),
            0.2,
        );
    }
}

/// A house with a very tall back, `l` long along x. The roof comes down behind it like hair.
fn tall_house(s: &mut Site, l: f32) {
    let y = 3.5;
    s.block([150, 126, 98], [0., 0.6, l, 2.4], y - 0.1, y + 1.9);
    s.loft(
        THATCH,
        Vec3::new(0., y + 1.8, 0.2),
        Vec3::new(0., y + 5.4, 1.4),
        Vec2::new(0.5 * l + 0.4, 1.7),
    );
    pane(s, DARK, Vec3::new(0., y, -0.62), Vec2::NEG_Y, [1.1, 1.5]);
}
