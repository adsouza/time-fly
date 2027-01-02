//! The way in.
use super::*;

/// Dura-Europos. It's a gate as big as a castle in a wall as long as a morning, and after it there isn't anything. They
/// filled the houses by the wall with sand, to make it stronger, and it kept all the paintings in.
pub(super) fn dura(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 130.];
    let high = move |p: Vec2| {
        let side = ease(166., 136., p.x.abs()) * ease(126., 98., p.y.abs());
        LOW + side
            * (5.
                + if now {
                    1.9 * ease(-14., -3., p.y) * ease(16., 3., p.y) * ease(16., 26., p.x.abs())
                } else {
                    0.
                }
                + 0.4 * slow(p, 0.05) * ease(24., 40., p.y.abs()))
    };
    ground(s, half, [120, 92], high, |p, _, _| {
        let sand = mix([222, 196, 152], [196, 166, 124], 0.5 + 0.9 * slow(p, 0.045));
        if p.x.abs() < 5. {
            mix(sand, [232, 212, 174], 0.7)
        } else {
            sand
        }
    });
    let y = LOW + 5.;
    let c: Colour = [214, 186, 142];
    let n = 26;
    for i in 0..n {
        let x = -130. + 10. * (i as f32 + 0.5);
        if x.abs() < 16. {
            continue;
        }
        let bit = odd(i);
        let h = if now { 4.4 + 4. * bit } else { 9. };
        s.block(
            tone(c, (16. * bit) as i32 - 8),
            [x, 0., 10.02, 3.],
            y - 1.,
            y + h,
        );
    }
    if !now {
        for k in [-1., 1.] {
            s.merlons(
                c,
                [Vec2::new(16. * k, 1.1), Vec2::new(130. * k, 1.1)],
                y + 9.,
                2.6,
                [1.5, 1.3, 0.7],
            );
        }
    }
    for (i, x) in [-118., -84., -50., 50., 84., 118.].into_iter().enumerate() {
        let h = if now { 6. + 5. * odd(i + 2) } else { 13. };
        s.block(tone(c, 7), [x, 3., 10., 10.], y - 1., y + h);
        s.light(
            SHADE,
            Vec3::new(x, y + 0.56 * h, 8.04),
            Vec2::Y,
            [0.7, 1.7],
            false,
        );
        if !now {
            s.merlons(
                tone(c, 7),
                [Vec2::new(x - 4.8, 7.6), Vec2::new(x + 4.8, 7.6)],
                y + 13.,
                2.4,
                [1.4, 1.3, 0.7],
            );
        }
    }
    // The gate. There's a tower each side and a bridge across the top, for shouting from.
    let h = if now { 15. } else { 19. };
    for k in [-1., 1.] {
        s.block(
            tone(c, 9),
            [9.6 * k, 0., 11., 24.],
            y - 1.,
            y + h - if now && k > 0. { 2. } else { 0. },
        );
        for (f, z) in [(0.34, 6.), (0.34, -6.), (0.66, 0.), (0.66, 8.)] {
            let at = Vec3::new(15.14 * k, y + f * h, z);
            s.light(SHADE, at, Vec2::new(k, 0.), [0.8, 2.], false);
        }
        for f in [0.4, 0.68] {
            s.light(
                SHADE,
                Vec3::new(9.6 * k, y + f * h, 12.04),
                Vec2::Y,
                [0.9, 2.1],
                false,
            );
        }
        if !now {
            for z in [-11.6, 11.6] {
                s.merlons(
                    c,
                    [Vec2::new(9.6 * k - 5.2, z), Vec2::new(9.6 * k + 5.2, z)],
                    y + h,
                    2.4,
                    [1.4, 1.3, 0.7],
                );
            }
        }
    }
    for z in [-9.4, 9.4] {
        arch(
            s,
            tone(c, 14),
            z,
            [4.1, 3.2],
            [y, if now && z < 0. { 11. } else { 13. }],
        );
    }
    if now {
        for (i, x) in [-112., -92., -66., -40., 40., 62., 92., 114.]
            .into_iter()
            .enumerate()
        {
            rooms(s, tone(c, -7), [x, -22. - 22. * odd(i), 17., 15.], y, 1.3);
            rooms(
                s,
                tone(c, -7),
                [x + 4., -66. - 16. * odd(i + 9), 15., 17.],
                y,
                1.,
            );
        }
        bits(s, c, 60, [0., 24., 220., 30.], y);
        crowd(s, 3, [0., 26., 12., 12.], y);
    } else {
        for i in 0..36 {
            let (col, row) = ((i % 9) as f32, (i / 9) as f32);
            let p = Vec2::new(
                -116. + 26. * col + if col > 4. { 24. } else { 0. },
                -20. - 19. * row,
            );
            if p.x.abs() < 8. || p.x > 126. {
                continue;
            }
            let h = 4. + 1.5 * odd(i);
            s.block(
                tone([222, 190, 148], (i as i32 * 7) % 17 - 8),
                [p.x, p.y, 22., 15.],
                y - 1.,
                y + h,
            );
            s.block(
                [176, 146, 108],
                [p.x, p.y, 7., 5.],
                y + h - 0.1,
                y + h + 0.06,
            );
        }
        crowd(s, 30, [0., -40., 8., 100.], y);
        for i in 0..6 {
            camel(
                s,
                Vec2::new(-1.5 + 3. * odd(i), 24. + 9. * i as f32),
                0.5 * PI,
                y,
            );
        }
    }
    bush(s, Vec2::new(-140., -100.), LOW + 5., 20.6, 1);
}

/// An arch over the way through, looking both ways: half the gap and how thick, then the ground and how high the top is.
fn arch(s: &mut Site, c: Colour, z: f32, [half, thick]: [f32; 2], [y, top]: [f32; 2]) {
    let n = s.steps(10, 10, 6);
    let spring = y + top - half - 2.4;
    for i in 0..n {
        let a = PI * i as f32 / n as f32;
        let b = PI * (i + 1) as f32 / n as f32;
        let x = -half * 0.5 * (a.cos() + b.cos());
        let w = half * (a.cos() - b.cos()) + 0.02;
        s.block(
            c,
            [x, z, w, thick],
            spring + half * (0.5 * (a + b)).sin(),
            y + top,
        );
    }
}

/// The Baghdad Gate in Raqqa. It's bricks, and the bricks have got ideas. Halfway up there's a whole row of little arches
/// that don't go anywhere.
pub(super) fn raqqa(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [90., 80.], 3., |p| mix(steppe(p), [206, 182, 146], 0.5));
    let y = LOW + 3.;
    let c: Colour = [206, 160, 112];
    let h = if now { 10. } else { 12. };
    for (x, w) in [(-6.7, 6.6), (6.7, 6.6)] {
        let top = if now && x > 0. { h - 2.6 } else { h };
        s.block(c, [x, 0., w, 4.4], y - 1., y + top);
    }
    arch(s, tone(c, 6), 0., [3.45, 4.3], [y, h]);
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for k in [-1., 1.] {
            // A big sleeping window.
            let at = Vec3::new(6.7 * k, y + 1.4, side * 2.24);
            s.light(tone(c, -40), at, out, [3.2, 5.4], true);
        }
        for i in 0..9 {
            let x = -8.4 + 2.1 * i as f32;
            if now && x > 4. {
                continue;
            }
            let z = if x.abs() < 3.4 { 2.2 } else { 2.24 };
            let at = Vec3::new(x, y + h - 2.15, side * z);
            s.light(tone(c, -46), at, out, [1.1, 1.5], true);
            if s.near() {
                for k in [-0.85, 0.85] {
                    s.post(
                        tone(c, 12),
                        Vec2::new(x + k, side * 2.3),
                        &[(0.14, y + h - 2.2), (0.14, y + h - 1.)],
                        6,
                    );
                }
            }
        }
        for v in [-2.4, -0.3] {
            s.block(
                tone(c, 12),
                [
                    if now { -3.3 } else { 0. },
                    side * 2.3,
                    if now { 13.4 } else { 20. },
                    0.24,
                ],
                y + h + v - 0.14,
                y + h + v + 0.1,
            );
        }
    }
    town_wall(s, now, y);
    bush(s, Vec2::new(-60., 40.), y, 17., 1);
}

/// The town wall, and it's mud, and it's two walls with a walk in the middle, and the town.
fn town_wall(s: &mut Site, now: bool, y: f32) {
    let mud: Colour = [196, 156, 116];
    for (i, z) in [(0, -6.), (1, 9.)] {
        for k in [-1., 1.] {
            // One bit goes along and the other bit turns the corner.
            let (p, turn) = if k < 0. {
                (Vec2::ZERO, 0.)
            } else {
                (Vec2::new(18., 0.), -0.5 * PI)
            };
            s.placed(p, turn, |s| {
                let r = [45. * k, z - 2., 66., if i == 0 { 5. } else { 3. }];
                let h = if i == 0 { 9. } else { 5. };
                if now && i == 1 {
                    return;
                }
                if now {
                    s.broken(mud, r, y - 1., 0.5 * h);
                } else {
                    s.block(mud, r, y - 1., y + h);
                    s.merlons(
                        mud,
                        [Vec2::new(r[0] - 32., z), Vec2::new(r[0] + 32., z)],
                        y + h,
                        2.4,
                        [1.4, 1.1, 0.8],
                    );
                }
                if i == 0 {
                    for x in [22., 46., 70.] {
                        bulge(
                            s,
                            tone(mud, 7),
                            Vec2::new(x * k, z + 1.),
                            4.6,
                            [
                                y - 1.,
                                y + if now { 3.4 + 2. * odd(x as usize) } else { 11. },
                            ],
                        );
                    }
                }
            });
        }
    }
    if !now {
        bulge(s, tone(mud, 7), Vec2::new(15.4, 0.), 6.4, [y - 1., y + 15.]);
        for i in 0..14 {
            let p = Vec2::new(-66. + 21. * (i % 7) as f32, -28. - 19. * (i / 7) as f32);
            if p.x > 4. {
                continue;
            }
            let h = 4.6 + 2. * odd(i);
            s.block(
                tone([216, 180, 136], (i as i32 * 5) % 15 - 7),
                [p.x, p.y, 16., 14.],
                y - 1.,
                y + h,
            );
            if i % 4 == 1 {
                s.dome_on([92, 156, 156], p.to_array(), y + h - 0.1, 4.4, 3.8);
            }
        }
        crowd(s, 30, [0., 20., 60., 26.], y);
        for i in 0..5 {
            camel(s, Vec2::new(-20. + 8. * i as f32, 30.), 0., y);
        }
    } else {
        s.block([222, 206, 176], [0., 20., 120., 7.], y - 1., y + 0.58);
        crowd(s, 14, [0., 20., 90., 6.], y + 0.6);
        for i in 0..5 {
            palm(s, Vec2::new(-44. + 22. * i as f32, 32.), y, 7.);
        }
    }
}

/// Dan. The first arch. Somebody leaned some bricks on some other bricks and stood back, and nobody breathed, and it's
/// nearly four thousand years and it hasn't fallen down yet.
pub(super) fn dan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [70., 74.];
    let high = move |p: Vec2| {
        let side = ease(66., 46., p.x.abs()) * ease(70., 50., p.y.abs());
        let bank = 8.4 * ease(5., -4., p.y) * ease(9., 15., p.x.abs());
        LOW + side * (3. + bank + 0.4 * slow(p, 0.06) * ease(26., 40., p.length()))
    };
    ground(s, half, [96, 100], high, |p, _, _| {
        let grass = mix([112, 146, 72], [152, 152, 92], 0.5 + 0.9 * slow(p, 0.05));
        if p.x.abs() < 6. && p.y > 6. {
            [206, 182, 142]
        } else {
            mix(
                [196, 158, 116],
                grass,
                ease(12., 20., p.x.abs().max(0.6 * p.y.abs())),
            )
        }
    });
    let y = LOW + 3.;
    let mud: Colour = if now {
        [186, 146, 108]
    } else {
        [236, 226, 204]
    };
    for k in [-1., 1.] {
        s.block(mud, [5.1 * k, 2., 5.2, 11.], y - 1., y + 7.);
        let n = s.steps(8, 6, 0);
        for i in 0..n {
            // You can count the bricks. There's forty-seven rows. I lost count and had to say hello to them all again.
            let at = Vec3::new(5.1 * k, y + 0.7 + 6. * i as f32 / n as f32, 7.53);
            s.patch(tone(mud, -14), at, Vec2::Y, [-2.5, 2.5], [0., 0.12]);
        }
        if !now {
            s.merlons(
                tone(mud, 6),
                [Vec2::new(5.1 * k - 2.4, 7.), Vec2::new(5.1 * k + 2.4, 7.)],
                y + 7.,
                1.7,
                [1., 0.9, 0.6],
            );
        }
    }
    for z in [-3.4, 1.8, 6.6] {
        arch(s, tone(mud, 5), z, [1.55, 1.3], [y, 5.6]);
        s.block(mud, [0., z, 5.2, 1.3], y + 5.5, y + 6.3);
    }
    let n = 12;
    for i in 0..n {
        let t = i as f32;
        if now && i > 6 {
            break;
        }
        s.block(
            [142, 134, 128],
            [0., 9. + 1.5 * t, 5., 1.52],
            y - 2.,
            y + 0.1 + 0.06 * (12. - t),
        );
    }
    if now {
        // It's got a roof to itself, for when it rains. It's a big white tent that isn't moving.
        for (x, z) in [(-12., -6.), (12., -6.), (-12., 12.), (12., 12.)] {
            s.beam(
                [172, 176, 180],
                Vec3::new(x, LOW, z),
                Vec3::new(x, y + 11.6, z),
                0.4,
            );
        }
        for i in 0..8 {
            let x = -12.25 + 3.5 * i as f32;
            let rise = |x: f32| y + 11.6 + 2.6 * (1. - (x / 14.).powi(2));
            let (a, b) = (
                Vec3::new(x - 1.76, rise(x - 1.76), 3.),
                Vec3::new(x + 1.76, rise(x + 1.76), 3.),
            );
            s.girder([240, 240, 236], 22., a, b, [a.y - 0.3, b.y - 0.3]);
        }
        crowd(s, 7, [0., 18., 10., 14.], y);
    } else {
        for k in [-1., 1.] {
            s.block(tone(mud, -6), [29. * k, -3., 42., 4.], LOW + 8., LOW + 17.);
            s.merlons(
                tone(mud, -6),
                [Vec2::new(10. * k, -1.4), Vec2::new(49. * k, -1.4)],
                LOW + 17.,
                2.2,
                [1.3, 1.1, 0.7],
            );
        }
        for i in 0..8 {
            let p = Vec2::new(-36. + 24. * (i % 4) as f32, -17. - 15. * (i / 4) as f32);
            s.block(
                tone([206, 172, 130], (i as i32 * 5) % 15 - 7),
                [p.x, p.y, 12., 10.],
                LOW + 4.,
                LOW + 14.6 + odd(i),
            );
        }
        crowd(s, 14, [0., 24., 8., 24.], y);
        for i in 0..4 {
            beast(
                s,
                DONKEY,
                Vec2::new(-2. + 4. * odd(i), 16. + 7. * i as f32),
                0.5 * PI,
                y,
            );
        }
    }
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * (37. + 12. * odd(i));
        if p.x.abs() > 15. && (now || p.y > 4.) {
            bush(s, p, high(p), 6. + 3. * odd(i), i);
        }
    }
    let p = Vec2::new(44., 20.);
    bush(s, p, high(p), 18., 1);
}

/// Qasr al-Hayr. It's two castles in the desert that don't talk to each other, and a minaret in the middle, in case.
pub(super) fn hayr(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [185., 135.], 3., steppe);
    let y = LOW + 3.;
    let c = tone(HONEY, 5);
    let wall =
        |s: &mut Site, p: Vec2, half: f32, n: usize, h: f32, r: f32, worn: f32, gate: usize| {
            for side in 0..4 {
                s.placed(p, 0.5 * PI * side as f32, |s| {
                    let m = 2 * (n + 1);
                    let w = 2. * half / m as f32;
                    for i in 0..m {
                        let u = -half + w * (i as f32 + 0.5);
                        let bit = odd(3 * i + 17 * side + n);
                        let hi = y + h * (1. - worn * bit);
                        let door = side == gate || gate == 9;
                        if door && u.abs() < w {
                            s.block(
                                tone(c, 9),
                                [u.signum() * (1.9 + 0.5 * (w - 1.9)), half, w - 1.9, 2.],
                                y - 1.,
                                hi,
                            );
                        } else {
                            s.block(
                                tone(c, (12. * bit) as i32 - 6),
                                [u, half, w + 0.02, 2.],
                                y - 1.,
                                hi,
                            );
                        }
                    }
                    if side == gate || gate == 9 {
                        arch(s, tone(c, 9), half, [1.95, 2.], [y, (0.72 * h).min(8.)]);
                        for k in [-1., 1.] {
                            bulge(
                                s,
                                tone(c, 7),
                                Vec2::new(4.6 * k, half + 0.4),
                                2.7,
                                [y - 1., y + 1.16 * h],
                            );
                            if s.near() {
                                for v in 0..4 {
                                    let at = Vec3::new(
                                        4.6 * k,
                                        y + 1.16 * h - 2.3 + 0.5 * v as f32,
                                        half + 3.16,
                                    );
                                    s.patch(tone(c, -34), at, Vec2::Y, [-1.2, 1.2], [0., 0.2]);
                                }
                            }
                        }
                    }
                    for i in 0..=n {
                        let u = -half + 2. * half * i as f32 / (n + 1) as f32;
                        let bit = odd(7 * i + 29 * side + n);
                        if (side == gate || gate == 9) && u.abs() < 1. {
                            continue;
                        }
                        let big = if i == 0 { 1.3 } else { 1. };
                        bulge(
                            s,
                            tone(c, 5),
                            Vec2::new(u, half),
                            big * r,
                            [y - 1., y + 1.08 * h * (1. - worn * bit)],
                        );
                    }
                });
            }
        };
    let (big, small) = (Vec2::new(-70., -14.), Vec2::new(72., 28.));
    wall(
        s,
        big,
        80.,
        5,
        if now { 6. } else { 12. },
        2.9,
        if now { 0.8 } else { 0. },
        9,
    );
    wall(s, small, 34., 2, 12., 3., if now { 0.25 } else { 0. }, 1);
    for i in 0..8 {
        // Eight houses round a square, and every one the same, so you'd have to remember which.
        let a = [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (-1., 0.),
            (1., 0.),
            (-1., 1.),
            (0., 1.),
            (1., 1.),
        ][i];
        let p = big + 51. * Vec2::new(a.0, a.1);
        if now {
            rooms(s, tone(c, -6), [p.x, p.y, 44., 44.], y, 1.3);
            s.broken(tone(c, -6), [p.x, p.y, 40., 1.], y - 0.5, 1.2);
        } else {
            yard(s, tone(c, -6 + 2 * i as i32), p, y);
        }
    }
    for k in [-1., 1.] {
        for (x, z, l, w) in [(21. * k, 0., 15., 58.), (0., 21. * k, 27., 15.)] {
            let p = small + Vec2::new(x, z);
            if now {
                rooms(s, tone(c, -6), [p.x, p.y, l, w], y, 4.);
            } else {
                s.block(tone(c, -6), [p.x, p.y, l, w], y - 1., y + 9.);
            }
        }
    }
    // The minaret. It's on its own. It likes both of them.
    let p = Vec2::new(24., 6.);
    s.taper(tone(c, 9), [p.x, p.y, 3.4, 3.4], y - 1., y + 10.4, [3., 3.]);
    if !now {
        s.dome_on(tone(c, 9), p.to_array(), y + 10.3, 1.4, 1.7);
    }
    if now {
        bits(s, c, 70, [-70., -14., 130., 130.], y);
        crowd(s, 5, [22., 24., 14., 20.], y);
        for i in 0..12 {
            beast(
                s,
                GOAT,
                Vec2::new(40. + 60. * odd(i), -40. + 30. * odd(i + 30)),
                6. * odd(i),
                y,
            );
        }
    } else {
        crowd(s, 34, [22., 14., 24., 60.], y);
        for i in 0..8 {
            camel(
                s,
                Vec2::new(40. + 9. * i as f32, -40. + 3. * odd(i)),
                0.1,
                y,
            );
        }
        for i in 0..s.steps(40, 26, 8) {
            let p = Vec2::new(40. + 11. * (i % 10) as f32, -66. - 9. * (i / 10) as f32);
            palm(s, p, y, 5. + 2. * odd(i));
        }
    }
    bush(s, Vec2::new(-130., 92.), y, 17., 1);
}

/// A house with a yard in the middle of it.
fn yard(s: &mut Site, c: Colour, p: Vec2, y: f32) {
    for k in [-1., 1.] {
        s.block(c, [p.x + 16. * k, p.y, 12., 44.], y - 1., y + 8.);
        s.block(c, [p.x, p.y + 16. * k, 20.04, 12.], y - 1., y + 8.);
    }
}

/// Apamea. There's columns, and then there's columns, and if you keep going there's columns. Some of them are twisty,
/// like somebody got bored.
pub(super) fn apamea(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [90., 190.];
    flat(s, half, 3., |p| {
        let grass = mix([146, 156, 86], [196, 176, 122], 0.5 + 0.9 * slow(p, 0.04));
        if p.x.abs() < 10. {
            let slab = (0.9 * p.y).sin() * (1.1 * p.x).sin() > 0.;
            return if slab {
                [216, 202, 172]
            } else {
                [202, 186, 156]
            };
        }
        mix(
            [206, 188, 150],
            grass,
            if now {
                ease(14., 26., p.x.abs())
            } else {
                ease(36., 60., p.x.abs())
            },
        )
    });
    let y = LOW + 3.;
    let c: Colour = [224, 212, 186];
    let n = 44;
    for k in [-1., 1.] {
        let x = 10.6 * k;
        s.block(tone(c, -7), [x + 3.4 * k, 0., 8.4, 320.], y - 1., y + 0.64);
        for i in 0..n {
            let z = -157. + 314. * i as f32 / (n - 1) as f32;
            let bit = odd(3 * i + if k > 0. { 50 } else { 0 });
            let p = Vec2::new(x, z);
            if now && bit < 0.3 {
                if bit > 0.1 {
                    s.post(c, p, &[(0.5, y + 0.5), (0.48, y + 1.4 + 6. * bit)], 8);
                }
                continue;
            }
            columns::column(s, tone(c, (12. * bit) as i32 - 6), p, [y + 0.6, 8.6], 0.5);
            if s.full() && (i / 8) % 2 == 1 {
                // The twisty ones.
                for j in 0..14 {
                    let a = 0.9 * j as f32;
                    let out = Vec2::from_angle(a) * 0.5;
                    let b = Vec2::from_angle(a + 0.9) * 0.48;
                    let h = y + 1.4 + 0.48 * j as f32;
                    s.beam(tone(c, 14), point(p + out, h), point(p + b, h + 0.48), 0.14);
                }
            }
        }
        if now {
            for (a, b) in [(-157., -100.), (-64., -20.), (37., 96.)] {
                span(
                    s,
                    tone(c, 6),
                    1.2,
                    [Vec2::new(x, a), Vec2::new(x, b)],
                    [y + 9.15, y + 10.5],
                );
            }
            s.broken(tone(c, -12), [x + 7.4 * k, 0., 1.2, 310.], y - 1., 2.6);
        } else {
            span(
                s,
                tone(c, 6),
                1.2,
                [Vec2::new(x, -158.), Vec2::new(x, 158.)],
                [y + 9.15, y + 10.5],
            );
            s.block(tone(c, -12), [x + 7.4 * k, 0., 1.2, 318.], y - 1., y + 10.5);
            s.block(
                [186, 112, 82],
                [x + 3.6 * k, 0., 9., 320.],
                y + 10.4,
                y + 11.,
            );
            for i in 0..26 {
                let z = -150. + 12. * i as f32;
                let at = Vec3::new(x + 6.76 * k, y + 0.64, z);
                s.light(SHADE, at, Vec2::new(-k, 0.), [3., 4.4], true);
            }
        }
    }
    // A column with nobody on. It's fourteen metres. It's just to say, this is the middle.
    let p = Vec2::new(0., 20.);
    s.block(c, [p.x, p.y, 3., 3.], y - 0.5, y + 1.7);
    columns::column(s, tone(c, 9), p, [y + 1.6, 12.4], 0.72);
    if now {
        bits(s, c, 90, [0., 0., 90., 300.], y);
        crowd(s, 6, [0., 0., 12., 200.], y);
        for i in 0..14 {
            beast(
                s,
                GOAT,
                Vec2::new(36. + 20. * odd(i), -60. + 90. * odd(i + 30)),
                6. * odd(i),
                y,
            );
        }
    } else {
        crowd(s, 50, [0., 0., 16., 300.], y);
        for i in 0..18 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let p = Vec2::new(39. * side, -140. + 34. * (i / 2) as f32);
            s.block(
                tone(HONEY, (i * 5) % 15 - 7),
                [p.x, p.y, 30., 26.],
                y - 1.,
                y + 7.,
            );
            s.ridged([186, 112, 82], [p.x, p.y, 31., 27.], y + 6.95, 3.4);
        }
        for i in 0..4 {
            beast(
                s,
                ELEPHANT,
                Vec2::new(-3. + 6. * odd(i), -90. + 13. * i as f32),
                0.5 * PI,
                y,
            );
        }
    }
    bush(s, Vec2::new(-62., 150.), y, 17., 1);
}

/// An elephant. The old kings kept five hundred of them here. By now it's only the circus.
const ELEPHANT: Beast = Beast {
    coat: [132, 128, 128],
    size: [3.4, 2.7, 1.9],
    horns: 0.,
};
