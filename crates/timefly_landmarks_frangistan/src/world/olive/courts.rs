//! Places with a yard in the middle, so you can be outside and nobody can see you.
use super::*;

/// The red and white stripes they did on an arch, so you'd know it was one.
fn striped(s: &mut Site, at: Vec3, out: Vec2, r: f32) {
    let w = out.perp();
    let n = s.steps(11, 7, 5);
    let ring = |k: usize| {
        let a = -0.35 + (PI + 0.7) * k as f32 / n as f32;
        at + point(r * a.cos() * w, r * a.sin())
    };
    for k in 0..n {
        s.beam(
            [[186, 82, 66], [232, 214, 178]][k % 2],
            ring(k),
            ring(k + 1),
            0.24,
        );
    }
}

/// Medina Azahara. It was the biggest thing in the west, and they had it for about seventy years.
pub(super) fn medina(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [226, 206, 166];
    s.block([206, 186, 146], [0., 0., 124., 104.], 0., 0.64);
    // The caliph's at the top, then the clever people, then everybody else and the mosque. It's three big steps.
    s.block(tone(c, -16), [0., -40., 124., 24.], 0., 7.);
    s.merlons(
        c,
        [Vec2::new(-61., -28.6), Vec2::new(61., -28.6)],
        7.,
        2.6,
        [1.3, 1.2, 0.7],
    );
    let whole = phase == "new";
    let hall = |s: &mut Site, hi: f32| {
        s.block(c, [0., -25.4, 38., 1.2], 0., hi);
        for x in [-18.4, -10.2, 10.2, 18.4] {
            s.block(c, [x, -14.6, 1.2, 21.], 0., hi);
        }
        s.block(c, [-14.3, -4.4, 9.4, 1.2], 0., hi);
        s.block(c, [14.3, -4.4, 9.4, 1.2], 0., hi);
        for x in [-7.6f32, -3.8, 0., 3.8, 7.6] {
            let post = if x.abs() > 7. { None } else { Some(x) };
            if let Some(x) = post {
                s.post(
                    [[122, 146, 166], [196, 122, 112]][usize::from(x == 0.)],
                    Vec2::new(x, -4.4),
                    &[(0.27, y), (0.22, 4.), (0.42, 4.6)],
                    8,
                );
            }
        }
        for x in [-5.7, -1.9, 1.9, 5.7] {
            striped(s, Vec3::new(x, 5.1, -4.2), Vec2::Y, 1.6);
        }
        for x in [-6.6, 6.6] {
            for z in [-8., -11.6, -15.2, -18.8] {
                s.post(
                    [196, 122, 112],
                    Vec2::new(x, z),
                    &[(0.26, y), (0.21, 4.), (0.4, 4.6)],
                    7,
                );
            }
        }
        s.block(c, [0., -4.4, 20., 1.2], 7.2, hi);
    };
    if whole || phase == "now" {
        hall(s, 8.6);
        s.block(tone(TILE, 12), [0., -15., 39., 22.6], 8.6, 8.9);
        for (x, w) in [(0., 9.), (-14.3, 8.4), (14.3, 8.4), (0., 38.)] {
            if w < 10. {
                s.placed(Vec2::new(x, -14.8), 0.5 * PI, |s| {
                    s.gabled(TILE, [0., 0., 22., w], [8.9, 11.])
                });
            }
        }
        folk(s, &[(0., 1.), (2., 2.), (-20., 6.), (24., 12.)], y);
    } else {
        for (plan, lo) in [
            ([0., -25.4, 38., 1.2], 3.2),
            ([-18.4, -14.6, 1.2, 21.], 1.6),
            ([10.2, -14.6, 1.2, 21.], 2.2),
            ([18.4, -14.6, 1.2, 21.], 1.2),
            ([-14.3, -4.4, 9.4, 1.2], 1.8),
        ] {
            s.broken(c, plan, 0., lo);
        }
        for i in 0..26 {
            let p = Vec2::new(-24. + 48. * odd(i), -25. + 30. * odd(i + 30));
            s.boulder(
                tone(c, 12 - (i % 4) as i32 * 8),
                p,
                y,
                0.4 + 0.7 * odd(i + 60),
            );
        }
    }
    // The pond, with a room in the middle of it. When a guest came they'd wobble the bowl of quicksilver, and the walls went round.
    let wet = whole;
    for (x, z, a, b) in [
        (0., 14., 30., 7.),
        (0., 40., 30., 7.),
        (-20., 27., 7., 14.),
        (20., 27., 7., 14.),
    ] {
        s.block(tone(c, -10), [x, z, a + 1.2, b + 1.2], 0., y + 0.36);
        s.block(
            if wet { POND } else { [146, 142, 98] },
            [x, z, a, b],
            0.,
            y + 0.4,
        );
    }
    if whole {
        s.block(c, [0., 27., 14., 11.], 0., 6.4);
        s.gabled(TILE, [0., 27., 15., 12.], [6.4, 8.6]);
        for e in [-1., 1.] {
            for x in [-4., 0., 4.] {
                s.light(
                    DARK,
                    Vec3::new(x, y, 27. + 5.54 * e),
                    Vec2::Y * e,
                    [2., 4.],
                    true,
                );
            }
        }
        for (x, z, w, hi) in [
            (-46., -42., 26., 13.),
            (-14., -43., 30., 15.),
            (24., -42., 36., 13.6),
            (52., -43., 14., 17.),
        ] {
            house(s, WHITE, [x, z, w, 13.], hi, 2., &[8.6]);
        }
        for i in 0..s.steps(18, 12, 6) {
            // She missed the snow, so he planted almond trees for her. When they come out it's white. It's a story. I like it though.
            let p = Vec2::new(-50. + 100. * odd(i), 6. + 42. * odd(i + 20));
            if p.x.abs() > 28. {
                s.post([112, 92, 76], p, &[(0.22, 0.5), (0.14, 2.6)], 6);
                s.boulder([242, 226, 230], p, 3.6, 1.7);
            }
        }
    } else {
        for (x, z, w) in [
            (-46., -38., 22.),
            (-16., -36., 24.),
            (22., -38., 30.),
            (50., -37., 12.),
        ] {
            s.broken(tone(c, -8), [x, z, w, 1.4], 7., 1.6);
            s.broken(tone(c, -8), [x - 0.5 * w, z - 4., 1.4, 9.], 7., 1.3);
        }
        s.broken(c, [0., 27., 14., 1.2], 0., 1.4);
        for i in 0..14 {
            let e = if i % 2 == 0 { 1. } else { -1. };
            let p = Vec2::new(e * (32. + 26. * odd(i)), -14. + 62. * odd(i + 11));
            s.post(
                [52, 82, 52],
                p,
                &[(0.3, 0.5), (0.9, 2.), (0.7, 6.), (0., 9.)],
                7,
            );
        }
    }
    if phase == "sack" {
        for (x, z, r) in [(-12., -18., 1.6), (15., -12., 1.3), (30., -34., 1.8)] {
            s.post(
                [232, 122, 42],
                Vec2::new(x, z),
                &[
                    (r, if z < -28. { 7. } else { y }),
                    (0.7 * r, 2. * r + y),
                    (0., 4. * r + y),
                ],
                7,
            );
            s.boulder([92, 86, 82], Vec2::new(x + 1., z), 12. + r, 2. * r);
        }
        // They're taking the pillars. You'll find them in Seville, holding up something else.
        for (i, x) in [34., 38., 42.].into_iter().enumerate() {
            s.beam(
                [196, 122, 112],
                Vec3::new(x, y + 1., 2.),
                Vec3::new(x + 0.4, y + 1., 5.4),
                0.24,
            );
            folk(s, &[(x - 0.3, 1.4 + 0.1 * i as f32), (x + 0.6, 6.)], y);
        }
    } else if phase == "now" {
        folk(s, &[(-34., 24.), (-33., 25.), (8., 21.)], y);
    }
}

/// Poblet. The kings are in boxes, up on a shelf, over an arch, with their feet on a lion.
pub(super) fn poblet(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [206, 180, 142];
    s.block([186, 172, 142], [0., 0., 150., 124.], 0., 0.64);
    // A wall round it, a gate in that with two fat towers. The church goes along x, and the front's at -x.
    for (plan, a, b) in [
        (
            [-68., 0., 2.6, 112.],
            Vec2::new(-69., -56.),
            Vec2::new(-69., 56.),
        ),
        (
            [0., 55., 138., 2.6],
            Vec2::new(-69., 56.),
            Vec2::new(69., 56.),
        ),
        (
            [0., -55., 138., 2.6],
            Vec2::new(-69., -56.),
            Vec2::new(69., -56.),
        ),
        (
            [68., 0., 2.6, 112.],
            Vec2::new(69., -56.),
            Vec2::new(69., 56.),
        ),
    ] {
        s.block(c, plan, 0., 11.);
        s.merlons(c, [a, b], 11., 2.6, [1.4, 1.3, 0.7]);
    }
    for (x, z) in [
        (-68., -56.),
        (-68., 56.),
        (68., -56.),
        (68., 56.),
        (0., 56.),
        (0., -56.),
        (68., 0.),
    ] {
        s.block(c, [x, z, 8., 8.], 0., 15.);
    }
    for e in [-1., 1.] {
        let p = Vec2::new(-69., -20. + 5.8 * e);
        s.post(c, p, &[(4.4, 0.), (4.2, 17.), (4.8, 17.8), (4.8, 20.)], 8);
        for k in 0..8 {
            let v = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
            let q = p + 4. * v;
            s.block(c, [q.x, q.y, 1.4, 1.4], 20., 21.4);
        }
    }
    s.block(c, [-69., -20., 5., 8.], 0., 15.);
    s.light(
        DARK,
        Vec3::new(-71.54, y, -20.),
        Vec2::NEG_X,
        [3.4, 5.4],
        true,
    );
    let burnt = phase == "burnt";
    let roof = |s: &mut Site, plan: [f32; 4], hi: [f32; 2]| {
        let [x, z, a, b] = plan;
        if burnt && (x + z) as i32 % 2 == 0 {
            for t in along(a.max(b) - 4., 5) {
                let p = if a > b {
                    [Vec2::new(x + t, z - 0.5 * b), Vec2::new(x + t, z)]
                } else {
                    [Vec2::new(x - 0.5 * a, z + t), Vec2::new(x, z + t)]
                };
                s.beam(DARK, point(p[0], hi[0]), point(p[1], hi[1]), 0.24);
            }
            return;
        }
        s.placed(Vec2::new(x, z), if a > b { 0. } else { 0.5 * PI }, |s| {
            s.gabled(TILE, [0., 0., a.max(b) + 0.8, a.min(b) + 0.8], hi)
        });
    };
    s.block(c, [0., 22., 84., 11.], 0., 20.);
    roof(s, [0., 22., 84., 11.], [20., 23.]);
    for z in [13., 31.] {
        s.block(c, [0., z, 84., 7.], 0., 11.);
        for x in along(78., s.steps(9, 7, 4)) {
            let e = if z > 20. { 1. } else { -1. };
            s.light(
                DARK,
                Vec3::new(x, 13.4, 22. + 5.54 * e),
                Vec2::Y * e,
                [1.7, 4.4],
                true,
            );
            if e > 0. {
                s.light(DARK, Vec3::new(x, 4., 34.54), Vec2::Y, [1.6, 4.4], true);
            }
        }
    }
    s.block(c, [28., 22., 11., 40.], 0., 20.);
    s.post(
        c,
        Vec2::new(42., 22.),
        &[(6.6, 0.), (6.6, 14.), (0., 17.)],
        12,
    );
    // The eight-sided lantern. They never got round to the pointy bit, and that was seven hundred years ago.
    s.post(
        c,
        Vec2::new(28., 22.),
        &[(5.2, 20.), (5.2, 36.), (5.6, 36.4), (5.6, 37.)],
        8,
    );
    for k in 0..8 {
        let v = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
        for h in [24., 30.] {
            s.light(
                DARK,
                point(Vec2::new(28., 22.) + 4.86 * v, h),
                v,
                [1.7, 4.4],
                true,
            );
        }
    }
    s.block(WHITE, [-42.6, 22., 1.6, 15.], 0., 15.);
    s.light(
        DARK,
        Vec3::new(-43.44, y, 22.),
        Vec2::NEG_X,
        [2.6, 5.],
        true,
    );
    for z in [18.4, 25.6] {
        s.medal(DARK, Vec3::new(-43.46, 9., z), Vec2::NEG_X, 1.1);
    }
    // The cloister, and the wash-house sticking out into it, where you did your hands. There are thirty-one taps.
    s.block(TURF, [2., -10., 34., 34.], 0., y);
    for (plan, _) in [
        ([2., 5.4, 42., 6.], 0),
        ([2., -26.6, 42., 6.], 1),
        ([-16.4, -10., 6., 34.], 2),
        ([20.6, -10., 6., 34.], 3),
    ] {
        s.block(c, plan, 4.6, 7.2);
        let [x, z, a, b] = plan;
        let v = if a > b {
            Vec2::new(0., -(z + 10.).signum())
        } else {
            Vec2::new(-(x - 2.).signum(), 0.)
        };
        for t in along(a.max(b) - 3., s.steps(11, 8, 5)) {
            let q = Vec2::new(x, z) + 2.7 * v + t * v.perp();
            s.block(c, [q.x, q.y, 0.7, 0.7], 0., 4.7);
            if s.near() {
                s.rod(
                    WHITE,
                    point(q + 1.6 * v.perp(), y),
                    point(q + 1.6 * v.perp(), 4.6),
                    0.1,
                );
            }
        }
    }
    s.post(c, Vec2::new(2., 1.), &[(4., 4.), (4., 6.4), (0., 9.)], 6);
    s.post(
        WHITE,
        Vec2::new(2., 1.),
        &[(0.5, 0.), (0.5, 1.4), (1.8, 1.7), (1.8, 2.), (0.3, 2.)],
        14,
    );
    for (plan, hi) in [
        ([30., -14., 13., 44.], 15.),
        ([4., -38., 44., 14.], 13.),
        ([-28., -14., 15., 50.], 14.),
        ([48., -30., 14., 30.], 11.),
        ([-50., 8., 11., 50.], 8.),
    ] {
        s.block(c, plan, 0., hi);
        glaze(s, Some(WHITE), plan, &[2., 8.4], [1.3, 2.4, 5.]);
        roof(s, plan, [hi, hi + 3.4]);
    }
    if burnt {
        for (x, z, r) in [(4., -38., 2.), (-28., -20., 2.4), (30., -6., 1.8)] {
            s.post(
                [232, 122, 42],
                Vec2::new(x, z),
                &[(r, 12.), (0.7 * r, 12. + 2. * r), (0., 12. + 4. * r)],
                7,
            );
            s.boulder([92, 86, 82], Vec2::new(x + 1.6, z), 22. + r, 2.4 * r);
        }
        folk(
            s,
            &[
                (-76., -20.),
                (-77., -18.),
                (-78., -21.),
                (-60., -14.),
                (-59., -12.),
                (-46., 30.),
            ],
            y,
        );
        for i in 0..8 {
            s.block(
                OAK,
                [-56. + 3. * i as f32, -34. + 4. * odd(i), 1.4, 0.9],
                y,
                y + 0.7,
            );
        }
    } else {
        folk(
            s,
            &[
                (-46., 22.),
                (-48., 24.),
                (-6., -4.),
                (10., -14.),
                (-60., -20.),
            ],
            y,
        );
        for i in 0..s.steps(22, 14, 6) {
            // Vines. The monks do wine, and then they don't talk.
            let x = 45. + 2.2 * (i % 9) as f32;
            s.block(
                [92, 132, 66],
                [x, 40. - 12. * (i / 9) as f32, 0.7, 10.],
                0.4,
                y + 1.,
            );
        }
    }
}

/// Guadalupe. A cowman was looking for a cow.
pub(super) fn guadalupe(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [196, 160, 122];
    s.block([186, 170, 142], [0., 0., 104., 96.], 0., 0.64);
    if phase == "cow" {
        s.block(TURF, [0., 0., 100., 92.], 0., y);
        s.block([176, 162, 138], [4., 0., 9., 7.], 0., 4.4);
        s.gabled(TILE, [4., 0., 10., 8.], [4.4, 6.4]);
        s.block([176, 162, 138], [0., 0., 0.8, 2.4], 6., 8.);
        s.light(OAK, Vec3::new(-0.54, y, 0.), Vec2::NEG_X, [1.6, 2.8], true);
        // It was dead, and then it wasn't. That's how he knew. She was under it, in a box, with her crown on.
        for (x, z, t) in [(-12., 8., 0.4), (-17., 12., 2.), (12., 15., 1.)] {
            s.placed(Vec2::new(x, z), t, |s| {
                s.block([142, 92, 62], [0., 0., 1.9, 0.8], y + 0.7, y + 1.6);
                s.block([142, 92, 62], [1.2, 0., 0.6, 0.4], y + 1.3, y + 1.8);
                for (a, b) in [(-0.7, -0.3), (0.7, -0.3), (0.7, 0.3), (-0.7, 0.3)] {
                    s.rod(
                        [142, 92, 62],
                        Vec3::new(a, y, b),
                        Vec3::new(a, y + 0.8, b),
                        0.09,
                    );
                }
                s.rod(
                    WHITE,
                    Vec3::new(1.4, y + 1.8, -0.4),
                    Vec3::new(1.4, y + 1.8, 0.4),
                    0.05,
                );
            });
        }
        folk(s, &[(-9., 6.), (-8., 3.), (-7., 1.)], y);
        for i in 0..14 {
            let a = Vec2::from_angle(TAU * odd(i)) * (24. + 18. * odd(i + 9));
            tree(s, a, 7. + 4. * odd(i + 3), i);
        }
        return;
    }
    // The church front's at +z, up some steps, between two square towers that don't match.
    climb(s, STONE, [-12., 31., 26., 9.], [y, 3.4], Vec2::NEG_Y, 14);
    s.block(STONE, [-12., 22., 30., 9.], 0., 3.4);
    s.block(c, [-12., -4., 24., 44.], 0., 21.);
    s.placed(Vec2::new(-12., -4.), 0.5 * PI, |s| {
        s.gabled(TILE, [0., 0., 45., 25.], [21., 25.6])
    });
    for x in [-18.4, -12., -5.6] {
        s.light(
            if x == -12. { [82, 92, 142] } else { OAK },
            Vec3::new(x, 3.4, 18.04),
            Vec2::Y,
            [3.2, 6.6],
            true,
        );
        s.block(WHITE, [x, 18.1, 4.2, 0.4], 10.2, 10.6);
    }
    s.medal([82, 92, 142], Vec3::new(-12., 16., 18.06), Vec2::Y, 2.6);
    for (x, hi, w) in [(-30., 27., 9.), (5., 24., 10.)] {
        s.block(c, [x, 15., w, 10.], 0., hi);
        for v in SIDES {
            let o = Vec2::new(x, 15.);
            s.merlons(
                c,
                [o + 0.47 * w * (v + v.perp()), o + 0.47 * w * (v - v.perp())],
                hi,
                1.8,
                [1., 1.3, 0.6],
            );
        }
        for h in [8., 15.] {
            s.light(DARK, Vec3::new(x, h, 20.04), Vec2::Y, [1.3, 2.8], true);
        }
    }
    s.post(
        c,
        Vec2::new(-12., -20.),
        &[(6., 21.), (6., 30.), (6.6, 30.4)],
        8,
    );
    s.post(TILE, Vec2::new(-12., -20.), &[(6.8, 30.4), (0., 35.)], 8);
    if phase == "now" {
        // The room where she lives. She turns round, so she can see who's at the back.
        s.post(c, Vec2::new(-12., -33.), &[(8., 0.), (8., 20.)], 8);
        s.post(
            TILE,
            Vec2::new(-12., -33.),
            &[(8.6, 20.), (3., 24.), (3., 26.)],
            8,
        );
        dome(s, LEAD, Vec2::new(-12., -33.), 3., 26., 3.);
    }
    // The cloister's got orange trees, and a thing in the middle like a very tall wedding cake, done in brick.
    let o = Vec2::new(28., -10.);
    s.block(TURF, [o.x, o.y, 34., 34.], 0., y);
    for v in SIDES {
        let q = o + 20. * v;
        s.block(
            c,
            [q.x, q.y, 6. + 40. * v.y.abs(), 6. + 40. * v.x.abs()],
            9.2,
            11.,
        );
        s.taper(
            TILE,
            [q.x, q.y, 6.8 + 40. * v.y.abs(), 6.8 + 40. * v.x.abs()],
            11.,
            12.8,
            [0.4 + 40. * v.y.abs(), 0.4 + 40. * v.x.abs()],
        );
        for t in along(34., s.steps(9, 7, 5)) {
            let p = o + 17.2 * v + t * v.perp();
            s.block(WHITE, [p.x, p.y, 0.9, 0.9], 0., 9.3);
            if s.near() {
                s.light(
                    DARK,
                    point(p + 1.9 * v.perp() - 0.03 * v, 5.4),
                    -v,
                    [2., 3.4],
                    true,
                );
            }
        }
        s.block(
            c,
            [q.x, q.y, 1. + 38. * v.y.abs(), 1. + 38. * v.x.abs()],
            4.4,
            5.3,
        );
    }
    s.block(WHITE, [o.x, o.y, 5.4, 5.4], 0., 6.);
    for v in SIDES {
        s.light(DARK, point(o + 2.74 * v, y), v, [2., 3.8], true);
        s.gable(BRICK, [o.x + 2.3 * v.x, o.y + 2.3 * v.y, 5., 0.8], 6., 1.8);
    }
    for (r, lo, hi) in [(2.3, 6., 9.), (1.7, 9., 11.6), (1.1, 11.6, 13.6)] {
        s.post(
            [[206, 156, 112], [232, 226, 210], [82, 142, 112]][(lo / 3.) as usize % 3],
            o,
            &[(r, lo), (r, hi)],
            8,
        );
    }
    s.post([82, 142, 112], o, &[(1.2, 13.6), (0., 18.)], 8);
    for (i, (x, z)) in [
        (-9., -9.),
        (9., -9.),
        (9., 9.),
        (-9., 9.),
        (-9., 0.),
        (9., 0.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = o + Vec2::new(x, z);
        s.post([112, 86, 62], p, &[(0.16, 0.6), (0.13, 2.4)], 6);
        s.boulder([72, 112, 58], p, 3.4, 1.5);
        if s.near() {
            s.boulder(
                [232, 142, 42],
                p + Vec2::new(0.9, 0.8),
                3.3 + 0.2 * (i % 2) as f32,
                0.17,
            );
        }
    }
    for (plan, hi) in [([-38., -12., 14., 46.], 12.), ([28., 22., 40., 12.], 11.)] {
        house(s, c, plan, hi, 2.2, &[2., 7.]);
    }
    s.ring(STONE, Vec2::new(-14., 41.), [2.4, 3.], 0., y + 0.7);
    s.post(POND, Vec2::new(-14., 41.), &[(2.4, 0.), (2.4, y + 0.5)], 14);
    s.post(
        STONE,
        Vec2::new(-14., 41.),
        &[(0.4, y), (0.3, y + 1.8), (1., y + 2.1), (0.1, y + 2.3)],
        9,
    );
    if phase == "sailor" {
        // He said if the boat didn't sink he'd bring her a candle. It didn't sink. It's a five-pound candle.
        folk(s, &[(-12., 38.), (-11., 39.4), (-13.2, 39.2)], y);
        s.post(
            [242, 236, 214],
            Vec2::new(-11.5, 37.7),
            &[(0.09, y), (0.09, y + 1.9)],
            7,
        );
        s.post(
            [246, 196, 82],
            Vec2::new(-11.5, 37.7),
            &[(0.06, y + 1.9), (0.09, y + 2.05), (0., y + 2.3)],
            6,
        );
    }
    folk(
        s,
        &[(-20., 40.), (-19., 41.), (-4., 42.), (20., -4.), (6., 38.)],
        y,
    );
}

/// The chapel of El Salvador, Úbeda. It's a whole church, and it's for one man to be dead in.
pub(super) fn ubeda(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [218, 190, 142];
    s.block([196, 180, 152], [-8., 0., 92., 58.], 0., 0.64);
    // The front's at -x, looking down the square. The round end's at +x, and that's where he is.
    s.block(c, [-4., 0., 26., 21.], 0., 15.);
    s.gabled(TILE, [-4., 0., 27., 22.], [15., 18.4]);
    let r = 9.4;
    let n = s.steps(24, 16, 10);
    s.post(
        c,
        Vec2::new(17., 0.),
        &[(r, 0.), (r, 17.), (r + 0.6, 17.4), (r + 0.6, 18.2)],
        n,
    );
    if phase != "roofless" {
        s.post(
            TILE,
            Vec2::new(17., 0.),
            &[(r + 0.6, 18.2), (3., 23.4), (2., 23.6)],
            n,
        );
        s.post(c, Vec2::new(17., 0.), &[(2., 23.), (2., 26.), (0., 28.)], 8);
    }
    for i in 0..7 {
        let v = Vec2::from_angle(-1.5 + 0.5 * i as f32);
        s.light(
            DARK,
            point(Vec2::new(17., 0.) + (r - 0.04) * v, 11.),
            v,
            [1.5, 3.2],
            true,
        );
    }
    s.block(c, [-17.6, 0., 2.6, 16.], 0., 17.);
    s.placed(Vec2::new(-17.6, 0.), 0.5 * PI, |s| {
        s.gable(WHITE, [0., 0., 12., 2.6], 17., 4.)
    });
    for z in [-9.4, 9.4] {
        // Fat round posts on the corners, with a roof like a party hat.
        s.post(
            c,
            Vec2::new(-17.4, z),
            &[(2., 0.), (2., 14.), (2.4, 14.4), (2.4, 15.)],
            12,
        );
        s.post(
            c,
            Vec2::new(-17.4, z),
            &[(1.6, 15.), (1.6, 18.), (2., 18.2), (0.9, 20.), (0., 21.6)],
            12,
        );
    }
    s.light(OAK, Vec3::new(-18.94, y, 0.), Vec2::NEG_X, [3.2, 6.], true);
    for z in [-3.8, -2.6, 2.6, 3.8] {
        s.post(
            WHITE,
            Vec2::new(-19.4, z),
            &[(0.42, y), (0.34, 7.8), (0.6, 8.3)],
            8,
        );
        s.post(
            WHITE,
            Vec2::new(-19.4, z),
            &[(0.32, 9.2), (0.26, 13.4), (0.46, 13.8)],
            8,
        );
    }
    s.block(WHITE, [-19.2, 0., 1.4, 9.6], 8.3, 9.2);
    s.block(WHITE, [-19.2, 0., 1.4, 9.6], 13.8, 14.5);
    s.block(tone(c, 14), [-19., 0., 0.4, 4.4], 9.4, 13.4);
    for (z, h) in [(-1.2, 1.7), (0., 2.4), (1.2, 1.7)] {
        s.post(
            WHITE,
            Vec2::new(-19.3, z),
            &[(0.4, 9.4), (0.24, 9.4 + h), (0.28, 9.6 + h), (0., 10. + h)],
            7,
        );
    }
    s.block(c, [2., -13., 7., 7.], 0., 20.);
    for v in SIDES {
        s.light(
            DARK,
            point(Vec2::new(2., -13.) + 3.54 * v, 15.4),
            v,
            [1.5, 3.],
            true,
        );
    }
    s.post(
        [176, 122, 92],
        Vec2::new(2., -13.),
        &[(3.4, 20.), (3.2, 22.), (1.4, 24.), (0., 26.4)],
        8,
    );
    // The sacristy went on at a funny angle, because somebody wouldn't sell their garden.
    s.placed(Vec2::new(19., 13.5), -0.3, |s| {
        s.block(c, [0., 0., 15., 9.], 0., 10.);
        s.gabled(TILE, [0., 0., 16., 10.], [10., 12.4]);
        for x in along(13., 3) {
            s.square_pane(DARK, Vec3::new(x, 5., 4.54), Vec2::Y, [1.3, 2.]);
        }
    });
    // The Dean's house, next door. He got a palace for saying prayers for somebody. It's a hotel now, and it's got a ghost.
    let p = [-32., -19., 34., 17.];
    s.block(c, p, 0., 11.6);
    glaze(s, Some(WHITE), p, &[1.6, 7.], [1.5, 2.5, 5.4]);
    s.ridged(TILE, [p[0], p[1], p[2] + 1., p[3] + 1.], 11.6, 2.8);
    s.light(OAK, Vec3::new(-32., y, -10.46), Vec2::Y, [2.4, 4.], false);
    if phase == "roofless" {
        for x in [-22., -24.] {
            s.beam(OAK, Vec3::new(x, y, 13.), Vec3::new(x, 15., 13.), 0.2);
        }
        for i in 0..14 {
            s.block(
                tone(c, 10),
                [
                    -26. - 2.4 * (i % 7) as f32,
                    16. + 2.4 * (i / 7) as f32,
                    1.6,
                    1.2,
                ],
                y,
                y + 0.9,
            );
        }
        for i in 0..8 {
            let a = Vec2::from_angle(TAU * i as f32 / 8.) * 8.;
            s.rod(
                OAK,
                Vec3::new(17. + a.x, 18., a.y),
                Vec3::new(17., 23., 0.),
                0.16,
            );
        }
    } else {
        s.ring(STONE, Vec2::new(-36., 8.), [2., 2.5], 0., y + 0.7);
        s.post(POND, Vec2::new(-36., 8.), &[(2., 0.), (2., y + 0.5)], 12);
        for (x, z) in [(-46., 4.), (-46., 14.), (-28., 20.), (-40., 22.)] {
            s.post(
                [112, 86, 62],
                Vec2::new(x, z),
                &[(0.16, 0.6), (0.13, 2.4)],
                6,
            );
            s.boulder([72, 112, 58], Vec2::new(x, z), 3.2, 1.4);
        }
    }
    folk(
        s,
        &[
            (-26., 1.),
            (-27., 2.),
            (-30., 14.),
            (-34., -6.),
            (-44., 10.),
        ],
        y,
    );
}
