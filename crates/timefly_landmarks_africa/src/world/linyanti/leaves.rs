//! Things that grow where there isn't anything to grow on. I think they just didn't ask.
use super::*;

/// The place where you look at the Fish River Canyon. The canyon's that way, `-z`. You can't miss it. Well, you mustn't.
pub(super) fn lookout(s: &mut Site) {
    let half = [44., 40.];
    let high = |p: Vec2| LOW + 0.5 + 0.2 * slow(p, 0.08);
    ground(s, half, [44, 40], high, |p, _, _| {
        mix([152, 122, 98], [126, 104, 88], 0.5 + 0.8 * slow(p, 0.09))
    });
    let y = LOW + 0.6;
    let stone: Colour = [142, 112, 92];
    s.block(tone(stone, 14), [0., -14., 26., 12.], y - 1., y + 0.5);
    for (x, z, l, w) in [
        (0., -19.7, 26., 0.6),
        (-12.7, -14., 0.6, 12.),
        (12.7, -14., 0.6, 12.),
    ] {
        s.block(stone, [x, z, l, w], y - 0.6, y + 1.5);
    }
    for (x, z) in [(-9., -17.), (9., -17.), (9., -11.), (-9., -11.)] {
        s.block(tone(stone, -10), [x, z, 0.8, 0.8], y, y + 3.4);
    }
    s.taper(
        [122, 92, 72],
        [0., -14., 22., 9.4],
        y + 3.3,
        y + 4.2,
        [20., 7.4],
    );
    for x in [-5., 5.] {
        s.block(OAK, [x, -13., 3., 0.6], y + 0.4, y + 0.94);
    }
    folk(
        s,
        &[(-4., -18.), (-2.6, -18.2), (3., -18.), (6.4, -17.)],
        y + 0.5,
    );
    for (i, (x, z)) in [(-24., 2.), (22., 8.), (-8., 20.), (27., -14.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        quiver(s, p, high(p), [6.5, 5., 4., 4.6][i]);
    }
    for i in 0..18 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(34., 31.) * (0.6 + 0.4 * odd(i));
        if (p - Vec2::new(0., -14.))
            .abs()
            .cmpgt(Vec2::new(15., 8.))
            .any()
        {
            s.boulder(
                tone(stone, (i % 3) as i32 * 9 - 9),
                p,
                high(p) - 0.2,
                0.5 + 0.7 * odd(i + 5),
            );
        }
    }
}

/// Welwitschias. They've got two leaves. That's all they're getting, and they've made them last a thousand years.
pub(super) fn welwitschia(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [90., 80.];
    let high = |p: Vec2| {
        LOW + 0.8 + 0.5 * slow(p, 0.05)
            - 0.4 * ease(9., 3., (p.y - 30. - 7. * (0.05 * p.x).sin()).abs())
            + 4.6 * ease(26., 3., p.distance(Vec2::new(-52., -42.)))
    };
    ground(s, half, [84, 74], high, |p, _, _| {
        let c = mix([186, 158, 124], [162, 136, 108], 0.5 + 0.8 * slow(p, 0.06));
        mix(
            [212, 190, 154],
            c,
            ease(3., 9., (p.y - 30. - 7. * (0.05 * p.x).sin()).abs()),
        )
    });
    let k = if now { 1. } else { 0.4 };
    for i in 0..s.steps(46, 34, 20) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::new(70., 62.)
            * if i == 0 {
                0.
            } else {
                0.18 + 0.82 * odd(i + 2).sqrt()
            };
        let big = if i == 0 { 2.6 } else { 0.7 + 0.9 * odd(i + 50) };
        leaves(s, p, high(p), k * big, i);
    }
    for i in 0..6 {
        let p = Vec2::new(-46. + 16. * i as f32, -44. + 6. * odd(i));
        beast(s, SPRINGBOK, p, TAU * odd(i), high(p));
    }
    for i in 0..3 {
        let p = Vec2::new(28. + 9. * i as f32, 46. + 4. * odd(i));
        beast(s, GEMSBOK, p, 2. + odd(i), high(p));
    }
    if now {
        // There's a ring of stones round the big one, so nobody treads on its leaf. You'd never forgive yourself.
        for i in 0..26 {
            let p = Vec2::from_angle(TAU * i as f32 / 26.) * 7.;
            s.boulder([142, 124, 108], p, high(p) - 0.12, 0.3 + 0.12 * odd(i));
        }
        folk(
            s,
            &[(8.6, 3.), (9.4, 4.4), (8., 5.6)],
            high(Vec2::new(9., 4.)),
        );
    }
}

/// One of them. The leaves split at the ends, like hair.
fn leaves(s: &mut Site, p: Vec2, lo: f32, k: f32, i: usize) {
    s.post(
        [112, 86, 66],
        p,
        &[
            (0.5 * k, lo - 0.3),
            (0.56 * k, lo + 0.34 * k),
            (0.2 * k, lo + 0.4 * k),
        ],
        8,
    );
    let n = s.steps(9, 5, 4);
    for j in 0..n {
        let a = 2.4 * i as f32 + if j % 2 == 0 { 0. } else { PI } + 1.5 * (odd(i + 7 * j) - 0.5);
        let v = Vec2::from_angle(a);
        let w = (0.13 + 0.07 * odd(i + j)) * k;
        let at = |r: f32, h: f32| Vec3::new(p.x + k * r * v.x, lo + k * h, p.y + k * r * v.y);
        let c = tone([112, 142, 92], (j % 3) as i32 * 9 - 9);
        let far = 1.5 + 0.7 * odd(i + 3 * j);
        s.beam(c, at(0.3, 0.3), at(0.9, 0.56), w);
        s.beam(c, at(0.9, 0.56), at(far, 0.1), w);
        if s.near() {
            s.beam([176, 142, 92], at(far, 0.1), at(far + 0.4, 0.08), 0.8 * w);
        }
    }
}

/// The Succulent Karoo. It's stones. It's stones for eleven months. And then somebody says go.
pub(super) fn karoo(s: &mut Site) {
    let bloom = s.phase == Some("bloom");
    let half = [130., 116.];
    let high = |p: Vec2| {
        let a = 21. * ease(44., 6., p.distance(Vec2::new(-46., -48.)));
        let b = 13. * ease(36., 5., p.distance(Vec2::new(38., -58.)));
        LOW + 1. + 0.9 * slow(p, 0.04) + a.max(b)
    };
    ground(s, half, [110, 98], high, |p, y, steep| {
        let c = mix([202, 168, 126], [172, 132, 104], 0.5 + 0.8 * slow(p, 0.05));
        let stone = mix(c, [132, 106, 92], ease(0.35, 0.8, steep));
        if !bloom {
            return stone;
        }
        let t = slow(p + Vec2::new(40., 9.), 0.045);
        let low = mix([202, 112, 162], [232, 206, 92], ease(-0.3, -0.02, t));
        let flower = mix(low, [232, 148, 62], ease(0.04, 0.3, t));
        mix(flower, stone, ease(LOW + 7., LOW + 15., y))
    });
    for i in 0..s.steps(420, 200, 70) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.78 * odd(i + 500).sqrt());
        let y = high(p);
        let k = 0.4 + 0.4 * odd(i + 77);
        let c: Colour = [[122, 142, 104], [142, 122, 96], [106, 132, 112]][i % 3];
        s.post(
            c,
            p,
            &[(0.6 * k, y - 0.2), (k, y + 0.7 * k), (0., y + 1.2 * k)],
            6,
        );
        if bloom {
            let c = [
                [236, 116, 42],
                [246, 222, 96],
                [222, 92, 166],
                [242, 240, 232],
            ][i % 4];
            s.post(
                c,
                p,
                &[
                    (0.8 * k, y + 0.9 * k),
                    (0.9 * k, y + 1.1 * k),
                    (0., y + 1.3 * k),
                ],
                6,
            );
        }
    }
    for i in 0..9 {
        let v = Vec2::from_angle(0.7 * i as f32) * (14. + 20. * odd(i));
        let p = Vec2::new(-46., -48.) + v;
        quiver(s, p, high(p), 4. + 1.6 * odd(i + 4));
    }
    let top = Vec2::new(-46., -48.);
    quiver(s, top, high(top), 6.);
    for i in 0..7 {
        let p = Vec2::new(-20. + 13. * i as f32, 18. + 16. * odd(i));
        beast(s, GEMSBOK, p, TAU * odd(i + 4), high(p));
    }
    for i in 0..5 {
        let p = Vec2::new(44. + 7. * odd(i), 48. + 5. * i as f32);
        beast(s, SPRINGBOK, p, TAU * odd(i), high(p));
    }
}
