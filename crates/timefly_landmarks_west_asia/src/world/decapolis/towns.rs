//! Towns from when everybody was a Roman. They weren't, really. They just liked the columns.
use super::columns::{column, hall, row, seats};
use super::*;

/// Jerash. It's a square, only it's an egg. There's a hundred and sixty columns round it, and I've been round every one.
pub(super) fn jerash(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 160.];
    let zeus = Vec2::new(-52., 84.);
    let high = move |p: Vec2| {
        let side = ease(146., 112., p.x.abs()) * ease(156., 124., p.y.abs());
        let hill = 9. * ease(62., 30., ((p - zeus) / Vec2::new(1., 0.9)).length());
        LOW + side * (3. + hill)
    };
    let egg = |p: Vec2| (p / Vec2::new(38., 50.)).length();
    let road = |p: Vec2| (p.x - 20. - 0.3 * (-46. - p.y)).abs();
    ground(s, half, [110, 118], high, |p, _, _| {
        if egg(p) < 1. {
            return [208, 192, 160];
        }
        if p.y < -40. && road(p) < 7. {
            return [212, 198, 168];
        }
        mix([186, 162, 122], [156, 156, 98], 0.5 + 0.8 * slow(p, 0.03))
    });
    let y = LOW + 3.;
    for i in 0..7 {
        // The stones go round and round, in rings.
        let t = 1.1 - 0.15 * i as f32;
        let line: Vec<_> = (0..40)
            .map(|i| t * Vec2::from_angle(TAU * i as f32 / 40.) * Vec2::new(38., 50.))
            .collect();
        let c = if i % 2 == 0 {
            [208, 192, 160]
        } else {
            [228, 214, 184]
        };
        s.polygon(c, &line, y - 0.6, y + 0.58 + 0.05 * i as f32);
    }
    let n = s.steps(64, 64, 32);
    let at = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        Vec2::from_angle(a) * Vec2::new(39., 51.)
    };
    let open = |p: Vec2| (p.y < -38. && (p.x - 19.).abs() < 9.) || (p.y > 40. && p.x.abs() < 13.);
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        if open(p) {
            continue;
        }
        let gone = now && odd(i) < 0.16;
        if !gone {
            column(
                s,
                tone(HONEY, (i as i32 * 5) % 13 - 6),
                p,
                [y + 0.5, 6.9],
                0.44,
            );
        }
        if !open(q) && !(now && (gone || odd(i + 1) < 0.16)) {
            span(s, tone(HONEY, 7), 1., [p, q], [y + 7.35, y + 8.1]);
        }
        if !now && s.near() {
            span(
                s,
                [186, 112, 82],
                5.6,
                [1.07 * p, 1.07 * q],
                [y + 8.05, y + 8.5],
            );
        }
    }
    column(
        s,
        tone(HONEY, 12),
        Vec2::ZERO,
        [y + 0.8, if now { 9. } else { 7. }],
        0.5,
    );
    s.block(HONEY, [0., 0., 4., 4.], y - 0.5, y + 0.9);
    // The long street. It goes all the way to the other end, and then that's the end.
    for k in [-1., 1.] {
        let (a, b) = (
            Vec2::new(20. + 7.6 * k, -54.),
            Vec2::new(39. + 7.6 * k, -118.),
        );
        row(s, HONEY, [a, b], s.steps(15, 15, 8), [y, 6.4], 0.4, !now);
    }
    // Zeus. He got the hill.
    s.placed(zeus, -0.3, |s| {
        let y = LOW + 12.;
        let c = tone(HONEY, 6);
        s.block(tone(c, -8), [0., 0., 30., 42.], y - 7., y + 1.6);
        for i in 0..8 {
            let t = i as f32;
            s.block(
                c,
                [0., 21.5 + 0.9 * t, 22., 0.95],
                y - 7.,
                y + 1.4 - 0.6 * t,
            );
        }
        let wall = if now { 8. } else { 12. };
        for (x, z, l, w) in [
            (0., -12., 17., 1.6),
            (-8., 0., 1.6, 25.),
            (8., 0., 1.6, 25.),
        ] {
            s.block(c, [x, z, l, w], y + 1.5, y + 1.6 + wall);
        }
        for k in [-1., 1.] {
            row(
                s,
                c,
                [Vec2::new(12.6 * k, -18.), Vec2::new(12.6 * k, 18.)],
                s.steps(11, 11, 6),
                [y + 1.6, 13.],
                0.7,
                !now,
            );
            row(
                s,
                c,
                [Vec2::new(-12.6, 18. * k), Vec2::new(12.6, 18. * k)],
                s.steps(7, 7, 4),
                [y + 1.6, 13.],
                0.7,
                !now,
            );
        }
        if !now {
            s.placed(Vec2::ZERO, 0.5 * PI, |s| {
                s.ridged([196, 116, 82], [0., 0., 40., 28.], y + 15.9, 6.4)
            });
            let line = [(-14., 0.), (0., 6.2), (14., 0.)].map(Vec2::from);
            s.relief(
                tone(c, 9),
                Vec3::new(0., y + 15.8, 20.06),
                Vec2::Y,
                &line,
                0.14,
            );
        }
    });
    seats(
        s,
        HONEY,
        Vec2::new(-98., 78.),
        PI,
        [11., 33.],
        [high(Vec2::new(-98., 78.)), 13.],
        !now,
    );
    bits(s, HONEY, if now { 70 } else { 0 }, [70., 40., 60., 120.], y);
    crowd(s, if now { 18 } else { 46 }, [0., 0., 56., 70.], y + 0.7);
    crowd(s, if now { 8 } else { 20 }, [29., -84., 12., 50.], y);
    for i in 0..s.steps(26, 18, 7) {
        let p = Vec2::new(64. + 44. * odd(i + 20), -110. + 220. * odd(i + 120));
        bush(s, p, y, 5. + 2. * odd(i), i);
    }
    bush(s, Vec2::new(-108., -20.), y, 31.5, 1);
}

/// Gadara. The stones are black here, so they put white ones next to them. Somebody was sick of beige.
pub(super) fn gadara(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 130.];
    let high = move |p: Vec2| {
        let side = ease(116., 90., p.x.abs()) * ease(126., 100., p.y.abs());
        LOW + side
            * (4. + 6. * ease(-27., -23., p.x) + 0.3 * slow(p, 0.06) * ease(40., 60., p.length()))
    };
    ground(s, half, [110, 116], high, |p, _, steep| {
        if steep > 0.6 {
            return [122, 112, 102];
        }
        if p.x < -27. && p.x > -37. {
            return [146, 138, 128];
        }
        if p.x > -24. && p.x < 34. && p.y > -52. && p.y < 12. {
            let tile = (0.5 * p.x).sin() * (0.5 * p.y).sin() > 0.;
            return if tile {
                [226, 216, 196]
            } else {
                [212, 198, 176]
            };
        }
        mix([166, 158, 102], [186, 166, 126], 0.5 + 0.8 * slow(p, 0.04))
    });
    let y = LOW + 10.;
    // Shops, under the floor. You could buy a pot with somebody praying on your head.
    for i in 0..12 {
        let z = -50. + 5.6 * i as f32;
        s.block(
            tone(HONEY, (i % 3) * 5 - 5),
            [-25.4, z, 4.4, 5.62],
            y - 6.6,
            y + 0.2,
        );
        s.light(
            SHADE,
            Vec3::new(-27.64, y - 6., z),
            -Vec2::X,
            [3.4, 4.6],
            false,
        );
    }
    // The church with eight sides inside, and none of them pointing at anything.
    let c = Vec2::new(4., -22.);
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let p = c + 8.4 * Vec2::from_angle(a);
        column(s, tone(BASALT, 5), p, [y + 0.6, 6.4], 0.42);
        if !now {
            let q = c + 8.4 * Vec2::from_angle(a + TAU / 8.);
            span(s, HONEY, 1., [p, q], [y + 6.9, y + 7.8]);
        }
    }
    s.block([222, 212, 192], [c.x, c.y, 24., 24.], y - 0.5, y + 0.62);
    if now {
        for (x, z, l, w) in [
            (4., -35., 27., 1.2),
            (-9.5, -22., 1.2, 27.),
            (17.5, -22., 1.2, 27.),
        ] {
            s.broken(tone(BASALT, 9), [x, z, l, w], y - 0.5, 1.9);
        }
    } else {
        for (x, z, l, w) in [
            (4., -35., 27., 1.2),
            (-9.5, -22., 1.2, 27.),
            (17.5, -22., 1.2, 27.),
        ] {
            s.block(tone(BASALT, 14), [x, z, l, w], y - 0.5, y + 6.);
        }
        s.post([186, 112, 82], c, &[(13.6, y + 6.), (8.6, y + 7.8)], 8);
        s.post([186, 112, 82], c, &[(9.4, y + 8.6), (0., y + 13.)], 8);
        s.post(HONEY, c, &[(8.6, y + 7.6), (8.6, y + 8.7)], 8);
    }
    for (z, n) in [(-5., 9), (8., 9)] {
        let c = if z < 0. { BASALT } else { HONEY };
        row(
            s,
            c,
            [Vec2::new(-16., z), Vec2::new(28., z)],
            n,
            [y, 5.6],
            0.38,
            !now,
        );
    }
    // The theatre, and it's all black. It must've been like sitting on a stove.
    seats(
        s,
        tone(BASALT, 6),
        Vec2::new(2., 62.),
        0.5 * PI,
        [9., 27.],
        [y - 2., 12.],
        !now,
    );
    if now {
        // Houses from later on. They made them out of the old town, so they're the newest and the oldest.
        for i in 0..9 {
            let p = Vec2::new(52. + 13. * (i % 3) as f32, -40. + 15. * (i / 3) as f32);
            let c = if i % 2 == 0 { tone(BASALT, 12) } else { HONEY };
            let h = 4. + 2. * odd(i);
            s.block(c, [p.x, p.y, 10.5, 11.], y - 2., y + h);
            s.block(
                [206, 192, 162],
                [p.x, p.y, 9.6, 10.],
                y + h - 0.1,
                y + h + 0.1,
            );
            s.light(
                SHADE,
                Vec3::new(p.x, y, p.y + 5.54),
                Vec2::Y,
                [1.6, 2.6],
                true,
            );
        }
        bits(s, BASALT, 60, [-60., 10., 50., 130.], LOW + 4.);
    } else {
        for i in 0..12 {
            let p = Vec2::new(50. + 14. * (i % 3) as f32, -50. + 17. * (i / 3) as f32);
            let c = if i % 2 == 0 { tone(BASALT, 12) } else { HONEY };
            s.block(c, [p.x, p.y, 11., 12.], y - 2., y + 4.4);
            s.ridged([186, 112, 82], [p.x, p.y, 12., 13.], y + 4.35, 2.2);
        }
    }
    crowd(s, if now { 12 } else { 26 }, [4., 2., 44., 10.], y);
    crowd(s, if now { 5 } else { 18 }, [-32., -20., 8., 60.], LOW + 4.);
    for i in 0..s.steps(36, 24, 8) {
        let p = Vec2::new(-92. + 48. * odd(i + 20), -96. + 190. * odd(i + 120));
        bush(s, p, high(p), 4.6 + 1.8 * odd(i), i);
    }
    let p = Vec2::new(70., 74.);
    bush(s, p, high(p), 16., 1);
}

/// Pella. There's a church at the bottom and a hill at the back, and the hill's the rest of the town, from before.
pub(super) fn pella(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 120.];
    let high = move |p: Vec2| {
        let side = ease(126., 96., p.x.abs()) * ease(116., 88., p.y.abs());
        let tell = 21. * ease(-34., -74., p.y + 0.05 * p.x.abs());
        LOW + side * (3.6 + tell + 0.3 * slow(p, 0.05) * ease(34., 50., p.length()))
    };
    let brook = |x: f32| Vec2::new(x, 54. + 6. * (0.05 * x).sin());
    ground(s, half, [110, 100], high, |p, _, _| {
        let grass = mix([122, 152, 76], [172, 162, 102], 0.5 + 0.8 * slow(p, 0.04));
        mix(
            [196, 172, 132],
            grass,
            ease(20., 40., (p - Vec2::new(0., -4.)).length()),
        )
    });
    let y = LOW + 3.6;
    let c = HONEY;
    for i in 0..s.steps(24, 24, 12) {
        let w = 192. / s.steps(24, 24, 12) as f32;
        let (p, q) = (brook(w * i as f32 - 96.), brook(w * (i + 1) as f32 - 96.));
        span(
            s,
            [112, 156, 158],
            4.,
            [p, q],
            [LOW, high(0.5 * (p + q)) + 0.45],
        );
    }
    s.block([222, 208, 182], [0., -10., 54., 27.], y - 1., y + 1.2);
    for i in 0..9 {
        // Steps, ever so many, and only up to a church.
        let t = i as f32;
        s.block(
            tone(c, 7),
            [-28. - 0.8 * t, -8., 0.84, 18.],
            y - 1.,
            y + 1.1 - 0.06 * t,
        );
    }
    for z in [-16., -4.] {
        row(
            s,
            c,
            [Vec2::new(-16., z), Vec2::new(20., z)],
            9,
            [y + 1.2, 6.4],
            0.42,
            !now,
        );
    }
    row(
        s,
        c,
        [Vec2::new(-22., -18.), Vec2::new(-22., -2.)],
        4,
        [y + 1.2, 6.4],
        0.42,
        true,
    );
    if now {
        for (x, z, l, w) in [(2., -23., 48., 1.4), (2., 3., 48., 1.4)] {
            s.broken(c, [x, z, l, w], y, 2.6);
        }
        s.ring(c, Vec2::new(25., -10.), [4., 5.3], y, y + 3.4);
        bits(s, c, 60, [10., 24., 90., 24.], y);
        for i in 0..16 {
            let p = Vec2::new(-50. + 90. * odd(i + 4), 36. + 12. * odd(i + 34));
            beast(s, SHEEP, p, 6. * odd(i), high(p));
        }
    } else {
        s.placed(Vec2::new(2., -10.), 1.5 * PI, |s| {
            s.placed(Vec2::ZERO, 0., |s| {
                for k in [-1., 1.] {
                    s.block(c, [13. * k, 0., 1.4, 48.], y, y + 6.6);
                }
                s.block(c, [0., -24., 27., 1.4], y, y + 9.);
                s.placed(Vec2::ZERO, 0.5 * PI, |s| {
                    s.ridged([190, 112, 80], [0., 0., 49., 14.], y + 9.4, 4.)
                });
                for k in [-1., 1.] {
                    s.block([176, 102, 74], [10. * k, 0., 7.4, 49.], y + 6.5, y + 7.2);
                }
            });
        });
        for i in 0..14 {
            let p = Vec2::new(
                -70. + 20. * (i % 7) as f32 + 4. * odd(i),
                22. + 15. * (i / 7) as f32,
            );
            s.block(
                tone(c, (i as i32 * 5) % 15 - 7),
                [p.x, p.y, 13., 11.],
                y - 1.,
                y + 3.6 + odd(i),
            );
            s.light(
                SHADE,
                Vec3::new(p.x - 2., y, p.y + 5.54),
                Vec2::Y,
                [1.5, 2.4],
                false,
            );
            s.light(
                SHADE,
                Vec3::new(p.x + 2.6, y + 1.4, p.y + 5.54),
                Vec2::Y,
                [0.8, 1.],
                false,
            );
        }
    }
    crowd(s, if now { 7 } else { 30 }, [-38., -6., 14., 26.], y);
    for i in 0..s.steps(44, 30, 10) {
        let p = Vec2::new(-98. + 196. * odd(i + 20), 62. + 24. * odd(i + 120));
        bush(s, p, high(p), 4.6 + 2. * odd(i), i);
    }
    let p = Vec2::new(54., -66.);
    bush(s, p, high(p), 11., 1);
}

/// A sheep.
const SHEEP: Beast = Beast {
    coat: [226, 216, 196],
    size: [0.95, 0.62, 0.42],
    horns: 0.,
};

/// Abila. The church is made of white stones and black stones. They ran out of one, or they ran out of the other.
pub(super) fn abila(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 110.];
    let high = move |p: Vec2| {
        let side = ease(106., 66., p.x.abs()) * ease(106., 64., p.y.abs());
        LOW + side * (9. + 0.5 * slow(p, 0.05) * ease(30., 50., p.length()))
    };
    ground(s, half, [90, 90], high, |p, _, _| {
        let row = (0.07 * (p.x + 0.4 * p.y)).sin() > 0.3 && p.length() > 52.;
        let grass = mix([146, 156, 86], [186, 166, 116], 0.5 + 0.8 * slow(p, 0.04));
        if row { [156, 126, 92] } else { grass }
    });
    let y = LOW + 9.;
    s.block([216, 204, 180], [0., 0., 42., 25.], y - 2., y + 0.7);
    for z in [-5., 5.] {
        for i in 0..12 {
            let p = Vec2::new(-16.5 + 3. * i as f32, z);
            let c = if (i + usize::from(z > 0.)) % 2 == 0 {
                tone(HONEY, 14)
            } else {
                BASALT
            };
            let bit = odd(i + 2 * (z + 10.) as usize);
            if !now || bit > 0.45 {
                column(s, c, p, [y + 0.6, 5.6], 0.4);
            } else {
                s.post(c, p, &[(0.4, y + 0.5), (0.4, y + 1.4 + 2. * bit)], 8);
            }
        }
        if !now {
            span(
                s,
                HONEY,
                1.,
                [Vec2::new(-17., z), Vec2::new(17., z)],
                [y + 6.15, y + 7.],
            );
        }
    }
    row(
        s,
        tone(HONEY, 14),
        [Vec2::new(-24.6, -8.), Vec2::new(-24.6, 8.)],
        4,
        [y, 5.4],
        0.4,
        !now,
    );
    for k in [-1., 0., 1.] {
        let p = Vec2::new(21., 7. * k);
        let h = if now { 1.9 } else { 6. };
        let r = if k == 0. { 3.6 } else { 2.5 };
        s.ring(tone(BASALT, 12), p, [r - 0.9, r], y - 1., y + h);
        if !now {
            s.dome_on(HONEY, p.to_array(), y + h - 0.1, r, r);
        }
    }
    if now {
        for (x, z, l, w) in [
            (0., -12.6, 42., 1.2),
            (0., 12.6, 42., 1.2),
            (-21., 0., 1.2, 25.),
        ] {
            s.broken(tone(BASALT, 9), [x, z, l, w], y - 1., 2.2);
        }
        bits(s, BASALT, 50, [0., 34., 90., 30.], y);
        bits(s, HONEY, 40, [0., -34., 80., 26.], y);
    } else {
        for (x, z, l, w) in [
            (0., -12.6, 42., 1.2),
            (0., 12.6, 42., 1.2),
            (-21., 0., 1.2, 25.),
        ] {
            s.block(tone(HONEY, -6), [x, z, l, w], y - 1., y + 5.6);
        }
        for k in [-1., 1.] {
            s.block([178, 104, 76], [0., 8.6 * k, 43., 9.4], y + 6.9, y + 7.5);
        }
        s.ridged([190, 112, 80], [0., 0., 43., 9.4], y + 8., 3.);
        s.block(HONEY, [0., 0., 42., 8.], y + 7., y + 8.1);
        for z in [-7., 0., 7.] {
            s.light(
                SHADE,
                Vec3::new(-21.64, y + 0.1, z),
                -Vec2::X,
                [2.2, 4.],
                false,
            );
        }
    }
    crowd(s, if now { 9 } else { 26 }, [-34., 0., 16., 30.], y);
    for i in 0..s.steps(40, 26, 9) {
        let p = Vec2::from_angle(2.4 * i as f32) * (50. + 20. * odd(i));
        bush(s, p, high(p), 4. + 1.6 * odd(i), i);
    }
    let p = Vec2::new(36., -40.);
    bush(s, p, high(p), 15., 1);
    if now {
        for i in 0..14 {
            let p = Vec2::new(30. + 26. * odd(i), 20. + 30. * odd(i + 50));
            beast(s, SHEEP, p, 6. * odd(i), high(p));
        }
    } else {
        s.placed(Vec2::new(-46., 40.), 0.4, |s| {
            hall(s, HONEY, [13., 20.], [y - 1., 7.], [186, 112, 82])
        });
    }
}
