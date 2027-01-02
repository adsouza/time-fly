//! Somalia, going up: the bush, the city and the sand.
use super::*;

/// A baobab. It's a tree that's been put in the wrong way up, and it's making the best of it.
fn baobab(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c: Colour = [166, 146, 132];
    let rows = [
        (0.14 * h, lo - 0.8),
        (0.13 * h, lo + 0.45 * h),
        (0.05 * h, lo + 0.8 * h),
    ];
    s.post(c, p, &rows, s.steps(9, 7, 5));
    for k in 0..s.steps(6, 4, 2) {
        let v = Vec2::from_angle(1.3 * k as f32 + p.x) * 0.26 * h;
        let top = Vec3::new(p.x + v.x, lo + 0.88 * h, p.y + v.y);
        s.rod(c, Vec3::new(p.x, lo + 0.7 * h, p.y), top, 0.03 * h);
        s.boulder([122, 146, 82], p + v, lo + 0.8 * h, 0.13 * h);
    }
    s.boulder([122, 146, 82], p, lo + 0.8 * h, 0.13 * h);
}

/// Bushbushle. There's hirola here. There's hardly any anywhere, so if you see one, count it.
pub(super) fn bushbushle(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 160.];
    let pan = |p: Vec2| ((p - Vec2::new(40., 40.)) / Vec2::new(1.6, 1.)).length() - 22.;
    let high = move |p: Vec2| {
        LOW + 1.9 * ease(0., 12., pan(p)) + 1.2 * ease(20., 60., pan(p)) * (0.5 + slow(p, 0.04))
    };
    ground(s, half, [110, 92], high, |p, _, _| {
        let d = pan(p);
        if d < 0. {
            return [132, 122, 96];
        }
        if d < 7. {
            return [172, 126, 86];
        }
        mix([176, 152, 86], [186, 126, 82], 0.5 + 0.8 * slow(p, 0.04))
    });
    for i in 0..5 {
        let p = [
            (-90., -50.),
            (-30., -90.),
            (70., -70.),
            (120., -10.),
            (-120., 30.),
        ][i];
        let p = Vec2::from(p);
        baobab(s, p, high(p), if i == 1 { 19. } else { 13. + 3. * odd(i) });
    }
    for i in 0..if now { 7 } else { 26 } {
        let p = Vec2::new(-70. + 10. * (i % 9) as f32, -20. + 12. * (i / 9) as f32);
        let p = p + 6. * Vec2::new(odd(i), odd(i + 30));
        let b = Beast {
            coat: [206, 156, 102],
            size: [1.7, 1.15, 0.5],
            horns: 0.6,
        };
        beast(s, b, p, 6. * odd(i), high(p));
    }
    for i in 0..if now { 2 } else { 8 } {
        let p = Vec2::new(70. + 9. * i as f32, 72. + 14. * odd(i));
        elephant(
            s,
            p,
            0.5 * odd(i),
            high(p),
            if i % 4 == 1 { 0.5 } else { 1. },
        );
    }
    for i in 0..s.steps(80, 56, 22) {
        let p = Vec2::new(-150. + 300. * odd(i), -120. + 240. * odd(i + 80));
        if pan(p) > 14. && !(-76. ..30.).contains(&p.x) {
            thorn(s, p, high(p), 4. + 4. * odd(i));
        }
    }
    wood(s, half, 90, 6., high, |p| pan(p) < 16. || p.length() < 90.);
    if now {
        folk(s, &[(-30., 52.), (-28., 52.6)], high(Vec2::new(-29., 52.)));
    }
}

/// Hobyo. It's the longest beach you ever saw, and it goes on up the hill. The grass is only holding on by its toes.
pub(super) fn hobyo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [300., 240.];
    let crest = |x: f32| -50. + 26. * (0.016 * x).sin();
    let high = move |p: Vec2| {
        let side = ease(294., 230., p.x.abs()) * ease(234., 170., p.y.abs());
        let d = p.y - crest(p.x);
        let dune = if d > 0. {
            ease(74., 0., d)
        } else {
            ease(-120., 0., d)
        };
        let low = 7.
            * ease(
                0.,
                1.,
                0.5 + 0.5 * (0.05 * p.y + 1.3 * (0.02 * p.x).sin()).sin(),
            );
        LOW + side * (3. + 42. * dune * (0.84 + 0.16 * (0.012 * p.x).cos()) + low * (1. - dune))
    };
    ground(s, half, [130, 104], high, |p, _, _| {
        let d = p.y - crest(p.x);
        let bare = ease(90., 20., d) * ease(-60., -6., d);
        let sand = mix([242, 222, 186], [226, 156, 102], 0.5 + 0.8 * slow(p, 0.018));
        let grass = mix([186, 176, 112], [162, 162, 96], 0.5 + 0.8 * slow(p, 0.05));
        mix(grass, sand, bare)
    });
    for i in 0..s.steps(190, 120, 46) {
        // Yeheb bushes. They've got nuts, and everybody likes them, and that's the trouble.
        let p = Vec2::new(-230. + 460. * odd(i), -160. + 320. * odd(i + 190));
        let d = p.y - crest(p.x);
        if (-70. ..64.).contains(&d) {
            continue;
        }
        let c = tone([126, 142, 82], (i % 4) as i32 * 7 - 10);
        s.boulder(c, p, high(p) - 0.4, 0.9 + 0.8 * odd(i));
    }
    for i in 0..if now { 4 } else { 11 } {
        // Dibatag. When they run they put their tails straight up, like somebody with a question.
        let p = Vec2::new(-60. + 11. * i as f32, 52. + 22. * odd(i));
        let (y, turn) = (high(p), 0.5 * odd(i));
        let b = Beast {
            coat: [152, 132, 122],
            size: [1.1, 0.86, 0.34],
            horns: 0.25,
        };
        beast(s, b, p, turn, y);
        if s.near() {
            s.placed(p, turn, |s| {
                s.rod(
                    [52, 46, 44],
                    Vec3::new(-0.52, y + 0.8, 0.),
                    Vec3::new(-0.58, y + 1.3, 0.),
                    0.04,
                );
            });
        }
    }
    for i in 0..if now { 0 } else { 6 } {
        let p = Vec2::new(60. + 8. * i as f32, 84. + 12. * odd(i));
        let y = high(p);
        if s.near() {
            s.boulder([56, 50, 48], p, y + 0.9, 0.55);
            s.rod(
                [152, 166, 176],
                Vec3::new(p.x + 0.3, y + 1.4, p.y),
                Vec3::new(p.x + 0.5, y + 2.4, p.y),
                0.06,
            );
            s.block(
                [152, 166, 176],
                [p.x + 0.6, p.y, 0.3, 0.14],
                y + 2.3,
                y + 2.46,
            );
            s.block([152, 166, 176], [p.x, p.y, 0.1, 0.4], y - 0.05, y + 1.1);
        }
    }
    if now {
        for i in 0..8 {
            let p = Vec2::new(40. + 7. * i as f32, 96. + 9. * odd(i));
            super::super::gulfs::camel(s, p, 0.2, high(p));
        }
        folk(s, &[(34., 102.)], high(Vec2::new(34., 102.)));
    }
}

/// The lighthouse. It used to tell the ships where the rocks were. Then the sea got to it, which it had been saying would
/// happen, every night, for a hundred years.
pub(super) fn lighthouse(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [70., 60.];
    let shore = |p: Vec2| p.y - 15. + 4. * slow(p, 0.09) + 0.006 * p.x * p.x;
    let high = move |p: Vec2| {
        let side = ease(67., 50., p.x.abs()) * ease(-57., -44., p.y);
        LOW + side * (4.4 * ease(1., -7., shore(p)) + 0.5 * ease(9., 3., shore(p)))
    };
    ground(s, half, [92, 80], high, |p, _, _| {
        let d = shore(p);
        if d > 6. {
            let foam = ease(0.5, 0.9, slow(p, 0.3)) * ease(16., 7., d);
            return mix(
                mix([92, 166, 166], [42, 112, 142], ease(7., 30., d)),
                WHITE,
                foam,
            );
        }
        if d > -6. {
            return [146, 126, 108];
        }
        mix([222, 202, 166], [206, 182, 146], 0.5 + 0.8 * slow(p, 0.09))
    });
    let y = high(Vec2::new(0., -4.));
    let c: Colour = if now {
        [206, 192, 172]
    } else {
        [246, 242, 232]
    };
    let n = 16;
    // The bottom's got eight sides and the rest's round. The sea side's the side that went.
    let tiers = [
        (7.4, 0., 6.),
        (5.2, 6., 13.),
        (4.4, 13., 20.),
        (3.7, 20., 25.5),
    ];
    for (k, &(r, a, b)) in tiers.iter().enumerate() {
        for i in 0..n {
            let t = TAU * (i as f32 + 0.5) / n as f32;
            let to_sea = (t - 0.5 * PI).abs();
            let gone = now && to_sea < [0.5, 0.95, 1.2, 1.3][k];
            let side = 2. * r * (PI / n as f32).tan();
            let top = if gone {
                if k > 0 && odd(i + k) < 0.75 {
                    continue;
                }
                a + 2.2 * odd(i + 4 * k)
            } else if now && k == 3 {
                a + (b - a) * (0.5 + 0.5 * odd(i + 2))
            } else {
                b
            };
            let p = (r - 0.35) * Vec2::from_angle(t);
            s.placed(p + Vec2::new(0., -4.), t - 0.5 * PI, |s| {
                let hole = !gone && i % 2 == 0 && top > a + 3.6;
                if !hole {
                    s.block(c, [0., 0., side, 0.7], y + a - 0.6, y + top);
                    return;
                }
                s.block(c, [0., 0., side, 0.7], y + a - 0.6, y + a + 1.2);
                s.block(c, [0., 0., side, 0.7], y + a + 3.4, y + top);
                for x in [-1., 1.] {
                    let w = 0.5 * side - 0.45;
                    s.block(
                        c,
                        [x * (0.45 + 0.5 * w), 0., w, 0.7],
                        y + a + 1.1,
                        y + a + 3.5,
                    );
                }
            });
        }
        if !now {
            let lip = [(r + 0.5, y + b - 0.15), (r + 0.5, y + b + 0.3)];
            s.post(tone(c, -12), Vec2::new(0., -4.), &lip, n);
        }
    }
    let at = Vec2::new(0., -4.);
    if now {
        // Half the stairs are still going up. They don't go anywhere.
        for i in 0..s.steps(26, 18, 0) {
            let t = 3.4 + 0.3 * i as f32;
            let p = at + 2.6 * Vec2::from_angle(t);
            s.placed(p, t, |s| {
                s.block(
                    [176, 162, 146],
                    [0., 0., 2., 0.9],
                    y + 0.55 * i as f32,
                    y + 0.55 * i as f32 + 0.5,
                );
            });
        }
        s.block(tone(c, -8), [-3., -4.8, 1.3, 1.1], y + 20., y + 29.4);
        for i in 0..s.steps(34, 24, 10) {
            let p = Vec2::new(-10. + 20. * odd(i), 3. + 13. * odd(i + 34));
            s.boulder(
                tone(c, (i % 3) as i32 * 8 - 14),
                p,
                high(p) - 0.6,
                0.7 + 0.9 * odd(i),
            );
        }
        canoe(s, Vec2::new(30., 42.), 0.4, LOW);
        folk(s, &[(-16., -8.), (-17.5, -7.)], high(Vec2::new(-16., -8.)));
    } else {
        s.post([152, 182, 186], at, &[(1.8, y + 25.6), (1.8, y + 28.)], 10);
        s.post(
            [86, 92, 92],
            at,
            &[(2.2, y + 27.95), (1.5, y + 28.8), (0., y + 29.4)],
            10,
        );
        s.ring([86, 92, 92], at, [3.4, 3.5], y + 25.7, y + 26.7);
        folk(s, &[(-12., -2.), (12., -8.), (13., -7.)], y);
        super::super::gulfs::dhow(s, Vec2::new(34., 44.), 0.4, LOW);
    }
    for (x, z, l, w, h) in [
        (-34., -26., 11., 8., 5.),
        (-20., -36., 9., 9., 7.),
        (30., -32., 13., 8., 4.),
    ] {
        let p = Vec2::new(x, z);
        let y = high(p);
        s.block([232, 222, 202], [x, z, l, w], y - 1., y + h);
        s.block(
            [216, 202, 178],
            [x, z, l + 0.3, w + 0.3],
            y + h - 0.5,
            y + h - 0.2,
        );
        for k in 0..3 {
            s.block(
                DARK,
                [x - 3. + 3. * k as f32, z + 0.5 * w + 0.03, 0.9, 0.1],
                y + 1.,
                y + 2.6,
            );
        }
    }
}
