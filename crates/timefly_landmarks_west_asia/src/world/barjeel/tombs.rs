//! The very old ones. Most of them are for being dead in.
use super::*;

/// An oryx on a stone. It's got two horns, but it's sideways, so you have to take the other one on trust.
fn oryx(s: &mut Site, c: Colour, p: Vec2, r: f32, a: f32, y: f32) {
    let out = Vec2::from_angle(a);
    let q = p + (r + 0.05) * out;
    let at = Vec3::new(q.x, y, q.y);
    for (u, v) in [
        ([-0.5, 0.45], [0.45, 0.8]),
        ([-0.48, -0.38], [0., 0.5]),
        ([-0.28, -0.18], [0., 0.5]),
        ([0.16, 0.26], [0., 0.5]),
        ([0.34, 0.44], [0., 0.5]),
        ([0.4, 0.55], [0.7, 1.1]),
        ([0.5, 0.78], [0.96, 1.12]),
        ([0.42, 0.47], [1.1, 1.75]),
        ([-0.58, -0.5], [0.3, 0.76]),
    ] {
        s.patch(c, at, out, u, v);
    }
}

/// A round stone tomb, `r` across the half and `h` high, with a stone door and a flat lid. There's hundreds of people in, and
/// they all got on.
fn drumtomb(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, h]: [f32; 2], face: f32) {
    let n = s.steps(36, 24, 12);
    s.post(c, p, &[(r + 0.25, lo - 1.), (r + 0.25, lo + 0.3)], n);
    s.post(c, p, &[(r, lo + 0.2), (r - 0.05, lo + h)], n);
    s.post(
        tone(c, -14),
        p,
        &[(r - 0.5, lo + h - 0.05), (r - 0.5, lo + h + 0.16)],
        n,
    );
    if !s.near() {
        return;
    }
    for k in 1..4 {
        let y = lo + 0.2 + (h - 0.2) * k as f32 / 4.;
        s.ring(tone(c, -16), p, [r - 0.3, r + 0.02], y, y + 0.05);
    }
    for k in 0..2 {
        let a = Vec2::from_angle(face + PI * k as f32);
        let q = p + (r + 0.04) * a;
        s.light(SHADE, Vec3::new(q.x, lo + 0.5, q.y), a, [0.9, 1.1], false);
    }
}

/// What's left of one when it's been four thousand years and everybody's wanted a nice stone.
fn stump(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, h]: [f32; 2]) {
    let n = (r * 4.) as usize;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let up = h * (0.55 + 0.55 * odd(i + n));
        s.placed(p + (r - 0.35) * Vec2::from_angle(a), a - 0.5 * PI, |s| {
            s.block(
                tone(c, (i as i32 * 7) % 17 - 8),
                [0., 0., TAU * r / n as f32 + 0.1, 0.8],
                lo - 0.8,
                lo + up,
            );
        });
    }
    let t = tone(c, -22);
    s.block(t, [p.x, p.y, 1.66 * r, 0.7], lo - 0.5, lo + 0.62 * h);
    for k in [-0.55, 0., 0.55] {
        for v in [-1., 1.] {
            let long = (0.72 - 0.34 * f32::abs(k)) * r;
            s.block(
                t,
                [p.x + k * r, p.y + v * (0.5 * long + 0.5), 0.6, long],
                lo - 0.5,
                lo + 0.5 * h,
            );
        }
    }
}

/// Umm an-Nar. It means Mother of Fire, and it's an island, and there's nobody in and they're all at home.
pub(super) fn umm(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [74., 62.];
    let y = LOW + 2.4;
    flat(s, half, 2.4, |p| {
        let c = mix(sand(p), [206, 190, 166], 0.5 + slow(p, 0.08));
        mix(
            c,
            [176, 156, 130],
            ease(0.5, 0.9, slow(p + Vec2::splat(9.), 0.13)),
        )
    });
    let c: Colour = [228, 216, 192];
    let all = [
        (Vec2::new(2., 2.), 6., 3.3),
        (Vec2::new(-19., 11.), 4.6, 2.9),
        (Vec2::new(21., -8.), 5.1, 3.),
        (Vec2::new(-14., -16.), 3.6, 2.5),
        (Vec2::new(24., 14.), 3.3, 2.5),
    ];
    for (i, (p, r, h)) in all.into_iter().enumerate() {
        let c = tone(c, -6 * i as i32);
        if !now {
            drumtomb(s, c, p, r, [y, h], 1.3 + 0.3 * i as f32);
        } else if i == 0 {
            // This one's been put back, and you can go and knock.
            stump(s, c, p, r, [y, 2.3]);
            s.ring(tone(c, 8), p, [r - 0.75, r + 0.06], y - 1., y + 1.9);
        } else {
            stump(s, c, p, r, [y, 1.3]);
        }
    }
    if s.near() {
        let (p, r) = (all[0].0, all[0].1);
        for (k, a) in [0.85, 1.9, 2.5].into_iter().enumerate() {
            let up = if now { 0.15 } else { 0.9 };
            oryx(s, [146, 122, 96], p, r + 0.06, a, y + up + 0.1 * k as f32);
        }
    }
    bits(
        s,
        tone(c, -12),
        if now { 60 } else { 16 },
        [0., 0., 62., 42.],
        y,
    );
    for i in 0..if now { 0 } else { 3 } {
        hull(
            s,
            Vec2::new(-26. + 7. * i as f32, 27.),
            1.3 + 0.2 * i as f32,
            y + 0.1,
        );
        let p = Vec2::new(-30. + 13. * i as f32, -6. + 7. * (i % 2) as f32);
        s.block([196, 174, 140], [p.x, p.y, 1.8, 1.8], y - 0.5, y + 0.9);
    }
    crowd(s, if now { 7 } else { 16 }, [-2., 20., 44., 10.], y);
    thorn(s, Vec2::new(34., -18.), y, 6.5);
    thorn(s, Vec2::new(-34., -12.), y, 5.);
    if now {
        // A fence, so they can't get out.
        for i in 0..40 {
            let a = TAU * i as f32 / 40.;
            let q = Vec2::new(40. * a.cos(), 30. * a.sin());
            s.block([156, 160, 164], [q.x, q.y, 0.14, 0.14], y - 0.3, y + 1.9);
        }
    }
}

/// Shimal. The mountain's called that as well. There's a hundred tombs at the bottom of it, like shoes by a door.
pub(super) fn shimal(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [104., 96.];
    let y = LOW + 3.;
    let high = |p: Vec2| {
        let back = -p.y - 18. + 7. * (0.06 * p.x + 1.).sin() + 3. * (0.17 * p.x).sin();
        let side = ease(0.97, 0.72, (p / Vec2::from(half)).length());
        LOW + side * (3. + 27. * ease(0., 46., back) * (0.86 + 0.14 * (0.11 * p.x).sin()))
    };
    ground(s, half, [92, 84], high, |p, h, steep| {
        let gravel = mix([206, 184, 152], [180, 156, 126], 0.5 + 0.9 * slow(p, 0.07));
        let rock = mix(
            [196, 172, 140],
            [166, 142, 116],
            0.5 + 0.8 * (0.9 * h).sin(),
        );
        let c = mix(gravel, rock, ease(y + 1., y + 5., h));
        mix(c, [146, 124, 104], ease(0.7, 1.6, steep))
    });
    let c: Colour = [236, 226, 206];
    let p = Vec2::new(-26., 14.);
    if now {
        stump(s, c, p, 7.5, [y, 1.4]);
    } else {
        drumtomb(s, c, p, 7.5, [y, 3.], 1.4);
    }
    // And the long sort: you lean the stones in till they meet, and then you run.
    let c: Colour = [188, 168, 140];
    for (i, (p, turn, l)) in [
        (Vec2::new(18., 12.), 0.2, 20.),
        (Vec2::new(44., 2.), 1.3, 14.),
        (Vec2::new(2., 34.), 2.9, 15.),
        (Vec2::new(-52., -2.), 1.8, 12.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(p, turn, |s| {
            let w = 4.6;
            let n = (l / 1.7) as usize;
            for k in 0..n {
                let x = -0.5 * l + 1.7 * (k as f32 + 0.5);
                let end = (1. - (2. * x / l).powi(4)).max(0.2);
                let fell = now && odd(k + 9 * i) < 0.7;
                let c = tone(c, (k as i32 * 9) % 19 - 9);
                for v in [-1., 1.] {
                    let z = 0.5 * w * end * v;
                    let top = if fell { 0.9 + 0.5 * odd(k + 31) } else { 1.7 };
                    s.block(c, [x, z, 1.74, 1.1], y - 0.8, y + top);
                    if !fell {
                        s.block(tone(c, 6), [x, 0.56 * z, 1.74, 1.5], y + 1.6, y + 2.3);
                    }
                }
                if !fell {
                    s.block(tone(c, -7), [x, 0., 1.74, 1.9], y + 2.2, y + 2.8);
                }
            }
            for v in [-1., 1.] {
                s.block(c, [0.5 * l * v, 0., 1., 2.], y - 0.8, y + 1.1);
            }
        });
    }
    bits(s, c, if now { 90 } else { 30 }, [4., 20., 110., 50.], y);
    for i in 0..s.steps(24, 18, 8) {
        let p = Vec2::new(-62. + 124. * odd(i), 48. + 24. * odd(i + 40));
        if on(p, half) {
            palm(s, p, high(p), 7. + 4. * odd(i + 3));
        }
    }
    for i in 0..9 {
        let p = Vec2::new(-10. + 34. * odd(i), 22. + 9. * odd(i + 20));
        beast(s, GOAT, p, 6. * odd(i), y);
    }
    let p = Vec2::new(28., -66.);
    thorn(s, p, high(p), 6.);
    crowd(s, if now { 6 } else { 20 }, [-10., 28., 50., 8.], y);
}

/// An eagle made of stone. It's the sun's. The sun doesn't look after it.
fn eagle(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let c: Colour = [206, 184, 146];
        s.block(tone(c, -12), [0., 0., 0.9, 0.9], lo - 0.4, lo + 0.9);
        s.post(
            c,
            Vec2::ZERO,
            &[
                (0.2, lo + 0.85),
                (0.34, lo + 1.3),
                (0.16, lo + 1.75),
                (0., lo + 2.),
            ],
            7,
        );
        s.block(tone(c, -20), [0., 0.24, 0.1, 0.22], lo + 1.66, lo + 1.78);
        for v in [-1., 1.] {
            s.block(
                tone(c, -8),
                [0.33 * v, -0.05, 0.12, 0.42],
                lo + 0.9,
                lo + 1.6,
            );
        }
    });
}

/// Ed-Dur. They had a temple for the sun, in the desert. I'd have had one for a cloud.
pub(super) fn dur(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [96., 88.];
    let high = |p: Vec2| {
        let dune = 3. * (0.07 * p.x + 0.04 * p.y).sin() + 1.6 * (0.13 * p.y - 0.05 * p.x).sin();
        let calm = ease(15., 32., p.length()) * ease(20., 34., (p - Vec2::new(44., 18.)).length());
        LOW + ease(0.96, 0.7, (p / Vec2::from(half)).length()) * (3.6 + dune * calm)
    };
    ground(s, half, [84, 78], high, |p, _, _| {
        let c = mix([226, 176, 122], [210, 156, 104], 0.5 + 0.9 * slow(p, 0.06));
        mix(c, [206, 178, 142], ease(26., 8., p.length()))
    });
    let y = LOW + 3.6;
    let c: Colour = if now {
        [212, 190, 156]
    } else {
        [242, 234, 216]
    };
    let h = if now { 2.2 } else { 4.4 };
    // The front's at +z, where the sun gets up.
    let (w, d) = (8.3, 8.);
    s.block(tone(c, -10), [0., 0., w + 1.2, d + 1.2], y - 1., y + 0.25);
    for (x, l) in [(-2.55, 3.2), (2.55, 3.2)] {
        s.block(c, [x, 0.5 * d - 0.4, l, 0.8], y, y + h);
    }
    for (x, l) in [(-2.3, 3.7), (2.3, 3.7)] {
        s.block(c, [x, -0.5 * d + 0.4, l, 0.8], y, y + 0.94 * h);
    }
    for v in [-1., 1.] {
        s.block(
            tone(c, -4),
            [v * (0.5 * w - 0.4), 0., 0.8, d - 1.6],
            y,
            y + h * (0.97 + 0.03 * v),
        );
    }
    s.block(tone(c, -18), [0., -0.6, 1.5, 1.5], y, y + 1.2);
    if !now {
        s.block(c, [0., 0.5 * d - 0.4, 2., 0.8], y + 3., y + h);
        s.block(c, [0., -0.5 * d + 0.4, 1.2, 0.8], y + 2.4, y + 0.94 * h);
        for v in [-1., 1.] {
            let p = Vec2::new(1.5 * v, 0.5 * d + 0.5);
            s.post(
                tone(c, 6),
                p,
                &[(0.32, y), (0.26, y + 2.8), (0.5, y + 3.2)],
                10,
            );
        }
        s.block(tone(c, 4), [0., 0.5 * d + 0.5, 4., 1.], y + 3.15, y + 3.6);
    }
    if s.near() {
        // Somebody's gone all round it with a ruler.
        for i in 0..4 {
            s.placed(Vec2::ZERO, 0.5 * PI * i as f32, |s| {
                let deep = if i % 2 == 0 { 0.5 * d } else { 0.5 * w };
                for k in 0..5 {
                    for v in [-1., 1.] {
                        let x = v * (1.5 + 0.56 * k as f32);
                        let at = Vec3::new(x, y + 1.2, deep + 0.04);
                        s.patch([186, 142, 104], at, Vec2::Y, [-0.18, 0.18], [0., 0.36]);
                        s.patch(
                            [206, 166, 122],
                            at + Vec3::Y * 0.5,
                            Vec2::Y,
                            [-0.24, 0.24],
                            [0., 0.1],
                        );
                    }
                }
            });
        }
    }
    for v in [-1., 1.] {
        s.block(tone(c, -8), [3.4 * v, 6., 2., 2.2], y - 0.5, y + 0.8);
        if !now {
            eagle(s, Vec2::new(3.4 * v, 6.), 0., y + 0.7);
        }
    }
    for (x, z) in [(-9., 4.), (-9., -2.), (8.6, -5.)] {
        let top = if now { 1. } else { 1.5 };
        s.block(tone(c, -14), [x, z, 1.5, 1.3], y - 0.5, y + top);
    }
    s.block(tone(c, -6), [7.6, 3.6, 1.8, 1.3], y - 0.5, y + 1.1);
    s.block([112, 152, 160], [7.6, 3.6, 1.3, 0.8], y + 1., y + 1.14);
    s.ring(
        [176, 158, 130],
        Vec2::new(-12., 10.),
        [1., 1.7],
        y - 0.5,
        y + 0.8,
    );
    s.ring(
        [156, 132, 108],
        Vec2::new(0., 11.),
        [1., 1.5],
        y - 0.5,
        y + 0.66,
    );
    if !now {
        s.post(
            [246, 166, 72],
            Vec2::new(0., 11.),
            &[(0.8, y + 0.2), (0.6, y + 1.2), (0., y + 2.6)],
            7,
        );
    }
    // The fort. It's got four fat corners and nobody's ever asked it over.
    let q = Vec2::new(44., 18.);
    let t: Colour = [202, 178, 144];
    for v in [-1., 1.] {
        let top = if now { 1.1 } else { 4.2 };
        s.block(t, [q.x, q.y + 9.3 * v, 17., 1.3], y - 1., y + top);
        s.block(
            tone(t, -5),
            [q.x + 9.3 * v, q.y, 1.3, 17.],
            y - 1.,
            y + top + 0.1,
        );
        for u in [-1., 1.] {
            s.post(
                tone(t, 5),
                q + 9.3 * Vec2::new(u, v),
                &[(2.1, y - 1.), (2., y + top + 0.9)],
                s.steps(14, 10, 6),
            );
        }
    }
    s.block(
        tone(t, 8),
        [q.x, q.y, 8., 7.],
        y - 1.,
        y + if now { 0.8 } else { 3.2 },
    );
    for i in 0..30 {
        let p = Vec2::from_angle(2.4 * i as f32) * (24. + 36. * odd(i));
        if on(p, half) && (p - q).length() > 17. {
            s.block(
                tone(t, (i as i32 * 7) % 15 - 7),
                [p.x, p.y, 2.2, 1.5],
                high(p) - 0.8,
                high(p) + 0.8,
            );
        }
    }
    for i in 0..if now { 2 } else { 9 } {
        let p = Vec2::new(-46. + 5.4 * i as f32, 34. + 4. * odd(i));
        camel(s, p, 0.3, high(p));
    }
    crowd(s, if now { 6 } else { 30 }, [0., 18., 26., 8.], y + 0.1);
    let p = Vec2::new(-42., -24.);
    bush(s, p, high(p), 8., 1);
}

/// Wadi Al Helo. You get a green stone, and you blow on it with a fire under, and a brown one comes out the bottom that's worth
/// ten goats.
pub(super) fn helo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [112., 100.];
    let knoll = Vec2::new(-34., -26.);
    let high = |p: Vec2| {
        let side = ease(0.97, 0.72, (p / Vec2::from(half)).length());
        let back = ease(16., 62., -p.y + 9. * (0.05 * p.x).sin());
        let bump = 9. * ease(20., 7., (p - knoll).length());
        let wadi = ease(11., 3., (p.y - 36. - 7. * (0.045 * p.x).sin()).abs());
        LOW + side * (4. + 21. * back * (0.85 + 0.15 * (0.13 * p.x).sin()) + bump - 1.8 * wadi)
    };
    ground(s, half, [100, 90], high, |p, h, steep| {
        let wadi = ease(11., 3., (p.y - 36. - 7. * (0.045 * p.x).sin()).abs());
        let rock = mix([122, 98, 82], [96, 78, 70], 0.5 + 0.9 * slow(p, 0.07));
        let flatbit = mix(rock, [158, 134, 110], ease(LOW + 7., LOW + 4., h));
        let c = mix(flatbit, [186, 178, 168], wadi);
        mix(c, [82, 66, 62], ease(0.6, 1.5, steep))
    });
    // The hole where the green comes from.
    let pit = Vec2::new(30., -18.);
    for i in 0..26 {
        let a = TAU * i as f32 / 26.;
        let p = pit + Vec2::new(11. * a.cos(), 7. * a.sin());
        let g = high(p);
        let green: [Colour; 3] = [[92, 142, 112], [72, 122, 122], [122, 106, 88]];
        s.boulder(green[i % 3], p, g - 0.3, 0.9 + 0.7 * odd(i));
    }
    let g = high(pit);
    s.post(
        [62, 76, 70],
        pit,
        &[(5.6, g - 1.), (4.8, g + 0.6)],
        s.steps(18, 12, 8),
    );
    for i in 0..7 {
        let p = Vec2::new(-16. + 7. * i as f32, 9. + 3. * odd(i));
        let y = high(p);
        if now {
            s.ring([142, 96, 72], p, [0.6, 1.1], y - 0.4, y + 0.7);
        } else {
            s.post(
                [172, 112, 78],
                p,
                &[(1., y - 0.4), (0.8, y + 1.5), (0.55, y + 1.9)],
                10,
            );
            s.post(
                [250, 156, 62],
                p,
                &[(0.5, y + 1.7), (0.34, y + 2.5), (0., y + 3.5)],
                6,
            );
            s.light(
                [250, 186, 92],
                Vec3::new(p.x, y + 0.2, p.y + 1.02),
                Vec2::Y,
                [0.5, 0.6],
                true,
            );
            let q = p + Vec2::new(2., 1.);
            s.block([196, 122, 82], [q.x, q.y, 0.9, 0.5], y - 0.2, y + 0.56);
        }
        // Slag. It's what's left when you've had all the good bits.
        let q = p + Vec2::new(1.4, 7. + 2. * odd(i + 5));
        s.boulder([56, 50, 54], q, high(q) - 0.5, 1.1 + 0.9 * odd(i + 2));
    }
    if now {
        let y = high(knoll);
        drum(s, [168, 142, 114], knoll, 3.1, [y - 0.5, 8.]);
        s.light(
            OAK,
            Vec3::new(knoll.x, y + 2.6, knoll.y + 3.16),
            Vec2::Y,
            [0.9, 1.6],
            false,
        );
    } else {
        crowd(s, 4, [knoll.x, knoll.y, 6., 6.], high(knoll));
    }
    // Rocks with things scratched on: daggers, a boat and a donkey nobody's got any more.
    for (i, x) in [-58., -48., 54.].into_iter().enumerate() {
        let p = Vec2::new(x, 20.);
        let y = high(p);
        s.placed(p, 0.15 * i as f32, |s| {
            s.taper(
                [92, 72, 66],
                [0., 0., 5., 2.6],
                y - 0.8,
                y + 3.2,
                [3.9, 1.5],
            );
            let ink: Colour = [206, 180, 150];
            let at = |u: f32, v: f32| Vec3::new(u, y + v, 1.34 - 0.15 * v);
            for k in 0..3 {
                let u = -1.3 + 1.2 * k as f32;
                if i == 1 {
                    s.patch(ink, at(0., 0.9), Vec2::Y, [-1.2, 1.1], [0., 0.5]);
                    s.patch(ink, at(1.1, 1.3), Vec2::Y, [-0.2, 0.3], [0., 0.4]);
                    s.patch(ink, at(u + 0.3, 0.3), Vec2::Y, [-0.07, 0.07], [0., 0.65]);
                } else {
                    s.patch(ink, at(u, 1.9), Vec2::Y, [-0.4, 0.4], [0., 0.14]);
                    s.patch(ink, at(u, 0.9), Vec2::Y, [-0.08, 0.08], [0., 1.]);
                }
            }
        });
    }
    for i in 0..s.steps(26, 20, 9) {
        let p = Vec2::new(-72. + 144. * odd(i + 1), 20. + 42. * odd(i + 60));
        if on(p, half) && p.x.abs() < 70. && (p.y - 20.).abs() > 4. {
            if now && p.x > 6. {
                palm(s, p, high(p), 6. + 3. * odd(i));
            } else {
                thorn(s, p, high(p), 4. + 2. * odd(i));
            }
        }
    }
    for i in 0..8 {
        let p = Vec2::new(40. + 14. * odd(i), 8. + 8. * odd(i + 9));
        beast(s, GOAT, p, 6. * odd(i), high(p));
    }
    let p = Vec2::new(0., 20.);
    crowd(s, if now { 4 } else { 24 }, [p.x, p.y, 52., 5.], high(p));
    let p = Vec2::new(12., -66.);
    thorn(s, p, high(p), 7.);
}
