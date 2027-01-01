//! Besov Nos on Lake Onega: smooth red rock that slopes into the water, with a devil two and a half metres
//! long cut into it, and swans, and boats. It's drawn a few times bigger than it is. `+x` is the shore.
use super::*;

const GRANITE: Colour = [176, 128, 110];
const WET: Colour = [128, 92, 84];
const CUT: Colour = [232, 202, 180];
const LAKE: Colour = [96, 132, 150];

/// How much bigger than life the pictures are.
const BIG: f32 = 4.;

/// The rock's height at `z`: it falls slowly to the lake in the south-west.
fn slope(z: f32) -> f32 {
    2.6 - 1.7 * ((z + 14.) / 30.).clamp(0., 1.)
}

pub(super) fn demon(s: &mut Site) {
    let old = s.phase == Some("carved");
    s.block(GRASS, [0., -13., 58., 16.], 0., 0.62);
    s.block(LAKE, [0., 19., 58., 12.], 0., 0.66);
    let k = s.steps(12, 8, 4);
    let part = s.m.part(GRANITE);
    let edge = |i: usize| -15. + 31. * i as f32 / k as f32;
    let half = |z: f32| 26. + 1.6 * (0.7 * z).sin();
    for i in 0..k {
        let [a, b] = [edge(i), edge(i + 1)];
        let line = [(-half(a), a), (half(a), a), (half(b), b), (-half(b), b)]
            .map(|(x, z)| Vec3::new(x, slope(z), z));
        face(part, &line, Vec3::Y);
        for x in [0, 1] {
            let [p, q] = if x == 0 {
                [line[0], line[3]]
            } else {
                [line[1], line[2]]
            };
            let down = |p: Vec3| Vec3::new(p.x * 1.04, 0., p.z);
            face(part, &[p, q, down(q), down(p)], Vec3::X * p.x);
        }
    }
    let [a, b] = [edge(0), edge(k)];
    for (z, y) in [(a, -1.), (b, 1.)] {
        let h = half(z);
        face(
            part,
            &[
                Vec3::new(-h, slope(z), z),
                Vec3::new(h, slope(z), z),
                Vec3::new(h, 0., z + y),
                Vec3::new(-h, 0., z + y),
            ],
            Vec3::Z * y,
        );
    }
    for i in 0..7 {
        let x = -24. + 8. * i as f32;
        s.boulder(
            WET,
            Vec2::new(x, 15.5 + (i % 2) as f32),
            0.2,
            1.4 + 0.4 * (i % 3) as f32,
        );
    }
    figures(s, old);
    if old {
        for (i, (x, z)) in [(3.4, -5.), (12., 3.), (-13., 4.), (-10., 7.)]
            .into_iter()
            .enumerate()
        {
            s.figure(
                [[150, 110, 78], [118, 92, 72]][i % 2],
                Vec2::new(x, z),
                slope(z),
                1.65,
            );
        }
        // A boat with an elk's head.
        for (a, b) in [
            ((-6., 1.2), (6., 1.2)),
            ((6., 1.2), (8., 2.6)),
            ((8., 2.6), (9.2, 2.4)),
            ((-6., 1.2), (-7.4, 1.9)),
        ] {
            s.beam(
                OAK,
                Vec3::new(16. + a.0, a.1, 21.),
                Vec3::new(16. + b.0, b.1, 21.),
                0.6,
            );
        }
        s.block(OAK, [16., 21., 11., 1.9], 0.7, 1.5);
        for x in [12., 16., 19.] {
            s.figure([134, 100, 74], Vec2::new(x, 21.), 1.2, 1.2);
        }
        return;
    }
    // The monks' cross beside the devil.
    for (a, b) in [
        ((-7., -6.), (-7., 1.)),
        ((-8.6, -4.), (-5.4, -4.)),
        ((-7.8, -0.6), (-6.2, 0.2)),
    ] {
        scratch(s, &[a, b], 0.42);
    }
    for i in 0..9 {
        let x = -26. + 6.5 * i as f32;
        s.tree(
            Vec2::new(x, -18. + (i % 2) as f32),
            0.5,
            11. + 2. * (i % 3) as f32,
        );
    }
    for i in 0..3 {
        let c = [[212, 92, 66], [72, 112, 152], [226, 186, 84]][i];
        s.figure(c, Vec2::new(8. + 1.4 * i as f32, -10.), slope(-10.), 1.7);
    }
}

/// A line cut in the rock through `line`, points `(x, z)`.
fn scratch(s: &mut Site, line: &[(f32, f32)], wide: f32) {
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]].map(|(x, z)| Vec3::new(x, slope(z) + 0.05, z));
        ribbon(s, CUT, [a, b], wide);
    }
}

fn figures(s: &mut Site, old: bool) {
    // The devil: a square head with one good eye, arms like brackets, short bent legs.
    let u = 0.26 * BIG;
    let d = |x: f32, z: f32| (x * u, z * u - 1.);
    for z in [-3.6, -2.9, -2.2] {
        let [a, b] = [d(-1., z), d(1., z)];
        scratch(s, &[a, b], 0.8 * u);
    }
    let y = slope(-3.) + 0.1;
    s.post(
        DARK,
        Vec2::from(d(-0.45, -3.2)),
        &[(0.26 * u, y), (0., y + 0.02)],
        8,
    );
    s.post(
        DARK,
        Vec2::from(d(0.5, -3.1)),
        &[(0.18 * u, y), (0., y + 0.02)],
        8,
    );
    scratch(s, &[d(0., -1.8), d(0., 3.)], 1.1 * u);
    for k in [-1., 1.] {
        scratch(
            s,
            &[
                d(0.4 * k, -1.),
                d(2.2 * k, -0.7),
                d(2.6 * k, 0.5),
                d(2.2 * k, 1.2),
            ],
            0.36 * u,
        );
        scratch(
            s,
            &[d(0.4 * k, 2.8), d(1.6 * k, 3.1), d(1.7 * k, 4.6)],
            0.4 * u,
        );
        for t in [-0.3, 0., 0.3] {
            scratch(s, &[d(2.2 * k, 1.2), d((2.1 + t) * k, 1.8)], 0.12 * u);
        }
    }
    // The crack that goes in at its mouth.
    for w in [
        d(0.1, -7.),
        d(-0.1, -2.2),
        d(0.15, 0.4),
        d(-0.05, 6.),
        d(0.2, 13.),
    ]
    .windows(2)
    {
        let [a, b] = [w[0], w[1]].map(|(x, z)| Vec3::new(x, slope(z) + 0.09, z));
        ribbon(s, DARK, [a, b], 0.16);
    }
    // The fish on one side and the otter on the other.
    let fish = [(9., -5.), (9.3, -3.), (9.2, 1.), (9., 4.6)];
    scratch(s, &fish, 1.3);
    scratch(s, &[(9.1, -3.6), (10.8, -2.2)], 0.4);
    scratch(s, &[(9.1, -3.6), (7.6, -2.2)], 0.4);
    let otter = [(-12., -5.), (-12.2, -2.), (-12., 2.), (-12.5, 5.4)];
    scratch(s, &otter, 1.);
    for z in [-3.4, 0.6] {
        scratch(s, &[(-13.8, z + 1.), (-12.1, z), (-10.4, z + 1.)], 0.34);
    }
    // Swans with necks much too long, an elk and boats.
    for (i, (x, z, k)) in [
        (15., -8., 1.),
        (19., -2., 1.),
        (17., 5., -1.),
        (-18., -8., 1.),
        (-20., 0., -1.),
        (-17., 7., 1.),
        (22., 9., 1.),
    ]
    .into_iter()
    .enumerate()
    {
        if old && i > 3 {
            continue;
        }
        scratch(s, &[(x - 1.2 * k, z), (x + 0.6 * k, z + 0.2)], 1.);
        scratch(
            s,
            &[
                (x + 0.6 * k, z),
                (x + 1.4 * k, z - 1.6),
                (x + 1.3 * k, z - 3.6),
                (x + 2. * k, z - 3.9),
            ],
            0.24,
        );
        scratch(s, &[(x - 0.3 * k, z + 0.6), (x - 0.2 * k, z + 1.5)], 0.2);
    }
}
