//! The Wieskirche: an egg-shaped church in a cow meadow under the Alps, for a wooden figure that somebody
//! saw crying in 1738. `+x` is east, where the choir and the tower are.
use super::*;

const WALL: Colour = [238, 228, 204];
const TRIM: Colour = [250, 246, 234];
const NAVE: Vec2 = Vec2::new(-7.5, 0.);

/// The nave's wall: an oval, `k` as wide as it is.
fn oval(n: usize, k: f32) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let v = Vec2::from_angle(TAU * i as f32 / n as f32);
            NAVE + Vec2::new(17. * v.x, 14. * v.y) * k
        })
        .collect()
}

pub(super) fn church(s: &mut Site) {
    let n = s.steps(28, 20, 12);
    s.block(SAND, [-32., 0., 10., 16.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        s.polygon(WALL, &oval(n, 1.), 0., 15.);
        s.polygon(TRIM, &oval(n, 1.03), 14.2, 15.2);
        porch(s);
        choir(s);
        belfry(s);
        for i in 0..n {
            let t = TAU * (i as f32 + 0.5) / n as f32;
            let v = Vec2::from_angle(t);
            let p = NAVE + Vec2::new(17. * v.x, 14. * v.y) * 0.998;
            let out = Vec2::new(v.x / 17., v.y / 14.).normalize();
            if v.x.abs() > 0.78 {
                continue;
            }
            if i % 2 == 0 {
                s.light(TRIM, point(p, 3.), out, [2.7, 6.4], false);
                s.light(PANE, point(p + out * 0.07, 3.3), out, [2., 5.7], false);
                s.medal(TRIM, point(p, 11.8), out, 1.35);
                s.medal(PANE, point(p + out * 0.07, 11.8), out, 1.);
            } else if s.near() {
                s.square_pane(TRIM, point(p + out * 0.1, 1.), out, [0.8, 13.2]);
            }
        }
    });
    // The roof is an egg too.
    let rings = [(1.06, 15.2), (0.8, 21.6), (0.5, 26.), (0.16, 28.)];
    for w in rings.windows(2) {
        let [a, b] = [oval(n, w[0].0), oval(n, w[1].0)];
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [
                point(a[i], w[0].1),
                point(a[j], w[0].1),
                point(b[j], w[1].1),
                point(b[i], w[1].1),
            ];
            let up = point((a[i] - NAVE).normalize() * 0.5, 1.);
            face(s.m.part(TILES), &quad, up);
        }
    }
    s.polygon(TILES, &oval(n, 0.17), 27.6, 28.1);
    s.taper(TILES, [15., 0., 30., 15.4], 15., 26., [28., 0.4]);
    for (i, (x, z)) in [
        (-34., 24.),
        (-20., 30.),
        (12., 26.),
        (34., 20.),
        (-38., -26.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + (i % 3) as f32, i);
    }
}

/// The front, bent like the nave, with columns and a curly gable.
fn porch(s: &mut Site) {
    let line: Vec<Vec2> = [
        (-20., -9.),
        (-25.6, -6.4),
        (-28.4, -2.4),
        (-28.4, 2.4),
        (-25.6, 6.4),
        (-20., 9.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon(WALL, &line, 0., 15.);
    let grown: Vec<Vec2> = line.iter().map(|p| *p * Vec2::new(1.02, 1.05)).collect();
    s.polygon(TRIM, &grown, 14.2, 15.2);
    for z in [-3.4, 3.4] {
        for (x, k) in [(-28.7, 1.), (-27.2, 1.5)] {
            let p = Vec2::new(x, z * k);
            s.post(
                TRIM,
                p,
                &[(0.7, 0.), (0.5, 0.9), (0.46, 12.6), (0.7, 14.2)],
                s.steps(10, 8, 6),
            );
        }
    }
    let gable = [
        Vec2::new(-5.6, 0.),
        Vec2::new(5.6, 0.),
        Vec2::new(4.6, 2.4),
        Vec2::new(3., 3.2),
        Vec2::new(2.2, 5.6),
        Vec2::new(0., 7.),
        Vec2::new(-2.2, 5.6),
        Vec2::new(-3., 3.2),
        Vec2::new(-4.6, 2.4),
    ];
    s.relief(WALL, Vec3::new(-28., 15.2, 0.), Vec2::NEG_X, &gable, 1.);
    s.taper(TILES, [-22., 0., 12., 13.], 15.2, 22.5, [10., 0.5]);
    cross(s, Vec2::new(-28.4, 0.), 22., 2.2);
    let at = |y: f32| Vec3::new(-28.45, y, 0.);
    s.light(TRIM, at(LOW), Vec2::NEG_X, [3.4, 5.4], false);
    s.light(
        OAK,
        at(LOW) - Vec3::X * 0.07,
        Vec2::NEG_X,
        [2.5, 4.6],
        false,
    );
    s.light(PANE, at(8.), Vec2::NEG_X, [2.2, 4.4], false);
    s.medal(PANE, at(17.6) - Vec3::X * 0.7, Vec2::NEG_X, 0.9);
}

fn choir(s: &mut Site) {
    s.block(WALL, [15., 0., 23., 14.6], 0., 15.);
    s.block(TRIM, [15., 0., 23.4, 15.2], 14.2, 15.2);
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for x in [11., 16.4, 21.8] {
            let at = Vec3::new(x, 2., side * 7.3);
            for y in [0., 6.8] {
                s.light(TRIM, at + Vec3::Y * y, out, [2.5, 4.6], false);
                s.light(
                    PANE,
                    at + Vec3::Y * (y + 0.3) + point(out * 0.06, 0.),
                    out,
                    [1.8, 3.9],
                    false,
                );
            }
        }
    }
}

fn belfry(s: &mut Site) {
    let p = Vec2::new(27.6, -1.3);
    s.block(WALL, [p.x, p.y, 7., 7.4], 0., 30.);
    for y in [15., 23., 29.6] {
        s.block(TRIM, [p.x, p.y, 7.7, 8.1], y, y + 0.7);
    }
    let n = s.steps(12, 10, 8);
    for (v, w) in [
        (Vec2::X, 3.55),
        (Vec2::NEG_X, 3.55),
        (Vec2::Y, 3.75),
        (Vec2::NEG_Y, 3.75),
    ] {
        let at = |y: f32| point(p + v * w, y);
        s.light(DARK, at(24.2), v, [1.9, 4.2], false);
        s.light(PANE, at(17.), v, [1.2, 3.], false);
        s.medal([238, 232, 214], at(21.4), v, 1.1);
        s.medal([60, 66, 84], at(21.4) + point(v * 0.05, 0.), v, 0.85);
    }
    let cap = [
        (4.6, 30.2),
        (4.2, 31.6),
        (3., 33.),
        (3.3, 35.),
        (2.8, 37.2),
        (1., 39.2),
        (0.9, 40.6),
        (1.2, 41.4),
        (0.1, 44.4),
    ];
    s.post(COPPER, p, &cap, n);
    cross(s, p, 44.2, 2.4);
}
