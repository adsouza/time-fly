//! One church the bishop wanted to look like Rome and one everybody carried stones to.
use super::*;

/// A church tower that goes in a bit at every floor, with a pointed hat.
fn belfry(s: &mut Site, c: Colour, p: Vec2, lo: f32, [w, h]: [f32; 2], hat: Colour) {
    let mut v = lo - 0.8;
    for (k, t) in [0.42, 0.7, 1.].into_iter().enumerate() {
        let w = w - 0.5 * k as f32;
        let top = lo + 0.84 * h * t;
        s.block(c, [p.x, p.y, w, w], v, top);
        s.block(
            tone(c, 16),
            [p.x, p.y, w + 0.4, w + 0.4],
            top - 0.3,
            top + 0.1,
        );
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let q = p + out * (0.5 * w + 0.04);
            s.light(
                DARK,
                Vec3::new(q.x, top - 4.2, q.y),
                out,
                [0.3 * w, 2.9],
                true,
            );
        }
        v = top;
    }
    let w = w - 0.9;
    s.taper(hat, [p.x, p.y, w, w], v, lo + h, [0.2, 0.2]);
    s.rod(
        OAK,
        Vec3::new(p.x, lo + h - 0.3, p.y),
        Vec3::new(p.x, lo + h + 1.6, p.y),
        0.08,
    );
    s.rod(
        OAK,
        Vec3::new(p.x - 0.5, lo + h + 1.1, p.y),
        Vec3::new(p.x + 0.5, lo + h + 1.1, p.y),
        0.08,
    );
}

/// Bamako. The front's at `+z`.
pub(super) fn bamako(s: &mut Site) {
    let half = s.phase == Some("half");
    let high = |p: Vec2| LOW + 0.8 + 0.1 * slow(p, 0.07);
    ground(s, [70., 74.], [46, 50], high, |p, _, _| {
        mix([206, 142, 102], [186, 152, 104], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 0.8;
    let c: Colour = [196, 142, 106];
    let pale = tone(c, 24);
    let roof: Colour = [162, 88, 66];
    // It's forty-eight metres, and it's made of actual stones, and they're all exactly as heavy as each other.
    let (back, front) = (-24., 24.);
    let h = if half { 5.6 } else { 11. };
    s.block(c, [0., 0., 12., front - back], y - 0.8, y + h);
    for k in 0..7 {
        let z = back + 4.4 + 6. * k as f32;
        for d in [-1., 1.] {
            s.block(pale, [6.2 * d, z + 3., 1.1, 1.3], y - 0.8, y + h - 0.6);
            s.light(
                DARK,
                Vec3::new(6.04 * d, y + 2., z),
                Vec2::new(d, 0.),
                [1.5, 3.2],
                true,
            );
            if !half {
                s.light(
                    DARK,
                    Vec3::new(6.04 * d, y + 6.8, z),
                    Vec2::new(d, 0.),
                    [1.2, 2.4],
                    true,
                );
            }
        }
    }
    for d in [-1., 1.] {
        s.block(c, [8.4 * d, -12., 6., 9.], y - 0.8, y + h - 0.8);
    }
    s.post(
        c,
        Vec2::new(0., back),
        &[(5., y - 0.8), (5., y + h - 1.6)],
        s.steps(18, 12, 8),
    );
    s.block(pale, [0., front + 0.5, 12.6, 1.4], y - 0.8, y + h + 0.1);
    for (x, w, v) in [(0., 2.6, 4.6), (-4., 1.6, 3.4), (4., 1.6, 3.4)] {
        s.light(DARK, Vec3::new(x, y, front + 1.24), Vec2::Y, [w, v], true);
    }
    if half {
        // You put the sticks up first and then you build the church inside them. Then you take the sticks away.
        for k in 0..9 {
            let z = -24. + 6. * k as f32;
            for d in [-8.4, 8.4] {
                s.rod(
                    OAK,
                    Vec3::new(d, y - 0.3, z),
                    Vec3::new(d, y + 11.8, z),
                    0.12,
                );
                for v in [3.6, 7.2, 10.8] {
                    if k > 0 {
                        s.rod(
                            OAK,
                            Vec3::new(d, y + v, z - 6.),
                            Vec3::new(d, y + v, z),
                            0.09,
                        );
                    }
                }
            }
        }
        for i in 0..14 {
            let p = Vec2::new(-26. + 52. * odd(i), 32. + 12. * odd(i + 9));
            folk(s, &[(p.x, p.y)], y);
            s.block(c, [p.x + 1.6, p.y, 1.1, 0.8], y - 0.1, y + 0.6);
        }
    } else {
        s.ridged(roof, [0., 0., 12.8, 48.6], y + h - 0.05, 3.2);
        for d in [-1., 1.] {
            s.ridged(roof, [8.2 * d, -12., 6.6, 9.6], y + h - 0.85, 2.4);
        }
        // There's a dome, and it's all stones leaning on each other, and nobody's allowed to sneeze.
        s.post(
            pale,
            Vec2::new(0., -12.),
            &[(4.6, y + 10.), (4.6, y + 15.2)],
            s.steps(16, 12, 8),
        );
        s.medal(pale, Vec3::new(0., y + 9., front + 1.24), Vec2::Y, 1.2);
        for k in 0..4 {
            let t = k as f32 / 4. * 1.5;
            let u = (k + 1) as f32 / 4. * 1.5;
            s.post(
                roof,
                Vec2::new(0., -12.),
                &[
                    (4.9 * t.cos(), y + 15.1 + 3.6 * t.sin()),
                    (4.9 * u.cos(), y + 15.1 + 3.6 * u.sin()),
                ],
                s.steps(16, 12, 8),
            );
        }
        belfry(s, c, Vec2::new(-9., 20.), y, [5.6, 25.], roof);
        for i in 0..18 {
            let p = Vec2::new(-20. + 42. * odd(i), 30. + 15. * odd(i + 9));
            folk(s, &[(p.x, p.y)], y);
        }
    }
    for i in 0..14 {
        let a = 0.45 * i as f32 + 0.2;
        let p = Vec2::from_angle(a) * Vec2::new(50., 57.) * (0.9 + 0.1 * odd(i));
        if p.y < 24. || p.x.abs() > 26. {
            s.tree(p, high(p) - 0.2, 7. + 3. * odd(i + 2));
        }
    }
}

/// Mandiakuy. It's the fourth go. The first one was straw, and then mud, like the pigs.
pub(super) fn mandiakuy(s: &mut Site) {
    let fell = s.phase == Some("fell");
    let high = |p: Vec2| LOW + 0.8 + 0.2 * slow(p, 0.05);
    ground(s, [92., 84.], [60, 54], high, |p, _, _| {
        mix([216, 160, 112], [172, 158, 98], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 0.8;
    if fell {
        s.rooms_left(MUD, [0., -4., 12., 36.], [1, 1], 1., [y - 0.5, 2.6]);
        for i in 0..16 {
            let p = Vec2::new(-7. + 14. * odd(i), -20. + 32. * odd(i + 20));
            s.boulder(
                tone(MUD, (i % 3) as i32 * 9 - 12),
                p,
                y - 0.5,
                1. + 1.1 * odd(i + 4),
            );
        }
        for k in 0..5 {
            let z = -16. + 6. * k as f32;
            s.rod(
                OAK,
                Vec3::new(-6., y + 0.6, z),
                Vec3::new(5., y + 2.6 + 0.3 * k as f32, z + 2.),
                0.16,
            );
        }
        s.taper(MUD, [0., 15., 4., 4.], y - 0.6, y + 8., [3., 3.]);
        for i in 0..12 {
            folk(s, &[(-12. + 2.2 * i as f32, 24. + 3. * odd(i))], y);
        }
        for i in 0..s.steps(18, 0, 0) {
            let (x, z) = (11. + 1.3 * (i % 6) as f32, 15. + 1.6 * (i / 6) as f32);
            s.block([92, 122, 146], [x, z, 0.6, 0.6], y - 0.3, y + 0.56);
            s.block([92, 122, 146], [x, z + 0.3, 0.6, 0.1], y - 0.3, y + 1.1);
        }
    } else {
        stones(s, y);
    }
    for i in 0..s.steps(22, 22, 14) {
        let a = 0.2 + TAU * i as f32 / 22.;
        let p = Vec2::from_angle(a) * Vec2::new(74., 68.) * (0.88 + 0.12 * (i % 2) as f32);
        if p.y < 46. {
            mudhouse(
                s,
                tone(MUD, (i % 4) as i32 * 7 - 10),
                [p.x, p.y, 7.6, 6.],
                high(p),
                2.8,
            );
            s.post(
                THATCH,
                p + Vec2::new(6.6, 1.),
                &[(1.9, y + 1.7), (0., y + 3.2)],
                9,
            );
            s.post(
                MUD,
                p + Vec2::new(6.6, 1.),
                &[(1.2, y - 0.4), (1.4, y + 1.8)],
                9,
            );
        }
    }
    for (x, z) in [(-44., 44.), (46., 40.), (-40., -44.)] {
        bush(s, Vec2::new(x, z), high(Vec2::new(x, z)), 11., 1);
    }
}

/// The stone one. Brother Gratien said it'd take two years, and it did, and that never happens.
fn stones(s: &mut Site, y: f32) {
    let c: Colour = [232, 222, 200];
    let (back, front) = (-29., 26.);
    s.block(c, [0., -1.5, 17., 55.], y - 0.8, y + 9.4);
    s.ridged(TIN, [0., -1.5, 18.2, 55.6], y + 9.3, 4.4);
    s.block(c, [0., -15., 32., 11.], y - 0.8, y + 8.6);
    s.ridged(TIN, [0., -15., 32.8, 12.], y + 8.5, 4.2);
    for k in 0..8 {
        let z = back + 5. + 6.4 * k as f32;
        for d in [-1., 1.] {
            if (z + 15.).abs() > 7. {
                s.taper(
                    c,
                    [8.8 * d, z + 3.2, 1.6, 1.3],
                    y - 0.8,
                    y + 8.8,
                    [0.7, 0.9],
                );
                s.light(
                    DARK,
                    Vec3::new(8.54 * d, y + 2.4, z),
                    Vec2::new(d, 0.),
                    [1.7, 4.6],
                    true,
                );
            }
        }
    }
    for d in [-1., 1.] {
        for z in [-18., -12.] {
            s.light(
                DARK,
                Vec3::new(16.04 * d, y + 2.4, z),
                Vec2::new(d, 0.),
                [1.6, 4.2],
                true,
            );
        }
        belfry(
            s,
            c,
            Vec2::new(7.2 * d, front + 1.4),
            y,
            [5.4, 30.],
            tone(c, -24),
        );
    }
    s.block(tone(c, 6), [0., front + 1.2, 9., 2.2], y - 0.8, y + 12.);
    // That's the cross. It's as tall as four dads and it's holding hands with both towers.
    s.block(
        [206, 196, 178],
        [0., front + 2.6, 1.1, 0.7],
        y + 4.6,
        y + 20.6,
    );
    s.block(
        [206, 196, 178],
        [0., front + 2.6, 6., 0.7],
        y + 15.4,
        y + 16.5,
    );
    s.light(
        DARK,
        Vec3::new(0., y, front + 2.34),
        Vec2::Y,
        [2.6, 4.2],
        true,
    );
    // And a cave for a lady, made out of what was left over.
    for (x, r, v) in [
        (-25.4, 1.6, 0.),
        (-20.6, 1.6, 0.),
        (-25., 1.3, 2.),
        (-21., 1.3, 2.),
        (-23., 1.6, 3.),
    ] {
        s.boulder(tone(c, -30), Vec2::new(x, 18.), y + v - 0.3, r);
    }
    s.figure(WHITE, Vec2::new(-23., 18.4), y + 0.3, 1.8);
    for i in 0..26 {
        let p = Vec2::new(
            -15. + 5. * (i % 7) as f32,
            36. + 4. * (i / 7) as f32 + 2. * odd(i),
        );
        folk(s, &[(p.x, p.y)], y);
    }
}
