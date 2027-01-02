//! Places that stop suddenly.
use super::*;

/// Mount Loura. There's a lady in the cliff. Nobody made her. You have to stand in the right place and squint, and then
/// you can't stop seeing her.
pub(super) fn lady(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 200.];
    let edge = |p: Vec2| p.y + 20. + 12. * slow(Vec2::new(p.x, 0.), 0.05);
    let high = move |p: Vec2| {
        let side = ease(214., 150., p.x.abs()) * ease(-190., -130., p.y);
        let foot = 22. * ease(150., 20., p.y);
        LOW + (foot + 74. * ease(8., -7., edge(p)) + 2. * slow(p, 0.04)).max(0.) * side
    };
    ground(s, half, [136, 120], high, |p, _, steep| {
        if steep > 1.1 {
            return mix([176, 156, 132], [122, 106, 92], 0.5 + 0.9 * slow(p, 0.13));
        }
        mix([112, 142, 72], [156, 146, 86], 0.5 + 0.8 * slow(p, 0.04))
    });
    // That's her. She's got her back to the wall and her hair up, and she's looking out over all of Senegal.
    let at = Vec2::new(14., 2.);
    let y = high(at) - 4.;
    let stone: Colour = [186, 166, 140];
    let gown = [
        (15., 0.),
        (12., 14.),
        (9.6, 30.),
        (6.8, 42.),
        (9., 51.),
        (8.6, 58.),
        (3.9, 62.),
        (3.7, 65.),
        (6.2, 69.),
        (6.4, 74.),
        (4.6, 78.),
        (5.2, 81.),
        (2.4, 84.),
    ];
    let gown = gown.map(|(r, up)| (r, y + up));
    s.post(stone, at, &gown, s.steps(13, 11, 8));
    s.boulder(tone(stone, -16), at + Vec2::new(-4., -1.), y + 73., 5.4);
    let nose = Vec3::new(at.x + 4., y + 71., at.y + 5.4);
    s.boulder(stone, Vec2::new(nose.x, nose.z), nose.y - 1.6, 1.8);
    for i in 0..s.steps(40, 26, 12) {
        let p = Vec2::new(-130. + 260. * odd(i), 12. + 30. * odd(i + 50));
        if p.distance(at) > 20. {
            s.boulder(
                tone(stone, (i % 4) as i32 * 7 - 16),
                p,
                high(p) - 1.5,
                2. + 3.5 * odd(i + 9),
            );
        }
    }
    wood(s, half, if now { 190 } else { 270 }, 12., high, |p| {
        edge(p).abs() < 18. || p.distance(at + Vec2::Y * 14.) < 26.
    });
    let top = Vec2::new(-44., -62.);
    if now {
        folk(
            s,
            &[(-44., -40.), (-42.5, -40.6), (-46., -41.)],
            high(Vec2::new(-44., -40.)),
        );
    } else {
        for i in 0..5 {
            let p = top + Vec2::new(11. * i as f32, -12. * odd(i));
            hut(s, p, high(p), 2.8);
        }
        folk(
            s,
            &[(-40., -48.), (-38., -49.)],
            high(Vec2::new(-40., -48.)),
        );
    }
}

/// Nok. When somebody came that they didn't like, they all climbed up here with their dinner and sat in the crack until
/// the somebody got bored.
pub(super) fn nok(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 130.];
    let high = move |p: Vec2| {
        let e = p.y + 24. + 5. * slow(Vec2::new(p.x, 3.), 0.06);
        let side = ease(142., 100., p.x.abs()) * ease(-124., -84., p.y);
        let foot = 16. * ease(90., 4., p.y);
        LOW + (foot + 40. * ease(5., -5., e) + 1.2 * slow(p, 0.06)).max(0.) * side
    };
    ground(s, half, [130, 112], high, |p, _, steep| {
        if steep > 1.1 {
            return mix([196, 146, 106], [146, 106, 84], 0.5 + 0.9 * slow(p, 0.16));
        }
        mix([146, 146, 76], [176, 136, 86], 0.5 + 0.8 * slow(p, 0.05))
    });
    // The crack, nearly at the top, with a stone lid that sticks out.
    let y = high(Vec2::new(0., -10.)) + 24.;
    let z = -17.;
    let rock: Colour = [186, 138, 102];
    s.block(tone(rock, -12), [0., z - 2., 66., 11.], y - 14., y);
    s.block([62, 46, 40], [0., z - 5.6, 62., 3.], y - 0.2, y + 5.4);
    s.taper(rock, [0., z - 1.6, 70., 13.], y + 5., y + 11.5, [62., 7.]);
    for x in [-31., 31.] {
        s.taper(
            tone(rock, -6),
            [x, z - 2., 8., 11.],
            y - 1.,
            y + 5.4,
            [6., 9.5],
        );
    }
    for i in 0..s.steps(22, 16, 8) {
        let x = -34. + 68. * i as f32 / (s.steps(22, 16, 8) - 1) as f32;
        let p = Vec2::new(x, z + 4.2 + 1.4 * odd(i));
        s.boulder(
            tone(rock, (i % 3) as i32 * 7 - 9),
            p,
            y - 13. + 9. * odd(i + 20),
            3.2,
        );
    }
    // Granaries. They're jars as big as a shed, made of mud, and you get in through the lid.
    for i in 0..19 {
        let (row, k) = (i % 2, i / 2);
        let p = Vec2::new(
            -25. + 5.4 * k as f32 + 1.4 * row as f32,
            z - 2.6 + 3.1 * row as f32,
        );
        let h = 2.3 + 0.4 * odd(i);
        let hurt = now && odd(i + 3) < 0.3;
        let c = tone([196, 152, 112], (i % 3) as i32 * 8 - 8);
        if hurt {
            s.post(c, p, &[(1., y - 0.1), (1.35, y + 0.5 * h)], 10);
            s.post(DARK, p, &[(1.1, y + 0.49 * h), (1.1, y + 0.52 * h)], 10);
            continue;
        }
        s.post(
            c,
            p,
            &[
                (0.9, y - 0.1),
                (1.4, y + 0.35 * h),
                (1.3, y + 0.7 * h),
                (0.6, y + h),
            ],
            s.steps(11, 9, 6),
        );
        s.post(DARK, p, &[(0.46, y + h - 0.02), (0.46, y + h + 0.05)], 8);
        if !now {
            s.post(THATCH, p, &[(0.95, y + h + 0.02), (0., y + h + 0.7)], 8);
        }
    }
    if now {
        // There's a ladder now. It's metal, and it wobbles.
        for x in [-0.4, 0.4] {
            let a = Vec3::new(20. + x, y - 21., z + 13.);
            s.rod(
                [176, 176, 172],
                a,
                Vec3::new(20. + x, y + 0.8, z + 3.2),
                0.07,
            );
        }
        for i in 0..s.steps(24, 24, 0) {
            let t = i as f32 / 24.;
            let q = Vec3::new(19.6, y - 21. + 21.8 * t, z + 13. - 9.8 * t);
            s.rod([176, 176, 172], q, q + Vec3::X * 0.8, 0.05);
        }
        folk(s, &[(17., z + 2.6), (15., z + 2.4)], y);
        let p = Vec2::new(21., 2.);
        folk(s, &[(p.x, p.y)], high(p));
    } else {
        let all: Vec<_> = (0..12).map(|i| (-27. + 4.8 * i as f32, z + 2.5)).collect();
        folk(s, &all, y);
        for i in 0..3 {
            let a = Vec3::new(-12. + 9. * i as f32, y - 0.2, z + 3.4);
            s.rod([176, 146, 96], a, a - Vec3::Y * 9., 0.09);
        }
    }
    wood(s, half, 110, 8., high, |p| {
        (p.y < 16. && p.y > -40.) || slow(p, 0.03) > 0.5
    });
    let p = Vec2::new(-50., 46.);
    bush(s, p, high(p), 12., 1);
}

/// Abourma. It's three kilometres of black rock and it's all drawings. There's elephants. There aren't any elephants
/// now, so somebody must have been paying attention.
pub(super) fn abourma(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 110.];
    let high = move |p: Vec2| {
        let side = ease(142., 104., p.x.abs()) * ease(-104., -70., p.y);
        let e = p.y + 16. + 4. * slow(Vec2::new(p.x, 1.), 0.07);
        LOW + (1. + 15. * ease(5., -7., e) + 0.8 * slow(p, 0.07)).max(0.) * side
    };
    ground(s, half, [124, 92], high, |p, _, steep| {
        if steep > 0.9 {
            return mix(BASALT, [126, 92, 76], 0.5 + 0.9 * slow(p, 0.14));
        }
        if !now {
            return mix([156, 152, 86], [146, 116, 82], 0.5 + 0.8 * slow(p, 0.05));
        }
        mix([126, 98, 82], [162, 126, 98], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = high(Vec2::new(0., -2.));
    // Big flat slabs, as good as a wall.
    for i in 0..11 {
        let x = -66. + 13. * i as f32;
        let h = 5.4 + 2.4 * odd(i);
        let z = -9.4 - 1.4 * odd(i + 5);
        s.block(
            tone(BASALT, (i % 3) as i32 * 6 - 6),
            [x, z, 12., 5.],
            y - 1.5,
            y + h,
        );
        drawing(s, i, [x, z + 2.5], y);
    }
    for i in 0..s.steps(70, 44, 16) {
        let p = Vec2::new(-90. + 180. * odd(i), -4. + 12. * odd(i + 70) * odd(i + 9));
        s.boulder(
            tone(BASALT, (i % 4) as i32 * 6 - 10),
            p,
            high(p) - 0.5,
            0.8 + 1.3 * odd(i + 31),
        );
    }
    let at = |x: f32, z: f32| high(Vec2::new(x, z));
    if now {
        folk(s, &[(4., 6.), (6., 5.4), (-30., 7.)], at(4., 6.));
        for i in 0..3 {
            let p = Vec2::new(-16. + 4. * i as f32, 26. + 3. * odd(i));
            camel(s, p, 0.3 * i as f32, high(p));
        }
    } else {
        // He's doing the giraffe's neck. He's run out of rock, so it's going to be looking down.
        folk(
            s,
            &[(0., -5.6), (13., -5.6), (2., 5.), (3.4, 5.6), (-26., 4.)],
            at(1., 0.),
        );
        for i in 0..3 {
            let p = Vec2::new(40. + 9. * i as f32, 46. + 6. * odd(i));
            elephant(s, p, 2.8 + 0.3 * odd(i), high(p), 1.);
        }
    }
    for i in 0..s.steps(26, 20, 10) {
        let p = Vec2::from_angle(0.2417 * i as f32) * Vec2::new(104., 76.);
        if p.y > -4. {
            thorn(s, p, high(p), if i == 3 { 8. } else { 4. + 2. * odd(i) });
        }
    }
    // A fixed bit of cliff that's taller than anything.
    let p = Vec2::new(-52., -32.);
    s.boulder(BASALT, p, high(p) - 1., 5.5);
}

/// One drawing, scratched on. They come in elephant, giraffe and cow.
fn drawing(s: &mut Site, i: usize, [x, z]: [f32; 2], y: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [212, 176, 142];
    let mut put = |u: f32, v: f32, w: f32, h: f32| {
        s.block(c, [x + u, z + 0.03, w, 0.1], y + v, y + v + h);
    };
    match i % 3 {
        0 => {
            put(0., 2., 3., 1.5);
            put(1.9, 2.6, 1., 1.);
            put(2.5, 1.2, 0.24, 1.7);
            for u in [-1.3, -0.7, 0.7, 1.3] {
                put(u, 1., 0.3, 1.1);
            }
        }
        1 => {
            put(0., 2., 1.7, 0.7);
            put(0.9, 2.5, 0.26, 2.3);
            put(1.2, 4.6, 0.8, 0.26);
            for u in [-0.7, -0.4, 0.4, 0.7] {
                put(u, 0.7, 0.14, 1.4);
            }
        }
        _ => {
            for (u, v) in [(-2.6, 2.2), (0.8, 1.4)] {
                put(u, v, 1.9, 0.8);
                put(u + 1.1, v + 0.5, 0.5, 0.4);
                put(u + 1.1, v + 0.9, 0.1, 0.6);
                put(u + 1.4, v + 0.9, 0.1, 0.6);
                for k in [-0.8, 0.8] {
                    put(u + k, v - 0.7, 0.16, 0.8);
                }
            }
        }
    }
}

/// The mounds at Randa. If it's got two standing stones then it's a man, and if it's got three then it's a lady. So
/// that's how you know who to say good morning to.
pub(super) fn randa(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 110.];
    let high = |p: Vec2| LOW + 0.6 + 5. * ease(-20., -84., p.y) + 0.6 * slow(p, 0.06);
    ground(s, half, [110, 94], high, |p, _, _| {
        mix([146, 116, 92], [112, 92, 80], 0.5 + 0.9 * slow(p, 0.05))
    });
    let c: Colour = [72, 64, 62];
    let mounds: [(f32, f32, f32, usize); 5] = [
        (-34., -4., 15., 2),
        (12., 8., 14., 3),
        (54., -16., 11., 2),
        (-74., 24., 9., 3),
        (30., -44., 10., 2),
    ];
    for (i, (x, z, r, stones)) in mounds.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let y = high(p);
        let h = 2.2 + 0.05 * r;
        let n = s.steps(26, 18, 10);
        if now && i == 1 {
            // Somebody's been in this one, looking for treasure. It was only a person.
            s.post(
                tone(c, 8),
                p,
                &[
                    (r, y - 0.6),
                    (0.86 * r, y + 0.7 * h),
                    (0.44 * r, y + 0.9 * h),
                ],
                n,
            );
            s.post(
                tone(c, -14),
                p,
                &[
                    (0.36 * r, y + 0.9 * h - 0.05),
                    (0.36 * r, y + 0.9 * h + 0.06),
                ],
                n,
            );
        } else {
            s.post(
                tone(c, (i % 3) as i32 * 5),
                p,
                &[
                    (r, y - 0.6),
                    (0.9 * r, y + 0.7 * h),
                    (0.7 * r, y + h),
                    (0., y + 1.12 * h),
                ],
                n,
            );
        }
        for k in 0..s.steps(30, 18, 0) {
            let v = Vec2::from_angle(2.4 * k as f32) * (0.97 * r);
            let q = p + v;
            s.boulder(
                tone(c, (k % 4) as i32 * 7 - 8),
                q,
                high(q) - 0.2,
                0.7 + 0.4 * odd(k + i),
            );
        }
        for k in 0..stones {
            let u = [-0.8, 0.8, 0.][k] * r;
            let lo = if k == 2 { y + 0.8 * h } else { y + 0.5 * h };
            let tall = if now && odd(i * 3 + k) < 0.25 {
                1.
            } else {
                2.6
            };
            s.taper(
                tone(c, 16),
                [p.x + u, p.y, 0.8, 0.5],
                lo - 0.5,
                lo + tall,
                [0.5, 0.3],
            );
        }
    }
    if now {
        folk(s, &[(-12., 22.), (-10., 23.)], high(Vec2::new(-11., 22.)));
        for i in 0..3 {
            let p = Vec2::new(60. + 4. * i as f32, 34. + 3. * odd(i));
            camel(s, p, 2. + 0.3 * i as f32, high(p));
        }
    } else {
        let all: Vec<_> = (0..14)
            .map(|i| {
                let v = Vec2::new(12., 8.) + Vec2::from_angle(0.24 * i as f32 + 0.1) * 18.;
                (v.x, v.y)
            })
            .collect();
        folk(s, &all, high(Vec2::new(12., 26.)));
    }
    let p = Vec2::new(-74., -48.);
    thorn(s, p, high(p), 9.);
    for i in 0..s.steps(28, 20, 10) {
        let p = Vec2::from_angle(0.2244 * i as f32) * Vec2::new(94., 78.) * (0.88 + 0.16 * odd(i));
        thorn(s, p, high(p), 3.5 + 2. * odd(i));
    }
}
