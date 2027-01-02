//! Things in the ground. Some people dug for iron, and some people dug for somebody's great great great grandad.
use super::*;

const SOIL: Colour = [186, 104, 66];

/// Begon. There's fifty-three ovens, and they're not for dinner.
pub(super) fn begon(s: &mut Site) {
    let lit = s.phase == Some("lit");
    let half = [92., 82.];
    let brook = |p: Vec2| p.y - 7. * (0.045 * p.x).sin();
    let high = |p: Vec2| LOW + 0.6 + 2.6 * ease(3., 22., brook(p).abs()) + 0.3 * slow(p, 0.07);
    ground(s, half, [92, 82], high, |p, _, _| {
        let grass = mix([146, 156, 82], [176, 160, 92], 0.5 + 0.8 * slow(p, 0.06));
        let c = mix(grass, SOIL, ease(46., 26., p.length()) * 0.8);
        mix([156, 128, 92], c, ease(1.5, 5., brook(p).abs()))
    });
    for i in 0..53 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let x = -38. + 76. * (i / 2) as f32 / 26.;
        let z = 7. * (0.045 * x).sin() + side * (10. + 10. * odd(i));
        let p = Vec2::new(x + 2. * odd(i + 60), z);
        let y = high(p);
        let clay = tone([172, 106, 72], (i % 3) as i32 * 7 - 7);
        if lit {
            s.post(
                clay,
                p,
                &[(0.95, y - 0.4), (0.8, y + 1.), (0.5, y + 2.5)],
                s.steps(10, 8, 5),
            );
            s.post([56, 40, 34], p, &[(0.34, y + 2.4), (0.3, y + 2.56)], 6);
            if i % 3 == 0 {
                s.post([246, 142, 52], p, &[(0.3, y + 2.5), (0., y + 3.4)], 5);
            }
        } else {
            s.ring(clay, p, [0.5, 0.95], y - 0.3, y + 0.56 + 0.4 * odd(i));
        }
        if i % 4 == 0 {
            s.boulder(
                [66, 58, 58],
                p + Vec2::new(0., 3.4 * side),
                high(p) - 0.5,
                1.6,
            );
        }
    }
    if lit {
        for i in 0..34 {
            let p = Vec2::new(-36. + 72. * odd(i), 0.);
            let p = p + Vec2::new(
                0.,
                7. * (0.045 * p.x).sin() + if i % 2 == 0 { 7.4 } else { -7.4 },
            );
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        folk(
            s,
            &[(4., 8.), (6., 9.), (-8., 30.)],
            high(Vec2::new(4., 9.)),
        );
    }
    let top = Vec2::new(-20., -42.);
    bush(s, top, high(top), 11., 3);
    for i in 0..s.steps(40, 40, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(78., 69.) * (0.68 + 0.3 * odd(i));
        if p.y < 24. || p.x.abs() > 40. {
            bush(s, p, high(p), 5. + 4. * odd(i + 3), i);
        }
    }
}

/// Télé-Nugar. They took the iron out and left some bits in, for the ceiling to sit on. That's good thinking.
pub(super) fn nugar(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let half = [106., 94.];
    let porch = |p: Vec2| ease(33., 29., p.x.abs()) * ease(-34., -30., p.y);
    let high = |p: Vec2| {
        let hill = ease(
            -5.,
            -12.,
            p.y + 5. * (0.07 * p.x).sin() * ease(30., 46., p.x.abs()),
        );
        LOW + 1. + 12. * hill * (1. - porch(p)) * ease(98., 60., p.x.abs()) * ease(-90., -60., p.y)
    };
    ground(s, half, [116, 102], high, |p, _, steep| {
        let grass = mix([196, 176, 102], [166, 156, 82], 0.5 + 0.8 * slow(p, 0.06));
        let c = mix(grass, [142, 82, 62], ease(0.4, 0.9, steep));
        mix(
            c,
            [156, 92, 66],
            ease(4., -8., p.y) * ease(44., 30., p.x.abs()),
        )
    });
    let y = LOW + 1.;
    let rock: Colour = [146, 84, 62];
    // The roof's in strips with holes left between, so the light comes in. It makes stripes on everybody.
    for k in 0..6 {
        let x = -26.5 + 10.6 * k as f32;
        s.taper(
            tone(rock, (k % 3) * 6 - 6),
            [x, -12., 10.7, 6.],
            y + 5.2,
            y + 12.,
            [10.7, 4.4],
        );
        s.block(
            tone(rock, (k % 2) * 5 - 8),
            [x, -27., 10.7, 15.],
            y + 5.6,
            y + 11.9,
        );
        if k % 2 == 0 {
            s.block(tone(rock, -4), [x - 3.4, -17., 3.9, 7.], y + 5.6, y + 11.9);
            s.block(tone(rock, -4), [x + 3.4, -17., 3.9, 7.], y + 5.6, y + 11.9);
        } else {
            s.block(tone(rock, -4), [x, -17., 10.7, 7.], y + 5.6, y + 11.9);
        }
    }
    for x in [-26.5, -5.3, 15.9, -15.9, 5.3, 26.5] {
        // Grass on top, with the holes left open.
        s.block([178, 162, 92], [x, -28., 10.7, 13.], y + 11.8, y + 12.1);
    }
    for k in 0..7 {
        for (i, z) in [-12., -22.].into_iter().enumerate() {
            let p = Vec2::new(-31.8 + 10.6 * k as f32, z);
            let r = 1.3 + 0.5 * odd(k * 2 + i);
            s.post(
                tone(rock, 8),
                p,
                &[
                    (1.5 * r, y - 0.6),
                    (r, y + 2.),
                    (r, y + 3.6),
                    (2. * r, y + 5.7),
                ],
                s.steps(10, 8, 5),
            );
        }
    }
    s.block([72, 46, 40], [0., -33.6, 64., 1.4], y - 0.6, y + 6.);
    for i in 0..if busy { 22 } else { 4 } {
        let p = Vec2::new(-26. + 52. * odd(i), -28. + 32. * odd(i + 30));
        folk(s, &[(p.x, p.y)], y);
    }
    if busy {
        for i in 0..12 {
            let p = Vec2::new(-34. + 68. * odd(i), 8. + 10. * odd(i + 50));
            s.boulder([112, 62, 52], p, y - 0.4, 0.9 + 0.8 * odd(i + 4));
        }
    } else {
        for i in 0..s.steps(20, 0, 0) {
            // Bats. They think it was dug for them, and nobody's said.
            let p = Vec3::new(
                -24. + 48. * odd(i),
                y + 3.2 + 1.8 * odd(i + 8),
                -24. + 26. * odd(i + 30),
            );
            s.rod([52, 44, 46], p, p + Vec3::new(0.5, 0.18, 0.1), 0.06);
            s.rod([52, 44, 46], p, p + Vec3::new(-0.5, 0.18, -0.1), 0.06);
        }
    }
    super::super::lofty::wood(s, half, 70, 9., high, |p| {
        p.y > -38. && p.x.abs() < 60. && p.y < 50.
    });
}

/// Djourab. It's all sand. And it used to be a lake with hippos in, and somebody was walking about by it, and we've found his head.
pub(super) fn djourab(s: &mut Site) {
    let half = [122., 110.];
    let now = s.phase == Some("now");
    let dune = |p: Vec2| {
        [(-62., -46., 30.), (30., -66., 34.), (76., 6., 26.)]
            .into_iter()
            .map(|(x, z, r)| {
                let q = p - Vec2::new(x, z);
                let t = q.y + 0.03 * q.x * q.x;
                0.3 * r
                    * ease(-r, 0., t)
                    * ease(0.34 * r, 0., t)
                    * ease(1.5 * r, 0.1 * r, q.x.abs())
            })
            .fold(0., f32::max)
    };
    let high = |p: Vec2| LOW + 0.9 + 0.25 * slow(p, 0.05) + dune(p);
    ground(s, half, [122, 110], high, |p, _, _| {
        let old = mix([176, 172, 166], [196, 186, 168], 0.5 + 0.8 * slow(p, 0.09));
        mix(
            sand(p),
            old,
            ease(0.1, -0.1, slow(p, 0.04) + 0.16) * ease(1.2, 0.2, dune(p)),
        )
    });
    let bone: Colour = [104, 88, 82];
    for i in 0..26 {
        let p = Vec2::from_angle(2.4 * i as f32) * (6. + 60. * (i as f32 / 26.));
        if dune(p) > 0.3 {
            continue;
        }
        let y = high(p);
        s.placed(p, TAU * odd(i), |s| {
            if i % 3 == 0 {
                for k in 0..5 {
                    let x = -1.6 + 0.8 * k as f32;
                    s.rod(
                        bone,
                        Vec3::new(x, y - 0.2, -0.7),
                        Vec3::new(x + 0.1, y + 0.7, 0.),
                        0.07,
                    );
                }
            } else {
                s.rod(
                    bone,
                    Vec3::new(-0.8, y + 0.1, 0.),
                    Vec3::new(0.8, y + 0.14, 0.),
                    0.12,
                );
            }
        });
    }
    // That's him. He's called Toumai. It means hope of life. He's only a head but he's a very good one.
    let at = Vec2::new(2., 3.);
    let y = high(at);
    s.boulder(tone(bone, 18), at, y - 0.02, 0.34);
    s.block(
        tone(bone, 18),
        [at.x + 0.34, at.y, 0.3, 0.34],
        y + 0.02,
        y + 0.26,
    );
    s.block(
        tone(bone, -30),
        [at.x + 0.46, at.y, 0.12, 0.3],
        y + 0.24,
        y + 0.32,
    );
    folk(s, &[(4.6, 5.), (1., 6.4), (0., 5.4), (5., 2.)], y);
    if now {
        for i in 0..4 {
            let p = Vec2::new(-24. + 7. * i as f32, 44.);
            tent(s, [[216, 206, 176], [122, 146, 112]][i % 2], p, high(p));
        }
        for i in 0..14 {
            let p = Vec2::new(-40. + 80. * odd(i), -20. + 50. * odd(i + 40));
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        for i in 0..3 {
            let p = Vec2::new(-20. + 6. * i as f32, 34.);
            camel(s, p, 0.3, high(p));
        }
    }
}
