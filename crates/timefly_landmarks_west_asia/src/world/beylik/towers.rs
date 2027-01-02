//! Castles and mosques and a school. Somebody's always up a tower, and it's never their turn to come down.
use super::*;

/// The mosque at Nigde. When the sun's right, the carving on the door does a lady's face. She's a shadow, so she's only in on Saturdays.
pub(super) fn nigde(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 130.];
    let high = |p: Vec2| {
        let d = (p / Vec2::new(64., 82.)).length();
        LOW + 2.4 + 11. * ease(1.34, 1., d)
    };
    ground(s, half, [84, 92], high, |p, _, steep| {
        mix(
            mix([126, 148, 86], [176, 164, 120], 0.5 + 0.9 * slow(p, 0.07)),
            [172, 156, 130],
            ease(0.2, 0.5, steep),
        )
    });
    let y = LOW + 13.4;
    let c: Colour = [214, 190, 146];
    let at = Vec2::new(0., 34.);
    s.block(tone(c, 8), [at.x, at.y, 30., 35.], y - 3., y + 0.62);
    let y = y + 0.62;
    s.block(c, [at.x, at.y, 24., 29.], y - 1., y + 8.4);
    s.block(tone(c, -14), [at.x, at.y, 24.3, 29.3], y + 3.6, y + 4.1);
    s.block(tone(c, 7), [at.x, at.y, 24.6, 29.6], y + 8.3, y + 8.9);
    for i in 0..3 {
        let p = Vec2::new(at.x - 7.6 + 7.6 * i as f32, at.y + 10.2);
        s.post(
            tone(c, 4),
            p,
            &[(3.5, y + 8.8), (3.5, y + 9.9)],
            s.steps(14, 10, 6),
        );
        s.dome_on(tone(c, 9 - 4 * i), [p.x, p.y], y + 9.8, 3.4, 2.5);
    }
    s.post(
        tone(c, 6),
        Vec2::new(at.x, at.y - 2.),
        &[(2.4, y + 8.8), (2.2, y + 10.4), (0., y + 12.6)],
        8,
    );
    // The door. It's all little honeycomb, and that's where she lives.
    for (v, r, t) in [(Vec2::X, 13., 0.), (-Vec2::Y, 15.5, 1.)] {
        let p = at
            + Vec2::new(
                if t > 0. { 2. } else { v.x * (r - 0.6) },
                if t > 0. { -14.9 } else { -6. },
            );
        let size = if t > 0. { [7., 1.6] } else { [1.6, 7.] };
        s.block(tone(c, 12), [p.x, p.y, size[0], size[1]], y - 1., y + 10.6);
        let f = p + 0.84 * v;
        s.light(tone(c, -32), Vec3::new(f.x, y, f.y), v, [4.4, 8.2], true);
        let g = p + 0.9 * v;
        s.light(SHADE, Vec3::new(g.x, y, g.y), v, [2.2, 4.], true);
        for i in 0..if s.near() { 5 } else { 0 } {
            let h = 5. + 0.5 * i as f32;
            let w = 1.6 - 0.3 * i as f32;
            s.patch(
                tone(c, if i % 2 == 0 { 16 } else { -10 }),
                Vec3::new(g.x, y + h, g.y),
                v,
                [-w, w],
                [0., 0.44],
            );
        }
    }
    for k in 0..if s.near() { 4 } else { 0 } {
        let z = at.y - 9. + 6.6 * k as f32;
        s.light(
            SHADE,
            Vec3::new(at.x - 12.06, y + 4.8, z),
            -Vec2::X,
            [0.9, 2.2],
            true,
        );
    }
    let m = at + Vec2::new(10., -16.);
    minaret(s, tone(c, 3), m, y, [1.7, 24.]);
    // The castle, or the bit that's still up.
    let k = Vec2::new(4., -48.);
    s.post(
        tone(c, -12),
        k,
        &[(11., y - 3.), (10.4, y + if now { 15. } else { 18. })],
        8,
    );
    s.post(
        tone(c, -4),
        k,
        &[
            (10.9, y + if now { 14.9 } else { 17.9 }),
            (10.9, y + if now { 16. } else { 19. }),
        ],
        8,
    );
    s.light(
        SHADE,
        Vec3::new(k.x, y - 0.5, k.y + 9.9),
        Vec2::Y,
        [2.4, 4.4],
        true,
    );
    let ring: Vec<Vec2> = (0..=12)
        .map(|i| Vec2::from_angle(TAU * i as f32 / 12.) * Vec2::new(62., 79.))
        .collect();
    if now {
        for i in [1, 2, 6, 7, 9] {
            walls(
                s,
                tone(c, -10),
                &ring[i..i + 2],
                [y - 9., y + 1.5],
                20.,
                &[0., 2.6],
            );
        }
        // There's a clock, on a tower, from 1902. So now everybody knows they're late.
        let t = Vec2::new(-30., -20.);
        s.block(tone(c, -6), [t.x, t.y, 6.4, 6.4], y - 2., y + 5.);
        s.post(tone(c, 5), t, &[(2.5, y + 4.9), (2.2, y + 15.)], 8);
        s.post(tone(c, 11), t, &[(3.2, y + 14.9), (3.2, y + 15.6)], 8);
        for v in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let q = t + 2.2 * v;
            s.patch(
                [240, 236, 222],
                Vec3::new(q.x, y + 11.6, q.y),
                v,
                [-0.75, 0.75],
                [0., 1.5],
            );
        }
        for i in 0..4 {
            let q = t + 2.1 * Vec2::from_angle(PI * (0.25 + 0.5 * i as f32));
            s.post(tone(c, 8), q, &[(0.3, y + 15.5), (0.3, y + 18.4)], 6);
        }
        s.post(LEAD, t, &[(3.3, y + 18.3), (0., y + 21.)], 8);
        for i in 0..26 {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(50., 66.) * (0.45 + 0.55 * odd(i));
            if (p - at).abs().max_element() > 22. && (p - k).length() > 15. && (p - t).length() > 9.
            {
                bush(s, p, y - 0.7, 6. + 4. * odd(i), i);
            }
        }
    } else {
        walls(s, tone(c, -10), &ring, [y - 9., y + 4.], 17., &[0., 3.]);
    }
    for i in 0..70 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.86 + 0.06 * odd(i));
        if on(1.06 * p, half) {
            cottage(s, p, LOW + 2.4, i);
        }
    }
    bush(s, Vec2::new(36., -30.), y - 0.7, 31., 1);
    crowd(s, if now { 20 } else { 14 }, [22., 24., 14., 26.], y - 0.62);
}

/// Mamure Castle. It's got thirty-nine towers and the sea on two sides, and a turtle comes in round the back.
pub(super) fn mamure(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [185., 165.];
    let wall = [
        [-118., 58.],
        [-122., -8.],
        [-112., -42.],
        [-62., -96.],
        [-24., -115.],
        [66., -114.],
        [112., -86.],
        [122., -50.],
        [66., -30.],
        [22., -14.],
        [14., 26.],
        [14., 56.],
        [-50., 60.],
        [-118., 58.],
    ]
    .map(Vec2::from);
    let sea = |p: Vec2| {
        let bay = (p.x - 20. + 0.3 * (p.y + 20.)).min(0.5 * p.x + p.y + 16.);
        bay.max(p.y - 74.) + 3. * (0.07 * p.x + 0.05 * p.y).sin() - 6. - 18. * ease(40., 80., p.x)
    };
    let moat = |p: Vec2| {
        let mut d = f32::MAX;
        for w in wall[0..7].windows(2) {
            let v = w[1] - w[0];
            let t = ((p - w[0]).dot(v) / v.length_squared()).clamp(0., 1.);
            d = d.min((p - w[0].lerp(w[1], t) - Vec2::new(-3., -9.)).length());
        }
        d
    };
    ground(
        s,
        half,
        [150, 134],
        |p| {
            let land = ease(2., -5., sea(p));
            LOW + 3. * land - 1.8 * ease(8., 5., moat(p)) * land
        },
        |p, _, _| {
            if moat(p) < 6.5 && sea(p) < 0. {
                return [74, 112, 96];
            }
            let d = sea(p);
            if d > 0. {
                return mix([78, 156, 166], [32, 92, 128], ease(0., 60., d));
            }
            mix(
                mix([122, 146, 82], [182, 166, 122], 0.5 + 0.9 * slow(p, 0.06)),
                [222, 206, 170],
                ease(-14., -5., d),
            )
        },
    );
    let y = LOW + 3.;
    let c: Colour = [202, 180, 144];
    walls(
        s,
        c,
        &wall,
        [y - 4., y + 8.6],
        19.,
        &[4., 2.2, 3.2, 1.6, 5.],
    );
    walls(
        s,
        tone(c, -6),
        &[
            Vec2::new(-24., -113.),
            Vec2::new(-20., -60.),
            Vec2::new(22., -14.),
        ],
        [y - 1., y + 8.],
        22.,
        &[0., 3.4],
    );
    // The big one on the rocks is for looking at the sea. The sea looks back, but it's got more patience.
    let q = Vec2::new(26., 44.);
    for (i, d) in [[6., 9.], [-4., 15.], [12., -4.], [10., 18.]]
        .map(Vec2::from)
        .into_iter()
        .enumerate()
    {
        s.boulder([186, 168, 138], q + d, LOW - 1.5, 5. + 2. * odd(i));
    }
    let n = s.steps(14, 10, 7);
    s.post(tone(c, 5), q, &[(7.6, LOW - 1.), (7., y + 22.)], n);
    s.post(tone(c, 11), q, &[(7.6, y + 21.4), (7.6, y + 22.8)], n);
    for i in 0..if s.near() { 10 } else { 0 } {
        let d = Vec2::from_angle(TAU * i as f32 / 10.);
        s.block(
            tone(c, 8),
            [q.x + 6.9 * d.x, q.y + 6.9 * d.y, 1.3, 1.3],
            y + 22.7,
            y + 24.,
        );
    }
    for k in 0..if s.near() { 3 } else { 0 } {
        let d = Vec2::from_angle(0.2 + 0.7 * k as f32);
        s.light(
            SHADE,
            Vec3::new(q.x + 7.36 * d.x, y + 11., q.y + 7.36 * d.y),
            d,
            [1., 2.4],
            false,
        );
    }
    // The mosque. One dome, one pointy thing.
    let m = Vec2::new(-66., 12.);
    s.block([228, 216, 192], [m.x, m.y, 14., 14.], y - 1., y + 6.6);
    s.post([222, 208, 182], m, &[(6.2, y + 6.5), (6.2, y + 7.8)], 8);
    s.dome_on(LEAD, [m.x, m.y], y + 7.7, 6., 4.);
    s.block([216, 202, 176], [m.x, m.y - 9., 14., 4.4], y + 4., y + 4.9);
    for i in 0..4 {
        s.post(
            MARBLE,
            Vec2::new(m.x - 6. + 4. * i as f32, m.y - 10.6),
            &[(0.35, y - 0.3), (0.3, y + 4.1)],
            8,
        );
    }
    s.light(
        SHADE,
        Vec3::new(m.x, y, m.y - 7.06),
        -Vec2::Y,
        [1.9, 3.3],
        true,
    );
    minaret(s, [226, 214, 190], m + Vec2::new(9., -5.), y, [1.1, 19.]);
    for (i, r) in [
        [-96., 30., 14., 9.],
        [-28., 36., 20., 8.],
        [-50., -52., 16., 10.],
        [66., -70., 20., 12.],
    ]
    .into_iter()
    .enumerate()
    {
        if now {
            s.broken(
                tone(c, 3 * i as i32 - 7),
                [r[0], r[1] - 0.5 * r[3], r[2], 1.],
                y - 0.3,
                2.4,
            );
            s.broken(
                tone(c, 3 * i as i32 - 4),
                [r[0], r[1] + 0.5 * r[3], r[2], 1.],
                y - 0.3,
                1.6,
            );
        } else {
            s.block(tone(c, 3 * i as i32 - 7), r, y - 1., y + 4.6);
            s.ridged(
                tone(TILE, 4 * i as i32 - 8),
                [r[0], r[1], r[2] + 1., r[3] + 1.],
                y + 4.5,
                2.,
            );
        }
    }
    s.block([142, 102, 70], [-30., -126., 4., 22.], y - 0.4, y + 0.66);
    for i in 0..3 {
        // Turtles. They've come for the moat. I asked one what was good and it thought about it for so long that I had to go.
        let p = Vec2::new(44. + 13. * i as f32, 14. + 9. * odd(i));
        s.boulder([92, 112, 72], p, LOW - 0.5, 1.1);
        s.boulder([142, 142, 92], p + Vec2::new(1.2, 0.4), LOW - 0.1, 0.4);
    }
    canoe(s, Vec2::new(88., 40.), 0.7, LOW);
    for i in 0..s.steps(66, 46, 14) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.76 * (i as f32 / 66.).sqrt());
        let out = p.y < -130. || p.x < -138.;
        let yard = p.x > -100.
            && p.x < 0.
            && p.y > -74.
            && p.y < 46.
            && (p - m).length() > 17.
            && i % 3 == 0;
        if out && on(1.1 * p, half) || yard && now {
            bush(s, p, y - 0.1, 4. + 4. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-10., -142.), y, 27., 2);
    crowd(s, if now { 18 } else { 26 }, [-60., -24., 50., 24.], y);
}

/// Becin. The castle's on a rock that's the shape of a cake, and then nobody could agree who got the first slice.
pub(super) fn becin(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 180.];
    let rock = Vec2::new(0., -56.);
    let high = |p: Vec2| {
        let q = p - rock;
        let a = q.y.atan2(q.x);
        let r = 66. + 4. * (3. * a).sin() + 2. * (7. * a + 1.).sin();
        LOW + 3.
            + 30. * ease(r + 9., r, q.length())
            + 7. * ease(r + 50., r, q.length())
            + 1.4 * slow(p, 0.06) * ease(70., 110., q.length())
    };
    ground(s, half, [128, 136], high, |p, _, steep| {
        mix(
            mix([146, 148, 92], [192, 156, 110], 0.5 + 0.9 * slow(p, 0.06)),
            mix(
                [196, 172, 142],
                [166, 126, 98],
                0.5 + 0.5 * (0.16 * p.x).sin(),
            ),
            ease(0.5, 1., steep),
        )
    });
    let y = LOW + 40.;
    let c: Colour = [198, 166, 128];
    let ring: Vec<Vec2> = (0..=16)
        .map(|i| rock + 59. * Vec2::from_angle(TAU * i as f32 / 16.))
        .collect();
    walls(
        s,
        c,
        if now { &ring[2..15] } else { &ring },
        [y - 5., y + 5.4],
        24.,
        &[3.4, 0., 2.2],
    );
    for i in 0..if now { 7 } else { 15 } {
        let p = rock + Vec2::from_angle(2.4 * i as f32 + 1.) * (12. + 2.4 * i as f32);
        if now {
            s.broken(
                tone(c, 3 * (i % 4) as i32 - 5),
                [p.x, p.y, 9., 1.],
                y - 0.3,
                2.,
            );
        } else {
            cottage(s, p, y, i);
        }
    }
    s.block(
        [176, 126, 82],
        [rock.x + 8., rock.y + 30., 0.3, 0.3],
        y - 0.5,
        y + 15.,
    );
    s.block(
        [206, 52, 46],
        [rock.x + 10.4, rock.y + 30., 4.6, 0.12],
        y + 11.8,
        y + 14.8,
    );
    for i in 0..26 {
        let t = i as f32 / 25.;
        let p = Vec2::new(-34. + 30. * t, 36. - 30. * t);
        let top = (LOW + 4. + 36. * t).max(high(p) + 0.6);
        s.block(
            tone(c, (i * 5) % 9 - 3),
            [p.x, p.y, 4.6, 2.6],
            high(p) - 3.,
            top,
        );
    }
    // Ahmet Gazi's school. He's in the big room at the end, and there's two lions over him holding flags with his name on. I want that.
    let g = high(Vec2::new(16., 88.));
    let q = Vec2::new(20., 92.);
    let b = g + 0.62;
    s.block(tone(c, 9), [q.x, q.y, 30., 34.], g - 3., b);
    for k in [-1., 1.] {
        s.block(tone(c, 4), [q.x + 10. * k, q.y, 7., 30.], b - 1., b + 5.);
        s.block(
            tone(c, 11),
            [q.x + 10. * k, q.y, 7.6, 30.6],
            b + 4.9,
            b + 5.5,
        );
        arches(
            s,
            SHADE,
            [
                Vec2::new(q.x + 6.44 * k, q.y - 12.),
                Vec2::new(q.x + 6.44 * k, q.y + 12.),
            ],
            -Vec2::X * k,
            5,
            b,
            [1.4, 2.6],
        );
        panes(
            s,
            SHADE,
            [
                Vec2::new(q.x + 13.5 * k, q.y - 12.),
                Vec2::new(q.x + 13.5 * k, q.y + 12.),
            ],
            Vec2::X * k,
            5,
            b + 2.2,
            [0.5, 1.1],
        );
    }
    s.block(tone(c, 7), [q.x, q.y + 15., 27., 2.], b - 1., b + 5.6);
    s.block(
        [226, 206, 176],
        [q.x, q.y + 15.6, 7.6, 2.4],
        b - 1.,
        b + 8.4,
    );
    s.light(
        tone(c, -40),
        Vec3::new(q.x, b, q.y + 16.86),
        Vec2::Y,
        [4.4, 6.6],
        true,
    );
    s.light(
        SHADE,
        Vec3::new(q.x, b, q.y + 16.92),
        Vec2::Y,
        [2.2, 3.8],
        true,
    );
    s.block(tone(c, 5), [q.x, q.y - 11., 12., 9.], b - 1., b + 8.);
    s.light(
        SHADE,
        Vec3::new(q.x, b, q.y - 6.44),
        Vec2::Y,
        [7.6, 7.2],
        true,
    );
    s.post(
        tone(c, -3),
        Vec2::new(q.x, q.y - 11.),
        &[(4.8, b + 7.9), (4.8, b + 9.2)],
        8,
    );
    s.dome_on(tone(TILE, -6), [q.x, q.y - 11.], b + 9.1, 4.6, 3.1);
    for k in [-1., 1.] {
        let p = Vec2::new(q.x + 4.9 * k, q.y - 6.);
        s.block(MARBLE, [p.x, p.y, 0.9, 0.9], b - 0.5, b + 1.9);
        s.boulder(MARBLE, Vec2::new(p.x, p.y + 0.1), b + 1.8, 0.42);
        s.block(
            [206, 52, 46],
            [p.x - 0.7 * k, p.y, 0.7, 0.1],
            b + 1.9,
            b + 2.7,
        );
    }
    // And the baths, and the inns, and some houses for everybody else.
    for (i, (x, z, w, d)) in [
        (-62., 84., 24., 15.),
        (80., 78., 26., 18.),
        (-34., 128., 30., 16.),
        (86., 124., 20., 14.),
    ]
    .into_iter()
    .enumerate()
    {
        let g = high(Vec2::new(x, z));
        if now {
            for k in [-0.5, 0.5] {
                s.broken(
                    tone(c, 3 * i as i32 - 8),
                    [x, z + k * d, w, 1.3],
                    g - 0.4,
                    3.6,
                );
                s.broken(
                    tone(c, 3 * i as i32 - 5),
                    [x + k * w, z, 1.3, d],
                    g - 0.4,
                    2.8,
                );
            }
        } else {
            s.block(tone(c, 3 * i as i32 - 8), [x, z, w, d], g - 2., g + 5.6);
            for k in 0..3 {
                s.dome_on(
                    tone(TILE, 3 * k - 8),
                    [x + (k as f32 - 1.) * 0.31 * w, z],
                    g + 5.5,
                    0.15 * w,
                    0.11 * w,
                );
            }
        }
    }
    for i in 0..60 {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.42 + 0.48 * i as f32 / 60.);
        let d = p - q;
        if !on(1.06 * p, half)
            || (p - rock).length() < 82.
            || d.x.abs() < 24. && d.y.abs() < 28.
            || p.y > 66. && p.y < 140. && p.x.abs() < 104.
        {
            continue;
        }
        if now {
            bush(s, p, high(p) - 0.2, 4. + 3. * odd(i), i);
        } else {
            cottage(s, p, high(p), i);
        }
    }
    bush(s, rock + Vec2::new(-16., 8.), y - 0.2, 21., 2);
    crowd(s, if now { 14 } else { 24 }, [20., 120., 26., 12.], g);
}

/// Odunpazari. It means the wood market. The houses are all different colours and they lean over the road to talk to each other.
pub(super) fn odunpazari(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [125., 120.];
    let high = |p: Vec2| LOW + 3. + 9. * ease(44., 108., p.y);
    ground(s, half, [96, 92], high, |p, _, _| {
        let yard = (p.x.abs() - 46.).max(p.y.abs() - 40.);
        mix(
            mix([116, 150, 84], [142, 164, 96], 0.5 + 0.9 * slow(p, 0.1)),
            [202, 190, 168],
            ease(-1., 1., yard),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [222, 206, 176];
    // One big lead dome. That's why it's called the Leaded One. They didn't spend long on it.
    s.block(tone(c, 8), [0., 2., 26., 30.], y - 1., y + 0.62);
    let b = y + 0.62;
    s.block(c, [0., 5., 18., 18.], b - 1., b + 9.);
    s.block(tone(c, 9), [0., 5., 18.8, 18.8], b + 8.9, b + 9.5);
    s.post(
        tone(c, 4),
        Vec2::new(0., 5.),
        &[(8.4, b + 9.4), (8.4, b + 11.4)],
        8,
    );
    s.dome_on(LEAD, [0., 5.], b + 11.3, 8.1, 5.8);
    s.post(
        [222, 186, 92],
        Vec2::new(0., 5.),
        &[(0.22, b + 16.9), (0., b + 18.8)],
        5,
    );
    for (v, w) in [(Vec2::X, 9.), (-Vec2::X, 9.), (Vec2::Y, 9.)] {
        let t = Vec2::new(-v.y, v.x);
        let m = Vec2::new(0., 5.) + w * v;
        arches(
            s,
            SHADE,
            [m - 7. * t, m + 7. * t],
            v,
            3,
            b + 1.4,
            [1.3, 2.7],
        );
        arches(s, SHADE, [m - 7. * t, m + 7. * t], v, 2, b + 5.6, [1.1, 2.]);
    }
    // Five little ones in front, in case it rains on the shoes.
    s.block(tone(c, 6), [0., -8., 24., 7.], b + 5., b + 6.);
    for i in 0..5 {
        s.dome_on(
            tone(LEAD, 5),
            [-9.6 + 4.8 * i as f32, -8.],
            b + 5.9,
            2.2,
            1.5,
        );
    }
    for i in 0..6 {
        s.post(
            MARBLE,
            Vec2::new(-11.4 + 4.56 * i as f32, -10.9),
            &[(0.42, b - 0.3), (0.36, b + 5.1)],
            s.steps(10, 7, 5),
        );
    }
    s.light(
        [112, 76, 52],
        Vec3::new(0., b, -4.06),
        -Vec2::Y,
        [2., 3.8],
        true,
    );
    minaret(s, tone(c, 5), Vec2::new(11.4, -3.), b, [1.3, 30.]);
    // The fountain's got a hat on. Round the edge there's the rooms for making pipes, out of white stone that floats.
    let f = Vec2::new(-2., -24.);
    s.post([192, 186, 174], f, &[(2.6, y - 0.3), (2.6, y + 1.2)], 8);
    for i in 0..8 {
        s.post(
            [142, 96, 62],
            f + 3.4 * Vec2::from_angle(TAU * i as f32 / 8.),
            &[(0.16, y - 0.2), (0.16, y + 3.5)],
            5,
        );
    }
    s.post(tone(LEAD, -6), f, &[(4.6, y + 3.4), (0., y + 5.6)], 8);
    for (i, r) in [
        [-34., 12., 10., 40.],
        [34., 14., 10., 36.],
        [-14., 33., 28., 9.],
        [20., 34., 18., 9.],
        [-32., -26., 14., 18.],
    ]
    .into_iter()
    .enumerate()
    {
        let c = tone(c, 4 * i as i32 - 12);
        s.block(c, r, y - 1., y + 4.8);
        let long = r[3] > r[2];
        let n = (r[2].max(r[3]) / 6.4) as usize;
        for k in 0..n {
            let u = ((k as f32 + 0.5) / n as f32 - 0.5) * r[2].max(r[3]);
            let p = if long {
                [r[0], r[1] + u]
            } else {
                [r[0] + u, r[1]]
            };
            s.dome_on(tone(LEAD, (3 * k as i32) % 7 - 3), p, y + 4.7, 2.8, 1.9);
            s.block(
                tone(c, 5),
                [p[0] + if long { 3.6 } else { 2.4 }, p[1] + 2.9, 0.8, 0.8],
                y + 4.6,
                y + 7.6,
            );
        }
        let v = if long {
            -Vec2::X * r[0].signum()
        } else {
            -Vec2::Y
        };
        let m = Vec2::new(r[0], r[1]) + 0.5 * v * r[2].min(r[3]);
        let t = Vec2::new(-v.y, v.x) * 0.45 * r[2].max(r[3]);
        arches(s, tone(c, -56), [m - t, m + t], v, n, y, [2.6, 3.6]);
    }
    for (i, r) in [
        [-26., -40., 40., 0.9],
        [28., -40., 36., 0.9],
        [46., 0., 0.9, 80.],
        [-46., 0., 0.9, 80.],
        [0., 41., 92., 0.9],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * i as i32 - 16), r, y - 1., y + 2.4);
    }
    for i in 0..18 {
        let p = Vec2::new(-24. + 48. * odd(i), -34. + 62. * odd(i + 21));
        if p.y < -13. && (p - f).length() > 8. && p.x > -22. || p.x > 18. && p.x < 27. {
            bush(s, p, y - 0.1, 5. + 4. * odd(i), i);
        }
    }
    // The houses, top floors sticking out. That's so you get more bedroom than you paid for.
    let inks: [Colour; 7] = [
        [236, 216, 142],
        [206, 132, 112],
        [162, 192, 206],
        [236, 232, 220],
        [186, 202, 156],
        [222, 172, 116],
        [196, 176, 206],
    ];
    for i in 0..108 {
        let p = Vec2::new(
            -112. + 16. * (i % 15) as f32 + 2. * odd(i),
            -104. + 27. * (i / 15) as f32 + 3. * odd(i + 9),
        );
        if !on(1.12 * p, half) || p.x.abs() < 58. && p.y.abs() < 52. {
            continue;
        }
        let g = high(p);
        let ink = if now {
            inks[(i * 3) % 7]
        } else {
            tone([222, 206, 176], (i as i32 * 7) % 15 - 7)
        };
        let h = 6.4 + 0.9 * odd(i + 4);
        s.block([176, 160, 140], [p.x, p.y, 12., 9.], g - 4., g + 1.);
        s.block(ink, [p.x, p.y, 11.8, 8.8], g + 0.9, g + 3.6);
        s.block(tone(ink, 5), [p.x, p.y + 0.5, 12.2, 10.4], g + 3.5, g + h);
        s.block(
            [122, 84, 58],
            [p.x, p.y + 0.5, 12.5, 10.7],
            g + 3.4,
            g + 3.7,
        );
        s.ridged(
            tone(TILE, (i as i32 * 5) % 15 - 8),
            [p.x, p.y + 0.5, 13.8, 12.],
            g + h - 0.1,
            2.,
        );
        for (v, z, n) in [(1.2, 4.4, 3), (4.1, 5.7, 5)] {
            panes(
                s,
                [112, 76, 54],
                [Vec2::new(p.x - 5.4, p.y + z), Vec2::new(p.x + 5.4, p.y + z)],
                Vec2::Y,
                n,
                g + v,
                [1., 1.6],
            );
        }
    }
    bush(s, Vec2::new(38., -30.), y, 37., 1);
    crowd(s, if now { 24 } else { 16 }, [4., -32., 30., 10.], y);
    for i in 0..if now { 0 } else { 3 } {
        beast(
            s,
            HORSE,
            Vec2::new(-20. + 12. * i as f32, -47.),
            0.2 * i as f32,
            y,
        );
    }
}

/// The school with two minarets, in Erzurum. They did the eagle on one side and then somebody must've called them in for their tea.
pub(super) fn erzurum(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 110.];
    flat(s, half, 3., |p| {
        let path = (p.x.abs() - 7.).min((p.y - 36.).abs() - 9.);
        mix(
            [206, 196, 180],
            mix([112, 142, 84], [166, 158, 112], 0.5 + 0.9 * slow(p, 0.07)),
            ease(0., 2., path),
        )
    });
    let y = LOW + 3.62;
    let c: Colour = [176, 152, 128];
    s.block(tone(c, 12), [0., 0., 40., 52.], y - 1.6, y);
    let (w, d, h) = (35., 46., 9.4);
    for k in [-1., 1.] {
        s.block(
            tone(c, (3. * k) as i32),
            [0.5 * k * (w - 9.), 0., 9., d],
            y - 1.,
            y + h,
        );
        s.block(
            tone(c, 9),
            [0.5 * k * (w - 9.), 0., 9.4, d + 0.4],
            y + h - 0.1,
            y + h + 0.6,
        );
        for (v, n) in [(0.2, 6), (4.7, 6)] {
            let x = 0.5 * k * (w - 18.);
            arches(
                s,
                SHADE,
                [Vec2::new(x, -18.), Vec2::new(x, 16.)],
                -Vec2::X * k,
                n,
                y + v,
                [3.2, 3.9],
            );
        }
        for i in 0..6 {
            let z = -15.2 + 5.67 * i as f32;
            s.post(
                tone(c, 12),
                Vec2::new(5.4 * k, z),
                &[(0.5, y - 0.1), (0.42, y + 4.6)],
                s.steps(10, 7, 5),
            );
        }
        s.block(tone(c, 7), [6.9 * k, -1., 3.6, 36.], y + 4.5, y + 5.1);
        // Two minarets, all ribs, with blue bits in. The tops have gone. They don't know where. I've looked.
        let p = Vec2::new(8.6 * k, 20.6);
        let brick: Colour = [186, 112, 82];
        s.block(tone(c, 6), [p.x, p.y, 6.6, 6.6], y - 1., y + 14.);
        let n = s.steps(16, 12, 8);
        let top = if now { 26. } else { 31. };
        s.post(brick, p, &[(2.3, y + 13.9), (2.1, y + top)], n);
        for i in 0..if s.near() { 16 } else { 0 } {
            let q = p + 2.2 * Vec2::from_angle(TAU * i as f32 / 16.);
            s.post(
                if i % 4 == 0 {
                    [62, 142, 166]
                } else {
                    tone(brick, 10)
                },
                q,
                &[(0.3, y + 14.), (0.28, y + top - 0.2)],
                5,
            );
        }
        for v in [16.4, 20.6, 24.4] {
            s.post([62, 142, 166], p, &[(2.62, y + v), (2.62, y + v + 0.5)], n);
        }
        if !now {
            s.post(
                tone(brick, 8),
                p,
                &[(2.1, y + 30.9), (3., y + 31.6), (3., y + 32.4)],
                n,
            );
            s.post(LEAD, p, &[(1.9, y + 32.3), (0., y + 38.)], n);
        }
    }
    let gate: Colour = tone(c, 12);
    s.block(gate, [0., 21.6, 11., 5.], y - 1., y + 14.4);
    s.light(
        tone(c, -40),
        Vec3::new(0., y, 24.14),
        Vec2::Y,
        [6., 11.4],
        true,
    );
    s.light(SHADE, Vec3::new(0., y, 24.2), Vec2::Y, [2.8, 4.6], true);
    for i in 0..if s.near() { 6 } else { 0 } {
        let u = 2.2 - 0.34 * i as f32;
        s.patch(
            tone(c, if i % 2 == 0 { 20 } else { -6 }),
            Vec3::new(0., y + 5.4 + 0.66 * i as f32, 24.2),
            Vec2::Y,
            [-u, u],
            [0., 0.6],
        );
    }
    for k in [-1., 1.] {
        // A tree with an eagle on, and a tree with nearly an eagle on.
        let x = 8.6 * k;
        s.light(
            tone(c, 20),
            Vec3::new(x, y + 1.6, 23.96),
            Vec2::Y,
            [3., 5.4],
            true,
        );
        s.patch(
            tone(c, -26),
            Vec3::new(x, y + 2.2, 24.03),
            Vec2::Y,
            [-0.12, 0.12],
            [0., 3.4],
        );
        for i in 0..if s.near() { 4 } else { 0 } {
            let v = y + 2.9 + 0.6 * i as f32;
            s.patch(
                tone(c, -26),
                Vec3::new(x, v, 24.03),
                Vec2::Y,
                [-0.9 + 0.14 * i as f32, 0.9 - 0.14 * i as f32],
                [0., 0.2],
            );
        }
        if k > 0. {
            s.patch(
                tone(c, -40),
                Vec3::new(x, y + 5.4, 24.05),
                Vec2::Y,
                [-0.7, 0.7],
                [0., 0.7],
            );
        }
    }
    s.block(tone(c, 4), [0., -19., 17., 8.], y - 1., y + 10.6);
    s.light(SHADE, Vec3::new(0., y, -14.94), Vec2::Y, [8., 9.4], true);
    // And a round tomb on the end for a princess, with a pointed roof.
    let p = Vec2::new(0., -32.);
    let n = s.steps(20, 14, 8);
    s.block(tone(c, -6), [0., -31., 14., 15.], y - 1.6, y + 3.);
    s.post(tone(c, 6), p, &[(6.4, y + 2.9), (6.4, y + 13.)], 12);
    s.post(tone(c, 13), p, &[(6.9, y + 12.9), (6.9, y + 13.9)], 12);
    s.post(tone(c, -8), p, &[(7., y + 13.8), (0., y + 21.)], n);
    for i in 0..if s.near() { 9 } else { 0 } {
        let d = Vec2::from_angle(PI + 0.13 + 0.349 * i as f32);
        let q = p + 6.3 * d;
        s.light(
            tone(c, -34),
            Vec3::new(q.x, y + 5., q.y),
            d,
            [1.7, 5.4],
            true,
        );
    }
    for i in 0..62 {
        let q = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.5 + 0.38 * i as f32 / 62.);
        if on(1.08 * q, half) && (q.x.abs() > 32. || q.y.abs() > 62.) && !(q.y > 22. && q.y < 50.) {
            cottage(s, q, y - 0.62, i);
        }
    }
    for i in 0..16 {
        let q = Vec2::new(if i % 2 == 0 { -25. } else { 25. }, -42. + 5. * i as f32);
        if now {
            bush(s, q, y - 0.7, 5. + 3. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-29., -48.), y - 0.7, 40., 1);
    crowd(s, if now { 24 } else { 16 }, [0., 37., 44., 12.], y - 0.62);
}
