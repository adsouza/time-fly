//! Holes with water in. Each one used to be a hole with fire in.
use super::*;

/// A round hill with a dip in the middle. `wide` says how far out of the dip you are, in metres, and the lake's
/// where that's less than nothing. The rim's `rise` high, and it goes down again on the outside.
pub(in crate::world) fn bowl(
    wide: impl Fn(Vec2) -> f32 + Copy,
    half: [f32; 2],
    [inner, outer]: [f32; 2],
    rise: f32,
) -> impl Fn(Vec2) -> f32 + Copy {
    move |p: Vec2| {
        let d = wide(p);
        let out = (p / Vec2::from(half)).length();
        let bumpy = 0.1 * rise * slow(p, 0.03) * ease(0., inner, d);
        LOW + (rise * ease(0., inner, d) * ease(outer, inner, d) + bumpy) * ease(0.84, 0.66, out)
            + 0.8 * ease(-1., 6., d)
    }
}

/// The salt lake. It goes green and blue and brown all by itself, and nobody's got to the bottom.
pub(super) fn salt(s: &mut Site) {
    let old = s.phase == Some("old");
    let half = [330., 300.];
    let wide = |p: Vec2| {
        let q = p - Vec2::new(0., 10.);
        (q / Vec2::new(1.2, 0.96)).length() - 138. + 5. * slow(p, 0.03)
    };
    let high = bowl(wide, half, [44., 128.], 21.);
    ground(s, half, [122, 110], high, |p, y, steep| {
        if wide(p) < 0. {
            let (a, b): (Colour, Colour) = if old {
                ([62, 122, 132], [46, 92, 122])
            } else {
                ([72, 142, 112], [42, 102, 102])
            };
            return mix(a, b, ease(-4., -60., wide(p)));
        }
        if wide(p) < 7. || steep > 0.75 {
            return [176, 150, 118];
        }
        mix(
            [122, 142, 78],
            [152, 146, 92],
            0.5 + 0.8 * slow(p, 0.03) + 0.01 * (y - LOW),
        )
    });
    wood(s, half, 150, 9., high, |p| wide(p) < 16. || p.y < -250.);
    for i in 0..s.steps(36, 30, 12) {
        let a = 0.5 + 0.13 * i as f32;
        let p = Vec2::from_angle(a) * (196. + 34. * odd(i));
        palm(s, p, high(p), 9. + 3. * odd(i));
    }
    if old {
        for i in 0..5 {
            let p = Vec2::new(-226. + 15. * i as f32, -60. + 22. * odd(i));
            hut(s, p, high(p) - 0.1, 2.5);
        }
        let p = Vec2::new(-194., -32.);
        folk(s, &[(p.x, p.y), (p.x + 2., p.y + 1.)], high(p));
    } else {
        // The place for looking from. It's got a railing so you don't look too much.
        let p = Vec2::new(-132., -108.);
        let y = high(p);
        s.block([196, 184, 162], [p.x, p.y, 10., 7.], y - 2., y + 0.3);
        for i in 0..6 {
            let x = p.x - 4.6 + 1.84 * i as f32;
            s.post(
                OAK,
                Vec2::new(x, p.y + 3.2),
                &[(0.09, y), (0.09, y + 1.4)],
                5,
            );
        }
        s.block(OAK, [p.x, p.y + 3.2, 9.4, 0.14], y + 1.2, y + 1.4);
        folk(
            s,
            &[(p.x - 2., p.y + 1.6), (p.x, p.y + 1.8), (p.x + 3., p.y)],
            y + 0.3,
        );
    }
}

/// The top of Karthala. It's a hole as big as a town, and in the hole there's another hole.
pub(super) fn karthala(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [420., 400.];
    let wide = |p: Vec2| {
        (p / Vec2::new(0.9, 1.06)).length() - 96. + 9. * slow(p, 0.022) + 5. * slow(p, 0.06)
    };
    let hill = bowl(wide, half, [74., 300.], 56.);
    // It goes down in steps, because it fell in more than once.
    let high = move |p: Vec2| {
        let y = hill(p) - LOW;
        let step = 9.;
        let t = y / step;
        let stair = step * (t.floor() + ease(0.5, 0.96, t.fract()));
        LOW + if wide(p) < 74. { stair.max(0.2) } else { y }
    };
    ground(s, half, [122, 116], high, |p, y, steep| {
        let d = wide(p);
        if d < 0. {
            return match phase {
                "lake" => mix([92, 152, 142], [62, 122, 126], ease(0., -50., d)),
                "lava" => {
                    let crack = slow(Vec2::from_angle(0.7).rotate(p), 0.07).abs();
                    mix([250, 172, 62], [66, 50, 48], ease(0.05, 0.24, crack))
                }
                _ => mix([156, 148, 136], [122, 112, 106], 0.5 + 0.9 * slow(p, 0.05)),
            };
        }
        let rock = mix([112, 102, 98], [142, 128, 116], 0.5 + 0.8 * slow(p, 0.04));
        if steep > 0.7 {
            return tone([96, 84, 80], if (y / 4.5).fract() > 0.5 { 12 } else { -6 });
        }
        mix(rock, [122, 126, 82], ease(170., 250., d))
    });
    // Tree heather. It's heather, only nobody told it to stop.
    wood(s, half, 130, 7., high, |p| wide(p) < 190.);
    for i in 0..s.steps(40, 24, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * (150. + 90. * odd(i));
        s.boulder(
            tone(LAVA, (i % 3) as i32 * 7),
            p,
            high(p) - 0.6,
            1. + 2. * odd(i + 50),
        );
    }
    if phase == "now" {
        for i in 0..7 {
            let p = Vec2::from_angle(0.9 * i as f32) * (20. + 9. * i as f32);
            let y = high(p);
            for k in 0..5 {
                let t = k as f32;
                let q = p + Vec2::new(2.3 * t, 1.1 * t + odd(i + k));
                s.boulder([222, 220, 214], q, y + 2. * t - 0.6, 0.9 + 0.8 * t);
            }
            s.boulder([226, 206, 92], p, y - 0.5, 1.5);
        }
    }
    let p = Vec2::new(-12., 190.);
    let y = high(p);
    if phase != "lava" {
        for i in 0..2 {
            let q = p + Vec2::new(9. + 6. * i as f32, 14.);
            tent(s, [[226, 142, 62], [92, 142, 172]][i], q, high(q));
        }
    }
    folk(
        s,
        &[(p.x, p.y), (p.x + 2., p.y - 0.6), (p.x - 3., p.y + 1.)],
        y,
    );
}

/// Dzialandzé. It's a lake on a shelf. The wood goes all the way round so nobody'll notice.
pub(super) fn dzialandze(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 260.];
    let wide = |p: Vec2| {
        let t = ((p.y + 130.) / 260.).clamp(0., 1.);
        // Fat at one end and pointed at the other, like a tooth.
        (p / Vec2::new(1.15 - 0.55 * t, 1.5)).length() - 82.
    };
    let high = bowl(wide, half, [62., 190.], 34.);
    let field = move |p: Vec2| now && p.x > 90. && p.y > -60.;
    ground(s, half, [112, 116], high, |p, _, steep| {
        if wide(p) < 0. {
            return mix([82, 112, 82], [46, 76, 66], ease(0., -40., wide(p)));
        }
        if field(p) {
            return mix([172, 116, 82], [132, 142, 78], 0.5 + 0.8 * slow(p, 0.05));
        }
        if steep > 0.9 {
            return [122, 106, 76];
        }
        mix([82, 112, 62], [104, 132, 72], 0.5 + 0.8 * slow(p, 0.04))
    });
    wood(s, half, 420, 15., high, move |p| wide(p) < 7. || field(p));
    for i in 0..if now { 30 } else { 0 } {
        let p = Vec2::new(104. + 17. * (i % 5) as f32, -40. + 19. * (i / 5) as f32);
        if (p / Vec2::from(half)).length() < 0.8 {
            // Cloves. They're a tree in a party hat.
            let y = high(p);
            s.post([122, 96, 72], p, &[(0.3, y - 0.3), (0.2, y + 2.)], 5);
            s.post(
                tone([82, 112, 62], (i % 3) * 8 - 8),
                p,
                &[(1.2, y + 1.2), (1.9, y + 2.6), (0., y + 7.)],
                7,
            );
        }
    }
    for i in 0..s.steps(16, 10, 0) {
        let p = Vec2::new(-22. + 44. * odd(i), -74. + 90. * odd(i + 20));
        bird(
            s,
            [[96, 76, 62], [66, 62, 66]][i % 2],
            p,
            TAU * odd(i),
            LOW,
            0.,
        );
    }
    let p = Vec2::new(4., 132.);
    folk(s, &[(p.x, p.y), (p.x + 1.6, p.y)], high(p));
}

/// Boundouni. It's a heart. I don't think it meant to be.
pub(super) fn boundouni(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [520., 360.];
    let wide = |p: Vec2| {
        let a = (p - Vec2::new(-176., -24.)).length() - 148.;
        let b = ((p - Vec2::new(112., -8.)) / Vec2::new(1.25, 1.)).length() - 164.;
        let (lo, hi) = (a.min(b), a.max(b));
        // Rounded off where the two bits meet, except at the top where there's the notch.
        lo - 56. * ease(110., 0., hi - lo) * ease(-70., 40., p.y)
    };
    let high = bowl(wide, half, [50., 170.], 30.);
    ground(s, half, [130, 92], high, |p, _, steep| {
        let d = wide(p);
        if d < 0. {
            return mix([96, 126, 82], [62, 92, 72], ease(-2., -50., d));
        }
        if d < 10. {
            return [122, 142, 76];
        }
        if steep > 0.7 {
            return [156, 112, 82];
        }
        mix([92, 118, 66], [146, 128, 82], 0.3 + 0.8 * slow(p, 0.02))
    });
    let plot = move |p: Vec2| now && slow(p, 0.02) > 0.4;
    wood(s, half, 420, 15., high, move |p| wide(p) < 12. || plot(p));
    for i in 0..s.steps(130, 70, 0) {
        // Grebes. They go round in a gang, and then they all go under, and you've got to guess where.
        let gang = i % 4;
        let c = [(-120., 30.), (40., -30.), (110., 60.), (20., 70.)][gang];
        let p = Vec2::from(c) + Vec2::from_angle(2.4 * i as f32) * 24. * odd(i + 40).sqrt();
        if wide(p) < -4. {
            bird(
                s,
                [[122, 86, 66], [72, 66, 66]][i % 2],
                p,
                0.6 + odd(i),
                LOW,
                0.,
            );
        }
    }
    if now {
        let p = Vec2::new(-14., 196.);
        let y = high(p);
        // Somewhere to hide and count them. They've called it a hide. At least they're honest.
        s.block([156, 126, 92], [p.x, p.y, 6., 4.], y - 0.6, y + 2.4);
        s.block(DARK, [p.x, p.y - 1.98, 4.6, 0.2], y + 1.2, y + 1.7);
        s.ridged(THATCH, [p.x, p.y, 7., 5.], y + 2.3, 1.5);
        folk(s, &[(p.x + 5., p.y), (p.x + 6.4, p.y + 1.)], y);
    }
}
