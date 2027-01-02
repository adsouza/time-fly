//! Places with people under.
use super::*;

/// Mleiha. If you were important they buried you with your horse, and if you were very important the horse had a gold bridle on.
/// Nobody asked what the horse was important at.
pub(super) fn mleiha(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [104., 92.];
    let y = LOW + 2.6;
    flat(s, half, 2.6, |p| {
        let c = mix([216, 166, 118], [196, 146, 104], 0.5 + 0.9 * slow(p, 0.05));
        mix(c, [164, 150, 104], 0.4 * ease(0.5, 0.95, slow(p, 0.12)))
    });
    let c: Colour = [206, 170, 130];
    let f = Vec2::new(-16., -12.);
    let side = 46.;
    // The fort. They made their own money in it. I asked for some.
    if now {
        for v in [-1., 1.] {
            let k = 0.5 * side * v;
            s.broken(c, [f.x, f.y + k, side, 2.2], y, 1.5);
            s.broken(c, [f.x + k, f.y, 2.2, side - 2.2], y, 1.4);
        }
    } else {
        box_wall(s, c, [f.x, f.y, side, side], y, 6.);
    }
    for (u, v) in [
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (1., 0.),
        (1., 1.),
        (-1., 1.),
        (-1., 0.),
    ] {
        let p = f + 0.5 * side * Vec2::new(u, v);
        if now {
            rooms(s, tone(c, -6), [p.x, p.y, 7., 7.], y, 1.3);
        } else {
            s.block(tone(c, -5), [p.x, p.y, 7., 7.], y - 1., y + 6.5);
            box_wall(s, tone(c, -5), [p.x, p.y, 5.6, 5.6], y + 5.6, 2.4);
        }
    }
    for i in 0..10 {
        let p = f + Vec2::new(
            -16. + 10.6 * (i % 4) as f32,
            [-16., -16., -16., -16., 14., 14., 14., 14., -4., 4.][i],
        );
        let r = [p.x, p.y, 10., 8.];
        if now {
            rooms(s, tone(c, 5), r, y, 1.1);
        } else {
            s.block(tone(c, 4 - 2 * (i as i32 % 4)), r, y - 1., y + 3.8);
            if s.near() {
                let z = p.y + if i < 4 { 4.05 } else { -4.05 };
                let out = if i < 4 { Vec2::Y } else { Vec2::NEG_Y };
                s.light(SHADE, Vec3::new(p.x, y, z), out, [1.1, 2.1], false);
            }
        }
    }
    if !now {
        for v in [-1., 1.] {
            s.block(
                tone(c, 7),
                [f.x + 4.4 * v, f.y + 0.5 * side + 0.7, 3.6, 3.],
                y - 1.,
                y + 7.4,
            );
        }
        s.light(
            OAK,
            Vec3::new(f.x, y, f.y + 0.5 * side + 0.78),
            Vec2::Y,
            [3., 3.8],
            true,
        );
    }
    // The tower tombs, which look like forts for somebody very small.
    for i in 0..6 {
        let p = Vec2::new(36. + 13. * (i % 3) as f32, 8. + 19. * (i / 3) as f32);
        let w = 5. + 1.4 * odd(i);
        let c: Colour = [242, 234, 218];
        if now && i % 3 != 0 {
            rooms(s, tone(c, -30), [p.x, p.y, w, w], y, 1.1);
            continue;
        }
        s.block(tone(c, -12), [p.x, p.y, w + 1., w + 1.], y - 0.8, y + 0.66);
        s.block(c, [p.x, p.y, w, w], y, y + 2.6);
        s.block(tone(c, 6), [p.x, p.y, w + 0.4, w + 0.4], y + 2.5, y + 2.8);
        for k in 0..4 {
            s.placed(p, 0.5 * PI * k as f32, |s| {
                for j in 0..4 {
                    let x = (j as f32 - 1.5) * 0.26 * w;
                    s.block(c, [x, 0.5 * w - 0.3, 0.16 * w, 0.5], y + 2.7, y + 3.3);
                    s.block(c, [x, 0.5 * w - 0.3, 0.07 * w, 0.5], y + 3.2, y + 3.7);
                }
            });
        }
    }
    for i in 0..if now { 0 } else { 9 } {
        let p = Vec2::new(30. + 5. * i as f32, 44. + 5. * odd(i));
        if !on(p, half) {
            continue;
        }
        if i % 3 == 1 {
            beast(s, HORSE, p, 0.3, y);
        } else {
            camel(s, p, 0.3, y);
        }
    }
    bits(s, c, if now { 70 } else { 14 }, [0., 20., 100., 50.], y);
    crowd(s, if now { 6 } else { 34 }, [0., 32., 70., 16.], y);
    bush(s, Vec2::new(-56., 24.), y, 12., 2);
    for i in 0..6 {
        thorn(
            s,
            Vec2::new(-50. + 18. * i as f32, 52. - 4. * odd(i)),
            y,
            4. + 1.5 * odd(i),
        );
    }
}

/// Hatta. They put them all along the top, so the dead people get the view. I think that's fair. They're not going to see it again.
pub(super) fn hatta(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [124., 92.];
    let ridge = |x: f32| 8. * (0.032 * x).sin() + 3. * (0.09 * x + 1.).sin();
    let high = |p: Vec2| {
        let side = ease(0.97, 0.7, (p / Vec2::from(half)).length());
        let d = (p.y - ridge(p.x)).abs();
        let spur = 3. * (0.16 * p.x).sin() * ease(6., 26., d);
        LOW + side * (4. + 24. * ease(52., 5., d) + spur + 2. * (0.05 * p.x).sin())
    };
    ground(s, half, [112, 92], high, |p, h, steep| {
        let c = mix([136, 102, 84], [106, 82, 74], 0.5 + 0.9 * slow(p, 0.08));
        let c = mix(c, [156, 124, 100], ease(LOW + 22., LOW + 29., h));
        mix(c, [84, 66, 62], ease(0.6, 1.3, steep))
    });
    let c: Colour = [176, 144, 114];
    for i in 0..13 {
        let x = -78. + 13. * i as f32;
        let p = Vec2::new(x, ridge(x) + 2. * (odd(i) - 0.5));
        let y = high(p);
        let r = 2.6 + 1.1 * odd(i + 3);
        let fixed = !now || i % 3 != 1;
        let n = s.steps(18, 13, 8);
        let c = tone(c, (i as i32 * 7) % 21 - 10);
        if fixed {
            s.post(
                c,
                p,
                &[
                    (1.1 * r, y - 1.5),
                    (r, y + 0.8),
                    (0.9 * r, y + 1.7),
                    (0.66 * r, y + 2.5),
                    (0.3 * r, y + 3.),
                    (0.3 * r, y + 3.1),
                ],
                n,
            );
            if s.near() {
                for k in 1..5 {
                    let t = 0.5 * k as f32;
                    let w = r * (1. - 0.03 * t * t);
                    s.ring(tone(c, -20), p, [0.8 * w, w + 0.04], y + t, y + t + 0.08);
                }
                let at = Vec3::new(p.x, y + 0.1, p.y + r + 0.06);
                s.light(SHADE, at, Vec2::Y, [0.7, 1.1], false);
            }
        } else {
            s.ring(c, p, [r - 0.8, r], y - 1., y + 0.9);
            bits(s, c, 10, [p.x, p.y + 4., 8., 4.], y - 0.5);
        }
    }
    // Some houses, for the people who weren't dead yet.
    for i in 0..7 {
        let p = Vec2::new(-46. + 15. * i as f32, 50. + 5. * odd(i));
        if !on(p, half) {
            continue;
        }
        let y = high(p);
        if now {
            rooms(s, tone(c, -14), [p.x, p.y, 8., 6.], y, 1.);
        } else {
            s.block(tone(c, -14), [p.x, p.y, 8., 6.], y - 2.5, y + 2.4);
            s.block([166, 138, 92], [p.x, p.y, 8.8, 6.8], y + 2.3, y + 2.8);
        }
    }
    let goat = Beast {
        coat: [66, 58, 54],
        size: [0.9, 0.62, 0.34],
        horns: 0.3,
    };
    for i in 0..11 {
        let p = Vec2::new(-50. + 100. * odd(i), 30. + 10. * odd(i + 9));
        beast(s, goat, p, 6. * odd(i), high(p));
    }
    for i in 0..s.steps(24, 18, 8) {
        let p = Vec2::new(-90. + 180. * odd(i + 2), 34. + 30. * odd(i + 30));
        if on(p, half) {
            thorn(s, p, high(p), 3. + 1.6 * odd(i));
        }
    }
    for i in 0..if now { 5 } else { 11 } {
        let x = -60. + 11. * i as f32;
        crowd(
            s,
            1,
            [x, ridge(x) + 5., 2., 1.],
            high(Vec2::new(x, ridge(x) + 5.)),
        );
    }
    let p = Vec2::new(84., ridge(84.) - 2.);
    thorn(s, p, high(p), 7.);
}

/// Hamad Town. There were more dead people than people. They ran out of flat.
pub(super) fn hamad(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [112., 104.];
    let y = LOW + 2.4;
    flat(s, half, 2.4, |p| {
        mix([218, 200, 166], [198, 178, 144], 0.5 + 0.9 * slow(p, 0.06))
    });
    let c: Colour = [206, 184, 148];
    let n = s.steps(14, 11, 7);
    for i in 0..110 {
        let p = Vec2::from_angle(2.39996 * i as f32) * (8.2 * (i as f32 + 0.7).sqrt());
        if !on(p, half) {
            continue;
        }
        let r = 3.1 + 1.4 * odd(i);
        let h = 1.5 + 2. * odd(i + 50);
        let c = tone(c, (i as i32 * 7) % 21 - 10);
        if i == 2 {
            // This one's got its lid off. There's a cupboard at one end for your jug.
            s.ring(tone(c, 8), p, [r + 1., r + 1.6], y - 0.5, y + 1.3);
            s.block(tone(c, -10), [p.x, p.y, 4.4, 2.6], y - 0.5, y + 1.1);
            s.block(SHADE, [p.x, p.y, 3.4, 1.4], y + 1., y + 1.16);
            s.block(SHADE, [p.x + 1.4, p.y + 0.7, 0.8, 1.4], y + 1., y + 1.15);
            continue;
        }
        if now {
            s.post(
                c,
                p,
                &[
                    (1.35 * r, y - 0.4),
                    (1.1 * r, y + 0.34 * h),
                    (0.7 * r, y + 0.7 * h),
                    (0.32 * r, y + 0.84 * h),
                ],
                n,
            );
        } else {
            s.post(tone(c, 16), p, &[(r + 0.1, y - 0.4), (r, y + 0.5 * h)], n);
            s.post(
                c,
                p,
                &[
                    (0.94 * r, y + 0.45 * h),
                    (0.7 * r, y + 0.82 * h),
                    (0.3 * r, y + h),
                ],
                n,
            );
        }
    }
    crowd(s, if now { 5 } else { 30 }, [10., 12., 90., 60.], y);
    for i in 0..if now { 0 } else { 6 } {
        let p = Vec2::new(-20. + 9. * i as f32, 68. + 4. * odd(i));
        beast(
            s,
            Beast {
                coat: [146, 126, 106],
                size: [1.3, 1., 0.5],
                horns: 0.,
            },
            p,
            0.2,
            y,
        );
    }
    for i in 0..9 {
        let p = Vec2::from_angle(0.7 * i as f32 + 0.3) * Vec2::new(80., 74.);
        palm(s, p, y, 7. + 2.5 * odd(i));
    }
}

/// Barbar. There's a well with a god in the bottom, and he's the god of sweet water. You had to go down the stairs and ask. I asked
/// if it came in strawberry.
pub(super) fn barbar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [88., 80.];
    let well = Vec2::new(-30., 6.);
    let oval = |p: Vec2| (p / Vec2::new(33., 26.)).length();
    let lift = if now { 1.3 } else { 2. };
    let high = |p: Vec2| {
        let side = ease(0.97, 0.76, (p / Vec2::from(half)).length());
        let dip = ease(5.2, 4.2, (p.x - well.x).abs()) * ease(5.2, 4.2, (p.y - well.y).abs());
        let up = lift * ease(1.035, 0.985, oval(p));
        LOW + side * (4.4 + up) - (3.6 + up) * dip
    };
    ground(s, half, [110, 100], high, |p, _, _| {
        mix(dust(p), [232, 218, 190], ease(1.05, 1., oval(p)))
    });
    let y = LOW + 4.4;
    let c: Colour = [232, 222, 200];
    let n = 54;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let p = Vec2::new(33.3 * a.cos(), 26.3 * a.sin());
        if (p - well).abs().max_element() < 7. {
            continue;
        }
        let way = Vec2::new(-33.3 * a.sin(), 26.3 * a.cos());
        let top = if now { 1. + 0.9 * odd(i) } else { 2.5 };
        s.placed(p, way.to_angle(), |s| {
            s.block(
                tone(c, (i as i32 * 5) % 13 - 6),
                [0., 0., 0.13 * way.length() + 0.3, 3.4],
                y - 1.5,
                y + top,
            );
        });
    }
    let y1 = y + lift;
    let up = if now { 1.1 } else { 2.2 };
    s.block(tone(c, -5), [2., 0., 26., 18.], y1 - 1., y1 + up);
    let y2 = y1 + up;
    // The god's front room.
    if now {
        rooms(s, c, [6., -3., 11., 8.], y2, 0.9);
    } else {
        s.block(c, [6., -7., 12., 0.9], y2 - 0.2, y2 + 4.2);
        for v in [-1., 1.] {
            s.block(tone(c, 4), [6. + 5.6 * v, -3.2, 0.9, 7.], y2 - 0.2, y2 + 4.);
            s.block(c, [6. + 3.9 * v, 0.6, 4.2, 0.9], y2 - 0.2, y2 + 4.2);
        }
        s.block([166, 138, 92], [6., -3.2, 12.6, 8.8], y2 + 4.1, y2 + 4.6);
    }
    for v in [-1., 1.] {
        let p = Vec2::new(-4. + 1.5 * v, 4.);
        s.post(
            tone(c, 9),
            p,
            &[(1.45, y2 - 0.2), (1.45, y2 + 0.72)],
            s.steps(18, 12, 8),
        );
    }
    // Three stones with holes in, and one's got a face on. That one's in charge.
    for i in 0..3 {
        let p = Vec2::new(-2. + 3.4 * i as f32, 12.5);
        s.block(c, [p.x, p.y, 1.3, 0.5], y1 - 0.4, y1 + 1.7);
        s.light(
            SHADE,
            Vec3::new(p.x, y1 + 0.9, p.y + 0.27),
            Vec2::Y,
            [0.4, 0.5],
            true,
        );
    }
    for i in 0..12 {
        let p = Vec2::new(
            18. + 2.6 * (i / 2) as f32,
            if i % 2 == 0 { -3. } else { 3. },
        );
        s.block(tone(c, -9), [p.x, p.y, 1., 1.], y1 - 1., y1 + 0.8);
        if !now {
            s.post(
                [196, 122, 76],
                p,
                &[
                    (0.14, y1 + 0.7),
                    (0.14, y1 + 4.),
                    (0.3, y1 + 4.1),
                    (0., y1 + 4.6),
                ],
                7,
            );
        }
    }
    // Down the stairs to the water.
    let (bottom, top) = (LOW + 0.5, if now { y + 0.6 } else { y + 2.6 });
    for (r, t) in [
        ([well.x, well.y - 4.6, 10.4, 1.3], 0.),
        ([well.x, well.y + 4.6, 10.4, 1.3], 0.1),
        ([well.x - 4.6, well.y, 1.3, 8.], 0.05),
    ] {
        s.block(tone(c, -12), r, bottom - 0.4, top + t);
    }
    s.block(
        [86, 142, 152],
        [well.x - 1.4, well.y, 5.4, 8.],
        bottom,
        LOW + 1.4,
    );
    for k in 0..8 {
        s.block(
            tone(c, -6),
            [well.x + 1.5 + 0.55 * k as f32, well.y, 0.56, 3.],
            bottom,
            LOW + 1.5 + 0.44 * k as f32,
        );
    }
    // And the round bit at the end, for cows. It's not a nice bit, for cows.
    let q = Vec2::new(46., 0.);
    for i in 0..26 {
        let a = TAU * (i as f32 + 0.5) / 26.;
        let p = q + Vec2::new(10. * a.cos(), 7.4 * a.sin());
        if a.cos() < -0.9 {
            continue;
        }
        let top = if now { 0.8 } else { 1.5 } + 0.2 * odd(i);
        s.placed(
            p,
            (Vec2::new(-10. * a.sin(), 7.4 * a.cos())).to_angle(),
            |s| {
                s.block(tone(c, -14), [0., 0., 2.3, 0.8], y - 1., y + top);
            },
        );
    }
    let cow = Beast {
        coat: [142, 92, 62],
        size: [1.9, 1.35, 0.7],
        horns: 0.4,
    };
    for i in 0..if now { 0 } else { 4 } {
        beast(
            s,
            cow,
            Vec2::new(56. + 2.6 * i as f32, 12. + 3. * odd(i)),
            3. + odd(i),
            y,
        );
    }
    crowd(s, if now { 7 } else { 26 }, [4., 34., 50., 8.], y);
    crowd(s, if now { 0 } else { 8 }, [-4., 9., 20., 3.], y1);
    for i in 0..s.steps(28, 20, 9) {
        let p = Vec2::from_angle(2.4 * i as f32) * (44. + 24. * odd(i));
        if on(p, half) && (p - q).length() > 16. && p.x.abs() + p.y.abs() > 48. {
            palm(s, p, y, 7. + 3. * odd(i + 3));
        }
    }
    palm(s, Vec2::new(-20., -42.), y, 12.5);
}

/// Saar. All the houses are the same: one big room and one little one in the corner. It's four thousand years old and it's an
/// estate.
pub(super) fn saar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [112., 96.];
    let y = LOW + 3.;
    let high = |p: Vec2| {
        let side = ease(0.97, 0.76, (p / Vec2::from(half)).length());
        LOW + side * (3. + 2.4 * ease(20., 5., (p - Vec2::new(8., -8.)).length()))
    };
    ground(s, half, [92, 84], high, |p, _, _| {
        mix([222, 204, 172], [202, 180, 146], 0.5 + 0.9 * slow(p, 0.06))
    });
    let c: Colour = [206, 188, 154];
    let roof: Colour = [176, 150, 104];
    // The temple, at the top, where the streets meet. It isn't straight. The sun goes down in the corner once a year.
    let t = Vec2::new(8., -8.);
    let g = y + 2.4;
    let wall = |s: &mut Site, r: [f32; 4], k: f32| {
        if now {
            s.broken(tone(c, 9), r, g - 0.6, 1.9);
        } else {
            s.block(tone(c, 9), r, g - 1.5, g + 4. + k);
        }
    };
    wall(s, [t.x, t.y - 4.6, 17., 1.], 0.);
    wall(s, [t.x, t.y + 4.6, 17., 1.], 0.06);
    wall(s, [t.x - 8., t.y, 1., 8.2], 0.03);
    wall(s, [t.x + 8., t.y - 2.6, 1., 3.2], 0.09);
    wall(s, [t.x + 8., t.y + 2.9, 1., 2.4], 0.12);
    for i in 0..3 {
        let p = t + Vec2::new(4.4 - 4.4 * i as f32, 0.);
        let hi = g + if now { 1.5 } else { 4.1 };
        if i == 0 {
            s.post(c, p, &[(0.55, g - 0.5), (0.5, hi)], 10);
        } else {
            s.block(c, [p.x, p.y, 0.9, 0.9], g - 0.5, hi);
        }
    }
    for p in [t + Vec2::new(-1.8, 0.), t + Vec2::new(1., 3.4)] {
        // An altar with the moon on. It's the wrong way up to sit in.
        s.block(tone(c, 14), [p.x, p.y, 0.8, 1.2], g - 0.3, g + 0.9);
        s.ring(tone(c, 14), p, [0.2, 0.5], g + 0.85, g + 1.1);
    }
    if !now {
        s.block(roof, [t.x - 4.4, t.y, 7.2, 9.4], g + 3.9, g + 4.5);
    }
    for i in 0..36 {
        let (col, row) = ((i % 9) as f32, (i / 9) as f32);
        let p = Vec2::new(
            -52. + 13. * col,
            -42. + 20. * row + if row > 1. { 11. } else { 0. },
        );
        if !on(p, [half[0] * 0.98, half[1]]) || (p - t).abs().cmplt(Vec2::new(17., 13.)).all() {
            continue;
        }
        let c = tone(c, (i * 7) % 19 - 9);
        let (l, w) = (11., 12.6);
        let lo = high(p).min(y + 0.4);
        if now {
            rooms(s, c, [p.x, p.y, l, w], lo, 1.5);
            s.broken(c, [p.x + 1.4, p.y - 1.6, 0.9, 7.4], lo, 1.3);
            s.broken(c, [p.x + 3.4, p.y + 1.7, 3.2, 0.9], lo, 1.2);
            continue;
        }
        for k in [-0.5, 0.5] {
            s.block(c, [p.x, p.y + k * (w - 0.9), l, 0.9], lo - 1., lo + 2.9);
            s.block(
                tone(c, 3),
                [p.x + k * (l - 0.9), p.y, 0.9, w - 1.8],
                lo - 1.,
                lo + 2.8,
            );
        }
        s.block(roof, [p.x + 3.2, p.y - 2.6, 4., 6.6], lo + 2.7, lo + 3.2);
        s.block(c, [p.x + 1.2, p.y - 2.6, 0.9, 6.4], lo - 1., lo + 2.8);
        s.light(
            OAK,
            Vec3::new(p.x - 2., lo, p.y + 0.5 * w + 0.05),
            Vec2::Y,
            [1.2, 2.1],
            false,
        );
        s.post(
            [186, 106, 76],
            p + Vec2::new(-3., -2.),
            &[(0.3, lo), (0.6, lo + 0.6), (0.3, lo + 1.1)],
            8,
        );
    }
    // The honeycomb. You get a cell each, and they just keep sticking another one on the side.
    for i in 0..19 {
        let p = Vec2::new(-32. + 3.5 * (i % 7) as f32, 58. + 4.4 * (i / 7) as f32);
        s.block(tone(c, -16), [p.x, p.y, 3.3, 4.2], y - 0.6, y + 0.9);
        s.block(SHADE, [p.x, p.y, 2.1, 2.9], y + 0.8, y + 0.96);
    }
    let high = y + 0.1;
    crowd(s, if now { 8 } else { 30 }, [0., 9.5, 100., 4.], high);
    bits(s, c, if now { 50 } else { 10 }, [10., 62., 70., 10.], y);
    for i in 0..9 {
        let p = Vec2::new(4. + 9. * i as f32, 66. - 2.6 * i as f32);
        if on(p, half) {
            palm(s, p, y, 7. + 3. * odd(i));
        }
    }
    palm(s, Vec2::new(-64., -24.), y, 11.);
}
