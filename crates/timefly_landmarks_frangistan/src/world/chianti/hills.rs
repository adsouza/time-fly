//! What's on the tops of the hills: everything, because the bottoms had fevers.
use super::*;

/// San Gimignano. Everybody had to have a tower, and nobody was allowed to have the biggest, so they had two.
pub(super) fn towers(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block([176, 150, 122], [0., 0., 112., 92.], 0., y);
    // The square with the church, and the steps where people sit and wait for something to happen.
    let church = [-24., 10., 44., 24.];
    s.block(TUFA, church, 0., 12.);
    s.ridged(TILE, [-24., 10., 44.6, 25.], 12., 5.);
    s.gable(TUFA, [-2.2, 10., 0.8, 24.], 12., 5.);
    for z in [4., 16.] {
        s.light(OAK, Vec3::new(-1.76, 2.2, z), Vec2::X, [2.2, 4.6], false);
    }
    for (z, h) in [(4., 8.6), (10., 11.6), (16., 8.6)] {
        s.medal(DARK, Vec3::new(-1.7, h, z), Vec2::X, 1.1);
    }
    let n = s.steps(8, 5, 3);
    for k in 0..n {
        let t = (k as f32 + 1.) / n as f32;
        s.block(
            tone(TUFA, -12),
            [-1.8 + 3. * (1. - 0.5 * t), 10., 6. * (1. - t) + 0.8, 22.],
            0.,
            y + 1.5 * t,
        );
    }
    // The town's one: it's fifty-four metres, and it was the rule that you mustn't.
    let big = Vec2::new(4., 36.);
    let hall = [-6., 34., 26., 15.];
    s.block(tone(TUFA, 8), hall, 0., 15.);
    glaze(s, Some(WHITE), hall, &[6., 10.6], [1.3, 2.4, 4.4]);
    for v in [Vec2::Y, Vec2::NEG_Y] {
        let c = Vec2::new(-6., 34.) + 7.4 * v;
        s.merlons(
            TUFA,
            [c - 13. * Vec2::X, c + 13. * Vec2::X],
            15.,
            1.6,
            [1., 1.4, 0.5],
        );
    }
    if phase != "many" || s.phase.is_none() {
        tower(s, tone(TUFA, 4), big, 4.4, 50.);
        for v in SIDES {
            let c = big + 4.4 * v;
            s.merlons(
                TUFA,
                [c - 4.4 * v.perp(), c + 4.4 * v.perp()],
                50.,
                1.6,
                [1., 1.5, 0.5],
            );
        }
        s.block(DARK, [big.x, big.y, 3., 3.], 50., 53.);
        s.ridged(TILE, [big.x, big.y, 3.6, 3.6], 53., 1.);
    }
    let old = [
        (16., 22., 2.9, 51.),
        (30., 24., 2.7, 40.),
        (36.6, 24., 2.7, 40.),
        (24., -14., 2.6, 38.),
        (24., -30., 3., 44.),
        (-34., -20., 2.8, 36.),
        (44., 2., 3., 34.),
        (-6., -30., 2.6, 41.),
        (-46., 30., 3., 39.),
    ];
    let more = [
        (8., -20., 2.6, 46.),
        (14., -34., 2.8, 37.),
        (36., -20., 2.6, 48.),
        (46., -30., 2.9, 35.),
        (46., 16., 2.6, 45.),
        (-18., -22., 2.7, 48.),
        (-26., -34., 2.6, 33.),
        (-44., -34., 2.8, 45.),
        (-46., -8., 2.6, 42.),
        (-28., 34., 2.7, 47.),
        (-40., 42., 2.5, 35.),
        (22., 40., 2.7, 43.),
        (44., 40., 2.9, 38.),
    ];
    for (i, (x, z, half, hi)) in old.into_iter().enumerate() {
        tower(
            s,
            tone(TUFA, (24. * odd(i)) as i32 - 14),
            Vec2::new(x, z),
            half,
            hi,
        );
    }
    if phase == "many" || phase == "plague" {
        for (i, (x, z, half, hi)) in more.into_iter().enumerate() {
            let c = tone(TUFA, (24. * odd(i + 20)) as i32 - 14);
            // When they'd stopped minding about winning they let them fall down, or used them for a wall.
            tower(
                s,
                c,
                Vec2::new(x, z),
                half,
                if phase == "plague" {
                    hi * (0.4 + 0.5 * odd(i))
                } else {
                    hi
                },
            );
        }
    }
    for (i, plan) in [
        [14., -20., 9., 12.],
        [36., -8., 16., 11.],
        [34., 12., 11., 9.],
        [-14., -20., 9., 14.],
        [-38., -8., 11., 12.],
        [34., 36., 14., 10.],
        [-36., 36., 12., 9.],
        [40., -40., 20., 9.],
        [-14., -40., 28., 9.],
    ]
    .into_iter()
    .enumerate()
    {
        house(
            s,
            tone([206, 178, 140], (30. * odd(i)) as i32 - 18),
            plan,
            8. + 4. * odd(i + 3),
            2.2,
            &[1.6, 5.],
        );
    }
    // The well. It's in another square, but it wanted to come.
    s.ring(WHITE, Vec2::new(14., 4.), [1.3, 1.9], 0., y + 0.9);
    s.post(TUFA, Vec2::new(14., 4.), &[(3.6, 0.), (3.6, y + 0.3)], 8);
    let few: &[(f32, f32)] = if phase == "plague" {
        &[(8., 6.)]
    } else {
        &[
            (6., 6.),
            (7., 8.),
            (17., 1.),
            (18., 3.),
            (22., 4.),
            (8., -4.),
            (20., 12.),
        ]
    };
    folk(s, few, y);
}

/// Pienza. He was born in a village, he became the pope, and he went home and tidied it.
pub(super) fn pienza(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    let cream: Colour = [214, 200, 170];
    if phase == "village" {
        s.block([152, 132, 100], [0., 0., 74., 74.], 0., y - 0.02);
        for (i, plan) in [
            [-20., -14., 12., 9.],
            [-4., -20., 10., 8.],
            [14., -12., 9., 13.],
            [-22., 8., 9., 12.],
            [-6., 6., 12., 8.],
            [16., 12., 12., 9.],
            [2., 24., 9., 11.],
            [-18., 26., 11., 8.],
        ]
        .into_iter()
        .enumerate()
        {
            house(
                s,
                tone([176, 154, 122], (30. * odd(i)) as i32 - 16),
                plan,
                4.6 + 2. * odd(i),
                1.8,
                &[1.4],
            );
        }
        folk(s, &[(-10., -8.), (4., -4.), (6., 4.), (-12., 18.)], y);
        return;
    }
    s.block([172, 132, 104], [0., 0., 74., 78.], 0., y);
    // The square's not square. It's wider at the church end, so that the church has got room to look modest.
    for t in -2_i32..=2 {
        s.walling(
            WHITE,
            [Vec2::new(4.4 * t as f32, 6.), Vec2::new(3. * t as f32, 24.)],
            0.3,
            [y - 0.1, y + 0.03],
        );
    }
    for k in 0..3 {
        s.walling(
            WHITE,
            [
                Vec2::new(-11., 9. + 6. * k as f32),
                Vec2::new(11., 9. + 6. * k as f32),
            ],
            0.3,
            [y - 0.1, y + 0.03],
        );
    }
    // The church. Three naves the same height, like in Germany, because he'd been there and liked the light.
    let hi = 17.;
    s.block(TUFA, [0., -12., 20., 34.], 0., hi - 1.);
    s.placed(Vec2::new(0., -12.), 0.5 * PI, |s| {
        s.ridged(TILE, [0., 0., 34.6, 20.8], hi - 1., 4.6)
    });
    s.block(cream, [0., 5.2, 20.6, 1.2], 0., hi);
    s.placed(Vec2::new(0., 5.2), 0.5 * PI, |s| {
        s.gabled(cream, [0., 0., 1.4, 21.], [hi, hi + 5.4])
    });
    s.medal(WHITE, Vec3::new(0., hi + 2.2, 5.96), Vec2::Y, 1.6);
    s.medal([72, 92, 152], Vec3::new(0., hi + 2.2, 6.), Vec2::Y, 1.2);
    for x in [-9.8, -3.6, 3.6, 9.8] {
        s.block(tone(cream, 10), [x, 6., 1.2, 0.8], 0., hi);
    }
    for (x, w) in [(-6.7, 2.), (0., 2.8), (6.7, 2.)] {
        s.light(DARK, Vec3::new(x, y, 5.84), Vec2::Y, [w, 2.4 * w], true);
        s.light(
            tone(cream, -22),
            Vec3::new(x, 9.4, 5.84),
            Vec2::Y,
            [w + 0.6, 4.8],
            true,
        );
    }
    s.block(tone(cream, 10), [0., 6., 20.8, 0.7], 8., 8.7);
    let bell = Vec2::new(11.5, -17.);
    s.post(
        TUFA,
        bell,
        &[
            (2.9, 0.),
            (2.9, 26.),
            (2.3, 26.),
            (2.3, 31.),
            (2.6, 31.),
            (0., 41.),
        ],
        8,
    );
    // His house. It's got a hanging garden, three porches one on top of another, and a hundred horses in the cellar.
    let house_at = [26., 2., 27., 30.];
    s.block(cream, house_at, 0., 16.6);
    glaze(
        s,
        Some(tone(cream, 12)),
        house_at,
        &[5.4, 10.8],
        [2., 3.6, 4.6],
    );
    for h in [4.8, 10.2, 16.2] {
        s.block(tone(cream, 12), [26., 2., 27.6, 30.6], h, h + 0.4);
    }
    s.hipped(TILE, [26., 2., 28.4, 31.4], [16.6, 19.]);
    for (k, h) in [0., 5.4, 10.8].into_iter().enumerate() {
        for t in along(26., 6) {
            s.post(
                WHITE,
                Vec2::new(26. + t, -16.4),
                &[(0.42, h), (0.36, h + 4.9 - 0.2 * k as f32)],
                s.steps(8, 6, 4),
            );
        }
        s.block(cream, [26., -15., 27., 4.2], h + 4.8, h + 5.4);
    }
    s.block(TURF, [26., -27., 26., 17.], 0., y + 0.02);
    for (x, z) in [(34., -23.), (18., -23.), (34., -32.), (18., -32.)] {
        s.block([72, 108, 62], [x, z, 6., 4.6], 0.4, y + 0.6);
    }
    let bishop = [-24., 2., 20., 24.];
    s.block(tone(TUFA, 8), bishop, 0., 13.6);
    glaze(s, Some(WHITE), bishop, &[1.4, 6., 10.2], [1.4, 2.3, 4.4]);
    s.hipped(TILE, [-24., 2., 21., 25.], [13.6, 16.]);
    // The town hall's tower had to be shorter than the church's. It was, and it's been looking at it ever since.
    let hall = [-4., 31., 22., 11.];
    s.block(tone(TUFA, 14), hall, 0., 11.4);
    for t in along(15., 3) {
        s.light(
            DARK,
            Vec3::new(-4. + t, y, 25.46),
            Vec2::NEG_Y,
            [3.6, 4.6],
            true,
        );
    }
    s.ridged(TILE, [-4., 31., 22.6, 12.], 11.4, 2.6);
    s.block(BRICK, [-13., 32., 4.4, 4.4], 0., 24.);
    s.block(BRICK, [-13., 32., 3., 3.], 24., 29.);
    s.ridged(TILE, [-13., 32., 3.6, 3.6], 29., 1.2);
    // The well he gave them. Two posts and a beam, and it's prettier than the houses were.
    let w = Vec2::new(10.2, 15.);
    s.post(
        WHITE,
        w,
        &[(1.6, 0.), (1.6, y + 0.3), (0.8, y + 0.4), (1.2, y + 1.3)],
        12,
    );
    for x in [-1.4, 1.4] {
        s.post(WHITE, w + Vec2::X * x, &[(0.2, y), (0.16, y + 3.4)], 7);
    }
    s.block(WHITE, [w.x, w.y, 3.6, 0.5], y + 3.4, y + 3.9);
    folk(
        s,
        &[
            (2., 14.),
            (3.2, 15.),
            (-6., 12.),
            (7., 20.),
            (8., 11.),
            (-3., 21.),
        ],
        y,
    );
}

/// Assisi: a church on top of a church on top of a man who asked for a hole in the ground.
pub(super) fn assisi(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let pink: Colour = [218, 200, 180];
    let low = 7.;
    // The hill goes down behind, so they've built the hill a bit further.
    s.block(TURF, [44., -2., 62., 60.], -14., low);
    s.block(tone(pink, -14), [-32., 6., 92., 84.], -14., 0.64);
    s.block([196, 178, 158], [40., 26., 64., 40.], -14., 0.8);
    let long = 66.;
    s.block(pink, [0., 0., long, 15.], -14., low + 1.);
    if phase == "tomb" {
        s.ridged(TILE, [0., 0., long, 15.6], low + 1., 3.);
        s.block(pink, [-20., 0., 14., 34.], -14., low + 1.);
        s.placed(Vec2::new(-20., 0.), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 34., 14.6], low + 1., 3.)
        });
        for i in 0..14 {
            s.block(
                tone(pink, -10),
                [6. + 3. * odd(i) * i as f32, 21. + 5. * odd(i + 5), 1.6, 1.1],
                0.7,
                1.6,
            );
        }
        folk(
            s,
            &[(20., 20.), (22., 21.), (26., 18.), (30., 24.), (31., 22.)],
            0.84,
        );
    } else {
        s.block(pink, [0., 0., long, 14.], low, 25.);
        s.ridged(TILE, [0., 0., long + 0.6, 15.4], 25., 6.);
        s.block(pink, [-20., 0., 13., 32.], low, 25.);
        s.placed(Vec2::new(-20., 0.), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 32.6, 13.8], 25., 5.6)
        });
        s.post(pink, Vec2::new(-33., 0.), &[(7., -14.), (7., 25.)], 8);
        s.post(TILE, Vec2::new(-33., 0.), &[(7.4, 25.), (0., 29.)], 8);
        // Round towers stuck on the sides for pushing. They're the same shape as pencils.
        for x in [-6., 6., 18., 31.] {
            for e in [-1., 1.] {
                s.post(
                    tone(pink, -8),
                    Vec2::new(x, 8.4 * e),
                    &[(1.7, -14.), (1.7, 23.6), (0., 26.)],
                    s.steps(10, 8, 6),
                );
                if x < 30. {
                    s.light(
                        [62, 76, 122],
                        Vec3::new(x + 6., 13., 7.02 * e),
                        Vec2::Y * e,
                        [2.4, 8.],
                        true,
                    );
                }
            }
        }
        let x = 0.5 * long + 0.05;
        s.gable(WHITE, [x - 0.4, 0., 1.2, 15.], 25., 7.4);
        s.block(WHITE, [x, 0., 0.7, 15.], low, 25.2);
        s.medal(tone(pink, -30), Vec3::new(x + 0.4, 20.4, 0.), Vec2::X, 3.6);
        s.medal([82, 92, 132], Vec3::new(x + 0.44, 20.4, 0.), Vec2::X, 2.9);
        s.medal(WHITE, Vec3::new(x + 0.48, 20.4, 0.), Vec2::X, 1.1);
        for z in [-1.7, 1.7] {
            s.light(DARK, Vec3::new(x + 0.4, low, z), Vec2::X, [2.4, 5.6], true);
        }
        let bell = Vec2::new(14., 13.);
        s.block(tone(pink, -6), [bell.x, bell.y, 9., 9.], -14., 43.);
        for v in SIDES {
            for t in [-2.6, 0., 2.6] {
                s.light(
                    DARK,
                    point(bell + 4.52 * v + t * v.perp(), 33.),
                    v,
                    [1.7, 5.6],
                    true,
                );
            }
            teeth(
                s,
                tone(pink, -20),
                [
                    bell + 4.6 * v - 4.4 * v.perp(),
                    bell + 4.6 * v + 4.4 * v.perp(),
                ],
                41.6,
            );
        }
        s.ridged(TILE, [bell.x, bell.y, 9.8, 9.8], 43., 2.);
        // The bottom door, that has the porch, and the square below it, that's for the donkeys.
        s.block(WHITE, [27., 12., 9., 9.], 0., 10.);
        s.light(DARK, Vec3::new(27., 0.9, 16.54), Vec2::Y, [5.4, 7.6], true);
        for z in [25., 45.] {
            for t in along(52., 13) {
                s.post(
                    tone(pink, -4),
                    Vec2::new(44. + t, z),
                    &[(0.34, 0.7), (0.3, 4.4)],
                    s.steps(7, 5, 4),
                );
            }
            s.block(
                TILE,
                [44., z + if z > 30. { 1.6 } else { -1.6 }, 53., 4.2],
                4.4,
                5.2,
            );
        }
        let n = s.steps(14, 9, 5);
        for k in 0..n {
            let t = (k as f32 + 1.) / n as f32;
            s.block(
                WHITE,
                [44. - 5. * t, 18.4 - 6. * t, 7., 12.4 - 12. * t],
                0.,
                0.8 + (low - 0.7) * t,
            );
        }
        // The friars' house: fifty-three arches, all holding their breath.
        s.block(tone(pink, -10), [-52., 8., 38., 54.], -14., 15.);
        s.ridged(TILE, [-52., 8., 38.8, 55.], 15., 4.6);
        for (at, out, long, n) in [
            (Vec2::new(-52., 35.1), Vec2::Y, 36., 7),
            (Vec2::new(-71.1, 8.), Vec2::NEG_X, 52., 10),
        ] {
            for t in along(long, n) {
                let p = at + t * out.perp();
                s.light(DARK, point(p, -13.), out, [3.6, 17.], true);
                s.block(
                    tone(pink, -2),
                    [
                        p.x + 0.5 * long / n as f32 * out.perp().x.abs(),
                        p.y + 0.5 * long / n as f32 * out.perp().y.abs(),
                        1.5,
                        1.5,
                    ],
                    -14.,
                    6.,
                );
                for h in [7.4, 11.2] {
                    s.light(DARK, point(p, h), out, [1.1, 2.], true);
                }
            }
        }
        if phase == "quake" {
            for i in 0..s.steps(40, 24, 10) {
                s.boulder(
                    tone(pink, (30. * odd(i)) as i32 - 24),
                    Vec2::new(36.4 + 6. * odd(i + 9), -7. + 14. * odd(i + 70)),
                    low + 0.2,
                    0.3 + 0.7 * odd(i + 4),
                );
            }
            for z in [-9., 9.] {
                s.rod(
                    [214, 172, 72],
                    Vec3::new(46., low, z),
                    Vec3::new(46., 27., z),
                    0.14,
                );
                for h in [12., 17., 22., 27.] {
                    s.rod(
                        [214, 172, 72],
                        Vec3::new(46., h, -9.),
                        Vec3::new(46., h, 9.),
                        0.12,
                    );
                }
            }
            folk(
                s,
                &[(54., -3.), (55., -1.), (56., 2.), (53., 4.), (57., 5.)],
                low + 0.02,
            );
        } else {
            folk(
                s,
                &[(40., -2.), (41., 0.), (46., 6.), (60., -8.)],
                low + 0.02,
            );
            folk(
                s,
                &[(36., 32.), (38., 33.), (50., 36.), (51., 34.), (60., 30.)],
                0.84,
            );
        }
    }
    for i in 0..9 {
        s.cypress(
            Vec2::new(48. + 4. * i as f32 * odd(i), -20. - 8. * odd(i + 5)),
            low,
            7. + 3. * odd(i + 2),
        );
    }
}

/// The palace at Urbino: a duke with one eye, and two towers, so that it came out even.
pub(super) fn urbino(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [192, 142, 104];
    let base = -16.;
    s.block(tone(c, -10), [0., -6., 108., 66.], base, 0.64);
    for [x, z, l, w] in [
        [-30., -4., 36., 44.],
        [22., 8., 56., 14.],
        [22., -26., 56., 15.],
        [44., -9., 13., 34.],
        [-4., -9., 14., 46.],
    ] {
        s.block(c, [x, z, l, w], 0., 21.);
        glaze(
            s,
            Some(WHITE),
            [x, z, l, w],
            &[3., 10., 16.4],
            [1.7, 3.2, 5.4],
        );
        s.block(WHITE, [x, z, l + 0.5, w + 0.5], 8.4, 8.9);
        s.placed(Vec2::new(x, z), if l > w { 0. } else { 0.5 * PI }, |s| {
            s.ridged(TILE, [0., 0., l.max(w) + 0.8, l.min(w) + 0.9], 21., 3.4)
        });
    }
    // The yard, where all the arches are exactly the same, and somebody thought hard about the corners.
    s.block(WHITE, [20.5, -9.5, 34., 19.], 0., 0.7);
    for (z, n, long, along_x) in [
        (0.6f32, 6, 32., true),
        (-18.4, 6, 32., true),
        (5., 4, 18., false),
        (36., 4, 18., false),
    ] {
        for t in along(long, n) {
            let p = if along_x {
                Vec2::new(20.5 + t, z - 0.6 * z.signum())
            } else {
                Vec2::new(z, -9.5 + t)
            };
            s.post(
                WHITE,
                p,
                &[(0.36, 0.7), (0.32, 5.8), (0.5, 6.2)],
                s.steps(8, 6, 4),
            );
        }
    }
    if phase != "new" {
        // The front that's for the road to Rome. A porch, on a porch, on a porch, and a pencil on each side.
        let at = Vec2::new(-49., -4.);
        s.block(tone(c, 6), [at.x, at.y, 6., 17.], base, 30.);
        for (h, tall) in [(1., 7.), (9.6, 6.6), (17.6, 6.6)] {
            s.light(
                DARK,
                Vec3::new(at.x - 3.04, h, at.y),
                Vec2::NEG_X,
                [5., tall],
                true,
            );
            for z in [-2.9, 2.9] {
                s.post(
                    WHITE,
                    Vec2::new(at.x - 3.3, at.y + z),
                    &[(0.42, h), (0.36, h + tall - 1.8), (0.6, h + tall - 1.4)],
                    8,
                );
            }
            s.block(WHITE, [at.x - 3.3, at.y, 1., 7.4], h - 0.7, h);
        }
        for e in [-1., 1.] {
            let p = Vec2::new(at.x - 1., at.y + 11. * e);
            s.post(
                tone(c, 4),
                p,
                &[
                    (3.3, base),
                    (3.3, 34.),
                    (3.9, 34.6),
                    (3.9, 36.2),
                    (2.5, 36.2),
                    (2.5, 40.),
                    (2.9, 40.),
                    (0., 50.),
                ],
                s.steps(16, 12, 7),
            );
            for h in [4., 13., 22., 30.] {
                s.light(
                    DARK,
                    Vec3::new(p.x - 3.3, h, p.y),
                    Vec2::NEG_X,
                    [0.8, 1.7],
                    true,
                );
            }
        }
        s.ridged(TILE, [at.x, at.y, 6.6, 17.6], 30., 2.);
    }
    folk(s, &[(14., -8.), (16., -9.), (24., -12.), (28., -6.)], 0.72);
    folk(s, &[(-20., 24.), (-18., 25.), (10., 23.), (12., 22.)], 0.66);
}

/// Lorenzo's villa at Poggio a Caiano. It's got a temple stuck on the front, and nobody'd put one on a house before.
pub(super) fn poggio(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [228, 216, 188];
    s.block([196, 180, 146], [0., 0., 96., 84.], 0., 0.63);
    let y = 4.6;
    s.block(c, [0., 0., 44., 44.], 0., y);
    for v in SIDES {
        for t in along(40., 9) {
            let p = 22.03 * v + t * v.perp();
            if v != Vec2::Y || t.abs() > 6. {
                s.light(DARK, point(p, 0.7), v, [2.9, 3.4], true);
            }
        }
        for t in along(43., s.steps(24, 14, 8)) {
            let p = 21.7 * v + t * v.perp();
            s.block(WHITE, [p.x, p.y, 0.24, 0.24], y, y + 0.9);
        }
        let p = 21.7 * v;
        s.block(
            WHITE,
            [p.x, p.y, 0.4 + 43.4 * v.y.abs(), 0.4 + 43.4 * v.x.abs()],
            y + 0.9,
            y + 1.1,
        );
    }
    for plan in [
        [-10.6, 0., 11., 34.],
        [10.6, 0., 11., 34.],
        [0., 0., 12., 26.],
    ] {
        s.block(tone(c, 6), plan, y, y + 12.);
        glaze(
            s,
            Some([172, 162, 146]),
            plan,
            &[y + 1., y + 7.2],
            [1.4, 2.4, 5.4],
        );
    }
    s.hipped(TILE, [0., 0., 34., 35.6], [y + 12., y + 15.6]);
    // The temple: six posts, a blue picture made of pots, and his name, in a manner of speaking.
    for t in along(12., 6) {
        s.post(
            WHITE,
            Vec2::new(t, 17.4),
            &[(0.5, y), (0.42, y + 0.4), (0.36, y + 5.8), (0.56, y + 6.2)],
            s.steps(10, 8, 5),
        );
    }
    s.block(DARK, [0., 14.6, 12., 3.4], y, y + 6.);
    s.block(WHITE, [0., 15.6, 13., 4.8], y + 6.2, y + 7.8);
    s.block([84, 118, 172], [0., 17.9, 12.4, 0.5], y + 6.5, y + 7.5);
    s.placed(Vec2::new(0., 15.6), 0.5 * PI, |s| {
        s.gabled(WHITE, [0., 0., 5., 13.6], [y + 7.8, y + 10.6])
    });
    // Stairs: straight ones first. Then somebody did a pair that come round like arms.
    let n = s.steps(16, 10, 5);
    if phase == "now" {
        for e in [-1., 1.] {
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                let a = 0.5 * PI * (1. - t);
                let p = Vec2::new(e * (2. + 11. * a.sin()), 33. - 10. * a.cos());
                s.block(WHITE, [p.x, p.y, 3.6, 3.6], 0., 0.64 + (y - 0.62) * t);
            }
        }
        s.block(c, [0., 23.4, 8., 3.6], 0., y);
        s.block(c, [0., 3., 3., 1.], y + 15., y + 19.4);
        s.medal(DARK, Vec3::new(0., y + 17.8, 3.54), Vec2::Y, 0.9);
    } else {
        for e in [-1., 1.] {
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                s.block(
                    WHITE,
                    [e * (4. + 14. * (1. - t)), 23.6, 1.1 + 14. / n as f32, 3.2],
                    0.,
                    0.64 + (y - 0.62) * t,
                );
            }
        }
        s.block(c, [0., 23.6, 9., 3.2], 0., y);
    }
    if phase == "giraffe" {
        // It came from Egypt, by boat, and it looked in at people's upstairs windows, and they gave it things.
        let at = Vec2::new(16., 32.);
        let hide: Colour = [206, 156, 88];
        s.boulder(hide, at, 3., 0.95);
        s.boulder(hide, at - 0.9 * Vec2::X, 2.8, 0.85);
        for (x, z) in [(-1.3, -0.4), (0.5, -0.4), (-1.3, 0.4), (0.5, 0.4)] {
            s.beam(
                hide,
                point(at + Vec2::new(x, z), 2.8),
                point(at + Vec2::new(x, z), 0.5),
                0.13,
            );
        }
        s.beam(
            hide,
            point(at + 0.5 * Vec2::X, 3.2),
            point(at + 1.6 * Vec2::X, 5.9),
            0.24,
        );
        s.beam(
            hide,
            point(at + 1.5 * Vec2::X, 5.9),
            point(at + 2.3 * Vec2::X, 5.6),
            0.2,
        );
        for z in [-0.12, 0.12] {
            s.rod(
                DARK,
                point(at + Vec2::new(1.55, z), 6.),
                point(at + Vec2::new(1.5, z), 6.4),
                0.05,
            );
        }
        folk(
            s,
            &[
                (19.6, 32.6),
                (20.4, 31.),
                (12.8, 34.6),
                (12., 30.4),
                (17., 36.),
            ],
            0.65,
        );
    }
    folk(s, &[(-14., 34.), (-15., 35.), (30., 26.)], 0.65);
    for i in 0..14 {
        let a = PI + PI * (i as f32 + 0.5) / 14.;
        tree(
            s,
            Vec2::new(43. * a.cos(), 36. * a.sin()),
            8. + 3. * odd(i),
            i,
        );
    }
}

/// The chapel of Vitaleta. There isn't anything round it. That's what it's for.
pub(super) fn vitaleta(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let wheat: Colour = [196, 178, 104];
    // Hills like somebody asleep under a blanket.
    let high = |p: Vec2| {
        0.7 + 2.2
            * (0.07 * p.x + 0.6).sin()
            * (0.06 * p.y).cos()
            * ((p.length() - 14.) / 24.).clamp(0., 1.)
    };
    s.land(
        Vec2::new(62., 52.),
        [s.steps(62, 40, 20), s.steps(52, 34, 18)],
        high,
        |p, _| {
            let row = (0.34 * p.x + 0.13 * p.y).sin();
            Some(if p.length() < 15. {
                TURF
            } else {
                tone(wheat, (8. * row) as i32)
            })
        },
    );
    let y = 0.72;
    let c: Colour = if phase == "now" {
        [232, 226, 210]
    } else {
        TUFA
    };
    s.block(TUFA, [-1., 0., 11., 6.6], 0., 6.2);
    s.ridged(TILE, [-1., 0., 11.4, 7.6], 6.2, 2.2);
    s.gable(TUFA, [-6.2, 0., 0.6, 6.6], 6.2, 2.1);
    s.block(c, [4.8, 0., 0.8, 7.4], 0., 7.);
    s.gable(c, [4.8, 0., 0.9, 7.8], 7., 2.4);
    s.light(OAK, Vec3::new(5.24, y, 0.), Vec2::X, [1.5, 3.], false);
    s.medal(DARK, Vec3::new(5.24, 5.7, 0.), Vec2::X, 0.72);
    if phase == "now" {
        for z in [-3.4, -1.5, 1.5, 3.4] {
            s.block(WHITE, [5.3, z, 0.24, 0.5], 0., 7.);
        }
        s.block(WHITE, [5.3, 0., 0.3, 7.8], 6.9, 7.2);
        house(s, TUFA, [-10., 6.6, 8., 6.], 4., 1.4, &[1.2]);
        for (x, z) in [
            (3., 6.),
            (1., 7.4),
            (3.4, 8.4),
            (3., -6.),
            (0.6, -6.8),
            (3.6, -8.2),
            (-3., -7.4),
            (-3.4, 10.6),
        ] {
            s.cypress(Vec2::new(x, z), y - 0.1, 9. + 2. * odd((x + 20.) as usize));
        }
        folk(s, &[(18., 0.6), (19., -0.6)], y);
    } else {
        // They come up here on foot, to ask her for things, and mostly it's rain.
        folk(
            s,
            &[
                (7.4, 0.8),
                (8.6, -0.8),
                (9.6, 0.6),
                (11., -0.4),
                (12.4, 0.8),
            ],
            y,
        );
        for (x, z) in [(3., 7.), (3., -7.)] {
            s.cypress(Vec2::new(x, z), y - 0.1, 5.);
        }
    }
    // The bell. It's in a gap at the top.
    s.block(TUFA, [-5.6, 0., 0.7, 1.9], 7.6, 9.8);
    s.gable(TUFA, [-5.6, 0., 0.8, 2.1], 9.8, 0.7);
    s.light(DARK, Vec3::new(-5.24, 8.3, 0.), Vec2::X, [0.8, 1.2], true);
}

/// The Concordia: ninety-nine seats, for a village that'd had enough of waiting for a hundred.
pub(super) fn concordia(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    let c: Colour = [222, 196, 150];
    let shut = phase == "shut";
    s.block([166, 142, 116], [0., 0., 46., 36.], 0., 0.64);
    let hi = 8.8;
    // It's got no lid when you look from up here, so you can see who's come.
    for [a, b] in [
        [(-10., -6.4), (10., -6.4)],
        [(-10., 6.4), (10., 6.4)],
        [(-10., -6.4), (-10., 6.4)],
        [(10., -6.4), (10., 6.4)],
    ] {
        s.walling(
            if shut { tone(c, -34) } else { c },
            [a.into(), b.into()],
            0.7,
            [0., hi],
        );
    }
    s.block([152, 112, 76], [0., 0., 19.6, 12.4], 0., y);
    let front = Vec3::new(10.38, y, 0.);
    s.light(WHITE, front, Vec2::X, [2.6, 3.7], true);
    s.light(
        [82, 102, 82],
        front + 0.03 * Vec3::X,
        Vec2::X,
        [1.8, 3.1],
        true,
    );
    for z in [-4., 4.] {
        s.square_pane(
            [92, 118, 98],
            front + Vec3::new(0., 1.2, z),
            Vec2::X,
            [1.2, 1.9],
        );
    }
    for z in [-4., 0., 4.] {
        s.square_pane(
            [92, 118, 98],
            front + Vec3::new(0., 4.9, z),
            Vec2::X,
            [1.2, 1.9],
        );
    }
    s.gable(c, [10., 0., 0.7, 13.4], hi, 2.6);
    // Boxes, in a bell shape, two rows. The people who paid for it are in there, looking at each other.
    let n = s.steps(17, 13, 9);
    let seat = |i: usize, r: f32| {
        Vec2::from_angle(-0.62 * PI + 1.24 * PI * i as f32 / (n - 1) as f32) * r + Vec2::new(2., 0.)
    };
    for (k, h) in [2.9, 5.4].into_iter().enumerate() {
        for i in 0..n - 1 {
            let [a, b] = [i, i + 1].map(|i| seat(i, 4.5));
            let [p, q] = [i, i + 1].map(|i| seat(i, 5.8));
            s.polygon([168, 122, 82], &[a, b, q, p], h, h + 0.16);
            s.walling(
                if k == 0 {
                    [212, 206, 186]
                } else {
                    [206, 212, 206]
                },
                [a, b],
                0.14,
                [h - 0.1, h + 0.9],
            );
            s.walling([196, 162, 84], [a, b], 0.2, [h + 0.88, h + 0.98]);
            s.rod(WHITE, point(a, y), point(a, 8.), 0.07);
            if s.near() && !shut && (i + k) % 2 == 0 {
                s.figure(
                    [[142, 52, 62], [62, 82, 122], [84, 112, 82]][(i + k) % 3],
                    0.5 * (a + b) + 0.6 * (0.5 * (a + b) - Vec2::new(2., 0.)).normalize(),
                    h + 0.2,
                    1.3,
                );
            }
        }
    }
    s.block(OAK, [-6.6, 0., 6., 11.], 0., 1.7);
    for z in [-4., 4.] {
        s.block([152, 44, 44], [-3.7, z, 0.4, 2.6], 1.7, 7.4);
    }
    s.block([152, 44, 44], [-3.7, 0., 0.4, 10.6], 6.6, 8.2);
    s.block([122, 158, 178], [-9.4, 0., 0.3, 10.], 1.7, 7.6);
    if shut {
        for i in 0..18 {
            s.boulder(
                [146, 126, 104],
                Vec2::new(-2. + 7. * odd(i), -3.4 + 6.8 * odd(i + 30)),
                y,
                0.2 + 0.4 * odd(i + 3),
            );
        }
        s.beam(OAK, Vec3::new(-1., y, 2.), Vec3::new(3., 4.4, -2.), 0.16);
        folk(s, &[(15., 3.)], 0.66);
    } else {
        for x in [-1.6, -0.2, 1.2, 2.6] {
            for z in along(5., 5) {
                s.block([162, 62, 58], [x, z, 0.6, 0.6], y, y + 0.5);
                s.block([162, 62, 58], [x + 0.3, z, 0.12, 0.6], y, y + 1.1);
            }
        }
        // She's singing. It's so small in there that the front row's in the song.
        folk(s, &[(-5., 0.), (-6.8, 2.4)], 1.72);
        folk(s, &[(14., 1.), (15., -1.), (16., 3.), (13., -4.)], 0.66);
    }
    for (i, plan) in [
        [0., -13.4, 24., 9.],
        [-17., 4., 9., 18.],
        [2., 13.8, 18., 7.],
    ]
    .into_iter()
    .enumerate()
    {
        house(
            s,
            [[206, 178, 142], [196, 166, 128], [212, 186, 150]][i],
            plan,
            6.6 + i as f32,
            1.8,
            &[1.4, 4.4],
        );
    }
}

/// Varallo's sacred mountain: Jerusalem, but nearer. There are eight hundred people up here and they don't move.
pub(super) fn varallo(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [228, 218, 194];
    let y = 0.64;
    s.block(TURF, [0., 0., 132., 88.], 0., y - 0.02);
    let first = phase == "new";
    let hut = |s: &mut Site, p: Vec2, w: f32, hi: f32, turn: f32| {
        s.placed(p, turn, |s| {
            s.block(c, [0., 0., w, w], 0., hi);
            s.hipped(
                [132, 122, 112],
                [0., 0., w + 1.2, w + 1.2],
                [hi, hi + 0.34 * w],
            );
            s.block(c, [0.5 * w + 1.4, 0., 2.8, w - 0.6], hi - 0.6, hi);
            for z in along(w - 1.2, 3) {
                s.post(
                    WHITE,
                    Vec2::new(0.5 * w + 2.5, z),
                    &[(0.2, y), (0.17, hi - 0.6)],
                    s.steps(8, 6, 4),
                );
            }
            // You look in through a hole. There's a whole crowd in there, with real hair, and it's just gone wrong.
            s.light(
                DARK,
                Vec3::new(0.5 * w + 0.03, y + 0.4, 0.),
                Vec2::X,
                [0.42 * w, 0.6 * hi],
                true,
            );
            if s.near() {
                for (i, z) in along(0.3 * w, 3).enumerate() {
                    s.square_pane(
                        [[172, 72, 62], [72, 92, 142], [198, 168, 92]][i],
                        Vec3::new(0.5 * w + 0.06, y + 0.5, z),
                        Vec2::X,
                        [0.4, 1.5],
                    );
                }
            }
        });
    };
    let lanes = if first { 4 } else { 16 };
    for i in 0..lanes {
        let p = Vec2::new(
            -56. + 13.5 * (i % 8) as f32 + 5. * odd(i),
            16. + 19. * (i / 8) as f32 + 4. * odd(i + 3),
        );
        hut(
            s,
            p,
            6. + 2. * odd(i + 8),
            4.6 + odd(i),
            -0.5 * PI + 0.6 * odd(i + 1),
        );
        s.block([186, 170, 138], [p.x, p.y - 6.6, 12., 2.2], 0., y + 0.02);
    }
    if first {
        folk(s, &[(-40., 8.), (-38., 9.), (-20., 7.)], y);
    } else {
        // The big square, that's got the Temple in it, and Pilate, up his own stairs.
        s.block([198, 186, 162], [24., -18., 58., 34.], 0., y + 0.01);
        s.block(c, [24., -39., 24., 11.], 0., 15.);
        s.block(c, [24., -31.6, 20., 5.], 0., 12.);
        for h in [1., 7.] {
            for t in along(18., 5) {
                s.light(
                    DARK,
                    Vec3::new(24. + t, h, -29.04),
                    Vec2::Y,
                    [2.2, 4.4],
                    true,
                );
            }
        }
        s.gabled([132, 122, 112], [24., -39., 24.6, 11.6], [15., 19.]);
        s.post(c, Vec2::new(24., -41.), &[(6.4, 14.), (6.4, 23.)], 8);
        s.post(
            [132, 122, 112],
            Vec2::new(24., -41.),
            &[(7., 23.), (0., 28.)],
            8,
        );
        s.block(c, [44., -40., 5., 5.], 0., 27.);
        s.post(
            COPPER,
            Vec2::new(44., -40.),
            &[(2.9, 27.), (2.2, 29.), (0., 34.)],
            8,
        );
        for (x, l) in [(-10., 9.), (57., 9.)] {
            s.block(c, [x, -18., l, 32.], 0., 11.);
            let e = if x < 0. { 1. } else { -1. };
            for t in along(30., 7) {
                s.light(
                    DARK,
                    Vec3::new(x + e * (0.5 * l + 0.03), y, -18. + t),
                    Vec2::X * e,
                    [2.8, 4.4],
                    true,
                );
                s.light(
                    PANE,
                    Vec3::new(x + e * (0.5 * l + 0.03), 7., -18. + t),
                    Vec2::X * e,
                    [1.2, 2.2],
                    false,
                );
            }
            s.placed(Vec2::new(x, -18.), 0.5 * PI, |s| {
                s.ridged([132, 122, 112], [0., 0., 32.6, l + 1.], 11., 3.)
            });
        }
        s.ring(WHITE, Vec2::new(24., -16.), [2.2, 2.7], 0., y + 0.8);
        s.post(
            POND,
            Vec2::new(24., -16.),
            &[(2.2, 0.), (2.2, y + 0.55)],
            12,
        );
        s.post(
            WHITE,
            Vec2::new(24., -16.),
            &[(0.3, y), (0.24, y + 2.2), (0.9, y + 2.4), (0., y + 2.6)],
            8,
        );
        folk(
            s,
            &[
                (16., -14.),
                (17., -15.),
                (30., -22.),
                (34., -10.),
                (-30., 9.),
                (-10., 10.),
                (20., 28.),
            ],
            y + 0.02,
        );
    }
    for i in 0..34 {
        let p = Vec2::new(-62. + 124. * odd(i), 9. + 33. * odd(i + 60));
        let q = if i % 3 == 0 {
            Vec2::new(-62. + 44. * odd(i), -40. + 38. * odd(i + 60))
        } else {
            p
        };
        if (q.y - 9.).rem_euclid(19.) > 13. || q.y < 0. {
            tree(s, q, 9. + 5. * odd(i + 4), i);
        }
    }
}

/// Grinzane: a castle with vines right up to the door, and a young man in charge who'd been sent there to calm down.
pub(super) fn grinzane(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    // Vines in rows, all the way round the hill. Somebody's combed it.
    let high = |p: Vec2| 1.6 * (1. - (p / Vec2::new(76., 64.)).length()).clamp(0., 0.4) / 0.4;
    s.land(
        Vec2::new(76., 64.),
        [s.steps(60, 38, 20), s.steps(50, 32, 18)],
        high,
        |p, _| {
            let row = 0.5 + 0.5 * (0.6 * p.y).sin();
            Some(if p.length() < 34. {
                [176, 160, 126]
            } else {
                mix([158, 140, 94], [98, 134, 66], row)
            })
        },
    );
    s.block([176, 160, 126], [0., 0., 50., 44.], 0., y + 1.);
    let y = y + 1.;
    for plan in [[-11., 0., 9., 30.], [2., 11., 18., 8.], [2., -11., 18., 8.]] {
        s.block(BRICK, plan, 0., 15.);
        glaze(s, Some(WHITE), plan, &[y + 1., 7.6, 11.8], [1.2, 1.9, 4.4]);
    }
    s.block(tone(BRICK, 8), [12.6, 0., 9., 30.], 0., 17.);
    glaze(
        s,
        Some(WHITE),
        [12.6, 0., 9., 30.],
        &[y + 1., 8., 13.],
        [1.2, 1.9, 5.],
    );
    for (x, z, l, w, h) in [(-11., 0., 30.6, 10., 15.), (12.6, 0., 30.6, 10., 17.)] {
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., l, w], h, 2.8)
        });
    }
    for z in [-11., 11.] {
        s.ridged(TILE, [1., z, 16., 9.], 15., 2.6);
    }
    s.block(tone(BRICK, -8), [5., -3., 9., 9.], 0., 27.);
    for v in SIDES {
        let q = Vec2::new(5., -3.) + 4.6 * v;
        teeth(s, WHITE, [q - 4.4 * v.perp(), q + 4.4 * v.perp()], 25.4);
        s.light(
            DARK,
            point(Vec2::new(5., -3.) + 4.52 * v, 21.),
            v,
            [1.2, 2.2],
            true,
        );
    }
    s.ridged(TILE, [5., -3., 10., 10.], 27., 2.4);
    // The two round ones that don't touch the ground. They start upstairs.
    for z in [-15., 15.] {
        s.post(
            BRICK,
            Vec2::new(-15.4, z),
            &[(0.2, 6.), (2.1, 8.4), (2.1, 17.)],
            s.steps(14, 10, 6),
        );
        s.post(
            TILE,
            Vec2::new(-15.4, z),
            &[(2.5, 17.), (0., 21.)],
            s.steps(14, 10, 6),
        );
    }
    s.light(OAK, Vec3::new(-15.54, y, 0.), Vec2::NEG_X, [2.8, 4.], true);
    if phase == "truffle" {
        // A lump that a dog found. They're all in there with their hands up.
        let t: Colour = [236, 232, 220];
        s.block(t, [-30., 12., 10., 7.], y + 2.7, y + 2.9);
        for (x, z) in [(-34.8, 8.7), (-25.2, 8.7), (-34.8, 15.3), (-25.2, 15.3)] {
            s.rod(t, Vec3::new(x, 0.6, z), Vec3::new(x, y + 2.8, z), 0.07);
        }
        s.block(WHITE, [-30., 12., 2.4, 1.1], 0.5, y + 0.9);
        s.boulder([198, 172, 124], Vec2::new(-30., 12.), y + 1., 0.22);
        folk(
            s,
            &[
                (-32., 10.),
                (-31., 13.8),
                (-28.4, 10.2),
                (-28., 13.6),
                (-33.4, 12.6),
            ],
            y - 0.3,
        );
    } else {
        folk(s, &[(-21., 1.), (-22., -1.), (-20., -9.)], y);
    }
    for i in 0..5 {
        tree(s, Vec2::new(-6. + 9. * i as f32, 26.), 8. + 2. * odd(i), i);
    }
}
