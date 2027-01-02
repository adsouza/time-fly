//! Holy people, and where they've been put. They're very good at keeping still.
use super::*;

/// Iznik. This one's called the Green Mosque, but it's only the chimney that's green. It's made of plates.
pub(super) fn iznik(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 130.];
    flat(s, half, 3., |p| {
        let path = (p - Vec2::new(-95., -45.)).abs().max_element() - 24.;
        mix(
            [204, 192, 168],
            mix([116, 148, 84], [156, 160, 102], 0.5 + 0.9 * slow(p, 0.06)),
            ease(0., 2., path),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [222, 210, 186];
    s.placed(Vec2::new(18., 10.6), 0.48_f32.atan(), |s| {
        s.block([206, 194, 170], [0., 0., 195., 8.], y - 1., y + 0.12)
    });
    let o = Vec2::new(-95., -45.);
    s.placed(o, -0.12, |s| {
        s.block(tone(c, 8), [0., 0., 19., 29.], y - 1., y + 0.62);
        let b = y + 0.62;
        s.block(c, [0., 3.6, 14.6, 18.], b - 1., b + 9.);
        s.block(tone(c, 10), [0., 3.6, 15.2, 18.6], b + 8.9, b + 9.5);
        s.post(
            tone(c, 4),
            Vec2::new(0., 5.2),
            &[(6.7, b + 9.4), (6.7, b + 10.8)],
            12,
        );
        s.dome_on(LEAD, [0., 5.2], b + 10.7, 6.4, 4.4);
        s.block(tone(c, 5), [0., -9.4, 15.2, 7.6], b + 5.6, b + 6.8);
        s.dome_on(tone(LEAD, 6), [0., -9.4], b + 6.7, 2.6, 2.);
        for i in 0..4 {
            s.post(
                MARBLE,
                Vec2::new(-6.6 + 4.4 * i as f32, -12.4),
                &[(0.46, b - 0.3), (0.4, b + 5.7)],
                s.steps(10, 7, 5),
            );
        }
        s.light(
            [112, 76, 52],
            Vec3::new(0., b, -5.46),
            -Vec2::Y,
            [1.8, 3.4],
            true,
        );
        for k in [-1., 1.] {
            arches(
                s,
                SHADE,
                [Vec2::new(7.3 * k, -3.), Vec2::new(7.3 * k, 11.)],
                Vec2::X * k,
                3,
                b + 1.6,
                [1.1, 2.4],
            );
        }
        // Zigzags, in green and blue. Every bit got baked.
        let p = Vec2::new(-8.6, -3.4);
        let n = s.steps(14, 10, 7);
        s.block(tone(c, -4), [p.x, p.y, 3., 3.], b - 1., b + 7.);
        let inks: [Colour; 4] = [
            [62, 152, 142],
            [52, 112, 142],
            [92, 176, 152],
            [146, 92, 72],
        ];
        for i in 0..12 {
            let v = b + 6.9 + 0.95 * i as f32;
            s.post(inks[i % 4], p, &[(1.22, v), (1.22, v + 1.)], n);
        }
        s.post(
            tone(inks[0], 12),
            p,
            &[(1.22, b + 18.2), (1.8, b + 19.), (1.8, b + 19.9)],
            n,
        );
        s.post(inks[1], p, &[(0.94, b + 19.8), (0.94, b + 22.)], n);
        s.post(LEAD, p, &[(1.2, b + 21.9), (0., b + 25.4)], n);
    });
    // The gate to the road that goes to Lefke. There's three, one in front of another, in case you got through the first one by accident.
    let g = Vec2::new(90., 45.);
    let w: Colour = [196, 166, 136];
    let old = tone(w, 12);
    for k in [-1., 1.] {
        s.block(old, [g.x, g.y + 5.4 * k, 5.4, 4.6], y - 1., y + 8.);
        s.post(
            tone(w, -4),
            Vec2::new(g.x + 6., g.y + 12. * k),
            &[(5.4, y - 1.), (5.2, y + 12.)],
            s.steps(14, 10, 7),
        );
        s.block(
            tone(w, -7),
            [g.x + 15., g.y + 5. * k, 2.6, 4.4],
            y - 1.,
            y + 5.,
        );
        s.block(
            tone(w, -2),
            [g.x - 9., g.y + 5. * k, 2.6, 4.4],
            y - 1.,
            y + 6.,
        );
    }
    s.block(tone(old, 6), [g.x, g.y, 5.6, 15.6], y + 6., y + 10.2);
    s.block(tone(w, -7), [g.x + 15., g.y, 2.6, 14.], y + 4.6, y + 7.);
    s.block(tone(w, -2), [g.x - 9., g.y, 2.6, 14.], y + 5., y + 8.);
    for k in [-1., 1.] {
        let line = [
            Vec2::new(g.x + 1., g.y + 17. * k),
            Vec2::new(g.x + 1. - 7. * k, g.y + 40. * k),
            Vec2::new(g.x - 26. * k, g.y + 74. * k),
            Vec2::new(g.x - 52. * k, g.y + 104. * k),
        ];
        let line: Vec<Vec2> = line.into_iter().filter(|p| on(1.06 * *p, half)).collect();
        walls(
            s,
            w,
            &line,
            [y - 1., y + if now { 6.4 } else { 8.4 }],
            21.,
            &[0., 3.],
        );
        for p in line {
            s.broken(tone(w, -9), [p.x + 15., p.y, 3., 12.], y - 0.5, 2.6);
        }
    }
    for i in 0..110 {
        let p = Vec2::new(
            -150. + 17. * (i % 18) as f32 + 3. * odd(i),
            -112. + 32. * (i / 18) as f32 + 5. * odd(i + 8),
        );
        let way = (p.y - 0.48 * p.x - 2.).abs() < 15.;
        if on(1.12 * p, half)
            && !way
            && (p - o).abs().max_element() > 32.
            && p.x < 62. - 0.25 * (p.y - 45.)
        {
            cottage(s, p, y, i);
        }
    }
    for i in 0..40 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.7 + 0.18 * odd(i));
        if p.x > 112. || (p - o).length() < 40. {
            bush(s, p, y - 0.1, 4. + 2. * odd(i), i);
        }
    }
    for i in 0..5 {
        bush(
            s,
            o + Vec2::new(20., -20. + 10. * i as f32),
            y - 0.1,
            7. + 2. * odd(i),
            i,
        );
    }
    bush(s, o + Vec2::new(-22., 20.), y - 0.1, 30., 1);
    crowd(
        s,
        if now { 18 } else { 14 },
        [o.x + 2., o.y - 21., 26., 8.],
        y,
    );
    for i in 0..if now { 0 } else { 5 } {
        beast(
            s,
            HORSE,
            Vec2::new(60. - 13. * i as f32, 31. - 6.2 * i as f32),
            0.45,
            y,
        );
    }
}

/// Mor Yakup, in Nusaybin. It was a school before nearly anywhere. They're still digging round the bottom, so it's in a hole, looking up.
pub(super) fn yakup(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [125., 110.];
    let o = Vec2::new(46., 0.);
    let high = |p: Vec2| {
        let pit = (p - o - Vec2::new(0., -6.)).abs() - Vec2::new(24., 24.);
        LOW + if now {
            5.4 - 3.4 * ease(3., 0., pit.max_element())
        } else {
            2.
        }
    };
    ground(s, half, [122, 108], high, |p, _, _| {
        mix([212, 190, 148], [176, 166, 118], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 2.;
    let c: Colour = [214, 188, 142];
    s.block(tone(c, 9), [o.x, o.y, 31., 27.], y - 1., y + 0.62);
    let b = y + 0.62;
    // Two long rooms, side by side. He's under the floor of this one.
    s.block(c, [o.x, o.y + 6., 25., 9.6], b - 1., b + 8.4);
    s.block(tone(c, -7), [o.x, o.y - 4., 25., 10.6], b - 1., b + 6.8);
    for r in [
        [o.x, o.y + 6., 25.8, 10.4, 8.3],
        [o.x, o.y - 4., 25.8, 11.2, 6.7],
    ] {
        s.block(
            tone(c, 9),
            [r[0], r[1], r[2], r[3]],
            b + r[4],
            b + r[4] + 0.5,
        );
    }
    if now {
        s.dome_on(tone(c, 6), [o.x + 6., o.y + 6.], b + 8.7, 4., 2.7);
        s.block(
            tone(c, 4),
            [o.x - 10., o.y + 6., 2.4, 2.4],
            b + 8.7,
            b + 12.4,
        );
        s.taper(
            tone(c, 9),
            [o.x - 10., o.y + 6., 2.8, 2.8],
            b + 12.3,
            b + 14.,
            [0.2, 0.2],
        );
    } else {
        s.ridged(tone(TILE, -5), [o.x, o.y + 6., 26., 10.8], b + 8.7, 2.9);
        s.ridged(tone(TILE, -11), [o.x, o.y - 4., 26., 11.4], b + 7.1, 2.3);
        s.block(
            [222, 186, 92],
            [o.x + 12., o.y + 6., 0.2, 0.2],
            b + 11.4,
            b + 13.6,
        );
        s.block(
            [222, 186, 92],
            [o.x + 12., o.y + 6., 0.2, 1.2],
            b + 12.6,
            b + 12.9,
        );
    }
    for i in 0..3 {
        let x = o.x - 7.6 + 7.6 * i as f32;
        s.light(
            tone(c, 15),
            Vec3::new(x, b, o.y + 10.84),
            Vec2::Y,
            [2.9, 4.8],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(x, b, o.y + 10.9),
            Vec2::Y,
            [1.8, 3.5],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(x + 2., b + 2.6, o.y - 9.36),
            -Vec2::Y,
            [1., 2.],
            true,
        );
    }
    for z in [o.y + 6., o.y - 4.] {
        s.light(
            SHADE,
            Vec3::new(o.x - 12.56, b, z),
            -Vec2::X,
            [2., 3.8],
            true,
        );
    }
    let g = high(Vec2::new(-60., 30.));
    if now {
        bits(s, c, 70, [o.x, o.y - 18., 42., 10.], y);
        for i in 0..8 {
            s.broken(
                tone(c, 2 * i - 6),
                [
                    o.x - 18. + 5. * i as f32,
                    o.y + 15. - 1.2 * (i % 2) as f32,
                    4.,
                    1.1,
                ],
                y - 0.2,
                1.1,
            );
        }
        // Next door's Zeynel Abidin and his sister. They share. There's a mosque and a church and about a hundred steps in between.
        let m = Vec2::new(-52., 0.);
        s.block(tone(c, 12), [m.x, m.y, 42., 36.], g - 1., g + 0.6);
        s.block(tone(c, 4), [m.x + 4., m.y + 10., 30., 12.], g, g + 6.4);
        s.block(tone(c, 0), [m.x - 15., m.y - 4., 10., 26.], g, g + 5.6);
        for (i, (x, z)) in [(-4., 10.), (12., 10.), (-15., 2.), (-15., -11.)]
            .into_iter()
            .enumerate()
        {
            s.dome_on(
                tone([236, 226, 204], -3 * i as i32),
                [m.x + x, m.y + z],
                g + [6.3, 6.3, 5.5, 5.5][i],
                [4.6, 3.6, 4., 3.4][i],
                [3.4, 2.6, 3., 2.5][i],
            );
        }
        arches(
            s,
            SHADE,
            [
                Vec2::new(m.x - 8., m.y + 4.),
                Vec2::new(m.x + 18., m.y + 4.),
            ],
            -Vec2::Y,
            5,
            g + 0.6,
            [2.4, 3.8],
        );
        minaret(s, tone(c, 7), m + Vec2::new(17., -12.), g, [1.5, 27.]);
        for i in 0..8 {
            bush(
                s,
                m + Vec2::new(-6. + 3. * i as f32, -6. - 6. * odd(i)),
                g + 0.5,
                4. + 2. * odd(i),
                i,
            );
        }
    } else {
        for i in 0..14 {
            let p = Vec2::new(-78. + 15. * (i % 5) as f32, -24. + 22. * (i / 5) as f32);
            s.block(
                tone(c, (i as i32 * 5) % 13 - 8),
                [p.x, p.y, 12., 12.],
                g - 1.,
                g + 4. + odd(i),
            );
        }
        for i in 0..8 {
            let p = Vec2::new(18. + 8. * i as f32, 24.);
            s.post(
                MARBLE,
                p,
                &[(0.5, y - 0.2), (0.42, y + 5.)],
                s.steps(10, 7, 5),
            );
        }
        s.block(tone(c, 6), [46., 24., 60., 1.3], y + 4.9, y + 5.7);
    }
    for i in 0..90 {
        let p = Vec2::new(
            -112. + 15. * (i % 16) as f32 + 2. * odd(i),
            -98. + 15. * (i / 16) as f32 * 2.3 + 3. * odd(i + 5),
        );
        let busy = (p - o).abs().max_element() < 38.
            || (p - Vec2::new(-52., 0.)).abs().max_element() < 34.;
        if on(1.12 * p, half) && !busy {
            let (g, h) = (high(p), 3.6 + 3. * odd(i + 2));
            let c = tone([222, 200, 160], (i as i32 * 7) % 21 - 12);
            s.block(c, [p.x, p.y, 11., 10.], g - 1., g + h);
            s.block(tone(c, 8), [p.x, p.y, 9.8, 8.8], g + h - 0.1, g + h + 0.25);
            panes(
                s,
                [92, 74, 62],
                [
                    Vec2::new(p.x - 4.4, p.y + 5.),
                    Vec2::new(p.x + 4.4, p.y + 5.),
                ],
                Vec2::Y,
                3,
                g + 1.,
                [0.9, 1.4],
            );
        }
    }
    let t = Vec2::new(0., -44.);
    bush(s, t, high(t) - 0.2, 32. - if now { 3.4 } else { 0. }, 2);
    crowd(s, if now { 12 } else { 24 }, [46., 18., 30., 6.], y);
}

/// Ahi Evran's lodge, in Kirsehir. He was in charge of everybody who made anything. If you made bad shoes he'd throw them on the roof.
pub(super) fn ahi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., |p| {
        let yard = p.abs().max_element() - 38.;
        mix(
            [214, 200, 176],
            mix([122, 150, 88], [172, 160, 116], 0.5 + 0.9 * slow(p, 0.07)),
            ease(0., 2., yard),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [212, 180, 136];
    s.block(tone(c, 10), [0., 0., 27., 31.], y - 1., y + 0.62);
    let b = y + 0.62;
    // It's a T. The arm's for him, the other arm's for praying, and the long bit's for taking your shoes off.
    s.block(c, [2., 0., 8., 26.], b - 1., b + 6.8);
    s.block(tone(c, -5), [-4., 0., 14., 9.], b - 1., b + 7.6);
    s.block(tone(c, -9), [7.6, 0., 6., 13.], b - 1., b + 5.8);
    for (i, r) in [
        [2., 0., 8.6, 26.6, 6.7],
        [-4., 0., 14.6, 9.6, 7.5],
        [7.6, 0., 6.6, 13.6, 5.7],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(
            tone(c, 9 - 2 * i as i32),
            [r[0], r[1], r[2], r[3]],
            b + r[4],
            b + r[4] + 0.5,
        );
    }
    let n = s.steps(16, 12, 8);
    for (i, (x, z, r, v)) in [
        (2., -8.4, 3.5, 7.1),
        (2., 8.4, 3.5, 7.1),
        (-5., 0., 3.8, 7.9),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        s.post(
            tone(c, 4 - 3 * i as i32),
            p,
            &[(r, b + v), (r, b + v + 2.)],
            8,
        );
        if i == 0 {
            s.post(LEAD, p, &[(r + 0.5, b + v + 1.9), (0., b + v + 7.)], 8);
        } else {
            s.post(
                LEAD,
                p,
                &[(r, b + v + 1.9), (0.8 * r, b + v + 3.4), (0., b + v + 4.4)],
                n,
            );
        }
    }
    s.block(tone(c, 14), [-11.4, 0., 1.6, 7.6], b - 1., b + 9.);
    s.light(
        tone(c, -36),
        Vec3::new(-12.26, b, 0.),
        -Vec2::X,
        [4.4, 7.4],
        true,
    );
    s.light(SHADE, Vec3::new(-12.32, b, 0.), -Vec2::X, [1.9, 3.4], true);
    for k in [-1., 1.] {
        arches(
            s,
            SHADE,
            [Vec2::new(-0.6, 13. * k), Vec2::new(4.6, 13. * k)],
            Vec2::Y * k,
            2,
            b + 2.4,
            [0.8, 1.8],
        );
        arches(
            s,
            SHADE,
            [Vec2::new(-2., -9. * k), Vec2::new(-2., -6. * k)],
            -Vec2::X,
            1,
            b + 2.4,
            [0.8, 1.8],
        );
    }
    if now {
        s.block(tone(c, 2), [30., -6., 12., 26.], y - 1., y + 5.);
        arches(
            s,
            tone(c, -52),
            [Vec2::new(24., -18.), Vec2::new(24., 6.)],
            -Vec2::X,
            6,
            y,
            [2.6, 3.8],
        );
        minaret(s, tone(c, 7), Vec2::new(12., 17.), y, [1.2, 23.]);
        for i in 0..6 {
            s.block(
                [196, 186, 168],
                [-24. + 2. * odd(i), -24. + 9. * i as f32, 1.1, 3.],
                y - 0.3,
                y + 0.75,
            );
        }
    } else {
        // The shops. There's a saddler and a shoemaker and a man who does pans. It takes a thousand days to be allowed to sweep.
        for i in 0..14 {
            let p = if i < 7 {
                Vec2::new(-33. + 10.6 * i as f32, 31.)
            } else {
                Vec2::new(-33. + 10.6 * (i - 7) as f32, -31.)
            };
            let v = if i < 7 { -1. } else { 1. };
            s.block(
                tone([206, 180, 142], (i as i32 * 7) % 17 - 9),
                [p.x, p.y, 10.2, 7.],
                y - 1.,
                y + 4.,
            );
            s.block(tone(SHADE, 8), [p.x, p.y + 3.5 * v, 7.4, 0.3], y, y + 2.8);
            s.taper(
                [
                    [192, 72, 62],
                    [222, 196, 132],
                    [82, 122, 142],
                    [112, 142, 92],
                ][i % 4],
                [p.x, p.y + 4.9 * v, 9., 3.],
                y + 2.9,
                y + 3.5,
                [9., 0.5],
            );
            for k in 0..if s.near() { 3 } else { 0 } {
                s.block(
                    [[176, 112, 62], [196, 156, 92], [142, 92, 66]][k],
                    [p.x - 2.4 + 2.4 * k as f32, p.y + 4.6 * v, 1.2, 0.9],
                    y - 0.1,
                    y + 0.9,
                );
            }
        }
    }
    for i in 0..60 {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.46 + 0.42 * i as f32 / 60.);
        if on(1.1 * p, half) && p.abs().max_element() > 48. {
            cottage(s, p, y, i);
        }
    }
    for i in 0..8 {
        bush(
            s,
            Vec2::new(-32., -30. + 8. * i as f32),
            y - 0.1,
            if now { 7. } else { 2.4 } + odd(i),
            i,
        );
    }
    bush(s, Vec2::new(44., 38.), y - 0.1, 29., 1);
    crowd(s, if now { 18 } else { 40 }, [-18., 2., 12., 44.], y);
    beast(s, SHEEP, Vec2::new(-18., 22.), 1., y);
}

/// The Seven Sleepers. They went in a cave for a nap and it was three hundred and nine years. And their dog. Nobody ever says if the dog was asleep too.
pub(super) fn sleepers(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 135.];
    let high = |p: Vec2| {
        LOW + 3.
            + 44. * ease(54., -118., p.y + 5. * (0.03 * p.x).sin())
            + 14. * ease(-62., -118., p.y)
            + 2. * slow(p, 0.05) * ease(40., 70., p.length())
    };
    let step = |z: f32| high(Vec2::new(0., z)) + 1.4;
    ground(s, half, [116, 104], high, |p, _, steep| {
        mix(
            mix([172, 156, 112], [132, 142, 88], 0.5 + 0.9 * slow(p, 0.05)),
            [186, 166, 136],
            ease(0.55, 0.9, steep),
        )
    });
    let c: Colour = [206, 182, 142];
    // The place for soldiers to sleep, which is funny, considering.
    let y = step(8.);
    s.block(tone(c, -8), [-34., 20., 46., 38.], y - 16., y);
    for (i, r) in [
        [-34., 36., 42., 6.],
        [-34., 4., 42., 6.],
        [-54., 20., 6., 26.],
        [-14., 20., 6., 26.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * i as i32 - 4), r, y - 1., y + 6.);
        s.block(
            tone(c, 10),
            [r[0], r[1], r[2] + 0.6, r[3] + 0.6],
            y + 5.9 + 0.03 * i as f32,
            y + 6.5 + 0.03 * i as f32,
        );
    }
    for k in 0..4 {
        s.post(
            tone(c, -6),
            Vec2::new(-50. + 10.6 * k as f32, 39.),
            &[(1.9, y - 15.), (1.6, y + 5.)],
            s.steps(10, 7, 5),
        );
    }
    arches(
        s,
        SHADE,
        [Vec2::new(-50., 39.), Vec2::new(-18., 39.)],
        Vec2::Y,
        6,
        y + 2.,
        [1., 2.2],
    );
    s.block(tone(c, 13), [-34., 39.6, 9., 1.8], y - 12., y + 9.);
    s.light(
        tone(c, -38),
        Vec3::new(-34., y - 1., 40.56),
        Vec2::Y,
        [5., 8.4],
        true,
    );
    s.light(
        SHADE,
        Vec3::new(-34., y - 1., 40.62),
        Vec2::Y,
        [2.4, 4.2],
        true,
    );
    s.block(tone(c, -8), [-34., 46., 14., 12.], y - 16., y - 0.4);
    // Then it's the mosque, built on the church, built on the cave. It's a pile of people being quiet.
    let b = step(-22.);
    s.block(tone(c, -5), [26., -16., 40., 30.], b - 18., b);
    s.block(c, [28., -20., 25., 20.], b - 1., b + 7.6);
    s.block(tone(c, 9), [28., -20., 25.6, 20.6], b + 7.5, b + 8.1);
    for (i, (x, z, r)) in [
        (23., -18., 4.8),
        (34., -18., 4.),
        (22., -27., 2.6),
        (34., -27., 2.6),
    ]
    .into_iter()
    .enumerate()
    {
        s.post(tone(c, 5), Vec2::new(x, z), &[(r, b + 8.), (r, b + 9.)], 8);
        s.dome_on(
            tone(LEAD, 4 * i as i32 - 6),
            [x, z],
            b + 8.9,
            0.96 * r,
            0.66 * r,
        );
    }
    arches(
        s,
        SHADE,
        [Vec2::new(17., -10.), Vec2::new(39., -10.)],
        Vec2::Y,
        5,
        b + 0.2,
        [2., 3.8],
    );
    s.block([176, 156, 128], [10., -33., 11., 8.], b - 4., b + 4.);
    s.light(
        [34, 30, 32],
        Vec3::new(10., b, -28.95),
        Vec2::Y,
        [3.6, 3.],
        true,
    );
    for i in 0..9 {
        let p = Vec2::new(4. + 1.5 * i as f32, -34. + 0.6 * (i % 3) as f32);
        s.boulder(
            tone([176, 156, 128], (i * 5) % 13 - 6),
            p,
            b + 1.5 + 1.2 * (i % 2) as f32,
            3.4,
        );
    }
    minaret(
        s,
        tone(c, 7),
        Vec2::new(44., -14.),
        b,
        [1.1, if now { 21. } else { 19. }],
    );
    if now {
        s.block(
            tone(c, 3),
            [58., 12., 26., 14.],
            high(Vec2::new(58., 12.)) - 12.,
            high(Vec2::new(58., 4.)) + 5.,
        );
        let t = high(Vec2::new(58., 4.)) + 5.;
        for i in 0..4 {
            s.dome_on(
                tone(LEAD, 3 * i - 4),
                [49. + 6.2 * i as f32, 12.],
                t - 0.1,
                2.8,
                1.8,
            );
        }
    }
    for i in 0..36 {
        let z = 96. - 2.8 * i as f32;
        let p = Vec2::new(0.6 + 5. * (0.05 * z).sin(), z);
        let g = high(p);
        s.block(
            tone(c, (i * 5) % 9 - 4),
            [p.x, p.y, 4.6, 2.9],
            g - 2.,
            g + 0.7,
        );
    }
    for i in 0..s.steps(80, 54, 16) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::from(half)
            * (0.8 * (i as f32 / 80.).sqrt() + 0.06);
        let busy = p.x > -66. && p.x < 78. && p.y > -46. && p.y < 58. || p.x.abs() < 9.;
        if !busy && on(1.05 * p, half) {
            bush(s, p, high(p) - 0.3, 3.4 + 3. * odd(i), i);
        }
    }
    let t = Vec2::new(-60., -98.);
    bush(s, t, high(t) - 0.2, 12., 1);
    crowd(s, if now { 18 } else { 14 }, [12., -4., 14., 5.], b);
    crowd(s, 8, [-34., 46., 11., 8.], y - 0.4);
    for i in 0..9 {
        let p = Vec2::new(56. + 40. * odd(i), 62. + 24. * odd(i + 3));
        beast(s, SHEEP, p, 6. * odd(i), high(p));
    }
}

/// Fakirullah's tomb, in Tillo. His student loved him so much that he got the sun to come and say good morning. It does it twice a year.
pub(super) fn fakirullah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., |p| {
        let yard = (p.x.abs() - 36.).max(p.y.abs() - 30.);
        mix(
            [222, 208, 178],
            mix([196, 172, 126], [162, 156, 106], 0.5 + 0.9 * slow(p, 0.07)),
            ease(0., 2., yard),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [226, 208, 168];
    s.block(tone(c, 6), [-4., 0., 26., 22.], y - 1., y + 0.62);
    let b = y + 0.62;
    s.block(c, [-7., 0., 12., 13.], b - 1., b + 6.6);
    s.block(tone(c, -5), [3.4, 0., 9., 11.], b - 1., b + 5.4);
    s.block(tone(c, 9), [-7., 0., 12.6, 13.6], b + 6.5, b + 7.1);
    s.block(tone(c, 7), [3.4, 0., 9.6, 11.6], b + 5.3, b + 5.9);
    s.post(
        tone(c, 3),
        Vec2::new(-7., 0.),
        &[(4.9, b + 7.), (4.9, b + 8.8)],
        8,
    );
    s.dome_on(tone(c, 7), [-7., 0.], b + 8.7, 4.7, 3.8);
    for k in [-1., 1.] {
        s.dome_on(tone(c, 4), [3.4, 2.7 * k], b + 5.8, 2.3, 1.7);
        arches(
            s,
            SHADE,
            [Vec2::new(-12., 6.5 * k), Vec2::new(-2., 6.5 * k)],
            Vec2::Y * k,
            2,
            b + 1.8,
            [1., 2.2],
        );
    }
    s.light(
        [112, 76, 52],
        Vec3::new(3.4, b, 5.56),
        Vec2::Y,
        [1.5, 2.7],
        true,
    );
    // The tower's ten metres. The light comes off the hill, three kilometres away, through a window the size of a cat flap. It hits a mirror, and then it's in.
    let t = Vec2::new(13., -1.);
    s.block(tone(c, -3), [t.x, t.y, 5.6, 5.6], y - 1., y + 2.4);
    s.post(tone(c, 5), t, &[(2.5, y + 2.3), (2.3, y + 8.)], 8);
    for i in 0..8 {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        s.block(
            tone(c, 9),
            [t.x + 2. * d.x, t.y + 2. * d.y, 0.5, 0.5],
            y + 7.9,
            y + 9.8,
        );
    }
    s.post(
        tone(c, 11),
        t,
        &[(2.7, y + 9.7), (2.7, y + 10.1), (0., y + 11.9)],
        8,
    );
    s.block([250, 226, 142], [t.x, t.y, 0.8, 0.8], y + 8.4, y + 9.3);
    let sun = Vec3::new(t.x, y + 8.9, t.y);
    let far = if s.near() { 2 } else { 1 };
    for i in 0..far {
        s.rod(
            [252, 232, 152],
            sun,
            sun + Vec3::new(64., 9., -12. + 0.4 * i as f32),
            0.13,
        );
    }
    s.rod([252, 232, 152], sun, Vec3::new(-1., b + 7.8, 0.), 0.13);
    for (i, r) in [
        [0., 30., 72., 0.9],
        [0., -30., 72., 0.9],
        [36., 9., 0.9, 42.],
        [-36., 0., 0.9, 60.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * i as i32 - 14), r, y - 1., y + 2.4);
    }
    for i in 0..40 {
        let p = Vec2::new(
            -33. + 6.6 * (i % 11) as f32,
            if i < 11 {
                -26.
            } else if i < 22 {
                -20.
            } else if i < 33 {
                20.
            } else {
                25.
            },
        );
        s.block(
            tone([206, 196, 176], (i as i32 * 5) % 13 - 8),
            [p.x, p.y, 2.6, 1.],
            y - 0.3,
            y + 0.66,
        );
        s.block(
            tone([216, 206, 184], (i as i32 * 5) % 13 - 8),
            [p.x - 1.2, p.y, 0.3, 0.8],
            y,
            y + 1.6 + 0.6 * odd(i),
        );
    }
    if now {
        s.block([186, 196, 204], [-25., 2., 12., 20.], y - 1., y + 4.6);
        for i in 0..9 {
            bush(
                s,
                Vec2::new(-30. + 7.4 * i as f32, 14. + 2. * odd(i)),
                y - 0.1,
                3. + 2. * odd(i),
                i,
            );
        }
        minaret(s, tone(c, 4), Vec2::new(-27., 15.), y, [1.3, 23.]);
    }
    for i in 0..80 {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.42 + 0.46 * i as f32 / 80.);
        if on(1.1 * p, half) && (p.x.abs() > 46. || p.y.abs() > 40.) && (p.y + 0.2 * p.x).abs() > 9.
        {
            let h = 3.4 + 3. * odd(i + 2);
            let c = tone([226, 210, 176], (i as i32 * 7) % 21 - 12);
            s.block(c, [p.x, p.y, 10., 9.], y - 1., y + h);
            s.block(tone(c, 7), [p.x, p.y, 9., 8.], y + h - 0.1, y + h + 0.25);
            panes(
                s,
                [92, 74, 62],
                [
                    Vec2::new(p.x - 4., p.y + 4.5),
                    Vec2::new(p.x + 4., p.y + 4.5),
                ],
                Vec2::Y,
                3,
                y + 1.,
                [0.9, 1.4],
            );
        }
    }
    bush(s, Vec2::new(-46., 42.), y - 0.1, 28., 1);
    crowd(s, if now { 26 } else { 18 }, [2., 12., 30., 7.], y);
}
