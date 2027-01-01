//! The Ferapontov Monastery: a small church with round gables in steps that Dionisy and his sons painted
//! inside in thirty-four days, tied to its neighbours by a covered walk. `+x` is east.
use super::*;

const PATTERN: Colour = [216, 196, 168];

pub(super) fn monastery(s: &mut Site) {
    let first = s.phase == Some("first");
    s.block(GRASS, [-6., 6., 100., 74.], 0., 0.62);
    cathedral(s, Vec2::new(16., -2.), first);
    if first {
        for (i, (x, z)) in [(-14., -14.), (-26., 0.), (-22., 18.), (0., 26.), (24., 26.)]
            .into_iter()
            .enumerate()
        {
            s.placed(Vec2::new(x, z), 0.3 * i as f32, |s| {
                log_box(s, [0., 0., 7., 6.], [0.4, 3.6]);
                s.gabled(SHAKES, [0., 0., 9., 7.6], [3.5, 6.4]);
            });
        }
        logs(s, [Vec2::new(-50., 34.), Vec2::new(-50., -26.)], [0.4, 3.4]);
        logs(s, [Vec2::new(-50., -26.), Vec2::new(38., -26.)], [0.4, 3.4]);
        return;
    }
    // The walk, the bell tower on it, and the Annunciation with its dining room.
    s.block(WHITE, [-8., -1.5, 26., 5.6], 0., 6.4);
    s.gabled(IRON, [-8., -1.5, 26., 6.8], [6.3, 9.]);
    for x in bays(24., 5) {
        s.light(
            DARK,
            Vec3::new(-8. + x, 2.6, 1.32),
            Vec2::Y,
            [2., 2.6],
            false,
        );
    }
    let b = Vec2::new(-9., 0.);
    s.block(WHITE, [b.x, b.y, 7., 7.], 0., 13.);
    for v in SIDES {
        for t in [-1.8, 1.8] {
            s.light(
                DARK,
                point(b + 3.5 * v + t * v.perp(), 8.8),
                v,
                [2., 3.6],
                false,
            );
        }
    }
    s.taper(IRON, [b.x, b.y, 7.8, 7.8], 12.9, 19.4, [0.8, 0.8]);
    drum(s, [WHITE, IRON], b, 0.7, [19., 20.8], Cap::Onion);
    let r = Vec2::new(-30., -10.);
    s.block(WHITE, [r.x, r.y, 21., 20.], 0., 9.4);
    s.taper(IRON, [r.x, r.y, 22., 21.], 9.3, 13.6, [10., 1.]);
    for v in SIDES {
        for t in bays(19., 4) {
            s.light(
                DARK,
                point(
                    r + (if v.x != 0. { 10.5 } else { 10. }) * v + t * v.perp(),
                    4.4,
                ),
                v,
                [1.2, 2.6],
                false,
            );
        }
    }
    s.block(WHITE, [-18., -12., 8., 9.], 0., 15.);
    s.taper(IRON, [-18., -12., 9., 10.], 14.9, 17., [2.4, 2.4]);
    drum(
        s,
        [WHITE, IRON],
        Vec2::new(-18., -12.),
        1.2,
        [16.4, 20.4],
        Cap::Onion,
    );
    // Saint Martinian's, a box with a tent.
    let m = Vec2::new(18., 14.);
    s.block(WHITE, [m.x, m.y, 9.6, 9.6], 0., 7.4);
    for v in SIDES {
        let side = 4.8 * v.perp();
        scallops(
            s,
            [WHITE, IRON],
            [m + 4.8 * v - side, m + 4.8 * v + side],
            v,
            7.4,
            3,
            2.6,
        );
    }
    s.post(WHITE, m, &[(3.8, 7.3), (3.8, 10.)], 8);
    tent(s, [IRON, IRON], m, 3.9, [9.9, 18.6], 8);
    // The holy gate: two arches of different size, and two tents on it.
    let g = Vec2::new(-38., 32.);
    s.block(WHITE, [g.x, g.y, 14., 18.], 0., 10.);
    s.taper(IRON, [g.x, g.y, 15., 19.], 9.9, 12.4, [8., 12.]);
    for v in [Vec2::X, Vec2::NEG_X] {
        for (z, wide, high) in [(-3., 4.4, 5.6), (4.4, 2.6, 4.)] {
            s.light(
                DARK,
                point(g + 7. * v + Vec2::new(0., z), LOW),
                v,
                [wide, high],
                false,
            );
        }
        for z in [-6., -2., 2., 6.] {
            s.light(
                DARK,
                point(g + 7. * v + Vec2::new(0., z), 7.),
                v,
                [0.8, 1.8],
                false,
            );
        }
    }
    for z in [-4.4, 4.4] {
        let p = g + Vec2::new(0., z);
        s.post(WHITE, p, &[(2.4, 10.4), (2.4, 13.4)], 8);
        tent(s, [IRON, IRON], p, 2.5, [13.3, 20.4], 8);
    }
    for (a, b) in [
        ((-50., -30.), (34., -30.)),
        ((36., -28.), (40., 30.)),
        ((-30., 38.), (38., 34.)),
        ((-50., -30.), (-46., 24.)),
    ] {
        let [a, b] = [Vec2::from(a), Vec2::from(b)];
        s.strip(WHITE, [a, b], [0., 2.6], 0.8);
        s.strip(IRON, [a, b], [2.5, 2.9], 1.3);
    }
    for (i, p) in [(30., -18.), (-2., 20.), (-20., 22.), (6., -20.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::from(p), 8., i);
    }
}

fn cathedral(s: &mut Site, c: Vec2, first: bool) {
    let two = [WHITE, if first { SHAKES } else { IRON }];
    // It stands on a floor of its own.
    s.block(WHITE, [c.x - 1., c.y, 17., 15.], 0., 2.4);
    s.block(WHITE, [c.x, c.y, 13., 12.4], 0., 11.4);
    for v in SIDES {
        let (half, side) = if v.x != 0. {
            (6.5, 6.2 * v.perp())
        } else {
            (6.2, 6.5 * v.perp())
        };
        let ends = [c + half * v - side, c + half * v + side];
        strips(s, WHITE, ends, v, [2.4, 11.4], 3);
        let foot = c + (half + 0.1) * v;
        let size = if v.x != 0. { [0.3, 12.4] } else { [13., 0.3] };
        s.block(PATTERN, [foot.x, foot.y, size[0], size[1]], 9.4, 10.4);
        // Three rows of gables, each further in, like the petals of a pine cone.
        for (row, n) in [(0, 3), (1, 3), (2, 2)] {
            let inn = 1.3 * row as f32;
            let k = 1. - 0.22 * row as f32;
            scallops(
                s,
                two,
                [
                    c + (half - inn) * v - k * side,
                    c + (half - inn) * v + k * side,
                ],
                v,
                11.4 + 1.7 * row as f32,
                n,
                3.6,
            );
        }
    }
    s.block(WHITE, [c.x, c.y, 8., 8.], 11.3, 16.6);
    apses(
        s,
        two,
        c.x + 6.4,
        &[
            (c.y - 4.2, 1.8, 8.6),
            (c.y, 2.3, 9.2),
            (c.y + 4.2, 1.8, 8.6),
        ],
    );
    drum(
        s,
        two,
        c,
        2.2,
        [16.5, 23.4],
        if first { Cap::Helmet } else { Cap::Onion },
    );
    s.light(
        OAK,
        Vec3::new(c.x - 6.52, 2.4, c.y),
        Vec2::NEG_X,
        [1.8, 3.2],
        false,
    );
    s.climb(
        STONE,
        Vec3::new(c.x - 13., 0.6, c.y),
        Vec3::new(c.x - 8.4, 2.4, c.y),
        3.,
        0.,
    );
    if first {
        // Dionisy, his sons, and the pots of paint. All the colours came out of the stream.
        for i in 0..3 {
            let p = c + Vec2::new(-11. + 2. * i as f32, 8. + i as f32);
            s.figure(
                [[96, 78, 66], [70, 92, 128], [180, 84, 62]][i],
                p,
                LOW,
                if i == 0 { 1.75 } else { 1.6 },
            );
            for k in 0..3 {
                let q = p + Vec2::new(1.2, 0.6 * k as f32 - 0.4);
                s.post(
                    [[222, 186, 84], [96, 146, 170], [176, 86, 66]][k],
                    q,
                    &[(0.22, LOW), (0.26, LOW + 0.4), (0., LOW + 0.4)],
                    8,
                );
            }
        }
    }
}
