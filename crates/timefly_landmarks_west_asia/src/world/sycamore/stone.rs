//! Rocks, and the things rocks get up to when they think you aren't looking.
use super::*;

/// Arbel. It's a field, and you're walking along it, and then there isn't any more field. There's people's front doors in
/// the cliff. You'd have to be very good at stairs.
pub(super) fn arbel(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [220., 190.];
    let brink = |x: f32| 10. + 14. * (0.021 * x).sin() + 6. * (0.063 * x).sin();
    let high = move |p: Vec2| {
        let side = ease(216., 178., p.x.abs()) * ease(-186., -150., p.y) * ease(186., 160., p.y);
        let out = p.y - brink(p.x);
        let face = 62. * ease(7., 0., out) + 30. * ease(18., 12., out);
        LOW + side
            * (4. + face + 34. * ease(140., 16., out) + 3. * slow(p, 0.04) * ease(-20., -40., out))
    };
    ground(s, half, [150, 150], high, |p, _, steep| {
        if steep > 1.1 {
            return mix(
                [216, 196, 162],
                [176, 152, 122],
                0.5 + 0.9 * slow(Vec2::new(p.x, 0.3 * p.y), 0.09),
            );
        }
        let grass = mix([126, 152, 76], [186, 172, 108], 0.5 + 0.9 * slow(p, 0.05));
        mix(
            grass,
            [206, 190, 158],
            0.8 * ease(10., 0., (p.y - brink(p.x)).abs()),
        )
    });
    let top = LOW + 130.;
    let c: Colour = [222, 204, 170];
    // The doors in the cliff.
    for i in 0..26 {
        let x = -120. + 9.6 * i as f32;
        let (f, h) = ((i % 2) as f32, 74. + 9. * (i % 2) as f32 + 3. * odd(i));
        let z = brink(x) + 6.6 - 1.2 * f;
        s.block(tone(c, -9), [x, z, 4.4, 5.], LOW + h - 1.6, LOW + h + 4.);
        s.light(
            [58, 46, 40],
            Vec3::new(x, LOW + h, z + 2.54),
            Vec2::Y,
            [1.9, 2.9],
            true,
        );
    }
    if !now {
        // A wall with towers in, halfway up nothing.
        for (i, x) in [-44., -14., 16., 46.].into_iter().enumerate() {
            let z = brink(x) + 11.;
            s.block(
                tone(BASALT, 30 + 4 * i as i32),
                [x, z, 15., 6.],
                LOW + 58.,
                LOW + 86.,
            );
            s.merlons(
                c,
                [Vec2::new(x - 7., z + 2.6), Vec2::new(x + 7., z + 2.6)],
                LOW + 86.,
                2.3,
                [1.4, 1.3, 0.8],
            );
            for k in [-3.6, 3.6] {
                s.light(
                    SHADE,
                    Vec3::new(x + k, LOW + 79., z + 3.04),
                    Vec2::Y,
                    [1.1, 2.4],
                    true,
                );
            }
        }
        crowd(s, 10, [0., -24., 90., 12.], top - 25.);
    } else {
        for (i, x) in [-30., 22.].into_iter().enumerate() {
            let z = brink(x) + 11.;
            s.broken(tone(BASALT, 30), [x, z, 17., 4.], LOW + 58. + i as f32, 15.);
        }
        crowd(s, 9, [60., -14., 40., 8.], high(Vec2::new(60., -14.)));
    }
    for i in 0..18 {
        let p = Vec2::new(-130. + 260. * odd(i), -60. - 70. * odd(i + 40));
        beast(s, GOAT, p, 6. * odd(i + 3), high(p));
    }
    for i in 0..s.steps(60, 40, 12) {
        let p = Vec2::new(
            -170. + 340. * odd(i),
            if i % 3 == 0 {
                -40. - 90. * odd(i + 40)
            } else {
                60. + 90. * odd(i + 40)
            },
        );
        bush(s, p, high(p), 4. + 3. * odd(i), i);
    }
    let p = Vec2::new(-40., -50.);
    bush(s, p, high(p), 16., 1);
}

/// Makhtesh Ramon, and the Carpentry. It's a hill made of little planks, and they're all rock. Somebody had a whole hill of
/// pencils and forgot to sharpen them.
pub(super) fn ramon(s: &mut Site) {
    let wet = s.phase == Some("old");
    let half = [190., 170.];
    let high = move |p: Vec2| {
        let side = ease(186., 158., p.x.abs()) * ease(166., 138., p.y.abs());
        let d = (p / Vec2::new(1., 0.84)).length();
        let hill = 24. * ease(118., 20., d + 9. * slow(p, 0.05));
        LOW + side * (4. + hill + 1.6 * slow(p, 0.06) * ease(150., 90., d))
    };
    ground(s, half, [110, 100], high, |p, _, _| {
        let sand = mix([226, 198, 146], [206, 156, 112], 0.5 + 0.9 * slow(p, 0.03));
        let sand = mix(
            sand,
            [172, 92, 82],
            0.5 * ease(0.2, 1., slow(p + Vec2::splat(90.), 0.022)),
        );
        mix(
            [86, 66, 58],
            sand,
            ease(66., 116., p.length() + 12. * slow(p, 0.06)),
        )
    });
    for i in 0..s.steps(620, 320, 70) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * (6. + 84. * odd(i + 300).sqrt())
            * Vec2::new(1., 0.84);
        let y = high(p);
        let c = tone([112, 82, 70], (i as i32 * 7) % 31 - 15);
        let (l, r) = (1.6 + 2.2 * odd(i), 0.4 + 0.35 * odd(i + 50));
        if i % 3 == 0 {
            s.post(c, p, &[(r, y - 0.6), (r, y + 0.7 * l)], 6);
        } else {
            let d = 0.5 * l * Vec2::from_angle(6. * odd(i + 20));
            s.rod(
                c,
                point(p - d, y + 0.3),
                point(p + d, y + 0.3 + 0.5 * odd(i + 9)),
                0.8 * r,
            );
        }
    }
    for i in 0..10 {
        let a = 1.3 * i as f32;
        let p = 128. * Vec2::from_angle(a) * Vec2::new(1., 0.84);
        beast(s, IBEX, p, a + 1., high(p));
    }
    if wet {
        // People with camels, going from a long way away to a longer way away, with the smell on the back.
        for i in 0..12 {
            let p = Vec2::new(-140. + 14. * i as f32, 128. + 5. * (0.5 * i as f32).sin());
            timefly_landmarks_kit::world::outdoors::camel(s, p, 0.05, high(p));
        }
        crowd(s, 6, [-60., 136., 100., 2.], high(Vec2::new(-60., 136.)));
    } else {
        // There's a path on planks now, so nobody treads on the planks.
        let way = [
            (-150., 110.),
            (-92., 66.),
            (-50., 40.),
            (-16., 14.),
            (18., 12.),
        ]
        .map(Vec2::from);
        for w in way.windows(2) {
            for k in 0..6 {
                let (p, q) = (
                    w[0].lerp(w[1], k as f32 / 6.),
                    w[0].lerp(w[1], (k + 1) as f32 / 6.),
                );
                let (a, b) = (point(p, high(p) + 0.9), point(q, high(q) + 0.9));
                s.girder([176, 142, 102], 2., a, b, [a.y - 1.4, b.y - 1.4]);
            }
        }
        let p = Vec2::new(18., 12.);
        s.block(
            [176, 142, 102],
            [p.x, p.y, 7., 7.],
            high(p) - 1.,
            high(p) + 1.,
        );
        crowd(s, 5, [p.x, p.y, 5., 5.], high(p) + 1.);
    }
    let p = Vec2::new(-120., -84.);
    bush(s, p, high(p), 26., 9);
}

/// Har Karkom. All the stones are black on top, and if you scratch one it's pale underneath. So everybody did a goat.
pub(super) fn karkom(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [120., 110.], 3., |p| {
        mix([196, 166, 132], [222, 192, 152], 0.5 + 0.9 * slow(p, 0.04))
    });
    let y = LOW + 3.;
    let black: Colour = [78, 64, 58];
    let pale: Colour = [226, 196, 156];
    for i in 0..26 {
        let a = 2.4 * i as f32;
        let p = (20. + 74. * odd(i + 11)) * Vec2::from_angle(a);
        if p.length() < 24. {
            continue;
        }
        let (w, h) = (3. + 2.4 * odd(i), 2.2 + 2. * odd(i + 5));
        s.placed(p, a - 0.5 * PI + PI, |s| {
            s.taper(
                tone(black, (i as i32 * 7) % 15 - 7),
                [0., 0., w + 0.8, 2.6],
                y - 0.6,
                y + h,
                [w, 2.],
            );
            if now || i % 2 == 0 {
                s.placed(Vec2::ZERO, 0., |s| {
                    drawing(s, pale, i % 4, [y + 0.3 * h, 1.24 + 0.02 * h], 0.5 * h)
                });
            }
        });
    }
    for i in 0..s.steps(150, 90, 24) {
        let p = (26. + 80. * odd(i + 60)) * Vec2::from_angle(2.4 * i as f32 + 0.4);
        s.boulder(
            tone(black, (i as i32 * 5) % 19 - 9),
            p,
            y - 0.2,
            0.4 + 0.7 * odd(i),
        );
    }
    // A ring of standing-up stones. They're not doing anything. They're just stood up, and it changes everything.
    for i in 0..14 {
        let a = TAU * i as f32 / 14.;
        let p = 13. * Vec2::from_angle(a);
        s.placed(p, a, |s| {
            let h = 1.3 + 1.4 * odd(i + 2);
            if now && i % 5 == 2 {
                s.block(tone(black, 12), [1., 0., h, 0.8], y - 0.2, y + 0.62);
            } else {
                s.taper(
                    tone(black, 12),
                    [0., 0., 0.6, 1.],
                    y - 0.4,
                    y + h,
                    [0.4, 0.7],
                );
            }
        });
    }
    s.boulder(tone(black, 20), Vec2::ZERO, y - 0.4, 1.8);
    if now {
        crowd(s, 3, [18., 4., 5., 6.], y);
    } else {
        for i in 0..7 {
            let p = 46. * Vec2::from_angle(0.5 + 0.34 * i as f32);
            for k in 0..9 {
                let b = TAU * k as f32 / 9.;
                s.boulder(
                    tone(pale, -40),
                    p + 2.8 * Vec2::from_angle(b),
                    y - 0.2,
                    0.55,
                );
            }
            s.taper(
                [142, 112, 86],
                [p.x, p.y, 4.4, 4.4],
                y + 0.3,
                y + 2.6,
                [1.2, 1.2],
            );
        }
        crowd(s, 26, [0., 0., 44., 44.], y);
    }
    for i in 0..9 {
        let p = Vec2::new(-70. + 130. * odd(i + 4), -60. + 30. * odd(i + 14));
        beast(s, IBEX, p, 6. * odd(i), y);
    }
    bush(s, Vec2::new(-84., 66.), y, 9., 9);
}

/// A picture on a rock, scratched on the `+z` side: a goat with big horns, a person with their arms up, a ladder, or feet.
fn drawing(s: &mut Site, c: Colour, which: usize, [y, z]: [f32; 2], h: f32) {
    let at = Vec3::new(0., y, z + 0.1);
    let mut mark = |x: [f32; 2], v: [f32; 2]| {
        s.patch(c, at, Vec2::Y, [x[0] * h, x[1] * h], [v[0] * h, v[1] * h])
    };
    match which {
        0 | 2 => {
            mark([-0.5, 0.5], [0.34, 0.5]);
            for x in [-0.48, -0.3, 0.22, 0.4] {
                mark([x, x + 0.09], [0., 0.35]);
            }
            mark([0.44, 0.58], [0.45, 0.72]);
            mark([0.2, 0.5], [0.94, 1.02]);
            mark([0.44, 0.52], [0.7, 0.96]);
            mark([0.14, 0.22], [0.74, 0.96]);
        }
        1 => {
            mark([-0.08, 0.08], [0.3, 0.84]);
            mark([-0.13, 0.13], [0.84, 1.06]);
            mark([-0.4, 0.4], [0.62, 0.7]);
            for k in [-1., 1.] {
                mark([0.36 * k - 0.05, 0.36 * k + 0.05], [0.66, 0.98]);
                mark([0.13 * k - 0.05, 0.13 * k + 0.05], [0., 0.34]);
            }
        }
        _ => {
            for k in [-1., 1.] {
                mark([0.26 * k - 0.05, 0.26 * k + 0.05], [0., 1.]);
            }
            for i in 0..5 {
                let v = 0.1 + 0.19 * i as f32;
                mark([-0.24, 0.24], [v, v + 0.08]);
            }
        }
    }
}

/// Timna. The cliff's got columns, but nobody put them there. It was the rain. At the bottom people were digging out a
/// green stone, and if you cook it, it turns into a spoon.
pub(super) fn timna(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 150.];
    let front = |x: f32| {
        // The rain did it: fat bits and then a gap.
        let w = (x.clamp(-88., 88.) / 176. + 0.5) * 5.;
        let t = (w - w.floor() - 0.5).abs() * 2.;
        -18. + 10. * (0.02 * x).sin() - 17. * ease(0.7, 0.96, t)
    };
    let high = move |p: Vec2| {
        let side = ease(186., 150., p.x.abs()) * ease(-146., -112., p.y) * ease(146., 120., p.y);
        let back = front(p.x) - p.y;
        let wall = 50. * ease(-1., 5., back)
            + 12. * ease(20., 60., back)
            + 3. * slow(p, 0.05) * ease(8., 20., back);
        LOW + side * (3.4 + 7. * ease(46., 0., p.y + 18. - 10. * (0.02 * p.x).sin()) + wall)
    };
    ground(s, half, [190, 130], high, |p, y, steep| {
        let sand = mix([232, 204, 156], [216, 166, 122], 0.5 + 0.9 * slow(p, 0.035));
        let red = mix(
            [212, 126, 92],
            [162, 78, 64],
            ease(LOW + 8., LOW + 58., y) * (0.8 + 0.3 * slow(Vec2::new(p.x, 0.), 0.09)),
        );
        let top = mix([182, 122, 92], [142, 96, 82], 0.5 + 0.9 * slow(p, 0.05));
        mix(
            mix(sand, top, ease(LOW + 30., LOW + 52., y)),
            red,
            ease(0.5, 1.3, steep),
        )
    });
    // The lady with the cow's ears had a little room, right up against the cliff.
    let t = Vec2::new(46., 8.);
    let y = high(t) + 0.2;
    let c: Colour = [232, 212, 176];
    for (r, h) in [
        ([t.x, t.y - 4., 9., 0.9], 3.6),
        ([t.x - 4.5, t.y, 0.9, 9.], 2.6),
        ([t.x + 4.5, t.y, 0.9, 9.], 2.6),
    ] {
        if now {
            s.broken(c, r, y - 2., 2.6);
        } else {
            s.block(c, r, y - 2., y + h);
        }
    }
    if !now {
        for x in [-2.6, 2.6] {
            s.block(tone(c, 8), [t.x + x, t.y + 3.6, 0.9, 0.9], y - 1., y + 3.6);
        }
        for i in 0..4 {
            s.block(
                [[206, 62, 56], [232, 186, 72]][i % 2],
                [t.x - 3.4 + 2.3 * i as f32, t.y, 2.3, 9.],
                y + 3.5,
                y + 3.7,
            );
        }
    }
    // Holes. They go down and there's another hole.
    for i in 0..16 {
        let p = Vec2::new(-130. + 260. * odd(i + 8), 44. + 62. * odd(i + 28));
        let y = high(p);
        s.post(tone(c, -26), p, &[(2.2, y - 0.5), (1.5, y + 0.66)], 9);
        s.post([62, 46, 40], p, &[(1.1, y), (1.1, y + 0.7)], 9);
    }
    if now {
        crowd(s, 9, [10., 30., 60., 10.], high(Vec2::new(10., 30.)));
    } else {
        for i in 0..6 {
            // The cooking. It's very hot and it takes all day and you get one spoon.
            let p = Vec2::new(-80. + 22. * i as f32, 34. + 9. * odd(i));
            let y = high(p);
            s.post([166, 106, 76], p, &[(1.1, y - 0.3), (0.8, y + 1.2)], 9);
            s.post([246, 146, 62], p, &[(0.6, y + 1.), (0., y + 2.)], 6);
            s.boulder([56, 48, 48], p + Vec2::new(4., 2.), y - 0.3, 1.6);
            s.boulder([92, 156, 132], p + Vec2::new(-3.6, 1.), y - 0.3, 0.9);
        }
        crowd(s, 34, [-20., 44., 150., 26.], high(Vec2::new(-20., 44.)));
        for i in 0..6 {
            let p = Vec2::new(60. + 7. * i as f32, 50. + 3. * odd(i));
            beast(s, DONKEY, p, 0.1, high(p));
        }
    }
    for i in 0..5 {
        let p = Vec2::new(-100. + 44. * i as f32, -74. - 20. * odd(i));
        beast(s, IBEX, p, 6. * odd(i), high(p));
    }
    let p = Vec2::new(-60., -70.);
    bush(s, p, high(p), 9., 1);
}
