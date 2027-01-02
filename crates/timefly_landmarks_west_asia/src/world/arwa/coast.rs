//! Four places with their feet in the sea.
use super::*;

/// Sea that's pale by the edge and dark where you'd have to swim.
fn sea(far: f32) -> Colour {
    mix([96, 176, 176], [36, 92, 132], ease(0., 46., far))
}

/// A boat. `up` and it's got its sail on.
fn boat(s: &mut Site, p: Vec2, turn: f32, c: Colour, up: bool) {
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 10., 2.2], LOW - 0.2, LOW + 1.5, [13.5, 3.4]);
        if up {
            s.beam(
                OAK,
                Vec3::new(1., LOW + 1., 0.),
                Vec3::new(1.8, LOW + 11., 0.),
                0.24,
            );
            let (a, b) = (
                Vec3::new(-4.6, LOW + 3.2, 0.3),
                Vec3::new(5.6, LOW + 12., 0.3),
            );
            s.beam(OAK, a, b, 0.16);
            s.girder(LIME, 0.14, a, b, [LOW + 3., LOW + 3.]);
        }
    });
}

/// Qana. All the smells in Arabia had to wait here for the wind. There's a castle on top of the old volcano, called the
/// Castle of the Crow. I met the crow. It's still in charge.
pub(super) fn qana(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 230.];
    let t = Vec2::new(56., 14.);
    let butte = |p: Vec2| {
        let d = p - t;
        let a = d.y.atan2(d.x);
        d.length()
            / (118.
                * (1.
                    + 0.05 * (3. * a).sin()
                    + 0.03 * (8. * a + 1.).sin()
                    + 0.02 * (19. * a).sin()))
    };
    // How far you are from the sea. There's land in the corner behind, and the volcano's on the end of it.
    let shore = |p: Vec2| {
        let land = 0.62 * (-p.x - p.y) + 24. + 9. * (0.03 * (p.x - p.y)).sin();
        land.max(138. * (1.09 - butte(p)))
    };
    let high = |p: Vec2| {
        let b = butte(p);
        let side = ease(0.97, 0.8, (p / Vec2::from(half)).length());
        LOW + side
            * (2.6 * ease(0., 7., shore(p)) + 22. * ease(1.02, 0.84, b) + 48. * ease(0.87, 0.78, b)
                - 9. * ease(0.3, 0., b))
    };
    ground(s, half, [156, 144], high, |p, y, steep| {
        let out = shore(p);
        if out < 0. {
            return sea(-out);
        }
        let sand = mix([236, 218, 186], [206, 178, 142], ease(4., 60., out));
        let rock = mix([126, 92, 76], [152, 112, 90], ease(LOW + 8., LOW + 70., y));
        let c = mix(sand, rock, ease(LOW + 5., LOW + 14., y));
        mix(c, [92, 68, 62], ease(0.9, 1.9, steep))
    });
    let c: Colour = [146, 124, 108];
    let top = LOW + 72.6;
    for (i, (x, z, l, w)) in [
        (-52., -6., 22., 15.),
        (-40., 34., 18., 13.),
        (4., -54., 24., 14.),
        (44., 30., 15., 15.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = t + Vec2::new(x, z);
        if now {
            rooms(s, c, [p.x, p.y, l, w], top, 2.2);
        } else {
            s.block(tone(c, 5 * i as i32), [p.x, p.y, l, w], top - 2., top + 6.);
            s.merlons(
                c,
                [
                    Vec2::new(p.x - 0.5 * l, p.y + 0.5 * w - 0.3),
                    Vec2::new(p.x + 0.5 * l, p.y + 0.5 * w - 0.3),
                ],
                top + 6.,
                2.,
                [1.1, 1.1, 0.6],
            );
        }
    }
    // A lamp for the ships, so they know which rock not to hit.
    let p = t + Vec2::new(66., -14.);
    s.block(
        c,
        [p.x, p.y, 7., 7.],
        top - 3.,
        top + if now { 2.4 } else { 13. },
    );
    if !now {
        s.post(
            [246, 176, 82],
            p,
            &[(1.6, top + 13.), (1.2, top + 14.4), (0., top + 17.)],
            7,
        );
    }
    for i in 0..34 {
        let p = Vec2::new(
            -148. + 22. * (i % 9) as f32 + 4. * odd(i),
            -110. + 26. * (i / 9) as f32 + 5. * odd(i + 50),
        );
        if shore(p) < 13. || butte(p) < 1.15 || !on(p, half) {
            continue;
        }
        let y = high(p);
        let c = tone([176, 152, 126], (i as i32 * 7) % 21 - 12);
        if now {
            rooms(s, c, [p.x, p.y, 15., 12.], y, 1.3);
        } else if i % 4 == 2 {
            s.block(c, [p.x, p.y, 19., 13.], y - 1., y + 6.);
            for k in 0..5 {
                s.taper(
                    [226, 206, 162],
                    [p.x - 7. + 3.4 * k as f32, p.y + 8.6, 2.2, 1.6],
                    y,
                    y + 1.5,
                    [1., 0.8],
                );
            }
        } else {
            s.block(c, [p.x, p.y, 13., 11.], y - 1., y + 4. + 3. * odd(i));
        }
    }
    let quay = Vec2::new(-74., 124.);
    for i in 0..if now { 3 } else { 7 } {
        let p = quay + Vec2::new(17. * i as f32, 30. * odd(i));
        if shore(p) < -9. {
            boat(
                s,
                p,
                0.9 + 0.4 * odd(i),
                [[142, 102, 72], [166, 122, 84], [122, 92, 72]][i % 3],
                !now,
            );
        }
    }
    let p = Vec2::new(-104., 66.);
    crowd(
        s,
        if now { 4 } else { 34 },
        [p.x, p.y, 26., 20.],
        high(p) + 0.2,
    );
    for i in 0..if now { 0 } else { 12 } {
        let p = Vec2::new(-172. + 8. * i as f32, -24. + 4. * i as f32);
        if on(p, half) {
            camel(s, p, 0.5, high(p));
        }
    }
    let p = t + Vec2::new(18., 62.);
    bush(s, p, high(p), 8., 1);
}

/// Sharma. The turtles come back to the beach they were born on, and they only saw it once, and it was dark. I can't find my
/// other sock.
pub(super) fn sharma(s: &mut Site) {
    let half = [180., 150.];
    let shore = |x: f32| 30. + 7. * (0.035 * x).sin() + 3. * (0.09 * x).sin();
    let high = |p: Vec2| {
        let side = ease(176., 140., p.x.abs()) * ease(-146., -116., p.y);
        let back = shore(p.x) - p.y;
        LOW + side
            * (2.2 * ease(0., 24., back)
                + 2. * ease(40., 60., back)
                + 17.
                    * ease(
                        74.,
                        96.,
                        back + 7. * (0.06 * p.x).sin() + 3. * (0.19 * p.x).sin(),
                    )
                + 2. * slow(p, 0.08) * ease(50., 80., back))
    };
    ground(s, half, [140, 118], high, |p, y, steep| {
        let back = shore(p.x) - p.y;
        if back < 1. {
            let reef = ease(0.35, 0.7, slow(p + Vec2::splat(30.), 0.07)) * ease(12., 24., -back);
            return mix(sea(-back), [72, 112, 106], 0.6 * reef);
        }
        let sand = mix([206, 196, 176], [250, 244, 230], ease(2., 12., back));
        let rock = mix([202, 176, 146], [172, 146, 120], 0.5 + 0.9 * slow(p, 0.06));
        mix(
            mix(sand, rock, ease(LOW + 4., LOW + 9., y)),
            [142, 116, 98],
            ease(0.7, 1.6, steep),
        )
    });
    let shell: [Colour; 3] = [[96, 112, 76], [116, 102, 72], [82, 102, 82]];
    for i in 0..22 {
        let x = -104. + 208. * odd(i);
        let back = 5. + 30. * odd(i + 40);
        let p = Vec2::new(x, shore(x) - back);
        let y = high(p);
        // Two rows of flipper marks, like a very small tractor.
        for k in 0..if s.near() { 9 } else { 0 } {
            let z = p.y + 1.6 + k as f32 * back / 10.;
            for e in [-0.5, 0.5] {
                let q = Vec2::new(x + e, z);
                s.block(
                    [216, 206, 184],
                    [q.x, q.y, 0.34, 0.5],
                    high(q) - 0.2,
                    high(q) + 0.05,
                );
            }
        }
        s.ring([226, 216, 194], p, [1.3, 2.4], y - 0.2, y + 0.24);
        if i % 3 == 2 {
            continue;
        }
        s.placed(p, 0.5 * PI + 0.6 * odd(i) - 0.3, |s| {
            s.post(
                shell[i % 3],
                Vec2::ZERO,
                &[(0.62, y), (0.56, y + 0.3), (0.3, y + 0.52), (0., y + 0.56)],
                8,
            );
            s.block([136, 132, 102], [-0.78, 0., 0.34, 0.24], y + 0.12, y + 0.34);
            for (a, b) in [(-0.4, -0.66), (-0.4, 0.66), (0.5, -0.48), (0.5, 0.48)] {
                s.block([116, 116, 92], [a, b, 0.24, 0.5], y + 0.02, y + 0.14);
            }
        });
    }
    // The little ones, all going the same way, like somebody rang a bell.
    for i in 0..40 {
        let x = 20. + 14. * odd(i);
        let p = Vec2::new(x, shore(x) - 15. * odd(i + 50));
        let y = high(p);
        if s.full() {
            s.taper(
                [62, 66, 58],
                [p.x, p.y, 0.16, 0.2],
                y,
                y + 0.09,
                [0.08, 0.1],
            );
        }
    }
    crowd(
        s,
        3,
        [-40., -26., 10., 3.],
        high(Vec2::new(-40., -26.)) + 0.2,
    );
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(-130. + 260. * odd(i), -22. - 60. * odd(i + 30));
        if on(p, half) {
            bush(s, p, high(p), 1. + 1.2 * odd(i), i);
        }
    }
    let p = Vec2::new(70., -88.);
    bush(s, p, high(p), 9., 1);
}

/// The sea houses at Hudaydah. They've got wooden boxes on the front with holes in, so you can look at everybody and nobody
/// can look at you. I'd like one for my face.
pub(super) fn hudaydah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 100.];
    let high = |p: Vec2| {
        let side = ease(106., 84., p.x.abs()) * ease(-96., -76., p.y);
        LOW + side * 2.6 * ease(34., 29., p.y)
    };
    ground(s, half, [92, 84], high, |p, y, _| {
        if y < LOW + 0.4 && p.y > 26. {
            sea(p.y - 31.)
        } else {
            dust(p)
        }
    });
    let y = LOW + 2.6;
    s.block([196, 180, 156], [0., 30., 140., 2.4], LOW - 1., y + 0.7);
    for i in 0..9 {
        let x = -66. + 16.5 * i as f32;
        let h = [13., 16.5, 12., 17., 14., 16., 12.5, 15., 13.5][i];
        let w = 14. + 1.6 * odd(i);
        let c = tone([244, 238, 224], -5 * (i as i32 % 4));
        if now && i % 4 == 1 {
            rooms(s, tone(c, -16), [x, 6., w, 17.], y, 0.45 * h);
            continue;
        }
        s.block(c, [x, 6., w, 17.], y - 1., y + h);
        s.merlons(
            c,
            [Vec2::new(x - 0.5 * w, 14.1), Vec2::new(x + 0.5 * w, 14.1)],
            y + h,
            1.2,
            [0.7, 0.9, 0.5],
        );
        s.light(OAK, Vec3::new(x, y, 14.55), Vec2::Y, [2.4, 3.9], true);
        let wood: Colour = [[126, 86, 58], [92, 122, 112], [146, 102, 70]][i % 3];
        for f in 1..(h / 3.9) as usize {
            let b = y + 0.6 + 3.9 * f as f32;
            for k in [-1., 1.] {
                let at = x + 0.26 * w * k;
                s.block(wood, [at, 15.2, 3.4, 1.5], b - 0.3, b + 2.8);
                s.taper(
                    tone(wood, -12),
                    [at, 15.2, 3.8, 1.9],
                    b + 2.8,
                    b + 3.3,
                    [2.8, 1.],
                );
                s.taper(
                    tone(wood, -12),
                    [at, 14.9, 1.6, 0.8],
                    b - 1.,
                    b - 0.3,
                    [3.4, 1.5],
                );
                if s.near() {
                    for j in 0..4 {
                        let u = Vec3::new(at - 1.2 + 0.8 * j as f32, b + 0.6, 15.98);
                        s.patch(SHADE, u, Vec2::Y, [-0.24, 0.24], [0., 1.5]);
                    }
                }
            }
        }
    }
    for i in 0..28 {
        let p = Vec2::new(
            -66. + 15. * (i % 9) as f32 + 3. * odd(i),
            -20. - 18. * (i / 9) as f32 + 3. * odd(i + 50),
        );
        if on(p, half) {
            tall(
                s,
                tone([222, 196, 162], (i as i32 * 7) % 21 - 10),
                p,
                0.,
                [10., 9.6],
                [y, 1. + (2.3 * odd(i)).floor()],
            );
        }
    }
    minaret(s, LIME, Vec2::new(39., -12.), [y, 30.], 2.1);
    for i in 0..9 {
        let p = Vec2::new(-66. + 16. * i as f32, 46. + 15. * odd(i));
        if on(p, half) {
            boat(
                s,
                p,
                0.5 * odd(i),
                [[142, 102, 72], [72, 126, 162], [186, 96, 72]][i % 3],
                !now,
            );
        }
    }
    crowd(s, if now { 18 } else { 28 }, [0., 23., 130., 8.], y);
    for i in 0..14 {
        let p = Vec2::new(-60. + 30. * odd(i), 24. + 3. * odd(i + 9));
        s.boulder([176, 142, 96], p, y, 0.8);
    }
}

/// Mokha. There's a kind of coffee named after it, and a kind of cake. The man who first drank it is in the white mosque. He
/// was up all night, they say, and then so was everybody.
pub(super) fn mokha(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 120.];
    flat(s, half, 3., |p| {
        mix([232, 210, 174], [214, 188, 148], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 3.;
    let c: Colour = [248, 246, 238];
    s.block(c, [0., 0., 34., 26.], y - 1., y + 6.);
    s.merlons(
        c,
        [Vec2::new(-17., 12.6), Vec2::new(17., 12.6)],
        y + 6.,
        1.4,
        [0.8, 1., 0.5],
    );
    for i in 0..6 {
        s.dome_on(
            tone(c, 6),
            [-11. + 11. * (i % 3) as f32, -6. + 11. * (i / 3) as f32],
            y + 5.9,
            4.,
            3.3,
        );
    }
    for i in 0..7 {
        s.light(
            SHADE,
            Vec3::new(-12.6 + 4.2 * i as f32, y + 0.4, 13.05),
            Vec2::Y,
            [1.9, 4.],
            true,
        );
    }
    // Round and round and round. It's like a cake for somebody very important.
    let p = Vec2::new(20., 10.);
    s.block(c, [p.x, p.y, 7., 7.], y - 1., y + 8.);
    for k in 0..5 {
        let r = 3.1 - 0.36 * k as f32;
        let lo = y + 8. + 4.3 * k as f32;
        s.post(
            c,
            p,
            &[
                (r, lo - 0.1),
                (0.94 * r, lo + 3.5),
                (1.2 * r, lo + 3.6),
                (1.2 * r, lo + 4.3),
            ],
            12,
        );
        if s.near() {
            for j in 0..8 {
                let a = Vec2::from_angle(0.25 * PI * j as f32);
                let q = p + (r + 0.03) * a;
                s.light(
                    tone(c, -62),
                    Vec3::new(q.x, lo + 0.6, q.y),
                    a,
                    [0.5 * r, 2.5],
                    true,
                );
            }
        }
    }
    s.post(c, p, &[(1.5, y + 29.4), (1.3, y + 32.), (0., y + 36.)], 10);
    for i in 0..34 {
        let a = TAU * (i as f32 + 0.5) / 34.;
        let p = Vec2::from_angle(a) * Vec2::new(72. + 22. * odd(i + 3), 62. + 22. * odd(i + 9));
        if p.y > 40. && p.x.abs() < 22. {
            continue;
        }
        let c = tone([236, 224, 200], (i as i32 * 7) % 21 - 14);
        if now && i % 3 > 0 {
            rooms(s, tone(c, -16), [p.x, p.y, 13., 11.], y, 3.4 * odd(i) + 0.8);
        } else {
            tall(
                s,
                c,
                p,
                a + 0.5 * PI,
                [12., 10.],
                [y, if now { 1. } else { 2. } + (2. * odd(i)).floor()],
            );
        }
    }
    if !now {
        // Sacks. Everybody's got a sack, and everybody's talking ever so fast.
        for i in 0..46 {
            let p = Vec2::new(
                -34. + 7. * (i % 11) as f32 + 2. * odd(i),
                34. + 5. * (i / 11) as f32,
            );
            s.boulder([186, 152, 106], p, y, 0.8 + 0.4 * odd(i));
        }
        for i in 0..14 {
            camel(
                s,
                Vec2::new(-52. + 8. * i as f32, 62. + 5. * odd(i)),
                1.5,
                y,
            );
        }
    } else {
        for i in 0..9 {
            beast(
                s,
                GOAT,
                Vec2::new(-40. + 80. * odd(i), 44. + 16. * odd(i + 20)),
                6. * odd(i),
                y,
            );
        }
    }
    crowd(s, if now { 12 } else { 52 }, [0., 46., 84., 24.], y);
    for i in 0..12 {
        let p = Vec2::from_angle(0.55 * i as f32) * 52.;
        if p.y < 20. {
            palm(s, p, y, 8. + 4. * odd(i));
        }
    }
}
