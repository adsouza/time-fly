//! Water that's going somewhere, and the things people stand next to it.
use super::*;

/// A shape with a round top, for writing on.
fn slab(w: f32, h: f32) -> Vec<Vec2> {
    let mut all = vec![Vec2::new(-0.5 * w, 0.), Vec2::new(-0.5 * w, h - 0.5 * w)];
    all.extend((1..6).map(|i| {
        let a = PI - PI * i as f32 / 6.;
        Vec2::new(0.5 * w * a.cos(), h - 0.5 * w + 0.5 * w * a.sin())
    }));
    all.extend([Vec2::new(0.5 * w, h - 0.5 * w), Vec2::new(0.5 * w, 0.)]);
    all
}

/// The Dog River. Every king who came past wrote, I came past. They've got the whole cliff, and they all want the same bit.
pub(super) fn dog(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 110.];
    let mid = |x: f32| 58. + 6. * (0.03 * x).sin();
    let cliff = |x: f32| 6. + 7. * (0.035 * x + 1.).sin() + 2. * (0.11 * x).sin();
    let high = move |p: Vec2| {
        let side = ease(126., 100., p.x.abs()) * ease(106., 84., p.y.abs());
        let hill = 46. * ease(0., 11., cliff(p.x) - p.y) + 9. * ease(10., 50., cliff(p.x) - p.y);
        let bed = 3. * ease(13., 19., (p.y - mid(p.x)).abs());
        let sea = ease(-122., -96., p.x + 0.2 * p.y);
        LOW + side * (bed + hill + 2. * slow(p, 0.05) * ease(4., 20., cliff(p.x) - p.y)) * sea
    };
    ground(s, half, [116, 110], high, |p, y, steep| {
        if y < LOW + 0.5 {
            return mix([112, 152, 142], sea(12.), ease(-96., -112., p.x));
        }
        if steep > 0.6 {
            return mix(
                [206, 192, 166],
                [162, 148, 126],
                0.5 + 0.9 * slow(p.with_y(0.6 * y), 0.14),
            );
        }
        mix([132, 146, 84], [176, 162, 116], 0.5 + 0.9 * slow(p, 0.05))
    });
    let old: Colour = [186, 170, 142];
    let n = if now { 17 } else { 6 };
    for i in 0..n {
        // One each. This one's Ramses, this one's Esarhaddon, he put himself right next door on purpose.
        let x = if now {
            -74. + 9.2 * i as f32
        } else {
            -58. + 22. * i as f32
        };
        let z = cliff(x) + 1.3;
        let lift = 3.6 + 2.6 * odd(i + 3) + if now && i % 3 == 1 { 5.4 } else { 0. };
        let y = LOW + lift;
        let (w, h) = (2.6 + 0.8 * odd(i), 4.4 + 1.2 * odd(i + 8));
        s.block(
            tone(old, -12),
            [x, z - 2., 1.9 * w, 4.6],
            LOW + 2.,
            y + h + 1.3,
        );
        let new = now && i % 4 == 3;
        let c: Colour = if new {
            [232, 226, 212]
        } else {
            [166, 146, 116]
        };
        s.relief(c, Vec3::new(x, y, z + 0.32), Vec2::Y, &slab(w, h), 0.12);
        if s.near() {
            if new {
                for k in 0..5 {
                    let at = Vec3::new(x, y + 0.8 + 0.6 * k as f32, z + 0.48);
                    s.patch(
                        [132, 122, 112],
                        at,
                        Vec2::Y,
                        [-0.34 * w, 0.34 * w],
                        [0., 0.2],
                    );
                }
            } else {
                // A man with a beard, pointing at himself.
                let at = |u: f32, v: f32| Vec3::new(x + u, y + v, z + 0.48);
                let c = tone(old, 22);
                s.patch(c, at(0., 0.5), Vec2::Y, [-0.42, 0.42], [0., 2.1]);
                s.patch(c, at(0.1, 2.7), Vec2::Y, [-0.28, 0.28], [0., 0.6]);
                s.rod(c, at(0.3, 2.2), at(0.9, 2.9), 0.1);
            }
        }
    }
    s.block([206, 190, 156], [0., 30., 190., 5.], LOW + 1., LOW + 3.6);
    if now {
        // The bridge. It's a humpy one. There's a restaurant on the end.
        let x = 62.;
        let lift = |z: f32| LOW + 3.6 + 3.4 * (1. - ((z - mid(x)) / 26.).powi(2)).max(0.);
        for i in 0..16 {
            let z = mid(x) - 24. + 3.2 * i as f32;
            let far = (z - mid(x)).abs();
            let bottom = if far < 15. {
                lift(z) - 1.2 - 2.6 * (far / 9.).powi(2).min(1.)
            } else {
                LOW - 1.
            };
            s.block(
                tone(HONEY, (i % 2) * 7),
                [x, z, 5.4, 3.22],
                bottom.min(lift(z) - 0.9),
                lift(z),
            );
            for k in [-1., 1.] {
                s.block(
                    tone(HONEY, 9),
                    [x + 2.5 * k, z, 0.4, 3.22],
                    lift(z) - 0.1,
                    lift(z) + 0.9,
                );
            }
        }
        let p = Vec2::new(70., mid(70.) + 32.);
        let y = high(p);
        s.block([222, 206, 172], [p.x, p.y, 20., 11.], y - 2., y + 5.);
        s.taper(
            [196, 102, 72],
            [p.x, p.y, 21.4, 12.4],
            y + 4.95,
            y + 7.6,
            [12., 0.4],
        );
        for k in -3..=3 {
            s.light(
                SHADE,
                Vec3::new(p.x + 2.6 * k as f32, y + 0.4, p.y - 5.54),
                -Vec2::Y,
                [1.7, 3.2],
                true,
            );
        }
        crowd(s, 12, [0., 30., 150., 3.], LOW + 3.6);
    } else {
        let all: Vec<_> = (0..s.steps(54, 36, 0))
            .map(|i| (-70. + 3.2 * (i / 2) as f32, 29. + 2. * (i % 2) as f32))
            .collect();
        folk(s, &all, LOW + 3.6);
        for i in 0..3 {
            s.rod(
                OAK,
                Vec3::new(-62. + 24. * i as f32, LOW + 3.6, 30.),
                Vec3::new(-62. + 24. * i as f32, LOW + 8., 30.),
                0.1,
            );
            s.block(
                [176, 52, 62],
                [-61. + 24. * i as f32, 30., 1.8, 0.1],
                LOW + 6.6,
                LOW + 8.,
            );
        }
        beast(
            s,
            Beast {
                coat: [126, 86, 62],
                size: [1.9, 1.3, 0.6],
                horns: 0.,
            },
            Vec2::new(18., 30.),
            0.,
            LOW + 3.6,
        );
    }
    for i in 0..s.steps(70, 46, 16) {
        let p = Vec2::new(-90. + 190. * odd(i + 20), -84. + 70. * odd(i + 120));
        if cliff(p.x) - p.y > 15. {
            bush(s, p, high(p), 4. + 2. * odd(i), i);
        }
    }
    let p = Vec2::new(0., -50.);
    bush(s, p, high(p), 11., 1);
}

/// Hama. It's a wheel for picking up the river. It picks it up and it puts it in a gutter, and it groans the whole time, and
/// you would too.
pub(super) fn hama(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 100.];
    let bank = |p: Vec2| (p.y - 4.).abs() - 19. + 2. * slow(p, 0.05);
    let high = move |p: Vec2| {
        let side = ease(106., 84., p.x.abs()) * ease(96., 76., p.y.abs());
        LOW + side * 3.4 * ease(0., 5., bank(p))
    };
    ground(s, half, [90, 84], high, |p, y, _| {
        if y < LOW + 0.4 {
            let run = mix(
                [92, 132, 116],
                [122, 152, 132],
                0.5 + 0.9 * slow(p * Vec2::new(0.4, 1.), 0.1),
            );
            return if (p.x + 4.).abs() < 3. && p.y > -16. {
                [206, 222, 216]
            } else {
                run
            };
        }
        mix([126, 152, 82], [186, 166, 126], ease(8., 26., bank(p)))
    });
    let y = LOW + 3.4;
    let c: Colour = [206, 184, 146];
    // The little dam, so the river has to go through the wheel. It was going to anyway, but now it's cross.
    span(
        s,
        tone(c, -12),
        2.4,
        [Vec2::new(-7., -16.), Vec2::new(-7., 22.)],
        [LOW - 1., LOW + 1.5],
    );
    wheel(s, Vec2::new(8., -17.), 10.5, LOW + 9.4);
    wheel(s, Vec2::new(2., 21.), 6., LOW + 5.2);
    // The gutter in the sky.
    let top = LOW + 18.6;
    let n = 13;
    for i in 0..n {
        let z = -26. - 5.4 * i as f32;
        if z < -94. {
            continue;
        }
        let foot = high(Vec2::new(14., z));
        for k in [-1., 1.] {
            s.block(
                tone(c, (i % 3) * 4),
                [14. + 1.15 * k, z, 0.9, 1.9],
                foot - 1.,
                top - 2.2,
            );
        }
        s.block(
            tone(c, (i % 3) * 4),
            [14., z, 1.5, 1.9],
            foot - 1.,
            top - 2.2,
        );
        s.block(tone(c, 7), [14., z, 3.2, 5.42], top - 2.25, top - 0.4);
        for k in [-1., 1.] {
            s.block(
                tone(c, 9),
                [14. + 1.35 * k, z, 0.5, 5.42],
                top - 0.45,
                top + 0.5,
            );
        }
        s.block([132, 176, 182], [14., z, 2.2, 5.42], top - 0.45, top - 0.1);
    }
    s.block(c, [14., -23.2, 4.2, 3.4], LOW - 1., top + 0.5);
    for i in 0..16 {
        let p = Vec2::new(
            -90. + 13. * (i % 8) as f32 + if i % 8 > 6 { 34. } else { 0. },
            if i < 8 { -62. } else { 56. },
        );
        let g = high(p);
        let h = 5. + 3. * odd(i);
        s.block(
            tone(c, (i as i32 * 5) % 15 - 7),
            [p.x, p.y, 11.6, 13.],
            g - 2.,
            g + h,
        );
        let out = if i < 8 { 1. } else { -1. };
        for k in [-1., 1.] {
            let at = Vec3::new(p.x + 3. * k, g + 1., p.y + 6.54 * out);
            s.light(SHADE, at, Vec2::new(0., out), [1.3, 2.6], true);
        }
        if i % 3 == 0 {
            s.dome_on(tone(c, 9), p.to_array(), g + h - 0.1, 3.4, 2.8);
        }
    }
    let q = Vec2::new(-50., -84.);
    if now {
        crowd(s, 16, [-30., -34., 70., 12.], y);
        crowd(s, 8, [40., 34., 40., 8.], y);
        // Somebody's going to jump off it. Somebody always does.
        folk(s, &[(8.4, -17.)], LOW + 20.);
    } else {
        crowd(s, 10, [-30., -34., 70., 12.], y);
        for i in 0..4 {
            beast(
                s,
                Beast {
                    coat: [146, 126, 106],
                    size: [1.3, 1., 0.5],
                    horns: 0.,
                },
                Vec2::new(-50. + 9. * i as f32, -38.),
                0.3,
                y,
            );
        }
    }
    for i in 0..s.steps(34, 22, 8) {
        let p = Vec2::new(
            -80. + 160. * odd(i + 20),
            if i % 2 == 0 { -32. } else { 38. } + 7. * odd(i + 60),
        );
        if (p.x - 12.).abs() > 9. {
            bush(s, p, high(p), 5. + 2.4 * odd(i), i);
        }
    }
    bush(s, q, high(q), 21., 1);
}

/// A water wheel as big as a house. It's all wood, and it hasn't got one nail it's sure about.
fn wheel(s: &mut Site, p: Vec2, r: f32, y: f32) {
    let wood: Colour = [112, 82, 60];
    let at = |a: f32, r: f32, z: f32| Vec3::new(p.x + r * a.cos(), y + r * a.sin(), p.y + z);
    let n = s.steps(24, 24, 12);
    for k in [-0.7, 0.7] {
        for i in 0..n {
            let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
            s.beam(wood, at(a, r, k), at(b, r, k), 0.34);
            if s.near() {
                s.beam(tone(wood, 9), at(a, 0.72 * r, k), at(b, 0.72 * r, k), 0.24);
            }
        }
        for i in 0..n / 2 {
            // The spokes miss the middle. They all go past it on one side, like they're being polite.
            let a = TAU * i as f32 / (n / 2) as f32;
            s.beam(tone(wood, 5), at(a + 1.3, 0.12 * r, k), at(a, r, k), 0.26);
        }
    }
    for i in 0..n {
        let a = TAU * (i as f32 + 0.5) / n as f32;
        s.beam(
            tone(wood, 14),
            at(a, 1.02 * r, -1.),
            at(a, 1.02 * r, 1.),
            0.7,
        );
        if s.near() {
            s.beam(tone(wood, -9), at(a, 0.98 * r, 0.), at(a, 1.1 * r, 0.), 0.5);
        }
    }
    s.beam(tone(wood, -12), at(0., 0., -2.2), at(0., 0., 2.2), 1.1);
    let c: Colour = [196, 174, 138];
    for k in [-1., 1.] {
        // The bit that holds it up. It's a triangle, because triangles don't get tired.
        s.taper(
            c,
            [p.x, p.y + 2.3 * k, 1.3 * r, 1.2],
            LOW - 1.,
            y + 0.4,
            [0.16 * r, 1.],
        );
    }
}

/// The temple of Eshmun. He made people better. There's baths, and there's a throne with two sphinxes, and nobody's in it.
pub(super) fn eshmun(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 90.];
    let high = move |p: Vec2| {
        let side = ease(96., 74., p.x.abs()) * ease(86., 66., p.y.abs());
        let hill = 20. * ease(-8., -34., p.y) + 5. * ease(-34., -66., p.y);
        LOW + side * (3. + hill + 0.5 * slow(p, 0.06) * ease(-34., -44., p.y))
    };
    ground(s, half, [84, 78], high, |p, _, steep| {
        let grass = mix([126, 152, 78], [172, 162, 102], 0.5 + 0.9 * slow(p, 0.05));
        let stone = mix([206, 190, 156], grass, ease(40., 60., p.x.abs()));
        if p.y > 46. {
            return [112, 142, 72];
        }
        mix(stone, [176, 158, 122], ease(0.3, 0.7, steep))
    });
    let y = LOW + 3.;
    let c: Colour = [214, 196, 158];
    // Big blocks, one on top of the other, going in a bit every time. Each one's got a king's name on the side nobody sees.
    let rows = s.steps(12, 9, 5);
    for i in 0..rows {
        let t = i as f32 / rows as f32;
        let h = 22. / rows as f32;
        let w = 70. - 7. * t;
        let n = s.steps(11, 8, 4);
        for k in 0..n {
            let u = (k as f32 + 0.5) / n as f32 - 0.5;
            let bit = odd(k + 13 * i);
            if now && k as f32 > n as f32 * (1.5 - t + 0.2 * odd(i)) {
                continue;
            }
            let rect = [w * u, -24. - 3. * t, w / n as f32 - 0.08, 32. - 7. * t];
            s.block(
                tone(c, (17. * bit) as i32 - 9),
                rect,
                y + h * i as f32 - 1.,
                y + h * (i + 1) as f32,
            );
        }
    }
    let top = y + 22.;
    if !now {
        s.placed(Vec2::new(0., -28.), 0., |s| {
            s.block(tone(c, 9), [0., 0., 36., 20.], top - 0.5, top + 0.7);
            s.block(c, [0., -1., 24., 13.], top, top + 9.);
            for z in [-8., 8.] {
                columns::row(
                    s,
                    tone(c, 12),
                    [Vec2::new(-16., z), Vec2::new(16., z)],
                    8,
                    [top + 0.6, 8.6],
                    0.55,
                    true,
                );
            }
            for x in [-16., 16.] {
                columns::row(
                    s,
                    tone(c, 12),
                    [Vec2::new(x, -8.), Vec2::new(x, 8.)],
                    4,
                    [top + 0.6, 8.6],
                    0.55,
                    true,
                );
            }
            s.ridged([176, 92, 68], [0., 0., 37., 20.], top + 9.6, 4.4);
            s.light(
                SHADE,
                Vec3::new(0., top + 0.1, 5.54),
                Vec2::Y,
                [3., 6.],
                false,
            );
        });
    }
    // The throne.
    s.placed(Vec2::new(-46., 4.), 0., |s| {
        let g: Colour = [186, 176, 162];
        s.block(c, [0., -4., 12., 2.], y - 1., y + 5.4);
        s.block(tone(c, -7), [0., 0., 9., 6.], y - 1., y + 1.);
        s.block([112, 166, 176], [0., 7., 12., 7.], y - 1., y + 0.6);
        for (x, z, l, w) in [(0., 11., 14., 1.), (-6.6, 7., 1., 8.), (6.6, 7., 1., 8.)] {
            s.block(c, [x, z, l, w], y - 1., y + 1.1);
        }
        s.block(g, [0., -0.6, 1.7, 1.9], y + 0.9, y + 2.4);
        s.block(g, [0., -1.5, 1.7, 0.5], y + 0.9, y + 4.);
        for k in [-1., 1.] {
            s.block(tone(g, 7), [1.4 * k, 0., 0.8, 2.6], y + 0.9, y + 2.3);
            s.taper(
                tone(g, 7),
                [1.4 * k, 1., 0.7, 0.7],
                y + 2.2,
                y + if now { 2.7 } else { 3.9 },
                [0.5, 0.5],
            );
            s.block(tone(g, 12), [1.8 * k, -0.4, 0.14, 1.5], y + 2., y + 3.5);
        }
    });
    // Baths. This one's for knees.
    for i in 0..5 {
        let p = Vec2::new(46. - 15. * i as f32, 14. + 3. * (i % 2) as f32);
        s.block(c, [p.x, p.y, 10., 8.], y - 1., y + 0.9);
        let wet = !now || i % 2 == 0;
        s.block(
            if wet {
                [112, 166, 176]
            } else {
                [166, 156, 112]
            },
            [p.x, p.y, 8.2, 6.2],
            y + 0.7,
            y + 0.96,
        );
    }
    let floor = Vec2::new(20., 34.);
    s.block(c, [floor.x, floor.y, 30., 13.], y - 1., y + 0.6);
    for i in 0..s.steps(40, 20, 0) {
        let p = floor + Vec2::new(-12.6 + 2.8 * (i % 10) as f32, -4.2 + 2.8 * (i / 10) as f32);
        let c = [[176, 92, 72], [232, 222, 196], [92, 112, 126]][(i + i / 10) % 3];
        s.block(c, [p.x, p.y, 2.4, 2.4], y + 0.5, y + 0.68);
    }
    columns::row(
        s,
        tone(c, 9),
        [Vec2::new(-38., 28.), Vec2::new(-4., 28.)],
        8,
        [y, 5.],
        0.4,
        !now,
    );
    crowd(s, if now { 6 } else { 24 }, [8., 24., 70., 8.], y);
    bits(s, c, if now { 44 } else { 0 }, [-10., 38., 90., 12.], y);
    for i in 0..s.steps(54, 36, 12) {
        // Oranges. There's oranges right up to the door.
        let p = Vec2::new(-84. + 12. * (i % 15) as f32, 50. + 9. * (i / 15) as f32);
        bush(s, p, high(p), 4. + 0.6 * odd(i), i);
        if s.full() && i % 2 == 0 {
            s.boulder([236, 142, 52], p + Vec2::new(1.5, 1.1), high(p) + 2.3, 0.26);
        }
    }
    let p = Vec2::new(-56., -50.);
    bush(s, p, high(p), 17., 1);
}
