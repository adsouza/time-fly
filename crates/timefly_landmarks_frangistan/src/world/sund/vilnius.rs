//! St Anne's in Vilnius, a small church whose front is drawn in brick: thirty-three shapes of it. `-x` is the
//! front.
use super::*;

const RED: Colour = [176, 80, 58];
const DEEP: Colour = [138, 58, 46];
const HALF: f32 = 5.8;
const LONG: f32 = 28.;

pub(super) fn church(s: &mut Site) {
    s.block(COBBLES, [8., 6., 62., 52.], 0., 0.63);
    // The nave and its many-sided end.
    let e = LONG - 5.;
    s.block(RED, [0.5 * e + 1.5, 0., e - 3., 2. * HALF], 0., 12.4);
    s.ridged(
        TILES,
        [0.5 * e + 1., 0., e - 1., 2. * HALF + 0.8],
        12.4,
        8.2,
    );
    s.post(
        RED,
        Vec2::new(e, 0.),
        &[(HALF, 0.), (HALF, 12.4), (0., 12.4)],
        8,
    );
    s.steep(TILES, Vec2::new(e, 0.), [HALF + 0.5, 12.3, 20.6], 8);
    for t in bays(e - 4., 4) {
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            let at = Vec3::new(0.5 * e + 2. + t, 3.2, side * HALF);
            s.light(DEEP, at - Vec3::Y * 0.3, v, [2.6, 8.4], true);
            s.light(PANE, at + 0.05 * point(v, 0.), v, [1.9, 7.6], true);
            let x = 0.5 * e + 2. + t - (e - 4.) / 8.;
            s.block(RED, [x, side * (HALF + 0.6), 0.9, 1.3], 0., 8.6);
            s.taper(
                TILES,
                [x, side * (HALF + 0.6), 0.9, 1.3],
                8.6,
                11.,
                [0.8, 0.2],
            );
        }
    }
    for k in [-1_f32, 0., 1.] {
        let v = Vec2::from_angle(0.25 * PI * k);
        let at = point(Vec2::new(e, 0.) + 0.925 * HALF * v, 3.2);
        s.light(PANE, at + 0.05 * point(v, 0.), v, [1.7, 7.4], true);
    }
    front(s);
    if s.phase == Some("now") {
        bell_tower(s);
        for (i, p) in [(-16., -14.), (20., -15.), (30., -14.), (34., 14.)]
            .into_iter()
            .enumerate()
        {
            tree(s, p.into(), 11. + (i % 3) as f32, i);
        }
    } else {
        s.block(LOG, [6., 24., 8., 6.], 0., 3.);
        s.ridged(SHAKES, [6., 24., 9., 7.], 3., 3.);
    }
    folk(s, &[(-9., 1.), (-10., 2.2), (-7., -5.), (-14., 9.)], 0.63);
}

/// Two towers, a gable between them, and curved ribs that cross over the whole of it.
fn front(s: &mut Site) {
    let x = 1.6;
    s.block(RED, [x, 0., 3.2, 2. * HALF], 0., 13.2);
    let f = |y: f32, z: f32, d: f32| Vec3::new(-d, y, z);
    let out = Vec2::NEG_X;
    for side in [-1., 1.] {
        let p = Vec2::new(x, side * 4.7);
        s.block(RED, [p.x, p.y, 3.4, 3.], 0., 14.6);
        s.post(RED, p, &[(1.7, 14.4), (1.6, 19.4), (0., 19.4)], 8);
        s.steep(RED, p, [1.5, 19.3, 25.4], 8);
        cross(s, p, 25.2, 1.1);
        for i in 0..4 {
            let v = Vec2::from_angle(PI * (0.5 * i as f32 + 0.25));
            let q = p + 1.9 * v;
            s.post(RED, q, &[(0.3, 14.4), (0.3, 16.6), (0., 18.2)], 4);
            let v = Vec2::from_angle(0.5 * PI * i as f32);
            s.light(DARK, point(p + 1.58 * v, 15.6), v, [0.7, 3.], true);
        }
        for (y, high) in [(1.2, 4.2), (6., 3.4), (10., 3.6)] {
            s.light(DEEP, f(y, p.y, 0.12), out, [1.9, high], true);
            s.light(PANE, f(y + 0.3, p.y, 0.18), out, [1.1, high - 0.8], true);
        }
        for z in [-1.5, 1.5] {
            s.post(
                DEEP,
                Vec2::new(-0.1, p.y + z),
                &[(0.24, 0.), (0.24, 14.8), (0., 16.6)],
                6,
            );
        }
    }
    // The middle, with a small spire on it.
    s.block(RED, [x, 0., 2.6, 4.2], 13., 16.4);
    s.post(
        RED,
        Vec2::new(x, 0.),
        &[(1.35, 16.2), (1.3, 19.6), (0., 19.6)],
        8,
    );
    s.steep(RED, Vec2::new(x, 0.), [1.25, 19.5, 24.2], 8);
    cross(s, Vec2::new(x, 0.), 24., 1.);
    s.light(DEEP, f(5.6, 0., 0.06), out, [4.2, 7.4], true);
    s.light(PANE, f(5.9, 0., 0.12), out, [3.4, 6.6], true);
    for z in [-0.9, 0., 0.9] {
        s.rod(DEEP, f(5.9, z, 0.2), f(11.6 - z.abs(), z, 0.2), 0.12);
    }
    for z in [-3.1, 0., 3.1] {
        let [w, h] = if z == 0. { [2.6, 4.2] } else { [1.7, 3.4] };
        s.light(DEEP, f(0.6, z, 0.1), out, [w + 0.7, h + 0.5], true);
        s.light(OAK, f(0.6, z, 0.16), out, [w, h], true);
    }
    // The curved ribs: up from the towers' feet, in over the window, and out again to a point.
    let rib = |k: f32, top: f32| {
        [
            (3.1, 5.4),
            (3.05, 8.4),
            (2.6, 10.6),
            (1.7, 12.2),
            (0.7, 13.4),
            (0.2, 14.6),
            (0., 16.4),
        ]
        .map(|(z, y): (f32, f32)| (k * z, 5.4 + (y - 5.4) * (top - 5.4) / 11.))
    };
    for (k, top) in [(1., 16.6), (0.72, 14.2)] {
        for w in rib(k, top).windows(2) {
            for side in [-1., 1.] {
                let [a, b] = [w[0], w[1]].map(|(z, y)| f(y, side * z, 0.3));
                s.beam(DEEP, a, b, 0.3);
            }
        }
    }
    for y in [5.2, 13.3] {
        s.block(DEEP, [0., 0., 0.7, 2. * HALF + 1.], y - 0.2, y + 0.15);
    }
}

/// The bell tower next door, which is four hundred years younger and hopes nobody notices.
fn bell_tower(s: &mut Site) {
    let p = Vec2::new(4., 22.);
    s.block(RED, [p.x, p.y, 6., 6.], 0., 13.);
    s.post(RED, p, &[(2.9, 12.9), (2.9, 19.), (0., 19.)], 8);
    s.steep(RED, p, [3., 18.9, 25.5], 8);
    cross(s, p, 25.3, 1.2);
    for v in SIDES {
        for (y, w, h) in [(1., 2., 3.4), (6., 1.8, 3.), (13.6, 1.4, 4.)] {
            let out = if y > 13. { 2.7 } else { 3. };
            let at = point(p + (out + 0.04) * v, y);
            s.light(DEEP, at, v, [w + 0.6, h + 0.4], true);
            s.light(DARK, at + 0.06 * point(v, 0.), v, [w, h], true);
        }
        let q = p + 2.7 * (v + v.perp());
        s.post(RED, q, &[(0.5, 12.8), (0.5, 15.4), (0., 17.6)], 4);
    }
}
