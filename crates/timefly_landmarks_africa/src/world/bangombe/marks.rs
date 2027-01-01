//! Marks. Some were made by somebody with a stone, and some by nearly the first things that were ever alive.
use super::*;

/// Tchitundu-Hulu. Somebody sat on a big hot rock and did circles in it, and then did some more. `+z` is the side you come up.
pub(super) fn tchitundu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [176., 158.];
    let rock = |p: Vec2| (p / Vec2::new(112., 92.)).length();
    let dome = |p: Vec2| {
        let d = rock(p + 4. * Vec2::new((0.04 * p.y).sin(), (0.05 * p.x).sin()));
        42. * (1. - d * d).max(0.).powf(0.78)
    };
    let high = |p: Vec2| LOW + 1. + 0.5 * slow(p, 0.04) + dome(p);
    ground(s, half, [122, 110], high, |p, _, _| {
        let sandy = mix([202, 138, 96], [186, 156, 104], 0.5 + 0.8 * slow(p, 0.04));
        // The dark stripes are where the rain comes down, on the days there's rain.
        let streak = ease(0.3, 1., (0.16 * p.x + 1.2 * (0.03 * p.y).sin()).sin());
        let stone = mix([190, 140, 116], [136, 106, 98], 0.7 * streak);
        mix(sandy, stone, ease(0.4, 3., dome(p)))
    });
    let c: Colour = [196, 150, 126];
    for i in 0..10 {
        let p = Vec2::new(-60. + 30. * (i % 5) as f32, 99. + 15. * (i / 5) as f32)
            + 6. * Vec2::new(odd(i) - 0.5, odd(i + 9) - 0.5);
        let y = high(p) + 0.62;
        let r = 4. + 1.6 * odd(i + 3);
        s.post(tone(c, -8), p, &[(r + 0.8, y - 1.6), (r, y)], 10);
        circles(s, p, y, 0.8 * r, i);
    }
    // There's a hollow nearly at the top, and somebody's painted the ceiling. They'd have had to lie down.
    let p = Vec2::new(6., 44.);
    let y = high(p);
    s.block([62, 48, 46], [p.x, p.y - 2.4, 15., 1.], y - 1., y + 4.4);
    s.taper(
        tone(c, -14),
        [p.x, p.y - 0.4, 20., 8.],
        y + 3.8,
        y + 7.4,
        [15., 4.],
    );
    for side in [-1., 1.] {
        s.boulder(tone(c, -6), p + Vec2::new(9. * side, 0.), y - 1.4, 3.4);
    }
    for i in 0..9 {
        let q = [p.x - 5.6 + 1.4 * i as f32, p.y - 1.86, 0.6, 0.08];
        let v = y + 1.6 + 1.5 * odd(i);
        s.block([WHITE, [176, 58, 44], [214, 156, 74]][i % 3], q, v, v + 0.7);
    }
    for i in 0..7 {
        let p = Vec2::from_angle(0.9 * i as f32 + 0.4) * Vec2::new(122., 104.);
        if p.y < 70. {
            s.boulder(tone(c, -10), p, high(p) - 0.6, 2. + 2.6 * odd(i));
        }
    }
    for i in 0..s.steps(26, 26, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(150., 134.) * (0.86 + 0.14 * odd(i));
        if p.y < 84. {
            thorn(s, p, high(p), 4. + 2. * odd(i + 3));
        }
    }
    let at = Vec2::new(0., 92.);
    if now {
        folk(s, &[(-2., 91.), (0., 92.), (22., 112.)], high(at));
        for i in 0..8 {
            let p = Vec2::new(-70. + 60. * odd(i), 124. + 9. * odd(i + 9));
            cow(s, p, TAU * odd(i), high(p), i);
        }
    } else {
        fire(s, Vec2::new(-14., 90.), high(Vec2::new(-14., 90.)));
        folk(
            s,
            &[(-17., 91.), (-12., 92.), (-16., 88.), (2., 93.), (31., 93.)],
            high(at),
        );
        folk(s, &[(4., 46.)], y);
    }
}

/// Round and round and round, and then some with lines sticking out, like a sun.
fn circles(s: &mut Site, p: Vec2, y: f32, r: f32, seed: usize) {
    let c: Colour = [236, 212, 186];
    let n = if s.full() { 2 + seed % 2 } else { 1 };
    for k in 0..n {
        let out = r * (1. - 0.34 * k as f32) * 0.74;
        s.ring(c, p, [out - 0.26, out], y - 0.1, y + 0.05);
    }
    if seed.is_multiple_of(2) {
        for k in 0..12 {
            let v = Vec2::from_angle(TAU * k as f32 / 12.);
            let (a, b) = (p + 0.76 * r * v, p + r * v);
            s.rod(c, Vec3::new(a.x, y, a.y), Vec3::new(b.x, y, b.y), 0.09);
        }
    }
}

/// The memorial at Cuito Cuanavale. There was a very big battle here. It's for the people who didn't go home. `-z` is north.
pub(super) fn cuito(s: &mut Site) {
    let half = [150., 134.];
    let high = |_: Vec2| LOW + 0.9;
    ground(s, half, [60, 54], high, |p, _, _| {
        mix([176, 146, 104], [138, 146, 88], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 1.6;
    let pale: Colour = [214, 206, 190];
    let at = Vec2::new(-34., -12.);
    s.post(pale, at, &[(56., y - 1.2), (56., y)], 40);
    for (r, c) in [(42., [186, 172, 150]), (28., pale), (14., [186, 172, 150])] {
        s.post(
            c,
            at,
            &[(r, y - 0.4), (r, y + 0.05 + 0.05 * (42. - r) / 14.)],
            32,
        );
    }
    s.block(tone(pale, -8), [62., 6., 70., 84.], y - 1.2, y - 0.04);
    // The long round houses. One's the museum.
    for k in 0..13 {
        let a = -2.95 + 0.17 * k as f32 + if k > 6 { 0.3 } else { 0. };
        let p = at + Vec2::from_angle(a) * 66.;
        s.placed(p, -a, |s| {
            s.block(WHITE, [0., 0., 12., 13.], y - 1.2, y + 6.);
            s.block([92, 112, 126], [-5.9, 0., 0.5, 11.], y + 0.9, y + 4.4);
            s.block([146, 62, 54], [0., 0., 13.4, 13.6], y + 5.9, y + 6.8);
        });
    }
    // The tall one. You have to look up at it, and while you're looking up you go a bit quiet.
    let tall = Vec2::new(-16., 64.);
    s.block(tone(pale, -14), [tall.x, tall.y, 30., 22.], y - 1.2, y + 1.);
    for side in [-1., 1.] {
        s.taper(
            pale,
            [tall.x + 5. * side, tall.y, 8., 7.],
            y + 0.9,
            y + 27. + 2. * side,
            [3., 3.],
        );
    }
    // That's a fire that's always on.
    s.post(
        [122, 112, 104],
        at,
        &[(2.6, y), (1.2, y + 1.), (2.2, y + 1.8)],
        12,
    );
    s.post([236, 152, 56], at, &[(1.2, y + 1.7), (0., y + 3.9)], 7);
    // The wall with their names on. I didn't know any of them. I read it anyway.
    s.block([132, 122, 116], [62., -32., 52., 1.4], y - 0.5, y + 3.8);
    for i in 0..14 {
        let x = 38.5 + 3.6 * i as f32;
        s.block([222, 214, 196], [x, -31.2, 2.4, 0.16], y + 0.8, y + 3.2);
    }
    for i in 0..3 {
        plane(s, Vec2::new(40. + 21. * i as f32, 20.), y, i);
    }
    for i in 0..18 {
        let p = Vec2::new(40. + 42. * odd(i), -27. + 20. * odd(i + 20));
        folk(s, &[(p.x, p.y)], y);
    }
    folk(s, &[(-38., -4.), (-34., -3.), (-30., -4.4)], y + 0.15);
    for i in 0..s.steps(24, 24, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(126., 112.) * (0.94 + 0.06 * odd(i));
        bush(s, p, high(p), 5. + 3. * odd(i + 3), i);
    }
}

/// An old fighter plane that's stopped. It's having its holiday now.
fn plane(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let c: Colour = [[132, 142, 122], [152, 158, 162], [142, 132, 108]][i % 3];
    s.placed(p, FRAC_PI_2, |s| {
        s.beam(
            c,
            Vec3::new(-6.5, y + 2.1, 0.),
            Vec3::new(5., y + 2.1, 0.),
            1.3,
        );
        s.beam(
            tone(c, -30),
            Vec3::new(5., y + 2.1, 0.),
            Vec3::new(7.4, y + 2., 0.),
            0.5,
        );
        s.block(c, [-1.6, 0., 3.4, 8.2], y + 2., y + 2.2);
        s.block(c, [-5.8, 0., 1.6, 4.4], y + 2.1, y + 2.25);
        s.taper(c, [-5.6, 0., 2.2, 0.24], y + 2.6, y + 4.8, [1., 0.2]);
        s.block([72, 92, 106], [2.2, 0., 1.8, 0.8], y + 2.6, y + 3.1);
        for (x, z) in [(3.4, 0.), (-2., 1.4), (-2., -1.4)] {
            s.block([62, 60, 60], [x, z, 0.5, 0.3], y - 0.1, y + 2.1);
        }
    });
}

/// Moulende. Everybody thought nobody was alive yet that was bigger than a dot. And then somebody split a stone, and there was somebody.
pub(super) fn moulende(s: &mut Site) {
    let found = s.phase == Some("found");
    let half = [112., 100.];
    let dug = |p: Vec2| ((p - Vec2::new(0., 4.)) / Vec2::new(52., 36.)).length();
    let high = |p: Vec2| {
        let hill = 13. * ease(26., -58., p.y) + 0.6 * slow(p, 0.05);
        let bench = 3. * ((hill / 3.).floor() + ease(0.55, 1., (hill / 3.).fract()));
        LOW + 1.2 + hill + (bench - hill - 1.) * ease(1.06, 0.9, dug(p))
    };
    ground(s, half, [110, 98], high, |p, _, steep| {
        let shale = if steep > 0.5 {
            [72, 70, 76]
        } else {
            mix([126, 118, 112], [104, 98, 98], 0.5 + 0.8 * slow(p, 0.07))
        };
        mix(shale, lush(p), ease(0.92, 1.04, dug(p)))
    });
    for i in 0..s.steps(64, 40, 16) {
        let p = Vec2::new(-42. + 84. * odd(i), -18. + 42. * odd(i + 80));
        if dug(p) < 0.82 {
            let y = high(p);
            let c = tone([86, 84, 90], (i % 4) as i32 * 7);
            s.placed(p, TAU * odd(i + 7), |s| {
                s.block(c, [0., 0., 2.4 + odd(i), 1.6], y - 0.6, y + 0.6);
                if i.is_multiple_of(2) {
                    // That's him. He's flat now, and gold, and he looks like a biscuit that somebody trod on.
                    for k in 0..2 {
                        let q = Vec2::new(1.1 * k as f32 - 0.5, 0.2 * k as f32);
                        s.post(
                            [212, 168, 84],
                            q,
                            &[(0.4, y + 0.5), (0.36, y + 0.66), (0.14, y + 0.72)],
                            7,
                        );
                    }
                }
            });
        }
    }
    if found {
        for i in 0..9 {
            let p = Vec2::new(-24. + 46. * odd(i), 2. + 20. * odd(i + 30));
            folk(s, &[(p.x, p.y)], high(p));
        }
        for i in 0..4 {
            let p = Vec2::new(-16. + 9. * i as f32, 34.);
            s.block(
                [152, 118, 76],
                [p.x, p.y, 2.2, 1.4],
                high(p) - 0.2,
                high(p) + 1.,
            );
        }
    } else {
        let p = Vec2::new(-30., 44.);
        let y = high(p);
        s.block([222, 212, 192], [p.x, p.y, 5., 0.3], y + 1., y + 3.2);
        for x in [-2., 2.] {
            s.block(OAK, [p.x + x, p.y, 0.3, 0.4], y - 0.3, y + 3.1);
        }
        folk(s, &[(-31., 47.), (-29., 47.6), (-27.6, 47.)], y);
    }
    wood(s, half, 70, 12., high, |p| {
        dug(p) < 1.15 || p.y > 20. && p.x.abs() < 60.
    });
}
