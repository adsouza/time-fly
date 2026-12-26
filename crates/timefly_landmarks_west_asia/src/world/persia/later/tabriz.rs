//! The bazaar of Tabriz, where the roads from China, Russia and Turkey met: a whole town under one
//! brick roof of little domes, with a hole in each for the sun. In the middle the Mozaffarieh, the
//! hall of the carpet sellers. An earthquake threw it all down in 1780 and they built it again.
use super::*;

const HALF: Vec2 = Vec2::new(66., 50.);
const ROOF: f32 = 6.2;
/// The open yards of the inns, `[x, z, l, w]`.
const YARDS: [[f32; 4]; 4] = [
    [-40., -22., 26., 34.],
    [-38., 28., 30., 20.],
    [38., 26., 30., 24.],
    [42., -26., 22., 28.],
];
/// The carpet sellers' hall.
const HALL: [f32; 4] = [1., 4., 17., 66.];

pub(super) fn bazaar(s: &mut Site) {
    s.block(FLAGS, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    match s.phase {
        Some("quake") => quake(s),
        phase => {
            let hall = phase == Some("carpets");
            roofs(s, hall);
        }
    }
}

fn roofs(s: &mut Site, hall: bool) {
    let all = [0., 0., 2. * HALF.x - 2., 2. * HALF.y - 2.];
    s.with_finish(Finish::Brick, |s| {
        s.slab_round(BUFF, all, &YARDS, LOW, ROOF);
        // The streets stand higher than the shops, each a row of domes.
        let lanes = [
            [-20., 0., 7., 96.],
            [22., 0., 7., 96.],
            [0., -42., 128., 7.],
            [0., 42., 128., 6.6],
        ];
        for [x, z, l, w] in lanes {
            s.block(WORN, [x, z, l, w], ROOF, ROOF + 2.);
            let on_x = l > w;
            let n = s.steps((l.max(w) / 6.2) as usize, (l.max(w) / 9.) as usize, 0);
            for i in 0..n {
                let u = l.max(w) * ((i as f32 + 0.5) / n as f32 - 0.5);
                let p = Vec2::new(x, z) + if on_x { Vec2::X * u } else { Vec2::Y * u };
                let r = 2.9;
                let y = ROOF + 2.;
                let dome = [(r, y), (0.75 * r, y + 1.5), (0.22 * r, y + 2.3)];
                s.post(FIRED, p, &dome, s.steps(9, 6, 4));
                s.block(NIGHT, [p.x, p.y, 0.8, 0.8], y + 2.2, y + 2.36);
            }
        }
        // Shops all round the outside too, in the lanes between it and the town.
        let edge = |x: f32, z: f32| 0.5 * Vec2::new(x * all[2], z * all[3]);
        for (a, b, out, n) in [
            (edge(-1., 1.), edge(1., 1.), Vec2::Y, 30),
            (edge(-1., -1.), edge(1., -1.), Vec2::NEG_Y, 30),
            (edge(1., -1.), edge(1., 1.), Vec2::X, 22),
            (edge(-1., -1.), edge(-1., 1.), Vec2::NEG_X, 22),
        ] {
            let n = s.steps(n, n, 0);
            s.blind(NIGHT, [a, b], out, n, [LOW, 2.8, 3.9]);
        }
        let taken = |p: Vec2| {
            let near = |[x, z, l, w]: [f32; 4], by: f32| {
                (p.x - x).abs() < 0.5 * l + by && (p.y - z).abs() < 0.5 * w + by
            };
            YARDS.iter().chain(&lanes).any(|&r| near(r, 2.6)) || near(HALL, 2.6)
        };
        s.cupolas(WORN, all, ROOF, 5.4, taken);
        if hall {
            carpets(s);
        } else {
            s.block(BUFF, HALL, ROOF, ROOF + 1.2);
            s.cupolas(WORN, HALL, ROOF + 1.2, 6., |_| false);
        }
    });
    for (i, yard) in YARDS.into_iter().enumerate() {
        inn(s, yard, i);
    }
}

/// Two floors of shops under a line of big ribbed domes.
fn carpets(s: &mut Site) {
    let [x, z, l, w] = HALL;
    s.block(FIRED, HALL, ROOF, 10.4);
    for i in 0..5 {
        let p = Vec2::new(x, z + w * (i as f32 - 2.) / 5.4);
        let r = if i == 2 { 6.4 } else { 4.9 };
        let n = s.steps(16, 10, 6);
        s.post(BUFF, p, &[(1.08 * r, 10.4), (1.04 * r, 12.)], n);
        s.onion(FIRED, p, 12., [r, 0.8 * r], 0.);
        if s.near() {
            let y = 12. + 0.79 * r;
            s.post(CREAM, p, &[(0.9, y), (0.8, y + 0.9), (0., y + 1.4)], 8);
            for k in 0..8 {
                let out = radial(k, 8);
                s.panel(NIGHT, p + out * 1.075 * r, out, [0.9, 1.1], 10.6);
            }
        }
    }
    for side in [-1., 1.] {
        let u = x + side * 0.5 * l;
        let ends = [Vec2::new(u, z - 0.48 * w), Vec2::new(u, z + 0.48 * w)];
        s.blind(NIGHT, ends, Vec2::new(side, 0.), 16, [7., 2.4, 2.8]);
    }
}

/// A yard with a pool, trees, and arches in two rows round it.
fn inn(s: &mut Site, [x, z, l, w]: [f32; 4], seed: usize) {
    s.block(CREAM, [x, z, 7.4, 5.4], 0., LOW + 0.4);
    s.block(WATER, [x, z, 6.4, 4.4], 0., LOW + 0.46);
    for (i, [u, v]) in [[-0.28, -0.3], [0.28, 0.3], [-0.28, 0.3], [0.28, -0.3]]
        .into_iter()
        .enumerate()
    {
        s.tree(
            Vec2::new(x + u * l, z + v * w),
            LOW,
            6.5 + 2. * spread(seed * 9 + i),
        );
    }
    let (hx, hz) = (0.5 * l - 0.05, 0.5 * w - 0.05);
    let v = |a: f32, b: f32| Vec2::new(x + a * hx, z + b * hz);
    for (a, b, out, long) in [
        (v(-1., -1.), v(1., -1.), Vec2::Y, l),
        (v(-1., 1.), v(1., 1.), Vec2::NEG_Y, l),
        (v(-1., -1.), v(-1., 1.), Vec2::X, w),
        (v(1., -1.), v(1., 1.), Vec2::NEG_X, w),
    ] {
        let n = s.steps((long / 3.6) as usize, (long / 3.6) as usize, 0);
        for lo in [LOW, 3.4] {
            s.blind(NIGHT, [a, b], out, n, [lo, 2.4, 2.4]);
        }
    }
}

/// January 1780: heaps of brick, and walls that end in the air.
fn quake(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        for i in 0..s.steps(46, 30, 16) {
            let p = Vec2::new(
                (spread(i * 3) - 0.5) * 1.84 * HALF.x,
                (spread(i * 5 + 1) - 0.5) * 1.8 * HALF.y,
            );
            let long = 6. + 9. * spread(i * 7);
            let at = if i % 2 == 0 {
                [p.x, p.y, long, 1.1]
            } else {
                [p.x, p.y, 1.1, long]
            };
            if p.x.abs() < HALF.x - 8. && p.y.abs() < HALF.y - 8. {
                s.broken(BUFF, at, LOW, 1.6 + 2.6 * spread(i));
            }
        }
        s.block(FIRED, [-20., -8., 7., 9.], LOW, 7.6);
        s.panel(NIGHT, Vec2::new(-20., -3.4), Vec2::Y, [3.6, 5.2], LOW);
    });
    for i in 0..s.steps(40, 24, 12) {
        let p = Vec2::new(
            (spread(i * 11 + 2) - 0.5) * 1.8 * HALF.x,
            (spread(i * 13 + 4) - 0.5) * 1.76 * HALF.y,
        );
        let r = 1.6 + 2.6 * spread(i * 3 + 1);
        s.post(
            WORN,
            p,
            &[(r, LOW - 0.1), (0.6 * r, 1.2), (0., 1.9)],
            s.steps(7, 5, 4),
        );
    }
}
