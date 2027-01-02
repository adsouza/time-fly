//! Two hills, a hole, and a place that's good at wind.
use super::*;

/// The terraces. They wanted a field and they only had a mountain, so they cut it into stairs and had forty thin ones.
pub(super) fn terraces(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 180.];
    let raw = |p: Vec2| {
        let side = ease(1., 0.62, (p / Vec2::from(half)).length());
        let ridge = 92. * (1. - (p.y + 46. + 20. * (0.018 * p.x).sin()).abs() / 176.).max(0.);
        let cut = 16. * slow(p, 0.03) + 6. * (0.07 * p.x).sin() * ease(0., 40., p.y);
        side * (ridge + cut + 10.).max(0.)
    };
    let step = 6.;
    let high = |p: Vec2| {
        let t = raw(p) / step;
        LOW + step * (t.floor() + ease(0.76, 1., t.fract()))
    };
    ground(s, half, [184, 174], high, |p, _, steep| {
        let t = raw(p) / step;
        let crop: Colour = [
            [122, 152, 76],
            [92, 132, 72],
            [172, 166, 96],
            [142, 116, 84],
            [136, 162, 82],
        ][(t.floor() as usize * 3 + (p.x * 0.014 + 9.).floor() as usize) % 5];
        mix(crop, [166, 142, 118], ease(0.7, 1.6, steep))
    });
    let top = |x: f32| -46. - 20. * (0.018 * x).sin();
    for i in 0..26 {
        let x = -66. + 5.4 * i as f32;
        let p = Vec2::new(x, top(x) + 20. * (odd(i) - 0.5));
        let c = tone([186, 160, 132], (i as i32 * 7) % 21 - 12);
        let y = high(p) - 2.;
        if now && i % 9 == 4 {
            rooms(s, c, [p.x, p.y, 8., 8.], y + 2., 2.4);
        } else {
            tall(
                s,
                c,
                p,
                0.5 * odd(i),
                [8., 7.4],
                [y, 3. + (2.4 * odd(i + 3)).floor()],
            );
        }
    }
    // Coffee bushes, all in lines, like they're waiting for a bus.
    for i in 0..s.steps(210, 130, 24) {
        let p = Vec2::new(
            -124. + 248. * (0.618 * i as f32).fract(),
            -4. + 112. * (i as f32 + 0.5) / s.steps(210, 130, 24) as f32,
        );
        let t = raw(p) / step;
        if on(p, half) && t.fract() < 0.6 && !(t.floor() as usize).is_multiple_of(3) {
            bush(s, p, high(p), 1.8 + 1. * odd(i), i);
        }
    }
    for i in 0..if now { 16 } else { 34 } {
        let p = Vec2::new(-80. + 160. * odd(i), 6. + 80. * odd(i + 50));
        if (raw(p) / step).fract() < 0.6 {
            crowd(s, 1, [p.x, p.y, 0.5, 0.5], high(p));
        }
    }
    let p = Vec2::new(22., top(22.) + 4.);
    bush(s, p, high(p), 27., 1);
}

/// Jabal Samhan. You're walking along and it's ordinary, and then there isn't any more of it, for a whole kilometre, downwards.
/// There's a leopard. You won't see it. It's seen you.
pub(super) fn samhan(s: &mut Site) {
    let half = [240., 210.];
    let brink = |x: f32| {
        12. + 26. * (0.014 * x).sin()
            + 12. * (0.041 * x + 1.).sin()
            + 6. * (0.11 * x).sin()
            + 3. * (0.27 * x + 2.).sin()
    };
    let high = |p: Vec2| {
        let side = ease(236., 190., p.x.abs()) * ease(-206., -168., p.y) * ease(206., 150., p.y);
        let out = p.y - brink(p.x);
        let rib = 9. * (0.09 * p.x).sin() * ease(10., 40., out) * ease(150., 60., out);
        LOW + side
            * (8.
                + 70. * ease(7., -1., out)
                + 46. * ease(21., 14., out)
                + 34. * ease(120., 12., out)
                + rib
                + 3. * slow(p, 0.05) * ease(0., -20., out))
    };
    ground(s, half, [176, 154], high, |p, y, steep| {
        let out = p.y - brink(p.x);
        let flat = mix([206, 182, 152], [176, 152, 126], 0.5 + 0.9 * slow(p, 0.04));
        let green = mix([112, 128, 82], [162, 146, 112], 0.5 + 0.9 * slow(p, 0.06));
        let c = mix(flat, green, ease(4., 30., out));
        let band = 0.5 + 0.5 * (0.24 * y).sin();
        let wall = mix([196, 172, 146], [152, 130, 114], band);
        mix(c, wall, ease(0.8, 1.7, steep))
    });
    // Dragon's-blood cousins and frankincense, and they all grow where you can't get at them.
    for i in 0..s.steps(120, 76, 20) {
        let x = -150. + 300. * (0.618 * i as f32).fract();
        let p = Vec2::new(x, brink(x) + 26. + 74. * odd(i));
        if on(p, half) {
            bush(s, p, high(p), 2.4 + 2. * odd(i), i);
        }
    }
    for i in 0..s.steps(40, 30, 10) {
        let p = Vec2::new(-150. + 300. * odd(i), -20. - 100. * odd(i + 60));
        if on(p, half) && p.y < brink(p.x) - 10. {
            thorn(s, p, high(p), 2.6 + 2. * odd(i));
        }
    }
    // The leopard. I said you wouldn't.
    let x = 34.;
    let p = Vec2::new(x, brink(x) - 7.);
    let y = high(p);
    s.boulder([186, 162, 134], p + Vec2::new(-1.6, 0.3), y, 0.9);
    beast(
        s,
        Beast {
            coat: [226, 192, 132],
            size: [1.2, 0.6, 0.34],
            horns: 0.,
        },
        p,
        0.4,
        y,
    );
    let ibex = Beast {
        coat: [166, 132, 98],
        size: [1.1, 0.85, 0.4],
        horns: 0.95,
    };
    for i in 0..9 {
        let x = -80. + 6. * i as f32;
        let p = Vec2::new(x, brink(x) - 9. - 12. * odd(i));
        beast(s, ibex, p, 6. * odd(i), high(p));
    }
    for i in 0..8 {
        let p = Vec2::new(-60. + 130. * odd(i), 40. + 50. * odd(i + 9));
        bird(
            s,
            [72, 62, 56],
            p,
            6. * odd(i),
            LOW + 120. + 16. * odd(i + 5),
            0.,
        );
    }
    let x = -10.;
    crowd(
        s,
        4,
        [x, brink(x) - 9., 5., 2.],
        high(Vec2::new(x, brink(x) - 9.)) + 0.1,
    );
    let p = Vec2::new(-46., -56.);
    bush(s, p, high(p), 9., 1);
}

/// Ali Sadr. It's a lake, but somebody put the hill down on it. I've taken the lid off so you can see. I'll put it back.
pub(super) fn alisadr(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 135.];
    let lane = |x: f32| 26. * (0.034 * x).sin() + 8. * (0.09 * x).sin() + 6.;
    let inside = |p: Vec2| {
        let w = 16. + 7. * (0.055 * p.x + 1.).sin() + 3. * (0.19 * p.x).sin();
        let side = (p.x - 24. - 9. * (0.08 * p.y).sin()).abs() - 9.
            + 30. * ease(-58., -74., p.y)
            + 30. * ease(0., 12., p.y);
        let room = ((p - Vec2::new(-52., lane(-52.))) / Vec2::new(1.3, 1.)).length() - 23.;
        ((p.y - lane(p.x)).abs() - w + 40. * ease(84., 104., p.x.abs()))
            .min(side)
            .min(room)
    };
    let high = |p: Vec2| {
        let r = (p / Vec2::from(half)).length();
        let hill = 5. + 24. * ease(0.96, 0.36, r) + 4. * slow(p, 0.05) * ease(0.9, 0.6, r);
        let e = inside(p) + 1.5 * (0.5 * p.x).sin() + 1.1 * (0.63 * p.y).sin();
        LOW + 1. + (hill - 1.) * ease(0., 6., e)
    };
    ground(s, half, [158, 142], high, |p, y, steep| {
        let hill = mix([186, 162, 116], [162, 150, 96], 0.5 + 0.9 * slow(p, 0.06));
        let band = 0.5 + 0.5 * (0.8 * y).sin();
        let wall = mix([226, 210, 190], [186, 160, 142], band);
        mix(
            mix([96, 116, 122], hill, ease(LOW + 2., LOW + 7., y)),
            wall,
            ease(0.8, 1.7, steep),
        )
    });
    // The water's so clear that I walked into it.
    let y = LOW + 2.4;
    let blue: Colour = [72, 142, 156];
    let n = s.steps(44, 30, 14);
    for i in 0..n {
        let x = |i: usize| -98. + 196. * i as f32 / n as f32;
        let (a, b) = (x(i), x(i + 1));
        let w = 30. + 24. * ease(34., 14., (0.5 * (a + b) + 52.).abs());
        s.girder(
            blue,
            w,
            Vec3::new(a, y, lane(a)),
            Vec3::new(b, y, lane(b)),
            [y - 2., y - 2.],
        );
    }
    s.block(blue, [25., -32., 34., 66.], y - 2., y - 0.03);
    // Some of it's still dripping. It's been dripping since before there was anybody to say so.
    for i in 0..s.steps(70, 50, 16) {
        let p = Vec2::new(
            -92. + 184. * (0.618 * i as f32).fract(),
            -62. + 110. * odd(i),
        );
        let e = inside(p);
        if e > -4.6 && e < -1. {
            let h = 4. + 10. * odd(i + 30);
            s.post(
                tone([236, 222, 204], (24. * odd(i)) as i32 - 16),
                p,
                &[(1.1, y - 2.), (0.5, y + 0.7 * h), (0., y + h)],
                7,
            );
        }
    }
    for (x, r) in [(-26., 2.6), (58., 2.2)] {
        let p = Vec2::new(x, lane(x) - 5.);
        s.post(
            [232, 216, 196],
            p,
            &[
                (r, y - 2.),
                (0.5 * r, y + 7.),
                (0.6 * r, y + 11.),
                (1.7 * r, y + 17.),
                (0., y + 18.5),
            ],
            9,
        );
    }
    if now {
        // One boat's got pedals, and it pulls the rest. The man on the pedals doesn't say much.
        for g in 0..3 {
            for k in 0..4 {
                let x = -66. + 52. * g as f32 + 4.4 * k as f32;
                let p = Vec2::new(x, lane(x) + 3.);
                let t = (lane(x + 1.) - lane(x - 1.)).atan2(2.);
                s.placed(p, t, |s| {
                    let c = [[226, 92, 72], [246, 196, 82], [92, 162, 96]][g];
                    s.taper(c, [0., 0., 3., 1.5], y - 0.1, y + 0.6, [3.5, 1.9]);
                });
                crowd(s, 3, [p.x, p.y, 1.8, 0.8], y + 0.3);
            }
        }
        for i in 0..s.steps(26, 18, 6) {
            let x = -84. + 6.6 * i as f32;
            let z = lane(x) + 9.;
            if inside(Vec2::new(x, z)) < -2. {
                s.post(
                    [[246, 196, 92], [126, 196, 206], [216, 126, 166]][i % 3],
                    Vec2::new(x, z),
                    &[(0.24, y - 1.), (0.3, y + 0.6), (0., y + 1.)],
                    7,
                );
            }
        }
        s.block(
            [176, 156, 132],
            [-94., lane(-94.) - 2., 12., 9.],
            y - 2.,
            y + 0.7,
        );
        crowd(s, 18, [-94., lane(-94.) - 2., 11., 8.], y + 0.7);
    } else {
        s.block(
            [176, 156, 132],
            [-94., lane(-94.) - 2., 12., 9.],
            y - 2.,
            y + 0.7,
        );
        crowd(s, 6, [-94., lane(-94.) - 2., 11., 8.], y + 0.7);
        s.post(
            [246, 166, 72],
            Vec2::new(-90., lane(-94.) + 1.),
            &[(0.6, y + 0.7), (0.4, y + 1.6), (0., y + 2.8)],
            7,
        );
    }
    for i in 0..s.steps(70, 44, 12) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::new(112., 100.)
            * (0.3 + 0.7 * (i as f32 / 70.).sqrt());
        if inside(p) > 9. && on(p, half) {
            bush(s, p, high(p), 1.4 + 1.2 * odd(i), i);
        }
    }
    let p = Vec2::new(-8., -52.);
    bush(s, p, high(p), 10., 1);
}

/// One mill: two walls with a gap for the wind, and a roundabout made of planks. The flour comes out downstairs.
fn mill(s: &mut Site, x: f32, y: f32, turn: f32) {
    let wood: Colour = [152, 122, 92];
    s.post(
        OAK,
        Vec2::new(x, 0.),
        &[(0.28, y + 5.), (0.22, y + 15.8)],
        6,
    );
    for k in 0..6 {
        s.placed(Vec2::new(x, 0.), turn + TAU * k as f32 / 6., |s| {
            for j in 0..if s.near() { 4 } else { 1 } {
                let w = if s.near() { 0.36 } else { 1.9 };
                let u = if s.near() {
                    0.75 + 0.48 * j as f32
                } else {
                    1.5
                };
                s.block(tone(wood, 7 * j - 9), [u, 0., w, 0.12], y + 7., y + 14.6);
            }
            for h in [7.4, 10.8, 14.1] {
                s.block(OAK, [1.2, 0.1, 2.3, 0.14], y + h, y + h + 0.2);
            }
        });
    }
}

/// Nashtifan. It means the place where the wind stings. Everybody else would've moved, and they built windmills.
pub(super) fn nashtifan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 110.];
    let high = |p: Vec2| {
        LOW + 3.
            + 6. * ease(0.72, 0.42, (p / Vec2::from(half)).length()) * ease(40., 18., p.y.abs())
    };
    ground(s, half, [110, 92], high, |p, _, steep| {
        let field = mix([142, 146, 86], dust(p), ease(-0.2, 0.3, slow(p, 0.045)));
        let c = mix(dust(p), field, ease(34., 52., p.y));
        mix(c, [186, 152, 114], ease(0.2, 0.5, steep))
    });
    let y = LOW + 9.;
    let c: Colour = [208, 170, 126];
    for row in 0..2 {
        let z = -11. + 24. * row as f32;
        let n = 9 - row;
        for i in 0..=n {
            let x = -28.8 + 6.4 * i as f32 + 3.2 * row as f32;
            let hurt = now && i % 5 == 3;
            s.taper(
                tone(c, (i as i32 * 5) % 13 - 6),
                [x, z, 1.5, 8.],
                y - 3.,
                y + if hurt { 12. } else { 16. },
                [1., 7.2],
            );
            if i == n {
                continue;
            }
            let x = x + 3.2;
            s.block(tone(c, -6), [x, z, 6.4, 8.4], y - 3., y + 4.9);
            door(s, [x, z + 4.25], y, [1.2, 2.2]);
            // A wall that's only there to squash the wind, so it comes through cross.
            s.block(tone(c, 5), [x - 1.5, z - 3.4, 2.4, 0.9], y + 4.8, y + 14.5);
            s.block(OAK, [x, z, 6.6, 0.4], y + 15.3, y + 15.8);
            if !(now && i % 4 == 2) {
                s.placed(Vec2::new(0., z), 0., |s| {
                    mill(s, x, y, 0.9 * odd(i + 9 * row))
                });
            }
        }
    }
    let y = LOW + 3.;
    for i in 0..30 {
        let x = -84. + 15. * (i % 12) as f32 + 3. * odd(i);
        let z = 46. + 14. * (i / 12) as f32;
        let z = if i % 2 == 0 { z } else { -z };
        let p = Vec2::new(x, z);
        if !on(p, half) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 10);
        s.block(c, [x, z, 10., 9.], y - 1., y + 3.6);
        for k in 0..2 {
            s.dome_on(tone(c, 6), [x - 2.5 + 5. * k as f32, z], y + 3.5, 2.4, 1.9);
        }
        door(s, [x, z + 4.55], y, [1.2, 2.2]);
    }
    for i in 0..10 {
        let p = Vec2::new(-26. + 6. * i as f32, 24. + 2. * odd(i));
        s.post(
            [226, 206, 166],
            p,
            &[(0.7, high(p)), (0.6, high(p) + 1.), (0., high(p) + 1.3)],
            7,
        );
    }
    let p = Vec2::new(0., 31.);
    crowd(
        s,
        if now { 9 } else { 20 },
        [p.x, p.y, 50., 2.],
        high(p) + 0.1,
    );
    for i in 0..if now { 6 } else { 16 } {
        beast(
            s,
            GOAT,
            Vec2::new(44. + 20. * odd(i), 30. * odd(i + 9)),
            6. * odd(i),
            high(Vec2::new(56., 15.)),
        );
    }
    for i in 0..s.steps(40, 28, 9) {
        let p = Vec2::new(-80. + 160. * odd(i), 40. + 36. * odd(i + 20));
        if on(p, half) {
            bush(s, p, high(p), 2.6 + 2. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-44., 3.), high(Vec2::new(-44., 3.)), 22., 1);
}
