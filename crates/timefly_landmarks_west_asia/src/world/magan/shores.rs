//! Four bits of Oman with the sea on.
use super::*;

const WHITE: Colour = [246, 246, 242];

/// Hallaniyat. Nobody lives on the next one along except boobies, and they're all sitting down, and every one of them's
/// guarding the same bit of floor.
pub(super) fn hallaniyat(s: &mut Site) {
    let half = [230., 200.];
    let c0 = Vec2::new(-14., -8.);
    let edge = |p: Vec2| {
        let d = (p - c0) / Vec2::new(1.45, 1.);
        let a = d.y.atan2(d.x);
        88. * (1.
            + 0.16 * (2. * a + 0.5).sin()
            + 0.08 * (5. * a).sin()
            + 0.04 * (11. * a + 2.).sin()
            + 0.02 * (23. * a).sin())
            - d.length()
    };
    let high = |p: Vec2| {
        let e = edge(p);
        // It's gentle at this end and it falls off at the other.
        let back = ease(40., -60., p.y + 0.3 * p.x);
        LOW + 2. * ease(0., 6., e)
            + 9. * ease(4., 46., e)
            + back * (34. * ease(1., 14., e) + 16. * ease(20., 54., e))
            + (4. * slow(p, 0.07) + 2.) * ease(14., 34., e)
    };
    ground(s, half, [166, 146], high, |p, y, steep| {
        let e = edge(p);
        if e < 0.5 {
            return sea(-e);
        }
        let sand = mix([240, 226, 198], [202, 176, 146], ease(3., 16., e));
        let rock = mix([196, 168, 142], [152, 126, 110], 0.5 + 0.9 * slow(p, 0.05));
        let c = mix(sand, rock, ease(LOW + 5., LOW + 14., y));
        mix(c, [206, 190, 168], ease(0.8, 1.7, steep))
    });
    for i in 0..70 {
        let p = Vec2::new(
            -84. + 110. * (0.618 * i as f32).fract(),
            22. + 34. * (i as f32 + 0.5) / 70.,
        );
        if edge(p) > 7. {
            bird(s, WHITE, p, 6. * odd(i), high(p), 0.2);
        }
    }
    // These ones have gone to get the shopping.
    for i in 0..26 {
        let p = Vec2::from_angle(0.7 * i as f32) * (40. + 70. * odd(i)) + Vec2::new(0., 30.);
        bird(
            s,
            WHITE,
            p,
            6. * odd(i + 7),
            LOW + 32. + 20. * odd(i + 30),
            0.,
        );
    }
    // Spinner dolphins. They do it because they can.
    for i in 0..9 {
        let p = Vec2::new(
            70. + 9. * (i % 5) as f32 + 4. * odd(i),
            108. + 8. * odd(i + 9),
        );
        if edge(p) > -12. || !s.near() {
            continue;
        }
        s.placed(p, 0.3 * odd(i) - 0.5, |s| {
            let y = LOW - 0.3 + 1.8 * odd(i + 4);
            let c: Colour = [96, 108, 122];
            s.beam(c, Vec3::new(-1., y, 0.), Vec3::new(0.3, y + 0.8, 0.), 0.5);
            s.beam(
                c,
                Vec3::new(0.3, y + 0.8, 0.),
                Vec3::new(1.3, y + 0.6, 0.),
                0.3,
            );
            s.taper(c, [-0.2, 0., 0.5, 0.12], y + 0.8, y + 1.4, [0.16, 0.08]);
        });
    }
    for i in 0..s.steps(60, 40, 12) {
        let p = Vec2::new(-120. + 230. * odd(i), -70. + 130. * odd(i + 50));
        if edge(p) > 16. {
            bush(s, p, high(p), 1. + 1. * odd(i), i);
        }
    }
    let p = Vec2::new(-10., -32.);
    bush(s, p, high(p), 9., 1);
}

/// Bar al Hakman. When the sea goes out it forgets to take the edges with it, and then there's thousands of birds doing the
/// washing-up.
pub(super) fn hakman(s: &mut Site) {
    let half = [240., 210.];
    let creek = |p: Vec2| {
        let main =
            (p.y - 34. * (0.016 * p.x).sin() - 0.1 * p.x).abs() - 6. - 0.07 * (p.x + 160.).max(0.);
        let a = (p.x + 46. + 20. * (0.03 * p.y).sin() + 0.3 * p.y).abs()
            - 3.
            - 0.02 * (110. - p.y.abs()).max(0.);
        let b = (p.x - 54. - 18. * (0.035 * p.y + 1.).sin() + 0.4 * p.y).abs() - 3.5;
        main.min(a + 20. * ease(96., 116., p.y.abs()))
            .min(b + 20. * ease(96., 116., p.y.abs()))
    };
    let shore = |p: Vec2| 150. - p.x + 9. * (0.05 * p.y).sin();
    let dune = |p: Vec2| ease(-96., -142., p.x + 0.25 * p.y + 8. * (0.04 * p.y).sin());
    let high = |p: Vec2| {
        let wet = creek(p).min(shore(p));
        let side = ease(0.97, 0.84, (p / Vec2::from(half)).length());
        LOW + side * (0.9 * ease(0., 5., wet) + dune(p) * (3. + 2.4 * slow(p, 0.09)))
    };
    ground(s, half, [180, 158], high, |p, _, _| {
        let wet = creek(p).min(shore(p));
        if wet < 1. {
            return sea(-wet * 3.);
        }
        let mud = mix([156, 142, 122], [186, 170, 146], 0.5 + 0.9 * slow(p, 0.05));
        let weed = mix(
            mud,
            [112, 128, 86],
            0.7 * ease(0.3, 0.8, slow(p + Vec2::splat(60.), 0.045)),
        );
        let c = mix([126, 116, 102], weed, ease(1., 9., wet));
        mix(c, [240, 226, 196], dune(p))
    });
    // Crab plovers. They've got a whole beak just for crabs, and the crabs have noticed.
    for i in 0..230 {
        let p = Vec2::new(
            -70. + 200. * (0.618 * i as f32).fract(),
            -92. + 184. * (i as f32 + 0.5) / 230.,
        );
        let q = p + 7. * Vec2::new(odd(i) - 0.5, odd(i + 90) - 0.5);
        let wet = creek(q).min(shore(q));
        if wet > 1.5 && wet < 26. {
            let c = [WHITE, [176, 156, 132], [72, 70, 72]][i % 3];
            bird(s, c, q, 0.6 + 0.5 * odd(i), high(q), 0.4);
        }
    }
    for i in 0..30 {
        let x = -118. + 7. * i as f32;
        let z = 34. * (0.016 * x).sin() + 0.1 * x;
        let p = Vec2::new(x, z + 7. + 0.1 * (x + 120.));
        bird(s, [246, 176, 172], p, 1.2 * odd(i), LOW - 0.1, 1.);
    }
    // Mangroves. They're standing on tiptoe.
    for i in 0..s.steps(54, 40, 14) {
        let p = Vec2::new(-96. + 60. * odd(i), 36. + 54. * (0.618 * i as f32).fract());
        let wet = creek(p);
        if wet > 0.5 && dune(p) < 0.1 && on(p, half) {
            bush(s, p, high(p), 2.4 + 1.6 * odd(i), i);
        }
    }
    for i in 0..7 {
        let p = Vec2::new(-150. + 5. * i as f32, -36. + 9. * i as f32);
        if on(p, half) {
            let gazelle = Beast {
                coat: [206, 156, 106],
                size: [0.9, 0.7, 0.3],
                horns: 0.4,
            };
            beast(s, gazelle, p, odd(i) * 3., high(p));
        }
    }
    let p = Vec2::new(-92., 62.);
    bush(s, p, high(p), 8.5, 1);
}

/// The Daymaniyat Islands. There's nine, and I've been on all of them, and I got told off on all of them. It was terns.
pub(super) fn daymaniyat(s: &mut Site) {
    let half = [220., 170.];
    let edge = |p: Vec2| {
        let wob = 5. * (0.07 * p.x).sin()
            + 3. * (0.17 * p.x + 0.11 * p.y).sin()
            + 2. * (0.31 * p.y).sin();
        let bar = |c: Vec2, l: f32, w: f32| {
            let d = ((p - c) / Vec2::new(l, w)).length();
            w * (1. - d)
        };
        // A long bit and two arms, holding a bay.
        bar(Vec2::new(-24., -10.), 108., 30.)
            .max(bar(Vec2::new(66., -28.), 34., 44.))
            .max(bar(Vec2::new(-98., -26.), 24., 38.))
            .max(bar(Vec2::new(128., 36.), 17., 12.))
            + 0.5 * wob
    };
    let high = |p: Vec2| {
        let e = edge(p);
        let north = ease(6., -24., p.y);
        LOW + 1.4 * ease(0., 5., e)
            + 13. * ease(2., 6., e) * north
            + 2. * ease(5., 22., e)
            + 1.5 * slow(p, 0.09) * ease(6., 16., e)
    };
    ground(s, half, [184, 148], high, |p, y, steep| {
        let e = edge(p);
        if e < 0.5 {
            let reef = ease(0.2, 0.7, slow(p + Vec2::splat(20.), 0.08)) * ease(-34., -8., e);
            return mix(sea(-1.4 * e), [92, 128, 112], 0.6 * reef);
        }
        let sand = mix([252, 244, 226], [226, 206, 172], ease(2., 14., e));
        let rock = mix([216, 186, 150], [186, 156, 124], 0.5 + 0.9 * slow(p, 0.08));
        mix(
            mix(sand, rock, ease(LOW + 4., LOW + 9., y)),
            [176, 146, 120],
            ease(0.9, 1.9, steep),
        )
    });
    let shell: [Colour; 2] = [[146, 102, 62], [122, 92, 62]];
    for i in 0..14 {
        let x = -76. + 92. * (0.618 * i as f32).fract();
        let Some(z) = (0..40)
            .map(|k| 34. - k as f32)
            .find(|z| edge(Vec2::new(x, *z)) > 4.)
        else {
            continue;
        };
        let p = Vec2::new(x, z - 5. * odd(i));
        let y = high(p);
        s.ring([232, 216, 186], p, [1., 1.9], y - 0.3, y + 0.25);
        s.placed(p, 0.5 * PI + 0.6 * odd(i), |s| {
            s.post(
                shell[i % 2],
                Vec2::ZERO,
                &[(0.5, y), (0.44, y + 0.26), (0., y + 0.5)],
                8,
            );
            s.block([156, 132, 92], [-0.62, 0., 0.3, 0.2], y + 0.1, y + 0.3);
        });
    }
    for i in 0..90 {
        let p = Vec2::new(
            -116. + 206. * (0.618 * i as f32).fract(),
            -56. + 60. * odd(i),
        );
        if edge(p) > 7. {
            bird(
                s,
                [WHITE, [86, 84, 88]][i % 2],
                p,
                6. * odd(i),
                high(p),
                0.15,
            );
        }
    }
    for i in 0..30 {
        let p = Vec2::from_angle(0.9 * i as f32)
            * Vec2::new(60. + 60. * odd(i), 30. + 30. * odd(i + 3));
        bird(
            s,
            WHITE,
            p,
            6. * odd(i + 7),
            LOW + 13. + 9. * odd(i + 30),
            0.,
        );
    }
    for i in 0..3 {
        let p = Vec2::new(-34. + 26. * i as f32, 46. + 6. * odd(i));
        s.placed(p, 0.4 + odd(i), |s| {
            s.taper(
                [240, 240, 236],
                [0., 0., 6., 1.6],
                LOW - 0.2,
                LOW + 1.,
                [7.6, 2.2],
            );
            s.block([72, 126, 162], [-0.6, 0., 2.6, 1.9], LOW + 2.4, LOW + 2.55);
            for k in [-1., 1.] {
                s.block(OAK, [0.4, 0.8 * k, 0.1, 0.1], LOW + 0.8, LOW + 2.45);
            }
        });
    }
    crowd(s, 6, [-30., 12., 26., 4.], high(Vec2::new(-30., 10.)) + 0.1);
    for i in 0..s.steps(50, 36, 10) {
        let p = Vec2::new(-110. + 200. * odd(i), -44. + 44. * odd(i + 50));
        if edge(p) > 10. {
            bush(s, p, high(p), 1. + 0.9 * odd(i), i);
        }
    }
    let p = Vec2::new(60., -38.);
    bush(s, p, high(p), 7., 1);
}

/// Ras al Jinz. It's where the sun gets to Arabia first, and the turtles are up before it. People used to live behind the beach
/// and make boats out of reeds and tar and go to India, which is a very long way in a basket.
pub(super) fn jinz(s: &mut Site) {
    let old = s.phase == Some("built");
    let half = [200., 170.];
    let shore = |x: f32| {
        42. + 30. * ease(40., 150., x.abs()) * (-1f32).copysign(1. - x) + 4. * (0.07 * x).sin()
    };
    let high = |p: Vec2| {
        let side = ease(196., 156., p.x.abs()) * ease(-166., -132., p.y);
        let back = shore(p.x) - p.y;
        let mesa = ease(
            66.,
            84.,
            back + 9. * (0.05 * p.x).sin() + 4. * (0.17 * p.x).sin(),
        ) * (0.06 + 0.94 * ease(46., 76., (p.x + 10.).abs() + 5. * (0.11 * back).sin()));
        LOW + side * (2.4 * ease(0., 22., back) + 1.4 * ease(30., 50., back) + 24. * mesa)
    };
    ground(s, half, [150, 128], high, |p, y, steep| {
        let back = shore(p.x) - p.y;
        if back < 1. {
            return sea(-back);
        }
        let sand = mix([202, 182, 150], [238, 218, 182], ease(2., 12., back));
        let band = 0.5 + 0.5 * (0.9 * y).sin();
        let rock = mix([216, 190, 156], [186, 156, 126], band);
        mix(
            mix(sand, rock, ease(LOW + 5., LOW + 9., y)),
            [166, 136, 112],
            ease(0.9, 1.8, steep),
        )
    });
    let n = if old { 9 } else { 20 };
    for i in 0..n {
        let x = -96. + 192. * (0.618 * i as f32).fract();
        let back = 6. + 22. * odd(i + 40);
        let p = Vec2::new(x, shore(x) - back);
        let y = high(p);
        for k in 0..if s.near() { 8 } else { 0 } {
            let z = p.y + 1.7 + k as f32 * back / 9.;
            for e in [-0.55, 0.55] {
                let q = Vec2::new(x + e, z);
                s.block(
                    [206, 184, 150],
                    [q.x, q.y, 0.36, 0.5],
                    high(q) - 0.2,
                    high(q) + 0.05,
                );
            }
        }
        s.ring([226, 204, 166], p, [1.4, 2.5], y - 0.3, y + 0.28);
        s.placed(p, 0.5 * PI + 0.7 * odd(i) - 0.35, |s| {
            s.post(
                [[92, 106, 76], [106, 96, 72]][i % 2],
                Vec2::ZERO,
                &[(0.72, y), (0.64, y + 0.34), (0.3, y + 0.6), (0., y + 0.64)],
                8,
            );
            s.block([132, 128, 98], [-0.9, 0., 0.4, 0.28], y + 0.14, y + 0.4);
            for (a, b) in [(-0.46, -0.78), (-0.46, 0.78), (0.58, -0.56), (0.58, 0.56)] {
                s.block([112, 112, 88], [a, b, 0.28, 0.56], y + 0.02, y + 0.16);
            }
        });
    }
    let c = MUD;
    let base = Vec2::new(-12., -14.);
    for i in 0..14 {
        let p = base
            + Vec2::new(
                -30. + 10. * (i % 7) as f32,
                -10. - 13. * (i / 7) as f32 + 2. * odd(i),
            );
        let y = high(p) - 0.1;
        let c = tone(c, (i as i32 * 7) % 17 - 8);
        if old {
            s.block(c, [p.x, p.y, 9., 8.], y - 1., y + 3. + 0.6 * odd(i));
            s.block(
                tone([172, 146, 98], 8),
                [p.x, p.y, 9.6, 8.6],
                y + 2.9,
                y + 3.9,
            );
            door(s, [p.x, p.y + 4.05], y, [1.1, 2.]);
        } else {
            rooms(s, c, [p.x, p.y, 9., 8.], y, 0.9);
        }
    }
    if old {
        // Reeds tied up in bundles and painted with tar. The sail's a mat. It does float. I asked first.
        for i in 0..4 {
            let x = -44. + 24. * i as f32;
            let wet = i > 1;
            let p = Vec2::new(x, shore(x) + if wet { 16. } else { -12. });
            let y = if wet { LOW - 0.2 } else { high(p) };
            s.placed(p, if wet { 0.3 } else { 1.3 }, |s| {
                let tar: Colour = [66, 58, 54];
                s.taper(tar, [0., 0., 8.6, 2.6], y, y + 1.3, [11., 3.6]);
                for k in [-1., 1.] {
                    s.beam(
                        tar,
                        Vec3::new(4.9 * k, y + 0.9, 0.),
                        Vec3::new(6.6 * k, y + 2.9, 0.),
                        0.9,
                    );
                }
                if wet {
                    s.beam(
                        OAK,
                        Vec3::new(0., y + 1., 0.),
                        Vec3::new(0., y + 9., 0.),
                        0.26,
                    );
                    s.block([216, 186, 126], [0.3, 0., 0.14, 5.6], y + 3., y + 8.6);
                }
            });
        }
        for i in 0..5 {
            let p = Vec2::new(-60. + 3. * i as f32, 2.);
            s.beam(
                [196, 172, 112],
                Vec3::new(p.x, high(p) + 0.5, p.y - 3.),
                Vec3::new(p.x, high(p) + 0.5, p.y + 3.),
                0.9,
            );
        }
    } else {
        bits(
            s,
            [186, 160, 130],
            30,
            [-10., -24., 80., 30.],
            high(Vec2::new(-12., -24.)),
        );
    }
    let p = Vec2::new(-16., 2.);
    crowd(
        s,
        if old { 24 } else { 5 },
        [p.x, p.y, 50., 7.],
        high(p) + 0.2,
    );
    for i in 0..s.steps(40, 28, 8) {
        let p = Vec2::new(-140. + 280. * odd(i), -30. - 70. * odd(i + 30));
        if on(p, half) {
            bush(s, p, high(p), 0.9 + odd(i), i);
        }
    }
    let p = Vec2::new(92., -66.);
    bush(s, p, high(p), 8., 1);
}
