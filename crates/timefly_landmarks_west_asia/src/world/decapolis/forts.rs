//! Square things in the desert with towers on. Some of them are for fighting in and some of them are for having a bath.
use super::*;

/// Four walls with round towers, and the door on `+z`. `n` towers between corners.
fn square(s: &mut Site, c: Colour, [l, h]: [f32; 2], r: f32, n: usize, lo: f32, worn: f32) {
    let a = 0.5 * l;
    for (k, along) in [(-1., true), (1., true), (-1., false), (1., false)] {
        let m = 2 * (n + 1);
        let w = l / m as f32;
        for i in 0..m {
            let u = -a + w * (i as f32 + 0.5);
            let bit = odd(i * 3 + if along { 5 } else { 41 } + if k > 0. { 17 } else { 0 });
            let door = along && k > 0. && u.abs() < w;
            let top = lo + h * (1. - worn * bit);
            let rect = if along {
                [u, k * a, w + 0.02, 1.8]
            } else {
                [k * a, u, 1.8, w + 0.02]
            };
            if !door {
                s.block(tone(c, (11. * bit) as i32 - 5), rect, lo - 1., top);
            }
        }
        for i in 0..=n {
            let u = -a + l * i as f32 / (n + 1) as f32;
            let bit = odd(i * 7 + if along { 3 } else { 71 } + if k > 0. { 29 } else { 0 });
            let p = if along {
                Vec2::new(u * k, k * a)
            } else {
                Vec2::new(k * a, -u * k)
            };
            let big = if i == 0 { 1.5 } else { 1. };
            let top = lo + h * (1. - 0.9 * worn * bit);
            if !(along && k > 0. && p.x.abs() < 1.) && !(i == 0 && !along) {
                s.post(
                    tone(c, 5),
                    p,
                    &[(1.06 * big * r, lo - 1.), (big * r, top)],
                    12,
                );
            }
        }
    }
}

/// Mushatta. It was going to be the best palace there ever was. Then everybody stopped, in the middle, and went home.
pub(super) fn mushatta(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [130., 130.], 3., steppe);
    let y = LOW + 3.;
    let c = HONEY;
    square(
        s,
        c,
        [144., if now { 5. } else { 7. }],
        2.7,
        5,
        y,
        if now { 0.8 } else { 0.3 },
    );
    // The front. It's got triangles all along it and every triangle's full of leaves, and in the leaves there's lions.
    for k in [-1., 1.] {
        let x = 23. * k;
        if now {
            s.block(tone(c, -5), [x, 73.4, 20., 1.8], y - 1., y + 1.);
        } else {
            s.block(tone(c, 9), [x, 73.4, 38., 2.], y - 1., y + 5.4);
            for i in 0..8 {
                let u = x - 16.6 + 4.75 * i as f32;
                let line = [(-2.2, 0.), (0., 3.9), (2.2, 0.)].map(Vec2::from);
                s.relief(
                    tone(c, -28),
                    Vec3::new(u, y + 0.6, 74.44),
                    Vec2::Y,
                    &line,
                    0.1,
                );
                if s.near() {
                    let round: Vec<_> = (0..7)
                        .map(|i| 0.62 * Vec2::from_angle(TAU * i as f32 / 7.))
                        .collect();
                    s.relief(
                        tone(c, 22),
                        Vec3::new(u, y + 1.9, 74.56),
                        Vec2::Y,
                        &round,
                        0.1,
                    );
                }
            }
        }
    }
    for k in [-1., 1.] {
        s.post(
            tone(c, 7),
            Vec2::new(5.4 * k, 73.),
            &[(3.2, y - 1.), (3., y + if now { 3. } else { 7.4 })],
            8,
        );
    }
    // Where the king was going to sit. It's bricks, and they've gone pink.
    let brick: Colour = [202, 132, 96];
    for (x, z, l, w) in [
        (-9., -34., 1.6, 22.),
        (9., -34., 1.6, 22.),
        (-22., -44., 1.6, 40.),
        (22., -44., 1.6, 40.),
        (-36., -44., 1.6, 40.),
        (36., -44., 1.6, 40.),
        (0., -64., 74., 1.6),
    ] {
        if now {
            s.broken(brick, [x, z, l, w], y - 1., 5.4);
        } else {
            s.block(brick, [x, z, l, w], y - 1., y + 7.2);
        }
    }
    for (p, turn) in [
        (Vec2::new(0., -56.), 0.),
        (Vec2::new(8., -48.), 1.5 * PI),
        (Vec2::new(-8., -48.), 0.5 * PI),
    ] {
        s.placed(p, turn, |s| {
            for i in 0..7 {
                let a = PI + PI * (i as f32 + 0.5) / 7.;
                let h = if now {
                    4. + 3. * odd(i + p.x.abs() as usize)
                } else {
                    8.
                };
                s.placed(Vec2::from_angle(a) * 4.6, a - 0.5 * PI, |s| {
                    s.block(
                        tone(brick, (i as i32 % 3) * 5 - 5),
                        [0., 0., 2.4, 1.3],
                        y - 1.,
                        y + h,
                    );
                });
            }
        });
    }
    for x in [-29., 29.] {
        for z in [-54., -36.] {
            if now && x * z > 0. {
                continue;
            }
            // Roofs that are half a tube. You can hear yourself twice.
            s.taper(
                tone(brick, 5),
                [x, z, 13.6, 16.],
                y + 7.1,
                y + 9.5,
                [10.6, 16.],
            );
            s.taper(
                tone(brick, 11),
                [x, z, 10.6, 16.],
                y + 9.5,
                y + 10.8,
                [5., 16.],
            );
        }
    }
    for x in [-5.6, -1.9, 1.9, 5.6] {
        columns::column(s, tone(c, 14), Vec2::new(x, -22.), [y, 6.4], 0.44);
    }
    for x in [-3.75, 0., 3.75] {
        s.block(tone(c, 9), [x, -22., 3.8, 1.3], y + 7.9, y + 8.9);
        for k in [-1., 1.] {
            s.block(
                tone(c, 9),
                [x + 1.5 * k, -22., 0.9, 1.3],
                y + 6.35,
                y + 7.95,
            );
        }
    }
    if now {
        crowd(s, 7, [0., 10., 30., 30.], y);
        bits(s, c, 50, [0., 20., 110., 60.], y);
    } else {
        crowd(s, 40, [0., 40., 100., 50.], y);
        for i in 0..9 {
            let p = Vec2::new(-50. + 12. * i as f32, 94. + 5. * odd(i));
            camel(s, p, 3. * odd(i), y);
        }
        for x in [-52., 48.] {
            for i in 0..12 {
                let u = Vec2::new(x + 4. * (i % 4) as f32, 20. + 4. * (i / 4) as f32);
                s.block(
                    tone(c, 9),
                    [u.x, u.y, 2.6, 2.2],
                    y - 0.2,
                    y + 1.1 + 0.6 * odd(i),
                );
            }
        }
    }
    bush(s, Vec2::new(-92., -40.), y, 14., 1);
}

/// Al Qastal. It's a palace with a mosque next door, and the minaret's round, and it's one of the first ones ever. They
/// hadn't decided what shape they were yet.
pub(super) fn qastal(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [110., 100.], 3., steppe);
    let y = LOW + 3.;
    let c = tone(HONEY, 6);
    let at = Vec2::new(-16., 0.);
    s.placed(at, 0., |s| {
        square(
            s,
            c,
            [68., if now { 3.4 } else { 11. }],
            2.6,
            3,
            y,
            if now { 0.75 } else { 0. },
        );
        for k in [-1., 1.] {
            s.block(
                tone(c, 7),
                [4.4 * k, 35., 4.6, 4.],
                y - 1.,
                y + if now { 3.6 } else { 12. },
            );
        }
        for (i, (x, z)) in [
            (-22., 0.),
            (22., 0.),
            (0., -23.),
            (-22., -23.),
            (22., -23.),
            (-22., 22.),
            (22., 22.),
        ]
        .into_iter()
        .enumerate()
        {
            let (l, w) = (20., 20.);
            if now {
                rooms(s, tone(c, -6), [x, z, l, w], y, 1.3);
            } else {
                s.block(tone(c, -5 + i as i32), [x, z, l, w], y - 1., y + 9.4);
                s.block([206, 190, 160], [x, z, l - 1.6, w - 1.6], y + 9.35, y + 9.5);
            }
        }
        if !now {
            s.block(tone(c, 7), [0., 35., 13.4, 3.8], y + 6., y + 12.1);
            for i in 0..9 {
                let u = -12. + 3. * i as f32;
                columns::column(s, tone(c, 14), Vec2::new(u, 9.), [y, 6.], 0.36);
            }
            s.block(c, [0., 9., 26., 1.1], y + 5.95, y + 6.9);
        }
    });
    // The mosque.
    let p = Vec2::new(46., 4.);
    s.placed(p, 0.14, |s| {
        let h = if now { 3.6 } else { 6.4 };
        for (x, z, l, w) in [
            (-9., 0., 1.2, 22.),
            (9., 0., 1.2, 22.),
            (0., -11., 19., 1.2),
            (0., 11., 19., 1.2),
        ] {
            s.block(c, [x, z, l, w], y - 1., y + h);
        }
        if !now {
            s.block(tone(c, 9), [0., -4., 19., 13.], y + h - 0.1, y + h + 0.5);
        }
        s.light(SHADE, Vec3::new(0., y, 11.64), Vec2::Y, [2.2, 2.9], false);
        let t = Vec2::new(-10., 13.);
        s.post(tone(c, 9), t, &[(2.9, y - 1.), (2.6, y + 6.)], 14);
        if !now {
            s.post(
                tone(c, 9),
                t,
                &[(2.4, y + 5.9), (2.3, y + 11.), (0., y + 12.6)],
                14,
            );
        }
    });
    crowd(s, if now { 4 } else { 24 }, [-10., 54., 50., 18.], y);
    for i in 0..s.steps(18, 14, 5) {
        // Graves. The stones have got names on, and one says, please don't sit here.
        let p = Vec2::new(-62. - 5. * (i % 3) as f32, -20. - 5. * (i / 3) as f32);
        s.block(tone(c, -12), [p.x, p.y, 1., 2.1], y - 0.3, y + 0.62);
        s.block(tone(c, 12), [p.x, p.y - 1., 0.8, 0.2], y - 0.3, y + 1.3);
    }
    if !now {
        for i in 0..7 {
            let p = Vec2::new(-30. + 9. * i as f32, 70.);
            camel(s, p, 0.3 * odd(i), y);
        }
    }
    bits(s, c, if now { 50 } else { 0 }, [-16., 44., 80., 14.], y);
    for i in 0..s.steps(20, 14, 5) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(78., 68.);
        if p.y < 40. {
            thorn(s, p, y, 3.4 + 1.6 * odd(i));
        }
    }
    bush(s, Vec2::new(-70., -40.), y, 14.4, 1);
}

/// Qasr Bshir. It's a Roman fort and it's hardly broken. I think everybody forgot where they'd put it.
pub(super) fn bshir(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [90., 84.], 3., |p| mix(steppe(p), [222, 208, 182], 0.5));
    let y = LOW + 3.;
    let c: Colour = [206, 190, 162];
    let worn = if now { 0.45 } else { 0. };
    for (k, along) in [(-1., true), (1., true), (-1., false), (1., false)] {
        let n = 12;
        for i in 0..n {
            let u = -28. + 56. * (i as f32 + 0.5) / n as f32;
            if along && k > 0. && u.abs() < 3. {
                continue;
            }
            let bit = odd(i * 3 + if along { 5 } else { 41 } + if k > 0. { 17 } else { 0 });
            let rect = if along {
                [u, 27.4 * k, 4.7, 1.5]
            } else {
                [27.4 * k, u, 1.5, 4.7]
            };
            s.block(
                tone(c, (13. * bit) as i32 - 6),
                rect,
                y - 1.,
                y + 6.5 * (1. - worn * bit),
            );
        }
        if !now {
            let (p, q) = if along {
                (Vec2::new(-22., 28. * k), Vec2::new(22., 28. * k))
            } else {
                (Vec2::new(28. * k, -22.), Vec2::new(28. * k, 22.))
            };
            s.merlons(c, [p, q], y + 6.5, 2., [1., 0.9, 0.5]);
        }
        // Rooms, all round, with a place for a horse in nearly every one.
        for i in 0..6 {
            let u = -17.5 + 7. * i as f32;
            if along && k > 0. && u.abs() < 4. {
                continue;
            }
            let h = if now { 1.4 + 2.2 * odd(i + 90) } else { 4.2 };
            let rect = if along {
                [u, 23.6 * k, 7.04, 6.6]
            } else {
                [23.6 * k, u, 6.6, 7.04]
            };
            if now {
                rooms(s, tone(c, -7), rect, y, h);
            } else {
                s.block(tone(c, -7), rect, y - 0.5, y + h);
                let (at, out) = if along {
                    (Vec3::new(u, y, 20.26 * k), Vec2::new(0., -k))
                } else {
                    (Vec3::new(20.26 * k, y, u), Vec2::new(-k, 0.))
                };
                s.light(SHADE, at, out, [1.6, 2.6], false);
            }
        }
    }
    for (i, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
        .into_iter()
        .enumerate()
    {
        let h = if !now { 10.8 } else { [7.4, 9., 10.1, 8.][i] };
        s.taper(
            tone(c, 5),
            [26. * x, 26. * z, 11.6, 11.6],
            y - 1.,
            y + h,
            [11., 11.],
        );
        for f in 0..3 {
            let at = Vec3::new(
                26. * x,
                y + 1.6 + 3.2 * f as f32,
                26. * z + 5.84 - 0.09 * f as f32,
            );
            s.patch(SHADE, at, Vec2::Y, [-0.3, 0.3], [0., 1.]);
        }
        if !now {
            let (p, q) = (
                Vec2::new(26. * x - 5.2, 26. * z + 5.2),
                Vec2::new(26. * x + 5.2, 26. * z + 5.2),
            );
            s.merlons(tone(c, 5), [p, q], y + h, 2., [1., 0.9, 0.5]);
        }
    }
    for k in [-1., 1.] {
        s.block(
            tone(c, 9),
            [4.9 * k, 28.6, 6., 5.],
            y - 1.,
            y + if now { 6. } else { 9.4 },
        );
    }
    s.block(tone(c, 14), [0., 28.6, 5., 3.4], y + 3.6, y + 6.);
    let n = if now { 4 } else { 20 };
    crowd(s, n, [0., 42., 26., 12.], y);
    if now {
        bits(s, c, 46, [0., 0., 34., 34.], y);
    } else {
        crowd(s, 12, [0., 0., 26., 26.], y);
        for i in 0..7 {
            let p = Vec2::new(-14. + 5. * i as f32, 52. + 2. * odd(i));
            beast(s, HORSE, p, 0.4 * odd(i), y);
        }
    }
    bush(s, Vec2::new(-52., -34.), y, 12.6, 1);
}

/// A horse.
const HORSE: Beast = Beast {
    coat: [132, 92, 66],
    size: [1.9, 1.3, 0.6],
    horns: 0.,
};

/// Shobak. There's a castle on a hill that's just the right size for it, like an egg in a cup.
pub(super) fn shobak(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 220.];
    let out = |p: Vec2| (p / Vec2::new(50., 84.)).length();
    let high = move |p: Vec2| {
        let side = ease(186., 156., p.x.abs()) * ease(216., 184., p.y.abs());
        let hill = 46. * ease(2.3, 1.02, out(p) + 0.05 * slow(p, 0.04));
        LOW + side * (3. + hill + 1.4 * slow(p, 0.05) * ease(1.1, 1.5, out(p)))
    };
    ground(s, half, [116, 130], high, |p, y, steep| {
        if out(p) < 1. {
            return [222, 200, 172];
        }
        let c = mix([206, 176, 142], [166, 156, 106], 0.5 + 0.8 * slow(p, 0.03));
        mix(
            c,
            [218, 190, 158],
            ease(0.2, 0.7, steep) * (0.5 + 0.5 * (0.14 * y).sin()),
        )
    });
    let y = LOW + 49.;
    let c: Colour = [222, 198, 162];
    let n = 18;
    let at = |i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(48., 81.);
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        let bit = if now { 0.8 * odd(i) } else { 0. };
        let h = 9. * (1. - bit);
        span(
            s,
            tone(c, (i as i32 * 5) % 11 - 5),
            2.4,
            [p, q],
            [y - 7., y + h],
        );
        if !now {
            s.merlons(c, [p, q], y + h, 2.4, [1.2, 1.1, 0.7]);
        }
        if i % 3 == 0 {
            // Towers. This one's got writing all round it. It says who did it. It was him again.
            let h = if now { 9. + 4. * odd(i + 3) } else { 14. };
            let a = TAU * i as f32 / n as f32;
            if i % 6 == 0 {
                s.post(tone(c, 7), p, &[(7., y - 9.), (6.3, y + h)], 12);
                s.post(
                    tone(c, -26),
                    p,
                    &[(6.5, y + 0.52 * h), (6.5, y + 0.52 * h + 1.1)],
                    12,
                );
            } else {
                s.placed(p, a - 0.5 * PI, |s| {
                    s.taper(tone(c, 7), [0., 0., 13., 12.], y - 9., y + h, [12., 11.]);
                    s.block(
                        tone(c, -26),
                        [0., 0., 12.9, 11.9],
                        y + 0.5 * h,
                        y + 0.5 * h + 1.,
                    );
                });
            }
        }
    }
    for (x, z, l, w, h) in [
        (-14., -40., 26., 18., 7.),
        (12., 30., 30., 22., 8.),
        (-18., 44., 18., 24., 6.),
        (16., -12., 20., 14., 7.),
    ] {
        if now {
            rooms(s, tone(c, -6), [x, z, l, w], y, 2.4);
        } else {
            s.block(tone(c, -6), [x, z, l, w], y - 1., y + h);
            s.block(
                [206, 186, 156],
                [x, z, l - 1.4, w - 1.4],
                y + h - 0.05,
                y + h + 0.12,
            );
        }
    }
    let p = Vec2::new(20., -36.);
    s.placed(p, 0.5 * PI, |s| {
        if now {
            for k in [-1., 1.] {
                s.broken(c, [5.4 * k, 0., 1.2, 20.], y - 1., 4.6);
            }
            s.block(c, [0., -10., 12., 1.2], y - 1., y + 7.);
        } else {
            columns::hall(s, tone(c, 9), [12., 20.], [y, 7.4], [186, 162, 132]);
        }
    });
    crowd(s, if now { 8 } else { 26 }, [-4., 6., 20., 26.], y);
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(146., 176.) * (0.84 + 0.16 * odd(i));
        bush(s, p, high(p), 4. + 2. * odd(i), i);
    }
    let p = Vec2::new(-10., 8.);
    s.post(OAK, p, &[(0.2, y - 0.5), (0.14, y + 19.)], 6);
    s.block(
        if now { [66, 112, 82] } else { [226, 186, 72] },
        [p.x + 1.6, p.y, 3., 0.12],
        y + 17.,
        y + 18.7,
    );
}
