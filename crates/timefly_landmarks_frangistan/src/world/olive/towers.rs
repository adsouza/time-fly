//! Four towers, or three and a shop.
use super::*;

/// La Giralda. It hasn't got stairs. A man had to get up it five times a day, so they did him a road, for his donkey.
pub(super) fn giralda(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([196, 176, 146], [0., 0., 52., 46.], 0., 0.64);
    let (half, shaft) = (6.8, 50.5);
    s.block(STONE, [0., 0., 14.2, 14.2], 0., 3.2);
    s.block(BRICK, [0., 0., 2. * half, 2. * half], 0., shaft);
    for v in SIDES {
        let w = v.perp();
        // Up the middle there are windows. They go up as you go round, so no two sides agree.
        for k in 0..6 {
            let h = 9. + 6.6 * k as f32 + if v.x == 0. { 1.6 } else { 0. };
            let at = |t: f32, h: f32| point((half + 0.04) * v + t * w, h);
            if h < 44. {
                for t in [-0.62, 0.62] {
                    s.light(DARK, at(t, h), v, [0.95, 2.6], true);
                }
                let q = (half + 0.12) * v;
                s.block(
                    WHITE,
                    [q.x, q.y, 0.3 + 2.9 * v.y.abs(), 0.3 + 2.9 * v.x.abs()],
                    h - 0.4,
                    h - 0.1,
                );
            }
        }
        // The net, both sides. It's all brick. It looks knitted.
        for t in [-4.3, 4.3] {
            let q = (half + 0.05) * v + t * w;
            s.block(
                tone(BRICK, 14),
                [q.x, q.y, 0.24 + 3.2 * v.y.abs(), 0.24 + 3.2 * v.x.abs()],
                21.,
                43.,
            );
            if s.near() {
                for r in 0..9 {
                    for e in [-1., 1.] {
                        let a = 22. + 2.3 * r as f32;
                        s.beam(
                            tone(BRICK, -26),
                            point(q + 0.14 * v - 1.5 * e * w, a),
                            point(q + 0.14 * v + 1.5 * e * w, a + 2.3),
                            0.1,
                        );
                    }
                }
            }
        }
        for t in along(12., s.steps(10, 8, 5)) {
            s.light(
                tone(BRICK, -34),
                point((half + 0.04) * v + t * w, 45.4),
                v,
                [0.8, 2.9],
                true,
            );
        }
    }
    s.block(WHITE, [0., 0., 14.4, 14.4], shaft - 1., shaft);
    if phase == "minaret" {
        s.block(BRICK, [0., 0., 6.8, 6.8], shaft, shaft + 14.4);
        for v in SIDES {
            s.light(DARK, point(3.44 * v, shaft + 1.), v, [1.6, 3.8], true);
            s.merlons(
                BRICK,
                [half * (v + v.perp()), half * (v - v.perp())],
                shaft,
                1.7,
                [1., 1.5, 0.5],
            );
        }
        dome(s, BRICK, Vec2::ZERO, 3., shaft + 14.4, 3.);
        // Four gold balls, going up, smaller and smaller. They could see them a day's walk off.
        let gold: Colour = [226, 182, 82];
        let mut h = shaft + 17.;
        for r in [1.5, 1.2, 0.9, 0.6] {
            s.boulder(gold, Vec2::ZERO, h + r, r);
            h += 1.9 * r;
        }
        s.post(gold, Vec2::ZERO, &[(0.12, shaft + 17.), (0.1, h + 0.6)], 6);
    } else {
        // The bells. There are twenty-four, and they've all got names, and they turn right over.
        let c: Colour = [222, 200, 166];
        s.block(c, [0., 0., 13.2, 13.2], shaft, shaft + 1.4);
        for v in SIDES {
            let w = v.perp();
            for t in [-5.6, -3.4, -1.7, 1.7, 3.4, 5.6] {
                let q = 5.7 * v + t * w;
                s.block(c, [q.x, q.y, 1.1, 1.1], shaft + 1.4, shaft + 9.6);
            }
            for t in [-4.5, -2.5, 0., 2.5, 4.5] {
                let q = 5.5 * v + t * w;
                s.post(
                    [122, 112, 82],
                    q,
                    &[
                        (if t == 0. { 1.1 } else { 0.62 }, shaft + 3.6),
                        (0.4, shaft + 5.4),
                        (0., shaft + 5.7),
                    ],
                    s.steps(9, 7, 5),
                );
            }
            let g = 5.8 * (v + w);
            s.post(
                [72, 72, 78],
                g,
                &[
                    (0.6, shaft + 11.4),
                    (0.3, shaft + 12.6),
                    (0.7, shaft + 13.4),
                    (0.2, shaft + 14.6),
                ],
                7,
            );
        }
        s.block(c, [0., 0., 13.6, 13.6], shaft + 9.6, shaft + 11.4);
        s.block(tone(c, -30), [0., 0., 7., 7.], shaft, shaft + 11.4);
        for (half, lo, hi) in [(4.4, 11.4, 19.6), (3.3, 19.6, 26.6)] {
            s.block(c, [0., 0., 2. * half, 2. * half], shaft + lo, shaft + hi);
            s.block(
                WHITE,
                [0., 0., 2. * half + 1., 2. * half + 1.],
                shaft + hi - 0.7,
                shaft + hi,
            );
            for v in SIDES {
                s.light(
                    DARK,
                    point((half + 0.03) * v, shaft + lo + 1.4),
                    v,
                    [0.8 * half, 0.62 * (hi - lo)],
                    true,
                );
            }
        }
        let n = s.steps(14, 10, 7);
        s.post(
            c,
            Vec2::ZERO,
            &[
                (2.6, shaft + 26.6),
                (2.6, shaft + 32.),
                (3., shaft + 32.4),
                (1.8, shaft + 32.6),
                (1.8, shaft + 35.6),
                (2.1, shaft + 36.),
                (1.6, shaft + 37.6),
                (0., shaft + 38.6),
            ],
            n,
        );
        // She's four metres high. She's called the thing that turns, and then the tower got called after her.
        let b: Colour = [122, 142, 112];
        let top = shaft + 38.2;
        s.boulder(b, Vec2::ZERO, top + 0.8, 0.8);
        s.post(
            b,
            Vec2::ZERO,
            &[
                (0.7, top + 1.4),
                (0.42, top + 3.2),
                (0.5, top + 4.),
                (0.18, top + 4.5),
                (0.3, top + 4.9),
                (0., top + 5.4),
            ],
            8,
        );
        s.rod(
            b,
            Vec3::new(0.7, top + 1.4, 0.),
            Vec3::new(0.7, top + 5.8, 0.),
            0.07,
        );
        s.block(b, [-0.9, 0., 1.7, 0.1], top + 2.4, top + 4.);
        for x in [-20., -13., 13., 20.] {
            for z in [14., 20.] {
                s.post(
                    [112, 86, 62],
                    Vec2::new(x, z),
                    &[(0.16, 0.6), (0.13, 2.4)],
                    6,
                );
                s.boulder([72, 112, 58], Vec2::new(x, z), 3.3, 1.4);
                if s.near() {
                    s.boulder([232, 142, 42], Vec2::new(x + 0.9, z + 0.8), 3.2, 0.17);
                    s.boulder([232, 142, 42], Vec2::new(x - 0.8, z + 1.), 3.8, 0.17);
                }
            }
        }
    }
    s.light(
        OAK,
        Vec3::new(-2., y, half + 0.34),
        Vec2::Y,
        [1.4, 2.4],
        true,
    );
    folk(
        s,
        &[
            (-4., 12.),
            (-3., 13.),
            (8., 16.),
            (15., -10.),
            (16., -11.),
            (-17., 3.),
        ],
        y,
    );
    if phase == "minaret" {
        // The donkey. It knows the way.
        s.block([132, 116, 102], [3., 10., 1.3, 0.5], y + 0.7, y + 1.3);
        s.block([132, 116, 102], [3.8, 10., 0.5, 0.3], y + 1.2, y + 1.7);
        for (x, z) in [(2.5, 9.85), (2.5, 10.15), (3.5, 9.85), (3.5, 10.15)] {
            s.rod(
                [132, 116, 102],
                Vec3::new(x, y, z),
                Vec3::new(x, y + 0.8, z),
                0.07,
            );
        }
    }
}

/// San Martín, Teruel. The road's got nowhere else to go, so it goes through.
pub(super) fn martin(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let green: Colour = [72, 142, 108];
    let c = BRICK;
    s.block([186, 166, 142], [0., 0., 56., 48.], 0., 0.64);
    let half = 4.4;
    // The road runs along z, under the arch.
    for e in [-1., 1.] {
        s.block(c, [(half - 1.) * e, 0., 2., 2. * half], 0., 8.4);
    }
    s.block(c, [0., 0., 2. * half, 2. * half], 8.4, 31.);
    for v in [Vec2::Y, Vec2::NEG_Y] {
        for e in [-1., 1.] {
            let q = (half - 0.5) * v;
            s.beam(
                c,
                Vec3::new(2.4 * e, 5.4, q.y),
                Vec3::new(0., 8.6, q.y),
                0.5,
            );
        }
    }
    if phase == "mended" {
        s.block(
            [206, 196, 172],
            [-half + 0.8, 0., 2.6, 2. * half + 0.8],
            0.,
            5.4,
        );
        s.block(
            [206, 196, 172],
            [half - 0.8, 0., 2.6, 2. * half + 0.8],
            0.,
            5.4,
        );
    }
    for v in SIDES {
        let w = v.perp();
        let at = |t: f32, h: f32| point((half + 0.05) * v + t * w, h);
        // Stars, and little green plates stuck in, and they catch the sun, and then everybody goes quiet.
        for (h, deep) in [
            (10., 0.5),
            (13., 0.5),
            (17.6, 0.5),
            (22.8, 0.5),
            (26., 0.5),
            (30.4, 0.7),
        ] {
            let q = half * v;
            s.block(
                tone(c, 14),
                [q.x, q.y, 0.36 + 8.6 * v.y.abs(), 0.36 + 8.6 * v.x.abs()],
                h,
                h + deep,
            );
            for t in along(8., s.steps(8, 6, 3)) {
                s.medal(green, at(t, h - 0.5), v, 0.27);
            }
        }
        for t in along(7.2, 4) {
            for r in 0..2 {
                let h = 14.4 + 1.7 * r as f32;
                s.medal(
                    if (t > 0.) == (r == 0) { green } else { WHITE },
                    at(t, h),
                    v,
                    0.55,
                );
                if s.near() {
                    for k in 0..4 {
                        let u = 0.8 * Vec2::from_angle(0.25 * PI + 0.5 * PI * k as f32);
                        s.beam(
                            tone(c, -20),
                            at(t, h) + point(0.05 * v, 0.),
                            at(t, h) + point(u.x * w + 0.05 * v, u.y),
                            0.07,
                        );
                    }
                }
            }
        }
        for t in [-1.7, 1.7] {
            s.light(DARK, at(t, 18.8), v, [1.5, 3.4], true);
            s.light(DARK, at(t, 23.8), v, [0.9, 1.7], true);
        }
        for t in [-3., -1., 1., 3.] {
            s.light(DARK, at(t, 27.), v, [1., 2.5], true);
        }
        s.merlons(
            c,
            [half * (v + w), half * (v - w)],
            31.1,
            1.5,
            [0.9, 1.3, 0.5],
        );
    }
    if phase == "built" {
        // The other one's not here. It's at the other end of the town. He's just seen it.
        folk(s, &[(-6., 9.), (-7., 9.6), (6., 12.)], y);
    }
    s.block(c, [15., -6., 20., 12.], 0., 12.);
    s.gabled(TILE, [15., -6., 21., 13.], [12., 14.4]);
    for x in [9., 15., 21.] {
        s.light(DARK, Vec3::new(x, 5., 0.04), Vec2::Y, [1.4, 3.4], true);
    }
    house(
        s,
        [222, 196, 162],
        [-16., -6., 14., 11.],
        9.,
        1.8,
        &[1.4, 4.6],
    );
    house(
        s,
        [206, 156, 132],
        [-17., 12., 12., 9.],
        8.,
        1.6,
        &[1.4, 4.6],
    );
    folk(s, &[(0.4, 7.), (-0.6, 2.), (0.2, -8.), (3., 15.)], y);
}

/// Torre de Bujaco. The holes in the top are for putting things on people.
pub(super) fn bujaco(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [192, 164, 128];
    let fine: Colour = [206, 180, 138];
    s.block([192, 180, 158], [0., 0., 72., 50.], 0., 0.64);
    // The wall goes along x and the square's at +z. The tower's stuck out in front of it, to be annoying.
    s.block(c, [0., -9., 70., 4.], 0., 11.);
    s.merlons(
        c,
        [Vec2::new(-35., -7.4), Vec2::new(35., -7.4)],
        11.,
        2.2,
        [1.2, 1.3, 0.7],
    );
    s.block(c, [-6., -1.4, 10., 10.4], 0., 25.);
    for v in SIDES {
        let o = Vec2::new(-6., -1.4);
        s.merlons(
            c,
            [o + 5. * v + 4.8 * v.perp(), o + 5. * v - 4.8 * v.perp()],
            25.,
            1.9,
            [1.1, 1.5, 0.6],
        );
    }
    for h in [7., 13., 19.] {
        s.block(tone(c, 10), [-6., -1.4, 10.3, 10.7], h, h + 0.35);
    }
    if phase != "siege" {
        // The balcony, where they read out the rules.
        s.block(fine, [-6., 4.6, 5., 2.4], 12.6, 13.);
        for x in along(5., 8) {
            s.rod(
                DARK,
                Vec3::new(-6. + x, 13., 5.7),
                Vec3::new(-6. + x, 14.1, 5.7),
                0.04,
            );
        }
        s.beam(
            DARK,
            Vec3::new(-8.5, 14.1, 5.7),
            Vec3::new(-3.5, 14.1, 5.7),
            0.06,
        );
        s.light(DARK, Vec3::new(-6., 13., 3.84), Vec2::Y, [1.7, 3.2], false);
        s.block(fine, [-6., 4.4, 7., 1.4], 22., 25.8);
        for x in [-9., -7., -5., -3.] {
            s.beam(fine, Vec3::new(x, 20.4, 3.8), Vec3::new(x, 22., 4.8), 0.3);
        }
        // The Arch of the Star. It's on a slant, because a lady's coach couldn't get round the corner.
        s.placed(Vec2::new(18., -7.4), -0.16, |s| {
            for x in [-5.6, 5.6] {
                s.block(fine, [x, 0., 3.4, 5.4], 0., 10.);
            }
            s.arch_bay(fine, [0., 0., 7.8, 5.4], 4.4, 3., 10.);
            s.block(WHITE, [0., 0., 15.4, 6.], 9.6, 10.2);
            s.merlons(
                fine,
                [Vec2::new(-7.4, 2.4), Vec2::new(7.4, 2.4)],
                10.2,
                2.1,
                [1.2, 1.3, 0.7],
            );
            s.block(fine, [0., -1., 3., 2.], 10.2, 13.4);
            s.post(
                [72, 92, 152],
                Vec2::new(0., 0.3),
                &[(0.4, 10.4), (0.3, 11.8), (0.24, 12.2), (0., 12.6)],
                7,
            );
        });
        s.block(WHITE, [-20., 0., 12., 9.], 0., 7.);
        s.gabled(TILE, [-20., 0., 13., 10.], [7., 9.4]);
        s.block(WHITE, [-20., 4.4, 2.4, 1.], 7., 11.);
        for x in along(10., 3) {
            s.light(
                DARK,
                Vec3::new(-20. + x, y, 4.53),
                Vec2::Y,
                [2.2, 4.2],
                true,
            );
        }
        stork(s, Vec2::new(-9.6, -5.), 26.4);
        stork(s, Vec2::new(-20., 4.4), 11.);
        folk(
            s,
            &[
                (16., 4.),
                (17., 6.),
                (18., -7.),
                (-4., 9.),
                (-3., 10.),
                (4., 14.),
                (-14., 12.),
            ],
            y,
        );
        if phase == "clock" {
            s.medal(WHITE, Vec3::new(-6., 17.4, 3.86), Vec2::Y, 1.6);
            s.beam(
                DARK,
                Vec3::new(-6., 17.4, 3.96),
                Vec3::new(-6., 18.7, 3.96),
                0.07,
            );
            s.beam(
                DARK,
                Vec3::new(-6., 17.4, 3.96),
                Vec3::new(-5.2, 17., 3.96),
                0.07,
            );
            s.post(DARK, Vec2::new(-6., 1.), &[(0.12, 25.), (0.08, 29.)], 6);
        } else {
            // Ceres. She's Roman. She's holding some corn, and they didn't know who she was for ages.
            s.block(fine, [-6., 1., 2.4, 1.4], 25., 26.6);
            s.post(
                WHITE,
                Vec2::new(-6., 1.),
                &[
                    (0.7, 26.6),
                    (0.44, 28.),
                    (0.52, 28.7),
                    (0.2, 29.1),
                    (0.3, 29.5),
                    (0., 29.9),
                ],
                8,
            );
        }
    } else {
        // They've been out here for six months. There are forty knights in there, and they've gone up the top.
        for i in 0..7 {
            let p = Vec2::new(-28. + 9.4 * i as f32, 17. + 4. * odd(i));
            s.post(
                [[222, 206, 172], [172, 82, 62], [206, 180, 126]][i % 3],
                p,
                &[(2.2, 0.6), (2.1, 1.9), (0., 4.2)],
                9,
            );
        }
        for i in 0..9 {
            folk(s, &[(-26. + 6. * i as f32, 9. + 3. * odd(i + 5))], y);
        }
        for i in 0..6 {
            folk(s, &[(-9.4 + 1.4 * i as f32, -1. + odd(i))], 25.02);
        }
        for x in [8., 9.4] {
            s.beam(OAK, Vec3::new(x, y, 0.), Vec3::new(x, 11.4, -6.6), 0.09);
        }
        for k in 0..14 {
            let t = (k as f32 + 0.5) / 14.;
            s.rod(
                OAK,
                Vec3::new(8., y + 10.7 * t, -6.6 * t),
                Vec3::new(9.4, y + 10.7 * t, -6.6 * t),
                0.06,
            );
        }
    }
}

/// The silk shop, Valencia. The posts are all twisted, on purpose. It says on the wall you're not to be.
pub(super) fn llotja(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [214, 198, 162];
    s.block([196, 184, 162], [0., 0., 80., 62.], 0., 0.64);
    // Three bits in a row, facing +z: the big room, the tower with the prison in, and the sea judges.
    let (hall, front) = (-14., 10.);
    for plan in [
        [hall, front - 0.7, 34., 1.4],
        [hall, -front + 0.7, 34., 1.4],
        [hall - 16.3, 0., 1.4, 20.],
        [hall + 16.3, 0., 1.4, 20.],
    ] {
        s.block(c, plan, 0., 17.6);
    }
    s.block(c, [hall, 0., 34., 20.], 16.8, 17.8);
    for e in [-1., 1.] {
        s.merlons(
            c,
            [
                Vec2::new(hall - 17., 9.7 * e),
                Vec2::new(hall + 17., 9.7 * e),
            ],
            17.8,
            2.4,
            [1.5, 1.4, 0.6],
        );
        for x in [hall - 11., hall + 11.] {
            s.light(
                [82, 92, 112],
                Vec3::new(x, 4., 10.04 * e),
                Vec2::Y * e,
                [2.6, 7.6],
                true,
            );
            s.block(WHITE, [x, 10.1 * e, 3.4, 0.4], 3.4, 3.9);
            if s.near() {
                s.rod(
                    WHITE,
                    Vec3::new(x, 4., 10.12 * e),
                    Vec3::new(x, 10.6, 10.12 * e),
                    0.09,
                );
            }
        }
        for x in [hall - 17., hall - 5.6, hall + 5.6] {
            // The waterspouts. I'm not allowed to say what that one's doing.
            s.beam(
                tone(c, -20),
                Vec3::new(x, 16.6, 9.8 * e),
                Vec3::new(x, 16.9, 11.6 * e),
                0.24,
            );
            s.boulder(tone(c, -20), Vec2::new(x, 11.7 * e), 17., 0.36);
        }
    }
    s.light(OAK, Vec3::new(hall, y, 10.04), Vec2::Y, [4., 7.2], true);
    s.block(WHITE, [hall, 10.1, 5.4, 0.5], y + 7.6, y + 8.1);
    for x in [hall - 12., hall - 4., hall + 4., hall + 12.] {
        for z in [-3.4, 3.4] {
            let n = s.steps(26, 12, 4);
            s.post(
                c,
                Vec2::new(x, z),
                &[
                    (0.62, y),
                    (0.5, y + 0.8),
                    (0.44, 11.6),
                    (0.9, 13.),
                    (2.8, 16.8),
                ],
                s.steps(10, 8, 5),
            );
            if s.near() {
                for i in 0..n {
                    let [a, b] = [i, i + 1].map(|k| {
                        let v = Vec2::new(x, z) + 0.5 * Vec2::from_angle(0.55 * k as f32);
                        point(v, 1.5 + 10. * k as f32 / n as f32)
                    });
                    s.beam(tone(c, 14), a, b, 0.13);
                }
            }
        }
    }
    s.block(c, [8.6, -1., 11., 13.], 0., 26.);
    s.block(WHITE, [8.6, -1., 11.6, 13.6], 16.6, 17.1);
    for v in SIDES {
        let o = Vec2::new(8.6, -1.);
        let r = Vec2::new(5.4, 6.4);
        s.merlons(
            c,
            [o + r * (v + v.perp()), o + r * (v - v.perp())],
            26.,
            2.2,
            [1.3, 1.4, 0.6],
        );
    }
    // If you owed somebody you went up there, and you could see all the shops.
    s.square_pane(DARK, Vec3::new(8.6, 20., 5.53), Vec2::Y, [1.1, 1.5]);
    for x in [8.2, 8.6, 9.] {
        s.rod(DARK, Vec3::new(x, 20., 5.6), Vec3::new(x, 21.5, 5.6), 0.05);
    }
    if phase != "hall" {
        s.block(c, [22., 0., 16., 20.], 0., 17.);
        s.merlons(
            c,
            [Vec2::new(14.2, 9.7), Vec2::new(30., 9.7)],
            17.,
            2.,
            [1.2, 1.7, 0.6],
        );
        for x in along(16., 4) {
            s.square_pane(DARK, Vec3::new(22. + x, 2., 10.03), Vec2::Y, [1.3, 2.]);
            s.square_pane(
                [82, 92, 112],
                Vec3::new(22. + x, 7., 10.03),
                Vec2::Y,
                [2., 2.7],
            );
        }
        for x in along(16., s.steps(12, 9, 5)) {
            s.light(
                DARK,
                Vec3::new(22. + x, 12.4, 10.03),
                Vec2::Y,
                [0.8, 2.4],
                true,
            );
        }
        for x in along(15., 8) {
            s.medal(WHITE, Vec3::new(22. + x, 16., 10.05), Vec2::Y, 0.5);
        }
    }
    for (x, z) in [
        (6., -14.),
        (12., -14.),
        (18., -14.),
        (6., -20.),
        (12., -20.),
        (18., -20.),
    ] {
        s.post(
            [112, 86, 62],
            Vec2::new(x, z),
            &[(0.16, 0.6), (0.13, 2.4)],
            6,
        );
        s.boulder([72, 112, 58], Vec2::new(x, z), 3.2, 1.4);
        if s.near() {
            s.boulder([232, 142, 42], Vec2::new(x + 0.8, z + 0.9), 3.3, 0.17);
        }
    }
    s.ring(c, Vec2::new(15., -17.), [1.1, 1.5], 0., y + 0.7);
    s.post(POND, Vec2::new(15., -17.), &[(1.1, 0.), (1.1, y + 0.5)], 12);
    if phase == "hall" {
        for i in 0..5 {
            let x = -28. + 6. * i as f32;
            s.block(OAK, [x, 18., 3., 1.2], y, y + 0.9);
            for (k, col) in [[182, 62, 82], [72, 102, 162], [226, 196, 92]]
                .into_iter()
                .enumerate()
            {
                s.beam(
                    col,
                    Vec3::new(x - 1. + k as f32, y + 1.05, 17.6),
                    Vec3::new(x - 1. + k as f32, y + 1.05, 18.4),
                    0.17,
                );
            }
        }
    }
    folk(
        s,
        &[
            (-24., 20.),
            (-18., 20.),
            (-10., 21.),
            (hall, 13.),
            (hall + 1., 14.),
            (24., 14.),
            (3., 16.),
            (hall - 2., 1.),
        ],
        y,
    );
}
