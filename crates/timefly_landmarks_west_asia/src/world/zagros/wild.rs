//! Two mountains, some mud that thinks it's a castle, and a hill of salt. Bring an egg.
use super::*;

/// Khabr. It's hot all round the bottom and there's snow on the top, so the goats go up in summer and down in winter, and the leopard
/// just follows the goats.
pub(super) fn khabr(s: &mut Site) {
    let half = [240., 220.];
    let edge = |x: f32| {
        -30. + 14. * (0.017 * x + 0.7).sin()
            + 8. * (0.041 * x).sin()
            + 4. * (0.09 * x + 2.).sin()
            + 2. * (0.19 * x).sin()
    };
    let high = |p: Vec2| {
        let d = edge(p.x) - p.y;
        let steps = 30. * ease(-8., 6., d)
            + 34. * ease(26., 40., d + 6. * slow(p, 0.03))
            + 26. * ease(64., 76., d + 8. * slow(p, 0.024));
        let peak = 1. - 0.5 * ease(40., 190., (p.x + 20.).abs());
        LOW + 4. + 26. * ease(150., 0., -d) + steps * peak + 3. * slow(p, 0.05)
    };
    ground(s, half, [156, 142], high, |p, y, steep| {
        let scrub = mix([176, 156, 112], [146, 142, 92], 0.5 + 0.9 * slow(p, 0.045));
        let rock = mix(
            [206, 192, 172],
            [158, 140, 122],
            0.5 + 0.4 * (0.45 * y + 2. * (0.03 * p.x).sin()).sin(),
        );
        let c = mix(scrub, rock, ease(0.5, 1.2, steep));
        mix(
            c,
            [242, 244, 248],
            ease(LOW + 82., LOW + 96., y + 10. * slow(p, 0.06)) * ease(1.3, 0.7, steep),
        )
    });
    for i in 0..s.steps(150, 90, 22) {
        let p = Vec2::new(
            -200. + 400. * (0.618 * i as f32).fract(),
            -70. + 230. * (i as f32 + 0.5) / s.steps(150, 90, 22) as f32,
        );
        let d = edge(p.x) - p.y;
        if !on(1.06 * p, half) || d > -14. && d < 44. {
            continue;
        }
        // Junipers. They're hundreds of years old, and they look it, and they don't care.
        let (y, h) = (high(p), 3. + 3.5 * odd(i));
        let c = tone([86, 112, 76], (22. * odd(i + 5)) as i32 - 11);
        s.post([112, 92, 76], p, &[(0.5, y - 1.), (0.35, y + 0.3 * h)], 5);
        s.post(
            c,
            p,
            &[
                (0.3 * h, y + 0.2 * h),
                (0.38 * h, y + 0.45 * h),
                (0.2 * h, y + 0.8 * h),
                (0., y + h),
            ],
            6,
        );
    }
    for i in 0..18 {
        let x = -70. + 8.5 * i as f32;
        let p = Vec2::new(x, edge(x) - 15. - 7. * odd(i));
        beast(
            s,
            Beast {
                coat: [[186, 156, 118], [156, 126, 92]][i % 2],
                size: [1.1, 0.85, 0.4],
                horns: 0.95,
            },
            p,
            6. * odd(i),
            high(p),
        );
    }
    for i in 0..12 {
        let p = Vec2::new(30. + 60. * odd(i), 60. + 50. * odd(i + 12));
        beast(
            s,
            Beast {
                coat: [206, 176, 132],
                size: [0.9, 0.7, 0.3],
                horns: 0.3,
            },
            p,
            6. * odd(i),
            high(p),
        );
    }
    let x = -84.;
    let p = Vec2::new(x, edge(x) - 20.);
    beast(
        s,
        Beast {
            coat: [222, 186, 126],
            size: [1.2, 0.6, 0.34],
            horns: 0.,
        },
        p,
        0.1,
        high(p),
    );
    for i in 0..30 {
        let x = -180. + 360. * (0.618 * i as f32).fract();
        let p = Vec2::new(x, edge(x) + 10. + 20. * odd(i));
        s.boulder(
            [[196, 182, 162], [166, 148, 130]][i % 2],
            p,
            high(p) - 1.,
            1.5 + 2.5 * odd(i + 3),
        );
    }
}

/// The Valley of Stars, on Qeshm. They say a star fell down and the ground jumped up to look, and then it stayed like that. I've done
/// that. You get a sore neck.
pub(super) fn stars(s: &mut Site) {
    let half = [180., 165.];
    let walk = |p: Vec2| {
        (p.x - 18. * (0.03 * p.y).sin() - 7. * (0.07 * p.y + 1.).sin()).abs()
            - 10.
            - 4. * (0.045 * p.y).sin()
    };
    let side = |p: Vec2| {
        let a = (p.y + 30. - 16. * (0.035 * p.x).sin()).abs() - 5. + 50. * ease(6., -20., p.x);
        let b = (p.y - 44. - 14. * (0.04 * p.x + 1.).sin()).abs() - 5. + 50. * ease(-6., 20., p.x);
        a.min(b)
    };
    let high = |p: Vec2| {
        let w = walk(p).min(side(p));
        let ribs = 1.8 * (0.33 * p.y + 1.5 * (0.05 * p.x).sin()).sin();
        let out = ease(0.98, 0.8, (p / Vec2::from(half)).length());
        LOW + 2.
            + out
                * (7. * ease(0., 3., w + ribs)
                    + 9. * ease(5., 9., w + 1.4 * ribs)
                    + 1.2 * ease(12., 30., w))
    };
    ground(s, half, [176, 162], high, |p, y, steep| {
        let layer = (0.9 * y + 0.8 * (0.04 * p.x).sin()).sin();
        let mud = mix([226, 202, 160], [196, 164, 122], 0.5 + 0.45 * layer);
        let c = mix(
            mix([222, 202, 166], [204, 180, 142], 0.5 + slow(p, 0.06)),
            mud,
            ease(0.3, 1., steep),
        );
        mix(c, [206, 186, 150], ease(LOW + 17., LOW + 19., y))
    });
    // The bits that stayed up when everything else went to the beach.
    for i in 0..s.steps(64, 48, 20) {
        let z = -120. + 240. * (i as f32 + 0.5) / s.steps(64, 48, 20) as f32;
        let k = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(
            18. * (0.03 * z).sin() + 7. * (0.07 * z + 1.).sin() + k * (13. + 9. * odd(i)),
            z,
        );
        let (y, h) = (high(p), 5. + 8. * odd(i + 7));
        let top = (y + h).min(LOW + 21.);
        if top < y + 2. {
            continue;
        }
        let r = 1.3 + 1.3 * odd(i + 2);
        let c = tone([216, 188, 144], (20. * odd(i + 4)) as i32 - 10);
        let u = top - y;
        s.post(
            c,
            p,
            &[
                (1.5 * r, y - 1.5),
                (1.1 * r, y + 0.3 * u),
                (0.65 * r, y + 0.55 * u),
                (0.9 * r, y + 0.72 * u),
                (0.6 * r, y + 0.86 * u),
                (1.25 * r, y + 0.9 * u),
                (1.1 * r, top),
            ],
            s.steps(9, 7, 5),
        );
    }
    let p = Vec2::new(40., -2.);
    let y = high(p);
    s.post(
        [222, 196, 152],
        p,
        &[
            (5., y - 2.),
            (3., LOW + 20.),
            (2.2, LOW + 23.),
            (3.4, LOW + 24.),
            (3.2, LOW + 26.),
        ],
        9,
    );
    for i in 0..9 {
        let z = -96. + 24. * i as f32;
        let p = Vec2::new(
            18. * (0.03 * z).sin() + 7. * (0.07 * z + 1.).sin() + 4. * odd(i) - 2.,
            z,
        );
        crowd(s, 1, [p.x, p.y, 0.6, 0.6], high(p));
        if i % 3 == 0 {
            thorn(s, p + Vec2::new(5., 4.), LOW + 2., 2.6);
        }
    }
}

/// The top of Sabalan. There's a lake in the chimney. It's frozen nearly all the year, and for about a week it isn't, and nobody's ever
/// ready.
pub(super) fn sabalan(s: &mut Site) {
    let half = [250., 235.];
    let c0 = Vec2::new(0., 6.);
    let pond = |p: Vec2| {
        let d = (p - c0) / Vec2::new(1.5, 1.);
        let a = d.y.atan2(d.x);
        d.length() - 26. * (1. + 0.08 * (2. * a + 1.).sin() + 0.05 * (3. * a).sin())
    };
    let high = |p: Vec2| {
        let a = p.y.atan2(p.x);
        let r = p.length();
        let ribs = (4. * (7. * a + 2.).sin() + 3. * (13. * a).sin() + 1.6 * (23. * a).sin())
            * ease(80., 120., r)
            * ease(235., 180., r);
        let cone = 78. * ((222. - r) / 140.).clamp(0., 1.) + ribs;
        let rim = (12. + 9. * (2. * a + 2.2).sin() + 4. * (5. * a).sin())
            * ease(36., 70., r)
            * ease(120., 84., r);
        let bowl = 9. * ease(8., 0., pond(p));
        LOW + (cone + rim - bowl).max(0.)
    };
    ground(s, half, [176, 166], high, |p, y, steep| {
        let e = pond(p);
        if e < 0. {
            return mix([126, 186, 196], [36, 92, 122], ease(0., -14., e));
        }
        let a = p.y.atan2(p.x);
        let rock = mix([126, 98, 82], [166, 132, 108], 0.5 + 0.9 * slow(p, 0.05));
        let dip = -(7. * a + 2.).sin() - 0.6 * (13. * a).sin();
        let snow = ease(0.1, 0.9, dip) * ease(LOW + 20., LOW + 52., y);
        let shore = ease(14., 3., e) * ease(-0.2, 0.3, slow(p, 0.07));
        let c = mix(rock, [242, 246, 250], snow.max(shore));
        mix(c, [102, 82, 74], 0.6 * ease(1.1, 2., steep))
    });
    let flat = LOW + 69.6;
    // Ice that hasn't heard it's summer.
    for (i, (x, z, r)) in [(-20., -2., 6.), (14., 15., 4.5), (24., 1., 3.4)]
        .into_iter()
        .enumerate()
    {
        s.post(
            [236, 244, 248],
            Vec2::new(x, z),
            &[(r, flat - 1.), (0.9 * r, flat + 0.5)],
            7 + i,
        );
    }
    // One of these looks exactly like an eagle, if you've just climbed four thousand metres.
    for i in 0..24 {
        let a = TAU * odd(i);
        let p = (58. + 26. * odd(i + 30)) * Vec2::from_angle(a);
        s.boulder(
            [[146, 114, 94], [112, 90, 80]][i % 2],
            p,
            high(p) - 1.,
            1.5 + 2.6 * odd(i + 60),
        );
    }
    let p = Vec2::new(58., -52.);
    let y = high(p);
    s.taper(
        [132, 104, 88],
        [p.x, p.y, 9., 7.],
        y - 3.,
        y + 9.,
        [5., 3.5],
    );
    s.taper(
        [122, 96, 82],
        [p.x - 1.5, p.y, 6., 3.4],
        y + 8.,
        y + 14.,
        [2.6, 2.],
    );
    s.beam(
        [122, 96, 82],
        Vec3::new(p.x - 2.5, y + 12.6, p.y),
        Vec3::new(p.x - 6., y + 11.4, p.y),
        1.6,
    );
    for i in 0..8 {
        let p = Vec2::new(-4. + 5. * i as f32, 128. - 11. * i as f32);
        crowd(s, 1, [p.x, p.y, 0.6, 0.6], high(p));
    }
}

/// Jashak. Under here there's an old sea, and it's been squashed so hard that the salt's coming up out of the top, like toothpaste. It's
/// a hill you could put on a hundred million chips.
pub(super) fn jashak(s: &mut Site) {
    let half = [250., 230.];
    let gully = |p: Vec2| {
        let a = (p.x - 16. * (0.025 * p.y).sin() - 20.).abs() - 5.;
        let b = (p.x + 74. - 14. * (0.03 * p.y + 1.).sin()).abs() - 4.;
        let c = (p.x - 104. - 12. * (0.028 * p.y + 2.).sin()).abs() - 4.;
        a.min(b).min(c)
    };
    let high = |p: Vec2| {
        let a = p.y.atan2(p.x);
        let r = (p + Vec2::new(0., 34.)).length()
            / (1. + 0.06 * (3. * a).sin() + 0.04 * (7. * a + 1.).sin());
        let dome = 88. * ease(190., 20., r).powf(0.85);
        let flow =
            3.2 * (0.13 * r + 1.2 * (4. * a).sin()).sin() * ease(200., 150., r) * ease(14., 50., r);
        let knobs = 2. * (0.21 * p.x).sin() * (0.19 * p.y + 1.).sin() * ease(190., 150., r);
        let cut = 11. * ease(9., 0., gully(p)) * ease(-40., 10., p.y) * ease(200., 150., r);
        LOW + 2. + (dome + flow + knobs - cut).max(0.)
    };
    ground(s, half, [176, 162], high, |p, y, steep| {
        let r = (p + Vec2::new(0., 34.)).length();
        let stripe = (0.16 * r + 0.9 * slow(p, 0.04)).sin();
        let salt = mix([246, 242, 236], [206, 186, 172], ease(0., 0.9, stripe));
        let salt = mix(
            salt,
            [188, 126, 108],
            0.7 * ease(0.55, 1., (0.07 * r + 1.4 * slow(p, 0.03)).sin()),
        );
        let c = mix(
            mix([196, 168, 130], [170, 140, 108], 0.5 + 0.9 * slow(p, 0.05)),
            salt,
            ease(LOW + 4., LOW + 14., y),
        );
        let c = mix(
            c,
            [250, 250, 250],
            ease(5., 0., gully(p)) * ease(-20., 20., p.y),
        );
        mix(c, [176, 156, 146], 0.4 * ease(1., 1.8, steep))
    });
    // Salt that went pointy, and salt that went like cauliflower. You're not allowed to lick it. I asked with my feet.
    for i in 0..s.steps(110, 70, 20) {
        let p = Vec2::from_angle(2.4 * i as f32) * (30. + 128. * odd(i)) - Vec2::new(0., 30.);
        if gully(p) < 4. || !on(1.1 * p, half) {
            continue;
        }
        let (y, r) = (high(p), 1. + 1.6 * odd(i + 9));
        if i % 3 == 0 {
            s.post(
                [250, 248, 244],
                p,
                &[(r, y - 1.), (0.5 * r, y + 1.4 * r), (0., y + 3. * r)],
                5,
            );
        } else {
            s.boulder([[248, 246, 240], [226, 206, 192]][i % 2], p, y - 0.5 * r, r);
        }
    }
    // The tallest one. It's been growing since before anybody was salty.
    let p = Vec2::new(-4., -36.);
    let y = LOW + 88.;
    s.post(
        [250, 248, 244],
        p,
        &[(3., y - 4.), (1.8, y + 3.), (0., y + 9.)],
        6,
    );
    // The salt falls off the edge where there used to be a stream, and it's stayed halfway.
    let z = 64.;
    let x = 20. + 16. * (0.025f32 * z).sin();
    let p = Vec2::new(x, z);
    let y = high(p);
    for i in 0..9 {
        let u = -6. + 1.5 * i as f32;
        let h = 7. + 2. * odd(i);
        s.post(
            [250, 250, 248],
            p + Vec2::new(u, 1.5 * odd(i + 5)),
            &[
                (0.5, y + 7. - h),
                (1., y + 6.),
                (1.1, y + 8.),
                (0., y + 8.8),
            ],
            6,
        );
    }
    s.block([244, 240, 234], [x, z - 2., 15., 4.], y - 4., y + 7.4);
    for i in 0..6 {
        let z = 120. + 9. * i as f32;
        let p = Vec2::new(24. + 16. * (0.025 * z).sin() + 2. * odd(i), z);
        crowd(s, 1, [p.x, p.y, 0.6, 0.6], high(p));
    }
}
