//! Stones, and a hole in one. People put them here, or drew on them, or dug through them, and mostly they didn't say why.
use super::*;

/// Bidzar. It's stripy marble, flat on the ground, and somebody's covered it in circles. I think it's a good go at a snail.
pub(super) fn bidzar(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [92., 82.];
    let quarry = |p: Vec2| {
        if phase == "now" {
            ease(
                1.05,
                0.9,
                ((p - Vec2::new(50., -30.)) / Vec2::new(22., 17.))
                    .abs()
                    .max_element(),
            )
        } else {
            0.
        }
    };
    let high = |p: Vec2| LOW + 3. + 0.6 * slow(p, 0.06) - 2.6 * quarry(p);
    ground(s, half, [92, 82], high, |p, _, _| {
        let grass = mix([202, 176, 108], [172, 152, 86], 0.5 + 0.8 * slow(p, 0.06));
        mix(grass, [226, 222, 214], quarry(p))
    });
    let tints: [Colour; 4] = [
        [206, 214, 200],
        [222, 202, 194],
        [224, 214, 184],
        [196, 206, 212],
    ];
    for i in 0..13 {
        let (a, b) = (i % 5, i / 5);
        let p = Vec2::new(
            -26. + 12.4 * a as f32 + 5. * b as f32,
            20. - 12. * b as f32 + 2. * odd(i),
        );
        let y = high(p) + 0.3;
        let c = tints[i % 4];
        let r = 4.4 + 1.2 * odd(i + 3);
        let edge: Vec<Vec2> = (0..8)
            .map(|k| {
                p + Vec2::from_angle(0.1 + TAU * k as f32 / 8.)
                    * r
                    * Vec2::new(1., 0.8)
                    * (0.86 + 0.14 * odd(i * 8 + k))
            })
            .collect();
        s.polygon(c, &edge, y - 1.4, y);
        if s.near() {
            circles(s, p, y, 0.62 * r, i);
        }
        if phase == "carved" && i % 2 == 0 {
            folk(s, &[(p.x + 0.5 * r, p.y + 0.4 * r)], y);
        }
    }
    for i in 0..s.steps(26, 26, 13) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(74., 66.) * (0.8 + 0.2 * odd(i));
        if quarry(p) < 0.01
            && (p.y < 26. || p.x.abs() > 46.)
            && p.distance(Vec2::new(50., -30.)) > 30.
        {
            thorn(s, p, high(p), 5. + 2. * odd(i));
        }
    }
    if phase == "now" {
        for i in 0..9 {
            let p = Vec2::new(36. + 13. * (i % 3) as f32, -39. + 8.6 * (i / 3) as f32);
            s.block(
                [236, 232, 224],
                [p.x, p.y, 4.6, 3.2],
                high(p) - 0.4,
                high(p) + 1.2 + odd(i),
            );
        }
        folk(
            s,
            &[(42., -35.), (55., -26.), (49., -20.)],
            high(Vec2::new(50., -30.)),
        );
        folk(
            s,
            &[(-4., 30.), (-2., 31.), (1., 30.4)],
            high(Vec2::new(-2., 30.)),
        );
        for i in 0..6 {
            let p = Vec2::new(-62. + 9. * i as f32, -44. + 4. * odd(i));
            hut(s, p, high(p) - 0.1, 2.5);
        }
    }
}

/// Circles, and some of them have got more circles in, and some of them are holding hands.
fn circles(s: &mut Site, p: Vec2, y: f32, r: f32, seed: usize) {
    let c: Colour = [132, 112, 96];
    for k in 0..3 {
        let q = p + Vec2::from_angle(2.1 * k as f32 + seed as f32) * Vec2::new(0.62, 0.5) * r;
        let big = r * (0.26 + 0.14 * odd(seed + k));
        for n in 0..2 {
            let r = big * (1. - 0.34 * n as f32);
            if r > 0.3 {
                s.ring(c, q, [r - 0.12, r], y - 0.05, y + 0.05);
            }
        }
        if (seed + k).is_multiple_of(3) {
            for t in [-0.5, 0., 0.5] {
                s.block(c, [q.x + big * t, q.y, 0.1, 1.5 * big], y - 0.05, y + 0.05);
            }
        }
    }
}

/// Djohong. There's two. One's standing up and one's having a lie down.
pub(super) fn djohong(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [78., 70.];
    let high = |p: Vec2| LOW + 1. + 0.5 * slow(p, 0.05);
    ground(s, half, [60, 54], high, |p, _, _| {
        mix(soil(p, 0.6), [202, 182, 102], 0.5 + 0.6 * slow(p, 0.05))
    });
    let c: Colour = [132, 124, 116];
    let p = Vec2::new(-1.6, 0.);
    let y = high(p);
    s.post(
        c,
        p,
        &[
            (0.5, y - 0.5),
            (0.45, y + 0.7),
            (0.38, y + 1.4),
            (0.1, y + 1.57),
        ],
        9,
    );
    let lie = Vec2::new(1.6, 0.8);
    let v = high(lie);
    if now {
        s.taper(
            tone(c, -10),
            [lie.x, lie.y, 2.02, 0.9],
            v - 0.2,
            v + 0.62,
            [1.7, 0.5],
        );
    } else {
        s.post(
            tone(c, -10),
            lie,
            &[
                (0.5, v - 0.5),
                (0.44, v + 1.),
                (0.34, v + 1.8),
                (0.1, v + 2.02),
            ],
            9,
        );
    }
    for i in 0..12 {
        // Somebody put little ones all round. I've counted. It's a different number every time.
        let q = Vec2::from_angle(TAU * i as f32 / 12.) * Vec2::new(4.6, 3.6);
        s.boulder(tone(c, 8), q, high(q) - 0.15, 0.26 + 0.1 * odd(i));
    }
    for i in 0..if now { 7 } else { 15 } {
        let q = Vec2::from_angle(0.3 + TAU * i as f32 / 15.) * Vec2::new(8., 6.6);
        folk(s, &[(q.x, q.y)], high(q));
    }
    for i in 0..if now { 7 } else { 4 } {
        let q = Vec2::new(-40. + 12. * i as f32, -32. + 4. * odd(i));
        hut(s, q, high(q) - 0.1, 2.5);
    }
    let top = Vec2::new(15., -11.);
    bush(s, top, high(top), 12., 3);
    for i in 0..s.steps(40, 40, 18) {
        let q = Vec2::from_angle(2.4 * i as f32) * Vec2::new(64., 57.) * (0.6 + 0.4 * odd(i));
        if q.length() > 26. && (q.y < 20. || q.x.abs() > 26.) && (q.y + 30.).abs() > 8. {
            bush(s, q, high(q), 5. + 3. * odd(i + 3), i);
        }
    }
    if now {
        for i in 0..5 {
            let q = Vec2::new(-24. + 6. * i as f32, 24. + 4. * odd(i));
            cow(s, q, TAU * odd(i), high(q), i);
        }
    }
}

/// Saa. They're in rings, and squares, and one's a line. It's like somebody was doing shapes.
pub(super) fn saa(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [102., 92.];
    let high = |p: Vec2| {
        LOW + 1.2 + 5. * ease(-20., -76., p.y + 6. * (0.05 * p.x).sin()) + 0.6 * slow(p, 0.05)
    };
    ground(s, half, [70, 62], high, |p, _, _| {
        mix([132, 166, 82], [176, 172, 96], 0.5 + 0.8 * slow(p, 0.05))
    });
    let c: Colour = [122, 120, 122];
    let mut all: Vec<(Vec2, f32)> = vec![];
    for i in 0..14 {
        all.push((
            Vec2::new(-26., 8.) + Vec2::from_angle(TAU * i as f32 / 14.) * 11.,
            1.4 + 0.9 * odd(i),
        ));
    }
    for i in 0..9 {
        all.push((
            Vec2::new(2., -22.) + Vec2::from_angle(TAU * i as f32 / 9.) * 7.,
            1.2 + 0.8 * odd(i + 20),
        ));
    }
    for i in 0..16 {
        let t = (i % 4) as f32 * 4.2;
        let q = [
            Vec2::new(t, 0.),
            Vec2::new(16.8, t),
            Vec2::new(16.8 - t, 16.8),
            Vec2::new(0., 16.8 - t),
        ][i / 4];
        all.push((q + Vec2::new(16., -4.), 1.3 + 0.8 * odd(i + 40)));
    }
    for i in 0..9 {
        all.push((
            Vec2::new(-30. + 7. * i as f32, 32. + 0.8 * odd(i)),
            1.3 + 0.7 * odd(i + 60),
        ));
    }
    for (i, &(p, h)) in all.iter().enumerate() {
        let y = high(p);
        let c = tone(c, (i % 4) as i32 * 7 - 10);
        if now && i % 5 == 3 {
            s.taper(
                c,
                [p.x + 0.5, p.y, h, 0.8],
                y - 0.3,
                y + 0.6,
                [0.8 * h, 0.5],
            );
        } else {
            s.taper(c, [p.x, p.y, 0.95, 0.7], y - 0.5, y + h, [0.5, 0.4]);
        }
    }
    for p in [Vec2::new(-26., 8.), Vec2::new(24.4, 4.4)] {
        // A round flat bit in the middle. You could do a play on it.
        s.post(
            tone(c, 14),
            p,
            &[(3., high(p) - 0.5), (2.9, high(p) + 0.6)],
            14,
        );
    }
    let top = Vec2::new(-34., -50.);
    bush(s, top, high(top), 12., 3);
    for i in 0..s.steps(24, 24, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(82., 74.) * (0.84 + 0.16 * odd(i));
        if p.y < 40. {
            bush(s, p, high(p), 6. + 3. * odd(i + 3), i);
        }
    }
    if now {
        for i in 0..9 {
            let p = Vec2::new(-10. + 50. * odd(i), 42. + 14. * odd(i + 9));
            cow(s, p, TAU * odd(i + 3), high(p), i);
        }
        folk(
            s,
            &[(0., 12.), (2., 13.), (42., 46.)],
            high(Vec2::new(0., 12.)),
        );
    } else {
        // Three tonnes. That's two and a half cows with a fridge on each.
        let p = Vec2::new(6., 14.);
        let y = high(p);
        s.taper(
            tone(c, 10),
            [p.x, p.y, 2.6, 1.],
            y + 0.3,
            y + 1.1,
            [2.2, 0.8],
        );
        for k in 0..4 {
            let x = p.x - 1.2 + 0.9 * k as f32;
            s.rod(
                OAK,
                Vec3::new(x, y + 0.15, p.y - 1.4),
                Vec3::new(x, y + 0.15, p.y + 1.4),
                0.17,
            );
        }
        for i in 0..14 {
            let q = p + Vec2::new(
                3.4 + 1.1 * (i / 2) as f32,
                if i % 2 == 0 { -0.6 } else { 0.6 },
            );
            folk(s, &[(q.x, q.y)], high(q));
        }
        for z in [-0.1, 0.1] {
            s.rod(
                [196, 172, 122],
                Vec3::new(p.x + 1.2, y + 0.8, p.y + z),
                Vec3::new(p.x + 11., y + 1., p.y + 6. * z),
                0.05,
            );
        }
        for i in 0..6 {
            let p = Vec2::new(40. + 9. * (i % 3) as f32, 32. + 9. * (i / 3) as f32);
            hut(s, p, high(p) - 0.1, 2.5);
        }
    }
}

/// Njock. It's a hole right through a rock, and nobody who dug it got paid, and a lot of them didn't go home.
pub(super) fn njock(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [106., 94.];
    // The line goes along `z`, in at the front of the rock at `+z`.
    let cut = |p: Vec2| ease(6.6, 4.4, p.x.abs());
    let hill = |p: Vec2| ease(6., -12., p.y + 4. * (0.09 * p.x).sin());
    let high = |p: Vec2| {
        let rise = 22. * hill(p) * ease(98., 40., p.x.abs()) * ease(-92., -44., p.y);
        let side = 5. * ease(7., 30., p.x.abs()) * ease(40., 12., p.y);
        let here = (rise + side).max(0.);
        LOW + 1.
            + if p.y > -4. {
                here * (1. - cut(p))
            } else {
                here
            }
    };
    ground(s, half, [112, 100], high, |p, _, steep| {
        let moss = mix([86, 122, 62], [112, 142, 72], 0.5 + 0.8 * slow(p, 0.06));
        let c = mix(moss, [126, 116, 106], ease(0.5, 1.1, steep));
        mix(c, [152, 126, 102], cut(p) * ease(-6., 0., p.y))
    });
    let y = LOW + 1.;
    let rock: Colour = [132, 122, 112];
    // The front of the rock, with the hole in it. It isn't straight because it's hands that did it.
    for d in [-1., 1.] {
        s.taper(rock, [7. * d, -4.6, 8.4, 9.], y - 1., y + 13., [8.2, 7.]);
    }
    s.taper(
        tone(rock, 6),
        [0., -4.6, 6.4, 9.],
        y + 5.8,
        y + 14.,
        [6.2, 7.],
    );
    s.block([34, 30, 30], [0., -3.2, 6.2, 1.6], y - 0.6, y + 6.);
    for (i, (x, v, r)) in [
        (-3.1, 4.9, 0.9),
        (3.1, 5., 1.),
        (-2.9, 1.9, 0.6),
        (3., 2.4, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        s.boulder(tone(rock, i as i32 * 6 - 10), Vec2::new(x, -1.), y + v, r);
    }
    for i in 0..s.steps(36, 18, 0) {
        let z = -7. + 2.1 * i as f32 * 36. / s.steps(36, 18, 1) as f32;
        s.block([92, 72, 56], [0., z, 2.4, 0.4], y - 0.2, y + 0.57);
    }
    for x in [-0.5, 0.5] {
        s.block([92, 88, 86], [x, 30., 0.1, 76.], y + 0.5, y + 0.74);
    }
    if now {
        // A train comes. It doesn't know. It just goes dark for a bit and then it's light again.
        let c: Colour = [62, 122, 82];
        s.block(c, [0., 15., 2.5, 11.], y + 1., y + 4.);
        s.block([232, 196, 62], [0., 15., 2.56, 11.06], y + 1.9, y + 2.3);
        s.block(DARK, [0., 20.3, 2.2, 0.8], y + 2.7, y + 3.6);
        for k in 0..2 {
            s.block(
                [206, 202, 190],
                [0., 30. + 14. * k as f32, 2.6, 13.],
                y + 1.,
                y + 3.9,
            );
            if s.near() {
                s.block(
                    DARK,
                    [0., 30. + 14. * k as f32, 2.66, 11.],
                    y + 2.5,
                    y + 3.3,
                );
            }
        }
        folk(
            s,
            &[(7., 24.), (8.4, 25.), (7.4, 27.)],
            high(Vec2::new(7.6, 25.)),
        );
    } else {
        for i in 0..26 {
            let d = if i % 2 == 0 { -2.4 } else { 2.5 };
            folk(
                s,
                &[(d + 0.6 * (odd(i) - 0.5), 1. + 1.9 * (i / 2) as f32)],
                y,
            );
        }
        for i in 0..16 {
            let z = 2. + 4. * odd(i) * 8.;
            let x = if i % 2 == 0 { -5.4 } else { 5.4 };
            s.boulder(
                tone(rock, 10),
                Vec2::new(x, z),
                y - 0.3,
                0.5 + 0.5 * odd(i + 4),
            );
        }
        for i in 0..6 {
            let p = Vec2::new(-46. + 9. * i as f32, 52. + 5. * odd(i));
            if p.x.abs() > 8. {
                hut(s, p, high(p) - 0.1, 2.3);
            }
        }
    }
    super::super::lofty::wood(s, half, 120, 15., high, |p| {
        p.x.abs() < 14. && p.y > -16. || p.y > 34. && p.x.abs() < 62.
    });
}
