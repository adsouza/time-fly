//! The high flat part, where it's nine months of winter and three of hell, they say, and then they build something.
use super::*;

/// El Escorial. He'd got most of the world, and he sat in a small room in this and did the paperwork.
pub(super) fn escorial(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let (l, w, hi) = (205., 160., 20.);
    s.block([196, 188, 172], [0., 0., l + 60., w + 56.], 0., 0.64);
    let part = phase == "building";
    let g: Colour = GRANITE;
    // It's a griddle. St Lawrence was cooked on one, and he said turn me over I'm done. So it's got bars.
    let bar = |s: &mut Site, plan: [f32; 4], top: f32| {
        let [x, z, a, b] = plan;
        s.block(g, plan, 0., top);
        glaze(
            s,
            Some(WHITE),
            plan,
            if top > 18. {
                &[2., 6.4, 10.8, 15.4]
            } else {
                &[2., 6.4]
            },
            [1.1, 1.9, 5.],
        );
        if !part {
            s.placed(Vec2::new(x, z), if a > b { 0. } else { 0.5 * PI }, |s| {
                s.ridged(SLATE, [0., 0., a.max(b) + 0.4, a.min(b) + 0.8], top, 6.)
            });
        }
    };
    for (i, plan) in [
        [0., 0.5 * w - 7., l, 13.],
        [0., 7. - 0.5 * w, l, 13.],
        [0.5 * l - 7., 0., 13., w],
        [7. - 0.5 * l, 0., 13., w],
        [-34., 45., 11., 58.],
        [-66., 45., 11., 58.],
        [-52., 47., 88., 10.],
        [-52., -47., 88., 10.],
        [-34., -45., 11., 58.],
        [-66., -45., 11., 58.],
        [40., 44., 11., 60.],
    ]
    .into_iter()
    .enumerate()
    {
        bar(s, plan, if part { 5. + 13. * odd(i + 3) } else { hi });
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = Vec2::new(0.5 * (l - 12.) * x, 0.5 * (w - 12.) * z);
            s.block(g, [p.x, p.y, 16., 16.], 0., if part { 26. } else { 34. });
            glaze(
                s,
                Some(WHITE),
                [p.x, p.y, 16., 16.],
                &[6.4, 15.4, 24.],
                [1.1, 1.9, 5.],
            );
            if !part {
                hat(s, p, 8.2, 34., 17.);
            }
        }
    }
    // The church's in the middle, and he had a hole cut in it by his bed, so he could go without going.
    let c = Vec2::new(44., 0.);
    s.block(
        g,
        [c.x - 4., c.y, 62., 50.],
        0.,
        if part { 14. } else { 30. },
    );
    if part {
        for i in 0..10 {
            let v = c + 17. * Vec2::from_angle(TAU * i as f32 / 10.);
            s.rod(OAK, point(v, 13.), point(v, 34.), 0.22);
        }
        for (x, z) in [(20., 20.), (64., -18.), (-50., 0.), (-20., 74.)] {
            // Cranes, with a wheel you walk round in. It's a man being a hamster.
            s.beam(OAK, Vec3::new(x, 12., z), Vec3::new(x, 34., z), 0.35);
            s.beam(OAK, Vec3::new(x, 30., z), Vec3::new(x + 13., 40., z), 0.3);
            s.rod(
                DARK,
                Vec3::new(x + 13., 40., z),
                Vec3::new(x + 13., 20., z),
                0.05,
            );
            s.block(g, [x + 13., z, 2., 2.], 18.4, 20.);
        }
    } else {
        s.gabled(LEAD, [c.x - 4., c.y, 63., 18.], [30., 36.]);
        s.placed(c, 0.5 * PI, |s| {
            s.gabled(LEAD, [0., 0., 51., 18.], [30., 36.])
        });
        let n = s.steps(28, 18, 9);
        s.post(
            g,
            c,
            &[
                (12., 30.),
                (12., 40.),
                (11., 40.),
                (11., 56.),
                (12., 56.),
                (12., 57.6),
            ],
            n,
        );
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            s.light(
                [62, 76, 112],
                point(c + 11.02 * v, 43.),
                v,
                [3.4, 9.6],
                true,
            );
            s.post(
                WHITE,
                c + 11.8 * Vec2::from_angle(TAU * i as f32 / 8.),
                &[(0.8, 40.), (0.7, 55.6)],
                8,
            );
        }
        dome(s, g, c, 11., 57.6, 13.);
        s.post(
            g,
            c,
            &[(3., 70.), (3., 77.), (3.5, 77.), (1., 81.), (0.8, 86.)],
            10,
        );
        s.post(
            COPPER,
            c,
            &[(0.3, 85.6), (1.1, 87.), (0.3, 88.4), (0.1, 92.)],
            10,
        );
        for z in [-1., 1.] {
            let p = Vec2::new(9., 24. * z);
            s.block(g, [p.x, p.y, 13., 13.], 0., 46.);
            for v in SIDES {
                s.light(DARK, point(p + 6.52 * v, 36.), v, [3.4, 7.4], true);
            }
            dome(s, g, p, 5.8, 46., 7.);
            s.post(g, p, &[(1.4, 52.6), (1.4, 57.), (0., 61.)], 8);
        }
        for (x, z) in [(6., -6.), (6., 0.), (6., 6.)] {
            s.light(
                DARK,
                Vec3::new(c.x - 35.04, 0.7, z),
                Vec2::NEG_X,
                [x * 0.6, 7.4],
                true,
            );
        }
    }
    // The way in: it's got six kings from the Bible on the inside. They're looking at your shoes.
    s.block(
        g,
        [-0.5 * l - 1.4, 0., 6., 28.],
        0.,
        if part { 9. } else { 24. },
    );
    if !part {
        s.placed(Vec2::new(-0.5 * l - 1.4, 0.), 0.5 * PI, |s| {
            s.placed(Vec2::ZERO, 0.5 * PI, |s| {
                s.gable(g, [0., 0., 6., 28.], 24., 7.)
            })
        });
        for t in along(26., 8) {
            s.post(
                WHITE,
                Vec2::new(-0.5 * l - 4.8, t),
                &[(0.8, 0.6), (0.7, 12.6)],
                9,
            );
        }
        s.light(
            OAK,
            Vec3::new(-0.5 * l - 4.44, 0.7, 0.),
            Vec2::NEG_X,
            [4., 7.],
            false,
        );
        for (x, z) in [(96., 64.), (74., 64.), (96., -64.), (74., -64.)] {
            s.block([72, 108, 62], [x, z, 9., 12.], 0.4, 1.6);
        }
    }
    let y = 0.66;
    let crowd: Vec<_> = (0..if part { 18 } else { 8 })
        .map(|i| (-0.5 * l - 8. - 16. * odd(i), -30. + 60. * odd(i + 12)))
        .collect();
    folk(s, &crowd, y);
}

/// Burgos. There's a man in there who eats flies. He's up on the wall and he does it every hour.
pub(super) fn burgos(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [224, 214, 192];
    let y = 0.66;
    s.block([196, 186, 166], [0., 0., 136., 92.], 0., 0.64);
    let first = phase == "new";
    let (nave, aisle) = (24., 12.);
    s.block(c, [-6., 0., 84., 13.], 0., nave);
    s.ridged(TILE, [-6., 0., 84.6, 14.], nave, 4.);
    s.block(c, [-6., 0., 84., 30.], 0., aisle);
    for e in [-1., 1.] {
        s.taper(
            TILE,
            [-6., 11. * e, 84.6, 8.6],
            aisle,
            aisle + 2.6,
            [84.6, 0.4],
        );
        for i in 0..8 {
            let x = -43. + 10.6 * i as f32;
            if (x - 12.).abs() < 8. {
                continue;
            }
            lancet(
                s,
                Vec3::new(x + 5., aisle + 3.6, 6.54 * e),
                Vec2::Y * e,
                [2.8, 7.4],
            );
            lancet(s, Vec3::new(x + 5., 3., 15.04 * e), Vec2::Y * e, [2.6, 6.8]);
            s.block(c, [x, 17. * e, 1.6, 3.4], 0., aisle + 4.);
            s.taper(
                WHITE,
                [x, 17. * e, 1.6, 1.8],
                aisle + 4.,
                aisle + 8.,
                [0.1, 0.1],
            );
            s.beam(
                c,
                Vec3::new(x, aisle + 3.4, 16.6 * e),
                Vec3::new(x, nave - 2.6, 6.6 * e),
                0.42,
            );
        }
        s.block(c, [12., 17. * e, 14., 24.], 0., nave);
        s.placed(Vec2::new(12., 15. * e), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 28., 15.], nave, 4.)
        });
        s.medal(
            [92, 84, 132],
            Vec3::new(12., 17., 29.04 * e),
            Vec2::Y * e,
            3.6,
        );
        s.light(
            DARK,
            Vec3::new(12., y, 29.04 * e),
            Vec2::Y * e,
            [4., 7.4],
            true,
        );
        for x in [5.4, 18.6] {
            s.block(c, [x, 29. * e, 2., 2.], 0., nave + 3.);
            s.taper(
                WHITE,
                [x, 29. * e, 2., 2.],
                nave + 3.,
                nave + 9.,
                [0.1, 0.1],
            );
        }
        // Two towers, that stopped flat for two hundred years, till a man came from Cologne with a drawing.
        let p = Vec2::new(-49., 11.6 * e);
        s.block(c, [p.x, p.y, 13., 13.], 0., 50.);
        for v in SIDES {
            for t in [-2.8, 2.8] {
                for h in [18., 31., 40.] {
                    lancet(s, point(p + 6.54 * v + t * v.perp(), h), v, [2.6, 8.4]);
                }
            }
        }
        for h in [16.4, 29.4, 49.4] {
            s.block(WHITE, [p.x, p.y, 13.8, 13.8], h, h + 0.8);
        }
        if !first {
            let n = 8;
            let ring = |i: usize, r: f32| p + r * Vec2::from_angle(TAU * i as f32 / n as f32);
            for i in 0..n {
                s.beam(c, point(ring(i, 5.8), 50.2), point(p, 82.), 0.42);
                for (r, h) in [(4.9, 55.), (3.9, 60.4), (2.9, 66.), (1.9, 71.6)] {
                    s.beam(c, point(ring(i, r), h), point(ring(i + 1, r), h), 0.3);
                    if s.near() {
                        s.beam(
                            c,
                            point(ring(i, r), h),
                            point(ring(i + 1, r - 0.9), h + 5.),
                            0.16,
                        );
                    }
                }
                s.taper(
                    WHITE,
                    [ring(i, 6.6).x, ring(i, 6.6).y, 1.1, 1.1],
                    50.2,
                    57.,
                    [0.1, 0.1],
                );
            }
            s.post(c, p, &[(0.7, 80.), (1.2, 82.4), (0.3, 84.), (0., 87.)], 8);
        }
    }
    s.block(c, [-50., 0., 10., 12.], 0., 31.);
    s.medal(WHITE, Vec3::new(-55.05, 20., 0.), Vec2::NEG_X, 4.4);
    s.medal([82, 84, 142], Vec3::new(-55.1, 20., 0.), Vec2::NEG_X, 3.7);
    for z in [-11.6, 0., 11.6] {
        s.light(
            DARK,
            Vec3::new(-55.56, y, z),
            Vec2::NEG_X,
            [if z == 0. { 5. } else { 3.4 }, 8.4],
            true,
        );
    }
    s.post(c, Vec2::new(36., 0.), &[(12., 0.), (12., aisle)], 12);
    s.post(
        TILE,
        Vec2::new(36., 0.),
        &[(12.4, aisle), (6.5, aisle + 3.)],
        12,
    );
    s.post(c, Vec2::new(36., 0.), &[(6.5, aisle), (6.5, nave)], 12);
    s.post(TILE, Vec2::new(36., 0.), &[(7., nave), (0., nave + 4.)], 12);
    if !first {
        // The middle tower fell in, in the night. This one's the second. It looks like a crown for something enormous.
        let p = Vec2::new(12., 0.);
        s.post(c, p, &[(9.4, nave), (9.4, 47.)], 8);
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            for h in [29., 38.] {
                lancet(s, point(p + 8.72 * v, h), v, [3., 6.4]);
            }
            let q = p + 9.6 * Vec2::from_angle(TAU * i as f32 / 8.);
            s.post(c, q, &[(1.3, nave), (1.3, 48.), (1.7, 48.), (0., 57.)], 8);
        }
        s.post(LEAD, p, &[(8.4, 47.), (0., 50.)], 8);
        let q = Vec2::new(56., 0.);
        s.post(c, q, &[(9.4, 0.), (9.4, 26.)], 8);
        s.post(LEAD, q, &[(9.8, 26.), (0., 29.)], 8);
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * i as f32 / 8.);
            s.taper(
                c,
                [q.x + 9.6 * v.x, q.y + 9.6 * v.y, 1.8, 1.8],
                26.,
                34.,
                [0.1, 0.1],
            );
            let u = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            lancet(s, point(q + 8.72 * u, 13.), u, [3., 9.]);
        }
    }
    folk(
        s,
        &[
            (-64., 1.),
            (-63., -4.),
            (-66., 6.),
            (12., 36.),
            (13., 38.),
            (-20., 34.),
            (-60., 20.),
        ],
        y,
    );
}

/// The house of shells, Salamanca. He'd been on the long walk, and he wanted it known.
pub(super) fn conchas(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([206, 184, 146], [0., 0., 62., 58.], 0., 0.64);
    let (half, hi) = (15., 15.);
    for v in SIDES {
        let q = (half - 3.5) * v;
        let plan = [
            q.x,
            q.y,
            if v.x == 0. { 2. * half } else { 7. },
            if v.x == 0. { 7. } else { 2. * half },
        ];
        s.block(HONEY, plan, 0., hi);
    }
    for v in SIDES {
        s.placed((half - 3.5) * v, -v.x.atan2(-v.y), |s| {
            s.ridged(TILE, [0., 0., 2. * half - 6., 7.6], hi, 1.8)
        });
        s.block(
            tone(HONEY, 10),
            [
                (half - 0.2) * v.x,
                (half - 0.2) * v.y,
                0.8 + 29.4 * v.y.abs(),
                0.8 + 29.4 * v.x.abs(),
            ],
            hi - 0.6,
            hi + 0.2,
        );
    }
    // More than three hundred shells. It's said there's gold under one. They won't tell you which. They don't know.
    let n = s.steps(15, 11, 6);
    let rows = s.steps(9, 7, 4);
    for v in [Vec2::Y, Vec2::X] {
        for r in 0..rows {
            for (k, t) in along(2. * half - 2., n).enumerate() {
                let t = t + if r % 2 == 0 { 0. } else { 0.9 };
                let h = 1.9 + 12.2 * r as f32 / rows as f32;
                let door = v == Vec2::Y && (t + 3.).abs() < 2.4 && h < 8.;
                let pane =
                    (9.0..12.6).contains(&h) && [-9., 1.6, 9.].iter().any(|w| (t - w).abs() < 1.9);
                if t.abs() > half - 0.8 || door || pane {
                    continue;
                }
                let p = (half + 0.05) * v + t * v.perp();
                s.boulder(
                    tone(HONEY, if (k + r) % 2 == 0 { 20 } else { 12 }),
                    p,
                    h,
                    0.36,
                );
            }
        }
        for (i, t) in [-9., 1.6, 9.].into_iter().enumerate() {
            let p = (half + 0.03) * v + t * v.perp();
            s.light(DARK, point(p, 9.6), v, [2., 2.7], i != 1);
            s.block(
                WHITE,
                [p.x, p.y, 0.4 + 2.4 * v.y.abs(), 0.4 + 2.4 * v.x.abs()],
                9.,
                9.5,
            );
            if s.near() {
                for d in [-0.5, 0.5] {
                    s.rod(
                        WHITE,
                        point(p + 0.06 * v + d * v.perp(), 9.6),
                        point(p + 0.06 * v + d * v.perp(), 11.8),
                        0.08,
                    );
                }
            }
        }
    }
    let d = Vec3::new(3., y, half + 0.06);
    s.light(OAK, d, Vec2::Y, [2.5, 4.2], false);
    s.block(WHITE, [3., half + 0.1, 3.6, 0.4], y + 4.2, y + 4.6);
    s.light(
        tone(HONEY, 24),
        d + Vec3::new(0., 5., 0.),
        Vec2::Y,
        [2.4, 2.6],
        false,
    );
    s.block(FLAGS, [0., 0., 16., 16.], 0., y);
    for v in SIDES {
        for t in along(15., 4) {
            let p = 7.6 * v + t * v.perp();
            s.post(WHITE, p, &[(0.3, y), (0.26, y + 5.), (0.5, y + 5.5)], 7);
            s.post(
                WHITE,
                p,
                &[(0.2, y + 7.), (0.18, y + 10.), (0.36, y + 10.4)],
                7,
            );
        }
    }
    s.ring(WHITE, Vec2::ZERO, [0.7, 1.1], 0., y + 0.8);
    s.block(
        HONEY,
        [-half + 2., half - 2., 7., 7.],
        0.,
        if phase == "new" { 26. } else { 18.4 },
    );
    if phase == "new" {
        s.merlons(
            HONEY,
            [
                Vec2::new(-half - 1.5, half + 1.3),
                Vec2::new(-half + 5.5, half + 1.3),
            ],
            26.,
            1.4,
            [0.8, 1.2, 0.4],
        );
        folk(s, &[(4., 20.), (5.2, 21.), (-6., 22.), (-7., 24.)], y);
    } else {
        s.ridged(TILE, [-half + 2., half - 2., 7.6, 7.6], 18.4, 1.6);
        folk(
            s,
            &[
                (3., 18.),
                (6., 20.),
                (7., 21.),
                (-8., 22.),
                (-9., 23.),
                (20., 6.),
                (21., 5.),
            ],
            y,
        );
        folk(s, &[(1.4, 2.), (-2., -3.)], y);
    }
}

/// Cuenca: the houses got to the edge, and one of them leaned out for a look.
pub(super) fn cuenca(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [196, 176, 146];
    let deep = -34.;
    // The town's on the -x side. Then it's air. There's a stream a long way down, that did all this, very slowly.
    let bands = 6;
    for (k, side) in (0..bands).flat_map(|k| [(k, -1.), (k, 1.)]) {
        let lo = deep + (-deep) * k as f32 / bands as f32;
        let hi = deep + (-deep) * (k as f32 + 1.) / bands as f32 + 0.62;
        let n = s.steps(14, 10, 6);
        let edge = |i: usize| {
            let z = -58. + 104. * i as f32 / n as f32;
            let bite = 2.8 * odd(i + 15 * k + if side > 0. { 90 } else { 0 })
                + 5. * (1. - k as f32 / bands as f32);
            Vec2::new(side * (if side < 0. { 3. } else { 84. } - bite), z)
        };
        let far = if side < 0. { -56. } else { 100. };
        for i in 0..n {
            let [a, b] = [edge(i), edge(i + 1)];
            s.polygon(
                tone(rock, (5 * (k % 3)) as i32 - 6),
                &[Vec2::new(far, a.y), a, b, Vec2::new(far, b.y)],
                lo,
                hi,
            );
        }
    }
    s.block([112, 142, 82], [40., -6., 92., 104.], deep - 2., deep + 0.7);
    s.block([96, 132, 126], [40., -6., 5., 104.], deep, deep + 0.8);
    for i in 0..14 {
        let p = Vec2::new(14. + 54. * odd(i), -34. + 74. * odd(i + 20));
        s.post([112, 92, 70], p, &[(0.3, deep), (0.2, deep + 6.)], 5);
        s.boulder([98, 138, 74], p, deep + 9., 2.4 + 1.4 * odd(i));
    }
    let y = 0.64;
    let old = phase == "new";
    // Three left. The kitchen's got a hole in the floor, and I'm not saying. It's a long way down.
    for (i, (z, w, hi)) in [(-10., 8., 11.), (-2., 7.6, 13.4), (6., 8.4, 10.4)]
        .into_iter()
        .enumerate()
    {
        let c = [[222, 206, 176], [206, 186, 152], [228, 214, 188]][i];
        s.block(c, [-9., z, 17.6, w], -7. - 2. * i as f32, hi);
        s.placed(Vec2::new(-9., z), 0., |s| {
            s.ridged(TILE, [0., 0., 18.8, w + 0.3], hi, 1.7)
        });
        for (k, h) in [0.8, 4.4, 7.8].into_iter().enumerate() {
            if h + 3. > hi || old && k == 2 {
                continue;
            }
            // A balcony. It's wood. It's been held up by the same four sticks since anybody looked.
            s.block(OAK, [1.4, z, 3., w - 0.8], h, h + 0.22);
            for t in along(w - 1.2, 7) {
                s.rod(
                    OAK,
                    Vec3::new(2.8, h, z + t),
                    Vec3::new(2.8, h + 1.1, z + t),
                    0.05,
                );
            }
            s.beam(
                OAK,
                Vec3::new(2.8, h + 1.1, z - 0.5 * w + 0.5),
                Vec3::new(2.8, h + 1.1, z + 0.5 * w - 0.5),
                0.08,
            );
            for t in [-0.36 * w, 0.36 * w] {
                s.beam(
                    OAK,
                    Vec3::new(-0.2, h - 2.4, z + t),
                    Vec3::new(2.7, h, z + t),
                    0.13,
                );
                s.rod(
                    OAK,
                    Vec3::new(2.8, h, z + t),
                    Vec3::new(2.8, h + 3.2, z + t),
                    0.09,
                );
            }
            for t in [-1.8, 1.8] {
                s.light(
                    DARK,
                    Vec3::new(-0.17, h + 0.3, z + t),
                    Vec2::X,
                    [1.1, 2.3],
                    false,
                );
            }
        }
    }
    for (i, plan) in [
        [-16., 20., 14., 12.],
        [-20., -26., 20., 14.],
        [-36., -4., 12., 22.],
        [-36., 26., 14., 14.],
        [-6., -28., 9., 11.],
        [-8., 34., 12., 12.],
        [-40., -30., 12., 14.],
    ]
    .into_iter()
    .enumerate()
    {
        house(
            s,
            [
                [226, 206, 170],
                [214, 172, 132],
                [232, 222, 196],
                [206, 156, 122],
            ][i % 4],
            plan,
            9. + 6. * odd(i),
            1.7,
            &[1.4, 4.8, 8.],
        );
    }
    // The bridge. The stone one fell in. This one's iron, and planks, and you can see through it, and it hums.
    match phase {
        "stone" => {
            let c: Colour = [206, 192, 162];
            for x in [21., 43., 65.] {
                s.block(c, [x, -46., 6., 5.], deep, 0.);
            }
            s.block(c, [43., -46., 90., 4.], -3., 0.9);
            for x in [10., 32., 54., 76.] {
                s.arch_bay(c, [x, -46., 16., 4.], -14., 8., -2.6);
            }
        }
        "now" => {
            let red: Colour = [172, 52, 46];
            for x in [14., 33., 52., 71.] {
                for (dx, dz) in [(-1.4, -1.6), (1.4, -1.6), (-1.4, 1.6), (1.4, 1.6)] {
                    s.beam(
                        red,
                        Vec3::new(x + 1.8 * dx, deep, -46. + 1.8 * dz),
                        Vec3::new(x + 0.5 * dx, 0., -46. + 0.7 * dz),
                        0.2,
                    );
                }
                for k in 0..s.steps(6, 4, 2) {
                    let h = deep + 5.4 * k as f32;
                    s.beam(
                        red,
                        Vec3::new(x - 2., h, -43.6),
                        Vec3::new(x + 1.6, h + 5., -44.),
                        0.11,
                    );
                    s.beam(
                        red,
                        Vec3::new(x + 2., h, -48.4),
                        Vec3::new(x - 1.6, h + 5., -48.),
                        0.11,
                    );
                }
            }
            s.block([146, 116, 84], [43., -46., 92., 2.2], 0.8, 1.);
            for z in [-47.1, -44.9] {
                s.beam(red, Vec3::new(-3., 0.2, z), Vec3::new(89., 0.2, z), 0.2);
                s.beam(red, Vec3::new(-3., 2.1, z), Vec3::new(89., 2.1, z), 0.07);
                for t in along(92., s.steps(60, 30, 10)) {
                    s.rod(
                        red,
                        Vec3::new(43. + t, 0.8, z),
                        Vec3::new(43. + t, 2.1, z),
                        0.05,
                    );
                }
            }
            folk(s, &[(38., -46.), (47., -45.7), (8., -46.2)], 1.02);
        }
        _ => {}
    }
    s.block([176, 162, 138], [-14., 13., 24., 4.], 0., y);
    folk(s, &[(-8., 13.), (-6., 13.6), (-18., 12.6), (92., -40.)], y);
}

/// The college at Alcalá, where they had all the books of the Bible in five languages at once, side by side, arguing.
pub(super) fn alcala(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([196, 176, 146], [0., 0., 84., 88.], 0., 0.64);
    let brick: Colour = [196, 142, 104];
    let lost = phase == "sold";
    for (plan, hi) in [
        ([-15., 17., 26., 12.], 13.),
        ([15., 17., 26., 12.], 13.),
        ([-23., -9., 10., 40.], 13.),
        ([23., -9., 10., 40.], 13.),
        ([0., -24., 36., 10.], 13.),
    ] {
        s.block(brick, plan, 0., hi);
        glaze(s, Some(WHITE), plan, &[1.8, 7.6], [1.4, 2.4, 5.]);
        let [x, z, a, b] = plan;
        s.placed(Vec2::new(x, z), if a > b { 0. } else { 0.5 * PI }, |s| {
            s.ridged(TILE, [0., 0., a.max(b) + 0.5, a.min(b) + 0.9], hi, 2.4)
        });
    }
    // The front. It's three rows, and it's got a rope all round it made of stone, because he'd been a friar.
    let c: Colour = [226, 206, 166];
    let front = 23.2;
    s.block(c, [0., 21., 22., 5.], 0., 16.);
    s.block(c, [0., 21., 46., 4.4], 0., 13.6);
    for h in [6.4, 13., 15.8] {
        s.block(
            WHITE,
            [0., 21.2, if h > 14. { 23. } else { 46.6 }, 5.4],
            h,
            h + 0.5,
        );
    }
    for x in [-10.4, -4., 4., 10.4] {
        for d in [-0.6, 0.6] {
            for (lo, hi) in [(y, 6.3), (6.9, 12.9)] {
                s.post(
                    WHITE,
                    Vec2::new(x + d, front + 0.7),
                    &[(0.36, lo), (0.3, hi - 0.5), (0.5, hi)],
                    s.steps(8, 6, 4),
                );
            }
        }
    }
    s.light(
        OAK,
        Vec3::new(0., y, front + 0.55),
        Vec2::Y,
        [3., 4.7],
        true,
    );
    for x in [-7.2, 7.2] {
        s.light(
            DARK,
            Vec3::new(x, 2.4, front + 0.55),
            Vec2::Y,
            [1.8, 2.8],
            false,
        );
    }
    for x in [-7.2, 0., 7.2] {
        s.light(
            DARK,
            Vec3::new(x, 7.8, front + 0.55),
            Vec2::Y,
            [2.2, 3.4],
            false,
        );
    }
    s.placed(Vec2::new(0., 21.), 0.5 * PI, |s| {
        s.gabled(WHITE, [0., 0., 4., 9.], [16.2, 19.6])
    });
    s.block([92, 72, 62], [0., front + 0.55, 3., 0.3], 13.7, 15.6);
    for x in along(40., s.steps(14, 9, 5)) {
        if x.abs() > 12. {
            s.light(
                DARK,
                Vec3::new(x, 10.6, front + 0.04),
                Vec2::Y,
                [1.3, 2.],
                true,
            );
            s.taper(WHITE, [x, 23., 0.7, 0.7], 13.6, 15.4, [0.1, 0.1]);
        }
    }
    // The yard, three floors of arches. If you passed your exam they carried you out of one gate. If you didn't, the other.
    s.block(FLAGS, [0., -4., 36., 30.], 0., y);
    for (z, x0, long, across) in [
        (9.4, 0., 34., true),
        (-17.6, 0., 34., true),
        (-4., -17., 26., false),
        (-4., 17., 26., false),
    ] {
        let n = if across { 9 } else { 7 };
        for t in along(long, n) {
            let p = if across {
                Vec2::new(t, z)
            } else {
                Vec2::new(x0, z + t)
            };
            for h in [y, 5., 9.] {
                s.block(GRANITE, [p.x, p.y, 0.8, 0.8], h, h + 4.);
            }
        }
        for h in [4.4, 8.6, 12.6] {
            s.block(
                GRANITE,
                if across {
                    [0., z, long, 1.]
                } else {
                    [x0, z, 1., long]
                },
                h,
                h + 0.7,
            );
        }
    }
    s.ring(WHITE, Vec2::new(0., -4.), [0.9, 1.3], 0., y + 1.);
    if lost {
        for i in 0..14 {
            s.boulder(
                [102, 126, 72],
                Vec2::new(-15. + 30. * odd(i), -15. + 22. * odd(i + 9)),
                y + 0.2,
                0.4 + 0.6 * odd(i),
            );
        }
        // It's been sold. Somebody wanted the stones. So everybody in the town's bought a bit, and they've all got a bit of paper.
        folk(
            s,
            &[
                (-6., 30.),
                (-5., 31.),
                (-4., 30.),
                (-3., 31.4),
                (-2., 30.2),
                (-1., 31.),
                (0., 30.),
                (1., 31.2),
                (2., 30.4),
                (3., 31.),
                (4., 30.),
            ],
            y,
        );
    } else {
        folk(
            s,
            &[
                (-6., 30.),
                (-4., 31.),
                (8., 34.),
                (4., -6.),
                (6., -2.),
                (-9., 1.),
            ],
            y,
        );
    }
    if phase != "new" {
        for (x, h) in [(-20., 16.2), (18., 16.2), (22., 16.)] {
            // Storks. It's nearly all storks.
            s.post(
                [112, 92, 72],
                Vec2::new(x, 17.),
                &[(0.7, h - 1.2), (1., h)],
                8,
            );
            s.boulder(WHITE, Vec2::new(x, 17.), h + 0.9, 0.36);
            s.rod(
                WHITE,
                Vec3::new(x + 0.2, h + 1., 17.),
                Vec3::new(x + 0.5, h + 1.8, 17.),
                0.07,
            );
            s.rod(
                [206, 82, 52],
                Vec3::new(x + 0.5, h + 1.8, 17.),
                Vec3::new(x + 1.1, h + 1.6, 17.),
                0.05,
            );
            s.rod(
                [206, 82, 52],
                Vec3::new(x, h - 0.1, 17.),
                Vec3::new(x, h + 0.7, 17.),
                0.04,
            );
        }
    }
}

/// Aranjuez: the king's garden, where it's flat, and there's a river, and asparagus.
pub(super) fn aranjuez(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block(TURF, [0., -10., 190., 150.], 0., 0.63);
    let c: Colour = [206, 122, 92];
    let small = phase == "new";
    s.block([214, 196, 158], [0., 32., 120., 56.], 0., y);
    let wings: &[[f32; 4]] = if small {
        &[[0., 0., 62., 20.]]
    } else {
        &[
            [0., 0., 78., 20.],
            [-48., 14., 18., 62.],
            [48., 14., 18., 62.],
        ]
    };
    for &plan in wings {
        s.block(c, plan, 0., 12.4);
        glaze(s, Some(WHITE), plan, &[1.4, 6.6], [1.7, 3.2, 5.]);
        s.block(
            WHITE,
            [plan[0], plan[1], plan[2] + 0.7, plan[3] + 0.7],
            5.6,
            6.1,
        );
        s.block(
            WHITE,
            [plan[0], plan[1], plan[2] + 1., plan[3] + 1.],
            12.,
            12.7,
        );
        let [x, z, a, b] = plan;
        s.placed(Vec2::new(x, z), if a > b { 0. } else { 0.5 * PI }, |s| {
            s.ridged(SLATE, [0., 0., a.max(b) - 1., a.min(b) - 1.], 12.7, 4.)
        });
    }
    // The middle bit: white, five arches, and three kings standing on it. One of them's a queen.
    s.block(WHITE, [0., 11., 22., 5.], 0., 16.);
    for t in along(20., 5) {
        s.light(DARK, Vec3::new(t, y, 13.53), Vec2::Y, [2.6, 4.8], true);
        s.light(DARK, Vec3::new(t, 7., 13.53), Vec2::Y, [1.8, 3.6], false);
    }
    s.placed(Vec2::new(0., 11.), 0.5 * PI, |s| {
        s.gabled(WHITE, [0., 0., 5., 14.], [16., 20.])
    });
    for x in [-9., 0., 9.] {
        s.post(
            WHITE,
            Vec2::new(x, 12.),
            &[
                (0.5, if x == 0. { 19.4 } else { 16. }),
                (0.4, if x == 0. { 21.4 } else { 18. }),
                (0., if x == 0. { 22. } else { 18.6 }),
            ],
            7,
        );
    }
    for x in [-1., 1.] {
        let p = Vec2::new(x * if small { 31. } else { 38. }, 0.);
        s.block(c, [p.x, p.y, 13., 22.], 0., 18.);
        glaze(
            s,
            Some(WHITE),
            [p.x, p.y, 13., 22.],
            &[1.4, 6.6, 13.4],
            [1.6, 2.6, 5.],
        );
        dome(s, SLATE, p, 5.6, 18., 6.);
        s.post(WHITE, p, &[(1.4, 23.6), (1.4, 26.), (0., 28.6)], 8);
    }
    // The river goes round, so it's an island, and the king's got fountains on it. It smells of box and frogs.
    s.girder(
        [92, 122, 102],
        9.,
        Vec3::new(-94., 0.7, -28.),
        Vec3::new(94., 0.7, -24.),
        [0.4, 0.4],
    );
    for e in [-1., 1.] {
        for k in 0..3 {
            let p = Vec2::new(e * (16. + 22. * k as f32), -56.);
            s.block([66, 104, 58], [p.x, p.y, 17., 36.], 0.4, y + 0.8);
            s.block([186, 166, 128], [p.x, p.y, 14.6, 33.4], 0.4, y + 0.84);
            for (i, t) in along(32., 4).enumerate() {
                s.block(
                    [[186, 82, 92], [226, 206, 122]][i % 2],
                    [p.x, p.y + t, 9., 5.4],
                    0.4,
                    y + 1.,
                );
            }
        }
    }
    for z in [-44., -56., -68.] {
        s.ring(WHITE, Vec2::new(0., z), [2.8, 3.4], 0., y + 0.8);
        s.post(POND, Vec2::new(0., z), &[(2.8, 0.), (2.8, y + 0.55)], 14);
        s.post(
            WHITE,
            Vec2::new(0., z),
            &[
                (0.5, y),
                (0.3, y + 2.4),
                (1.2, y + 2.8),
                (0.2, y + 3.),
                (0.2, y + 4.),
            ],
            8,
        );
        s.post(
            [212, 226, 230],
            Vec2::new(0., z),
            &[(0.1, y + 4.), (0.3, y + 5.6), (0., y + 6.4)],
            6,
        );
    }
    for i in 0..s.steps(24, 16, 8) {
        let e = if i % 2 == 0 { 1. } else { -1. };
        tree(
            s,
            Vec2::new(e * (10. + 78. * odd(i)), -38. - 44. * odd(i + 8)),
            13. + 6. * odd(i + 3),
            i,
        );
    }
    if phase == "train" {
        // It goes to Madrid. It's all strawberries. There are ladies in the old hats who walk up and down giving you them.
        let z = 52.;
        s.block([146, 136, 122], [0., z, 118., 5.], 0., y + 0.1);
        for d in [-0.75, 0.75] {
            s.block(DARK, [0., z + d, 118., 0.12], 0.4, y + 0.26);
        }
        let k: Colour = [52, 72, 58];
        let base = y + 0.3;
        s.placed(Vec2::new(26., z), 0., |s| {
            s.beam(
                k,
                Vec3::new(-2.4, base + 1.9, 0.),
                Vec3::new(3., base + 1.9, 0.),
                0.72,
            );
            s.block(k, [-3.4, 0., 2., 2.2], base + 0.8, base + 3.4);
            s.post(
                DARK,
                Vec2::new(2.4, 0.),
                &[(0.26, base + 2.4), (0.26, base + 4.), (0.5, base + 4.5)],
                8,
            );
            for x in [-3., -0.4, 2.2] {
                for e in [-1., 1.] {
                    s.medal(
                        [152, 52, 42],
                        Vec3::new(x, base + 0.8, 0.98 * e),
                        Vec2::Y * e,
                        0.76,
                    );
                }
            }
            s.boulder([226, 226, 222], Vec2::new(1.6, 0.), base + 5.6, 0.7);
            s.boulder([226, 226, 222], Vec2::new(0., 0.3), base + 6.6, 1.);
        });
        for i in 0..4 {
            let x = 17. - 8.4 * i as f32;
            s.block([132, 82, 52], [x, z, 7.6, 2.4], base + 0.7, base + 3.2);
            s.block([72, 66, 62], [x, z, 7.9, 2.8], base + 3.2, base + 3.5);
            for t in [-2.4, 0., 2.4] {
                s.square_pane(
                    PANEY,
                    Vec3::new(x + t, base + 1.8, z - 1.23),
                    Vec2::NEG_Y,
                    [1.2, 1.],
                );
                s.square_pane(
                    PANEY,
                    Vec3::new(x + t, base + 1.8, z + 1.23),
                    Vec2::Y,
                    [1.2, 1.],
                );
            }
        }
        folk(
            s,
            &[
                (14., 47.),
                (15., 46.),
                (4., 47.),
                (5.4, 46.6),
                (-6., 47.),
                (24., 46.),
            ],
            y,
        );
    }
    folk(
        s,
        &[
            (-4., 24.),
            (-2., 25.),
            (12., 30.),
            (-20., 34.),
            (3., -50.),
            (4., -61.),
        ],
        y,
    );
}

const PANEY: Colour = [196, 206, 196];
