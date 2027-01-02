//! Things somebody put up on purpose.
use super::*;

const LATERITE: Colour = [162, 104, 82];

/// One side of the college: `n` windows along and four floors up, with the holes left in.
fn face(s: &mut Site, c: Colour, [x0, x1]: [f32; 2], z: f32, n: usize, y: f32) {
    let pitch = (x1 - x0) / n as f32;
    let (l, mid) = (x1 - x0, 0.5 * (x0 + x1));
    for floor in 0..4 {
        let lo = y + 4. * floor as f32;
        s.block(c, [mid, z, l, 0.8], lo - 0.1, lo + 1.1);
        s.block(c, [mid, z, l, 0.8], lo + 3.2, lo + 4.);
        for i in 0..=n {
            let edge = i == 0 || i == n;
            let w = if edge { 0.5 } else { 1. } * (pitch - 1.5);
            let x = x0 + pitch * i as f32;
            let x = if i == 0 {
                x + 0.5 * w
            } else if i == n {
                x - 0.5 * w
            } else {
                x
            };
            s.block(c, [x, z, w, 0.8], lo + 1., lo + 3.3);
        }
    }
}

/// The Old College. It was the first place like it for ever such a long way, and people came on ships to do their
/// homework. Then the trains had it, and then a judge, and then a fire.
pub(super) fn college(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW;
    s.block(
        if now { [126, 136, 82] } else { [196, 166, 126] },
        [0., 0., 48., 28.],
        -0.6,
        y,
    );
    let c = if now { tone(LATERITE, -14) } else { LATERITE };
    let n = s.steps(10, 10, 6);
    face(s, c, [-17., 17.], 6.1, n, y);
    face(s, c, [-17., 17.], -6.1, n, y);
    for side in [-1., 1.] {
        s.placed(Vec2::new(16.6 * side, 0.), 0.5 * PI, |s| {
            face(s, c, [-5.7, 5.7], 0., 3, y);
        });
        let band = tone(c, 18);
        for h in [4., 8., 12.] {
            s.block(band, [0., 6.6 * side, 34.4, 0.3], y + h - 0.2, y + h + 0.2);
        }
        for x in [-17., 17.] {
            s.block(band, [x, 6.2 * side, 1.3, 1.3], y - 0.3, y + 16.1);
        }
    }
    if now {
        // No roof and no floors. There's a tree doing a degree in there.
        for i in 0..s.steps(9, 7, 4) {
            let x = -15. + 3.6 * i as f32;
            s.broken(tone(c, -10), [x, 0., 3., 0.7], y - 0.2, 1.5 + 3.5 * odd(i));
        }
        let p = Vec2::new(-9., 1.);
        bush(s, p, y, 9., 1);
        for i in 0..s.steps(13, 9, 5) {
            let x = -22.5 + 3.75 * i as f32 * 12. / (s.steps(13, 9, 5) - 1) as f32;
            s.block([146, 150, 150], [x, 13., 0.14, 0.14], y - 0.3, y + 2.2);
        }
        s.block([156, 160, 160], [0., 13., 45., 0.06], y + 1.9, y + 2.);
        s.block([156, 160, 160], [0., 13., 45., 0.06], y + 0.9, y + 1.);
        // Something tall, or it won't be as tall as it was.
        s.block(tone(c, -6), [14.4, -4.2, 1.4, 1.2], y + 14., y + 19.4);
        folk(s, &[(4., 10.), (5.4, 10.4)], y);
    } else {
        s.block([72, 62, 58], [0., 0., 32.2, 10.8], y - 0.2, y + 15.9);
        for floor in 0..4 {
            let lo = y + 4. * floor as f32;
            for i in 0..s.steps(10, 10, 0) {
                let x = -17. + 3.4 * (i as f32 + 0.5);
                for z in [-6.1, 6.1] {
                    s.block([232, 226, 206], [x, z, 0.14, 0.2], lo + 1.1, lo + 3.2);
                    s.block([232, 226, 206], [x, z, 1.5, 0.2], lo + 2.1, lo + 2.2);
                }
            }
        }
        s.taper(
            [122, 112, 108],
            [0., 0., 36., 14.6],
            y + 16.,
            y + 19.4,
            [24., 0.5],
        );
        s.block([212, 196, 166], [0., 7.6, 5., 3.], y - 0.2, y + 0.5);
        for x in [-2., 2.] {
            s.block([226, 212, 186], [x, 8.6, 0.5, 0.5], y, y + 3.4);
        }
        s.block([226, 212, 186], [0., 7.7, 5., 2.6], y + 3.3, y + 3.9);
        let all: Vec<_> = (0..11)
            .map(|i| (-19. + 3.6 * i as f32, 9.8 + 3. * odd(i)))
            .collect();
        folk(s, &all, y);
    }
}

/// The gate. It was the way in to somewhere safe, for people who'd been let off the slave ships. It says so on the top.
/// People used to come and touch it, and some of them still do.
pub(super) fn gate(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW;
    s.block([186, 156, 126], [0., 0., 30., 24.], -0.6, y);
    let c: Colour = if now {
        [240, 238, 230]
    } else {
        [206, 190, 166]
    };
    let wall = if now { tone(c, -10) } else { LATERITE };
    for side in [-1., 1.] {
        s.block(wall, [9.4 * side, 0., 10.2, 0.7], y - 0.3, y + 2.9);
        s.block(tone(wall, 14), [9.4 * side, 0., 10.4, 1.], y + 2.8, y + 3.1);
        s.block(c, [3.3 * side, 0., 2.4, 1.7], y - 0.3, y + 5.);
        s.block(tone(c, 10), [3.3 * side, 0., 2.7, 2.], y - 0.3, y + 0.5);
        s.block(tone(c, 10), [3.3 * side, 0., 2.7, 2.], y + 2.9, y + 3.2);
    }
    // The arch, in slices, like toast.
    let n = s.steps(18, 12, 8);
    for i in 0..n {
        let w = 4.2 / n as f32;
        let x = -2.1 + w * (i as f32 + 0.5);
        let under = y + 2.9 + (2.1f32 * 2.1 - x * x).max(0.).sqrt() * 0.9;
        s.block(c, [x, 0., w + 0.02, 1.6], under, y + 5.);
    }
    s.block(tone(c, 10), [0., 0., 9.4, 2.1], y + 4.95, y + 5.35);
    s.block(c, [0., 0., 8.6, 1.5], y + 5.3, y + 6.9);
    s.block(tone(c, 10), [0., 0., 9.2, 1.9], y + 6.85, y + 7.2);
    s.taper(c, [0., 0., 8.8, 1.5], y + 7.15, y + 8.5, [0.6, 1.3]);
    // And that's the writing. It's too small for a fly to draw but it's there.
    s.block([226, 222, 212], [0., 0.8, 6., 0.14], y + 5.45, y + 6.75);
    for k in 0..s.steps(4, 4, 0) {
        let w = [5., 5.4, 4.6, 3.6][k];
        let lo = y + 6.42 - 0.29 * k as f32;
        s.block([92, 84, 78], [0., 0.89, w, 0.05], lo, lo + 0.11);
    }
    if now {
        for z in [0.9, 4.2] {
            s.block([112, 116, 120], [-5.9, z, 0.1, 0.1], y, y + 2.);
        }
        s.block([82, 116, 156], [6.6, 0.42, 1.4, 0.1], y + 1.5, y + 2.1);
        folk(
            s,
            &[(-1., 3.), (0.6, 4.), (6., 5.), (-7., 6.), (1., -5.)],
            y,
        );
    } else {
        for side in [-1., 1.] {
            s.placed(Vec2::new(1.95 * side, -1.), 1.3 * side, |s| {
                s.block([122, 92, 66], [0., 0., 1.9, 0.12], y + 0.1, y + 2.8);
            });
        }
        let all: Vec<_> = (0..12)
            .map(|i| (-5. + 0.9 * i as f32, 3.4 + 6. * odd(i)))
            .collect();
        folk(s, &all, y);
    }
    for x in [-12., 12.] {
        bush(s, Vec2::new(x, -8.), y, if now { 8.2 } else { 6. }, 3);
    }
}

/// Bunce Island. People were bought and sold here. It's all trees now, and nobody lives on it, and you're allowed to be
/// quiet.
pub(super) fn bunce(s: &mut Site) {
    let half = [300., 110.];
    let shore = |p: Vec2| {
        let q = p / Vec2::new(262., 62. + 0.05 * p.x);
        1. - q.length() + 0.05 * slow(p, 0.04)
    };
    let high = move |p: Vec2| LOW + 6.5 * ease(0., 0.34, shore(p)) + 0.2 * ease(0., 0.03, shore(p));
    ground(s, half, [140, 70], high, |p, _, _| {
        let d = shore(p);
        if d < 0. {
            return mix([126, 142, 122], [82, 112, 112], ease(0., -0.3, d));
        }
        if d < 0.1 {
            return [176, 146, 116];
        }
        mix([92, 126, 66], [122, 132, 76], 0.5 + 0.8 * slow(p, 0.05))
    });
    let at = Vec2::new(150., -4.);
    let y = high(at);
    let stone: Colour = [146, 126, 110];
    // The big house in the middle. You can see the sky through all its windows.
    for (z, tops) in [(-9f32, 7.4), (1., 6.2)] {
        for i in 0..8 {
            let x = at.x - 10.5 + 3. * i as f32;
            let top = y + tops - 2.6 * odd(i + z.abs() as usize);
            s.block(stone, [x, at.y + z, 1.6, 0.8], y - 0.6, top);
            s.block(
                tone(stone, -8),
                [x + 1.5, at.y + z, 1.5, 0.8],
                y - 0.6,
                y + 1.1,
            );
            s.block(
                tone(stone, -8),
                [x + 1.5, at.y + z, 1.5, 0.8],
                y + 2.9,
                y + 4.,
            );
        }
    }
    for x in [-11.3, 12.8] {
        s.broken(stone, [at.x + x, at.y - 4., 0.8, 10.], y - 0.6, 6.);
    }
    // The yards behind, and they're as big as they are.
    for (x, z, l, w, h) in [
        (0., 26., 64., 0.9, 3.2),
        (-32., 14., 0.9, 24., 2.8),
        (32., 14., 0.9, 24., 2.4),
        (10., 14., 0.8, 24., 2.2),
    ] {
        s.broken(
            tone(stone, -6),
            [at.x + x, at.y + z, l, w],
            y - 1.5,
            h + 0.9,
        );
    }
    // The front wall, with a round tower each end and eight gaps for eight guns.
    for i in 0..9 {
        let x = at.x - 32. + 8. * i as f32;
        s.block(stone, [x, at.y - 26., 5.6, 1.6], y - 4., y + 1.9);
        if i < 8 {
            s.block(stone, [x + 4., at.y - 26., 2.5, 1.6], y - 4., y + 0.5);
            s.beam(
                [66, 66, 68],
                Vec3::new(x + 4., y + 0.95, at.y - 23.6),
                Vec3::new(x + 4., y + 1.1, at.y - 26.6),
                0.42,
            );
        }
    }
    for x in [-38., 38.] {
        let p = at + Vec2::new(x, -24.);
        let n = s.steps(16, 12, 8);
        s.post(stone, p, &[(6., y - 5.), (5.4, y + 2.4)], n);
        s.post(tone(stone, -12), p, &[(4.4, y + 2.35), (4.4, y + 2.45)], n);
    }
    s.block(stone, [at.x + 22., at.y + 8., 6., 4.4], y - 0.5, y + 3.2);
    for i in 0..7 {
        let p = Vec2::new(-150. + 5. * i as f32, 4. + 6. * odd(i));
        let y = high(p);
        s.block([186, 180, 170], [p.x, p.y, 1.8, 0.9], y - 0.3, y + 0.6);
    }
    forest(s, [286., 84.], 130, high, |p| {
        shore(p) < 0.16
            || ((p.x - at.x).abs() < 50. && (p.y - at.y).abs() < 34.)
            || p.distance(Vec2::new(-135., 6.)) < 24.
    });
    let p = Vec2::new(60., 4.);
    bush(s, p, high(p), 30., 1);
    canoe(s, Vec2::new(150., -92.), 0.2, LOW);
    folk(
        s,
        &[(146., -40.), (147.5, -40.4), (143., -41.)],
        high(Vec2::new(146., -40.)),
    );
}

/// Thaba Bosiu. That means the mountain at night, because in the night it gets bigger. I measured it. It was the same, but
/// I did it in the day.
pub(super) fn thaba(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 260.];
    let rim = |p: Vec2| {
        let pass = 14. * ease(20., 3., (p.x - 62.).abs());
        let q = Vec2::new(p.x.abs() - 170., -210. - p.y);
        (p.y + 6. + 10. * slow(Vec2::new(p.x, 0.), 0.04) + pass)
            .max(q.x)
            .max(q.y)
    };
    let high = move |p: Vec2| {
        let side = ease(246., 214., p.x.abs()) * ease(256., 236., p.y.abs());
        let d = rim(p);
        let steep = 64. * ease(10., 0., d / 7.).powf(1.3) + 30. * ease(240., 20., d);
        let cliff = 12. * ease(4., -4., d);
        LOW + side * (steep + cliff + 0.8 * slow(p, 0.04)).max(0.)
    };
    ground(s, half, [124, 128], high, |p, _, steep| {
        let d = rim(p);
        if d.abs() < 9. && steep > 0.8 {
            return mix([216, 186, 142], [176, 142, 106], 0.5 + 0.9 * slow(p, 0.12));
        }
        mix([146, 146, 82], [172, 136, 92], 0.5 + 0.8 * slow(p, 0.035))
    });
    let y = high(Vec2::new(0., -80.));
    let wall: Colour = [166, 142, 116];
    // Moshoeshoe's stone house. Two rooms. A soldier who'd stopped being a soldier built it.
    let h = Vec2::new(-10., -70.);
    if now {
        for (x, z, l, w, t) in [
            (0., -2.3, 10., 0.5, 1.6),
            (0., 2.3, 10., 0.5, 1.1),
            (-4.8, 0., 0.5, 5., 1.8),
            (4.8, 0., 0.5, 5., 1.2),
            (0.6, 0., 0.5, 4.6, 0.9),
        ] {
            s.broken(wall, [h.x + x, h.y + z, l, w], y - 1., t + 1.);
        }
        for i in 0..9 {
            let p = Vec2::new(40. + 7. * (i % 3) as f32, -120. + 7. * (i / 3) as f32);
            let y = high(p);
            s.taper(
                [156, 142, 126],
                [p.x, p.y, 2.2, 1.2],
                y - 0.4,
                y + 0.8,
                [1.7, 0.7],
            );
        }
        let p = Vec2::new(47., -127.);
        let y = high(p);
        s.block([216, 212, 204], [p.x, p.y, 1.1, 0.3], y - 0.3, y + 2.);
        folk(
            s,
            &[(38., -106.), (40., -105.), (42., -105.6), (-4., -62.)],
            high(Vec2::new(40., -105.)),
        );
    } else {
        s.block(wall, [h.x, h.y, 10., 5.], y - 1., y + 2.6);
        s.ridged(THATCH, [h.x, h.y, 11., 6.2], y + 2.5, 2.4);
        s.block(DARK, [h.x - 2., h.y + 2.53, 1., 0.1], y, y + 2.);
        for i in 0..s.steps(44, 34, 18) {
            let a = Vec2::from_angle(2.4 * i as f32) * (18. + 9.5 * (i as f32).sqrt());
            let p = Vec2::new(-20., -90.) + a * Vec2::new(1.5, 1.);
            if rim(p) < -14. && p.distance(h) > 12. {
                hut(s, p, high(p), 2.4 + 0.5 * odd(i));
            }
        }
        for (x, z) in [(70., -60.), (-120., -70.)] {
            let p = Vec2::new(x, z);
            s.ring(wall, p, [9., 9.7], high(p) - 0.6, high(p) + 1.3);
            for i in 0..8 {
                let q = p + Vec2::from_angle(2.4 * i as f32) * 6. * odd(i + 1);
                cow(s, q, 6. * odd(i), high(q), i);
            }
        }
        let all: Vec<_> = (0..14)
            .map(|i| (-30. + 4. * i as f32, -44. + 9. * odd(i)))
            .collect();
        folk(s, &all, high(Vec2::new(0., -40.)));
    }
    // A wall across the top of the way up, for rolling stones off.
    for x in [50., 74.] {
        let p = Vec2::new(x, -28.);
        s.broken(wall, [p.x, p.y, 12., 1.], high(p) - 1., 2.6);
    }
    let p = Vec2::new(-70., -130.);
    bush(s, p, high(p), 8., 1);
    for i in 0..s.steps(70, 46, 18) {
        let p = Vec2::new(-180. + 360. * odd(i), 16. + 120. * odd(i + 70));
        let c = tone([196, 166, 128], (i % 4) as i32 * 8 - 12);
        s.boulder(c, p, high(p) - 0.8, 1.2 + 2. * odd(i + 3));
    }
}
