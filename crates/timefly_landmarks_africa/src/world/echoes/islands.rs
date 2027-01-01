//! Two islands you've got to be polite to, and a wood where everybody sings.
use super::*;

/// A bit higher than everybody else's, because there's sea under it.
const LOW: f32 = 1.14;
const SEA: Colour = [72, 142, 162];
const SHALLOW: Colour = [122, 196, 192];
const SAND: Colour = [242, 230, 196];

/// A baobab from up there: a grey bottle with its hair standing up.
fn baobab(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c: Colour = [172, 152, 138];
    s.post(
        c,
        p,
        &[
            (0.13 * h, lo - 0.8),
            (0.14 * h, lo + 0.4 * h),
            (0.06 * h, lo + 0.8 * h),
        ],
        8,
    );
    for k in 0..s.steps(5, 4, 2) {
        let v = Vec2::from_angle(1.3 * k as f32 + p.x) * 0.24 * h;
        let top = Vec3::new(
            p.x + v.x,
            lo + (0.92 + 0.02 * (k % 3) as f32) * h,
            p.y + v.y,
        );
        s.rod(c, Vec3::new(p.x, lo + 0.76 * h, p.y), top, 0.03 * h);
        s.boulder([112, 142, 76], p + v, lo + 0.86 * h, 0.13 * h);
    }
}

/// Nosy Lonjo. It's in the middle of the bay, and the beach at `+z` is where you'd say hello from.
pub(super) fn lonjo(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let shore = |p: Vec2| 86. + 5. * (0.05 * p.x).sin() - p.y;
    let high = |p: Vec2| {
        let q = p - Vec2::new(0., -22.);
        let a = q.y.atan2(q.x);
        let r = q.length() * (1. + 0.07 * (3. * a + 0.6).sin() + 0.03 * (7. * a).sin());
        let cone = 66. * ease(66., 3., r).powf(1.5);
        let head = 5. * ease(14., 9., (q - Vec2::new(-20., 6.)).length());
        let skirt = 1.6 * ease(70., 62., r);
        LOW - 0.5 + cone + head + skirt + 2.6 * ease(1., -12., shore(p)) + 0.1 * slow(p, 0.06)
    };
    ground(s, [122., 124.], [136, 138], high, |p, y, steep| {
        if y < LOW + 0.2 {
            let near =
                ease(84., 66., (p - Vec2::new(0., -22.)).length()).max(ease(16., 2., shore(p)));
            mix(SEA, SHALLOW, near)
        } else if y < LOW + 1.4 || shore(p) < 2. {
            SAND
        } else if y > LOW + 17. + 3. * slow(p, 0.11) + 2. * (0.3 * p.x).sin()
            && y < LOW + 62.
            && steep > 0.4
        {
            mix([206, 198, 176], [182, 172, 150], 0.5 + 0.8 * slow(p, 0.16))
        } else {
            mix([104, 132, 72], [132, 146, 82], 0.5 + 0.8 * slow(p, 0.1))
        }
    });
    let n = s.steps(90, 54, 22);
    for i in 0..n {
        let q = Vec2::from_angle(2.4 * i as f32) * (12. + 50. * (i as f32 / n as f32).sqrt());
        let p = q + Vec2::new(0., -22.);
        if i % 9 == 4 {
            baobab(s, p, high(p), 7. + 3. * odd(i));
        } else {
            bush(s, p, high(p), 3.2 + 1.6 * odd(i + 7), i);
        }
    }
    for i in 0..s.steps(24, 14, 6) {
        // Mangroves. They don't mind wet feet.
        let p = Vec2::from_angle(0.4 + 0.1 * i as f32) * 66. + Vec2::new(0., -22.);
        bush(s, p, LOW - 0.6, 2.6, i);
    }
    if s.near() {
        for i in 0..26 {
            let p = Vec2::from_angle(2.4 * i as f32) * (20. + 1.6 * i as f32) + Vec2::new(0., -22.);
            let v = LOW + 34. + 20. * odd(i);
            let c: Colour = [72, 52, 42];
            for d in [-1., 1.] {
                s.rod(
                    c,
                    Vec3::new(p.x, v, p.y),
                    Vec3::new(p.x + 0.9 * d, v + 0.4, p.y),
                    0.1,
                );
            }
        }
    }
    match phase {
        "hiding" => {
            for i in 0..9 {
                canoe(
                    s,
                    Vec2::new(-34. + 8. * i as f32, 48. + 3. * odd(i)),
                    1.4 + 0.3 * odd(i),
                    LOW - 0.3,
                );
            }
            for i in 0..18 {
                let p = Vec2::from_angle(1.57 + 0.06 * (i as f32 - 9.))
                    * (44. - 1.6 * (i % 6) as f32)
                    + Vec2::new(0., -22.);
                folk(s, &[(p.x, p.y)], high(p));
            }
        }
        "today" => {
            // They're going home, and they're doing it backwards. You don't turn your back on your grandad.
            for i in 0..11 {
                let p = Vec2::new(-15. + 3. * i as f32, 80. + 1.4 * (i % 3) as f32);
                folk(s, &[(p.x, p.y)], LOW - 0.9);
            }
            let p = Vec2::new(20., 98.);
            s.block(
                [206, 182, 132],
                [p.x, p.y, 3., 2.],
                high(p) - 0.1,
                high(p) + 0.1,
            );
            for d in [-0.8, 0.8] {
                s.post(
                    WHITE,
                    Vec2::new(p.x + d, p.y),
                    &[(0.4, high(p)), (0.5, high(p) + 0.3)],
                    8,
                );
            }
        }
        _ => {}
    }
    for i in 0..8 {
        let p = Vec2::new(-84. + 24. * i as f32, 104.);
        if p.x.abs() < 70. {
            bush(s, p, high(p), 4., i);
        }
    }
}

/// Nosy Iranja: a big island and a small one, and a bit of sand so they can hold hands.
pub(super) fn iranja(s: &mut Site) {
    let light = s.phase != Some("turtles");
    let big = |p: Vec2| {
        ease(
            46.,
            30.,
            (p - Vec2::new(-62., -20.)).length() + 4. * (3. * (p.y + 20.).atan2(p.x + 62.)).sin(),
        )
    };
    let small = |p: Vec2| {
        ease(
            27.,
            15.,
            (p - Vec2::new(84., 16.)).length() + 2. * (0.3 * p.y).sin(),
        )
    };
    let bar = |p: Vec2| {
        let z = -6. + 14. * (0.035 * (p.x + 10.)).sin();
        ease(13., 4., (p.y - z).abs()) * ease(-50., -36., p.x) * ease(84., 72., p.x)
    };
    let high = |p: Vec2| {
        let (b, k) = (big(p), small(p));
        LOW - 0.5
            + 1.9 * b.max(k).max(0.8 * bar(p))
            + 17. * ease(0.55, 1., b) * ease(44., 8., (p - Vec2::new(-66., -26.)).length())
            + 6. * ease(0.6, 1., k) * ease(26., 6., (p - Vec2::new(84., 16.)).length())
    };
    ground(s, [124., 96.], [132, 102], high, |p, y, _| {
        if y < LOW + 0.15 {
            let d = big(p)
                .max(small(p))
                .max(ease(48., 12., (p.y + 4.).abs()) * ease(110., 80., p.x.abs()));
            mix(SEA, SHALLOW, d)
        } else if y < LOW + 2.6 {
            SAND
        } else {
            mix([112, 146, 76], [146, 142, 86], 0.5 + 0.8 * slow(p, 0.08))
        }
    });
    for i in 0..s.steps(70, 44, 18) {
        let p = Vec2::new(-62., -22.) + Vec2::from_angle(2.4 * i as f32) * 3.5 * (i as f32).sqrt();
        if (p - Vec2::new(-66., -26.)).length() > 6. && high(p) > LOW + 2.6 && p.y < 6. {
            if i % 4 == 0 {
                palm(s, p, high(p), 7. + 2. * odd(i))
            } else {
                bush(s, p, high(p), 4.4, i)
            }
        }
    }
    for i in 0..s.steps(16, 11, 5) {
        let p = Vec2::new(84., 14.) + Vec2::from_angle(2.4 * i as f32) * 3.2 * (i as f32).sqrt();
        bush(s, p, high(p), 4.2, i);
    }
    let at = |x: f32, z: f32| high(Vec2::new(x, z));
    let c: Colour = [86, 112, 82];
    for i in 0..if light { 2 } else { 9 } {
        let x = -24. + 9.4 * i as f32;
        let z = -6. + 14. * (0.035 * (x + 10.)).sin() + 3. * odd(i) - 1.5;
        let y = at(x, z);
        s.placed(Vec2::new(x, z), 1.2 + 0.7 * odd(i), |s| {
            s.post(
                c,
                Vec2::ZERO,
                &[(1.1, y - 0.1), (0.9, y + 0.5), (0., y + 0.8)],
                9,
            );
            if s.near() {
                s.block(tone(c, 20), [1.4, 0., 0.7, 0.5], y + 0.05, y + 0.5);
                for d in [-1., 1.] {
                    s.rod(
                        tone(c, 20),
                        Vec3::new(0.6, y + 0.2, 0.6 * d),
                        Vec3::new(0.2, y + 0.05, 2. * d),
                        0.16,
                    );
                }
                for k in 0..9 {
                    // She's left a track like a very small tractor.
                    s.block(
                        tone(SAND, -24),
                        [-2. - 0.9 * k as f32, 0., 0.36, 2.2],
                        y - 0.5,
                        y + 0.06,
                    );
                }
            }
        });
    }
    if light {
        let p = Vec2::new(-66., -26.);
        let y = high(p);
        s.post(WHITE, p, &[(1.9, y - 0.6), (1.5, y + 11.)], 10);
        s.post([52, 50, 52], p, &[(1.5, y + 10.9), (1.2, y + 17.)], 10);
        s.post([52, 50, 52], p, &[(1.9, y + 16.9), (1.9, y + 17.3)], 10);
        s.post([236, 226, 162], p, &[(0.9, y + 17.2), (0.9, y + 18.8)], 8);
        s.post([52, 50, 52], p, &[(1.3, y + 18.7), (0., y + 20.)], 8);
        folk(s, &[(-62., -22.)], at(-62., -22.));
        for (i, (x, z)) in [(-44., 14.), (-52., 20.), (-60., 18.)]
            .into_iter()
            .enumerate()
        {
            let y = at(x, z);
            s.block([186, 158, 112], [x, z, 5., 4.], y - 0.6, y + 2.4);
            s.ridged(THATCH, [x, z, 6.4, 5.4], y + 2.3, 2.);
            folk(s, &[(x + 4., z + 1. + 0.2 * i as f32)], at(x + 4., z + 1.));
        }
        for (i, x) in [-20., -6., 10.].into_iter().enumerate() {
            canoe(
                s,
                Vec2::new(x, 26. + 5. * i as f32),
                0.4 * i as f32,
                LOW - 0.3,
            );
        }
        folk(s, &[(20., 5.), (24., 7.), (40., 8.)], at(24., 6.));
    }
}

/// The wood at Anjanaharibe-Sud.
pub(super) fn forest(s: &mut Site) {
    let phase = s.phase.unwrap_or("song");
    let high = |p: Vec2| {
        let hill = 34. * ease(30., -76., p.y + 10. * (0.045 * p.x).sin());
        let ridge = 5. * (0.07 * p.x + 0.9).sin() * ease(20., -40., p.y);
        LOW + 1. + hill + ridge.max(-hill) + 0.5 * slow(p, 0.07)
    };
    ground(s, [106., 96.], [76, 68], high, |p, _, _| {
        if (p.y - 50. - 4. * (0.06 * p.x).sin()).abs() < 2.4 {
            return [112, 146, 142];
        }
        mix([72, 102, 52], [96, 116, 62], 0.5 + 0.8 * slow(p, 0.08))
    });
    wood(s, [104., 94.], 300, 14., high, |p: Vec2| {
        (p - Vec2::new(0., 46.)).length() < 42. || p.y > 40. && p.x.abs() < 50.
    });
    // One great big dead tree, and a family on it. They say who they are at breakfast, and it takes three minutes.
    let p = Vec2::new(-9., 22.);
    let y = high(p);
    let bark: Colour = [152, 136, 116];
    s.post(bark, p, &[(1.4, y - 1.), (0.8, y + 13.), (0.3, y + 19.)], 8);
    let arms = [(8., 6.5, 1.), (11., -7., 2.), (14., 5., 0.4)];
    for (v, x, z) in arms {
        s.rod(
            bark,
            Vec3::new(p.x, y + v, p.y),
            Vec3::new(p.x + x, y + v + 1.6, p.y + z),
            0.34,
        );
        s.boulder(
            [92, 126, 62],
            Vec2::new(p.x + 1.1 * x, p.y + z),
            y + v + 1.2,
            1.8,
        );
    }
    let (black, green): (Colour, Colour) = ([42, 38, 40], [126, 132, 82]);
    for (v, x, z) in [(8.6, 3.4, 0.5), (11.6, -4., 1.2), (9.2, 5.2, 0.8)] {
        lemur(
            s,
            Vec3::new(p.x + x, y + v + 0.5, p.y + z + 0.3),
            [black, [92, 82, 76]],
            0.,
        );
    }
    for (x, v) in [(11., 7.), (13., 9.)] {
        // These are the other ones. They're white all over, and they don't think anybody's noticed.
        let q = Vec2::new(x, 20.);
        s.post(bark, q, &[(0.6, high(q) - 0.6), (0.3, high(q) + 14.)], 7);
        s.boulder(green, q, high(q) + 12., 2.6);
        lemur(
            s,
            Vec3::new(x, high(q) + v, 20.8),
            [WHITE, [196, 152, 146]],
            1.6,
        );
    }
    // And this is the tree that got lost. It's got red flowers and it wasn't going to say.
    let q = Vec2::new(4., 34.);
    let y = high(q);
    s.post(bark, q, &[(0.24, y - 0.4), (0.16, y + 4.)], 7);
    for k in 0..s.steps(6, 4, 2) {
        let v = Vec2::from_angle(1.05 * k as f32);
        s.boulder(
            [62, 112, 62],
            q + 1.1 * v,
            y + 3.2 + 0.5 * (k % 2) as f32,
            1.1,
        );
        if s.near() {
            s.boulder(
                [206, 62, 66],
                q + 1.7 * v,
                y + 4. + 0.4 * (k % 2) as f32,
                0.3,
            );
        }
    }
    match phase {
        "leaf" => {
            folk(s, &[(6.4, 36.), (8., 37.)], high(Vec2::new(7., 36.)));
            s.block(
                [236, 226, 196],
                [7.2, 38., 1.2, 0.8],
                high(Vec2::new(7., 38.)),
                high(Vec2::new(7., 38.)) + 0.3,
            );
        }
        "found" => {
            folk(
                s,
                &[(6., 36.), (1.6, 36.), (2., 32.), (7., 33.), (4., 38.)],
                high(Vec2::new(4., 35.)),
            );
        }
        _ => {}
    }
}
