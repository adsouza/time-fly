//! Ögedei Khan's palace at Karakorum, as a friar saw it in 1254: a hall like a church, with a
//! tree of silver inside its door that poured out four kinds of drink. In this file `+z` is the
//! front, which is south.
use super::*;

const EARTH: Colour = [170, 148, 112];
const SILVER: Colour = [206, 210, 214];
const FLOORING: Colour = [96, 128, 104];
/// The terrace's top.
const DECK: f32 = LOW + 2.;
const HALL: [f32; 2] = [38., 46.];

pub(super) fn palace(s: &mut Site) {
    s.block([176, 168, 152], [0., 0., 50., 58.], 0., DECK);
    for x in [-9., 0., 9.] {
        let foot = Vec3::new(x, LOW, 34.);
        s.climb([176, 168, 152], foot, Vec3::new(x, DECK, 29.), 5., 0.);
    }
    let [l, w] = HALL;
    s.block(FLOORING, [0., 0., l, w], DECK - 0.1, DECK + 0.12);
    let (nave, low, high) = (7., DECK + 6., DECK + 11.);
    // Walls, with three doors to the south.
    s.block(TEMPLE.wall, [0., -0.5 * w, l, 0.6], DECK, low);
    for side in [-1., 1.] {
        s.block(TEMPLE.wall, [side * 0.5 * l, 0., 0.6, w], DECK, low);
        s.block(TEMPLE.wall, [side * 4.6, 0.5 * w, 3.6, 0.6], DECK, low);
        s.block(TEMPLE.wall, [side * 15.4, 0.5 * w, 7.2, 0.6], DECK, low);
    }
    s.block(TEMPLE.post, [0., 0.5 * w, l, 0.7], DECK + 4.6, low);
    // Two rows of pillars make a nave and two sides.
    for side in [-1., 1.] {
        for k in 0..8 {
            let p = Vec2::new(side * nave, w * (k as f32 / 7. - 0.5) * 0.94);
            let line = [(0.55, DECK), (0.45, high)];
            s.post(TEMPLE.post, p, &line, s.steps(10, 6, 4));
        }
        s.block(TEMPLE.wall, [side * nave, 0., 0.5, w], low + 1.6, high);
        aisle(
            s,
            side,
            [nave, 0.5 * l + 1.8, 0.5 * w + 1.8],
            [low, low + 3.4],
        );
    }
    for v in [-1., 1.] {
        s.block(TEMPLE.wall, [0., v * 0.5 * w, 2. * nave, 0.5], low, high);
    }
    s.placed(Vec2::ZERO, 0.5 * PI, |s| {
        let half = Vec2::new(0.5 * w + 2.6, nave + 2.6);
        s.swept_roof(TEMPLE.tile, Vec2::ZERO, half, 18., [high, 5.]);
        s.ridge(GOLD, Vec2::ZERO, 18., high + 5., 1.);
    });
    // The khan sat high at the north end, with stairs up on both hands.
    s.block([164, 60, 48], [0., -18., 8., 5.], DECK, DECK + 2.4);
    s.block(GOLD, [0., -19.4, 3., 1.2], DECK + 2.4, DECK + 4.4);
    for side in [-1., 1.] {
        let foot = Vec3::new(side * 3., DECK + 0.1, -11.);
        s.climb(TIMBER, foot, foot + Vec3::new(0., 2.3, -4.5), 1.4, DECK);
    }
    silver_tree(s, Vec2::new(0., 13.));
    s.m.light(
        Vec3::new(0., DECK + 7., 0.),
        30.,
        [Vec3::new(-19., DECK, -23.), Vec3::new(19., high, 23.)],
    );
}

/// The lower roof over one side, leaning on the nave.
fn aisle(s: &mut Site, side: f32, [near, far, half]: [f32; 3], [lo, hi]: [f32; 2]) {
    let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
    let quad = [
        at(near, hi, -half),
        at(near, hi, half),
        at(far, lo - 0.3, half),
        at(far, lo - 0.3, -half),
    ];
    s.with_finish(Finish::RoofTile, |s| {
        face(s.m.part(TEMPLE.tile), &quad, Vec3::new(side, 2., 0.));
    });
    let under = quad.map(|p| p - Vec3::Y * 0.3);
    face(s.m.part(TIMBER), &under, Vec3::new(-side, -2., 0.));
    for v in [-0.5, 0.5] {
        let z = v * HALL[1];
        let end = [
            at(near, lo, z),
            at(near, hi - 0.3, z),
            at(0.5 * HALL[0], lo, z),
        ];
        face(s.m.part(TEMPLE.wall), &end, Vec3::Z * v);
        face(s.m.part(TEMPLE.wall), &end, Vec3::NEG_Z * v);
    }
    let n = 4;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = near + (far - near) * t;
        let y = hi + (lo - hi) * t;
        let size = Vec3::new((far - near) / n as f32, 1., 2. * half);
        s.m.collide(Vec3::new(side * x, y - 0.2, 0.), size);
    }
}

/// Four lions at its roots, four snakes that pour, and an angel on top who blew a trumpet when
/// the khan wanted a drink.
fn silver_tree(s: &mut Site, p: Vec2) {
    let n = s.steps(10, 6, 5);
    let trunk = [(0.7, DECK), (0.4, DECK + 1.2), (0.26, DECK + 6.6)];
    s.post(SILVER, p, &trunk, n);
    for k in 0..4 {
        let way = Vec2::from_angle(PI * (0.25 + 0.5 * k as f32));
        let q = p + way * 1.7;
        s.block(SILVER, [q.x, q.y, 0.8, 0.8], DECK, DECK + 1.3);
        let head = p + way * 2.2;
        s.block(SILVER, [head.x, head.y, 0.6, 0.6], DECK + 1., DECK + 1.7);
        let snake = [
            point(p, DECK + 5.),
            point(p + way * 1.4, DECK + 6.2),
            point(p + way * 2.5, DECK + 5.4),
            point(p + way * 2.8, DECK + 4.),
        ];
        for w in snake.windows(2) {
            s.beam(GOLD, w[0], w[1], 0.09);
        }
        s.post(SILVER, p + way * 2.9, &[(0.7, DECK), (0.8, DECK + 0.8)], n);
    }
    for k in 0..s.steps(40, 20, 8) {
        let way = Vec2::from_angle(2.4 * k as f32) * (0.8 + 2. * spread(k * 7));
        let y = DECK + 5. + 1.9 * spread(k * 3 + 1);
        let q = p + way;
        s.rod(SILVER, point(p, y - 0.5), point(q, y), 0.04);
        s.block(SILVER, [q.x, q.y, 0.4, 0.4], y - 0.05, y + 0.06);
    }
    let angel = [
        (0.3, DECK + 6.5),
        (0.34, DECK + 7.2),
        (0.12, DECK + 7.7),
        (0.2, DECK + 8.),
        (0., DECK + 8.2),
    ];
    s.post(GOLD, p, &angel, n);
    let mouth = point(p, DECK + 7.9);
    s.beam(GOLD, mouth, mouth + Vec3::new(0., 0.4, 1.3), 0.06);
}

/// What was left: the terrace, a few stumps, and the wall gone soft.
pub(super) fn ruins(s: &mut Site) {
    s.block(EARTH, [0., 0., 48., 56.], 0., LOW + 1.4);
    for i in 0..s.steps(44, 30, 16) {
        let p = Vec2::new(44., 52.) * (Vec2::new(spread(i * 13), spread(i * 7 + 4)) - 0.5);
        let h = 0.3 + 1.1 * spread(i * 5 + 2);
        let c = if i % 3 == 0 { TEMPLE.tile } else { GREY };
        s.block(c, [p.x, p.y, 1.3, 1.], LOW + 1.2, LOW + 1.4 + h);
    }
}
