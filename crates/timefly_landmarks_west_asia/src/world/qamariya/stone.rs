//! Two villages by Jerusalem, and two very old places in Yemen that lost their people.
use super::*;

const JERUSALEM: Colour = [226, 208, 172];

/// Lifta. There's houses, and a spring, and figs. Nobody lives here. In 1948 everybody had to go, and they weren't let
/// back. The doors are open. I didn't go in. It felt like they'd only just gone to the shop.
pub(super) fn lifta(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 120.];
    let high = move |p: Vec2| {
        let side = ease(126., 100., p.x.abs()) * ease(116., 90., p.y.abs());
        let slope = 62. * ease(84., -96., p.y);
        let k = slope / 4.4;
        let pool = ease(36., 13., (p - Vec2::new(6., 52.)).length());
        let step = 4.4 * (k.floor() + ease(0.55, 1., k.fract()));
        LOW + side * (3. + step + pool * (4.6 - step))
    };
    ground(s, half, [130, 130], high, |p, _, steep| {
        if steep > 0.6 {
            return [186, 170, 138];
        }
        let grass = mix([126, 146, 82], [176, 162, 106], 0.5 + 0.9 * slow(p, 0.06));
        if now {
            grass
        } else {
            mix(grass, [196, 168, 126], 0.5)
        }
    });
    for i in 0..26 {
        let (col, row) = ((i % 7) as f32, (i / 7) as f32);
        let p = Vec2::new(
            -72. + 24. * col + 7. * odd(i),
            26. - 24. * row + 5. * odd(i + 30),
        );
        if (p - Vec2::new(6., 52.)).length() < 24. || !on(p, half) {
            continue;
        }
        let y = high(p);
        let h = 4.4 + 4. * (2. * odd(i + 4)).floor();
        let c = tone(JERUSALEM, (i as i32 * 7) % 19 - 11);
        s.placed(p, 0.12 * odd(i), |s| {
            let r = [0., 0., 10.6, 9.6];
            if now && i % 3 == 1 {
                rooms(s, c, r, y, 0.7 * h);
            } else {
                s.block(c, r, y - 5., y + h);
                if i % 2 == 0 {
                    s.dome_on(tone(c, -7), [0., 0.], y + h - 0.1, 4., 1.5);
                }
                for f in 0..(h / 4.) as usize {
                    for x in [-2.6, 2.6] {
                        s.light(
                            SHADE,
                            Vec3::new(x, y + 1. + 4. * f as f32, 4.84),
                            Vec2::Y,
                            [1.3, 2.3],
                            true,
                        );
                    }
                }
                s.light(SHADE, Vec3::new(0., y, 4.85), Vec2::Y, [1.4, 2.5], true);
            }
        });
    }
    // The spring. It didn't stop. Nobody told it.
    let p = Vec2::new(6., 52.);
    let y = high(p) + 0.7;
    for k in [-1., 1.] {
        s.block(
            tone(JERUSALEM, -9),
            [p.x + 6.4 * k, p.y, 1.2, 9.],
            y - 2.,
            y + 0.6,
        );
        s.block(
            tone(JERUSALEM, -9),
            [p.x, p.y + 4.4 * k, 14., 1.2],
            y - 2.,
            y + 0.6,
        );
    }
    s.block([92, 156, 156], [p.x, p.y, 11.8, 7.8], y - 2., y + 0.2);
    crowd(
        s,
        if now { 3 } else { 20 },
        [p.x + 12., p.y, 6., 12.],
        y - 0.6,
    );
    if !now {
        for i in 0..5 {
            let p = Vec2::new(-20. - 7. * i as f32, 50.);
            beast(s, DONKEY, p, 3., high(p));
        }
    }
    for i in 0..s.steps(110, 70, 18) {
        let p = Vec2::new(-98. + 196. * odd(i + 2), -84. + 170. * odd(i + 77));
        if !on(p, half)
            || (p - Vec2::new(6., 52.)).length() < 15.
            || (p.y < 34. && p.y > -58. && p.x.abs() < 84. && i % 4 > 0)
        {
            continue;
        }
        bush(
            s,
            p,
            high(p),
            3.4 + 2.4 * odd(i),
            if now && i % 5 == 0 { 2 } else { i },
        );
    }
    let p = Vec2::new(-30., -84.);
    bush(s, p, high(p), 17., 1);
}

/// Ein Kerem. Two cousins met at the tap, and they were both having a baby, and one of the babies jumped. People still come
/// and look at the tap.
pub(super) fn ein_kerem(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 130.];
    let high = move |p: Vec2| {
        let side = ease(106., 84., p.x.abs()) * ease(126., 102., p.y.abs());
        let slope = 26. * ease(60., -84., p.y);
        let k = slope / 3.;
        LOW + side * (3. + 3. * (k.floor() + ease(0.5, 1., k.fract())))
    };
    ground(s, half, [116, 136], high, |p, _, steep| {
        if steep > 0.6 {
            return [196, 180, 148];
        }
        mix([116, 146, 76], [172, 162, 102], 0.5 + 0.9 * slow(p, 0.06))
    });
    // John's church. He was the baby.
    let y = LOW + 21.;
    let p = Vec2::new(-6., -46.);
    let c = tone(JERUSALEM, 4);
    s.block(tone(c, -12), [p.x, p.y + 2., 64., 46.], y - 16., y);
    s.block(c, [p.x + 4., p.y, 34., 17.], y - 1., y + 9.);
    s.ridged([192, 108, 76], [p.x + 4., p.y, 35., 18.], y + 8.95, 4.);
    s.post(
        c,
        p + Vec2::new(12., 0.),
        &[(4., y + 9.), (4., y + 14.)],
        10,
    );
    s.dome_on([136, 142, 142], [p.x + 12., p.y], y + 13.9, 4., 3.6);
    for i in 0..5 {
        s.light(
            SHADE,
            Vec3::new(p.x - 8. + 6. * i as f32, y + 4., p.y + 8.54),
            Vec2::Y,
            [1.3, 3.],
            true,
        );
    }
    let t = p + Vec2::new(-16., 4.);
    s.block(tone(c, 5), [t.x, t.y, 6.4, 6.4], y - 1., y + 21.);
    s.block(tone(c, 12), [t.x, t.y, 7., 7.], y + 20.6, y + 21.4);
    s.taper(
        [136, 142, 142],
        [t.x, t.y, 6.6, 6.6],
        y + 21.3,
        y + 31.,
        [0.3, 0.3],
    );
    for a in 0..4 {
        s.placed(t, 0.5 * PI * a as f32, |s| {
            s.light(SHADE, Vec3::new(0., y + 15., 3.25), Vec2::Y, [2., 4.], true);
        });
    }
    for (x, z, l, w) in [
        (-24., -12., 24., 10.),
        (24., 12., 12., 24.),
        (4., 17., 30., 9.),
    ] {
        s.block(tone(c, -6), [p.x + x, p.y + z, l, w], y - 1., y + 6.);
    }
    // The tap. It's in a little cave, and there's a mosque on the top of it.
    let q = Vec2::new(22., 64.);
    let y = high(q);
    s.block(tone(JERUSALEM, -8), [q.x, q.y, 15., 10.], y - 4., y + 5.);
    for x in [-3.6, 3.6] {
        s.light(
            SHADE,
            Vec3::new(q.x + x, y, q.y + 5.04),
            Vec2::Y,
            [4.4, 4.2],
            true,
        );
    }
    s.block(
        tone(JERUSALEM, 6),
        [q.x + 2., q.y - 1., 8., 7.],
        y + 4.9,
        y + 8.4,
    );
    s.post(
        tone(JERUSALEM, 8),
        q + Vec2::new(-5., -2.),
        &[
            (1.4, y + 4.9),
            (1.2, y + 12.),
            (1.6, y + 12.1),
            (1., y + 14.),
        ],
        8,
    );
    s.block([92, 156, 166], [q.x, q.y + 7.4, 9., 2.], y - 1., y + 0.56);
    crowd(s, if now { 16 } else { 12 }, [q.x, q.y + 13., 20., 6.], y);
    for i in 0..30 {
        let p = Vec2::new(
            -76. + 26. * (i % 7) as f32 + 6. * odd(i),
            -88. + 32. * (i / 7) as f32 + 6. * odd(i + 20),
        );
        if ((p.x + 6.).abs() < 42. && (p.y + 44.).abs() < 34.)
            || (p - q).length() < 24.
            || (!now && i % 3 == 0)
            || !on(p, half)
        {
            continue;
        }
        let y = high(p);
        let c = tone(JERUSALEM, (i as i32 * 7) % 19 - 11);
        s.block(c, [p.x, p.y, 10., 9.], y - 5., y + 4.4 + 2. * odd(i));
        if now {
            s.taper(
                [192, 108, 76],
                [p.x, p.y, 10.8, 9.8],
                y + 4.3 + 2. * odd(i),
                y + 6.8 + 2. * odd(i),
                [2., 0.5],
            );
        }
        for x in [-2.6, 2.6] {
            s.light(
                SHADE,
                Vec3::new(p.x + x, y + 1., p.y + 4.54),
                Vec2::Y,
                [1.3, 2.2],
                true,
            );
        }
    }
    for i in 0..s.steps(100, 64, 16) {
        let p = Vec2::new(-88. + 176. * odd(i + 2), -104. + 208. * odd(i + 77));
        if !on(p, half)
            || ((p.x + 6.).abs() < 40. && (p.y + 44.).abs() < 32.)
            || (p - q).length() < 22.
        {
            continue;
        }
        if i % 4 == 0 {
            s.post(
                [58, 92, 62],
                p,
                &[
                    (0.2, high(p) - 0.2),
                    (1.3, high(p) + 2.),
                    (0., high(p) + 9. + 3. * odd(i)),
                ],
                6,
            );
        } else {
            bush(s, p, high(p), 3.6 + 2. * odd(i), i);
        }
    }
    let p = Vec2::new(44., -84.);
    bush(s, p, high(p), 31., 1);
}

/// Ma'in. It was a whole kingdom for people who sold smells. Everybody in the world wanted some. Then the smell went out of
/// fashion, and there's only the front door.
pub(super) fn qarnawu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [305., 305.];
    let high = |p: Vec2| {
        let side = ease(221., 196., p.x.abs()) * ease(221., 196., p.y.abs());
        LOW + side * (3. + 7. * ease(196., 168., p.x.abs().max(p.y.abs())))
    };
    ground(s, half, [126, 126], high, |p, _, _| {
        let sand = mix([232, 220, 192], [216, 196, 160], 0.5 + 0.9 * slow(p, 0.03));
        mix(
            [176, 146, 112],
            sand,
            ease(170., 190., p.x.abs().max(p.y.abs())),
        )
    });
    let y = LOW + 10.;
    let c: Colour = [216, 190, 148];
    for side in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            for i in 0..14 {
                let x = -164. + 25.3 * i as f32;
                if (side % 2 == 1) && (x.abs() < 14.) {
                    continue;
                }
                let bit = odd(i + 20 * side);
                // It goes in and out. It's so you can see who's standing at the bottom.
                let z = 168. + if i % 2 == 0 { 2.6 } else { 0. };
                let h = if now { 2. + 8. * bit * bit } else { 14. };
                s.block(
                    tone(c, (14. * bit) as i32 - 7),
                    [x, z, 25.5, 4.4],
                    LOW + 2.,
                    y + h,
                );
                if !now {
                    s.merlons(
                        c,
                        [Vec2::new(x - 12., z + 1.6), Vec2::new(x + 12., z + 1.6)],
                        y + 14.,
                        2.4,
                        [1.4, 1.2, 0.7],
                    );
                }
            }
            if side % 2 == 1 {
                let h = if now { 9. } else { 17. };
                for k in [-1., 1.] {
                    s.block(
                        tone(c, 8),
                        [9. * k, 168., 11., 15.],
                        LOW + 2.,
                        y + h + if now { -2. * k } else { 0. },
                    );
                    for v in 0..4 {
                        s.patch(
                            tone(c, -20),
                            Vec3::new(9. * k, y + 1. + 1.6 * v as f32, 175.54),
                            Vec2::Y,
                            [-5., 5.],
                            [0., 0.2],
                        );
                    }
                }
                s.block(tone(c, 12), [0., 166., 8., 3.], y + 5.8, y + 7.4);
            }
        });
    }
    // The temple. It's just posts, but each one's one stone. Somebody had to say, "Left a bit."
    let t = Vec2::new(30., -20.);
    for i in 0..4 {
        for k in 0..3 {
            let p = t + Vec2::new(-9. + 6. * i as f32, -7. + 7. * k as f32);
            s.taper(
                tone(c, 14),
                [p.x, p.y, 1.1, 0.9],
                y - 1.,
                y + 6.6,
                [1., 0.8],
            );
        }
    }
    for k in 0..3 {
        if !now || k != 1 {
            s.block(
                tone(c, 10),
                [t.x, t.y - 7. + 7. * k as f32, 20., 1.3],
                y + 6.5,
                y + 7.5,
            );
        }
    }
    for i in 0..40 {
        let p = Vec2::new(
            -132. + 33. * (i % 9) as f32,
            -128. + 56. * (i / 9) as f32 + 9. * odd(i),
        );
        if (p - t).length() < 30. || p.y.abs() < 9. {
            continue;
        }
        let c = tone([196, 156, 114], (i as i32 * 7) % 19 - 9);
        if now {
            if i % 2 == 0 {
                rooms(s, c, [p.x, p.y, 18., 15.], y, 1.3);
            }
        } else {
            s.block(c, [p.x, p.y, 20., 17.], y - 1., y + 5. + 7. * odd(i));
        }
    }
    if now {
        bits(s, c, 110, [0., 0., 300., 300.], y);
        crowd(s, 4, [-150., 2., 14., 6.], y);
        for i in 0..14 {
            beast(
                s,
                GOAT,
                Vec2::new(-60. + 70. * odd(i), 30. + 40. * odd(i + 30)),
                6. * odd(i),
                y,
            );
        }
    } else {
        crowd(s, 50, [-40., 0., 240., 12.], y);
        for i in 0..16 {
            camel(
                s,
                Vec2::new(-150. + 13. * i as f32, 4. - 8. * odd(i)),
                PI,
                y,
            );
        }
    }
    bush(s, Vec2::new(120., 120.), y, 22., 1);
}

/// Zafar. There was a king, and he had the highest house, so he could see everybody's dams. There's eighty. He didn't like
/// water getting away.
pub(super) fn zafar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 180.];
    let high = move |p: Vec2| {
        let side = ease(196., 156., p.x.abs()) * ease(176., 140., p.y.abs());
        let hill = (p - Vec2::new(-46., -24.)) / Vec2::new(1.2, 1.);
        let k = 52. * ease(112., 26., hill.length() + 8. * slow(p, 0.04)) / 6.5;
        let gully = 12. * ease(54., 24., (p.x - 104.).abs()) * ease(-170., -40., p.y);
        LOW + side * (16. + 6.5 * (k.floor() + ease(0.45, 1., k.fract())) - gully)
    };
    ground(s, half, [160, 146], high, |p, _, steep| {
        mix(
            mix([136, 152, 86], [192, 166, 126], 0.5 + 0.9 * slow(p, 0.045)),
            [166, 136, 116],
            ease(0.4, 1.1, steep),
        )
    });
    let c: Colour = [186, 166, 146];
    // The palace, on the very top.
    let t = Vec2::new(-46., -24.);
    let y = LOW + 68.;
    if now {
        rooms(s, c, [t.x, t.y, 34., 26.], y, 1.8);
        rooms(s, c, [t.x + 4., t.y - 2., 14., 12.], y, 2.4);
        bits(s, c, 26, [t.x, t.y, 36., 34.], y);
    } else {
        s.block(tone(c, -8), [t.x, t.y, 36., 28.], y - 6., y + 4.);
        for (f, k) in [(0., 1.), (1., 0.86), (2., 0.72)] {
            let (l, w, lo) = (30. * k, 22. * k, y + 4. + 7. * f);
            s.block(
                tone(c, 6 + 5 * f as i32),
                [t.x, t.y, l, w],
                lo - 0.1,
                lo + 7.,
            );
            for a in 0..4 {
                let (half, deep) = if a % 2 == 0 {
                    (0.5 * l, 0.5 * w)
                } else {
                    (0.5 * w, 0.5 * l)
                };
                s.placed(t, 0.5 * PI * a as f32, |s| {
                    for i in 0..5 {
                        let x = 0.36 * half * (i as f32 - 2.);
                        s.patch(
                            [226, 206, 176],
                            Vec3::new(x, lo + 1.6, deep + 0.05),
                            Vec2::Y,
                            [-0.9, 0.9],
                            [0., 4.],
                        );
                        s.patch(
                            [82, 62, 54],
                            Vec3::new(x, lo + 2., deep + 0.11),
                            Vec2::Y,
                            [-0.5, 0.5],
                            [0., 3.],
                        );
                    }
                });
            }
        }
        s.block(tone(c, 22), [t.x, t.y, 5., 4.], y + 24.9, y + 27.8);
        // A bronze bull on each corner. They went moo when it was windy.
        for (x, z) in [(-9., -6.), (9., -6.), (-9., 6.), (9., 6.)] {
            beast(
                s,
                Beast {
                    coat: [196, 146, 72],
                    size: [2.4, 1.6, 1.],
                    horns: 0.6,
                },
                t + Vec2::new(x, z),
                if x > 0. { 0. } else { PI },
                y + 25.,
            );
        }
    }
    // A dam, across the little valley.
    let y = LOW + 15.4;
    for i in 0..3 {
        let w = 84. - 4. * i as f32;
        if now {
            s.broken(
                tone(c, -12),
                [104., 44. + 3.2 * i as f32, w, 3.],
                y - 12.,
                9. + 1.4 * i as f32,
            );
        } else {
            s.block(
                tone(c, -12 + 4 * i),
                [104., 44. + 3.2 * i as f32, w, 3.2],
                y - 14.,
                y + 1. - 2. * i as f32,
            );
        }
    }
    if !now {
        s.polygon(
            [92, 146, 146],
            &[
                (66., 43.),
                (62., 0.),
                (72., -44.),
                (92., -84.),
                (116., -84.),
                (136., -44.),
                (146., 0.),
                (142., 43.),
            ]
            .map(Vec2::from),
            y - 14.,
            y - 1.4,
        );
    }
    for i in 0..44 {
        let a = 2.4 * i as f32;
        let p = t + Vec2::from_angle(a) * (40. + 62. * odd(i + 5)) * Vec2::new(1.1, 1.);
        if p.x > 56. || p.y < -130. || (now && i % 2 == 1) {
            continue;
        }
        let g = high(p);
        if now {
            tall(
                s,
                tone([172, 146, 124], (i as i32 * 7) % 19 - 9),
                p,
                0.3 * odd(i),
                [8.4, 7.6],
                [g, 1. + (2. * odd(i + 2)).floor()],
            );
        } else {
            s.block(
                tone(c, (i as i32 * 7) % 19 - 14),
                [p.x, p.y, 10., 9.],
                g - 6.,
                g + 4. + 3. * odd(i),
            );
        }
    }
    let p = Vec2::new(-10., 104.);
    crowd(s, if now { 7 } else { 24 }, [p.x, p.y, 60., 12.], high(p));
    for i in 0..8 {
        let p = Vec2::new(30. + 7. * i as f32, 92. + 9. * odd(i));
        cow(s, p, 6. * odd(i), high(p), i);
    }
    for i in 0..s.steps(50, 32, 9) {
        let p = Vec2::new(-120. + 240. * odd(i), 84. + 40. * odd(i + 40));
        if !on(p, half) {
            continue;
        }
        bush(s, p, high(p), 3. + 2. * odd(i), i);
    }
    if now {
        bush(s, t + Vec2::new(-20., -14.), LOW + 66., 14., 1);
    }
}
