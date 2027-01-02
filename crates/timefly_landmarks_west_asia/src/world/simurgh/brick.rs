//! Six places made of bricks, and the bricks have got pictures on.
use super::*;

/// Bastam. There's a holy man here called Bayazid and everybody wanted to be buried next to him, so it kept getting bigger.
/// It took a thousand years and it still isn't quite straight.
pub(super) fn bastam(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., |p| {
        mix([132, 146, 88], dust(p), ease(72., 58., p.length()))
    });
    let y = LOW + 3.;
    let court = [0., 2., 46., 40.];
    s.block(tone(BRICK, 16), court, y - 1., y + 0.6);
    arcade(
        s,
        BRICK,
        Vec2::new(-25., -20.),
        Vec2::new(25., -20.),
        y,
        6.5,
        9,
    );
    arcade(
        s,
        BRICK,
        Vec2::new(25., -20.),
        Vec2::new(25., 24.),
        y,
        6.,
        8,
    );
    arcade(
        s,
        BRICK,
        Vec2::new(-25., 24.),
        Vec2::new(-25., -20.),
        y,
        6.,
        8,
    );
    s.block(BRICK, [-15., 25., 20., 2.], y - 1., y + 4.5);
    s.block(BRICK, [15., 25., 20., 2.], y - 1., y + 4.5);
    iwan(s, BRICK, Vec2::new(0., 25.5), 0., [11., 9.], y, Some(SKY));
    iwan(
        s,
        tone(BRICK, 6),
        Vec2::new(25., 2.),
        0.5 * PI,
        [14., 13.],
        y,
        Some(SKY),
    );
    // Two tombs with pointy blue hats.
    for (x, z, r) in [(-12., -27., 5.), (12., -27., 4.4)] {
        let p = Vec2::new(x, z);
        s.block(tone(BRICK, -6), [x, z, 2.2 * r, 2.2 * r], y - 1., y + 8.5);
        s.post(
            SKY,
            p,
            &[(r, y + 8.4), (r, y + 10.4), (0., y + 10.4 + 2. * r)],
            s.steps(16, 12, 8),
        );
    }
    // The minaret. It's all knitting.
    let p = Vec2::new(-31., 10.);
    s.post(
        BRICK,
        p,
        &[(2.5, y - 1.), (1.9, y + 20.)],
        s.steps(20, 14, 8),
    );
    for k in 0..6 {
        let b = y + 2. + 3. * k as f32;
        let r = 2.5 - 0.03 * (b - y);
        s.post(
            [[222, 190, 146], [176, 134, 92]][k % 2],
            p,
            &[(r, b), (r + 0.06, b + 0.1), (r - 0.02, b + 1.7)],
            s.steps(20, 14, 8),
        );
    }
    s.post(
        tone(BRICK, 9),
        p,
        &[(2.3, y + 20.), (2.5, y + 21.2), (0., y + 21.4)],
        s.steps(20, 14, 8),
    );
    // And a tower called the Kashaneh that's got corners all the way round, like a fifty-pence piece that didn't know when to
    // stop.
    let p = Vec2::new(38., -36.);
    let star = |k: f32| -> Vec<Vec2> {
        (0..40)
            .map(|i| {
                p + k
                    * (5.6 + if i % 2 == 0 { 0.7 } else { 0. })
                    * Vec2::from_angle(TAU * i as f32 / 40.)
            })
            .collect()
    };
    s.polygon(tone(BRICK, -4), &star(1.), y - 1., y + 13.);
    s.polygon(SKY, &star(1.06), y + 13., y + 14.2);
    s.post(
        tone(BRICK, 8),
        p,
        &[(5.8, y + 14.2), (0., y + 20.)],
        s.steps(20, 14, 8),
    );
    for i in 0..26 {
        let a = TAU * i as f32 / 26.;
        let q = Vec2::from_angle(a) * (62. + 14. * odd(i));
        if (q - p).length() < 15. || q.y > 46. && q.x.abs() < 16. || !on(q, half) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 10);
        s.block(c, [q.x, q.y, 10., 9.], y - 1., y + 3.4);
        for k in 0..2 {
            s.dome_on(
                tone(c, 7),
                [q.x - 2.5 + 5. * k as f32, q.y],
                y + 3.3,
                2.4,
                1.8,
            );
        }
    }
    for i in 0..s.steps(20, 14, 5) {
        let q = Vec2::from_angle(2.4 * i as f32) * (44. + 30. * odd(i));
        if (q - p).length() > 12. && on(q, half) {
            bush(s, q, y, 3.5 + 2. * odd(i), i);
        }
    }
    bush(s, Vec2::new(15., 12.), y, if now { 9. } else { 7. }, 1);
    crowd(s, if now { 12 } else { 20 }, [0., 38., 24., 14.], y);
}

/// Ribat-i Sharaf. It's an inn in the middle of nowhere with a mosque and two yards, one for you and one for your camel. I don't
/// know which one's the nice one.
pub(super) fn sharaf(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 130.];
    flat(s, half, 3., |p| {
        let steppe = mix([196, 172, 126], [166, 156, 102], 0.5 + 0.9 * slow(p, 0.04));
        mix(dust(p), steppe, ease(66., 84., p.length()))
    });
    let y = LOW + 3.;
    let c = BRICK;
    let (w, l) = (31.5, 49.);
    let h = if now { 7. } else { 9. };
    // The outside wall, with round corners and hardly any windows, in case of people who weren't guests.
    for k in [-1., 1.] {
        s.block(c, [k * (w - 1.), 0., 2., 2. * l], y - 1., y + h);
        for i in 0..5 {
            let z = -l + 24.5 * i as f32;
            s.post(
                tone(c, -7),
                Vec2::new(k * w, z),
                &[(3.2, y - 1.), (2.9, y + h + 0.6)],
                s.steps(14, 10, 7),
            );
        }
    }
    s.block(c, [0., 1. - l, 2. * w, 2.], y - 1., y + h);
    for k in [-1., 1.] {
        s.block(c, [k * 20., l - 1., 23., 2.], y - 1., y + h);
    }
    iwan(
        s,
        tone(c, 7),
        Vec2::new(0., l + 0.5),
        0.,
        [17., 13.],
        y,
        Some(tone(c, 30)),
    );
    for (z0, z1, tall) in [(14., l - 2., 9.), (-l + 14., 10., 12.)] {
        let (x, n) = (19., ((z1 - z0) / 5.) as usize);
        let mid = 0.5 * (z0 + z1);
        s.block(tone(c, 14), [0., mid, 2. * x, z1 - z0], y - 1., y + 0.58);
        let hh = h - 2.;
        arcade(
            s,
            tone(c, 4),
            Vec2::new(-x, z1),
            Vec2::new(-x, z0),
            y,
            hh,
            n,
        );
        arcade(s, tone(c, 4), Vec2::new(x, z0), Vec2::new(x, z1), y, hh, n);
        arcade(s, tone(c, 4), Vec2::new(-x, z0), Vec2::new(x, z0), y, hh, 7);
        for (p, turn) in [
            (Vec2::new(-x + 1., mid), -0.5 * PI),
            (Vec2::new(x - 1., mid), 0.5 * PI),
        ] {
            iwan(s, tone(c, 8), p, turn, [9., tall - 1.], y, None);
        }
        iwan(
            s,
            tone(c, 8),
            Vec2::new(0., z0 + 1.),
            0.,
            [11., tall + if now { 1. } else { 2. }],
            y,
            Some(tone(c, 32)),
        );
        for k in [-1., 1.] {
            s.block(
                tone(c, -4),
                [k * 26., mid, 9., z1 - z0],
                y - 1.,
                y + hh - 0.3,
            );
            for i in 0..n {
                let z = z0 + (z1 - z0) * (i as f32 + 0.5) / n as f32;
                if now && (i * 3 + n) % 5 == 0 {
                    continue;
                }
                s.dome_on(tone(c, 9), [k * 26., z], y + hh - 0.4, 2.3, 1.5);
            }
        }
    }
    let p = [0., -l + 7.];
    s.block(tone(c, -3), [p[0], p[1], 13., 11.], y - 1., y + 9.);
    s.post(
        tone(c, 5),
        Vec2::from(p),
        &[(5.6, y + 8.9), (5.4, y + 10.5)],
        16,
    );
    s.dome_on(tone(c, 10), p, y + 10.3, 5.5, 5.4);
    if now {
        bits(s, tone(c, -14), 26, [0., 62., 50., 12.], y);
        crowd(s, 6, [0., 58., 16., 8.], y);
    } else {
        for i in 0..14 {
            camel(
                s,
                Vec2::new(-34. + 5.2 * i as f32, 70. + 5. * odd(i)),
                0.3 * odd(i),
                y,
            );
        }
        for i in 0..5 {
            camel(
                s,
                Vec2::new(-12. + 5.5 * i as f32, 27. + 7. * odd(i)),
                3. * odd(i),
                y + 0.6,
            );
        }
        crowd(s, 22, [0., 60., 34., 10.], y);
        crowd(s, 12, [0., -14., 26., 20.], y + 0.6);
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * (74. + 20. * odd(i));
        if on(p, half) && p.y < 50. {
            bush(s, p, y, 0.8 + 0.7 * odd(i), i);
        }
    }
    bush(s, Vec2::new(44., -30.), y, 17.5, 1);
}

/// The bazaar at Lar. It's four long corridors and a lid, and everybody meets in the middle. They say Isfahan's big one is a
/// copy. Lar's too polite to bring it up.
pub(super) fn lar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 130.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c = tone(MUD, 12);
    for side in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            let long = if side % 2 == 0 { 62. } else { 46. };
            let m = 0.5 * (9. + long);
            s.block(c, [m, 0., long - 9., 17.], y - 1., y + 6.);
            s.block(tone(c, 7), [m, 0., long - 9., 7.5], y + 5.9, y + 8.2);
            let n = (long as usize - 9) / 6;
            for i in 0..n {
                let x = 12. + 6. * i as f32;
                s.dome_on(tone(c, 12), [x, 0.], y + 8.1, 2.9, 2.2);
                if s.near() {
                    s.post(
                        SHADE,
                        Vec2::new(x, 0.),
                        &[(0.5, y + 10.), (0.5, y + 10.4)],
                        6,
                    );
                    for k in [-1., 1.] {
                        s.light(
                            tone(c, -62),
                            Vec3::new(x, y, 8.55 * k),
                            Vec2::Y * k,
                            [3.6, 4.2],
                            true,
                        );
                    }
                }
            }
            iwan(
                s,
                tone(c, 9),
                Vec2::new(long + 0.4, 0.),
                -0.5 * PI,
                [11., 10.5],
                y,
                Some(SKY),
            );
        });
    }
    // The lid. You can hear everybody's prices at once.
    let oct = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| r * Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.))
            .collect()
    };
    s.polygon(tone(c, 4), &oct(12.5), y - 1., y + 10.);
    s.polygon(tone(c, 10), &oct(9.6), y + 9.9, y + 12.5);
    s.dome_on(tone(c, 16), [0., 0.], y + 12.3, 9., 6.6);
    s.post(
        c,
        Vec2::ZERO,
        &[(1.4, y + 18.5), (1.3, y + 20.4), (0., y + 21.6)],
        8,
    );
    for i in 0..56 {
        let p = Vec2::new(
            -77. + 22. * (i % 8) as f32 + 4. * odd(i),
            -77. + 22. * (i / 8) as f32 + 4. * odd(i + 60),
        );
        if !on(p, half) || p.y.abs() < 19. && p.x.abs() < 82. || p.x.abs() < 19. && p.y.abs() < 66.
        {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 10);
        let h = 4. + 2. * odd(i + 5);
        s.block(c, [p.x, p.y, 15., 14.], y - 1., y + h);
        s.block(
            tone(c, -34),
            [p.x + 1.5, p.y + 1., 6., 5.],
            y + h - 0.1,
            y + h + 0.1,
        );
        if i % 3 == 0 {
            // A tower for catching wind. They don't hurt it. They let it go again.
            let q = [p.x - 5., p.y - 4., 3., 3.];
            s.block(tone(c, 8), q, y + h - 0.5, y + h + 5.);
            for k in 0..4 {
                s.placed(Vec2::new(q[0], q[1]), 0.5 * PI * k as f32, |s| {
                    for j in [-0.7, 0.7] {
                        s.patch(
                            SHADE,
                            Vec3::new(j, y + h + 2.4, 1.54),
                            Vec2::Y,
                            [-0.4, 0.4],
                            [0., 2.2],
                        );
                    }
                });
            }
        }
    }
    for i in 0..12 {
        let a = 0.5 * PI * (i % 4) as f32 + 0.5;
        palm(
            s,
            Vec2::from_angle(a + 0.4 * odd(i)) * (30. + 54. * odd(i + 9)),
            y,
            7. + 4. * odd(i),
        );
    }
    for (x, z) in [(70., 0.), (-70., 0.), (0., 56.), (0., -56.)] {
        crowd(s, if now { 7 } else { 13 }, [x, z, 8., 8.], y);
    }
    for i in 0..if now { 0 } else { 7 } {
        camel(
            s,
            Vec2::new(-10. + 5. * i as f32, 66. + 3. * odd(i)),
            0.2,
            y,
        );
    }
}

/// The Blue Mosque in Tabriz. It was blue all over, inside and out, and then there was an earthquake, and they found as much of
/// the blue as they could. The bits in between are brown on purpose, so you know which bits were brave.
pub(super) fn kabud(s: &mut Site) {
    let phase = s.phase;
    let (new, fell) = (phase == Some("built"), phase == Some("quake"));
    let half = [80., 78.];
    flat(s, half, 3., |p| {
        mix(
            [126, 146, 86],
            dust(p),
            ease(36., 28., (p - Vec2::new(0., 8.)).length()) + ease(44., 54., p.length()),
        )
    });
    let y = LOW + 3.;
    let c = if new { [78, 122, 166] } else { BRICK };
    s.block(tone([206, 192, 170], 6), [0., 0., 52., 50.], y - 1., y + 1.);
    let y = y + 1.;
    // The front. This is the bit that wouldn't fall down.
    let tile = Some(INK);
    for k in [-1., 1.] {
        s.block(
            tone(c, if new { 0 } else { -6 }),
            [14. * k, 17., 14., 5.],
            y - 1.,
            y + 8.,
        );
        for i in 0..3 {
            let x = k * (9.6 + 4.4 * i as f32);
            s.light(SKY, Vec3::new(x, y + 1., 19.55), Vec2::Y, [3., 5.6], true);
            s.light(
                tone(c, -50),
                Vec3::new(x, y + 1., 19.6),
                Vec2::Y,
                [2.2, 4.7],
                true,
            );
        }
        let p = Vec2::new(23. * k, 17.);
        if new {
            minar(s, INK, p, [y, 30.], 2.2, SKY);
        } else {
            s.post(
                tone(c, -4),
                p,
                &[(2.9, y - 1.), (2.7, y + 8.6)],
                s.steps(14, 10, 7),
            );
            s.post(
                SKY,
                p,
                &[(2.95, y + 1.), (2.95, y + 2.), (2.8, y + 2.1)],
                s.steps(14, 10, 7),
            );
        }
    }
    iwan(s, tone(c, 4), Vec2::new(0., 20.5), 0., [14., 13.5], y, tile);
    if fell {
        rooms(s, tone(c, -8), [0., 3., 30., 24.], y, 4.);
        rooms(s, tone(c, -4), [0., -16., 17., 14.], y, 3.2);
        for k in [-1., 1.] {
            s.broken(tone(c, -6), [16. * k, 2., 4., 24.], y, 6.);
        }
        for i in 0..40 {
            let p = Vec2::new(-15. + 30. * odd(i), -20. + 34. * odd(i + 40));
            s.boulder(
                [tone(c, -18), SKY, INK, c][i % 4],
                p,
                y,
                0.5 + 0.9 * odd(i + 80),
            );
        }
        crowd(s, 5, [0., 32., 26., 8.], y - 1.);
    } else {
        s.block(tone(c, -3), [0., 2., 40., 27.], y - 1., y + 8.5);
        for i in 0..8 {
            let p = [
                [-15., 10.],
                [-15., 2.],
                [-15., -6.],
                [15., 10.],
                [15., 2.],
                [15., -6.],
                [-7.6, 11.],
                [7.6, 11.],
            ][i];
            s.dome_on(if new { SKY } else { tone(c, 8) }, p, y + 8.3, 3.4, 2.8);
        }
        s.post(
            tone(c, 3),
            Vec2::new(0., 0.),
            &[(9.4, y + 8.4), (9.2, y + 11.5)],
            s.steps(24, 16, 8),
        );
        if new {
            onion(s, SKY, Vec2::ZERO, y + 11.4, 8.4);
        } else {
            s.dome_on(tone(c, 8), [0., 0.], y + 11.3, 9., 7.6);
        }
        s.block(tone(c, -5), [0., -17., 17., 15.], y - 1., y + 9.);
        s.post(
            tone(c, 3),
            Vec2::new(0., -17.),
            &[(6.4, y + 8.9), (6.3, y + 10.6)],
            s.steps(20, 14, 8),
        );
        s.dome_on(
            if new { INK } else { tone(c, 8) },
            [0., -17.],
            y + 10.4,
            6.2,
            5.4,
        );
        for k in [-1., 1.] {
            for i in 0..5 {
                let z = -8. + 5. * i as f32;
                s.light(
                    if new { SKY } else { tone(c, -50) },
                    Vec3::new(20.05 * k, y + 1., z),
                    Vec2::X * k,
                    [3., 5.4],
                    true,
                );
            }
        }
        crowd(s, if new { 20 } else { 12 }, [0., 32., 26., 8.], y - 1.);
    }
    for i in 0..s.steps(26, 18, 6) {
        let p = Vec2::from_angle(2.4 * i as f32) * (40. + 20. * odd(i));
        if on(p, half) && !(p.y > 20. && p.x.abs() < 20.) {
            bush(s, p, y - 1., 4. + 3. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-44., -24.), y - 1., 31.5, 1);
}

/// The shrine of Imam Reza, in Mashhad. The dome's real gold, and it's for the eighth imam, and more people come to say hello to
/// him than live in most countries. I wiped my feet. All six.
pub(super) fn reza(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [215., 205.];
    let gold: Colour = [232, 184, 72];
    let pale: Colour = [226, 212, 186];
    flat(s, half, 3., |p| {
        if now {
            mix([222, 214, 200], dust(p), ease(150., 168., p.length()))
        } else {
            dust(p)
        }
    });
    let y = LOW + 3.;
    let c = tone(BRICK, 8);
    // Yards with arches all round and a big blue door in the middle of every side.
    let yards: &[([f32; 4], f32)] = if now {
        &[
            ([-52., 6., 52., 62.], 9.),
            ([54., 4., 62., 50.], 9.),
            ([0., 66., 50., 48.], 10.),
            ([-62., -78., 80., 62.], 10.),
            ([60., -78., 92., 66.], 10.),
        ]
    } else {
        &[([-52., 6., 52., 62.], 9.), ([0., 66., 50., 48.], 10.)]
    };
    for (i, &([x, z, l, w], h)) in yards.iter().enumerate() {
        let (a, b) = (0.5 * l, 0.5 * w);
        s.block(tone(pale, 9), [x, z, l, w], y - 1., y + 0.58);
        let q = [
            Vec2::new(x - a, z - b),
            Vec2::new(x + a, z - b),
            Vec2::new(x + a, z + b),
            Vec2::new(x - a, z + b),
        ];
        for k in 0..4 {
            let (p, r) = (q[k], q[(k + 1) % 4]);
            arcade(
                s,
                tone(c, (i as i32 * 4) % 9),
                p,
                r,
                y,
                h,
                ((r - p).length() / 5.) as usize,
            );
            let d = (r - p).normalize();
            let m = 0.5 * (p + r) + 0.9 * Vec2::new(-d.y, d.x);
            iwan(
                s,
                tone(c, 8),
                m,
                d.y.atan2(d.x),
                [12., 1.7 * h],
                y,
                Some([SKY, INK][k % 2]),
            );
        }
        let pool = [x, z, 9., 9.];
        s.block(pale, pool, y, y + 1.1);
        s.block(SKY, [pool[0], pool[1], 7.6, 7.6], y, y + 1.15);
    }
    // The middle, where he is.
    s.block(tone(c, -2), [2., 4., 46., 58.], y - 1., y + 10.);
    s.block(tone(c, 7), [-4., -4., 17., 17.], y + 9.9, y + 11.);
    let p = Vec2::new(-4., -4.);
    s.post(
        gold,
        p,
        &[(6.6, y + 10.9), (6.6, y + 15.6)],
        s.steps(28, 18, 10),
    );
    s.post(
        INK,
        p,
        &[(6.7, y + 13.), (6.7, y + 14.2), (6.6, y + 14.3)],
        s.steps(28, 18, 10),
    );
    onion(s, gold, p, y + 15.5, 6.3);
    for q in [Vec2::new(-19., -14.), Vec2::new(-22., 26.)] {
        minar(s, gold, q, [y, 40.], 2., gold);
    }
    // Queen Goharshad's mosque is next door, and hers is blue.
    let p = Vec2::new(0., 34.);
    s.block(tone(c, 3), [p.x, p.y, 22., 15.], y - 1., y + 15.);
    s.post(
        SKY,
        p,
        &[(8.4, y + 14.9), (8.4, y + 20.)],
        s.steps(28, 18, 10),
    );
    onion(s, SKY, p, y + 19.9, 8.4);
    for k in [-1., 1.] {
        minar(s, SKY, Vec2::new(14. * k, 42.5), [y, 41.], 2., INK);
    }
    for i in 0..18 {
        let p = [8. + 7. * (i % 3) as f32, -18. + 7. * (i / 3) as f32];
        if i < 15 {
            s.dome_on(tone(c, 12), p, y + 9.8, 2.9, 2.3);
        }
    }
    if now {
        for (x, z) in [
            (-104., -78.),
            (-104., -48.),
            (108., -46.),
            (108., -110.),
            (-30., -112.),
        ] {
            minar(s, tone(pale, -12), Vec2::new(x, z), [y, 46.], 1.9, SKY);
        }
    }
    for i in 0..if now { 30 } else { 60 } {
        let a = TAU * (i as f32 + 0.5) / if now { 30. } else { 60. };
        let p = Vec2::from_angle(a)
            * if now {
                150. + 8. * odd(i)
            } else {
                104. + 46. * odd(i)
            };
        if on(p, half) {
            let c = tone(MUD, (i as i32 * 7) % 21 - 10);
            s.block(
                c,
                [p.x, p.y, 14., 12.],
                y - 1.,
                y + 4. + if now { 9. * odd(i) } else { 2. * odd(i) },
            );
        }
    }
    for (i, &([x, z, l, w], _)) in yards.iter().enumerate() {
        crowd(
            s,
            if now { 46 } else { 30 },
            [x + 9. * (i % 2) as f32, z + 14., 0.7 * l, 0.36 * w],
            y + 0.6,
        );
    }
}

/// The Risbaf mill, in Isfahan. It made thread. Isfahan had so many mills that somebody called it the Manchester of Persia, and
/// it's the only thing they've got in common. That and the chimneys.
pub(super) fn risbaf(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [155., 150.];
    flat(s, half, 3., |p| {
        mix(
            dust(p),
            [132, 148, 92],
            ease(0.1, 0.5, slow(p, 0.06)) * ease(60., 72., p.length()),
        )
    });
    let y = LOW + 3.;
    let c = tone(BRICK, if now { -12 } else { 2 });
    let roof: Colour = if now { [142, 106, 84] } else { [172, 124, 94] };
    // The roof goes up and down, up and down, so that the light comes in by the back door.
    let (w, n) = (116., 12);
    s.block(c, [0., -14., w, 86.], y - 1., y + 7.);
    for i in 0..n {
        let z = -14. - 43. + 86. * (i as f32 + 0.5) / n as f32;
        let d = 86. / n as f32;
        s.ridged(
            tone(roof, (i % 3) * 4),
            [0., z, w - 0.6, d - 0.2],
            y + 6.9,
            2.6,
        );
        for k in 0..if s.near() { 9 } else { 0 } {
            let x = -52. + 13. * k as f32;
            s.block(
                [176, 196, 200],
                [x, z + 0.18 * d, 9., 0.4],
                y + 7.4,
                y + 8.4,
            );
        }
    }
    for k in [-1., 1.] {
        for i in 0..12 {
            let z = -14. - 43. + 86. * (i as f32 + 0.5) / 12.;
            s.light(
                tone(c, -58),
                Vec3::new(k * (0.5 * w + 0.05), y + 1.4, z),
                Vec2::X * k,
                [3.4, 4.4],
                true,
            );
        }
    }
    // The office. It's got two round ends and a clock, so that you'd know how late you were.
    let z = 42.;
    s.block(tone(c, 9), [0., z, 64., 12.], y - 1., y + 10.);
    s.block(tone(c, 16), [0., z, 65., 13.], y + 9.9, y + 10.8);
    for k in [-1., 1.] {
        let p = Vec2::new(32. * k, z);
        s.post(
            tone(c, 9),
            p,
            &[(6., y - 1.), (6., y + 11.5)],
            s.steps(24, 16, 8),
        );
        s.post(
            tone(c, 16),
            p,
            &[(6.5, y + 11.5), (6.5, y + 12.4)],
            s.steps(24, 16, 8),
        );
    }
    for f in 0..2 {
        for i in 0..14 {
            let x = -26. + 4. * i as f32;
            if x.abs() > 5. {
                s.light(
                    tone(c, -66),
                    Vec3::new(x, y + 1.4 + 4.6 * f as f32, z + 6.05),
                    Vec2::Y,
                    [1.9, 3.],
                    true,
                );
            }
        }
    }
    iwan(
        s,
        tone(c, 13),
        Vec2::new(0., z + 7.),
        0.,
        [11., 14.5],
        y,
        Some(SKY),
    );
    s.block(tone(c, 13), [0., z + 6., 6., 4.], y + 14.4, y + 19.);
    s.light(
        [246, 242, 230],
        Vec3::new(0., y + 15.4, z + 8.05),
        Vec2::Y,
        [2.8, 2.8],
        false,
    );
    s.ridged(tone(roof, 6), [0., z + 6., 6.6, 4.6], y + 18.9, 2.2);
    for (x, h) in [(-44., 34.), (30., 30.)] {
        let p = Vec2::new(x, -66.);
        s.block(tone(c, -5), [x, -66., 7., 7.], y - 1., y + 5.);
        s.post(
            tone(c, 3),
            p,
            &[
                (2.5, y + 4.9),
                (1.5, y + h - 2.),
                (2., y + h - 1.6),
                (1.9, y + h),
            ],
            s.steps(16, 12, 7),
        );
        if !now {
            for k in 0..3 {
                let r = 2. + 1.2 * k as f32;
                s.boulder(
                    [206, 202, 198],
                    p + Vec2::new(2.5 * k as f32, 1.),
                    y + h - 5. + 1.2 * k as f32 - r,
                    r,
                );
            }
        }
    }
    s.block(tone(c, -4), [0., 76., 150., 0.8], y - 1., y + 2.6);
    for i in 0..s.steps(34, 24, 8) {
        let p = Vec2::new(-80. + 160. * (0.618 * i as f32).fract(), 58. + 14. * odd(i));
        if p.x.abs() > 9. && on(p, half) {
            bush(s, p, y, 5. + 3. * odd(i), i);
        }
    }
    crowd(s, if now { 7 } else { 44 }, [0., 62., 16., 20.], y);
    for i in 0..if now { 0 } else { 12 } {
        let p = [
            44. + 4. * (i % 4) as f32,
            58. + 3. * (i / 4) as f32,
            3.,
            2.2,
        ];
        s.taper([242, 240, 232], p, y, y + 1.8, [2.8, 2.]);
    }
    bush(s, Vec2::new(-72., 30.), y, 11., 1);
}
