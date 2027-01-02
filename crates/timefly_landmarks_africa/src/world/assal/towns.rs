//! Places with a lot of people in, making something, or waiting for something.
use super::*;

/// Glidji. Once a year a man goes into the wood by himself, and he comes out with a stone. If it's white then it's going
/// to be a good year. Everybody holds their breath.
pub(super) fn glidji(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 78.];
    let high = |p: Vec2| LOW + 0.5 + 0.4 * slow(p, 0.06) * ease(28., 40., p.length());
    ground(s, half, [68, 62], high, |p, _, _| {
        if p.y > -30. && p.length() < 38. {
            return [222, 176, 126];
        }
        mix([112, 136, 70], [142, 146, 82], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 0.5;
    // The wood you can't go in. He can, because he's the priest. I went over the top.
    for i in 0..s.steps(44, 30, 14) {
        let p = Vec2::new(-48. + 96. * odd(i), -34. - 22. * odd(i + 60));
        if p.x.abs() < 3.5 && p.y > -44. {
            continue;
        }
        bush(s, p, high(p), 9. + 5. * odd(i), i);
    }
    let p = Vec2::new(-14., -42.);
    bush(s, p, high(p), 21., 2);
    for i in 0..s.steps(56, 30, 12) {
        let x = -45. + 90. * i as f32 / (s.steps(56, 30, 12) - 1) as f32;
        if x.abs() > 2.4 {
            s.post(
                [156, 126, 86],
                Vec2::new(x, -29.),
                &[(0.14, y - 0.3), (0.12, y + 2.2)],
                5,
            );
        }
    }
    s.block([236, 232, 222], [0., -29., 6., 0.16], y + 2.3, y + 3.);
    for x in [-2.9, 2.9] {
        s.post(
            OAK,
            Vec2::new(x, -29.),
            &[(0.16, y - 0.3), (0.14, y + 3.3)],
            6,
        );
    }
    // And that's it. Everybody's in white with a cloth round, and nobody's got a top on.
    if s.near() {
        s.figure(WHITE, Vec2::new(0., -20.), y, 1.75);
        s.block([236, 236, 230], [0., -20., 0.5, 0.36], y + 2.05, y + 2.4);
        for i in 0..90 {
            let a = 0.16 + (PI - 0.32) * ((i % 30) as f32 + 0.5 * (i / 30) as f32) / 30.;
            let r = 13. + 2.2 * (i / 30) as f32 + 0.6 * odd(i);
            let v = Vec2::new(0., -17.) + r * Vec2::from_angle(a);
            s.figure(
                if i % 5 == 0 {
                    [212, 226, 236]
                } else {
                    [240, 238, 230]
                },
                v,
                y,
                1.6 + 0.1 * odd(i),
            );
        }
    }
    for i in 0..3 {
        let p = Vec2::new(-9. + 2. * i as f32, -22.);
        s.post(
            [142, 96, 66],
            p,
            &[(0.36, y - 0.1), (0.44, y + 1.), (0.3, y + 1.3)],
            9,
        );
    }
    for i in 0..9 {
        let a = 0.1 + 0.37 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(54., 48.);
        let lo = high(p);
        let (wall, roof): (Colour, Colour) = if now {
            (
                [[226, 206, 166], [176, 202, 206], [216, 166, 136]][i % 3],
                TIN,
            )
        } else {
            ([196, 146, 106], THATCH)
        };
        s.placed(p, a - 0.5 * PI, |s| {
            s.block(wall, [0., 0., 9., 6.], lo - 0.6, lo + 2.9);
            s.ridged(
                roof,
                [0., 0., 10.4, 7.4],
                lo + 2.8,
                if now { 1.7 } else { 3.1 },
            );
            s.block(DARK, [0., -3.03, 1.1, 0.1], lo, lo + 2.1);
        });
        if i % 2 == 0 {
            let q = p * 1.16;
            palm(s, q, high(q), 9. + 2. * odd(i));
        }
    }
}

/// Bassar. They made iron here, in chimneys made of mud, and it went on for two thousand years. And then somebody came
/// with a boat full of cheap hoes.
pub(super) fn bassar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 96.];
    let high = |p: Vec2| {
        let q = p - Vec2::new(44., -34.);
        let heap = 4.2 * ease(21., 5., (q / Vec2::new(1.5, 1.)).length());
        let more = 3. * ease(15., 4., (p - Vec2::new(-50., 22.)).length());
        LOW + 0.5 + heap + more + 0.5 * slow(p, 0.06)
    };
    ground(s, half, [104, 92], high, |p, y, _| {
        if y > LOW + 1.5 {
            return mix([82, 72, 70], [122, 92, 82], 0.5 + 0.9 * slow(p, 0.2));
        }
        if !now && p.length() < 34. {
            return [176, 116, 82];
        }
        mix([146, 142, 76], [176, 126, 82], 0.5 + 0.8 * slow(p, 0.05))
    });
    for i in 0..9 {
        let p = Vec2::new(
            -28. + 14. * (i % 5) as f32,
            if i < 5 { -12. } else { 8. } + 4. * odd(i),
        );
        let y = high(p);
        let broken = now && odd(i + 2) < 0.6;
        let h = if broken { 1.4 + odd(i) } else { 4.1 };
        let c = tone([176, 112, 82], (i % 3) as i32 * 7 - 7);
        let wide = |t: f32| 1.35 - 0.62 * t;
        s.post(
            c,
            p,
            &[
                (wide(0.), y - 0.4),
                (wide(0.5 * h / 4.1), y + 0.5 * h),
                (wide(h / 4.1), y + h),
            ],
            s.steps(13, 10, 7),
        );
        let r = wide(h / 4.1) * 0.7;
        s.post(DARK, p, &[(r, y + h - 0.02), (r, y + h + 0.06)], 9);
        for k in 0..s.steps(6, 4, 0) {
            // Little holes all round the bottom, so it can breathe.
            let v = Vec2::from_angle(1.05 * k as f32 + 0.5) * 1.34;
            let q = p + v;
            s.boulder(DARK, q, y + 0.05, 0.26);
        }
        if !now {
            s.post([232, 132, 52], p, &[(0.42, y + h), (0., y + h + 0.8)], 7);
            let v = p + Vec2::new(1.9, 1.);
            folk(s, &[(v.x, v.y)], y);
            s.boulder([112, 62, 52], p + Vec2::new(-2., 1.), y - 0.1, 0.7);
        }
    }
    if now {
        folk(s, &[(2., 18.), (3.6, 18.6)], high(Vec2::new(3., 18.)));
    } else {
        for i in 0..10 {
            let p = Vec2::from_angle(1.3 + 0.3 * i as f32) * Vec2::new(62., 54.);
            hut(s, p, high(p), 2.8 + 0.5 * odd(i));
        }
        folk(
            s,
            &[(36., -14.), (30., -10.), (-38., 14.), (-36., 15.)],
            high(Vec2::new(30., -12.)),
        );
    }
    wood(s, half, if now { 130 } else { 50 }, 9., high, |p| {
        p.length() < 40. || high(p) > LOW + 1.6 || (!now && p.y > 20.)
    });
    let p = Vec2::new(-66., -30.);
    bush(s, p, high(p), 14., 1);
}

/// Djibouti's station. The train went from here all the way up to Ethiopia, and it took two days, and sometimes a goat
/// was the one driving. I think it was a goat.
pub(super) fn station(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = LOW;
    let train = phase == "trains";
    s.block([206, 186, 156], [0., 0., 66., 34.], -0.6, y);
    let c: Colour = if train {
        [240, 226, 196]
    } else {
        [232, 206, 162]
    };
    let roof: Colour = if train { [186, 96, 72] } else { [166, 106, 86] };
    for (x, l, w, h) in [
        (0., 20., 11., 8.2),
        (-22., 9., 11.5, 7.),
        (22., 9., 11.5, 7.),
    ] {
        s.block(c, [x, -4., l, w], y - 0.5, y + h);
        s.block(
            tone(c, 10),
            [x, -4., l + 0.7, w + 0.7],
            y + h - 0.1,
            y + h + 0.5,
        );
        s.taper(
            roof,
            [x, -4., l + 1.2, w + 1.2],
            y + h + 0.45,
            y + h + 3.2,
            [l - 7., 0.4],
        );
    }
    for x in [-13.9, 13.9] {
        s.block(c, [x, -4.5, 7.4, 8.], y - 0.5, y + 4.6);
        s.block(roof, [x, -4.5, 7.6, 8.6], y + 4.5, y + 4.9);
    }
    // Arches along the front, so you can miss your train in the shade.
    for i in 0..=14 {
        let x = -26.6 + 3.8 * i as f32;
        s.block(tone(c, 12), [x, 5.6, 0.55, 0.55], y - 0.3, y + 3.5);
    }
    s.block(tone(c, 12), [0., 5.6, 53.8, 0.6], y + 3.4, y + 4.2);
    s.block(tone(roof, 10), [0., 3.7, 54.6, 4.8], y + 4.15, y + 4.45);
    for i in 0..14 {
        let x = -24.7 + 3.8 * i as f32;
        let z = if (-10.5..10.5).contains(&x) || x.abs() > 17.4 {
            1.83
        } else {
            -0.47
        };
        s.block([96, 116, 112], [x, z, 1.3, 0.1], y, y + 2.7);
        if x.abs() < 10. && s.near() {
            s.block([96, 116, 112], [x, 1.58, 1., 0.12], y + 5.2, y + 7.2);
        }
    }
    let face: Vec<Vec2> = (0..12)
        .map(|i| 0.8 * Vec2::from_angle(TAU * i as f32 / 12.))
        .collect();
    s.block(c, [0., 1.5, 3.4, 0.9], y + 8.5, y + 11.4);
    s.crest(
        [246, 244, 236],
        Vec3::new(0., y + 10.1, 1.99),
        Vec2::Y,
        &face,
        0.14,
    );
    s.block([52, 50, 50], [0., 2.1, 0.1, 0.1], y + 10.1, y + 10.7);
    // The rails go round the back.
    s.block([146, 126, 106], [0., -13.6, 65., 4.6], y - 0.2, y + 0.06);
    for z in [-14.1, -13.1] {
        s.block([112, 92, 80], [0., z, 65., 0.1], y, y + 0.2);
    }
    if train {
        for i in 0..3 {
            let x = -16. + 13. * i as f32;
            s.block([196, 176, 126], [x, -13.6, 12., 2.6], y + 0.8, y + 3.4);
            s.block([72, 68, 66], [x, -13.6, 11., 2.1], y + 0.2, y + 0.9);
            s.block([156, 146, 126], [x, -13.6, 12.3, 2.9], y + 3.35, y + 3.7);
            for k in 0..s.steps(6, 6, 0) {
                for z in [-14.94, -12.26] {
                    s.block(
                        DARK,
                        [x - 4.6 + 1.85 * k as f32, z, 1., 0.1],
                        y + 1.9,
                        y + 2.9,
                    );
                }
            }
        }
        let front = 23.;
        s.block([62, 60, 60], [front, -13.6, 9., 2.], y + 0.3, y + 1.2);
        s.beam(
            [62, 66, 64],
            Vec3::new(front - 2., y + 2.1, -13.6),
            Vec3::new(front + 4.4, y + 2.1, -13.6),
            1.5,
        );
        s.block(
            [72, 92, 80],
            [front - 3.2, -13.6, 2.6, 2.5],
            y + 1.,
            y + 3.6,
        );
        s.post(
            [52, 50, 50],
            Vec2::new(front + 3.4, -13.6),
            &[(0.24, y + 2.7), (0.34, y + 3.9)],
            8,
        );
        let all: Vec<_> = (0..16)
            .map(|i| (-22. + 2.9 * i as f32, 7.2 + 6. * odd(i)))
            .collect();
        folk(s, &all, y);
    } else {
        folk(s, &[(4., 10.), (-12., 9.), (-11., 9.6)], y);
        for x in [-28., -14., 14., 28.] {
            s.post(
                [92, 66, 50],
                Vec2::new(x, 14.),
                &[(0.2, y - 0.2), (0.14, y + 3.)],
                6,
            );
            s.post(
                [112, 142, 76],
                Vec2::new(x, 14.),
                &[
                    (0.4, y + 2.6),
                    (2.2, y + 3.6),
                    (1.3, y + 4.8),
                    (0., y + 5.2),
                ],
                9,
            );
        }
    }
}
