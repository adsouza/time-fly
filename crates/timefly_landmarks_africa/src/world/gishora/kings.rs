//! Kings, and their mums, and two people who were lost.
use super::*;

/// The King's house. It's a basket, upside down, and it comes all the way to the ground, and the door's so low that
/// everybody has to bow, even if they weren't going to.
fn basket(s: &mut Site, p: Vec2, lo: f32, r: f32, h: f32, door: f32) {
    let n = s.steps(22, 15, 9);
    let rows = s.steps(5, 4, 3);
    for i in 0..rows {
        let (a, b) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
        let wide = |t: f32| r * (1. - t * t).max(0.).sqrt();
        let lip = if i > 0 { 0.07 } else { 0. };
        s.post(
            tone(THATCH, -6 + 7 * (i as i32 % 2)),
            p,
            &[(wide(a) + lip, lo + h * a - 0.1), (wide(b), lo + h * b)],
            n,
        );
    }
    s.post(OAK, p, &[(0.3, lo + h - 0.3), (0.12, lo + h + 0.9)], 6);
    let v = Vec2::from_angle(door);
    s.placed(p + v * (r - 0.2), door - 0.5 * PI, |s| {
        s.taper(THATCH, [0., 0., 2.2, 1.6], lo, lo + 1.5, [1., 1.2]);
        s.block(DARK, [0., 0.82, 0.9, 0.1], lo, lo + 0.9);
    });
}

/// One of the big drums. It's made out of a whole tree, and it's got a cow on the top, or a bit of one.
fn drum(s: &mut Site, p: Vec2, lo: f32) {
    let rows = [(0.3, lo - 0.1), (0.36, lo + 0.4), (0.46, lo + 1.)];
    s.post([146, 92, 62], p, &rows, s.steps(10, 8, 5));
    let skin = [(0.47, lo + 0.98), (0.46, lo + 1.06)];
    s.post([236, 222, 196], p, &skin, s.steps(10, 8, 5));
}

/// A fence of sticks along `line`, as high as `h`.
fn sticks(s: &mut Site, line: &[Vec2], lo: f32, h: f32) {
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mid = 0.5 * (a + b);
        let v = b - a;
        s.placed(mid, v.y.atan2(v.x), |s| {
            s.block(
                [156, 132, 96],
                [0., 0., v.length() + 0.1, 0.2],
                lo - 0.4,
                lo + h,
            );
        });
        if s.near() {
            s.rod(
                [126, 102, 76],
                Vec3::new(a.x, lo - 0.3, a.y),
                Vec3::new(a.x, lo + h + 0.3, a.y),
                0.08,
            );
        }
    }
}

/// Gishora. Three yards one behind the other, and the drums have got a house of their own. The drums are more important
/// than most people.
pub(super) fn gishora(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [90., 90.];
    let high = move |p: Vec2| {
        let side = ease(86., 60., p.x.abs()) * ease(86., 64., p.y.abs());
        LOW + side * (1.6 + 1.5 * ease(40., 70., p.length()) * slow(p, 0.06))
    };
    ground(s, half, [84, 84], high, |p, _, _| {
        let yard = ease(36., 32., (p - Vec2::new(0., -6.)).length());
        let grass = mix([112, 142, 72], [146, 146, 82], 0.5 + 0.8 * slow(p, 0.06));
        mix(grass, [196, 136, 96], yard)
    });
    let y = high(Vec2::ZERO);
    let ring = |r: f32, c: Vec2, from: f32, to: f32, n: usize| -> Vec<Vec2> {
        (0..=n)
            .map(|i| c + r * Vec2::from_angle(from + (to - from) * i as f32 / n as f32))
            .collect()
    };
    // The door's at the front, and the yards go backwards from it.
    let n = s.steps(26, 20, 10);
    sticks(
        s,
        &ring(33., Vec2::new(0., -6.), 0.5 * PI + 0.1, 2.5 * PI - 0.1, n),
        y,
        1.9,
    );
    for (z, gap) in [(8., 5.), (-22., -6.)] {
        let w = (33f32 * 33. - (z + 6.) * (z + 6.)).sqrt();
        sticks(s, &[Vec2::new(-w, z), Vec2::new(gap - 2., z)], y, 1.7);
        sticks(s, &[Vec2::new(gap + 2., z), Vec2::new(w, z)], y, 1.7);
    }
    basket(s, Vec2::new(0., -8.), y, 5.6, 6.2, 0.5 * PI);
    basket(s, Vec2::new(-17., 15.), y, 3.4, 4., 0.1);
    for x in [-12., -5., 9.] {
        basket(s, Vec2::new(x, -29.), y, 2.2, 2.7, 0.5 * PI);
    }
    for i in 0..3 {
        // And those are for the beans.
        let p = Vec2::new(16. + 3. * i as f32, -27.);
        let rows = [(0.9, y + 0.4), (1.2, y + 1.6), (1., y + 2.2)];
        s.post([186, 152, 102], p, &rows, 9);
        s.post(THATCH, p, &[(1.4, y + 2.15), (0., y + 3.2)], 9);
    }
    // They play them in a half ring, and one of them goes in the middle and jumps.
    let out = Vec2::new(0., 46.);
    let all = s.steps(13, 13, 7);
    for i in 0..all {
        let a = PI + PI * i as f32 / (all - 1) as f32;
        let p = out + 8. * Vec2::from_angle(a);
        drum(s, p, high(p));
        let q = out + 9.2 * Vec2::from_angle(a);
        folk(s, &[(q.x, q.y)], high(q));
    }
    drum(s, out, high(out));
    folk(s, &[(0.9, 46.4)], high(out) + if now { 0.7 } else { 0.5 });
    let crowd: Vec<_> = (0..if now { 9 } else { 18 })
        .map(|i| (-13. + 1.5 * i as f32, 57. + 3. * odd(i)))
        .collect();
    folk(s, &crowd, high(Vec2::new(0., 58.)));
    if now {
        for x in [-34., 30.] {
            let y = high(Vec2::new(x, 52.));
            s.block([206, 176, 142], [x, 52., 9., 6.], y - 0.6, y + 2.8);
            s.taper(TIN, [x, 52., 10., 7.], y + 2.75, y + 4., [8., 0.3]);
            s.block(DARK, [x, 55.05, 1., 0.1], y, y + 2.);
        }
    } else {
        for i in 0..7 {
            let p = Vec2::new(-46. + 3. * i as f32, 32. + 9. * odd(i));
            cow(s, p, 6. * odd(i), high(p), i);
        }
    }
    wood(s, half, if now { 60 } else { 40 }, 8., high, |p| {
        p.distance(Vec2::new(0., -6.)) < 42. || (p.y > 24. && p.x.abs() < 44.)
    });
    let p = Vec2::new(-54., -34.);
    bush(s, p, high(p), 13., 1);
}

/// Mpotsa. Four kings' mums are in here. Nobody's cut a branch off it ever, so you can see what everywhere used to look
/// like.
pub(super) fn mpotsa(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let wood_at = |p: Vec2| (p / Vec2::new(1.35, 1.)).length() - 62. + 9. * slow(p, 0.05);
    let high = move |p: Vec2| {
        let side = ease(186., 130., p.x.abs()) * ease(166., 110., p.y.abs());
        LOW + side * (9. + 13. * ease(120., 0., p.length()) + 2.5 * slow(p, 0.03)).max(0.)
    };
    ground(s, half, [116, 104], high, |p, _, _| {
        let d = wood_at(p);
        if d < 2. {
            return [72, 92, 56];
        }
        if now {
            // Fields, right up to the edge, and not one step over it.
            let k = ((p.x + 200.) / 24.).floor() as i32 * 3 + ((p.y + 200.) / 17.).floor() as i32;
            return match k.rem_euclid(5) {
                0 => [132, 152, 76],
                1 => [172, 122, 86],
                2 => [106, 136, 66],
                3 => [176, 162, 92],
                _ => [146, 142, 82],
            };
        }
        mix([142, 156, 82], [172, 160, 96], 0.5 + 0.8 * slow(p, 0.035))
    });
    for i in 0..s.steps(120, 80, 36) {
        let v = Vec2::from_angle(2.4 * i as f32) * 62. * ((i as f32 + 0.5) / 120.).sqrt();
        let p = v * Vec2::new(1.35, 1.) * (120. / s.steps(120, 80, 36) as f32).sqrt();
        if wood_at(p) < -3. && p.distance(Vec2::new(0., 20.)) > 9. {
            giant(s, p, high(p), 11. + 7. * odd(i), i);
        }
    }
    let p = Vec2::new(-14., -18.);
    giant(s, p, high(p), 24., 3);
    for i in 0..if now { 11 } else { 6 } {
        let p = Vec2::new(-130. + 24. * i as f32, 88. + 16. * odd(i));
        if now {
            let y = high(p);
            s.block([196, 142, 106], [p.x, p.y, 6., 4.6], y - 1., y + 2.6);
            s.taper(TIN, [p.x, p.y, 7., 5.6], y + 2.5, y + 3.6, [5.6, 0.3]);
        } else {
            basket(s, p, high(p), 2.6, 3.2, 0.5 * PI);
        }
    }
    // He's looking after it. His dad did, and his dad's dad.
    folk(s, &[(6., 74.), (-20., 82.)], high(Vec2::new(6., 76.)));
    for i in 0..6 {
        let p = Vec2::new(40. + 6. * i as f32, 78. + 9. * odd(i));
        cow(s, p, 6. * odd(i), high(p), i);
    }
}

/// The rock. Two men stopped here for two nights, and one of them scratched the date on it, so they'd know when they'd
/// been. That's what I call a holiday snap.
pub(super) fn rock(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [70., 60.];
    let high = move |p: Vec2| {
        let side = ease(67., 46., p.x.abs()) * ease(57., 40., p.y.abs());
        LOW + side * (4. - 0.05 * p.y + 0.9 * slow(p, 0.08)).max(0.)
    };
    ground(s, half, [76, 64], high, |p, _, _| {
        mix([126, 146, 76], [172, 150, 92], 0.5 + 0.8 * slow(p, 0.09))
    });
    let y = high(Vec2::ZERO);
    let c: Colour = [152, 142, 132];
    s.taper(c, [0., 0., 5.4, 3.6], y - 0.8, y + 2.5, [3.6, 2.]);
    s.boulder(tone(c, -10), Vec2::new(-2.6, -0.8), y - 0.6, 1.5);
    s.boulder(tone(c, 8), Vec2::new(2.4, -1.2), y - 0.5, 1.2);
    for k in 0..3 {
        let lo = y + 1.5 - 0.4 * k as f32;
        let z = 1.62 - 0.24 * (lo - y);
        s.block(WHITE, [0., z, [0.7, 1.5, 1.1][k], 0.1], lo, lo + 0.14);
    }
    if now {
        folk(s, &[(1.6, 4.4), (-1.2, 5.), (5., 6.)], y - 0.3);
        for i in 0..9 {
            let a = Vec2::from_angle(0.7 * i as f32) * 9.;
            s.boulder([236, 232, 224], a, high(a) - 0.1, 0.3);
        }
    } else {
        for x in [-15., -8.] {
            let p = Vec2::new(x, 11.);
            s.ridged([226, 212, 182], [p.x, p.y, 4.4, 3.4], high(p) - 0.1, 2.4);
        }
        let p = Vec2::new(9., 12.);
        folk(s, &[(1., 4.), (-0.6, 4.2)], y - 0.3);
        let crew: Vec<_> = (0..11)
            .map(|i| (4. + 1.6 * i as f32, 13. + 4. * odd(i)))
            .collect();
        folk(s, &crew, high(p));
        for i in 0..8 {
            let q = Vec2::new(5. + 1.2 * (i % 4) as f32, 19. + (i / 4) as f32);
            s.block(
                [156, 116, 82],
                [q.x, q.y, 0.9, 0.6],
                high(q) - 0.1,
                high(q) + 0.5,
            );
        }
    }
    wood(s, half, 34, 6., high, |p| {
        p.length() < 26. || slow(p, 0.05) > 0.5
    });
    let p = Vec2::new(-24., -18.);
    bush(s, p, high(p), 9., 1);
}

/// Deim Zubeir. There's a long ditch here, and a tree. People were kept in the ditch. It's filling in by itself, with
/// leaves.
pub(super) fn trench(s: &mut Site) {
    let half = [170., 130.];
    let line = |p: Vec2| (p.y - 10. - 16. * (0.016 * p.x).sin()).abs();
    let high = move |p: Vec2| {
        let side = ease(166., 130., p.x.abs()) * ease(126., 96., p.y.abs());
        let dig = 3.6 * ease(7., 2.5, line(p)) * ease(140., 116., p.x.abs());
        let bank = 1.5 * ease(5., 0., (line(p) - 10.).abs()) * ease(140., 116., p.x.abs());
        LOW + side * (5. + bank - dig + 0.5 * slow(p, 0.05))
    };
    ground(s, half, [136, 116], high, |p, _, _| {
        let d = line(p);
        if d < 5. && p.x.abs() < 126. {
            return [126, 92, 66];
        }
        let grass = mix([146, 146, 82], [186, 156, 102], 0.5 + 0.8 * slow(p, 0.05));
        mix([172, 126, 86], grass, ease(8., 15., d))
    });
    wood(s, half, 110, 7., high, |p| {
        line(p) < 17. || slow(p, 0.03) > 0.45
    });
    let p = Vec2::new(-14., -14.);
    bush(s, p, high(p), 14., 1);
    for i in 0..3 {
        let p = Vec2::new(-90. + 9. * i as f32, 70. + 6. * odd(i));
        hut(s, p, high(p), 2.6);
    }
    folk(
        s,
        &[(4., 30.), (5.4, 30.6), (2., 31.)],
        high(Vec2::new(4., 30.)),
    );
}
