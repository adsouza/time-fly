//! Røros, a town for copper, high up and very cold. The church is the only big thing made of stone, because
//! the works paid for it. `+x` runs along the church, with the tower at `-x`, the north-west.
use super::*;

const SLAG: Colour = [104, 92, 88];

pub(super) fn town(s: &mut Site) {
    if s.phase == Some("wood") {
        wooden(s);
    } else {
        stone(s);
    }
    yard(s);
    cottages(s);
    slag(s);
    folk(
        s,
        &[
            (-32., 2.),
            (-33., 0.),
            (-10., 26.),
            (-11., 27.),
            (20., 27.),
            (34., 26.),
        ],
        0.62,
    );
}

/// The first church, all wood, from 1651.
fn wooden(s: &mut Site) {
    let c = [0., 0., 26., 11.];
    s.block(LOG, c, 0., 6.);
    s.gabled(LOG, c, [5.95, 11.6]);
    s.ridged(SHAKES, [0., 0., 27., 12.4], 6., 6.);
    glaze(s, Some(WHITE), c, &[2.2], [1., 1.8, 5.]);
    s.block(LOG, [-14., 0., 6., 6.], 0., 13.);
    s.taper(SHAKES, [-14., 0., 7., 7.], 12.9, 22., [0.2, 0.2]);
    s.square_pane(OAK, Vec3::new(-17.04, 0.6, 0.), Vec2::NEG_X, [1.7, 2.8]);
}

/// The big white one with eight sides, for sixteen hundred people.
fn stone(s: &mut Site) {
    let ring = |k: f32| -> Vec<Vec2> {
        [
            (19., 6.),
            (12., 13.),
            (-12., 13.),
            (-19., 6.),
            (-19., -6.),
            (-12., -13.),
            (12., -13.),
            (19., -6.),
        ]
        .map(|(x, z)| Vec2::new(2. + k * x, k * z))
        .to_vec()
    };
    s.polygon(STONE, &ring(1.02), 0., 1.2);
    s.polygon(WHITE, &ring(1.), 1.1, 11.6);
    s.polygon(STONE, &ring(1.035), 11.2, 12.);
    // The roof goes up to a short ridge from every side.
    let line = ring(1.05);
    let n = line.len();
    for i in 0..n {
        let [a, b] = [line[i], line[(i + 1) % n]];
        let top = |p: Vec2| Vec3::new(2. + (p.x - 2.).clamp(-7., 7.), 20.4, 0.);
        let out = (0.5 * (a + b) - Vec2::new(2., 0.)).normalize();
        let part = s.m.part(SHAKES);
        let up = point(out, 0.8);
        let [p, q] = [point(a, 11.9), point(b, 11.9)];
        face(part, &[p, q, top(b)], up);
        if top(a) != top(b) {
            face(part, &[p, top(b), top(a)], up);
        }
    }
    if s.near() {
        for i in 0..n {
            let [a, b] = [ring(1.)[i], ring(1.)[(i + 1) % n]];
            let out = -(b - a).perp().normalize();
            let out = if out.dot(0.5 * (a + b) - Vec2::new(2., 0.)) < 0. {
                -out
            } else {
                out
            };
            let k = if a.distance(b) > 16. { 4 } else { 1 };
            for j in 0..k {
                let p = a.lerp(b, (j as f32 + 0.5) / k as f32);
                for (y, h) in [(2.4, 3.4), (7.2, 2.6)] {
                    s.light(
                        STONE,
                        point(p + 0.02 * out, y - 0.2),
                        out,
                        [2., h + 0.4],
                        false,
                    );
                    s.light(PANE, point(p + 0.06 * out, y), out, [1.5, h], false);
                }
            }
            s.block(SLAG, [a.x, a.y, 1.1, 1.1], 1., 11.3);
        }
    }
    // The tower, with the sign of the copper works on it: Venus, and two hammers.
    let c = [-20.5, 0., 9., 9.];
    s.block(WHITE, c, 0., 24.);
    for y in [11.4, 18., 23.6] {
        s.block(STONE, [-20.5, 0., 9.6, 9.6], y, y + 0.5);
    }
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            s.block(SLAG, [-20.5 + 4.4 * a, 4.4 * b, 0.9, 0.9], 0.6, 23.6);
        }
    }
    for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let p = Vec2::new(-20.5, 0.) + 4.5 * v;
        s.light(DARK, point(p, 19.), v, [1.8, 3.6], false);
        let at = |t: f32, y: f32| point(p + 0.12 * v + t * v.perp(), y);
        s.medal(DARK, at(0., 15.6), v, 0.9);
        s.medal(WHITE, at(0.02, 15.6) + 0.04 * point(v, 0.), v, 0.6);
        s.rod(DARK, at(0., 14.7), at(0., 13.), 0.12);
        s.rod(DARK, at(-0.6, 13.9), at(0.6, 13.9), 0.12);
        s.rod(DARK, at(-1.2, 12.2), at(1.1, 13.2), 0.1);
        s.rod(DARK, at(1.2, 12.2), at(-1.1, 13.2), 0.1);
    }
    s.light(
        OAK,
        Vec3::new(-25.04, 0.8, 0.),
        Vec2::NEG_X,
        [2.4, 4.4],
        false,
    );
    s.post(
        DARK,
        Vec2::new(-20.5, 0.),
        &[
            (6., 24.),
            (5., 26.6),
            (2.4, 28.6),
            (2.2, 31.),
            (0.3, 36.),
            (0., 36.6),
        ],
        8,
    );
    s.post(
        GOLD,
        Vec2::new(-20.5, 0.),
        &[(0.4, 36.4), (0.5, 37.), (0., 37.6)],
        6,
    );
}

fn yard(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(STONE, [0., 21. * side, 66., 1.], 0., 1.4);
        s.block(STONE, [33. * side, 12.4, 1., 17.], 0., 1.4);
        s.block(STONE, [33. * side, -12.4, 1., 17.], 0., 1.4);
    }
    if s.near() {
        for i in 0..12 {
            s.block(
                DARK,
                [-26. + 5. * i as f32, 17. + (i % 2) as f32, 0.9, 0.2],
                0.,
                1.3,
            );
        }
    }
}

/// Small houses of logs with grass on top, where the goat could go.
fn cottages(s: &mut Site) {
    for (j, z) in [31., 43.].into_iter().enumerate() {
        for i in 0..7 {
            let k = i + 3 * j;
            let c = [
                -42. + 13.4 * i as f32,
                z + 0.8 * (k % 3) as f32,
                8. + (k % 3) as f32,
                5.4,
            ];
            let paint = [LOG, [122, 92, 70], FALU, LOG, [190, 150, 88]][k % 5];
            s.block(paint, c, 0., 2.6);
            s.gabled(paint, c, [2.55, 4.6]);
            s.ridged(GRASS, [c[0], c[1], c[2] + 0.8, c[3] + 0.9], 2.6, 2.4);
            chimney(s, STONE, Vec2::new(c[0] + 1., c[1]), [4., 6.]);
            if s.near() {
                for side in [-1., 1.] {
                    let v = Vec2::new(0., side);
                    let at = |t: f32| Vec3::new(c[0] + t * c[2], 0.9, c[1] + side * 2.73);
                    s.square_pane(OAK, at(0.05) - Vec3::Y * 0.5, v, [1., 1.8]);
                    for t in [-0.3, 0.32] {
                        s.square_pane(WHITE, at(t), v, [1.1, 1.1]);
                        s.square_pane(PANE, at(t) + point(0.04 * v, 0.15), v, [0.8, 0.8]);
                    }
                }
            }
        }
    }
}

/// The heaps of slag, black all winter, because nothing grows on them.
fn slag(s: &mut Site) {
    for (x, z, r, h) in [
        (-30., -44., 17., 8.),
        (-6., -50., 20., 11.),
        (22., -46., 18., 9.),
    ] {
        s.post(
            SLAG,
            Vec2::new(x, z),
            &[(r, 0.), (0.7 * r, 0.62 * h), (0.3 * r, h), (0., 1.04 * h)],
            s.steps(13, 9, 7),
        );
    }
}
