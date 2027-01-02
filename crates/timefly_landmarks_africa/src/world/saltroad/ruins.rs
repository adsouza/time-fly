//! A castle nobody remembers building, some people in jars, and a queen.
use super::*;

/// Djado. It's on a rock, and it goes all the way up it, and there's wet all round with palms in.
pub(super) fn djado(s: &mut Site) {
    let now = s.phase == Some("now");
    let out = |p: Vec2| (p / Vec2::new(52., 42.)).length() + 0.05 * (3. * p.y.atan2(p.x)).sin();
    // It goes up in steps, so there's somewhere flat to put a house.
    let high = |p: Vec2| {
        let t = out(p);
        let rock = 6. * ease(1.02, 0.94, t) + 5. * ease(0.76, 0.69, t) + 5. * ease(0.46, 0.4, t);
        let bog = ((p - Vec2::new(-14., 62.)) / Vec2::new(44., 11.)).length();
        let dry = 0.9 * ease(0.85, 1.15, bog);
        LOW + dry + rock + 0.2 * slow(p, 0.08) * ease(1.1, 1.4, bog)
    };
    ground(s, [106., 96.], [118, 106], high, |p, _, steep| {
        let bog = ((p - Vec2::new(-14., 62.)) / Vec2::new(44., 11.)).length();
        if bog < 0.9 {
            return [92, 126, 122];
        }
        let sand = mix([238, 196, 136], [224, 170, 112], 0.5 + 0.8 * slow(p, 0.05));
        let sand = mix([136, 142, 82], sand, ease(0.9, 1.6, bog));
        let rock = mix([196, 150, 112], [142, 106, 84], ease(0.4, 1., steep));
        mix(rock, sand, ease(0.98, 1.08, out(p)))
    });
    let c: Colour = [208, 166, 122];
    for (k, (r, n)) in [(0.85, 22), (0.58, 14), (0.3, 7)].into_iter().enumerate() {
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (k % 2) as f32) / n as f32;
            let p = Vec2::from_angle(a) * Vec2::new(52., 42.) * r;
            let lo = high(p);
            let shade = tone(c, ((i + 2 * k) % 5) as i32 * 7 - 18);
            let size = [p.x, p.y, 10.4, 8.6];
            if k == 0 && i == 5 {
                continue;
            }
            if now && (i + k) % 5 != 0 {
                s.rooms_left(shade, size, [2, 1], 0.8, [lo - 0.9, 3.9]);
            } else if now {
                s.block(shade, size, lo - 0.9, lo + 4.4);
                s.broken(tone(shade, -10), [p.x, p.y, 10.4, 0.8], lo + 4.3, 1.4);
            } else {
                mudhouse(s, shade, size, lo, 4.2 + 1.6 * odd(i + 9 * k));
            }
        }
    }
    let y = high(Vec2::ZERO);
    let tall = if now { 9.4 } else { 12. };
    s.taper(tone(c, 10), [0., 0., 7., 7.], y - 1., y + tall, [5., 5.]);
    if !now {
        s.battlements(tone(c, 10), [0., 0., 5., 5.], y + tall - 0.1, 0.9);
    }
    for (i, x) in [-1., 1.].into_iter().enumerate() {
        // The watchtowers. You can see somebody coming for a whole day before they've come.
        let p = Vec2::new(41. * x, 20. - 34. * i as f32);
        let lo = LOW + 0.5;
        let h = if now { 9. + 1.4 * x } else { 12.4 };
        s.post(tone(c, -6), p, &[(3.4, lo - 0.6), (2.5, lo + h)], 12);
    }
    for i in 0..s.steps(86, 62, 30) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(98., 88.) * (0.6 + 0.34 * odd(i));
        let bog = ((p - Vec2::new(-14., 62.)) / Vec2::new(44., 11.)).length();
        if out(p) > 1.16 && bog > 1.1 && (p.y > 20. || i % 3 == 0) {
            palm(s, p, high(p), 7. + 3.4 * odd(i + 3));
        }
    }
    if now {
        for i in 0..s.steps(46, 30, 10) {
            let a = TAU * odd(i + 5);
            let p = Vec2::from_angle(a) * Vec2::new(52., 42.) * (1.06 + 0.1 * odd(i));
            s.boulder(tone(c, -12), p, high(p) - 0.2, 0.5 + 0.5 * odd(i + 8));
        }
        for i in 0..6 {
            let p = Vec2::new(40. + 7. * (i % 3) as f32, 46. + 7. * (i / 3) as f32);
            hut(s, p, high(p) - 0.1, 2.);
        }
        folk(s, &[(36., 50.), (38., 54.)], high(Vec2::new(37., 52.)));
        return;
    }
    for i in 0..9 {
        let p = Vec2::new(28. + 7. * i as f32, 47. - 4. * i as f32);
        if inside(p, [106., 96.], 0.84) {
            camel(s, p, -0.5, high(p));
        }
    }
    for i in 0..14 {
        let p = Vec2::new(12. + 22. * odd(i), 44. + 7. * odd(i + 9));
        folk(s, &[(p.x, p.y)], high(p));
    }
}

/// Somebody's jar, upside down over them, and a person on top so you'd know who.
fn jar(s: &mut Site, p: Vec2, lo: f32, i: usize) {
    let c: Colour = tone([188, 112, 76], (i % 4) as i32 * 9 - 14);
    let (r, h) = [(0.24, 1.2), (0.42, 0.72), (0.36, 1.)][i % 3];
    s.post(
        c,
        p,
        &[
            (r * 1.1, lo - 0.3),
            (r, lo + 0.2 * h),
            (r, lo + 0.8 * h),
            (0.3 * r, lo + h),
        ],
        s.steps(8, 5, 4),
    );
    if !s.near() {
        return;
    }
    let y = lo + h - 0.03;
    if i.is_multiple_of(5) {
        // He's got a horse. It's the oldest horse anybody round here's got, and it's made of the same stuff as the jar.
        s.block(tone(c, 10), [p.x, p.y, 0.5, 0.14], y + 0.16, y + 0.32);
        for u in [-0.2, 0.2] {
            s.block(tone(c, 10), [p.x + u, p.y, 0.06, 0.12], y - 0.02, y + 0.2);
        }
        s.block(tone(c, 10), [p.x + 0.28, p.y, 0.16, 0.1], y + 0.3, y + 0.5);
        s.block(tone(c, 18), [p.x, p.y, 0.12, 0.16], y + 0.3, y + 0.62);
    } else {
        s.block(tone(c, 12), [p.x, p.y, 0.16, 0.14], y, y + 0.24);
        s.block(tone(c, 18), [p.x, p.y, 0.2, 0.06], y + 0.23, y + 0.46);
    }
}

/// Bura. There's low flat hills nearly all the way round, and a gap at `+z`.
pub(super) fn bura(s: &mut Site) {
    let dug = s.phase == Some("dug");
    let edge = |p: Vec2| {
        let q = p / Vec2::new(84., 76.);
        q.length() + 0.05 * (5. * p.y.atan2(p.x)).sin() - 0.5 * ease(0.5, 0.9, q.y)
    };
    let trench = |p: Vec2| dug && p.x.abs() < 10.4 && p.y.abs() < 8.;
    let high = |p: Vec2| {
        let hill = 13. * ease(0.94, 1.06, edge(p));
        let soil = if trench(p) { 0. } else { 2.4 };
        LOW + soil + hill + 0.25 * slow(p, 0.07)
    };
    ground(s, [108., 98.], [108, 98], high, |p, _, _| {
        let sand = mix([226, 166, 112], [206, 140, 92], 0.5 + 0.8 * slow(p, 0.05));
        mix(sand, [152, 88, 66], ease(0.9, 1.02, edge(p)))
    });
    let y = LOW + 2.4;
    if dug {
        let lo = LOW + 0.1;
        for i in 0..s.steps(56, 30, 12) {
            let p = Vec2::new(-8.4 + 2.4 * (i % 8) as f32, -6. + 2. * (i / 8) as f32);
            jar(s, p + Vec2::new(0.7 * odd(i), 0.5 * odd(i + 9)), lo, i);
        }
        // It's got a tin roof now. It's the biggest roof they've ever had, and they've never had a roof.
        let tin: Colour = [176, 182, 184];
        s.ridged(tin, [0., 0., 29., 22.], y + 4.2, 2.4);
        for x in [-13.4, -4.5, 4.5, 13.4] {
            for z in [-10., 10.] {
                s.block([92, 100, 104], [x, z, 0.3, 0.3], y - 0.6, y + 4.4);
            }
        }
        for (x, z) in [(26., 12.), (31., 15.), (36., 12.)] {
            tent(s, [232, 226, 206], Vec2::new(x, z), high(Vec2::new(x, z)));
        }
        folk(s, &[(-6., -4.6), (3.2, 2.2), (7., -2.2)], lo);
        folk(
            s,
            &[(-12., 13.), (4., 13.), (22., 8.), (-18., 4.), (15.6, -3.)],
            y,
        );
        for i in 0..s.steps(40, 24, 8) {
            // And those holes are people who came to take the horses. They didn't ask.
            let p = Vec2::from_angle(2.4 * i as f32) * (26. + 24. * odd(i + 3));
            s.ring([182, 122, 82], p, [0.9, 1.9], high(p) - 0.2, high(p) + 0.28);
        }
    } else {
        for i in 0..s.steps(150, 80, 26) {
            let r = 4. + 26. * ((i as f32 + 0.5) / 150.).sqrt();
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(r, 0.8 * r);
            jar(s, p, high(p) - 0.1, i);
        }
        let heap = Vec2::new(-46., -8.);
        for i in 0..18 {
            // The altar. It's a heap, but it's a very serious heap.
            let p = heap + Vec2::from_angle(2.4 * i as f32) * 1.3 * (i as f32).sqrt();
            s.boulder([146, 104, 86], p, high(p) - 0.5, 1.5 - 0.04 * i as f32);
        }
        for i in 0..9 {
            let p = Vec2::new(36. + 9. * (i % 3) as f32, -18. + 12. * (i / 3) as f32);
            if inside(p, [84., 76.], 0.72) {
                hut(s, p, high(p) - 0.1, 2.4);
            }
        }
        for i in 0..22 {
            let p = Vec2::new(-20. + 40. * odd(i), 27. + 9. * odd(i + 30));
            folk(s, &[(p.x, p.y)], high(p));
        }
        for (i, x) in [-8., -2., 5.].into_iter().enumerate() {
            let p = Vec2::new(x, 33. + 3. * i as f32);
            let pony = Beast {
                coat: [[142, 92, 62], [206, 182, 152], [92, 68, 56]][i],
                size: [1.9, 1.35, 0.5],
                horns: 0.,
            };
            beast(s, pony, p, 0.3, high(p));
        }
    }
    for (x, z, h) in [(-34., 34., 7.), (42., 38., 6.5), (-10., -46., 7.5)] {
        let p = Vec2::new(x, z);
        thorn(s, p, high(p), h);
    }
}

/// Lougou. The stone's in the middle. The soldiers are at `+z`, and they've walked all the way from the sea and they've been horrible the whole way.
pub(super) fn lougou(s: &mut Site) {
    let now = s.phase == Some("now");
    let edge = |p: Vec2| -p.y - 62. - 5. * (0.06 * p.x).sin();
    let high = |p: Vec2| LOW + 0.9 + 12. * ease(0., 12., edge(p)) + 0.25 * slow(p, 0.06);
    ground(s, [108., 98.], [98, 88], high, |p, _, _| {
        let sand = mix([218, 150, 100], [196, 122, 80], 0.5 + 0.8 * slow(p, 0.05));
        mix(sand, [142, 84, 64], ease(-3., 5., edge(p)))
    });
    let y = LOW + 0.9;
    // Tunguma. You sit by it on Wednesday and it knows if you did it.
    let at = Vec2::new(0., 0.);
    s.ring([206, 146, 102], at, [3.4, 4.1], y - 0.5, y + 0.58);
    s.boulder([92, 82, 78], at, y - 0.4, 1.3);
    let house: Colour = [206, 146, 102];
    for i in 0..34 {
        let a = TAU * (i as f32 * 0.618);
        let p = Vec2::from_angle(a) * (20. + 5.4 * (i as f32).sqrt()) * Vec2::new(1.25, 1.);
        let p = p - Vec2::new(0., 8.);
        if p.y > 24. || p.y < -56. || !inside(p, [108., 98.], 0.8) {
            continue;
        }
        if i % 4 == 0 {
            // For millet. It's on legs, so the mice have to ask.
            s.post(tone(house, 10), p, &[(1.3, y + 0.2), (1.9, y + 3.)], 10);
            s.post(THATCH, p, &[(2.5, y + 2.8), (0., y + 5.)], 10);
            for k in 0..3 {
                let q = p + Vec2::from_angle(2.1 * k as f32);
                s.boulder([122, 106, 98], q, y - 0.3, 0.45);
            }
        } else if now && i % 3 == 0 {
            mudhouse(s, house, [p.x, p.y, 8., 6.6], y, 3.);
        } else {
            hut(s, p, high(p) - 0.1, 2.6);
        }
    }
    let palace = Vec2::new(0., -30.);
    mudhouse(s, tone(house, -6), [palace.x, palace.y, 15., 10.], y, 4.6);
    for d in [-7.2, 7.2] {
        spike(
            s,
            tone(house, 4),
            Vec2::new(palace.x + d, palace.y + 4.6),
            y,
            [2.2, 1.2, 6.6],
            3,
        );
    }
    for (x, z) in [(-12., -9.), (26., -40.), (-52., 2.)] {
        s.tree(Vec2::new(x, z), y - 0.2, 9.);
    }
    if now {
        // She's the fifteenth one. They ask the stone who's next, and it's always somebody's aunt.
        s.figure([226, 222, 210], Vec2::new(0., -2.6), y, 1.7);
        for i in 0..18 {
            let p = Vec2::from_angle(0.1 + 2.9 * i as f32 / 18.) * (6. + 1.4 * (i % 2) as f32);
            folk(s, &[(p.x, p.y)], y);
        }
        for i in 0..8 {
            let p = Vec2::new(-50. + 13. * i as f32, 44. + 7. * odd(i));
            if i % 2 == 0 {
                cow(s, p, 0.6 * odd(i), high(p), i);
            } else {
                thorn(s, p, high(p), 5.);
            }
        }
        return;
    }
    s.figure([196, 52, 46], Vec2::new(0., 4.), y, 1.95);
    for i in 0..s.steps(54, 34, 0) {
        let p = Vec2::new(-38. + 76. * odd(i), 9. + 12. * odd(i + 30));
        folk(s, &[(p.x, p.y)], y);
        if s.near() {
            s.rod(
                OAK,
                Vec3::new(p.x + 0.4, y, p.y),
                Vec3::new(p.x + 0.5, y + 2.6, p.y + 0.3),
                0.04,
            );
        }
    }
    for i in 0..s.steps(64, 40, 0) {
        // They stood in lines, because that's what they'd practised.
        let (a, b) = (i % 16, i / 16);
        let p = Vec2::new(-22.5 + 3. * a as f32, 62. + 2.8 * b as f32);
        let v = high(p);
        s.figure([222, 212, 190], p, v, 1.75);
        if s.near() {
            s.block([156, 46, 42], [p.x, p.y, 0.34, 0.34], v + 1.7, v + 1.95);
        }
    }
    let gun = Vec2::new(-29., 63.);
    for d in [-0.7, 0.7] {
        let v = high(gun);
        s.block(OAK, [gun.x + d, gun.y, 0.16, 1.2], v - 0.1, v + 1.1);
    }
    s.rod(
        [72, 76, 78],
        Vec3::new(gun.x, high(gun) + 0.8, gun.y + 0.9),
        Vec3::new(gun.x, high(gun) + 1.3, gun.y - 1.5),
        0.16,
    );
}
