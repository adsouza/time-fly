//! Kings in a cliff, half a bridge, some very small people on some very big stones, and a town the sea wanted.
use super::*;

/// Taq-e Bostan. There's a pond, and two caves with kings in. The big one's got a king on a horse in full armour, and even the horse has
/// got armour. You can only see its feet.
pub(super) fn bostan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let brink = |x: f32| {
        -14. + 2.5 * (0.03 * x + 1.).sin()
            + 1.4 * (0.07 * x).sin()
            + 0.8 * (0.16 * x + 2.).sin()
            + 0.4 * (0.33 * x).sin()
            - 20. * ease(70., 150., x.abs())
    };
    let pond = |p: Vec2| {
        ((p - Vec2::new(-4., 44.)) / Vec2::new(1.25, 1.)).length() - 25.
            + 1.5 * (3. * (p.y - 44.).atan2(p.x + 4.)).sin()
    };
    let high = |p: Vec2| {
        let d = brink(p.x) - p.y;
        LOW + 3.
            + (44. + 6. * slow(p, 0.03)) * ease(-2., 4., d)
            + 0.45 * (d - 4.).max(0.) * ease(1.05, 0.7, (p / Vec2::from(half)).length())
            - 1.9 * ease(1.5, 0., pond(p))
    };
    ground(s, half, [146, 130], high, |p, y, steep| {
        let e = pond(p);
        if e < 0.8 {
            return mix([112, 156, 142], [46, 96, 106], ease(0., -12., e));
        }
        let rock = mix(
            [206, 182, 152],
            [166, 142, 116],
            0.5 + 0.45 * (0.3 * y + 1.6 * (0.05 * p.x).sin()).sin(),
        );
        let park = mix(
            [112, 142, 76],
            dust(p),
            ease(0.1, 0.4, slow(p, 0.05)).max(ease(8., 4., e)),
        );
        mix(
            park,
            rock,
            ease(0.5, 1.2, steep).max(ease(0., 5., brink(p.x) - p.y)),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [218, 196, 164];
    let z = (-9..=9).map(|k| brink(2.6 * k as f32)).fold(-99., f32::max) + 2.4;
    s.block(c, [0., z - 5., 46., 10.], y - 1., y + 14.5);
    s.block(tone(c, 8), [0., z - 5., 47., 10.8], y + 14.4, y + 15.3);
    for i in 0..if s.near() { 15 } else { 0 } {
        s.taper(
            tone(c, 10),
            [-21. + 3. * i as f32, z - 0.4, 1.8, 1.],
            y + 15.2,
            y + 16.6,
            [0.6, 1.],
        );
    }
    for (x, w, h) in [(-9., 8.6, 10.6), (9.5, 6., 5.8)] {
        s.light(
            tone(c, 14),
            Vec3::new(x, y + 0.6, z + 0.06),
            Vec2::Y,
            [w + 1.4, h + 0.8],
            true,
        );
        s.light(
            tone(c, -52),
            Vec3::new(x, y + 0.6, z + 0.12),
            Vec2::Y,
            [w, h],
            true,
        );
        // The kings at the back, standing very straight. Nobody's told them it's been done.
        for k in 0..3 {
            if w > 7. || k != 1 {
                let u = x + 1.9 * (k as f32 - 1.);
                let lo = y + if w > 7. { 5.4 } else { 1. };
                s.block(tone(c, -8), [u, z + 0.25, 0.9, 0.4], lo, lo + 2.3);
                s.boulder(tone(c, -4), Vec2::new(u, z + 0.3), lo + 2.2, 0.42);
            }
        }
    }
    let c2 = tone(c, -12);
    s.taper(c2, [-9., z + 0.3, 4.2, 0.6], y + 2.4, y + 4., [3.8, 0.6]);
    for u in [-1.6, 1.5] {
        s.block(c2, [-9. + u, z + 0.3, 0.5, 0.5], y + 0.6, y + 2.5);
    }
    s.beam(
        c2,
        Vec3::new(-7.3, y + 3.6, z + 0.5),
        Vec3::new(-6.2, y + 4.7, z + 0.5),
        0.7,
    );
    s.block(c2, [-9.3, z + 0.3, 1., 0.6], y + 3.9, y + 5.3);
    for k in [-1., 1.] {
        // Two ladies with wings, over the door. They're called Victories. There was one each.
        s.beam(
            tone(c, 16),
            Vec3::new(-9. + 2.2 * k, y + 12., z + 0.3),
            Vec3::new(-9. + 4.8 * k, y + 11., z + 0.3),
            0.8,
        );
        s.block(
            tone(c, 6),
            [-9. + 5.6 * k, z + 0.25, 0.9, 0.4],
            y + 1.,
            y + 8.,
        );
    }
    s.block(tone(c, 4), [25., z - 3.6, 7., 8.], y - 1., y + 8.);
    for k in 0..3 {
        s.block(
            tone(c, -14),
            [23.4 + 1.6 * k as f32, z + 0.55, 0.8, 0.4],
            y + 3.4,
            y + 5.9,
        );
    }
    s.block(
        tone([206, 196, 178], 4),
        [0., z + 7., 60., 9.],
        y - 1.,
        y + 0.62,
    );
    for i in 0..s.steps(60, 40, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * (50. + 74. * odd(i)) + Vec2::new(0., 40.);
        if on(1.06 * p, half) && pond(p) > 4. && p.y > 12. {
            bush(s, p, y - 0.3, 6. + 5. * odd(i), i);
        }
    }
    if now {
        for i in 0..4 {
            canoe(
                s,
                Vec2::new(-18. + 10. * i as f32, 38. + 10. * odd(i)),
                1. + odd(i),
                LOW + 1.5,
            );
        }
        crowd(s, 20, [0., z + 9., 54., 7.], y + 0.3);
    } else {
        for i in 0..9 {
            let p = Vec2::new(-60. + 7. * i as f32, 12. + 4. * odd(i));
            beast(
                s,
                Beast {
                    coat: [[126, 86, 62], [206, 196, 182], [66, 56, 52]][i % 3],
                    size: [1.9, 1.5, 0.6],
                    horns: 0.,
                },
                p,
                0.3 * odd(i),
                high(p),
            );
        }
        for i in 0..7 {
            let p = Vec2::new(44. + 6. * odd(i), 22. + 9. * i as f32);
            beast(
                s,
                Beast {
                    coat: [176, 122, 82],
                    size: [1.4, 1.05, 0.45],
                    horns: 0.9,
                },
                p,
                6. * odd(i),
                high(p),
            );
        }
        crowd(s, 16, [0., z + 9., 40., 7.], y + 0.3);
    }
}

/// Pol-e Dokhtar. It means the girl's bridge. There were eight arches and now there's one, and the road goes through it instead of over it.
/// It didn't even have to change its name.
pub(super) fn dokhtar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 150.];
    let bend = |y: f32| 10. * (0.016 * y).sin() + 4. * (0.04 * y).sin();
    let high = |p: Vec2| {
        let w = (p.x - bend(p.y)).abs();
        LOW + 11. * ease(26., 58., w + 5. * slow(p, 0.05))
            + 12. * ease(92., 170., w + 9. * slow(p, 0.03))
            + 1.2 * ease(21., 25., w)
    };
    ground(s, half, [150, 114], high, |p, _, steep| {
        let w = (p.x - bend(p.y)).abs();
        let land = mix(
            mix([196, 168, 126], [166, 136, 102], 0.5 + 0.9 * slow(p, 0.05)),
            [122, 146, 82],
            ease(54., 34., w) * ease(-0.3, 0.3, slow(p, 0.06)),
        );
        let c = mix(land, [156, 126, 96], ease(0.4, 1., steep));
        mix([66, 132, 122], c, ease(21., 23.5, w))
    });
    let c: Colour = [196, 168, 132];
    let (n, step, deck) = (8, 33., LOW + 30.);
    let x0 = -0.5 * step * n as f32;
    for i in 0..=n {
        let x = x0 + step * i as f32;
        // It only kept the two legs it needed for the one arch. The rest are stumps.
        let good = !now || i == 6 || i == 7;
        let g = high(Vec2::new(x, 0.));
        let top = if good {
            LOW + 17.
        } else {
            (g + 3. + 8. * odd(i + 2)).min(LOW + 17.)
        };
        s.block(
            tone(c, (i as i32 * 5) % 11 - 5),
            [x, 0., 9., 11.],
            LOW - 0.2,
            top,
        );
        for k in [-1., 1.] {
            s.post(
                tone(c, -7),
                Vec2::new(x, 5.5 * k),
                &[(4.4, LOW - 0.2), (4., top - 1.)],
                s.steps(14, 10, 6),
            );
        }
        if good {
            s.block(tone(c, 3), [x, 0., 9., 11.], LOW + 16.5, deck);
        } else {
            s.broken(tone(c, 6), [x, 0., 8.8, 10.8], top - 0.4, 2.);
        }
    }
    let m = s.steps(12, 8, 4);
    for i in 0..n {
        if now && i != 6 {
            continue;
        }
        let x = x0 + step * (i as f32 + 0.5);
        let at = |k: usize| {
            let t = 2. * k as f32 / m as f32 - 1.;
            (x + 12.05 * t, LOW + 16.5 + 11. * (1. - t.abs().powf(1.9)))
        };
        for k in 0..m {
            let ((a, u), (b, v)) = (at(k), at(k + 1));
            let lo = u.min(v);
            s.block(
                tone(c, if k % 2 == 0 { 4 } else { -3 }),
                [0.5 * (a + b), 0., b - a + 0.05, 10.6],
                lo,
                deck,
            );
        }
    }
    if now {
        s.broken(
            tone(c, 8),
            [x0 + 6.5 * step, 0., step + 8., 10.4],
            deck - 0.3,
            1.4,
        );
        for i in 0..36 {
            let x = -150. + 300. * odd(i);
            let p = Vec2::new(x, -14. + 28. * odd(i + 40));
            s.boulder(
                tone(c, (i as i32 * 7) % 21 - 14),
                p,
                high(p) - 0.6,
                0.9 + 1.6 * odd(i + 80),
            );
        }
        crowd(
            s,
            6,
            [x0 + 6.5 * step, 16., 14., 10.],
            high(Vec2::new(x0 + 6.5 * step, 16.)),
        );
    } else {
        for k in [-1., 1.] {
            s.block(
                tone(c, 9),
                [0., 5.3 * k, step * n as f32 + 9., 0.6],
                deck - 0.1,
                deck + 1.1,
            );
        }
        for i in 0..12 {
            camel(s, Vec2::new(-96. + 12. * i as f32, 1.5 * odd(i)), 0., deck);
        }
        crowd(s, 16, [20., 0., 200., 6.], deck);
    }
    for i in 0..s.steps(70, 44, 14) {
        let z = -128. + 256. * (0.618 * i as f32).fract();
        let p = Vec2::new(
            bend(z) + if i % 2 == 0 { -1. } else { 1. } * (27. + 20. * odd(i)),
            z,
        );
        if on(1.06 * p, half) && p.y.abs() > 20. {
            bush(s, p, high(p) - 0.3, 3.5 + 3.5 * odd(i), i);
        }
    }
    bush(
        s,
        Vec2::new(150., 40.),
        high(Vec2::new(150., 40.)) - 0.3,
        14.,
        1,
    );
}

/// Kul-e Farah. A whole lot of people came here and did a procession, and then they carved all of them on the stones. There's two hundred on
/// one stone. I think they're still in the queue.
pub(super) fn farah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [180., 165.];
    let high = |p: Vec2| {
        let w = p.x.abs()
            - 46.
            - 30. * ease(-60., 90., p.y)
            - 8. * (0.03 * p.y + p.x.signum()).sin()
            - 3. * (0.09 * p.y).sin();
        let back = -p.y - 62. - 6. * (0.04 * p.x).sin();
        let d = w.max(back);
        LOW + 3.
            + (30. + 9. * slow(p, 0.03)) * ease(-3., 20., d)
            + 0.25 * (d - 12.).max(0.)
            + 3. * ease(-26., -4., d)
    };
    ground(s, half, [140, 128], high, |p, y, steep| {
        let scrub = mix([186, 166, 112], [146, 150, 88], 0.5 + 0.9 * slow(p, 0.05));
        let rock = mix(
            [206, 190, 166],
            [156, 138, 118],
            0.5 + 0.45 * (0.5 * y + (0.06 * p.x).sin()).sin(),
        );
        mix(scrub, rock, ease(0.45, 1.1, steep))
    });
    let c: Colour = [202, 184, 156];
    let figures = |s: &mut Site, [x0, x1]: [f32; 2], lo: f32, h: f32, n: usize| {
        for i in 0..if s.near() { n } else { 0 } {
            let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
            s.block(tone(c, 20), [x, 0.05, 0.3 * h, 0.3], lo, lo + 0.78 * h);
            s.block(tone(c, 24), [x, 0.05, 0.2 * h, 0.3], lo + 0.78 * h, lo + h);
        }
    };
    // Three big stones in the field and one on the cliff.
    for (i, (x, z, turn, w, h)) in [
        (-24., 6., 0.3, 13., 7.),
        (18., -14., -0.25, 15., 8.),
        (30., 44., -0.5, 10., 5.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let y = high(p);
        s.placed(p, turn, |s| {
            let c = tone(c, 4 * i as i32 - 6);
            s.taper(c, [0., -4.5, w, 9.], y - 2., y + h, [0.8 * w, 6.]);
            s.block(tone(c, -7), [0., -0.6, 0.86 * w, 1.6], y - 1., y + 0.8 * h);
            s.placed(Vec2::new(0., 0.2), 0., |s| {
                for r in 0..3 {
                    figures(
                        s,
                        [-0.4 * w, if r == 0 { 0.1 * w } else { 0.4 * w }],
                        y + 0.5 + 0.24 * h * r as f32,
                        0.2 * h,
                        [9, 15, 18][r],
                    );
                }
                // One big one. He's the king. You can tell because nobody else is allowed to be that size.
                s.block(
                    tone(c, 26),
                    [0.27 * w, 0.1, 0.11 * h + 0.3, 0.4],
                    y + 0.5,
                    y + 0.4 * h,
                );
                s.boulder(
                    tone(c, 28),
                    Vec2::new(0.27 * w, 0.1),
                    y + 0.39 * h,
                    0.07 * h,
                );
            });
        });
    }
    let z = -58.;
    let y = high(Vec2::new(0., -40.));
    s.block(tone(c, -4), [0., z - 2., 28., 12.], y - 3., y + 11.);
    s.placed(Vec2::new(0., z + 4.1), 0., |s| {
        for r in 0..4 {
            figures(
                s,
                [-12., 12.],
                y + 1.2 + 2. * r as f32,
                1.6,
                [20, 22, 22, 18][r],
            );
        }
        s.block(tone(c, 26), [2., 0.1, 1.1, 0.4], y + 4.6, y + 8.2);
    });
    for i in 0..26 {
        let p = Vec2::new(-60. + 120. * odd(i), -30. + 120. * odd(i + 30));
        if (p - Vec2::new(0., 4.)).length() > 40. {
            s.boulder(
                tone(c, (i as i32 * 7) % 21 - 16),
                p,
                high(p) - 0.8,
                1. + 2.2 * odd(i + 60),
            );
        }
    }
    for i in 0..s.steps(54, 34, 10) {
        let p = Vec2::new(
            -140. + 280. * (0.618 * i as f32).fract(),
            -20. + 150. * odd(i),
        );
        if on(1.06 * p, half) && (p - Vec2::new(0., 4.)).length() > 46. {
            bush(s, p, high(p) - 0.3, 3. + 3. * odd(i), i);
        }
    }
    if now {
        crowd(s, 5, [0., 12., 30., 10.], high(Vec2::new(0., 12.)));
    } else {
        // The real ones, going the same way.
        for i in 0..44 {
            let t = i as f32 / 43.;
            let p = Vec2::new(-4. + 16. * (4.5 * t).sin(), 118. - 104. * t);
            crowd(s, 1, [p.x, p.y, 0.5, 0.5], high(p));
        }
        for i in 0..18 {
            let p = Vec2::new(
                12. + 7. * odd(i) + 14. * (0.2 * i as f32).sin(),
                40. + 3.6 * i as f32,
            );
            beast(
                s,
                Beast {
                    coat: [[226, 216, 200], [126, 98, 78]][i % 2],
                    size: [0.9, 0.65, 0.35],
                    horns: 0.3,
                },
                p,
                -0.5 * PI,
                high(p),
            );
        }
        s.block(
            tone(c, -20),
            [0., -30., 3.4, 2.4],
            high(Vec2::new(0., -30.)) - 1.,
            high(Vec2::new(0., -30.)) + 1.5,
        );
        s.light(
            [246, 166, 72],
            Vec3::new(0., high(Vec2::new(0., -30.)) + 1.4, -29.5),
            Vec2::Y,
            [1.2, 2.2],
            true,
        );
    }
}

/// Siraf. It was so rich that the houses were made of wood from Africa. Then there was an earthquake, and the sea came
/// to have a look, and it's still got half of it.
pub(super) fn siraf(s: &mut Site) {
    let phase = s.phase;
    let rich = phase == Some("built");
    let half = [220., 190.];
    let shore = |x: f32| {
        46. + 7. * (0.022 * x).sin() + 3. * (0.06 * x + 1.).sin() - if rich { 0. } else { 16. }
    };
    let high = |p: Vec2| {
        let d = shore(p.x) - p.y;
        LOW + 3.2 * ease(0., 12., d)
            + 9. * ease(40., 76., d)
            + 46. * ease(92., 150., d + 13. * slow(p, 0.03))
            + 2. * slow(p, 0.06) * ease(80., 110., d)
    };
    ground(s, half, [150, 132], high, |p, y, steep| {
        let d = shore(p.x) - p.y;
        if d < 0. {
            return mix([106, 176, 172], [46, 116, 142], ease(0., -50., d));
        }
        let rock = mix(
            [206, 178, 136],
            [172, 138, 102],
            0.5 + 0.45 * (0.35 * y + 2. * (0.04 * p.x).sin()).sin(),
        );
        mix(
            mix([226, 206, 168], dust(p), ease(2., 16., d)),
            rock,
            ease(0.35, 1., steep),
        )
    });
    let c: Colour = [214, 186, 146];
    let y = LOW + 3.2;
    // The mosque. It's on a box, so that when the sea came it had to ask.
    let m = Vec2::new(-30., if rich { 6. } else { -6. });
    s.block(tone(c, -6), [m.x, m.y, 52., 44.], LOW, y + 2.);
    let lo = y + 2.;
    for (r, h) in [
        ([0., -21., 52., 2.], 6.),
        ([-25., 0., 2., 44.], 6.),
        ([25., -12., 2., 20.], 6.),
        ([25., 12., 2., 20.], 6.),
        ([0., 21., 52., 2.], 6.),
    ] {
        let r = [m.x + r[0], m.y + r[1], r[2], r[3]];
        if rich {
            s.block(tone(c, 4), r, lo - 1., lo + h);
        } else {
            s.broken(tone(c, -2), r, lo - 0.5, 1.5);
        }
    }
    for i in 0..30 {
        let p = m + Vec2::new(-20. + 8. * (i % 6) as f32, -17. + 8.2 * (i / 6) as f32);
        if (i % 6) > 1 && (i % 6) < 5 && (1..4).contains(&(i / 6)) {
            continue;
        }
        let h = if rich { 4.6 } else { 0.5 + 0.9 * odd(i) };
        s.block(tone(c, 9), [p.x, p.y, 1.4, 1.4], lo - 0.3, lo + h);
    }
    if rich {
        for r in [
            [0., -15., 50., 11.],
            [-20., 3., 10., 34.],
            [20., 3., 10., 34.],
        ] {
            s.block(
                tone(c, 12),
                [m.x + r[0], m.y + r[1], r[2], r[3]],
                lo + 4.5,
                lo + 5.6,
            );
        }
        let p = m + Vec2::new(28.5, -14.);
        s.block(tone(c, 8), [p.x, p.y, 5.5, 5.5], LOW, lo + 15.);
        s.dome_on(tone(c, 14), [p.x, p.y], lo + 14.9, 2.4, 2.4);
    }
    for i in 0..84 {
        let p = Vec2::new(
            -158. + 23. * (i % 14) as f32 + 5. * odd(i),
            shore(-158. + 23. * (i % 14) as f32) - 14. - 15.5 * (i / 14) as f32,
        );
        if (p - m).abs().max_element() < 38. || !on(1.08 * p, half) {
            continue;
        }
        let g = high(p);
        let c = tone([222, 198, 160], (i as i32 * 7) % 21 - 11);
        if rich {
            // Four floors, with teak. Some of them cost thirty thousand dinars. It's a lot, but you could see the boats.
            let h = 7. + 7. * odd(i + 5);
            s.block(c, [p.x, p.y, 13., 11.5], g - 3., g + h);
            s.block(
                [132, 92, 62],
                [p.x, p.y, 13.6, 12.1],
                g + h - 0.5,
                g + h + 0.15,
            );
            for t in 0..(h / 3.2) as usize {
                panes(
                    s,
                    [112, 78, 54],
                    [p.x - 6., p.x + 6.],
                    [g + 1. + 3.2 * t as f32, p.y + 5.75],
                    [1.1, 1.7],
                    4,
                );
            }
        } else if i % 2 == 0 {
            rooms(s, tone(c, -8), [p.x, p.y, 13., 11.], g - 0.8, 1.9);
        } else if phase == Some("now") && i % 4 == 1 {
            s.block(tone(c, 9), [p.x, p.y, 11., 10.], g - 3., g + 4.);
        }
    }
    // Graves, all cut in the hill like ice-cube trays. They're empty. They were for rain as well, I think. It's good to have two jobs.
    for i in 0..60 {
        let p = Vec2::new(
            60. + 7. * (i % 12) as f32,
            shore(60. + 7. * (i % 12) as f32) - 82. - 5.5 * (i / 12) as f32,
        );
        s.block(
            [112, 92, 72],
            [p.x, p.y, 2.2, 3.8],
            high(p) - 1.5,
            high(p) + 0.45,
        );
    }
    if phase == Some("now") {
        // The sheikh's castle. It's the new bit, and it's two hundred years old.
        let p = Vec2::new(96., shore(96.) - 52.);
        let g = high(p);
        s.block([236, 214, 172], [p.x, p.y, 30., 24.], g - 6., g + 9.);
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            s.post(
                [242, 222, 182],
                p + Vec2::new(15. * a, 12. * b),
                &[(3.8, g - 6.), (3.4, g + 11.)],
                s.steps(14, 10, 6),
            );
        }
        for t in 0..2 {
            panes(
                s,
                SHADE,
                [p.x - 12., p.x + 12.],
                [g + 1. + 4.2 * t as f32, p.y + 12.],
                [1.3, 2.4],
                7,
            );
        }
    }
    for i in 0..if rich { 11 } else { 4 } {
        let x = -130. + if rich { 26. } else { 70. } * i as f32;
        dhow(
            s,
            Vec2::new(x, shore(x) + 22. + 26. * odd(i)),
            0.4 + 2. * odd(i + 4),
            LOW,
        );
    }
    if rich {
        crowd(s, 40, [0., 36., 190., 8.], y - 1.4);
        crowd(s, 12, [m.x, m.y + 2., 20., 20.], lo);
    } else {
        crowd(s, 6, [m.x, m.y + 2., 30., 26.], lo);
    }
    for i in 0..s.steps(20, 14, 5) {
        let x = -150. + 300. * (0.618 * i as f32).fract();
        palm(s, Vec2::new(x, shore(x) - 6.), y - 1.6, 7. + 4. * odd(i));
    }
}
