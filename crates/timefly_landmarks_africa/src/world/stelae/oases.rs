//! Out in the sand: a voice, a town made of salt, and a crocodile's house.
use super::*;

/// The Oracle at Siwa, on its rock. The way up is from `+z`, and the temple's at the back on the left.
pub(super) fn oracle(s: &mut Site) {
    let phase = s.phase.unwrap_or("empty");
    let edge = |p: Vec2| (p / Vec2::new(59., 41.)).length() + 0.07 * slow(p, 0.09);
    let path = |p: Vec2| (p.x - 12.).abs() < 5. && p.y > 12.;
    let high = |p: Vec2| {
        let rock = 21. * ease(1.02, 0.86, edge(p));
        let way = 21. * ease(62., 14., p.y) * ease(7., 3.5, (p.x - 12.).abs());
        LOW + if path(p) { way.max(0.) } else { rock } + 0.35 * slow(p, 0.13)
    };
    ground(s, [124., 104.], [124, 104], high, |p, _, steep| {
        if steep > 0.4 {
            return mix([196, 166, 122], [162, 132, 96], 0.5 + slow(p, 0.3));
        }
        if edge(p) > 1.25 && !path(p) {
            mix([126, 142, 82], SAND, 0.4 + 0.6 * slow(p, 0.05))
        } else {
            sandy(p)
        }
    });
    for i in 0..s.steps(90, 56, 22) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(96., 80.) * (0.62 + 0.38 * odd(i + 100));
        if edge(p) > 1.22
            && !(p.x - 12.).abs().lt(&9.)
            && (p / Vec2::new(124., 104.)).length() < 0.77
        {
            palm(s, p, high(p), 7. + 5. * odd(i + 200));
        }
    }
    let y = LOW + 21.;
    temple(s, y, phase == "empty");
    match phase {
        "houses" | "empty" => {
            s.post(
                MUD,
                Vec2::new(22., 24.),
                &[
                    (2.4, y - 1.),
                    (1.3, y + 12.),
                    (1.5, y + 12.3),
                    (0., y + 13.4),
                ],
                10,
            );
            for i in 0..s.steps(46, 34, 16) {
                let p = Vec2::new(-46. + 92. * odd(i + 5), -32. + 62. * odd(i + 305));
                let clear = (p.x + 26.).abs() < 13. && p.y < 22. && p.y > -36.
                    || (p.x - 12.).abs() < 6. && p.y > 4.;
                if edge(p) > 0.78 || clear || p.distance(Vec2::new(22., 24.)) < 5. {
                    continue;
                }
                let at = [p.x, p.y, 5. + 3. * odd(i + 9), 5. + 2. * odd(i + 19)];
                if phase == "houses" {
                    s.block(
                        tone(MUD, (20. * odd(i)) as i32 - 8),
                        at,
                        y - 0.6,
                        y + 3.4 + 4. * odd(i + 29),
                    );
                } else {
                    s.rooms_left(MUD, at, [1, 1], 0.5, [y - 0.3, 1.5]);
                }
            }
            folk(
                s,
                &[(12., 30.), (13., 22.), (4., 8.)],
                high(Vec2::new(12., 26.)),
            );
        }
        "alexander" => {
            // He's gone in on his own. Everybody else is pretending they don't want to know.
            let all = (0..14)
                .map(|i| (-32. + 1.7 * (i % 7) as f32, 21. + 1.5 * (i / 7) as f32))
                .collect::<Vec<_>>();
            folk(s, &all, y);
            for i in 0..5 {
                let p = Vec2::new(4. + 5. * i as f32, 74.);
                beast(
                    s,
                    Beast {
                        coat: [112, 82, 62],
                        size: [2., 1.5, 0.6],
                        horns: 0.,
                    },
                    p,
                    1.6,
                    high(p),
                );
            }
            s.rod(
                OAK,
                Vec3::new(-35., y - 0.4, 24.),
                Vec3::new(-35., 32.4, 24.),
                0.12,
            );
            s.block([172, 62, 56], [-34., 24., 1.9, 0.12], 30.8, 32.2);
            // Two ravens. They know the way.
            for (x, z) in [(-22., 14.), (-20.6, 14.8)] {
                bird(s, [38, 38, 44], Vec2::new(x, z), 2., y + 10., 0.);
            }
        }
        _ => folk(s, &[(-24., 20.), (-27., 21.), (12., 34.)], y),
    }
}

/// The god's house: a yard, a hall, and a very small room at the back with a gap over the ceiling for the voice.
fn temple(s: &mut Site, y: f32, worn: bool) {
    let c: Colour = if worn {
        [206, 176, 130]
    } else {
        [226, 202, 158]
    };
    let x = -26.;
    let top = if worn { 6.6 } else { 8. };
    for side in [-1., 1.] {
        s.block(c, [x + 6.4 * side, -20., 1.4, 24.], y - 1., y + top);
        s.block(c, [x + 4.2 * side, -8.4, 5.8, 1.3], y - 1., y + top);
        s.block(c, [x + 4.2 * side, -17., 5.8, 1.], y - 1., y + top);
    }
    s.block(c, [x, -8.4, 2.8, 1.3], y + 4.2, y + top);
    s.block(c, [x, -17., 2.8, 1.], y + 3.8, y + top);
    s.block(c, [x, -31.4, 14., 1.3], y - 1., y + top);
    s.block(tone(c, 8), [x, -7.8, 14.4, 0.5], y + top, y + top + 0.5);
    if worn {
        s.broken(c, [x + 7., 4., 1.1, 22.], y - 0.3, 1.3);
        s.broken(c, [x - 7., 4., 1.1, 22.], y - 0.3, 1.1);
        return;
    }
    s.block(c, [x, -24.5, 12., 13.], y + 6., y + 6.6);
    s.block(c, [x, -12.7, 12., 7.6], y + 6., y + 6.6);
    for side in [-1., 1.] {
        s.block(c, [x + 7., 4. * 1., 1., 24.], y - 0.6, y + 3.2);
        s.block(c, [x - 7., 4., 1., 24.], y - 0.6, y + 3.2);
        s.block(c, [x + 4.5 * side, 16., 5., 1.2], y - 0.6, y + 5.);
    }
    s.block(c, [x, 16., 4.2, 1.2], y + 3.9, y + 5.);
}

/// Shali: a town made out of salt, going up. And then it rained.
pub(super) fn shali(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let q = |p: Vec2| (p / Vec2::new(74., 58.)).length() + 0.06 * slow(p, 0.07);
    let high = |p: Vec2| {
        LOW + 17. * ease(1., 0.18, q(p)) + 7. * ease(0.34, 0.1, q(p)) + 0.3 * slow(p, 0.15)
    };
    ground(s, [118., 98.], [92, 76], high, |p, _, _| sandy(p));
    let salt = |i: usize| tone([196, 166, 126], (30. * odd(i)) as i32 - 18);
    let n = s.steps(250, 170, 70);
    for i in 0..n {
        let r = (i as f32 + 0.5) / n as f32;
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(66., 51.) * r.sqrt();
        let (y, w) = (high(p), 5.2 + 2.2 * odd(i + 400));
        let wide = [p.x, p.y, w * (1. + 70. / n as f32 * 0.35), w];
        let tall = 5.5 + 5.5 * odd(i + 800);
        let down = phase != "whole" && odd(i + 1200) < 0.8;
        if !down {
            let c = salt(i);
            s.taper(c, wide, y - 3., y + tall, [wide[2] * 0.9, wide[3] * 0.9]);
            if s.near() {
                for k in 0..(tall / 2.6) as usize {
                    let at = Vec3::new(p.x, y + 1.4 + 2.5 * k as f32, p.y + 0.47 * w);
                    pane(s, DARK_DOOR, at, Vec2::Y, [0.5, 0.55]);
                }
            }
        } else if odd(i + 1600) < 0.62 {
            // It's gone soft. That's what happens if you build your house out of salt.
            let c = tone(salt(i), 8);
            let [a, b] = [0.5 + 0.3 * odd(i + 2000), 0.35 + 0.5 * odd(i + 2400)];
            s.taper(
                c,
                wide,
                y - 3.,
                y + b * tall,
                [wide[2] * 0.5 * a, wide[3] * 0.72 * a],
            );
            s.block(
                c,
                [p.x + 0.4 * w, p.y, 0.8, 0.8 * w],
                y - 3.,
                y + 0.8 * tall,
            );
        } else {
            s.boulder(salt(i), p, y - 1.1, 2.3);
        }
    }
    let p = Vec2::new(-20., 20.);
    let y = high(p);
    s.post(
        [206, 178, 138],
        p,
        &[
            (3.4, y - 3.),
            (1.7, y + 16.5),
            (1.1, y + 18.5),
            (0., y + 19.),
        ],
        10,
    );
    if phase == "mended" {
        for (x, z) in [(10., 57.), (-12., 60.), (30., 52.)] {
            let p = Vec2::new(x, z);
            s.block(
                [216, 190, 150],
                [x, z, 11., 7.],
                high(p) - 2.,
                high(p) + 4.6,
            );
            s.block(OAK, [x, z + 3.9, 11., 0.8], high(p) + 2.9, high(p) + 3.1);
            pane(
                s,
                [72, 112, 142],
                Vec3::new(x, high(p), z + 3.5),
                Vec2::Y,
                [1.4, 2.2],
            );
        }
    }
    for i in 0..s.steps(16, 11, 6) {
        let v = Vec2::from_angle(TAU * i as f32 / 16. + 0.2) * Vec2::new(86., 71.);
        palm(s, v, high(v), 7. + 4. * odd(i));
    }
    folk(
        s,
        &[(3., 66.), (5., 67.), (-20., 66.), (22., 64.)],
        LOW + 0.2,
    );
}

/// Qasr Qarun: a plain stone box for a crocodile. The door looks along `+x`, to the winter sunrise.
pub(super) fn qarun(s: &mut Site) {
    let phase = s.phase.unwrap_or("solstice");
    ground(
        s,
        [94., 76.],
        [64, 52],
        |p| LOW + 0.2 + 0.3 * slow(p, 0.07),
        |p, _, _| sandy(p),
    );
    let y = LOW + 0.3;
    let c: Colour = if phase == "sobek" {
        [226, 204, 160]
    } else {
        [206, 178, 130]
    };
    let (l, w, h) = (28., 19., 11.5);
    // Walls, lean in a bit. Inside there are fourteen small rooms, and every one of them's the wrong one.
    for side in [-1., 1.] {
        s.taper(
            c,
            [0., side * (0.5 * w - 0.9), l, 1.8],
            y - 0.3,
            y + h,
            [l - 0.5, 1.4],
        );
        s.block(
            c,
            [0.5 * l - 0.9, side * 5.9, 1.8, w - 13.6],
            y - 0.3,
            y + h,
        );
    }
    s.block(c, [-0.5 * l + 0.9, 0., 1.8, w - 1.8], y - 0.3, y + h);
    s.block(c, [0.5 * l - 0.9, 0., 1.8, 7.], y + 4.4, y + h);
    for z in [-2.6, 2.6] {
        s.block(c, [0.5 * l - 0.9, z, 1.8, 1.9], y - 0.3, y + 4.4);
    }
    for x in [6., -2., -9.] {
        for side in [-1., 1.] {
            s.block(tone(c, -10), [x, side * 4.9, 1., 6.4], y - 0.3, y + 6.);
        }
        s.block(tone(c, -10), [x, 0., 1., 3.4], y + 3.6, y + 6.);
    }
    s.block(c, [0., 0., l - 2., w - 2.], y + 6., y + 6.6);
    s.block(
        tone(c, 10),
        [0., 0., l + 0.3, w + 0.3],
        y + h - 0.9,
        y + h - 0.4,
    );
    s.block(tone(c, -6), [-7., 0., 12., w - 2.], y + 6.6, y + h - 1.5);
    s.block(
        tone(c, -14),
        [0.5 * l + 1.6, 0., 3.4, 4.4],
        y - 0.3,
        y + 0.35,
    );
    // The sun over the door, with wings on, in case it's late.
    s.beam(
        [196, 142, 62],
        Vec3::new(0.5 * l, y + 5.5, 0.),
        Vec3::new(0.5 * l + 0.16, y + 5.5, 0.),
        0.5,
    );
    for z in [-1.5, 1.5] {
        s.block(
            [196, 142, 62],
            [0.5 * l + 0.06, z, 0.14, 2.],
            y + 5.3,
            y + 5.7,
        );
    }
    if phase == "sobek" {
        for i in 0..s.steps(40, 28, 14) {
            let p = Vec2::new(-62. + 124. * odd(i), -50. + 100. * odd(i + 70));
            let near_it = p.x.abs() < 23. && p.y.abs() < 18. || p.x > 0. && p.y.abs() < 8.;
            if (p / Vec2::new(94., 76.)).length() < 0.74 && !near_it {
                let tall = 3. + 3. * odd(i + 9);
                s.block(
                    tone(MUD, (22. * odd(i + 2)) as i32 - 10),
                    [p.x, p.y, 7., 6.],
                    y - 0.5,
                    y + tall,
                );
            }
        }
        // He's got his own couch, and an earring, and he comes out for the good days.
        s.block([196, 142, 62], [24., 0., 4.4, 1.3], y + 0.9, y + 1.1);
        croc(s, Vec2::new(24., 0.), 0., y + 1.15);
        folk(
            s,
            &[
                (22.4, 1.1),
                (22.4, -1.1),
                (25.8, 1.1),
                (25.8, -1.1),
                (30., 3.),
                (31., -3.),
                (34., 2.),
            ],
            y,
        );
    } else {
        for i in 0..s.steps(26, 16, 6) {
            let p =
                Vec2::from_angle(TAU * odd(i)) * Vec2::new(66., 52.) * (0.45 + 0.5 * odd(i + 30));
            s.rooms_broken(tone(MUD, 14), [p.x, p.y, 6., 5.], 0.6, y + 0.6);
        }
        // Everybody's got up at five to see one sunbeam go in at the door. It's on time.
        let all = (0..13)
            .map(|i| (21. + 1.8 * (i % 5) as f32, 3.4 + 1.5 * (i / 5) as f32))
            .collect::<Vec<_>>();
        folk(s, &all, y);
        for x in [0.5 * l - 2., 6., -2.] {
            s.block([250, 222, 142], [x, 0., 7., 1.3], y - 0.2, y + 0.08);
        }
    }
}
