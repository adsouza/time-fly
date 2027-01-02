//! Towns, each with one thing in it that the town's very proud of.
use super::*;

/// Jiblah. There was a queen, and she was in charge for about fifty years, and she gave them her palace so it could be a
/// mosque. She's buried in it. So she never really left.
pub(super) fn jiblah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 120.];
    let high = |p: Vec2| {
        let side = ease(126., 98., p.x.abs()) * ease(116., 88., p.y.abs());
        let k = 58. * ease(12., -96., p.y) / 6.;
        LOW + side * (4. + 6. * (k.floor() + ease(0.4, 1., k.fract())))
    };
    ground(s, half, [136, 126], high, |p, _, steep| {
        let green = mix([106, 146, 72], [156, 162, 92], 0.5 + 0.9 * slow(p, 0.07));
        let town = mix(dust(p), green, ease(76., 96., p.length()));
        mix(town, [142, 122, 106], ease(0.5, 1.3, steep))
    });
    let y = LOW + 4.;
    let m = Vec2::new(0., 42.);
    let c = LIME;
    s.block(tone(STONE, 6), [m.x, m.y, 56., 46.], y - 1., y + 1.5);
    let y = y + 1.5;
    for (x, z, l, w) in [
        (0., -13., 48., 14.),
        (0., 17., 48., 5.),
        (-21., 3., 6., 30.),
        (21., 3., 6., 30.),
    ] {
        s.block(c, [m.x + x, m.y + z, l, w], y - 1., y + 6.);
    }
    for i in 0..7 {
        let x = m.x - 15. + 5. * i as f32;
        s.light(SHADE, Vec3::new(x, y, m.y - 5.95), Vec2::Y, [3., 4.6], true);
        s.light(
            SHADE,
            Vec3::new(x, y + 1., m.y + 19.55),
            Vec2::Y,
            [1.8, 3.2],
            true,
        );
    }
    for i in 0..5 {
        s.dome_on(
            tone(c, 6),
            [m.x - 17. + 8.5 * i as f32, m.y - 13.],
            y + 5.9,
            3.2,
            2.6,
        );
    }
    minaret(s, [206, 142, 106], m + Vec2::new(-20., 20.), [y, 31.], 2.3);
    minaret(s, c, m + Vec2::new(20., 20.), [y, 26.], 2.3);
    for i in 0..52 {
        let (col, row) = ((i % 11) as f32, (i / 11) as f32);
        let p = Vec2::new(
            -76. + 15. * col + 5. * odd(i),
            2. - 19. * row - 5. * odd(i + 50),
        );
        if !on(p, half) {
            continue;
        }
        let floors = (if now { 3. } else { 2. }) + (2.6 * odd(i + 7)).floor();
        tall(
            s,
            tone([186, 158, 132], (i as i32 * 7) % 23 - 11),
            p,
            0.2 * odd(i),
            [9., 8.6],
            [high(p), floors],
        );
    }
    if !now {
        // Her other house. It had as many windows as there's days.
        let p = Vec2::new(54., 34.);
        tall(s, tone(c, -6), p, 0.2, [17., 15.], [LOW + 4., 6.]);
    }
    crowd(s, if now { 24 } else { 16 }, [0., 70., 50., 9.], LOW + 4.);
    for i in 0..s.steps(64, 40, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * (84. + 16. * odd(i));
        if on(p, half) {
            bush(s, p, high(p), 2.8 + 2.2 * odd(i), i);
        }
    }
    let p = Vec2::new(-66., -60.);
    bush(s, p, high(p), 27., 1);
}

/// The Ashrafiya at Taizz. It's got two minarets, so if one of them's asleep you can ask the other one. And there's a castle
/// called Cairo. It isn't Cairo. I checked.
pub(super) fn ashrafiya(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 190.];
    let high = |p: Vec2| {
        let side = ease(146., 112., p.x.abs()) * ease(-186., -152., p.y) * ease(186., 160., p.y);
        let d = p - Vec2::new(16., -98.);
        let a = d.y.atan2(d.x);
        let e = (d / Vec2::new(54., 40.)).length()
            + 0.07 * (3. * a).sin()
            + 0.04 * (8. * a).sin()
            + 0.02 * (17. * a).sin();
        LOW + side
            * (4. + 26. * ease(40., -50., p.y) + 46. * ease(2.3, 1.15, e) + 38. * ease(1.16, 1., e))
    };
    ground(s, half, [136, 170], high, |p, _, steep| {
        let town = mix(
            dust(p),
            [146, 146, 96],
            ease(-20., -70., p.y) * (0.5 + 0.6 * slow(p, 0.06)),
        );
        mix(town, [146, 116, 98], ease(0.7, 1.7, steep))
    });
    let y = LOW + 4.;
    let m = Vec2::new(0., 72.);
    let c = LIME;
    s.block(tone(STONE, 8), [m.x, m.y, 46., 44.], y - 1., y + 2.);
    let y = y + 2.;
    s.block(c, [m.x, m.y - 2., 36., 32.], y - 1., y + 8.);
    s.merlons(
        c,
        [Vec2::new(-18., m.y + 13.6), Vec2::new(18., m.y + 13.6)],
        y + 8.,
        1.7,
        [0.9, 1.2, 0.5],
    );
    s.post(
        c,
        m + Vec2::new(0., -4.),
        &[(8.2, y + 7.9), (8., y + 11.)],
        16,
    );
    s.dome_on(tone(c, 8), [m.x, m.y - 4.], y + 10.9, 7.8, 7.2);
    for k in [-1., 1.] {
        for j in 0..4 {
            s.dome_on(
                tone(c, 8),
                [m.x + 13. * k, m.y - 14. + 7.4 * j as f32],
                y + 7.9,
                3.,
                2.7,
            );
        }
        minaret(s, c, m + Vec2::new(18. * k, 17.), [y, 35.], 2.5);
        for i in 0..3 {
            s.light(
                SHADE,
                Vec3::new((5. + 4. * i as f32) * k, y + 1.6, m.y + 14.05),
                Vec2::Y,
                [1.7, 4.2],
                true,
            );
        }
        for i in 0..5 {
            s.light(
                SHADE,
                Vec3::new(18.05 * k, y + 1.6, m.y - 13. + 5.4 * i as f32),
                Vec2::X * k,
                [1.9, 4.2],
                true,
            );
        }
    }
    s.light(
        OAK,
        Vec3::new(0., y, m.y + 14.06),
        Vec2::Y,
        [3.2, 5.4],
        true,
    );
    for i in 0..7 {
        s.block(
            tone(STONE, 14),
            [m.x, m.y + 22.5 + 1. * i as f32, 9., 1.05],
            y - 3.,
            y - 0.25 - 0.28 * i as f32,
        );
    }
    // Cairo.
    let t = Vec2::new(16., -98.);
    let top = LOW + 114.;
    let c = tone(STONE, 4);
    for i in 0..16 {
        let at = |i: usize| t + 0.84 * Vec2::from_angle(TAU * i as f32 / 16.) * Vec2::new(54., 40.);
        let (a, b) = (at(i), at(i + 1));
        let worn = if now { 2.4 * odd(i) } else { 0. };
        s.girder(
            tone(c, (i as i32 * 5) % 13 - 6),
            2.4,
            point(a, top + 6. - worn),
            point(b, top + 6. - worn),
            [top - 12., top - 12.],
        );
        if i % 2 == 0 {
            s.post(
                tone(c, 6),
                a,
                &[(4.4, top - 12.), (3.8, top + 9. - worn)],
                10,
            );
        }
    }
    for (i, x) in [-17., 2., 20.].into_iter().enumerate() {
        tall(
            s,
            tone(c, 9),
            t + Vec2::new(x, -6. + 9. * odd(i)),
            0.,
            [13., 10.],
            [top, if i == 1 { 4. } else { 2. }],
        );
    }
    for i in 0..54 {
        let p = Vec2::new(
            -98. + 18. * (i % 11) as f32 + 5. * odd(i),
            104. - 24. * (i / 11) as f32 + 6. * odd(i + 50),
        );
        if !on(p, half) || (p.x.abs() < 36. && p.y > 36.) || high(p) > LOW + 48. {
            continue;
        }
        tall(
            s,
            tone([196, 166, 136], (i as i32 * 7) % 23 - 11),
            p,
            0.2 * odd(i),
            [9., 8.6],
            [
                high(p),
                (if now { 2. } else { 1. }) + (2.6 * odd(i + 7)).floor(),
            ],
        );
    }
    crowd(s, if now { 22 } else { 26 }, [0., 112., 44., 12.], LOW + 4.);
    for i in 0..s.steps(70, 44, 10) {
        let p = Vec2::new(-104. + 208. * odd(i), -134. + 110. * odd(i + 60));
        if on(p, half) && high(p) < LOW + 70. {
            bush(s, p, high(p), 2.6 + 2.2 * odd(i), i);
        }
    }
}

/// Saada. There's a wall, and it's mud, and you can walk about on the top of it. It goes all the way round, so if you keep
/// going you get home, and you've been out.
pub(super) fn saada(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [175., 165.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c = tone(MUD, 4);
    let ring = Vec2::new(122., 112.);
    let gate = 7;
    for i in 0..30 {
        let at = |i: usize| {
            let a = TAU * (i as f32 + 0.5) / 30.;
            Vec2::from_angle(a) * ring * (1. + 0.04 * (3. * a).sin())
        };
        let (a, b) = (at(i), at(i + 1));
        let worn = if now && i % 7 == 3 { 4.6 } else { 0. };
        if i != gate {
            // It's built in big soft stripes, like a cake that's been sat on.
            for (k, h) in [0., 2.2, 4.4].into_iter().enumerate() {
                if h < 6.6 - worn {
                    let w = 4.6 - 0.5 * k as f32;
                    s.girder(
                        tone(c, [-6, 2, 9][k]),
                        w,
                        point(a, y + h + 2.2),
                        point(b, y + h + 2.2),
                        [y + h - 0.6, y + h - 0.6],
                    );
                }
            }
        }
        if i % 3 == 1 || i == gate || i == gate + 1 {
            s.post(
                tone(c, 6),
                a,
                &[
                    (5., y - 1.),
                    (3.9, y + 11.),
                    (4.3, y + 11.1),
                    (4.1, y + 12.4),
                ],
                12,
            );
        }
    }
    let m = Vec2::new(0., 20.);
    let w = tone(LIME, -3);
    s.block(w, [m.x, m.y, 50., 40.], y - 1., y + 6.4);
    s.block([196, 176, 146], [m.x, m.y + 4., 24., 18.], y + 6.3, y + 6.5);
    for (i, (x, z, r)) in [
        (-17., -12., 4.6),
        (-5., -13., 3.6),
        (6., -13., 3.6),
        (17., -12., 4.6),
        (-18., 2., 3.6),
        (18., 2., 3.6),
        (18., 13., 3.6),
    ]
    .into_iter()
    .enumerate()
    {
        let d = if i % 2 == 0 {
            tone(w, 8)
        } else {
            [122, 156, 126]
        };
        s.post(w, m + Vec2::new(x, z), &[(r, y + 6.3), (r, y + 8.)], 12);
        s.dome_on(d, [m.x + x, m.y + z], y + 7.9, r - 0.2, 1.1 * r);
    }
    for i in 0..8 {
        s.light(
            SHADE,
            Vec3::new(m.x - 19. + 5.4 * i as f32, y + 0.6, m.y + 20.05),
            Vec2::Y,
            [2.2, 4.],
            true,
        );
    }
    minaret(s, w, m + Vec2::new(-20., 16.), [y, 36.], 2.5);
    for i in 0..72 {
        let p = Vec2::from_angle(2.4 * i as f32) * ((i as f32 + 3.) / 75.).sqrt() * 0.86 * ring;
        if (p.x.abs() < 34. && (p.y - m.y).abs() < 30.) || (p.x.abs() < 9. && p.y > 0.) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 9);
        if now && i % 8 == 5 {
            rooms(s, c, [p.x, p.y, 10., 9.], y, 2.4);
        } else {
            tall(
                s,
                c,
                p,
                0.3 * odd(i),
                [9.4, 8.8],
                [y, 2. + (2.5 * odd(i)).floor()],
            );
        }
    }
    crowd(s, if now { 20 } else { 30 }, [0., 70., 14., 50.], y);
    for i in 0..if now { 2 } else { 9 } {
        camel(
            s,
            Vec2::new(-4. + 8. * odd(i), 120. + 2. * i as f32),
            4.7,
            y,
        );
    }
}

/// Bayt al-Faqih. Everybody in the world who wanted coffee had to come here on a Friday. The castle was to make sure nobody
/// pushed in.
pub(super) fn faqih(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 100.];
    let high = |p: Vec2| {
        let side = ease(106., 84., p.x.abs()) * ease(96., 76., p.y.abs());
        LOW + side * (3. + 7. * ease(1.5, 0.95, (p / Vec2::new(42., 34.)).length()))
    };
    ground(s, half, [84, 76], high, |p, _, _| {
        mix([232, 208, 166], [212, 182, 140], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 10.;
    let c: Colour = if now {
        [222, 206, 180]
    } else {
        [240, 232, 216]
    };
    let (l, w) = (54., 38.);
    for k in [-1., 1.] {
        let worn = if now { 2.6 } else { 0. };
        s.block(
            c,
            [0., 0.5 * w * k, l, 2.6],
            y - 3.,
            y + 9. - worn * (k + 1.) * 0.5,
        );
        s.block(
            c,
            [0.5 * l * k, 0., 2.6, w],
            y - 3.,
            y + 9. - worn * (1. - k) * 0.5,
        );
        if !now {
            s.merlons(
                c,
                [
                    Vec2::new(-0.5 * l, 0.5 * w * k),
                    Vec2::new(0.5 * l, 0.5 * w * k),
                ],
                y + 9.,
                1.9,
                [1.1, 1.2, 1.],
            );
            s.merlons(
                c,
                [
                    Vec2::new(0.5 * l * k, -0.5 * w),
                    Vec2::new(0.5 * l * k, 0.5 * w),
                ],
                y + 9.,
                1.9,
                [1.1, 1.2, 1.],
            );
        }
        for j in [-1., 1.] {
            let p = Vec2::new(0.5 * l * k, 0.5 * w * j);
            let h = if now && k * j < 0. { 10. } else { 14. };
            s.post(
                tone(c, 5),
                p,
                &[
                    (5.6, y - 3.),
                    (4.8, y + h),
                    (5.2, y + h + 0.1),
                    (5.2, y + h + 1.3),
                ],
                14,
            );
            if s.near() {
                for i in 0..8 {
                    let a = Vec2::from_angle(0.25 * PI * i as f32);
                    let q = p + 5.1 * a;
                    s.light(SHADE, Vec3::new(q.x, y + 7., q.y), a, [0.5, 1.7], false);
                }
            }
        }
    }
    let brick: Colour = [186, 122, 86];
    s.block(tone(brick, 6), [0., 20., 9., 4.], y - 3., y + 11.);
    s.light(OAK, Vec3::new(0., y, 22.05), Vec2::Y, [3.4, 5.4], true);
    s.block(tone(c, -4), [-12., -8., 22., 14.], y - 1., y + 7.);
    s.block(tone(c, -4), [14., -7., 14., 12.], y - 1., y + 11.);
    s.dome_on(tone(c, 6), [14., -7.], y + 10.9, 4., 3.4);
    for i in 0..s.steps(28, 20, 9) {
        let p = Vec2::from_angle(0.26 + 2.4 * i as f32) * (58. + 15. * odd(i));
        if p.y > 24. && p.x.abs() < 44. {
            continue;
        }
        // Straw houses, pointy, with a feather of smoke for a hat on cold days. There aren't any cold days.
        let y = high(p);
        s.post([196, 168, 112], p, &[(3., y - 0.5), (2.9, y + 2.4)], 8);
        s.post(
            [176, 146, 92],
            p,
            &[(3.5, y + 2.2), (1.9, y + 4.9), (0., y + 6.6)],
            8,
        );
    }
    let low = LOW + 3.;
    for i in 0..30 {
        let p = Vec2::new(-34. + 8. * (i % 9) as f32, 52. + 7. * (i / 9) as f32);
        if on(p, half) {
            s.boulder([176, 142, 96], p, low, 0.9 + 0.3 * odd(i));
        }
    }
    crowd(s, if now { 14 } else { 46 }, [0., 62., 70., 24.], low);
    for i in 0..if now { 2 } else { 12 } {
        camel(
            s,
            Vec2::new(-40. + 7.4 * i as f32, 50. - 3. * odd(i)),
            1.5,
            low,
        );
    }
    for i in 0..9 {
        let p = Vec2::from_angle(0.7 * i as f32 + 3.) * 66.;
        palm(s, p, high(p), 8. + 3. * odd(i));
    }
}
