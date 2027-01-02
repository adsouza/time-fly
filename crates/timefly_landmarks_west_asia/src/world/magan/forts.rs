//! Four places that didn't want anybody to come in.
use super::*;

/// A fat round tower with teeth. `lo` to the top of the teeth is `h`.
pub(in super::super) fn drum(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, h]: [f32; 2]) {
    let n = s.steps(20, 14, 8);
    s.post(c, p, &[(1.06 * r, lo - 2.), (r, lo + h - 1.2)], n);
    s.ring(tone(c, 7), p, [r - 0.9, r + 0.25], lo + h - 2., lo + h - 1.);
    for i in 0..s.steps(16, 12, 0) {
        let a = TAU * i as f32 / 12f32.max(s.steps(16, 12, 1) as f32);
        s.placed(p + (r - 0.3) * Vec2::from_angle(a), a - 0.5 * PI, |s| {
            s.block(c, [0., 0., 0.2 * r, 0.8], lo + h - 1.1, lo + h);
        });
    }
    for i in 0..if s.near() { 8 } else { 0 } {
        let a = Vec2::from_angle(0.25 * PI * i as f32 + 0.3);
        let q = p + 1.02 * r * a;
        s.light(
            SHADE,
            Vec3::new(q.x, lo + 0.66 * h, q.y),
            a,
            [0.9, 1.7],
            true,
        );
    }
}

/// Four walls with teeth on all of them.
pub(in super::super) fn box_wall(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    let (a, b) = (0.5 * l, 0.5 * w);
    let c4 = [
        Vec2::new(x - a, z + b),
        Vec2::new(x + a, z + b),
        Vec2::new(x + a, z - b),
        Vec2::new(x - a, z - b),
    ];
    for i in 0..4 {
        let (p, q) = (c4[i], c4[(i + 1) % 4]);
        let size = if i % 2 == 0 {
            [l + 1.4, 1.4]
        } else {
            [1.4, w - 1.4]
        };
        let m = 0.5 * (p + q);
        s.block(c, [m.x, m.y, size[0], size[1]], lo - 2., lo + h - 1.);
        s.merlons(c, [p, q], lo + h - 1., 2., [1.1, 1., 0.6]);
    }
}

/// Rustaq. It was a fort before anybody had thought of Oman, and every time they got a new idea they put it on top.
pub(super) fn rustaq(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [125., 125.];
    let high = |p: Vec2| LOW + 3. + 7. * ease(52., 34., (p - Vec2::new(-4., -12.)).length());
    ground(s, half, [92, 92], high, |p, _, steep| {
        let garden = mix([116, 142, 76], dust(p), ease(0., 0.5, slow(p, 0.045)));
        let c = mix(garden, dust(p), ease(76., 58., p.length()));
        mix(c, [152, 126, 102], ease(0.25, 0.7, steep))
    });
    let y = LOW + 3.;
    let c: Colour = [222, 194, 154];
    // The outside wall, which came last and goes round all the others.
    let gate = 9.;
    let ring = [
        Vec2::new(-46., 44.),
        Vec2::new(-gate, 50.),
        Vec2::new(gate, 50.),
        Vec2::new(38., 46.),
        Vec2::new(46., 4.),
        Vec2::new(40., -50.),
        Vec2::new(-12., -62.),
        Vec2::new(-52., -40.),
        Vec2::new(-56., 4.),
    ];
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if i == 1 {
            continue;
        }
        s.girder(c, 1.4, point(a, y + 7.), point(b, y + 7.), [y - 1., y - 1.]);
        s.merlons(c, [a, b], y + 7., 2., [1.1, 1., 0.6]);
        if i % 2 == 1 || i == 4 {
            drum(s, tone(c, -5), a, 4., [y, 11.]);
        }
    }
    for p in &ring[..3] {
        drum(s, tone(c, -5), *p, 4., [y, 11.]);
    }
    s.block(tone(c, 7), [0., 50., 2. * gate, 5.], y + 6., y + 9.6);
    s.block(tone(c, 7), [-5.6, 50., 6., 5.], y - 1., y + 6.1);
    s.block(tone(c, 7), [5.6, 50., 6., 5.], y - 1., y + 6.1);
    door(s, [0., 52.], y, [5., 5.4]);
    // And the inside one, which came first, and sits on a bump so it can see over.
    let y = LOW + 10.;
    let c: Colour = [206, 172, 132];
    s.block(c, [-4., -12., 34., 30.], y - 4., y + 13.);
    box_wall(s, c, [-4., -12., 34., 30.], y + 12., 3.);
    s.block(tone(c, 9), [-6., -14., 20., 17.], y + 11., y + 20.);
    box_wall(s, tone(c, 9), [-6., -14., 20., 17.], y + 19., 3.);
    for f in 0..3 {
        for i in 0..7 {
            let x = -16. + 4. * i as f32;
            s.light(
                SHADE,
                Vec3::new(x, y + 2. + 4. * f as f32, 3.06),
                Vec2::Y,
                [1.1, 2.],
                true,
            );
        }
    }
    door(s, [5., 3.2], y - 2., [3., 4.4]);
    for (p, r, h) in [
        (Vec2::new(-24., -28.), 6.5, 30.),
        (Vec2::new(15., -28.), 5.5, 23.),
        (Vec2::new(15., 5.), 5.5, 20.),
        (Vec2::new(-23., 5.), 5., 18.),
    ] {
        drum(s, tone(c, 4), p, r, [y - 3., h]);
    }
    let y = LOW + 3.;
    for i in 0..s.steps(70, 50, 22) {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * (68. + 28. * (0.618 * i as f32).fract());
        if p.y < 40. || p.x.abs() > 16. {
            palm(s, p, y, 8. + 4. * odd(i));
        }
    }
    for i in 0..12 {
        let p = Vec2::new(-44. + 8. * i as f32, 68. + 12. * odd(i));
        if p.x.abs() > 12. && on(p, half) {
            s.block(
                tone(MUD, (i as i32 * 7) % 21 - 10),
                [p.x, p.y, 6., 6.],
                y - 1.,
                y + 3. + 2. * odd(i),
            );
        }
    }
    crowd(s, if now { 20 } else { 28 }, [0., 64., 14., 18.], y);
    for i in 0..if now { 0 } else { 8 } {
        beast(
            s,
            GOAT,
            Vec2::new(-20. + 4. * i as f32, 36. + 4. * odd(i)),
            6. * odd(i),
            y,
        );
    }
}

/// Al-Hazm. The man who built it liked it so much that he's still in it. There's a little box over the door for looking down at hats. I'd have
/// looked up.
pub(super) fn hazm(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 100.];
    flat(s, half, 3., |p| {
        let gravel = mix([196, 176, 150], [172, 150, 126], 0.5 + 0.9 * slow(p, 0.06));
        mix(
            gravel,
            [122, 142, 82],
            ease(36., 48., -p.x) * ease(70., 50., p.y.abs()),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [226, 200, 162];
    let (l, w) = (38., 43.);
    // Two floors round a hole, and the hole's for the light to come down.
    for (x, z, a, b) in [
        (-11.5, 0., 15., w),
        (11.5, 0., 15., w),
        (0., -13., 8.2, w - 26.),
        (0., 13., 8.2, w - 26.),
    ] {
        s.block(c, [x, z, a, b], y - 1., y + 14.);
    }
    s.block(tone(c, -20), [0., 0., 8.2, 9.2], y - 1., y + 1.);
    box_wall(s, c, [0., 0., l, w], y + 13., 3.);
    for side in 0..4 {
        let (a, d) = if side % 2 == 0 { (l, w) } else { (w, l) };
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            for f in 0..3 {
                for i in 0..8 {
                    let u = a * ((i as f32 + 0.5) / 8. - 0.5);
                    if side == 0 && f == 0 && u.abs() < 5. {
                        continue;
                    }
                    let h = if f == 0 { 0.9 } else { 1.9 };
                    s.light(
                        SHADE,
                        Vec3::new(u, y + 2.4 + 4.2 * f as f32, 0.5 * d + 0.74),
                        Vec2::Y,
                        [0.9, h],
                        true,
                    );
                }
            }
        });
    }
    for k in [-1., 1.] {
        let p = Vec2::new(20. * k, 20. * k);
        drum(s, tone(c, 5), p, 9., [y, 19.]);
        s.post(OAK, p, &[(0.14, y + 17.), (0.1, y + 25.)], 5);
        s.block([196, 62, 56], [p.x + 1.5, p.y, 2.8, 0.1], y + 23., y + 24.8);
    }
    let z = 0.5 * w + 0.8;
    s.block(tone(c, 9), [0., z, 9., 1.4], y - 1., y + 8.6);
    door(s, [0., z + 0.75], y, [4., 5.4]);
    s.block(tone(c, 4), [0., z + 0.7, 6., 2.], y + 9.6, y + 11.6);
    for i in 0..2 {
        let p = Vec2::new(-8. + 16. * i as f32, 30.);
        s.beam(
            [72, 76, 78],
            Vec3::new(p.x, y + 1., p.y - 1.6),
            Vec3::new(p.x, y + 1.5, p.y + 1.6),
            0.5,
        );
        s.block(OAK, [p.x, p.y - 0.4, 1.2, 2.], y, y + 0.9);
    }
    // The falaj. It's a little stream that somebody's told where to go.
    s.girder(
        [226, 214, 192],
        2.,
        Vec3::new(-66., y + 0.9, 30.),
        Vec3::new(-20., y + 0.9, 27.),
        [y - 1., y - 1.],
    );
    s.girder(
        [96, 162, 172],
        0.9,
        Vec3::new(-66., y + 1.5, 30.),
        Vec3::new(-20.5, y + 1.5, 27.),
        [y, y],
    );
    for i in 0..s.steps(40, 30, 14) {
        let p = Vec2::new(
            -52. - 20. * odd(i),
            -52. + 104. * (0.618 * i as f32).fract(),
        );
        if on(p, half) && (p.y - 29.).abs() > 3. {
            palm(s, p, y, 8. + 4. * odd(i + 5));
        }
    }
    for i in 0..s.steps(16, 12, 5) {
        let p = Vec2::new(36. + 36. * odd(i), -48. + 90. * odd(i + 20));
        if on(p, half) {
            thorn(s, p, y, 4. + 2. * odd(i));
        }
    }
    crowd(s, if now { 14 } else { 22 }, [0., 42., 30., 14.], y);
}

/// Salut. They say King Solomon stopped here for the night on his flying carpet and ordered a thousand streams. I've had a bed
/// like that, where you can't stop thinking of things.
pub(super) fn salut(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 140.];
    let hill = Vec2::new(30., 24.);
    let lump = |p: Vec2| {
        let d = p - Vec2::new(0., -20.);
        let a = d.y.atan2(d.x);
        (d / hill).length() / (1.5 + 0.09 * (3. * a).sin() + 0.06 * (7. * a + 1.).sin())
    };
    let high = |p: Vec2| LOW + 3. + 13. * ease(1.25, 0.86, lump(p)) + 5. * ease(0.9, 0.72, lump(p));
    ground(s, half, [120, 112], high, |p, _, steep| {
        let field = mix([126, 146, 82], dust(p), ease(-0.3, 0.2, slow(p, 0.04)));
        let c = if now {
            mix(dust(p), [172, 146, 118], 0.4)
        } else {
            field
        };
        let c = mix(c, dust(p), ease(1.9, 1.5, lump(p)));
        mix(c, [142, 118, 100], ease(0.3, 0.9, steep))
    });
    let c: Colour = [196, 172, 142];
    let y = LOW + 21.;
    let at = |i: usize| {
        Vec2::new(0., -20.) + Vec2::from_angle(TAU * (i as f32 + 0.31) / 14.) * Vec2::new(27.5, 22.)
    };
    for i in 0..14 {
        let (a, b) = (at(i), at(i + 1));
        let h = if now { 1.6 + 2. * odd(i) } else { 8. };
        if i == 3 {
            continue;
        }
        s.girder(
            tone(c, (i as i32 * 5) % 13 - 6),
            2.6,
            point(a, y + h),
            point(b, y + h),
            [y - 7., y - 7.],
        );
    }
    for i in [3, 4, 9] {
        let p = at(i);
        let h = if now { 4. } else { 12. };
        s.block(tone(c, 6), [p.x, p.y, 7., 7.], y - 7., y + h);
        if !now {
            s.merlons(
                c,
                [
                    Vec2::new(p.x - 3.4, p.y + 3.1),
                    Vec2::new(p.x + 3.4, p.y + 3.1),
                ],
                y + h,
                1.7,
                [0.9, 0.9, 0.6],
            );
        }
    }
    for i in 0..11 {
        let p = Vec2::new(-14. + 9.4 * (i % 4) as f32, -32. + 11. * (i / 4) as f32);
        let c = tone(c, (i as i32 * 7) % 17 - 4);
        if now {
            rooms(s, c, [p.x, p.y, 8., 8.6], y, 1.2 + 0.6 * odd(i));
        } else {
            s.block(c, [p.x, p.y, 8., 8.6], y - 1., y + 4. + 3.4 * odd(i));
        }
    }
    // A round tower that was already old when the castle was new. It's got a well in the middle and a moat that isn't wet.
    let p = Vec2::new(66., 34.);
    let y0 = LOW + 3.;
    let d: Colour = [172, 154, 132];
    let h = if now { 1.5 } else { 2.6 };
    s.ring(d, p, [9.6, 12.], y0 - 1., y0 + h);
    s.ring(tone(d, 12), p, [1.4, 2.6], y0 - 1., y0 + h);
    s.ring(tone(d, -20), p, [15., 18.5], y0 - 1., y0 + 0.7);
    for i in 0..5 {
        let a = 0.4 * PI * i as f32 + 0.17;
        let u = Vec2::from_angle(a);
        s.girder(
            d,
            1.1,
            point(p + 2.4 * u, y0 + 0.9 * h),
            point(p + 10. * u, y0 + 0.9 * h),
            [y0 - 1., y0 - 1.],
        );
    }
    let houses = if now { 9 } else { 26 };
    for i in 0..houses {
        let a = 0.35 + 2.6 * (i as f32 + 0.5) / houses as f32;
        let p = Vec2::from_angle(a) * (54. + 22. * odd(i + 3)) + Vec2::new(-20., -14.);
        if (p - Vec2::new(66., 34.)).length() < 26. || lump(p) < 1.5 || !on(p, half) {
            continue;
        }
        let c = tone(c, (i as i32 * 7) % 17 - 4);
        if now {
            rooms(s, c, [p.x, p.y, 10., 8.], y0, 0.9);
        } else {
            s.block(c, [p.x, p.y, 9., 7.6], y0 - 1., y0 + 3.4 + 1.5 * odd(i));
        }
    }
    for i in 0..s.steps(46, 32, 12) {
        let p = Vec2::new(
            -104. + 200. * (0.618 * i as f32).fract(),
            40. + 52. * odd(i),
        );
        if !on(p, half) || (p - Vec2::new(66., 34.)).length() < 22. {
            continue;
        }
        if now {
            thorn(s, p, y0, 3. + 2. * odd(i));
        } else {
            palm(s, p, y0, 7. + 4. * odd(i));
        }
    }
    crowd(s, if now { 5 } else { 24 }, [6., 24., 50., 12.], y0);
    bush(s, Vec2::new(-4., -24.), y - 1., 15., 1);
}

/// Babak's castle. There's only one way up, and it goes through a crack so thin you have to go one at a time and breathe in.
/// He stayed up there for twenty years saying no.
pub(super) fn babak(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let t = Vec2::new(-6., -14.);
    let edge = |p: Vec2| {
        let d = (p - t) / Vec2::new(1.5, 1.);
        let a = d.y.atan2(d.x);
        d.length()
            / (40.
                * (1.
                    + 0.1 * (2. * a + 0.6).sin()
                    + 0.07 * (5. * a).sin()
                    + 0.05 * (11. * a + 1.).sin()
                    + 0.03 * (23. * a).sin()))
    };
    let high = |p: Vec2| {
        let side = ease(186., 140., p.x.abs()) * ease(166., 120., p.y.abs());
        let e = edge(p);
        let knee = 26. * ease(3.1, 1.5, e) + 5. * slow(p, 0.06) * ease(1.1, 1.6, e);
        LOW + side * (6. + knee + 46. * ease(1.28, 0.98, e) + 14. * ease(0.74, 0.6, e))
    };
    ground(s, half, [156, 140], high, |p, y, steep| {
        let green = mix([106, 136, 72], [156, 150, 92], 0.5 + 0.9 * slow(p, 0.05));
        let bald = mix(green, [162, 148, 116], ease(LOW + 60., LOW + 86., y));
        mix(bald, [136, 126, 118], ease(0.7, 1.5, steep))
    });
    let c: Colour = [178, 158, 132];
    let y = LOW + 92.;
    // The top house, and it's the boss's.
    for (i, [x, z, l, w, h]) in [
        [-14., -20., 20., 13., 11.],
        [6., -18., 17., 15., 8.],
        [-8., -6., 24., 9., 6.],
        [20., -12., 9., 9., 12.],
    ]
    .into_iter()
    .enumerate()
    {
        let c = tone(c, (i as i32 * 5) % 13 - 6);
        let lo = y.min(high(Vec2::new(x, z))) - 3.;
        if now && i != 3 {
            rooms(s, c, [x, z, l, w], y, 0.4 * h);
            continue;
        }
        let top = y + if now { 0.7 * h } else { h };
        s.block(c, [x, z, l, w], lo, top);
        if !now {
            s.merlons(
                c,
                [
                    Vec2::new(x - 0.5 * l, z + 0.5 * w - 0.4),
                    Vec2::new(x + 0.5 * l, z + 0.5 * w - 0.4),
                ],
                top,
                1.9,
                [1., 1., 0.6],
            );
        }
        for k in 0..(l / 4.) as usize {
            let u = x - 0.5 * l + 4. * (k as f32 + 0.5);
            s.light(
                SHADE,
                Vec3::new(u, y + 2., z + 0.5 * w + 0.04),
                Vec2::Y,
                [1., 1.9],
                true,
            );
        }
    }
    // A wall with its toes on the very edge, and round towers wherever it gets worried.
    let y = LOW + 78.;
    let n = 18;
    let at = |i: usize| {
        let a = TAU * (i as f32 + 0.37) / n as f32;
        t + 34. * Vec2::from_angle(a) * Vec2::new(1.5, 1.)
    };
    for i in 0..n {
        if i == 4 {
            continue;
        }
        let (a, b) = (at(i), at(i + 1));
        let h = |i: usize| if now { 1.5 + 3. * odd(i % n) } else { 7. };
        s.girder(
            tone(c, (i as i32 * 5) % 13 - 6),
            1.5,
            point(a, y + h(i)),
            point(b, y + h(i + 1)),
            [y - 8., y - 8.],
        );
        if i % 3 == 1 {
            let h = if now { 5. + 3. * odd(i) } else { 11. };
            s.post(
                tone(c, 5),
                a,
                &[(3.4, y - 10.), (3.1, y + h)],
                s.steps(14, 10, 7),
            );
        }
    }
    for k in [4, 5] {
        let p = at(k);
        s.post(
            tone(c, 9),
            p,
            &[(3., y - 10.), (2.8, y + if now { 8. } else { 12. })],
            s.steps(14, 10, 7),
        );
    }
    // The steps. I counted them, and then I lost count, and then I flew.
    let foot = 0.5 * (at(4) + at(5));
    for i in 0..s.steps(44, 30, 12) {
        let f = i as f32 / s.steps(44, 30, 12) as f32;
        let p = foot + Vec2::new(10. * (9. * f).sin(), 2. + 66. * f);
        let y = high(p);
        s.block(tone(c, 14), [p.x, p.y, 3.4, 2.4], y - 2., y + 0.7);
    }
    for i in 0..s.steps(230, 130, 40) {
        let p = Vec2::new(
            -142. + 284. * (0.618 * i as f32).fract(),
            -128. + 256. * (i as f32 + 0.5) / s.steps(230, 130, 40) as f32,
        );
        if edge(p) > 1.5 && on(p, half) && (p.x - foot.x).abs() > 16. {
            bush(s, p, high(p), 4. + 4. * odd(i), i);
        }
    }
    let p = foot + Vec2::new(16., 54.);
    crowd(
        s,
        if now { 9 } else { 6 },
        [p.x, p.y, 9., 7.],
        high(p) + 0.6,
    );
    bush(s, Vec2::new(-36., -14.), y - 1., 31., 1);
}
