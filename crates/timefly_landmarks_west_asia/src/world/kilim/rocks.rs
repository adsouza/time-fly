//! Rocks. People have cut doors in them, or faces on them, or they've just sat on top and said it's theirs.
use super::*;

/// Amasya. The kings of Pontus are in holes in the cliff, very high up, with the best view in town. Then the town went and had a better one, of them.
pub(super) fn amasya(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [240., 215.];
    let river = |x: f32| 98. + 9. * (0.014 * x).sin();
    let high = |p: Vec2| {
        let d = (p.y - river(p.x)).abs();
        let cliff =
            26. * ease(40., 14., p.y) + 40. * ease(2., -46., p.y) + 50. * ease(-44., -120., p.y);
        let side = ease(230., 120., p.x.abs());
        LOW + 5. - 4.2 * ease(23., 16., d)
            + cliff * (0.25 + 0.75 * side)
            + 5. * slow(p, 0.05) * ease(20., -20., p.y)
    };
    ground(s, half, [132, 124], high, |p, _, steep| {
        if (p.y - river(p.x)).abs() < 18. {
            return [86, 128, 112];
        }
        let hill = mix([132, 136, 88], [178, 158, 122], 0.5 + 0.9 * slow(p, 0.05));
        mix(
            mix([200, 186, 158], hill, ease(44., 30., p.y)),
            [186, 168, 144],
            ease(0.5, 0.95, steep),
        )
    });
    let c: Colour = [214, 196, 168];
    // Five kings. Some of them are up their own stairs, and two have got a secret tunnel. I came in the front.
    for (i, (x, z, w, h)) in [
        (-74., 0., 11., 12.),
        (-54., -3., 12., 13.),
        (-34., -2., 11., 12.),
        (22., -6., 15., 15.),
        (46., -4., 12., 13.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let g = high(p + 9. * Vec2::Y) + 1.;
        let c = tone(c, if now { -9 } else { 7 } + 2 * i as i32);
        s.block(tone(c, -10), [x, z, w + 9., 15.], g - 14., g + h + 3.);
        s.block(tone(SHADE, 12), [x, z + 7.2, w + 2.4, 1.], g, g + h + 1.);
        s.block(c, [x, z + 9., w, 5.], g - 1., g + h - 1.4);
        s.post(
            c,
            Vec2::new(x, z + 9.),
            &[(0.5 * w, g + h - 1.5), (0.34 * w, g + h - 0.4), (0., g + h)],
            8,
        );
        s.light(
            SHADE,
            Vec3::new(x, g + 0.42 * h, z + 11.56),
            Vec2::Y,
            [2.2, 3.2],
            true,
        );
        s.block(tone(c, -3), [x, z + 11., w + 9., 9.], g - 12., g);
        if !now && i % 2 == 0 {
            for k in 0..4 {
                s.post(
                    MARBLE,
                    Vec2::new(x - 0.4 * w + 0.266 * w * k as f32, z + 13.4),
                    &[(0.5, g - 0.2), (0.42, g + h - 2.4)],
                    s.steps(9, 6, 4),
                );
            }
            s.block(
                tone(MARBLE, 5),
                [x, z + 13.4, w + 1., 1.6],
                g + h - 2.5,
                g + h - 1.2,
            );
        }
    }
    let a = (Vec2::new(-28., 12.), Vec2::new(14., 8.));
    for i in 0..16 {
        let p = a.0.lerp(a.1, i as f32 / 15.);
        let g = high(p);
        s.block(
            tone(c, (i * 5) % 9 - 4),
            [p.x, p.y, 3., 3.4],
            g - 2.,
            g + 0.9,
        );
    }
    castle(s, now, &high);
    // The wooden houses. They stick out over the river, so you could fish from your bed.
    for i in 0..19 {
        let x = -152. + 17. * i as f32;
        let z = river(x) - 26.;
        let g = LOW + 5.;
        let h = if now { 7.6 } else { 4. };
        s.block(
            tone([176, 160, 136], (i * 5) % 11 - 5),
            [x, z + 3., 14.6, 11.],
            g - 5.,
            g + 1.2,
        );
        if !now {
            s.block(
                tone([206, 180, 140], (i * 7) % 17 - 8),
                [x, z, 13., 11.],
                g,
                g + h,
            );
            continue;
        }
        s.block(
            tone([242, 234, 216], (i * 7) % 11 - 6),
            [x, z, 14., 11.],
            g + 1.1,
            g + 4.4,
        );
        s.block(
            tone([242, 234, 216], (i * 7) % 11 - 3),
            [x, z + 1., 14., 12.4],
            g + 4.3,
            g + h,
        );
        s.block([112, 78, 54], [x, z + 1., 14.3, 12.7], g + 4.1, g + 4.5);
        for v in [g + 1.9, g + 5.1] {
            let out = if v > g + 4. { 7.2 } else { 5.5 };
            panes(
                s,
                [98, 68, 50],
                [Vec2::new(x - 6., z + out), Vec2::new(x + 6., z + out)],
                Vec2::Y,
                5,
                v,
                [1.1, 1.7],
            );
        }
        s.ridged(
            tone(TILE, (i * 5) % 17 - 9),
            [x, z + 0.6, 16., 14.4],
            g + h - 0.1,
            2.4,
        );
    }
    for i in 0..46 {
        let x = -198. + 17.6 * (i % 23) as f32;
        let p = Vec2::new(
            x + 3. * odd(i),
            river(x) + 34. + 22. * (i / 23) as f32 + 3. * odd(i + 4),
        );
        if on(1.1 * p, half) {
            cottage(s, p, LOW + 5., i);
        }
    }
    if now {
        minaret(
            s,
            [222, 206, 182],
            Vec2::new(-4., 52.),
            LOW + 5.,
            [1.1, 24.],
        );
        s.block([218, 202, 176], [-15., 50., 15., 14.], LOW + 2., LOW + 11.6);
        s.dome_on(LEAD, [-15., 50.], LOW + 11.5, 6., 4.2);
    }
    for i in 0..s.steps(90, 60, 16) {
        let p = Vec2::new(-200. + 400. * odd(i), -170. + 150. * odd(i + 45));
        if on(1.1 * p, half) && !(p.x.abs() < 92. && p.y > -28.) && !(p.x.abs() < 96. && p.y < -96.)
        {
            bush(s, p, high(p) - 0.3, 3. + 3. * odd(i), i);
        }
    }
    crowd(s, 20, [0., 62., 120., 5.], LOW + 5.);
    for i in 0..3 {
        let x = -90. + 84. * i as f32;
        canoe(s, Vec2::new(x, river(x)), 0.1, LOW + 0.8);
    }
}

/// The castle on top of Amasya. I don't know why anybody attacked it. You'd have to go up there.
fn castle(s: &mut Site, now: bool, high: &impl Fn(Vec2) -> f32) {
    let c: Colour = [186, 166, 138];
    let at = [
        [-82., -112.],
        [-40., -104.],
        [6., -110.],
        [52., -104.],
        [88., -116.],
    ]
    .map(Vec2::from);
    for w in at.windows(2) {
        let g = high(w[0]).min(high(w[1]));
        walls(
            s,
            c,
            w,
            [g - 9., g + if now { 7. } else { 10. }],
            15.,
            &[0.],
        );
    }
    for (i, p) in at.into_iter().enumerate() {
        let g = high(p);
        keep(
            s,
            tone(c, 3 * i as i32 - 6),
            [p.x, p.y, 10.],
            g - 9.,
            g + if now && i % 2 == 1 { 8. } else { 14. },
        );
    }
    // The flagpole's the highest thing there is. I've been on it. It wobbles.
    let g = high(at[2]);
    s.block(
        [196, 196, 198],
        [at[2].x, at[2].y, 0.4, 0.4],
        g + 12.,
        g + 27.,
    );
    s.block(
        [198, 46, 46],
        [at[2].x + 3., at[2].y, 5.6, 0.14],
        g + 22.6,
        g + 26.6,
    );
}

/// The Midas Monument. It's the front of a house, with a whole cliff instead of a house. Midas could turn anything into gold by touching it, so he couldn't ever have had a cat.
pub(super) fn midas(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [125., 115.];
    let high = |p: Vec2| {
        let top = ease(6., -6., p.y + 4. * (0.06 * p.x).sin() + 5. * slow(p, 0.08))
            * ease(104., 74., p.x.abs());
        LOW + 2.5 + 15. * top + 1.6 * slow(p, 0.06)
    };
    ground(s, half, [140, 128], high, |p, _, steep| {
        mix(
            mix([156, 158, 98], [188, 170, 122], 0.5 + 0.9 * slow(p, 0.07)),
            [206, 184, 150],
            ease(0.5, 0.9, steep),
        )
    });
    let y = LOW + 2.5;
    let c: Colour = if now {
        [214, 188, 148]
    } else {
        [230, 206, 164]
    };
    s.block(tone(c, -8), [0., -2., 21., 18.], y - 3., y + 14.4);
    s.taper(
        tone(c, -8),
        [0., -2., 21., 18.],
        y + 14.3,
        y + 18.6,
        [0.6, 18.],
    );
    for i in 0..26 {
        let k = i as f32;
        let x = if i % 2 == 0 { -1. } else { 1. } * (13. + 2.9 * (k / 2.).floor());
        let r = 3.6 + 2. * odd(i);
        s.boulder(
            tone(c, (i as i32 * 7) % 19 - 14),
            Vec2::new(x, 3. - 4. * odd(i + 4)),
            y - 2. + 4. * odd(i + 2),
            r,
        );
    }
    let f = 7.04;
    let at = |u: f32, v: f32, d: f32| Vec3::new(u, y + v, f + d);
    s.block(c, [0., 6.6, 17.6, 0.9], y - 1., y + 13.6);
    // The pattern. It goes round and round and you end up where you started, like a rug. I've followed it on foot.
    if s.near() {
        let ink = tone(c, -34);
        for i in 0..6 {
            for j in 0..5 {
                let (u, v) = (-6.9 + 2.76 * i as f32, 1.1 + 2.36 * j as f32);
                if j < 2 && (i == 2 || i == 3) {
                    continue;
                }
                s.patch(ink, at(u, v, 0.05), Vec2::Y, [-1.05, 1.05], [0.86, 1.2]);
                s.patch(ink, at(u, v, 0.05), Vec2::Y, [-0.17, 0.17], [0., 2.06]);
                for (a, b) in [(-1.05, 0.), (0.72, 1.72)] {
                    s.patch(ink, at(u, v, 0.05), Vec2::Y, [a, a + 0.33], [b, b + 0.9]);
                }
            }
        }
        for (k, v) in [(0., 12.9), (0.3, 0.3)] {
            s.patch(
                tone(c, 9),
                at(0., v, 0.06 + 0.02 * k),
                Vec2::Y,
                [-8.7, 8.7],
                [0., 0.55],
            );
        }
    }
    for k in [-1., 1.] {
        s.placed(Vec2::new(4.5 * k, 7.2), 0., |s| {
            s.beam(
                tone(c, 10),
                Vec3::new(-4.6 * k, y + 17.8, 0.),
                Vec3::new(4.7 * k, y + 13.6, 0.),
                0.9,
            )
        });
        s.post(
            tone(c, 12),
            Vec2::new(0.9 * k, 7.2),
            &[(0.3, y + 17.4), (0.9, y + 18.2), (0.3, y + 19.)],
            8,
        );
    }
    // The door. It doesn't go anywhere. On special days they'd put a lady in it, made of stone, and then she'd go home.
    s.block(tone(c, 9), [0., 7.1, 4.6, 0.8], y - 0.5, y + 5.2);
    s.light(
        SHADE,
        Vec3::new(0., y + 0.4, 7.54),
        Vec2::Y,
        [2.4, 3.8],
        false,
    );
    if !now {
        s.post(
            [196, 142, 92],
            Vec2::new(0., 8.1),
            &[(0.6, y), (0.45, y + 1.6), (0.3, y + 2.2)],
            8,
        );
        s.boulder([216, 172, 112], Vec2::new(0., 8.1), y + 2.1, 0.34);
        for k in 0..2 {
            s.post(
                [172, 176, 180],
                Vec2::new(-4. + 8. * k as f32, 11.),
                &[(0.5, y - 0.2), (0.5, y + 0.9), (0.9, y + 1.1)],
                8,
            );
            s.post(
                [242, 156, 62],
                Vec2::new(-4. + 8. * k as f32, 11.),
                &[(0.5, y + 1.), (0., y + 2.3)],
                6,
            );
        }
    }
    s.block(tone(c, -3), [0., 12.5, 24., 10.], y - 3., y + 0.66);
    for i in 0..26 {
        let p = Vec2::new(
            -92. + 23. * (i % 9) as f32 + 5. * odd(i),
            44. + 23. * (i / 9) as f32 + 5. * odd(i + 3),
        );
        if on(1.14 * p, half) && p.x.abs() > 12. {
            if now {
                cottage(s, p, high(p), i);
            } else {
                let g = high(p);
                s.block(
                    tone([196, 166, 124], (i as i32 * 5) % 15 - 7),
                    [p.x, p.y, 8., 7.],
                    g - 2.,
                    g + 2.6,
                );
                s.ridged(
                    tone([186, 158, 98], (i as i32 * 7) % 15 - 7),
                    [p.x, p.y, 9.2, 8.4],
                    g + 2.5,
                    2.8,
                );
            }
        }
    }
    for i in 0..s.steps(60, 40, 12) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.86 * (i as f32 / 60.).sqrt());
        if !(p.x.abs() < 40. && p.y.abs() < 26.) && (p.y < -22. || p.x.abs() > 90.) {
            pine(s, p, high(p), [1.6, 6. + 3. * odd(i)], i);
        }
    }
    let t = Vec2::new(-62., -46.);
    bush(s, t, high(t) - 0.2, 14., 1);
    crowd(
        s,
        if now { 12 } else { 24 },
        [0., 17., 26., 8.],
        high(Vec2::new(0., 17.)) + 0.1,
    );
    for i in 0..9 {
        let p = Vec2::new(30. + 40. * odd(i), 20. + 15. * odd(i + 2));
        beast(s, SHEEP, p, 6. * odd(i), high(p));
    }
}

/// Van Fortress. It's a rock that's more than a kilometre long, all on its own, by a lake. If you were a king you'd have it too.
pub(super) fn van(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [748., 330.];
    let crest = |x: f32| -46. + 16. * (0.006 * x).sin();
    let high = |p: Vec2| {
        let along = ease(672., 560., p.x.abs());
        let d = p.y - crest(p.x);
        let rise = ease(46., 24., d) * ease(-128., -30., d);
        let lump = 0.74 + 0.2 * (0.011 * p.x + 0.8).sin() + 0.1 * (0.031 * p.x).sin();
        LOW + 3. + 92. * along * rise * lump + 2. * slow(p, 0.02)
    };
    ground(s, half, [200, 124], high, |p, _, steep| {
        let low = if now {
            mix([176, 156, 106], [142, 150, 92], 0.5 + 0.9 * slow(p, 0.016))
        } else {
            mix([132, 158, 92], [176, 166, 108], 0.5 + 0.9 * slow(p, 0.016))
        };
        mix(low, [204, 180, 146], ease(0.35, 0.75, steep))
    });
    let c: Colour = [206, 184, 150];
    let line: Vec<Vec2> = (0..23)
        .map(|i| {
            let x = -528. + 48. * i as f32;
            Vec2::new(x, crest(x) + 2.)
        })
        .collect();
    for (i, w) in line.windows(2).enumerate() {
        let g = high(w[0]).min(high(w[1]));
        let h = if now {
            [7., 3., 9., 5., 2.][i % 5]
        } else {
            11.
        };
        walls(
            s,
            tone(c, if now { -10 } else { 8 } + (i as i32 * 5) % 9),
            w,
            [g - 14., g + h],
            24.,
            &[0.],
        );
        if i % 3 == 0 {
            keep(
                s,
                tone(c, 4),
                [w[0].x, w[0].y, 13.],
                high(w[0]) - 12.,
                high(w[0]) + if now { 9. } else { 17. },
            );
        }
    }
    // The king's house. He's called Menua or Argishti or Sarduri, depending when you knock.
    let m = Vec2::new(10., crest(10.) - 16.);
    let g = high(m);
    for (x, w, h) in [(-34., 24., 12.), (0., 32., 20.), (34., 24., 12.)] {
        if now {
            s.broken(tone([196, 158, 112], 3), [m.x + x, m.y, w, 3.], g - 6., 7.);
        } else {
            s.block(
                tone([212, 176, 128], x as i32 / 8),
                [m.x + x, m.y, w, 20.],
                g - 14.,
                g + h,
            );
            s.block(
                tone([212, 176, 128], 12),
                [m.x + x, m.y, w + 1., 21.],
                g + h - 0.1,
                g + h + 1.2,
            );
        }
    }
    if now {
        // There was a mosque up here too, later on. This is the bit you can still see.
        let t = Vec2::new(118., crest(118.) - 6.);
        let g = high(t);
        s.post([222, 204, 168], t, &[(2.4, g - 6.), (2.2, g + 24.)], 10);
        s.post([126, 112, 96], t, &[(2.9, g + 23.9), (0., g + 31.)], 10);
    }
    // Holes for the kings. This one's got the longest letter anybody here ever wrote. It's mostly about who he beat.
    for i in 0..8 {
        let x = -250. + 62. * i as f32;
        let z = crest(x) + 36.;
        let g = high(Vec2::new(x, z + 8.)) + 7.;
        s.block(tone(c, -7 + 2 * i), [x, z, 26., 15.], g - 16., g + 11.);
        s.light(
            SHADE,
            Vec3::new(x, g + 0.6, z + 7.56),
            Vec2::Y,
            [5., 6.6],
            false,
        );
        s.block(tone(c, 6), [x, z + 10., 22., 6.], g - 16., g + 0.6);
        for k in 0..if s.near() && i == 1 { 7 } else { 0 } {
            for v in [-8.6, 8.6] {
                s.patch(
                    tone(c, -44),
                    Vec3::new(x + v, g + 1.2 + 1.1 * k as f32, z + 7.58),
                    Vec2::Y,
                    [-3., 3.],
                    [0., 0.5],
                );
            }
        }
    }
    town(s, now, &high);
    // The big stones on the end. They've each got writing on, and it says the same thing six times. I think he was worried nobody was listening.
    let e = Vec2::new(-690., -40.);
    let g = high(e);
    s.block([216, 206, 190], [e.x, e.y, 47., 13.], g - 3., g + 4.);
    for i in 0..s.steps(130, 80, 20) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.87 * (i as f32 / 130.).sqrt());
        let d = p.y - crest(p.x);
        if d < -140. || p.x.abs() > 690. || now && d > 250. {
            pine(s, p, high(p), [2.6, 14. + 8. * odd(i)], i);
        }
    }
    let q = Vec2::new(40., 62.);
    crowd(s, 24, [q.x, q.y, 120., 12.], high(q) + 0.3);
}

/// The town under the rock. It was full of people until 1915, and then it wasn't. It's grass now. I don't do jokes here.
fn town(s: &mut Site, now: bool, high: &impl Fn(Vec2) -> f32) {
    let c: Colour = [206, 178, 136];
    for i in 0..120 {
        let p = Vec2::new(
            -360. + 48. * (i % 16) as f32 + 9. * odd(i),
            74. + 26. * (i / 16) as f32 + 6. * odd(i + 7),
        );
        let mosque = [
            Vec2::new(-210., 130.),
            Vec2::new(150., 176.),
            Vec2::new(226., 160.),
        ]
        .iter()
        .any(|m| (p - *m).length() < 36.);
        if mosque || !on(1.1 * p, [748., 330.]) {
            continue;
        }
        let g = high(p);
        let w = 15. + 6. * odd(i + 1);
        if now {
            if i % 2 == 0 {
                s.broken(
                    tone(c, (i as i32 * 5) % 13 - 8),
                    [p.x, p.y, w, 1.6],
                    g - 1.,
                    1.5,
                );
            }
        } else {
            s.block(
                tone(c, (i as i32 * 7) % 19 - 9),
                [p.x, p.y, w, 13.],
                g - 2.,
                g + 4. + 2. * odd(i),
            );
        }
    }
    if !now {
        return;
    }
    let p = Vec2::new(-210., 130.);
    let g = high(p);
    s.broken([196, 150, 112], [p.x, p.y, 26., 2.], g - 1., 4.);
    s.post(
        [186, 128, 94],
        p + Vec2::new(-15., -10.),
        &[(2.6, g - 1.), (2.1, g + 21.)],
        10,
    );
    for (i, x) in [150., 226.].into_iter().enumerate() {
        let p = Vec2::new(x, 176. - 16. * i as f32);
        let g = high(p);
        s.block(
            if i == 0 {
                [212, 190, 158]
            } else {
                [226, 216, 198]
            },
            [x, p.y, 19., 19.],
            g - 2.,
            g + 10.,
        );
        s.post([196, 176, 148], p, &[(8.6, g + 9.9), (8.6, g + 12.6)], 12);
        s.dome_on([172, 158, 140], [x, p.y], g + 12.5, 8.2, 5.6);
        minaret(s, [196, 158, 128], p + Vec2::new(11., 11.), g, [1.3, 27.]);
        arches(
            s,
            SHADE,
            [p + Vec2::new(-8., 9.5), p + Vec2::new(8., 9.5)],
            Vec2::Y,
            3,
            g + 0.6,
            [2.4, 4.6],
        );
    }
}

/// Bodrum Castle. There was a Wonder of the World up the road, and the knights took it to bits to make this. Then they wrote their names on it.
pub(super) fn bodrum(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 180.];
    let isle = [
        [-76., 30.],
        [-62., -40.],
        [-46., -66.],
        [-50., -190.],
        [110., -190.],
        [84., -110.],
        [100., -50.],
        [96., 20.],
        [84., 78.],
        [20., 84.],
        [-40., 62.],
    ];
    let high = |p: Vec2| {
        let d = inside(&isle, p) + 3. * slow(p, 0.06);
        LOW + 4. * ease(-2., 5., d) + 17. * ease(4., 42., d) * ease(-52., -24., p.y)
    };
    ground(s, half, [130, 122], high, |p, _, _| {
        let d = inside(&isle, p) + 3. * slow(p, 0.06);
        mix(
            sea(-d),
            mix([196, 178, 138], [142, 148, 96], 0.5 + 0.9 * slow(p, 0.05)),
            ease(-2., 2., d),
        )
    });
    let c: Colour = [196, 184, 158];
    let y = LOW + 4.;
    let outer = [
        [-64., 26.],
        [-54., -36.],
        [-38., -50.],
        [26., -54.],
        [84., -44.],
        [84., 16.],
        [72., 66.],
        [18., 72.],
        [-34., 52.],
        [-64., 26.],
    ]
    .map(Vec2::from);
    walls(s, c, &outer, [y - 5., y + 9.], 18., &[0.]);
    let inner = [
        [-34., 20.],
        [-28., -18.],
        [14., -26.],
        [52., -14.],
        [50., 28.],
        [12., 40.],
        [-34., 20.],
    ]
    .map(Vec2::from);
    walls(s, tone(c, 6), &inner, [y - 2., y + 20.5], 16., &[0.]);
    s.block(tone(c, -5), [10., 8., 62., 42.], y - 4., y + 17.7);
    // Everybody brought a tower. There's a French one and an Italian one and a German one and a Spanish one with a snake on, and the English one's got a lion. They wouldn't share.
    for (i, (x, z, w, h)) in [
        (22., -6., 14., 43.),
        (4., 0., 13., 38.),
        (52., -14., 12., 31.),
        (-34., 20., 12., 28.),
        (50., 30., 18., 29.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = tone(c, 5 * i as i32 - 8);
        keep(s, c, [x, z, w], y - 3., y + h);
        for v in [Vec2::Y, -Vec2::Y] {
            for k in 0..if s.near() { 2 } else { 0 } {
                let q = Vec2::new(x, z) + (0.5 * w + 0.05) * v;
                s.light(
                    SHADE,
                    Vec3::new(q.x, y + h - 6. - 6. * k as f32, q.y),
                    v,
                    [1.1, 2.2],
                    true,
                );
            }
            let q = Vec2::new(x + 3., z) + (0.5 * w + 0.06) * v;
            let ink = [
                [62, 92, 162],
                [196, 52, 46],
                [226, 206, 112],
                [72, 132, 92],
                [206, 62, 56],
            ][i];
            s.patch(
                ink,
                Vec3::new(q.x, y + h - 9., q.y),
                v,
                [-0.8, 0.8],
                [0., 2.],
            );
        }
    }
    s.block([176, 176, 180], [22., -6., 0.4, 0.4], y + 42., y + 56.);
    s.block([202, 46, 46], [24.9, -6., 5.4, 0.14], y + 51.6, y + 55.6);
    let b = y + 17.7;
    s.block(tone(c, 9), [-12., 16., 20., 9.], b - 1., b + 6.);
    s.ridged(tone(TILE, -6), [-12., 16., 21., 10.4], b + 5.9, 3.);
    if now {
        minaret(s, [232, 226, 212], Vec2::new(-24., 11.), b, [1., 19.]);
        // It's a museum of things that sank. There's a jar for everybody. They've been under the sea for three thousand years and they've still got lids.
        for i in 0..36 {
            let p = Vec2::new(-4. + 2. * (i % 12) as f32, 20. + 2.4 * (i / 12) as f32);
            s.post(
                tone([196, 126, 82], (i * 7) % 17 - 8),
                p,
                &[
                    (0.24, b - 0.1),
                    (0.62, b + 0.7),
                    (0.22, b + 1.3),
                    (0.3, b + 1.6),
                ],
                s.steps(7, 5, 4),
            );
        }
    }
    for i in 0..22 {
        let p = Vec2::new(
            -46. + 28. * (i % 6) as f32 + 4. * odd(i),
            -88. - 21. * (i / 6) as f32,
        );
        if on(1.12 * p, half) && inside(&isle, p) > 9. {
            s.block(
                tone([240, 236, 226], (i as i32 * 7) % 11 - 7),
                [p.x, p.y, 13., 11.],
                y - 3.,
                y + 5. + 2. * odd(i),
            );
            panes(
                s,
                [72, 112, 162],
                [
                    Vec2::new(p.x - 5.6, p.y + 5.5),
                    Vec2::new(p.x + 5.6, p.y + 5.5),
                ],
                Vec2::Y,
                3,
                y + 1.2,
                [1., 1.7],
            );
        }
    }
    for i in 0..30 {
        let p = Vec2::new(-52. + 128. * odd(i), -34. + 96. * odd(i + 15));
        if inside(&isle, p) > 22. && !(p.x > -42. && p.x < 62. && p.y > -34. && p.y < 46.) {
            pine(s, p, high(p), [2., 9. + 4. * odd(i)], i);
        }
    }
    for i in 0..if now { 9 } else { 4 } {
        let p = Vec2::new(-108. - 26. * (i % 3) as f32, -40. + 34. * (i / 3) as f32);
        s.placed(p, 0.3 * i as f32, |s| {
            s.taper(
                [142, 92, 58],
                [0., 0., 9., 2.2],
                LOW - 0.4,
                LOW + 1.3,
                [12.5, 3.2],
            );
            s.block([186, 142, 96], [0., 0., 0.3, 0.3], LOW + 1., LOW + 13.);
            s.block([238, 232, 216], [1.6, 0., 2.8, 0.2], LOW + 2.6, LOW + 10.);
        });
    }
    crowd(s, if now { 20 } else { 10 }, [6., 26., 30., 4.], b);
}
