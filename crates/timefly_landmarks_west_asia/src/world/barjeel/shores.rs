//! The ones that are wet, or were, or are about to be.
use super::*;

/// Sea that's pale by the edge and dark where you'd have to swim.
fn sea(far: f32) -> Colour {
    mix([112, 198, 190], [34, 96, 142], ease(0., 46., far))
}

/// Sir Bu Nair. It's a big lump of salt that came up from under the sea for a look and never went back. The turtles use the
/// bottom corner.
pub(super) fn nair(s: &mut Site) {
    let half = [190., 160.];
    let shore = |p: Vec2| 34. - p.y + 9. * (0.021 * p.x + 0.6).sin() + 2. * (0.09 * p.x).sin();
    let high = |p: Vec2| {
        let e = shore(p);
        let side = ease(0.97, 0.74, (p / Vec2::from(half)).length());
        let lump = 0.5
            + 0.3 * (0.045 * p.x + 0.02 * p.y).sin()
            + 0.2 * (0.1 * p.x - 0.07 * p.y + 1.).sin();
        LOW + side * (2. * ease(0., 12., e) + 26. * ease(34., 120., e) * lump)
    };
    ground(s, half, [140, 118], high, |p, y, steep| {
        let e = shore(p);
        if e < 0. {
            let reef = ease(0.3, 0.8, slow(p, 0.07)) * ease(-50., -14., e);
            return mix(sea(-e), [86, 132, 118], 0.6 * reef);
        }
        let beach = mix([250, 238, 214], [228, 204, 168], ease(3., 26., e));
        // It's got every colour in, because it's from the bottom of everything.
        let t = 0.5 + 0.9 * slow(p, 0.035);
        let hill = mix([146, 82, 74], [122, 98, 112], ease(0.2, 0.6, t));
        let hill = mix(hill, [206, 166, 112], ease(0.66, 0.9, t));
        let hill = mix(
            hill,
            [226, 218, 208],
            ease(0.78, 0.95, slow(p + Vec2::splat(40.), 0.06)),
        );
        let c = mix(beach, hill, ease(LOW + 2.4, LOW + 5., y));
        mix(c, [102, 62, 62], ease(0.7, 1.5, steep))
    });
    let shell: [Colour; 3] = [[152, 106, 62], [122, 96, 62], [106, 112, 72]];
    for i in 0..18 {
        let x = -118. + 236. * (0.618 * i as f32).fract();
        let Some(z) = (0..70)
            .map(|k| 56. - k as f32)
            .find(|z| shore(Vec2::new(x, *z)) > 3.)
        else {
            continue;
        };
        let p = Vec2::new(x, z - 16. * odd(i));
        let y = high(p);
        if i % 2 == 0 {
            s.ring([236, 218, 186], p, [1., 2.], y - 0.3, y + 0.26);
        }
        s.placed(p, 0.5 * PI + 0.8 * (odd(i) - 0.5), |s| {
            s.post(
                shell[i % 3],
                Vec2::ZERO,
                &[(0.55, y), (0.48, y + 0.28), (0., y + 0.54)],
                8,
            );
            s.block([156, 136, 96], [-0.66, 0., 0.34, 0.22], y + 0.1, y + 0.32);
            if s.near() {
                for v in [-1., 1.] {
                    s.block(
                        [132, 112, 76],
                        [-0.26, 0.58 * v, 0.24, 0.5],
                        y + 0.02,
                        y + 0.14,
                    );
                    // The drag marks. It looks like somebody's been posting a table.
                    s.block(
                        [216, 194, 158],
                        [2.6, 0.42 * v, 4., 0.16],
                        y - 0.2,
                        y + 0.05,
                    );
                }
            }
        });
    }
    for i in 0..90 {
        let p = Vec2::new(-120. + 240. * odd(i), -64. + 84. * odd(i + 90));
        if shore(p) > 16. && on(p, half) {
            let c: Colour = [[236, 234, 228], [96, 86, 82]][i % 2];
            bird(s, c, p, 6. * odd(i + 4), high(p), 0.16);
        }
    }
    for i in 0..26 {
        let p = Vec2::new(-110. + 220. * odd(i), 40. + 34. * odd(i + 60));
        bird(
            s,
            WHITE,
            p,
            6. * odd(i + 7),
            LOW + 10. + 9. * odd(i + 30),
            0.,
        );
    }
    for i in 0..s.steps(50, 34, 10) {
        let p = Vec2::new(-120. + 240. * odd(i + 2), -50. + 66. * odd(i + 130));
        if shore(p) > 24. && on(p, half) {
            bush(s, p, high(p), 1. + 0.8 * odd(i), i);
        }
    }
    crowd(s, 5, [20., 6., 12., 6.], high(Vec2::new(20., 6.)) + 0.1);
    let p = Vec2::new(-30., -92.);
    thorn(s, p, high(p), 11.);
}

/// How far you are from the crack between two slabs of salt, and which slab you're on.
fn crack(p: Vec2, wide: f32) -> (f32, usize) {
    let q = p / wide;
    let at = |i: i32, j: i32| {
        let n = (i.rem_euclid(61) * 61 + j.rem_euclid(61)) as usize;
        (
            Vec2::new(i as f32 + odd(n + 3), j as f32 + odd(n + 4001)),
            n,
        )
    };
    let (a, b) = (q.x.floor() as i32, q.y.floor() as i32);
    let (mut best, mut next, mut who) = (9f32, 9f32, 0);
    for i in a - 1..=a + 1 {
        for j in b - 1..=b + 1 {
            let (c, n) = at(i, j);
            let d = (q - c).length();
            if d < best {
                (next, best, who) = (best, d, n);
            } else if d < next {
                next = d;
            }
        }
    }
    (wide * (next - best), who)
}

/// The sabkha. It's flat. It's so flat the sea gets lost on it. I walked for an hour and it was the same bit.
pub(super) fn sabkha(s: &mut Site) {
    let half = [120., 110.];
    let pit = Vec2::new(0., 8.);
    let hole = |p: Vec2| (p.x - pit.x).abs() < 6.6 && (p.y - pit.y).abs() < 4.6;
    let y = LOW + 3.4;
    let pool = |p: Vec2| (p - Vec2::new(-46., 22.)).length() - 20. - 5. * (0.2 * p.x).sin();
    let high = |p: Vec2| {
        let side = ease(0.97, 0.76, (p / Vec2::from(half)).length());
        let (d, _) = crack(p, 9.);
        let lip = 0.22 * ease(1.5, 0.2, d) * ease(0., 6., pool(p));
        LOW + side * if hole(p) { 0.6 } else { 3.4 + lip }
    };
    ground(s, half, [172, 158], high, |p, _, _| {
        let (d, n) = crack(p, 9.);
        let c = mix([216, 198, 170], [196, 172, 142], odd(n + 11));
        let c = mix(c, [246, 242, 234], ease(1.6, 0.3, d));
        // Mats made of things too small to see. They've been living here longer than anybody, and they've only done a mat.
        let w = pool(p);
        let mat = mix([62, 82, 62], [92, 76, 72], 0.5 + slow(p, 0.2));
        mix(
            mat,
            mix([246, 242, 234], c, ease(3., 9., w)),
            ease(-2., 3., w),
        )
    });
    // A hole, so you can see what it's made of. It's like a cake, if you'd got salt and sugar the wrong way round.
    let deep: [(Colour, f32, f32); 4] = [
        ([126, 124, 112], 0.4, 1.3),
        ([46, 62, 50], 1.28, 1.7),
        ([226, 214, 188], 1.68, 2.6),
        ([250, 246, 240], 2.58, 3.46),
    ];
    for (i, (c, lo, hi)) in deep.into_iter().enumerate() {
        let out = 0.02 * i as f32;
        for v in [-1., 1.] {
            if v < 0. {
                s.block(
                    c,
                    [pit.x, pit.y + v * (5. - out), 15., 1.6],
                    LOW + lo,
                    LOW + hi,
                );
            }
            s.block(
                c,
                [pit.x + v * (7. - out), pit.y, 1.6, 10.],
                LOW + lo,
                LOW + hi,
            );
        }
    }
    s.block(
        [112, 166, 162],
        [pit.x, pit.y, 13., 9.],
        LOW + 0.3,
        LOW + 0.72,
    );
    for i in 0..8 {
        let a = Vec2::new(-5.2 + 1.5 * i as f32, pit.y - 4.16);
        s.boulder(WHITE, a, LOW + 2.7, 0.24 + 0.1 * odd(i));
    }
    s.placed(pit + Vec2::new(3.2, -3.9), 0., |s| {
        for x in [-0.3, 0.3] {
            s.block(OAK, [x, 0., 0.1, 0.1], LOW + 0.6, y + 1.2);
        }
        for k in 0..8 {
            s.block(
                OAK,
                [0., 0., 0.6, 0.08],
                LOW + 1. + 0.4 * k as f32,
                LOW + 1.08 + 0.4 * k as f32,
            );
        }
    });
    // Somebody who likes salt has been camping.
    let p = Vec2::new(18., -4.);
    for v in [-1., 1.] {
        for u in [-1., 1.] {
            s.block(
                OAK,
                [p.x + 2. * u, p.y + 1.6 * v, 0.1, 0.1],
                y - 0.3,
                y + 2.4,
            );
        }
    }
    s.hipped([236, 226, 196], [p.x, p.y, 5., 4.2], [y + 2.3, y + 3.3]);
    s.block(OAK, [p.x, p.y, 2., 0.9], y + 0.7, y + 0.8);
    for i in 0..5 {
        s.boulder(
            [[226, 206, 176], WHITE, [72, 82, 66]][i % 3],
            Vec2::new(p.x - 0.8 + 0.4 * i as f32, p.y),
            y + 0.76,
            0.13,
        );
    }
    let p = Vec2::new(24., 10.);
    s.block([156, 156, 160], [p.x, p.y, 0.16, 0.16], y - 0.5, y + 6.2);
    s.block([226, 96, 62], [p.x + 0.7, p.y, 1.3, 0.06], y + 5.2, y + 6.);
    crowd(s, 4, [10., 0., 16., 5.], y + 0.2);
    for i in 0..22 {
        let p = Vec2::new(-46. + 30. * (odd(i) - 0.5), 22. + 26. * (odd(i + 50) - 0.5));
        bird(s, [236, 172, 166], p, 6. * odd(i), high(p), 0.9);
    }
}

/// Dubai, the bit by the creek that's older than the lifts. There's a hole in the roof and the wind comes down it. I came down it
/// too. Nobody had said it was just for wind.
pub(super) fn dubai(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [88., 84.];
    let y = LOW + 2.4;
    flat(s, half, 2.4, |p| {
        if now {
            mix([206, 188, 160], [188, 168, 140], 0.5 + 0.8 * slow(p, 0.09))
        } else {
            sand(p)
        }
    });
    let c: Colour = [226, 202, 166];
    for (i, (x, z, l, w)) in [
        (-34., 26., 20., 16.),
        (-10., 28., 18., 15.),
        (13., 26., 19., 17.),
        (37., 27., 19., 16.),
        (-35., 4., 18., 18.),
        (-11., 5., 21., 17.),
        (14., 3., 20., 18.),
        (38., 4., 17., 18.),
        (-33., -20., 21., 18.),
        (-8., -20., 19., 20.),
        (15., -21., 18., 18.),
        (38., -20., 20., 17.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = tone(c, (i as i32 * 7) % 23 - 12);
        let p = Vec2::new(x, z);
        let h = if i % 3 == 1 { 4.6 } else { 7.6 };
        yard(s, c, p, 0., [l, w], [y, h]);
        let q = p + Vec2::new([-0.5, 0.5][i % 2] * (l - 3.8), -0.5 * (w - 3.8));
        let top = if i == 5 { 15. } else { h + 5.4 + 1.4 * odd(i) };
        barjeel(s, tone(c, 5), q, 3.6, [y, y + top]);
        if i % 4 == 2 {
            let q = p + Vec2::new(-0.5 * (l - 3.8), 0.5 * (w - 3.8));
            barjeel(s, tone(c, 5), q, 3.3, [y, y + h + 5.]);
        }
        if now && i % 2 == 0 {
            bush(s, p, y, 5.5, i);
        }
    }
    if now {
        for i in 0..8 {
            let p = Vec2::new(-32. + 9.4 * i as f32, 41.);
            s.post([226, 216, 196], p, &[(1.7, y + 2.3), (0., y + 3.1)], 8);
            s.block(OAK, [p.x, p.y, 0.1, 0.1], y, y + 2.5);
            s.block(OAK, [p.x, p.y, 1.1, 1.1], y + 0.66, y + 0.76);
        }
    } else {
        for i in 0..26 {
            let p = Vec2::new(-36. + 72. * odd(i), 39. + 7. * odd(i + 9));
            let bag: [Colour; 3] = [[206, 182, 136], [176, 132, 92], [226, 212, 176]];
            s.taper(
                bag[i % 3],
                [p.x, p.y, 1.1, 0.8],
                y - 0.2,
                y + 0.9,
                [0.7, 0.5],
            );
        }
        let donkey = Beast {
            coat: [146, 126, 106],
            size: [1.3, 1., 0.5],
            horns: 0.,
        };
        for i in 0..7 {
            let p = Vec2::new(-30. + 10. * i as f32, 15.4 + 0.8 * odd(i));
            beast(s, donkey, p, 0.1, y);
        }
    }
    crowd(s, 26, [0., 42., 76., 8.], y);
    crowd(s, 14, [0., 15.6, 78., 2.], y);
    for (i, x) in [-46., 47., 2.].into_iter().enumerate() {
        palm(s, Vec2::new(x, 44. - 2. * i as f32), y, 8. + i as f32);
    }
}

/// Jazirat al-Hamra. Everybody went out one day and didn't come back for it. I've been in every house. It wasn't me that did the
/// roofs.
pub(super) fn hamra(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [104., 96.];
    let y = LOW + 2.6;
    flat(s, half, 2.6, |p| {
        let c = mix(sand(p), [232, 216, 188], 0.5 + slow(p, 0.07));
        mix(
            c,
            [150, 148, 98],
            if now {
                ease(0.5, 0.95, slow(p, 0.11))
            } else {
                0.
            },
        )
    });
    let c = CORAL;
    // The fort. It's got a square tower for some days and a round one for others.
    let f = [-34., -20., 26., 24.];
    box_wall(s, c, f, y, if now { 3.4 } else { 5. });
    let p = Vec2::new(f[0] + 11., f[1] - 10.);
    s.taper(
        tone(c, 6),
        [p.x, p.y, 6.2, 6.2],
        y - 1.,
        y + 10.,
        [5.4, 5.4],
    );
    box_wall(s, tone(c, 6), [p.x, p.y, 4.4, 4.4], y + 8., 3.);
    drum(s, tone(c, -4), Vec2::new(f[0] - 13.4, f[1]), 3.2, [y, 8.6]);
    if s.near() {
        for k in 0..2 {
            s.light(
                SHADE,
                Vec3::new(p.x, y + 4. + 3. * k as f32, p.y + 3.1),
                Vec2::Y,
                [0.7, 1.2],
                true,
            );
        }
    }
    // The mosque, and its minaret's an upside-down ice cream.
    let m = Vec2::new(14., -14.);
    let c: Colour = [236, 226, 206];
    s.block(c, [m.x, m.y, 20., 11.], y - 1., y + 4.2);
    s.block(tone(c, -12), [m.x, m.y, 20.8, 11.8], y + 4.1, y + 4.5);
    for i in 0..5 {
        s.light(
            SHADE,
            Vec3::new(m.x - 7.6 + 3.8 * i as f32, y, m.y + 5.55),
            Vec2::Y,
            [2.1, 3.2],
            true,
        );
    }
    let p = m + Vec2::new(12.4, 7.4);
    s.post(
        c,
        p,
        &[
            (1.5, y - 1.),
            (1.3, y + 2.4),
            (0.9, y + 5.2),
            (0.5, y + 7.),
            (0., y + 8.2),
        ],
        s.steps(16, 12, 8),
    );
    for a in [0.2, 1.8, 3.4, 5.] {
        let q = Vec2::from_angle(a);
        let at = p + 1.04 * q;
        s.light(SHADE, Vec3::new(at.x, y + 4., at.y), q, [0.5, 0.9], true);
    }
    // The pearl people's house. Three towers, all for wind, and it still isn't enough wind.
    let p = Vec2::new(32., 24.);
    yard(s, CORAL, p, 0., [24., 22.], [y, 7.]);
    for (x, z) in [(-10., -9.), (10., -9.), (-10., 9.)] {
        let q = p + Vec2::new(x, z);
        barjeel(s, tone(CORAL, 7), q, 3.6, [y, y + 12.6]);
    }
    for i in 0..26 {
        let p = Vec2::new(
            -56. + 19. * (i % 6) as f32 + 3. * odd(i),
            10. + 15. * (i / 6) as f32 - if i > 17 { 90. } else { 0. },
        );
        let p = if i > 17 {
            Vec2::new(p.x, -48. + 3. * odd(i))
        } else {
            p
        };
        if !on(p, half)
            || (p - Vec2::new(32., 24.))
                .abs()
                .cmplt(Vec2::new(20., 18.))
                .all()
        {
            continue;
        }
        let c = tone(CORAL, (i as i32 * 11) % 27 - 14);
        let (l, w) = (9. + 3. * odd(i + 5), 7. + 2. * odd(i + 6));
        if now {
            let t = 0.8;
            for k in [-0.5, 0.5] {
                s.broken(c, [p.x, p.y + k * (w - t), l, t], y, 2.4);
                s.broken(c, [p.x + k * (l - t), p.y, t, w - 2. * t], y, 2.2);
            }
            if i % 4 == 1 {
                bush(s, p, y, 3.6, i);
            }
        } else if i % 5 == 3 {
            areesh(s, p, 0.1 * odd(i), y);
        } else {
            yard(s, c, p, 0., [l + 2., w + 2.], [y, 3.6]);
        }
    }
    bits(
        s,
        CORAL,
        if now { 110 } else { 12 },
        [0., 10., 120., 90.],
        y,
    );
    for i in 0..if now { 0 } else { 5 } {
        hull(s, Vec2::new(-30. + 12. * i as f32, 57.), 0.3 * odd(i), y);
    }
    for i in 0..9 {
        let p = Vec2::new(-64. + 15.5 * i as f32, 3. + 5. * odd(i));
        if on(p, half) {
            palm(s, p, y, 6.5 + 2.5 * odd(i));
        }
    }
    palm(s, Vec2::new(-16., -36.), y, 13.);
    crowd(s, if now { 7 } else { 40 }, [4., 3., 90., 8.], y);
    for i in 0..8 {
        let p = Vec2::new(-20. + 5. * i as f32, 1. + 4. * odd(i));
        beast(s, GOAT, p, 6. * odd(i), y);
    }
}
