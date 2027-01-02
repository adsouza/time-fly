//! Low places and high places. Jordan's got the lowest place there is. I went down to see if there was anything on it.
use super::*;

/// A goat with big horns.
const IBEX: Beast = Beast {
    coat: [176, 136, 98],
    size: [1.2, 0.9, 0.42],
    horns: 0.9,
};

/// Lot's cave. It's a hole in a hill, and they built a church on the front of it, like a hat.
pub(super) fn lot(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 110.];
    let shelf = |p: Vec2| ease(30., 24., p.x.abs()) * ease(-22., -17., p.y) * ease(19., 13., p.y);
    let high = move |p: Vec2| {
        let side = ease(96., 72., p.x.abs()) * ease(106., 78., p.y);
        let slope = 30. + 0.52 * -p.y + 3. * slow(p, 0.045);
        let k = shelf(p);
        LOW + (side * ease(-106., -70., p.y) * (slope.max(1.) * (1. - k) + 29. * k)).max(0.)
    };
    ground(s, half, [110, 120], high, |p, _, _| {
        if shelf(p) > 0.8 {
            return [222, 202, 172];
        }
        mix([206, 166, 132], [172, 132, 106], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 29.;
    let c: Colour = [216, 196, 162];
    // The cave.
    let r = [
        (-3.4, 0.),
        (-3., 3.),
        (-1., 4.6),
        (1.6, 4.2),
        (3.2, 2.6),
        (3.6, 0.),
    ]
    .map(Vec2::from);
    s.block([176, 142, 116], [-8., -18.5, 12., 5.], y - 1., y + 7.);
    s.relief(SHADE, Vec3::new(-8., y, -15.96), Vec2::Y, &r, 0.1);
    for z in [-9., -1.4] {
        columns::row(
            s,
            tone(c, 9),
            [Vec2::new(-12., z), Vec2::new(10., z)],
            6,
            [y + 0.6, 4.4],
            0.32,
            !now,
        );
    }
    s.block([226, 208, 176], [-1., -5., 32., 19.], y - 2., y + 0.64);
    for (x, l) in [(-5., 2.), (-1., 2.), (3., 2.), (-9., 2.), (7., 2.)] {
        s.block([172, 92, 76], [x, -5.2, l, 2.], y + 0.6, y + 0.68);
    }
    for z in [-11., -5.2, 0.6] {
        let p = Vec2::new(15., z);
        s.ring(c, p, [1.7, 2.7], y - 1., y + if now { 2. } else { 5.6 });
    }
    if now {
        for (x, z, l, w) in [(-1., 4.4, 32., 1.2), (-17., -5., 1.2, 19.)] {
            s.broken(c, [x, z, l, w], y - 1., 2.);
        }
        // A roof somebody's put on, so the floor doesn't get rained on. It hardly ever rains.
        for x in [-18., 0., 18.] {
            for z in [-15., 7.] {
                s.beam(
                    [122, 126, 132],
                    Vec3::new(x, y - 0.5, z),
                    Vec3::new(x, y + 9., z),
                    0.36,
                );
            }
        }
        s.block([222, 224, 222], [0., -4., 40., 26.], y + 8.9, y + 9.4);
    } else {
        for (x, z, l, w) in [
            (-1., 4.4, 32., 1.2),
            (-17., -5., 1.2, 19.),
            (-1., -14.4, 20., 1.2),
        ] {
            s.block(c, [x, z, l, w], y - 1., y + 5.6);
        }
        s.ridged([190, 114, 82], [-1., -5.2, 34., 8.6], y + 6.6, 2.4);
        for z in [-11.6, 1.4] {
            s.block([176, 104, 76], [-1., z, 34., 6.], y + 5.5, y + 6.);
        }
        s.light(
            SHADE,
            Vec3::new(-17.64, y, -5.2),
            -Vec2::X,
            [2., 3.2],
            false,
        );
    }
    // Where the water went, and where the visitors went.
    s.block(c, [24., 6., 9., 8.], y - 7., y - 1.4);
    s.block(
        if now { [176, 152, 122] } else { [92, 142, 146] },
        [24., 6., 7.4, 6.4],
        y - 1.5,
        y - 1.3,
    );
    for i in 0..4 {
        let x = -24. - 7. * (i % 2) as f32;
        let z = -6. + 9. * (i / 2) as f32;
        let h = if now { 0.9 } else { 3.6 };
        s.block(tone(c, -7), [x, z, 6.6, 8.], y - 6., y + h);
    }
    let n = s.steps(54, 30, 12);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let p = Vec2::new(8. * (9. * t).sin() - 4., 12. + 58. * t);
        s.block(
            tone(c, (i as i32 % 3) * 5 - 5),
            [p.x, p.y, 3., 60. / n as f32],
            high(p) - 1.5,
            high(p) + 0.3,
        );
    }
    crowd(s, if now { 5 } else { 12 }, [-2., 9., 24., 4.], y);
    for i in 0..s.steps(30, 20, 8) {
        let p = Vec2::new(-66. + 132. * odd(i + 20), -60. + 124. * odd(i + 120));
        if shelf(p) < 0.1 && p.x.abs() > 14. {
            thorn(s, p, high(p), 2.4 + 1.4 * odd(i));
        }
    }
    let p = Vec2::new(-30., -58.);
    bush(s, p, high(p), 9., 1);
}

/// Dana. The village is on the edge, and after the edge there's nothing for a mile, and then there's Dana again, only
/// it's a desert.
pub(super) fn dana(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 240.];
    let gap = |p: Vec2| (p.x - 20. * (0.02 * p.y).sin()).abs() - 20. - 0.3 * (p.y + 10.);
    let high = move |p: Vec2| {
        let side = ease(226., 186., p.x.abs()) * ease(-236., -196., p.y) * ease(236., 212., p.y);
        let cut = ease(10., 40., p.y) * ease(26., -12., gap(p) + 9. * slow(p, 0.03));
        let back = 26. * ease(-90., -180., p.y);
        LOW + side
            * (74. + back - 72. * cut
                + 2. * slow(p, 0.03) * ease(40., 70., (p - Vec2::new(0., -20.)).length()))
    };
    ground(s, half, [140, 146], high, |p, y, steep| {
        if steep > 0.7 {
            let red = mix([176, 112, 86], [206, 146, 108], ease(20., 44., y));
            return mix(red, [226, 200, 164], ease(48., 62., y + 5. * slow(p, 0.03)));
        }
        if y < LOW + 22. {
            return [206, 176, 136];
        }
        if p.y > -92. && p.y < -44. {
            let strip = (0.16 * p.y).sin() > 0.;
            return if strip {
                [112, 146, 76]
            } else {
                [136, 152, 86]
            };
        }
        mix([196, 172, 136], [146, 150, 96], 0.5 + 0.9 * slow(p, 0.03))
    });
    let c: Colour = [206, 184, 150];
    for i in 0..38 {
        let col = (i % 10) as f32;
        let p = Vec2::new(
            -56. + 12. * col + 3. * odd(i),
            -32. + 10.6 * (i / 10) as f32 + 2. * odd(i + 60),
        );
        if p.y > 6. {
            continue;
        }
        let y = high(p);
        let left = now && i % 4 == 1;
        let h = if left { 1.6 } else { 3.4 + odd(i) };
        let tint = tone(c, (i as i32 * 7) % 17 - 8);
        s.block(tint, [p.x, p.y, 9.6 + 2. * odd(i + 4), 8.6], y - 4., y + h);
        if left {
            continue;
        }
        s.block(
            [186, 162, 126],
            [p.x, p.y, 8.6, 7.4],
            y + h - 0.1,
            y + h + 0.1,
        );
        s.light(
            SHADE,
            Vec3::new(p.x - 2., y, p.y + 4.34),
            Vec2::Y,
            [1.3, 2.2],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(p.x + 2., y + 1., p.y + 4.34),
            Vec2::Y,
            [0.8, 1.1],
            false,
        );
    }
    let edge = Vec2::new(30., 2.);
    folk(
        s,
        &[
            (edge.x, edge.y),
            (edge.x + 2., edge.y),
            (-20., 1.),
            (-44., 0.),
        ],
        high(edge),
    );
    for i in 0..9 {
        let p = Vec2::new(70. + 11. * i as f32, 16. + 9. * odd(i));
        beast(s, IBEX, p, 6. * odd(i), high(p));
    }
    for i in 0..if now { 5 } else { 9 } {
        let a = 0.7 * i as f32;
        s.placed(Vec2::new(40. * a.sin(), 70. + 34. * a.cos()), a, |s| {
            // Vultures. They go round and round. They say they're not waiting for anything.
            let y = LOW + 84. + 4. * odd(i);
            s.girder(
                [112, 86, 66],
                0.9,
                Vec3::new(-1.5, y + 0.3, 0.),
                Vec3::new(1.5, y + 0.3, 0.),
                [y + 0.2; 2],
            );
            s.beam(
                [226, 212, 186],
                Vec3::new(0., y + 0.2, -0.6),
                Vec3::new(0., y + 0.2, 0.8),
                0.3,
            );
        });
    }
    for i in 0..s.steps(150, 90, 30) {
        let p = Vec2::new(-180. + 360. * odd(i + 20), -180. + 150. * odd(i + 320));
        if p.y > -42. && p.x.abs() < 74. {
            continue;
        }
        bush(s, p, high(p), 4. + 2.6 * odd(i), i);
    }
    let p = Vec2::new(0., -168.);
    bush(s, p, high(p), 13., 1);
}

/// The Mujib. It's a crack with a river in. You walk up the river. There isn't anywhere else to put your feet.
pub(super) fn mujib(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [260., 170.];
    let mid = |x: f32| 16. * (0.021 * x).sin() + 7. * (0.06 * x).sin();
    let wall = move |p: Vec2| {
        (p.y - mid(p.x)).abs() - 9. - 6. * ease(-40., -110., p.x) - 2.4 * (0.14 * p.x).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(256., 214., p.x) * ease(166., 130., p.y.abs());
        let land = ease(-116., -64., p.x + 12. * slow(p, 0.05));
        let top = 84. + 12. * slow(p, 0.03);
        let bed = 1.1 * ease(-150., -110., p.x);
        let cliff = top * land * (0.86 * ease(0., 7., wall(p)) + 0.14 * ease(7., 60., wall(p)));
        LOW + side * (cliff + if wall(p) < 0. { 0. } else { bed })
    };
    ground(s, half, [168, 112], high, |p, y, steep| {
        if y < LOW + 0.3 {
            return if p.x < -120. {
                mix([96, 156, 172], [56, 116, 146], ease(-140., -220., p.x))
            } else {
                mix([132, 172, 166], [106, 146, 146], 0.5 + 0.8 * slow(p, 0.06))
            };
        }
        if steep > 0.9 {
            let dark = mix(
                [136, 78, 66],
                [196, 112, 84],
                ease(4., 46., y + 9. * slow(p, 0.05)),
            );
            return mix(
                dark,
                [222, 156, 118],
                ease(54., 78., y + 9. * slow(p, 0.04)),
            );
        }
        if p.x < -100. && y < LOW + 5. {
            return [232, 224, 206];
        }
        mix([196, 146, 112], [166, 120, 92], 0.5 + 0.8 * slow(p, 0.03))
    });
    for i in 0..s.steps(46, 30, 8) {
        let x = -110. + 330. * odd(i + 20);
        let p = Vec2::new(x, mid(x) + 12. * (odd(i + 90) - 0.5));
        s.boulder(
            tone([176, 122, 96], (24. * odd(i)) as i32 - 12),
            p,
            LOW - 0.5,
            0.9 + 1.1 * odd(i + 5),
        );
    }
    if now {
        for i in 0..11 {
            let x = -96. + 14. * i as f32;
            folk(
                s,
                &[(x, mid(x) + 2. * odd(i)), (x + 1.5, mid(x) - 1.)],
                LOW - 0.5,
            );
        }
    } else {
        folk(s, &[(-98., 2.), (-96., 3.)], LOW - 0.3);
    }
    for i in 0..if now { 5 } else { 9 } {
        let p = Vec2::new(
            10. + 15. * i as f32,
            mid(10. + 15. * i as f32) + if i % 2 == 0 { 46. } else { -44. },
        );
        beast(s, IBEX, p, 6. * odd(i), high(p));
    }
    for i in 0..s.steps(24, 16, 6) {
        let x = -118. + 24. * odd(i);
        let p = Vec2::new(
            x,
            mid(x) + if i % 2 == 0 { 24. } else { -24. } + 9. * odd(i + 50),
        );
        palm(s, p, high(p), 4. + 2. * odd(i));
    }
    let p = Vec2::new(150., -96.);
    bush(s, p, high(p), 12., 1);
}

/// A water buffalo.
const BUFFALO: Beast = Beast {
    coat: [72, 66, 66],
    size: [2.2, 1.3, 0.8],
    horns: 0.5,
};

/// Azraq. It means blue. It was the only water for miles, so every bird going anywhere came here for its dinner. Then the
/// town wanted a drink as well.
pub(super) fn azraq(s: &mut Site) {
    let wet = match s.phase {
        Some("old") => 1.,
        Some("dry") => 0.,
        _ => 0.42,
    };
    let half = [250., 210.];
    let pool = move |p: Vec2| {
        let d = (p / Vec2::new(170., 126.)).length() + 0.24 * slow(p, 0.024) + 0.1 * slow(p, 0.07);
        d - 1.02 * wet
    };
    let high = move |p: Vec2| {
        let side = ease(246., 206., p.x.abs()) * ease(206., 170., p.y.abs());
        LOW + side * (1.3 * ease(0., 0.07, pool(p)) + 1.1 * ease(0.2, 0.6, pool(p)))
    };
    ground(s, half, [136, 116], high, |p, _, _| {
        let d = pool(p);
        if wet > 0. && d < 0. {
            return mix([76, 142, 172], [112, 166, 166], ease(-0.3, 0., d));
        }
        let mud = mix([196, 176, 146], [226, 214, 192], 0.5 + 0.9 * slow(p, 0.05));
        if wet < 0.1 {
            return mix(
                mud,
                [156, 136, 106],
                ease(0.9, 0.4, (p / Vec2::new(170., 126.)).length()),
            );
        }
        mix([122, 148, 76], mud, ease(0.1, 0.34, d))
    });
    let n = s.steps(520, 260, 60);
    for i in 0..n {
        // Reeds. They all lean the same way, and then they all lean the other way.
        let p =
            Vec2::from_angle(2.4 * i as f32) * (i as f32 / n as f32).sqrt() * Vec2::new(184., 140.);
        let d = pool(p);
        if wet < 0.1 || !(-0.1..0.16).contains(&d) {
            continue;
        }
        let y = high(p) - 0.2;
        let c = tone([142, 156, 82], (30. * odd(i)) as i32 - 15);
        let h = 2.4 + 1.2 * odd(i + 4);
        for k in 0..3 {
            let u = p + Vec2::from_angle(2.1 * k as f32 + 6. * odd(i)) * 0.5;
            s.taper(
                tone(c, 7 * k),
                [u.x, u.y, 0.7, 0.4],
                y,
                y + h * (1. - 0.16 * k as f32),
                [0.12, 0.1],
            );
        }
    }
    let birds = (340. * wet * wet) as usize;
    for i in 0..birds {
        let p = Vec2::from_angle(2.4 * i as f32)
            * (i as f32 / birds as f32).sqrt()
            * Vec2::new(150., 110.);
        if pool(p) > -0.04 {
            continue;
        }
        let c: Colour = [[236, 234, 228], [96, 86, 82], [186, 156, 126]][i % 3];
        if s.full() {
            s.boulder(c, p, LOW - 0.14, 0.34 + 0.1 * odd(i));
        } else if s.near() && i % 3 == 0 {
            bird(s, c, p, 6. * odd(i), LOW - 0.1, 0.6);
        }
    }
    if wet > 0. {
        for i in 0..if wet > 0.9 { 16 } else { 7 } {
            let p = Vec2::from_angle(0.5 + 0.12 * i as f32)
                * Vec2::new(170., 126.)
                * (wet * 0.92)
                * (0.9 + 0.2 * odd(i));
            beast(s, BUFFALO, p, 6. * odd(i), high(p));
        }
    } else {
        for i in 0..9 {
            // A boat. It's waiting.
            let p = Vec2::new(-30. + 4. * i as f32, 20. + 3. * (1.3 * i as f32).sin());
            if i % 4 == 0 {
                s.placed(p, 0.4 * i as f32, |s| {
                    s.taper(
                        OAK,
                        [0., 0., 3.6, 0.9],
                        high(p) - 0.1,
                        high(p) + 0.62,
                        [4.4, 1.3],
                    );
                });
            }
        }
        crowd(s, 3, [0., 10., 20., 10.], high(Vec2::new(0., 10.)));
    }
    if s.phase == Some("now") {
        // A path on legs, and a hut with a slot, for looking at birds without them looking at you.
        for i in 0..14 {
            let a = Vec3::new(
                -96. + 5. * i as f32,
                LOW + 1.9,
                10. + 3. * (0.5 * i as f32).sin(),
            );
            let b = Vec3::new(
                -91. + 5. * i as f32,
                LOW + 1.9,
                10. + 3. * (0.5 * (i + 1) as f32).sin(),
            );
            s.girder([172, 142, 106], 1.6, a, b, [LOW + 1.7; 2]);
            s.block(OAK, [a.x, a.z, 0.2, 1.4], LOW - 0.5, LOW + 1.75);
        }
        s.block([156, 126, 92], [-22., 11., 5., 5.], LOW + 1.6, LOW + 4.6);
        s.patch(
            SHADE,
            Vec3::new(-19.46, LOW + 3.1, 11.),
            Vec2::X,
            [-2., 2.],
            [0., 0.5],
        );
        crowd(s, 4, [-70., 11., 30., 1.], LOW + 1.9);
    }
    for i in 0..s.steps(46, 30, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(196., 158.) * (0.96 + 0.06 * odd(i));
        palm(s, p, high(p), if wet > 0. { 6. } else { 4.6 } + 3. * odd(i));
    }
    let p = Vec2::new(-176., -96.);
    bush(s, p, high(p), 13., 1);
}

/// The black desert. It's all stones, and if you turn one over somebody's written on it. It mostly says, I was here, and
/// I miss my friend, and I had some goats.
pub(super) fn harra(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 130.];
    let high = move |p: Vec2| {
        let side = ease(146., 108., p.x.abs()) * ease(126., 92., p.y.abs());
        LOW + side
            * (3. + 7. * ease(52., 8., (p - Vec2::new(-30., -30.)).length()) + 0.9 * slow(p, 0.04))
    };
    let track = |p: Vec2| (p.y - 44. - 10. * (0.03 * p.x).sin()).abs();
    ground(s, half, [100, 90], high, |p, _, _| {
        let sand = mix([222, 200, 162], [202, 176, 136], 0.5 + 0.8 * slow(p, 0.05));
        let black = mix([106, 94, 88], [136, 118, 102], 0.5 + 0.9 * slow(p, 0.04));
        mix(sand, black, ease(5., 14., track(p)))
    });
    for i in 0..s.steps(620, 230, 50) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * (i as f32 / s.steps(620, 230, 50) as f32).sqrt()
            * Vec2::new(128., 108.);
        if track(p) < 10. {
            continue;
        }
        let c = tone([62, 56, 58], (22. * odd(i)) as i32 - 8);
        let r = 0.5 + 0.9 * odd(i + 7) * odd(i + 70);
        let y = high(p) - 0.4 * r;
        if s.full() && i % 4 == 0 {
            s.boulder(c, p, y, r);
        } else {
            s.taper(
                c,
                [p.x, p.y, 2. * r, 1.6 * r],
                y,
                y + 1.3 * r + 0.3,
                [1.1 * r, 0.9 * r],
            );
        }
    }
    // A heap for somebody who died. They all put one on, and everybody who went past put one on.
    let p = Vec2::new(-30., -30.);
    let y = high(p);
    s.post(
        [72, 66, 68],
        p,
        &[(8., y - 1.), (6.4, y + 2.), (3.4, y + 3.8), (0., y + 4.8)],
        12,
    );
    for i in 0..5 {
        let p = Vec2::new(-24. + 13. * i as f32, 24. + 5. * odd(i));
        let y = high(p);
        s.placed(p, 0.3 * odd(i) - 0.15, |s| {
            let pale: Colour = [206, 172, 132];
            s.taper(
                [70, 62, 64],
                [0., 0., 4.4, 2.4],
                y - 0.5,
                y + 2.9,
                [3.8, 1.3],
            );
            let at = |x: f32, h: f32| Vec3::new(x, y + h, 1.24 - 0.16 * h);
            for k in 0..3 {
                // Letters. They go round corners.
                for j in 0..7 {
                    let x = -1.5 + 0.42 * j as f32;
                    let h = 0.5 + 0.36 * k as f32;
                    let q = at(x + 0.24 * (odd(i + 7 * k + j) - 0.3), h + 0.24);
                    if s.near() {
                        s.rod(pale, at(x, h), q, 0.05);
                    }
                }
            }
            // And a camel, because of the camel.
            for (a, b) in [
                ((-0.9, 2.), (0.5, 2.)),
                ((-0.7, 2.), (-0.7, 1.6)),
                ((0.3, 2.), (0.3, 1.6)),
                ((-0.4, 2.3), (0., 2.3)),
                ((0.5, 2.), (0.9, 2.5)),
                ((0.9, 2.5), (1.2, 2.46)),
            ] {
                s.rod(pale, at(a.0, a.1), at(b.0, b.1), 0.07);
            }
        });
    }
    if now {
        folk(
            s,
            &[(-20., 30.), (-18.6, 30.), (8., 33.)],
            high(Vec2::new(-18., 30.)),
        );
        let p = Vec2::new(40., 44.);
        tent(s, [226, 222, 206], p, high(p));
    } else {
        folk(
            s,
            &[(-21., 29.), (-8., 30.), (6., 32.), (22., 33.)],
            high(Vec2::new(0., 30.)),
        );
        for i in 0..12 {
            let p = Vec2::new(-60. + 9. * i as f32, 46. + 7. * odd(i));
            if i % 3 == 0 {
                camel(s, p, 6. * odd(i), high(p));
            } else {
                beast(
                    s,
                    Beast {
                        coat: [66, 56, 52],
                        size: [0.9, 0.6, 0.34],
                        horns: 0.3,
                    },
                    p,
                    6. * odd(i),
                    high(p),
                );
            }
        }
        for x in [52., 66.] {
            let p = Vec2::new(x, 40.);
            tent(s, [62, 54, 52], p, high(p));
        }
    }
    let p = Vec2::new(74., 34.);
    thorn(s, p, high(p), 5.);
    bush(s, Vec2::new(-84., 40.), LOW + 3., 12.6, 1);
}
