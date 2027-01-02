//! The ones where somebody did something, and it's still a bit there.
use super::*;

/// By the river at Kalambo, before it goes off the edge. People have been stopping here for so long that it's the oldest stopping anybody's found.
pub(super) fn kalambo(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [110., 98.];
    let river = |p: Vec2| (p.y + 22. + 11. * (0.045 * p.x).sin()).abs();
    let high = |p: Vec2| {
        LOW + 3.4 * ease(6., 15., river(p))
            + 0.4 * slow(p, 0.06) * ease(15., 24., river(p))
            + 7. * ease(30., 72., p.y.abs())
    };
    ground(s, half, [122, 108], high, |p, y, _| {
        if y < LOW + 0.1 {
            return [96, 132, 126];
        }
        mix(
            [196, 166, 122],
            mix([142, 156, 80], [172, 162, 96], 0.5 + 0.8 * slow(p, 0.05)),
            ease(1.4, 3.4, y - LOW),
        )
    });
    let at = Vec2::new(4., 14.);
    let y = LOW + 3.4;
    match phase {
        "camp" => {
            fire(s, at, y);
            for (x, z) in [(-8., 17.), (15., 19.), (4., 26.)] {
                let p = Vec2::new(x, z);
                s.post(
                    [142, 132, 76],
                    p,
                    &[(2.2, y - 0.3), (1.7, y + 1.2), (0., y + 2.2)],
                    8,
                );
                s.block([72, 58, 46], [x, z - 1.9, 1., 0.5], y - 0.1, y + 1.);
            }
            folk(
                s,
                &[
                    (1., 13.),
                    (7., 13.4),
                    (5.6, 16.6),
                    (2., 17.),
                    (-6., 6.),
                    (-4., 5.),
                ],
                y,
            );
        }
        "dig" => {
            // He's found two logs that fit together. Somebody cut a notch. It was so long ago that they weren't even us.
            s.block([122, 92, 70], [at.x, at.y, 15., 10.], y - 0.5, y + 0.1);
            for (x, z, l, w) in [
                (4., 8.6, 17., 1.2),
                (4., 19.4, 17., 1.2),
                (-4.1, 14., 1.2, 12.),
                (12.1, 14., 1.2, 12.),
            ] {
                s.taper(
                    [176, 142, 102],
                    [x, z, l, w],
                    y - 0.4,
                    y + 1.,
                    [l - 0.5, 0.5 * w],
                );
            }
            let log: Colour = [86, 66, 52];
            s.rod(
                log,
                Vec3::new(-1., y + 0.34, 15.),
                Vec3::new(8.6, y + 0.34, 12.6),
                0.3,
            );
            s.rod(
                log,
                Vec3::new(3., y + 0.8, 10.4),
                Vec3::new(4.6, y + 0.8, 17.4),
                0.34,
            );
            for i in 0..5 {
                let (x, z) = (-1.6 + 2.6 * i as f32, 16.6 + 0.9 * odd(i));
                s.rod(
                    log,
                    Vec3::new(x, y + 0.16, z),
                    Vec3::new(x + 1.4, y + 0.16, z + 0.3),
                    0.1,
                );
            }
            folk(s, &[(0., 12.), (7., 16.), (10., 11.)], y + 0.1);
            folk(s, &[(-7., 12.), (15., 15.), (3., 22.)], y);
            for i in 0..4 {
                let p = Vec2::new(-22. + 6. * i as f32, 30.);
                tent(s, [216, 206, 176], p, high(p));
            }
        }
        _ => {
            s.block([226, 216, 196], [at.x, at.y, 2.6, 0.16], y + 0.9, y + 2.1);
            s.block(OAK, [at.x, at.y - 0.1, 0.24, 0.16], y - 0.3, y + 2.);
            folk(s, &[(2., 18.), (3.4, 18.4), (9., 17.)], y);
            for i in 0..5 {
                let p = Vec2::new(24. + 6. * i as f32, 20. + 5. * odd(i));
                cow(s, p, TAU * odd(i), high(p), i);
            }
        }
    }
    for i in 0..3 {
        let p = Vec2::new(-34. + 9. * i as f32, 4.);
        bird(s, DARK, p, 1.4 * i as f32, high(p), 1.);
    }
    forest(s, half, 110, high, |p| {
        river(p) < 13. || p.distance(at) < 34. || p.y > 20. && p.x.abs() < 14.
    });
}

/// Ing'ombe Ilede. It means the cow's having a lie down. It isn't a cow. It's a tree having a lie down.
pub(super) fn sleeping_cow(s: &mut Site) {
    let busy = s.phase == Some("market");
    let half = [130., 116.];
    let high = |p: Vec2| {
        LOW + 1. + 8. * ease(1., 0.36, (p / Vec2::new(86., 64.)).length()) + 0.5 * slow(p, 0.05)
    };
    ground(s, half, [100, 90], high, |p, _, _| {
        let c = mix([186, 132, 92], [202, 166, 116], 0.5 + 0.8 * slow(p, 0.05));
        mix(
            c,
            [172, 158, 96],
            ease(0.7, 1.1, (p / Vec2::new(86., 64.)).length()),
        )
    });
    // The tree. Her head's that end.
    let bark: Colour = [176, 156, 146];
    let at = Vec2::new(-10., -14.);
    let y = high(at) - 0.3;
    let p3 = |x: f32, h: f32, z: f32| Vec3::new(at.x + x, y + h, at.y + z);
    s.boulder(bark, at + Vec2::new(-7., 0.), y - 0.4, 3.4);
    s.rod(bark, p3(-8., 1.5, 0.), p3(0., 1.6, 0.4), 2.1);
    s.rod(bark, p3(-0.4, 1.6, 0.4), p3(7.4, 1.9, 0.), 1.7);
    let tip = [
        (12., 7.4, -3.4),
        (12.6, 8.4, 2.2),
        (9., 7.8, 4.8),
        (4., 7.2, -3.8),
        (15., 4.4, 0.2),
    ];
    for (i, (x, h, z)) in tip.into_iter().enumerate() {
        s.rod(
            bark,
            p3(if i == 3 { 1. } else { 7. }, 1.9, 0.),
            p3(x, h, z),
            0.56,
        );
        s.boulder([112, 138, 72], at + Vec2::new(x, z), y + h - 0.6, 2.2);
    }
    if busy {
        for i in 0..19 {
            let a = 0.34 * i as f32;
            let p = Vec2::from_angle(a) * Vec2::new(46., 36.) * (0.9 + 0.3 * odd(i));
            if p.distance(at) > 19. && !(p.y > 10. && p.x.abs() < 12.) {
                hut(s, p, high(p) - 0.1, 2.5);
            }
        }
        // That's copper, and that's beads from over the sea, and that's gold. And that's somebody's cloth, they're folding it.
        for (i, c) in [
            [196, 112, 66],
            [66, 112, 176],
            [232, 190, 72],
            [236, 230, 216],
            [176, 62, 56],
            [72, 62, 58],
        ]
        .into_iter()
        .enumerate()
        {
            let p = Vec2::new(-12. + 5. * i as f32, 10. + 1.4 * (i % 2) as f32);
            let y = high(p);
            s.block([186, 156, 106], [p.x, p.y, 3., 2.2], y - 0.2, y + 0.16);
            for j in 0..6 {
                let (x, z) = (p.x - 0.9 + 0.9 * (j % 3) as f32, p.y - 0.5 + (j / 3) as f32);
                s.block(c, [x, z, 0.56, 0.5], y + 0.1, y + 0.4 + 0.2 * odd(i + j));
            }
            folk(s, &[(p.x - 0.6, p.y - 2.), (p.x + 0.8, p.y + 2.4)], y);
        }
        for i in 0..7 {
            let p = Vec2::new(-38. + 6. * odd(i), 34. + 3. * i as f32);
            cow(s, p, TAU * odd(i), high(p), i);
        }
    } else {
        s.block(
            [226, 216, 196],
            [8., 4., 2.4, 0.16],
            high(Vec2::new(8., 4.)) + 0.9,
            high(Vec2::new(8., 4.)) + 2.,
        );
        s.block(
            OAK,
            [8., 3.9, 0.24, 0.16],
            high(Vec2::new(8., 4.)) - 0.3,
            high(Vec2::new(8., 4.)) + 1.9,
        );
        folk(
            s,
            &[(2., 2.), (3.4, 2.6), (-4., -6.)],
            high(Vec2::new(1., 0.)),
        );
        for i in 0..8 {
            let p = Vec2::from_angle(0.5 + 0.7 * i as f32) * Vec2::new(70., 62.);
            hut(s, p, high(p) - 0.1, 2.4);
        }
    }
    for i in 0..s.steps(60, 56, 22) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(106., 94.) * (0.66 + 0.34 * odd(i));
        let clear = (0..8)
            .all(|k| p.distance(Vec2::from_angle(0.5 + 0.7 * k as f32) * Vec2::new(70., 62.)) > 9.);
        if clear {
            bush(s, p, high(p), 4. + 2.6 * odd(i + 2), i);
        }
    }
}

/// Kasanka. It's ten million bats and they've all come for the fruit. At six o'clock somebody says go. It's like when you lift up the cushion.
pub(super) fn kasanka(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let wood_at =
        |p: Vec2| (p - Vec2::new(-24., -30.)).length() / (62. + 7. * (3. * p.to_angle()).sin());
    let high = |p: Vec2| LOW + 1.4 + 0.5 * slow(p, 0.05) - 0.7 * ease(1.2, 0.8, wood_at(p));
    ground(s, half, [100, 90], high, |p, _, _| {
        mix([66, 82, 46], straw(p), ease(0.9, 1.15, wood_at(p)))
    });
    let trunk: Colour = [112, 92, 76];
    for i in 0..s.steps(66, 52, 24) {
        let p = Vec2::new(-24., -30.)
            + Vec2::from_angle(2.4 * i as f32)
                * 54.
                * ((i as f32 + 0.4) / 66.).sqrt()
                * (66. / s.steps(66, 52, 24) as f32).sqrt();
        let (y, h) = (high(p), if i == 0 { 24. } else { 15. + 7. * odd(i + 3) });
        s.post(trunk, p, &[(0.7, y - 0.5), (0.4, y + 0.8 * h)], 5);
        let c = tone([66, 102, 52], (i % 4) as i32 * 7 - 9);
        s.post(
            c,
            p,
            &[
                (1.4, y + 0.5 * h),
                (5.2, y + 0.68 * h),
                (4., y + 0.9 * h),
                (0., y + h),
            ],
            7,
        );
        if s.near() {
            // Bats, hung up. They look like somebody's left the washing out.
            for j in 0..7 {
                let q = p + Vec2::from_angle(0.9 * j as f32 + i as f32) * (2. + 2.6 * odd(i + j));
                let v = y + (0.5 + 0.1 * odd(j + i)) * h;
                s.block([136, 96, 56], [q.x, q.y, 0.34, 0.3], v - 0.7, v);
            }
        }
    }
    let n = s.steps(900, 420, 120);
    for i in 0..n {
        // They come out in a great big ribbon.
        let t = odd(i + 11);
        let a = 2.2 + 3.4 * t;
        let mid = Vec2::new(-24., -30.) + Vec2::from_angle(a) * (30. + 74. * t);
        let p = mid + Vec2::from_angle(TAU * odd(i + 4000)) * (3. + 15. * odd(i + 2000));
        let y = LOW + 26. + 24. * t + 9. * (odd(i + 6000) - 0.5);
        let y = if i == 0 { LOW + 56. } else { y };
        let w = if s.near() { 0.9 } else { 1.5 };
        s.placed(p, TAU * odd(i + 1000), |s| {
            s.block([56, 46, 42], [0., 0., 0.4 * w, 1.7 * w], y, y + 0.2);
        });
    }
    for i in 0..16 {
        let p = Vec2::new(46. + 50. * odd(i), 6. + 54. * odd(i + 20));
        beast(s, lechwe([206, 146, 82]), p, TAU * odd(i), high(p));
    }
    if now {
        // A ladder up a tree, for having a look. I don't need one. I had a go anyway.
        let p = Vec2::new(34., 24.);
        let y = high(p);
        for (x, z) in [(-1.4, -1.4), (1.4, -1.4), (-1.4, 1.4), (1.4, 1.4)] {
            s.block(OAK, [p.x + x, p.y + z, 0.3, 0.3], y - 0.5, y + 11.);
        }
        s.block([166, 132, 92], [p.x, p.y, 4., 4.], y + 9., y + 9.3);
        s.ridged(THATCH, [p.x, p.y, 4.8, 4.8], y + 11., 1.8);
        s.beam(
            OAK,
            Vec3::new(p.x + 5.4, y, p.y),
            Vec3::new(p.x + 1.9, y + 9.2, p.y),
            0.3,
        );
        folk(s, &[(p.x - 0.7, p.y), (p.x + 0.7, p.y - 0.4)], y + 9.3);
    }
    for i in 0..s.steps(40, 36, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(118., 106.) * (0.72 + 0.28 * odd(i));
        if wood_at(p) > 1.3 {
            bush(s, p, high(p), 6. + 4. * odd(i + 2), i);
        }
    }
}

/// Where Mr Hammarskjöld's aeroplane came down. He was on his way to ask some people to stop fighting. So it's trees and it's quiet.
pub(super) fn hammarskjold(s: &mut Site) {
    let half = [120., 106.];
    let high = |_: Vec2| LOW + 0.9;
    ground(s, half, [84, 76], high, |p, _, _| {
        let lawn = mix([122, 148, 76], [142, 156, 88], 0.5 + 0.8 * slow(p, 0.05));
        mix(
            lawn,
            [186, 142, 106],
            ease(3.4, 2.2, p.x.abs()) * ease(14., 16., p.y),
        )
    });
    let y = LOW + 0.9;
    // Stones in a heap. You put one on, and then you've said it.
    s.post(
        [152, 142, 132],
        Vec2::ZERO,
        &[(4.2, y - 0.3), (3., y + 1.2), (1.5, y + 2.6), (0., y + 3.4)],
        10,
    );
    for i in 0..s.steps(30, 20, 0) {
        let p = Vec2::from_angle(2.4 * i as f32) * (2.2 + 2. * odd(i));
        let k = 1. - p.length() / 5.;
        s.boulder(
            tone([156, 146, 136], (i % 4) as i32 * 9 - 14),
            p,
            y + 3.2 * k - 0.1,
            0.5,
        );
    }
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        if (a - 1.57).abs() > 0.2 {
            let p = Vec2::from_angle(a) * 14.;
            s.post(
                [72, 112, 62],
                p,
                &[(1., y - 0.2), (1.2, y + 0.7), (0.7, y + 1.2)],
                7,
            );
        }
    }
    let wall: Colour = [232, 224, 208];
    s.block(wall, [30., 34., 20., 11.], y - 0.4, y + 3.8);
    s.taper(
        [142, 72, 56],
        [30., 34., 23., 14.],
        y + 3.7,
        y + 6.2,
        [16., 2.],
    );
    s.block([82, 62, 50], [19.9, 34., 0.3, 2.4], y, y + 2.6);
    for x in [23., 27., 33., 37.] {
        s.block([96, 122, 136], [x, 28.4, 2., 0.3], y + 1.2, y + 2.9);
    }
    for (i, c) in [[72, 132, 196], [62, 132, 76], [236, 206, 72]]
        .into_iter()
        .enumerate()
    {
        let x = 8. + 4. * i as f32;
        s.block([206, 206, 200], [x, 26., 0.16, 0.16], y - 0.3, y + 9.);
        s.block(c, [x + 1.2, 26., 2.2, 0.12], y + 7.5, y + 8.9);
    }
    folk(
        s,
        &[(1., 7.), (2.2, 7.4), (-4., 8.), (16., 33.), (0., 40.)],
        y,
    );
    for i in 0..s.steps(110, 90, 30) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::new(98., 86.)
            * (0.22 + 0.78 * (i as f32 / s.steps(110, 90, 30) as f32).sqrt());
        if p.length() > 27. && (p - Vec2::new(28., 34.)).length() > 20. && p.x.abs() > 6. {
            let h = if i % 9 == 2 { 17. } else { 10. + 6. * odd(i) };
            s.post([126, 92, 70], p, &[(0.4, y - 0.4), (0.24, y + 0.7 * h)], 5);
            s.post(
                [62, 96, 58],
                p,
                &[(2.6, y + 0.3 * h), (1.8, y + 0.62 * h), (0., y + h)],
                7,
            );
        }
    }
}
