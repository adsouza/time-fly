//! Hills, and what's on them. Mostly it's trees that are fatter than they should be.
use super::*;

/// A baobab with nothing on. It's the fattest tree there is and it's got the thinnest hair.
fn fat(s: &mut Site, p: Vec2, lo: f32, h: f32, leafy: bool) {
    let c: Colour = [186, 142, 122];
    s.post(
        c,
        p,
        &[
            (0.22 * h, lo - 0.8),
            (0.19 * h, lo + 0.3 * h),
            (0.11 * h, lo + 0.58 * h),
        ],
        s.steps(11, 8, 6),
    );
    for k in 0..7 {
        let v = Vec2::from_angle(0.9 * k as f32 + p.x) * (0.3 + 0.1 * odd(k)) * h;
        let y = lo
            + if k == 0 {
                1.
            } else {
                0.78 + 0.06 * (k % 3) as f32
            } * h;
        let (a, b) = (
            Vec3::new(p.x, lo + 0.5 * h, p.y),
            Vec3::new(p.x + v.x, y, p.y + v.y),
        );
        s.rod(c, a, b, 0.035 * h);
        if leafy {
            s.boulder([122, 146, 78], p + v, y - 0.08 * h, 0.1 * h);
        } else if s.near() {
            for d in [-0.6, 0.6] {
                let w = p + v + Vec2::from_angle(0.9 * k as f32 + p.x + d) * 0.13 * h;
                s.rod(c, b, Vec3::new(w.x, y + 0.06 * h, w.y), 0.014 * h);
            }
        }
    }
}

/// Kubu Island. It's an island and the sea's gone home. So it's just sat there, being an island, in case.
pub(super) fn kubu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 166.];
    let d = |p: Vec2| {
        (p / Vec2::new(118., 84.)).length() * (1. + 0.08 * (3. * p.to_angle() + 0.6).sin())
    };
    let high = |p: Vec2| {
        LOW + 0.6 + 11. * ease(1.02, 0.3, d(p)) + 1.5 * slow(p, 0.07) * ease(1., 0.8, d(p))
    };
    ground(s, half, [124, 108], high, |p, y, _| {
        let salt = mix([236, 234, 226], [222, 216, 204], 0.5 + 0.8 * slow(p, 0.03));
        let rock = mix([172, 142, 118], [192, 172, 136], 0.5 + 0.8 * slow(p, 0.06));
        mix(salt, rock, ease(0.7, 2.2, y - LOW))
    });
    for i in 0..s.steps(130, 90, 30) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(112., 80.) * odd(i + 300).sqrt();
        s.boulder(
            tone([182, 146, 120], (i % 4) as i32 * 8 - 12),
            p,
            high(p) - 0.5,
            0.8 + 1.9 * odd(i + 60),
        );
    }
    let h = [13., 11., 12., 9., 10., 12.5, 8.5, 9.5, 11.5, 8., 10.5, 9.];
    for (i, h) in h.into_iter().enumerate() {
        let p =
            Vec2::from_angle(2.4 * i as f32 + 0.5) * Vec2::new(84., 60.) * (0.16 + 0.07 * i as f32);
        fat(s, p, high(p), h, false);
    }
    // Somebody's built a wall on one side. It isn't round anything. I've been all round it and it isn't.
    let at = |t: f32| Vec2::from_angle(2.1 + 1.9 * t) * Vec2::new(92., 64.);
    let n = s.steps(30, 24, 12);
    for i in 0..n {
        let (a, b) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let m = 0.5 * (a + b);
        let tall = if now { 0.9 + 0.5 * odd(i) } else { 1.6 };
        if i == n / 2 {
            continue;
        }
        s.placed(m, (b - a).to_angle(), |s| {
            s.taper(
                [152, 122, 104],
                [0., 0., (b - a).length() + 0.3, 1.5],
                high(m) - 1.,
                high(m) + tall,
                [(b - a).length(), 0.8],
            );
        });
    }
    for i in 0..s.steps(36, 24, 8) {
        let p = Vec2::new(-96. + 34. * odd(i), 20. + 44. * odd(i + 50));
        if d(p) < 1.1 {
            s.post(
                [162, 132, 112],
                p,
                &[(0.8, high(p) - 0.4), (0., high(p) + 1.1)],
                6,
            );
        }
    }
    if now {
        for i in 0..3 {
            let p = Vec2::new(96. + 9. * i as f32, 46.);
            tent(s, [162, 152, 112], p, high(p));
        }
        let p = Vec2::new(20., 30.);
        folk(s, &[(20., 30.), (21.4, 30.6)], high(p));
        folk(s, &[(104., 52.), (110., 52.)], high(Vec2::new(106., 52.)));
    } else {
        for (x, z) in [
            (-60., 8.),
            (-54., 12.),
            (-50., 4.),
            (-44., 10.),
            (-64., 2.),
            (-40., 2.),
        ] {
            folk(s, &[(x, z)], high(Vec2::new(x, z)));
        }
    }
}

/// Moremi Gorge. It hardly rains here at all, and there's a waterfall, and it's just been keeping it to itself. `+z` is the way in.
pub(super) fn gorge(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 98.];
    let mid = |z: f32| 7. * (0.05 * z).sin();
    let high = |p: Vec2| {
        let wide = 9. + 0.14 * (p.y + 30.).max(0.);
        let wall = ease(wide, wide + 11., (p.x - mid(p.y)).abs()).max(ease(-27., -33., p.y));
        let pool = ease(
            1.15,
            0.9,
            ((p - Vec2::new(mid(-20.), -19.)) / Vec2::new(8., 7.)).length(),
        );
        let hill = 22. * ease(72., 10., p.y) + 2. * slow(p, 0.07);
        let floor = 1.3 + 0.3 * slow(p, 0.1);
        LOW + (floor * (1. - wall) + wall * hill.max(1.3)) * (1. - pool)
    };
    ground(s, half, [132, 118], high, |p, y, steep| {
        if y < LOW + 0.1 {
            return [62, 112, 106];
        }
        let rock = mix([176, 112, 82], [146, 88, 68], 0.5 + 0.6 * (0.9 * y).sin());
        let top = mix([142, 148, 82], [172, 152, 92], 0.5 + 0.8 * slow(p, 0.05));
        mix(top, rock, ease(0.5, 1., steep))
    });
    let lip = mid(-32.);
    s.taper(
        [142, 92, 72],
        [lip, -32.6, 15., 5.],
        LOW - 0.5,
        LOW + 20.,
        [12., 4.4],
    );
    s.waterfall(Fall {
        lip: Vec3::new(lip, LOW + 20., -30.),
        out: Vec2::Y,
        wide: 2.6,
        drop: 19.8,
        throw: 3.,
    });
    for i in 0..26 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let z = -22. + 3.6 * i as f32;
        let p = Vec2::new(mid(z) + side * (7. + 0.1 * (z + 30.) + 3. * odd(i)), z);
        s.boulder(
            tone([172, 116, 90], (i % 4) as i32 * 8 - 12),
            p,
            high(p) - 0.5,
            1. + 1.5 * odd(i + 9),
        );
    }
    for i in 0..9 {
        let a = 0.4 + 0.3 * i as f32;
        let p = Vec2::new(mid(-20.), -19.) + Vec2::from_angle(a) * Vec2::new(9.6, 8.6);
        s.post(
            [92, 146, 72],
            p,
            &[
                (0.1, high(p) - 0.1),
                (1.3, high(p) + 0.8),
                (0., high(p) + 1.),
            ],
            6,
        );
    }
    // Vultures. They live on the top shelf, and that's whitewash. They did it themselves.
    for i in 0..12 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let z = -24. + 3.2 * i as f32;
        let p = Vec2::new(mid(z) + side * (21. + 3. * odd(i)), z);
        bird(s, [206, 192, 168], p, TAU * odd(i), high(p), 0.2);
    }
    if now {
        for i in 0..7 {
            let z = 44. - 7. * i as f32;
            s.block(
                [156, 122, 86],
                [mid(z) + 4., z, 1.6, 6.8],
                LOW + 1.3,
                LOW + 1.9,
            );
        }
        folk(
            s,
            &[
                (mid(-6.) + 1., -6.),
                (mid(-6.) + 2.2, -5.4),
                (mid(20.), 20.),
            ],
            LOW + 1.5,
        );
    }
    let fig = Vec2::new(-46., -40.);
    bush(s, fig, high(fig), 10., 3);
    wood(s, half, 90, 7., high, |p| {
        (p.x - mid(p.y)).abs() < 24. + 0.14 * (p.y + 30.).max(0.) || p.distance(fig) < 8.
    });
}

/// Chinhamapere. It's a rock up a hill in a wood, and people are still using it, so you say hello first.
pub(super) fn chinhamapere(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 98.];
    let high = |p: Vec2| {
        LOW + 1.
            + 26. * ease(46., -72., p.y) * ease(106., 10., p.x.abs())
            + 1.2 * slow(p, 0.06) * ease(13., 26., p.length())
    };
    ground(s, half, [90, 80], high, |p, _, _| {
        let leaf = mix([106, 116, 62], [142, 126, 78], 0.5 + 0.8 * slow(p, 0.06));
        mix(
            [182, 152, 116],
            leaf,
            ease(8., 17., p.distance(Vec2::new(0., 5.))),
        )
    });
    let y = high(Vec2::new(0., 1.));
    let c: Colour = [172, 166, 158];
    s.block(c, [0., -6., 17., 7.], y - 2., y + 7.);
    s.boulder(tone(c, 7), Vec2::new(-4.6, -7.), y + 7., 7.4);
    s.boulder(tone(c, -6), Vec2::new(5.4, -7.6), y + 6.6, 7.);
    for (x, z, r) in [
        (-12.6, -4.6, 5.),
        (12.8, -5., 5.6),
        (-18., 2., 3.),
        (17.6, 3., 2.6),
    ] {
        s.boulder(tone(c, (x as i32 % 3) * 6), Vec2::new(x, z), y - 1., r);
    }
    for i in 0..9 {
        let x = -6.6 + 1.65 * i as f32;
        archer(s, x, y + 1.4 + 1.5 * odd(i), 0.9 + 0.5 * odd(i + 4), i);
    }
    if now {
        folk(s, &[(-2., 4.), (-0.6, 4.6), (4., 3.)], y - 0.2);
    } else {
        for (r, h, c) in [(0.7, 0.9, [226, 122, 46]), (0.4, 1.5, [246, 192, 76])] {
            s.post(c, Vec2::new(3., 5.), &[(r, y - 0.4), (0., y + h)], 6);
        }
        folk(s, &[(-4., -1.6), (1., 5.), (5., 5.6), (3., 7.2)], y - 0.2);
    }
    wood(s, half, 200, 15., high, |p| {
        p.distance(Vec2::new(0., 2.)) < 22. || p.y > 0. && p.x.abs() < 6.
    });
}

/// Somebody with a bow. Or he's leaning over backwards and being a tree for a bit. They did both.
fn archer(s: &mut Site, x: f32, y: f32, k: f32, i: usize) {
    let c: Colour = [[132, 52, 40], [156, 72, 48], [102, 44, 38]][i % 3];
    let z = -2.44;
    let d = 0.1;
    let lean = [0., 0.16, -0.14][i % 3] * k;
    s.block(c, [x, z, 0.16 * k, d], y + 0.6 * k, y + 1.3 * k);
    s.block(c, [x + lean, z, 0.2 * k, d], y + 1.34 * k, y + 1.56 * k);
    for a in [-0.16, 0.16] {
        s.block(c, [x + a * k, z, 0.09 * k, d], y, y + 0.66 * k);
    }
    if i.is_multiple_of(2) {
        s.block(c, [x + 0.3 * k, z, 0.5 * k, d], y + 1.06 * k, y + 1.13 * k);
        s.block(c, [x + 0.56 * k, z, 0.06 * k, d], y + 0.66 * k, y + 1.5 * k);
    } else {
        s.block(c, [x, z, 0.9 * k, d], y + 1.14 * k, y + 1.21 * k);
    }
}

/// The Nyika. You go up and up and then it's a lawn. It's got zebras on, and it's cold, and there's a hundred and twenty sorts of orchid.
pub(super) fn nyika(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 200.];
    let dip = |p: Vec2| (p.x - 20. - 24. * (0.016 * p.y).sin()).abs();
    let high = |p: Vec2| {
        LOW + 1.
            + 17. * ease(14., 110., dip(p))
            + 2.6 * slow(p, 0.022) * ease(24., 70., dip(p))
            + 0.5 * ease(4., 9., dip(p))
    };
    ground(s, half, [136, 118], high, |p, y, _| {
        if dip(p) < 3. {
            return [92, 132, 132];
        }
        let c = mix([172, 168, 102], [142, 156, 86], 0.5 + 0.8 * slow(p, 0.03));
        let c = mix([96, 132, 66], c, ease(2., 6., y - LOW));
        mix(
            c,
            [212, 172, 152],
            0.6 * ease(0.5, 0.9, slow(p + Vec2::new(70., 20.), 0.05)),
        )
    });
    for i in 0..14 {
        let p = Vec2::new(-96. + 52. * odd(i), -30. + 60. * odd(i + 20));
        let b = Beast {
            coat: [236, 232, 222],
            size: [1.9, 1.25, 0.56],
            horns: 0.,
        };
        beast(s, b, p, TAU * odd(i + 5), high(p));
        if s.near() {
            s.placed(p, TAU * odd(i + 5), |s| {
                for x in [-0.7, -0.35, 0., 0.35, 0.7] {
                    s.block(DARK, [x, 0., 0.15, 0.6], high(p) + 0.6, high(p) + 1.28);
                }
            });
        }
    }
    for i in 0..18 {
        let p = Vec2::new(70. + 60. * odd(i), -60. + 110. * odd(i + 40));
        let b = Beast {
            coat: [166, 122, 92],
            size: [2.2, 1.45, 0.66],
            horns: 0.8,
        };
        beast(s, b, p, TAU * odd(i + 2), high(p));
    }
    for i in 0..9 {
        let p = Vec2::new(10. + 16. * odd(i), 40. + 50. * odd(i + 8));
        beast(s, KOB, p, TAU * odd(i), high(p));
    }
    for i in 0..s.steps(220, 110, 0) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.7 * odd(i + 400).sqrt());
        if dip(p) > 8. {
            let c = [
                [232, 132, 62],
                [226, 152, 196],
                [240, 232, 196],
                [236, 202, 76],
            ][i % 4];
            s.post(
                c,
                p,
                &[
                    (0.05, high(p) - 0.1),
                    (0.5, high(p) + 0.6),
                    (0., high(p) + 0.8),
                ],
                5,
            );
        }
    }
    // There's a bit of wood in every fold, keeping out of the wind.
    for i in 0..s.steps(64, 50, 20) {
        let p = if i == 0 {
            Vec2::new(62., -112.)
        } else {
            Vec2::new(14. + 38. * odd(i), -150. + 64. * odd(i + 60))
        };
        bush(
            s,
            p,
            high(p),
            if i == 0 { 15. } else { 8. + 5. * odd(i + 4) },
            i,
        );
    }
    if now {
        for i in 0..4 {
            let p = Vec2::new(-40. + 17. * i as f32, 116. + 5. * odd(i));
            let y = high(p);
            s.block([152, 106, 72], [p.x, p.y, 9., 7.], y - 1.4, y + 2.7);
            s.ridged([112, 82, 62], [p.x, p.y, 10.6, 8.6], y + 2.6, 2.4);
            s.block(
                [162, 142, 126],
                [p.x + 3.4, p.y - 2., 1.1, 1.1],
                y + 2.,
                y + 5.4,
            );
        }
        folk(
            s,
            &[(-32., 124.), (-30., 124.6)],
            high(Vec2::new(-31., 124.)),
        );
    }
}

/// The Malape Pillars. The ground went away and they didn't. They've still got hats on.
pub(super) fn malape(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 88.];
    let high = |p: Vec2| {
        LOW + 1.
            + 0.6 * slow(p, 0.07) * ease(10., 30., p.length())
            + 13. * ease(-16., -40., p.y + 5. * (0.08 * p.x).sin()) * ease(84., 40., p.x.abs())
    };
    ground(s, half, [110, 98], high, |p, y, steep| {
        let bare = mix([206, 142, 102], [226, 172, 128], 0.5 + 0.8 * slow(p, 0.06));
        let band = mix([192, 112, 82], [226, 176, 136], 0.5 + 0.5 * (0.9 * y).sin());
        let top = mix([152, 156, 86], bare, ease(40., 26., p.length()));
        mix(top, band, ease(0.4, 0.9, steep))
    });
    for i in 0..21 {
        let row = (i % 3) as f32;
        let p = Vec2::new(
            -33. + 3.3 * i as f32 + 2. * odd(i),
            -14. + 7.5 * row + 3. * odd(i + 30),
        );
        let h = if i == 10 {
            21.
        } else {
            9. + 9. * odd(i + 4) - 1.6 * row
        };
        let y = high(p);
        let w = 1.1 + 0.9 * odd(i + 8);
        let n = s.steps(9, 7, 5);
        // It's stripes all the way up. Each stripe's a different afternoon.
        let bands = 6;
        for b in 0..bands {
            let t = |k: usize| k as f32 / bands as f32;
            let r = |t: f32| w * (1.7 - 1.2 * t + 0.24 * (9. * t + i as f32).sin());
            let c = [[196, 112, 80], [226, 172, 130], [206, 136, 98]][(b + i) % 3];
            s.post(
                c,
                p,
                &[
                    (r(t(b)), y - if b == 0 { 0.8 } else { 0. } + h * 0.92 * t(b)),
                    (r(t(b + 1)), y + h * 0.92 * t(b + 1)),
                ],
                n,
            );
        }
        s.post(
            [142, 92, 74],
            p,
            &[
                (0.9 * w, y + 0.9 * h),
                (1.1 * w, y + 0.94 * h),
                (0.5 * w, y + h),
            ],
            n,
        );
    }
    if now {
        folk(
            s,
            &[(0., 12.), (1.4, 12.6), (-14., 10.)],
            high(Vec2::new(0., 12.)),
        );
        notice(s, Vec2::new(8., 20.), high(Vec2::new(8., 20.)));
        for i in 0..5 {
            let p = Vec2::new(-30. + 15. * i as f32, 52. + 5. * odd(i));
            s.block(
                [176, 102, 76],
                [p.x, p.y, 7., 5.],
                high(p) - 0.5,
                high(p) + 2.4,
            );
            s.ridged(
                if i % 2 == 0 { TIN } else { THATCH },
                [p.x, p.y, 8.2, 6.2],
                high(p) + 2.3,
                1.7,
            );
        }
    }
    wood(s, half, 80, 9., high, |p| {
        p.length() < 42. && p.y > -30. || p.y > 24. && p.x.abs() < 44.
    });
}
