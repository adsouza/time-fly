//! Castles. One's got a secret under it, one's got a storybook for a door, and one's got a sea all round.
use super::*;

/// Zerzevan. The soldiers had a secret club downstairs with a password. I don't know the password, and I've been in.
pub(super) fn zerzevan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [196., 104.];
    let ring = |a: f32| Vec2::new(150. * a.cos(), (50. + 8. * (2. * a).cos()) * a.sin());
    let high = |p: Vec2| {
        let d = (p / Vec2::new(150., 54.)).length();
        LOW + 1.
            + 25. * ease(1.28, 0.98, d)
            + 3. * ease(0.6, 0.2, (p - Vec2::new(90., 0.)).length() / 90.)
            + 0.9 * slow(p, 0.05)
    };
    // The way down to the secret's at this end, outside the wall, where you wouldn't look.
    let den = Vec2::new(-128., 6.);
    let dug = |p: Vec2| {
        let q = (p - den).abs();
        let pit = (q.x - 6.).max(q.y - 4.6);
        let g = high(p);
        g + (high(den) - 4.6 - g) * ease(1.6, 0., pit)
    };
    ground(s, half, [196, 104], dug, |p, _, steep| {
        mix(
            mix([190, 160, 112], [170, 146, 104], 0.5 + 0.9 * slow(p, 0.04)),
            [178, 158, 130],
            ease(0.3, 0.8, steep),
        )
    });
    let c: Colour = if now {
        [186, 168, 138]
    } else {
        [212, 194, 162]
    };
    let n = 30;
    for i in 0..n {
        let at =
            |i: usize| ring(TAU * i as f32 / n as f32) * Vec2::new(0.86, 0.93) + Vec2::new(18., 0.);
        let (p, q) = (at(i), at(i + 1));
        let g = high(p).min(high(q));
        let h = if now {
            if i % 3 == 1 {
                continue;
            } else {
                1.4 + 5. * odd(i) * odd(i + 50)
            }
        } else {
            11.
        };
        walls(s, c, &[p, q], [g - 5., g + h], 7., &[0.]);
        if i % 3 == 0 {
            let h = if now { h + 1. } else { 14. };
            keep(s, tone(c, 3), [p.x, p.y, 8.], high(p) - 6., high(p) + h);
        }
    }
    // The big one. You could see who was coming a whole day before they came, which is ages to stand there.
    let t = Vec2::new(138., 0.);
    let g = high(t);
    if now {
        s.block(tone(c, 6), [t.x, t.y - 4.6, 11., 2.2], g - 6., g + 19.);
        s.block(tone(c, 2), [t.x - 4.5, t.y, 2.2, 11.], g - 6., g + 14.);
        s.block(tone(c, -3), [t.x + 4.5, t.y - 1., 2.2, 9.], g - 6., g + 9.);
        bits(s, c, 26, [t.x - 12., t.y + 5., 22., 16.], g + 0.3);
    } else {
        keep(s, tone(c, 6), [t.x, t.y, 12.], g - 6., g + 19.7);
        for (v, a) in [(Vec2::X, 0.), (-Vec2::X, 0.), (Vec2::Y, 0.), (-Vec2::Y, 0.)] {
            let o = t + 6.04 * v;
            s.light(SHADE, Vec3::new(o.x, g + 13. + a, o.y), v, [1.2, 2.4], true);
        }
    }
    church(s, c, Vec2::new(86., 6.), high(Vec2::new(86., 6.)), now);
    club(s, den, high(den) - 4.4, now);
    for i in 0..if now { 44 } else { 46 } {
        let p = Vec2::new(-98. + 164. * odd(i), -34. + 68. * odd(i + 70));
        if ((p - Vec2::new(18., 0.)) / Vec2::new(129., 39.)).length() > 0.84
            || (p.x > 60. && p.y.abs() < 22.)
        {
            continue;
        }
        let g = high(p);
        let (w, d) = (7. + 4. * odd(i + 5), 6. + 2. * odd(i + 8));
        if now {
            s.broken(
                tone(c, (i as i32 * 5) % 11 - 6),
                [p.x, p.y, w, 0.9],
                g - 2.,
                3.6,
            );
            s.broken(
                tone(c, (i as i32 * 3) % 11 - 6),
                [p.x - 0.5 * w, p.y + 0.5 * d, 0.9, d],
                g - 2.,
                3.4,
            );
        } else {
            s.block(
                tone(c, (i as i32 * 5) % 13 - 8),
                [p.x, p.y, w, d],
                g - 3.,
                g + 3.6,
            );
            s.block(
                tone([176, 150, 112], (i as i32 * 3) % 9),
                [p.x, p.y, w + 0.6, d + 0.6],
                g + 3.5,
                g + 3.9,
            );
            s.light(
                SHADE,
                Vec3::new(p.x, g, p.y + 0.5 * d),
                Vec2::Y,
                [1.1, 2.1],
                false,
            );
        }
    }
    for i in 0..s.steps(50, 30, 12) {
        let p = Vec2::new(-180. + 360. * odd(i), -94. + 188. * odd(i + 200));
        let d = (p / Vec2::new(150., 54.)).length();
        if on(1.06 * p, half) && d > 1.12 && (p - den).length() > 12. {
            bush(s, p, high(p), 1.3 + 1.2 * odd(i), i);
        }
    }
    crowd(
        s,
        if now { 16 } else { 30 },
        [108., -14., 20., 9.],
        high(Vec2::new(108., -14.)),
    );
}

/// The soldiers' church. They had that one upstairs, with the lights on.
fn church(s: &mut Site, c: Colour, p: Vec2, g: f32, now: bool) {
    let c = tone(c, 10);
    if now {
        s.block(c, [p.x + 11., p.y, 1.4, 14.], g - 2., g + 7.6);
        s.light(
            SHADE,
            Vec3::new(p.x + 10.2, g + 0.2, p.y),
            -Vec2::X,
            [5., 6.4],
            true,
        );
        for v in [-1., 1.] {
            s.broken(c, [p.x, p.y + 7. * v, 22., 1.2], g - 2., 5.4);
        }
        s.broken(c, [p.x - 11., p.y, 1.2, 14.], g - 2., 4.);
        return;
    }
    s.block(c, [p.x, p.y, 23., 15.], g - 2., g + 7.4);
    s.ridged(TILE, [p.x, p.y, 24., 16.4], g + 7.3, 3.4);
    s.light(
        SHADE,
        Vec3::new(p.x - 11.5, g, p.y),
        -Vec2::X,
        [2., 3.6],
        true,
    );
    for v in [-1., 1.] {
        let z = p.y + 7.5 * v;
        arches(
            s,
            SHADE,
            [Vec2::new(p.x - 10., z), Vec2::new(p.x + 10., z)],
            Vec2::Y * v,
            5,
            g + 3.,
            [1.2, 2.6],
        );
    }
}

/// The club. I've taken the lid off. There's a shelf for the picture of the bull, and a bowl, and four hooks.
fn club(s: &mut Site, p: Vec2, y: f32, now: bool) {
    let c: Colour = [214, 196, 164];
    s.block(tone(c, -14), [p.x, p.y, 11.4, 8.6], y - 1., y + 0.2);
    let x = p.x + 5.2;
    s.block(c, [x + 0.6, p.y, 1.4, 9.4], y - 1., y + 4.5);
    for z in [-3.6, -1.9, 1.9, 3.6] {
        s.post(
            tone(c, 8),
            Vec2::new(x - 0.2, p.y + z),
            &[(0.32, y), (0.26, y + 3.4)],
            7,
        );
    }
    s.block(tone(c, 4), [x - 0.1, p.y, 0.7, 9.], y + 3.3, y + 3.8);
    s.block([176, 74, 58], [x - 0.47, p.y, 0.06, 8.6], y + 3.4, y + 3.65);
    let face = Vec3::new(x - 0.12, y + 0.9, p.y);
    s.light(SHADE, face, -Vec2::X, [2., 2.2], true);
    for z in [-2.75, 2.75] {
        s.light(
            SHADE,
            face + Vec3::new(0., 0.3, z),
            -Vec2::X,
            [0.8, 1.1],
            true,
        );
    }
    s.block(
        [86, 142, 156],
        [x - 1.2, p.y - 2.8, 1.1, 1.1],
        y + 0.1,
        y + 0.4,
    );
    if now {
        return;
    }
    // Nobody comes any more. A bull, done in stone, looking sorry he came.
    s.block([226, 212, 186], [x - 0.3, p.y, 0.14, 1.3], y + 1.3, y + 2.1);
}

/// A stone lion. It's been told to look frightening and it's smiling.
fn lion(s: &mut Site, c: Colour, p: Vec2, turn: f32, y: f32) {
    s.placed(p, turn, |s| {
        s.block(c, [-0.9, 0., 2.9, 0.9], y - 0.4, y + 1.5);
        s.block(tone(c, 6), [0.75, 0., 0.9, 1.1], y + 1., y + 2.15);
        s.block(tone(c, -12), [1.24, 0., 0.14, 0.7], y + 1.15, y + 1.42);
        for z in [-0.32, 0.32] {
            s.block(tone(c, 3), [0.75, z, 0.46, 0.3], y - 0.4, y + 1.1);
            s.block([238, 232, 216], [1.22, z, 0.1, 0.16], y + 1.68, y + 1.86);
            s.block(tone(c, 9), [0.5, 1.4 * z, 0.24, 0.24], y + 2.1, y + 2.4);
        }
    });
}

/// Karatepe. The door's got pictures all the way in, like a book, and the writing's there twice in case you can only read one.
pub(super) fn karatepe(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [74., 66.];
    let high = |p: Vec2| {
        LOW + 1.4 + 9. * ease(52., 6., p.x) + 1.4 * slow(p, 0.06) * ease(8., 16., p.y.abs())
            - 3. * ease(40., 66., p.y.abs())
    };
    ground(s, half, [124, 110], high, |p, _, steep| {
        let path = ease(4.4, 3., p.y.abs()) * ease(-30., -20., p.x);
        mix(
            mix(
                mix([126, 132, 78], [168, 146, 98], 0.5 + 0.9 * slow(p, 0.06)),
                [166, 152, 130],
                ease(0.45, 0.9, steep),
            ),
            [196, 176, 142],
            path,
        )
    });
    let (stone, mud): (Colour, Colour) = ([142, 138, 134], [196, 158, 112]);
    let y = LOW + 9.6;
    s.block(tone(stone, 16), [-3., 0., 30., 15.], y - 6., y);
    // Slabs with pictures on, both sides. There's a big dinner with music, and a monkey's got under the table.
    for v in [-1., 1.] {
        for i in 0..14 {
            let x = -15.6 + 1.9 * i as f32;
            let room = (4..9).contains(&i);
            let z = if room { 6.4 } else { 2.9 } * v;
            let c = tone(stone, (i as i32 * 7) % 17 - 8);
            s.block(c, [x, z, 1.84, 0.5], y - 0.2, y + 1.55);
            picture(
                s,
                tone(c, 34),
                Vec3::new(x, y, z - 0.27 * v),
                -v,
                i + if v > 0. { 14 } else { 0 },
            );
        }
        for x in [-8.9, 1.4] {
            s.block(tone(stone, -4), [x, 4.65 * v, 0.5, 3.6], y - 0.2, y + 1.55);
        }
        lion(s, tone(stone, -10), Vec2::new(11.4, 2.9 * v), 0., y);
        lion(s, tone(stone, -6), Vec2::new(-17., 2.9 * v), PI, y);
        let (h, t) = if now { (2.1, 3.) } else { (6.4, 9.4) };
        for (r, h) in [
            ([-12.4, 5.3 * v, 6.6, 4.2], h),
            ([5.8, 5.3 * v, 8.4, 4.2], t),
            ([-3.7, 8.1 * v, 11., 2.8], h),
        ] {
            s.block(tone(stone, 6), r, y - 5., y + 1.6);
            s.block(mud, r, y + 1.5, y + h);
        }
        for k in 0..4 {
            let (a, b) = (10. + 11. * k as f32, 21. + 11. * k as f32);
            let (p, q) = (
                Vec2::new(5. - 1.4 * k as f32, a * v),
                Vec2::new(3.6 - 1.4 * k as f32, b * v),
            );
            let g = high(p).min(high(q));
            let h = if now { 1. + 1.6 * odd(k + 3) } else { 6. };
            walls(
                s,
                if now { tone(stone, 12) } else { mud },
                &[p, q],
                [g - 3., g + h],
                6.,
                &[0.],
            );
            if k % 2 == 1 {
                keep(
                    s,
                    if now { stone } else { tone(mud, -8) },
                    [q.x, q.y, 6.],
                    high(q) - 3.,
                    high(q) + 1.4 * h,
                );
            }
        }
    }
    god(s, stone, Vec2::new(-20.5, 5.5), high(Vec2::new(-20.5, 5.5)));
    if now {
        // A roof that isn't holding on to anything old. It's only looking after it.
        let c: Colour = [196, 194, 188];
        for (x, w, h) in [(-9., 18., 5.6), (7.6, 14., 6.6)] {
            for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                s.block(
                    tone(c, -8),
                    [x + 0.42 * w * a, 9.9 * b, 0.6, 0.6],
                    y - 6.,
                    y + h,
                );
            }
            s.block(c, [x, 0., w, 21.6], y + h - 0.1, y + h + 0.45);
            for z in [-9.9, 0., 9.9] {
                s.block(tone(c, -14), [x, z, w - 0.6, 0.4], y + h - 0.6, y + h);
            }
        }
    }
    let q = Vec2::new(-34., -26.);
    big(s, q, high(q), 19.);
    for i in 0..s.steps(150, 90, 26) {
        let p = Vec2::new(-68. + 136. * odd(i), -60. + 120. * odd(i + 170));
        if on(1.06 * p, half)
            && p.y.abs() > 12.
            && !((-4.)..14.).contains(&p.x)
            && (p - q).length() > 6.
        {
            pine(s, p, high(p), [2. + odd(i), 7. + 6. * odd(i + 9)], i);
        }
    }
    crowd(
        s,
        if now { 14 } else { 20 },
        [24., 0., 18., 5.],
        high(Vec2::new(24., 0.)) - 0.2,
    );
}

/// What's on a slab. People mostly, and animals, and a boat with somebody falling off it.
fn picture(s: &mut Site, c: Colour, at: Vec3, v: f32, i: usize) {
    let mut put = |x: [f32; 2], h: [f32; 2]| s.patch(c, at, Vec2::Y * v, x, h);
    match i % 5 {
        0 | 3 => {
            for x in [-0.45, 0.35] {
                put([x - 0.14, x + 0.14], [0.2, 0.95]);
                put([x - 0.1, x + 0.1], [1., 1.25]);
                put([x - 0.3, x - 0.14], [0.66, 0.78]);
            }
        }
        1 => {
            put([-0.6, 0.4], [0.5, 0.95]);
            put([0.4, 0.72], [0.8, 1.2]);
            for x in [-0.55, -0.3, 0.12, 0.3] {
                put([x, x + 0.1], [0.15, 0.52]);
            }
        }
        2 => {
            put([-0.7, 0.7], [0.4, 0.62]);
            put([-0.05, 0.05], [0.6, 1.3]);
            for x in [-0.5, -0.25, 0.25, 0.45] {
                put([x, x + 0.14], [0.66, 0.92]);
            }
        }
        _ => {
            put([-0.3, 0.3], [0.2, 1.05]);
            put([-0.16, 0.16], [1.08, 1.36]);
            put([-0.72, -0.34], [0.7, 1.2]);
            put([0.34, 0.72], [0.7, 1.2]);
        }
    }
}

/// The storm god, standing on two bulls. He's got writing all down his skirt. Somebody must've been bored in church.
fn god(s: &mut Site, c: Colour, p: Vec2, g: f32) {
    let c = tone(c, -14);
    s.block(c, [p.x, p.y, 1.9, 1.7], g - 1., g + 0.9);
    for z in [-0.5, 0.5] {
        s.block(tone(c, 7), [p.x - 1.1, p.y + z, 0.5, 0.5], g + 0.3, g + 1.1);
    }
    s.post(
        tone(c, 5),
        p,
        &[
            (0.62, g + 0.8),
            (0.5, g + 2.3),
            (0.66, g + 3.1),
            (0.3, g + 3.3),
        ],
        8,
    );
    s.post(
        tone(c, 9),
        p,
        &[(0.26, g + 3.2), (0.32, g + 3.6), (0.2, g + 3.95)],
        8,
    );
    for i in 0..if s.near() { 5 } else { 0 } {
        s.patch(
            tone(c, 40),
            Vec3::new(p.x - 0.64, g + 1. + 0.24 * i as f32, p.y),
            -Vec2::X,
            [-0.3, 0.3],
            [0., 0.07],
        );
    }
}

/// Pigeon Island. It had sea all the way round, and then they built it a tail.
pub(super) fn guvercinada(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 130.];
    let rim = |p: Vec2| {
        let q = p / Vec2::new(120., 62.);
        let a = q.to_angle();
        q.length() / (1. + 0.06 * (3. * a + 0.6).sin() + 0.04 * (5. * a).cos())
    };
    let (a, b) = (Vec2::new(104., 26.), Vec2::new(178., 92.));
    let tail = move |p: Vec2| {
        let v = b - a;
        let t = ((p - a).dot(v) / v.length_squared()).clamp(0., 1.3);
        (p - a - t * v).length()
    };
    let high = |p: Vec2| {
        let up = LOW - 1.6
            + 5. * ease(1.12, 0.91, rim(p))
            + 7.5 * ease(0.86, 0.2, rim(p))
            + 0.5 * slow(p, 0.06) * ease(1., 0.9, rim(p));
        if now {
            up.max(LOW - 1.6 + 3.8 * ease(11., 5., tail(p)))
        } else {
            up
        }
    };
    ground(s, half, [150, 104], high, |p, g, steep| {
        let g = if g.is_finite() { high(p) } else { g };
        if g < LOW + 0.3 {
            return sea(60. * (rim(p) - 1.));
        }
        if now && tail(p) < 6.5 {
            return [204, 196, 182];
        }
        mix(
            mix([122, 140, 82], [172, 158, 112], 0.5 + 0.9 * slow(p, 0.05)),
            [172, 156, 134],
            ease(0.4, 0.9, steep),
        )
    });
    let c: Colour = if now {
        [206, 190, 160]
    } else {
        [214, 198, 168]
    };
    let n = 40;
    let at = |i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(103., 52.);
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        if i == 2 {
            continue;
        }
        let g = high(p).min(high(q));
        walls(s, tone(c, -4), &[p, q], [g - 2.5, g + 3.], 8., &[0.]);
    }
    for (i, sides) in [(6, 12), (14, 12), (27, 5), (34, 5)] {
        let p = at(i);
        let g = high(p);
        s.post(tone(c, 4), p, &[(6.2, g - 3.5), (5.6, g + 5.6)], sides);
        s.post(tone(c, 9), p, &[(6., g + 5.5), (6., g + 6.3)], sides);
    }
    for i in [2, 3] {
        keep(
            s,
            tone(c, 6),
            [at(i).x, at(i).y, 5.],
            high(at(i)) - 3.,
            high(at(i)) + 6.4,
        );
    }
    // The old one in the middle. Barbarossa built it, and he'd been a pirate, so he knew what they'd try.
    let o = Vec2::new(-8., -2.);
    let y = high(o);
    s.block(tone(c, -8), [o.x, o.y, 17.4, 15.7], y - 3., y + 10.);
    for (v, r) in [
        (Vec2::Y, 7.85),
        (-Vec2::Y, 7.85),
        (Vec2::X, 8.7),
        (-Vec2::X, 8.7),
    ] {
        let q = o + r * v;
        let t = Vec2::new(-v.y, v.x);
        arches(s, SHADE, [q - 6. * t, q + 6. * t], v, 3, y + 6., [0.9, 1.3]);
        for k in -3..=3 {
            let m = q - 0.5 * v + 2.2 * k as f32 * t;
            s.block(tone(c, 2), [m.x, m.y, 1.2, 1.2], y + 9.9, y + 11.2);
        }
    }
    s.light(
        SHADE,
        Vec3::new(o.x, y, o.y + 7.9),
        Vec2::Y,
        [2.2, 3.8],
        true,
    );
    let q = Vec2::new(-46., 8.);
    big(s, q, high(q), 15.);
    for i in 0..s.steps(110, 70, 22) {
        let p = Vec2::new(-96. + 192. * odd(i), -48. + 96. * odd(i + 120));
        if rim(p) < 0.74 && (p - o).length() > 17. && (p - q).length() > 7. {
            if i % 3 == 0 {
                pine(s, p, high(p), [2.2, 6. + 4. * odd(i)], i);
            } else {
                bush(s, p, high(p), 2. + 2.4 * odd(i), i);
            }
        }
    }
    if now {
        for i in 0..s.steps(9, 9, 5) {
            let m = a.lerp(b, 0.14 + 0.1 * i as f32);
            let t = (b - a).perp().normalize();
            palm(s, m + 4.6 * t, LOW + 2.1, 7. + odd(i));
        }
        let m = a.lerp(b, 0.5);
        crowd(s, 12, [m.x, m.y, 6., 6.], LOW + 2.2);
    }
    for i in 0..if now { 5 } else { 9 } {
        let p = Vec2::new(-130. + 34. * i as f32, 88. + 16. * odd(i));
        if on(1.1 * p, half) && (!now || tail(p) > 18.) {
            canoe(s, p, 0.4 * odd(i), LOW - 1.55);
        }
    }
    crowd(
        s,
        18,
        [o.x + 8., o.y + 18., 30., 8.],
        high(Vec2::new(0., 16.)),
    );
}
