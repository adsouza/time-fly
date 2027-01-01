//! The abbey church of St Gall. An Irishman's hut stood here in 612, by a river with a bear. `+x` is the
//! front, with the two towers, toward the wide yard in the east.
use super::*;

const WALL: Colour = [226, 220, 200];
const TRIM: Colour = [206, 194, 164];
const ROOF: Colour = [138, 84, 66];

pub(super) fn church(s: &mut Site) {
    if s.phase == Some("gozbert") {
        s.with_finish(Finish::Stone, old);
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        s.block(WALL, [2., 0., 112., 26.], 0., 20.);
        s.block(TRIM, [2., 0., 112.8, 26.8], 19.2, 20.2);
        s.ridged(ROOF, [2., 0., 113., 28.], 20.2, 12.);
        rotunda(s);
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            for x in [-46., -36., -26., 24., 34., 43.] {
                for (y, h) in [(3., 6.), (12., 5.4)] {
                    let at = Vec3::new(x, y, side * 13.06);
                    s.light(TRIM, at, out, [3.8, h], false);
                    s.light(
                        PANE,
                        at + point(out * 0.06, 0.4),
                        out,
                        [2.8, h - 0.8],
                        false,
                    );
                }
                s.block(TRIM, [x + 5., side * 13., 1.2, 0.8], 0., 19.4);
            }
        }
        front(s);
        abbey(s);
    });
    s.block([124, 156, 90], [92., 8., 44., 90.], 0., LOW);
    for (x, z) in [(80., 38.), (104., 34.), (84., -26.)] {
        tree(s, Vec2::new(x, z), 11., 1);
    }
}

/// The round hall in the middle bulges out on both sides.
fn rotunda(s: &mut Site) {
    let n = s.steps(24, 16, 10);
    let ring = |k: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let v = Vec2::from_angle(TAU * i as f32 / n as f32);
                Vec2::new(-1. + 19. * k * v.x, 20.6 * k * v.y)
            })
            .collect()
    };
    s.polygon(WALL, &ring(1.), 0., 21.);
    s.polygon(TRIM, &ring(1.03), 20.2, 21.2);
    let steps = [(1.05, 21.2), (0.82, 28.), (0.5, 33.), (0.1, 35.4)];
    for w in steps.windows(2) {
        let [a, b] = [ring(w[0].0), ring(w[1].0)];
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [
                point(a[i], w[0].1),
                point(a[j], w[0].1),
                point(b[j], w[1].1),
                point(b[i], w[1].1),
            ];
            let v = (a[i] + Vec2::X).normalize();
            face(s.m.part(ROOF), &quad, point(v * 0.5, 1.));
        }
    }
    for side in [-1., 1.] {
        for a in [-0.42_f32, 0., 0.42] {
            let v = Vec2::new(a.sin(), side * a.cos());
            let p = Vec2::new(-1. + 19. * v.x, 20.6 * v.y) * 1.002;
            let out = Vec2::new(v.x / 19., v.y / 20.6).normalize();
            for (y, h) in [(3., 6.4), (12., 6.)] {
                s.light(TRIM, point(p, y), out, [4., h], false);
                s.light(
                    PANE,
                    point(p + out * 0.1, y + 0.4),
                    out,
                    [3., h - 0.8],
                    false,
                );
            }
        }
    }
}

/// Between the towers the front swells out a little, with a rail and saints on it.
fn front(s: &mut Site) {
    let x = 58.;
    s.block(WALL, [x + 3., 0., 6., 13.], 0., 28.);
    s.post(WALL, Vec2::new(x + 1., 0.), &[(6.8, 0.), (6.8, 28.)], 16);
    s.post(TRIM, Vec2::new(x + 1., 0.), &[(7.3, 12.), (7.3, 13.)], 16);
    s.post(TRIM, Vec2::new(x + 1., 0.), &[(7.3, 27.), (7.3, 28.2)], 16);
    s.relief(
        TRIM,
        Vec3::new(x + 6., 28.2, 0.),
        Vec2::X,
        &[
            Vec2::new(-6.4, 0.),
            Vec2::new(6.4, 0.),
            Vec2::new(4., 4.),
            Vec2::new(0., 6.6),
            Vec2::new(-4., 4.),
        ],
        1.,
    );
    for y in [2.2, 14.] {
        let at = Vec3::new(x + 7.75, y, 0.);
        s.light(TRIM, at, Vec2::X, [3.6, 8.6], false);
        s.light(
            PANE,
            at + Vec3::new(0.1, 0.5, 0.),
            Vec2::X,
            [2.6, 7.4],
            false,
        );
    }
    for side in [-1., 1.] {
        let p = Vec2::new(x + 2., side * 12.);
        s.block(WALL, [p.x, p.y, 10.6, 10.6], 0., 48.);
        for y in [12., 27., 36., 47.2] {
            s.block(TRIM, [p.x, p.y, 11.6, 11.6], y, y + 1.);
        }
        for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for k in [-4.5, 4.5] {
                let q = p + v * 5.4 + v.perp() * k;
                s.block(TRIM, [q.x, q.y, 1.4, 1.4], 0., 47.4);
            }
            let at = |y: f32| point(p + v * 5.36, y);
            s.light(DARK, at(38.), v, [3., 7.4], false);
            s.light(PANE, at(29.), v, [2., 4.6], false);
            s.medal([60, 66, 86], at(49.6), v, 1.4);
            if v == Vec2::X {
                s.light(PANE, at(15.), v, [2.4, 7.], false);
                s.light(PANE, at(2.6), v, [2.4, 6.4], false);
            }
        }
        let n = s.steps(12, 10, 8);
        s.post(
            COPPER,
            p,
            &[
                (6.6, 48.2),
                (6., 51.),
                (5.6, 54.),
                (3., 56.6),
                (2.4, 58.),
                (2.4, 61.),
                (3.2, 62.),
                (2.2, 64.6),
                (0.2, 67.),
            ],
            n,
        );
        cross(s, p, 66.6, 2.2);
    }
}

/// The wing with the library, whose books have been here for more than a thousand years.
fn abbey(s: &mut Site) {
    for (plan, top) in [
        ([-10., 48., 86., 13.], [15., 23.]),
        ([-46., 32., 13., 26.], [15., 23.]),
        ([58., 74., 46., 13.], [15., 23.]),
        ([56., 42., 13., 52.], [15., 23.]),
    ] {
        Range {
            walls: Walls {
                wall: WALL,
                trim: TRIM,
                roof: ROOF,
                pane: PANE,
            },
            plan,
            foot: 0.,
            eaves: top[0],
            ridge: top[1],
            top: Top::Hip,
            rows: &[[1.8, 2.2], [6.2, 2.4], [10.8, 2.2]],
            wide: 1.3,
            bay: 4.4,
            arched: false,
            dormers: true,
            chimneys: 2,
        }
        .build(s);
    }
    s.block([140, 164, 100], [6., 31., 88., 18.], 0., LOW);
}

/// Abbot Gozbert's long church of the 830s, and the monks' yard beside it.
fn old(s: &mut Site) {
    const STONE: Colour = [190, 180, 156];
    s.block(STONE, [0., 0., 66., 9.4], 0., 16.);
    s.ridged(ROOF, [0., 0., 67., 10.4], 16., 6.);
    for side in [-1., 1.] {
        s.block(STONE, [0., side * 8.6, 66., 8.], 0., 8.);
        let quad = [
            Vec3::new(-33.4, 8., side * 13.),
            Vec3::new(33.4, 8., side * 13.),
            Vec3::new(33.4, 11.4, side * 4.6),
            Vec3::new(-33.4, 11.4, side * 4.6),
        ];
        face(s.m.part(ROOF), &quad, Vec3::new(0., 1., side * 0.4));
        for x in bays(62., 9) {
            let out = Vec2::new(0., side);
            s.light(DARK, Vec3::new(x, 12., side * 4.75), out, [1.3, 2.6], false);
            s.light(
                DARK,
                Vec3::new(x, 3.6, side * 12.65),
                out,
                [1.2, 2.4],
                false,
            );
        }
    }
    s.post(STONE, Vec2::new(33., 0.), &[(4.4, 0.), (4.4, 11.)], 14);
    s.post(ROOF, Vec2::new(33., 0.), &[(4.9, 11.), (0.2, 14.6)], 14);
    for plan in [
        [-4., 40., 50., 9.],
        [-26., 26., 9., 24.],
        [20., 26., 9., 24.],
        [48., 34., 22., 10.],
    ] {
        s.range([STONE, OAK], plan, 6., 4.);
    }
    let p = Vec2::new(-44., -12.);
    tower(s, [STONE, ROOF], p, 3.4, [20., 26.]);
    s.louvres(p, 3.4, [2., 0.9, 15., 2.6], false);
}
