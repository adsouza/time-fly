//! Four churches. One's on a cliff, one's in a cliff, one's in a hole and one's just in the road.
use super::*;

/// Sumela. It's stuck on the side of a mountain like a swallow's nest. I don't know how you'd borrow a cup of sugar.
pub(super) fn sumela(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 150.];
    let high = |p: Vec2| {
        let z = p.y + 5. * (0.05 * p.x).sin();
        LOW + 4.
            + 62. * ease(104., 12., z)
            + 58. * ease(-9., -19., z)
            + 20. * ease(-20., -110., z)
            + 4. * slow(p, 0.07) * ease(10., 30., (z + 4.).abs())
    };
    ground(s, half, [124, 120], high, |p, y, steep| {
        let _ = y;
        mix(
            mix([62, 102, 62], [92, 126, 72], 0.5 + 0.9 * slow(p, 0.08)),
            mix(
                [172, 164, 152],
                [206, 186, 158],
                0.5 + 0.5 * (0.13 * p.x).sin(),
            ),
            ease(0.78, 1., steep),
        )
    });
    let y = LOW + 66.;
    let c: Colour = [226, 212, 188];
    s.block([196, 184, 164], [0., -2., 92., 17.], y - 22., y + 0.62);
    // The big one's five floors, and the cliff's the back wall. They must've saved a lot on bricks.
    let (n, w) = (4, 11.);
    for i in 0..n {
        let x = -20. + w * i as f32;
        let h = [13., 15.5, 15.5, 14.][i];
        s.block(tone(c, 4 * i as i32 - 7), [x, 1., w, 9.], y - 20., y + h);
        s.ridged(
            tone(TILE, 4 * i as i32 - 6),
            [x, 1., w + 0.3, 10.4],
            y + h - 0.1,
            2.4,
        );
        for k in 0..5 {
            let v = y - 7. + 4.4 * k as f32;
            panes(
                s,
                [82, 66, 60],
                [Vec2::new(x - 5., 5.5), Vec2::new(x + 5., 5.5)],
                Vec2::Y,
                4,
                v,
                [1.1, 1.9],
            );
        }
        if i > 0 {
            s.block([132, 92, 62], [x, 6.1, w - 1., 1.3], y + 5.4, y + 5.8);
            s.block([132, 92, 62], [x, 6.7, w - 1., 0.14], y + 5.7, y + 6.9);
        }
    }
    // The church is the cave. Somebody painted it all over, even the ceiling, even the outside.
    let x = 30.;
    s.block(tone(c, -12), [x, -6., 15., 9.], y - 2., y + 9.);
    s.block(tone(TILE, 6), [x, -6., 15.8, 9.8], y + 8.9, y + 9.5);
    for (i, c) in [
        [62, 92, 142],
        [192, 122, 72],
        [226, 186, 92],
        [142, 62, 62],
        [72, 112, 102],
    ]
    .into_iter()
    .enumerate()
    {
        let u = x - 6. + 3. * i as f32;
        s.patch(
            c,
            Vec3::new(u, y + 3.4, -1.44),
            Vec2::Y,
            [-1.3, 1.3],
            [0., 4.6],
        );
        s.patch(
            [246, 216, 142],
            Vec3::new(u, y + 6., -1.4),
            Vec2::Y,
            [-0.45, 0.45],
            [0., 0.9],
        );
    }
    s.light(
        SHADE,
        Vec3::new(x + 5., y + 0.6, -1.36),
        Vec2::Y,
        [1.7, 2.6],
        true,
    );
    for (i, r) in [[42., 0., 9., 7.], [22., 4., 6., 5.]]
        .into_iter()
        .enumerate()
    {
        s.block(tone(c, 6 * i as i32 - 4), r, y - 14., y + 5.);
        s.ridged(TILE, [r[0], r[1], r[2] + 0.8, r[3] + 1.], y + 4.9, 1.7);
        let z = r[1] + 0.5 * r[3];
        panes(
            s,
            [82, 66, 60],
            [Vec2::new(r[0] - 3., z), Vec2::new(r[0] + 3., z)],
            Vec2::Y,
            2,
            y + 1.6,
            [1., 1.7],
        );
    }
    // The water came across on its own bridge. Water gets a bridge and I have to fly.
    for i in 0..8 {
        let x = -31. - 5.4 * i as f32;
        let z = -5.5;
        let g = high(Vec2::new(x, z)).min(y);
        if now && i == 6 {
            continue;
        }
        s.block(tone(c, (i * 3) % 9 - 5), [x, z, 1.5, 3.], g - 8., y + 9.);
        s.block(tone(c, 3), [x - 2.7, z, 5.5, 3.], y + 8.2, y + 10.2);
        for k in [-1., 1.] {
            s.block(
                tone(c, -3),
                [x - 2.7 + 1.5 * k, z, 1.2, 2.9],
                y + 7.2,
                y + 8.3,
            );
        }
    }
    // The stairs. You go up and up and then down a bit, which feels rude.
    for i in 0..30 {
        let t = i as f32 / 29.;
        let p = Vec2::new(-96. + 64. * t, 40. - 34. * t);
        let g = high(p).max(y - 26. * (1. - t) - 2.).min(y + 4.);
        s.block(
            [182, 172, 154],
            [p.x, p.y, 2.6, 3.],
            high(p) - 4.,
            g.max(high(p) + 0.6),
        );
    }
    for i in 0..s.steps(330, 190, 44) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.77 * (i as f32 / 330.).sqrt());
        if p.y > 13. || p.y < -28. {
            let h = 9. + 7. * odd(i);
            let g = high(p) - 0.4;
            let green = tone([44, 88, 60], (i as i32 * 7) % 25 - 12);
            s.post(
                green,
                p,
                &[(0.05 * h, g), (0.2 * h, g + 0.16 * h), (0., g + h)],
                s.steps(7, 5, 4),
            );
        }
    }
    let t = Vec2::new(0., -108.);
    s.post(
        [44, 88, 60],
        t,
        &[(1., high(t) - 0.4), (4., high(t) + 3.), (0., high(t) + 24.)],
        7,
    );
    crowd(s, if now { 14 } else { 10 }, [32., 2., 16., 4.], y + 0.62);
}

/// St Nicholas's church, in Myra. He's the one who gave people presents and didn't wait for a thank-you. He's Father Christmas. I've told
/// everybody.
pub(super) fn nicholas(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [105., 95.];
    flat(s, half, 3., |p| {
        mix(
            [206, 192, 160],
            [132, 156, 96],
            ease(0.1, 0.8, 0.5 + 0.8 * slow(p, 0.07)),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [206, 184, 148];
    s.block(tone(c, 10), [0., 0., 50., 36.], y - 1., y + 0.62);
    let y = y + 0.62;
    // It's got stripes, one of stone and one of brick, all the way up.
    let walls = [
        ([0., 0., 30., 9.5], 9.),
        ([0., -8., 30., 7.], 6.4),
        ([0., 8., 30., 7.], 6.4),
        ([-18.6, 0., 7.6, 23.], 6.),
        ([2., -14., 24., 5.4], 4.6),
    ];
    for (i, (r, h)) in walls.into_iter().enumerate() {
        s.block(tone(c, 3 * i as i32 - 5), r, y - 1.6, y + h);
        for k in 0..if s.near() { 3 } else { 0 } {
            let v = y + 1.1 + 1.7 * k as f32;
            s.block(
                [182, 112, 82],
                [r[0], r[1], r[2] + 0.14, r[3] + 0.14],
                v,
                v + 0.34,
            );
        }
        s.block(
            tone(c, 12),
            [r[0], r[1], r[2] + 0.5, r[3] + 0.5],
            y + h - 0.1,
            y + h + 0.4,
        );
    }
    for (x, r) in [(15.4, 4.2), (13.8, 2.6)] {
        for z in if r > 3. { [0., 0.] } else { [-8., 8.] } {
            s.arc(
                tone(c, 5),
                Vec2::new(x, z),
                [0., r],
                [-0.5 * PI, 0.5 * PI],
                s.steps(10, 7, 4),
                [y - 1.6, y + 1.6 * r],
            );
            if r < 3. {
                s.dome_on(tone(c, 10), [x, z], y + 4.1, 2.5, 1.6);
            }
        }
    }
    s.dome_on(tone(c, 9), [15.2, 0.], y + 6.6, 4.1, 2.4);
    for k in [-1., 1.] {
        arches(
            s,
            SHADE,
            [Vec2::new(-13., 11.5 * k), Vec2::new(13., 11.5 * k)],
            Vec2::Y * k,
            5,
            y + 2.2,
            [1.5, 3.],
        );
        arches(
            s,
            SHADE,
            [Vec2::new(-12., 4.75 * k), Vec2::new(12., 4.75 * k)],
            Vec2::Y * k,
            4,
            y + 7.,
            [1.3, 1.6],
        );
    }
    for z in [-7., 0., 7.] {
        s.light(
            SHADE,
            Vec3::new(-22.46, y, z),
            -Vec2::X,
            [
                if z == 0. { 3. } else { 1.9 },
                if z == 0. { 4.4 } else { 3.2 },
            ],
            true,
        );
    }
    for i in 0..3 {
        s.light(
            SHADE,
            Vec3::new(19.66, y + 2.6, -1.5 + 1.5 * i as f32),
            Vec2::X,
            [0.9, 2.2],
            true,
        );
    }
    if now {
        s.ridged(TILE, [0., 0., 31., 10.4], y + 9.3, 2.1);
        // It was under mud, and somebody had to dig. So it's in a hole, and it's got a big umbrella.
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            s.block(
                [122, 130, 138],
                [1. + 14. * a, -16. + 5.5 * b, 0.4, 0.4],
                y - 1.,
                y + 8.6,
            );
        }
        s.block([222, 226, 228], [1., -16., 31., 13.6], y + 8.5, y + 9.1);
        s.block([42, 86, 62], [-38., 22., 3., 3.], y - 1.6, y + 1.3);
        s.standing([92, 112, 96], Vec2::new(-38., 22.), Vec2::Y, y + 1.2, 4.);
        s.boulder([112, 130, 112], Vec2::new(-38.9, 21.4), y + 2.9, 0.75);
        bits(s, MARBLE, 40, [0., 22., 50., 10.], y - 0.5);
    } else {
        for z in [0., -14.] {
            s.dome_on(
                tone(c, 10),
                [-2., z],
                y + if z == 0. { 9.3 } else { 4.9 },
                if z == 0. { 4.6 } else { 2.5 },
                if z == 0. { 4.4 } else { 2. },
            );
        }
        s.block([222, 186, 92], [-2., 0., 0.2, 0.2], y + 13.5, y + 15.4);
        s.block([222, 186, 92], [-2., 0., 0.2, 1.2], y + 14.5, y + 14.8);
    }
    for i in 0..36 {
        let p = Vec2::from_angle(2.4 * i as f32) * (34. + 50. * i as f32 / 36.);
        if on(1.12 * p, half)
            && (p.x.abs() > 32. || p.y.abs() > 27.)
            && (p - Vec2::new(-38., 22.)).length() > 11.
        {
            if i % 3 == 0 {
                cottage(s, p, y - 0.62, i);
            } else {
                bush(s, p, y - 0.7, 4. + 3. * odd(i), i);
                for k in 0..if s.near() { 4 } else { 0 } {
                    let d = 1.1 * Vec2::from_angle(1.6 * k as f32 + 0.5);
                    s.boulder([244, 156, 52], p + d, y + 1.6 + odd(k), 0.24);
                }
            }
        }
    }
    bush(s, Vec2::new(44., -40.), y - 0.7, 19., 2);
    crowd(s, if now { 24 } else { 14 }, [-32., 6., 14., 22.], y - 0.62);
}

/// St Paul's, in Tarsus. He came from here. He wrote an awful lot of letters, and nobody's ever said if he got any back.
pub(super) fn paul(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 95.];
    flat(s, half, 3., |p| {
        let path = (p.x + 2.).abs() - 4.;
        mix(
            [216, 206, 184],
            [112, 148, 82],
            ease(0., 1.5, path) * ease(40., 36., p.length()),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [214, 196, 158];
    s.block(tone(c, 9), [0., 0., 27., 25.], y - 1., y + 0.7);
    let y = y + 0.7;
    s.block(c, [1., 0., 22., 20.], y - 1.7, y + 8.4);
    s.block(tone(c, 10), [1., 0., 22.8, 20.8], y + 8.3, y + 8.9);
    s.ridged(tone(TILE, -5), [1., 0., 23.2, 21.2], y + 8.8, 2.9);
    // The porch, and some flat arches that don't go anywhere. I've checked. I've got a lump.
    for k in [-1., 1.] {
        for i in 0..if s.near() { 4 } else { 0 } {
            let x = -7. + 5.4 * i as f32;
            s.light(
                tone(c, -16),
                Vec3::new(x, y + 0.6, 10.06 * k),
                Vec2::Y * k,
                [3.9, 6.6],
                true,
            );
            s.light(
                SHADE,
                Vec3::new(x, y + 2.6, 10.12 * k),
                Vec2::Y * k,
                [1., 2.9],
                true,
            );
        }
    }
    s.block(tone(c, 5), [-11.6, 0., 3.4, 20.], y + 6., y + 7.4);
    for i in 0..5 {
        s.post(
            tone(c, 12),
            Vec2::new(-12.8, -8.8 + 4.4 * i as f32),
            &[(0.5, y - 0.4), (0.42, y + 6.1)],
            s.steps(12, 8, 5),
        );
    }
    s.light(
        [112, 76, 52],
        Vec3::new(-10.06, y, 0.),
        -Vec2::X,
        [2.4, 4.2],
        true,
    );
    for z in [-6., 6.] {
        s.light(
            [112, 76, 52],
            Vec3::new(-10.06, y, z),
            -Vec2::X,
            [1.5, 3.],
            true,
        );
    }
    s.arc(
        tone(c, 4),
        Vec2::new(11.9, 0.),
        [0., 4.4],
        [-0.5 * PI, 0.5 * PI],
        s.steps(12, 8, 5),
        [y - 1.7, y + 6.4],
    );
    s.post(
        tone(TILE, -5),
        Vec2::new(11.9, 0.),
        &[(4.7, y + 6.3), (0., y + 8.4)],
        s.steps(12, 8, 5),
    );
    let b = Vec2::new(10., -8.);
    for (i, (w, lo, hi)) in [(4.6, 8., 12.4), (1., 12.3, 15.6)].into_iter().enumerate() {
        if i == 0 {
            s.block(tone(c, 7), [b.x, b.y, w, w], y + lo, y + hi);
        } else {
            for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                s.block(
                    tone(c, 10),
                    [b.x + 1.7 * u, b.y + 1.7 * v, w, w],
                    y + lo,
                    y + hi,
                );
            }
        }
    }
    s.block(tone(c, 12), [b.x, b.y, 5., 5.], y + 15.5, y + 16.1);
    s.taper(
        tone(TILE, -5),
        [b.x, b.y, 4.8, 4.8],
        y + 16.,
        y + 18.8,
        [0.3, 0.3],
    );
    s.post(
        [176, 142, 72],
        b,
        &[(0.75, y + 13.2), (0.45, y + 14.3), (0., y + 14.8)],
        8,
    );
    for (i, r) in [
        [0., -32., 72., 0.9],
        [0., 32., 72., 0.9],
        [36., 0., 0.9, 64.],
        [-36., -19., 0.9, 26.],
        [-36., 19., 0.9, 26.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * i as i32 - 9), r, y - 1.6, y + 1.9);
    }
    for i in 0..20 {
        let a = TAU * i as f32 / 20.;
        let p = Vec2::from_angle(a) * Vec2::new(28., 24.);
        if p.x > -24. || p.y.abs() > 9. {
            bush(s, p, y - 0.7, if now { 6. } else { 3.6 } + 2. * odd(i), i);
        }
    }
    for i in 0..44 {
        let p = Vec2::from_angle(2.4 * i as f32) * (42. + 40. * i as f32 / 44.);
        if on(1.1 * p, half) && (p.x.abs() > 43. || p.y.abs() > 39.) {
            cottage(s, p, y - 0.7, i);
        }
    }
    bush(s, Vec2::new(28., 24.), y - 0.7, 24., 1);
    crowd(s, if now { 22 } else { 16 }, [-22., 0., 16., 12.], y - 0.7);
}

/// St Peter's cave, in Antioch. It's the first place anybody got called a Christian. They were in a cave, because people weren't being nice.
pub(super) fn peter(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 125.];
    let high = |p: Vec2| {
        let z = p.y + 5. * (0.06 * p.x).sin();
        let notch = 1. - ease(8., 5.6, p.x.abs()) * ease(-25., -20., p.y);
        LOW + 2.
            + 15. * ease(84., 24., z)
            + 19. * ease(-3., -9., z) * notch
            + 44. * ease(-12., -100., z) * notch
            + 3. * slow(p, 0.08) * ease(18., 40., (z - 8.).abs())
    };
    ground(s, half, [130, 126], high, |p, _, steep| {
        mix(
            mix([126, 142, 86], [176, 164, 120], 0.5 + 0.9 * slow(p, 0.07)),
            mix(
                [206, 192, 166],
                [186, 158, 126],
                0.5 + 0.5 * (0.15 * p.x).sin(),
            ),
            ease(0.5, 0.95, steep),
        )
    });
    let y = LOW + 17.;
    let c: Colour = [214, 196, 160];
    s.block(tone(c, 8), [0., 10., 46., 24.], y - 7., y + 0.62);
    let y = y + 0.62;
    s.block([52, 44, 42], [0., -18., 16., 1.5], y - 1., y + 13.);
    s.block(tone(c, -22), [0., -10., 17., 17.], y + 9., y + 13.);
    for k in [-1., 1.] {
        s.block(tone(c, -18), [6.4 * k, -10., 3.4, 17.], y - 1., y + 9.1);
    }
    let front = tone(c, 6);
    if now {
        // The front's only from 1863. They've done the windows as stars, so it's always a bit night time.
        for x in [-8.3, -2.9, 2.9, 8.3] {
            s.block(front, [x, -0.6, 2.9, 2.], y - 2., y + 9.4);
        }
        for (i, x) in [-5.6, 0., 5.6].into_iter().enumerate() {
            s.block(tone(c, 3 * i as i32), [x, -0.6, 3., 2.], y + 5., y + 9.4);
            s.light(
                [72, 56, 48],
                Vec3::new(x, y, -0.3),
                Vec2::Y,
                [2.6, 5.],
                true,
            );
            s.light(
                tone(c, -26),
                Vec3::new(x, y + 5.2, 0.46),
                Vec2::Y,
                [3., 3.2],
                true,
            );
            for k in 0..if s.near() { 8 } else { 0 } {
                let a = TAU * k as f32 / 8.;
                let r = if k % 2 == 0 { 0.66 } else { 0.5 };
                let (u, v) = (x + r * a.cos(), y + 6.5 + r * a.sin());
                s.patch(
                    SHADE,
                    Vec3::new(u, v - 0.2, 0.54),
                    Vec2::Y,
                    [-0.22, 0.22],
                    [0., 0.42],
                );
            }
            s.patch(
                SHADE,
                Vec3::new(x, y + 6.15, 0.52),
                Vec2::Y,
                [-0.45, 0.45],
                [0., 0.7],
            );
        }
        s.block(tone(c, 12), [0., -0.6, 20.4, 2.6], y + 9.3, y + 10.2);
        for k in [-1., 1.] {
            s.taper(
                tone(c, 9),
                [9.1 * k, -0.6, 1.9, 2.],
                y + 10.1,
                y + 12.4,
                [0.3, 0.3],
            );
        }
        s.taper(
            tone(c, 9),
            [0., -0.6, 6., 2.],
            y + 10.1,
            y + 12.6,
            [0.4, 1.8],
        );
    } else {
        for (x, w) in [(-8., 3.4), (0., 1.6), (8., 3.4)] {
            s.block(front, [x, -0.6, w, 2.], y - 2., y + 8.4);
        }
        s.block(tone(c, 4), [0., -0.6, 19.4, 2.], y + 5.6, y + 8.4);
        for k in [-1., 1.] {
            s.light(
                [72, 56, 48],
                Vec3::new(3.6 * k, y, -0.3),
                Vec2::Y,
                [4.6, 5.6],
                true,
            );
            s.light(
                tone(c, -26),
                Vec3::new(3.6 * k, y + 5.8, 0.46),
                Vec2::Y,
                [2.4, 2.],
                true,
            );
        }
    }
    // There's a big stone head on the mountain as well. Nobody finished it. It looks like it's waiting to be asked something.
    let q = Vec2::new(44., -22.);
    let g = high(q);
    s.boulder(tone(c, -8), q, g - 3., 7.);
    s.taper(
        tone(c, -4),
        [q.x, q.y + 5.4, 5.4, 5.],
        g - 5.,
        g + 7.4,
        [4.4, 3.4],
    );
    s.taper(
        tone(c, -12),
        [q.x, q.y + 5., 10., 5.6],
        g - 6.,
        g + 5.,
        [6.4, 4.],
    );
    s.boulder(tone(c, 2), Vec2::new(q.x, q.y + 5.2), g + 3.6, 2.8);
    for u in [-1., 1.] {
        s.patch(
            tone(c, -52),
            Vec3::new(q.x + 1.05 * u, g + 5.1, q.y + 7.7),
            Vec2::Y,
            [-0.45, 0.45],
            [0., 0.5],
        );
    }
    s.block(tone(c, 7), [q.x, q.y + 7.8, 0.7, 0.9], g + 3.4, g + 5.2);
    for (x, z) in [(-34., -14.), (-48., -12.), (24., -14.), (66., -16.)] {
        let p = Vec2::new(x, z);
        let g = high(p + Vec2::Y * 6.);
        s.block(tone(c, -16), [x, z + 3., 5., 8.], g - 5., g + 4.);
        s.light(
            SHADE,
            Vec3::new(x, g - 0.4, z + 7.06),
            Vec2::Y,
            [2.2, 3.],
            true,
        );
    }
    for i in 0..18 {
        let z = 24. + 2.6 * i as f32;
        let p = Vec2::new(-12. + 5. * (0.12 * z).sin(), z);
        let g = high(p) + 0.62;
        s.block(tone(c, (i * 5) % 9 - 5), [p.x, p.y, 4., 2.7], g - 4., g);
    }
    for i in 0..s.steps(150, 96, 26) {
        let p = Vec2::from_angle(2.4 * i as f32) * 102. * (i as f32 / 150.).sqrt();
        let busy = p.x.abs() < 26. && p.y < 26. && p.y > -24.
            || (p - Vec2::new(44., -16.)).length() < 16.
            || p.y > 22. && (p.x + 12.).abs() < 9.;
        if !busy && (now || i % 2 == 0) {
            bush(s, p, high(p) - 0.3, 3.6 + 3.4 * odd(i), i);
        }
    }
    for i in 0..7 {
        let p = Vec2::new(-18. + 6. * i as f32, 20.);
        if p.x.abs() > 1. {
            bush(s, p, y, 3.4, i);
        }
    }
    let t = Vec2::new(0., -94.);
    bush(s, t, high(t) - 0.2, 12., 2);
    crowd(s, if now { 18 } else { 14 }, [0., 9., 30., 12.], y);
}
