//! Outdoors, mostly. There's lions who aren't finished, tombs in a cliff, and a lake you could put on your chips.
use super::*;

/// Half a lion. Or half a sphinx, which has got a lady's face. They only did the front, in case it got cancelled.
fn lion(s: &mut Site, p: Vec2, turn: f32, g: f32, k: f32, i: usize) {
    let c = tone([104, 100, 98], (i as i32 * 7) % 25 - 10);
    s.placed(p, turn, |s| {
        s.block(
            tone(c, -7),
            [-0.2 * k, 0., 2. * k, 1.5 * k],
            g - 0.9,
            g + 0.62 + 0.9 * k,
        );
        if i % 6 == 5 {
            return;
        }
        s.block(c, [0.5 * k, 0., 1. * k, 1.2 * k], g, g + 1.5 * k);
        s.block(
            tone(c, 7),
            [1.05 * k, 0., 0.8 * k, 0.86 * k],
            g + 1.05 * k,
            g + 1.95 * k,
        );
        if s.near() {
            s.block(
                tone(c, 3),
                [1.5 * k, 0., 0.3 * k, 0.5 * k],
                g + 1.1 * k,
                g + 1.45 * k,
            );
            for u in [-0.34, 0.34] {
                s.block(
                    tone(c, -3),
                    [1. * k, u * k, 1. * k, 0.3 * k],
                    g - 0.2,
                    g + 0.9 * k,
                );
                s.block(
                    tone(c, 5),
                    [0.95 * k, 1.1 * u * k, 0.24 * k, 0.22 * k],
                    g + 1.9 * k,
                    g + 2.15 * k,
                );
            }
        }
    });
}

/// Yesemek. It was a lion factory. Then everybody went home, and the lions are still waiting to be collected.
pub(super) fn yesemek(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 165.];
    let high = |p: Vec2| LOW + 3. + 58. * ease(112., -112., p.y + 0.15 * p.x) + 2.4 * slow(p, 0.05);
    ground(s, half, [114, 124], high, |p, _, _| {
        let grass = mix([122, 148, 76], [186, 170, 106], 0.5 + 0.9 * slow(p, 0.05));
        mix(
            grass,
            [126, 112, 96],
            ease(0.55, 0.9, 0.5 + 0.8 * slow(p + Vec2::splat(40.), 0.09)),
        )
    });
    let n = s.steps(300, 220, 90);
    for i in 0..n {
        let (row, k) = (i / 20, i % 20);
        let p = Vec2::new(
            -92. + 9.6 * k as f32 + 3. * odd(i),
            82. - 11.4 * row as f32 + 2.6 * odd(i + 33),
        );
        if !on(1.1 * p, half) || (p.x + 0.12 * p.y).abs() < 5. {
            continue;
        }
        lion(
            s,
            p,
            0.5 * PI + 0.5 * (odd(i + 4) - 0.5),
            high(p),
            0.8 + 0.5 * odd(i + 15),
            i,
        );
    }
    // The steps up the middle. I did them all on foot, to see. It took me till Tuesday.
    for i in 0..56 {
        let z = 96. - 3.2 * i as f32;
        let p = Vec2::new(-0.12 * z, z);
        let g = high(p);
        s.block(
            tone([176, 164, 146], (i * 5) % 11 - 5),
            [p.x, p.y, 3., 3.3],
            g - 1.5,
            g + 0.6,
        );
    }
    // At the top it's just rock, with slots in. They put wood in the slots and made it wet, and the wood did the rest.
    for i in 0..46 {
        let p = Vec2::new(-84. + 168. * odd(i), -104. - 26. * odd(i + 13));
        if on(1.12 * p, half) {
            let g = high(p);
            let w = 3. + 3. * odd(i + 7);
            s.block(
                tone([112, 106, 102], (i as i32 * 7) % 21 - 10),
                [p.x, p.y, w, 0.8 * w],
                g - 2.,
                g + 1.2 + 2. * odd(i + 2),
            );
        }
    }
    if now {
        for i in 0..40 {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.8 + 0.12 * odd(i));
            bush(s, p, high(p) - 0.3, 5. + 4. * odd(i), i);
        }
        cottage(s, Vec2::new(-64., 104.), high(Vec2::new(-64., 104.)), 1);
        cottage(s, Vec2::new(-44., 112.), high(Vec2::new(-44., 112.)), 4);
    } else {
        for i in 0..5 {
            let p = Vec2::new(-58. + 27. * i as f32, 110. - 6. * odd(i));
            let g = high(p);
            s.taper(
                [172, 142, 104],
                [p.x, p.y, 6., 5.],
                g - 0.5,
                g + 3.2,
                [6., 0.3],
            );
        }
        for k in 0..3 {
            let p = Vec2::new(-46. + 46. * k as f32, -76. + 8. * odd(k));
            let g = high(p);
            for i in 0..4 {
                s.block(
                    [142, 108, 74],
                    [p.x - 3. + 2. * i as f32, p.y, 0.5, 6.],
                    g - 0.4,
                    g + 0.75,
                );
            }
            s.block([112, 106, 102], [p.x, p.y, 4.6, 3.], g + 0.7, g + 2.9);
        }
    }
    let t = Vec2::new(44., -128.);
    bush(s, t, high(t) - 0.2, 14., 1);
    for (i, z) in [70., 24., -30., -92.].into_iter().enumerate() {
        let p = Vec2::new(-0.12 * z + if i % 2 == 0 { 4. } else { -4. }, z);
        crowd(
            s,
            if now { 4 } else { 8 },
            [p.x, p.y, 5., 2.],
            high(p) + 0.1,
        );
    }
}

/// Kaunos's tombs. They look like six front doors halfway up a cliff with a river at the bottom. You'd need a boat and a ladder and not to be frightened.
pub(super) fn kaunos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let bank = |x: f32| 26. + 9. * (0.025 * x).sin() + 3. * (0.08 * x).sin();
    let high = |p: Vec2| {
        let z = p.y + 6. * (0.05 * p.x).sin();
        let far = ease(0., 8., p.y - bank(p.x) - 54.);
        LOW + 2.4 * ease(3., -3., p.y - bank(p.x))
            + 18. * ease(20., -16., z)
            + 40. * ease(-14., -24., z)
            + 42. * ease(-26., -112., z)
            + 3.4 * slow(p, 0.06) * ease(-30., -50., z)
            + 1.2 * far
    };
    ground(s, half, [130, 116], high, |p, _, steep| {
        let d = p.y - bank(p.x);
        if d > 0. && d < 54. {
            return mix(
                [92, 142, 122],
                [52, 106, 112],
                ease(0., 18., d.min(54. - d)),
            );
        }
        if d >= 54. {
            return mix([122, 148, 76], [166, 164, 98], 0.5 + 0.9 * slow(p, 0.07));
        }
        mix(
            mix([72, 104, 62], [122, 136, 82], 0.5 + 0.9 * slow(p, 0.06)),
            mix(
                [206, 186, 156],
                [176, 142, 112],
                0.5 + 0.5 * (0.12 * p.x + 0.5 * (0.2 * p.y).sin()).sin(),
            ),
            ease(0.5, 1., steep),
        )
    });
    let c: Colour = [216, 198, 166];
    for i in 0..6 {
        let x = -58. + 21. * i as f32;
        let z = -17. - 6. * (0.05 * x).sin();
        let g = LOW + 32. + 5. * odd(i + 2);
        let (w, h) = (9.4 + 1.6 * odd(i), 8.);
        // They started at the top so nothing fell on them. One of them's only got a roof. They ran out of man.
        let done = i != 5;
        s.block(tone(c, -26), [x, z - 5., w + 2., 9.], g - 1., g + h + 5.);
        s.block([62, 54, 50], [x, z - 0.4, w, 0.5], g, g + h);
        s.block(tone(c, 4), [x, z + 1., w + 1., 4.4], g - 4., g + 0.3);
        if done {
            s.block(tone(c, -6), [x, z - 0.05, 0.62 * w, 0.8], g, g + h);
            s.light(
                SHADE,
                Vec3::new(x, g + 0.3, z + 0.4),
                Vec2::Y,
                [1.9, 4.2],
                false,
            );
            for k in [-1., 1.] {
                s.block(tone(c, 7), [x + 0.44 * w * k, z + 0.9, 0.9, 2.6], g, g + h);
                s.post(
                    tone(c, 11),
                    Vec2::new(x + 0.17 * w * k, z + 1.8),
                    &[(0.52, g + 0.2), (0.42, g + h - 0.5)],
                    s.steps(12, 8, 5),
                );
                s.block(
                    tone(c, 13),
                    [x + 0.17 * w * k, z + 1.8, 1.5, 1.1],
                    g + h - 0.6,
                    g + h,
                );
            }
        } else {
            s.block(tone(c, -3), [x, z + 0.6, w, 2.4], g, g + h);
        }
        s.block(
            tone(c, 9),
            [x, z + 1.1, w + 0.8, 3.6],
            g + h - 0.05,
            g + h + 1.1,
        );
        s.taper(
            tone(c, 5),
            [x, z + 1.1, w + 1.2, 3.8],
            g + h + 1.,
            g + h + 3.3,
            [0.5, 3.8],
        );
    }
    // The cheap seats. They're just holes. There's over a hundred.
    for i in 0..30 {
        let x = -124. + 8.6 * i as f32 + 3. * odd(i);
        let z = -13. - 6. * (0.05 * x).sin() + 2. * odd(i + 1);
        let g = LOW + 21.5 + 3. * odd(i + 8);
        if on(1.15 * Vec2::new(x, z), half) {
            s.block(tone(c, -12), [x, z - 2., 3.6, 6.], g - 3., g + 3.4);
            s.light(SHADE, Vec3::new(x, g, z + 1.06), Vec2::Y, [1.5, 2.2], false);
        }
    }
    // Reeds. There's turtles in there, and crabs, and they've got the whole river, and they all sit in the reeds.
    for i in 0..s.steps(260, 150, 40) {
        let x = -150. + 300. * odd(i);
        let side = i % 2 == 0;
        let z = bank(x)
            + if side {
                1. + 5. * odd(i + 71)
            } else {
                47. + 9. * odd(i + 71)
            };
        if on(1.06 * Vec2::new(x, z), half) {
            let h = 2.4 + 1.2 * odd(i + 3);
            s.taper(
                tone([156, 166, 92], (i as i32 * 7) % 27 - 13),
                [x, z, 1.6, 1.1],
                LOW - 0.6,
                LOW + h,
                [0.7, 0.3],
            );
        }
    }
    for i in 0..if now { 5 } else { 3 } {
        let x = -96. + 44. * i as f32;
        let p = Vec2::new(x, bank(x) + 20. + 12. * odd(i));
        if now {
            s.placed(p, 0.1, |s| {
                s.taper(
                    [236, 236, 230],
                    [0., 0., 9., 2.2],
                    LOW - 0.4,
                    LOW + 1.,
                    [10.4, 2.9],
                );
                s.block([72, 122, 166], [-0.6, 0., 6.4, 2.9], LOW + 2.9, LOW + 3.15);
                for (u, v) in [(-3.4, -1.2), (2.2, -1.2), (2.2, 1.2), (-3.4, 1.2)] {
                    s.block([236, 236, 230], [u, v, 0.14, 0.14], LOW + 0.8, LOW + 3.);
                }
            });
        } else {
            canoe(s, p, 0.1, LOW);
        }
    }
    for i in 0..s.steps(150, 100, 26) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.77 * (i as f32 / 150.).sqrt());
        if p.y < -40. || p.y > bank(p.x) + 64. || p.y > 4. && p.y < bank(p.x) - 6. {
            bush(s, p, high(p) - 0.3, 3.6 + 3. * odd(i), i);
        }
    }
    let t = Vec2::new(6., -112.);
    bush(s, t, high(t) - 0.2, 15., 2);
    for i in 0..4 {
        let p = Vec2::new(-70. + 42. * i as f32, bank(-70. + 42. * i as f32) + 68.);
        if on(1.15 * p, half) {
            cottage(s, p, high(p), i);
        }
    }
    crowd(
        s,
        if now { 14 } else { 10 },
        [0., 104., 60., 8.],
        high(Vec2::new(0., 104.)),
    );
}

/// Lake Tuz. It's a lake in spring, and by August it's a plate. I licked it. I've licked it twice, because I didn't learn.
pub(super) fn tuz(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [260., 230.];
    let shore = |p: Vec2| p.y - 104. - 14. * (0.018 * p.x).sin() - 5. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 0.5
            + 6. * ease(-4., 50., shore(p)) * ease(1., 0.9, (p / Vec2::from(half)).length())
            + 1.4 * slow(p, 0.05) * ease(4., 30., shore(p))
    };
    // Pink, where it's still wet. It's the tiny plants. They blush.
    let pool = |p: Vec2| {
        slow(p + Vec2::new(30., 0.), 0.014) + 0.4 * slow(p, 0.032) + 0.0032 * (-40. - p.y)
    };
    ground(s, half, [170, 150], high, |p, _, _| {
        let salt = mix([248, 246, 242], [222, 220, 218], 0.5 + 0.9 * slow(p, 0.07));
        let wet = mix([236, 176, 176], [204, 122, 138], ease(0.2, 0.8, pool(p)));
        let lake = mix(salt, wet, ease(0.02, 0.1, pool(p)));
        let land = mix([186, 166, 116], [146, 146, 92], 0.5 + 0.9 * slow(p, 0.05));
        mix(
            mix(lake, [206, 196, 182], ease(-26., -6., shore(p))),
            land,
            ease(-2., 14., shore(p)),
        )
    });
    let g = LOW + 0.5;
    // The salt cracks into shapes, six sides mostly. Nobody told it to. It's just tidy.
    for i in 0..if s.near() { 120 } else { 0 } {
        let p = Vec2::new(
            -112. + 17. * (i % 14) as f32 + 8.5 * ((i / 14) % 2) as f32,
            76. - 15. * (i / 14) as f32,
        );
        if pool(p) > 0. || shore(p) > -14. {
            continue;
        }
        for k in 0..3 {
            let a = PI / 3. * k as f32 + 0.5;
            let v = Vec2::from_angle(a);
            let q = p + 8.5 * Vec2::new(-v.y, v.x);
            s.placed(q, a, |s| {
                s.block([252, 252, 250], [0., 0., 9.6, 0.5], g - 0.4, g + 0.12)
            });
        }
    }
    // Flamingos. There's thousands, and they've all got one leg up, as if the salt's hot.
    for i in 0..s.steps(190, 120, 30) {
        let a = 2.4 * i as f32;
        let p = Vec2::new(-20., -66.)
            + Vec2::from_angle(a) * Vec2::new(104., 52.) * (i as f32 / 190.).sqrt();
        bird(
            s,
            [[242, 172, 172], [246, 206, 202], [232, 142, 148]][i % 3],
            p,
            6. * odd(i),
            g,
            1.,
        );
    }
    for i in 0..26 {
        // Nests. They're mud, like a flowerpot somebody's sat on. Somebody has.
        let p = Vec2::new(108. + 30. * odd(i), -74. + 44. * odd(i + 9));
        s.post([176, 160, 142], p, &[(0.6, g - 0.3), (0.4, g + 0.5)], 7);
    }
    if now {
        for i in 0..7 {
            let p = Vec2::new(-150. + 21. * i as f32, 74. + 6. * odd(i));
            let h = 6. + 2.6 * odd(i + 3);
            s.post(
                tone([248, 248, 246], -2 * (i % 3) as i32),
                p,
                &[(9., g - 0.3), (0.7, g + h)],
                s.steps(14, 10, 6),
            );
        }
        // The works. Most of the salt in Turkey's out of here. So that's who to thank for the chips.
        for (i, x) in [66., 92., 118.].into_iter().enumerate() {
            let p = Vec2::new(x, 142.);
            let b = high(p);
            s.block(
                tone([206, 210, 212], 4 * i as i32 - 4),
                [p.x, p.y, 23., 15.],
                b - 2.,
                b + 7.,
            );
            s.ridged(
                tone([126, 146, 162], 5 * i as i32 - 5),
                [p.x, p.y, 24., 16.],
                b + 6.9,
                2.6,
            );
            s.block([72, 82, 92], [p.x, p.y - 7.6, 5., 0.4], b - 1., b + 4.4);
        }
        s.beam(
            [156, 162, 168],
            Vec3::new(60., g + 0.8, 84.),
            Vec3::new(74., g + 11., 133.),
            1.2,
        );
        for t in [0.35, 0.8] {
            let p = Vec2::new(60. + 14. * t, 84. + 49. * t);
            s.block(
                [126, 134, 142],
                [p.x, p.y, 0.6, 0.6],
                g - 0.5,
                g + 0.8 + 10.2 * t,
            );
        }
        crowd(s, 22, [-10., 62., 60., 22.], g + 0.1);
    } else {
        for i in 0..9 {
            let p = Vec2::new(-46. + 13. * i as f32, 74. + 7. * odd(i));
            s.post([248, 248, 246], p, &[(1.9, g - 0.2), (0.2, g + 1.9)], 8);
        }
        for i in 0..4 {
            let p = Vec2::new(-20. + 15. * i as f32, 88.);
            timefly_landmarks_kit::world::outdoors::camel(s, p, 0.3 + 0.4 * i as f32, g + 0.3);
        }
        for i in 0..4 {
            let p = Vec2::new(40. + 17. * i as f32, 140. + 7. * odd(i));
            timefly_landmarks_kit::world::outdoors::tent(s, [72, 62, 58], p, high(p));
        }
        crowd(s, 14, [0., 70., 90., 12.], g + 0.1);
    }
    for i in 0..s.steps(70, 46, 14) {
        let p = Vec2::new(-210. + 420. * odd(i), 130. + 70. * odd(i + 23));
        if on(1.1 * p, half) && shore(p) > 22. && (p.x < 20. || p.y > 166.) {
            bush(s, p, high(p) - 0.2, 1.6 + 1.4 * odd(i), i);
        }
    }
    let t = Vec2::new(-70., 160.);
    bush(s, t, high(t) - 0.2, 14., 1);
}
