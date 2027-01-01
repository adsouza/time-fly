//! Where people lived, and what they drew on it.
use super::*;

/// The White Lady, on the Brandberg. She isn't a lady and she isn't white. Somebody was guessing. `+z` is the way in.
pub(super) fn brandberg(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 98.];
    let high = |p: Vec2| {
        let up = ease(4., -70., p.y + 7. * (0.05 * p.x).sin());
        let side = ease(34., 92., p.x.abs());
        LOW + 1.4 + 26. * up + 18. * side + 1.3 * slow(p, 0.1) * ease(0., 0.2, up + side)
    };
    ground(s, half, [110, 98], high, |p, _, steep| {
        let c = mix([196, 128, 92], [166, 104, 78], 0.5 + 0.8 * slow(p, 0.06));
        let sand = [222, 184, 138];
        mix(
            mix(sand, c, ease(1., 5., high(p) - LOW - 1.4)),
            [142, 88, 70],
            ease(0.5, 1.1, steep),
        )
    });
    let c: Colour = [186, 116, 86];
    for i in 0..s.steps(130, 90, 40) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.76 * odd(i + 300).sqrt());
        let q = p - Vec2::new(0., 4.);
        if q.length() > 17. && !(p.y > 0. && p.x.abs() < 16.) {
            s.boulder(
                tone(c, (i % 4) as i32 * 9 - 16),
                p,
                high(p) - 0.8,
                1.6 + 3. * odd(i + 60),
            );
        }
    }
    // The shelter. It's a great big stone leaning on another great big stone.
    let y = high(Vec2::new(0., 6.));
    s.block(tone(c, -4), [0., -5.6, 17., 4.], y - 1., y + 5.6);
    for (i, (x, z, r)) in [(-5.6, -4.8, 6.6), (5.4, -5.2, 7.), (0., -4., 6.)]
        .into_iter()
        .enumerate()
    {
        s.boulder(tone(c, 7 * i as i32 - 6), Vec2::new(x, z), y + 7.6, r);
    }
    for side in [-1., 1.] {
        s.boulder(tone(c, -10), Vec2::new(9.6 * side, -3.), y - 1., 4.);
    }
    let wall = -3.56;
    for i in 0..11 {
        let x = -6.6 + 1.3 * i as f32;
        painted(
            s,
            [x, wall],
            y + 1.5 + 0.9 * odd(i),
            0.8 + 0.3 * odd(i + 3),
            i,
        );
    }
    if now {
        for i in 0..9 {
            let a = -7. + 1.75 * i as f32;
            s.block([86, 86, 90], [a, 1., 0.1, 0.1], y - 0.3, y + 1.2);
        }
        s.rod(
            [86, 86, 90],
            Vec3::new(-7., y + 1.1, 1.),
            Vec3::new(7., y + 1.1, 1.),
            0.05,
        );
        folk(s, &[(-2., 3.), (-0.6, 3.6), (1., 3.), (4., 5.)], y);
    } else {
        for (r, v, c) in [(0.8, 1.1, [226, 122, 46]), (0.5, 1.8, [246, 192, 76])] {
            s.post(c, Vec2::new(4., 6.), &[(r, y - 0.2), (0., y + v)], 6);
        }
        folk(
            s,
            &[(-3., -2.), (2., 5.), (6., 5.4), (5.4, 8.), (2.4, 8.2)],
            y,
        );
    }
    for i in 0..6 {
        let p = Vec2::new(-12. + 24. * (i % 2) as f32, 24. + 11. * i as f32);
        if p.y < 78. {
            thorn(s, p, high(p), 4. + 2. * odd(i));
        }
    }
}

/// Somebody painted, in the middle of going somewhere.
fn painted(s: &mut Site, [x, z]: [f32; 2], y: f32, k: f32, i: usize) {
    let c: Colour = [[122, 48, 38], [236, 226, 206], [62, 48, 44], [172, 82, 52]][i % 4];
    let d = 0.07;
    if i % 3 == 2 {
        // That one's a gemsbok with somebody's legs.
        s.block(c, [x, z, 0.9 * k, d], y + 0.4 * k, y + 0.7 * k);
        for a in [-0.36, 0.36] {
            s.block(c, [x + a * k, z, 0.1 * k, d], y, y + 0.44 * k);
        }
        s.block(c, [x + 0.52 * k, z, 0.1 * k, d], y + 0.6 * k, y + 1.2 * k);
        return;
    }
    s.block(c, [x, z, 0.22 * k, d], y + 0.44 * k, y + k);
    s.block(c, [x, z, 0.2 * k, d], y + 1.02 * k, y + 1.22 * k);
    for a in [-0.14, 0.14] {
        s.block(c, [x + a * k, z, 0.1 * k, d], y, y + 0.48 * k);
    }
    s.block(c, [x + 0.24 * k, z, 0.3 * k, d], y + 0.74 * k, y + 0.82 * k);
}

/// Nyae Nyae. The Ju/'hoansi live here, and they've been good at it for longer than anybody's been good at anything.
pub(super) fn nyae(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [116., 104.];
    let high = |p: Vec2| LOW + 0.9 + 0.5 * slow(p, 0.04);
    ground(s, half, [84, 76], high, |p, _, _| {
        let yard = ease(34., 20., p.length());
        mix(gold(p), [222, 200, 166], yard)
    });
    for i in 0..9 {
        let a = 0.3 + 0.52 * i as f32;
        let p = Vec2::from_angle(a + PI) * 17.;
        if now && i % 3 == 1 {
            s.block(
                [206, 176, 136],
                [p.x, p.y, 4.6, 3.8],
                high(p) - 0.4,
                high(p) + 2.3,
            );
            s.ridged(THATCH, [p.x, p.y, 5.8, 5.], high(p) + 2.2, 1.6);
            s.block(
                [86, 72, 62],
                [p.x, p.y + 1.9, 1., 0.2],
                high(p),
                high(p) + 1.8,
            );
        } else {
            drinks::grass_house(s, p, high(p), 1.8);
        }
    }
    for (x, z) in [(0., 0.), (-7., 3.)] {
        let p = Vec2::new(x, z);
        let y = high(p);
        for (r, v, c) in [(0.6, 0.8, [226, 122, 46]), (0.36, 1.4, [246, 192, 76])] {
            s.post(c, p, &[(r, y - 0.2), (0., y + v)], 6);
        }
    }
    for i in 0..17 {
        let p = Vec2::from_angle(0.37 * i as f32) * (3. + 7. * odd(i));
        folk(s, &[(p.x, p.y)], high(p));
    }
    let p = Vec2::new(-46., -40.);
    fat_tree(s, p, high(p), 19.);
    for i in 0..s.steps(70, 70, 26) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::new(93., 83.) * (0.4 + 0.6 * odd(i).sqrt());
        if p.length() > 33. && p.distance(Vec2::new(-46., -40.)) > 15. {
            if i % 3 == 0 {
                bush(s, p, high(p), 4. + 2.4 * odd(i + 2), i);
            } else {
                thorn(s, p, high(p), 4. + 2.6 * odd(i + 2));
            }
        }
    }
    if now {
        for i in 0..8 {
            let p = Vec2::new(36. + 18. * odd(i), 14. + 20. * odd(i + 20));
            cow(s, p, TAU * odd(i), high(p), i);
        }
    } else {
        for i in 0..4 {
            let p = Vec2::new(44. + 9. * i as f32, -26. + 9. * odd(i));
            giraffe(s, p, 2. + odd(i), high(p));
        }
    }
}

/// A baobab. It looks like it's been put in the wrong way up, and it's too old to do anything about it.
fn fat_tree(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c: Colour = [176, 152, 138];
    s.post(
        c,
        p,
        &[
            (0.19 * h, lo - 0.6),
            (0.17 * h, lo + 0.3 * h),
            (0.1 * h, lo + 0.56 * h),
        ],
        10,
    );
    for k in 0..7 {
        let v = Vec2::from_angle(0.9 * k as f32) * (0.3 + 0.1 * odd(k)) * h;
        let y = lo + (0.78 + 0.07 * (k % 3) as f32) * h;
        s.rod(
            c,
            Vec3::new(p.x, lo + 0.48 * h, p.y),
            Vec3::new(p.x + v.x, y, p.y + v.y),
            0.04 * h,
        );
        s.boulder([122, 142, 82], p + v, y - 0.08 * h, 0.12 * h);
    }
}

/// Toutswemogala. It's a hill with a flat top and it was all cows. You could tell how rich somebody was by the smell.
pub(super) fn toutswe(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let half = [370., 200.];
    let d = |p: Vec2| {
        let a = p.to_angle();
        (p / Vec2::new(286., 108.)).length() * (1. + 0.06 * (3. * a).sin() + 0.03 * (8. * a).cos())
    };
    let high = |p: Vec2| LOW + 1. + 0.6 * slow(p, 0.03) + 42. * ease(1.02, 0.66, d(p));
    ground(s, half, [160, 88], high, |p, _, steep| {
        let low = mix([152, 148, 86], [182, 132, 92], 0.5 + 0.8 * slow(p, 0.03));
        let top = mix(
            gold(p),
            [196, 172, 132],
            if busy { ease(0.66, 0.3, d(p)) } else { 0.2 },
        );
        mix(
            mix(top, low, ease(0.6, 1., d(p))),
            [136, 96, 76],
            ease(0.5, 0.9, steep),
        )
    });
    let y = |p: Vec2| high(p);
    // The dung's gone like glass. They burned it, or it caught. It's the only bit of ground that's been a cow.
    let yard = Vec2::new(-8., 0.);
    s.post(
        if busy { [112, 86, 66] } else { [186, 180, 166] },
        yard,
        &[(23., y(yard) - 1.6), (21., y(yard) + 0.7)],
        26,
    );
    if busy {
        for i in 0..s.steps(70, 50, 30) {
            let a = TAU * i as f32 / s.steps(70, 50, 30) as f32;
            if (a - 1.57).abs() > 0.14 {
                let p = yard + Vec2::from_angle(a) * 23.;
                let v = y(p);
                s.block(
                    tone(OAK, (i % 3) as i32 * 8),
                    [p.x, p.y, 1.2, 1.2],
                    v - 0.6,
                    v + 1.9,
                );
            }
        }
        for i in 0..40 {
            let p = yard + Vec2::from_angle(2.4 * i as f32) * (2. + 17. * odd(i).sqrt());
            cow(s, p, TAU * odd(i + 50), y(yard) + 0.7, i);
        }
        for i in 0..28 {
            let a = 0.45 * i as f32;
            let p = yard + Vec2::from_angle(a) * Vec2::new(1.5, 1.) * (38. + 13. * (i % 2) as f32);
            if d(p) < 0.62 {
                hut(s, p, y(p) - 0.1, 2.8);
            }
        }
        for i in 0..20 {
            let p =
                yard + Vec2::from_angle(0.7 * i as f32) * Vec2::new(1.4, 1.) * (29. + 5. * odd(i));
            folk(s, &[(p.x, p.y)], y(p));
        }
    } else {
        for i in 0..16 {
            let a = 0.45 * i as f32;
            let p = yard + Vec2::from_angle(a) * Vec2::new(1.5, 1.) * (38. + 13. * (i % 2) as f32);
            if d(p) < 0.62 {
                let v = y(p);
                s.post([172, 142, 112], p, &[(2.9, v - 0.6), (2.7, v + 0.6)], 10);
            }
        }
        folk(
            s,
            &[(20., 6.), (21.4, 7.), (40., -6.)],
            y(Vec2::new(21., 6.)),
        );
    }
    // The wall across the thin end, for saying this is the top.
    for i in 0..12 {
        let p = Vec2::new(150. + 2. * (i as f32 * 0.9).sin(), -27.5 + 5. * i as f32);
        if (i == 6 || i == 5) && d(p) < 0.9 {
            continue;
        }
        let h = if busy { 1.7 } else { 0.8 + 0.7 * odd(i) };
        s.taper(
            [122, 102, 92],
            [p.x, p.y, 1.8, 5.1],
            y(p) - 1.6,
            y(p) + h,
            [1.1, 5.1],
        );
    }
    let first = Vec2::new(-70., 24.);
    bush(s, first, y(first), 9., 1);
    for i in 0..s.steps(210, 110, 40) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.8 * odd(i + 400).sqrt());
        if d(p) > 1.02 {
            bush(s, p, y(p), 4. + 3. * odd(i + 2), i);
        }
    }
}

/// Gcwihaba. It means hyena's hole. It's a little hill, and inside there's a room that's been dripping for two million years. `+z` is the door.
pub(super) fn gcwihaba(s: &mut Site) {
    let shown = s.phase == Some("shown");
    let half = [104., 92.];
    let notch = |p: Vec2| ease(13., 10., p.x.abs()) * ease(-25., -21., p.y);
    let back = |p: Vec2| (p / Vec2::new(70., 46.)).length();
    let high = |p: Vec2| {
        LOW + 1.
            + 0.4 * slow(p, 0.05)
            + 15. * ease(1., 0.55, back(p + Vec2::new(0., 22.))) * (1. - notch(p))
    };
    ground(s, half, [110, 98], high, |p, _, steep| {
        let c = mix(gold(p), [152, 146, 138], ease(0.3, 0.8, steep));
        mix(c, [196, 142, 102], notch(p))
    });
    let y = high(Vec2::new(0., 10.));
    let rock: Colour = [146, 140, 132];
    // The lid, and the walls. I've left the front off, or you'd only see a hole.
    for k in 0..4 {
        let x = -9. + 6. * k as f32;
        s.taper(
            tone(rock, k % 3 * 7 - 7),
            [x, -12., 6.1, 21.],
            y + 9.4 - 0.7 * (x / 9.).powi(2),
            y + 14.4,
            [6.1, 15.],
        );
    }
    for side in [-1., 1.] {
        s.taper(
            tone(rock, -8),
            [13. * side, -12., 5., 21.],
            y - 1.,
            y + 14.2,
            [3.6, 15.],
        );
    }
    s.block([78, 62, 54], [0., -22.6, 27., 1.6], y - 1., y + 10.);
    // The ones going up and the ones coming down. Some of them have met. It took ages and then they held hands.
    let drip: Colour = [236, 206, 162];
    for i in 0..s.steps(34, 26, 12) {
        let p = Vec2::new(-9.6 + 19.2 * odd(i), -20.5 + 15. * odd(i + 50));
        let (r, t) = (0.35 + 0.5 * odd(i + 9), odd(i + 90));
        let c = tone(drip, (i % 4) as i32 * 7 - 12);
        if t > 0.74 {
            s.post(
                c,
                p,
                &[
                    (1.5 * r, y - 0.2),
                    (0.7 * r, y + 3.),
                    (0.8 * r, y + 6.),
                    (1.7 * r, y + 9.3),
                ],
                8,
            );
        } else {
            s.post(
                c,
                p,
                &[
                    (1.3 * r, y - 0.2),
                    (0.8 * r, y + 2. * t + 0.6),
                    (0., y + 3.6 * t + 1.),
                ],
                7,
            );
            s.post(
                c,
                p,
                &[
                    (0.05, y + 8.4 - 3. * t),
                    (0.7 * r, y + 8.2),
                    (1.2 * r, y + 9.2),
                ],
                7,
            );
        }
    }
    for i in 0..5 {
        // Fig roots. The tree's up there and the drink's down here.
        let p = Vec2::new(-10. + 5. * i as f32, -3. - 1.5 * odd(i));
        s.rod(
            [146, 116, 86],
            Vec3::new(p.x, y - 0.2, p.y),
            Vec3::new(p.x + 0.8, y + 9.6, p.y - 0.6),
            0.14,
        );
    }
    let fig = Vec2::new(-16., -24.);
    bush(s, fig, high(fig), 8., 2);
    if shown {
        folk(s, &[(-3., -2.), (-1., -1.), (1.6, -2.4), (4., 0.)], y);
    } else {
        folk(s, &[(-2., 4.), (2., -4.), (3.4, -5.)], y);
        s.block([222, 212, 192], [11., 16., 3., 0.2], y + 0.9, y + 2.3);
        s.block(OAK, [11., 16., 0.3, 0.34], y - 0.4, y + 2.2);
    }
    for i in 0..s.steps(56, 50, 20) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(84., 74.) * (0.55 + 0.45 * odd(i));
        if p.y < 30. && back(p + Vec2::new(0., 22.)) > 1.1 || p.x.abs() > 30. && p.y > 0. {
            thorn(s, p, high(p), 4. + 2. * odd(i + 2));
        }
    }
}
