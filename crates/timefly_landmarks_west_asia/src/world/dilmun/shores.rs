//! Some drawing on rocks, some birds, and a harbour that's mostly in the sea now.
use super::*;

/// Khatm al Melaha. Everybody who walked past for six thousand years did a picture on a rock. There's a donkey, and a hand, and a
/// boat. Nobody's rubbed any of them out, and nobody's finished the donkey.
pub(super) fn rocks(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [74., 62.];
    let y = LOW + 1.8;
    flat(s, half, 1.8, |p| {
        let c = mix([186, 164, 136], [162, 138, 114], 0.5 + 0.9 * slow(p, 0.09));
        let green = if now { 0.2 } else { 0.75 };
        mix(c, [136, 142, 92], green * ease(0.2, 0.8, slow(p, 0.13)))
    });
    let rock: Colour = [84, 66, 58];
    let mut all = vec![(Vec2::new(0., 4.), 3.6)];
    for i in 1..46 {
        let p = Vec2::from_angle(2.39996 * i as f32) * (7.6 * (i as f32).sqrt());
        all.push((p + Vec2::new(0., 4.), 0.9 + 1.7 * odd(i)));
    }
    for (i, &(p, r)) in all.iter().enumerate() {
        if !on(p, [half[0] * 0.97, half[1] * 0.97]) {
            continue;
        }
        let c = tone(rock, (i as i32 * 7) % 21 - 10);
        if i > 9 {
            s.boulder(c, p, y - 0.3 * r, r);
            continue;
        }
        // The good ones have a flat side, for drawing on.
        let (w, h) = (2. * r, if i == 0 { 4.2 } else { 1.2 + 0.9 * r });
        s.placed(p, 0.5 * (odd(i) - 0.5), |s| {
            s.taper(c, [0., 0., w, 1.3 * r], y - 0.5, y + h, [0.72 * w, 1.1 * r]);
            s.taper(
                tone(c, -7),
                [-0.5 * w, -0.3, 0.7 * w, r],
                y - 0.5,
                y + 0.6 * h,
                [0.4 * w, 0.5 * r],
            );
            if s.near() {
                let lean = 0.1 * r / (h + 0.5);
                let z = 0.65 * r - lean * (0.5 + 0.5 * h) + 0.07;
                s.placed(Vec2::new(0.02 * w, z), 0., |s| {
                    picture(s, i, [0.27 * w, y + 0.42 * h]);
                });
            }
        });
    }
    if now {
        // It's got a fence, so the rocks can't get out.
        let n = 44;
        for i in 0..n {
            let at = |i: usize| {
                let a = TAU * i as f32 / n as f32;
                Vec2::new(0.9 * half[0] * a.cos(), 0.9 * half[1] * a.sin())
            };
            let (a, b) = (at(i), at(i + 1));
            s.post([126, 132, 134], a, &[(0.07, y - 0.3), (0.07, y + 1.9)], 5);
            if s.near() && i != 11 {
                for h in [0.5, 1.1, 1.7] {
                    s.beam(
                        [146, 152, 154],
                        Vec3::new(a.x, y + h, a.y),
                        Vec3::new(b.x, y + h, b.y),
                        0.03,
                    );
                }
            }
        }
        crowd(s, 5, [4., 12., 12., 4.], y);
    } else {
        crowd(s, 11, [0., 13., 30., 5.], y);
        let ass = Beast {
            coat: [176, 142, 106],
            size: [1.3, 1.05, 0.5],
            horns: 0.,
        };
        for i in 0..9 {
            let p = Vec2::new(-34. + 8. * i as f32, 38. + 6. * odd(i));
            beast(s, ass, p, 0.3 + 0.6 * odd(i), y);
        }
    }
    for i in 0..if now { 7 } else { 16 } {
        let p = Vec2::from_angle(2.4 * i as f32 + 1.) * (30. + 26. * odd(i));
        if on(p, half) {
            thorn(s, p, y, 3. + 1.6 * odd(i + 2));
        }
    }
    thorn(s, Vec2::new(-26., -30.), y, 7.4);
}

/// A picture on a rock: an ibex, a hand, a camel with somebody on, or a boat. It's made of little bashes.
fn picture(s: &mut Site, i: usize, [u, lo]: [f32; 2]) {
    let c: Colour = [214, 184, 148];
    let k = 0.5 * u;
    let mut dab = |x: f32, h: f32, w: f32, t: f32| {
        s.block(
            c,
            [k * x, 0., (k * w).max(0.06), 0.16],
            lo + k * h,
            lo + k * (h + t),
        );
    };
    match i % 4 {
        0 => {
            dab(0., 0.9, 1.9, 0.5);
            for x in [-0.8, -0.5, 0.5, 0.8] {
                dab(x, -0.1, 0.16, 1.1);
            }
            dab(1.1, 1.2, 0.4, 0.5);
            for (x, h) in [(1., 1.7), (0.8, 2.), (0.5, 2.2), (0.2, 2.1)] {
                dab(x, h, 0.36, 0.2);
            }
        }
        1 => {
            dab(0., 0., 1., 1.1);
            for (j, h) in [0.7, 0.95, 1., 0.8].into_iter().enumerate() {
                dab(-0.39 + 0.26 * j as f32, 1., 0.17, h);
            }
            dab(0.66, 0.4, 0.4, 0.2);
        }
        2 => {
            dab(0., 0.8, 1.7, 0.4);
            dab(-0.1, 1.1, 0.7, 0.5);
            for x in [-0.75, -0.5, 0.5, 0.75] {
                dab(x, -0.2, 0.14, 1.1);
            }
            dab(0.95, 0.9, 0.16, 1.);
            dab(1.1, 1.8, 0.4, 0.2);
            dab(-0.1, 1.5, 0.2, 0.9);
            dab(0.2, 2., 0.7, 0.12);
        }
        _ => {
            dab(0., 0., 1.9, 0.3);
            dab(-1., 0.2, 0.3, 0.4);
            dab(1., 0.2, 0.3, 0.5);
            dab(0., 0.3, 0.12, 1.8);
            dab(0.35, 0.8, 0.6, 0.9);
        }
    }
}

/// Hawar. There's two hundred thousand cormorants and they all want to be in the middle. They go out in one big go, like a carpet.
pub(super) fn hawar(s: &mut Site) {
    let half = [190., 164.];
    let shore = |p: Vec2| {
        let q = p / Vec2::new(112., 88.);
        let a = q.y.atan2(q.x);
        30. * (1. - q.length()) + 7. * (3. * a + 0.7).sin() + 4. * (5. * a).sin()
    };
    let high = |p: Vec2| {
        let e = shore(p);
        let side = ease(0.97, 0.74, (p / Vec2::from(half)).length());
        LOW + side
            * (2. * ease(-1., 7., e)
                + 7. * ease(8., 18., e) * ease(-10., -46., p.y) * (1. + 0.3 * (0.09 * p.x).sin()))
    };
    ground(s, half, [132, 112], high, |p, y, steep| {
        let e = shore(p);
        if e < 0. {
            let c = mix([128, 208, 196], [46, 124, 158], ease(0., 26., -e));
            // Seagrass. That's for the dugongs. It's all they have.
            return mix(
                c,
                [66, 112, 92],
                0.75 * ease(0.1, 0.6, slow(p, 0.06)) * ease(3., 9., -e),
            );
        }
        let c = mix([244, 232, 206], [222, 200, 166], ease(1., 12., e));
        let c = mix(c, [206, 178, 142], ease(LOW + 4., LOW + 9., y));
        // And this is where they all sit. It used to be sand coloured.
        let c = mix(
            c,
            [236, 234, 226],
            0.8 * ease(44., 26., (p - Vec2::new(10., 24.)).length()),
        );
        mix(c, [176, 148, 118], ease(0.6, 1.3, steep))
    });
    let black: Colour = [42, 40, 44];
    for i in 0..s.steps(460, 220, 0) {
        let r = 34. * (odd(i + 3)).sqrt();
        let p = Vec2::new(10., 24.) + r * Vec2::from_angle(TAU * odd(i + 900));
        if shore(p) > 2. {
            let y = high(p);
            if i % 3 == 0 {
                bird(s, black, p, TAU * odd(i + 40), y, 0.2);
            } else {
                // Sitting down.
                s.post(
                    black,
                    p,
                    &[(0.2, y - 0.1), (0.26, y + 0.3), (0.07, y + 0.9)],
                    4,
                );
            }
        }
    }
    for i in 0..120 {
        let t = i as f32 / 120.;
        let p = Vec2::new(
            -70. + 128. * t,
            92. + 16. * (4. * t).sin() + 9. * (odd(i) - 0.5),
        );
        bird(s, black, p, 0.1, LOW + 2. + 1.4 * odd(i + 9), 0.);
    }
    for i in 0..6 {
        // A dugong. It's a cow that went in and liked it.
        let p = Vec2::new(-116. + 11. * i as f32, 82. + 7. * odd(i));
        if on(p, half) && shore(p) < -2. {
            s.placed(p, 0.4 + 0.4 * odd(i), |s| {
                let c = [136, 122, 112];
                s.boulder(c, Vec2::ZERO, LOW - 0.75, 1.1);
                s.boulder(c, Vec2::new(1., 0.), LOW - 0.6, 0.8);
                s.block(c, [-1.9, 0., 0.7, 1.5], LOW - 0.1, LOW + 0.16);
            });
        }
    }
    let oryx = Beast {
        coat: [244, 240, 232],
        size: [1.6, 1.25, 0.5],
        horns: 0.9,
    };
    let gazelle = Beast {
        coat: [206, 166, 116],
        size: [0.9, 0.75, 0.3],
        horns: 0.3,
    };
    for i in 0..15 {
        let p = Vec2::new(-74. + 58. * odd(i), -14. + 44. * odd(i + 20));
        if shore(p) > 5. {
            let b = if i % 3 == 0 { gazelle } else { oryx };
            beast(s, b, p, TAU * odd(i + 3), high(p));
        }
    }
    for i in 0..s.steps(60, 40, 12) {
        let p = Vec2::new(-90. + 180. * odd(i + 5), -60. + 110. * odd(i + 200));
        if shore(p) > 6. && (p - Vec2::new(10., 24.)).length() > 38. {
            bush(s, p, high(p), 0.8 + 0.6 * odd(i), i);
        }
    }
    let p = Vec2::new(-56., -22.);
    thorn(s, p, high(p), 13.);
}

/// Anthedon. It had a wall six metres thick made out of mud, and it kept everybody out except the sea.
pub(super) fn anthedon(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [132., 108.];
    let shore = |p: Vec2| p.x + 44. + 5. * (0.05 * p.y).sin() + 2. * (0.13 * p.y + 1.).sin();
    let high = |p: Vec2| {
        let e = shore(p);
        let side = ease(0.97, 0.78, (p / Vec2::from(half)).length());
        LOW + side * (1.6 * ease(-1., 8., e) + 3.4 * ease(12., 30., e))
    };
    let y = LOW + 5.;
    ground(s, half, [110, 92], high, |p, h, steep| {
        let e = shore(p);
        if e < 0. {
            return mix([132, 196, 186], [38, 104, 146], ease(0., 46., -e));
        }
        let c = mix([240, 222, 184], [206, 182, 142], ease(4., 24., e));
        let green = if now { 0.55 } else { 0.25 };
        let c = mix(
            c,
            [142, 148, 92],
            green * ease(LOW + 4., y, h) * ease(-0.3, 0.6, slow(p, 0.07)),
        );
        mix(c, [176, 138, 102], ease(0.5, 1.1, steep))
    });
    let mud: Colour = [176, 140, 104];
    let c: Colour = [226, 208, 172];
    for (i, r) in [[-4., -46., 6., 65.], [14., -76., 30., 6.]]
        .into_iter()
        .enumerate()
    {
        if now {
            s.broken(tone(mud, -5), r, y, 1.6);
        } else {
            let t = 0.05 * i as f32;
            s.block(mud, r, y - 3., y + 8. + t);
            for k in [-1., 1.] {
                let (w, l) = (0.5 * r[2] - 0.4, 0.5 * r[3] - 0.4);
                let q = if i == 0 {
                    [[r[0] + k * w, r[1] - l], [r[0] + k * w, r[1] + l]]
                } else {
                    [[r[0] - w, r[1] + k * l], [r[0] + w, r[1] + k * l]]
                };
                s.merlons(mud, q.map(Vec2::from), y + 8., 2.2, [1.3, 1., 0.7]);
            }
        }
    }
    let t = Vec2::new(-4., -10.);
    if now {
        rooms(s, tone(mud, 7), [t.x, t.y, 13., 13.], y, 1.8);
    } else {
        s.block(tone(mud, 7), [t.x, t.y, 13., 13.], y - 3., y + 13.);
        box_wall(s, tone(mud, 7), [t.x, t.y, 13.4, 13.4], y + 12.4, 1.6);
    }
    temple(s, c, y, now);
    villas(s, c, y, now);
    harbour(s, now);
    for i in 0..if now { 4 } else { 3 } {
        hull(
            s,
            Vec2::new(-34. + 1.5 * odd(i), 8. - 9. * i as f32),
            0.2,
            high(Vec2::new(-34., 8. - 9. * i as f32)),
        );
    }
    if !now {
        for i in 0..30 {
            // Jars. There's wine in them. You lick the outside.
            let p = Vec2::new(-22. + 1.2 * (i % 6) as f32, 34. + 1.1 * (i / 6) as f32);
            let y = high(p);
            s.post(
                [186, 106, 74],
                p,
                &[(0.12, y), (0.38, y + 0.6), (0.34, y + 0.9), (0.14, y + 1.3)],
                6,
            );
        }
    }
    bits(s, mud, if now { 80 } else { 12 }, [24., 12., 110., 100.], y);
    crowd(s, if now { 6 } else { 34 }, [22., 54., 60., 6.], y);
    for i in 0..10 {
        let p = Vec2::new(66. + 14. * odd(i), -44. + 9. * i as f32);
        if on(p, half) {
            palm(s, p, y, 7. + 3. * odd(i + 2));
        }
    }
    palm(s, Vec2::new(60., 52.), y, 17.);
}

fn temple(s: &mut Site, c: Colour, y: f32, now: bool) {
    // A temple. It's Roman, so it's the same as all of them, but with a beach.
    let q = Vec2::new(36., -22.);
    s.block(
        c,
        [q.x, q.y, 24., 15.],
        y - 1.,
        y + if now { 0.8 } else { 1.6 },
    );
    let g = y + if now { 0.7 } else { 1.5 };
    for i in 0..16 {
        let p = q + match i {
            0..6 => Vec2::new(-10.4 + 4.16 * i as f32, -6.2),
            6..12 => Vec2::new(-10.4 + 4.16 * (i - 6) as f32, 6.2),
            _ => Vec2::new(
                if i % 2 == 0 { -10.4 } else { 10.4 },
                if i < 14 { -2.1 } else { 2.1 },
            ),
        };
        if !now {
            column(s, c, p, 0.5, g, g + 6., true);
        } else if i % 3 == 0 {
            column(s, c, p, 0.5, g, g + 1. + 1.4 * odd(i), false);
        }
    }
    if now {
        rooms(s, c, [q.x + 1., q.y, 13., 7.], g, 1.);
    } else {
        s.block(tone(c, 4), [q.x + 1., q.y, 13.6, 8.], g - 0.1, g + 6.2);
        s.block(tone(c, 8), [q.x, q.y, 23.4, 14.6], g + 6.4, g + 7.3);
        s.ridged([186, 102, 74], [q.x, q.y, 24., 15.2], g + 7.2, 3.2);
        for k in [-1., 1.] {
            s.light(
                OAK,
                Vec3::new(q.x + 1. + 6.86 * k, g, q.y),
                Vec2::new(k, 0.),
                [2., 4.],
                false,
            );
        }
    }
}

fn villas(s: &mut Site, c: Colour, y: f32, now: bool) {
    for i in 0..9 {
        let p = Vec2::new(18. + 20. * (i % 3) as f32, 6. + 17. * (i / 3) as f32);
        let [l, w] = [15., 11.];
        let c = tone(c, (i as i32 * 11) % 23 - 13);
        if now {
            rooms(s, c, [p.x, p.y, l, w], y, 1.1);
            if i == 4 {
                floor(s, p + Vec2::new(0., 9.), y);
            }
        } else if i == 4 {
            // A rich person's. They've got a picture on the floor, and you have to walk round it.
            floor(s, p, y);
            for k in [-1., 1.] {
                s.block(c, [p.x + 6.6 * k, p.y, 2.8, w], y - 1., y + 4.4);
                for j in 0..4 {
                    let x = p.x - 3.9 + 2.6 * j as f32;
                    column(s, c, Vec2::new(x, p.y + 4.7 * k), 0.24, y, y + 3.2, true);
                }
                s.block(
                    [186, 102, 74],
                    [p.x, p.y + 4.7 * k, 10.4, 1.8],
                    y + 3.5,
                    y + 3.9,
                );
            }
        } else {
            let h = 4. + 1.6 * odd(i);
            s.block(c, [p.x, p.y, l, w], y - 1., y + h);
            s.block(
                tone(c, 10),
                [p.x, p.y, l + 0.5, w + 0.5],
                y + h - 0.1,
                y + h + 0.5,
            );
            arches(
                s,
                SHADE,
                [
                    Vec2::new(p.x - 6., p.y + 0.5 * w),
                    Vec2::new(p.x + 6., p.y + 0.5 * w),
                ],
                Vec2::Y,
                4,
                y + 0.5,
                [1., 2.],
            );
        }
    }
}

fn harbour(s: &mut Site, now: bool) {
    // The harbour: a long stone arm, so the sea has to sit still.
    for i in 0..13 {
        let p = Vec2::new(-46. - 4.6 * i as f32, 46. - 0.11 * (i * i) as f32);
        let up = if now { 0.3 + 0.7 * odd(i) } else { 2.1 };
        if now && i % 4 == 2 {
            continue;
        }
        s.placed(p, 0.05 * i as f32, |s| {
            s.block(
                tone([172, 158, 136], (i as i32 * 7) % 17 - 8),
                [0., 0., 4.9, 4.2],
                LOW - 0.5,
                LOW + 0.55 + up,
            );
        });
    }
    for i in 0..if now { 0 } else { 5 } {
        let p = Vec2::new(
            -62. - 9. * i as f32,
            14. + 10. * odd(i) - 9. * (i % 2) as f32,
        );
        ship(s, p, 0.3 + 0.5 * odd(i), LOW);
    }
}

/// A floor with a picture on, in little squares.
fn floor(s: &mut Site, p: Vec2, y: f32) {
    s.block([236, 224, 198], [p.x, p.y, 9., 7.], y - 0.5, y + 0.62);
    if s.near() {
        for i in 0..5 {
            let c: Colour = [[172, 78, 62], [66, 102, 132], [214, 166, 82]][i % 3];
            s.ring(
                c,
                p,
                [0.3 + 0.6 * i as f32, 0.6 + 0.6 * i as f32],
                y + 0.56,
                y + 0.66,
            );
        }
    }
}

/// A round sort of ship with one big square sail.
fn ship(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        s.taper(OAK, [0., 0., 7., 1.8], lo - 0.5, lo + 1.3, [10., 3.4]);
        s.block(tone(OAK, 30), [0., 0., 8.6, 2.6], lo + 1.25, lo + 1.45);
        s.block(tone(OAK, 12), [-3.6, 0., 2., 2.4], lo + 1.3, lo + 2.5);
        s.post(
            OAK,
            Vec2::new(0.6, 0.),
            &[(0.16, lo + 1.), (0.1, lo + 8.6)],
            6,
        );
        s.block([238, 226, 198], [0.8, 0., 0.14, 5.6], lo + 3.4, lo + 7.9);
        s.block(OAK, [0.7, 0., 0.24, 6.2], lo + 7.8, lo + 8.05);
    });
}
